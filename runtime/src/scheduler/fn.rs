use super::*;

/// Acquires a shared read guard on a `tokio::sync::RwLock` safely from both sync and Tokio contexts.
///
/// # Arguments
///
/// - `&Arc<RwLock<ScheduleEngineInner>>` - Shared scheduler state lock.
///
/// # Returns
///
/// - `RwLockReadGuard<'_, ScheduleEngineInner>` - Shared read guard over scheduler state.
pub(crate) fn read_engine_inner(
    lock: &Arc<RwLock<ScheduleEngineInner>>,
) -> RwLockReadGuard<'_, ScheduleEngineInner> {
    safe_rwlock_read(lock)
}

/// Acquires an exclusive write guard on a `tokio::sync::RwLock` safely from both sync and Tokio contexts.
///
/// # Arguments
///
/// - `&Arc<RwLock<ScheduleEngineInner>>` - Shared scheduler state lock.
///
/// # Returns
///
/// - `RwLockWriteGuard<'_, ScheduleEngineInner>` - Exclusive write guard over scheduler state.
pub(crate) fn write_engine_inner(
    lock: &Arc<RwLock<ScheduleEngineInner>>,
) -> RwLockWriteGuard<'_, ScheduleEngineInner> {
    safe_rwlock_write(lock)
}

/// Appends an event to the bounded scheduler event ring buffer.
///
/// # Arguments
///
/// - `&mut VecDeque<ScheduleEngineEvent>` - Mutable event buffer.
/// - `ScheduleEngineEvent` - Lifecycle event to push.
pub(crate) fn push_bounded_event(
    events: &mut VecDeque<ScheduleEngineEvent>,
    event: ScheduleEngineEvent,
) {
    events.push_back(event);
    while events.len() > SCHEDULER_MAX_BUFFERED_EVENTS {
        let _: Option<ScheduleEngineEvent> = events.pop_front();
    }
}

/// Truncates a run output string cleanly on UTF-8 character boundaries to fit the history preview cap.
///
/// # Arguments
///
/// - `&str` - Raw execution output text.
///
/// # Returns
///
/// - `String` - Trimmed preview string bounded to `SCHEDULER_OUTPUT_PREVIEW_MAX_CHARS`.
#[must_use]
pub(crate) fn truncate_output_preview(raw: &str) -> String {
    let trimmed: &str = raw.trim();
    let count: usize = trimmed.chars().count();
    if count <= SCHEDULER_OUTPUT_PREVIEW_MAX_CHARS {
        return trimmed.to_string();
    }
    let keep: usize = SCHEDULER_OUTPUT_PREVIEW_MAX_CHARS.saturating_sub(SCHEDULER_ELLIPSIS.len());
    let prefix: String = trimmed.chars().take(keep).collect();
    format!("{prefix}{SCHEDULER_ELLIPSIS}")
}

/// Combines a task prompt with any persisted checkpoint summary so long tasks resume cleanly across ticks.
///
/// # Arguments
///
/// - `&str` - Base task prompt or slash command.
/// - `&str` - Persisted checkpoint summary from prior runs.
///
/// # Returns
///
/// - `String` - Effective prompt ready for execution.
#[must_use]
pub(crate) fn build_effective_prompt(prompt: &str, checkpoint_summary: &str) -> String {
    let clean_checkpoint: &str = checkpoint_summary.trim();
    if clean_checkpoint.is_empty() {
        prompt.to_string()
    } else {
        format!("{SCHEDULER_CHECKPOINT_HEADER}\n{clean_checkpoint}\n\n{prompt}")
    }
}

/// Returns the current Unix epoch timestamp in seconds across native and WASM targets.
///
/// # Returns
///
/// - `u64` - Current Unix epoch seconds.
#[must_use]
pub(crate) fn current_scheduler_epoch_secs() -> u64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|dur: Duration| dur.as_secs())
            .unwrap_or(0)
    }
    #[cfg(target_arch = "wasm32")]
    {
        current_runtime_epoch_secs()
    }
}

/// Computes the effective wall-clock timeout in milliseconds after applying any optional engine cap.
///
/// # Arguments
///
/// - `u64` - Task timeout in seconds.
/// - `Option<u64>` - Optional engine-wide cap in milliseconds.
///
/// # Returns
///
/// - `u64` - Effective timeout deadline in milliseconds (at least `1`).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn compute_deadline_ms(timeout_secs: u64, timeout_cap_ms: Option<u64>) -> u64 {
    let task_ms: u64 = timeout_secs.saturating_mul(SCHEDULER_MS_PER_SECOND).max(1);
    match timeout_cap_ms {
        Some(cap_ms) => task_ms.min(cap_ms.max(1)),
        None => task_ms,
    }
}

