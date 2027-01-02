use super::*;

fn wait_until<Pred>(max_ms: u64, mut predicate: Pred) -> bool
where
    Pred: FnMut() -> bool,
{
    let start: Instant = Instant::now();
    let sleeper: Notify = Notify::new();
    let rt: Runtime = Builder::new_current_thread().enable_time().build().unwrap();
    while !predicate() {
        if start.elapsed() >= Duration::from_millis(max_ms) {
            return false;
        }
        drop(rt.block_on(async { timeout(Duration::from_millis(10), sleeper.notified()).await }));
    }
    true
}

fn assert_scheduler_wait_preserves_raced_wakeup(expected: RunOutcome) {
    let rt: Runtime = Builder::new_current_thread().enable_time().build().unwrap();
    rt.block_on(async {
        let slot: Arc<RwLock<Option<RunOutcome>>> = Arc::new(RwLock::new(None));
        let notify: Arc<Notify> = Arc::new(Notify::new());
        let hook_slot: Arc<RwLock<Option<RunOutcome>>> = slot.clone();
        let hook_notify: Arc<Notify> = notify.clone();
        let mut hook_outcome: Option<RunOutcome> = Some(expected.clone());
        let actual: RunOutcome = timeout(
            Duration::from_millis(250),
            scheduler::wait_for_run_outcome(&slot, &notify, move || {
                let mut guard: RwLockWriteGuard<'_, Option<RunOutcome>> =
                    hook_slot.try_write().unwrap();
                *guard = hook_outcome.take();
                drop(guard);
                hook_notify.notify_waiters();
            }),
        )
        .await
        .expect("scheduler outcome wakeup must not be lost");
        match (actual, expected) {
            (RunOutcome::Succeeded(actual), RunOutcome::Succeeded(expected)) => {
                assert_eq!(actual, expected);
            }
            (RunOutcome::Failed(actual), RunOutcome::Failed(expected)) => {
                assert_eq!(actual, expected);
            }
            (RunOutcome::TimedOut(actual), RunOutcome::TimedOut(expected)) => {
                assert_eq!(actual, expected);
            }
            (RunOutcome::Cancelled(actual), RunOutcome::Cancelled(expected)) => {
                assert_eq!(actual, expected);
            }
            other => panic!("unexpected outcome pair: {other:?}"),
        }
    });
}

#[test]
fn scheduler_wait_preserves_raced_success_wakeup() {
    assert_scheduler_wait_preserves_raced_wakeup(RunOutcome::Succeeded(
        ScheduleRunOutput::from_text("success".to_string()),
    ));
}

#[test]
fn scheduler_wait_preserves_raced_failure_wakeup() {
    assert_scheduler_wait_preserves_raced_wakeup(RunOutcome::Failed("failure".to_string()));
}

#[test]
fn scheduler_wait_preserves_raced_timeout_wakeup() {
    assert_scheduler_wait_preserves_raced_wakeup(RunOutcome::TimedOut("timeout".to_string()));
}

#[test]
fn scheduler_wait_preserves_raced_cancel_wakeup() {
    assert_scheduler_wait_preserves_raced_wakeup(RunOutcome::Cancelled("cancel".to_string()));
}

fn make_armed_task(
    id: &str,
    interval_secs: u64,
    next_run_epoch_secs: u64,
    policy: ScheduleOverlapPolicy,
) -> ScheduledAgentTask {
    let mut task: ScheduledAgentTask = ScheduledAgentTask::new(
        id.to_string(),
        format!("Task {id}"),
        format!("run {id}"),
        interval_secs,
        true,
    );
    let _: &mut ScheduledAgentTask = task
        .set_timeout_secs(60)
        .set_max_retries(2)
        .set_retry_backoff_secs(30)
        .set_overlap_policy(policy)
        .set_next_run_epoch_secs(next_run_epoch_secs);
    task
}

