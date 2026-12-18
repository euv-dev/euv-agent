use super::*;

/// Live execution lifecycle status of a conversation thread displayed in the history sidebar.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ThreadRunStatus {
    /// Thread has no active run and no unacknowledged terminal outcome.
    #[default]
    Idle,
    /// Thread currently has an active background LLM or tool-execution turn in flight.
    Running,
    /// Thread is paused awaiting interactive user permission approval.
    AwaitingApproval,
    /// Thread finished its latest agent turn cleanly.
    Completed,
    /// Thread terminated its latest agent turn with an error.
    Failed,
}

/// Overlap handling strategy applied when a scheduled task's next tick arrives while an earlier run is still executing.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleOverlapPolicy {
    /// Skips overlapping ticks and advances the next deadline cleanly so long tasks never pile up.
    #[default]
    SkipIfRunning,
    /// Coalesces one or more missed ticks into strictly one follow-up run after the active execution finishes.
    QueueOne,
    /// Permits overlapping executions concurrently up to the scheduler engine's semaphore concurrency cap.
    AllowConcurrent,
}

/// Lifecycle state of an individual scheduled task execution attempt.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ScheduledTaskRunState {
    /// Waiting for an execution worker slot or queued follow-up turn.
    #[default]
    Queued,
    /// Actively executing inside the background scheduler runtime.
    Running,
    /// Finished cleanly without errors or cancellation.
    Succeeded,
    /// Exited with an execution error or caught worker panic.
    Failed,
    /// Exceeded its configured `timeout_secs` deadline and was cooperatively cancelled.
    TimedOut,
    /// Explicitly cancelled before completion via user or scheduler request.
    Cancelled,
}

/// Structured lifecycle event emitted by the long-running background schedule engine.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ScheduleEngineEvent {
    /// Dispatched a new background run for a scheduled task.
    Started {
        /// Stable identifier of the scheduled task.
        task_id: String,
        /// Unique identifier of this execution attempt.
        run_id: String,
        /// Human-readable task name.
        task_name: String,
    },
    /// Emitted incremental progress or overlap skip diagnostics from an active run.
    Progress {
        /// Stable identifier of the scheduled task.
        task_id: String,
        /// Unique identifier of the active execution attempt.
        run_id: String,
        /// Concise progress status message.
        message: String,
    },
    /// Recorded terminal completion of a scheduled task run with updated next schedule deadline.
    Completed {
        /// Stable identifier of the scheduled task.
        task_id: String,
        /// Terminal execution history record.
        record: ScheduledTaskRunRecord,
        /// Updated Unix epoch timestamp in seconds for the next trigger.
        next_run_epoch_secs: u64,
    },
    /// Armed an exponential-backoff retry after a failed or timed-out run.
    RetryScheduled {
        /// Stable identifier of the scheduled task.
        task_id: String,
        /// 1-based retry attempt number scheduled to execute next.
        attempt: u32,
        /// Unix epoch timestamp in seconds when the retry is due.
        retry_at_epoch_secs: u64,
        /// Human-readable cause for scheduling the retry.
        reason: String,
    },
}

/// Single chronological segment rendered in exact arrival order inside an assistant chat turn.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChatTimelineSegment {
    /// Model thinking or reasoning prose block emitted at this chronological point.
    Reasoning {
        /// Accumulated reasoning text for this contiguous thinking segment.
        text: String,
    },
    /// Assistant Markdown prose segment emitted at this chronological point.
    Text {
        /// Accumulated Markdown content for this contiguous prose segment.
        markdown: String,
    },
    /// Collapsible tool, shell command, MCP, client-control, or skill call record card referenced by `call_id`.
    Call {
        /// Stable [`AgentCallRecord`] correlation identifier.
        call_id: String,
    },
    /// Dynamically mounted native [`DynamicUiBlock`] referenced by its zero-based index in the message's block list.
    DynamicBlock {
        /// Zero-based index into the turn's ordered dynamic UI block list.
        block_index: usize,
    },
}

/// Origin reason explaining why a point-in-time session snapshot was captured.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionSnapshotTrigger {
    /// Explicitly created by the user via `/snapshot` or UI controls.
    #[default]
    Manual,
    /// Automatically captured immediately before `/clear` wiped the session.
    AutoBeforeClear,
    /// Automatically captured immediately before `/compact` trimmed history.
    AutoBeforeCompact,
    /// Automatically captured immediately before `/rollback` so rollbacks are reversible.
    AutoBeforeRollback,
}
