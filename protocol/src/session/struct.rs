use super::*;

/// Single persisted agent conversation message with optional parsed native dynamic UI blocks.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AgentMessageRecord {
    /// Stable message identifier.
    pub(crate) id: String,
    /// Role tag (`user`, `assistant`, or `system`).
    pub(crate) role: String,
    /// Visible author display label.
    pub(crate) author: String,
    /// Formatted timestamp string.
    pub(crate) timestamp: String,
    /// Raw Markdown text (may include fenced `euv-ui` blocks).
    pub(crate) markdown: String,
    /// Extracted native dynamic UI blocks associated with this message.
    pub(crate) dynamic_blocks: Vec<DynamicUiBlock>,
    /// Originating device identifier (PC or Mobile).
    pub(crate) origin_device: String,
    /// Optional persisted model thinking or reasoning trace associated with an assistant message.
    #[new(skip)]
    #[serde(default)]
    pub(crate) reasoning_content: String,
}

/// Reactive per-thread runtime telemetry snapshot driving sidebar status badges, yellow approval highlights, and live ticking elapsed seconds.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ThreadSidebarRuntime {
    /// Current execution lifecycle status of this conversation thread.
    #[get(type(copy))]
    pub(crate) status: ThreadRunStatus,
    /// Live or final elapsed turn duration in whole seconds.
    #[get(type(copy))]
    pub(crate) elapsed_secs: u64,
    /// Number of unresolved interactive permission approvals pausing this thread.
    #[get(type(copy))]
    pub(crate) pending_approval_count: usize,
    /// Concise active tool or stage label currently executing on this thread.
    pub(crate) active_tool_hint: String,
}

/// Serializable full workspace session snapshot synchronizing PC and Mobile views.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct WorkspaceSessionSnapshot {
    /// Active local or remote workspace root directory.
    pub(crate) workspace_root: String,
    /// Currently previewed or edited file relative path.
    pub(crate) active_file: String,
    /// Active permission policy mode.
    #[get(type(copy))]
    pub(crate) permission_mode: PermissionMode,
    /// Active mainstream agent CLI harness.
    #[get(type(copy))]
    pub(crate) harness: AgentHarnessKind,
    /// Ordered conversation turns.
    pub(crate) messages: Vec<AgentMessageRecord>,
    /// Progressive 3-tier rule and skill disclosure state (zero built-ins).
    pub(crate) progressive: ProgressiveContextState,
    /// Active Antigravity Swarm session state.
    pub(crate) swarm: SwarmSession,
}

/// Immutable history record describing a single background execution attempt of a [`ScheduledAgentTask`].
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ScheduledTaskRunRecord {
    /// Unique identifier for this execution attempt.
    pub(crate) run_id: String,
    /// Identifier of the parent [`ScheduledAgentTask`].
    pub(crate) task_id: String,
    /// Human-readable timestamp when execution started.
    pub(crate) started_at: String,
    /// Human-readable timestamp when execution reached a terminal state.
    pub(crate) finished_at: String,
    /// Total elapsed wall-clock execution duration in milliseconds.
    #[get(type(copy))]
    pub(crate) duration_ms: u64,
    /// Terminal lifecycle outcome for this run.
    #[get(type(copy))]
    pub(crate) state: ScheduledTaskRunState,
    /// Retry attempt number (`0` for the primary run, `1..=max_retries` for automatic retries).
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) retry_attempt: u32,
    /// Truncated human-readable preview of the run's output.
    #[new(skip)]
    #[serde(default)]
    pub(crate) output_preview: String,
    /// Optional diagnostic error message when the run failed, timed out, or was cancelled.
    #[new(skip)]
    #[get(skip)]
    #[serde(default)]
    pub(crate) error: Option<String>,
}

