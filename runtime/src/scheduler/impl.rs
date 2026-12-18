use super::*;

/// Construction helpers for [`ScheduleRunOutput`].
impl ScheduleRunOutput {
    /// Creates a [`ScheduleRunOutput`] carrying an output preview with no checkpoint update.
    ///
    /// # Arguments
    ///
    /// - `String` - Output preview text.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed output payload.
    #[must_use]
    pub fn from_text(output_preview: String) -> Self {
        Self::new(output_preview, String::new())
    }

    /// Creates a [`ScheduleRunOutput`] carrying both an output preview and a persisted checkpoint summary.
    ///
    /// # Arguments
    ///
    /// - `String` - Output preview text.
    /// - `String` - Updated checkpoint summary for subsequent runs.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed output payload with checkpoint.
    #[must_use]
    pub fn with_checkpoint(output_preview: String, checkpoint_summary: String) -> Self {
        Self::new(output_preview, checkpoint_summary)
    }
}

/// Progress reporting methods for [`ScheduleProgressSink`].
impl ScheduleProgressSink {
    /// Emits a structured [`ScheduleEngineEvent::Progress`] update for the associated active run.
    ///
    /// # Arguments
    ///
    /// - `String` - Human-readable incremental progress message.
    pub fn emit(&self, message: String) {
        let Self {
            task_id,
            run_id,
            inner,
        } = self;
        let mut guard: RwLockWriteGuard<'_, ScheduleEngineInner> = write_engine_inner(inner);
        push_bounded_event(
            &mut guard.events,
            ScheduleEngineEvent::Progress {
                task_id: task_id.clone(),
                run_id: run_id.clone(),
                message,
            },
        );
    }
}

/// Execution helpers for [`ScheduleRunContext`].
impl ScheduleRunContext {
    /// Returns the optional dedicated thread identifier isolating this task from foreground chat.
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

    /// Reports whether cancellation or timeout has been requested for this execution attempt.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` once cooperative cancellation has been signaled.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        let Self { cancel_flag, .. } = self;
        cancel_flag.load(Ordering::SeqCst)
    }

    /// Returns a cloned handle to the cooperative `AtomicBool` cancellation flag for downstream workers.
    ///
    /// # Returns
    ///
    /// - `Arc<AtomicBool>` - Shared cooperative cancellation flag.
    #[must_use]
    pub fn cancel_token(&self) -> Arc<AtomicBool> {
        let Self { cancel_flag, .. } = self;
        cancel_flag.clone()
    }

    /// Publishes an incremental [`ScheduleEngineEvent::Progress`] event for this run.
    ///
    /// # Arguments
    ///
    /// - `String` - Human-readable progress message.
    pub fn emit_progress(&self, message: String) {
        let Self { progress_sink, .. } = self;
        progress_sink.emit(message);
    }

    /// Builds the effective execution prompt with any persisted checkpoint summary prepended cleanly.
    ///
    /// # Returns
    ///
    /// - `String` - Prompt ready to send to the agent runtime.
    #[must_use]
    pub fn effective_prompt(&self) -> String {
        build_effective_prompt(self.get_prompt(), self.get_checkpoint_summary())
    }
}

/// Default constructor for [`LongRunningScheduleEngine`] using `SCHEDULE_DEFAULT_MAX_CONCURRENT` (`3`).
impl Default for LongRunningScheduleEngine {
    /// Creates a [`LongRunningScheduleEngine`] with the default concurrency limit (`3`).
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized long-running schedule orchestrator.
    fn default() -> Self {
        Self::new(SCHEDULE_DEFAULT_MAX_CONCURRENT)
    }
}

/// Public scheduling, overlap control, retry, cancellation, and event API for [`LongRunningScheduleEngine`].
impl LongRunningScheduleEngine {
    /// Creates a new agent-internal [`LongRunningScheduleEngine`] with concurrency clamped to `1..=16`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Requested maximum concurrent background executions (clamped to `1..=16`).
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized Tokio-backed scheduler engine.
    #[must_use]
    pub fn new(max_concurrent_runs: usize) -> Self {
        Self::create_internal(max_concurrent_runs, None)
    }