/// Returns the lazily initialized process-wide Tokio runtime shared across [`LongRunningScheduleEngine`] instances.
///
/// # Returns
///
/// - `Option<Arc<Runtime>>` - Shared native Tokio runtime handle when supported by the host OS.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn shared_scheduler_runtime() -> Option<Arc<Runtime>> {
    SHARED_SCHEDULER_RUNTIME
        .get_or_init(build_scheduler_runtime)
        .clone()
}

/// Builds the dedicated multi-threaded Tokio background runtime for long-running scheduled tasks.
///
/// # Returns
///
/// - `Option<Arc<Runtime>>` - Initialized Tokio runtime handle when supported by the host OS.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn build_scheduler_runtime() -> Option<Arc<Runtime>> {
    let multi: Result<Runtime, io::Error> = Builder::new_multi_thread()
        .worker_threads(LONG_SCHED_WORKER_THREADS)
        .thread_name(LONG_SCHED_THREAD_NAME)
        .enable_all()
        .build();
    if let Ok(rt) = multi {
        return Some(Arc::new(rt));
    }
    Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()
        .map(Arc::new)
}

/// Finalizes a completed, failed, timed-out, or cancelled scheduled run inside shared engine state.
///
/// # Arguments
///
/// - `&Arc<RwLock<ScheduleEngineInner>>` - Shared scheduler state lock.
/// - `&Arc<Notify>` - State change notifier signaled after finalization.
/// - `&PreparedRunDispatch` - Metadata for the finishing execution attempt.
/// - `u64` - Measured wall-clock duration in milliseconds.
/// - `RunOutcome` - Terminal execution outcome.
pub(crate) fn finalize_task_run(
    inner: &Arc<RwLock<ScheduleEngineInner>>,
    state_notify: &Arc<Notify>,
    dispatch: &PreparedRunDispatch,
    duration_ms: u64,
    outcome: RunOutcome,
) {
    let task_id: String = dispatch.ctx.get_task_id().clone();
    let run_id: String = dispatch.ctx.get_run_id().clone();
    let retry_attempt: u32 = dispatch.ctx.get_retry_attempt();
    let finished_at: String = current_runtime_timestamp();
    let completion_epoch: u64 = dispatch
        .base_epoch_secs
        .saturating_add(duration_ms / SCHEDULER_MS_PER_SECOND);
    let (state, preview, next_checkpoint, error_opt, status_label): (
        ScheduledTaskRunState,
        String,
        Option<String>,
        Option<String>,
        &'static str,
    ) = match outcome {
        RunOutcome::Succeeded(output) => {
            let preview_text: String = truncate_output_preview(output.get_output_preview());
            let ckpt: String = output.get_checkpoint_summary().trim().to_string();
            let ckpt_opt: Option<String> = if ckpt.is_empty() { None } else { Some(ckpt) };
            (
                ScheduledTaskRunState::Succeeded,
                preview_text,
                ckpt_opt,
                None,
                SCHEDULER_STATUS_SUCCEEDED,
            )
        }
        RunOutcome::Failed(reason) => (
            ScheduledTaskRunState::Failed,
            String::new(),
            None,
            Some(reason),
            SCHEDULER_STATUS_FAILED,
        ),
        #[cfg(not(target_arch = "wasm32"))]
        RunOutcome::TimedOut(reason) => (
            ScheduledTaskRunState::TimedOut,
            String::new(),
            None,
            Some(reason),
            SCHEDULER_STATUS_TIMED_OUT,
        ),
        RunOutcome::Cancelled(reason) => (
            ScheduledTaskRunState::Cancelled,
            String::new(),
            None,
            Some(reason),
            SCHEDULER_STATUS_CANCELLED,
        ),
    };
    let mut record: ScheduledTaskRunRecord = ScheduledTaskRunRecord::new(
        run_id.clone(),
        task_id.clone(),
        dispatch.started_at.clone(),
        finished_at,
        duration_ms,
        state,
    );
    let _: &mut ScheduledTaskRunRecord = record
        .set_retry_attempt(retry_attempt)
        .set_output_preview(preview)
        .set_error(error_opt.clone());
    let mut guard: RwLockWriteGuard<'_, ScheduleEngineInner> = write_engine_inner(inner);
    if let Some(handles) = guard.active_runs.get_mut(task_id.as_str()) {
        handles.retain(|h: &ActiveRunHandle| h.run_id.as_str() != run_id.as_str());
        if handles.is_empty() {
            let _: Option<Vec<ActiveRunHandle>> = guard.active_runs.remove(task_id.as_str());
        }
    }
    let mut next_run_epoch_secs: u64 = completion_epoch;
    let mut retry_event: Option<ScheduleEngineEvent> = None;
    let mut clear_pending_retry: bool = false;
    let mut arm_pending_retry: Option<u32> = None;
    let mut clear_follow_up: bool = false;
    if let Some(task) = guard
        .tasks
        .iter_mut()
        .find(|t: &&mut ScheduledAgentTask| t.get_id().as_str() == task_id.as_str())
    {
        let interval_secs: u64 = task.get_interval_secs().max(1);
        let next_run_count: u64 = task.get_run_count().saturating_add(1);
        let _: &mut ScheduledAgentTask = task
            .set_last_run_at(dispatch.started_at.clone())
            .set_run_count(next_run_count)
            .set_last_status(status_label.to_string());
        task.record_run(record.clone());
        match state {
            ScheduledTaskRunState::Succeeded => {
                let _: &mut ScheduledAgentTask = task.set_consecutive_failures(0);
                if let Some(ckpt) = next_checkpoint {
                    let _: &mut ScheduledAgentTask = task.set_checkpoint_summary(ckpt);
                }
                clear_pending_retry = true;
                let regular_next: u64 = task
                    .get_next_run_epoch_secs()
                    .max(completion_epoch.saturating_add(interval_secs));
                let _: &mut ScheduledAgentTask = task.set_next_run_epoch_secs(regular_next);
                next_run_epoch_secs = regular_next;
            }
            ScheduledTaskRunState::Failed | ScheduledTaskRunState::TimedOut => {
                let failures: u32 = task.get_consecutive_failures().saturating_add(1);
                let _: &mut ScheduledAgentTask = task.set_consecutive_failures(failures);
                let max_retries: u32 = task.effective_max_retries();
                if task.get_enabled() && retry_attempt < max_retries {
                    let next_attempt: u32 = retry_attempt.saturating_add(1);
                    let backoff_secs: u64 = ScheduledAgentTask::compute_retry_backoff_secs(
                        task.effective_retry_backoff_secs(),
                        retry_attempt,
                    );
                    let retry_at: u64 = completion_epoch.saturating_add(backoff_secs);
                    let _: &mut ScheduledAgentTask = task.set_next_run_epoch_secs(retry_at);
                    next_run_epoch_secs = retry_at;
                    arm_pending_retry = Some(next_attempt);
                    let reason_text: String = error_opt
                        .clone()
                        .unwrap_or_else(|| status_label.to_string());
                    retry_event = Some(ScheduleEngineEvent::RetryScheduled {
                        task_id: task_id.clone(),
                        attempt: next_attempt,
                        retry_at_epoch_secs: retry_at,
                        reason: reason_text,
                    });
                } else {
                    clear_pending_retry = true;
                    let regular_next: u64 = completion_epoch.saturating_add(interval_secs);
                    let _: &mut ScheduledAgentTask = task.set_next_run_epoch_secs(regular_next);
                    next_run_epoch_secs = regular_next;
                }
            }
            ScheduledTaskRunState::Cancelled => {
                clear_pending_retry = true;
                clear_follow_up = true;
                let regular_next: u64 = task
                    .get_next_run_epoch_secs()
                    .max(completion_epoch.saturating_add(interval_secs));
                let _: &mut ScheduledAgentTask = task.set_next_run_epoch_secs(regular_next);
                next_run_epoch_secs = regular_next;
            }
            ScheduledTaskRunState::Queued | ScheduledTaskRunState::Running => {
                next_run_epoch_secs = task.get_next_run_epoch_secs();
            }
        }
    }
    if clear_pending_retry {
        let _: Option<u32> = guard.pending_retries.remove(task_id.as_str());
    }
    if let Some(next_attempt) = arm_pending_retry {
        let _: Option<u32> = guard.pending_retries.insert(task_id.clone(), next_attempt);
    }
    if clear_follow_up {
        let _: bool = guard.queued_follow_ups.remove(task_id.as_str());
    }
    push_bounded_event(
        &mut guard.events,
        ScheduleEngineEvent::Completed {
            task_id,
            record,
            next_run_epoch_secs,
        },
    );
    if let Some(retry_evt) = retry_event {
        push_bounded_event(&mut guard.events, retry_evt);
    }
    drop(guard);
    state_notify.notify_waiters();
}

