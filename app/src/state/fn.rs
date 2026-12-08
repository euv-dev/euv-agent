use super::*;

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
pub fn build_swarm_kanban_columns(session: &SwarmSession) -> Vec<EuvKanbanColumn> {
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

/// Converts a protocol [`FileTreeNode`] recursively into an `euv_ui::EuvTreeNode` hierarchy displaying clean basenames.
///
/// # Arguments
///
/// - `&FileTreeNode` - Workspace filesystem tree node.
///
/// # Returns
///
/// - `EuvTreeNode` - Native `EuvTree` display node with clean filename labels.
#[must_use]
pub fn convert_file_tree_to_euv_node(node: &FileTreeNode) -> EuvTreeNode {
    let label: String = node.get_name().clone();
    let children: Vec<EuvTreeNode> = node
        .get_children()
        .iter()
        .map(convert_file_tree_to_euv_node)
        .collect();
    EuvTreeNode::new(label, children)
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
pub fn collect_default_expanded_dirs(root: &FileTreeNode) -> BTreeSet<String> {
    let mut expanded: BTreeSet<String> = BTreeSet::new();
    let _: bool = expanded.insert(String::new());
    for child in root.get_children().iter() {
        if child.get_is_dir()
            && !child.get_rel_path().is_empty()
            && !child.get_children().is_empty()
        {
            let _: bool = expanded.insert(child.get_rel_path().clone());
        }
    }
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

/// Recursively collects flat filtered file matches whose relative path contains `needle_lower`.
///
/// # Arguments
///
/// - `&[FileTreeNode]` - Sibling filesystem nodes to search.
/// - `&str` - Lowercased filter substring.
/// - `&mut Vec<CodeTreeVisibleRow>` - Output matching file rows.
fn collect_filtered_file_rows(
    nodes: &[FileTreeNode],
    needle_lower: &str,
    out: &mut Vec<CodeTreeVisibleRow>,
) {
    for node in nodes.iter() {
        if node.get_is_dir() {
            collect_filtered_file_rows(node.get_children(), needle_lower, out);
        } else {
            let rel: &str = node.get_rel_path().as_str();
            if rel.to_ascii_lowercase().contains(needle_lower)
                || node.get_name().to_ascii_lowercase().contains(needle_lower)
            {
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
pub fn flatten_visible_tree_rows(
    root: &FileTreeNode,
    expanded: &BTreeSet<String>,
    filter_query: &str,
) -> Vec<CodeTreeVisibleRow> {
    let trimmed: &str = filter_query.trim();
    let mut out: Vec<CodeTreeVisibleRow> = Vec::new();
    if trimmed.is_empty() {
        collect_nested_tree_rows(root.get_children(), 0, expanded, &mut out);
    } else {
        let needle: String = trimmed.to_ascii_lowercase();
        collect_filtered_file_rows(root.get_children(), &needle, &mut out);
    }
    out
}

/// Returns the current Unix epoch timestamp in seconds across native and WebAssembly targets.
///
/// # Returns
///
/// - `u64` - Current Unix epoch seconds clamped to non-negative values.
#[must_use]
pub fn current_epoch_secs() -> u64 {
    Local::now().timestamp().max(0) as u64
}

/// Resolves the default persistent JSON file path for scheduled agent tasks (`~/.euv-agent/schedules.json`).
///
/// # Returns
///
/// - `PathBuf` - Absolute or relative path to the scheduled tasks configuration file.
#[must_use]
pub fn default_schedule_config_path() -> PathBuf {
    let mut base: PathBuf = default_model_config_path();
    base.set_file_name(SCHEDULE_FILE_NAME);
    base
}

/// Loads persisted recurring scheduled agent tasks from `path`, returning an empty list when absent or unreadable.
///
/// # Arguments
///
/// - `&Path` - Source JSON file path.
///
/// # Returns
///
/// - `Vec<ScheduledAgentTask>` - Loaded scheduled task definitions.
#[must_use]
pub fn load_scheduled_tasks(path: &Path) -> Vec<ScheduledAgentTask> {
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    from_str::<Vec<ScheduledAgentTask>>(&raw).unwrap_or_default()
}

/// Persists `tasks` to `path` as formatted JSON, creating parent directories if necessary.
///
/// # Arguments
///
/// - `&Path` - Destination JSON file path.
/// - `&[ScheduledAgentTask]` - Scheduled tasks to serialize.
///
/// # Returns
///
/// - `Result<(), String>` - Success or diagnostic I/O/serialization error.
pub fn save_scheduled_tasks(path: &Path, tasks: &[ScheduledAgentTask]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err: std::io::Error| err.to_string())?;
    }
    let json: String = to_string_pretty(tasks).map_err(|err: serde_json::Error| err.to_string())?;
    fs::write(path, json).map_err(|err: std::io::Error| err.to_string())
}

/// Formats a schedule recurrence interval in seconds into a concise human-readable label (e.g. `"Every 5m"`).
///
/// # Arguments
///
/// - `u64` - Recurrence interval in seconds.
///
/// # Returns
///
/// - `String` - Concise interval label.
#[must_use]
pub fn format_schedule_interval(interval_secs: u64) -> String {
    if interval_secs >= 3600 && interval_secs.is_multiple_of(3600) {
        format!("Every {}h", interval_secs / 3600)
    } else if interval_secs >= 60 && interval_secs.is_multiple_of(60) {
        format!("Every {}m", interval_secs / 60)
    } else {
        format!("Every {interval_secs}s")
    }
}

/// Returns the current Unix epoch timestamp in milliseconds across native and WebAssembly targets.
///
/// # Returns
///
/// - `u64` - Current Unix epoch milliseconds clamped to non-negative values.
#[must_use]
pub fn current_epoch_ms() -> u64 {
    Local::now().timestamp_millis().max(0) as u64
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
pub fn resolve_design_scheme_by_name(name: &str) -> DesignScheme {
    let trimmed: &str = name.trim();
    for scheme in DesignScheme::all().into_iter() {
        if scheme.as_str().eq_ignore_ascii_case(trimmed) {
            return scheme;
        }
    }
    DesignScheme::Shadcn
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
pub fn view_id_for_center_view(view: WorkspaceCenterView) -> &'static str {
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
pub fn center_view_for_view_id(view_id: &str) -> Option<WorkspaceCenterView> {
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
    ensure_complete_trailing_tool_results(convo);
}

/// Formats a caught thread panic payload into a concise human-readable diagnostic message.
///
/// # Arguments
///
/// - `&(dyn std::any::Any + Send)` - Panic payload returned by `std::panic::catch_unwind`.
///
/// # Returns
///
/// - `String` - Extracted panic message or fallback label when payload is non-string.
#[must_use]
pub fn format_panic_payload(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(msg) = payload.downcast_ref::<&str>() {
        (*msg).to_string()
    } else if let Some(msg) = payload.downcast_ref::<String>() {
        msg.clone()
    } else {
        MSG_LLM_UNKNOWN_PANIC.to_string()
    }
}

/// Runs a background LLM worker closure inside `std::panic::catch_unwind`, converting any unexpected panic into a structured `Err` diagnostic instead of disconnecting the worker channel.
///
/// # Arguments
///
/// - `WorkFn` - Closure executing the LLM turn and returning an [`LlmTurnOutcome`].
///
/// # Returns
///
/// - `LlmTurnOutcome` - Original worker outcome or a structured panic error message.
pub fn run_guarded_llm_worker<WorkFn>(work: WorkFn) -> LlmTurnOutcome
where
    WorkFn: FnOnce() -> LlmTurnOutcome,
{
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)) {
        Ok(outcome) => outcome,
        Err(payload) => {
            let detail: String = format_panic_payload(payload.as_ref());
            Err(format!("{MSG_LLM_WORKER_PANICKED_PREFIX}{detail}"))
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
    header[0..4].copy_from_slice(b"RIFF");
    header[4..8].copy_from_slice(&riff_size.to_le_bytes());
    header[8..12].copy_from_slice(b"WAVE");
    header[12..16].copy_from_slice(b"fmt ");
    header[16..20].copy_from_slice(&16u32.to_le_bytes());
    header[20..22].copy_from_slice(&1u16.to_le_bytes());
    header[22..24].copy_from_slice(&1u16.to_le_bytes());
    header[24..28].copy_from_slice(&sample_rate.to_le_bytes());
    header[28..32].copy_from_slice(&byte_rate.to_le_bytes());
    header[32..34].copy_from_slice(&2u16.to_le_bytes());
    header[34..36].copy_from_slice(&16u16.to_le_bytes());
    header[36..40].copy_from_slice(b"data");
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
#[must_use]
pub fn format_download_progress_label(downloaded: u64, total: Option<u64>, stage: &str) -> String {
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
#[must_use]
pub fn resolve_candidate_workspace_path(current_root: &Path, raw_input: &str) -> PathBuf {
    let trimmed: &str = raw_input.trim();
    #[cfg(not(target_arch = "wasm32"))]
    if trimmed == "~" || trimmed.starts_with("~/") || trimmed.starts_with("~\\") {
        let home_opt: Option<PathBuf> = env::var(ENV_KEY_HOME)
            .or_else(|_: env::VarError| env::var(ENV_KEY_USERPROFILE))
            .ok()
            .filter(|val: &String| !val.trim().is_empty())
            .map(PathBuf::from);
        if let Some(home) = home_opt {
            if trimmed == "~" {
                return home;
            }
            return home.join(&trimmed[2..]);
        }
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
        let tmp_path: PathBuf = path.with_extension("tmp");
        if fs::write(&tmp_path, json_text.as_bytes()).is_ok() {
            let _: Result<(), io::Error> = fs::rename(&tmp_path, &path);
        }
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
pub fn format_elapsed_compact(secs: u64) -> String {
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
pub fn build_llm_history_from_messages(
    messages: &[ChatMessageData],
    fallback_prompt: &str,
) -> Vec<LlmChatMessage> {
    let mut llm_history: Vec<LlmChatMessage> = Vec::with_capacity(messages.len().saturating_add(1));
    for msg in messages.iter() {
        let trimmed: &str = msg.get_content().trim();
        if trimmed.is_empty() {
            continue;
        }
        let next_pair: Option<(LlmMessageRole, String)> = match msg.get_role() {
            ChatRole::User => {
                if trimmed.starts_with('/') {
                    None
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
