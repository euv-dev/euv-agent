use super::*;

/// Dispatches a plugin tool call without holding the shared [`PluginRegistry`] lock across blocking OS accessibility IPC or external tool I/O.
///
/// # Arguments
///
/// - `&SharedPluginRegistry` - Shared thread-safe plugin registry lock.
/// - `&PluginToolCallRequest` - Tool identifier and serialized JSON arguments.
///
/// # Returns
///
/// - `Option<PluginToolCallResult>` - Tool execution outcome when handled by an enabled plugin.
#[must_use]
pub(crate) fn dispatch_registry_tool_call(
    registry: &SharedPluginRegistry,
    req: &PluginToolCallRequest,
) -> Option<PluginToolCallResult> {
    if ComputerUsePlugin::is_computer_use_tool(req.get_tool_name()) {
        let perm_mode: PermissionMode = {
            let mut guard: RwLockWriteGuard<'_, PluginRegistry> = registry.blocking_write();
            match guard.prepare_lock_free_plugin_tool(req, PLUGIN_ID_BUILTIN_COMPUTER_USE) {
                Ok(Some(mode)) => mode,
                Ok(None) => return None,
                Err(denied) => return Some(denied),
            }
        };
        let outcome: PluginToolCallResult =
            ComputerUsePlugin::execute_tool_lock_free(req, perm_mode)?;
        {
            let mut guard: RwLockWriteGuard<'_, PluginRegistry> = registry.blocking_write();
            guard.finish_parallel_external_tool(PLUGIN_ID_BUILTIN_COMPUTER_USE, req, &outcome);
        }
        return Some(outcome);
    }
    let prepared_opt: Option<PreparedExternalToolCall> = {
        let mut guard: RwLockWriteGuard<'_, PluginRegistry> = registry.blocking_write();
        match guard.prepare_parallel_external_tool(req) {
            Ok(Some(prepared)) => Some(prepared),
            Ok(None) => return guard.dispatch_tool_call(req),
            Err(denied) => return Some(denied),
        }
    };
    let prepared: PreparedExternalToolCall = prepared_opt?;
    let outcome: PluginToolCallResult = prepared.execute(req.get_arguments_json());
    {
        let mut guard: RwLockWriteGuard<'_, PluginRegistry> = registry.blocking_write();
        guard.finish_parallel_external_tool(prepared.get_plugin_id(), req, &outcome);
    }
    Some(outcome)
}

/// Converts a [`SwarmSession`] roster into four reactive `EuvKanbanColumn` lanes (`Working`, `Waiting`, `Stopped`, `Killed`).
///
/// # Arguments
///
/// - `&SwarmSession` - Active Antigravity Swarm session snapshot.
///
/// # Returns
///
/// - `Vec<EuvKanbanColumn>` - Ordered Kanban lanes populated with worker cards.
#[must_use]
pub(crate) fn build_swarm_kanban_columns(session: &SwarmSession) -> Vec<EuvKanbanColumn> {
    let lane_defs: [(SwarmMemberState, &str, EuvKanbanPriority); 4] = [
        (
            SwarmMemberState::Working,
            SWARM_STATE_WORKING,
            EuvKanbanPriority::High,
        ),
        (
            SwarmMemberState::Waiting,
            SWARM_STATE_WAITING,
            EuvKanbanPriority::Medium,
        ),
        (
            SwarmMemberState::Stopped,
            SWARM_STATE_STOPPED,
            EuvKanbanPriority::Low,
        ),
        (
            SwarmMemberState::Killed,
            SWARM_STATE_KILLED,
            EuvKanbanPriority::Low,
        ),
    ];
    let mut columns: Vec<EuvKanbanColumn> = Vec::with_capacity(lane_defs.len());
    for (target_state, title, priority) in lane_defs.into_iter() {
        let mut cards: Vec<EuvKanbanCard> = Vec::new();
        for member in session.get_members().iter() {
            if member.get_state() != target_state {
                continue;
            }
            let mut card: EuvKanbanCard =
                EuvKanbanCard::new(member.get_name().clone(), member.get_name().clone());
            card.set_description(member.get_brief().clone());
            card.set_priority(priority);
            card.set_assignee(member.get_owner().clone());
            card.set_tags(vec![
                member.get_workspace_mode().as_str().to_string(),
                member.get_model().clone(),
            ]);
            cards.push(card);
        }
        let mut col: EuvKanbanColumn =
            EuvKanbanColumn::new(title.to_ascii_lowercase(), title.to_string());
        col.set_cards(cards);
        columns.push(col);
    }
    columns
}

/// Computes the initial expanded directory set opening top-level workspace folders cleanly without overwhelming deep nesting.
///
/// # Arguments
///
/// - `&FileTreeNode` - Workspace root directory tree.
///
/// # Returns
///
/// - `BTreeSet<String>` - Initial set of expanded relative directory paths.
#[must_use]
pub(crate) fn collect_default_expanded_dirs(_root: &FileTreeNode) -> BTreeSet<String> {
    let mut expanded: BTreeSet<String> = BTreeSet::new();
    let _: bool = expanded.insert(String::new());
    expanded
}

/// Recursively flattens visible nested tree rows respecting `expanded` directory states.
///
/// # Arguments
///
/// - `&[FileTreeNode]` - Sibling filesystem nodes at `depth`.
/// - `usize` - Current zero-based visual depth.
/// - `&BTreeSet<String>` - Expanded relative directory paths.
/// - `&mut Vec<CodeTreeVisibleRow>` - Output row accumulator.
fn collect_nested_tree_rows(
    nodes: &[FileTreeNode],
    depth: usize,
    expanded: &BTreeSet<String>,
    out: &mut Vec<CodeTreeVisibleRow>,
) {
    for node in nodes.iter() {
        let rel: &str = node.get_rel_path().as_str();
        let is_dir: bool = node.get_is_dir();
        let is_open: bool = is_dir && expanded.contains(rel);
        out.push(CodeTreeVisibleRow::new(
            rel.to_string(),
            node.get_name().clone(),
            String::new(),
            depth,
            is_dir,
            is_open,
            node.get_size_bytes(),
        ));
        if is_open {
            collect_nested_tree_rows(node.get_children(), depth + 1, expanded, out);
        }
    }
}

/// Checks whether `haystack` contains ASCII-lowercased `needle` case-insensitively with zero heap allocation for ASCII queries.
///
/// # Arguments
///
/// - `&str` - Candidate file path string.
/// - `&str` - Pre-lowercased filter substring.
/// - `bool` - Whether `needle` is pure ASCII.
///
/// # Returns
///
/// - `bool` - `true` when `haystack` contains `needle` ignoring case.
#[must_use]
fn contains_case_insensitive_fast(
    haystack: &str,
    needle_lower: &str,
    needle_is_ascii: bool,
) -> bool {
    if needle_lower.is_empty() {
        return true;
    }
    if needle_is_ascii {
        let needle_bytes: &[u8] = needle_lower.as_bytes();
        let h_bytes: &[u8] = haystack.as_bytes();
        if needle_bytes.len() > h_bytes.len() {
            return false;
        }
        return h_bytes
            .windows(needle_bytes.len())
            .any(|w: &[u8]| w.eq_ignore_ascii_case(needle_bytes));
    }
    haystack.to_lowercase().contains(needle_lower)
}

/// Recursively collects flat matching files whose path matches `needle_lower` with zero per-file string allocation for ASCII queries.
///
/// # Arguments
///
/// - `&[FileTreeNode]` - Workspace directory tree nodes to scan.
/// - `&str` - Lowercased filter substring.
/// - `bool` - Whether `needle_lower` is pure ASCII.
/// - `&mut Vec<CodeTreeVisibleRow>` - Output matching file rows.
fn collect_filtered_file_rows(
    nodes: &[FileTreeNode],
    needle_lower: &str,
    needle_is_ascii: bool,
    out: &mut Vec<CodeTreeVisibleRow>,
) {
    for node in nodes.iter() {
        if node.get_is_dir() {
            collect_filtered_file_rows(node.get_children(), needle_lower, needle_is_ascii, out);
        } else {
            let rel: &str = node.get_rel_path().as_str();
            if contains_case_insensitive_fast(rel, needle_lower, needle_is_ascii) {
                let parent_dir: String = Path::new(rel)
                    .parent()
                    .and_then(|p: &Path| p.to_str())
                    .unwrap_or("")
                    .to_string();
                out.push(CodeTreeVisibleRow::new(
                    rel.to_string(),
                    node.get_name().clone(),
                    parent_dir,
                    0,
                    false,
                    false,
                    node.get_size_bytes(),
                ));
            }
        }
    }
}

/// Flattens `root` into visible Codex Code Explorer rows showing clean basenames (or flat filtered search results when `filter_query` is non-empty).
///
/// # Arguments
///
/// - `&FileTreeNode` - Workspace root directory tree.
/// - `&BTreeSet<String>` - Currently expanded directory paths.
/// - `&str` - Active instant filter query string.
///
/// # Returns
///
/// - `Vec<CodeTreeVisibleRow>` - Ordered rows ready for rendering in the right Files pane.
#[must_use]
pub(crate) fn flatten_visible_tree_rows(
    root: &FileTreeNode,
    expanded: &BTreeSet<String>,
    filter_query: &str,
) -> Vec<CodeTreeVisibleRow> {
    let trimmed: &str = filter_query.trim();
    let mut out: Vec<CodeTreeVisibleRow> = Vec::new();
    if trimmed.is_empty() {
        collect_nested_tree_rows(root.get_children(), 0, expanded, &mut out);
    } else {
        let is_ascii: bool = trimmed.is_ascii();
        let needle: String = if is_ascii {
            trimmed.to_ascii_lowercase()
        } else {
            trimmed.to_lowercase()
        };
        collect_filtered_file_rows(root.get_children(), &needle, is_ascii, &mut out);
    }
    out
}

/// Returns the current Unix epoch timestamp in seconds across native, browser, and `guest-wasm` targets.
///
/// # Returns
///
/// - `u64` - Current Unix epoch seconds clamped to non-negative values.
#[must_use]
pub(crate) fn current_epoch_secs() -> u64 {
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        GuestSdkHost::host_now_unix_ms() / 1_000
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    {
        Local::now().timestamp().max(0) as u64
    }
}

/// Formats a schedule recurrence interval in seconds into a concise localized label (e.g. `"Every 5m"`).
///
/// # Arguments
///
/// - `u64` - Recurrence interval in seconds.
///
/// # Returns
///
/// - `String` - Concise localized interval label.
#[must_use]
pub(crate) fn format_schedule_interval(interval_secs: u64) -> String {
    I18nLabels::format_schedule_interval(current_ui_locale(), interval_secs)
}

/// Checks whether a sampled byte slice from a local file preview looks binary (contains NUL or more than 10% non-whitespace control bytes).
///
/// # Arguments
///
/// - `&[u8]` - Leading raw bytes read from the candidate file.
///
/// # Returns
///
/// - `bool` - `true` when the payload should be treated as binary rather than plain text.
#[must_use]
pub(crate) fn is_binary_preview_bytes(buf: &[u8]) -> bool {
    let sample_len: usize = buf.len().min(STATE_PREVIEW_BINARY_SAMPLE_LEN);
    let sample: &[u8] = &buf[..sample_len];
    if sample.is_empty() {
        return false;
    }
    if sample.contains(&0u8) {
        return true;
    }
    let ctrl_count: usize = sample
        .iter()
        .filter(|byte: &&u8| {
            let b: u8 = **byte;
            b < 0x20 && b != b'\t' && b != b'\n' && b != b'\r'
        })
        .count();
    ctrl_count.saturating_mul(STATE_PREVIEW_BINARY_CONTROL_RATIO_DEN) > sample.len()
}

/// Decodes a possibly truncated UTF-8 byte slice safely, trimming up to 3 trailing incomplete UTF-8 continuation bytes when `was_truncated` is `true`.
///
/// # Arguments
///
/// - `&[u8]` - Raw byte buffer read from disk.
/// - `bool` - `true` when reading stopped at a byte cap mid-file.
///
/// # Returns
///
/// - `Option<String>` - Valid UTF-8 string when decodable, or `None` for non-UTF-8 binary data.
#[must_use]
pub(crate) fn decode_preview_utf8_bytes(buf: &[u8], was_truncated: bool) -> Option<String> {
    if is_binary_preview_bytes(buf) {
        return None;
    }
    if let Ok(text) = String::from_utf8(buf.to_vec()) {
        return Some(text);
    }
    if was_truncated {
        let mut end: usize = buf.len();
        for _ in 0..3 {
            if end == 0 {
                break;
            }
            end -= 1;
            if let Ok(text) = String::from_utf8(buf[..end].to_vec()) {
                return Some(text);
            }
        }
    }
    None
}

/// Validates read/write access on `user_home`'s `.euv-agent` data directory and falls back cleanly to `EUV_AGENT_APP_FILES_DIR` whenever Android external storage denies permission (`ErrorKind::PermissionDenied`).
///
/// # Arguments
///
/// - `Option<PathBuf>` - Requested persistent home directory.
///
/// # Returns
///
/// - `Option<PathBuf>` - Accessible home directory (`user_home` when usable, or `EUV_AGENT_APP_FILES_DIR` fallback on permission denial).
#[must_use]
pub(crate) fn resolve_accessible_user_home(user_home: Option<PathBuf>) -> Option<PathBuf> {
    #[cfg(target_arch = "wasm32")]
    {
        user_home
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let home_dir: PathBuf = user_home?;
        let fallback_opt: Option<PathBuf> = env::var(ENV_VAR_EUV_AGENT_APP_FILES_DIR)
            .ok()
            .map(|raw: String| raw.trim().to_string())
            .filter(|s: &String| !s.is_empty())
            .map(PathBuf::from)
            .filter(|fb: &PathBuf| fb != &home_dir);
        let Some(fallback_dir) = fallback_opt else {
            return Some(home_dir);
        };
        let base_dir: PathBuf = home_dir.join(AGENT_CONFIG_DIR_NAME);
        if let Err(err) = fs::create_dir_all(&base_dir)
            && err.kind() == ErrorKind::PermissionDenied
        {
            return Some(fallback_dir);
        }
        for file_name in [
            CLIENT_CONFIG_FILE_NAME,
            THREADS_FILE_NAME,
            SECRETS_VAULT_FILE_NAME,
        ] {
            let candidate: PathBuf = base_dir.join(file_name);
            if let Err(err) = File::open(&candidate)
                && err.kind() == ErrorKind::PermissionDenied
            {
                return Some(fallback_dir);
            }
        }
        let probe_path: PathBuf = base_dir.join(STATE_STORAGE_ACCESS_PROBE_FILE);
        match fs::write(&probe_path, b"ok") {
            Ok(()) => {
                let _: Result<(), io::Error> = fs::remove_file(&probe_path);
                Some(home_dir)
            }
            Err(err) if err.kind() == ErrorKind::PermissionDenied => Some(fallback_dir),
            Err(_) => Some(home_dir),
        }
    }
}

/// Resolves the canonical persistent directory used for built-in release downloads and Full-App `.wasm` hot-updates.
///
/// Honors `EUV_UPDATES_DIR` (exported by Android `<filesDir>/euv-updates` and iOS `Library/Application Support/euv-updates` before Rust boot) so cold-start restoration always reads the exact directory where updates were staged; falls back to `<fallback_data_dir>/updates` when unset.
///
/// # Arguments
///
/// - `&Path` - Fallback agent data directory (`~/.euv-agent` or isolated test directory).
///
/// # Returns
///
/// - `PathBuf` - Unified persistent updates directory path.
#[must_use]
pub(crate) fn resolve_agent_updates_dir(fallback_data_dir: &Path) -> PathBuf {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(raw_dir) = env::var_os(ENV_VAR_EUV_UPDATES_DIR) {
            let trimmed: String = raw_dir.to_string_lossy().trim().to_string();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed);
            }
        }
    }
    fallback_data_dir.join(UPDATER_DOWNLOAD_SUBDIR)
}

/// Returns the current Unix epoch timestamp in milliseconds across native, browser, and `guest-wasm` targets.
///
/// # Returns
///
/// - `u64` - Current Unix epoch milliseconds clamped to non-negative values.
#[must_use]
pub(crate) fn current_epoch_ms() -> u64 {
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        GuestSdkHost::host_now_unix_ms()
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    {
        Local::now().timestamp_millis().max(0) as u64
    }
}

/// Formats the current wall-clock timestamp with `fmt` without touching `chrono::Local::now()` under `guest-wasm`.
///
/// # Arguments
///
/// - `&str` - `chrono` strftime format specification.
///
/// # Returns
///
/// - `String` - Formatted timestamp string.
#[must_use]
pub(crate) fn format_local_timestamp(fmt: &str) -> String {
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        let ms: i64 = i64::try_from(GuestSdkHost::host_now_unix_ms()).unwrap_or(0);
        let dt: DateTime<Utc> = DateTime::from_timestamp_millis(ms).unwrap_or_default();
        dt.format(fmt).to_string()
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    {
        Local::now().format(fmt).to_string()
    }
}

/// Resolves a design scheme identifier string to its canonical [`DesignScheme`] variant without silent fallback.
///
/// # Arguments
///
/// - `&str` - Lowercase or mixed-case scheme name (e.g. `"shadcn"`, `"linear"`, `"cupertino"`).
///
/// # Returns
///
/// - `Option<DesignScheme>` - Matching built-in `euv-ui` scheme, or `None` when unrecognized.
#[must_use]
pub(crate) fn try_resolve_design_scheme_by_name(name: &str) -> Option<DesignScheme> {
    let trimmed: &str = name.trim();
    DesignScheme::all()
        .into_iter()
        .find(|scheme: &DesignScheme| scheme.as_str().eq_ignore_ascii_case(trimmed))
}

/// Formats an actionable validation error enumerating all 17 valid built-in [`DesignScheme`] IDs.
///
/// # Arguments
///
/// - `&str` - Unrecognized design scheme identifier supplied by the caller.
///
/// # Returns
///
/// - `String` - Error message listing every supported design scheme ID.
#[must_use]
pub(crate) fn format_unknown_design_scheme_error(raw: &str) -> String {
    let valid: String = DesignScheme::all()
        .iter()
        .map(|scheme: &DesignScheme| scheme.as_str())
        .collect::<Vec<&str>>()
        .join(", ");
    format!("Unknown design scheme `{raw}`. Valid schemes: {valid}.")
}

/// Resolves a persisted design scheme identifier string to its canonical [`DesignScheme`] variant.
///
/// # Arguments
///
/// - `&str` - Lowercase or mixed-case scheme name (e.g. `"shadcn"`, `"linear"`, `"cupertino"`).
///
/// # Returns
///
/// - `DesignScheme` - Matching built-in `euv-ui` scheme or [`DesignScheme::Shadcn`] fallback.
#[must_use]
pub(crate) fn resolve_design_scheme_by_name(name: &str) -> DesignScheme {
    try_resolve_design_scheme_by_name(name).unwrap_or(DesignScheme::Shadcn)
}

/// Maps a legacy [`WorkspaceCenterView`] enum variant onto its canonical microkernel plugin view ID.
///
/// # Arguments
///
/// - `WorkspaceCenterView` - Legacy center view enum variant.
///
/// # Returns
///
/// - `&'static str` - Canonical plugin view identifier.
#[must_use]
pub(crate) fn view_id_for_center_view(view: WorkspaceCenterView) -> &'static str {
    match view {
        WorkspaceCenterView::Chat => VIEW_ID_CORE_CHAT,
        WorkspaceCenterView::Schedules => VIEW_ID_BUILTIN_SCHEDULES,
        WorkspaceCenterView::Terminal => VIEW_ID_BUILTIN_TERMINAL,
        WorkspaceCenterView::Swarm => VIEW_ID_BUILTIN_SWARM,
        WorkspaceCenterView::Skills => VIEW_ID_BUILTIN_SKILLS,
    }
}

/// Maps a microkernel plugin view identifier back onto its corresponding legacy [`WorkspaceCenterView`], if any.
///
/// # Arguments
///
/// - `&str` - Canonical plugin view identifier.
///
/// # Returns
///
/// - `Option<WorkspaceCenterView>` - Matching legacy center view or `None` for extended/dynamic plugin views.
#[must_use]
pub(crate) fn center_view_for_view_id(view_id: &str) -> Option<WorkspaceCenterView> {
    match view_id {
        VIEW_ID_CORE_CHAT => Some(WorkspaceCenterView::Chat),
        VIEW_ID_BUILTIN_SCHEDULES => Some(WorkspaceCenterView::Schedules),
        VIEW_ID_BUILTIN_TERMINAL => Some(WorkspaceCenterView::Terminal),
        VIEW_ID_BUILTIN_SWARM => Some(WorkspaceCenterView::Swarm),
        VIEW_ID_BUILTIN_SKILLS => Some(WorkspaceCenterView::Skills),
        _ => None,
    }
}

/// Reorders and completes trailing `Tool` messages in `convo` so every `tool_call_id` on the preceding `Assistant` turn has an exact 1:1 matching result.
///
/// # Arguments
///
/// - `&mut Vec<LlmChatMessage>` - Mutable conversation messages ending with resolved tool results.
pub(crate) fn align_trailing_tool_results_to_assistant(convo: &mut Vec<LlmChatMessage>) {
    ProviderStepResponse::ensure_complete_trailing_tool_results(convo);
}

/// Formats a caught thread panic payload into a concise human-readable diagnostic message.
///
/// # Arguments
///
/// - `&(dyn Any + Send)` - Panic payload returned by `catch_unwind`.
///
/// # Returns
///
/// - `String` - Extracted panic message or fallback label when payload is non-string.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn format_panic_payload(payload: &(dyn Any + Send)) -> String {
    if let Some(msg) = payload.downcast_ref::<&str>() {
        (*msg).to_string()
    } else if let Some(msg) = payload.downcast_ref::<String>() {
        msg.clone()
    } else {
        MSG_LLM_UNKNOWN_PANIC.to_string()
    }
}

/// Runs a background LLM worker closure inside `catch_unwind`, converting any unexpected panic into a structured `Err` diagnostic instead of disconnecting the worker channel.
///
/// # Arguments
///
/// - `WorkFn` - Closure executing the LLM turn and returning an [`LlmTurnOutcome`].
///
/// # Returns
///
/// - `LlmTurnOutcome` - Original worker outcome or a structured panic error message.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_guarded_llm_worker<WorkFn>(work: WorkFn) -> LlmTurnOutcome
where
    WorkFn: FnOnce() -> LlmTurnOutcome,
{
    match catch_unwind(AssertUnwindSafe(work)) {
        Ok(outcome) => outcome,
        Err(payload) => {
            let detail: String = format_panic_payload(payload.as_ref());
            Err(t_replace(
                current_ui_locale(),
                I18N_KEY_STATE_MSG_LLM_PANICKED,
                &[(I18N_PH_DETAIL, detail.as_str())],
            ))
        }
    }
}

/// Writes mono 16 kHz signed 16-bit PCM samples into a canonical 44-byte RIFF/WAVE `.wav` file for local open-source STT runners.
///
/// # Arguments
///
/// - `&Path` - Destination `.wav` file path.
/// - `&[i16]` - Mono 16 kHz PCM samples.
///
/// # Returns
///
/// - `io::Result<()>` - Success or filesystem I/O error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_pcm16_mono_16k_wav(path: &Path, samples: &[i16]) -> io::Result<()> {
    let data_bytes: u32 = (samples.len().saturating_mul(2)) as u32;
    let riff_size: u32 = 36u32.saturating_add(data_bytes);
    let sample_rate: u32 = 16_000;
    let byte_rate: u32 = sample_rate * 2;
    let mut header: [u8; 44] = [0u8; 44];
    header[0..4].copy_from_slice(WAV_CHUNK_RIFF);
    header[4..8].copy_from_slice(&riff_size.to_le_bytes());
    header[8..12].copy_from_slice(WAV_FORMAT_WAVE);
    header[12..16].copy_from_slice(WAV_SUBCHUNK_FMT);
    header[16..20].copy_from_slice(&16u32.to_le_bytes());
    header[20..22].copy_from_slice(&1u16.to_le_bytes());
    header[22..24].copy_from_slice(&1u16.to_le_bytes());
    header[24..28].copy_from_slice(&sample_rate.to_le_bytes());
    header[28..32].copy_from_slice(&byte_rate.to_le_bytes());
    header[32..34].copy_from_slice(&2u16.to_le_bytes());
    header[34..36].copy_from_slice(&16u16.to_le_bytes());
    header[36..40].copy_from_slice(WAV_SUBCHUNK_DATA);
    header[40..44].copy_from_slice(&data_bytes.to_le_bytes());
    let mut file: File = File::create(path)?;
    file.write_all(&header)?;
    let mut pcm_bytes: Vec<u8> = Vec::with_capacity(samples.len().saturating_mul(2));
    for &sample in samples.iter() {
        pcm_bytes.extend_from_slice(&sample.to_le_bytes());
    }
    file.write_all(&pcm_bytes)?;
    file.flush()
}