/// Persisted recurring scheduled task that periodically wakes up the agent with a configured prompt.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ScheduledAgentTask {
    /// Stable unique scheduled task identifier.
    pub(crate) id: String,
    /// Human-readable short task title.
    pub(crate) name: String,
    /// Agent prompt or slash command executed whenever this schedule triggers.
    pub(crate) prompt: String,
    /// Recurrence interval in seconds (minimum `1` second; UI presets start at `60` seconds).
    #[get(type(copy))]
    pub(crate) interval_secs: u64,
    /// Whether this schedule is actively armed and polling for due runs.
    #[get(type(copy))]
    pub(crate) enabled: bool,
    /// Human-readable timestamp of the most recent execution (`"Never"` before first run).
    #[new(skip)]
    #[serde(default)]
    pub(crate) last_run_at: String,
    /// Unix epoch timestamp in seconds when the task is next due to trigger.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) next_run_epoch_secs: u64,
    /// Cumulative number of times this scheduled task has executed.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) run_count: u64,
    /// Brief status caption from the latest execution.
    #[new(skip)]
    #[serde(default)]
    pub(crate) last_status: String,
    /// Maximum wall-clock execution timeout in seconds (default `1800`, clamped to `10..=86400`).
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default = "default_schedule_timeout_secs")]
    pub(crate) timeout_secs: u64,
    /// Maximum automatic retry attempts on failure or timeout (default `2`, clamped to `0..=5`).
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default = "default_schedule_max_retries")]
    pub(crate) max_retries: u32,
    /// Base exponential-backoff retry delay in seconds (default `30`, clamped to `5..=3600`).
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default = "default_schedule_retry_backoff_secs")]
    pub(crate) retry_backoff_secs: u64,
    /// Overlap handling policy when a new tick fires while an earlier run is still active.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) overlap_policy: ScheduleOverlapPolicy,
    /// Optional dedicated conversation thread identifier isolating long-running task output from foreground chat.
    #[new(skip)]
    #[get(skip)]
    #[serde(default)]
    pub(crate) dedicated_thread_id: Option<String>,
    /// Persisted checkpoint summary injected into the next run so multi-step long tasks resume smoothly.
    #[new(skip)]
    #[serde(default)]
    pub(crate) checkpoint_summary: String,
    /// Elapsed wall-clock duration in milliseconds of the most recent completed run.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) last_duration_ms: u64,
    /// Count of consecutive failed or timed-out runs since the last successful execution.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) consecutive_failures: u32,
    /// Ring-buffered recent execution history capped at the newest `10` entries.
    #[new(skip)]
    #[serde(default)]
    pub(crate) run_history: Vec<ScheduledTaskRunRecord>,
}

/// Session-scoped configuration values preserved inside a point-in-time [`SessionSnapshotRecord`].
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SessionSnapshotConfig {
    /// Optional per-session local workspace root directory path.
    #[new(skip)]
    #[get(skip)]
    pub(crate) workspace_path: Option<String>,
    /// Optional per-session permission posture override.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) permission_mode: Option<PermissionMode>,
    /// Optional per-session model provider profile identifier override.
    #[new(skip)]
    #[get(skip)]
    pub(crate) model_profile_id: Option<String>,
    /// Optional per-session chat output verbosity override.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) output_level: Option<ChatOutputLevel>,
    /// Active inline chat execution mode (`Standard`, `Swarm`, `Goal`, `Loop`, `Plan`).
    #[new(skip)]
    pub(crate) chat_execution_mode: ChatExecutionMode,
    /// Execution target binding (`Local` or paired `RemotePc`).
    #[new(skip)]
    pub(crate) execution_target: ThreadExecutionTarget,
}

/// Lightweight metadata view of a persisted [`SessionSnapshotRecord`] for UI lists and `/snapshots`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct SessionSnapshotSummary {
    /// Stable unique snapshot identifier within the owning thread.
    pub(crate) id: String,
    /// Identifier of the conversation thread this snapshot belongs to.
    pub(crate) thread_id: String,
    /// Optional user-provided or auto-generated human-readable label.
    pub(crate) label: String,
    /// Trigger classifying whether the snapshot was manual or automatic before a destructive action.
    #[get(type(copy))]
    pub(crate) trigger: SessionSnapshotTrigger,
    /// Human-readable creation timestamp string.
    pub(crate) created_at: String,
    /// Unix epoch creation timestamp in milliseconds for deterministic ordering.
    #[get(type(copy))]
    pub(crate) created_epoch_ms: u64,
    /// Total number of conversation messages captured in the snapshot.
    #[get(type(copy))]
    pub(crate) message_count: usize,
    /// Total number of tool, MCP, command, and skill call records captured.
    #[get(type(copy))]
    pub(crate) call_count: usize,
    /// Whether this snapshot carries an orchestrator workflow checkpoint pointer.
    #[get(type(copy))]
    pub(crate) has_orchestrator_checkpoint: bool,
    /// Optional memory checkpoint identifier captured alongside the snapshot.
    #[get(skip)]
    pub(crate) memory_checkpoint_id: Option<String>,
    /// Frozen prompt epoch recorded in this snapshot (`0` when unfrozen).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) prompt_epoch: u64,
}