#[test]
fn skip_if_running_prevents_pileup_when_slow_task_overlaps_second_tick() {
    let engine: LongRunningScheduleEngine = LongRunningScheduleEngine::new(3);
    let task: ScheduledAgentTask =
        make_armed_task("t-skip", 60, 1_000, ScheduleOverlapPolicy::SkipIfRunning);
    engine.sync_tasks(vec![task]);
    let started: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let release: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let exec_count: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let s1: Arc<AtomicBool> = started.clone();
    let r1: Arc<AtomicBool> = release.clone();
    let c1: Arc<AtomicU64> = exec_count.clone();
    let dispatched_1: Vec<String> = engine.poll_due_tasks(1_000, move |ctx: ScheduleRunContext| {
        let _: u64 = c1.fetch_add(1, Ordering::SeqCst);
        s1.store(true, Ordering::SeqCst);
        let sleeper: Notify = Notify::new();
        let rt: Runtime = Builder::new_current_thread().enable_time().build().unwrap();
        while !r1.load(Ordering::SeqCst) && !ctx.is_cancelled() {
            drop(
                rt.block_on(async { timeout(Duration::from_millis(10), sleeper.notified()).await }),
            );
        }
        Ok(ScheduleRunOutput::from_text("slow tick done".to_string()))
    });
    assert_eq!(dispatched_1.len(), 1);
    assert!(wait_until(2_000, || started.load(Ordering::SeqCst)));
    assert!(engine.is_task_running("t-skip"));
    assert_eq!(engine.running_count(), 1);
    let c2: Arc<AtomicU64> = exec_count.clone();
    let dispatched_2: Vec<String> = engine.poll_due_tasks(1_060, move |_: ScheduleRunContext| {
        let _: u64 = c2.fetch_add(1, Ordering::SeqCst);
        Ok(ScheduleRunOutput::from_text("must not run".to_string()))
    });
    assert!(dispatched_2.is_empty());
    assert_eq!(exec_count.load(Ordering::SeqCst), 1);
    let mid_snap: Vec<ScheduledAgentTask> = engine.tasks_snapshot();
    assert_eq!(mid_snap[0].get_next_run_epoch_secs(), 1_120);
    release.store(true, Ordering::SeqCst);
    assert!(wait_until(2_000, || !engine.is_task_running("t-skip")));
    assert_eq!(engine.running_count(), 0);
    assert_eq!(exec_count.load(Ordering::SeqCst), 1);
    let events: Vec<ScheduleEngineEvent> = engine.drain_events();
    assert!(events.iter().any(|evt: &ScheduleEngineEvent| matches!(
        evt,
        ScheduleEngineEvent::Progress { task_id, message, .. }
            if task_id == "t-skip" && message.contains("Skipped overlapping tick")
    )));
    assert!(events.iter().any(|evt: &ScheduleEngineEvent| matches!(
        evt,
        ScheduleEngineEvent::Completed { task_id, record, .. }
            if task_id == "t-skip" && record.get_state() == ScheduledTaskRunState::Succeeded
    )));
}

