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
        !coord_out
            .get_active_domains()
            .contains(&ToolDomain::WorkspaceWrite)
    );
    assert!(!coord_out.get_active_domains().contains(&ToolDomain::Shell));
    assert!(
        !coord_out
            .get_active_domains()
            .contains(&ToolDomain::ComputerUse)
    );
    assert!(
        !coord_out
            .get_active_domains()
            .contains(&ToolDomain::ExternalWrite)
    );
    assert!(coord_out.get_active_domains().contains(&ToolDomain::Core));
    assert!(
        coord_out
            .get_active_domains()
            .contains(&ToolDomain::WorkspaceRead)
    );
    assert!(
        coord_out
            .get_active_domains()
            .contains(&ToolDomain::SubAgent)
    );
    assert!(coord_out.get_active_domains().contains(&ToolDomain::A2a));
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
    assert!(!msgs[0].get_content().contains("task-9"));
    assert!(msgs[1].get_content().starts_with("Task: task-9\n"));
    assert!(
        msgs[1]
            .get_content()
            .contains("Verify cargo test compliance")
    );
    let contract_two: WorkContract = CoordinationBlackboard::build_subagent_work_contract(
        &profile,
        &charter,
        &bb,
        "task-10",
        "Verify clippy compliance",
        vec!["runtime/src/mcp_client".to_string()],
    );
    let msgs_two: Vec<LlmChatMessage> =
        build_subagent_messages_from_contract(&profile, &contract_two);
    assert_eq!(msgs[0].get_content(), msgs_two[0].get_content());
    assert!(msgs_two[1].get_content().starts_with("Task: task-10\n"));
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

fn make_mock_tool_schema(name: &str, description: &str, properties: Value) -> Value {
    json!({
        "type": "function",
        "function": {
            "name": name,
            "description": description,
            "parameters": {
                "type": "object",
                "properties": properties
            }
        }
    })
}

