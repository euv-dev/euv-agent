use super::*;

fn read_http_req_body(stream: &mut TcpStream) -> String {
    let mut raw: Vec<u8> = Vec::new();
    let mut chunk: [u8; 8192] = [0_u8; 8192];
    let mut header_end: Option<usize> = None;
    let mut content_len: usize = 0;
    loop {
        let n: usize = match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        raw.extend_from_slice(&chunk[..n]);
        if header_end.is_none()
            && let Some(pos) = raw.windows(4).position(|w: &[u8]| w == b"\r\n\r\n")
        {
            let end_idx: usize = pos + 4;
            header_end = Some(end_idx);
            let header_str: String = String::from_utf8_lossy(&raw[..end_idx]).to_string();
            for line in header_str.lines() {
                if let Some((k, v)) = line.split_once(':')
                    && k.trim().eq_ignore_ascii_case("content-length")
                {
                    content_len = v.trim().parse::<usize>().unwrap_or(0);
                }
            }
        }
        if let Some(end_idx) = header_end
            && raw.len() >= end_idx.saturating_add(content_len)
        {
            break;
        }
    }
    if let Some(end_idx) = header_end {
        String::from_utf8_lossy(&raw[end_idx..]).to_string()
    } else {
        String::from_utf8_lossy(&raw).to_string()
    }
}

fn build_sse_text_response(chunks: &[&str], finish_reason: &str, p_tok: u32, c_tok: u32) -> String {
    let mut out: String = String::new();
    for part in chunks.iter() {
        let frame: Value = serde_json::json!({
            "choices": [{
                "delta": { "content": *part }
            }]
        });
        out.push_str("data: ");
        out.push_str(&to_string(&frame).unwrap());
        out.push_str("\n\n");
    }
    let tail: Value = serde_json::json!({
        "choices": [{
            "delta": {},
            "finish_reason": finish_reason
        }],
        "usage": {
            "prompt_tokens": p_tok,
            "completion_tokens": c_tok
        }
    });
    out.push_str("data: ");
    out.push_str(&to_string(&tail).unwrap());
    out.push_str("\n\ndata: [DONE]\n\n");
    out
}

fn build_sse_tool_calls_response(calls: &[(&str, &str, Value)], p_tok: u32, c_tok: u32) -> String {
    let mut out: String = String::new();
    for (idx, (call_id, name, args_val)) in calls.iter().enumerate() {
        let args_str: String = to_string(args_val).unwrap();
        let split_at: usize = args_str.len() / 2;
        let first_half: &str = if args_str.is_char_boundary(split_at) {
            &args_str[..split_at]
        } else {
            &args_str
        };
        let second_half: &str = if args_str.is_char_boundary(split_at) {
            &args_str[split_at..]
        } else {
            ""
        };
        let head_frame: Value = serde_json::json!({
            "choices": [{
                "delta": {
                    "tool_calls": [{
                        "index": idx,
                        "id": *call_id,
                        "type": "function",
                        "function": {
                            "name": *name,
                            "arguments": first_half
                        }
                    }]
                }
            }]
        });
        out.push_str("data: ");
        out.push_str(&to_string(&head_frame).unwrap());
        out.push_str("\n\n");
        if !second_half.is_empty() {
            let arg_frame: Value = serde_json::json!({
                "choices": [{
                    "delta": {
                        "tool_calls": [{
                            "index": idx,
                            "function": {
                                "arguments": second_half
                            }
                        }]
                    }
                }]
            });
            out.push_str("data: ");
            out.push_str(&to_string(&arg_frame).unwrap());
            out.push_str("\n\n");
        }
    }
    let tail: Value = serde_json::json!({
        "choices": [{
            "delta": {},
            "finish_reason": "tool_calls"
        }],
        "usage": {
            "prompt_tokens": p_tok,
            "completion_tokens": c_tok
        }
    });
    out.push_str("data: ");
    out.push_str(&to_string(&tail).unwrap());
    out.push_str("\n\ndata: [DONE]\n\n");
    out
}

