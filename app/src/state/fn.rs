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

/// Reorders trailing `Tool` messages in `convo` to match the `tool_calls` order of the preceding `Assistant` turn.
///
/// # Arguments
///
/// - `&mut [LlmChatMessage]` - Mutable slice of conversation messages ending with resolved tool results.
pub(crate) fn align_trailing_tool_results_to_assistant(convo: &mut [LlmChatMessage]) {
    let tool_start: usize = convo
        .iter()
        .rposition(|m: &LlmChatMessage| m.get_role() != LlmMessageRole::Tool)
        .map(|idx: usize| idx + 1)
        .unwrap_or(0);
    if tool_start == 0 || tool_start >= convo.len() {
        return;
    }
    let assistant_idx: usize = tool_start - 1;
    if convo[assistant_idx].get_role() != LlmMessageRole::Assistant {
        return;
    }
    let call_order: Vec<String> = convo[assistant_idx]
        .get_tool_calls()
        .iter()
        .map(|tc: &LlmToolCall| tc.get_call_id().clone())
        .collect();
    if call_order.is_empty() {
        return;
    }
    let trailing: &mut [LlmChatMessage] = &mut convo[tool_start..];
    trailing.sort_by_key(|m: &LlmChatMessage| {
        call_order
            .iter()
            .position(|cid: &String| cid.as_str() == m.get_tool_call_id().as_str())
            .unwrap_or(usize::MAX)
    });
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