/// Formats byte progress or a named download stage into a concise human-readable caption (e.g. `"42% (28.1 / 67.2 MB)"`).
///
/// # Arguments
///
/// - `u64` - Bytes downloaded so far.
/// - `Option<u64>` - Optional total expected byte length.
/// - `&str` - Optional non-empty stage label (e.g. `"Extracting archive…"`).
///
/// # Returns
///
/// - `String` - Formatted live progress string.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn format_download_progress_label(
    downloaded: u64,
    total: Option<u64>,
    stage: &str,
) -> String {
    if !stage.trim().is_empty() {
        return stage.trim().to_string();
    }
    let done_mb: f64 = (downloaded as f64) / (1024.0 * 1024.0);
    if let Some(tot) = total
        && tot > 0
    {
        let tot_mb: f64 = (tot as f64) / (1024.0 * 1024.0);
        let pct: u64 = downloaded.saturating_mul(100) / tot;
        format!("{pct}% ({done_mb:.1} / {tot_mb:.1} MB)")
    } else {
        format!("{done_mb:.1} MB")
    }
}

/// Classifies whether `user_home` sits in an uninstall-proof persistent storage location for `platform`.
///
/// # Arguments
///
/// - `Option<&Path>` - Active user home root directory (`None` in isolated headless sessions).
/// - `DevicePlatform` - Host device platform classification.
///
/// # Returns
///
/// - `bool` - `true` when user configs and downloads survive app uninstall and reinstall.
#[must_use]
pub(crate) fn is_persistent_home_uninstall_proof(
    user_home: Option<&Path>,
    platform: DevicePlatform,
) -> bool {
    let Some(home) = user_home else {
        return false;
    };
    let home_str: String = home.to_string_lossy().into_owned();
    if home_str.trim().is_empty() {
        return false;
    }
    if !platform.is_mobile() && !PlatformKind::current().is_mobile() {
        return true;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(raw_app_files) = env::var(ENV_VAR_EUV_AGENT_APP_FILES_DIR)
        && !raw_app_files.trim().is_empty()
    {
        let app_files_path: PathBuf = PathBuf::from(raw_app_files.trim());
        if home == app_files_path || home.starts_with(&app_files_path) {
            return false;
        }
    }
    for prefix in ANDROID_SANDBOX_PATH_PREFIXES.iter() {
        if home_str.starts_with(prefix) {
            return false;
        }
    }
    !home_str.contains(ANDROID_SANDBOX_PATH_MARKER)
}

/// Resolves a user-entered workspace path string against `current_root`, expanding leading `~` to the user's home directory on native targets.
///
/// # Arguments
///
/// - `&Path` - Currently active workspace root directory.
/// - `&str` - Raw user-supplied directory path (absolute, relative, `..`, or `~/...`).
///
/// # Returns
///
/// - `PathBuf` - Expanded candidate filesystem path ready for validation.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_candidate_workspace_path(current_root: &Path, raw_input: &str) -> PathBuf {
    let trimmed: &str = raw_input.trim();
    #[cfg(not(target_arch = "wasm32"))]
    if (trimmed == "~" || trimmed.starts_with("~/") || trimmed.starts_with("~\\"))
        && let Some(home) = AgentConfigStore::resolve_persistent_home_dir()
    {
        if trimmed == "~" {
            return home;
        }
        return home.join(&trimmed[2..]);
    }
    let candidate: PathBuf = PathBuf::from(trimmed);
    if candidate.is_absolute() {
        candidate
    } else {
        current_root.join(candidate)
    }
}

/// Resolves the sibling `workspaces.json` persistence path adjacent to `client_config_path`.
///
/// # Arguments
///
/// - `&Path` - Active client `config.json` path.
///
/// # Returns
///
/// - `PathBuf` - Sibling `workspaces.json` path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_recent_workspaces_path(client_config_path: &Path) -> PathBuf {
    client_config_path
        .parent()
        .filter(|p: &&Path| !p.as_os_str().is_empty())
        .map(|parent: &Path| parent.join(WORKSPACES_FILE_NAME))
        .unwrap_or_else(|| PathBuf::from(WORKSPACES_FILE_NAME))
}

/// Loads persisted recent workspace paths from `workspaces.json`, ensuring `active_ws` sits at index 0 and deduplicating up to [`MAX_RECENT_WORKSPACES`].
///
/// # Arguments
///
/// - `&Path` - Active client `config.json` path.
/// - `&str` - Currently active workspace root string.
///
/// # Returns
///
/// - `Vec<String>` - Ordered deduplicated recent workspace paths.
#[must_use]
pub(crate) fn load_recent_workspaces(client_config_path: &Path, active_ws: &str) -> Vec<String> {
    let mut list: Vec<String> = Vec::new();
    let trimmed_active: &str = active_ws.trim();
    if !trimmed_active.is_empty() {
        list.push(trimmed_active.to_string());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path: PathBuf = resolve_recent_workspaces_path(client_config_path);
        if let Ok(raw) = fs::read_to_string(&path)
            && let Ok(saved) = from_str::<Vec<String>>(&raw)
        {
            for item in saved.into_iter() {
                let clean: String = item.trim().to_string();
                if !clean.is_empty() && !list.iter().any(|existing: &String| existing == &clean) {
                    list.push(clean);
                }
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _: &Path = client_config_path;
    }
    list.truncate(MAX_RECENT_WORKSPACES);
    list
}

/// Atomically persists the recent workspace directory history list alongside `client_config_path`.
///
/// # Arguments
///
/// - `&Path` - Active client `config.json` path.
/// - `&[String]` - Ordered recent workspace paths to persist.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save_recent_workspaces(client_config_path: &Path, recent: &[String]) {
    let path: PathBuf = resolve_recent_workspaces_path(client_config_path);
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        let _: Result<(), io::Error> = fs::create_dir_all(parent);
    }
    if let Ok(json_text) = to_string_pretty(&recent) {
        let _: Result<(), String> =
            AgentConfigStore::write_file_atomically(&path, json_text.as_bytes(), None, true);
    }
}

/// Formats an elapsed duration in whole seconds into a concise sidebar badge string (`0s`, `12s`, `1m 05s`, `1h 02m`).
///
/// # Arguments
///
/// - `u64` - Elapsed duration in whole seconds.
///
/// # Returns
///
/// - `String` - Compact formatted duration string.
#[must_use]
pub(crate) fn format_elapsed_compact(secs: u64) -> String {
    if secs < 60 {
        format!("{secs}s")
    } else if secs < 3600 {
        let mins: u64 = secs / 60;
        let rem_secs: u64 = secs % 60;
        format!("{mins}m {rem_secs:02}s")
    } else {
        let hours: u64 = secs / 3600;
        let rem_mins: u64 = (secs % 3600) / 60;
        format!("{hours}h {rem_mins:02}m")
    }
}

/// Builds a strictly alternating protocol-level [`LlmChatMessage`] history from UI chat messages, omitting empty assistant turns, slash commands, and local `Agent Client` UI notices so `AnthropicMessages` never sees consecutive assistant roles.
///
/// # Arguments
///
/// - `&[ChatMessageData]` - Persisted UI chat messages for the target conversation thread.
/// - `&str` - Fallback user instruction appended when the filtered history is empty or ends on an assistant turn.
///
/// # Returns
///
/// - `Vec<LlmChatMessage>` - Clean, strictly alternating protocol message list ready for upstream LLM dispatch.
#[must_use]
pub(crate) fn build_llm_history_from_messages(
    messages: &[ChatMessageData],
    fallback_prompt: &str,
) -> Vec<LlmChatMessage> {
    let mut llm_history: Vec<LlmChatMessage> = Vec::with_capacity(messages.len().saturating_add(1));
    for msg in messages.iter() {
        let trimmed: &str = msg.get_content().trim();
        let has_attachments: bool = !msg.get_attachments().is_empty();
        if trimmed.is_empty() && !has_attachments {
            continue;
        }
        let next_pair: Option<(LlmMessageRole, String)> = match msg.get_role() {
            ChatRole::User => {
                if trimmed.starts_with('/') {
                    None
                } else if trimmed.is_empty() && has_attachments {
                    let names: String = msg
                        .get_attachments()
                        .iter()
                        .map(|a: &ChatAttachment| a.get_name().as_str())
                        .collect::<Vec<&str>>()
                        .join(", ");
                    Some((LlmMessageRole::User, format!("[Attached files: {names}]")))
                } else {
                    Some((LlmMessageRole::User, msg.get_content().clone()))
                }
            }
            ChatRole::Assistant => {
                let is_client_banner: bool = msg.get_author().as_str() == CHAT_AUTHOR_CLIENT
                    && !trimmed.contains(COMPACT_HEADER_MARKER);
                if is_client_banner {
                    None
                } else if llm_history.is_empty() {
                    Some((LlmMessageRole::User, msg.get_content().clone()))
                } else {
                    Some((LlmMessageRole::Assistant, msg.get_content().clone()))
                }
            }
            ChatRole::System => None,
        };
        if let Some((role, content)) = next_pair {
            if let Some(last) = llm_history.last_mut()
                && last.get_role() == role
            {
                let merged: String = format!("{}\n\n{content}", last.get_content());
                let _: &mut LlmChatMessage = last.set_content(merged);
            } else {
                llm_history.push(LlmChatMessage::new(role, content));
            }
        }
    }
    if (llm_history.is_empty()
        || llm_history
            .last()
            .is_some_and(|m: &LlmChatMessage| m.get_role() != LlmMessageRole::User))
        && !fallback_prompt.trim().is_empty()
    {
        llm_history.push(LlmChatMessage::new(
            LlmMessageRole::User,
            fallback_prompt.to_string(),
        ));
    }
    llm_history
}

/// Inserts or updates a single [`AgentCallRecord`] by ID inside `records`, preserving any existing non-empty `message_id`.
///
/// # Arguments
///
/// - `&mut Vec<AgentCallRecord>` - Target call record list to mutate in place.
/// - `AgentCallRecord` - Incoming live or completed call record.
pub(crate) fn upsert_call_record_in_vec(
    records: &mut Vec<AgentCallRecord>,
    record: AgentCallRecord,
) {
    if let Some(existing) = records
        .iter_mut()
        .find(|item: &&mut AgentCallRecord| item.get_id() == record.get_id())
    {
        let keep_msg_id: String = if record.get_message_id().is_empty() {
            existing.get_message_id().clone()
        } else {
            record.get_message_id().clone()
        };
        *existing = record;
        let _: &mut AgentCallRecord = existing.set_message_id(keep_msg_id);
    } else {
        records.push(record);
    }
}

/// Resolves the sibling `threads.json` persistence path adjacent to `client_config_path`.
///
/// # Arguments
///
/// - `&Path` - Active client `config.json` path.
///
/// # Returns
///
/// - `PathBuf` - Sibling `threads.json` path.
#[must_use]
pub(crate) fn resolve_threads_store_path(client_config_path: &Path) -> PathBuf {
    client_config_path
        .parent()
        .filter(|p: &&Path| !p.as_os_str().is_empty())
        .map(|parent: &Path| parent.join(THREADS_FILE_NAME))
        .unwrap_or_else(|| PathBuf::from(THREADS_FILE_NAME))
}

/// Resolves the persistent JSON file path for paired remote PCs (`~/.euv-agent/paired_pcs.json` or isolated session folder).
///
/// # Arguments
///
/// - `&Path` - Active client configuration file path (`config.json`).
///
/// # Returns
///
/// - `PathBuf` - Sibling `paired_pcs.json` store path.
#[must_use]
pub(crate) fn resolve_paired_pcs_store_path(client_config_path: &Path) -> PathBuf {
    client_config_path
        .parent()
        .filter(|p: &&Path| !p.as_os_str().is_empty())
        .map(|parent: &Path| parent.join(PAIRED_PCS_STORE_FILE_NAME))
        .unwrap_or_else(|| PathBuf::from(PAIRED_PCS_STORE_FILE_NAME))
}

/// Resolves the persistent JSON file path for cold-start task and terminal recovery checkpoints (`cold_start_recovery.json`).
///
/// # Arguments
///
/// - `&Path` - Active client configuration file path (`config.json`).
///
/// # Returns
///
/// - `PathBuf` - Sibling `cold_start_recovery.json` checkpoint path.
#[must_use]
pub(crate) fn resolve_cold_start_recovery_path(client_config_path: &Path) -> PathBuf {
    client_config_path
        .parent()
        .filter(|p: &&Path| !p.as_os_str().is_empty())
        .map(|parent: &Path| parent.join(COLD_START_RECOVERY_FILE_NAME))
        .unwrap_or_else(ColdStartRecoveryBundle::default_path)
}

/// Normalizes a configured bridge bind address so PC QR pairing listens on a LAN-reachable wildcard interface when `127.0.0.1` or empty is supplied.
///
/// # Arguments
///
/// - `&str` - Raw bind address input string.
///
/// # Returns
///
/// - `String` - Normalized TCP bind address suitable for LAN mobile pairing.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn normalize_lan_bridge_bind_addr(raw: &str) -> String {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return PC_BRIDGE_DEFAULT_LAN_BIND.to_string();
    }
    if let Some(port_part) = trimmed.strip_prefix(PC_BRIDGE_LOOPBACK_PREFIX) {
        return format!("{PC_BRIDGE_WILDCARD_PREFIX}{port_part}");
    }
    if let Some(port_part) = trimmed.strip_prefix(PC_BRIDGE_LOCALHOST_PREFIX) {
        return format!("{PC_BRIDGE_WILDCARD_PREFIX}{port_part}");
    }
    trimmed.to_string()
}

/// Builds a verified [`PairedPcProfile`] combining a scanned [`PeerPairingPayload`] with the PC's live [`RemotePairClaimResponse`].
///
/// # Arguments
///
/// - `&PeerPairingPayload` - Decoded pairing payload from QR scan or pasted URI.
/// - `&RemotePairClaimResponse` - Verified identity returned by `POST /api/v1/pair/claim`.
///
/// # Returns
///
/// - `PairedPcProfile` - Ready-to-persist paired PC profile marked online.
#[must_use]
pub(crate) fn build_paired_pc_profile_from_claim(
    payload: &PeerPairingPayload,
    claim: &RemotePairClaimResponse,
) -> PairedPcProfile {
    let now_secs: u64 = current_epoch_secs();
    let resolved_id: String = if !claim.get_device_id().trim().is_empty() {
        claim.get_device_id().trim().to_string()
    } else if !payload.get_device_id().trim().is_empty() {
        payload.get_device_id().trim().to_string()
    } else {
        format!("{DEFAULT_PAIRED_PC_ID_PREFIX}{now_secs}")
    };
    let resolved_name: String = if !claim.get_device_name().trim().is_empty() {
        claim.get_device_name().trim().to_string()
    } else if !payload.get_device_name().trim().is_empty() {
        payload.get_device_name().trim().to_string()
    } else {
        DEFAULT_PAIRED_PC_NAME.to_string()
    };
    let resolved_ws: String = if !claim.get_workspace_name().trim().is_empty() {
        claim.get_workspace_name().trim().to_string()
    } else {
        payload.get_workspace_name().trim().to_string()
    };
    let mut profile: PairedPcProfile = PairedPcProfile::new(
        resolved_id,
        resolved_name,
        payload.get_endpoint_url().trim().to_string(),
        payload.get_token().trim().to_string(),
        resolved_ws,
        claim.get_active_model_label().trim().to_string(),
    );
    let _: &mut PairedPcProfile = profile
        .set_paired_at_epoch_secs(now_secs)
        .set_last_seen_epoch_secs(now_secs)
        .set_online(true);
    profile
}

/// Maps a [`ChatRole`] enum variant onto its canonical wire string token.
///
/// # Arguments
///
/// - `ChatRole` - Chat participant role.
///
/// # Returns
///
/// - `&'static str` - Canonical lowercase role string (`"user"`, `"assistant"`, or `"system"`).
#[must_use]
fn chat_role_to_str(role: ChatRole) -> &'static str {
    match role {
        ChatRole::User => MSG_ROLE_USER,
        ChatRole::Assistant => MSG_ROLE_ASSISTANT,
        ChatRole::System => MSG_ROLE_SYSTEM,
    }
}

/// Parses a persisted chat role string back into [`ChatRole`], defaulting safely to [`ChatRole::Assistant`].
///
/// # Arguments
///
/// - `&str` - Serialized role string.
///
/// # Returns
///
/// - `ChatRole` - Parsed participant role.
#[must_use]
fn chat_role_from_str(raw: &str) -> ChatRole {
    if raw.eq_ignore_ascii_case(MSG_ROLE_USER) {
        ChatRole::User
    } else if raw.eq_ignore_ascii_case(MSG_ROLE_SYSTEM) {
        ChatRole::System
    } else {
        ChatRole::Assistant
    }
}

/// Maps a [`ChatToolStatus`] enum variant onto its canonical wire string token.
///
/// # Arguments
///
/// - `ChatToolStatus` - Chat tool pill execution status.
///
/// # Returns
///
/// - `&'static str` - Canonical lowercase status string.
#[must_use]
fn chat_tool_status_to_str(status: ChatToolStatus) -> &'static str {
    match status {
        ChatToolStatus::Pending => TVAL_TOOL_PENDING,
        ChatToolStatus::Running => TVAL_TOOL_RUNNING,
        ChatToolStatus::Succeeded => TVAL_TOOL_SUCCEEDED,
        ChatToolStatus::Failed => TVAL_TOOL_FAILED,
    }
}

/// Parses a persisted chat tool status string back into [`ChatToolStatus`].
///
/// # Arguments
///
/// - `&str` - Serialized status string.
///
/// # Returns
///
/// - `ChatToolStatus` - Parsed tool pill status.
#[must_use]
fn chat_tool_status_from_str(raw: &str) -> ChatToolStatus {
    if raw.eq_ignore_ascii_case(TVAL_TOOL_RUNNING) {
        ChatToolStatus::Running
    } else if raw.eq_ignore_ascii_case(TVAL_TOOL_SUCCEEDED) {
        ChatToolStatus::Succeeded
    } else if raw.eq_ignore_ascii_case(TVAL_TOOL_FAILED) {
        ChatToolStatus::Failed
    } else {
        ChatToolStatus::Pending
    }
}

/// Serializes a single [`ChatMessageData`] record into a forward-compatible JSON [`Value`].
///
/// # Arguments
///
/// - `&ChatMessageData` - Chat message to encode.
///
/// # Returns
///
/// - `Value` - Structured JSON object preserving all message fields.
#[must_use]
pub(crate) fn chat_message_to_json_value(msg: &ChatMessageData) -> Value {
    let citations: Vec<Value> = msg
        .get_citations()
        .iter()
        .map(|cit: &CitationSource| {
            json!({
                TKEY_INDEX: cit.get_index(),
                TKEY_TITLE: cit.get_title(),
                JKEY_URL: cit.get_url(),
                TKEY_SNIPPET: cit.get_snippet(),
            })
        })
        .collect();
    let attachments: Vec<Value> = msg
        .get_attachments()
        .iter()
        .map(|att: &ChatAttachment| {
            json!({
                JKEY_NAME: att.get_name(),
                TKEY_MIME: att.get_mime(),
                TKEY_SIZE_LABEL: att.get_size_label(),
            })
        })
        .collect();
    let tool_calls: Vec<Value> = msg
        .get_tool_calls()
        .iter()
        .map(|tc: &ChatToolCall| {
            json!({
                JKEY_ID: tc.get_id(),
                JKEY_NAME: tc.get_name(),
                TKEY_SUMMARY: tc.get_summary(),
                TKEY_STATUS: chat_tool_status_to_str(tc.get_status()),
            })
        })
        .collect();
    json!({
        JKEY_ID: msg.get_id(),
        JKEY_ROLE: chat_role_to_str(msg.get_role()),
        TKEY_AUTHOR: msg.get_author(),
        TKEY_TIMESTAMP: msg.get_timestamp(),
        TKEY_CONTENT: msg.get_content(),
        TKEY_TOKEN_USAGE: msg.get_token_usage(),
        TKEY_CITATIONS: citations,
        TKEY_ATTACHMENTS: attachments,
        TKEY_TOOL_CALLS: tool_calls,
    })
}

/// Deserializes a single [`ChatMessageData`] record from a JSON [`Value`], applying safe defaults for missing optional fields.
///
/// # Arguments
///
/// - `&Value` - JSON object representing a persisted chat message.
///
/// # Returns
///
/// - `Option<ChatMessageData>` - Reconstructed chat message with `is_streaming == false`, or `None` if `val` is not an object.
#[must_use]
pub(crate) fn chat_message_from_json_value(val: &Value) -> Option<ChatMessageData> {
    let obj: &Map<String, Value> = val.as_object()?;
    let id: String = obj
        .get(JKEY_ID)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("")
        .to_string();
    let role: ChatRole = obj
        .get(JKEY_ROLE)
        .and_then(|v: &Value| v.as_str())
        .map(chat_role_from_str)
        .unwrap_or(ChatRole::Assistant);
    let author: String = obj
        .get(TKEY_AUTHOR)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("")
        .to_string();
    let timestamp: String = obj
        .get(TKEY_TIMESTAMP)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("")
        .to_string();
    let content: String = obj
        .get(TKEY_CONTENT)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("")
        .to_string();
    let token_usage: String = obj
        .get(TKEY_TOKEN_USAGE)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut citations: Vec<CitationSource> = Vec::new();
    if let Some(arr) = obj.get(TKEY_CITATIONS).and_then(|v: &Value| v.as_array()) {
        for item in arr.iter() {
            if let Some(c_obj) = item.as_object() {
                let idx: usize = c_obj
                    .get(TKEY_INDEX)
                    .and_then(|v: &Value| v.as_u64())
                    .unwrap_or(0) as usize;
                let title: String = c_obj
                    .get(TKEY_TITLE)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let url: String = c_obj
                    .get(JKEY_URL)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let snippet: String = c_obj
                    .get(TKEY_SNIPPET)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("")
                    .to_string();
                citations.push(CitationSource::new(idx, title, url, snippet));
            }
        }
    }
    let mut attachments: Vec<ChatAttachment> = Vec::new();
    if let Some(arr) = obj.get(TKEY_ATTACHMENTS).and_then(|v: &Value| v.as_array()) {
        for item in arr.iter() {
            if let Some(a_obj) = item.as_object() {
                let name: String = a_obj
                    .get(JKEY_NAME)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let mime: String = a_obj
                    .get(TKEY_MIME)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let size_label: String = a_obj
                    .get(TKEY_SIZE_LABEL)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("")
                    .to_string();
                attachments.push(ChatAttachment::new(name, mime, size_label));
            }
        }
    }
    let mut tool_calls: Vec<ChatToolCall> = Vec::new();
    if let Some(arr) = obj.get(TKEY_TOOL_CALLS).and_then(|v: &Value| v.as_array()) {
        for item in arr.iter() {
            if let Some(t_obj) = item.as_object() {
                let tc_id: String = t_obj
                    .get(JKEY_ID)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let tc_name: String = t_obj
                    .get(JKEY_NAME)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let tc_summary: String = t_obj
                    .get(TKEY_SUMMARY)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let tc_status: ChatToolStatus = t_obj
                    .get(TKEY_STATUS)
                    .and_then(|v: &Value| v.as_str())
                    .map(chat_tool_status_from_str)
                    .unwrap_or(ChatToolStatus::Pending);
                tool_calls.push(ChatToolCall::new(tc_id, tc_name, tc_summary, tc_status));
            }
        }
    }
    let mut msg: ChatMessageData = ChatMessageData::new(id, role, author, timestamp, content);
    let _: &mut ChatMessageData = msg
        .set_is_streaming(false)
        .set_token_usage(token_usage)
        .set_citations(citations)
        .set_attachments(attachments)
        .set_tool_calls(tool_calls);
    Some(msg)
}

/// Truncates oversized persisted tool-call text fields on a valid UTF-8 boundary so `threads.json` never bloats into multi-megabyte UI stalls.
///
/// # Arguments
///
/// - `&str` - Original tool-call input or output text.
/// - `usize` - Maximum allowed UTF-8 byte budget before appending an ellipsis suffix.
///
/// # Returns
///
/// - `String` - Bounded UTF-8 string safe for compact persistence.
#[must_use]
fn truncate_persisted_call_text(raw: &str, max_bytes: usize) -> String {
    if raw.len() <= max_bytes {
        return raw.to_string();
    }
    let mut end: usize = max_bytes.min(raw.len());
    while end > 0 && !raw.is_char_boundary(end) {
        end -= 1;
    }
    let mut out: String = String::with_capacity(end + 3);
    out.push_str(&raw[..end]);
    out.push_str("...");
    out
}