#[test]
fn queue_one_coalesces_three_missed_ticks_into_strictly_one_follow_up() {
    let engine: LongRunningScheduleEngine = LongRunningScheduleEngine::new(3);
    let task: ScheduledAgentTask =
        make_armed_task("t-queue", 60, 1_000, ScheduleOverlapPolicy::QueueOne);
    engine.sync_tasks(vec![task]);
    let started: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let release: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let exec_count: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let s1: Arc<AtomicBool> = started.clone();
    let r1: Arc<AtomicBool> = release.clone();
    let c1: Arc<AtomicU64> = exec_count.clone();
    let first: Vec<String> = engine.poll_due_tasks(1_000, move |ctx: ScheduleRunContext| {
        let _: u64 = c1.fetch_add(1, Ordering::SeqCst);
        s1.store(true, Ordering::SeqCst);
        let sleeper: Notify = Notify::new();
        let rt: Runtime = Builder::new_current_thread().enable_time().build().unwrap();
        while !r1.load(Ordering::SeqCst) && !ctx.is_cancelled() {
            drop(
                rt.block_on(async { timeout(Duration::from_millis(10), sleeper.notified()).await }),
            );
        }
        Ok(ScheduleRunOutput::from_text("first run".to_string()))
    });
    assert_eq!(first.len(), 1);
    assert!(wait_until(2_000, || started.load(Ordering::SeqCst)));
    for missed_epoch in [1_060u64, 1_120u64, 1_180u64] {
        let c_miss: Arc<AtomicU64> = exec_count.clone();
        let res: Vec<String> = engine.poll_due_tasks(missed_epoch, move |_: ScheduleRunContext| {
            let _: u64 = c_miss.fetch_add(1, Ordering::SeqCst);
            Ok(ScheduleRunOutput::from_text("unexpected".to_string()))
        });
        assert!(res.is_empty());
    }
    assert!(engine.has_queued_follow_up("t-queue"));
    release.store(true, Ordering::SeqCst);
    assert!(wait_until(2_000, || !engine.is_task_running("t-queue")));
    assert_eq!(engine.next_wakeup_delay_ms(1_185), Some(0));
    let c_follow: Arc<AtomicU64> = exec_count.clone();
    let follow_up: Vec<String> = engine.poll_due_tasks(1_185, move |_: ScheduleRunContext| {
        let _: u64 = c_follow.fetch_add(1, Ordering::SeqCst);
        Ok(ScheduleRunOutput::from_text(
            "coalesced follow-up".to_string(),
        ))
    });
    assert_eq!(follow_up.len(), 1);
    assert!(wait_until(2_000, || !engine.is_task_running("t-queue")));
    assert!(!engine.has_queued_follow_up("t-queue"));
    let c_extra: Arc<AtomicU64> = exec_count.clone();
    let extra: Vec<String> = engine.poll_due_tasks(1_190, move |_: ScheduleRunContext| {
        let _: u64 = c_extra.fetch_add(1, Ordering::SeqCst);
        Ok(ScheduleRunOutput::from_text("extra".to_string()))
    });
    assert!(extra.is_empty());
    assert_eq!(exec_count.load(Ordering::SeqCst), 2);
}

