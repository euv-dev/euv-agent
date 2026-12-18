use super::*;

/// Display and lifecycle helpers for [`ThreadRunStatus`].
impl ThreadRunStatus {
    /// Returns the concise human-readable label for this thread lifecycle status.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Compact sidebar status label (`"Idle"`, `"Running"`, `"Approval"`, `"Done"`, or `"Failed"`).
    #[must_use]
    pub fn display_label(self) -> &'static str {
        match self {
            Self::Idle => THREAD_STATUS_LABEL_IDLE,
            Self::Running => THREAD_STATUS_LABEL_RUNNING,
            Self::AwaitingApproval => THREAD_STATUS_LABEL_AWAITING_APPROVAL,
            Self::Completed => THREAD_STATUS_LABEL_COMPLETED,
            Self::Failed => THREAD_STATUS_LABEL_FAILED,
        }
    }

    /// Reports whether this thread currently requires active polling or user approval attention.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `Running` or `AwaitingApproval`.
    #[must_use]
    pub fn is_active(self) -> bool {
        matches!(self, Self::Running | Self::AwaitingApproval)
    }
}

/// Display and indexing helpers for [`ScheduleOverlapPolicy`].
impl ScheduleOverlapPolicy {
    /// Returns the concise UI label representing this overlap policy.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Compact display label (`"Skip"`, `"Queue"`, or `"Parallel"`).
    #[must_use]
    pub fn display_label(self) -> &'static str {
        match self {
            Self::SkipIfRunning => OVERLAP_LABEL_SKIP,
            Self::QueueOne => OVERLAP_LABEL_QUEUE,
            Self::AllowConcurrent => OVERLAP_LABEL_CONCURRENT,
        }
    }

    /// Returns all supported overlap policies in canonical UI selector order.
    ///
    /// # Returns
    ///
    /// - `[Self; 3]` - Ordered overlap policy array.
    #[must_use]
    pub fn all() -> [Self; 3] {
        [Self::SkipIfRunning, Self::QueueOne, Self::AllowConcurrent]
    }

    /// Resolves an overlap policy from a zero-based UI selector index, defaulting to [`Self::SkipIfRunning`].
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based selector index.
    ///
    /// # Returns
    ///
    /// - `Self` - Corresponding overlap policy.
    #[must_use]
    pub fn from_index(index: usize) -> Self {
        match index {
            1 => Self::QueueOne,
            2 => Self::AllowConcurrent,
            _ => Self::SkipIfRunning,
        }
    }

    /// Returns the zero-based UI selector index for this overlap policy.
    ///
    /// # Returns
    ///
    /// - `usize` - Canonical selector index (`0`, `1`, or `2`).
    #[must_use]
    pub fn to_index(self) -> usize {
        match self {
            Self::SkipIfRunning => 0,
            Self::QueueOne => 1,
            Self::AllowConcurrent => 2,
        }
    }
}

/// Lifecycle helpers for [`ScheduledTaskRunState`].
impl ScheduledTaskRunState {
    /// Reports whether this run state is terminal and no longer occupying an active execution slot.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `Succeeded`, `Failed`, `TimedOut`, and `Cancelled`.
    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Succeeded | Self::Failed | Self::TimedOut | Self::Cancelled
        )
    }

    /// Returns the human-readable display label for this lifecycle state.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Compact state label.
    #[must_use]
    pub fn display_label(self) -> &'static str {
        match self {
            Self::Queued => RUN_STATE_LABEL_QUEUED,
            Self::Running => RUN_STATE_LABEL_RUNNING,
            Self::Succeeded => RUN_STATE_LABEL_SUCCEEDED,
            Self::Failed => RUN_STATE_LABEL_FAILED,
            Self::TimedOut => RUN_STATE_LABEL_TIMED_OUT,
            Self::Cancelled => RUN_STATE_LABEL_CANCELLED,
        }
    }
}