/// Returns bounded call records suitable for fast `threads.json` persistence without multi-megabyte raw tool dumps, borrowing the original slice without cloning whenever every record already fits within the persistence byte cap.
///
/// # Arguments
///
/// - `&'a [AgentCallRecord]` - Thread call history records.
///
/// # Returns
///
/// - `Cow<'a, [AgentCallRecord]>` - Borrowed original slice or persistence-bounded owned copies.
#[must_use]
fn sanitize_persisted_call_records<'a>(
    records: &'a [AgentCallRecord],
) -> Cow<'a, [AgentCallRecord]> {
    let needs_truncation: bool = records.iter().any(|rec: &AgentCallRecord| {
        rec.get_arguments_json().len() > PERSISTED_CALL_TEXT_MAX_BYTES
            || rec.get_output_text().len() > PERSISTED_CALL_TEXT_MAX_BYTES
    });
    if !needs_truncation {
        return Cow::Borrowed(records);
    }
    let bounded_vec: Vec<AgentCallRecord> = records
        .iter()
        .map(|rec: &AgentCallRecord| {
            let mut bounded: AgentCallRecord = rec.clone();
            if bounded.get_arguments_json().len() > PERSISTED_CALL_TEXT_MAX_BYTES {
                let next_in: String = truncate_persisted_call_text(
                    bounded.get_arguments_json(),
                    PERSISTED_CALL_TEXT_MAX_BYTES,
                );
                let _: &mut AgentCallRecord = bounded.set_arguments_json(next_in);
            }
            if bounded.get_output_text().len() > PERSISTED_CALL_TEXT_MAX_BYTES {
                let next_out: String = truncate_persisted_call_text(
                    bounded.get_output_text(),
                    PERSISTED_CALL_TEXT_MAX_BYTES,
                );
                let _: &mut AgentCallRecord = bounded.set_output_text(next_out);
            }
            bounded
        })
        .collect();
    Cow::Owned(bounded_vec)
}

/// Appends a quoted JSON property key followed by `:` directly into `out`.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination UTF-8 JSON byte buffer.
/// - `bool` - Whether a preceding field already exists and requires a leading comma.
/// - `&str` - JSON property key.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on write success or serialization error.
fn write_json_key_prefix(out: &mut Vec<u8>, needs_comma: bool, key: &str) -> Result<(), String> {
    if needs_comma {
        out.push(b',');
    }
    to_writer(&mut *out, key).map_err(|err: Error| err.to_string())?;
    out.push(b':');
    Ok(())
}

/// Streams a single [`ChatMessageData`] JSON object directly into `out` without intermediate [`Value`] heap allocations.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination UTF-8 JSON byte buffer.
/// - `&ChatMessageData` - Chat message to encode.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on encode success or serialization error.
fn write_chat_message_json(out: &mut Vec<u8>, msg: &ChatMessageData) -> Result<(), String> {
    out.push(b'{');
    write_json_key_prefix(out, false, JKEY_ID)?;
    to_writer(&mut *out, msg.get_id()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, JKEY_ROLE)?;
    to_writer(&mut *out, chat_role_to_str(msg.get_role())).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_AUTHOR)?;
    to_writer(&mut *out, msg.get_author()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_TIMESTAMP)?;
    to_writer(&mut *out, msg.get_timestamp()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_CONTENT)?;
    to_writer(&mut *out, msg.get_content()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_TOKEN_USAGE)?;
    to_writer(&mut *out, msg.get_token_usage()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_CITATIONS)?;
    out.push(b'[');
    for (idx, cit) in msg.get_citations().iter().enumerate() {
        if idx > 0 {
            out.push(b',');
        }
        out.push(b'{');
        write_json_key_prefix(out, false, TKEY_INDEX)?;
        to_writer(&mut *out, &cit.get_index()).map_err(|err: Error| err.to_string())?;
        write_json_key_prefix(out, true, TKEY_TITLE)?;
        to_writer(&mut *out, cit.get_title()).map_err(|err: Error| err.to_string())?;
        write_json_key_prefix(out, true, JKEY_URL)?;
        to_writer(&mut *out, cit.get_url()).map_err(|err: Error| err.to_string())?;
        write_json_key_prefix(out, true, TKEY_SNIPPET)?;
        to_writer(&mut *out, cit.get_snippet()).map_err(|err: Error| err.to_string())?;
        out.push(b'}');
    }
    out.push(b']');
    write_json_key_prefix(out, true, TKEY_ATTACHMENTS)?;
    out.push(b'[');
    for (idx, att) in msg.get_attachments().iter().enumerate() {
        if idx > 0 {
            out.push(b',');
        }
        out.push(b'{');
        write_json_key_prefix(out, false, JKEY_NAME)?;
        to_writer(&mut *out, att.get_name()).map_err(|err: Error| err.to_string())?;
        write_json_key_prefix(out, true, TKEY_MIME)?;
        to_writer(&mut *out, att.get_mime()).map_err(|err: Error| err.to_string())?;
        write_json_key_prefix(out, true, TKEY_SIZE_LABEL)?;
        to_writer(&mut *out, att.get_size_label()).map_err(|err: Error| err.to_string())?;
        out.push(b'}');
    }
    out.push(b']');
    write_json_key_prefix(out, true, TKEY_TOOL_CALLS)?;
    out.push(b'[');
    for (idx, tc) in msg.get_tool_calls().iter().enumerate() {
        if idx > 0 {
            out.push(b',');
        }
        out.push(b'{');
        write_json_key_prefix(out, false, JKEY_ID)?;
        to_writer(&mut *out, tc.get_id()).map_err(|err: Error| err.to_string())?;
        write_json_key_prefix(out, true, JKEY_NAME)?;
        to_writer(&mut *out, tc.get_name()).map_err(|err: Error| err.to_string())?;
        write_json_key_prefix(out, true, TKEY_SUMMARY)?;
        to_writer(&mut *out, tc.get_summary()).map_err(|err: Error| err.to_string())?;
        write_json_key_prefix(out, true, TKEY_STATUS)?;
        to_writer(&mut *out, chat_tool_status_to_str(tc.get_status()))
            .map_err(|err: Error| err.to_string())?;
        out.push(b'}');
    }
    out.extend_from_slice(b"]}");
    Ok(())
}

/// Streams an [`AgentConversationThread`] directly into `out` as JSON without intermediate [`Value`] tree allocations.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination UTF-8 JSON byte buffer.
/// - `&AgentConversationThread` - Conversation thread to encode.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on encode success or serialization error.
fn write_thread_json(out: &mut Vec<u8>, thread: &AgentConversationThread) -> Result<(), String> {
    let AgentConversationThread {
        permission_mode,
        chat_execution_mode,
        composer_draft,
        prompt_snapshot,
        ..
    } = thread;
    let persisted_calls: Cow<'_, [AgentCallRecord]> =
        sanitize_persisted_call_records(thread.get_call_records());
    out.push(b'{');
    write_json_key_prefix(out, false, JKEY_ID)?;
    to_writer(&mut *out, thread.get_id()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_TITLE)?;
    to_writer(&mut *out, thread.get_title()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_CREATED_AT)?;
    to_writer(&mut *out, thread.get_created_at()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_UPDATED_AT)?;
    to_writer(&mut *out, thread.get_updated_at()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_MESSAGES)?;
    out.push(b'[');
    for (idx, msg) in thread.get_messages().iter().enumerate() {
        if idx > 0 {
            out.push(b',');
        }
        write_chat_message_json(out, msg)?;
    }
    out.push(b']');
    write_json_key_prefix(out, true, TKEY_DYNAMIC_BLOCKS)?;
    to_writer(&mut *out, thread.get_dynamic_blocks()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_MESSAGE_BLOCKS)?;
    to_writer(&mut *out, thread.get_message_blocks()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_MESSAGE_REASONINGS)?;
    to_writer(&mut *out, thread.get_message_reasonings()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_MESSAGE_TIMELINES)?;
    to_writer(&mut *out, thread.get_message_timelines()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_CALL_RECORDS)?;
    to_writer(&mut *out, persisted_calls.as_ref()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_TASK_CHARTER)?;
    to_writer(&mut *out, thread.get_task_charter()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_COORDINATION_METRICS)?;
    to_writer(&mut *out, thread.get_coordination_metrics())
        .map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_LAST_RUN_STATUS)?;
    to_writer(&mut *out, &thread.get_last_run_status()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_LAST_RUN_DURATION_SECS)?;
    to_writer(&mut *out, &thread.get_last_run_duration_secs())
        .map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_QUEUED_PROMPTS)?;
    to_writer(&mut *out, thread.get_queued_prompts()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_EXECUTION_TARGET)?;
    to_writer(&mut *out, thread.get_execution_target()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_PERMISSION_MODE)?;
    to_writer(&mut *out, permission_mode).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_CHAT_EXECUTION_MODE)?;
    to_writer(&mut *out, chat_execution_mode).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_COMPOSER_DRAFT)?;
    to_writer(&mut *out, composer_draft).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_WORKSPACE_PATH)?;
    to_writer(&mut *out, thread.try_get_workspace_path()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_MODEL_PROFILE_ID)?;
    to_writer(&mut *out, thread.try_get_model_profile_id())
        .map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_OUTPUT_LEVEL)?;
    to_writer(&mut *out, &thread.try_get_output_level()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_PROMPT_SNAPSHOT)?;
    to_writer(&mut *out, prompt_snapshot).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_PARENT_THREAD_ID)?;
    to_writer(&mut *out, thread.try_get_parent_thread_id())
        .map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_SUBAGENT_TASK_ID)?;
    to_writer(&mut *out, thread.try_get_subagent_task_id())
        .map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(out, true, TKEY_SUBAGENT_NAME)?;
    to_writer(&mut *out, thread.try_get_subagent_name()).map_err(|err: Error| err.to_string())?;
    out.push(b'}');
    Ok(())
}

/// Deserializes a single [`AgentConversationThread`] from an owned JSON [`Value`] using direct `from_value` moves without re-serializing fields back to strings.
///
/// # Arguments
///
/// - `Value` - Owned JSON object representing a persisted conversation thread.
///
/// # Returns
///
/// - `Option<AgentConversationThread>` - Reconstructed thread or `None` when `val` is not an object.
#[must_use]
fn thread_from_json_value(val: Value) -> Option<AgentConversationThread> {
    let Value::Object(mut obj) = val else {
        return None;
    };
    let id: String = obj
        .remove(JKEY_ID)
        .and_then(|v: Value| match v {
            Value::String(s) => Some(s),
            _ => None,
        })
        .unwrap_or_default();
    let title: String = obj
        .remove(TKEY_TITLE)
        .and_then(|v: Value| match v {
            Value::String(s) => Some(s),
            _ => None,
        })
        .unwrap_or_else(|| DEFAULT_THREAD_TITLE.to_string());
    let updated_at: String = obj
        .remove(TKEY_UPDATED_AT)
        .and_then(|v: Value| match v {
            Value::String(s) => Some(s),
            _ => None,
        })
        .unwrap_or_default();
    let created_at: String = obj
        .remove(TKEY_CREATED_AT)
        .and_then(|v: Value| match v {
            Value::String(s) if !s.is_empty() => Some(s),
            _ => None,
        })
        .unwrap_or_else(|| updated_at.clone());
    let mut messages: Vec<ChatMessageData> = Vec::new();
    if let Some(Value::Array(arr)) = obj.remove(TKEY_MESSAGES) {
        messages.reserve(arr.len());
        for item in arr.iter() {
            if let Some(parsed) = chat_message_from_json_value(item) {
                messages.push(parsed);
            }
        }
    }
    let dynamic_blocks: Vec<DynamicUiBlock> = obj
        .remove(TKEY_DYNAMIC_BLOCKS)
        .and_then(|v: Value| from_value::<Vec<DynamicUiBlock>>(v).ok())
        .unwrap_or_default();
    let message_blocks: BTreeMap<String, Vec<DynamicUiBlock>> = obj
        .remove(TKEY_MESSAGE_BLOCKS)
        .and_then(|v: Value| from_value::<BTreeMap<String, Vec<DynamicUiBlock>>>(v).ok())
        .unwrap_or_default();
    let message_reasonings: BTreeMap<String, String> = obj
        .remove(TKEY_MESSAGE_REASONINGS)
        .and_then(|v: Value| from_value::<BTreeMap<String, String>>(v).ok())
        .unwrap_or_default();
    let message_timelines: BTreeMap<String, Vec<ChatTimelineSegment>> = obj
        .remove(TKEY_MESSAGE_TIMELINES)
        .and_then(|v: Value| from_value::<BTreeMap<String, Vec<ChatTimelineSegment>>>(v).ok())
        .unwrap_or_default();
    let call_records: Vec<AgentCallRecord> = obj
        .remove(TKEY_CALL_RECORDS)
        .and_then(|v: Value| from_value::<Vec<AgentCallRecord>>(v).ok())
        .unwrap_or_default();
    let task_charter: TaskCharter = obj
        .remove(TKEY_TASK_CHARTER)
        .and_then(|v: Value| from_value::<TaskCharter>(v).ok())
        .unwrap_or_default();
    let coordination_metrics: CoordinationMetrics = obj
        .remove(TKEY_COORDINATION_METRICS)
        .and_then(|v: Value| from_value::<CoordinationMetrics>(v).ok())
        .unwrap_or_default();
    let last_run_status: ThreadRunStatus = obj
        .remove(TKEY_LAST_RUN_STATUS)
        .and_then(|v: Value| from_value::<ThreadRunStatus>(v).ok())
        .unwrap_or_default();
    let last_run_duration_secs: u64 = obj
        .remove(TKEY_LAST_RUN_DURATION_SECS)
        .and_then(|v: Value| v.as_u64())
        .unwrap_or(0);
    let queued_prompts: Vec<String> = obj
        .remove(TKEY_QUEUED_PROMPTS)
        .and_then(|v: Value| from_value::<Vec<String>>(v).ok())
        .unwrap_or_default();
    let execution_target: ThreadExecutionTarget = obj
        .remove(TKEY_EXECUTION_TARGET)
        .and_then(|v: Value| from_value::<ThreadExecutionTarget>(v).ok())
        .unwrap_or_default();
    let permission_mode: Option<PermissionMode> = obj
        .remove(TKEY_PERMISSION_MODE)
        .and_then(|v: Value| from_value::<Option<PermissionMode>>(v).ok())
        .flatten();
    let chat_execution_mode: ChatExecutionMode = obj
        .remove(TKEY_CHAT_EXECUTION_MODE)
        .and_then(|v: Value| from_value::<ChatExecutionMode>(v).ok())
        .unwrap_or_default();
    let composer_draft: String = obj
        .remove(TKEY_COMPOSER_DRAFT)
        .and_then(|v: Value| match v {
            Value::String(s) => Some(s),
            _ => None,
        })
        .unwrap_or_default();
    let workspace_path: Option<String> =
        obj.remove(TKEY_WORKSPACE_PATH)
            .and_then(|v: Value| match v {
                Value::String(s) => {
                    let trimmed: &str = s.trim();
                    if trimmed.is_empty() {
                        None
                    } else if trimmed.len() == s.len() {
                        Some(s)
                    } else {
                        Some(trimmed.to_string())
                    }
                }
                _ => None,
            });
    let model_profile_id: Option<String> =
        obj.remove(TKEY_MODEL_PROFILE_ID)
            .and_then(|v: Value| match v {
                Value::String(s) => {
                    let trimmed: &str = s.trim();
                    if trimmed.is_empty() {
                        None
                    } else if trimmed.len() == s.len() {
                        Some(s)
                    } else {
                        Some(trimmed.to_string())
                    }
                }
                _ => None,
            });
    let output_level: Option<ChatOutputLevel> = obj
        .remove(TKEY_OUTPUT_LEVEL)
        .and_then(|v: Value| from_value::<Option<ChatOutputLevel>>(v).ok())
        .flatten();
    let prompt_snapshot: Option<FrozenPromptSnapshot> = obj
        .remove(TKEY_PROMPT_SNAPSHOT)
        .and_then(|v: Value| from_value::<Option<FrozenPromptSnapshot>>(v).ok())
        .flatten();
    let parent_thread_id: Option<String> =
        obj.remove(TKEY_PARENT_THREAD_ID)
            .and_then(|v: Value| match v {
                Value::String(s) => {
                    let trimmed: &str = s.trim();
                    if trimmed.is_empty() || trimmed == id.as_str() {
                        None
                    } else if trimmed.len() == s.len() {
                        Some(s)
                    } else {
                        Some(trimmed.to_string())
                    }
                }
                _ => None,
            });
    let subagent_task_id: Option<String> =
        obj.remove(TKEY_SUBAGENT_TASK_ID)
            .and_then(|v: Value| match v {
                Value::String(s) => {
                    let trimmed: &str = s.trim();
                    if trimmed.is_empty() {
                        None
                    } else if trimmed.len() == s.len() {
                        Some(s)
                    } else {
                        Some(trimmed.to_string())
                    }
                }
                _ => None,
            });
    let subagent_name: Option<String> =
        obj.remove(TKEY_SUBAGENT_NAME).and_then(|v: Value| match v {
            Value::String(s) => {
                let trimmed: &str = s.trim();
                if trimmed.is_empty() {
                    None
                } else if trimmed.len() == s.len() {
                    Some(s)
                } else {
                    Some(trimmed.to_string())
                }
            }
            _ => None,
        });
    let mut thread: AgentConversationThread =
        AgentConversationThread::new(id, title, updated_at, messages, dynamic_blocks);
    let _: &mut AgentConversationThread = thread
        .set_created_at(created_at)
        .set_message_blocks(message_blocks)
        .set_message_reasonings(message_reasonings)
        .set_message_timelines(message_timelines)
        .set_call_records(call_records)
        .set_task_charter(task_charter)
        .set_coordination_metrics(coordination_metrics)
        .set_last_run_status(last_run_status)
        .set_last_run_duration_secs(last_run_duration_secs)
        .set_queued_prompts(queued_prompts)
        .set_execution_target(execution_target)
        .set_permission_mode(permission_mode)
        .set_chat_execution_mode(chat_execution_mode)
        .set_composer_draft(composer_draft)
        .set_workspace_path(workspace_path)
        .set_model_profile_id(model_profile_id)
        .set_output_level(output_level)
        .set_prompt_snapshot(prompt_snapshot)
        .set_parent_thread_id(parent_thread_id)
        .set_subagent_task_id(subagent_task_id)
        .set_subagent_name(subagent_name);
    Some(thread)
}

/// Returns `true` when `msg` is a dispatched sub-agent or Swarm worker report message that should never display or execute a user-prompt Regenerate action.
///
/// # Arguments
///
/// - `&ChatMessageData` - Persisted chat message to classify.
///
/// # Returns
///
/// - `bool` - `true` if `msg` originated from a delegated sub-agent (`@name` author or sub-agent report header).
#[must_use]
pub(crate) fn is_subagent_dispatched_message(msg: &ChatMessageData) -> bool {
    if msg.get_role() != ChatRole::Assistant {
        return false;
    }
    let author: &str = msg.get_author().trim();
    if author.starts_with('@') && author.len() > 1 {
        return true;
    }
    msg.get_content()
        .trim_start()
        .starts_with(SUBAGENT_REPORT_BODY_PREFIX)
}

/// Normalizes a restored [`AgentConversationThread`] loaded from disk so stale `Running` / `AwaitingApproval` statuses from terminated processes recover cleanly.
///
/// # Arguments
///
/// - `&mut AgentConversationThread` - Restored thread entry to sanitize in place.
pub(crate) fn normalize_restored_thread(thread: &mut AgentConversationThread) {
    if thread.get_title().trim().is_empty() {
        let _: &mut AgentConversationThread = thread.set_title(DEFAULT_THREAD_TITLE.to_string());
    }
    let fallback_ts: String = if thread.get_updated_at().trim().is_empty() {
        AgentRuntimeEngine::current_timestamp()
    } else {
        thread.get_updated_at().clone()
    };
    if thread.get_updated_at().trim().is_empty() {
        let _: &mut AgentConversationThread = thread.set_updated_at(fallback_ts.clone());
    }
    if thread.get_created_at().trim().is_empty() {
        let _: &mut AgentConversationThread = thread.set_created_at(fallback_ts);
    }
    for msg in thread.get_mut_messages().iter_mut() {
        let _: &mut ChatMessageData = msg.set_is_streaming(false);
    }
    for call in thread.get_mut_call_records().iter_mut() {
        if matches!(
            call.get_status(),
            AgentCallStatus::Running | AgentCallStatus::AwaitingApproval
        ) {
            let _: &mut AgentCallRecord = call.set_status(AgentCallStatus::Cancelled);
        }
    }
    let last_is_assistant: bool = thread
        .get_messages()
        .last()
        .is_some_and(|m: &ChatMessageData| m.get_role() == ChatRole::Assistant);
    let normalized_status: ThreadRunStatus = match thread.get_last_run_status() {
        ThreadRunStatus::Running => {
            if last_is_assistant {
                ThreadRunStatus::Completed
            } else {
                ThreadRunStatus::Idle
            }
        }
        ThreadRunStatus::AwaitingApproval => ThreadRunStatus::Idle,
        other => other,
    };
    let _: &mut AgentConversationThread = thread.set_last_run_status(normalized_status);
}

/// Serializes a [`PersistedThreadsBundle`] into formatted JSON text.
///
/// # Arguments
///
/// - `&PersistedThreadsBundle` - Thread persistence bundle to serialize.
///
/// # Returns
///
/// - `Result<String, String>` - Formatted JSON string or serialization error.
pub(crate) fn serialize_threads_bundle_json(
    bundle: &PersistedThreadsBundle,
) -> Result<String, String> {
    let threads: &[AgentConversationThread] = bundle.get_threads().as_slice();
    let mut out: Vec<u8> = Vec::with_capacity(threads.len().saturating_mul(512).max(256));
    out.push(b'{');
    write_json_key_prefix(&mut out, false, TKEY_VERSION)?;
    to_writer(&mut out, &bundle.get_version()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(&mut out, true, TKEY_ACTIVE_THREAD_ID)?;
    to_writer(&mut out, bundle.get_active_thread_id()).map_err(|err: Error| err.to_string())?;
    write_json_key_prefix(&mut out, true, TKEY_THREADS)?;
    out.push(b'[');
    for (idx, thread) in threads.iter().enumerate() {
        if idx > 0 {
            out.push(b',');
        }
        write_thread_json(&mut out, thread)?;
    }
    out.extend_from_slice(b"]}");
    String::from_utf8(out).map_err(|err: FromUtf8Error| err.to_string())
}

/// Deserializes a [`PersistedThreadsBundle`] from raw JSON text with safe defaults for missing fields.
///
/// # Arguments
///
/// - `&str` - Raw JSON text read from `threads.json`.
///
/// # Returns
///
/// - `Result<PersistedThreadsBundle, String>` - Parsed thread bundle or diagnostic error.
pub(crate) fn deserialize_threads_bundle_json(raw: &str) -> Result<PersistedThreadsBundle, String> {
    let root: Value = from_str::<Value>(raw).map_err(|err: Error| err.to_string())?;
    let Value::Object(mut obj) = root else {
        return Ok(PersistedThreadsBundle::new(
            THREADS_BUNDLE_VERSION,
            String::new(),
            Vec::new(),
        ));
    };
    let version: u32 = obj
        .remove(TKEY_VERSION)
        .and_then(|v: Value| v.as_u64())
        .unwrap_or(u64::from(THREADS_BUNDLE_VERSION)) as u32;
    let active_thread_id: String = obj
        .remove(TKEY_ACTIVE_THREAD_ID)
        .and_then(|v: Value| match v {
            Value::String(s) => Some(s),
            _ => None,
        })
        .unwrap_or_default();
    let mut threads: Vec<AgentConversationThread> = Vec::new();
    if let Some(Value::Array(arr)) = obj.remove(TKEY_THREADS) {
        threads.reserve(arr.len());
        for item in arr.into_iter() {
            if let Some(mut parsed) = thread_from_json_value(item)
                && !parsed.get_id().trim().is_empty()
            {
                normalize_restored_thread(&mut parsed);
                threads.push(parsed);
            }
        }
    }
    Ok(PersistedThreadsBundle::new(
        version,
        active_thread_id,
        threads,
    ))
}

/// Returns the process-wide serialization lock protecting `threads.json` commits.
///
/// # Returns
///
/// - `&'static RwLock<()>` - Shared I/O serialization lock.
#[cfg(not(target_arch = "wasm32"))]
fn threads_io_lock() -> &'static RwLock<()> {
    THREADS_IO_LOCK.get_or_init(|| RwLock::new(()))
}

