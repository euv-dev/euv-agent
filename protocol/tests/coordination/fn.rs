use super::*;

#[test]
fn task_charter_preserves_goal_constraints_milestones_and_anchor_cap() {
    let mut charter: TaskCharter = TaskCharter::default();
    assert!(!charter.has_active_content());
    assert!(!charter.init_goal_if_empty("/status"));
    assert!(charter.init_goal_if_empty(
        "Optimize multi-agent coordination for lower tokens and higher reliability"
    ));
    assert!(!charter.init_goal_if_empty("Should not overwrite existing goal"));
    assert!(charter.pin_constraint("Zero std::sync::Mutex"));
    assert!(!charter.pin_constraint("zero std::sync::mutex"));
    assert!(charter.pin_constraint("Keep wasm32 clean"));
    assert!(charter.upsert_milestone(
        "",
        "Design TaskCharter",
        MilestoneStatus::Done,
        "main",
        "tests pass"
    ));
    assert!(charter.upsert_milestone(
        "",
        "Implement observation folding",
        MilestoneStatus::InProgress,
        "main",
        ""
    ));
    assert!(charter.upsert_milestone(
        "",
        "Add Charter UI pill",
        MilestoneStatus::Pending,
        "main",
        ""
    ));
    assert!(charter.record_decision("Use dual-anchor attention lock"));
    assert!(charter.upsert_fact("wire.count", "4 wire APIs supported", "main"));
    assert!(charter.update_focus("Wire observation folding into LLM turn loop"));
    charter.record_compaction();
    assert_eq!(charter.milestone_progress(), (1, 3));
    assert_eq!(charter.get_compaction_count(), 1);
    let compact_md: String = charter.render_compaction_section();
    assert!(compact_md.contains(COMPACT_CHARTER_HEADING));
    assert!(compact_md.contains("Optimize multi-agent coordination"));
    assert!(compact_md.contains("Zero std::sync::Mutex"));
    assert!(compact_md.contains("Implement observation folding"));
    assert!(compact_md.contains("Use dual-anchor attention lock"));
    assert!(compact_md.contains("wire.count"));
    let anchor: String = charter.render_mission_anchor(DEFAULT_MISSION_ANCHOR_MAX_TOKENS);
    assert!(anchor.starts_with(MISSION_ANCHOR_OPEN_TAG));
    assert!(anchor.ends_with(MISSION_ANCHOR_CLOSE_TAG));
    assert!(anchor.contains("[x] m-1"));
    assert!(anchor.contains("[>] m-2"));
    assert!(anchor.contains("[ ] m-3"));
    assert!(TaskCharter::estimate_tokens(&anchor) <= DEFAULT_MISSION_ANCHOR_MAX_TOKENS as u64);
    let tiny_anchor: String = charter.render_mission_anchor(40);
    assert!(tiny_anchor.starts_with(MISSION_ANCHOR_OPEN_TAG));
    assert!(tiny_anchor.ends_with(MISSION_ANCHOR_CLOSE_TAG));
    assert!(tiny_anchor.chars().count() <= 40 * COORD_CHARS_PER_TOKEN + 4);
}