/// Waits for the first terminal scheduler outcome while preserving wakeups that race with an empty outcome check.
///
/// # Arguments
///
/// - `&RwLock<Option<RunOutcome>>` - Shared terminal outcome slot.
/// - `&Notify` - Completion notification shared by worker, timeout, and cancellation watchers.
/// - `BeforeWait` - Hook invoked after an empty outcome check and before waiting.
///
/// # Returns
///
/// - `RunOutcome` - First terminal outcome observed by the scheduler.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) async fn wait_for_run_outcome<BeforeWait>(
    outcome_slot: &RwLock<Option<RunOutcome>>,
    done_notify: &Notify,
    mut before_wait: BeforeWait,
) -> RunOutcome
where
    BeforeWait: FnMut(),
{
    loop {
        let mut notified: Pin<Box<Notified<'_>>> = Box::pin(done_notify.notified());
        notified.as_mut().enable();
        let mut slot: RwLockWriteGuard<'_, Option<RunOutcome>> = outcome_slot.write().await;
        if let Some(outcome) = slot.take() {
            break outcome;
        }
        drop(slot);
        before_wait();
        notified.await;
    }
}

/// Runs a blocking scheduled task closure under a Tokio semaphore permit with timeout, cooperative cancel, and `catch_unwind` crash guard.
///
/// # Arguments
///
/// - `Handle` - Background Tokio runtime handle.
/// - `Arc<Semaphore>` - Engine concurrency semaphore.
/// - `Arc<RwLock<ScheduleEngineInner>>` - Shared scheduler state lock.
/// - `Arc<Notify>` - State change notifier.
/// - `PreparedRunDispatch` - Prepared run metadata and cancel handle.
/// - `ExecFn` - Task execution closure.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) async fn run_background_task_async<ExecFn>(
    rt_handle: Handle,
    semaphore: Arc<Semaphore>,
    inner: Arc<RwLock<ScheduleEngineInner>>,
    state_notify: Arc<Notify>,
    dispatch: PreparedRunDispatch,
    exec_fn: ExecFn,
) where
    ExecFn: FnOnce(ScheduleRunContext) -> Result<ScheduleRunOutput, String> + Send + 'static,
{
    let cancel_flag: Arc<AtomicBool> = dispatch.handle.cancel_flag.clone();
    let cancel_notify: Arc<Notify> = dispatch.handle.cancel_notify.clone();
    loop {
        if cancel_flag.load(Ordering::SeqCst) {
            finalize_task_run(
                &inner,
                &state_notify,
                &dispatch,
                0,
                RunOutcome::Cancelled(SCHEDULER_ERR_CANCELLED.to_string()),
            );
            return;
        }
        match timeout(
            Duration::from_millis(SCHEDULER_CANCEL_POLL_MS),
            semaphore.clone().acquire_owned(),
        )
        .await
        {
            Ok(Ok(_permit)) => {
                if cancel_flag.load(Ordering::SeqCst) {
                    finalize_task_run(
                        &inner,
                        &state_notify,
                        &dispatch,
                        0,
                        RunOutcome::Cancelled(SCHEDULER_ERR_CANCELLED.to_string()),
                    );
                    return;
                }
                let started_instant: Instant = Instant::now();
                let outcome_slot: Arc<RwLock<Option<RunOutcome>>> = Arc::new(RwLock::new(None));
                let done_notify: Arc<Notify> = Arc::new(Notify::new());
                let worker_ctx: ScheduleRunContext = dispatch.ctx.clone();
                let worker_cancel: Arc<AtomicBool> = cancel_flag.clone();
                let worker_slot: Arc<RwLock<Option<RunOutcome>>> = outcome_slot.clone();
                let worker_done: Arc<Notify> = done_notify.clone();
                let blocking_rt: Handle = rt_handle.clone();
                drop(rt_handle.spawn(async move {
                    let result: RunOutcome = match blocking_rt
                        .spawn_blocking(move || {
                            catch_unwind(AssertUnwindSafe(move || exec_fn(worker_ctx)))
                        })
                        .await
                    {
                        Ok(Ok(Ok(output))) => {
                            if worker_cancel.load(Ordering::SeqCst) {
                                RunOutcome::Cancelled(SCHEDULER_ERR_CANCELLED.to_string())
                            } else {
                                RunOutcome::Succeeded(output)
                            }
                        }
                        Ok(Ok(Err(err_msg))) => {
                            if worker_cancel.load(Ordering::SeqCst) {
                                RunOutcome::Cancelled(SCHEDULER_ERR_CANCELLED.to_string())
                            } else {
                                RunOutcome::Failed(err_msg)
                            }
                        }
                        Ok(Err(_panic_payload)) => {
                            RunOutcome::Failed(SCHEDULER_ERR_PANICKED.to_string())
                        }
                        Err(_join_err) => {
                            RunOutcome::Failed(SCHEDULER_ERR_WORKER_ABORTED.to_string())
                        }
                    };
                    let mut slot: RwLockWriteGuard<'_, Option<RunOutcome>> =
                        worker_slot.write().await;
                    if slot.is_none() {
                        *slot = Some(result);
                    }
                    drop(slot);
                    worker_done.notify_waiters();
                }));
                let timeout_secs_display: u64 = dispatch.ctx.get_timeout_secs();
                let deadline_dur: Duration = Duration::from_millis(dispatch.deadline_ms);
                let timeout_cancel: Arc<AtomicBool> = cancel_flag.clone();
                let timeout_slot: Arc<RwLock<Option<RunOutcome>>> = outcome_slot.clone();
                let timeout_done: Arc<Notify> = done_notify.clone();
                drop(rt_handle.spawn(async move {
                    if timeout(deadline_dur, timeout_done.notified())
                        .await
                        .is_err()
                    {
                        timeout_cancel.store(true, Ordering::SeqCst);
                        let mut slot: RwLockWriteGuard<'_, Option<RunOutcome>> =
                            timeout_slot.write().await;
                        if slot.is_none() {
                            *slot = Some(RunOutcome::TimedOut(format!(
                                "Scheduled task timed out after {timeout_secs_display}s."
                            )));
                        }
                        drop(slot);
                        timeout_done.notify_waiters();
                    }
                }));
                let cancel_watch_flag: Arc<AtomicBool> = cancel_flag.clone();
                let cancel_watch_notify: Arc<Notify> = cancel_notify.clone();
                let cancel_slot: Arc<RwLock<Option<RunOutcome>>> = outcome_slot.clone();
                let cancel_done: Arc<Notify> = done_notify.clone();
                drop(rt_handle.spawn(async move {
                    loop {
                        if cancel_watch_flag.load(Ordering::SeqCst) {
                            drop(
                                timeout(
                                    Duration::from_millis(SCHEDULER_CANCEL_GRACE_MS),
                                    cancel_done.notified(),
                                )
                                .await,
                            );
                            let mut slot: RwLockWriteGuard<'_, Option<RunOutcome>> =
                                cancel_slot.write().await;
                            if slot.is_none() {
                                *slot = Some(RunOutcome::Cancelled(
                                    SCHEDULER_ERR_CANCELLED.to_string(),
                                ));
                            }
                            drop(slot);
                            cancel_done.notify_waiters();
                            break;
                        }
                        if timeout(
                            Duration::from_millis(SCHEDULER_CANCEL_POLL_MS),
                            cancel_watch_notify.notified(),
                        )
                        .await
                        .is_err()
                        {
                            let slot: RwLockReadGuard<'_, Option<RunOutcome>> =
                                cancel_slot.read().await;
                            if slot.is_some() {
                                break;
                            }
                        }
                    }
                }));
                let final_outcome: RunOutcome =
                    wait_for_run_outcome(&outcome_slot, &done_notify, || {}).await;
                let duration_ms: u64 = started_instant.elapsed().as_millis() as u64;
                finalize_task_run(&inner, &state_notify, &dispatch, duration_ms, final_outcome);
                return;
            }
            Ok(Err(_closed)) => {
                finalize_task_run(
                    &inner,
                    &state_notify,
                    &dispatch,
                    0,
                    RunOutcome::Cancelled(SCHEDULER_ERR_CANCELLED.to_string()),
                );
                return;
            }
            Err(_elapsed) => {}
        }
    }
}
