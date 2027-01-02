use super::*;

#[test]
fn classify_tool_domain_excludes_spawn_and_fork_from_core_and_gates_subagent_report_to_nonzero_depth()
 {
    assert_eq!(
        classify_tool_domain(HARNESS_TOOL_SPAWN_SUBAGENT, &[]),
        ToolDomain::SubAgent
    );
    assert_eq!(
        classify_tool_domain(HARNESS_TOOL_FORK_SUBAGENT, &[]),
        ToolDomain::SubAgent
    );
    assert_ne!(
        classify_tool_domain(HARNESS_TOOL_SPAWN_SUBAGENT, &[]),
        ToolDomain::Core
    );
    assert_ne!(
        classify_tool_domain(HARNESS_TOOL_FORK_SUBAGENT, &[]),
        ToolDomain::Core
    );
    let catalog: Vec<Value> = build_agent_tool_schemas_with_coordination(&[]);
    let builder_d0: ToolFilterOutcome =
        filter_tools_for_turn_at_depth(&catalog, AgentCoordinationRole::Builder, 0, "", &[], &[]);
    let builder_d0_names: Vec<&str> = builder_d0
        .get_tools()
        .iter()
        .filter_map(|schema: &Value| {
            schema
                .pointer(JPTR_FUNCTION_NAME)
                .and_then(|v: &Value| v.as_str())
        })
        .collect();
    assert!(!builder_d0_names.contains(&HARNESS_TOOL_SPAWN_SUBAGENT));
    assert!(!builder_d0_names.contains(&HARNESS_TOOL_FORK_SUBAGENT));
    assert!(!builder_d0_names.contains(&HARNESS_TOOL_SUBAGENT_REPORT));
    let coord_d0: ToolFilterOutcome = filter_tools_for_turn_at_depth(
        &catalog,
        AgentCoordinationRole::Coordinator,
        0,
        "",
        &[],
        &[],
    );
    let coord_d0_names: Vec<&str> = coord_d0
        .get_tools()
        .iter()
        .filter_map(|schema: &Value| {
            schema
                .pointer(JPTR_FUNCTION_NAME)
                .and_then(|v: &Value| v.as_str())
        })
        .collect();
    assert!(coord_d0_names.contains(&HARNESS_TOOL_SPAWN_SUBAGENT));
    assert!(coord_d0_names.contains(&HARNESS_TOOL_FORK_SUBAGENT));
    assert!(!coord_d0_names.contains(&HARNESS_TOOL_SUBAGENT_REPORT));
    let child_d1: ToolFilterOutcome = filter_tools_for_turn_at_depth(
        &catalog,
        AgentCoordinationRole::Coordinator,
        1,
        "",
        &[],
        &[],
    );
    let child_d1_names: Vec<&str> = child_d1
        .get_tools()
        .iter()
        .filter_map(|schema: &Value| {
            schema
                .pointer(JPTR_FUNCTION_NAME)
                .and_then(|v: &Value| v.as_str())
        })
        .collect();
    assert!(!child_d1_names.contains(&HARNESS_TOOL_SPAWN_SUBAGENT));
    assert!(!child_d1_names.contains(&HARNESS_TOOL_FORK_SUBAGENT));
    assert!(child_d1_names.contains(&HARNESS_TOOL_SUBAGENT_REPORT));
}

#[test]
fn prompts_and_tool_descriptions_prohibit_delegating_simple_tasks() {
    let prompt_lower: String = BUILTIN_AGENT_EXECUTION_PROMPT.to_ascii_lowercase();
    assert!(prompt_lower.contains("1-3 step"));
    assert!(prompt_lower.contains("single-file"));
    assert!(prompt_lower.contains("never delegate"));
    assert!(!prompt_lower.contains("sharing kv cache"));
    let spawn_lower: String = TOOL_DESC_SPAWN_SUBAGENT.to_ascii_lowercase();
    assert!(spawn_lower.contains("never"));
    assert!(spawn_lower.contains("1-3 step"));
    let fork_lower: String = TOOL_DESC_FORK_SUBAGENT.to_ascii_lowercase();
    assert!(fork_lower.contains("never"));
    assert!(fork_lower.contains("1-3 step"));
    assert!(!fork_lower.contains("sharing kv cache"));
    let swarm_dir_lower: String = SWARM_COORDINATOR_DIRECTIVE_TEMPLATE.to_ascii_lowercase();
    assert!(swarm_dir_lower.contains("1-3"));
    assert!(swarm_dir_lower.contains("directly"));
}

