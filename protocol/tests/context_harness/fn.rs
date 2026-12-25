use super::*;

#[test]
fn session_event_log_preserves_raw_history_across_surface_projections_and_jsonl() {
    let mut log: SessionEventLog = SessionEventLog::new("sess-1".to_string());
    let seq_u1: u64 = log.append(
        100,
        SessionEventKind::UserMessage {
            content: "Inspect build failure".to_string(),
        },
    );
    let mut tc: LlmToolCall = LlmToolCall::new(
        "call-1".to_string(),
        "read_file".to_string(),
        "{\"path\":\"src/lib.rs\"}".to_string(),
    );
    let _: &mut LlmToolCall = tc.set_thought_signature("sig-1".to_string());
    let seq_a1: u64 = log.append(
        101,
        SessionEventKind::AssistantMessage {
            content: "Reading file".to_string(),
            reasoning_content: "check lib".to_string(),
            tool_calls: vec![tc],
        },
    );
    let huge_tool: String = format!(
        "{}{}{}",
        "H".repeat(5000),
        "M".repeat(4000),
        "T".repeat(1500)
    );
    let seq_t1: u64 = log.append(
        102,
        SessionEventKind::ToolResult {
            tool_call_id: "call-1".to_string(),
            tool_name: "read_file".to_string(),
            content: huge_tool.clone(),
            is_error: false,
        },
    );
    let _seq_rem: u64 = log.append(
        103,
        SessionEventKind::SystemReminder {
            content: "Loaded nested AGENTS.md".to_string(),
            source: "sub/AGENTS.md".to_string(),
        },
    );
    let _seq_todo: u64 = log.append(
        104,
        SessionEventKind::TodoWrite {
            items: vec![
                HarnessTodoItem::new("Audit runtime".to_string(), HarnessTodoStatus::Completed),
                HarnessTodoItem::new("Build harness".to_string(), HarnessTodoStatus::InProgress),
            ],
        },
    );
    let _seq_rep: u64 = log.append(
        105,
        SessionEventKind::SubagentReport {
            agent_id: "worker-1".to_string(),
            mode: SubagentMode::Spawn,
            status: SubagentReportStatus::Completed,
            summary: "Found 3 compactors".to_string(),
            artifacts: vec!["runtime/src/llm/fn.rs".to_string()],
        },
    );
    let _seq_rep_fork: u64 = log.append(
        106,
        SessionEventKind::SubagentReport {
            agent_id: "worker-2".to_string(),
            mode: SubagentMode::Fork,
            status: SubagentReportStatus::Blocked,
            summary: "Need approval".to_string(),
            artifacts: Vec::new(),
        },
    );
    let _seq_rep_fail: u64 = log.append(
        107,
        SessionEventKind::SubagentReport {
            agent_id: "worker-3".to_string(),
            mode: SubagentMode::Spawn,
            status: SubagentReportStatus::Failed,
            summary: "Timeout".to_string(),
            artifacts: Vec::new(),
        },
    );
    let pruner_cfg: ToolResultPrunerConfig = ToolResultPrunerConfig::default();
    let pruned: String = pruner_cfg
        .prune_middle(&huge_tool)
        .expect("oversized tool pruned");
    assert!(pruned.contains(HARNESS_PRUNE_MIDDLE_PLACEHOLDER));
    assert!(pruned.starts_with("HHHH"));
    assert!(pruned.ends_with("TTTT"));
    assert!(pruner_cfg.prune_middle("short output").is_none());
    let tiny_cfg: ToolResultPrunerConfig =
        ToolResultPrunerConfig::new(10, 8, 8, HARNESS_PRUNE_MIDDLE_PLACEHOLDER.to_string());
    assert!(tiny_cfg.prune_middle(&"x".repeat(20)).is_none());
    let _: u64 = log.append_surface_replace(
        108,
        (seq_t1, seq_t1),
        vec![seq_t1],
        (
            LlmMessageRole::Tool,
            pruned.clone(),
            "call-1".to_string(),
            "read_file".to_string(),
        ),
    );
    let surface_after_prune: Vec<LlmChatMessage> = log.project_llm_messages();
    assert_eq!(surface_after_prune[2].get_content(), &pruned);
    assert_eq!(surface_after_prune[2].get_tool_call_id(), "call-1");
    assert!(matches!(
        log.get_events()[2].get_kind(),
        SessionEventKind::ToolResult { content, .. } if content == &huge_tool
    ));
    let _: u64 = log.append_surface_replace(
        109,
        (seq_u1, seq_a1),
        vec![seq_u1, seq_a1],
        (
            LlmMessageRole::User,
            "<compacted-summary>merged</compacted-summary>".to_string(),
            String::new(),
            String::new(),
        ),
    );
    let _: u64 = log.append_surface_replace(
        110,
        (999, 1000),
        vec![999],
        (
            LlmMessageRole::User,
            "trailing overlay".to_string(),
            String::new(),
            String::new(),
        ),
    );
    let surface_after_compact: Vec<ProjectedSurfaceMessage> = log.project_surface();
    assert!(surface_after_compact[0].get_is_projected());
    assert_eq!(log.latest_todos().len(), 2);
    let empty_log: SessionEventLog = SessionEventLog::default();
    assert!(empty_log.latest_todos().is_empty());
    let jsonl: String = log.encode_jsonl().expect("encode jsonl");
    let decoded: SessionEventLog =
        SessionEventLog::decode_jsonl("sess-1".to_string(), &format!("{jsonl}\n\n"))
            .expect("decode jsonl");
    assert_eq!(decoded, log);
    assert!(SessionEventLog::decode_jsonl("bad".to_string(), "{not-json").is_err());
    let mut zero_seq_log: SessionEventLog = SessionEventLog::default();
    assert_eq!(
        zero_seq_log.append(
            1,
            SessionEventKind::UserMessage {
                content: "hi".to_string(),
            }
        ),
        1
    );
}