#[test]
fn work_contract_and_handover_report_enforce_compact_bounds() {
    let mut contract: WorkContract = WorkContract::new(
        "task-42".to_string(),
        "reviewer".to_string(),
        AgentCoordinationRole::Reviewer,
        "Audit runtime/src/coordination for lock safety".to_string(),
    );
    let _: &mut WorkContract = contract
        .set_owned_paths(vec!["runtime/src/coordination".to_string()])
        .set_constraints(vec!["Zero std::sync::Mutex".to_string()])
        .set_relevant_facts(vec![BlackboardFact::new(
            "lock.type".to_string(),
            "tokio::sync::RwLock".to_string(),
            "coordinator".to_string(),
            1,
        )]);
    let scoped: String = contract.render_scoped_prompt();
    assert!(scoped.contains("task-42"));
    assert!(scoped.contains("Reviewer"));
    assert!(scoped.contains("Zero std::sync::Mutex"));
    assert!(scoped.contains("lock.type"));
    let verbose_raw: String = "x".repeat(1_500);
    let report: HandoverReport =
        HandoverReport::from_raw_output("task-42", "reviewer", &verbose_raw);
    assert!(report.get_summary().chars().count() <= HANDOVER_SUMMARY_MAX_CHARS);
    assert_eq!(report.get_status(), HandoverStatus::Completed);
    let json_raw: &str = r#"{"status":"partial","summary":"Checked lock safety","touched_files":["runtime/src/coordination/impl.rs"],"verified_evidence":["0 Mutex hits"],"open_risks":["Needs wasm32 check"]}"#;
    let parsed: HandoverReport = HandoverReport::from_raw_output("task-42", "reviewer", json_raw);
    assert_eq!(parsed.get_status(), HandoverStatus::Partial);
    assert_eq!(parsed.get_touched_files().len(), 1);
    assert_eq!(parsed.get_open_risks().len(), 1);
    let md: String = parsed.render_compact_markdown();
    assert!(md.contains("@reviewer"));
    assert!(md.contains("0 Mutex hits"));
}

#[test]
fn coordination_metrics_and_charter_slash_commands_work() {
    let mut base: CoordinationMetrics = CoordinationMetrics::default();
    assert_eq!(base.tool_success_rate_pct(), 100);
    let mut delta: CoordinationMetrics = CoordinationMetrics::default();
    let _: &mut CoordinationMetrics = delta
        .set_schema_tokens_saved(420)
        .set_folded_tokens_saved(310)
        .set_compaction_tokens_saved(500)
        .set_tool_calls_attempted(10)
        .set_tool_calls_succeeded(9)
        .set_tool_calls_repaired(2)
        .set_doom_loops_prevented(1)
        .set_active_tool_count(8)
        .set_total_tool_count(28)
        .set_budget_tier(BudgetTier::AggressiveFold);
    base.merge_turn_delta(&delta);
    assert_eq!(base.total_tokens_saved(), 1_230);
    assert_eq!(base.tool_success_rate_pct(), 90);
    assert_eq!(base.get_budget_tier(), BudgetTier::AggressiveFold);
    assert_eq!(
        AgentCommand::parse("/charter pin constraint Zero Mutex"),
        Ok(AgentCommand::Charter(Some(
            "pin constraint Zero Mutex".to_string()
        )))
    );
    assert_eq!(
        AgentCommand::parse("/coord status"),
        Ok(AgentCommand::Charter(Some("status".to_string())))
    );
    assert_eq!(
        AgentCoordinationRole::from_role_and_permission("Builder", PermissionMode::PlanReadOnly),
        AgentCoordinationRole::PlanReadOnly
    );
    assert!(AgentCoordinationRole::Researcher.is_read_only());
    assert!(!AgentCoordinationRole::Builder.is_read_only());
}