fn spawn_recording_sse_llm_server(
    sse_steps: Vec<String>,
) -> (String, Arc<RwLock<Vec<Value>>>, JoinHandle<()>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: String = format!("http://{}", listener.local_addr().unwrap());
    let recorded: Arc<RwLock<Vec<Value>>> = Arc::new(RwLock::new(Vec::new()));
    let recorded_bg: Arc<RwLock<Vec<Value>>> = Arc::clone(&recorded);
    let handle: JoinHandle<()> = spawn(move || {
        for sse_body in sse_steps.into_iter() {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let req_body: String = read_http_req_body(&mut stream);
            let parsed_req: Value = from_str::<Value>(&req_body).unwrap_or(Value::Null);
            recorded_bg.blocking_write().push(parsed_req);
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{sse_body}",
                sse_body.len()
            );
            let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    (addr, recorded, handle)
}

fn assert_valid_wire_alternation(step_num: usize, payload: &Value, expected_system: &str) {
    let msgs: &Vec<Value> = payload
        .get("messages")
        .and_then(|v: &Value| v.as_array())
        .expect("outbound request must have messages array");
    assert!(
        msgs.len() >= 2,
        "step {step_num} must have system + conversation messages"
    );
    let system_count: usize = msgs
        .iter()
        .filter(|m: &&Value| m.get("role").and_then(|v: &Value| v.as_str()) == Some("system"))
        .count();
    assert!(
        (1..=2).contains(&system_count),
        "step {step_num} must keep static system prefix separate from volatile trailing system block (got {system_count})"
    );
    assert_eq!(
        msgs[0].get("role").and_then(|v: &Value| v.as_str()),
        Some("system"),
        "step {step_num} must begin with system role"
    );
    assert_eq!(
        msgs[0].get("content").and_then(|v: &Value| v.as_str()),
        Some(expected_system),
        "step {step_num} must keep static system prefix bit-exact"
    );
    let mut prev_role: &str = "system";
    let mut seen_non_system: bool = false;
    let mut pending_tool_ids: Vec<String> = Vec::new();
    for (idx, msg) in msgs.iter().enumerate().skip(1) {
        let role: &str = msg
            .get("role")
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("");
        if role == "system" {
            assert!(
                !seen_non_system,
                "step {step_num} msg {idx}: unexpected mid-conversation system message"
            );
            continue;
        }
        seen_non_system = true;
        if role == "tool" {
            assert!(
                prev_role == "assistant" || prev_role == "tool",
                "step {step_num} msg {idx}: tool message must follow assistant or tool, got {prev_role}"
            );
            let call_id: &str = msg
                .get("tool_call_id")
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            assert!(
                !call_id.is_empty(),
                "step {step_num} msg {idx}: missing tool_call_id"
            );
            let pos: Option<usize> = pending_tool_ids
                .iter()
                .position(|id: &String| id == call_id);
            assert!(
                pos.is_some(),
                "step {step_num} msg {idx}: orphaned tool_call_id `{call_id}` not in {pending_tool_ids:?}"
            );
            let _: String = pending_tool_ids.remove(pos.unwrap());
        } else {
            assert!(
                pending_tool_ids.is_empty(),
                "step {step_num} msg {idx}: unfulfilled tool_calls {pending_tool_ids:?} before `{role}`"
            );
            if role == "user" {
                assert_ne!(
                    prev_role, "tool",
                    "step {step_num} msg {idx}: forbidden standalone user message directly after tool"
                );
            }
            if role == "assistant" {
                assert_ne!(
                    prev_role, "assistant",
                    "step {step_num} msg {idx}: consecutive assistant messages violate alternation"
                );
                if let Some(tcs) = msg.get("tool_calls").and_then(|v: &Value| v.as_array()) {
                    for tc in tcs.iter() {
                        if let Some(cid) = tc.get("id").and_then(|v: &Value| v.as_str()) {
                            pending_tool_ids.push(cid.to_string());
                        }
                    }
                }
            }
        }
        prev_role = role;
    }
    assert!(
        pending_tool_ids.is_empty(),
        "step {step_num}: trailing unfulfilled tool_calls {pending_tool_ids:?}"
    );
}

fn wait_until_cond<Pred>(max_ms: u64, mut predicate: Pred) -> bool
where
    Pred: FnMut() -> bool,
{
    let start: Instant = Instant::now();
    let sleeper: Notify = Notify::new();
    let rt: Runtime = Builder::new_current_thread().enable_time().build().unwrap();
    while !predicate() {
        if start.elapsed() >= Duration::from_millis(max_ms) {
            return false;
        }
        drop(rt.block_on(async { timeout(Duration::from_millis(10), sleeper.notified()).await }));
    }
    true
}

#[test]
fn live_15_step_long_running_autonomous_agent_task_over_sse_with_compaction_a2a_and_recovery() {
    let ws: PathBuf = make_temp_dir("live-15step-long-task");
    fs::create_dir_all(ws.join("src")).unwrap();
    let mut big_lib_rs: String =
        String::from("pub const VERSION_TAG: &str = \"TARGET_MARKER_V1\";\n");
    for idx in 0..80usize {
        big_lib_rs.push_str(&format!(
            "pub fn helper_segment_{idx}(input: u64) -> u64 {{ input.wrapping_add({idx}) }}\n"
        ));
    }
    fs::write(ws.join("src/lib.rs"), &big_lib_rs).unwrap();
    fs::write(
        ws.join("README.md"),
        "# Long Task Demo\nContains TARGET_MARKER_V1 for live verification.\n",
    )
    .unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let a2a_card: A2aAgentCard = A2aServerHandle::build_local_agent_card(
        &engine,
        "",
        Some("Remote Audit Peer"),
        Some("Performs live A2A verification tasks"),
    );
    let a2a_executor: A2aTaskExecutor = Arc::new(|task_id: &str, _ctx_id: &str, text: &str| {
        Ok(format!("a2a-audit-pass[{task_id}]: {text}"))
    });
    let mut a2a_server: A2aServerHandle =
        A2aServerHandle::start_server("127.0.0.1:0", a2a_card, None, a2a_executor)
            .expect("start live A2A server");
    let a2a_base_url: String = a2a_server.base_url();
    let sse_steps: Vec<String> = vec![
        build_sse_tool_calls_response(
            &[(
                "call_01",
                TOOL_LIST_DIRECTORY,
                serde_json::json!({"path": "."}),
            )],
            900,
            25,
        ),
        build_sse_tool_calls_response(
            &[(
                "call_02",
                TOOL_SEARCH_FILES,
                serde_json::json!({"query": "TARGET_MARKER_V1"}),
            )],
            1_400,
            30,
        ),
        build_sse_tool_calls_response(
            &[(
                "call_03",
                TOOL_READ_FILE,
                serde_json::json!({"path": "src/lib.rs"}),
            )],
            2_600,
            35,
        ),
        build_sse_tool_calls_response(
            &[
                (
                    "call_04a",
                    TOOL_UPDATE_TASK_CHARTER,
                    serde_json::json!({
                        "goal": "Refactor src/lib.rs to UPDATED_V2, generate src/report.rs, verify via shell, A2A audit, and recurring schedule",
                        "add_constraint": "Zero std::sync::Mutex across runtime",
                        "milestone_id": "m-1",
                        "milestone_title": "Inspect workspace files and read src/lib.rs",
                        "milestone_status": "done",
                        "milestone_evidence": "list_directory, search_files, read_file verified",
                        "fact_key": "workspace.entry",
                        "fact_value": "src/lib.rs contains TARGET_MARKER_V1"
                    }),
                ),
                (
                    "call_04b",
                    TOOL_UPDATE_TASK_CHARTER,
                    serde_json::json!({
                        "add_constraint": "Preserve static system prefix for KV cache",
                        "milestone_id": "m-2",
                        "milestone_title": "Create src/report.rs and patch src/lib.rs",
                        "milestone_status": "in_progress",
                        "add_decision": "Patch VERSION_TAG with edit_file and verify by shell"
                    }),
                ),
                (
                    "call_04c",
                    TOOL_UPDATE_TASK_CHARTER,
                    serde_json::json!({
                        "milestone_id": "m-3",
                        "milestone_title": "Run shell check and A2A remote audit",
                        "milestone_status": "pending"
                    }),
                ),
                (
                    "call_04d",
                    TOOL_UPDATE_TASK_CHARTER,
                    serde_json::json!({
                        "milestone_id": "m-4",
                        "milestone_title": "Arm recurring verification schedule",
                        "milestone_status": "pending"
                    }),
                ),
            ],
            3_400,
            95,
        ),
        build_sse_text_response(&["好的，我先来", "修改代码..."], "stop", 3_900, 18),
        build_sse_tool_calls_response(
            &[(
                "call_06",
                TOOL_WRITE_FILE,
                serde_json::json!({
                    "path": "src/report.rs",
                    "content": "pub const REPORT_STATUS: &str = \"REPORT_READY_V2\";\npub fn report_ok() -> bool { true }\n"
                }),
            )],
            4_400,
            45,
        ),
        build_sse_tool_calls_response(
            &[(
                "call_07",
                TOOL_EDIT_FILE,
                serde_json::json!({
                    "path": "src/lib.rs",
                    "old_text": "NON_EXISTENT_PATTERN_THAT_TRIGGERS_RECOVERY",
                    "new_text": "UPDATED_V2"
                }),
            )],
            5_100,
            40,
        ),
        build_sse_tool_calls_response(
            &[
                (
                    "call_08a",
                    TOOL_EDIT_FILE,
                    serde_json::json!({
                        "path": "src/lib.rs",
                        "old_text": "TARGET_MARKER_V1",
                        "new_text": "UPDATED_V2"
                    }),
                ),
                (
                    "call_08b",
                    TOOL_UPDATE_TASK_CHARTER,
                    serde_json::json!({
                        "milestone_id": "m-2",
                        "milestone_title": "Create src/report.rs and patch src/lib.rs",
                        "milestone_status": "done",
                        "milestone_evidence": "src/report.rs created and src/lib.rs updated to UPDATED_V2"
                    }),
                ),
            ],
            6_200,
            60,
        ),
        build_sse_tool_calls_response(
            &[(
                "call_09",
                TOOL_RUN_COMMAND,
                serde_json::json!({
                    "command": "sh -c \"grep -q UPDATED_V2 src/lib.rs && grep -q REPORT_READY_V2 src/report.rs && echo SHELL_VERIFY_OK\""
                }),
            )],
            8_200,
            40,
        ),
        build_sse_tool_calls_response(
            &[
                (
                    "call_10a",
                    TOOL_EXPAND_TOOLSET,
                    serde_json::json!({"domains": "a2a,schedule"}),
                ),
                (
                    "call_10b",
                    TOOL_UPDATE_TASK_CHARTER,
                    serde_json::json!({
                        "milestone_id": "m-3",
                        "milestone_title": "Run shell check and A2A remote audit",
                        "milestone_status": "in_progress",
                        "milestone_evidence": "SHELL_VERIFY_OK passed; unlocking a2a and schedule domains"
                    }),
                ),
            ],
            3_200,
            50,
        ),
        build_sse_tool_calls_response(
            &[(
                "call_11",
                TOOL_A2A_DISCOVER_AGENT,
                serde_json::json!({"url": a2a_base_url}),
            )],
            3_600,
            30,
        ),
        build_sse_tool_calls_response(
            &[(
                "call_12",
                TOOL_A2A_SEND_TASK,
                serde_json::json!({
                    "peer": a2a_base_url,
                    "message": "audit UPDATED_V2 and src/report.rs",
                    "task_id": "a2a-e2e-task-1",
                    "stream": true
                }),
            )],
            4_100,
            40,
        ),
        build_sse_tool_calls_response(
            &[(
                "call_13",
                TOOL_CLIENT_SCHEDULE_CREATE,
                serde_json::json!({
                    "name": "Nightly E2E Guard",
                    "prompt": "verify UPDATED_V2 and REPORT_READY_V2",
                    "interval_secs": 1800
                }),
            )],
            4_500,
            40,
        ),
        build_sse_tool_calls_response(
            &[
                (
                    "call_14a",
                    TOOL_UPDATE_TASK_CHARTER,
                    serde_json::json!({
                        "milestone_id": "m-3",
                        "milestone_title": "Run shell check and A2A remote audit",
                        "milestone_status": "done",
                        "milestone_evidence": "SHELL_VERIFY_OK and a2a-audit-pass[a2a-e2e-task-1]"
                    }),
                ),
                (
                    "call_14b",
                    TOOL_UPDATE_TASK_CHARTER,
                    serde_json::json!({
                        "milestone_id": "m-4",
                        "milestone_title": "Arm recurring verification schedule",
                        "milestone_status": "done",
                        "milestone_evidence": "Nightly E2E Guard schedule armed"
                    }),
                ),
            ],
            4_900,
            55,
        ),
        build_sse_text_response(
            &[
                "全部 4 个里程碑已完成：",
                "src/lib.rs 已更新为 UPDATED_V2，src/report.rs 已生成，Shell 校验与 A2A 远端审计均通过，定时守护任务已创建。",
            ],
            "stop",
            5_200,
            48,
        ),
    ];
    let (mock_url, recorded_reqs, srv_handle): (String, Arc<RwLock<Vec<Value>>>, JoinHandle<()>) =
        spawn_recording_sse_llm_server(sse_steps);
    let mut profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "e2e-sse-15".to_string(),
        "Live SSE 15-Step".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{mock_url}/v1"),
        "sk-live-e2e".to_string(),
        "live-e2e-coder".to_string(),
    );
    let _: &mut ModelProviderProfile = profile.set_context_window(10_000);
    let captured_cc: Arc<RwLock<Vec<ClientControlAction>>> = Arc::new(RwLock::new(Vec::new()));
    let captured_cc_bg: Arc<RwLock<Vec<ClientControlAction>>> = Arc::clone(&captured_cc);
    let cc_handler: ClientControlHandler = Arc::new(
        move |action: ClientControlAction| -> Result<Value, String> {
            let tool: &'static str = action.tool_name();
            captured_cc_bg.blocking_write().push(action);
            Ok(serde_json::json!({"ok": true, "applied": tool}))
        },
    );
    let mut charter: TaskCharter = TaskCharter::default();
    let blackboard: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel: AtomicBool = AtomicBool::new(false);
    let mut streamed_deltas: Vec<String> = Vec::new();
    let mut charter_updates: usize = 0;
    let turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Complete the multi-file refactor of src/lib.rs and generate src/report.rs with full verification."
                .to_string(),
        )],
        (&[], Some("Stay thorough and verify every edit."), Some(&cc_handler)),
        (&mut charter, &blackboard, AgentCoordinationRole::Builder, 15, 75),
        (
            &cancel,
            |ev: LlmStreamEvent| match ev {
                LlmStreamEvent::Delta(chunk) => streamed_deltas.push(chunk),
                LlmStreamEvent::CharterUpdated(_) => charter_updates = charter_updates.saturating_add(1),
                _ => {}
            },
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("15-step coordinated SSE turn must succeed");
    srv_handle.join().unwrap();
    let reqs: Vec<Value> = recorded_reqs.blocking_read().clone();
    assert_eq!(reqs.len(), 15, "must execute all 15 live HTTP/SSE steps");
    let expected_sys: String = reqs[0]["messages"][0]["content"]
        .as_str()
        .unwrap()
        .to_string();
    for (idx, req_payload) in reqs.iter().enumerate() {
        assert_valid_wire_alternation(idx + 1, req_payload, &expected_sys);
    }
    let step6_json: String = to_string(&reqs[5]).unwrap();
    assert!(
        step6_json.contains("好的，我先来修改代码...")
            && step6_json.contains(MSG_CONTINUE_PREMATURE_PROMPT),
        "step 6 must reflect Auto-Continuation Guard resuming after step 5 premature stop"
    );
    let step8_json: String = to_string(&reqs[7]).unwrap();
    assert!(
        step8_json.contains("Recovery coach"),
        "step 8 must receive Recovery coach hint from intentional step 7 edit_file mismatch"
    );
    let step10_msgs: &Vec<Value> = reqs[9]["messages"].as_array().unwrap();
    let step10_compact_msg: &str = step10_msgs
        .iter()
        .find(|m: &&Value| m.get("role").and_then(|v: &Value| v.as_str()) != Some("system"))
        .and_then(|m: &Value| m.get("content"))
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("");
    assert!(
        step10_compact_msg.contains(COMPACT_LLM_SUMMARY_PREFIX),
        "step 10 must trigger mid-turn Charter-Preserving Compaction after 82% occupancy"
    );
    assert!(
        step10_compact_msg.contains("Refactor src/lib.rs to UPDATED_V2"),
        "TaskCharter goal must survive compaction 100%"
    );
    assert!(
        step10_compact_msg.contains("Zero std::sync::Mutex across runtime"),
        "TaskCharter hard constraints must survive compaction 100%"
    );
    assert!(
        step10_compact_msg.contains("m-1") && step10_compact_msg.contains("m-4"),
        "TaskCharter milestones must survive compaction 100%"
    );
    let base_tools: &[Value] = reqs[0]
        .get(JKEY_TOOLS)
        .and_then(|v: &Value| v.as_array())
        .unwrap();
    let base_tools_json: String = to_string(base_tools).unwrap();
    for req_payload in reqs.iter().skip(1) {
        assert_eq!(
            to_string(req_payload.get(JKEY_TOOLS).unwrap()).unwrap(),
            base_tools_json,
            "frozen top-level tool schemas must remain byte-identical across the long-running trace"
        );
    }
    let base_tool_names: Vec<String> = base_tools
        .iter()
        .filter_map(|t: &Value| {
            t.pointer(JPTR_FUNCTION_NAME)
                .and_then(|v: &Value| v.as_str())
                .map(str::to_string)
        })
        .collect();
    for core_tool in [TOOL_TOOL_SEARCH, TOOL_MCP_INVOKE] {
        assert!(
            base_tool_names.iter().any(|n: &String| n == core_tool),
            "first request must expose deferred-discovery core tool {core_tool}"
        );
    }
    for deferred_tool in [
        TOOL_A2A_DISCOVER_AGENT,
        TOOL_A2A_SEND_TASK,
        TOOL_CLIENT_SCHEDULE_CREATE,
    ] {
        assert!(
            !base_tool_names.iter().any(|n: &String| n == deferred_tool),
            "extended tool {deferred_tool} must remain deferred out of top-level tools"
        );
    }
    let metrics: &CoordinationMetrics = turn.get_coordination_metrics();
    assert!(
        charter.get_compaction_count() >= 1,
        "charter compaction count must increment"
    );
    assert!(
        metrics.get_compaction_tokens_saved() > 0,
        "compaction_tokens_saved must be > 0"
    );
    assert!(
        metrics.get_schema_tokens_saved() > 0,
        "deferred extended domains must save schema tokens prior to expansion"
    );
    assert!(
        metrics.get_active_tool_count() <= metrics.get_total_tool_count(),
        "active tool count must not exceed total catalog count"
    );
    assert!(
        metrics.get_prompt_refresh_count() >= 1,
        "mid-turn compaction must flush and increment prompt_refresh_count"
    );
    assert!(
        metrics.get_folded_tokens_saved() > 0,
        "folded_tokens_saved must be > 0"
    );
    assert_eq!(metrics.get_tool_calls_attempted(), 19);
    assert_eq!(metrics.get_tool_calls_succeeded(), 18);
    assert!(charter_updates >= 5);
    assert!(!streamed_deltas.is_empty());
    assert!(turn.get_workspace_mutated());
    assert!(
        turn.get_assistant_markdown()
            .contains("全部 4 个里程碑已完成")
    );
    let final_lib: String = fs::read_to_string(ws.join("src/lib.rs")).unwrap();
    assert!(final_lib.contains("UPDATED_V2"));
    assert!(!final_lib.contains("TARGET_MARKER_V1"));
    let final_report: String = fs::read_to_string(ws.join("src/report.rs")).unwrap();
    assert!(final_report.contains("REPORT_READY_V2"));
    assert_eq!(charter.get_milestones().len(), 4);
    assert!(
        charter
            .get_milestones()
            .iter()
            .all(|m: &CharterMilestone| m.get_status() == MilestoneStatus::Done),
        "all 4 milestones must be Done"
    );
    assert_eq!(charter.milestone_progress(), (4, 4));
    let a2a_stored: A2aTask = a2a_server
        .task_store()
        .get_task("a2a-e2e-task-1")
        .expect("live A2A server must record delegated task");
    assert_eq!(a2a_stored.get_status().get_state(), A2aTaskState::Completed);
    assert!(
        a2a_stored
            .primary_output_text()
            .contains("a2a-audit-pass[a2a-e2e-task-1]")
    );
    let cc_actions: Vec<ClientControlAction> = captured_cc.blocking_read().clone();
    assert_eq!(cc_actions.len(), 1);
    assert_eq!(
        cc_actions[0],
        ClientControlAction::ScheduleCreate {
            name: "Nightly E2E Guard".to_string(),
            prompt: "verify UPDATED_V2 and REPORT_READY_V2".to_string(),
            interval_secs: 1800,
            enabled: true,
        }
    );
    let records: &Vec<AgentCallRecord> = turn.get_call_records();
    assert_eq!(records.len(), 19);
    assert_eq!(
        records
            .iter()
            .filter(|r: &&AgentCallRecord| r.get_status() == AgentCallStatus::Succeeded)
            .count(),
        18
    );
    assert_eq!(
        records
            .iter()
            .filter(|r: &&AgentCallRecord| r.get_status() == AgentCallStatus::Failed)
            .count(),
        1
    );
    let trace_spans: &[DynamicTraceSpan] = turn.get_trace_spans();
    assert_eq!(trace_spans.len(), 34);
    assert_eq!(
        trace_spans
            .iter()
            .filter(|span: &&DynamicTraceSpan| span.get_name().starts_with("llm.step."))
            .count(),
        15
    );
    assert_eq!(
        trace_spans
            .iter()
            .filter(|span: &&DynamicTraceSpan| span.get_name().starts_with("tool."))
            .count(),
        19
    );
    assert!(trace_spans.iter().any(|span: &DynamicTraceSpan| {
        span.get_name() == "tool.edit_file" && span.get_tone() == DynamicTone::Warning
    }));
    let mut previous_offset: f32 = 0.0;
    for span in trace_spans.iter() {
        assert!(span.get_duration_ms().is_finite() && span.get_duration_ms() >= 0.0);
        assert!(span.get_offset_frac().is_finite());
        assert!(span.get_width_frac().is_finite());
        assert!((0.0..=1.0).contains(&span.get_offset_frac()));
        assert!((0.0..=1.0).contains(&span.get_width_frac()));
        assert!(span.get_offset_frac() >= previous_offset);
        previous_offset = span.get_offset_frac();
    }
    assert!(records.iter().any(|r: &AgentCallRecord| {
        r.get_category() == AgentCallCategory::ToolCall
            && r.get_source_label() == CALL_SOURCE_BUILTIN
            && r.get_status() == AgentCallStatus::Succeeded
    }));
    assert!(records.iter().any(|r: &AgentCallRecord| {
        r.get_name() == TOOL_EDIT_FILE && r.get_status() == AgentCallStatus::Failed
    }));
    assert!(records.iter().any(|r: &AgentCallRecord| {
        r.get_category() == AgentCallCategory::ToolCall
            && r.get_source_label() == CALL_SOURCE_A2A
            && r.get_name() == TOOL_A2A_DISCOVER_AGENT
            && r.get_status() == AgentCallStatus::Succeeded
    }));
    assert!(records.iter().any(|r: &AgentCallRecord| {
        r.get_category() == AgentCallCategory::ToolCall
            && r.get_source_label() == CALL_SOURCE_A2A
            && r.get_name() == TOOL_A2A_SEND_TASK
            && r.get_status() == AgentCallStatus::Succeeded
    }));
    assert!(records.iter().any(|r: &AgentCallRecord| {
        r.get_category() == AgentCallCategory::ClientControl
            && r.get_name() == TOOL_CLIENT_SCHEDULE_CREATE
            && r.get_status() == AgentCallStatus::Succeeded
    }));
    a2a_server.stop();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn live_long_running_background_scheduler_stress_concurrency_coalescing_timeout_retry_and_checkpoints()
 {
    let engine: LongRunningScheduleEngine = LongRunningScheduleEngine::with_timeout_cap_ms(3, 140);
    let mut task_a: ScheduledAgentTask = ScheduledAgentTask::new(
        "stress-ckpt".to_string(),
        "Checkpoint Stress".to_string(),
        "run checkpointed pipeline".to_string(),
        60,
        true,
    )
    .with_long_run_policy(60, 2, 15, ScheduleOverlapPolicy::SkipIfRunning);
    let _: &mut ScheduledAgentTask = task_a.set_next_run_epoch_secs(1_000);
    let mut task_b: ScheduledAgentTask = ScheduledAgentTask::new(
        "stress-coalesce".to_string(),
        "Coalesce Stress".to_string(),
        "run coalesced pipeline".to_string(),
        60,
        true,
    )
    .with_long_run_policy(60, 1, 15, ScheduleOverlapPolicy::QueueOne);
    let _: &mut ScheduledAgentTask = task_b.set_next_run_epoch_secs(1_000);
    let mut task_c: ScheduledAgentTask = ScheduledAgentTask::new(
        "stress-retry".to_string(),
        "Retry Stress".to_string(),
        "run flaky pipeline".to_string(),
        300,
        true,
    )
    .with_long_run_policy(10, 2, 20, ScheduleOverlapPolicy::SkipIfRunning);
    let _: &mut ScheduledAgentTask = task_c.set_next_run_epoch_secs(1_000);
    engine.sync_tasks(vec![task_a, task_b, task_c]);
    let b_started: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let b_release: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let b_runs: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let c_attempt_counter: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let peak_concurrent: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let active_now: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let make_runner = |bs: Arc<AtomicBool>,
                       br: Arc<AtomicBool>,
                       brun: Arc<AtomicU64>,
                       c_cnt: Arc<AtomicU64>,
                       peak: Arc<AtomicU64>,
                       act: Arc<AtomicU64>| {
        move |ctx: ScheduleRunContext| -> Result<ScheduleRunOutput, String> {
            let cur: u64 = act.fetch_add(1, Ordering::SeqCst) + 1;
            let _ = peak.fetch_max(cur, Ordering::SeqCst);
            let res: Result<ScheduleRunOutput, String> = match ctx.get_task_id().as_str() {
                "stress-ckpt" => {
                    ctx.emit_progress("phase 1/2 scanning".to_string());
                    ctx.emit_progress("phase 2/2 persisting".to_string());
                    let prev_seen: bool = ctx.effective_prompt().contains("ckpt-run-");
                    let next_ckpt: String = if prev_seen {
                        "ckpt-run-continued".to_string()
                    } else {
                        "ckpt-run-0".to_string()
                    };
                    Ok(ScheduleRunOutput::with_checkpoint(
                        "checkpointed ok".to_string(),
                        next_ckpt,
                    ))
                }
                "stress-coalesce" => {
                    let count: u64 = brun.fetch_add(1, Ordering::SeqCst) + 1;
                    if count == 1 {
                        bs.store(true, Ordering::SeqCst);
                        ctx.emit_progress("coalesce run 1 holding slot".to_string());
                        let sleeper: Notify = Notify::new();
                        let rt: Runtime =
                            Builder::new_current_thread().enable_time().build().unwrap();
                        while !br.load(Ordering::SeqCst) && !ctx.is_cancelled() {
                            drop(rt.block_on(async {
                                timeout(Duration::from_millis(10), sleeper.notified()).await
                            }));
                        }
                    }
                    Ok(ScheduleRunOutput::from_text(format!(
                        "coalesce run {count} done"
                    )))
                }
                "stress-retry" => {
                    let attempt_no: u64 = c_cnt.fetch_add(1, Ordering::SeqCst) + 1;
                    if attempt_no <= 2 {
                        let sleeper: Notify = Notify::new();
                        let rt: Runtime =
                            Builder::new_current_thread().enable_time().build().unwrap();
                        let start: Instant = Instant::now();
                        while !ctx.is_cancelled() && start.elapsed() < Duration::from_secs(2) {
                            drop(rt.block_on(async {
                                timeout(Duration::from_millis(10), sleeper.notified()).await
                            }));
                        }
                        Ok(ScheduleRunOutput::from_text("timed out worker".to_string()))
                    } else {
                        ctx.emit_progress("retry attempt 2 recovered".to_string());
                        Ok(ScheduleRunOutput::with_checkpoint(
                            "recovered on retry 2".to_string(),
                            "retry-recovered".to_string(),
                        ))
                    }
                }
                other => Err(format!("unexpected task {other}")),
            };
            let _: u64 = act.fetch_sub(1, Ordering::SeqCst);
            res
        }
    };
    let initial_dispatched: Vec<String> = engine.poll_due_tasks(
        1_000,
        make_runner(
            b_started.clone(),
            b_release.clone(),
            b_runs.clone(),
            c_attempt_counter.clone(),
            peak_concurrent.clone(),
            active_now.clone(),
        ),
    );
    assert_eq!(initial_dispatched.len(), 3);
    assert!(wait_until_cond(2_000, || b_started.load(Ordering::SeqCst)));
    assert!(wait_until_cond(2_500, || !engine.is_task_running("stress-ckpt")));
    for missed_epoch in [1_060u64, 1_120, 1_180, 1_240, 1_300] {
        let _: Vec<String> = engine.poll_due_tasks(
            missed_epoch,
            make_runner(
                b_started.clone(),
                b_release.clone(),
                b_runs.clone(),
                c_attempt_counter.clone(),
                peak_concurrent.clone(),
                active_now.clone(),
            ),
        );
    }
    assert!(engine.has_queued_follow_up("stress-coalesce"));
    b_release.store(true, Ordering::SeqCst);
    assert!(wait_until_cond(2_500, || !engine.is_task_running("stress-coalesce")));
    let after_release: Vec<String> = engine.poll_due_tasks(
        1_310,
        make_runner(
            b_started.clone(),
            b_release.clone(),
            b_runs.clone(),
            c_attempt_counter.clone(),
            peak_concurrent.clone(),
            active_now.clone(),
        ),
    );
    assert!(
        after_release
            .iter()
            .any(|id: &String| id.contains("stress-coalesce"))
    );
    assert!(wait_until_cond(2_500, || !engine.is_task_running("stress-coalesce")));
    assert_eq!(b_runs.load(Ordering::SeqCst), 2);
    assert!(!engine.has_queued_follow_up("stress-coalesce"));
    assert!(wait_until_cond(2_500, || engine.running_count() == 0));
    let snap_mid: Vec<ScheduledAgentTask> = engine.tasks_snapshot();
    let retry_task: &ScheduledAgentTask = snap_mid
        .iter()
        .find(|t: &&ScheduledAgentTask| t.get_id() == "stress-retry")
        .unwrap();
    let retry_epoch: u64 = retry_task.get_next_run_epoch_secs();
    let _: Vec<String> = engine.poll_due_tasks(
        retry_epoch,
        make_runner(
            b_started.clone(),
            b_release.clone(),
            b_runs.clone(),
            c_attempt_counter.clone(),
            peak_concurrent.clone(),
            active_now.clone(),
        ),
    );
    assert!(wait_until_cond(2_500, || engine.running_count() == 0));
    let snap_retry2: Vec<ScheduledAgentTask> = engine.tasks_snapshot();
    let retry_task_2: &ScheduledAgentTask = snap_retry2
        .iter()
        .find(|t: &&ScheduledAgentTask| t.get_id() == "stress-retry")
        .unwrap();
    if retry_task_2.get_consecutive_failures() > 0 {
        let retry_epoch_2: u64 = retry_task_2.get_next_run_epoch_secs();
        let _: Vec<String> = engine.poll_due_tasks(
            retry_epoch_2,
            make_runner(
                b_started.clone(),
                b_release.clone(),
                b_runs.clone(),
                c_attempt_counter.clone(),
                peak_concurrent.clone(),
                active_now.clone(),
            ),
        );
        assert!(wait_until_cond(2_500, || engine.running_count() == 0));
    }
    for run_idx in 0..14u64 {
        let epoch: u64 = 5_000 + run_idx * 100;
        let _: Vec<String> = engine.poll_due_tasks(epoch, move |ctx: ScheduleRunContext| {
            ctx.emit_progress(format!("ring run {run_idx}"));
            Ok(ScheduleRunOutput::with_checkpoint(
                format!("ring output {run_idx}"),
                format!("ckpt-run-{run_idx}"),
            ))
        });
        assert!(wait_until_cond(2_500, || engine.running_count() == 0));
    }
    let final_snap: Vec<ScheduledAgentTask> = engine.tasks_snapshot();
    let ckpt_task: &ScheduledAgentTask = final_snap
        .iter()
        .find(|t: &&ScheduledAgentTask| t.get_id() == "stress-ckpt")
        .unwrap();
    assert_eq!(
        ckpt_task.get_run_history().len(),
        SCHEDULE_RUN_HISTORY_CAPACITY
    );
    assert_eq!(ckpt_task.get_checkpoint_summary(), "ckpt-run-13");
    let final_retry: &ScheduledAgentTask = final_snap
        .iter()
        .find(|t: &&ScheduledAgentTask| t.get_id() == "stress-retry")
        .unwrap();
    assert_eq!(final_retry.get_consecutive_failures(), 0);
    assert!(
        final_retry
            .get_run_history()
            .iter()
            .any(|r: &ScheduledTaskRunRecord| r.get_state() == ScheduledTaskRunState::TimedOut)
    );
    assert!(
        final_retry
            .get_run_history()
            .iter()
            .any(|r: &ScheduledTaskRunRecord| r.get_state() == ScheduledTaskRunState::Succeeded)
    );
    let events: Vec<ScheduleEngineEvent> = engine.drain_events();
    assert!(
        events
            .iter()
            .any(|e: &ScheduleEngineEvent| matches!(e, ScheduleEngineEvent::Progress { .. }))
    );
    assert!(
        events
            .iter()
            .any(|e: &ScheduleEngineEvent| matches!(e, ScheduleEngineEvent::RetryScheduled { .. }))
    );
    assert!(peak_concurrent.load(Ordering::SeqCst) >= 2);
}

#[test]
fn live_a2a_protocol_full_end_to_end_discovery_auth_send_sse_stream_get_cancel_and_concurrency() {
    let ws: PathBuf = make_temp_dir("live-a2a-full");
    let skill_dir: PathBuf = ws.join(".agents/skills/rust-qa");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: rust-qa\ndescription: Audits Rust workspaces end-to-end\n---\n# Rust QA\n",
    )
    .unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let card: A2aAgentCard = A2aServerHandle::build_local_agent_card(
        &engine,
        "",
        Some("Live Verification A2A Node"),
        Some("Full A2A v0.3.0 loopback verifier"),
    );
    let executor: A2aTaskExecutor = Arc::new(|task_id: &str, ctx_id: &str, text: &str| {
        Ok(format!("live-a2a[{task_id}|{ctx_id}]: {text}"))
    });
    let mut server: A2aServerHandle = A2aServerHandle::start_server(
        "127.0.0.1:0",
        card,
        Some("live-bearer-99".to_string()),
        executor,
    )
    .expect("start live A2A server");
    let base_url: String = server.base_url();
    let discovered: A2aAgentCard =
        A2aServerHandle::discover_agent_card(&base_url, None).expect("discover agent card");
    assert_eq!(discovered.get_name(), "Live Verification A2A Node");
    assert!(discovered.get_capabilities().get_streaming());
    assert!(
        discovered
            .get_skills()
            .iter()
            .any(|s: &A2aAgentSkill| s.get_id() == "rust-qa")
    );
    let http_client: HttpClient = HttpClient::builder().build();
    let alt_card_resp: HttpResponse = http_client
        .get(format!("{base_url}/.well-known/agent-card.json"))
        .send()
        .expect("fetch fallback agent-card.json");
    assert_eq!(alt_card_resp.get_status_code(), 200);
    let bad_peer: A2aPeerProfile = A2aPeerProfile::create(
        "unauth".to_string(),
        "Unauth".to_string(),
        base_url.clone(),
        "wrong-bearer".to_string(),
    );
    let auth_err: String = send_a2a_message(&bad_peer, "blocked", None, None).unwrap_err();
    assert!(auth_err.contains("401"));
    let mut authed_peer: A2aPeerProfile = A2aPeerProfile::create(
        "live-peer".to_string(),
        "Live Peer".to_string(),
        base_url.clone(),
        "live-bearer-99".to_string(),
    );
    let _: &mut A2aPeerProfile = authed_peer.set_card(Some(discovered));
    let mut handles: Vec<JoinHandle<A2aTask>> = Vec::new();
    for idx in 0..4usize {
        let p_clone: A2aPeerProfile = authed_peer.clone();
        handles.push(spawn(move || {
            send_a2a_message(
                &p_clone,
                &format!("concurrent-job-{idx}"),
                Some(&format!("t-conc-{idx}")),
                Some("ctx-conc"),
            )
            .expect("concurrent message/send succeeds")
        }));
    }
    for (idx, h) in handles.into_iter().enumerate() {
        let task: A2aTask = h.join().unwrap();
        assert_eq!(task.get_status().get_state(), A2aTaskState::Completed);
        assert_eq!(
            task.primary_output_text(),
            format!("live-a2a[t-conc-{idx}|ctx-conc]: concurrent-job-{idx}")
        );
    }
    let fetched: A2aTask = get_a2a_task(&authed_peer, "t-conc-2").expect("tasks/get succeeds");
    assert_eq!(fetched.get_id(), "t-conc-2");
    assert_eq!(fetched.get_status().get_state(), A2aTaskState::Completed);
    let mut sse_events: Vec<A2aStreamEvent> = Vec::new();
    let streamed: A2aTask = A2aServerHandle::stream_message(
        &authed_peer,
        "streamed-live-check",
        Some("t-stream-live"),
        Some("ctx-stream-live"),
        |ev: &A2aStreamEvent| sse_events.push(ev.clone()),
    )
    .expect("message/stream SSE succeeds");
    assert_eq!(streamed.get_status().get_state(), A2aTaskState::Completed);
    assert_eq!(
        streamed.primary_output_text(),
        "live-a2a[t-stream-live|ctx-stream-live]: streamed-live-check"
    );
    assert!(sse_events.len() >= 3);
    assert!(sse_events.iter().any(|ev: &A2aStreamEvent| matches!(
        ev,
        A2aStreamEvent::ArtifactUpdate {
            last_chunk: true,
            ..
        }
    )));
    assert!(sse_events.iter().any(|ev: &A2aStreamEvent| matches!(
        ev,
        A2aStreamEvent::StatusUpdate { is_final: true, .. }
    )));
    let active_task: A2aTask = A2aTask::create(
        "t-cancel-me".to_string(),
        "ctx-cancel".to_string(),
        A2aTaskStatus::create(
            A2aTaskState::Working,
            None,
            A2aServerHandle::current_timestamp(),
        ),
        Vec::new(),
        Vec::new(),
    );
    server.task_store().upsert_task(active_task);
    let canceled: A2aTask =
        cancel_a2a_task(&authed_peer, "t-cancel-me").expect("tasks/cancel active task");
    assert_eq!(canceled.get_status().get_state(), A2aTaskState::Canceled);
    server.stop();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn live_skills_url_redirect_conflict_refetch_delete_and_voice_range_redirect_downloader() {
    let ws: PathBuf = make_temp_dir("live-skills-voice-ws");
    let home: PathBuf = make_temp_dir("live-skills-voice-home");
    let reg_path: PathBuf = home.join(".euv-agent/skill_sources.json");
    let skill_body: Arc<RwLock<String>> = Arc::new(RwLock::new(
        "---\nname: live-audit\ndescription: Audit Skill V1\n---\n# Audit V1\nCheck everything.\n"
            .to_string(),
    ));
    let mut voice_blob: Vec<u8> = Vec::with_capacity(96 * 1024);
    for idx in 0..(96 * 1024usize) {
        voice_blob.push((idx % 251) as u8);
    }
    let voice_blob_srv: Vec<u8> = voice_blob.clone();
    let skill_body_srv: Arc<RwLock<String>> = Arc::clone(&skill_body);
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let srv_handle: JoinHandle<()> = spawn(move || {
        loop {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let mut buf: [u8; 4096] = [0u8; 4096];
            let n: usize = stream.read(&mut buf).unwrap_or(0);
            let req_text: String = String::from_utf8_lossy(&buf[..n]).to_string();
            let first_line: &str = req_text.lines().next().unwrap_or("");
            if first_line.contains("/quit") {
                let _: Result<(), io::Error> = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                );
                break;
            }
            if first_line.contains("/skill-redirect") {
                let _: Result<(), io::Error> = stream.write_all(
                    b"HTTP/1.1 302 Found\r\nLocation: /raw/live-audit/SKILL.md\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
            } else if first_line.contains("/raw/live-audit/SKILL.md") {
                let body: String = skill_body_srv.blocking_read().clone();
                let resp: String = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/markdown; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
            } else if first_line.contains("/voice-redirect") {
                let _: Result<(), io::Error> = stream.write_all(
                    b"HTTP/1.1 302 Found\r\nLocation: /voice/model.bin\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
            } else if first_line.contains("/voice/model.bin") {
                let total: usize = voice_blob_srv.len();
                let range_hdr: Option<String> = req_text.lines().find_map(|line: &str| {
                    let (k, v): (&str, &str) = line.split_once(':')?;
                    if k.trim().eq_ignore_ascii_case("range") {
                        Some(v.trim().to_string())
                    } else {
                        None
                    }
                });
                if let Some(range_val) = range_hdr
                    && let Some(spec) = range_val.strip_prefix("bytes=")
                    && let Some((s_str, e_str)) = spec.split_once('-')
                {
                    let start: usize = s_str.parse::<usize>().unwrap_or(0).min(total);
                    let req_end: usize = e_str
                        .parse::<usize>()
                        .unwrap_or(total.saturating_sub(1))
                        .min(total.saturating_sub(1));
                    let slice_end: usize = req_end
                        .min(start.saturating_add(32_767))
                        .min(total.saturating_sub(1));
                    let slice: &[u8] = &voice_blob_srv[start..=slice_end];
                    let hdr: String = format!(
                        "HTTP/1.1 206 Partial Content\r\nContent-Type: application/octet-stream\r\nContent-Range: bytes {start}-{slice_end}/{total}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        slice.len()
                    );
                    let _: Result<(), io::Error> = stream.write_all(hdr.as_bytes());
                    let _: Result<(), io::Error> = stream.write_all(slice);
                } else {
                    let hdr: String = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {total}\r\nConnection: close\r\n\r\n"
                    );
                    let _: Result<(), io::Error> = stream.write_all(hdr.as_bytes());
                    let _: Result<(), io::Error> = stream.write_all(&voice_blob_srv);
                }
            } else {
                let _: Result<(), io::Error> = stream.write_all(
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
            }
            let _: Result<(), io::Error> = stream.flush();
        }
    });
    let base: String = format!("http://{addr}");
    let store: DotAgentsSkillStore =
        DotAgentsSkillStore::new(ws.clone(), Some(home.clone()), reg_path);
    let first_fetch: SkillFetchOutcome = store
        .fetch_from_url(
            &format!("{base}/skill-redirect"),
            SkillInstallScope::WorkspaceDotAgents,
            None,
        )
        .expect("fetch skill via 302 redirect");
    assert_eq!(first_fetch.managed_item().unwrap().get_name(), "live-audit");
    let conflict_fetch: SkillFetchOutcome = store
        .fetch_from_url(
            &format!("{base}/skill-redirect"),
            SkillInstallScope::WorkspaceDotAgents,
            None,
        )
        .expect("second fetch triggers collision");
    assert!(conflict_fetch.is_conflict());
    let conflict: SkillNameConflict = conflict_fetch.conflict_ref().unwrap().clone();
    let renamed: ManagedSkillItem = store
        .resolve_conflict(&conflict, SkillCollisionResolution::AutoRename)
        .unwrap()
        .unwrap();
    assert_eq!(renamed.get_name(), "live-audit-2");
    {
        let mut guard: RwLockWriteGuard<'_, String> = skill_body.blocking_write();
        *guard = "---\nname: live-audit\ndescription: Audit Skill V2\n---\n# Audit V2\nUpdated.\n"
            .to_string();
    }
    let refetched: ManagedSkillItem = store
        .refetch_and_overwrite("live-audit-2", SkillInstallScope::WorkspaceDotAgents)
        .expect("refetch renamed skill");
    assert_eq!(refetched.get_name(), "live-audit-2");
    assert_eq!(refetched.get_description(), "Audit Skill V2");
    assert!(
        fs::read_to_string(ws.join(".agents/skills/live-audit-2/SKILL.md"))
            .unwrap()
            .contains("# Audit V2")
    );
    store
        .delete_skill("live-audit-2", SkillInstallScope::WorkspaceDotAgents)
        .expect("delete renamed skill");
    assert!(!ws.join(".agents/skills/live-audit-2").exists());
    let voice_dest: PathBuf = ws.join("voice-dl/model.bin");
    let mut progress_ticks: usize = 0;
    let mut last_bytes: u64 = 0;
    download_url_to_file_with_progress(
        &format!("{base}/voice-redirect"),
        &voice_dest,
        &mut |done: u64, _total: Option<u64>, _stage: &str| {
            progress_ticks = progress_ticks.saturating_add(1);
            last_bytes = done;
        },
    )
    .expect("download voice blob via 302 + Range chunks");
    let downloaded_bytes: Vec<u8> = fs::read(&voice_dest).unwrap();
    assert_eq!(downloaded_bytes, voice_blob);
    assert!(progress_ticks >= 1);
    assert_eq!(last_bytes, voice_blob.len() as u64);
    if let Ok(mut quit_stream) = TcpStream::connect(addr) {
        let _: Result<(), io::Error> =
            quit_stream.write_all(b"GET /quit HTTP/1.1\r\nHost: localhost\r\n\r\n");
    }
    let _: Result<(), Box<dyn Any + Send>> = srv_handle.join();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn wave8_multistep_delivery_anthropic_openai_and_gemini_live_loopback_sse() {
    let ws: PathBuf = make_temp_dir("wave8-wire-delivery");
    fs::create_dir_all(ws.join("src")).unwrap();
    fs::write(
        ws.join("src/main.rs"),
        "fn main() {\n    println!(\"WAVE8_FRESH_READ_TOKEN_991\");\n}\n",
    )
    .unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let anth_step1: String = [
        "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_w8_1\",\"usage\":{\"input_tokens\":120,\"cache_creation_input_tokens\":400,\"cache_read_input_tokens\":1800}}}\n\n",
        "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\"}}\n\n",
        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"Inspecting \"}}\n\n",
        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"./src/main.rs first.\"}}\n\n",
        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"sig-anth-w8-001\"}}\n\n",
        "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
        "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_w8_1\",\"name\":\"read_file\",\"input\":{}}}\n\n",
        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"path\\\":\\\"./src/main.rs\\\"}\"}}\n\n",
        "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":1}\n\n",
        "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"},\"usage\":{\"output_tokens\":48}}\n\n",
        "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n",
    ]
    .concat();
    let anth_step2: String = [
        "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_w8_2\",\"usage\":{\"input_tokens\":140,\"cache_creation_input_tokens\":0,\"cache_read_input_tokens\":2200}}}\n\n",
        "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\"}}\n\n",
        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"Verified fresh token in main.rs.\"}}\n\n",
        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"signature_delta\",\"signature\":\"sig-anth-w8-002\"}}\n\n",
        "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
        "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"text_delta\",\"text\":\"Anthropic verified: WAVE8_FRESH_READ_TOKEN_991\"}}\n\n",
        "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":1}\n\n",
        "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":32}}\n\n",
        "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n",
    ]
    .concat();
    let (anth_url, anth_reqs, anth_srv): (String, Arc<RwLock<Vec<Value>>>, JoinHandle<()>) =
        spawn_recording_sse_llm_server(vec![anth_step1, anth_step2]);
    let anth_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "w8-anth".to_string(),
        "Wave8 Anthropic".to_string(),
        ProviderWireApi::AnthropicMessages,
        format!("{anth_url}/v1"),
        "sk-ant-w8".to_string(),
        "step-5".to_string(),
    );
    let mut anth_charter: TaskCharter = TaskCharter::default();
    let anth_bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let anth_cancel: AtomicBool = AtomicBool::new(false);
    let mut anth_reasoning_chunks: Vec<String> = Vec::new();
    let mut anth_text_chunks: Vec<String> = Vec::new();
    let anth_turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &anth_profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Read ./src/main.rs and report its token.".to_string(),
        )],
        (&[], None, None),
        (
            &mut anth_charter,
            &anth_bb,
            AgentCoordinationRole::Builder,
            6,
            80,
        ),
        (
            &anth_cancel,
            |ev: LlmStreamEvent| match ev {
                LlmStreamEvent::ReasoningDelta(chunk) => anth_reasoning_chunks.push(chunk),
                LlmStreamEvent::Delta(chunk) => anth_text_chunks.push(chunk),
                _ => {}
            },
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("Anthropic multi-step SSE turn must succeed");
    anth_srv.join().unwrap();
    assert_eq!(
        anth_turn.get_assistant_markdown(),
        "Anthropic verified: WAVE8_FRESH_READ_TOKEN_991"
    );
    assert!(
        anth_turn
            .get_reasoning_content()
            .contains("Inspecting ./src/main.rs first.")
    );
    assert!(
        anth_turn
            .get_reasoning_content()
            .contains("Verified fresh token in main.rs.")
    );
    assert!(!anth_reasoning_chunks.is_empty());
    assert!(
        anth_text_chunks
            .concat()
            .contains("WAVE8_FRESH_READ_TOKEN_991")
    );
    assert!(
        anth_turn.get_prompt_tokens() >= 2_320,
        "Anthropic prompt tokens must include cache_creation + cache_read tokens, got {}",
        anth_turn.get_prompt_tokens()
    );
    let anth_recorded: Vec<Value> = anth_reqs.blocking_read().clone();
    assert_eq!(anth_recorded.len(), 2);
    let anth_step2_msgs: &Vec<Value> = anth_recorded[1]["messages"].as_array().unwrap();
    let mut prev_anth_role: &str = "";
    for msg in anth_step2_msgs.iter() {
        let role: &str = msg
            .get("role")
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("");
        assert_ne!(
            role, prev_anth_role,
            "Anthropic messages must strictly alternate roles"
        );
        prev_anth_role = role;
    }
    let anth_asst_blocks: &Vec<Value> = anth_step2_msgs
        .iter()
        .find(|m: &&Value| m.get("role").and_then(|v: &Value| v.as_str()) == Some("assistant"))
        .unwrap()["content"]
        .as_array()
        .unwrap();
    assert_eq!(
        anth_asst_blocks[0]
            .get("type")
            .and_then(|v: &Value| v.as_str()),
        Some("thinking")
    );
    assert_eq!(
        anth_asst_blocks[0]
            .get("signature")
            .and_then(|v: &Value| v.as_str()),
        Some("sig-anth-w8-001")
    );
    assert_eq!(
        anth_asst_blocks[1]
            .get("type")
            .and_then(|v: &Value| v.as_str()),
        Some("tool_use")
    );
    let anth_step2_json: String = to_string(&anth_recorded[1]).unwrap();
    assert!(
        anth_step2_json.contains("WAVE8_FRESH_READ_TOKEN_991"),
        "Fresh read_file output must remain intact on step 2"
    );
    let oai_step1: String = [
        "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"Planning OpenAI read.\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_oai_w8\",\"type\":\"function\",\"function\":{\"name\":\"read_file\",\"arguments\":\"{\\\"path\\\":\\\"src/main.rs\\\"}\"}}]}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"tool_calls\"}],\"usage\":{\"prompt_tokens\":100,\"completion_tokens\":20}}\n\n",
        "data: [DONE]\n\n",
    ]
    .concat();
    let oai_step2: String = [
        "data: {\"choices\":[{\"delta\":{\"content\":\"<thi\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"nk>Checking main.rs output</thi\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"nk>OpenAI verified: WAVE8_FRESH_READ_TOKEN_991\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":180,\"completion_tokens\":25}}\n\n",
        "data: [DONE]\n\n",
    ]
    .concat();
    let (oai_url, oai_reqs, oai_srv): (String, Arc<RwLock<Vec<Value>>>, JoinHandle<()>) =
        spawn_recording_sse_llm_server(vec![oai_step1, oai_step2]);
    let oai_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "w8-oai".to_string(),
        "Wave8 OpenAI".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("{oai_url}/v1"),
        "sk-oai-w8".to_string(),
        "deepseek-reasoner".to_string(),
    );
    let mut oai_charter: TaskCharter = TaskCharter::default();
    let oai_bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let oai_cancel: AtomicBool = AtomicBool::new(false);
    let mut oai_reasoning_chunks: Vec<String> = Vec::new();
    let mut oai_text_chunks: Vec<String> = Vec::new();
    let oai_turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &oai_profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Read src/main.rs via OpenAI wire.".to_string(),
        )],
        (&[], None, None),
        (
            &mut oai_charter,
            &oai_bb,
            AgentCoordinationRole::Builder,
            6,
            80,
        ),
        (
            &oai_cancel,
            |ev: LlmStreamEvent| match ev {
                LlmStreamEvent::ReasoningDelta(chunk) => oai_reasoning_chunks.push(chunk),
                LlmStreamEvent::Delta(chunk) => oai_text_chunks.push(chunk),
                _ => {}
            },
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("OpenAI multi-step SSE turn must succeed");
    oai_srv.join().unwrap();
    assert_eq!(oai_reqs.blocking_read().len(), 2);
    assert_eq!(
        oai_turn.get_assistant_markdown(),
        "OpenAI verified: WAVE8_FRESH_READ_TOKEN_991"
    );
    assert!(!oai_turn.get_assistant_markdown().contains("<think>"));
    assert!(!oai_text_chunks.concat().contains("<think>"));
    assert!(
        oai_turn
            .get_reasoning_content()
            .contains("Planning OpenAI read.")
    );
    assert!(
        oai_turn
            .get_reasoning_content()
            .contains("Checking main.rs output")
    );
    assert!(!oai_reasoning_chunks.is_empty());
    let gem_step1: String = [
        "data: {\"candidates\":[{\"content\":{\"role\":\"model\",\"parts\":[{\"text\":\"Gemini planning read.\",\"thought\":true}]}}]}\n\n",
        "data: {\"candidates\":[{\"content\":{\"role\":\"model\",\"parts\":[{\"functionCall\":{\"name\":\"read_file\",\"args\":{\"path\":\"src/main.rs\"}},\"thoughtSignature\":\"gem-sig-w8-99\"}]}}],\"usageMetadata\":{\"promptTokenCount\":110,\"candidatesTokenCount\":18}}\n\n",
    ]
    .concat();
    let gem_step2: String = [
        "data: {\"candidates\":[{\"content\":{\"role\":\"model\",\"parts\":[{\"text\":\"Gemini verified token.\",\"thought\":true},{\"text\":\"Gemini verified: WAVE8_FRESH_READ_TOKEN_991\"}]}}],\"usageMetadata\":{\"promptTokenCount\":210,\"candidatesTokenCount\":22}}\n\n",
    ]
    .concat();
    let (gem_url, gem_reqs, gem_srv): (String, Arc<RwLock<Vec<Value>>>, JoinHandle<()>) =
        spawn_recording_sse_llm_server(vec![gem_step1, gem_step2]);
    let gem_profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "w8-gem".to_string(),
        "Wave8 Gemini".to_string(),
        ProviderWireApi::GeminiGenerateContent,
        format!("{gem_url}/v1beta"),
        "sk-gem-w8".to_string(),
        "gemini-2.5-pro".to_string(),
    );
    let mut gem_charter: TaskCharter = TaskCharter::default();
    let gem_bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let gem_cancel: AtomicBool = AtomicBool::new(false);
    let mut gem_reasoning_chunks: Vec<String> = Vec::new();
    let mut gem_text_chunks: Vec<String> = Vec::new();
    let gem_turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &gem_profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Read src/main.rs via Gemini wire.".to_string(),
        )],
        (&[], None, None),
        (
            &mut gem_charter,
            &gem_bb,
            AgentCoordinationRole::Builder,
            6,
            80,
        ),
        (
            &gem_cancel,
            |ev: LlmStreamEvent| match ev {
                LlmStreamEvent::ReasoningDelta(chunk) => gem_reasoning_chunks.push(chunk),
                LlmStreamEvent::Delta(chunk) => gem_text_chunks.push(chunk),
                _ => {}
            },
            |_: &PluginToolCallRequest| None,
        ),
    )
    .expect("Gemini multi-step SSE turn must succeed");
    gem_srv.join().unwrap();
    let gem_recorded: Vec<Value> = gem_reqs.blocking_read().clone();
    assert_eq!(gem_recorded.len(), 2);
    let gem_step2_json: String = to_string(&gem_recorded[1]).unwrap();
    assert!(
        gem_step2_json.contains("gem-sig-w8-99"),
        "Gemini step 2 must echo thoughtSignature back on model functionCall part"
    );
    assert!(gem_step2_json.contains("WAVE8_FRESH_READ_TOKEN_991"));
    assert_eq!(
        gem_turn.get_assistant_markdown(),
        "Gemini verified: WAVE8_FRESH_READ_TOKEN_991"
    );
    assert!(
        !gem_turn
            .get_assistant_markdown()
            .contains("Gemini planning read.")
    );
    assert!(!gem_text_chunks.concat().contains("Gemini planning read."));
    assert!(
        gem_turn
            .get_reasoning_content()
            .contains("Gemini planning read.")
    );
    assert!(
        gem_turn
            .get_reasoning_content()
            .contains("Gemini verified token.")
    );
    assert!(!gem_reasoning_chunks.is_empty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