/// Safe non-panicking accessors and builder helpers for [`ScheduledTaskRunRecord`].
impl ScheduledTaskRunRecord {
    /// Returns the optional error diagnostic message without panicking when absent.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Error message reference when present.
    #[must_use]
    pub fn error_ref(&self) -> Option<&str> {
        let Self { error, .. } = self;
        error.as_deref()
    }

    /// Attaches retry metadata, output preview, and optional error diagnostics to this run record.
    ///
    /// # Arguments
    ///
    /// - `u32` - Zero-based retry attempt index.
    /// - `String` - Human-readable run output preview.
    /// - `Option<String>` - Optional error diagnostic message.
    ///
    /// # Returns
    ///
    /// - `Self` - Enriched run record.
    #[must_use]
    pub fn with_details(
        mut self,
        retry_attempt: u32,
        output_preview: String,
        error: Option<String>,
    ) -> Self {
        let _: &mut Self = self
            .set_retry_attempt(retry_attempt)
            .set_output_preview(output_preview)
            .set_error(error);
        self
    }
}

/// Long-running policy, clamping, and history helpers for [`ScheduledAgentTask`].
impl ScheduledAgentTask {
    /// Returns the effective wall-clock timeout in seconds, falling back to `1800s` when unset (`0`) and clamping to `10..=86400`.
    ///
    /// # Returns
    ///
    /// - `u64` - Validated timeout duration in seconds.
    #[must_use]
    pub fn effective_timeout_secs(&self) -> u64 {
        let raw: u64 = self.get_timeout_secs();
        if raw == 0 {
            SCHEDULE_TIMEOUT_DEFAULT_SECS
        } else {
            clamp_schedule_timeout_secs(raw)
        }
    }

    /// Returns the effective retry ceiling clamped to `0..=5`.
    ///
    /// # Returns
    ///
    /// - `u32` - Validated maximum retries.
    #[must_use]
    pub fn effective_max_retries(&self) -> u32 {
        clamp_schedule_max_retries(self.get_max_retries())
    }

    /// Returns the effective base retry backoff in seconds, falling back to `30s` when unset (`0`) and clamping to `5..=3600`.
    ///
    /// # Returns
    ///
    /// - `u64` - Validated base retry backoff in seconds.
    #[must_use]
    pub fn effective_retry_backoff_secs(&self) -> u64 {
        let raw: u64 = self.get_retry_backoff_secs();
        if raw == 0 {
            SCHEDULE_RETRY_BACKOFF_DEFAULT_SECS
        } else {
            clamp_schedule_retry_backoff_secs(raw)
        }
    }

    /// Returns the optional dedicated thread identifier isolating this task's output from foreground chat.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Dedicated thread identifier when configured.
    #[must_use]
    pub fn dedicated_thread_id_ref(&self) -> Option<&str> {
        let Self {
            dedicated_thread_id,
            ..
        } = self;
        dedicated_thread_id.as_deref()
    }

    /// Applies clamped long-running execution policy settings to this task in a fluent builder style.
    ///
    /// # Arguments
    ///
    /// - `u64` - Requested wall-clock timeout in seconds (clamped to `10..=86400`).
    /// - `u32` - Requested maximum retries (clamped to `0..=5`).
    /// - `u64` - Requested base retry backoff in seconds (clamped to `5..=3600`).
    /// - `ScheduleOverlapPolicy` - Overlap policy for overlapping ticks.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated scheduled task with clamped long-running policy fields.
    #[must_use]
    pub fn with_long_run_policy(
        mut self,
        timeout_secs: u64,
        max_retries: u32,
        retry_backoff_secs: u64,
        overlap_policy: ScheduleOverlapPolicy,
    ) -> Self {
        let _: &mut Self = self
            .set_timeout_secs(clamp_schedule_timeout_secs(timeout_secs))
            .set_max_retries(clamp_schedule_max_retries(max_retries))
            .set_retry_backoff_secs(clamp_schedule_retry_backoff_secs(retry_backoff_secs))
            .set_overlap_policy(overlap_policy);
        self
    }