/// Complete atomic point-in-time snapshot of a single conversation thread for reversible rollback.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SessionSnapshotRecord {
    /// Serialization schema version (`SESSION_SNAPSHOT_SCHEMA_VERSION`).
    #[get(type(copy))]
    pub(crate) schema_version: u32,
    /// Stable unique snapshot identifier.
    pub(crate) id: String,
    /// Owning conversation thread identifier.
    pub(crate) thread_id: String,
    /// Thread title captured at snapshot time.
    pub(crate) thread_title: String,
    /// Human-readable label supplied by the user or generated automatically.
    pub(crate) label: String,
    /// Trigger classifying why the snapshot was recorded.
    #[get(type(copy))]
    pub(crate) trigger: SessionSnapshotTrigger,
    /// Formatted creation timestamp string.
    #[new(skip)]
    pub(crate) created_at: String,
    /// Unix epoch creation timestamp in milliseconds.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) created_epoch_ms: u64,
    /// Ordered conversation messages in canonical protocol form.
    #[new(skip)]
    pub(crate) messages: Vec<AgentMessageRecord>,
    /// Lossless JSON-encoded client message records preserving UI metadata (citations, attachments, token usage, tool calls).
    #[new(skip)]
    pub(crate) raw_messages_json: Vec<serde_json::Value>,
    /// Dynamic AI UI blocks associated with the thread.
    #[new(skip)]
    pub(crate) dynamic_blocks: Vec<DynamicUiBlock>,
    /// Dynamic AI UI blocks indexed by originating message ID.
    #[new(skip)]
    pub(crate) message_blocks: BTreeMap<String, Vec<DynamicUiBlock>>,
    /// Persisted reasoning traces indexed by originating assistant message ID.
    #[new(skip)]
    pub(crate) message_reasonings: BTreeMap<String, String>,
    /// Chronological segment timelines indexed by originating message ID.
    #[new(skip)]
    pub(crate) message_timelines: BTreeMap<String, Vec<ChatTimelineSegment>>,
    /// Supplementary wire-only prompt context entries indexed by originating message ID.
    #[new(skip)]
    #[serde(default)]
    pub(crate) message_wire_supplements: BTreeMap<String, Vec<String>>,
    /// Persisted tool, shell, MCP, client-control, and skill call history.
    #[new(skip)]
    pub(crate) call_records: Vec<AgentCallRecord>,
    /// Compaction-proof Mission Charter snapshot.
    #[new(skip)]
    pub(crate) task_charter: TaskCharter,
    /// Cumulative coordination metrics snapshot.
    #[new(skip)]
    pub(crate) coordination_metrics: CoordinationMetrics,
    /// Queued follow-up prompts pending at snapshot time.
    #[new(skip)]
    pub(crate) queued_prompts: Vec<String>,
    /// Unsent composer draft text preserved in the snapshot.
    #[new(skip)]
    pub(crate) composer_draft: String,
    /// Session-scoped workspace, permission, model, output-level, mode, and target configuration.
    #[new(skip)]
    pub(crate) config: SessionSnapshotConfig,
    /// Mounted live dynamic UI app states keyed by `app_id`.
    #[new(skip)]
    pub(crate) dynamic_ui_state: BTreeMap<String, BTreeMap<String, serde_json::Value>>,
    /// Optional memory checkpoint identifier associated with this snapshot.
    #[new(skip)]
    #[get(skip)]
    pub(crate) memory_checkpoint_id: Option<String>,
    /// Optional orchestrator workflow checkpoint identifier or workflow ID.
    #[new(skip)]
    #[get(skip)]
    pub(crate) orchestrator_checkpoint_id: Option<String>,
    /// Optional serialized orchestrator workflow checkpoint payload.
    #[new(skip)]
    #[get(skip)]
    pub(crate) orchestrator_checkpoint_json: Option<String>,
    /// Optional per-session frozen prompt snapshot active when this snapshot was captured.
    #[new(skip)]
    #[get(skip)]
    #[serde(default)]
    pub(crate) prompt_snapshot: Option<FrozenPromptSnapshot>,
}