/// Returns the latest-wins pending write slot drained by the single background `threads.json` writer.
///
/// # Returns
///
/// - `&'static RwLock<Option<(PathBuf, PersistedThreadsBundle)>>` - Shared pending snapshot slot.
#[cfg(not(target_arch = "wasm32"))]
fn threads_pending_write_slot() -> &'static RwLock<Option<(PathBuf, PersistedThreadsBundle)>> {
    THREADS_PENDING_WRITE.get_or_init(|| RwLock::new(None))
}

/// Atomically persists `bundle` to `path` under the serialized `threads.json` I/O lock using a unique temp file and `.bak` rotation.
///
/// # Arguments
///
/// - `&Path` - Destination `threads.json` path.
/// - `&PersistedThreadsBundle` - Thread bundle to serialize and commit.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on atomic save or diagnostic I/O/serialization error.
pub(crate) fn save_threads_bundle(
    path: &Path,
    bundle: &PersistedThreadsBundle,
) -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let json_text: String = serialize_threads_bundle_json(bundle)?;
        let _io_guard: RwLockWriteGuard<'_, ()> = AgentSafeSync::rwlock_write(threads_io_lock());
        AgentConfigStore::write_file_atomically(path, json_text.as_bytes(), None, true)
    }
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        let _: &Path = path;
        web_save_threads_bundle(bundle)
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        let _: &Path = path;
        let kv: KeyValueStore = guest_kv_store();
        save_threads_to_kv(&kv, bundle)
    }
}

/// Enqueues `bundle` onto a single coalescing background writer so rapid edits never spawn overlapping temp-file races or block the UI thread.
///
/// # Arguments
///
/// - `PathBuf` - Destination `threads.json` path.
/// - `PersistedThreadsBundle` - Latest thread bundle snapshot.
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_os = "android"))]
pub(crate) fn enqueue_threads_bundle_write(path: PathBuf, bundle: PersistedThreadsBundle) {
    {
        let mut slot: RwLockWriteGuard<'_, Option<(PathBuf, PersistedThreadsBundle)>> =
            AgentSafeSync::rwlock_write(threads_pending_write_slot());
        *slot = Some((path, bundle));
    }
    if THREADS_WRITER_ACTIVE
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }
    let writer_loop = move || loop {
        let next_job: Option<(PathBuf, PersistedThreadsBundle)> = {
            let mut slot: RwLockWriteGuard<'_, Option<(PathBuf, PersistedThreadsBundle)>> =
                AgentSafeSync::rwlock_write(threads_pending_write_slot());
            slot.take()
        };
        if let Some((dst, snap)) = next_job {
            let _: Result<(), String> = save_threads_bundle(&dst, &snap);
            continue;
        }
        THREADS_WRITER_ACTIVE.store(false, Ordering::Release);
        let has_more: bool = AgentSafeSync::rwlock_read(threads_pending_write_slot()).is_some();
        if !has_more {
            break;
        }
        if THREADS_WRITER_ACTIVE
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            break;
        }
    };
    let _: JoinHandle<()> = spawn(writer_loop);
}

/// Discards any older queued snapshot for `path`, waits for any in-flight background write to finish, and commits `bundle` synchronously.
///
/// # Arguments
///
/// - `&Path` - Destination `threads.json` path.
/// - `&PersistedThreadsBundle` - Authoritative latest thread bundle snapshot.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on durable commit or diagnostic error.
pub(crate) fn drain_and_save_threads_bundle(
    path: &Path,
    bundle: &PersistedThreadsBundle,
) -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut slot: RwLockWriteGuard<'_, Option<(PathBuf, PersistedThreadsBundle)>> =
            AgentSafeSync::rwlock_write(threads_pending_write_slot());
        if slot
            .as_ref()
            .is_some_and(|(queued_path, _): &(PathBuf, PersistedThreadsBundle)| {
                queued_path.as_path() == path
            })
        {
            let _: Option<(PathBuf, PersistedThreadsBundle)> = slot.take();
        }
    }
    save_threads_bundle(path, bundle)
}

/// Strictly loads a persisted [`PersistedThreadsBundle`] from `path`, falling back to `threads.json.bak` and quarantining corrupt files without overwriting `path`.
///
/// # Arguments
///
/// - `&Path` - Source `threads.json` path.
///
/// # Returns
///
/// - `Result<Option<PersistedThreadsBundle>, String>` - `Ok(None)` when absent or empty valid bundle, `Ok(Some(bundle))` when parsed cleanly, or `Err` on unreadable/corrupt data.
pub(crate) fn try_load_threads_bundle(
    path: &Path,
) -> Result<Option<PersistedThreadsBundle>, String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let raw: String = match fs::read_to_string(path) {
            Ok(raw) => raw,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
            Err(err) => {
                return Err(format!(
                    "read threads store '{}' failed: {err}",
                    path.display()
                ));
            }
        };
        if raw.trim().is_empty() {
            let bak_path: PathBuf = AgentConfigStore::backup_path_for(path);
            if let Ok(bak_raw) = fs::read_to_string(&bak_path)
                && let Ok(bak_bundle) = deserialize_threads_bundle_json(&bak_raw)
                && !bak_bundle.get_threads().is_empty()
            {
                return Ok(Some(bak_bundle));
            }
            return Err(format!("threads store '{}' is empty", path.display()));
        }
        match deserialize_threads_bundle_json(&raw) {
            Ok(bundle) => {
                if bundle.get_threads().is_empty() {
                    Ok(None)
                } else {
                    Ok(Some(bundle))
                }
            }
            Err(err_msg) => {
                let bak_path: PathBuf = AgentConfigStore::backup_path_for(path);
                if let Ok(bak_raw) = fs::read_to_string(&bak_path)
                    && let Ok(bak_bundle) = deserialize_threads_bundle_json(&bak_raw)
                    && !bak_bundle.get_threads().is_empty()
                {
                    let _: Option<PathBuf> = AgentConfigStore::quarantine_corrupt_file(path);
                    return Ok(Some(bak_bundle));
                }
                let _: Option<PathBuf> = AgentConfigStore::quarantine_corrupt_file(path);
                Err(format!(
                    "parse threads store '{}' failed: {err_msg}",
                    path.display()
                ))
            }
        }
    }
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        let _: &Path = path;
        Ok(web_load_threads_bundle())
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        let _: &Path = path;
        let kv: KeyValueStore = guest_kv_store();
        Ok(load_threads_from_kv(&kv))
    }
}