    /// Appends a completed [`ScheduledTaskRunRecord`] while maintaining the 10-entry ring buffer cap and `last_duration_ms`.
    ///
    /// # Arguments
    ///
    /// - `ScheduledTaskRunRecord` - Completed execution record to append.
    pub fn record_run(&mut self, record: ScheduledTaskRunRecord) {
        let duration_ms: u64 = record.get_duration_ms();
        let _: &mut Self = self.set_last_duration_ms(duration_ms);
        let history: &mut Vec<ScheduledTaskRunRecord> = self.get_mut_run_history();
        history.push(record);
        if history.len() > SCHEDULE_RUN_HISTORY_CAPACITY {
            let overflow: usize = history.len() - SCHEDULE_RUN_HISTORY_CAPACITY;
            let _: Vec<ScheduledTaskRunRecord> = history.drain(0..overflow).collect();
        }
    }

    /// Returns a sanitized clone with all long-running limits clamped and `run_history` bounded to `10` entries.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized scheduled task ready for scheduling and persistence.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        let mut copy: Self = self.clone();
        let timeout_secs: u64 = copy.effective_timeout_secs();
        let max_retries: u32 = copy.effective_max_retries();
        let retry_backoff_secs: u64 = copy.effective_retry_backoff_secs();
        let _: &mut Self = copy
            .set_timeout_secs(timeout_secs)
            .set_max_retries(max_retries)
            .set_retry_backoff_secs(retry_backoff_secs);
        let history: &mut Vec<ScheduledTaskRunRecord> = copy.get_mut_run_history();
        if history.len() > SCHEDULE_RUN_HISTORY_CAPACITY {
            let overflow: usize = history.len() - SCHEDULE_RUN_HISTORY_CAPACITY;
            let _: Vec<ScheduledTaskRunRecord> = history.drain(0..overflow).collect();
        }
        copy
    }
}

/// Static associated API wrappers on `ScheduledAgentTask`.
impl ScheduledAgentTask {
    /// Clamps a scheduled task retry ceiling into the supported `[0, 5]` range.
    ///
    /// # Arguments
    ///
    /// - `u32` - Requested maximum retries.
    ///
    /// # Returns
    ///
    /// - `u32` - Clamped retry ceiling.
    #[must_use]
    pub fn clamp_max_retries(retries: u32) -> u32 {
        clamp_schedule_max_retries(retries)
    }

    /// Clamps a scheduled task timeout duration into the supported `[10, 86400]` second range.
    ///
    /// # Arguments
    ///
    /// - `u64` - Requested timeout in seconds.
    ///
    /// # Returns
    ///
    /// - `u64` - Clamped timeout in seconds.
    #[must_use]
    pub fn clamp_timeout_secs(secs: u64) -> u64 {
        clamp_schedule_timeout_secs(secs)
    }

    /// Computes the exponential-backoff retry delay (`base * 2^failed_attempt`) clamped to prevent overflow.
    ///
    /// # Arguments
    ///
    /// - `u64` - Base retry backoff delay in seconds.
    /// - `u32` - Zero-based index of the attempt that just failed (`0` for the initial run).
    ///
    /// # Returns
    ///
    /// - `u64` - Backoff delay in seconds before the next retry attempt.
    #[must_use]
    pub fn compute_retry_backoff_secs(base_backoff_secs: u64, failed_attempt: u32) -> u64 {
        compute_schedule_retry_backoff_secs(base_backoff_secs, failed_attempt)
    }
}

/// Display labels and classification helpers for [`SessionSnapshotTrigger`].
impl SessionSnapshotTrigger {
    /// Returns a concise human-readable English display label for this snapshot trigger.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Compact display badge label.
    #[must_use]
    pub const fn display_label(self) -> &'static str {
        match self {
            Self::Manual => SNAPSHOT_TRIGGER_LABEL_MANUAL,
            Self::AutoBeforeClear => SNAPSHOT_TRIGGER_LABEL_CLEAR,
            Self::AutoBeforeCompact => SNAPSHOT_TRIGGER_LABEL_COMPACT,
            Self::AutoBeforeRollback => SNAPSHOT_TRIGGER_LABEL_ROLLBACK,
        }
    }

    /// Returns `true` when this snapshot was captured automatically before a destructive session operation.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for automatic safety snapshots.
    #[must_use]
    pub const fn is_automatic(self) -> bool {
        !matches!(self, Self::Manual)
    }
}