/// Versioned container holding all persisted snapshots for a single conversation thread in chronological order (oldest first).
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SessionSnapshotBundle {
    /// Serialization schema version.
    #[get(type(copy))]
    pub(crate) version: u32,
    /// Owning conversation thread identifier.
    pub(crate) thread_id: String,
    /// Ordered list of snapshots (oldest first, newest last).
    pub(crate) snapshots: Vec<SessionSnapshotRecord>,
}

/// Canonical 64-bit FNV-1a fingerprints across all prompt-affecting runtime sources for deferred refresh detection.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct PromptRefreshFingerprints {
    /// Digest over discovered/active external skill definitions and Tier 0 metadata.
    #[get(type(copy))]
    pub(crate) skills_hash: u64,
    /// Digest over discovered MCP server definitions and `mcp.json` entries.
    #[get(type(copy))]
    pub(crate) mcp_hash: u64,
    /// Digest over active plugin-contributed tool definitions.
    #[get(type(copy))]
    pub(crate) plugins_hash: u64,
    /// Digest over the user-authored custom system persona text.
    #[get(type(copy))]
    pub(crate) persona_hash: u64,
    /// Digest over the static host/workspace environment block.
    #[get(type(copy))]
    pub(crate) environment_hash: u64,
    /// Digest over the active session permission posture.
    #[get(type(copy))]
    pub(crate) permissions_hash: u64,
    /// Digest over active live vision (screen/camera) toggle permissions.
    #[get(type(copy))]
    pub(crate) vision_hash: u64,
    /// Digest over any injected long-term memory header context.
    #[get(type(copy))]
    pub(crate) memory_hash: u64,
    /// Digest over configured sub-agent/coordination role descriptors.
    #[get(type(copy))]
    pub(crate) roles_hash: u64,
}

/// Per-session deferred runtime drift recorded while a thread's frozen prompt prefix remains pinned for KV-cache stability.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct PendingPromptRefresh {
    /// Whether external skills changed since the active prompt epoch was frozen.
    #[get(type(copy))]
    pub(crate) skills_changed: bool,
    /// Whether MCP servers or MCP configuration changed since the active epoch.
    #[get(type(copy))]
    pub(crate) mcp_changed: bool,
    /// Whether plugin tool definitions changed since the active epoch.
    #[get(type(copy))]
    pub(crate) plugins_changed: bool,
    /// Whether the custom system persona changed since the active epoch.
    #[get(type(copy))]
    pub(crate) persona_changed: bool,
    /// Whether the static environment block changed since the active epoch.
    #[get(type(copy))]
    pub(crate) environment_changed: bool,
    /// Whether the active permission posture changed since the active epoch.
    #[get(type(copy))]
    pub(crate) permissions_changed: bool,
    /// Whether live vision permission toggles changed since the active epoch.
    #[get(type(copy))]
    pub(crate) vision_changed: bool,
    /// Whether long-term memory header context changed since the active epoch.
    #[get(type(copy))]
    pub(crate) memory_changed: bool,
    /// Whether coordination role definitions changed since the active epoch.
    #[get(type(copy))]
    pub(crate) roles_changed: bool,
    /// Monotonic generation incremented whenever the pending drift digest transitions to a new state.
    #[get(type(copy))]
    pub(crate) change_gen: u64,
    /// Latest `change_gen` already emitted once as a trailing `<availability_notice>` in a user message.
    #[get(type(copy))]
    pub(crate) last_notified_gen: u64,
    /// Sorted tool names added in live definitions since this prompt epoch froze.
    pub(crate) added_tools: Vec<String>,
    /// Sorted tool names removed from live definitions since this prompt epoch froze.
    pub(crate) removed_tools: Vec<String>,
    /// Sorted external skill identifiers added since this prompt epoch froze.
    pub(crate) added_skills: Vec<String>,
    /// Sorted external skill identifiers removed since this prompt epoch froze.
    pub(crate) removed_skills: Vec<String>,
    /// Combined digest of the live fingerprints and name sets matching `change_gen`.
    #[get(type(copy))]
    pub(crate) live_digest: u64,
}