#[test]
fn fail_closed_tool_domain_classification_and_depth_one_delegation() {
    assert_eq!(
        ToolDomain::from_str_loose("desktop"),
        Some(ToolDomain::ComputerUse)
    );
    assert_eq!(ToolDomain::from_str_loose("web"), Some(ToolDomain::Network));
    assert_eq!(
        ToolDomain::from_str_loose("external"),
        Some(ToolDomain::ExternalWrite)
    );
    assert_eq!(
        ToolDomain::from_str_loose("memory"),
        Some(ToolDomain::Memory)
    );
    assert_eq!(
        ToolDomain::from_str_loose("system"),
        Some(ToolDomain::System)
    );
    assert_eq!(ToolDomain::ComputerUse.as_str(), TOOL_DOMAIN_COMPUTER_USE);
    assert_eq!(ToolDomain::Network.as_str(), TOOL_DOMAIN_NETWORK);
    assert_eq!(
        ToolDomain::ExternalWrite.as_str(),
        TOOL_DOMAIN_EXTERNAL_WRITE
    );
    assert_eq!(ToolDomain::Memory.as_str(), TOOL_DOMAIN_MEMORY);
    assert_eq!(ToolDomain::System.as_str(), TOOL_DOMAIN_SYSTEM);
    assert!(ToolDomain::Core.is_read_only_safe());
    assert!(ToolDomain::WorkspaceRead.is_read_only_safe());
    assert!(ToolDomain::Analytics.is_read_only_safe());
    assert!(!ToolDomain::ComputerUse.is_read_only_safe());
    assert!(!ToolDomain::Network.is_read_only_safe());
    assert!(!ToolDomain::ExternalWrite.is_read_only_safe());
    assert!(!ToolDomain::Memory.is_read_only_safe());
    assert!(!ToolDomain::System.is_read_only_safe());
    assert!(!ToolDomain::SubAgent.is_read_only_safe());
    assert!(!ToolDomain::ClientControl.is_read_only_safe());
    assert!(!ToolDomain::Mcp.is_read_only_safe());
    assert_eq!(
        classify_tool_domain(TOOL_TOOL_SEARCH, &[]),
        ToolDomain::Core
    );
    assert_eq!(classify_tool_domain(TOOL_MCP_INVOKE, &[]), ToolDomain::Core);
    assert_eq!(
        classify_tool_domain(TOOL_GLOB_FILES, &[]),
        ToolDomain::WorkspaceRead
    );
    assert_eq!(
        classify_tool_domain(TOOL_GIT_STATUS, &[]),
        ToolDomain::WorkspaceRead
    );
    assert_eq!(
        classify_tool_domain(TOOL_MEMORY_SEARCH, &[]),
        ToolDomain::WorkspaceRead
    );
    assert_eq!(
        classify_tool_domain("computer_use_act", &[]),
        ToolDomain::ComputerUse
    );
    assert_eq!(
        classify_tool_domain(TOOL_HTTP_REQUEST_CALL, &[]),
        ToolDomain::Network
    );
    assert_eq!(
        classify_tool_domain(TOOL_WEB_SEARCH, &[]),
        ToolDomain::Network
    );
    assert_eq!(
        classify_tool_domain(TOOL_MEMORY_SAVE, &[]),
        ToolDomain::Memory
    );
    assert_eq!(
        classify_tool_domain(TOOL_CLIPBOARD_WRITE, &[]),
        ToolDomain::ExternalWrite
    );
    assert_eq!(
        classify_tool_domain(TOOL_SEND_NOTIFICATION, &[]),
        ToolDomain::ExternalWrite
    );
    assert_eq!(
        classify_tool_domain(TOOL_SPEAK_TEXT, &[]),
        ToolDomain::ExternalWrite
    );
    assert_eq!(
        classify_tool_domain(TOOL_CLIPBOARD_READ, &[]),
        ToolDomain::System
    );
    let unknown_domain: ToolDomain = classify_tool_domain("mystery_future_tool_xyz", &[]);
    assert_eq!(unknown_domain, ToolDomain::ExternalWrite);
    assert!(!unknown_domain.is_read_only_safe());
    assert!(is_domain_authorized_for_role_at_depth(
        AgentCoordinationRole::Coordinator,
        ToolDomain::SubAgent,
        0
    ));
    assert!(!is_domain_authorized_for_role_at_depth(
        AgentCoordinationRole::Coordinator,
        ToolDomain::SubAgent,
        1
    ));
    assert!(!is_domain_authorized_for_role(
        AgentCoordinationRole::Builder,
        ToolDomain::SubAgent
    ));
    assert!(!is_domain_authorized_for_role(
        AgentCoordinationRole::Researcher,
        ToolDomain::SubAgent
    ));
    assert!(!is_domain_authorized_for_role(
        AgentCoordinationRole::Coordinator,
        ToolDomain::WorkspaceWrite
    ));
    assert!(!is_domain_authorized_for_role(
        AgentCoordinationRole::Coordinator,
        ToolDomain::Shell
    ));
    assert!(!is_domain_authorized_for_role(
        AgentCoordinationRole::Coordinator,
        ToolDomain::ComputerUse
    ));
    assert!(!is_domain_authorized_for_role(
        AgentCoordinationRole::Coordinator,
        ToolDomain::ExternalWrite
    ));
    assert!(is_domain_authorized_for_role(
        AgentCoordinationRole::Builder,
        ToolDomain::ComputerUse
    ));
    let mut coord_expanded: Vec<ToolDomain> = Vec::new();
    let expand_resp: String = execute_expand_toolset_tool_at_depth(
        AgentCoordinationRole::Coordinator,
        1,
        &json!({"domains": "subagent,shell,computer_use,workspace_write,analytics,bogus"}),
        &mut coord_expanded,
    );
    let expand_val: Value = from_str(&expand_resp).expect("json");
    assert_eq!(expand_val["ok"], Value::Bool(true));
    assert_eq!(coord_expanded, vec![ToolDomain::Analytics]);
    let sample_tools: Vec<Value> = vec![
        make_mock_tool_schema("subagent_spawn", "Spawn worker", json!({})),
        make_mock_tool_schema(TOOL_READ_FILE, "Read file", json!({})),
        make_mock_tool_schema("computer_use_act", "Act on UI", json!({})),
        make_mock_tool_schema("mystery_tool", "Unknown", json!({})),
    ];
    let depth0: ToolFilterOutcome = filter_tools_for_turn_at_depth(
        &sample_tools,
        AgentCoordinationRole::Coordinator,
        0,
        "",
        &[ToolDomain::ComputerUse, ToolDomain::ExternalWrite],
        &[],
    );
    assert!(depth0.get_active_domains().contains(&ToolDomain::SubAgent));
    assert!(
        !depth0
            .get_active_domains()
            .contains(&ToolDomain::ComputerUse)
    );
    let depth1: ToolFilterOutcome = filter_tools_for_turn_at_depth(
        &sample_tools,
        AgentCoordinationRole::Coordinator,
        1,
        "",
        &[ToolDomain::SubAgent],
        &[],
    );
    assert!(!depth1.get_active_domains().contains(&ToolDomain::SubAgent));
}