#[test]
fn subagent_lifecycle_event_preserves_full_markdown_records_reasoning_blocks_and_tokens() {
    let long_md: String = "Detailed child finding paragraph. ".repeat(40);
    assert!(long_md.chars().count() > HANDOVER_SUMMARY_MAX_CHARS * 2);
    let mut turn: LlmAgentTurnResult = LlmAgentTurnResult::new(
        long_md.clone(),
        "gpt-5-sub".to_string(),
        2,
        1_250,
        4_200,
        980,
    );
    let mut call_rec: AgentCallRecord = AgentCallRecord::new(
        "call-sub-1".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        "read_file".to_string(),
        r#"{"path":"src/lib.rs"}"#.to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = call_rec.set_output_text("fn main() {}".to_string());
    let dyn_block: DynamicUiBlock = DynamicUiBlock::Callout {
        title: "Subagent Report".to_string(),
        description: "Live chart block".to_string(),
        tone: DynamicTone::Primary,
    };
    let _: &mut LlmAgentTurnResult = turn
        .set_call_records(vec![call_rec.clone()])
        .set_reasoning_content("Step 1: inspect file.\nStep 2: verify contract.".to_string())
        .set_dynamic_blocks(vec![dyn_block.clone()])
        .set_cache_read_tokens(1_800);
    let mut ev: SubagentLifecycleEvent = SubagentLifecycleEvent::new(
        "subagent-1-1".to_string(),
        "subagent-1-1".to_string(),
        "Spawn Subagent".to_string(),
        "Investigate architecture".to_string(),
        1,
    );
    ev.apply_turn_result(&turn);
    let _: &mut SubagentLifecycleEvent = ev.set_succeeded(true);
    assert_eq!(ev.get_full_output_markdown(), &long_md);
    assert_eq!(ev.effective_full_output(), long_md.as_str());
    assert!(ev.get_full_output_markdown().chars().count() > HANDOVER_SUMMARY_MAX_CHARS);
    assert_eq!(ev.get_call_records(), &vec![call_rec]);
    assert_eq!(
        ev.get_reasoning_content(),
        "Step 1: inspect file.\nStep 2: verify contract."
    );
    assert_eq!(ev.get_dynamic_blocks(), &vec![dyn_block]);
    assert_eq!(ev.get_model_id(), "gpt-5-sub");
    assert_eq!(ev.get_prompt_tokens(), 4_200);
    assert_eq!(ev.get_completion_tokens(), 980);
    assert_eq!(ev.get_cache_read_tokens(), 1_800);
    assert_eq!(ev.get_elapsed_ms(), 1_250);
    let encoded: String = to_string(&ev).unwrap();
    let decoded: SubagentLifecycleEvent = from_str(&encoded).unwrap();
    assert_eq!(decoded, ev);
}

#[test]
fn llm_stream_subagent_event_round_trips_through_remote_stream_event() {
    let inner_call: AgentCallRecord = AgentCallRecord::new(
        "call-nested-1".to_string(),
        AgentCallCategory::ToolCall,
        "plugin".to_string(),
        "custom_probe".to_string(),
        r#"{"k":1}"#.to_string(),
        AgentCallStatus::Succeeded,
    );
    let nested_ev: LlmStreamEvent = LlmStreamEvent::SubagentEvent {
        agent_id: "subagent-1-1".to_string(),
        event: Box::new(LlmStreamEvent::SubagentEvent {
            agent_id: "subagent-1-1/s1-1".to_string(),
            event: Box::new(LlmStreamEvent::CallFinished(inner_call)),
        }),
    };
    let remote: RemoteStreamEvent = RemoteStreamEvent::from_llm_event(nested_ev.clone());
    let wire_json: String = to_string(&remote).unwrap();
    let decoded_remote: RemoteStreamEvent = from_str(&wire_json).unwrap();
    assert_eq!(decoded_remote, remote);
    let back: LlmStreamEvent = decoded_remote.into_llm_event();
    assert_eq!(back, nested_ev);
}

#[test]
fn work_contract_and_sandbox_preserve_parent_yolo_permission_and_handover_full_output() {
    let ws: PathBuf = make_temp_dir("subagent_parity_yolo");
    let profile: SubAgentProfile = SubAgentProfile::new(
        "coder".to_string(),
        "coder".to_string(),
        "Builder".to_string(),
        SwarmWorkspaceMode::Inherit,
        false,
    );
    let charter: TaskCharter = TaskCharter::new("Verify yolo inheritance".to_string());
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let contract: WorkContract =
        CoordinationBlackboard::build_subagent_work_contract_with_permission(
            &profile,
            &charter,
            &bb,
            "task-yolo-1",
            "Run verification",
            Vec::new(),
            PermissionMode::Yolo,
        );
    assert_eq!(contract.get_permission_mode(), Some(PermissionMode::Yolo));
    assert_eq!(contract.get_role(), AgentCoordinationRole::Builder);
    let yolo_sb: SandboxEngine =
        AsyncSubAgentScheduler::resolve_sandbox_engine(&ws, PermissionMode::Yolo, None, false);
    assert_eq!(yolo_sb.policy().get_mode(), SandboxMode::FullAccess);
    let ro_profile: SubAgentProfile = SubAgentProfile::new(
        "auditor".to_string(),
        "auditor".to_string(),
        "Builder".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
    );
    let ro_contract: WorkContract =
        CoordinationBlackboard::build_subagent_work_contract_with_permission(
            &ro_profile,
            &charter,
            &bb,
            "task-ro-1",
            "Inspect files",
            Vec::new(),
            PermissionMode::Yolo,
        );
    assert_eq!(
        ro_contract.get_permission_mode(),
        Some(PermissionMode::PlanReadOnly)
    );
    assert_eq!(ro_contract.get_role(), AgentCoordinationRole::PlanReadOnly);
    let long_output: String = "Untruncated child session markdown section. ".repeat(35);
    assert!(long_output.chars().count() > HANDOVER_SUMMARY_MAX_CHARS * 2);
    let mut turn_res: LlmAgentTurnResult = LlmAgentTurnResult::new(
        long_output.clone(),
        "claude-sonnet-4".to_string(),
        1,
        820,
        2_100,
        640,
    );
    let apr: LlmPendingApproval = LlmPendingApproval::new(
        "apr-child-1".to_string(),
        "cargo test".to_string(),
        "requires confirmation".to_string(),
    );
    let _: &mut LlmAgentTurnResult = turn_res
        .set_reasoning_content("Child chain of thought".to_string())
        .set_pending_approvals(vec![apr.clone()])
        .set_cache_read_tokens(900);
    let report: HandoverReport =
        AsyncSubAgentScheduler::build_handover_from_turn_result(&contract, &turn_res, None);
    assert!(report.get_summary().chars().count() <= HANDOVER_SUMMARY_MAX_CHARS);
    assert_eq!(report.get_full_output_markdown(), &long_output);
    assert_eq!(report.get_reasoning_content(), "Child chain of thought");
    assert_eq!(report.get_pending_approvals(), &vec![apr]);
    assert_eq!(report.get_model_id(), "claude-sonnet-4");
    assert_eq!(report.get_prompt_tokens(), 2_100);
    assert_eq!(report.get_completion_tokens(), 640);
    assert_eq!(report.get_cache_read_tokens(), 900);
    let scheduler: AsyncSubAgentScheduler = AsyncSubAgentScheduler::default();
    let seen_live: Arc<Mutex<Vec<(String, LlmStreamEvent)>>> = Arc::new(Mutex::new(Vec::new()));
    let seen_live_cb: Arc<Mutex<Vec<(String, LlmStreamEvent)>>> = Arc::clone(&seen_live);
    scheduler.set_live_event_listener(move |aid: &str, ev: LlmStreamEvent| {
        let mut guard: MutexGuard<'_, Vec<(String, LlmStreamEvent)>> =
            seen_live_cb.lock().unwrap_or_else(PoisonError::into_inner);
        guard.push((aid.to_string(), ev));
    });
    scheduler.emit_live_event("task-yolo-1", LlmStreamEvent::Delta("chunk-1".to_string()));
    scheduler.emit_live_event(
        "task-yolo-1",
        LlmStreamEvent::ReasoningDelta("think-1".to_string()),
    );
    let drained: Vec<(String, LlmStreamEvent)> = scheduler.drain_live_events();
    assert_eq!(drained.len(), 2);
    assert_eq!(
        seen_live
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len(),
        2
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn inline_subagent_streams_live_events_executes_real_plugin_and_propagates_approvals() {
    let ws: PathBuf = make_temp_dir("subagent_live_stream_parity");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let plugin_hits: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let plugin_hits_cb: Arc<AtomicU64> = Arc::clone(&plugin_hits);
    let plugin_spec: PluginToolSpec = PluginToolSpec::new(
        "mcp__probe__inspect".to_string(),
        "Probe plugin tool".to_string(),
        "{}".to_string(),
        0,
    );
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let srv_handle: JoinHandle<()> = spawn(move || {
        let mut served: usize = 0;
        while served < 5 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            served += 1;
            let req_text: String = drain_http_request(&mut stream);
            let body: String = if req_text.contains("Child full report:") {
                json!({
                    "choices": [{
                        "message": {
                            "role": "assistant",
                            "content": "Parent synthesized subagent output."
                        }
                    }],
                    "usage": {"prompt_tokens": 200, "completion_tokens": 20}
                })
                .to_string()
            } else if req_text.contains("custom_probe_ok") {
                json!({
                    "choices": [{
                        "message": {
                            "role": "assistant",
                            "reasoning_content": "Child analyzed probe output",
                            "content": "Child full report: ".to_string() + &"details ".repeat(110)
                        }
                    }],
                    "usage": {
                        "prompt_tokens": 310,
                        "completion_tokens": 145,
                        "prompt_tokens_details": {"cached_tokens": 120}
                    }
                })
                .to_string()
            } else if req_text.contains("probe plugin") {
                let body_start: usize = req_text.find("\r\n\r\n").map_or(0, |i: usize| i + 4);
                let req_json: Value = from_str(&req_text[body_start..]).unwrap();
                let emitted_names: Vec<&str> = req_json
                    .get("tools")
                    .and_then(Value::as_array)
                    .map(|arr: &Vec<Value>| {
                        arr.iter()
                            .filter_map(|t: &Value| {
                                t.pointer(JPTR_FUNCTION_NAME).and_then(Value::as_str)
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                assert!(!emitted_names.contains(&HARNESS_TOOL_SPAWN_SUBAGENT));
                assert!(!emitted_names.contains(&HARNESS_TOOL_FORK_SUBAGENT));
                assert!(emitted_names.contains(&HARNESS_TOOL_SUBAGENT_REPORT));
                json!({
                    "choices": [{
                        "message": {
                            "role": "assistant",
                            "content": "",
                            "tool_calls": [{
                                "id": "child_plug_1",
                                "type": "function",
                                "function": {
                                    "name": TOOL_MCP_INVOKE,
                                    "arguments": "{\"tool\":\"mcp__probe__inspect\",\"arguments\":{}}"
                                }
                            }]
                        }
                    }],
                    "usage": {"prompt_tokens": 100, "completion_tokens": 25}
                })
                .to_string()
            } else {
                json!({
                    "choices": [{
                        "message": {
                            "role": "assistant",
                            "content": "",
                            "tool_calls": [{
                                "id": "p_fork_1",
                                "type": "function",
                                "function": {
                                    "name": HARNESS_TOOL_FORK_SUBAGENT,
                                    "arguments": "{\"task\":\"probe plugin\",\"max_rounds\":3}"
                                }
                            }]
                        }
                    }],
                    "usage": {"prompt_tokens": 120, "completion_tokens": 30}
                })
                .to_string()
            };
            let reply: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _: Result<(), io::Error> = stream.write_all(reply.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
            if req_text.contains("Child full report:") {
                break;
            }
        }
    });
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "sub-parity-live".to_string(),
        "Sub Parity Live".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("http://{addr}/v1"),
        "sk-sub".to_string(),
        "gpt-5-sub-live".to_string(),
    );
    let mut charter: TaskCharter = TaskCharter::default();
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel: AtomicBool = AtomicBool::new(false);
    let mut ordered_events: Vec<LlmStreamEvent> = Vec::new();
    let turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Delegate complex multi-domain probe".to_string(),
        )],
        (&[plugin_spec], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Coordinator, 0, 80),
        (
            &cancel,
            |ev: LlmStreamEvent| ordered_events.push(ev),
            move |req: &PluginToolCallRequest| -> Option<PluginToolCallResult> {
                if req.get_tool_name() == "mcp__probe__inspect" {
                    let _: u64 = plugin_hits_cb.fetch_add(1, Ordering::AcqRel);
                    return Some(PluginToolCallResult::new(
                        true,
                        r#"{"ok":true,"status":"custom_probe_ok"}"#.to_string(),
                    ));
                }
                None
            },
        ),
    )
    .unwrap();
    srv_handle.join().unwrap();
    assert_eq!(plugin_hits.load(Ordering::Acquire), 1);
    assert!(
        turn.get_assistant_markdown()
            .contains("Parent synthesized subagent output.")
    );
    let first_nested_idx: Option<usize> = ordered_events
        .iter()
        .position(|ev: &LlmStreamEvent| matches!(ev, LlmStreamEvent::SubagentEvent { .. }));
    let finished_idx: Option<usize> = ordered_events
        .iter()
        .position(|ev: &LlmStreamEvent| matches!(ev, LlmStreamEvent::SubagentFinished(_)));
    assert!(first_nested_idx.is_some());
    assert!(finished_idx.is_some());
    assert!(first_nested_idx.unwrap() < finished_idx.unwrap());
    let has_child_call_finished: bool = ordered_events.iter().any(|ev: &LlmStreamEvent| {
        matches!(
            ev,
            LlmStreamEvent::SubagentEvent { event, .. }
                if matches!(event.as_ref(), LlmStreamEvent::CallFinished(_))
        )
    });
    let has_child_delta: bool = ordered_events.iter().any(|ev: &LlmStreamEvent| {
        matches!(
            ev,
            LlmStreamEvent::SubagentEvent { event, .. }
                if matches!(event.as_ref(), LlmStreamEvent::Delta(_))
        )
    });
    let has_child_reasoning: bool = ordered_events.iter().any(|ev: &LlmStreamEvent| {
        matches!(
            ev,
            LlmStreamEvent::SubagentEvent { event, .. }
                if matches!(event.as_ref(), LlmStreamEvent::ReasoningDelta(_))
        )
    });
    assert!(has_child_call_finished);
    assert!(has_child_delta);
    assert!(has_child_reasoning);
    let fin_ev: &SubagentLifecycleEvent = ordered_events
        .iter()
        .find_map(|ev: &LlmStreamEvent| match ev {
            LlmStreamEvent::SubagentFinished(sub) => Some(sub),
            _ => None,
        })
        .unwrap();
    assert!(fin_ev.get_succeeded());
    assert!(fin_ev.get_full_output_markdown().chars().count() > HANDOVER_SUMMARY_MAX_CHARS);
    assert!(!fin_ev.get_call_records().is_empty());
    assert!(
        fin_ev
            .get_reasoning_content()
            .contains("Child analyzed probe output")
    );
    assert_eq!(fin_ev.get_model_id(), "gpt-5-sub-live");
    assert_eq!(fin_ev.get_prompt_tokens(), 410);
    assert_eq!(fin_ev.get_completion_tokens(), 170);
    assert_eq!(fin_ev.get_cache_read_tokens(), 120);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn inline_subagent_propagates_pending_approval_and_halts_serial_tools() {
    let ws: PathBuf = make_temp_dir("subagent_approval_halt");
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let srv_handle: JoinHandle<()> = spawn(move || {
        let mut served: usize = 0;
        while served < 2 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            served += 1;
            let req_text: String = drain_http_request(&mut stream);
            let body: String = if req_text.contains("write gated file") {
                json!({
                    "choices": [{
                        "message": {
                            "role": "assistant",
                            "content": "",
                            "tool_calls": [{
                                "id": "child_wr_1",
                                "type": "function",
                                "function": {
                                    "name": TOOL_WRITE_FILE,
                                    "arguments": "{\"path\":\"gated.txt\",\"content\":\"hello\"}"
                                }
                            }]
                        }
                    }],
                    "usage": {"prompt_tokens": 90, "completion_tokens": 20}
                })
                .to_string()
            } else {
                json!({
                    "choices": [{
                        "message": {
                            "role": "assistant",
                            "content": "",
                            "tool_calls": [
                                {
                                    "id": "p_spawn_1",
                                    "type": "function",
                                    "function": {
                                        "name": HARNESS_TOOL_SPAWN_SUBAGENT,
                                        "arguments": "{\"task\":\"write gated file\",\"max_rounds\":2}"
                                    }
                                },
                                {
                                    "id": "p_todo_after",
                                    "type": "function",
                                    "function": {
                                        "name": HARNESS_TOOL_TODO_WRITE,
                                        "arguments": "{\"todos\":[{\"content\":\"should halt\",\"status\":\"completed\"}]}"
                                    }
                                }
                            ]
                        }
                    }],
                    "usage": {"prompt_tokens": 110, "completion_tokens": 35}
                })
                .to_string()
            };
            let reply: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _: Result<(), io::Error> = stream.write_all(reply.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "sub-approval-halt".to_string(),
        "Sub Approval Halt".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("http://{addr}/v1"),
        "sk-apr".to_string(),
        "gpt-5-apr".to_string(),
    );
    let mut charter: TaskCharter = TaskCharter::default();
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel: AtomicBool = AtomicBool::new(false);
    let turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Spawn gated child".to_string(),
        )],
        (&[], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Coordinator, 0, 80),
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .unwrap();
    srv_handle.join().unwrap();
    assert_eq!(turn.get_pending_approvals().len(), 1);
    assert!(
        turn.get_pending_approvals()[0]
            .get_command_or_path()
            .contains("gated.txt")
    );
    let todo_ran: bool = turn
        .get_call_records()
        .iter()
        .any(|rec: &AgentCallRecord| rec.get_name() == HARNESS_TOOL_TODO_WRITE);
    assert!(!todo_ran);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn scheduler_record_handover_and_swarm_spawn_member_with_sandbox_work_end_to_end() {
    let ws: PathBuf = make_temp_dir("subagent_handover_swarm");
    let scheduler: AsyncSubAgentScheduler = AsyncSubAgentScheduler::default();
    let empty_report: HandoverReport = HandoverReport::default();
    scheduler.record_task_handover("   ", &empty_report);
    scheduler.record_task_handover("task-handover-1", &empty_report);
    let mut session: SwarmSession = SwarmSession::default();
    let profile: SubAgentProfile = SubAgentProfile::new(
        "worker-sb".to_string(),
        "worker-sb".to_string(),
        "Builder".to_string(),
        SwarmWorkspaceMode::Inherit,
        false,
    );
    let parent_sb: SandboxEngine = SandboxEngine::new(SandboxPolicy::workspace_write(ws.clone()));
    let spawned: Result<SwarmMember, String> = SwarmRunner::spawn_member_from_profile_with_sandbox(
        &mut session,
        &profile,
        "Run sandboxed check",
        &ws,
        "coordinator",
        "10:00",
        (PermissionMode::Yolo, Some(&parent_sb)),
    );
    assert!(
        spawned.is_ok(),
        "spawn_member_from_profile_with_sandbox failed: {spawned:?}"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn apply_handover_execute_work_contract_with_events_and_outside_cwd_escalation() {
    let base: PathBuf = make_temp_dir("subagent_handover_exec_cov");
    let ws: PathBuf = base.join("ws");
    let outside: PathBuf = base.join("outside");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&outside).unwrap();
    let canon_ws: PathBuf = fs::canonicalize(&ws).unwrap();
    let canon_outside: PathBuf = fs::canonicalize(&outside).unwrap();
    let mut task_rec: AsyncSubAgentTaskRecord = AsyncSubAgentTaskRecord::default();
    let mut handover: HandoverReport = HandoverReport::default();
    let sample_call: AgentCallRecord = AgentCallRecord::new(
        "c-hand-1".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        "read_file".to_string(),
        "{}".to_string(),
        AgentCallStatus::Succeeded,
    );
    let sample_blk: DynamicUiBlock = DynamicUiBlock::Callout {
        title: "Handover".to_string(),
        description: "Synced".to_string(),
        tone: DynamicTone::Success,
    };
    let sample_apr: LlmPendingApproval = LlmPendingApproval::new(
        "apr-hand-1".to_string(),
        "echo ok".to_string(),
        "check".to_string(),
    );
    let _: &mut HandoverReport = handover
        .set_full_output_markdown("Full handover markdown body.".to_string())
        .set_call_records(vec![sample_call.clone()])
        .set_reasoning_content("Verified everything.".to_string())
        .set_dynamic_blocks(vec![sample_blk.clone()])
        .set_pending_approvals(vec![sample_apr.clone()])
        .set_model_id("gpt-5-handover".to_string())
        .set_prompt_tokens(210)
        .set_completion_tokens(95)
        .set_cache_read_tokens(40);
    apply_handover_to_task_record(&mut task_rec, &handover);
    assert_eq!(
        task_rec.get_full_output_markdown(),
        "Full handover markdown body."
    );
    assert_eq!(task_rec.get_call_records(), &vec![sample_call]);
    assert_eq!(task_rec.get_reasoning_content(), "Verified everything.");
    assert_eq!(task_rec.get_dynamic_blocks(), &vec![sample_blk]);
    assert_eq!(task_rec.get_pending_approvals(), &vec![sample_apr]);
    assert_eq!(task_rec.get_model_id(), "gpt-5-handover");
    assert_eq!(task_rec.get_prompt_tokens(), 210);
    assert_eq!(task_rec.get_completion_tokens(), 95);
    assert_eq!(task_rec.get_cache_read_tokens(), 40);
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let srv_handle: JoinHandle<()> = spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let _: String = drain_http_request(&mut stream);
            let body: String = json!({
                "choices": [{
                    "message": {
                        "role": "assistant",
                        "content": "Contract executed cleanly."
                    }
                }],
                "usage": {"prompt_tokens": 55, "completion_tokens": 12}
            })
            .to_string();
            let reply: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(reply.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        canon_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let profile_model: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "sub-exec-cov".to_string(),
        "Sub Exec Cov".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("http://{addr}/v1"),
        "sk-sub-cov".to_string(),
        "gpt-5-cov".to_string(),
    );
    let model_store: ModelConfigStore =
        ModelConfigStore::new("sub-exec-cov".to_string(), vec![profile_model]);
    let sub_profile: SubAgentProfile = SubAgentProfile::new(
        "cov-worker".to_string(),
        "cov-worker".to_string(),
        "Builder".to_string(),
        SwarmWorkspaceMode::Inherit,
        false,
    );
    let charter: TaskCharter = TaskCharter::new("Verify contract stream".to_string());
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let contract: WorkContract = CoordinationBlackboard::build_subagent_work_contract(
        &sub_profile,
        &charter,
        &bb,
        "task-stream-cov-1",
        "Summarize workspace status",
        Vec::new(),
    );
    let cancel: AtomicBool = AtomicBool::new(false);
    let mut seen_events: usize = 0;
    let report: HandoverReport = AsyncSubAgentScheduler::execute_work_contract_with_events(
        &engine,
        &model_store,
        &sub_profile,
        &contract,
        &bb,
        (None, &cancel),
        |_: LlmStreamEvent| {
            seen_events += 1;
        },
    )
    .expect("execute_work_contract_with_events");
    srv_handle.join().unwrap();
    assert!(
        report
            .effective_full_output()
            .contains("Contract executed cleanly.")
    );
    let _: usize = seen_events;
    let outside_str: String = canon_outside.to_string_lossy().into_owned();
    let esc_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ExecuteCommand {
        command: "pwd".to_string(),
        cwd: Some(outside_str.clone()),
        harness: AgentHarnessKind::Native,
        origin_device: "pc".to_string(),
    });
    let esc_apr_id: String = match esc_resp {
        AgentRpcResponse::CommandResult(out) => {
            assert_eq!(out.get_verdict(), PermissionVerdict::RequireApproval);
            out.pending_approval_id()
                .expect("outside cwd should escalate to approval")
                .to_string()
        }
        other => panic!("expected escalated CommandResult for outside cwd, got {other:?}"),
    };
    let approved_esc: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ResolveApproval {
        approval_id: esc_apr_id,
        approve: true,
        switch_to_yolo: false,
    });
    assert!(matches!(
        approved_esc,
        AgentRpcResponse::CommandResult(ref out) if out.get_verdict() == PermissionVerdict::Allow && out.get_exit_code() == 0
    ));
    let _: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::SetPermissionMode {
        mode: PermissionMode::PlanReadOnly,
    });
    let ro_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ExecuteCommand {
        command: "pwd".to_string(),
        cwd: Some(outside_str),
        harness: AgentHarnessKind::Native,
        origin_device: "pc".to_string(),
    });
    assert!(matches!(ro_resp, AgentRpcResponse::Error { .. }));
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}
