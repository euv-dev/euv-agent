use super::*;

/// Inherent implementation of [`TerminalSessionCheckpoint`].
impl TerminalSessionCheckpoint {
    /// Returns the command line that was running at exit, if any, without panicking on `None`.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Active command line when present.
    #[must_use]
    pub fn last_running_command(&self) -> Option<&str> {
        let Self {
            last_running_command,
            ..
        } = self;
        last_running_command.as_deref()
    }

    /// Returns the most recently recorded command exit code, if known, without panicking on `None`.
    ///
    /// # Returns
    ///
    /// - `Option<i32>` - Recorded exit code when available.
    #[must_use]
    pub fn last_exit_code(&self) -> Option<i32> {
        let Self { last_exit_code, .. } = self;
        *last_exit_code
    }
}

/// Inherent implementation of [`ColdStartRecoveryBundle`].
impl ColdStartRecoveryBundle {
    /// Enforces bounded retention limits across tasks, terminal sessions, command histories, and output tails.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized bounded recovery bundle.
    #[must_use]
    pub fn sanitized(mut self) -> Self {
        self.get_mut_tasks()
            .retain(|t: &InFlightTaskCheckpoint| !t.get_task_id().trim().is_empty());
        if self.get_tasks().len() > COLD_START_RECOVERY_MAX_TASKS {
            let excess: usize = self.get_tasks().len() - COLD_START_RECOVERY_MAX_TASKS;
            let _: Vec<InFlightTaskCheckpoint> = self.get_mut_tasks().drain(..excess).collect();
        }
        self.get_mut_terminal_sessions()
            .retain(|s: &TerminalSessionCheckpoint| !s.get_session_id().trim().is_empty());
        if self.get_terminal_sessions().len() > COLD_START_RECOVERY_MAX_TERMINALS {
            let excess: usize =
                self.get_terminal_sessions().len() - COLD_START_RECOVERY_MAX_TERMINALS;
            let _: Vec<TerminalSessionCheckpoint> =
                self.get_mut_terminal_sessions().drain(..excess).collect();
        }
        for session in self.get_mut_terminal_sessions().iter_mut() {
            if session.get_command_history().len() > COLD_START_RECOVERY_MAX_CMD_HISTORY {
                let excess: usize =
                    session.get_command_history().len() - COLD_START_RECOVERY_MAX_CMD_HISTORY;
                let _: Vec<String> = session.get_mut_command_history().drain(..excess).collect();
            }
            if session.get_output_tail().len() > COLD_START_RECOVERY_MAX_OUTPUT_TAIL {
                let excess: usize =
                    session.get_output_tail().len() - COLD_START_RECOVERY_MAX_OUTPUT_TAIL;
                let _: Vec<String> = session.get_mut_output_tail().drain(..excess).collect();
            }
        }
        self.get_mut_delivery_watermarks()
            .retain(|w: &SubAgentDeliveryWatermark| !w.get_task_id().trim().is_empty());
        if self.get_delivery_watermarks().len() > COLD_START_RECOVERY_MAX_WATERMARKS {
            let excess: usize =
                self.get_delivery_watermarks().len() - COLD_START_RECOVERY_MAX_WATERMARKS;
            let _: Vec<SubAgentDeliveryWatermark> =
                self.get_mut_delivery_watermarks().drain(..excess).collect();
        }
        self
    }

