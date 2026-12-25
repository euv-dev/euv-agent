use super::*;

#[test]
fn agent_instructions_preload_dedups_trims_outermost_and_discovers_nested_rules() {
    let root: PathBuf = make_temp_dir("dsh_instructions");
    let home: PathBuf = root.join("home");
    let repo: PathBuf = root.join("repo");
    let sub: PathBuf = repo.join("crates").join("worker");
    let deep: PathBuf = sub.join("nested");
    let _: Result<(), io::Error> = fs::create_dir_all(&home);
    let _: Result<(), io::Error> = fs::create_dir_all(repo.join(".git"));
    let _: Result<(), io::Error> = fs::create_dir_all(&deep);
    let _: Result<(), io::Error> = fs::write(home.join("AGENTS.md"), "Global rule ".repeat(40));
    let _: Result<(), io::Error> = fs::write(repo.join("AGENTS.md"), "  Shared root rule  \n");
    let _: Result<(), io::Error> = fs::write(repo.join("CLAUDE.md"), "Shared root rule");
    let _: Result<(), io::Error> = fs::write(sub.join("AGENTS.local.md"), "Local worker rule");
    let mut engine: AgentInstructionsEngine =
        AgentInstructionsEngine::new(repo.clone(), 400, Some(home.clone()));
    let loaded: Vec<LoadedInstructionFile> = engine.preload(&sub);
    assert_eq!(loaded.len(), 2);
    assert!(
        loaded
            .iter()
            .any(|f: &LoadedInstructionFile| f.get_content() == "Shared root rule")
    );
    assert!(
        loaded
            .iter()
            .any(|f: &LoadedInstructionFile| f.get_content() == "Local worker rule")
    );
    let formatted: String = AgentInstructionsEngine::format_preload_block(&loaded);
    assert!(formatted.contains("Local worker rule"));
    assert!(AgentInstructionsEngine::format_preload_block(&[]).is_empty());
    let shell_deltas: Vec<InstructionDelta> =
        engine.on_file_tool_completed("run_command", &deep.join("lib.rs"));
    assert!(shell_deltas.is_empty());
    let nested_rule_path: PathBuf = deep.join("AGENTS.md");
    let _: Result<(), io::Error> = fs::write(&nested_rule_path, "Nested deep rule");
    let add_deltas: Vec<InstructionDelta> =
        engine.on_file_tool_completed("read_file", &deep.join("lib.rs"));
    assert_eq!(add_deltas.len(), 1);
    assert_eq!(add_deltas[0].get_kind(), InstructionDeltaKind::Added);
    assert!(
        AgentInstructionsEngine::format_delta_reminder(&add_deltas[0])
            .contains("<system-reminder>")
    );
    let _: Result<(), io::Error> = fs::write(&nested_rule_path, "Nested deep rule v2");
    let upd_deltas: Vec<InstructionDelta> =
        engine.on_file_tool_completed("edit_file", &deep.join("lib.rs"));
    assert_eq!(upd_deltas.len(), 1);
    assert_eq!(upd_deltas[0].get_kind(), InstructionDeltaKind::Updated);
    assert!(
        AgentInstructionsEngine::format_delta_reminder(&upd_deltas[0])
            .contains(HARNESS_INSTR_UPDATED_PREFIX)
    );
    let _: Result<(), io::Error> = fs::remove_file(&nested_rule_path);
    let rem_deltas: Vec<InstructionDelta> =
        engine.on_file_tool_completed("write_file", &deep.join("lib.rs"));
    assert_eq!(rem_deltas.len(), 1);
    assert_eq!(rem_deltas[0].get_kind(), InstructionDeltaKind::Removed);
    assert!(
        AgentInstructionsEngine::format_delta_reminder(&rem_deltas[0])
            .contains(HARNESS_INSTR_REMOVED_PREFIX)
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn pressure_pruner_recovers_without_llm_and_compactor_replays_prefix_with_atomic_split() {
    let mut log: SessionEventLog = SessionEventLog::new("s-compact".to_string());
    let _: u64 = log.append(
        1,
        SessionEventKind::UserMessage {
            content: "Fix parser bug".to_string(),
        },
    );
    let _: u64 = log.append(
        2,
        SessionEventKind::AssistantMessage {
            content: "Reading log".to_string(),
            reasoning_content: String::new(),
            tool_calls: vec![LlmToolCall::new(
                "tc-1".to_string(),
                "read_file".to_string(),
                "{\"path\":\"a.log\"}".to_string(),
            )],
        },
    );
    let huge_output: String = format!(
        "{}{}{}",
        "A".repeat(6000),
        "B".repeat(12000),
        "C".repeat(2000)
    );
    let _: u64 = log.append(
        3,
        SessionEventKind::ToolResult {
            tool_call_id: "tc-1".to_string(),
            tool_name: "read_file".to_string(),
            content: huge_output.clone(),
            is_error: true,
        },
    );
    let _: u64 = log.append(
        4,
        SessionEventKind::UserMessage {
            content: "Now summarize".to_string(),
        },
    );
    let pruner_cfg: ToolResultPrunerConfig = ToolResultPrunerConfig::default();
    let policy: CompactionPolicy = CompactionPolicy::default();
    let low_pressure: ToolResultPruneOutcome = ToolResultPruner::prune_under_pressure(
        &mut log,
        &pruner_cfg,
        &policy,
        ("deepseek-chat", 100_000, 100, 10, false),
    );
    assert_eq!(low_pressure.get_pruned_count(), 0);
    assert!(low_pressure.get_recovered_without_llm());
    let high_pressure: ToolResultPruneOutcome = ToolResultPruner::prune_under_pressure(
        &mut log,
        &pruner_cfg,
        &policy,
        ("deepseek-chat", 4_000, 100, 11, false),
    );
    assert_eq!(high_pressure.get_pruned_count(), 1);
    assert!(high_pressure.get_saved_tokens() > 1000);
    assert!(high_pressure.get_recovered_without_llm());
    assert!(matches!(
        log.get_events()[2].get_kind(),
        SessionEventKind::ToolResult { content, .. } if content == &huge_output
    ));
    let sys: Vec<LlmChatMessage> = vec![LlmChatMessage::new(
        LlmMessageRole::System,
        "System prefix".to_string(),
    )];
    let below_compact: bool = ContextCompactor::compact_log_with(
        &mut log,
        &sys,
        &policy,
        ("deepseek-chat", 100_000, 12, false),
        |_: &[LlmChatMessage]| Ok(String::new()),
    )
    .expect("below threshold ok");
    assert!(!below_compact);
    let mut attempts: usize = 0;
    let mut saw_prefix_replay: bool = false;
    let compacted: bool = ContextCompactor::compact_log_with(
        &mut log,
        &sys,
        &policy,
        ("deepseek-chat", 1_300, 13, false),
        |req_msgs: &[LlmChatMessage]| {
            attempts += 1;
            if req_msgs.first().map(LlmChatMessage::get_content)
                == Some(&"System prefix".to_string())
                && req_msgs.len() >= 3
            {
                saw_prefix_replay = true;
            }
            if attempts == 1 {
                Ok("invalid summary without tags".to_string())
            } else {
                let mut out: String = String::from("<compacted-summary>\n");
                for h in HARNESS_COMPACT_REQUIRED_SECTIONS.iter() {
                    out.push_str(h);
                    out.push_str("\n(none)\n");
                }
                out.push_str("</compacted-summary>");
                Ok(out)
            }
        },
    )
    .expect("compact succeeded on retry");
    assert!(compacted);
    assert_eq!(attempts, 2);
    assert!(saw_prefix_replay);
    let fallback_compacted: bool = ContextCompactor::compact_log_with(
        &mut log,
        &sys,
        &policy,
        ("deepseek-chat", 200, 14, true),
        |_: &[LlmChatMessage]| Err("offline".to_string()),
    )
    .expect("fallback compaction ok");
    assert!(fallback_compacted);
    let surface_after: Vec<LlmChatMessage> = log.project_llm_messages();
    assert!(
        surface_after
            .iter()
            .any(|m: &LlmChatMessage| m.get_content().contains(HARNESS_COMPACTED_SUMMARY_OPEN))
    );
}

#[test]
fn todo_write_engine_and_subagent_spawn_fork_report_isolation_work() {
    let mut parent_log: SessionEventLog = SessionEventLog::new("parent".to_string());
    let _: u64 = parent_log.append(
        1,
        SessionEventKind::UserMessage {
            content: "Audit repository".to_string(),
        },
    );
    let _: u64 = parent_log.append(
        2,
        SessionEventKind::AssistantMessage {
            content: "Checking files".to_string(),
            reasoning_content: String::new(),
            tool_calls: vec![LlmToolCall::new(
                "c9".to_string(),
                "read_file".to_string(),
                "{}".to_string(),
            )],
        },
    );
    let ok_receipt: String = TodoWriteEngine::execute_json(
        &mut parent_log,
        r#"{"todos":[{"content":"Step 1","status":"in_progress"},{"content":"Step 2","status":"pending"}]}"#,
        TodoWriteConfig::new(false),
        3,
    )
    .expect("single active todo succeeds");
    assert!(ok_receipt.contains("\"count\":2"));
    assert!(
        TodoWriteEngine::execute_json(
            &mut parent_log,
            r#"{"todos":[{"content":"A","status":"in_progress"},{"content":"B","status":"in_progress"}]}"#,
            TodoWriteConfig::new(false),
            4,
        )
        .is_err()
    );
    assert!(
        TodoWriteEngine::execute_json(&mut parent_log, "not-json", TodoWriteConfig::new(true), 5,)
            .is_err()
    );
    let spawn_hist: Vec<LlmChatMessage> = SubagentIsolationEngine::prepare_initial_history(
        SubagentMode::Spawn,
        &parent_log,
        "Explore docs",
    );
    assert_eq!(spawn_hist.len(), 1);
    assert_eq!(spawn_hist[0].get_content(), "Explore docs");
    let fork_hist: Vec<LlmChatMessage> = SubagentIsolationEngine::prepare_initial_history(
        SubagentMode::Fork,
        &parent_log,
        "Continue from parent",
    );
    assert_eq!(fork_hist.len(), 2);
    assert_eq!(fork_hist[0].get_content(), "Audit repository");
    assert_eq!(fork_hist[1].get_content(), "Continue from parent");
    let report: SubagentReportPayload = SubagentIsolationEngine::record_report(
        &mut parent_log,
        "sub-1",
        SubagentMode::Spawn,
        r#"{"status":"completed","summary":"Found 3 hotspots","artifacts":["src/lib.rs"]}"#,
        6,
    )
    .expect("record subagent report");
    assert_eq!(report.get_status(), SubagentReportStatus::Completed);
    assert!(
        SubagentIsolationEngine::record_report(
            &mut parent_log,
            "sub-2",
            SubagentMode::Fork,
            r#"{"status":"blocked","summary":""}"#,
            7,
        )
        .is_err()
    );
    let mut ledger: WorkingStateLedger = WorkingStateLedger::default();
    let _: Option<u64> = ledger.record_constraint("matter-1", "Keep API backward compatible.", 10);
    let _: Option<u64> = ledger.record_question("matter-1", "Target release tag?", 11);
    assert!(
        SubagentIsolationEngine::prepare_verbatim_delegation_history(
            1,
            SubagentMode::Spawn,
            &parent_log,
            "Original user prompt",
            Some(&ledger),
            "matter-1",
            "Implement module",
        )
        .is_err()
    );
    let delegated: Vec<LlmChatMessage> =
        SubagentIsolationEngine::prepare_verbatim_delegation_history(
            0,
            SubagentMode::Spawn,
            &parent_log,
            "Fix scroll bounds strictly inside dropdown rect",
            Some(&ledger),
            "matter-1",
            "Update scroll chain target",
        )
        .expect("root depth-0 delegation succeeds");
    assert_eq!(delegated.len(), 1);
    let del_text: &str = delegated[0].get_content().as_str();
    assert!(del_text.contains("[Verbatim User Request]"));
    assert!(del_text.contains("Fix scroll bounds strictly inside dropdown rect"));
    assert!(del_text.contains("Keep API backward compatible."));
    assert!(del_text.contains("[Delegated Objective]"));
    let pre_dir: PathBuf = env::temp_dir().join("euv_bunny_precheck_test");
    let _: Result<(), io::Error> = fs::remove_dir_all(&pre_dir);
    fs::create_dir_all(&pre_dir).expect("create precheck temp dir");
    let good_art: PathBuf = pre_dir.join("out.txt");
    let empty_art: PathBuf = pre_dir.join("empty.txt");
    fs::write(&good_art, "verified content").expect("write good artifact");
    fs::write(&empty_art, "").expect("write empty artifact");
    let ok_check: DeliveryPreCheckOutcome = DeliveryPreCheck::verify_deliverable(
        "Implemented scroll containment cleanly.",
        &["out.txt".to_string()],
        Some(&pre_dir),
    );
    assert!(ok_check.get_passed());
    assert!(!ok_check.get_needs_hot_cache_continuation());
    assert_eq!(
        ok_check.get_recommended_level(),
        OutboxDeliveryLevel::L2Interrupt
    );
    let bad_check: DeliveryPreCheckOutcome = DeliveryPreCheck::verify_deliverable(
        "TODO: finish wiring\n```rust\nfn half_written()",
        &["empty.txt".to_string(), "missing.rs".to_string()],
        Some(&pre_dir),
    );
    assert!(!bad_check.get_passed());
    assert!(bad_check.get_needs_hot_cache_continuation());
    assert_eq!(
        bad_check.get_recommended_level(),
        OutboxDeliveryLevel::L0Silent
    );
    assert!(bad_check.get_issues().len() >= 4);
    let empty_check: DeliveryPreCheckOutcome =
        DeliveryPreCheck::verify_deliverable("  ", &[], None);
    assert!(!empty_check.get_passed());
    assert!(!AttentionGatePolicy::should_run_background_patrol(
        false, 0.85
    ));
    assert!(!AttentionGatePolicy::should_run_background_patrol(
        true, 0.19
    ));
    assert!(!AttentionGatePolicy::should_run_background_patrol(
        true,
        f32::NAN
    ));
    assert!(AttentionGatePolicy::should_run_background_patrol(
        true, 0.20
    ));
    let _: Result<(), io::Error> = fs::remove_dir_all(&pre_dir);
}
