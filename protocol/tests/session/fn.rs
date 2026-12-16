use super::*;

#[test]
fn schedule_overlap_policy_and_run_state_helpers_match_contracts() {
    assert_eq!(
        ScheduleOverlapPolicy::default(),
        ScheduleOverlapPolicy::SkipIfRunning
    );
    assert_eq!(ScheduleOverlapPolicy::SkipIfRunning.display_label(), "Skip");
    assert_eq!(ScheduleOverlapPolicy::QueueOne.display_label(), "Queue");
    assert_eq!(
        ScheduleOverlapPolicy::AllowConcurrent.display_label(),
        "Parallel"
    );
    let policies: [ScheduleOverlapPolicy; 3] = ScheduleOverlapPolicy::all();
    assert_eq!(policies.len(), 3);
    for (idx, policy) in policies.iter().enumerate() {
        assert_eq!(policy.to_index(), idx);
        assert_eq!(ScheduleOverlapPolicy::from_index(idx), *policy);
    }
    assert_eq!(
        ScheduleOverlapPolicy::from_index(99),
        ScheduleOverlapPolicy::SkipIfRunning
    );
    assert!(!ScheduledTaskRunState::Queued.is_terminal());
    assert!(!ScheduledTaskRunState::Running.is_terminal());
    assert!(ScheduledTaskRunState::Succeeded.is_terminal());
    assert!(ScheduledTaskRunState::Failed.is_terminal());
    assert!(ScheduledTaskRunState::TimedOut.is_terminal());
    assert!(ScheduledTaskRunState::Cancelled.is_terminal());
    assert_eq!(ScheduledTaskRunState::Queued.display_label(), "Queued");
    assert_eq!(ScheduledTaskRunState::Running.display_label(), "Running");
    assert_eq!(
        ScheduledTaskRunState::Succeeded.display_label(),
        "Succeeded"
    );
    assert_eq!(ScheduledTaskRunState::Failed.display_label(), "Failed");
    assert_eq!(ScheduledTaskRunState::TimedOut.display_label(), "Timed Out");
    assert_eq!(
        ScheduledTaskRunState::Cancelled.display_label(),
        "Cancelled"
    );
}

#[test]
fn scheduled_agent_task_deserializes_legacy_json_with_long_run_defaults_and_clamping() {
    let legacy_json: &str = r#"{
        "id": "sched-1",
        "name": "Legacy Nightly Check",
        "prompt": "/status",
        "interval_secs": 300,
        "enabled": true,
        "last_run_at": "Never",
        "next_run_epoch_secs": 12345,
        "run_count": 2,
        "last_status": "Armed"
    }"#;
    let decoded: ScheduledAgentTask = serde_json::from_str(legacy_json).unwrap();
    assert_eq!(decoded.get_id(), "sched-1");
    assert_eq!(decoded.get_timeout_secs(), SCHEDULE_TIMEOUT_DEFAULT_SECS);
    assert_eq!(decoded.get_max_retries(), SCHEDULE_MAX_RETRIES_DEFAULT);
    assert_eq!(
        decoded.get_retry_backoff_secs(),
        SCHEDULE_RETRY_BACKOFF_DEFAULT_SECS
    );
    assert_eq!(
        decoded.get_overlap_policy(),
        ScheduleOverlapPolicy::SkipIfRunning
    );
    assert_eq!(decoded.dedicated_thread_id_ref(), None);
    assert!(decoded.get_checkpoint_summary().is_empty());
    assert_eq!(decoded.get_last_duration_ms(), 0);
    assert_eq!(decoded.get_consecutive_failures(), 0);
    assert!(decoded.get_run_history().is_empty());
    let created: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-2".to_string(),
        "Long Build".to_string(),
        "run full audit".to_string(),
        600,
        true,
    )
    .with_long_run_policy(2, 99, 1, ScheduleOverlapPolicy::QueueOne);
    assert_eq!(created.get_timeout_secs(), SCHEDULE_TIMEOUT_MIN_SECS);
    assert_eq!(created.get_max_retries(), SCHEDULE_MAX_RETRIES_MAX);
    assert_eq!(
        created.get_retry_backoff_secs(),
        SCHEDULE_RETRY_BACKOFF_MIN_SECS
    );
    assert_eq!(
        created.get_overlap_policy(),
        ScheduleOverlapPolicy::QueueOne
    );
    assert_eq!(
        ScheduledAgentTask::clamp_timeout_secs(999_999),
        SCHEDULE_TIMEOUT_MAX_SECS
    );
    assert_eq!(
        clamp_schedule_retry_backoff_secs(999_999),
        SCHEDULE_RETRY_BACKOFF_MAX_SECS
    );
    assert_eq!(ScheduledAgentTask::compute_retry_backoff_secs(30, 0), 30);
    assert_eq!(ScheduledAgentTask::compute_retry_backoff_secs(30, 1), 60);
    assert_eq!(ScheduledAgentTask::compute_retry_backoff_secs(30, 2), 120);
    let encoded: String = serde_json::to_string(&created).unwrap();
    let roundtrip: ScheduledAgentTask = serde_json::from_str(&encoded).unwrap();
    assert_eq!(roundtrip, created);
}