    /// Transitions every `Running` task checkpoint to `InterruptedOnColdStart` while preserving terminal session `was_running_at_exit` flags.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of previously `Running` task checkpoints marked interrupted.
    pub fn mark_running_as_interrupted(&mut self) -> usize {
        let mut count: usize = 0;
        for task in self.get_mut_tasks().iter_mut() {
            if task.get_status() == TaskCheckpointStatus::Running {
                let _: &mut InFlightTaskCheckpoint =
                    task.set_status(TaskCheckpointStatus::InterruptedOnColdStart);
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// Inserts or updates an [`InFlightTaskCheckpoint`] keyed by `task_id`.
    ///
    /// # Arguments
    ///
    /// - `InFlightTaskCheckpoint` - Task checkpoint to upsert.
    pub fn upsert_task(&mut self, checkpoint: InFlightTaskCheckpoint) {
        let tid: String = checkpoint.get_task_id().trim().to_string();
        if tid.is_empty() {
            return;
        }
        let tasks: &mut Vec<InFlightTaskCheckpoint> = self.get_mut_tasks();
        if let Some(existing) = tasks
            .iter_mut()
            .find(|t: &&mut InFlightTaskCheckpoint| t.get_task_id() == &tid)
        {
            *existing = checkpoint;
        } else {
            tasks.push(checkpoint);
            if tasks.len() > COLD_START_RECOVERY_MAX_TASKS {
                let excess: usize = tasks.len() - COLD_START_RECOVERY_MAX_TASKS;
                let _: Vec<InFlightTaskCheckpoint> = tasks.drain(..excess).collect();
            }
        }
    }

    /// Removes a completed task checkpoint identified by `task_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Completed task identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching checkpoint was removed.
    pub fn complete_task(&mut self, task_id: &str) -> bool {
        let prev_len: usize = self.get_tasks().len();
        self.get_mut_tasks()
            .retain(|t: &InFlightTaskCheckpoint| t.get_task_id() != task_id);
        self.get_tasks().len() < prev_len
    }

    /// Marks an interrupted task checkpoint as `Resumed`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target task identifier.
    /// - `u64` - Update timestamp in Unix epoch milliseconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching task was found and updated.
    pub fn mark_task_resumed(&mut self, task_id: &str, updated_at_ms: u64) -> bool {
        if let Some(task) = self
            .get_mut_tasks()
            .iter_mut()
            .find(|t: &&mut InFlightTaskCheckpoint| t.get_task_id() == task_id)
        {
            let _: &mut InFlightTaskCheckpoint = task
                .set_status(TaskCheckpointStatus::Resumed)
                .set_updated_at_ms(updated_at_ms);
            return true;
        }
        false
    }

    /// Marks an interrupted task checkpoint as `Dismissed`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target task identifier.
    /// - `u64` - Update timestamp in Unix epoch milliseconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching task was found and updated.
    pub fn dismiss_task(&mut self, task_id: &str, updated_at_ms: u64) -> bool {
        if let Some(task) = self
            .get_mut_tasks()
            .iter_mut()
            .find(|t: &&mut InFlightTaskCheckpoint| t.get_task_id() == task_id)
        {
            let _: &mut InFlightTaskCheckpoint = task
                .set_status(TaskCheckpointStatus::Dismissed)
                .set_updated_at_ms(updated_at_ms);
            return true;
        }
        false
    }

    /// Returns all task checkpoints currently awaiting recovery (`TaskCheckpointStatus::InterruptedOnColdStart`).
    ///
    /// # Returns
    ///
    /// - `Vec<InFlightTaskCheckpoint>` - Cloned list of interrupted tasks awaiting resume or dismissal.
    #[must_use]
    pub fn interrupted_tasks(&self) -> Vec<InFlightTaskCheckpoint> {
        self.get_tasks()
            .iter()
            .filter(|t: &&InFlightTaskCheckpoint| {
                t.get_status() == TaskCheckpointStatus::InterruptedOnColdStart
            })
            .cloned()
            .collect()
    }

    /// Inserts or updates a [`TerminalSessionCheckpoint`] keyed by `session_id`.
    ///
    /// # Arguments
    ///
    /// - `TerminalSessionCheckpoint` - Terminal session checkpoint to upsert.
    pub fn upsert_terminal_session(&mut self, mut checkpoint: TerminalSessionCheckpoint) {
        let sid: String = checkpoint.get_session_id().trim().to_string();
        if sid.is_empty() {
            return;
        }
        if checkpoint.get_command_history().len() > COLD_START_RECOVERY_MAX_CMD_HISTORY {
            let excess: usize =
                checkpoint.get_command_history().len() - COLD_START_RECOVERY_MAX_CMD_HISTORY;
            let _: Vec<String> = checkpoint
                .get_mut_command_history()
                .drain(..excess)
                .collect();
        }
        if checkpoint.get_output_tail().len() > COLD_START_RECOVERY_MAX_OUTPUT_TAIL {
            let excess: usize =
                checkpoint.get_output_tail().len() - COLD_START_RECOVERY_MAX_OUTPUT_TAIL;
            let _: Vec<String> = checkpoint.get_mut_output_tail().drain(..excess).collect();
        }
        let sessions: &mut Vec<TerminalSessionCheckpoint> = self.get_mut_terminal_sessions();
        if let Some(existing) = sessions
            .iter_mut()
            .find(|s: &&mut TerminalSessionCheckpoint| s.get_session_id() == &sid)
        {
            *existing = checkpoint;
        } else {
            sessions.push(checkpoint);
            if sessions.len() > COLD_START_RECOVERY_MAX_TERMINALS {
                let excess: usize = sessions.len() - COLD_START_RECOVERY_MAX_TERMINALS;
                let _: Vec<TerminalSessionCheckpoint> = sessions.drain(..excess).collect();
            }
        }
    }

    /// Clears `was_running_at_exit` on a terminal session checkpoint and records its final exit code when known.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target terminal session identifier.
    /// - `Option<i32>` - Optional exit status code to record.
    /// - `u64` - Update timestamp in Unix epoch milliseconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching terminal session checkpoint was found and updated.
    pub fn clear_terminal_running_flag(
        &mut self,
        session_id: &str,
        exit_code: Option<i32>,
        updated_at_ms: u64,
    ) -> bool {
        if let Some(session) = self
            .get_mut_terminal_sessions()
            .iter_mut()
            .find(|s: &&mut TerminalSessionCheckpoint| s.get_session_id() == session_id)
        {
            let _: &mut TerminalSessionCheckpoint = session
                .set_was_running_at_exit(false)
                .set_last_exit_code(exit_code)
                .set_updated_at_ms(updated_at_ms);
            return true;
        }
        false
    }

    /// Transitions every `Running` sub-agent delivery watermark to `InterruptedUndelivered` so cold-start recovery surfaces unfinished work exactly once.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of `Running` delivery watermarks transitioned to `InterruptedUndelivered`.
    pub fn mark_running_watermarks_interrupted(&mut self) -> usize {
        let mut count: usize = 0;
        for watermark in self.get_mut_delivery_watermarks().iter_mut() {
            if watermark.get_state() == SubAgentDeliveryState::Running {
                let _: &mut SubAgentDeliveryWatermark =
                    watermark.set_state(SubAgentDeliveryState::InterruptedUndelivered);
                count = count.saturating_add(1);
            }
        }
        count
    }

    /// Inserts or updates a [`SubAgentDeliveryWatermark`] keyed by `task_id` without ever regressing an already `Delivered` record.
    ///
    /// # Arguments
    ///
    /// - `SubAgentDeliveryWatermark` - Delivery watermark snapshot to persist.
    pub fn upsert_delivery_watermark(&mut self, watermark: SubAgentDeliveryWatermark) {
        let tid: String = watermark.get_task_id().trim().to_string();
        if tid.is_empty() {
            return;
        }
        let watermarks: &mut Vec<SubAgentDeliveryWatermark> = self.get_mut_delivery_watermarks();
        if let Some(existing) = watermarks
            .iter_mut()
            .find(|w: &&mut SubAgentDeliveryWatermark| w.get_task_id() == &tid)
        {
            if existing.get_state() == SubAgentDeliveryState::Delivered {
                return;
            }
            *existing = watermark;
        } else {
            watermarks.push(watermark);
            if watermarks.len() > COLD_START_RECOVERY_MAX_WATERMARKS {
                let excess: usize = watermarks.len() - COLD_START_RECOVERY_MAX_WATERMARKS;
                let _: Vec<SubAgentDeliveryWatermark> = watermarks.drain(..excess).collect();
            }
        }
    }

    /// Marks an undelivered sub-agent watermark (`CompletedUndelivered` or `InterruptedUndelivered`) as `Delivered` exactly once.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target sub-agent task identifier.
    /// - `u64` - Delivery timestamp in Unix epoch milliseconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only on the first transition into `Delivered`; `false` when missing, still active, or already delivered.
    pub fn mark_delivery_watermark_delivered(
        &mut self,
        task_id: &str,
        delivered_at_ms: u64,
    ) -> bool {
        if let Some(watermark) = self
            .get_mut_delivery_watermarks()
            .iter_mut()
            .find(|w: &&mut SubAgentDeliveryWatermark| w.get_task_id() == task_id)
        {
            let state: SubAgentDeliveryState = watermark.get_state();
            if state == SubAgentDeliveryState::CompletedUndelivered
                || state == SubAgentDeliveryState::InterruptedUndelivered
            {
                let _: &mut SubAgentDeliveryWatermark = watermark
                    .set_state(SubAgentDeliveryState::Delivered)
                    .set_delivered_at_ms(delivered_at_ms)
                    .set_updated_at_ms(delivered_at_ms);
                return true;
            }
        }
        false
    }

    /// Returns all completed or interrupted sub-agent delivery watermarks not yet delivered to their parent thread.
    ///
    /// # Returns
    ///
    /// - `Vec<SubAgentDeliveryWatermark>` - Cloned list of pending undelivered watermarks.
    #[must_use]
    pub fn pending_deliveries(&self) -> Vec<SubAgentDeliveryWatermark> {
        self.get_delivery_watermarks()
            .iter()
            .filter(|w: &&SubAgentDeliveryWatermark| {
                let state: SubAgentDeliveryState = w.get_state();
                state == SubAgentDeliveryState::CompletedUndelivered
                    || state == SubAgentDeliveryState::InterruptedUndelivered
            })
            .cloned()
            .collect()
    }

    /// Returns all queued sub-agent delivery watermarks eligible for re-dispatch after a cold start.
    ///
    /// # Returns
    ///
    /// - `Vec<SubAgentDeliveryWatermark>` - Cloned list of `Queued` delivery watermarks.
    #[must_use]
    pub fn queued_watermarks(&self) -> Vec<SubAgentDeliveryWatermark> {
        self.get_delivery_watermarks()
            .iter()
            .filter(|w: &&SubAgentDeliveryWatermark| w.get_state() == SubAgentDeliveryState::Queued)
            .cloned()
            .collect()
    }
}

/// Static associated API wrappers on `ColdStartRecoveryBundle`.
impl ColdStartRecoveryBundle {
    /// Returns the default persistent path (`~/.euv-agent/cold_start_recovery.json`) for storing cold-start recovery checkpoints.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Resolved local JSON checkpoint file path.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn default_path() -> PathBuf {
        default_cold_start_recovery_path()
    }

    /// Returns the relative fallback cold-start recovery checkpoint path on WebAssembly targets.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Relative `cold_start_recovery.json` path.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn default_path() -> PathBuf {
        default_cold_start_recovery_path()
    }

    /// Loads persisted cold-start recovery checkpoints from `path`, transitions any `Running` tasks to `InterruptedOnColdStart`, preserves terminal `was_running_at_exit` flags, and persists the marked state atomically.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Source `cold_start_recovery.json` file path.
    ///
    /// # Returns
    ///
    /// - `ColdStartRecoveryBundle` - Loaded recovery bundle with previously running tasks marked interrupted.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn load_and_mark_interrupted(path: &Path) -> ColdStartRecoveryBundle {
        load_cold_start_recovery_and_mark_interrupted(path)
    }