    /// Creates a [`LongRunningScheduleEngine`] with an optional hard timeout cap in milliseconds.
    ///
    /// # Arguments
    ///
    /// - `usize` - Requested maximum concurrent background executions (clamped to `1..=16`).
    /// - `u64` - Hard per-run deadline cap in milliseconds (at least `1`).
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized Tokio-backed scheduler engine with capped per-run timeout.
    #[must_use]
    pub fn with_timeout_cap_ms(max_concurrent_runs: usize, timeout_cap_ms: u64) -> Self {
        Self::create_internal(max_concurrent_runs, Some(timeout_cap_ms.max(1)))
    }

    /// Shared internal constructor initializing the Tokio `RwLock`, `Notify`, `Semaphore`, and background `Runtime`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Requested concurrency limit.
    /// - `Option<u64>` - Optional hard timeout cap in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized engine instance.
    #[must_use]
    fn create_internal(max_concurrent_runs: usize, timeout_cap_ms: Option<u64>) -> Self {
        let clamped: usize =
            max_concurrent_runs.clamp(SCHEDULE_MAX_CONCURRENT_MIN, SCHEDULE_MAX_CONCURRENT_MAX);
        let state: ScheduleEngineInner = ScheduleEngineInner {
            tasks: Vec::new(),
            active_runs: HashMap::new(),
            queued_follow_ups: HashSet::new(),
            pending_retries: HashMap::new(),
            events: VecDeque::new(),
            next_run_seq: 1,
        };
        Self {
            inner: Arc::new(RwLock::new(state)),
            max_concurrent_runs: clamped,
            timeout_cap_ms,
            state_notify: Arc::new(Notify::new()),
            #[cfg(not(target_arch = "wasm32"))]
            runtime: build_scheduler_runtime(),
            #[cfg(not(target_arch = "wasm32"))]
            semaphore: Arc::new(Semaphore::new(clamped)),
        }
    }

    /// Returns the clamped maximum concurrent background run cap configured on this engine.
    ///
    /// # Returns
    ///
    /// - `usize` - Active concurrency limit (`1..=16`).
    #[must_use]
    pub fn max_concurrent_runs(&self) -> usize {
        let Self {
            max_concurrent_runs,
            ..
        } = self;
        *max_concurrent_runs
    }

    /// Replaces the engine's task roster from persisted configuration while cancelling removed tasks cleanly.
    ///
    /// # Arguments
    ///
    /// - `Vec<ScheduledAgentTask>` - Updated list of persisted scheduled tasks.
    pub fn sync_tasks(&self, tasks: Vec<ScheduledAgentTask>) {
        let Self {
            inner,
            state_notify,
            ..
        } = self;
        let sanitized: Vec<ScheduledAgentTask> = tasks
            .iter()
            .map(|task: &ScheduledAgentTask| task.sanitized())
            .collect();
        let active_ids: HashSet<String> = sanitized
            .iter()
            .map(|task: &ScheduledAgentTask| task.get_id().clone())
            .collect();
        let disabled_ids: HashSet<String> = sanitized
            .iter()
            .filter(|task: &&ScheduledAgentTask| !task.get_enabled())
            .map(|task: &ScheduledAgentTask| task.get_id().clone())
            .collect();
        let mut guard: RwLockWriteGuard<'_, ScheduleEngineInner> = write_engine_inner(inner);
        for (task_id, handles) in guard.active_runs.iter() {
            if !active_ids.contains(task_id.as_str()) {
                for handle in handles.iter() {
                    handle.cancel_flag.store(true, Ordering::SeqCst);
                    handle.cancel_notify.notify_waiters();
                }
            }
        }
        guard.queued_follow_ups.retain(|id: &String| {
            active_ids.contains(id.as_str()) && !disabled_ids.contains(id.as_str())
        });
        guard.pending_retries.retain(|id: &String, _: &mut u32| {
            active_ids.contains(id.as_str()) && !disabled_ids.contains(id.as_str())
        });
        guard.tasks = sanitized;
        drop(guard);
        state_notify.notify_waiters();
    }