#[test]
fn scheduled_agent_task_record_run_caps_history_at_ten_and_events_roundtrip_json() {
    let mut task: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-ring".to_string(),
        "Ring Buffer Task".to_string(),
        "/status".to_string(),
        60,
        true,
    );
    for idx in 1..=12u64 {
        let rec: ScheduledTaskRunRecord = ScheduledTaskRunRecord::new(
            format!("run-{idx}"),
            "sched-ring".to_string(),
            "10:00:00".to_string(),
            "10:00:01".to_string(),
            idx * 100,
            ScheduledTaskRunState::Succeeded,
        )
        .with_details(0, format!("output #{idx}"), None);
        assert_eq!(rec.error_ref(), None);
        task.record_run(rec);
    }
    assert_eq!(task.get_run_history().len(), SCHEDULE_RUN_HISTORY_CAPACITY);
    assert_eq!(task.get_run_history()[0].get_run_id(), "run-3");
    assert_eq!(task.get_run_history()[9].get_run_id(), "run-12");
    assert_eq!(task.get_last_duration_ms(), 1_200);
    let failed_rec: ScheduledTaskRunRecord = ScheduledTaskRunRecord::new(
        "run-13".to_string(),
        "sched-ring".to_string(),
        "10:01:00".to_string(),
        "10:01:10".to_string(),
        10_000,
        ScheduledTaskRunState::TimedOut,
    )
    .with_details(1, String::new(), Some("timed out".to_string()));
    assert_eq!(failed_rec.error_ref(), Some("timed out"));
    let events: Vec<ScheduleEngineEvent> = vec![
        ScheduleEngineEvent::Started {
            task_id: "sched-ring".to_string(),
            run_id: "run-13".to_string(),
            task_name: "Ring Buffer Task".to_string(),
        },
        ScheduleEngineEvent::Progress {
            task_id: "sched-ring".to_string(),
            run_id: "run-13".to_string(),
            message: "Step 1 complete".to_string(),
        },
        ScheduleEngineEvent::Completed {
            task_id: "sched-ring".to_string(),
            record: failed_rec,
            next_run_epoch_secs: 10_060,
        },
        ScheduleEngineEvent::RetryScheduled {
            task_id: "sched-ring".to_string(),
            attempt: 2,
            retry_at_epoch_secs: 10_060,
            reason: "timed out".to_string(),
        },
    ];
    let encoded: String = serde_json::to_string(&events).unwrap();
    let decoded: Vec<ScheduleEngineEvent> = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded, events);
}

#[test]
fn thread_run_status_sidebar_runtime_and_message_reasoning_roundtrip_backward_compatibly() {
    assert_eq!(ThreadRunStatus::default(), ThreadRunStatus::Idle);
    assert!(!ThreadRunStatus::Idle.is_active());
    assert!(ThreadRunStatus::Running.is_active());
    assert!(ThreadRunStatus::AwaitingApproval.is_active());
    assert!(!ThreadRunStatus::Completed.is_active());
    assert!(!ThreadRunStatus::Failed.is_active());
    assert_eq!(ThreadRunStatus::Idle.display_label(), "Idle");
    assert_eq!(ThreadRunStatus::Running.display_label(), "Running");
    assert_eq!(
        ThreadRunStatus::AwaitingApproval.display_label(),
        "Approval"
    );
    assert_eq!(ThreadRunStatus::Completed.display_label(), "Done");
    assert_eq!(ThreadRunStatus::Failed.display_label(), "Failed");
    let rt: ThreadSidebarRuntime = ThreadSidebarRuntime::new(
        ThreadRunStatus::AwaitingApproval,
        42,
        2,
        "run_command".to_string(),
    );
    let rt_json: String = serde_json::to_string(&rt).unwrap();
    let rt_decoded: ThreadSidebarRuntime = serde_json::from_str(&rt_json).unwrap();
    assert_eq!(rt_decoded, rt);
    let rt_partial: ThreadSidebarRuntime = serde_json::from_str("{}").unwrap();
    assert_eq!(rt_partial.get_status(), ThreadRunStatus::Idle);
    assert_eq!(rt_partial.get_elapsed_secs(), 0);
    let mut rec: AgentMessageRecord = AgentMessageRecord::new(
        "m-1".to_string(),
        "assistant".to_string(),
        "Agent".to_string(),
        "10:00".to_string(),
        "Final reply".to_string(),
        Vec::new(),
        "mac".to_string(),
    );
    rec.set_reasoning_content("Analyzed files".to_string());
    let rec_json: String = serde_json::to_string(&rec).unwrap();
    let rec_decoded: AgentMessageRecord = serde_json::from_str(&rec_json).unwrap();
    assert_eq!(rec_decoded.get_reasoning_content(), "Analyzed files");
    let legacy_rec: AgentMessageRecord = serde_json::from_str(
        r#"{"id":"m-0","role":"assistant","author":"Agent","timestamp":"09:00","markdown":"Hi","dynamic_blocks":[],"origin_device":"mac"}"#,
    )
    .unwrap();
    assert!(legacy_rec.get_reasoning_content().is_empty());
}