/// Encodes raw bytes into standard RFC 4648 Base64 without external dependencies.
///
/// # Arguments
///
/// - `&[u8]` - Raw input byte slice.
///
/// # Returns
///
/// - `String` - Base64-encoded ASCII string.
#[must_use]
pub(crate) fn encode_base64_bytes(bytes: &[u8]) -> String {
    let mut out: String = String::with_capacity(bytes.len().div_ceil(3) * 4);
    let mut idx: usize = 0;
    while idx < bytes.len() {
        let b0: u32 = u32::from(bytes[idx]);
        let has_b1: bool = idx + 1 < bytes.len();
        let has_b2: bool = idx + 2 < bytes.len();
        let b1: u32 = if has_b1 { u32::from(bytes[idx + 1]) } else { 0 };
        let b2: u32 = if has_b2 { u32::from(bytes[idx + 2]) } else { 0 };
        let triple: u32 = (b0 << 16) | (b1 << 8) | b2;
        out.push(BASE64_ALPHABET[((triple >> 18) & 0x3F) as usize] as char);
        out.push(BASE64_ALPHABET[((triple >> 12) & 0x3F) as usize] as char);
        if has_b1 {
            out.push(BASE64_ALPHABET[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if has_b2 {
            out.push(BASE64_ALPHABET[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        idx += 3;
    }
    out
}

/// Detects canonical MIME type and high-level [`AttachmentMediaKind`] from a filename or path extension.
///
/// # Arguments
///
/// - `&Path` - Local filesystem path or synthetic filename.
///
/// # Returns
///
/// - `(&'static str, AttachmentMediaKind)` - Canonical MIME type and media category.
#[must_use]
pub(crate) fn detect_attachment_mime_and_kind(path: &Path) -> (&'static str, AttachmentMediaKind) {
    let ext: String = path
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        EXT_PNG => (MIME_IMAGE_PNG, AttachmentMediaKind::Image),
        EXT_JPG | EXT_JPEG => (MIME_IMAGE_JPEG, AttachmentMediaKind::Image),
        EXT_GIF => (MIME_IMAGE_GIF, AttachmentMediaKind::Image),
        EXT_WEBP => (MIME_IMAGE_WEBP, AttachmentMediaKind::Image),
        EXT_BMP => (MIME_IMAGE_BMP, AttachmentMediaKind::Image),
        EXT_AVIF => (MIME_IMAGE_AVIF, AttachmentMediaKind::Image),
        EXT_SVG => (MIME_IMAGE_SVG, AttachmentMediaKind::Image),
        EXT_MP4 | EXT_M4V => (MIME_VIDEO_MP4, AttachmentMediaKind::Video),
        EXT_MOV => (MIME_VIDEO_QUICKTIME, AttachmentMediaKind::Video),
        EXT_WEBM => (MIME_VIDEO_WEBM, AttachmentMediaKind::Video),
        EXT_MKV => (MIME_VIDEO_MKV, AttachmentMediaKind::Video),
        EXT_AVI => (MIME_VIDEO_AVI, AttachmentMediaKind::Video),
        EXT_MP3 => (MIME_AUDIO_MPEG, AttachmentMediaKind::Audio),
        EXT_WAV => (MIME_AUDIO_WAV, AttachmentMediaKind::Audio),
        EXT_M4A => (MIME_AUDIO_MP4, AttachmentMediaKind::Audio),
        EXT_OGG => (MIME_AUDIO_OGG, AttachmentMediaKind::Audio),
        EXT_FLAC => (MIME_AUDIO_FLAC, AttachmentMediaKind::Audio),
        EXT_AAC => (MIME_AUDIO_AAC, AttachmentMediaKind::Audio),
        EXT_PDF => (MIME_APPLICATION_PDF, AttachmentMediaKind::Pdf),
        EXT_ZIP | EXT_TAR | EXT_GZ | EXT_DMG | EXT_EXE | EXT_BIN | EXT_WASM | EXT_7Z => {
            (MIME_APPLICATION_OCTET_STREAM, AttachmentMediaKind::Binary)
        }
        _ => (MIME_TEXT_PLAIN, AttachmentMediaKind::Text),
    }
}

/// Resolves normalized MIME type and [`AttachmentMediaKind`] from an optional caller-supplied MIME string and filename.
///
/// # Arguments
///
/// - `&str` - Display filename or path leaf.
/// - `&str` - Optional raw MIME type (empty or generic falls back to filename extension detection).
///
/// # Returns
///
/// - `(String, AttachmentMediaKind)` - Normalized lowercase MIME type and resolved media category.
#[must_use]
pub(crate) fn infer_attachment_mime_and_kind(
    filename: &str,
    raw_mime: &str,
) -> (String, AttachmentMediaKind) {
    let trimmed: &str = raw_mime.trim();
    if !trimmed.is_empty() {
        let lower: String = trimmed.to_ascii_lowercase();
        if lower.starts_with(MIME_PREFIX_IMAGE) {
            return (lower, AttachmentMediaKind::Image);
        }
        if lower.starts_with(MIME_PREFIX_VIDEO) {
            return (lower, AttachmentMediaKind::Video);
        }
        if lower.starts_with(MIME_PREFIX_AUDIO) {
            return (lower, AttachmentMediaKind::Audio);
        }
        if lower == MIME_APPLICATION_PDF {
            return (lower, AttachmentMediaKind::Pdf);
        }
        if lower.starts_with(MIME_PREFIX_TEXT)
            || lower == MIME_APPLICATION_JSON
            || lower == MIME_APPLICATION_XML
        {
            return (lower, AttachmentMediaKind::Text);
        }
        if lower != MIME_APPLICATION_OCTET_STREAM {
            return (lower, AttachmentMediaKind::Binary);
        }
    }
    let (detected_mime, kind): (&'static str, AttachmentMediaKind) =
        detect_attachment_mime_and_kind(Path::new(filename));
    (detected_mime.to_string(), kind)
}

/// Formats a structured non-text attachment metadata summary preserving filename, MIME type, byte size, and optional local path.
///
/// # Arguments
///
/// - `AttachmentMediaKind` - Resolved non-text media category.
/// - `&str` - Display filename.
/// - `&str` - Canonical MIME content type.
/// - `u64` - Total payload size in bytes.
/// - `Option<&Path>` - Optional backing filesystem path.
///
/// # Returns
///
/// - `String` - Clean UTF-8 metadata descriptor safe for every multimodal and text LLM endpoint.
#[must_use]
pub(crate) fn format_binary_attachment_metadata(
    kind: AttachmentMediaKind,
    filename: &str,
    mime_type: &str,
    size_bytes: u64,
    source_path: Option<&Path>,
) -> String {
    let kind_label: &str = match kind {
        AttachmentMediaKind::Video => ATTACHMENT_KIND_LABEL_VIDEO,
        AttachmentMediaKind::Audio => ATTACHMENT_KIND_LABEL_AUDIO,
        AttachmentMediaKind::Pdf => ATTACHMENT_KIND_LABEL_PDF,
        AttachmentMediaKind::Binary | AttachmentMediaKind::Image | AttachmentMediaKind::Text => {
            ATTACHMENT_KIND_LABEL_BINARY
        }
    };
    if let Some(path) = source_path {
        format!(
            "[{kind_label}: {filename} | MIME: {mime_type} | Size: {size_bytes} bytes | Path: {}]",
            path.display()
        )
    } else {
        format!("[{kind_label}: {filename} | MIME: {mime_type} | Size: {size_bytes} bytes]")
    }
}

/// Returns `true` when `raw_bytes` contains binary NUL bytes or non-UTF-8 byte sequences in its leading probe window.
///
/// # Arguments
///
/// - `&[u8]` - Raw file payload bytes.
///
/// # Returns
///
/// - `bool` - `true` when the payload should be handled as binary instead of UTF-8 text.
#[must_use]
fn payload_looks_binary(raw_bytes: &[u8]) -> bool {
    if raw_bytes.is_empty() {
        return false;
    }
    let mut end: usize = raw_bytes.len().min(ATTACHMENT_BINARY_SNIFF_BYTES);
    let mut back: usize = 0;
    while end > 0 && back < 3 && (raw_bytes[end - 1] & 0b1100_0000) == 0b1000_0000 {
        end -= 1;
        back += 1;
    }
    if end > 0 && end < raw_bytes.len() && (raw_bytes[end - 1] & 0b1100_0000) == 0b1100_0000 {
        end -= 1;
    }
    let sample: &[u8] = &raw_bytes[..end];
    sample.contains(&0u8) || from_utf8(sample).is_err()
}

/// Builds a validated [`LlmMediaAttachment`] from raw bytes for images, videos, audio, PDFs, plain text, and generic binaries without corrupting binary payloads.
///
/// # Arguments
///
/// - `&str` - Display filename or path leaf.
/// - `&str` - Optional raw MIME type (empty triggers extension detection).
/// - `&[u8]` - Raw file payload bytes.
/// - `Option<&Path>` - Optional backing local filesystem path for metadata and large-file truncation notices.
///
/// # Returns
///
/// - `Result<LlmMediaAttachment, String>` - Encoded multimodal attachment or localized size-limit diagnostic error.
pub(crate) fn build_attachment_from_bytes(
    filename: &str,
    raw_mime: &str,
    raw_bytes: &[u8],
    source_path: Option<&Path>,
) -> Result<LlmMediaAttachment, String> {
    let loc: AppLocale = current_ui_locale();
    let trimmed_name: &str = filename.trim();
    let effective_name: String = if trimmed_name.is_empty() {
        DEFAULT_ATTACHMENT_FILENAME.to_string()
    } else {
        trimmed_name.to_string()
    };
    let (mut resolved_mime, mut kind): (String, AttachmentMediaKind) =
        infer_attachment_mime_and_kind(&effective_name, raw_mime);
    if kind == AttachmentMediaKind::Image {
        if raw_bytes.len() > MAX_ATTACHMENT_IMAGE_BYTES {
            let base: &str = t(loc, I18N_KEY_STATE_ERR_ATTACH_TOO_LARGE);
            return Err(format!(
                "{base} ({} / {})",
                raw_bytes.len(),
                MAX_ATTACHMENT_IMAGE_BYTES
            ));
        }
        let b64: String = encode_base64_bytes(raw_bytes);
        return Ok(LlmMediaAttachment::new(
            resolved_mime,
            effective_name,
            b64,
            String::new(),
        ));
    }
    if kind == AttachmentMediaKind::Text && payload_looks_binary(raw_bytes) {
        kind = AttachmentMediaKind::Binary;
        resolved_mime = MIME_APPLICATION_OCTET_STREAM.to_string();
    }
    if kind != AttachmentMediaKind::Text {
        let base64_data: String = if raw_bytes.len() <= MAX_ATTACHMENT_BINARY_INLINE_BYTES {
            encode_base64_bytes(raw_bytes)
        } else {
            String::new()
        };
        let metadata_summary: String = format_binary_attachment_metadata(
            kind,
            &effective_name,
            &resolved_mime,
            raw_bytes.len() as u64,
            source_path,
        );
        return Ok(LlmMediaAttachment::new(
            resolved_mime,
            effective_name,
            base64_data,
            metadata_summary,
        ));
    }
    let text_extract: String = if raw_bytes.len() > MAX_ATTACHMENT_TEXT_BYTES {
        let mut end: usize = MAX_ATTACHMENT_TEXT_BYTES;
        while end > 0 && (raw_bytes[end] & 0b1100_0000) == 0b1000_0000 {
            end -= 1;
        }
        let head: String = String::from_utf8_lossy(&raw_bytes[..end]).into_owned();
        let display_label: String = source_path
            .map(|p: &Path| p.display().to_string())
            .unwrap_or_else(|| effective_name.clone());
        format!(
            "[File: {display_label} ({} bytes; showing first {end} bytes — use read_file for remaining lines)]\n{head}",
            raw_bytes.len()
        )
    } else {
        String::from_utf8_lossy(raw_bytes).into_owned()
    };
    Ok(LlmMediaAttachment::new(
        resolved_mime,
        effective_name,
        String::new(),
        text_extract,
    ))
}

/// Decodes RFC 3986 `%XX` percent-encoded byte sequences in a file URI path into a UTF-8 string.
///
/// # Arguments
///
/// - `&str` - Raw percent-encoded path slice.
///
/// # Returns
///
/// - `String` - Decoded filesystem path string.
#[cfg(any(test, target_os = "macos", target_os = "linux"))]
#[must_use]
fn decode_percent_encoded_path(raw: &str) -> String {
    let bytes: &[u8] = raw.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut idx: usize = 0;
    while idx < bytes.len() {
        if bytes[idx] == b'%'
            && idx + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (
                (bytes[idx + 1] as char).to_digit(16),
                (bytes[idx + 2] as char).to_digit(16),
            )
        {
            out.push(((hi << 4) | lo) as u8);
            idx += 3;
            continue;
        }
        out.push(bytes[idx]);
        idx += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Parses an RFC 2483 `text/uri-list` or newline-separated `file://` clipboard payload into decoded local filesystem paths.
///
/// # Arguments
///
/// - `&str` - Raw clipboard `text/uri-list` payload.
///
/// # Returns
///
/// - `Vec<PathBuf>` - Ordered list of decoded local file paths.
#[cfg(any(test, target_os = "macos", target_os = "linux"))]
#[must_use]
pub(crate) fn parse_clipboard_file_uri_list(raw: &str) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = Vec::new();
    for line in raw.lines() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let stripped: Option<&str> = trimmed
            .strip_prefix(FILE_URI_LOCALHOST_PREFIX)
            .or_else(|| trimmed.strip_prefix(FILE_URI_PREFIX));
        let Some(raw_path) = stripped else {
            continue;
        };
        let mut decoded: String = decode_percent_encoded_path(raw_path);
        let decoded_bytes: &[u8] = decoded.as_bytes();
        if decoded_bytes.len() >= 3
            && decoded_bytes[0] == b'/'
            && decoded_bytes[1].is_ascii_alphabetic()
            && decoded_bytes[2] == b':'
        {
            decoded.remove(0);
        }
        if !decoded.is_empty() {
            paths.push(PathBuf::from(decoded));
        }
    }
    paths
}

/// Extracts raw bytes from a non-null Objective-C `NSData` pointer on macOS.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C `NSData` instance pointer.
/// - `*mut c_void` - Registered `bytes` selector.
/// - `*mut c_void` - Registered `length` selector.
///
/// # Returns
///
/// - `Option<Vec<u8>>` - Copied byte buffer when `NSData` is non-empty.
#[cfg(target_os = "macos")]
unsafe fn macos_nsdata_to_vec(
    data: *mut c_void,
    sel_bytes: *mut c_void,
    sel_length: *mut c_void,
) -> Option<Vec<u8>> {
    #[link(name = "objc")]
    unsafe extern "C" {
        /// Invokes an Objective-C method dynamically by selector.
        fn objc_msgSend();
    }
    if data.is_null() {
        return None;
    }
    let msg_len: unsafe extern "C" fn(*mut c_void, *mut c_void) -> usize =
        unsafe { transmute(objc_msgSend as *const c_void) };
    let msg_ptr: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *const u8 =
        unsafe { transmute(objc_msgSend as *const c_void) };
    let len: usize = unsafe { msg_len(data, sel_length) };
    if len == 0 {
        return None;
    }
    let ptr: *const u8 = unsafe { msg_ptr(data, sel_bytes) };
    if ptr.is_null() {
        return None;
    }
    Some(unsafe { slice::from_raw_parts(ptr, len) }.to_vec())
}

/// Reads raw `NSData` bytes for a null-terminated UTI string from a macOS `NSPasteboard` handle.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C `NSPasteboard` instance pointer.
/// - `*mut c_void` - Objective-C `NSString` class pointer.
/// - `&[*mut c_void; 4]` - Registered selectors `[stringWithUTF8String:, dataForType:, bytes, length]`.
/// - `&[u8]` - Null-terminated ASCII UTI type identifier.
///
/// # Returns
///
/// - `Option<(*mut c_void, Vec<u8>)>` - Raw `NSData` pointer and copied byte buffer when present and non-empty.
#[cfg(target_os = "macos")]
unsafe fn macos_pb_read_uti_bytes(
    pb: *mut c_void,
    cls_str: *mut c_void,
    sels: &[*mut c_void; 4],
    uti_cstr: &[u8],
) -> Option<(*mut c_void, Vec<u8>)> {
    #[link(name = "objc")]
    unsafe extern "C" {
        /// Invokes an Objective-C method dynamically by selector.
        fn objc_msgSend();
    }
    let msg1_cstr: unsafe extern "C" fn(*mut c_void, *mut c_void, *const c_char) -> *mut c_void =
        unsafe { transmute(objc_msgSend as *const c_void) };
    let msg1_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
        unsafe { transmute(objc_msgSend as *const c_void) };
    let ns_type: *mut c_void = unsafe { msg1_cstr(cls_str, sels[0], uti_cstr.as_ptr().cast()) };
    if ns_type.is_null() {
        return None;
    }
    let data: *mut c_void = unsafe { msg1_obj(pb, sels[1], ns_type) };
    let bytes: Vec<u8> = unsafe { macos_nsdata_to_vec(data, sels[2], sels[3]) }?;
    Some((data, bytes))
}

/// Reads copied files, images, videos, or media items from a caller-provided macOS `NSPasteboard` instance without spawning subprocesses.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C `NSPasteboard` instance pointer.
///
/// # Returns
///
/// - `NativeClipboardMedia` - Extracted file list, binary image payload, or `NativeClipboardMedia::None`.
#[cfg(target_os = "macos")]
pub(crate) unsafe fn read_macos_clipboard_media_from_pb(pb: *mut c_void) -> NativeClipboardMedia {
    #[link(name = "AppKit", kind = "framework")]
    #[link(name = "objc")]
    unsafe extern "C" {
        /// Looks up an Objective-C class pointer by null-terminated ASCII name.
        ///
        /// # Arguments
        ///
        /// - `*const c_char` - Null-terminated Objective-C class name.
        ///
        /// # Returns
        ///
        /// - `*mut c_void` - Matching Objective-C class pointer or null.
        fn objc_getClass(name: *const c_char) -> *mut c_void;
        /// Registers or looks up an Objective-C selector by null-terminated ASCII name.
        ///
        /// # Arguments
        ///
        /// - `*const c_char` - Null-terminated Objective-C selector name.
        ///
        /// # Returns
        ///
        /// - `*mut c_void` - Registered selector pointer.
        fn sel_registerName(name: *const c_char) -> *mut c_void;
        /// Invokes an Objective-C method dynamically by selector.
        fn objc_msgSend();
    }
    if pb.is_null() {
        return NativeClipboardMedia::None;
    }
    unsafe {
        let cls_str: *mut c_void = objc_getClass(MACOS_CLASS_NS_STRING.as_ptr().cast());
        if cls_str.is_null() {
            return NativeClipboardMedia::None;
        }
        let sel_str_utf8: *mut c_void =
            sel_registerName(MACOS_SEL_STRING_WITH_UTF8.as_ptr().cast());
        let sel_plist: *mut c_void =
            sel_registerName(MACOS_SEL_PROPERTY_LIST_FOR_TYPE.as_ptr().cast());
        let sel_data: *mut c_void = sel_registerName(MACOS_SEL_DATA_FOR_TYPE.as_ptr().cast());
        let sel_count: *mut c_void = sel_registerName(MACOS_SEL_COUNT.as_ptr().cast());
        let sel_obj_at: *mut c_void = sel_registerName(MACOS_SEL_OBJECT_AT_INDEX.as_ptr().cast());
        let sel_utf8: *mut c_void = sel_registerName(MACOS_SEL_UTF8_STRING.as_ptr().cast());
        let sel_bytes: *mut c_void = sel_registerName(MACOS_SEL_BYTES.as_ptr().cast());
        let sel_length: *mut c_void = sel_registerName(MACOS_SEL_LENGTH.as_ptr().cast());
        let data_sels: [*mut c_void; 4] = [sel_str_utf8, sel_data, sel_bytes, sel_length];
        let msg0: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            transmute(objc_msgSend as *const c_void);
        let msg1_cstr: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *const c_char,
        ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
        let msg1_obj: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
            transmute(objc_msgSend as *const c_void);
        let msg_usize: unsafe extern "C" fn(*mut c_void, *mut c_void) -> usize =
            transmute(objc_msgSend as *const c_void);
        let msg1_usize: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) -> *mut c_void =
            transmute(objc_msgSend as *const c_void);
        let msg_cstr: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *const c_char =
            transmute(objc_msgSend as *const c_void);
        let ns_filenames: *mut c_void = msg1_cstr(
            cls_str,
            sel_str_utf8,
            MACOS_PB_TYPE_FILENAMES.as_ptr().cast(),
        );
        if !ns_filenames.is_null() {
            let arr: *mut c_void = msg1_obj(pb, sel_plist, ns_filenames);
            if !arr.is_null() {
                let count: usize = msg_usize(arr, sel_count);
                let mut paths: Vec<PathBuf> = Vec::with_capacity(count);
                for idx in 0..count {
                    let item: *mut c_void = msg1_usize(arr, sel_obj_at, idx);
                    if !item.is_null() {
                        let cptr: *const c_char = msg_cstr(item, sel_utf8);
                        if !cptr.is_null()
                            && let Ok(path_str) = CStr::from_ptr(cptr).to_str()
                            && !path_str.is_empty()
                        {
                            paths.push(PathBuf::from(path_str));
                        }
                    }
                }
                if !paths.is_empty() {
                    return NativeClipboardMedia::Files(paths);
                }
            }
        }
        if let Some((_, raw_bytes)) =
            macos_pb_read_uti_bytes(pb, cls_str, &data_sels, MACOS_PB_TYPE_FILE_URL)
        {
            let uri_text: String = String::from_utf8_lossy(&raw_bytes).into_owned();
            let paths: Vec<PathBuf> = parse_clipboard_file_uri_list(&uri_text);
            if !paths.is_empty() {
                return NativeClipboardMedia::Files(paths);
            }
        }
        for (uti, mime, name) in [
            (
                MACOS_PB_TYPE_PNG,
                MIME_IMAGE_PNG,
                CLIPBOARD_PASTED_IMAGE_PNG_NAME,
            ),
            (
                MACOS_PB_TYPE_JPEG,
                MIME_IMAGE_JPEG,
                CLIPBOARD_PASTED_IMAGE_JPG_NAME,
            ),
        ] {
            if let Some((_, bytes)) = macos_pb_read_uti_bytes(pb, cls_str, &data_sels, uti) {
                return NativeClipboardMedia::Binary {
                    filename: name.to_string(),
                    mime_type: mime.to_string(),
                    bytes,
                };
            }
        }
        if let Some((tiff_data, _)) =
            macos_pb_read_uti_bytes(pb, cls_str, &data_sels, MACOS_PB_TYPE_TIFF)
        {
            let cls_bmp: *mut c_void =
                objc_getClass(MACOS_CLASS_NS_BITMAP_IMAGE_REP.as_ptr().cast());
            let cls_dict: *mut c_void = objc_getClass(MACOS_CLASS_NS_DICTIONARY.as_ptr().cast());
            if !cls_bmp.is_null() && !cls_dict.is_null() {
                let sel_rep: *mut c_void =
                    sel_registerName(MACOS_SEL_IMAGE_REP_WITH_DATA.as_ptr().cast());
                let sel_repr: *mut c_void =
                    sel_registerName(MACOS_SEL_REPRESENTATION_USING_TYPE.as_ptr().cast());
                let sel_dict: *mut c_void = sel_registerName(MACOS_SEL_DICTIONARY.as_ptr().cast());
                let msg_repr: unsafe extern "C" fn(
                    *mut c_void,
                    *mut c_void,
                    usize,
                    *mut c_void,
                ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
                let rep: *mut c_void = msg1_obj(cls_bmp, sel_rep, tiff_data);
                let empty_dict: *mut c_void = msg0(cls_dict, sel_dict);
                if !rep.is_null() && !empty_dict.is_null() {
                    let png_data: *mut c_void = msg_repr(
                        rep,
                        sel_repr,
                        MACOS_NS_BITMAP_IMAGE_FILE_TYPE_PNG,
                        empty_dict,
                    );
                    if let Some(bytes) = macos_nsdata_to_vec(png_data, sel_bytes, sel_length) {
                        return NativeClipboardMedia::Binary {
                            filename: CLIPBOARD_PASTED_IMAGE_PNG_NAME.to_string(),
                            mime_type: MIME_IMAGE_PNG.to_string(),
                            bytes,
                        };
                    }
                }
            }
        }
        NativeClipboardMedia::None
    }
}

/// Reads copied files, images, videos, or media items from the native macOS `NSPasteboard` without spawning subprocesses.
///
/// # Returns
///
/// - `NativeClipboardMedia` - Extracted file list, binary image payload, or `NativeClipboardMedia::None`.
#[cfg(target_os = "macos")]
fn read_macos_clipboard_media() -> NativeClipboardMedia {
    #[link(name = "objc")]
    unsafe extern "C" {
        /// Looks up an Objective-C class pointer by null-terminated ASCII name.
        ///
        /// # Arguments
        ///
        /// - `*const c_char` - Null-terminated Objective-C class name.
        ///
        /// # Returns
        ///
        /// - `*mut c_void` - Matching Objective-C class pointer or null.
        fn objc_getClass(name: *const c_char) -> *mut c_void;
        /// Registers or looks up an Objective-C selector by null-terminated ASCII name.
        ///
        /// # Arguments
        ///
        /// - `*const c_char` - Null-terminated Objective-C selector name.
        ///
        /// # Returns
        ///
        /// - `*mut c_void` - Registered selector pointer.
        fn sel_registerName(name: *const c_char) -> *mut c_void;
        /// Invokes an Objective-C method dynamically by selector.
        fn objc_msgSend();
    }
    unsafe {
        let cls_pb: *mut c_void = objc_getClass(MACOS_CLASS_NS_PASTEBOARD.as_ptr().cast());
        if cls_pb.is_null() {
            return NativeClipboardMedia::None;
        }
        let sel_gen: *mut c_void = sel_registerName(MACOS_SEL_GENERAL_PASTEBOARD.as_ptr().cast());
        let msg0: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            transmute(objc_msgSend as *const c_void);
        let pb: *mut c_void = msg0(cls_pb, sel_gen);
        read_macos_clipboard_media_from_pb(pb)
    }
}

/// Reads copied files or raw image payloads from the native Windows clipboard via Win32 FFI.
///
/// # Returns
///
/// - `NativeClipboardMedia` - Extracted file list, binary image payload, or `NativeClipboardMedia::None`.
#[cfg(target_os = "windows")]
fn read_windows_clipboard_media() -> NativeClipboardMedia {
    #[link(name = "user32")]
    unsafe extern "system" {
        /// Opens the Win32 clipboard for inspection.
        ///
        /// # Arguments
        ///
        /// - `*mut c_void` - Optional owner window handle (`null_mut()` for current task).
        ///
        /// # Returns
        ///
        /// - `i32` - Non-zero when the clipboard opened successfully.
        fn OpenClipboard(hwnd_new_owner: *mut c_void) -> i32;
        /// Closes the Win32 clipboard after inspection.
        ///
        /// # Returns
        ///
        /// - `i32` - Non-zero on success.
        fn CloseClipboard() -> i32;
        /// Retrieves a handle to clipboard data in the specified format.
        ///
        /// # Arguments
        ///
        /// - `u32` - Standard or registered Win32 clipboard format identifier.
        ///
        /// # Returns
        ///
        /// - `*mut c_void` - Clipboard memory handle or null when unavailable.
        fn GetClipboardData(u_format: u32) -> *mut c_void;
        /// Registers or looks up a custom Win32 clipboard format identifier by UTF-16 name.
        ///
        /// # Arguments
        ///
        /// - `*const u16` - Null-terminated UTF-16 format name.
        ///
        /// # Returns
        ///
        /// - `u32` - Registered clipboard format identifier or `0` on failure.
        fn RegisterClipboardFormatW(lpsz_format: *const u16) -> u32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        /// Locks a global Win32 memory handle and returns its data pointer.
        ///
        /// # Arguments
        ///
        /// - `*mut c_void` - Global memory handle returned by `GetClipboardData`.
        ///
        /// # Returns
        ///
        /// - `*mut c_void` - Pointer to the first byte of the memory block or null.
        fn GlobalLock(h_mem: *mut c_void) -> *mut c_void;
        /// Unlocks a previously locked global Win32 memory handle.
        ///
        /// # Arguments
        ///
        /// - `*mut c_void` - Global memory handle previously passed to `GlobalLock`.
        ///
        /// # Returns
        ///
        /// - `i32` - Non-zero while lock count remains positive, or `0` when unlocked.
        fn GlobalUnlock(h_mem: *mut c_void) -> i32;
        /// Returns the allocated byte size of a global Win32 memory handle.
        ///
        /// # Arguments
        ///
        /// - `*mut c_void` - Global memory handle returned by `GetClipboardData`.
        ///
        /// # Returns
        ///
        /// - `usize` - Allocated size in bytes or `0` on failure.
        fn GlobalSize(h_mem: *mut c_void) -> usize;
    }
    #[link(name = "shell32")]
    unsafe extern "system" {
        /// Queries file count or UTF-16 file paths from a Win32 `HDROP` handle.
        ///
        /// # Arguments
        ///
        /// - `*mut c_void` - `HDROP` handle returned for `CF_HDROP`.
        /// - `u32` - Zero-based file index or `u32::MAX` to query total count.
        /// - `*mut u16` - Optional destination UTF-16 buffer or null to query required length.
        /// - `u32` - Capacity of the destination buffer in UTF-16 code units.
        ///
        /// # Returns
        ///
        /// - `u32` - File count, required character count, or characters written.
        fn DragQueryFileW(h_drop: *mut c_void, i_file: u32, lpsz_file: *mut u16, cch: u32) -> u32;
    }
    unsafe {
        if OpenClipboard(null_mut()) == 0 {
            return NativeClipboardMedia::None;
        }
        let h_drop: *mut c_void = GetClipboardData(WIN_CF_HDROP);
        if !h_drop.is_null() {
            let count: u32 = DragQueryFileW(h_drop, u32::MAX, null_mut(), 0);
            let mut paths: Vec<PathBuf> = Vec::with_capacity(count as usize);
            for idx in 0..count {
                let len: u32 = DragQueryFileW(h_drop, idx, null_mut(), 0);
                if len > 0 {
                    let mut buf: Vec<u16> = vec![0u16; (len as usize) + 1];
                    let written: u32 = DragQueryFileW(h_drop, idx, buf.as_mut_ptr(), len + 1);
                    if written > 0 {
                        let path_str: String = String::from_utf16_lossy(&buf[..written as usize]);
                        if !path_str.is_empty() {
                            paths.push(PathBuf::from(path_str));
                        }
                    }
                }
            }
            if !paths.is_empty() {
                let _: i32 = CloseClipboard();
                return NativeClipboardMedia::Files(paths);
            }
        }
        let png_fmt: u32 = RegisterClipboardFormatW(WIN_CLIPBOARD_FMT_PNG_UTF16.as_ptr());
        if png_fmt != 0 {
            let h_png: *mut c_void = GetClipboardData(png_fmt);
            if !h_png.is_null() {
                let size: usize = GlobalSize(h_png);
                let ptr: *const u8 = GlobalLock(h_png).cast();
                if !ptr.is_null() && size > 0 {
                    let bytes: Vec<u8> = slice::from_raw_parts(ptr, size).to_vec();
                    let _: i32 = GlobalUnlock(h_png);
                    let _: i32 = CloseClipboard();
                    return NativeClipboardMedia::Binary {
                        filename: CLIPBOARD_PASTED_IMAGE_PNG_NAME.to_string(),
                        mime_type: MIME_IMAGE_PNG.to_string(),
                        bytes,
                    };
                }
                if !ptr.is_null() {
                    let _: i32 = GlobalUnlock(h_png);
                }
            }
        }
        let h_dib: *mut c_void = GetClipboardData(WIN_CF_DIB);
        if !h_dib.is_null() {
            let size: usize = GlobalSize(h_dib);
            let ptr: *const u8 = GlobalLock(h_dib).cast();
            if !ptr.is_null() && size >= WIN_BMP_MIN_INFO_HEADER_SIZE {
                let dib: &[u8] = slice::from_raw_parts(ptr, size);
                let header_size: u32 = u32::from_le_bytes([dib[0], dib[1], dib[2], dib[3]]);
                let bpp: u16 = u16::from_le_bytes([dib[14], dib[15]]);
                let clr_used: u32 = u32::from_le_bytes([dib[32], dib[33], dib[34], dib[35]]);
                let palette_entries: u32 = if clr_used != 0 {
                    clr_used
                } else if bpp <= 8 {
                    1u32 << bpp
                } else {
                    0
                };
                let pixel_offset: u32 = (WIN_BMP_FILE_HEADER_SIZE as u32)
                    .saturating_add(header_size)
                    .saturating_add(palette_entries.saturating_mul(4));
                let file_size: u32 = (WIN_BMP_FILE_HEADER_SIZE as u32).saturating_add(size as u32);
                let mut bmp: Vec<u8> = Vec::with_capacity(WIN_BMP_FILE_HEADER_SIZE + size);
                bmp.extend_from_slice(b"BM");
                bmp.extend_from_slice(&file_size.to_le_bytes());
                bmp.extend_from_slice(&[0u8; 4]);
                bmp.extend_from_slice(&pixel_offset.to_le_bytes());
                bmp.extend_from_slice(dib);
                let _: i32 = GlobalUnlock(h_dib);
                let _: i32 = CloseClipboard();
                return NativeClipboardMedia::Binary {
                    filename: CLIPBOARD_PASTED_IMAGE_BMP_NAME.to_string(),
                    mime_type: MIME_IMAGE_BMP.to_string(),
                    bytes: bmp,
                };
            }
            if !ptr.is_null() {
                let _: i32 = GlobalUnlock(h_dib);
            }
        }
        let _: i32 = CloseClipboard();
        NativeClipboardMedia::None
    }
}

/// Selects the highest-priority non-text Linux clipboard MIME target (`text/uri-list`, PNG, JPEG, WebP) from an advertised target list.
///
/// # Arguments
///
/// - `&str` - Newline-separated MIME target list reported by `wl-paste --list-types` or `xclip -t TARGETS -o`.
///
/// # Returns
///
/// - `Option<(&'static str, &'static str)>` - Matched `(mime_type, suggested_filename)` pair or `None` for plain text.
#[cfg(any(test, target_os = "linux"))]
#[must_use]
pub(crate) fn select_linux_clipboard_mime_and_name(
    targets_output: &str,
) -> Option<(&'static str, &'static str)> {
    for (mime, name) in [
        (LINUX_MIME_URI_LIST, ""),
        (MIME_IMAGE_PNG, CLIPBOARD_PASTED_IMAGE_PNG_NAME),
        (MIME_IMAGE_JPEG, CLIPBOARD_PASTED_IMAGE_JPG_NAME),
        (MIME_IMAGE_WEBP, CLIPBOARD_PASTED_IMAGE_WEBP_NAME),
    ] {
        if targets_output.lines().any(|l: &str| l.trim() == mime) {
            return Some((mime, name));
        }
    }
    None
}

/// Decodes raw bytes read for a selected Linux clipboard MIME target into [`NativeClipboardMedia`].
///
/// # Arguments
///
/// - `&str` - Selected MIME target string.
/// - `&str` - Suggested filename for binary image payloads.
/// - `Vec<u8>` - Raw bytes emitted by `wl-paste` or `xclip`.
///
/// # Returns
///
/// - `NativeClipboardMedia` - Decoded file paths, binary image payload, or `NativeClipboardMedia::None`.
#[cfg(any(test, target_os = "linux"))]
#[must_use]
pub(crate) fn decode_linux_clipboard_payload(
    mime: &str,
    filename: &str,
    payload: Vec<u8>,
) -> NativeClipboardMedia {
    if payload.is_empty() {
        return NativeClipboardMedia::None;
    }
    if mime == LINUX_MIME_URI_LIST {
        let text: String = String::from_utf8_lossy(&payload).into_owned();
        let paths: Vec<PathBuf> = parse_clipboard_file_uri_list(&text);
        return if paths.is_empty() {
            NativeClipboardMedia::None
        } else {
            NativeClipboardMedia::Files(paths)
        };
    }
    NativeClipboardMedia::Binary {
        filename: filename.to_string(),
        mime_type: mime.to_string(),
        bytes: payload,
    }
}

/// Reads copied files or raw image payloads via caller-supplied `wl-paste` and `xclip` binary paths.
///
/// # Arguments
///
/// - `&str` - Wayland `wl-paste` executable name or path.
/// - `&str` - X11 `xclip` executable name or path.
///
/// # Returns
///
/// - `NativeClipboardMedia` - Extracted file list, binary image payload, or `NativeClipboardMedia::None`.
#[cfg(any(all(test, unix), target_os = "linux"))]
#[must_use]
pub(crate) fn read_linux_clipboard_media_with_bins(
    wl_paste_bin: &str,
    xclip_bin: &str,
) -> NativeClipboardMedia {
    if let Ok(list_out) = Command::new(wl_paste_bin)
        .arg(LINUX_ARG_LIST_TYPES)
        .output()
        && list_out.status.success()
    {
        let targets: String = String::from_utf8_lossy(&list_out.stdout).into_owned();
        if let Some((mime, name)) = select_linux_clipboard_mime_and_name(&targets)
            && let Ok(out) = Command::new(wl_paste_bin)
                .arg(LINUX_ARG_TYPE_FLAG)
                .arg(mime)
                .output()
            && out.status.success()
        {
            return decode_linux_clipboard_payload(mime, name, out.stdout);
        }
        return NativeClipboardMedia::None;
    }
    if let Ok(list_out) = Command::new(xclip_bin)
        .args([
            LINUX_ARG_SELECTION,
            LINUX_ARG_CLIPBOARD,
            LINUX_ARG_TYPE_FLAG,
            LINUX_ARG_TARGETS,
            LINUX_ARG_OUT_FLAG,
        ])
        .output()
        && list_out.status.success()
    {
        let targets: String = String::from_utf8_lossy(&list_out.stdout).into_owned();
        if let Some((mime, name)) = select_linux_clipboard_mime_and_name(&targets)
            && let Ok(out) = Command::new(xclip_bin)
                .args([
                    LINUX_ARG_SELECTION,
                    LINUX_ARG_CLIPBOARD,
                    LINUX_ARG_TYPE_FLAG,
                    mime,
                    LINUX_ARG_OUT_FLAG,
                ])
                .output()
            && out.status.success()
        {
            return decode_linux_clipboard_payload(mime, name, out.stdout);
        }
    }
    NativeClipboardMedia::None
}

/// Reads copied files or raw image payloads from Wayland (`wl-paste`) or X11 (`xclip`) clipboards on Linux.
///
/// # Returns
///
/// - `NativeClipboardMedia` - Extracted file list, binary image payload, or `NativeClipboardMedia::None`.
#[cfg(target_os = "linux")]
fn read_linux_clipboard_media() -> NativeClipboardMedia {
    read_linux_clipboard_media_with_bins(LINUX_TOOL_WL_PASTE, LINUX_TOOL_XCLIP)
}

/// Reads copied files, images, videos, or media items from the native desktop OS clipboard when available.
///
/// # Returns
///
/// - `NativeClipboardMedia` - Copied file paths, binary image payload, or `NativeClipboardMedia::None` when plain text should be pasted.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn read_native_clipboard_media() -> NativeClipboardMedia {
    #[cfg(target_os = "macos")]
    {
        read_macos_clipboard_media()
    }
    #[cfg(target_os = "windows")]
    {
        read_windows_clipboard_media()
    }
    #[cfg(target_os = "linux")]
    {
        read_linux_clipboard_media()
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        NativeClipboardMedia::None
    }
}

/// Recursively appends bounded sorted directory entries into `lines` when attaching a selected folder to chat.
///
/// # Arguments
///
/// - `&Path` - Current directory being enumerated.
/// - `usize` - Current zero-based nesting depth.
/// - `&mut usize` - Remaining entry budget across the traversal.
/// - `&mut Vec<String>` - Output summary lines accumulator.
#[cfg(not(target_arch = "wasm32"))]
fn collect_attachment_dir_lines(
    dir: &Path,
    depth: usize,
    remaining: &mut usize,
    lines: &mut Vec<String>,
) {
    if depth > ATTACHMENT_DIR_MAX_DEPTH || *remaining == 0 {
        return;
    }
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<(String, PathBuf, bool, u64)> = Vec::new();
    for entry_res in read_dir {
        let Ok(entry): Result<DirEntry, io::Error> = entry_res else {
            continue;
        };
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if ATTACHMENT_DIR_SKIP_NAMES.contains(&name.as_str()) {
            continue;
        }
        let path: PathBuf = entry.path();
        let is_dir: bool = path.is_dir();
        let size_bytes: u64 = if is_dir {
            0
        } else {
            entry.metadata().map(|m: fs::Metadata| m.len()).unwrap_or(0)
        };
        entries.push((name, path, is_dir, size_bytes));
    }
    entries.sort_by(
        |a: &(String, PathBuf, bool, u64), b: &(String, PathBuf, bool, u64)| {
            b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0))
        },
    );
    let indent: String = "  ".repeat(depth);
    for (name, path, is_dir, size_bytes) in entries.into_iter() {
        if *remaining == 0 {
            let trunc_lbl: &str = t(current_ui_locale(), I18N_KEY_STATE_TRUNCATED_INLINE);
            lines.push(format!("{indent}- … {trunc_lbl}"));
            break;
        }
        *remaining = remaining.saturating_sub(1);
        if is_dir {
            lines.push(format!("{indent}- {name}/"));
            collect_attachment_dir_lines(&path, depth + 1, remaining, lines);
        } else {
            lines.push(format!("{indent}- {name} ({size_bytes} B)"));
        }
    }
}

/// Summarizes a local directory into a bounded plain-text [`LlmMediaAttachment`] listing its tree structure.
///
/// # Arguments
///
/// - `&Path` - Local directory path to summarize.
///
/// # Returns
///
/// - `Result<LlmMediaAttachment, String>` - Encoded directory listing text attachment or I/O diagnostic error.
#[cfg(not(target_arch = "wasm32"))]
fn read_directory_attachment(path: &Path) -> Result<LlmMediaAttachment, String> {
    let dir_name: String = path
        .file_name()
        .and_then(OsStr::to_str)
        .filter(|s: &&str| !s.trim().is_empty())
        .unwrap_or(DEFAULT_ATTACHMENT_DIR_NAME)
        .to_string();
    let path_str: String = path.display().to_string();
    let dir_hdr: String = t_replace(
        current_ui_locale(),
        I18N_KEY_STATE_DIR_HEADER,
        &[(I18N_PH_PATH, path_str.as_str())],
    );
    let mut lines: Vec<String> = vec![dir_hdr, String::new()];
    let mut remaining: usize = ATTACHMENT_DIR_MAX_ENTRIES;
    collect_attachment_dir_lines(path, 0, &mut remaining, &mut lines);
    let mut summary: String = lines.join("\n");
    if summary.len() > MAX_ATTACHMENT_TEXT_BYTES {
        let mut cut: usize = MAX_ATTACHMENT_TEXT_BYTES;
        while cut > 0 && !summary.is_char_boundary(cut) {
            cut -= 1;
        }
        summary.truncate(cut);
    }
    Ok(LlmMediaAttachment::new(
        MIME_TEXT_PLAIN.to_string(),
        format!("{dir_name}/"),
        String::new(),
        summary,
    ))
}

/// Reads a local image, video, audio, PDF, UTF-8 text file, generic binary file, or directory listing into a bounded [`LlmMediaAttachment`] suitable for multimodal LLM wire APIs.
///
/// # Arguments
///
/// - `&Path` - Local file or directory path to read.
///
/// # Returns
///
/// - `Result<LlmMediaAttachment, String>` - Encoded attachment or diagnostic error.
pub(crate) fn read_attachment_from_path(path: &Path) -> Result<LlmMediaAttachment, String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if path.is_dir() {
            return read_directory_attachment(path);
        }
        let loc: AppLocale = current_ui_locale();
        let meta: fs::Metadata = fs::metadata(path).map_err(|err: io::Error| {
            let base: &str = t(loc, I18N_KEY_STATE_ERR_ATTACH_NOT_FOUND);
            format!("{base}: {err}")
        })?;
        let filename: String = path
            .file_name()
            .and_then(OsStr::to_str)
            .unwrap_or(DEFAULT_ATTACHMENT_FILENAME)
            .to_string();
        let (mime_type, kind): (&'static str, AttachmentMediaKind) =
            detect_attachment_mime_and_kind(path);
        let file_len: u64 = meta.len();
        if kind == AttachmentMediaKind::Image && file_len > MAX_ATTACHMENT_IMAGE_BYTES as u64 {
            let base: &str = t(loc, I18N_KEY_STATE_ERR_ATTACH_TOO_LARGE);
            return Err(format!(
                "{base} ({file_len} / {MAX_ATTACHMENT_IMAGE_BYTES})"
            ));
        }
        if matches!(
            kind,
            AttachmentMediaKind::Video
                | AttachmentMediaKind::Audio
                | AttachmentMediaKind::Pdf
                | AttachmentMediaKind::Binary
        ) && file_len > MAX_ATTACHMENT_BINARY_INLINE_BYTES as u64
        {
            let metadata_summary: String =
                format_binary_attachment_metadata(kind, &filename, mime_type, file_len, Some(path));
            return Ok(LlmMediaAttachment::new(
                mime_type.to_string(),
                filename,
                String::new(),
                metadata_summary,
            ));
        }
        let raw_bytes: Vec<u8> = fs::read(path).map_err(|err: io::Error| {
            let base: &str = t(loc, I18N_KEY_STATE_ERR_ATTACH_NOT_FOUND);
            format!("{base}: {err}")
        })?;
        build_attachment_from_bytes(&filename, mime_type, &raw_bytes, Some(path))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _: &Path = path;
        Err(t(current_ui_locale(), I18N_KEY_STATE_ERR_ATTACH_WASM).to_string())
    }
}

/// Launches a blocking OS native file-or-directory selection dialog intended to execute strictly on a background worker thread.
///
/// # Arguments
///
/// - `&Path` - Suggested starting directory for the OS picker dialog.
///
/// # Returns
///
/// - `Result<Option<String>, String>` - Selected absolute path, `Ok(None)` when cancelled, or platform diagnostic error.
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_os = "android"))]
#[cfg(not(target_os = "ios"))]
pub(crate) fn pick_native_attachment_file_dialog(
    initial_dir: &Path,
) -> Result<Option<String>, String> {
    #[cfg(target_os = "macos")]
    {
        let start_str: String = initial_dir.to_string_lossy().into_owned();
        let jxa_res: Result<Output, io::Error> = Command::new(OS_TOOL_OSASCRIPT)
            .arg(OS_ARG_LANG_FLAG)
            .arg(OS_ARG_JAVASCRIPT)
            .arg(OS_ARG_EXPR_FLAG)
            .arg(OS_SCRIPT_MACOS_JXA_ATTACH)
            .arg(OS_ARG_END_OPTS)
            .arg(&start_str)
            .output();
        if let Ok(output) = jxa_res
            && output.status.success()
        {
            let chosen: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
            return Ok(if chosen.is_empty() {
                None
            } else {
                Some(chosen)
            });
        }
        let output: Output = Command::new(OS_TOOL_OSASCRIPT)
            .arg(OS_ARG_EXPR_FLAG)
            .arg(OS_SCRIPT_MACOS_APPLESCRIPT_ATTACH)
            .arg(OS_ARG_END_OPTS)
            .arg(&start_str)
            .output()
            .map_err(|err: io::Error| {
                let base: &str = t(
                    current_ui_locale(),
                    I18N_KEY_STATE_ERR_FILE_PICKER_UNAVAILABLE,
                );
                format!("{base}: {err}")
            })?;
        if !output.status.success() {
            return Ok(None);
        }
        let chosen: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if chosen.is_empty() {
            Ok(None)
        } else {
            Ok(Some(chosen))
        }
    }
    #[cfg(all(
        unix,
        not(target_os = "macos"),
        not(target_os = "android"),
        not(target_os = "ios")
    ))]
    {
        let start_arg: String = format!("--filename={}/", initial_dir.to_string_lossy());
        let output: Output = match Command::new(OS_TOOL_ZENITY)
            .arg(OS_ARG_ZENITY_FILE)
            .arg(&start_arg)
            .output()
        {
            Ok(out) => out,
            Err(zenity_err) => Command::new(OS_TOOL_KDIALOG)
                .arg(OS_ARG_KDIALOG_FILE)
                .arg(initial_dir)
                .output()
                .map_err(|kdialog_err: io::Error| {
                    let base: &str = t(
                        current_ui_locale(),
                        I18N_KEY_STATE_ERR_FILE_PICKER_UNAVAILABLE,
                    );
                    format!("{base}: zenity={zenity_err}; kdialog={kdialog_err}")
                })?,
        };
        if !output.status.success() {
            return Ok(None);
        }
        let chosen: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if chosen.is_empty() {
            Ok(None)
        } else {
            Ok(Some(chosen))
        }
    }
    #[cfg(target_os = "windows")]
    {
        let _: &Path = initial_dir;
        let output: Output = Command::new(OS_TOOL_POWERSHELL)
            .args([
                OS_ARG_PS_NOPROFILE,
                OS_ARG_PS_COMMAND,
                OS_SCRIPT_PS_PICK_FILE,
            ])
            .output()
            .map_err(|err: io::Error| {
                let base: &str = t(
                    current_ui_locale(),
                    I18N_KEY_STATE_ERR_FILE_PICKER_UNAVAILABLE,
                );
                format!("{base}: {err}")
            })?;
        if !output.status.success() {
            return Ok(None);
        }
        let chosen: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if chosen.is_empty() {
            Ok(None)
        } else {
            Ok(Some(chosen))
        }
    }
}