    /// Returns a cloned snapshot of all managed scheduled tasks including latest run history and checkpoints.
    ///
    /// # Returns
    ///
    /// - `Vec<ScheduledAgentTask>` - Current scheduled task snapshot.
    #[must_use]
    pub fn tasks_snapshot(&self) -> Vec<ScheduledAgentTask> {
        let Self { inner, .. } = self;
        let guard: RwLockReadGuard<'_, ScheduleEngineInner> = read_engine_inner(inner);
        guard.tasks.clone()
    }

    /// Evaluates every enabled scheduled task at `now_epoch_secs`, applies overlap policies, and spawns due runs in the background.
    ///
    /// # Arguments
    ///
    /// - `u64` - Current Unix epoch timestamp in seconds.
    /// - `ExecFn` - Task execution closure invoked on the isolated background Tokio runtime.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Run identifiers newly dispatched during this poll pass.
    pub fn poll_due_tasks<ExecFn>(&self, now_epoch_secs: u64, exec_fn: ExecFn) -> Vec<String>
    where
        ExecFn: Fn(ScheduleRunContext) -> Result<ScheduleRunOutput, String> + Send + Sync + 'static,
    {
        let Self {
            inner,
            timeout_cap_ms,
            ..
        } = self;
        {
            let read_guard: RwLockReadGuard<'_, ScheduleEngineInner> = read_engine_inner(inner);
            if !Self::has_due_task_locked(&read_guard, now_epoch_secs) {
                return Vec::new();
            }
        }
        let mut dispatches: Vec<PreparedRunDispatch> = Vec::new();
        let mut guard: RwLockWriteGuard<'_, ScheduleEngineInner> = write_engine_inner(inner);
        let task_count: usize = guard.tasks.len();
        for idx in 0..task_count {
            if !guard.tasks[idx].get_enabled() {
                continue;
            }
            let task_id: String = guard.tasks[idx].get_id().clone();
            let interval_secs: u64 = guard.tasks[idx].get_interval_secs().max(1);
            let policy: ScheduleOverlapPolicy = guard.tasks[idx].get_overlap_policy();
            let is_running: bool = guard
                .active_runs
                .get(task_id.as_str())
                .map(|list: &Vec<ActiveRunHandle>| !list.is_empty())
                .unwrap_or(false);
            let has_follow_up: bool = guard.queued_follow_ups.contains(task_id.as_str());
            let is_time_due: bool = guard.tasks[idx].get_next_run_epoch_secs() <= now_epoch_secs;
            let is_follow_up_ready: bool = has_follow_up && !is_running;
            if !is_time_due && !is_follow_up_ready {
                continue;
            }
            if is_running {
                match policy {
                    ScheduleOverlapPolicy::SkipIfRunning => {
                        let next_due: u64 = now_epoch_secs.saturating_add(interval_secs);
                        let _: &mut ScheduledAgentTask =
                            guard.tasks[idx].set_next_run_epoch_secs(next_due);
                        let active_run_id: String = guard
                            .active_runs
                            .get(task_id.as_str())
                            .and_then(|list: &Vec<ActiveRunHandle>| list.first())
                            .map(|h: &ActiveRunHandle| h.run_id.clone())
                            .unwrap_or_default();
                        push_bounded_event(
                            &mut guard.events,
                            ScheduleEngineEvent::Progress {
                                task_id,
                                run_id: active_run_id,
                                message: SCHEDULER_MSG_SKIPPED_OVERLAP.to_string(),
                            },
                        );
                        continue;
                    }
                    ScheduleOverlapPolicy::QueueOne => {
                        let next_due: u64 = now_epoch_secs.saturating_add(interval_secs);
                        let _: &mut ScheduledAgentTask =
                            guard.tasks[idx].set_next_run_epoch_secs(next_due);
                        let inserted: bool = guard.queued_follow_ups.insert(task_id.clone());
                        if inserted {
                            let active_run_id: String = guard
                                .active_runs
                                .get(task_id.as_str())
                                .and_then(|list: &Vec<ActiveRunHandle>| list.first())
                                .map(|h: &ActiveRunHandle| h.run_id.clone())
                                .unwrap_or_default();
                            push_bounded_event(
                                &mut guard.events,
                                ScheduleEngineEvent::Progress {
                                    task_id,
                                    run_id: active_run_id,
                                    message: SCHEDULER_MSG_QUEUED_FOLLOW_UP.to_string(),
                                },
                            );
                        }
                        continue;
                    }
                    ScheduleOverlapPolicy::AllowConcurrent => {}
                }
            }
            if is_follow_up_ready {
                let _: bool = guard.queued_follow_ups.remove(task_id.as_str());
            }
            let retry_attempt: u32 = guard.pending_retries.remove(task_id.as_str()).unwrap_or(0);
            let next_due: u64 = guard.tasks[idx]
                .get_next_run_epoch_secs()
                .max(now_epoch_secs.saturating_add(interval_secs));
            let _: &mut ScheduledAgentTask = guard.tasks[idx].set_next_run_epoch_secs(next_due);
            let prepared: PreparedRunDispatch = Self::prepare_dispatch_locked(
                &mut guard,
                inner,
                idx,
                retry_attempt,
                now_epoch_secs,
                *timeout_cap_ms,
            );
            dispatches.push(prepared);
        }
        drop(guard);
        if dispatches.is_empty() {
            return Vec::new();
        }
        let run_ids: Vec<String> = dispatches
            .iter()
            .map(|d: &PreparedRunDispatch| d.ctx.get_run_id().clone())
            .collect();
        let shared_exec: Arc<ExecFn> = Arc::new(exec_fn);
        for dispatch in dispatches {
            let exec_clone: Arc<ExecFn> = shared_exec.clone();
            self.spawn_prepared_run(dispatch, move |ctx: ScheduleRunContext| exec_clone(ctx));
        }
        run_ids
    }

