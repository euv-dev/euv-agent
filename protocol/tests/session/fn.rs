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
    let mut raw_created: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-2".to_string(),
        "Long Build".to_string(),
        "run full audit".to_string(),
        600,
        true,
    );
    let _: &mut ScheduledAgentTask = raw_created
        .set_timeout_secs(2)
        .set_max_retries(99)
        .set_retry_backoff_secs(1)
        .set_overlap_policy(ScheduleOverlapPolicy::QueueOne);
    let created: ScheduledAgentTask = raw_created.sanitized();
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
        let mut rec: ScheduledTaskRunRecord = ScheduledTaskRunRecord::new(
            format!("run-{idx}"),
            "sched-ring".to_string(),
            "10:00:00".to_string(),
            "10:00:01".to_string(),
            idx * 100,
            ScheduledTaskRunState::Succeeded,
        );
        let _: &mut ScheduledTaskRunRecord = rec
            .set_retry_attempt(0)
            .set_output_preview(format!("output #{idx}"))
            .set_error(None);
        assert_eq!(rec.error_ref(), None);
        task.record_run(rec);
    }
    assert_eq!(task.get_run_history().len(), SCHEDULE_RUN_HISTORY_CAPACITY);
    assert_eq!(task.get_run_history()[0].get_run_id(), "run-3");
    assert_eq!(task.get_run_history()[9].get_run_id(), "run-12");
    assert_eq!(task.get_last_duration_ms(), 1_200);
    let mut failed_rec: ScheduledTaskRunRecord = ScheduledTaskRunRecord::new(
        "run-13".to_string(),
        "sched-ring".to_string(),
        "10:01:00".to_string(),
        "10:01:10".to_string(),
        10_000,
        ScheduledTaskRunState::TimedOut,
    );
    let _: &mut ScheduledTaskRunRecord = failed_rec
        .set_retry_attempt(1)
        .set_output_preview(String::new())
        .set_error(Some("timed out".to_string()));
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