#[test]
fn timeout_cancels_hung_task_and_schedules_exponential_backoff_retries_up_to_max_retries() {
    let engine: LongRunningScheduleEngine = LongRunningScheduleEngine::with_timeout_cap_ms(3, 120);
    let mut task: ScheduledAgentTask =
        make_armed_task("t-hang", 300, 10_000, ScheduleOverlapPolicy::SkipIfRunning);
    let _: &mut ScheduledAgentTask = task
        .set_timeout_secs(10)
        .set_max_retries(2)
        .set_retry_backoff_secs(30)
        .set_overlap_policy(ScheduleOverlapPolicy::SkipIfRunning)
        .set_next_run_epoch_secs(10_000);
    engine.sync_tasks(vec![task]);
    let observed_cancels: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let run_hung = |oc: Arc<AtomicU64>| {
        move |ctx: ScheduleRunContext| -> Result<ScheduleRunOutput, String> {
            let sleeper: Notify = Notify::new();
            let rt: Runtime = Builder::new_current_thread().enable_time().build().unwrap();
            let start: Instant = Instant::now();
            while !ctx.is_cancelled() && start.elapsed() < Duration::from_secs(2) {
                drop(rt.block_on(async {
                    timeout(Duration::from_millis(10), sleeper.notified()).await
                }));
            }
            if ctx.is_cancelled() {
                let _: u64 = oc.fetch_add(1, Ordering::SeqCst);
            }
            Ok(ScheduleRunOutput::from_text("late finish".to_string()))
        }
    };
    let d0: Vec<String> = engine.poll_due_tasks(10_000, run_hung(observed_cancels.clone()));
    assert_eq!(d0.len(), 1);
    assert!(wait_until(2_000, || !engine.is_task_running("t-hang")));
    let ev0: Vec<ScheduleEngineEvent> = engine.drain_events();
    assert!(ev0.iter().any(|evt: &ScheduleEngineEvent| matches!(
        evt,
        ScheduleEngineEvent::Completed { record, .. }
            if record.get_state() == ScheduledTaskRunState::TimedOut && record.get_retry_attempt() == 0
    )));
    assert!(ev0.iter().any(|evt: &ScheduleEngineEvent| matches!(
        evt,
        ScheduleEngineEvent::RetryScheduled {
            task_id,
            attempt: 1,
            retry_at_epoch_secs: 10_030,
            ..
        } if task_id == "t-hang"
    )));
    assert!(
        engine
            .poll_due_tasks(10_029, run_hung(observed_cancels.clone()))
            .is_empty()
    );
    let d1: Vec<String> = engine.poll_due_tasks(10_030, run_hung(observed_cancels.clone()));
    assert_eq!(d1.len(), 1);
    assert!(wait_until(2_000, || !engine.is_task_running("t-hang")));
    let ev1: Vec<ScheduleEngineEvent> = engine.drain_events();
    assert!(ev1.iter().any(|evt: &ScheduleEngineEvent| matches!(
        evt,
        ScheduleEngineEvent::RetryScheduled {
            task_id,
            attempt: 2,
            retry_at_epoch_secs: 10_090,
            ..
        } if task_id == "t-hang"
    )));
    let d2: Vec<String> = engine.poll_due_tasks(10_090, run_hung(observed_cancels.clone()));
    assert_eq!(d2.len(), 1);
    assert!(wait_until(2_000, || !engine.is_task_running("t-hang")));
    let ev2: Vec<ScheduleEngineEvent> = engine.drain_events();
    assert!(ev2.iter().any(|evt: &ScheduleEngineEvent| matches!(
        evt,
        ScheduleEngineEvent::Completed { record, next_run_epoch_secs, .. }
            if record.get_state() == ScheduledTaskRunState::TimedOut
                && record.get_retry_attempt() == 2
                && *next_run_epoch_secs == 10_390
    )));
    assert!(!ev2.iter().any(|evt: &ScheduleEngineEvent| matches!(
        evt,
        ScheduleEngineEvent::RetryScheduled { .. }
    )));
    let snap: Vec<ScheduledAgentTask> = engine.tasks_snapshot();
    assert_eq!(snap[0].get_consecutive_failures(), 3);
    assert!(wait_until(1_000, || observed_cancels
        .load(Ordering::SeqCst)
        >= 3));
}

#[test]
fn cancel_task_run_cancels_in_flight_long_task_immediately() {
    let engine: LongRunningScheduleEngine = LongRunningScheduleEngine::new(2);
    let task: ScheduledAgentTask = make_armed_task(
        "t-cancel",
        120,
        50_000,
        ScheduleOverlapPolicy::SkipIfRunning,
    );
    engine.sync_tasks(vec![task]);
    let started: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let saw_cancel: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let s1: Arc<AtomicBool> = started.clone();
    let sc1: Arc<AtomicBool> = saw_cancel.clone();
    let run_id: String = engine
        .trigger_now("t-cancel", move |ctx: ScheduleRunContext| {
            s1.store(true, Ordering::SeqCst);
            let sleeper: Notify = Notify::new();
            let rt: Runtime = Builder::new_current_thread().enable_time().build().unwrap();
            let start: Instant = Instant::now();
            while !ctx.is_cancelled() && start.elapsed() < Duration::from_secs(5) {
                drop(rt.block_on(async {
                    timeout(Duration::from_millis(10), sleeper.notified()).await
                }));
            }
            if ctx.is_cancelled() {
                sc1.store(true, Ordering::SeqCst);
            }
            Ok(ScheduleRunOutput::from_text("stopped".to_string()))
        })
        .unwrap();
    assert!(run_id.starts_with("run-t-cancel-"));
    assert!(wait_until(2_000, || started.load(Ordering::SeqCst)));
    assert!(engine.is_task_running("t-cancel"));
    assert_eq!(engine.running_count(), 1);
    assert!(engine.cancel_task_run("t-cancel"));
    assert!(wait_until(2_000, || !engine.is_task_running("t-cancel")));
    assert_eq!(engine.running_count(), 0);
    assert!(wait_until(1_000, || saw_cancel.load(Ordering::SeqCst)));
    assert!(!engine.cancel_task_run("t-cancel"));
    let snap: Vec<ScheduledAgentTask> = engine.tasks_snapshot();
    assert_eq!(snap[0].get_run_history().len(), 1);
    assert_eq!(
        snap[0].get_run_history()[0].get_state(),
        ScheduledTaskRunState::Cancelled
    );
    let events: Vec<ScheduleEngineEvent> = engine.drain_events();
    assert!(!events.iter().any(|evt: &ScheduleEngineEvent| matches!(
        evt,
        ScheduleEngineEvent::RetryScheduled { .. }
    )));
}

