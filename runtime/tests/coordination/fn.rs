use super::*;

#[test]
fn charter_survives_compaction_and_anchors_recency_with_static_system_prefix() {
    let mut charter: TaskCharter =
        TaskCharter::new("Ship societal coordination engine".to_string());
    assert!(charter.pin_constraint("Zero std::sync::Mutex"));
    assert!(charter.upsert_milestone(
        "m-1",
        "Add protocol models",
        MilestoneStatus::Done,
        "main",
        "33 tests pass"
    ));
    assert!(charter.upsert_milestone(
        "m-2",
        "Wire observation folding",
        MilestoneStatus::InProgress,
        "main",
        ""
    ));
    assert!(charter.record_decision("Keep system prompt prefix static"));
    assert!(charter.upsert_fact("wire.apis", "4 wire APIs", "main"));
    let sys_msg: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::System, "Static persona rules".to_string());
    let mut msgs: Vec<LlmChatMessage> = vec![sys_msg.clone()];
    for idx in 0..10 {
        msgs.push(LlmChatMessage::new(
            LlmMessageRole::User,
            format!("Turn {idx}: {}", "context ".repeat(40)),
        ));
        msgs.push(LlmChatMessage::new(
            LlmMessageRole::Assistant,
            format!("Response {idx}: {}", "analysis ".repeat(40)),
        ));
    }
    let (compacted, saved_tokens): (Vec<LlmChatMessage>, u64) =
        compact_llm_messages_with_charter(&msgs, &mut charter, 4);
    assert!(saved_tokens > 0);
    assert_eq!(charter.get_compaction_count(), 1);
    assert_eq!(compacted[0], sys_msg);
    let summary_body: &str = compacted[1].get_content().as_str();
    assert!(summary_body.contains("Ship societal coordination engine"));
    assert!(summary_body.contains("Zero std::sync::Mutex"));
    assert!(summary_body.contains("Wire observation folding"));
    assert!(summary_body.contains("Keep system prompt prefix static"));
    assert!(summary_body.contains("wire.apis"));
    let anchored: Vec<LlmChatMessage> = inject_recency_mission_anchor(&compacted, &charter, 1);
    assert_eq!(anchored[0], sys_msg);
    let last_msg: &LlmChatMessage = anchored.last().expect("anchored message");
    assert!(last_msg.get_content().contains(MISSION_ANCHOR_OPEN_TAG));
    assert!(last_msg.get_content().contains(MISSION_ANCHOR_CLOSE_TAG));
    assert!(last_msg.get_content().contains("Zero std::sync::Mutex"));
    let mut assistant_tc: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::Assistant, String::new());
    assistant_tc.set_tool_calls(vec![LlmToolCall::new(
        "call_anchor_1".to_string(),
        TOOL_READ_FILE.to_string(),
        r#"{"path":"Cargo.toml"}"#.to_string(),
    )]);
    let mut tool_reply: LlmChatMessage =
        LlmChatMessage::new(LlmMessageRole::Tool, r#"{"ok":true}"#.to_string());
    tool_reply.set_tool_call_id("call_anchor_1".to_string());
    tool_reply.set_tool_name(TOOL_READ_FILE.to_string());
    let tool_convo: Vec<LlmChatMessage> = vec![
        sys_msg.clone(),
        LlmChatMessage::new(LlmMessageRole::User, "Read Cargo.toml".to_string()),
        assistant_tc,
        tool_reply,
    ];
    let after_tool: Vec<LlmChatMessage> = inject_recency_mission_anchor(&tool_convo, &charter, 1);
    assert_eq!(after_tool.len(), tool_convo.len());
    assert_eq!(
        after_tool.last().expect("trailing tool").get_role(),
        LlmMessageRole::Tool
    );
    let embedded_tool_json: Value =
        from_str(after_tool.last().expect("trailing tool").get_content()).expect("valid json");
    assert_eq!(
        embedded_tool_json
            .get("ok")
            .and_then(|v: &Value| v.as_bool()),
        Some(true)
    );
    assert!(
        embedded_tool_json
            .get(JKEY_MISSION_ANCHOR)
            .and_then(|v: &Value| v.as_str())
            .is_some_and(|s: &str| s.contains(MISSION_ANCHOR_OPEN_TAG)
                && s.contains("Zero std::sync::Mutex"))
    );
    let anth_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "anth".to_string(),
        "Anth".to_string(),
        ProviderWireApi::AnthropicMessages,
        "https://api.anthropic.com".to_string(),
        "sk-ant".to_string(),
        "claude-sonnet".to_string(),
    );
    let (_, anth_body): (String, Value) = ProviderStepResponse::build_provider_request_payload(
        &anth_profile,
        &after_tool,
        &[],
        false,
    );
    let anth_sys_blocks: &Vec<Value> = anth_body
        .get(JKEY_SYSTEM)
        .and_then(|v: &Value| v.as_array())
        .expect("anthropic system text block array");
    assert_eq!(anth_sys_blocks.len(), 1);
    assert_eq!(
        anth_sys_blocks[0]
            .get(JKEY_TEXT)
            .and_then(|v: &Value| v.as_str()),
        Some("Static persona rules")
    );
    assert_eq!(
        anth_sys_blocks[0]
            .pointer("/cache_control/type")
            .and_then(|v: &Value| v.as_str()),
        Some(JVAL_EPHEMERAL)
    );
    let anth_msgs: &Vec<Value> = anth_body
        .get(JKEY_MESSAGES)
        .and_then(|v: &Value| v.as_array())
        .expect("anthropic messages");
    assert_eq!(anth_msgs.len(), 3);
    let last_anth_content: &Vec<Value> = anth_msgs[2]
        .get(JKEY_CONTENT)
        .and_then(|v: &Value| v.as_array())
        .expect("tool result content blocks");
    assert_eq!(last_anth_content.len(), 1);
    assert_eq!(
        last_anth_content[0]
            .get(JKEY_TYPE)
            .and_then(|v: &Value| v.as_str()),
        Some(JVAL_TOOL_RESULT)
    );
    let gem_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "gem".to_string(),
        "Gem".to_string(),
        ProviderWireApi::GeminiGenerateContent,
        "https://generativelanguage.googleapis.com".to_string(),
        "gk".to_string(),
        "gemini-2.5-pro".to_string(),
    );
    let (_, gem_body): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&gem_profile, &after_tool, &[], false);
    let gem_contents: &Vec<Value> = gem_body
        .get(JKEY_CONTENTS)
        .and_then(|v: &Value| v.as_array())
        .expect("gemini contents");
    assert_eq!(gem_contents.len(), 3);
    let last_gem_parts: &Vec<Value> = gem_contents[2]
        .get(JKEY_PARTS)
        .and_then(|v: &Value| v.as_array())
        .expect("gemini functionResponse parts");
    assert_eq!(last_gem_parts.len(), 1);
    assert!(
        last_gem_parts[0]
            .pointer("/functionResponse/response/_mission_anchor")
            .and_then(|v: &Value| v.as_str())
            .is_some_and(|s: &str| s.contains(MISSION_ANCHOR_OPEN_TAG))
    );
    let simple_charter: TaskCharter = TaskCharter::new("Fix typo".to_string());
    assert!(!should_inject_mission_anchor(&simple_charter, 0));
    assert!(!should_inject_mission_anchor(&simple_charter, 1));
    assert!(!should_inject_mission_anchor(&simple_charter, 2));
    assert!(should_inject_mission_anchor(&simple_charter, 3));
}