/// Converts a [`ChatMessageData`] slice paired with per-message timelines, reasoning traces, and dynamic blocks into [`ExportMessageRecord`] entries.
///
/// # Arguments
///
/// - `&[ChatMessageData]` - Ordered chat messages.
/// - `&BTreeMap<String, Vec<ChatTimelineSegment>>` - Chronological segment timelines keyed by message ID.
/// - `&BTreeMap<String, String>` - Model thinking/reasoning traces keyed by message ID.
/// - `&BTreeMap<String, Vec<DynamicUiBlock>>` - Mounted dynamic UI blocks keyed by message ID.
///
/// # Returns
///
/// - `Vec<ExportMessageRecord>` - Complete chronological message records ready for [`ConversationExportInput`].
#[must_use]
pub(crate) fn build_export_messages(
    messages: &[ChatMessageData],
    timelines: &BTreeMap<String, Vec<ChatTimelineSegment>>,
    reasonings: &BTreeMap<String, String>,
    blocks_by_msg: &BTreeMap<String, Vec<DynamicUiBlock>>,
) -> Vec<ExportMessageRecord> {
    let mut export_msgs: Vec<ExportMessageRecord> = Vec::with_capacity(messages.len());
    for msg in messages.iter() {
        let role_str: &str = match msg.get_role() {
            ChatRole::User => EXPORT_ROLE_USER,
            ChatRole::Assistant => EXPORT_ROLE_ASSISTANT,
            ChatRole::System => EXPORT_ROLE_SYSTEM,
        };
        let author_str: String = match msg.get_role() {
            ChatRole::User => CHAT_AUTHOR_USER.to_string(),
            ChatRole::Assistant => msg.get_author().clone(),
            ChatRole::System => CHAT_AUTHOR_CLIENT.to_string(),
        };
        let msg_id: &str = msg.get_id().as_str();
        let timeline: Vec<ChatTimelineSegment> = timelines.get(msg_id).cloned().unwrap_or_default();
        let reasoning: String = reasonings.get(msg_id).cloned().unwrap_or_default();
        let dynamic_blocks: Vec<DynamicUiBlock> =
            blocks_by_msg.get(msg_id).cloned().unwrap_or_default();
        let attachments: Vec<ExportAttachmentMeta> = msg
            .get_attachments()
            .iter()
            .map(|att: &ChatAttachment| {
                ExportAttachmentMeta::new(att.get_name().clone(), att.get_mime().clone(), 0)
            })
            .collect();
        let citations: Vec<ExportCitation> = msg
            .get_citations()
            .iter()
            .map(|cit: &CitationSource| {
                ExportCitation::new(cit.get_title().clone(), cit.get_url().clone())
            })
            .collect();
        let mut rec: ExportMessageRecord = ExportMessageRecord::new(
            msg.get_id().clone(),
            role_str.to_string(),
            author_str,
            msg.get_timestamp().clone(),
            msg.get_content().clone(),
        );
        let _: &mut ExportMessageRecord = rec
            .set_reasoning(reasoning)
            .set_timeline(timeline)
            .set_dynamic_blocks(dynamic_blocks)
            .set_attachments(attachments)
            .set_citations(citations);
        export_msgs.push(rec);
    }
    export_msgs
}

/// Appends a streaming model reasoning delta onto `timeline` at its exact chronological arrival position.
///
/// # Arguments
///
/// - `&mut Vec<ChatTimelineSegment>` - Mutable chronological timeline segments.
/// - `&str` - Newly arrived reasoning delta chunk.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) fn push_timeline_reasoning_delta(timeline: &mut Vec<ChatTimelineSegment>, chunk: &str) {
    if chunk.is_empty() {
        return;
    }
    if let Some(ChatTimelineSegment::Reasoning { text }) = timeline.last_mut() {
        text.push_str(chunk);
        return;
    }
    if chunk.trim().is_empty() {
        return;
    }
    let cleaned: &str = if timeline.is_empty() {
        chunk
    } else {
        chunk.trim_start_matches(['\r', '\n'])
    };
    if !cleaned.is_empty() {
        timeline.push(ChatTimelineSegment::Reasoning {
            text: cleaned.to_string(),
        });
    }
}

/// Appends a streaming assistant Markdown delta onto `timeline` at its exact chronological arrival position.
///
/// # Arguments
///
/// - `&mut Vec<ChatTimelineSegment>` - Mutable chronological timeline segments.
/// - `&str` - Newly arrived assistant text delta chunk.
pub(crate) fn push_timeline_text_delta(timeline: &mut Vec<ChatTimelineSegment>, chunk: &str) {
    if chunk.is_empty() {
        return;
    }
    if let Some(ChatTimelineSegment::Text { markdown }) = timeline.last_mut() {
        markdown.push_str(chunk);
        return;
    }
    if chunk.trim().is_empty() {
        return;
    }
    let cleaned: &str = if timeline.is_empty() {
        chunk
    } else {
        chunk.trim_start_matches(['\r', '\n'])
    };
    if !cleaned.is_empty() {
        timeline.push(ChatTimelineSegment::Text {
            markdown: cleaned.to_string(),
        });
    }
}

/// Appends a [`ChatTimelineSegment::Call`] reference onto `timeline` at its first arrival position without moving an existing call entry.
///
/// # Arguments
///
/// - `&mut Vec<ChatTimelineSegment>` - Mutable chronological timeline segments.
/// - `&str` - Stable [`AgentCallRecord`] correlation identifier.
pub(crate) fn push_timeline_call(timeline: &mut Vec<ChatTimelineSegment>, call_id: &str) {
    if call_id.trim().is_empty() {
        return;
    }
    let already_present: bool = timeline.iter().any(|seg: &ChatTimelineSegment| match seg {
        ChatTimelineSegment::Call { call_id: existing } => existing.as_str() == call_id,
        _ => false,
    });
    if !already_present {
        timeline.push(ChatTimelineSegment::Call {
            call_id: call_id.to_string(),
        });
    }
}

/// Appends a [`ChatTimelineSegment::DynamicBlock`] reference onto `timeline` at its first arrival position without duplicating indices.
///
/// # Arguments
///
/// - `&mut Vec<ChatTimelineSegment>` - Mutable chronological timeline segments.
/// - `usize` - Zero-based dynamic block index in the turn's block list.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) fn push_timeline_dynamic_block(
    timeline: &mut Vec<ChatTimelineSegment>,
    block_index: usize,
) {
    let already_present: bool = timeline.iter().any(|seg: &ChatTimelineSegment| match seg {
        ChatTimelineSegment::DynamicBlock { block_index: idx } => *idx == block_index,
        _ => false,
    });
    if !already_present {
        timeline.push(ChatTimelineSegment::DynamicBlock { block_index });
    }
}

/// Reconciles a completed turn's live chronological timeline against its persisted dynamic blocks, call records, reasoning, and final reply text so zero content is ever lost or duplicated.
///
/// # Arguments
///
/// - `Vec<ChatTimelineSegment>` - Chronological segments captured during live streaming.
/// - `(&str, &str)` - Tuple of `(final_body_markdown, final_reasoning_text)`.
/// - `&[AgentCallRecord]` - Completed call records bound to this message.
/// - `&[DynamicUiBlock]` - Live dynamically mounted UI blocks in original live index order.
/// - `&[DynamicUiBlock]` - Final persisted inline UI blocks stored in `message_blocks[msg_id]`.
///
/// # Returns
///
/// - `Vec<ChatTimelineSegment>` - Final chronological timeline ready for persistence and rendering.
#[must_use]
pub(crate) fn reconcile_final_timeline(
    live_timeline: Vec<ChatTimelineSegment>,
    body_and_reasoning: (&str, &str),
    final_call_records: &[AgentCallRecord],
    mounted_dynamic_blocks: &[DynamicUiBlock],
    persisted_blocks: &[DynamicUiBlock],
) -> Vec<ChatTimelineSegment> {
    let (body, final_reasoning): (&str, &str) = body_and_reasoning;
    let mut mapped_live_blocks: Vec<Option<usize>> =
        Vec::with_capacity(mounted_dynamic_blocks.len());
    let mut used_persisted_indices: BTreeSet<usize> = BTreeSet::new();
    for live_blk in mounted_dynamic_blocks.iter() {
        let found: Option<usize> = persisted_blocks
            .iter()
            .enumerate()
            .find(|(idx, cand): &(usize, &DynamicUiBlock)| {
                !used_persisted_indices.contains(idx) && *cand == live_blk
            })
            .map(|(idx, _): (usize, &DynamicUiBlock)| idx);
        if let Some(idx) = found {
            let _: bool = used_persisted_indices.insert(idx);
        }
        mapped_live_blocks.push(found);
    }
    let mut out: Vec<ChatTimelineSegment> = Vec::with_capacity(live_timeline.len() + 4);
    let mut referenced_blocks: BTreeSet<usize> = BTreeSet::new();
    for seg in live_timeline.into_iter() {
        match seg {
            ChatTimelineSegment::DynamicBlock { block_index } => {
                if let Some(Some(mapped_idx)) = mapped_live_blocks.get(block_index)
                    && referenced_blocks.insert(*mapped_idx)
                {
                    out.push(ChatTimelineSegment::DynamicBlock {
                        block_index: *mapped_idx,
                    });
                }
            }
            ChatTimelineSegment::Reasoning { text } => {
                if !text.trim().is_empty() {
                    out.push(ChatTimelineSegment::Reasoning { text });
                }
            }
            ChatTimelineSegment::Text { markdown } => {
                if !markdown.trim().is_empty() {
                    out.push(ChatTimelineSegment::Text { markdown });
                }
            }
            ChatTimelineSegment::Call { call_id } => {
                push_timeline_call(&mut out, &call_id);
            }
        }
    }
    let has_reasoning_seg: bool = out
        .iter()
        .any(|seg: &ChatTimelineSegment| matches!(seg, ChatTimelineSegment::Reasoning { .. }));
    if !has_reasoning_seg && !final_reasoning.trim().is_empty() {
        out.insert(
            0,
            ChatTimelineSegment::Reasoning {
                text: final_reasoning.to_string(),
            },
        );
    }
    let has_text_seg: bool = out
        .iter()
        .any(|seg: &ChatTimelineSegment| matches!(seg, ChatTimelineSegment::Text { .. }));
    if !has_text_seg && !body.trim().is_empty() {
        out.push(ChatTimelineSegment::Text {
            markdown: body.to_string(),
        });
    }
    for rec in final_call_records.iter() {
        push_timeline_call(&mut out, rec.get_id());
    }
    for idx in 0..persisted_blocks.len() {
        if referenced_blocks.insert(idx) {
            out.push(ChatTimelineSegment::DynamicBlock { block_index: idx });
        }
    }
    out
}

/// Removes resolved `ApprovalGate` blocks matching `approval_id` from `blocks_map` and remaps surviving `DynamicBlock` indices in `timelines_map`.
///
/// # Arguments
///
/// - `&str` - Resolved approval identifier to prune.
/// - `&mut BTreeMap<String, Vec<DynamicUiBlock>>` - Per-message dynamic block map to update in place.
/// - `&mut BTreeMap<String, Vec<ChatTimelineSegment>>` - Per-message chronological timeline map to keep index-consistent.
pub(crate) fn prune_approval_gates_from_blocks_and_timelines(
    approval_id: &str,
    blocks_map: &mut BTreeMap<String, Vec<DynamicUiBlock>>,
    timelines_map: &mut BTreeMap<String, Vec<ChatTimelineSegment>>,
) {
    let msg_ids: Vec<String> = blocks_map.keys().cloned().collect();
    for msg_id in msg_ids.into_iter() {
        if let Some(list) = blocks_map.get_mut(&msg_id) {
            let mut remap: Vec<Option<usize>> = Vec::with_capacity(list.len());
            let mut kept: Vec<DynamicUiBlock> = Vec::with_capacity(list.len());
            for blk in list.drain(..) {
                let is_target_gate: bool = matches!(
                    &blk,
                    DynamicUiBlock::ApprovalGate {
                        approval_id: bid, ..
                    } if bid.as_str() == approval_id
                );
                if is_target_gate {
                    remap.push(None);
                } else {
                    let next_idx: usize = kept.len();
                    remap.push(Some(next_idx));
                    kept.push(blk);
                }
            }
            *list = kept;
            if let Some(tl) = timelines_map.get_mut(&msg_id) {
                let mut updated_tl: Vec<ChatTimelineSegment> = Vec::with_capacity(tl.len());
                for seg in tl.drain(..) {
                    match seg {
                        ChatTimelineSegment::DynamicBlock { block_index } => {
                            if let Some(Some(new_idx)) = remap.get(block_index) {
                                updated_tl.push(ChatTimelineSegment::DynamicBlock {
                                    block_index: *new_idx,
                                });
                            }
                        }
                        other => updated_tl.push(other),
                    }
                }
                *tl = updated_tl;
            }
        }
    }
    blocks_map.retain(|_: &String, list: &mut Vec<DynamicUiBlock>| !list.is_empty());
}

/// Serializes shell command text and working directory into a compact JSON argument payload for [`AgentCallRecord`] cards.
///
/// # Arguments
///
/// - `&str` - Executed shell command string.
/// - `&str` - Execution working directory path.
///
/// # Returns
///
/// - `String` - Compact JSON string encoding `command` and optional `cwd`.
#[must_use]
pub(crate) fn format_command_call_input_json(command: &str, cwd: &str) -> String {
    let mut obj: Map<String, Value> = Map::new();
    let _: Option<Value> = obj.insert(JKEY_COMMAND.to_string(), Value::String(command.to_string()));
    if !cwd.trim().is_empty() {
        let _: Option<Value> = obj.insert(JKEY_CWD.to_string(), Value::String(cwd.to_string()));
    }
    Value::Object(obj).to_string()
}

/// Formats a [`CommandExecutionOutcome`] into readable multi-line output text preserving exit code, duration, cwd, stdout, and stderr up to [`COMMAND_CALL_RECORD_OUTPUT_MAX_CHARS`].
///
/// # Arguments
///
/// - `&CommandExecutionOutcome` - Completed shell command outcome.
///
/// # Returns
///
/// - `String` - Human-readable multi-line output summary for collapsible [`AgentCallRecord`] cards.
#[must_use]
pub(crate) fn format_command_call_output_text(outcome: &CommandExecutionOutcome) -> String {
    let mut sections: Vec<String> = Vec::with_capacity(3);
    let header: String = if outcome.get_cwd().trim().is_empty() {
        format!(
            "exit code: {} ({}ms)",
            outcome.get_exit_code(),
            outcome.get_duration_ms()
        )
    } else {
        format!(
            "exit code: {} ({}ms) · cwd: {}",
            outcome.get_exit_code(),
            outcome.get_duration_ms(),
            outcome.get_cwd()
        )
    };
    sections.push(header);
    let stdout_raw: &str = outcome.get_stdout().as_str();
    let stderr_raw: &str = outcome.get_stderr().as_str();
    let has_stdout: bool = !stdout_raw.trim().is_empty();
    let has_stderr: bool = !stderr_raw.trim().is_empty();
    if has_stdout && has_stderr {
        sections.push(format!("[stdout]\n{stdout_raw}"));
        sections.push(format!("[stderr]\n{stderr_raw}"));
    } else if has_stdout {
        sections.push(stdout_raw.to_string());
    } else if has_stderr {
        sections.push(format!("[stderr]\n{stderr_raw}"));
    } else {
        sections.push(CMD_CALL_NO_OUTPUT.to_string());
    }
    let combined: String = sections.join("\n\n");
    ProviderStepResponse::budget_tool_output(&combined, COMMAND_CALL_RECORD_OUTPUT_MAX_CHARS)
}

/// Derives the source tag (`"git"` vs `"shell"`) and compact header target label (`git clone ...` vs `$ <cmd>`) for a direct command [`AgentCallRecord`].
///
/// # Arguments
///
/// - `&str` - Executed command string.
///
/// # Returns
///
/// - `(&'static str, String)` - Tuple of `(source_label, display_target_name)`.
#[must_use]
pub(crate) fn format_command_call_target_label(command: &str) -> (&'static str, String) {
    let trimmed: &str = command.trim();
    if trimmed
        .to_ascii_lowercase()
        .starts_with(CMD_GIT_CLONE_PREFIX)
    {
        (CALL_SOURCE_GIT, trimmed.to_string())
    } else {
        (CALL_SOURCE_SHELL, format!("$ {trimmed}"))
    }
}

/// Evaluates whether a background voice download progress tick should emit an event to the UI thread (throttled to 250ms except on stage change or completion).
///
/// # Arguments
///
/// - `Instant` - Monotonic timestamp of the incoming progress callback.
/// - `&mut Option<Instant>` - Last emitted progress timestamp, updated when emitting.
/// - `&mut String` - Last emitted stage label, updated when emitting.
/// - `u64` - Completed byte count.
/// - `Option<u64>` - Optional known total byte count.
/// - `&str` - Current download stage label.
///
/// # Returns
///
/// - `bool` - `true` when this progress update should be forwarded to the UI channel.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn should_emit_voice_download_progress(
    now_tick: Instant,
    last_emit: &mut Option<Instant>,
    last_stage: &mut String,
    done: u64,
    total: Option<u64>,
    stage: &str,
) -> bool {
    let stage_changed: bool = stage != last_stage.as_str();
    let finished: bool = total.is_some_and(|t: u64| t > 0 && done >= t);
    let elapsed_ok: bool = last_emit
        .is_none_or(|prev: Instant| now_tick.duration_since(prev) >= Duration::from_millis(250));
    if !stage_changed && !finished && !elapsed_ok {
        return false;
    }
    *last_emit = Some(now_tick);
    *last_stage = stage.to_string();
    true
}