#[test]
fn drain_events_history_cap_checkpoints_panic_guard_and_idle_wakeup_none() {
    let engine: LongRunningScheduleEngine = LongRunningScheduleEngine::new(99);
    assert_eq!(engine.max_concurrent_runs(), SCHEDULE_MAX_CONCURRENT_MAX);
    assert_eq!(engine.next_wakeup_delay_ms(5_000), None);
    let mut paused: ScheduledAgentTask =
        make_armed_task("t-paused", 60, 5_010, ScheduleOverlapPolicy::SkipIfRunning);
    let _: &mut ScheduledAgentTask = paused.set_enabled(false);
    engine.sync_tasks(vec![paused]);
    assert_eq!(engine.next_wakeup_delay_ms(5_000), None);
    let task: ScheduledAgentTask =
        make_armed_task("t-hist", 60, 5_000, ScheduleOverlapPolicy::SkipIfRunning);
    engine.sync_tasks(vec![task]);
    assert_eq!(engine.next_wakeup_delay_ms(4_995), Some(5_000));
    let saw_checkpoint_in_prompt: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let long_output: String = "x".repeat(3_500);
    for step in 0..12u64 {
        let now_epoch: u64 = 5_000 + step * 100;
        let saw_ckpt: Arc<AtomicBool> = saw_checkpoint_in_prompt.clone();
        let out_copy: String = long_output.clone();
        let dispatched: Vec<String> =
            engine.poll_due_tasks(now_epoch, move |ctx: ScheduleRunContext| {
                if step == 1 && ctx.effective_prompt().contains("checkpoint-step-0") {
                    saw_ckpt.store(true, Ordering::SeqCst);
                }
                if step == 5 {
                    panic!("simulated worker panic");
                }
                ctx.emit_progress(format!("progress step {step}"));
                let body: String = if step == 11 {
                    out_copy.clone()
                } else {
                    format!("completed step {step}")
                };
                Ok(ScheduleRunOutput::new(
                    body,
                    format!("checkpoint-step-{step}"),
                ))
            });
        assert_eq!(dispatched.len(), 1);
        assert!(wait_until(2_000, || !engine.is_task_running("t-hist")));
    }
    assert!(saw_checkpoint_in_prompt.load(Ordering::SeqCst));
    let snap: Vec<ScheduledAgentTask> = engine.tasks_snapshot();
    assert_eq!(snap[0].get_run_count(), 12);
    assert_eq!(
        snap[0].get_run_history().len(),
        SCHEDULE_RUN_HISTORY_CAPACITY
    );
    assert_eq!(snap[0].get_checkpoint_summary(), "checkpoint-step-11");
    assert_eq!(
        snap[0].get_run_history()[9].get_output_preview().len(),
        3_500
    );
    assert!(
        snap[0]
            .get_run_history()
            .iter()
            .any(
                |rec: &ScheduledTaskRunRecord| rec.get_state() == ScheduledTaskRunState::Failed
                    && rec
                        .error_ref()
                        .map(|msg: &str| msg.contains("panicked"))
                        .unwrap_or(false)
            )
    );
    let drained_first: Vec<ScheduleEngineEvent> = engine.drain_events();
    assert!(!drained_first.is_empty());
    let drained_second: Vec<ScheduleEngineEvent> = engine.drain_events();
    assert!(drained_second.is_empty());
    let mut paused_again: ScheduledAgentTask = snap[0].clone();
    let _: &mut ScheduledAgentTask = paused_again.set_enabled(false);
    engine.sync_tasks(vec![paused_again]);
    assert_eq!(engine.next_wakeup_delay_ms(9_000), None);
}