#[test]
fn round9_prompt_snapshot_pending_refresh_usage_and_telemetry_contracts() {
    let mut fp_a: PromptRefreshFingerprints = PromptRefreshFingerprints::default();
    let _: &mut PromptRefreshFingerprints = fp_a
        .set_skills_hash(1)
        .set_mcp_hash(2)
        .set_plugins_hash(3)
        .set_persona_hash(4)
        .set_environment_hash(5)
        .set_permissions_hash(6)
        .set_vision_hash(7)
        .set_memory_hash(8)
        .set_roles_hash(9);
    let mut fp_b: PromptRefreshFingerprints = fp_a;
    assert_eq!(fp_a.digest(), fp_b.digest());
    let _: &mut PromptRefreshFingerprints = fp_b.set_skills_hash(100).set_persona_hash(200);
    assert_ne!(fp_a.digest(), fp_b.digest());
    let mut frozen_tools: BTreeSet<String> = BTreeSet::new();
    let _: bool = frozen_tools.insert("removed_tool".to_string());
    let mut frozen_skills: BTreeSet<String> = BTreeSet::new();
    let _: bool = frozen_skills.insert("old-skill".to_string());
    let mut snap: FrozenPromptSnapshot = FrozenPromptSnapshot::default();
    let _: &mut FrozenPromptSnapshot = snap
        .set_prompt_epoch(3)
        .set_frozen_at_epoch_ms(1_700_000_000_000)
        .set_prefix_fingerprint(42)
        .set_primary_system("sys0".to_string())
        .set_frozen_context_system("sys1".to_string())
        .set_frozen_tool_names(frozen_tools.clone())
        .set_frozen_skill_ids(frozen_skills.clone())
        .set_fingerprints(fp_a);
    let empty_prev: PendingPromptRefresh = PendingPromptRefresh::default();
    assert!(!empty_prev.any());
    assert!(!empty_prev.needs_notice());
    assert!(empty_prev.format_availability_notice().is_none());
    let clean_diff: PendingPromptRefresh = PendingPromptRefresh::diff_against(
        &empty_prev,
        &snap,
        &fp_a,
        &frozen_tools,
        &frozen_skills,
        111,
    );
    assert!(!clean_diff.any());
    assert_eq!(clean_diff.get_change_gen(), 0);
    let mut live_tools: BTreeSet<String> = BTreeSet::new();
    for idx in 0..14_usize {
        let _: bool = live_tools.insert(format!("added_tool_{idx:02}"));
    }
    let mut live_skills: BTreeSet<String> = BTreeSet::new();
    let _: bool = live_skills.insert("new-skill".to_string());
    let mut drifted: PendingPromptRefresh = PendingPromptRefresh::diff_against(
        &clean_diff,
        &snap,
        &fp_b,
        &live_tools,
        &live_skills,
        222,
    );
    assert!(drifted.any());
    assert!(drifted.needs_notice());
    assert_eq!(drifted.get_change_gen(), 1);
    assert!(drifted.get_skills_changed());
    assert!(drifted.get_persona_changed());
    assert!(drifted.get_plugins_changed());
    let labels: Vec<&'static str> = drifted.summary_labels();
    assert!(labels.contains(&"skills"));
    assert!(labels.contains(&"plugins"));
    assert!(labels.contains(&"persona"));
    let notice: String = drifted
        .format_availability_notice()
        .expect("availability notice");
    assert!(notice.starts_with(PROMPT_AVAILABILITY_NOTICE_OPEN));
    assert!(notice.ends_with(PROMPT_AVAILABILITY_NOTICE_CLOSE));
    assert!(notice.contains("(+2 more)"));
    assert!(notice.contains("removed_tool"));
    assert!(notice.contains("new-skill"));
    assert!(notice.contains("old-skill"));
    drifted.mark_notified();
    assert!(!drifted.needs_notice());
    let same_diff: PendingPromptRefresh =
        PendingPromptRefresh::diff_against(&drifted, &snap, &fp_b, &live_tools, &live_skills, 222);
    assert_eq!(same_diff.get_change_gen(), 1);
    assert!(!same_diff.needs_notice());
    let next_diff: PendingPromptRefresh = PendingPromptRefresh::diff_against(
        &same_diff,
        &snap,
        &fp_b,
        &live_tools,
        &live_skills,
        333,
    );
    assert_eq!(next_diff.get_change_gen(), 2);
    assert!(next_diff.needs_notice());
    let reverted: PendingPromptRefresh = PendingPromptRefresh::diff_against(
        &next_diff,
        &snap,
        &fp_a,
        &frozen_tools,
        &frozen_skills,
        111,
    );
    assert!(!reverted.any());
    assert!(!reverted.needs_notice());
    let mut srec: SessionSnapshotRecord = SessionSnapshotRecord::new(
        SESSION_SNAPSHOT_SCHEMA_VERSION,
        "snap-r9".to_string(),
        "thread-1".to_string(),
        "Title".to_string(),
        "Before compact".to_string(),
        SessionSnapshotTrigger::AutoBeforeCompact,
    );
    assert_eq!(srec.to_summary().get_prompt_epoch(), 0);
    assert!(srec.try_get_prompt_snapshot().is_none());
    let _: &mut SessionSnapshotRecord = srec.set_prompt_snapshot(Some(snap.clone()));
    assert_eq!(srec.to_summary().get_prompt_epoch(), 3);
    assert_eq!(srec.try_get_prompt_snapshot(), Some(&snap));
    let wire_ev: RemoteStreamEvent = RemoteStreamEvent::from_llm_event(
        LlmStreamEvent::PromptEpochRefreshed(Box::new(snap.clone())),
    );
    let wire_json: String = serde_json::to_string(&wire_ev).unwrap();
    let wire_back: RemoteStreamEvent = serde_json::from_str(&wire_json).unwrap();
    assert_eq!(
        wire_back.into_llm_event(),
        LlmStreamEvent::PromptEpochRefreshed(Box::new(snap.clone()))
    );
    let mut profile: ModelProviderProfile = ModelProviderProfile::default();
    assert!(profile.try_get_pricing().is_none());
    let pricing: ModelPricingPerMillion =
        ModelPricingPerMillion::new(3.0, 0.3, 3.75, 15.0, "USD".to_string());
    let _: &mut ModelProviderProfile = profile.set_pricing(Some(pricing.clone()));
    assert_eq!(profile.try_get_pricing(), Some(&pricing));
    let mut turn_res: LlmAgentTurnResult = LlmAgentTurnResult::default();
    assert!(turn_res.try_get_committed_prompt_snapshot().is_none());
    let _: &mut LlmAgentTurnResult = turn_res.set_committed_prompt_snapshot(Some(Box::new(snap)));
    assert_eq!(
        turn_res
            .try_get_committed_prompt_snapshot()
            .map(FrozenPromptSnapshot::get_prompt_epoch),
        Some(3)
    );
    let mut usage_ev: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = usage_ev
        .set_prompt_tokens(1_000)
        .set_cache_read_tokens(700)
        .set_completion_tokens(200)
        .set_estimated_cost(f64::NAN)
        .set_parent_thread_id(Some("  parent-1  ".to_string()));
    let clean_ev: SessionUsageEvent = usage_ev.sanitized();
    assert_eq!(clean_ev.get_estimated_cost(), 0.0);
    assert_eq!(clean_ev.get_uncached_prompt_tokens(), 300);
    assert_eq!(clean_ev.try_get_parent_thread_id(), Some("parent-1"));
    let mut neg_ev: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = neg_ev
        .set_estimated_cost(-5.0)
        .set_parent_thread_id(Some("   ".to_string()));
    let clean_neg: SessionUsageEvent = neg_ev.sanitized();
    assert_eq!(clean_neg.get_estimated_cost(), 0.0);
    assert!(clean_neg.try_get_parent_thread_id().is_none());
    let mut store: SkillUsageStore = SkillUsageStore::default();
    store.record_use("   ", 1_000);
    assert!(store.get_entries().is_empty());
    store.record_use("alpha", 1_000);
    assert!((store.score_for("alpha", 1_000) - 1.0).abs() < 1e-9);
    let half_life_secs: u64 = 30 * 86_400;
    assert!((store.score_for("alpha", 1_000 + half_life_secs) - 0.5).abs() < 1e-9);
    store.record_use("alpha", 1_000 + half_life_secs);
    assert!((store.score_for("alpha", 1_000 + half_life_secs) - 1.5).abs() < 1e-9);
    assert!((store.score_for("alpha", 500) - 1.5).abs() < 1e-9);
    let mut bad_entry: SkillUsageEntry = SkillUsageEntry::default();
    let _: &mut SkillUsageEntry = bad_entry.set_score(f64::NAN);
    assert_eq!(bad_entry.decayed_score(1_000), 0.0);
    store.set_pinned("  ", true);
    assert!(store.get_pinned_ids().is_empty());
    store.set_pinned("alpha", true);
    assert!(store.is_pinned("alpha"));
    store.set_pinned("alpha", false);
    assert!(!store.is_pinned("alpha"));
    let mut metrics: CoordinationMetrics = CoordinationMetrics::default();
    let _: &mut CoordinationMetrics = metrics.set_prompt_refresh_count(4);
    assert_eq!(metrics.get_prompt_refresh_count(), 4);
}