#[test]
fn dynamic_tool_filtering_saves_over_30_pct_sorts_deterministically_and_enforces_roles() {
    let all_tools: Vec<Value> = build_agent_tool_schemas_with_coordination(&[]);
    let full_tokens: u64 = estimate_tool_schemas_tokens(&all_tools);
    let read_only_out: ToolFilterOutcome = filter_tools_for_turn(
        &all_tools,
        AgentCoordinationRole::Researcher,
        "Inspect the protocol module and explain how tasks are modeled",
        &[],
        &[],
    );
    assert!(read_only_out.get_saved_schema_tokens() * 100 >= full_tokens * 30);
    let emitted_names: Vec<String> = read_only_out
        .get_tools()
        .iter()
        .filter_map(|v: &Value| {
            v.pointer(JPTR_FUNCTION_NAME)
                .and_then(|n: &Value| n.as_str())
                .map(str::to_string)
        })
        .collect();
    let mut sorted_names: Vec<String> = emitted_names.clone();
    sorted_names.sort();
    assert_eq!(emitted_names, sorted_names);
    assert!(emitted_names.iter().any(|n: &String| n == TOOL_READ_FILE));
    assert!(
        emitted_names
            .iter()
            .any(|n: &String| n == TOOL_UPDATE_TASK_CHARTER)
    );
    assert!(
        emitted_names
            .iter()
            .any(|n: &String| n == TOOL_EXPAND_TOOLSET)
    );
    assert!(!emitted_names.iter().any(|n: &String| n == TOOL_WRITE_FILE));
    assert!(!emitted_names.iter().any(|n: &String| n == TOOL_EDIT_FILE));
    assert!(!emitted_names.iter().any(|n: &String| n == TOOL_RUN_COMMAND));
    let mut expanded: Vec<ToolDomain> = Vec::new();
    let denied_args: Value =
        from_str(r#"{"domains":"shell,workspace_write,analytics"}"#).expect("json");
    let denied_json: String = execute_expand_toolset_tool(
        AgentCoordinationRole::PlanReadOnly,
        &denied_args,
        &mut expanded,
    );
    assert!(denied_json.contains("analytics"));
    assert!(expanded.contains(&ToolDomain::Analytics));
    assert!(!expanded.contains(&ToolDomain::Shell));
    assert!(!expanded.contains(&ToolDomain::WorkspaceWrite));
    let mut builder_expanded: Vec<ToolDomain> = Vec::new();
    let unlock_args: Value = from_str(r#"{"domains":"schedule,voice"}"#).expect("json");
    let unlocked_json: String = execute_expand_toolset_tool(
        AgentCoordinationRole::Builder,
        &unlock_args,
        &mut builder_expanded,
    );
    assert!(unlocked_json.contains("schedule"));
    let expanded_out: ToolFilterOutcome = filter_tools_for_turn(
        &all_tools,
        AgentCoordinationRole::Builder,
        "Check Cargo.toml",
        &builder_expanded,
        &[],
    );
    assert!(
        expanded_out
            .get_active_domains()
            .contains(&ToolDomain::Schedule)
    );
    assert!(
        expanded_out
            .get_active_domains()
            .contains(&ToolDomain::Voice)
    );
}

#[test]
fn builder_always_keeps_write_and_shell_tools_on_chinese_prompts_while_deferring_secondary_domains()
{
    let all_tools: Vec<Value> = build_agent_tool_schemas_with_coordination(&[]);
    let full_tokens: u64 = estimate_tool_schemas_tokens(&all_tools);
    let zh_out: ToolFilterOutcome = filter_tools_for_turn(
        &all_tools,
        AgentCoordinationRole::Builder,
        "帮我写个脚本并整理下目录",
        &[],
        &[],
    );
    let names: Vec<String> = zh_out
        .get_tools()
        .iter()
        .filter_map(|v: &Value| {
            v.pointer(JPTR_FUNCTION_NAME)
                .and_then(|n: &Value| n.as_str())
                .map(str::to_string)
        })
        .collect();
    assert!(names.iter().any(|n: &String| n == TOOL_WRITE_FILE));
    assert!(names.iter().any(|n: &String| n == TOOL_EDIT_FILE));
    assert!(names.iter().any(|n: &String| n == TOOL_RUN_COMMAND));
    assert!(names.iter().any(|n: &String| n == TOOL_GIT_CLONE));
    assert!(names.iter().any(|n: &String| n == TOOL_READ_FILE));
    assert!(names.iter().any(|n: &String| n == TOOL_EXPAND_TOOLSET));
    assert!(
        !names
            .iter()
            .any(|n: &String| n == TOOL_CLIENT_SCHEDULE_CREATE)
    );
    assert!(!names.iter().any(|n: &String| n == TOOL_CLIENT_VOICE_SPEAK));
    assert!(!names.iter().any(|n: &String| n == TOOL_CLIENT_SET_THEME));
    assert!(zh_out.get_saved_schema_tokens() * 100 >= full_tokens * 30);
    let zh_sched_stable: ToolFilterOutcome = filter_tools_for_turn(
        &all_tools,
        AgentCoordinationRole::Builder,
        "每天定时提醒我检查编译状态并切换深色主题",
        &[],
        &[],
    );
    assert_eq!(zh_sched_stable.get_tools(), zh_out.get_tools());
    assert!(
        !zh_sched_stable
            .get_active_domains()
            .contains(&ToolDomain::Schedule)
    );
    let zh_sched_out: ToolFilterOutcome = filter_tools_for_turn(
        &all_tools,
        AgentCoordinationRole::Builder,
        "每天定时提醒我检查编译状态并切换深色主题",
        &[ToolDomain::Schedule, ToolDomain::ClientControl],
        &[],
    );
    assert!(
        zh_sched_out
            .get_active_domains()
            .contains(&ToolDomain::Schedule)
    );
    assert!(
        zh_sched_out
            .get_active_domains()
            .contains(&ToolDomain::ClientControl)
    );
    assert_eq!(
        &zh_sched_out.get_tools()[..zh_out.get_tools().len()],
        zh_out.get_tools().as_slice()
    );
    let coord_out: ToolFilterOutcome = filter_tools_for_turn(
        &all_tools,
        AgentCoordinationRole::Coordinator,
        "帮我建一个演示项目",
        &[],
        &[],
    );
    assert!(
        coord_out
            .get_active_domains()
            .contains(&ToolDomain::WorkspaceWrite)
    );
    assert!(coord_out.get_active_domains().contains(&ToolDomain::Shell));
    assert_eq!(DEFAULT_WORK_CONTRACT_MAX_ROUNDS, 16);
}

#[test]
fn progressive_observation_folding_folds_stale_rounds_and_preserves_recent_two_and_call_ids() {
    let mut messages: Vec<LlmChatMessage> = vec![LlmChatMessage::new(
        LlmMessageRole::User,
        "Inspect workspace".to_string(),
    )];
    for round in 1..=4 {
        let call_id: String = format!("call_{round}");
        let mut assistant: LlmChatMessage =
            LlmChatMessage::new(LlmMessageRole::Assistant, String::new());
        assistant.set_tool_calls(vec![LlmToolCall::new(
            call_id.clone(),
            TOOL_READ_FILE.to_string(),
            format!(r#"{{"path":"file_{round}.rs"}}"#),
        )]);
        messages.push(assistant);
        let verbose_payload: String = format!(
            r#"{{"ok":true,"rel_path":"file_{round}.rs","content":"{}"}}"#,
            "line_data_".repeat(120)
        );
        let mut tool_msg: LlmChatMessage =
            LlmChatMessage::new(LlmMessageRole::Tool, verbose_payload);
        tool_msg.set_tool_call_id(call_id);
        tool_msg.set_tool_name(TOOL_READ_FILE.to_string());
        messages.push(tool_msg);
    }
    assert_eq!(DEFAULT_OBSERVATION_KEEP_ROUNDS, 8);
    assert_eq!(AGGRESSIVE_OBSERVATION_KEEP_ROUNDS, 3);
    let normal_kept: ObservationFoldOutcome =
        fold_stale_tool_observations(&messages, DEFAULT_OBSERVATION_KEEP_ROUNDS);
    assert_eq!(normal_kept.get_folded_count(), 0);
    assert_eq!(normal_kept.get_saved_tokens(), 0);
    let folded: ObservationFoldOutcome = fold_stale_tool_observations(&messages, 2);
    assert_eq!(folded.get_folded_count(), 2);
    assert!(folded.get_saved_tokens() > 200);
    let tool_msgs: Vec<&LlmChatMessage> = folded
        .get_messages()
        .iter()
        .filter(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::Tool)
        .collect();
    assert_eq!(tool_msgs.len(), 4);
    assert!(
        tool_msgs[0]
            .get_content()
            .starts_with(FOLDED_RECEIPT_PREFIX)
    );
    assert_eq!(tool_msgs[0].get_tool_call_id(), "call_1");
    assert!(
        tool_msgs[1]
            .get_content()
            .starts_with(FOLDED_RECEIPT_PREFIX)
    );
    assert_eq!(tool_msgs[1].get_tool_call_id(), "call_2");
    assert!(
        !tool_msgs[2]
            .get_content()
            .starts_with(FOLDED_RECEIPT_PREFIX)
    );
    assert_eq!(tool_msgs[2].get_tool_call_id(), "call_3");
    assert!(
        !tool_msgs[3]
            .get_content()
            .starts_with(FOLDED_RECEIPT_PREFIX)
    );
    assert_eq!(tool_msgs[3].get_tool_call_id(), "call_4");
    assert_eq!(evaluate_budget_tier(45, 75), BudgetTier::Normal);
    assert_eq!(evaluate_budget_tier(65, 75), BudgetTier::AggressiveFold);
    assert_eq!(evaluate_budget_tier(75, 75), BudgetTier::CompactRequired);
    let second_pass: ObservationFoldOutcome =
        fold_stale_tool_observations(folded.get_messages(), 2);
    assert_eq!(second_pass.get_folded_count(), 0);
}

#[test]
fn blackboard_leases_detect_conflicts_deduplicate_facts_and_scope_work_contracts() {
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let granted: Vec<TerritoryLease> = bb
        .claim_paths(
            "builder-a",
            &["./runtime/src/coordination/".to_string()],
            true,
        )
        .expect("claim lease");
    assert_eq!(granted.len(), 1);
    assert_eq!(granted[0].get_path_prefix(), "runtime/src/coordination");
    let conflict_err: Result<Vec<TerritoryLease>, String> = bb.claim_paths(
        "builder-b",
        &["runtime/src/coordination/fn.rs".to_string()],
        true,
    );
    assert!(conflict_err.is_err());
    assert!(
        bb.check_conflict("builder-b", "runtime/src/coordination/impl.rs", true)
            .is_some()
    );
    assert!(
        bb.check_conflict("builder-b", "protocol/src/coordination/fn.rs", true)
            .is_none()
    );
    let f1: BlackboardFact = bb.publish_fact("Test.Cmd", "cargo test --offline", "builder-a");
    let f2: BlackboardFact = bb.publish_fact("test.cmd", "cargo test --offline", "builder-a");
    assert_eq!(f1.get_revision(), f2.get_revision());
    let f3: BlackboardFact = bb.publish_fact("test.cmd", "cargo test --profile fast", "builder-a");
    assert!(f3.get_revision() > f1.get_revision());
    assert_eq!(bb.snapshot().get_facts().len(), 1);
    let mut charter: TaskCharter = TaskCharter::new("Optimize coordination".to_string());
    let _: bool = charter.pin_constraint("Zero std::sync::Mutex");
    let mut profile: SubAgentProfile = SubAgentProfile::new(
        "rev".to_string(),
        "reviewer".to_string(),
        "Reviewer".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
    );
    let _: &mut SubAgentProfile = profile.set_max_tool_steps(5);
    let contract: WorkContract = CoordinationBlackboard::build_subagent_work_contract(
        &profile,
        &charter,
        &bb,
        "task-9",
        "Verify cargo test compliance",
        vec!["runtime/src/coordination".to_string()],
    );
    assert_eq!(contract.get_role(), AgentCoordinationRole::Reviewer);
    assert_eq!(contract.get_constraints().len(), 1);
    assert_eq!(contract.get_relevant_facts().len(), 1);
    let msgs: Vec<LlmChatMessage> = build_subagent_messages_from_contract(&profile, &contract);
    assert_eq!(msgs.len(), 2);
    assert!(msgs[0].get_content().contains("Read-only role enforced"));
    assert!(
        msgs[1]
            .get_content()
            .contains("Verify cargo test compliance")
    );
    assert_eq!(bb.release_paths("builder-a"), 1);
    assert!(
        bb.claim_paths(
            "builder-b",
            &["runtime/src/coordination/fn.rs".to_string()],
            true
        )
        .is_ok()
    );
}

#[test]
fn preflight_validator_repairs_args_and_advisor_coaches_then_circuit_breaks() {
    let dir: PathBuf = make_temp_dir("coord_preflight");
    let sample_path: PathBuf = dir.join("sample.rs");
    fs::write(&sample_path, "fn a() {}\nfn a() {}\n").expect("write sample");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        dir.clone(),
        None,
        DevicePlatform::default(),
        PermissionMode::AutoSafe,
    );
    let repaired: PreFlightValidationResult =
        preflight_validate_tool_call(&engine, TOOL_READ_FILE, r#"{"file_path":"./sample.rs"}"#);
    assert!(repaired.get_was_repaired());
    assert!(repaired.try_get_validation_error().is_none());
    assert_eq!(repaired.get_target_key(), "sample.rs");
    let ambiguous: PreFlightValidationResult = preflight_validate_tool_call(
        &engine,
        TOOL_EDIT_FILE,
        r#"{"path":"sample.rs","old_text":"fn a() {}","new_text":"fn b() {}"}"#,
    );
    assert!(
        ambiguous
            .try_get_validation_error()
            .is_some_and(|e: &str| e.contains("matched 2 locations"))
    );
    let missing_file: PreFlightValidationResult = preflight_validate_tool_call(
        &engine,
        TOOL_EDIT_FILE,
        r#"{"path":"missing.rs","old_text":"x","new_text":"y"}"#,
    );
    assert!(
        missing_file
            .try_get_validation_error()
            .is_some_and(|e: &str| e.contains("does not exist"))
    );
    let mut advisor: ToolFailureAdvisor = ToolFailureAdvisor::default();
    let (hint1, broke1): (Option<String>, bool) =
        advisor.record_outcome(TOOL_EDIT_FILE, "sample.rs", "old_text not found", true);
    assert!(hint1.is_some_and(|h: String| h.contains("Recovery coach")));
    assert!(!broke1);
    let (hint2, broke2): (Option<String>, bool) =
        advisor.record_outcome(TOOL_EDIT_FILE, "sample.rs", "old_text not found", true);
    assert!(hint2.is_some_and(|h: String| h.contains("Circuit-breaker")));
    assert!(broke2);
    let (hint_ok, broke_ok): (Option<String>, bool) =
        advisor.record_outcome(TOOL_EDIT_FILE, "sample.rs", "", false);
    assert!(hint_ok.is_none());
    assert!(!broke_ok);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}