#[test]
fn deferred_tool_catalog_tool_search_and_mcp_invoke_coercion_work_end_to_end() {
    assert!(!ToolFilterOutcome::should_defer_extended_tools(
        &[],
        128_000
    ));
    let mut sixty_four: Vec<Value> = Vec::with_capacity(64);
    for idx in 0..64 {
        sixty_four.push(make_mock_tool_schema(
            &format!("mcp__srv__t{idx}"),
            "d",
            json!({}),
        ));
    }
    assert!(!ToolFilterOutcome::should_defer_extended_tools(
        &sixty_four,
        1_000_000
    ));
    let mut sixty_five: Vec<Value> = sixty_four.clone();
    sixty_five.push(make_mock_tool_schema("mcp__srv__t64", "d", json!({})));
    assert!(ToolFilterOutcome::should_defer_extended_tools(
        &sixty_five,
        1_000_000
    ));
    assert!(ToolFilterOutcome::should_defer_extended_tools(
        &sixty_four,
        1_000
    ));
    let big_desc: String = "x".repeat(120_000);
    let huge_tool: Vec<Value> = vec![make_mock_tool_schema("mcp__big__op", &big_desc, json!({}))];
    assert!(ToolFilterOutcome::should_defer_extended_tools(
        &huge_tool, 1_000_000
    ));
    assert!(ToolFilterOutcome::build_frozen_tool_catalog(&[], &[], 2_000).is_empty());
    assert!(ToolFilterOutcome::build_frozen_tool_catalog(&sixty_four, &[], 0).is_empty());
    let tiny_cat: String = ToolFilterOutcome::build_frozen_tool_catalog(&sixty_four, &[], 5);
    assert!(tiny_cat.chars().count() <= 20);
    let mut bridge_spec: PluginToolSpec = PluginToolSpec::new(
        "custom_bridge_op".to_string(),
        "Bridge op".to_string(),
        "{}".to_string(),
        1,
    );
    let _: &mut PluginToolSpec = bridge_spec.set_transport(Some(DynamicToolTransport::McpBridge {
        server_name: "zeta_srv".to_string(),
        mcp_transport: "stdio".to_string(),
        command_or_url: "echo".to_string(),
        args: Vec::new(),
        env_keys: Vec::new(),
    }));
    let plugins: Vec<PluginToolSpec> = vec![bridge_spec];
    let mut mixed_catalog: Vec<Value> = vec![
        make_mock_tool_schema("mcp__alpha__one", "Alpha one", json!({})),
        make_mock_tool_schema("mcp__alpha__two", "Alpha two", json!({})),
        make_mock_tool_schema("mcp_slack_post", "Post message", json!({})),
        make_mock_tool_schema("custom_bridge_op", "Bridge", json!({})),
    ];
    for idx in 0..30 {
        mixed_catalog.push(make_mock_tool_schema(
            &format!("mcp__mega__very_long_operation_name_{idx:02}"),
            "Mega op",
            json!({}),
        ));
    }
    let catalog: String =
        ToolFilterOutcome::build_frozen_tool_catalog(&mixed_catalog, &plugins, 95);
    assert!(catalog.chars().count().div_ceil(COORD_CHARS_PER_TOKEN) <= 95);
    assert!(catalog.contains("- alpha: mcp__alpha__one, mcp__alpha__two"));
    assert!(catalog.contains("- mega (30 tools; server=\"mega\")"));
    assert!(!catalog.contains("mcp__mega__very_long_operation_name_00"));
    assert!(catalog.contains("slack"));
    assert!(catalog.contains("zeta_srv"));
    let overflow_cat: String =
        ToolFilterOutcome::build_frozen_tool_catalog(&mixed_catalog, &plugins, 38);
    assert!(overflow_cat.chars().count().div_ceil(COORD_CHARS_PER_TOKEN) <= 38);
    assert!(overflow_cat.contains("use tool_search"));
    let search_tools: Vec<Value> = vec![
        make_mock_tool_schema(
            "mcp__github__list_repos",
            "查询GitHub代码仓库列表",
            json!({
                "owner": {"type": "string"},
                "page": {"type": "integer"},
                "ratio": {"type": "number"},
                "active": {"type": "boolean"},
                "tags": {"type": "array", "items": {"type": "integer"}}
            }),
        ),
        make_mock_tool_schema(
            "mcp__github__create_issue",
            "Create a GitHub issue",
            json!({"title": {"type": "string"}}),
        ),
        make_mock_tool_schema(TOOL_RUN_COMMAND, "Run shell command", json!({})),
        make_mock_tool_schema("computer_use_act", "Click desktop button", json!({})),
    ];
    let exact_json: String = ToolFilterOutcome::execute_tool_search(
        &search_tools,
        AgentCoordinationRole::Builder,
        0,
        &json!({"query": "mcp__github__create_issue"}),
        &[],
    );
    let exact_val: Value = from_str(&exact_json).expect("json");
    assert_eq!(exact_val["ok"], Value::Bool(true));
    assert_eq!(
        exact_val["tools"][0]["name"],
        Value::String("mcp__github__create_issue".to_string())
    );
    assert!(exact_val["tools"][0]["schema"]["function"]["parameters"].is_object());
    let cjk_json: String = ToolFilterOutcome::execute_tool_search(
        &search_tools,
        AgentCoordinationRole::Builder,
        0,
        &json!({"query": "GitHub仓库", "include_schemas": false}),
        &[],
    );
    let cjk_val: Value = from_str(&cjk_json).expect("json");
    assert_eq!(
        cjk_val["tools"][0]["name"],
        Value::String("mcp__github__list_repos".to_string())
    );
    assert!(cjk_val["tools"][0].get("schema").is_none());
    let paged_json: String = ToolFilterOutcome::execute_tool_search(
        &search_tools,
        AgentCoordinationRole::Builder,
        0,
        &json!({"server": "github", "prefix": "mcp__github__", "limit": 1, "offset": 1}),
        &[],
    );
    let paged_val: Value = from_str(&paged_json).expect("json");
    assert_eq!(paged_val["total_matches"], Value::from(2));
    assert_eq!(paged_val["returned"], Value::from(1));
    assert_eq!(
        paged_val["tools"][0]["name"],
        Value::String("mcp__github__list_repos".to_string())
    );
    let ro_json: String = ToolFilterOutcome::execute_tool_search(
        &search_tools,
        AgentCoordinationRole::Researcher,
        0,
        &json!({"query": "run_command"}),
        &[],
    );
    let ro_val: Value = from_str(&ro_json).expect("json");
    assert_eq!(ro_val["total_matches"], Value::from(0));
    let coord_json: String = ToolFilterOutcome::execute_tool_search(
        &search_tools,
        AgentCoordinationRole::Coordinator,
        0,
        &json!({"query": "computer_use_act"}),
        &[],
    );
    let coord_val: Value = from_str(&coord_json).expect("json");
    assert_eq!(coord_val["total_matches"], Value::from(0));
    let mut live: HashSet<String> = HashSet::new();
    let _: bool = live.insert("mcp__github__list_repos".to_string());
    let prepared: PreparedMcpInvoke = PreparedMcpInvoke::prepare(
        &search_tools,
        Some(&live),
        AgentCoordinationRole::Builder,
        0,
        &json!({
            "tool": "mcp__github__list_repos",
            "arguments": "{\"owner\":\"euv\",\"page\":\"-7\",\"ratio\":\"2.5\",\"active\":\"true\",\"tags\":{\"items\":[\"1\",\"2\"]}}"
        }),
        &[],
    )
    .expect("prepared");
    assert!(prepared.get_was_coerced());
    assert_eq!(prepared.get_server_name(), "github");
    assert_eq!(prepared.get_arguments()["page"], Value::from(-7_i64));
    assert_eq!(prepared.get_arguments()["ratio"], json!(2.5));
    assert_eq!(prepared.get_arguments()["active"], Value::Bool(true));
    assert_eq!(prepared.get_arguments()["tags"], json!([1, 2]));
    let (lossy_int, changed_lossy): (Value, bool) =
        coerce_args_lossless(&json!("3.14"), &json!({"type": "integer"}));
    assert!(!changed_lossy);
    assert_eq!(lossy_int, json!("3.14"));
    let (nan_num, changed_nan): (Value, bool) =
        coerce_args_lossless(&json!("NaN"), &json!({"type": "number"}));
    assert!(!changed_nan);
    assert_eq!(nan_num, json!("NaN"));
    let (u64_max_val, changed_u64): (Value, bool) =
        coerce_args_lossless(&json!("18446744073709551615"), &json!({"type": "integer"}));
    assert!(changed_u64);
    assert_eq!(u64_max_val, Value::from(u64::MAX));
    let (arr_str, changed_arr): (Value, bool) = coerce_args_lossless(
        &json!("[\"false\",\"true\"]"),
        &json!({"type": "array", "items": {"type": "boolean"}}),
    );
    assert!(changed_arr);
    assert_eq!(arr_str, json!([false, true]));
    let stale_err: String = PreparedMcpInvoke::prepare(
        &search_tools,
        Some(&live),
        AgentCoordinationRole::Builder,
        0,
        &json!({"tool": "mcp__github__create_issue"}),
        &[],
    )
    .expect_err("stale");
    let stale_val: Value = from_str(&stale_err).expect("json");
    assert_eq!(stale_val["ok"], Value::Bool(false));
    assert_eq!(
        stale_val["error"],
        Value::String(TOOL_ERR_UNAVAILABLE_PENDING_COMPACT.to_string())
    );
    assert!(
        stale_val["hint"]
            .as_str()
            .is_some_and(|h: &str| h.contains("/compact"))
    );
    let missing_err: String = PreparedMcpInvoke::prepare(
        &search_tools,
        None,
        AgentCoordinationRole::Builder,
        0,
        &json!({"tool": "mcp__github__nope"}),
        &[],
    )
    .expect_err("missing");
    assert!(missing_err.contains(TOOL_ERR_NOT_FOUND));
    let unauth_err: String = PreparedMcpInvoke::prepare(
        &search_tools,
        None,
        AgentCoordinationRole::Researcher,
        0,
        &json!({"tool": TOOL_RUN_COMMAND}),
        &[],
    )
    .expect_err("unauth");
    assert!(unauth_err.contains(TOOL_ERR_UNAUTHORIZED));
    let bad_args_err: String = PreparedMcpInvoke::prepare(
        &search_tools,
        None,
        AgentCoordinationRole::Builder,
        0,
        &json!({"tool": "mcp__github__list_repos", "arguments": [1, 2]}),
        &[],
    )
    .expect_err("bad args");
    assert!(bad_args_err.contains(TOOL_ERR_INVALID_ARGS));
    let empty_tool_err: String = PreparedMcpInvoke::prepare(
        &search_tools,
        None,
        AgentCoordinationRole::Builder,
        0,
        &json!({}),
        &[],
    )
    .expect_err("empty tool");
    assert!(empty_tool_err.contains(TOOL_ERR_INVALID_ARGS));
    let recursive_err: String = PreparedMcpInvoke::prepare(
        &search_tools,
        None,
        AgentCoordinationRole::Builder,
        0,
        &json!({"tool": TOOL_MCP_INVOKE}),
        &[],
    )
    .expect_err("recursive");
    assert!(recursive_err.contains(TOOL_ERR_INVALID_ARGS));
    let mut blank_bridge: PluginToolSpec = PluginToolSpec::new(
        "blank_bridge_op".to_string(),
        "Blank server".to_string(),
        "{}".to_string(),
        1,
    );
    let _: &mut PluginToolSpec =
        blank_bridge.set_transport(Some(DynamicToolTransport::McpBridge {
            server_name: "   ".to_string(),
            mcp_transport: "stdio".to_string(),
            command_or_url: "echo".to_string(),
            args: Vec::new(),
            env_keys: Vec::new(),
        }));
    assert_eq!(
        tool_server_group("blank_bridge_op", &[blank_bridge]),
        TOOL_DOMAIN_MCP
    );
    assert!(ToolFilterOutcome::build_frozen_tool_catalog(&[json!({})], &[], 100).is_empty());
    let header_only_cat: String =
        ToolFilterOutcome::build_frozen_tool_catalog(&mixed_catalog, &plugins, 20);
    assert!(header_only_cat.contains("[Deferred Tools Catalog]"));
    assert!(!header_only_cat.contains('\n'));
    let tie_tools: Vec<Value> = vec![
        json!({}),
        json!({"type": "function", "function": {"name": "mcp__t__b", "description": "same unique token"}}),
        json!({"type": "function", "function": {"name": "mcp__t__a", "description": "same unique token"}}),
        make_mock_tool_schema("mcp__other__x", "other tool", json!({})),
    ];
    let tie_json: String = ToolFilterOutcome::execute_tool_search(
        &tie_tools,
        AgentCoordinationRole::Builder,
        0,
        &json!({"query": "same unique token", "server": "t"}),
        &[],
    );
    let tie_val: Value = from_str(&tie_json).expect("json");
    assert_eq!(tie_val["total_matches"], Value::from(2));
    assert_eq!(
        tie_val["tools"][0]["name"],
        Value::String("mcp__t__a".to_string())
    );
    let substr_json: String = ToolFilterOutcome::execute_tool_search(
        &search_tools,
        AgentCoordinationRole::Builder,
        0,
        &json!({"query": "list_rep"}),
        &[],
    );
    let substr_val: Value = from_str(&substr_json).expect("json");
    assert_eq!(
        substr_val["tools"][0]["name"],
        Value::String("mcp__github__list_repos".to_string())
    );
    let (inferred_obj, inferred_changed): (Value, bool) = coerce_args_lossless(
        &json!("{\"n\":\"9\",\"extra\":\"keep\"}"),
        &json!({"properties": {"n": {"type": "integer"}}}),
    );
    assert!(inferred_changed);
    assert_eq!(inferred_obj, json!({"n": 9, "extra": "keep"}));
    let (bad_obj, bad_obj_changed): (Value, bool) =
        coerce_args_lossless(&json!(123), &json!({"type": "object"}));
    assert!(!bad_obj_changed);
    assert_eq!(bad_obj, json!(123));
    let (bad_arr, bad_arr_changed): (Value, bool) =
        coerce_args_lossless(&json!(123), &json!({"type": "array"}));
    assert!(!bad_arr_changed);
    assert_eq!(bad_arr, json!(123));
    let (bad_bool, bad_bool_changed): (Value, bool) =
        coerce_args_lossless(&json!("maybe"), &json!({"type": "boolean"}));
    assert!(!bad_bool_changed);
    assert_eq!(bad_bool, json!("maybe"));
    let empty_str_args: PreparedMcpInvoke = PreparedMcpInvoke::prepare(
        &search_tools,
        None,
        AgentCoordinationRole::Builder,
        0,
        &json!({"name": "mcp__github__create_issue", "arguments": "   "}),
        &[],
    )
    .expect("empty string args");
    assert_eq!(empty_str_args.get_arguments_json(), "{}");
    let invalid_json_str: String = PreparedMcpInvoke::prepare(
        &search_tools,
        None,
        AgentCoordinationRole::Builder,
        0,
        &json!({"tool": "mcp__github__create_issue", "arguments": "{bad"}),
        &[],
    )
    .expect_err("invalid json string args");
    assert!(invalid_json_str.contains(TOOL_ERR_INVALID_ARGS));
}