#[test]
fn round10_task_charter_ledger_budget_and_bounded_handover_contracts() {
    let mut charter: TaskCharter = TaskCharter::default();
    assert!(!charter.has_active_content());
    assert!(charter.render_worker_summary(0).is_empty());
    assert!(!charter.invalidate_constraint("   ", "empty"));
    assert!(!charter.supersede_decision("", "b", "r"));
    assert!(!charter.supersede_decision("same", "SAME", "r"));
    assert!(!charter.add_open_question("   "));
    assert!(!charter.resolve_open_question("   "));
    assert!(!charter.resolve_open_question("missing"));
    assert!(charter.add_open_question("Should we keep legacy cache?"));
    assert!(!charter.add_open_question("should we keep legacy cache?"));
    assert!(charter.has_active_content());
    assert!(charter.pin_constraint("Never use async compaction"));
    assert!(charter.invalidate_constraint("never use async compaction", "Retrieval now enabled"));
    assert!(!charter.invalidate_constraint("never use async compaction", "dup"));
    assert!(charter.invalidate_constraint("Old rule without reason", ""));
    assert!(charter.get_hard_constraints().is_empty());
    assert!(charter.pin_constraint("Always preserve rollback snapshots"));
    assert!(charter.record_decision("Use 75% fixed threshold"));
    assert!(charter.supersede_decision(
        "Use 75% fixed threshold",
        "Use retrieval-gated 60% soft threshold",
        "Long-horizon recall verified"
    ));
    assert!(!charter.supersede_decision(
        "Use 75% fixed threshold",
        "Use retrieval-gated 60% soft threshold",
        "dup"
    ));
    assert!(charter.supersede_decision("Draft A", "Draft B", ""));
    assert!(charter.get_decisions_made().len() == 2);
    assert!(charter.update_goal("Deliver Round 10 P1-2 cleanly"));
    let section: String = charter.render_compaction_section();
    assert!(section.contains("Invalidated Constraints"));
    assert!(section.contains("Retrieval now enabled"));
    assert!(section.contains("Old rule without reason"));
    assert!(section.contains("Superseded Decisions"));
    assert!(section.contains("Long-horizon recall verified"));
    assert!(section.contains("Draft A -> Draft B"));
    assert!(section.contains("Open Questions"));
    let worker_summary: String = charter.render_worker_summary(0);
    assert!(
        worker_summary.chars().count() <= DEFAULT_WORKER_CHARTER_MAX_TOKENS * COORD_CHARS_PER_TOKEN
    );
    assert!(worker_summary.contains("Active Constraints:"));
    assert!(worker_summary.contains("Invalidated:"));
    assert!(worker_summary.contains("Superseded:"));
    let tiny_worker: String = charter.render_worker_summary(20);
    assert!(tiny_worker.chars().count() <= 20 * COORD_CHARS_PER_TOKEN);
    assert!(charter.resolve_open_question("should we keep legacy cache?"));
    assert!(charter.get_open_questions().is_empty());
    let mut contract: WorkContract = WorkContract::new(
        "t-r10".to_string(),
        "worker".to_string(),
        AgentCoordinationRole::Builder,
        "Implement feature".to_string(),
    );
    let _: &mut WorkContract = contract
        .set_user_words("Keep it tight and deterministic".to_string())
        .set_done_when(vec!["All tests pass".to_string()])
        .set_depth(1)
        .set_charter_context(worker_summary);
    let scoped: String = contract.render_scoped_prompt();
    assert!(scoped.contains("User Words: Keep it tight and deterministic"));
    assert!(scoped.contains("Done When:"));
    assert!(scoped.contains("Working-State Charter:"));
    assert_eq!(contract.get_depth(), 1);
    let short_report: HandoverReport =
        HandoverReport::from_raw_output_bounded("t-1", "w", "short ok", None);
    assert!(!short_report.get_truncated());
    assert!(short_report.try_get_transcript_ref().is_none());
    let huge_body: String = format!("START_{}_END", "中".repeat(HANDOVER_MAX_CHARS + 500));
    let mut bounded: HandoverReport =
        HandoverReport::from_raw_output_bounded("t-2", "w", &huge_body, Some("seg-1".to_string()));
    let _: &mut HandoverReport = bounded
        .set_input_tokens(1_200)
        .set_cached_tokens(800)
        .set_output_tokens(300)
        .set_request_count(3)
        .set_retry_count(1)
        .set_duration_ms(450);
    let clean: HandoverReport = bounded.sanitized();
    assert!(clean.get_truncated());
    assert!(clean.get_summary().chars().count() <= HANDOVER_SUMMARY_MAX_CHARS);
    assert!(clean.get_body().starts_with("START_"));
    assert!(clean.get_body().ends_with("_END"));
    assert!(clean.get_body().contains("transcript_ref"));
    assert_eq!(clean.try_get_transcript_ref(), Some("seg-1"));
    assert_eq!(clean.get_input_tokens(), 1_200);
    assert_eq!(clean.get_cached_tokens(), 800);
    assert_eq!(clean.get_output_tokens(), 300);
    assert_eq!(clean.get_request_count(), 3);
    assert_eq!(clean.get_retry_count(), 1);
    assert_eq!(clean.get_duration_ms(), 450);
    let b_on: CompactionWindowBudget = CompactionWindowBudget::compute(100_000, 64_000, true, 80);
    assert_eq!(b_on.get_output_reserve_tokens(), 25_000);
    assert_eq!(b_on.get_l_max_tokens(), 75_000);
    assert_eq!(b_on.get_soft_threshold_pct(), 80);
    assert_eq!(b_on.get_l_soft_tokens(), 60_000);
    assert_eq!(b_on.get_summary_budget_tokens(), 12_000);
    assert_eq!(b_on.occupancy_pct(60_000), 80);
    assert!(b_on.get_retrieval_enabled());
    let b_off: CompactionWindowBudget = CompactionWindowBudget::compute(100_000, 64_000, false, 80);
    assert_eq!(b_off.get_soft_threshold_pct(), 80);
    assert_eq!(b_off.get_l_soft_tokens(), 60_000);
    let b_cap: CompactionWindowBudget =
        CompactionWindowBudget::compute(1_000_000, 100_000, true, 0);
    assert_eq!(b_cap.get_soft_threshold_pct(), 90);
    assert_eq!(b_cap.get_l_max_tokens(), 900_000);
    assert_eq!(b_cap.get_summary_budget_tokens(), 25_000);
    let b_override: CompactionWindowBudget =
        CompactionWindowBudget::compute(100_000, 10_000, false, 50);
    assert_eq!(b_override.get_soft_threshold_pct(), 50);
    let b_explicit_75: CompactionWindowBudget =
        CompactionWindowBudget::compute(100_000, 64_000, true, 75);
    assert_eq!(b_explicit_75.get_soft_threshold_pct(), 75);
    assert_eq!(b_explicit_75.get_l_soft_tokens(), 56_250);
    assert_eq!(BudgetTier::Normal.display_label(), "Normal (<80%)");
    assert_eq!(
        BudgetTier::Normal.display_label_for_threshold(0),
        "Normal (<90%)"
    );
    assert_eq!(
        BudgetTier::Normal.display_label_for_threshold(65),
        "Normal (<65%)"
    );
    assert_eq!(
        BudgetTier::AggressiveFold.display_label_for_threshold(80),
        "Aggressive Fold (<80%)"
    );
    assert_eq!(
        BudgetTier::CompactRequired.display_label_for_threshold(80),
        "Compact Threshold (>=80%)"
    );
}