    /// Manually triggers an immediate isolated background run for `task_id` regardless of its next deadline.
    ///
    /// # Arguments
    ///
    /// - `&str` - Identifier of the scheduled task to trigger.
    /// - `ExecFn` - Task execution closure invoked in the background runner.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Newly dispatched run identifier or error if the task does not exist.
    pub fn trigger_now<ExecFn>(&self, task_id: &str, exec_fn: ExecFn) -> Result<String, String>
    where
        ExecFn: FnOnce(ScheduleRunContext) -> Result<ScheduleRunOutput, String> + Send + 'static,
    {
        let Self {
            inner,
            timeout_cap_ms,
            ..
        } = self;
        let now_epoch: u64 = current_scheduler_epoch_secs();
        let mut guard: RwLockWriteGuard<'_, ScheduleEngineInner> = write_engine_inner(inner);
        let idx_opt: Option<usize> = guard
            .tasks
            .iter()
            .position(|t: &ScheduledAgentTask| t.get_id().as_str() == task_id);
        let Some(idx) = idx_opt else {
            return Err(SCHEDULER_ERR_TASK_NOT_FOUND.to_string());
        };
        let _: Option<u32> = guard.pending_retries.remove(task_id);
        let prepared: PreparedRunDispatch =
            Self::prepare_dispatch_locked(&mut guard, inner, idx, 0, now_epoch, *timeout_cap_ms);
        let run_id: String = prepared.ctx.get_run_id().clone();
        drop(guard);
        self.spawn_prepared_run(prepared, exec_fn);
        Ok(run_id)
    }