#[test]
fn compaction_policy_summary_validator_todo_rules_and_token_estimates_work() {
    assert_eq!(SessionEventLog::estimate_text_tokens(""), 0);
    assert_eq!(SessionEventLog::estimate_text_tokens("abcd"), 1);
    assert_eq!(SessionEventLog::estimate_text_tokens("abcde"), 2);
    let mut msg: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::Assistant, "hello world".to_string());
    let _: &mut LlmChatMessage = msg
        .set_reasoning_content("think".to_string())
        .set_tool_calls(vec![LlmToolCall::new(
            "c1".to_string(),
            "todo_write".to_string(),
            "{}".to_string(),
        )]);
    assert!(SessionEventLog::estimate_messages_tokens(&[msg]) > 4);
    let wrapped: String = SessionEventLog::wrap_reminder("rule text");
    assert_eq!(SessionEventLog::wrap_reminder(&wrapped), wrapped);
    let mut policy: CompactionPolicy = CompactionPolicy::default();
    let _: Option<ModelCompactionPolicy> = policy.model_overrides.insert(
        "deepseek".to_string(),
        ModelCompactionPolicy::new(0.75, 0.20),
    );
    assert_eq!(policy.resolve_for_model("deepseek-chat"), (0.75, 0.20));
    assert_eq!(policy.resolve_for_model("claude-sonnet"), (0.90, 0.10));
    assert_eq!(
        policy.token_budgets("deepseek-chat", 100_000),
        (75_000, 20_000)
    );
    let mut valid_summary: String = String::from("<compacted-summary>\n");
    for heading in HARNESS_COMPACT_REQUIRED_SECTIONS.iter() {
        valid_summary.push_str(heading);
        valid_summary.push_str("\n(none)\n");
    }
    valid_summary.push_str("</compacted-summary>");
    assert!(CompactionPolicy::validate_summary(&valid_summary).is_ok());
    assert!(CompactionPolicy::validate_summary("no tags").is_err());
    assert!(CompactionPolicy::validate_summary("<compacted-summary>missing close").is_err());
    assert!(CompactionPolicy::validate_summary("</compacted-summary><compacted-summary>").is_err());
    assert!(
        CompactionPolicy::validate_summary(
            "<compacted-summary>## Primary Request and Intent</compacted-summary>"
        )
        .is_err()
    );
    let two_active: Vec<HarnessTodoItem> = vec![
        HarnessTodoItem::new("Task A".to_string(), HarnessTodoStatus::InProgress),
        HarnessTodoItem::new("Task B".to_string(), HarnessTodoStatus::InProgress),
    ];
    assert!(
        TodoWriteConfig::new(false)
            .validate_items(&two_active)
            .is_err()
    );
    assert!(
        TodoWriteConfig::new(true)
            .validate_items(&two_active)
            .is_ok()
    );
    let empty_item: Vec<HarnessTodoItem> = vec![HarnessTodoItem::new(
        "   ".to_string(),
        HarnessTodoStatus::Pending,
    )];
    assert!(
        TodoWriteConfig::new(true)
            .validate_items(&empty_item)
            .is_err()
    );
    assert_eq!(
        HarnessTodoStatus::parse_wire("pending"),
        Some(HarnessTodoStatus::Pending)
    );
    assert_eq!(
        HarnessTodoStatus::parse_wire("in_progress"),
        Some(HarnessTodoStatus::InProgress)
    );
    assert_eq!(
        HarnessTodoStatus::parse_wire("completed"),
        Some(HarnessTodoStatus::Completed)
    );
    assert_eq!(HarnessTodoStatus::parse_wire("unknown"), None);
}