    /// Returns an empty cold-start recovery bundle on WebAssembly (browser persistence uses `web_load_cold_start_recovery`).
    ///
    /// # Arguments
    ///
    /// - `&Path` - Ignored path on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `ColdStartRecoveryBundle` - Empty default bundle.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn load_and_mark_interrupted(path: &Path) -> ColdStartRecoveryBundle {
        load_cold_start_recovery_and_mark_interrupted(path)
    }

    /// Atomically persists `bundle` to `path` via temp-file write and rename so sudden process exits never leave partial JSON.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Destination `cold_start_recovery.json` file path.
    /// - `&ColdStartRecoveryBundle` - Cold-start recovery bundle to persist.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on durable atomic commit or filesystem error diagnostic.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save(path: &Path, bundle: &ColdStartRecoveryBundle) -> Result<(), String> {
        save_cold_start_recovery(path, bundle)
    }

    /// No-op filesystem recovery persistence stub on WebAssembly (browser persistence uses `web_save_cold_start_recovery`).
    ///
    /// # Arguments
    ///
    /// - `&Path` - Ignored path on WebAssembly.
    /// - `&ColdStartRecoveryBundle` - Ignored bundle on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Always returns `Ok(())`.
    #[cfg(target_arch = "wasm32")]
    pub fn save(path: &Path, bundle: &ColdStartRecoveryBundle) -> Result<(), String> {
        save_cold_start_recovery(path, bundle)
    }
}