#[test]
fn idle_scheduler_skips_exec_and_secret_vault_cache_tracks_saves() {
    let engine: LongRunningScheduleEngine = LongRunningScheduleEngine::default();
    assert!(!engine.has_due_task(1_000));
    assert!(!engine.has_pending_events());
    let ran: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let ran_cb: Arc<AtomicBool> = Arc::clone(&ran);
    let ids: Vec<String> = engine.poll_due_tasks(1_000, move |_: ScheduleRunContext| {
        ran_cb.store(true, Ordering::SeqCst);
        Ok(ScheduleRunOutput::from_text("unexpected".to_string()))
    });
    assert!(ids.is_empty());
    assert!(!ran.load(Ordering::SeqCst));
    let mut future_task: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-future".to_string(),
        "Future".to_string(),
        "check status".to_string(),
        60,
        true,
    );
    let _: &mut ScheduledAgentTask = future_task.set_next_run_epoch_secs(9_999);
    engine.sync_tasks(vec![future_task]);
    assert!(!engine.has_due_task(1_000));
    assert!(engine.has_due_task(9_999));
    let dir: PathBuf = make_temp_dir("secret-vault-cache");
    let vault_path: PathBuf = dir.join("secrets.json");
    let missing: SecretVaultStore = AgentConfigStore::load_secret_vault(&vault_path);
    assert!(missing.get_secrets().is_empty());
    let mut vault: SecretVaultStore = SecretVaultStore::default();
    vault.set_secret("api_key_1".to_string(), "sk-first".to_string());
    AgentConfigStore::save_secret_vault(&vault_path, &vault).unwrap();
    let hit1: SecretVaultStore = AgentConfigStore::load_secret_vault(&vault_path);
    assert_eq!(hit1.get_secret("api_key_1"), Some("sk-first"));
    vault.set_secret("api_key_1".to_string(), "sk-second".to_string());
    AgentConfigStore::save_secret_vault(&vault_path, &vault).unwrap();
    let hit2: SecretVaultStore = AgentConfigStore::load_secret_vault(&vault_path);
    assert_eq!(hit2.get_secret("api_key_1"), Some("sk-second"));
    fs::remove_file(&vault_path).unwrap();
    let removed: SecretVaultStore = AgentConfigStore::load_secret_vault(&vault_path);
    assert!(removed.get_secrets().is_empty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn schedule_engine_shares_runtime_and_isolates_tasks() {
    let engine_a: LongRunningScheduleEngine = LongRunningScheduleEngine::new(2);
    let engine_b: LongRunningScheduleEngine = LongRunningScheduleEngine::new(2);
    let task: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-iso".to_string(),
        "Isolated".to_string(),
        "ping".to_string(),
        60,
        true,
    );
    engine_a.sync_tasks(vec![task]);
    assert!(engine_a.has_due_task(1_000));
    assert!(!engine_b.has_due_task(1_000));
    #[cfg(not(target_arch = "wasm32"))]
    {
        let rt_a: Arc<Runtime> = shared_scheduler_runtime().expect("shared scheduler runtime");
        let rt_b: Arc<Runtime> = shared_scheduler_runtime().expect("shared scheduler runtime");
        assert!(Arc::ptr_eq(&rt_a, &rt_b));
    }
}
