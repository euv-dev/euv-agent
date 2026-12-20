use super::*;

#[test]
fn cold_start_recovery_roundtrip_marks_running_interrupted_and_handles_resume_dismiss_and_terminal()
{
    let dir: PathBuf = make_temp_dir("cold-start-recovery");
    let path: PathBuf = dir.join(COLD_START_RECOVERY_FILE_NAME);
    assert!(
        ColdStartRecoveryBundle::load_and_mark_interrupted(&path)
            .get_tasks()
            .is_empty()
    );

    let mut bundle: ColdStartRecoveryBundle = ColdStartRecoveryBundle::default();
    let mut task_1: InFlightTaskCheckpoint = InFlightTaskCheckpoint::default();
    let _: &mut InFlightTaskCheckpoint = task_1
        .set_task_id("task-1".to_string())
        .set_thread_id("thread-alpha".to_string())
        .set_prompt("Refactor runtime HTTP retries".to_string())
        .set_partial_assistant_text("Inspected 3 modules...".to_string())
        .set_completed_steps(4)
        .set_working_dir("/tmp/ws".to_string())
        .set_model_profile_id("claude-sonnet".to_string())
        .set_started_at_ms(1_700_000_000_000)
        .set_updated_at_ms(1_700_000_010_000)
        .set_status(TaskCheckpointStatus::Running);
    bundle.upsert_task(task_1);
    let mut task_2: InFlightTaskCheckpoint = InFlightTaskCheckpoint::default();
    let _: &mut InFlightTaskCheckpoint = task_2
        .set_task_id("task-2".to_string())
        .set_thread_id("thread-beta".to_string())
        .set_prompt("Check audio output route".to_string())
        .set_partial_assistant_text("Reading voice impl...".to_string())
        .set_completed_steps(2)
        .set_working_dir("/tmp/ws".to_string())
        .set_model_profile_id("gpt-5".to_string())
        .set_started_at_ms(1_700_000_005_000)
        .set_updated_at_ms(1_700_000_015_000)
        .set_status(TaskCheckpointStatus::Running);
    bundle.upsert_task(task_2);
    let mut term_1: TerminalSessionCheckpoint = TerminalSessionCheckpoint::default();
    let _: &mut TerminalSessionCheckpoint = term_1
        .set_session_id("term-1".to_string())
        .set_title("Build Shell".to_string())
        .set_working_dir("/tmp/ws".to_string())
        .set_command_history(vec!["cargo test".to_string(), "cargo clippy".to_string()])
        .set_output_tail(vec!["Compiling euv-agent-runtime...".to_string()])
        .set_last_running_command(Some("cargo clippy --all-targets".to_string()))
        .set_was_running_at_exit(true)
        .set_last_exit_code(None)
        .set_updated_at_ms(1_700_000_015_500);
    bundle.upsert_terminal_session(term_1);
    ColdStartRecoveryBundle::save(&path, &bundle).expect("save recovery bundle");
    assert!(path.is_file());

    let mut restarted: ColdStartRecoveryBundle =
        ColdStartRecoveryBundle::load_and_mark_interrupted(&path);
    assert_eq!(restarted.get_tasks().len(), 2);
    assert_eq!(restarted.interrupted_tasks().len(), 2);
    assert_eq!(
        restarted.get_tasks()[0].get_status(),
        TaskCheckpointStatus::InterruptedOnColdStart
    );
    assert_eq!(
        restarted.get_tasks()[1].get_status(),
        TaskCheckpointStatus::InterruptedOnColdStart
    );
    assert_eq!(restarted.get_terminal_sessions().len(), 1);
    assert!(restarted.get_terminal_sessions()[0].get_was_running_at_exit());
    assert_eq!(
        restarted.get_terminal_sessions()[0].last_running_command(),
        Some("cargo clippy --all-targets")
    );

    assert!(restarted.mark_task_resumed("task-1", 1_700_000_020_000));
    assert!(restarted.dismiss_task("task-2", 1_700_000_021_000));
    assert!(restarted.interrupted_tasks().is_empty());
    assert!(restarted.clear_terminal_running_flag("term-1", Some(0), 1_700_000_022_000));
    assert!(!restarted.get_terminal_sessions()[0].get_was_running_at_exit());
    assert_eq!(
        restarted.get_terminal_sessions()[0].last_exit_code(),
        Some(0)
    );
    assert!(restarted.complete_task("task-1"));
    assert_eq!(restarted.get_tasks().len(), 1);
    ColdStartRecoveryBundle::save(&path, &restarted).expect("save updated bundle");
    assert!(AgentConfigStore::backup_path_for(&path).is_file());

    let reloaded: ColdStartRecoveryBundle =
        ColdStartRecoveryBundle::load_and_mark_interrupted(&path);
    assert_eq!(reloaded.get_tasks().len(), 1);
    assert_eq!(
        reloaded.get_tasks()[0].get_status(),
        TaskCheckpointStatus::Dismissed
    );
    assert!(!reloaded.get_terminal_sessions()[0].get_was_running_at_exit());

    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn cold_start_recovery_delivery_watermarks_roundtrip_idempotence_and_bounds() {
    let dir: PathBuf = make_temp_dir("cold-start-watermarks");
    let path: PathBuf = dir.join(COLD_START_RECOVERY_FILE_NAME);
    let mut bundle: ColdStartRecoveryBundle = ColdStartRecoveryBundle::default();
    let empty_wm: SubAgentDeliveryWatermark = SubAgentDeliveryWatermark::new(
        "   ".to_string(),
        "t1".to_string(),
        "worker".to_string(),
        SubAgentDeliveryState::Running,
        10,
    );
    bundle.upsert_delivery_watermark(empty_wm);
    assert!(bundle.get_delivery_watermarks().is_empty());
    let mut running_wm: SubAgentDeliveryWatermark = SubAgentDeliveryWatermark::new(
        "task-run".to_string(),
        "thread-1".to_string(),
        "coder".to_string(),
        SubAgentDeliveryState::Running,
        100,
    );
    let _: &mut SubAgentDeliveryWatermark =
        running_wm.set_summary_preview("Working on refactor".to_string());
    bundle.upsert_delivery_watermark(running_wm);
    bundle.upsert_delivery_watermark(SubAgentDeliveryWatermark::new(
        "task-done".to_string(),
        "thread-1".to_string(),
        "reviewer".to_string(),
        SubAgentDeliveryState::CompletedUndelivered,
        110,
    ));
    bundle.upsert_delivery_watermark(SubAgentDeliveryWatermark::new(
        "task-queued".to_string(),
        "thread-2".to_string(),
        "scout".to_string(),
        SubAgentDeliveryState::Queued,
        120,
    ));
    assert!(!bundle.mark_delivery_watermark_delivered("task-run", 125));
    assert!(!bundle.mark_delivery_watermark_delivered("task-missing", 125));
    ColdStartRecoveryBundle::save(&path, &bundle).expect("save watermarks bundle");
    let mut reloaded: ColdStartRecoveryBundle =
        ColdStartRecoveryBundle::load_and_mark_interrupted(&path);
    assert_eq!(reloaded.queued_watermarks().len(), 1);
    assert_eq!(reloaded.queued_watermarks()[0].get_task_id(), "task-queued");
    let pending: Vec<SubAgentDeliveryWatermark> = reloaded.pending_deliveries();
    assert_eq!(pending.len(), 2);
    assert!(pending.iter().any(|w: &SubAgentDeliveryWatermark| {
        w.get_task_id() == "task-run"
            && w.get_state() == SubAgentDeliveryState::InterruptedUndelivered
    }));
    assert!(pending.iter().any(|w: &SubAgentDeliveryWatermark| {
        w.get_task_id() == "task-done"
            && w.get_state() == SubAgentDeliveryState::CompletedUndelivered
    }));
    assert!(reloaded.mark_delivery_watermark_delivered("task-run", 200));
    assert!(!reloaded.mark_delivery_watermark_delivered("task-run", 201));
    assert!(reloaded.mark_delivery_watermark_delivered("task-done", 202));
    assert!(reloaded.pending_deliveries().is_empty());
    reloaded.upsert_delivery_watermark(SubAgentDeliveryWatermark::new(
        "task-done".to_string(),
        "thread-1".to_string(),
        "reviewer".to_string(),
        SubAgentDeliveryState::Running,
        300,
    ));
    let done_after: &SubAgentDeliveryWatermark = reloaded
        .get_delivery_watermarks()
        .iter()
        .find(|w: &&SubAgentDeliveryWatermark| w.get_task_id() == "task-done")
        .expect("task-done watermark retained");
    assert_eq!(done_after.get_state(), SubAgentDeliveryState::Delivered);
    assert_eq!(done_after.get_delivered_at_ms(), 202);
    ColdStartRecoveryBundle::save(&path, &reloaded).expect("save delivered bundle");
    let reloaded_twice: ColdStartRecoveryBundle =
        ColdStartRecoveryBundle::load_and_mark_interrupted(&path);
    assert!(reloaded_twice.pending_deliveries().is_empty());
    let mut overflow: ColdStartRecoveryBundle = ColdStartRecoveryBundle::default();
    for idx in 0..(COLD_START_RECOVERY_MAX_WATERMARKS + 5) {
        overflow.upsert_delivery_watermark(SubAgentDeliveryWatermark::new(
            format!("task-{idx}"),
            "t".to_string(),
            "w".to_string(),
            SubAgentDeliveryState::Queued,
            idx as u64,
        ));
    }
    assert_eq!(
        overflow.get_delivery_watermarks().len(),
        COLD_START_RECOVERY_MAX_WATERMARKS
    );
    assert_eq!(
        overflow.get_delivery_watermarks()[0].get_task_id(),
        "task-5"
    );
    let mut dirty: ColdStartRecoveryBundle = ColdStartRecoveryBundle::default();
    let mut raw: Vec<SubAgentDeliveryWatermark> = vec![SubAgentDeliveryWatermark::new(
        "".to_string(),
        "t".to_string(),
        "w".to_string(),
        SubAgentDeliveryState::Queued,
        0,
    )];
    for idx in 0..(COLD_START_RECOVERY_MAX_WATERMARKS + 2) {
        raw.push(SubAgentDeliveryWatermark::new(
            format!("k-{idx}"),
            "t".to_string(),
            "w".to_string(),
            SubAgentDeliveryState::Queued,
            idx as u64,
        ));
    }
    let _: &mut ColdStartRecoveryBundle = dirty.set_delivery_watermarks(raw);
    let clean: ColdStartRecoveryBundle = dirty.sanitized();
    assert_eq!(
        clean.get_delivery_watermarks().len(),
        COLD_START_RECOVERY_MAX_WATERMARKS
    );
    assert_eq!(clean.get_delivery_watermarks()[0].get_task_id(), "k-2");
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}