    /// Immediately signals cooperative cancellation on all active background runs for `task_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Identifier of the scheduled task to cancel.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one active run was found and signaled to cancel.
    pub fn cancel_task_run(&self, task_id: &str) -> bool {
        let Self {
            inner,
            state_notify,
            ..
        } = self;
        let mut guard: RwLockWriteGuard<'_, ScheduleEngineInner> = write_engine_inner(inner);
        let _: bool = guard.queued_follow_ups.remove(task_id);
        let _: Option<u32> = guard.pending_retries.remove(task_id);
        let handles_opt: Option<&Vec<ActiveRunHandle>> = guard.active_runs.get(task_id);
        let Some(handles) = handles_opt else {
            return false;
        };
        if handles.is_empty() {
            return false;
        }
        for handle in handles.iter() {
            handle.cancel_flag.store(true, Ordering::SeqCst);
            handle.cancel_notify.notify_waiters();
        }
        drop(guard);
        state_notify.notify_waiters();
        true
    }

    /// Reports whether `task_id` currently has at least one active execution in flight.
    ///
    /// # Arguments
    ///
    /// - `&str` - Scheduled task identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while one or more runs for `task_id` are active.
    #[must_use]
    pub fn is_task_running(&self, task_id: &str) -> bool {
        let Self { inner, .. } = self;
        let guard: RwLockReadGuard<'_, ScheduleEngineInner> = read_engine_inner(inner);
        guard
            .active_runs
            .get(task_id)
            .map(|list: &Vec<ActiveRunHandle>| !list.is_empty())
            .unwrap_or(false)
    }

    /// Reports whether `task_id` currently has a coalesced `QueueOne` follow-up run pending.
    ///
    /// # Arguments
    ///
    /// - `&str` - Scheduled task identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when one follow-up run is queued for `task_id`.
    #[must_use]
    pub fn has_queued_follow_up(&self, task_id: &str) -> bool {
        let Self { inner, .. } = self;
        let guard: RwLockReadGuard<'_, ScheduleEngineInner> = read_engine_inner(inner);
        guard.queued_follow_ups.contains(task_id)
    }

    /// Returns the total number of active background scheduled task runs currently in flight across all tasks.
    ///
    /// # Returns
    ///
    /// - `usize` - Total count of active executions.
    #[must_use]
    pub fn running_count(&self) -> usize {
        let Self { inner, .. } = self;
        let guard: RwLockReadGuard<'_, ScheduleEngineInner> = read_engine_inner(inner);
        guard
            .active_runs
            .values()
            .map(|list: &Vec<ActiveRunHandle>| list.len())
            .sum()
    }

    /// Reports whether any enabled task is due or has a ready queued follow-up under a shared read lock.
    ///
    /// # Arguments
    ///
    /// - `&ScheduleEngineInner` - Locked scheduler state.
    /// - `u64` - Current Unix epoch timestamp in seconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one task needs evaluation or dispatch.
    #[must_use]
    fn has_due_task_locked(guard: &ScheduleEngineInner, now_epoch_secs: u64) -> bool {
        guard.tasks.iter().any(|task: &ScheduledAgentTask| {
            if !task.get_enabled() {
                return false;
            }
            if task.get_next_run_epoch_secs() <= now_epoch_secs {
                return true;
            }
            let task_id: &str = task.get_id().as_str();
            let is_running: bool = guard
                .active_runs
                .get(task_id)
                .map(|list: &Vec<ActiveRunHandle>| !list.is_empty())
                .unwrap_or(false);
            !is_running && guard.queued_follow_ups.contains(task_id)
        })
    }

    /// Reports whether at least one enabled scheduled task is due or has a ready follow-up at `now_epoch_secs`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Current Unix epoch timestamp in seconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when calling `poll_due_tasks` has work to inspect.
    #[must_use]
    pub fn has_due_task(&self, now_epoch_secs: u64) -> bool {
        let Self { inner, .. } = self;
        let guard: RwLockReadGuard<'_, ScheduleEngineInner> = read_engine_inner(inner);
        Self::has_due_task_locked(&guard, now_epoch_secs)
    }

    /// Reports whether buffered lifecycle events are awaiting `drain_events` without taking a write lock.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one event is queued.
    #[must_use]
    pub fn has_pending_events(&self) -> bool {
        let Self { inner, .. } = self;
        let guard: RwLockReadGuard<'_, ScheduleEngineInner> = read_engine_inner(inner);
        !guard.events.is_empty()
    }