/// Returns `true` when two [`SessionSnapshotRecord`] values hold identical canonical session state, ignoring `id`, `label`, `trigger`, `created_at`, and `created_epoch_ms`.
///
/// # Arguments
///
/// - `&SessionSnapshotRecord` - First snapshot record.
/// - `&SessionSnapshotRecord` - Second snapshot record.
///
/// # Returns
///
/// - `bool` - `true` when every captured payload field matches.
#[must_use]
pub(crate) fn snapshot_records_share_canonical_state(
    left: &SessionSnapshotRecord,
    right: &SessionSnapshotRecord,
) -> bool {
    let mut norm_left: SessionSnapshotRecord = left.clone();
    let _: &mut SessionSnapshotRecord = norm_left
        .set_id(String::new())
        .set_label(String::new())
        .set_trigger(SessionSnapshotTrigger::Manual)
        .set_created_at(String::new())
        .set_created_epoch_ms(0);
    let mut norm_right: SessionSnapshotRecord = right.clone();
    let _: &mut SessionSnapshotRecord = norm_right
        .set_id(String::new())
        .set_label(String::new())
        .set_trigger(SessionSnapshotTrigger::Manual)
        .set_created_at(String::new())
        .set_created_epoch_ms(0);
    norm_left == norm_right
}

/// Returns the UTF-8 byte offset immediately following the first `cluster_index` extended grapheme clusters in `text`.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 text string.
/// - `usize` - Number of leading extended grapheme clusters to skip.
///
/// # Returns
///
/// - `usize` - Exclusive byte offset clamped to `text.len()` on a valid grapheme boundary.
#[must_use]
fn grapheme_byte_offset(text: &str, cluster_index: usize) -> usize {
    let mut cursor: usize = 0;
    let mut seen: usize = 0;
    while cursor < text.len() && seen < cluster_index {
        let next: usize = GlyphKey::next_grapheme_boundary(text, cursor);
        if next <= cursor {
            break;
        }
        cursor = next;
        seen += 1;
    }
    cursor
}

/// Counts extended grapheme clusters in `text` using `euv`'s canonical grapheme boundary walker.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 text string.
///
/// # Returns
///
/// - `usize` - Number of extended grapheme clusters in `text`.
#[must_use]
pub(crate) fn grapheme_count(text: &str) -> usize {
    let mut cursor: usize = 0;
    let mut count: usize = 0;
    while cursor < text.len() {
        let next: usize = GlyphKey::next_grapheme_boundary(text, cursor);
        if next <= cursor {
            break;
        }
        cursor = next;
        count += 1;
    }
    count
}

/// Returns a prefix slice of `text` containing at most `max_clusters` extended grapheme clusters without splitting inside a cluster.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 text string.
/// - `usize` - Maximum number of leading extended grapheme clusters to retain.
///
/// # Returns
///
/// - `&str` - Grapheme-aligned prefix slice of `text`.
#[must_use]
pub(crate) fn take_graphemes(text: &str, max_clusters: usize) -> &str {
    let end: usize = grapheme_byte_offset(text, max_clusters);
    &text[..end]
}

/// Returns a suffix slice of `text` containing at most `max_clusters` trailing extended grapheme clusters without splitting inside a cluster.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 text string.
/// - `usize` - Maximum number of trailing extended grapheme clusters to retain.
///
/// # Returns
///
/// - `&str` - Grapheme-aligned suffix slice of `text`.
#[must_use]
pub(crate) fn take_graphemes_tail(text: &str, max_clusters: usize) -> &str {
    let total: usize = grapheme_count(text);
    if total <= max_clusters {
        return text;
    }
    let skip: usize = total.saturating_sub(max_clusters);
    let start: usize = grapheme_byte_offset(text, skip);
    &text[start..]
}

/// Parses a persisted `UserPreferences::sandbox_network` string into a [`SandboxNetworkPolicy`] (fail-closed to [`SandboxNetworkPolicy::DenyAll`]).
///
/// # Arguments
///
/// - `&str` - Persisted network policy string (`deny_all`, `loopback_only`, `allow_all`, or `allow_hosts:a,b`).
///
/// # Returns
///
/// - `SandboxNetworkPolicy` - Parsed egress policy (defaults fail-closed to `DenyAll`).
#[must_use]
pub(crate) fn parse_sandbox_network_preference(raw: &str) -> SandboxNetworkPolicy {
    let trimmed: &str = raw.trim();
    let lower: String = trimmed.to_ascii_lowercase();
    if lower.is_empty() || lower == SB_NET_KEY_DENY_ALL {
        return SandboxNetworkPolicy::DenyAll;
    }
    if lower == SB_NET_KEY_LOOPBACK || lower == SB_NET_KEY_LOOPBACK_SHORT {
        return SandboxNetworkPolicy::LoopbackOnly;
    }
    if lower == SB_NET_KEY_ALLOW_ALL {
        return SandboxNetworkPolicy::AllowAll;
    }
    if lower.starts_with(SB_NET_PREFIX_ALLOW_HOSTS) {
        let rest: &str = &trimmed[SB_NET_PREFIX_ALLOW_HOSTS.len()..];
        let mut hosts: Vec<String> = Vec::new();
        for part in rest.split(',') {
            let host: &str = part.trim();
            if !host.is_empty()
                && !host.contains('\0')
                && !hosts.iter().any(|h: &String| h.eq_ignore_ascii_case(host))
            {
                hosts.push(host.to_ascii_lowercase());
            }
        }
        if hosts.is_empty() {
            return SandboxNetworkPolicy::DenyAll;
        }
        return SandboxNetworkPolicy::AllowHosts(hosts);
    }
    SandboxNetworkPolicy::DenyAll
}

/// Serializes a [`SandboxNetworkPolicy`] into the canonical persisted `UserPreferences::sandbox_network` string.
///
/// # Arguments
///
/// - `&SandboxNetworkPolicy` - Policy variant to serialize.
///
/// # Returns
///
/// - `String` - Canonical preference string.
#[must_use]
pub(crate) fn format_sandbox_network_preference(policy: &SandboxNetworkPolicy) -> String {
    match policy {
        SandboxNetworkPolicy::DenyAll => SB_NET_KEY_DENY_ALL.to_string(),
        SandboxNetworkPolicy::LoopbackOnly => SB_NET_KEY_LOOPBACK.to_string(),
        SandboxNetworkPolicy::AllowAll => SB_NET_KEY_ALLOW_ALL.to_string(),
        SandboxNetworkPolicy::AllowHosts(hosts) => {
            let mut clean: Vec<String> = Vec::with_capacity(hosts.len());
            for raw in hosts {
                let host: &str = raw.trim();
                if !host.is_empty()
                    && !host.contains('\0')
                    && !clean.iter().any(|h: &String| h.eq_ignore_ascii_case(host))
                {
                    clean.push(host.to_ascii_lowercase());
                }
            }
            if clean.is_empty() {
                SB_NET_KEY_DENY_ALL.to_string()
            } else {
                format!("{SB_NET_PREFIX_ALLOW_HOSTS}{}", clean.join(","))
            }
        }
    }
}

/// Builds a [`SandboxPolicy`] by applying persisted `UserPreferences` fields onto `base` without discarding unpersisted limits or command rules.
///
/// # Arguments
///
/// - `&Path` - Active workspace root directory.
/// - `&UserPreferences` - Sanitized user preferences providing persisted sandbox fields.
/// - `&SandboxPolicy` - Existing baseline policy supplying command lists, env rules, and resource limits.
/// - `bool` - When `true`, preserves an already-confirmed `FullAccess` or `Disabled` mode from `base`; when `false`, downgrades unconfirmed persisted bypass modes fail-closed to `WorkspaceWrite`.
///
/// # Returns
///
/// - `SandboxPolicy` - Effective updated sandbox policy.
#[must_use]
pub(crate) fn build_sandbox_policy_from_preferences(
    workspace_root: &Path,
    prefs: &UserPreferences,
    base: &SandboxPolicy,
    preserve_confirmed_bypass: bool,
) -> SandboxPolicy {
    let mut policy: SandboxPolicy = base.clone();
    let read_paths: Vec<PathBuf> = prefs
        .get_sandbox_allowed_read_paths()
        .iter()
        .map(PathBuf::from)
        .collect();
    let write_paths: Vec<PathBuf> = prefs
        .get_sandbox_allowed_write_paths()
        .iter()
        .map(PathBuf::from)
        .collect();
    let denied_paths: Vec<PathBuf> = prefs
        .get_sandbox_denied_paths()
        .iter()
        .map(PathBuf::from)
        .collect();
    let network: SandboxNetworkPolicy =
        parse_sandbox_network_preference(prefs.get_sandbox_network());
    let parsed_mode: SandboxMode =
        SandboxMode::parse(prefs.get_sandbox_mode()).unwrap_or(SandboxMode::WorkspaceWrite);
    let (eff_mode, full_ok, dis_ok): (SandboxMode, bool, bool) = match parsed_mode {
        SandboxMode::FullAccess => {
            if preserve_confirmed_bypass
                && base.get_mode() == SandboxMode::FullAccess
                && base.get_full_access_confirmed()
            {
                (SandboxMode::FullAccess, true, false)
            } else {
                (SandboxMode::WorkspaceWrite, false, false)
            }
        }
        SandboxMode::Disabled => {
            if preserve_confirmed_bypass
                && base.get_mode() == SandboxMode::Disabled
                && base.get_disabled_override()
            {
                (SandboxMode::Disabled, false, true)
            } else {
                (SandboxMode::WorkspaceWrite, false, false)
            }
        }
        other => (other, false, false),
    };
    let _: &mut SandboxPolicy = policy
        .set_workspace_root(workspace_root.to_path_buf())
        .set_mode(eff_mode)
        .set_full_access_confirmed(full_ok)
        .set_disabled_override(dis_ok)
        .set_allowed_read_paths(read_paths)
        .set_allowed_write_paths(write_paths)
        .set_denied_paths(denied_paths)
        .set_network(network)
        .set_require_os_isolation(prefs.get_sandbox_require_os_isolation());
    policy
}

/// Returns `true` when `raw_cwd` is a safe workspace-relative working directory (no NUL bytes, root prefix, or `..`).
///
/// # Arguments
///
/// - `&str` - Candidate remote working directory string.
///
/// # Returns
///
/// - `bool` - `true` when safe to forward in a remote `ExecuteCommand` or `GitClone` RPC request.
#[must_use]
pub(crate) fn is_safe_remote_cwd(raw_cwd: &str) -> bool {
    let trimmed: &str = raw_cwd.trim();
    if trimmed.is_empty() {
        return true;
    }
    if trimmed.contains('\0')
        || trimmed.starts_with('~')
        || trimmed.starts_with('/')
        || trimmed.starts_with('\\')
    {
        return false;
    }
    let bytes: &[u8] = trimmed.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' {
        return false;
    }
    if Path::new(trimmed).is_absolute() {
        return false;
    }
    !trimmed.split(['/', '\\']).any(|seg: &str| seg == "..")
}

/// Returns `true` when `path` denotes a filesystem root (`/` on Unix or drive/share root on Windows).
///
/// # Arguments
///
/// - `&Path` - Canonicalized filesystem path.
///
/// # Returns
///
/// - `bool` - `true` when `path` has no parent directory.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn path_is_filesystem_root(path: &Path) -> bool {
    path.parent().is_none()
}

/// Collects the component [`OsStr`] slices of `path` without naming `std::path::Component` directly.
///
/// # Arguments
///
/// - `&Path` - Canonicalized filesystem path.
///
/// # Returns
///
/// - `Vec<&OsStr>` - Ordered raw component slices.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn path_os_parts(path: &Path) -> Vec<&OsStr> {
    let mut parts: Vec<&OsStr> = Vec::new();
    for comp in path.components() {
        parts.push(comp.as_os_str());
    }
    parts
}

/// Compares two path component slices using host platform case semantics (case-insensitive on macOS and Windows).
///
/// # Arguments
///
/// - `&OsStr` - Left component slice.
/// - `&OsStr` - Right component slice.
///
/// # Returns
///
/// - `bool` - `true` when both components match under platform rules.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn path_os_part_eq(left: &OsStr, right: &OsStr) -> bool {
    if SB_STATE_CASE_INSENSITIVE_PATHS
        && let (Some(l_str), Some(r_str)) = (left.to_str(), right.to_str())
    {
        return l_str.to_lowercase() == r_str.to_lowercase();
    }
    left == right
}

/// Checks whether `target` equals or resides strictly inside `root` using component-aware, host-case-normalized matching.
///
/// # Arguments
///
/// - `&Path` - Canonicalized target path.
/// - `&Path` - Canonicalized root boundary.
///
/// # Returns
///
/// - `bool` - `true` when `target` is inside `root`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn path_within_app(target: &Path, root: &Path) -> bool {
    let r_parts: Vec<&OsStr> = path_os_parts(root);
    let t_parts: Vec<&OsStr> = path_os_parts(target);
    if r_parts.is_empty() || t_parts.len() < r_parts.len() {
        return false;
    }
    r_parts
        .iter()
        .zip(t_parts.iter())
        .all(|(rc, tc): (&&OsStr, &&OsStr)| path_os_part_eq(tc, rc))
}

/// Checks whether two canonicalized paths are equal using host-case-normalized component matching.
///
/// # Arguments
///
/// - `&Path` - Left canonicalized path.
/// - `&Path` - Right canonicalized path.
///
/// # Returns
///
/// - `bool` - `true` when both paths have matching components.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn path_eq_app(left: &Path, right: &Path) -> bool {
    let l_parts: Vec<&OsStr> = path_os_parts(left);
    let r_parts: Vec<&OsStr> = path_os_parts(right);
    l_parts.len() == r_parts.len()
        && l_parts
            .iter()
            .zip(r_parts.iter())
            .all(|(lc, rc): (&&OsStr, &&OsStr)| path_os_part_eq(lc, rc))
}

/// Canonicalizes non-empty entries in `allowed_roots`, expanding leading `~` and skipping invalid or filesystem-root entries.
///
/// # Arguments
///
/// - `&Path` - Base directory for resolving relative entries.
/// - `&[String]` - Configured allowed workspace root strings.
///
/// # Returns
///
/// - `Vec<PathBuf>` - Canonicalized non-root allowed workspace directories.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn canonicalize_allowed_workspace_roots(
    current_root: &Path,
    allowed_roots: &[String],
) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::with_capacity(allowed_roots.len());
    for raw in allowed_roots {
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() || trimmed.contains('\0') {
            continue;
        }
        let expanded: PathBuf = resolve_candidate_workspace_path(current_root, trimmed);
        if let Ok(canon) = SandboxEngine::canonicalize_path(current_root, &expanded)
            && !path_is_filesystem_root(&canon)
        {
            out.push(canon);
        }
    }
    out
}

/// Validates and canonicalizes a candidate local workspace directory against root/home guards, `allowed_workspace_roots`, and LLM-escape confinement.
///
/// # Arguments
///
/// - `&Path` - Currently active workspace root directory.
/// - `&str` - Raw candidate directory string.
/// - `&[String]` - Persisted `UserPreferences::allowed_workspace_roots`.
/// - `Option<&Path>` - Optional configured persistent user home directory for the session.
/// - `bool` - `true` when initiated by an assistant tool (`ClientControlAction::SetWorkspace`).
///
/// # Returns
///
/// - `Result<PathBuf, String>` - Canonicalized permitted workspace directory or actionable rejection error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn validate_workspace_root_candidate(
    current_root: &Path,
    raw_input: &str,
    allowed_roots: &[String],
    session_home: Option<&Path>,
    llm_initiated: bool,
) -> Result<PathBuf, String> {
    let trimmed: &str = raw_input.trim();
    if trimmed.is_empty() {
        return Err(ERR_WORKSPACE_EMPTY_PATH.to_string());
    }
    if trimmed.contains('\0') {
        return Err(ERR_WORKSPACE_INVALID_PATH.to_string());
    }
    let candidate: PathBuf = resolve_candidate_workspace_path(current_root, trimmed);
    if !candidate.exists() {
        let disp: String = candidate.display().to_string();
        return Err(t_replace(
            current_ui_locale(),
            I18N_KEY_STATE_ERR_DIR_NOT_FOUND,
            &[(I18N_PH_PATH, disp.as_str())],
        ));
    }
    if !candidate.is_dir() {
        let disp: String = candidate.display().to_string();
        return Err(t_replace(
            current_ui_locale(),
            I18N_KEY_STATE_ERR_NOT_A_DIR,
            &[(I18N_PH_PATH, disp.as_str())],
        ));
    }
    let canonical: PathBuf = SandboxEngine::canonicalize_path(current_root, &candidate)
        .map_err(|_: String| ERR_WORKSPACE_INVALID_PATH.to_string())?;
    if path_is_filesystem_root(&canonical) {
        return Err(ERR_WORKSPACE_ROOT_FORBIDDEN.to_string());
    }
    let has_allowlist: bool = allowed_roots.iter().any(|r: &String| !r.trim().is_empty());
    let canon_allowed: Vec<PathBuf> =
        canonicalize_allowed_workspace_roots(current_root, allowed_roots);
    let mut home_candidates: Vec<PathBuf> = Vec::new();
    if let Some(os_home) = AgentConfigStore::resolve_persistent_home_dir()
        && let Ok(canon_home) = SandboxEngine::canonicalize_path(current_root, &os_home)
    {
        home_candidates.push(canon_home);
    }
    if let Some(cfg_home) = session_home
        && let Ok(canon_home) = SandboxEngine::canonicalize_path(current_root, cfg_home)
        && !home_candidates
            .iter()
            .any(|h: &PathBuf| path_eq_app(h, &canon_home))
    {
        home_candidates.push(canon_home);
    }
    if trimmed == "~"
        || home_candidates
            .iter()
            .any(|h: &PathBuf| path_eq_app(&canonical, h))
    {
        let home_explicitly_listed: bool = canon_allowed
            .iter()
            .any(|root: &PathBuf| path_eq_app(root, &canonical));
        if !home_explicitly_listed {
            return Err(ERR_WORKSPACE_HOME_FORBIDDEN.to_string());
        }
    }
    if has_allowlist {
        let within_any: bool = canon_allowed
            .iter()
            .any(|root: &PathBuf| path_within_app(&canonical, root));
        if !within_any {
            return Err(ERR_WORKSPACE_OUTSIDE_ALLOWED_ROOTS.to_string());
        }
    } else if llm_initiated {
        let canon_current: PathBuf = SandboxEngine::canonicalize_path(current_root, current_root)
            .map_err(|_: String| ERR_WORKSPACE_INVALID_PATH.to_string())?;
        if !path_within_app(&canonical, &canon_current) {
            return Err(ERR_WORKSPACE_LLM_ESCAPE.to_string());
        }
    }
    Ok(canonical)
}

/// Computes a deterministic compact hex tag from `thread_id` so concurrent voice calls never collide on temp WAV files.
///
/// # Arguments
///
/// - `&str` - Conversation thread identifier.
///
/// # Returns
///
/// - `u64` - Stable 64-bit hash tag for temp filenames.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn hash_voice_call_thread_tag(thread_id: &str) -> u64 {
    let mut hasher: DefaultHasher = DefaultHasher::new();
    thread_id.hash(&mut hasher);
    hasher.finish()
}

/// Processes one 16 kHz mono PCM frame through VAD, panic-safe speculative interim STT, and finalized utterance WAV dispatch.
///
/// # Arguments
///
/// - `&[i16]` - Captured 16 kHz signed-16-bit PCM frame.
/// - `u64` - Per-thread temp filename tag preventing concurrent voice call WAV collisions.
/// - `VoiceCallPcmHandles<'_>` - Call controller, voice engine, and transcript sender.
/// - `&mut Vec<i16>` - Accumulated utterance PCM sample buffer.
/// - `&mut (u64, usize)` - `(utter_seq, last_spec_samples)` mutable counters.
/// - `&Arc<AtomicBool>` - Reentrancy guard ensuring at most one speculative STT worker runs at a time.
///
/// # Returns
///
/// - `bool` - `true` to continue capture, or `false` if the UI receiver disconnected cleanly.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn process_voice_call_pcm_frame(
    frame: &[i16],
    thread_tag: u64,
    handles: VoiceCallPcmHandles<'_>,
    utterance_pcm: &mut Vec<i16>,
    counters: &mut (u64, usize),
    spec_in_flight: &Arc<AtomicBool>,
) -> bool {
    let (controller, spec_engine, tx): (
        &VoiceCallController,
        &VoiceEngineHandle,
        &Sender<Result<String, String>>,
    ) = handles;
    let vad: VadFrameOutcome = controller.push_audio_frame(frame);
    if vad.get_barge_in_triggered() {
        utterance_pcm.clear();
        counters.1 = 0;
        utterance_pcm.extend_from_slice(frame);
        return true;
    }
    if vad.get_speech_onset() && utterance_pcm.is_empty() {
        let pre_roll: Vec<i16> = controller.take_vad_pre_roll();
        utterance_pcm.extend_from_slice(&pre_roll);
    }
    if vad.get_is_speech() || !utterance_pcm.is_empty() {
        utterance_pcm.extend_from_slice(frame);
    }
    #[cfg(target_os = "android")]
    let allow_speculative_stt: bool = false;
    #[cfg(not(target_os = "android"))]
    let allow_speculative_stt: bool = true;
    let ready_for_spec: bool = allow_speculative_stt
        && vad.get_is_speech()
        && !vad.get_utterance_ended()
        && utterance_pcm.len() >= VOICE_CALL_SPECULATIVE_MIN_SAMPLES
        && utterance_pcm.len().saturating_sub(counters.1) >= VOICE_CALL_SPECULATIVE_STEP_SAMPLES;
    if ready_for_spec
        && spec_in_flight
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    {
        counters.1 = utterance_pcm.len();
        let pcm_snap: Vec<i16> = utterance_pcm.clone();
        let bg_ctrl: VoiceCallController = controller.clone();
        let bg_eng: VoiceEngineHandle = spec_engine.clone();
        let bg_flag: Arc<AtomicBool> = Arc::clone(spec_in_flight);
        let spec_id: u64 = counters.0.saturating_add(1);
        let _: JoinHandle<()> = spawn(move || {
            let _: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(|| {
                let spec_wav: PathBuf =
                    env::temp_dir().join(format!("euv-voice-spec-{thread_tag:x}-{spec_id}.wav"));
                if write_pcm16_mono_16k_wav(&spec_wav, &pcm_snap).is_ok() {
                    if let Ok(partial) = bg_eng.transcribe_audio_file(&spec_wav) {
                        let preview: &str = partial.get_text().trim();
                        if !preview.is_empty() {
                            bg_ctrl.set_interim_transcript(preview);
                        }
                    }
                    let _: Result<(), io::Error> = fs::remove_file(&spec_wav);
                }
            }));
            bg_flag.store(false, Ordering::Release);
        });
    }
    if vad.get_utterance_ended() && utterance_pcm.len() >= VOICE_CALL_MIN_UTTERANCE_SAMPLES {
        counters.0 = counters.0.saturating_add(1);
        counters.1 = 0;
        let seq: u64 = counters.0;
        let wav_path: PathBuf =
            env::temp_dir().join(format!("euv-voice-call-{thread_tag:x}-{seq}.wav"));
        let write_res: Result<(), io::Error> = write_pcm16_mono_16k_wav(&wav_path, utterance_pcm);
        utterance_pcm.clear();
        match write_res {
            Ok(()) => {
                let send_res: Result<(), SendError<Result<String, String>>> =
                    match controller.submit_utterance_wav(&wav_path) {
                        Ok(res) => tx.send(Ok(res.get_text().clone())),
                        Err(err) => tx.send(Err(err)),
                    };
                let _: Result<(), io::Error> = fs::remove_file(&wav_path);
                if send_res.is_err() {
                    return false;
                }
            }
            Err(err) => {
                let diag: String = format!("{VOICE_CALL_ERR_WAV_WRITE_FAILED}: {err}");
                if tx.send(Err(diag)).is_err() {
                    return false;
                }
            }
        }
    }
    true
}

/// Derives a compact sidebar/header thread title from the first user message's text or, when text is empty, from its attachment filenames.
///
/// # Arguments
///
/// - `&ChatMessageData` - First user chat message in a thread.
///
/// # Returns
///
/// - `String` - Compact single-line display title (empty if neither text nor attachments exist).
#[must_use]
pub(crate) fn derive_first_user_thread_title(msg: &ChatMessageData) -> String {
    let raw: &str = msg.get_content().trim();
    if !raw.is_empty() {
        return take_graphemes(raw, THREAD_TITLE_MAX_CHARS).replace('\n', " ");
    }
    if msg.get_attachments().is_empty() {
        return String::new();
    }
    let joined: String = msg
        .get_attachments()
        .iter()
        .map(|att: &ChatAttachment| att.get_name().as_str())
        .filter(|name: &&str| !name.trim().is_empty())
        .collect::<Vec<&str>>()
        .join(", ");
    take_graphemes(joined.trim(), THREAD_TITLE_MAX_CHARS).replace('\n', " ")
}

