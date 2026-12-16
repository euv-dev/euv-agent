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