#[test]
fn pending_prompt_refresh_ignores_legacy_unpopulated_frozen_fingerprints() {
    let legacy_frozen: FrozenPromptSnapshot = FrozenPromptSnapshot::default();
    let mut live_fp: PromptRefreshFingerprints = PromptRefreshFingerprints::default();
    let _: &mut PromptRefreshFingerprints = live_fp
        .set_skills_hash(11)
        .set_mcp_hash(22)
        .set_plugins_hash(33)
        .set_permissions_hash(44);
    let mut live_tools: BTreeSet<String> = BTreeSet::new();
    let _: bool = live_tools.insert("read_file".to_string());
    let mut live_skills: BTreeSet<String> = BTreeSet::new();
    let _: bool = live_skills.insert("rust-standards".to_string());
    let mut prev: PendingPromptRefresh = PendingPromptRefresh::default();
    let _: &mut PendingPromptRefresh = prev.set_change_gen(3).set_last_notified_gen(1);
    let diff: PendingPromptRefresh = PendingPromptRefresh::diff_against(
        &prev,
        &legacy_frozen,
        &live_fp,
        &live_tools,
        &live_skills,
        999,
    );
    assert!(!diff.any());
    assert_eq!(diff.get_change_gen(), 3);
    assert_eq!(diff.get_last_notified_gen(), 3);
    assert_eq!(diff.get_live_digest(), 0);
}