/// Extracts an integer percentage (`0..=100`) from a human-readable voice download progress caption such as `"42% (28 / 67 MB)"`.
///
/// # Arguments
///
/// - `&str` - Progress caption emitted by a background download task.
///
/// # Returns
///
/// - `Option<u8>` - Clamped percentage `0..=100` when a leading or inline `%` token is present.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn parse_progress_percent_from_text(message: &str) -> Option<u8> {
    let pct_idx: usize = message.find('%')?;
    let prefix: &str = message[..pct_idx].trim_end();
    let digit_start: usize = prefix
        .trim_end_matches(|ch: char| ch.is_ascii_digit())
        .len();
    let raw_digits: &str = &prefix[digit_start..];
    if raw_digits.is_empty() {
        return None;
    }
    raw_digits
        .parse::<u16>()
        .ok()
        .map(|val: u16| val.min(100) as u8)
}

/// Resolves the sibling `signal_networks.json` persistence path beside `client_config_path`.
///
/// # Arguments
///
/// - `&Path` - Active unified client configuration file path (`~/.euv-agent/config.json`).
///
/// # Returns
///
/// - `PathBuf` - Destination JSON path for persisted distributed signaling network memberships.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_signal_store_path(client_config_path: &Path) -> PathBuf {
    let parent: &Path = client_config_path
        .parent()
        .filter(|dir: &&Path| !dir.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    parent.join(SIGNAL_STORE_FILE_NAME)
}

/// Maps a zero-based UI selector index (`0..=3`) to its corresponding [`SignalTopologyMode`].
///
/// # Arguments
///
/// - `usize` - Zero-based topology mode selector index.
///
/// # Returns
///
/// - `SignalTopologyMode` - Resolved topology mode (`Direct`, `HubSpoke`, `Mesh`, or `Hybrid`).
#[must_use]
pub(crate) fn signal_topology_mode_from_index(idx: usize) -> SignalTopologyMode {
    match idx {
        0 => SignalTopologyMode::Direct,
        1 => SignalTopologyMode::HubSpoke,
        2 => SignalTopologyMode::Mesh,
        _ => SignalTopologyMode::Hybrid,
    }
}

/// Maps a [`SignalTopologyMode`] to its zero-based UI selector index (`0..=3`).
///
/// # Arguments
///
/// - `SignalTopologyMode` - Topology mode variant.
///
/// # Returns
///
/// - `usize` - Zero-based selector index.
#[must_use]
pub(crate) fn signal_topology_mode_index(mode: SignalTopologyMode) -> usize {
    match mode {
        SignalTopologyMode::Direct => 0,
        SignalTopologyMode::HubSpoke => 1,
        SignalTopologyMode::Mesh => 2,
        SignalTopologyMode::Hybrid => 3,
    }
}

/// Maps a zero-based UI selector index (`0..=4`) to its corresponding [`SignalNodeRole`].
///
/// # Arguments
///
/// - `usize` - Zero-based role selector index.
///
/// # Returns
///
/// - `SignalNodeRole` - Resolved node role (`Hub`, `Agent`, `Worker`, `Controller`, or `Relay`).
#[must_use]
pub(crate) fn signal_node_role_from_index(idx: usize) -> SignalNodeRole {
    match idx {
        0 => SignalNodeRole::Hub,
        1 => SignalNodeRole::Agent,
        2 => SignalNodeRole::Worker,
        3 => SignalNodeRole::Controller,
        _ => SignalNodeRole::Relay,
    }
}

/// Maps a [`SignalNodeRole`] to its zero-based UI selector index (`0..=4`).
///
/// # Arguments
///
/// - `SignalNodeRole` - Node role variant.
///
/// # Returns
///
/// - `usize` - Zero-based selector index.
#[must_use]
pub(crate) fn signal_node_role_index(role: SignalNodeRole) -> usize {
    match role {
        SignalNodeRole::Hub => 0,
        SignalNodeRole::Agent => 1,
        SignalNodeRole::Worker => 2,
        SignalNodeRole::Controller => 3,
        SignalNodeRole::Relay => 4,
    }
}

/// Converts a [`DevicePlatform`] into the concise wire platform identifier advertised in signaling networks.
///
/// # Arguments
///
/// - `DevicePlatform` - Active runtime device platform enum.
///
/// # Returns
///
/// - `&'static str` - Lowercase platform tag (`macos`, `linux`, `windows`, `android`, `ios`, `web`).
#[must_use]
pub(crate) fn signal_platform_tag(platform: DevicePlatform) -> &'static str {
    match platform {
        DevicePlatform::MacOs => SIGNAL_PLATFORM_MACOS,
        DevicePlatform::Linux => SIGNAL_PLATFORM_LINUX,
        DevicePlatform::Windows => SIGNAL_PLATFORM_WINDOWS,
        DevicePlatform::Android => SIGNAL_PLATFORM_ANDROID,
        DevicePlatform::Ios => SIGNAL_PLATFORM_IOS,
        DevicePlatform::IpadOs => SIGNAL_PLATFORM_IPADOS,
        DevicePlatform::HarmonyOs => SIGNAL_PLATFORM_HARMONYOS,
        DevicePlatform::Web => SIGNAL_PLATFORM_WEB,
    }
}

/// Parses an `euv-agent://<host>[?<query>]` deep-link URI into `(lowercase_host, raw_query)`.
///
/// # Arguments
///
/// - `&str` - Raw incoming deep-link or notification target URI.
///
/// # Returns
///
/// - `Option<(String, String)>` - Lowercase target host segment and optional query string when scheme matches `euv-agent://`.
#[must_use]
pub(crate) fn parse_agent_deep_link(raw_uri: &str) -> Option<(String, String)> {
    let trimmed: &str = raw_uri.trim();
    let lower_prefix: String = trimmed
        .chars()
        .take(DEEP_LINK_SCHEME_PREFIX.len())
        .collect::<String>()
        .to_ascii_lowercase();
    if lower_prefix.as_str() != DEEP_LINK_SCHEME_PREFIX {
        return None;
    }
    let remainder: &str = &trimmed[DEEP_LINK_SCHEME_PREFIX.len()..];
    let (head, query): (&str, &str) = match remainder.split_once('?') {
        Some((h, q)) => (h, q),
        None => (remainder, ""),
    };
    let host: String = head
        .trim_matches('/')
        .split('/')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if host.is_empty() {
        return None;
    }
    Some((host, query.trim().to_string()))
}

/// Resolves an optional `EUV_UPDATE_URL` environment variable override trimmed of trailing slashes.
///
/// # Returns
///
/// - `Option<String>` - Normalized environment hot-update URL when configured on native targets.
#[must_use]
pub(crate) fn resolve_hot_update_env_url() -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        env::var(AGENT_HOT_UPDATE_ENV_URL)
            .ok()
            .map(|raw: String| raw.trim().trim_end_matches('/').to_string())
            .filter(|val: &String| !val.is_empty())
    }
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
}

/// Resolves an optional `EUV_UPDATE_PROJECT` environment variable override.
///
/// # Returns
///
/// - `Option<String>` - Trimmed project slug when configured on native targets.
#[must_use]
pub(crate) fn resolve_hot_update_env_project() -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        env::var(AGENT_HOT_UPDATE_ENV_PROJECT)
            .ok()
            .map(|raw: String| raw.trim().to_string())
            .filter(|val: &String| !val.is_empty())
    }
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
}

/// Resolves an optional `EUV_UPDATE_CHANNEL` environment variable override.
///
/// # Returns
///
/// - `Option<String>` - Trimmed channel name when configured on native targets.
#[must_use]
pub(crate) fn resolve_hot_update_env_channel() -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        env::var(AGENT_HOT_UPDATE_ENV_CHANNEL)
            .ok()
            .map(|raw: String| raw.trim().to_string())
            .filter(|val: &String| !val.is_empty())
    }
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
}

/// Resolves the HMAC-SHA256 verification key bytes used for `euv` CLI hot-update feeds.
///
/// # Returns
///
/// - `Vec<u8>` - Verification key bytes from `EUV_UPDATE_SIGNING_KEY`, fallback `EUV_OTA_SIGNING_KEY`, or `"euv-dev-ota-key-2026"`.
#[must_use]
pub(crate) fn resolve_hot_update_verify_key() -> Vec<u8> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        for env_key in [
            AGENT_HOT_UPDATE_ENV_SIGNING_KEY,
            AGENT_HOT_UPDATE_ENV_SIGNING_KEY_LEGACY,
        ] {
            if let Ok(raw) = env::var(env_key) {
                let trimmed: &str = raw.trim();
                if !trimmed.is_empty() {
                    return trimmed.as_bytes().to_vec();
                }
            }
        }
    }
    AGENT_HOT_UPDATE_DEFAULT_VERIFY_KEY.as_bytes().to_vec()
}

/// Resolves an optional forward HTTP proxy URL from `EUV_PROXY_URL`, `HTTPS_PROXY`, or `HTTP_PROXY`.
///
/// # Returns
///
/// - `Option<String>` - Trimmed proxy URL when configured on native targets.
#[must_use]
pub(crate) fn resolve_hot_update_env_proxy_url() -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        for env_key in [
            AGENT_HOT_UPDATE_ENV_PROXY_URL,
            AGENT_HOT_UPDATE_ENV_HTTPS_PROXY,
            AGENT_HOT_UPDATE_ENV_HTTP_PROXY,
        ] {
            if let Ok(raw) = env::var(env_key) {
                let trimmed: &str = raw.trim().trim_end_matches('/');
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        }
        None
    }
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
}

/// Resolves an optional on-device hot-update cache directory override from `EUV_UPDATE_CACHE_DIR`.
///
/// # Returns
///
/// - `Option<PathBuf>` - Configured cache directory path when set on native targets.
#[must_use]
pub(crate) fn resolve_hot_update_env_cache_dir() -> Option<PathBuf> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        env::var(AGENT_HOT_UPDATE_ENV_CACHE_DIR)
            .ok()
            .map(|raw: String| raw.trim().to_string())
            .filter(|val: &String| !val.is_empty())
            .map(PathBuf::from)
    }
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
}

/// Constructs a production-configured Full-App ABI v2 `UpdateClientConfig` aligned with `euv` CLI hot-update defaults and proxy/cache environment overrides.
///
/// # Arguments
///
/// - `String` - Hot-update server base URL.
/// - `String` - Target project slug.
/// - `String` - Target release channel name.
/// - `Vec<u8>` - HMAC-SHA256 verification key bytes.
///
/// # Returns
///
/// - `UpdateClientConfig` - Complete client configuration with non-zero ABI, timeouts, budgets, proxy, and cache directory.
#[must_use]
pub(crate) fn build_hot_update_client_config(
    server_url: String,
    project: String,
    channel: String,
    verify_key: Vec<u8>,
) -> UpdateClientConfig {
    let mut proxy_cfg: HotUpdateProxyConfig = HotUpdateProxyConfig::new(
        server_url,
        resolve_hot_update_env_proxy_url(),
        None,
        channel,
        true,
        AGENT_HOT_UPDATE_POLL_FALLBACK_SECS,
    );
    if let Some(cache_dir) = resolve_hot_update_env_cache_dir() {
        let _: &mut HotUpdateProxyConfig = proxy_cfg.set_cache_dir(Some(cache_dir));
    }
    proxy_cfg.to_full_app_client_config(project, verify_key)
}

/// Parses an optional topology mode wire label (`direct`, `hub_spoke`, `mesh`, `hybrid`) with fallback to `Mesh`.
///
/// # Arguments
///
/// - `Option<&str>` - Optional raw topology mode name.
///
/// # Returns
///
/// - `SignalTopologyMode` - Parsed topology mode.
#[must_use]
pub(crate) fn parse_signal_topology_mode(raw: Option<&str>) -> SignalTopologyMode {
    raw.and_then(SignalTopologyMode::from_token)
        .unwrap_or(SignalTopologyMode::Mesh)
}

/// Parses an optional node role wire label (`hub`, `agent`, `worker`, `controller`, `relay`) with a caller-specified fallback.
///
/// # Arguments
///
/// - `Option<&str>` - Optional raw node role label.
/// - `SignalNodeRole` - Fallback role when missing or unrecognized.
///
/// # Returns
///
/// - `SignalNodeRole` - Parsed node role.
#[must_use]
pub(crate) fn parse_signal_node_role(
    raw: Option<&str>,
    default_role: SignalNodeRole,
) -> SignalNodeRole {
    raw.and_then(SignalNodeRole::from_token)
        .unwrap_or(default_role)
}

/// Parses an optional route scope wire label (`unicast`, `multicast`, `broadcast`, `hub`, `role`).
///
/// # Arguments
///
/// - `Option<&str>` - Optional raw scope label.
/// - `bool` - Whether an explicit target node ID was supplied.
/// - `bool` - Whether an explicit target role was supplied.
///
/// # Returns
///
/// - `SignalRouteScope` - Resolved relay delivery scope.
#[must_use]
pub(crate) fn parse_signal_route_scope(
    raw: Option<&str>,
    has_target_node: bool,
    has_target_role: bool,
) -> SignalRouteScope {
    if let Some(label) = raw.map(str::trim).filter(|s: &&str| !s.is_empty()) {
        let lower: String = label.to_ascii_lowercase();
        if lower == SIGNAL_SCOPE_UNICAST {
            return SignalRouteScope::Unicast;
        }
        if lower == SIGNAL_SCOPE_ROLE {
            return SignalRouteScope::Role;
        }
        if lower == SIGNAL_SCOPE_BROADCAST {
            return SignalRouteScope::Broadcast;
        }
        if lower == SIGNAL_TARGET_HUB_LABEL {
            return SignalRouteScope::Hub;
        }
    }
    if has_target_node {
        SignalRouteScope::Unicast
    } else if has_target_role {
        SignalRouteScope::Role
    } else {
        SignalRouteScope::Broadcast
    }
}

/// Extracts a concise human-readable summary string from an incoming distributed relay JSON payload.
///
/// # Arguments
///
/// - `&Value` - Forwarded JSON payload value.
///
/// # Returns
///
/// - `String` - Concise text summary suitable for the activity feed and OS notifications.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
#[must_use]
pub(crate) fn summarize_signal_relay_payload(payload: &Value) -> String {
    if let Some(text) = payload
        .get(SIGNAL_PAYLOAD_KEY_TEXT)
        .and_then(|val: &Value| val.as_str())
    {
        return text.to_string();
    }
    if let Some(text) = payload.as_str() {
        return text.to_string();
    }
    payload.to_string()
}

/// Opens the platform-default host-bridged [`KeyValueStore`] for `euv-agent` inside `guest-wasm`.
///
/// # Returns
///
/// - `KeyValueStore` - Host-bridged namespaced key-value store (`"euv_agent"`).
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
#[must_use]
pub(crate) fn guest_kv_store() -> KeyValueStore {
    KeyValueStore::platform_default(GUEST_KV_NAMESPACE)
}

/// Loads the persisted [`SecretVaultStore`] from `kv`, reconstructing entries from `secrets_v1` and individual `secret:<name>` keys.
///
/// # Arguments
///
/// - `&KeyValueStore` - Host-bridged or in-memory key-value store.
///
/// # Returns
///
/// - `SecretVaultStore` - Hydrated secret vault store.
#[must_use]
pub(crate) fn load_secret_vault_from_kv(kv: &KeyValueStore) -> SecretVaultStore {
    let mut vault: SecretVaultStore = kv
        .get(GUEST_KV_KEY_SECRETS_VAULT)
        .and_then(|raw: String| from_str::<SecretVaultStore>(&raw).ok())
        .unwrap_or_default();
    let existing_keys: Vec<String> = vault.get_secrets().keys().cloned().collect();
    for key_id in existing_keys {
        let storage_key: String = format!("{GUEST_KV_KEY_SECRET_PREFIX}{key_id}");
        if let Some(latest_val) = kv.get(&storage_key) {
            let _: Option<String> = vault.get_mut_secrets().insert(key_id, latest_val);
        }
    }
    vault
}

/// Loads the persisted unified [`ClientConfigBundle`] and [`SecretVaultStore`] from `kv`.
///
/// # Arguments
///
/// - `&KeyValueStore` - Host-bridged or in-memory key-value store.
///
/// # Returns
///
/// - `(ClientConfigBundle, SecretVaultStore)` - Restored config bundle and secret vault, or clean defaults.
#[must_use]
pub(crate) fn load_bundle_from_kv(kv: &KeyValueStore) -> (ClientConfigBundle, SecretVaultStore) {
    let vault: SecretVaultStore = load_secret_vault_from_kv(kv);
    let bundle: ClientConfigBundle = kv
        .get(GUEST_KV_KEY_BUNDLE)
        .and_then(|raw: String| from_str::<ClientConfigBundle>(&raw).ok())
        .map(|cfg: ClientConfigBundle| cfg.sanitized())
        .unwrap_or_default();
    (bundle, vault)
}

/// Redacts and persists `bundle` plus individual secret entries (`secret:<name>`) into `kv`.
///
/// # Arguments
///
/// - `&KeyValueStore` - Host-bridged or in-memory key-value store.
/// - `&ClientConfigBundle` - Client configuration bundle to sanitize, redact, and store.
///
/// # Returns
///
/// - `Result<(ClientConfigBundle, SecretVaultStore), String>` - Redacted bundle and updated vault on success.
pub(crate) fn save_bundle_to_kv(
    kv: &KeyValueStore,
    bundle: &ClientConfigBundle,
) -> Result<(ClientConfigBundle, SecretVaultStore), String> {
    let prev_vault: SecretVaultStore = load_secret_vault_from_kv(kv);
    let prev_keys: Vec<String> = prev_vault.get_secrets().keys().cloned().collect();
    let mut clean: ClientConfigBundle = bundle.sanitized();
    let mut next_vault: SecretVaultStore = prev_vault;
    let _: bool = AgentConfigStore::redact_bundle_secrets(&mut clean, &mut next_vault);
    for old_key in prev_keys {
        if !next_vault.get_secrets().contains_key(&old_key) {
            let storage_key: String = format!("{GUEST_KV_KEY_SECRET_PREFIX}{old_key}");
            let _: Option<String> = kv.remove(&storage_key);
        }
    }
    for (key_id, secret_val) in next_vault.get_secrets().iter() {
        let storage_key: String = format!("{GUEST_KV_KEY_SECRET_PREFIX}{key_id}");
        let _: bool = kv.set(&storage_key, secret_val);
    }
    let vault_json: String = to_string_pretty(&next_vault)
        .map_err(|err: Error| format!("serialize guest secrets failed: {err}"))?;
    let _: bool = kv.set(GUEST_KV_KEY_SECRETS_VAULT, &vault_json);
    let bundle_json: String = to_string_pretty(&clean)
        .map_err(|err: Error| format!("serialize guest config failed: {err}"))?;
    let _: bool = kv.set(GUEST_KV_KEY_BUNDLE, &bundle_json);
    Ok((clean, next_vault))
}

/// Resolves a secret reference (`{secret:<name>}`, `{env:...}`, or raw literal) from `kv`.
///
/// # Arguments
///
/// - `&KeyValueStore` - Host-bridged or in-memory key-value store.
/// - `&str` - Raw secret reference or plaintext value.
///
/// # Returns
///
/// - `String` - Resolved secret string, or empty string when absent.
#[must_use]
pub(crate) fn resolve_secret_from_kv(kv: &KeyValueStore, raw: &str) -> String {
    let trimmed: &str = raw.trim();
    if let Some(key_id) = SecretVaultStore::parse_secret_ref(trimmed) {
        let storage_key: String = format!("{GUEST_KV_KEY_SECRET_PREFIX}{key_id}");
        if let Some(direct) = kv.get(&storage_key) {
            return direct;
        }
    }
    let vault: SecretVaultStore = load_secret_vault_from_kv(kv);
    AgentConfigStore::resolve_secret_value(trimmed, &vault)
}

/// Loads persisted conversation threads from `kv`.
///
/// # Arguments
///
/// - `&KeyValueStore` - Host-bridged or in-memory key-value store.
///
/// # Returns
///
/// - `Option<PersistedThreadsBundle>` - Restored thread bundle containing at least one thread, or `None`.
#[must_use]
pub(crate) fn load_threads_from_kv(kv: &KeyValueStore) -> Option<PersistedThreadsBundle> {
    let raw: String = kv.get(GUEST_KV_KEY_THREADS)?;
    let bundle: PersistedThreadsBundle = deserialize_threads_bundle_json(&raw).ok()?;
    if bundle.get_threads().is_empty() {
        None
    } else {
        Some(bundle)
    }
}

/// Persists `bundle` into `kv` under the structured `threads_v1` key.
///
/// # Arguments
///
/// - `&KeyValueStore` - Host-bridged or in-memory key-value store.
/// - `&PersistedThreadsBundle` - Conversation threads bundle to persist.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on save or serialization error.
pub(crate) fn save_threads_to_kv(
    kv: &KeyValueStore,
    bundle: &PersistedThreadsBundle,
) -> Result<(), String> {
    let json_text: String = serialize_threads_bundle_json(bundle)?;
    let _: bool = kv.set(GUEST_KV_KEY_THREADS, &json_text);
    Ok(())
}

/// Loads persisted paired PC profiles from `kv`.
///
/// # Arguments
///
/// - `&KeyValueStore` - Host-bridged or in-memory key-value store.
///
/// # Returns
///
/// - `PairedPcStore` - Restored paired PC store or clean default.
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
#[must_use]
pub(crate) fn load_paired_pcs_from_kv(kv: &KeyValueStore) -> PairedPcStore {
    let mut store: PairedPcStore = kv
        .get(GUEST_KV_KEY_PAIRED_PCS)
        .and_then(|raw: String| from_str::<PairedPcStore>(&raw).ok())
        .unwrap_or_default();
    if store.get_version() == 0 {
        let _: &mut PairedPcStore = store.set_version(PAIRED_PC_STORE_VERSION);
    }
    store
}

/// Persists `store` into `kv` under the structured `paired_pcs_v1` key.
///
/// # Arguments
///
/// - `&KeyValueStore` - Host-bridged or in-memory key-value store.
/// - `&PairedPcStore` - Paired PC profiles store to persist.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on save or serialization error.
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
pub(crate) fn save_paired_pcs_to_kv(
    kv: &KeyValueStore,
    store: &PairedPcStore,
) -> Result<(), String> {
    let json_text: String = to_string_pretty(store)
        .map_err(|err: Error| format!("serialize guest paired PCs failed: {err}"))?;
    let _: bool = kv.set(GUEST_KV_KEY_PAIRED_PCS, &json_text);
    Ok(())
}

/// Returns `true` when any active visible fullscreen overlay portal lives inside any subtree rooted at `roots`.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree containing active portal nodes.
/// - `&[NodeId]` - Candidate subtree root node handles to check.
///
/// # Returns
///
/// - `bool` - `true` when at least one active visible fullscreen portal is nested beneath `roots`.
#[must_use]
pub(crate) fn tree_has_visible_fullscreen_portal_in_subtrees(
    tree: &SceneTree,
    roots: &[NodeId],
) -> bool {
    if roots.is_empty() {
        return false;
    }
    for &portal_id in tree.portal_nodes().iter() {
        let Some(pnode) = tree.get_node(portal_id) else {
            continue;
        };
        let pstyle: &Style = pnode.style_ref();
        if pstyle.get_layout().get_display() == Display::None
            || pstyle.get_paint().get_opacity() <= 0.0
            || pstyle.get_layout().get_z_index() < Z_INDEX_FULLSCREEN
            || !tree.has_children(portal_id)
        {
            continue;
        }
        let mut cursor: Option<NodeId> = Some(portal_id);
        while let Some(cur_id) = cursor {
            if roots.contains(&cur_id) {
                return true;
            }
            cursor = tree.get_node(cur_id).and_then(SceneNode::parent_id);
        }
    }
    false
}

/// Reparents any outgoing child of `host` that currently owns an active visible fullscreen portal into `parking_host` so `replace_children_safe` or hiding `host` never closes the user's fullscreen viewer.
///
/// # Arguments
///
/// - `&SceneHandle` - Active scene handle.
/// - `NodeId` - Source container whose children are about to be replaced or hidden.
/// - `NodeId` - Always-visible zero-size parking container retaining live fullscreen owners until dismissed.
/// - `&[NodeId]` - Replacement children that will remain mounted under `host`.
pub(crate) fn park_fullscreen_subtrees_from_host(
    scene: &SceneHandle,
    host: NodeId,
    parking_host: NodeId,
    keep_children: &[NodeId],
) {
    scene.with_write(
        |tree: &mut SceneTree| {
            let outgoing: Vec<NodeId> = tree
                .children_iter(host)
                .filter(|cid: &NodeId| !keep_children.contains(cid))
                .collect();
            for child_id in outgoing.into_iter() {
                if tree_has_visible_fullscreen_portal_in_subtrees(tree, &[child_id]) {
                    tree.append_child(parking_host, child_id);
                }
            }
        },
        (),
    );
}