#[test]
fn dual_watermark_verbatim_archive_working_ledger_and_pyramid_brief() {
    let policy: CompactionPolicy = CompactionPolicy::default();
    assert_eq!(
        policy.evaluate_watermark("gpt-5", 100_000, 50_000),
        CompactionWatermark::Normal
    );
    assert_eq!(
        policy.evaluate_watermark("gpt-5", 100_000, 60_000),
        CompactionWatermark::SoftBackground
    );
    assert_eq!(
        policy.evaluate_watermark("gpt-5", 100_000, 95_000),
        CompactionWatermark::HardOverflow
    );
    let mut log: SessionEventLog = SessionEventLog::new("bunny-archive".to_string());
    let s1: u64 = log.append(
        10,
        SessionEventKind::UserMessage {
            content: "Let us use SQLiteWAL for offline thread storage.".to_string(),
        },
    );
    let s2: u64 = log.append(
        20,
        SessionEventKind::UserMessage {
            content: "Wait, cancel SQLiteWAL and use append-only JSONL snapshots instead."
                .to_string(),
        },
    );
    let _: u64 = log.append(
        30,
        SessionEventKind::AssistantMessage {
            content: "Confirmed: switched to JSONL snapshots.".to_string(),
            reasoning_content: String::new(),
            tool_calls: Vec::new(),
        },
    );
    let _: u64 = log.append_surface_replace(
        40,
        (s1, s2),
        vec![s1, s2],
        (
            LlmMessageRole::User,
            "<compacted-summary>short</compacted-summary>".to_string(),
            String::new(),
            String::new(),
        ),
    );
    let hits: Vec<VerbatimArchiveHit> = log.scan_verbatim_archive("SQLiteWAL", 2, 1);
    assert!(!hits.is_empty());
    let has_override_in_window: bool = hits[0]
        .get_window_snippets()
        .iter()
        .any(|(_, _, text): &(u64, String, String)| text.contains("JSONL snapshots"));
    assert!(has_override_in_window);
    assert!(log.scan_verbatim_archive("the and", 2, 1).is_empty());
    let reminder: String = log
        .format_verbatim_clues_reminder("SQLiteWAL", 2, 1)
        .expect("verbatim reminder");
    assert!(reminder.contains("<system-reminder>"));
    assert!(reminder.contains("JSONL snapshots"));
    assert!(
        log.format_verbatim_clues_reminder("zzz_missing", 2, 1)
            .is_none()
    );
    let mut ledger: WorkingStateLedger = WorkingStateLedger::default();
    assert!(ledger.record_constraint("", "   ", 1).is_none());
    let g_rule: u64 = ledger
        .record_constraint("", "Never force-push master.", 10)
        .expect("global rule");
    let a_rule: u64 = ledger
        .record_constraint("matter-a", "Use strict Rust 2024 formatting.", 20)
        .expect("matter-a rule");
    let _: Option<u64> = ledger.record_constraint("matter-b", "Matter B isolated rule.", 25);
    let q_id: u64 = ledger
        .record_question("matter-a", "Should v0.10.0 enable desktop autoupdate?", 30)
        .expect("question");
    for idx in 0..8usize {
        let _: Option<u64> = ledger.record_constraint(
            "matter-a",
            &format!("Additional long hard rule constraint number {idx} for matter-a."),
            40 + idx as u64,
        );
    }
    let block: String = ledger
        .format_budgeted_block("matter-a", 420)
        .expect("budgeted ledger block");
    assert!(block.contains("Hard Constraints (70% Reserved)"));
    assert!(block.contains("Pending Questions (30% Reserved)"));
    assert!(block.contains("autoupdate"));
    assert!(!block.contains("Matter B isolated rule"));
    assert!(ledger.resolve_entry(q_id));
    assert!(!ledger.resolve_entry(999_999));
    assert!(ledger.resolve_entry(g_rule));
    assert!(ledger.resolve_entry(a_rule));
    let long_body: String = format!("{}\n\nSecond paragraph details.", "a".repeat(600));
    let brief: String = SubagentReportPayload::format_pyramid_brief("Build Passed", &long_body, 0);
    assert!(brief.chars().count() <= HARNESS_PYRAMID_MAX_CHARS);
    assert!(brief.starts_with("Build Passed"));
    assert!(brief.ends_with("..."));
    let short_brief: String =
        SubagentReportPayload::format_pyramid_brief("", "Single concise line.", 120);
    assert_eq!(short_brief, "Single concise line.");
}