#[test]
fn coordination_metrics_merges_prefix_break_telemetry_without_altering_hit_rate() {
    let mut total: CoordinationMetrics = CoordinationMetrics::default();
    let mut turn_one: CoordinationMetrics = CoordinationMetrics::default();
    let _: &mut CoordinationMetrics = turn_one
        .set_cache_read_tokens(9_000)
        .set_total_prompt_tokens(10_000)
        .set_cache_prefix_breaks(1)
        .set_cache_wasted_miss_tokens(744)
        .set_cache_local_prefix_breaks(0);
    total.merge_turn_delta(&turn_one);
    let mut turn_two: CoordinationMetrics = CoordinationMetrics::default();
    let _: &mut CoordinationMetrics = turn_two
        .set_cache_read_tokens(1_000)
        .set_total_prompt_tokens(10_000)
        .set_cache_prefix_breaks(2)
        .set_cache_wasted_miss_tokens(3_000)
        .set_cache_local_prefix_breaks(1);
    total.merge_turn_delta(&turn_two);
    assert_eq!(total.get_cache_read_tokens(), 10_000);
    assert_eq!(total.get_total_prompt_tokens(), 20_000);
    assert_eq!(total.cache_hit_rate_pct(), 50);
    assert_eq!(total.get_cache_prefix_breaks(), 3);
    assert_eq!(total.get_cache_wasted_miss_tokens(), 3_744);
    assert_eq!(total.get_cache_local_prefix_breaks(), 1);
}
