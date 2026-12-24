use super::*;

/// Non-destructive surface projection operation applied over an inclusive sequence range of raw session events.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum SurfaceOp {
    /// Replaces raw events in `start..=end` on the model-facing surface while keeping raw events intact on disk.
    Replace {
        /// Inclusive starting event sequence number replaced on the model surface.
        start: u64,
        /// Inclusive ending event sequence number replaced on the model surface.
        end: u64,
    },
}

/// Lifecycle status of a flat checklist item managed by `todo_write`.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HarnessTodoStatus {
    /// Scheduled work not yet started.
    #[default]
    Pending,
    /// Work actively underway.
    InProgress,
    /// Finished work item.
    Completed,
}

/// Isolation mode controlling how a subagent initializes its context window.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SubagentMode {
    /// Starts in a completely fresh isolated context window with zero parent turn noise.
    #[default]
    Spawn,
    /// Forks from the parent's completed model surface history to share background and prefix KV cache.
    Fork,
}

/// Terminal outcome status emitted through the dedicated `subagent_report` channel.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SubagentReportStatus {
    /// Subagent completed its delegated assignment cleanly.
    #[default]
    Completed,
    /// Subagent paused on a blocker requiring coordinator input.
    Blocked,
    /// Subagent failed to complete its assignment.
    Failed,
}

/// Discovery event kind emitted by the hierarchical agent instruction tracker.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InstructionDeltaKind {
    /// Newly discovered rule file in an entered subdirectory.
    Added,
    /// Previously loaded rule file whose trimmed content digest changed on disk.
    Updated,
    /// Previously loaded rule file removed from disk.
    Removed,
}

/// Single append-only event recorded losslessly in [`SessionEventLog`].
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SessionEventKind {
    /// Human user prompt turn.
    UserMessage {
        /// Raw user prompt content.
        content: String,
    },
    /// Assistant model output with optional reasoning trace and tool call invocations.
    AssistantMessage {
        /// Visible assistant Markdown content.
        content: String,
        /// Optional reasoning content preserved for multi-turn echo.
        #[serde(default)]
        reasoning_content: String,
        /// Structured tool calls emitted during this assistant step.
        #[serde(default)]
        tool_calls: Vec<LlmToolCall>,
    },
    /// Lossless raw tool execution output correlated to a prior assistant tool call.
    ToolResult {
        /// Correlated provider tool call identifier.
        tool_call_id: String,
        /// Executed tool name.
        tool_name: String,
        /// Full unpruned tool output payload preserved permanently in the log.
        content: String,
        /// Whether tool execution returned an error.
        #[serde(default)]
        is_error: bool,
    },
    /// Append-only `<system-reminder>` message preserving historical KV-cache prefixes.
    SystemReminder {
        /// Reminder body wrapped in `<system-reminder>` tags when projected.
        content: String,
        /// Optional source file path or trigger tag.
        #[serde(default)]
        source: String,
    },
    /// Full-list replacement snapshot emitted by `todo_write`.
    TodoWrite {
        /// Complete ordered replacement checklist.
        items: Vec<HarnessTodoItem>,
    },
    /// Concise distilled conclusion emitted back to a parent session via `subagent_report`.
    SubagentReport {
        /// Unique subagent identifier.
        agent_id: String,
        /// Isolation mode (`spawn` or `fork`) used by the subagent.
        mode: SubagentMode,
        /// Terminal report status.
        status: SubagentReportStatus,
        /// Concise distilled findings summary.
        summary: String,
        /// Optional referenced file paths or artifact identifiers.
        #[serde(default)]
        artifacts: Vec<String>,
    },
    /// Non-destructive model-surface replacement overlay produced by tool-result pruning or context compaction.
    SurfaceProjection {
        /// Replacement range specification (`op: replace`, `start..=end`).
        surface_op: SurfaceOp,
        /// Exact raw event sequence numbers superseded on the model-facing surface.
        source_event_seqs: Vec<u64>,
        /// Role emitted on the projected model surface for this replacement.
        replacement_role: LlmMessageRole,
        /// Pruned tool output or 8-section `<compacted-summary>` text shown to the model.
        replacement_content: String,
        /// Preserved tool call correlation id when replacing a `ToolResult`.
        #[serde(default)]
        tool_call_id: String,
        /// Preserved tool name when replacing a `ToolResult`.
        #[serde(default)]
        tool_name: String,
    },
}

/// Dual-watermark context occupancy tier driving background soft compaction vs. hard overflow compaction.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CompactionWatermark {
    /// Below soft watermark; continue appending on the hot KV prefix.
    #[default]
    Normal,
    /// Crossed soft watermark (`0.60E`); schedule asynchronous background checkpoint on hot prefix cache.
    SoftBackground,
    /// Crossed hard watermark (`0.95E`); trigger immediate overflow protection or deterministic fallback.
    HardOverflow,
}

/// Three-tier Outbox interruption level controlling how background results surface to the human user.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OutboxDeliveryLevel {
    /// Internal wait, coalescing batch, or silent worker rework; zero badge and zero user interruption.
    #[default]
    L0Silent,
    /// Routine progress or digest retained in desktop feed only without pushing external alerts.
    L1FeedOnly,
    /// Blocking decision, high-risk approval, or verified deliverable delivered as a concise pyramid brief.
    L2Interrupt,
}

/// Entry classification inside the off-window [`WorkingStateLedger`].
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkingStateLedgerEntryKind {
    /// Explicit user correction, taboo, or non-negotiable rule (`70%` reserved window share).
    #[default]
    HardConstraint,
    /// Open decision or question awaiting human input (`30%` reserved window share).
    PendingQuestion,
}
