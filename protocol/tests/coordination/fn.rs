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
    assert!(estimate_coordination_tokens(&anchor) <= DEFAULT_MISSION_ANCHOR_MAX_TOKENS as u64);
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
        parse_agent_command("/charter pin constraint Zero Mutex"),
        Ok(AgentCommand::Charter(Some(
            "pin constraint Zero Mutex".to_string()
        )))
    );
    assert_eq!(
        parse_agent_command("/coord status"),
        Ok(AgentCommand::Charter(Some("status".to_string())))
    );
    assert_eq!(
        AgentCoordinationRole::from_role_and_permission("Builder", PermissionMode::PlanReadOnly),
        AgentCoordinationRole::PlanReadOnly
    );
    assert!(AgentCoordinationRole::Researcher.is_read_only());
    assert!(!AgentCoordinationRole::Builder.is_read_only());
}