/// Immutable per-session snapshot pinning system prompts, canonical tool schemas, and source fingerprints across a compaction window.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct FrozenPromptSnapshot {
    /// Monotonic 1-based prompt epoch for this thread (`1` on first window, incremented on compaction refresh).
    #[get(type(copy))]
    pub(crate) prompt_epoch: u64,
    /// Unix epoch timestamp in milliseconds when this snapshot was built or committed.
    #[get(type(copy))]
    pub(crate) frozen_at_epoch_ms: u64,
    /// Combined 64-bit FNV-1a digest over `primary_system`, `frozen_context_system`, and canonical `frozen_tool_schemas`.
    #[get(type(copy))]
    pub(crate) prefix_fingerprint: u64,
    /// `true` when prepared at window start before the provider answers the first request (rebuilt from live on retry until answered).
    #[get(type(copy))]
    pub(crate) is_pending_freeze: bool,
    /// Frozen immutable Block 0 primary system prompt text.
    pub(crate) primary_system: String,
    /// Frozen Block 1 runtime context system prompt text (permissions, vision, budgeted skill catalog).
    pub(crate) frozen_context_system: String,
    /// Canonically sorted OpenAI-style function tool schemas emitted in top-level `tools` for this compaction window.
    pub(crate) frozen_tool_schemas: Vec<serde_json::Value>,
    /// Full canonically sorted tool schema catalog (including deferred tools) frozen for `tool_search` and `mcp_invoke`.
    #[serde(default)]
    pub(crate) frozen_catalog_schemas: Vec<serde_json::Value>,
    /// Sorted set of tool names present in `frozen_tool_schemas`.
    pub(crate) frozen_tool_names: BTreeSet<String>,
    /// Sorted set of discovered external skill identifiers present when this epoch froze.
    pub(crate) frozen_skill_ids: BTreeSet<String>,
    /// Source fingerprints recorded when this snapshot was captured.
    pub(crate) fingerprints: PromptRefreshFingerprints,
    /// Optional owning thread identifier scoping persisted pre-compaction transcript archives.
    #[serde(default)]
    pub(crate) transcript_thread_id: String,
}

/// Single persisted pre-compaction message stored inside an [`ArchivedTranscriptSegment`].
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ArchivedTranscriptEntry {
    /// Zero-based sequential turn index within the owning thread's archived transcript history.
    #[get(type(copy))]
    pub(crate) turn_index: usize,
    /// Normalized message role (`"user"`, `"assistant"`, `"tool"`, or `"system"`).
    pub(crate) role: String,
    /// Optional display author or model label.
    pub(crate) author: String,
    /// Optional formatted timestamp captured when the message was created.
    pub(crate) timestamp: String,
    /// Full message text content archived before compaction.
    pub(crate) content: String,
}

/// Contiguous slice of pre-compaction turns archived atomically to disk when a thread compacts.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ArchivedTranscriptSegment {
    /// Stable monotonic segment identifier within the thread (for example `"seg-1"`).
    pub(crate) segment_id: String,
    /// Owning conversation thread identifier.
    pub(crate) thread_id: String,
    /// Unix epoch timestamp in milliseconds when this segment was archived.
    #[get(type(copy))]
    pub(crate) archived_at_epoch_ms: u64,
    /// Compaction trigger label that produced this archive segment.
    pub(crate) trigger: String,
    /// Inclusive starting zero-based turn index in `entries`.
    #[get(type(copy))]
    pub(crate) start_turn: usize,
    /// Inclusive ending zero-based turn index in `entries`.
    #[get(type(copy))]
    pub(crate) end_turn: usize,
    /// Ordered archived message entries spanning `start_turn..=end_turn`.
    pub(crate) entries: Vec<ArchivedTranscriptEntry>,
}

/// Versioned per-thread container persisting archived pre-compaction transcript segments on disk.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ArchivedTranscriptBundle {
    /// Archive schema version (`ARCHIVED_TRANSCRIPT_SCHEMA_VERSION`).
    #[get(type(copy))]
    pub(crate) version: u32,
    /// Owning conversation thread identifier.
    pub(crate) thread_id: String,
    /// Chronologically ordered archived transcript segments (oldest first).
    pub(crate) segments: Vec<ArchivedTranscriptSegment>,
}

/// Ranked match returned by `transcript_search` over a thread's [`ArchivedTranscriptBundle`].
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct TranscriptSearchHit {
    /// Identifier of the matching archived segment.
    pub(crate) segment_id: String,
    /// Zero-based turn index of the matching archived entry.
    #[get(type(copy))]
    pub(crate) turn_index: usize,
    /// Normalized role of the matching entry.
    pub(crate) role: String,
    /// Deterministic BM25 and exact-match relevance score.
    #[get(type(copy))]
    pub(crate) score: f64,
    /// Bounded UTF-8-safe snippet surrounding the match.
    pub(crate) snippet: String,
}