    /// Drains all buffered [`ScheduleEngineEvent`] lifecycle notifications in FIFO order.
    ///
    /// # Returns
    ///
    /// - `Vec<ScheduleEngineEvent>` - Ordered lifecycle events accumulated since the previous drain.
    #[must_use]
    pub fn drain_events(&self) -> Vec<ScheduleEngineEvent> {
        let Self { inner, .. } = self;
        let mut guard: RwLockWriteGuard<'_, ScheduleEngineInner> = write_engine_inner(inner);
        guard.events.drain(..).collect()
    }

    /// Computes exact remaining milliseconds until the earliest armed task wakeup, or `None` when idle for zero idle CPU usage.
    ///
    /// # Arguments
    ///
    /// - `u64` - Current Unix epoch timestamp in seconds.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Exact delay in milliseconds until next due wakeup, or `None` when no tasks are armed.
    #[must_use]
    pub fn next_wakeup_delay_ms(&self, now_epoch_secs: u64) -> Option<u64> {
        let Self { inner, .. } = self;
        let guard: RwLockReadGuard<'_, ScheduleEngineInner> = read_engine_inner(inner);
        let mut min_delay: Option<u64> = None;
        for task in guard.tasks.iter() {
            if !task.get_enabled() {
                continue;
            }
            let task_id: &str = task.get_id().as_str();
            let is_running: bool = guard
                .active_runs
                .get(task_id)
                .map(|list: &Vec<ActiveRunHandle>| !list.is_empty())
                .unwrap_or(false);
            let delay_ms: u64 = if guard.queued_follow_ups.contains(task_id) && !is_running {
                0
            } else {
                task.get_next_run_epoch_secs()
                    .saturating_sub(now_epoch_secs)
                    .saturating_mul(SCHEDULER_MS_PER_SECOND)
            };
            min_delay = Some(match min_delay {
                Some(cur) => cur.min(delay_ms),
                None => delay_ms,
            });
        }
        min_delay
    }

    /// Registers a new active run handle and emits a [`ScheduleEngineEvent::Started`] event under an existing write guard.
    ///
    /// # Arguments
    ///
    /// - `&mut ScheduleEngineInner` - Locked mutable scheduler state.
    /// - `&Arc<RwLock<ScheduleEngineInner>>` - Shared lock reference for progress sink construction.
    /// - `usize` - Index of the task within `guard.tasks`.
    /// - `u32` - Zero-based retry attempt index.
    /// - `u64` - Base Unix epoch seconds at dispatch time.
    /// - `Option<u64>` - Optional hard deadline cap in milliseconds.
    ///
    /// # Returns
    ///
    /// - `PreparedRunDispatch` - Prepared run payload ready to spawn.
    #[must_use]
    fn prepare_dispatch_locked(
        guard: &mut ScheduleEngineInner,
        inner: &Arc<RwLock<ScheduleEngineInner>>,
        idx: usize,
        retry_attempt: u32,
        base_epoch_secs: u64,
        timeout_cap_ms: Option<u64>,
    ) -> PreparedRunDispatch {
        let seq: u64 = guard.next_run_seq;
        guard.next_run_seq = seq.saturating_add(1);
        let started_at: String = current_runtime_timestamp();
        let task: &mut ScheduledAgentTask = &mut guard.tasks[idx];
        let task_id: String = task.get_id().clone();
        let task_name: String = task.get_name().clone();
        let prompt: String = task.get_prompt().clone();
        let checkpoint_summary: String = task.get_checkpoint_summary().clone();
        let dedicated_thread_id: Option<String> =
            task.dedicated_thread_id_ref().map(|s: &str| s.to_string());
        let timeout_secs: u64 = task.effective_timeout_secs();
        let _: &mut ScheduledAgentTask = task.set_last_status(SCHEDULER_STATUS_RUNNING.to_string());
        let run_id: String = format!("{SCHEDULER_RUN_ID_PREFIX}-{task_id}-{seq}");
        let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let cancel_notify: Arc<Notify> = Arc::new(Notify::new());
        let handle: ActiveRunHandle = ActiveRunHandle {
            run_id: run_id.clone(),
            cancel_flag: cancel_flag.clone(),
            cancel_notify,
        };
        guard
            .active_runs
            .entry(task_id.clone())
            .or_default()
            .push(handle.clone());
        push_bounded_event(
            &mut guard.events,
            ScheduleEngineEvent::Started {
                task_id: task_id.clone(),
                run_id: run_id.clone(),
                task_name: task_name.clone(),
            },
        );
        let progress_sink: ScheduleProgressSink = ScheduleProgressSink {
            task_id: task_id.clone(),
            run_id: run_id.clone(),
            inner: inner.clone(),
        };
        let ctx: ScheduleRunContext = ScheduleRunContext {
            task_id,
            run_id,
            task_name,
            prompt,
            checkpoint_summary,
            dedicated_thread_id,
            retry_attempt,
            timeout_secs,
            cancel_flag,
            progress_sink,
        };
        #[cfg(not(target_arch = "wasm32"))]
        let deadline_ms: u64 = compute_deadline_ms(timeout_secs, timeout_cap_ms);
        #[cfg(target_arch = "wasm32")]
        let _: Option<u64> = timeout_cap_ms;
        PreparedRunDispatch {
            ctx,
            handle,
            started_at,
            base_epoch_secs,
            #[cfg(not(target_arch = "wasm32"))]
            deadline_ms,
        }
    }