/// Non-panicking optional field readers for [`SessionSnapshotConfig`].
impl SessionSnapshotConfig {
    /// Returns the optional workspace path slice.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Workspace path when recorded.
    #[must_use]
    pub fn workspace_path_str(&self) -> Option<&str> {
        let Self { workspace_path, .. } = self;
        workspace_path.as_deref()
    }

    /// Returns the optional model provider profile identifier slice.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Model profile identifier when recorded.
    #[must_use]
    pub fn model_profile_id_str(&self) -> Option<&str> {
        let Self {
            model_profile_id, ..
        } = self;
        model_profile_id.as_deref()
    }
}

/// Non-panicking optional field reader for [`SessionSnapshotSummary`].
impl SessionSnapshotSummary {
    /// Returns the optional memory checkpoint identifier slice.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Memory checkpoint pointer when present.
    #[must_use]
    pub fn memory_checkpoint_id_str(&self) -> Option<&str> {
        let Self {
            memory_checkpoint_id,
            ..
        } = self;
        memory_checkpoint_id.as_deref()
    }
}

/// Summary projection and optional checkpoint readers for [`SessionSnapshotRecord`].
impl SessionSnapshotRecord {
    /// Projects this full snapshot record into a lightweight [`SessionSnapshotSummary`].
    ///
    /// # Returns
    ///
    /// - `SessionSnapshotSummary` - Compact metadata descriptor without message or block payloads.
    #[must_use]
    pub fn to_summary(&self) -> SessionSnapshotSummary {
        let Self {
            id,
            thread_id,
            label,
            trigger,
            created_at,
            created_epoch_ms,
            messages,
            raw_messages_json,
            call_records,
            memory_checkpoint_id,
            orchestrator_checkpoint_id,
            orchestrator_checkpoint_json,
            ..
        } = self;
        let msg_count: usize = if !raw_messages_json.is_empty() {
            raw_messages_json.len()
        } else {
            messages.len()
        };
        let has_orch: bool = orchestrator_checkpoint_id.is_some()
            || orchestrator_checkpoint_json
                .as_deref()
                .is_some_and(|raw: &str| !raw.trim().is_empty());
        SessionSnapshotSummary {
            id: id.clone(),
            thread_id: thread_id.clone(),
            label: label.clone(),
            trigger: *trigger,
            created_at: created_at.clone(),
            created_epoch_ms: *created_epoch_ms,
            message_count: msg_count,
            call_count: call_records.len(),
            has_orchestrator_checkpoint: has_orch,
            memory_checkpoint_id: memory_checkpoint_id.clone(),
        }
    }

    /// Returns the optional memory checkpoint identifier slice.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Memory checkpoint pointer when recorded.
    #[must_use]
    pub fn memory_checkpoint_id_str(&self) -> Option<&str> {
        let Self {
            memory_checkpoint_id,
            ..
        } = self;
        memory_checkpoint_id.as_deref()
    }

    /// Returns the optional orchestrator checkpoint identifier slice.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Orchestrator checkpoint pointer when recorded.
    #[must_use]
    pub fn orchestrator_checkpoint_id_str(&self) -> Option<&str> {
        let Self {
            orchestrator_checkpoint_id,
            ..
        } = self;
        orchestrator_checkpoint_id.as_deref()
    }

    /// Returns the optional serialized orchestrator checkpoint JSON slice.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Serialized checkpoint JSON when recorded.
    #[must_use]
    pub fn orchestrator_checkpoint_json_str(&self) -> Option<&str> {
        let Self {
            orchestrator_checkpoint_json,
            ..
        } = self;
        orchestrator_checkpoint_json.as_deref()
    }
}