    /// Spawns a prepared scheduled run onto the background Tokio runtime (or executes synchronously on WASM).
    ///
    /// # Arguments
    ///
    /// - `PreparedRunDispatch` - Prepared run payload.
    /// - `ExecFn` - Task execution closure.
    fn spawn_prepared_run<ExecFn>(&self, dispatch: PreparedRunDispatch, exec_fn: ExecFn)
    where
        ExecFn: FnOnce(ScheduleRunContext) -> Result<ScheduleRunOutput, String> + Send + 'static,
    {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                inner,
                state_notify,
                runtime,
                semaphore,
                ..
            } = self;
            if let Some(rt) = runtime {
                let rt_handle: Handle = rt.handle().clone();
                let sem_clone: Arc<Semaphore> = semaphore.clone();
                let inner_clone: Arc<RwLock<ScheduleEngineInner>> = inner.clone();
                let notify_clone: Arc<Notify> = state_notify.clone();
                drop(rt.spawn(async move {
                    run_background_task_async(
                        rt_handle,
                        sem_clone,
                        inner_clone,
                        notify_clone,
                        dispatch,
                        exec_fn,
                    )
                    .await;
                }));
                return;
            }
            let started_instant: Instant = Instant::now();
            let outcome: RunOutcome =
                match catch_unwind(AssertUnwindSafe(|| exec_fn(dispatch.ctx.clone()))) {
                    Ok(Ok(output)) => RunOutcome::Succeeded(output),
                    Ok(Err(err_msg)) => RunOutcome::Failed(err_msg),
                    Err(_panic_payload) => RunOutcome::Failed(SCHEDULER_ERR_PANICKED.to_string()),
                };
            let duration_ms: u64 = started_instant.elapsed().as_millis() as u64;
            finalize_task_run(inner, state_notify, &dispatch, duration_ms, outcome);
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self {
                inner,
                state_notify,
                ..
            } = self;
            let outcome: RunOutcome = match exec_fn(dispatch.ctx.clone()) {
                Ok(output) => {
                    if dispatch.handle.cancel_flag.load(Ordering::SeqCst) {
                        RunOutcome::Cancelled(SCHEDULER_ERR_CANCELLED.to_string())
                    } else {
                        RunOutcome::Succeeded(output)
                    }
                }
                Err(err_msg) => {
                    if dispatch.handle.cancel_flag.load(Ordering::SeqCst) {
                        RunOutcome::Cancelled(SCHEDULER_ERR_CANCELLED.to_string())
                    } else {
                        RunOutcome::Failed(err_msg)
                    }
                }
            };
            finalize_task_run(inner, state_notify, &dispatch, 0, outcome);
        }
    }
}
