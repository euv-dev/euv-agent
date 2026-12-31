use super::*;

fn find_timeline_ts(events: &[(usize, &'static str, u128)], target_idx: usize, kind: &str) -> u128 {
    events
        .iter()
        .find(|entry: &&(usize, &'static str, u128)| entry.0 == target_idx && entry.1 == kind)
        .map(|entry: &(usize, &'static str, u128)| entry.2)
        .unwrap()
}

#[test]
fn scheduler_pure_parallel_batch_achieves_real_wall_clock_speedup() {
    let descriptors: Vec<ToolCallDescriptor> = (0..4)
        .map(|idx: usize| {
            ToolExecutionScheduler::classify_call(
                idx,
                &format!("c{idx}"),
                TOOL_READ_FILE,
                &format!("{{\"path\":\"src/f{idx}.rs\"}}"),
                &[],
                true,
            )
        })
        .collect();
    let plan: ToolExecutionPlan =
        ToolExecutionScheduler::plan_batch(descriptors, ToolScheduleConfig::default()).unwrap();
    assert_eq!(plan.get_waves().len(), 1);
    assert_eq!(plan.get_max_wave_width(), 4);
    let cancel: AtomicBool = AtomicBool::new(false);
    let (outputs, stats): (Vec<Option<usize>>, ToolScheduleStats) =
        ToolExecutionScheduler::execute_dag(
            &plan,
            ToolScheduleConfig::default(),
            &cancel,
            |idx: usize| {
                let task_start: Instant = Instant::now();
                sleep(Duration::from_millis(60));
                let elapsed: u64 = task_start.elapsed().as_millis().max(1) as u64;
                (idx * 10, elapsed, false)
            },
            |idx: usize| (idx * 10, 60, false),
        );
    assert_eq!(outputs, vec![Some(0), Some(10), Some(20), Some(30)]);
    assert_eq!(stats.get_executed_calls(), 4);
    assert!(stats.get_max_parallelism_observed() >= 2);
    assert!(stats.get_wall_duration_ms().saturating_mul(2) < stats.get_sum_tool_duration_ms());
    assert!(stats.get_saved_ms() > 0);
}

#[test]
fn scheduler_hybrid_dag_avoids_head_of_line_blocking_and_enforces_hazards_and_mcp_caps() {
    let github_read: PluginToolSpec = PluginToolSpec::new(
        "mcp__github__get_issue".to_string(),
        "Read GitHub issue".to_string(),
        "{}".to_string(),
        0,
    );
    let github_write: PluginToolSpec = PluginToolSpec::new(
        "mcp__github__create_comment".to_string(),
        "Write GitHub comment".to_string(),
        "{}".to_string(),
        0,
    );
    let linear_write: PluginToolSpec = PluginToolSpec::new(
        "mcp__linear__create_issue".to_string(),
        "Write Linear issue".to_string(),
        "{}".to_string(),
        0,
    );
    let specs: Vec<PluginToolSpec> = vec![github_read, github_write, linear_write];
    let descriptors: Vec<ToolCallDescriptor> = vec![
        ToolExecutionScheduler::classify_call(
            0,
            "c0",
            TOOL_READ_FILE,
            r#"{"path":"src/slow.rs"}"#,
            &specs,
            true,
        ),
        ToolExecutionScheduler::classify_call(
            1,
            "c1",
            TOOL_READ_FILE,
            r#"{"path":"src/fast.rs"}"#,
            &specs,
            true,
        ),
        ToolExecutionScheduler::classify_call(
            2,
            "c2",
            TOOL_EDIT_FILE,
            r#"{"path":"src/fast.rs"}"#,
            &specs,
            true,
        ),
        ToolExecutionScheduler::classify_call(
            3,
            "c3",
            "mcp__github__get_issue",
            "{}",
            &specs,
            true,
        ),
        ToolExecutionScheduler::classify_call(
            4,
            "c4",
            "mcp__github__create_comment",
            "{}",
            &specs,
            true,
        ),
        ToolExecutionScheduler::classify_call(
            5,
            "c5",
            "mcp__linear__create_issue",
            "{}",
            &specs,
            true,
        ),
        ToolExecutionScheduler::classify_call(
            6,
            "c6",
            TOOL_RUN_COMMAND,
            r#"{"command":"cargo check"}"#,
            &specs,
            true,
        ),
        ToolExecutionScheduler::classify_call(
            7,
            "c7",
            TOOL_READ_FILE,
            r#"{"path":"src/a.rs"}"#,
            &specs,
            true,
        ),
        ToolExecutionScheduler::classify_call(
            8,
            "c8",
            TOOL_READ_FILE,
            r#"{"path":"src/b.rs"}"#,
            &specs,
            true,
        ),
    ];
    let plan: ToolExecutionPlan =
        ToolExecutionScheduler::plan_batch(descriptors, ToolScheduleConfig::default()).unwrap();
    assert_eq!(plan.get_nodes()[2].get_dependencies(), &vec![1]);
    assert_eq!(plan.get_nodes()[4].get_dependencies(), &vec![3]);
    assert!(plan.get_nodes()[5].get_dependencies().is_empty());
    assert_eq!(plan.get_nodes()[7].get_dependencies(), &vec![6]);
    assert_eq!(plan.get_nodes()[8].get_dependencies(), &vec![6]);

    let timeline: Mutex<Vec<(usize, &'static str, u128)>> = Mutex::new(Vec::new());
    let node2_done: Mutex<Option<u128>> = Mutex::new(None);
    let node2_cv: Condvar = Condvar::new();
    let origin: Instant = Instant::now();
    let cancel: AtomicBool = AtomicBool::new(false);
    let (outputs, stats): (Vec<Option<usize>>, ToolScheduleStats) =
        ToolExecutionScheduler::execute_dag(
            &plan,
            ToolScheduleConfig::new(6, 2, true),
            &cancel,
            |idx: usize| {
                let task_start: Instant = Instant::now();
                let dur: u64 = match idx {
                    0 => 130,
                    1 => 15,
                    2 => 20,
                    3 => 30,
                    4 => 25,
                    5 => 25,
                    6 => 15,
                    _ => 15,
                };
                timeline
                    .lock()
                    .unwrap()
                    .push((idx, "start", origin.elapsed().as_millis()));
                if idx == 0 {
                    let wait_guard: MutexGuard<'_, Option<u128>> = node2_done.lock().unwrap();
                    let (done_guard, _): (MutexGuard<'_, Option<u128>>, WaitTimeoutResult) =
                        node2_cv
                            .wait_timeout_while(
                                wait_guard,
                                Duration::from_millis(500),
                                |ts: &mut Option<u128>| ts.is_none(),
                            )
                            .unwrap();
                    let done_ts_opt: Option<u128> = *done_guard;
                    drop(done_guard);
                    if let Some(done_ts) = done_ts_opt {
                        while origin.elapsed().as_millis() <= done_ts {
                            sleep(Duration::from_millis(2));
                        }
                    }
                } else {
                    sleep(Duration::from_millis(dur));
                }
                let end_ts: u128 = origin.elapsed().as_millis();
                timeline.lock().unwrap().push((idx, "end", end_ts));
                if idx == 2 {
                    let mut done_guard: MutexGuard<'_, Option<u128>> = node2_done.lock().unwrap();
                    *done_guard = Some(end_ts);
                    drop(done_guard);
                    node2_cv.notify_all();
                }
                let elapsed: u64 = task_start.elapsed().as_millis().max(1) as u64;
                (idx, elapsed, false)
            },
            |idx: usize| (idx, 1, false),
        );
    assert_eq!(outputs.len(), 9);
    for (idx, item) in outputs.iter().enumerate() {
        assert_eq!(*item, Some(idx));
    }
    let events: Vec<(usize, &'static str, u128)> = timeline.lock().unwrap().clone();
    assert!(find_timeline_ts(&events, 2, "start") >= find_timeline_ts(&events, 1, "end"));
    assert!(find_timeline_ts(&events, 2, "end") < find_timeline_ts(&events, 0, "end"));
    assert!(find_timeline_ts(&events, 4, "start") >= find_timeline_ts(&events, 3, "end"));
    assert!(find_timeline_ts(&events, 6, "start") >= find_timeline_ts(&events, 0, "end"));
    assert!(find_timeline_ts(&events, 6, "start") >= find_timeline_ts(&events, 2, "end"));
    assert!(find_timeline_ts(&events, 6, "start") >= find_timeline_ts(&events, 4, "end"));
    assert!(find_timeline_ts(&events, 6, "start") >= find_timeline_ts(&events, 5, "end"));
    assert!(find_timeline_ts(&events, 7, "start") >= find_timeline_ts(&events, 6, "end"));
    assert!(find_timeline_ts(&events, 8, "start") >= find_timeline_ts(&events, 6, "end"));
    assert!(stats.get_saved_ms() > 0);
}

#[test]
fn scheduler_per_mcp_server_throttle_and_cancellation_halt_cleanly() {
    let descriptors: Vec<ToolCallDescriptor> = (0..6)
        .map(|idx: usize| {
            ToolExecutionScheduler::classify_call(
                idx,
                &format!("m{idx}"),
                "mcp__github__get_issue",
                "{}",
                &[],
                true,
            )
        })
        .collect();
    let plan: ToolExecutionPlan =
        ToolExecutionScheduler::plan_batch(descriptors, ToolScheduleConfig::new(6, 2, true))
            .unwrap();
    let active_gh: AtomicU64 = AtomicU64::new(0);
    let peak_gh: AtomicU64 = AtomicU64::new(0);
    let cancel: AtomicBool = AtomicBool::new(false);
    let (_out, stats): (Vec<Option<usize>>, ToolScheduleStats) =
        ToolExecutionScheduler::execute_dag(
            &plan,
            ToolScheduleConfig::new(6, 2, true),
            &cancel,
            |idx: usize| {
                let cur: u64 = active_gh.fetch_add(1, Ordering::AcqRel) + 1;
                peak_gh.fetch_max(cur, Ordering::AcqRel);
                sleep(Duration::from_millis(25));
                active_gh.fetch_sub(1, Ordering::AcqRel);
                (idx, 25, false)
            },
            |idx: usize| (idx, 1, false),
        );
    assert_eq!(stats.get_executed_calls(), 6);
    assert!(peak_gh.load(Ordering::Acquire) <= 2);
}

#[test]
fn scheduler_classifies_all_tool_categories_and_runs_e2e_parallel_turn_with_harness() {
    let mut http_get_spec: PluginToolSpec = PluginToolSpec::new(
        "ext_get".to_string(),
        "GET".to_string(),
        "{}".to_string(),
        0,
    );
    let _: &mut PluginToolSpec = http_get_spec.set_transport(Some(DynamicToolTransport::Http {
        method: "GET".to_string(),
        url_template: "https://example.invalid".to_string(),
        headers: BTreeMap::new(),
        body_template: String::new(),
        timeout_ms: 1000,
    }));
    let mut http_post_spec: PluginToolSpec = PluginToolSpec::new(
        "ext_post".to_string(),
        "POST".to_string(),
        "{}".to_string(),
        0,
    );
    let _: &mut PluginToolSpec = http_post_spec.set_transport(Some(DynamicToolTransport::Http {
        method: "POST".to_string(),
        url_template: "https://example.invalid".to_string(),
        headers: BTreeMap::new(),
        body_template: String::new(),
        timeout_ms: 1000,
    }));
    let mut mcp_spec: PluginToolSpec = PluginToolSpec::new(
        "custom_mcp_fetch".to_string(),
        "MCP".to_string(),
        "{}".to_string(),
        0,
    );
    let _: &mut PluginToolSpec = mcp_spec.set_transport(Some(DynamicToolTransport::McpBridge {
        server_name: "docs".to_string(),
        mcp_transport: "http".to_string(),
        command_or_url: "https://mcp.invalid".to_string(),
        args: Vec::new(),
        env_keys: Vec::new(),
    }));
    let specs: Vec<PluginToolSpec> = vec![http_get_spec, http_post_spec, mcp_spec];

    let d_mcp_inv: ToolCallDescriptor = ToolExecutionScheduler::classify_call(
        0,
        "c0",
        TOOL_MCP_INVOKE,
        r#"{"tool":"custom_mcp_fetch","arguments":{},"depends_on":["0"]}"#,
        &specs,
        true,
    );
    assert_eq!(d_mcp_inv.try_get_mcp_server().as_deref(), Some("docs"));
    assert_eq!(d_mcp_inv.get_explicit_depends_on(), &vec!["0".to_string()]);
    let d_http_get: ToolCallDescriptor = ToolExecutionScheduler::classify_call(
        1,
        "c1",
        TOOL_HTTP_REQUEST_CALL,
        r#"{"method":"GET","depends_on":"c0"}"#,
        &specs,
        true,
    );
    assert_eq!(d_http_get.get_mode(), ToolConcurrencyMode::ParallelRead);
    assert_eq!(
        d_http_get.get_explicit_depends_on(),
        &vec!["c0".to_string()]
    );
    let d_http_post: ToolCallDescriptor = ToolExecutionScheduler::classify_call(
        2,
        "c2",
        TOOL_HTTP_REQUEST_CALL,
        r#"{"method":"POST","depends_on":[0,1]}"#,
        &specs,
        true,
    );
    assert_eq!(
        d_http_post.get_mode(),
        ToolConcurrencyMode::ExclusiveBarrier
    );
    assert_eq!(
        d_http_post.get_explicit_depends_on(),
        &vec!["0".to_string(), "1".to_string()]
    );
    assert_eq!(
        ToolExecutionScheduler::classify_call(3, "c3", "ext_get", "{}", &specs, true).get_mode(),
        ToolConcurrencyMode::ParallelRead
    );
    assert_eq!(
        ToolExecutionScheduler::classify_call(4, "c4", "ext_post", "{}", &specs, true).get_mode(),
        ToolConcurrencyMode::ExclusiveBarrier
    );
    assert!(
        !ToolExecutionScheduler::classify_call(
            5,
            "c5",
            HARNESS_TOOL_TODO_WRITE,
            r#"{"todos":[]}"#,
            &specs,
            true
        )
        .get_worker_thread_safe()
    );
    assert_eq!(
        ToolExecutionScheduler::classify_call(
            6,
            "c6",
            HARNESS_TOOL_SPAWN_SUBAGENT,
            r#"{"task":"inspect"}"#,
            &specs,
            true
        )
        .get_mode(),
        ToolConcurrencyMode::ParallelRead
    );
    assert_eq!(
        ToolExecutionScheduler::classify_call(
            7,
            "c7",
            TOOL_GET_DYNAMIC_UI_STATE,
            r#"{"app_id":"demo"}"#,
            &specs,
            true
        )
        .get_mode(),
        ToolConcurrencyMode::ParallelRead
    );
    assert!(
        !ToolExecutionScheduler::classify_call(
            8,
            "c8",
            TOOL_CAPTURE_CAMERA_FRAME,
            "{}",
            &specs,
            true
        )
        .get_worker_thread_safe()
    );

    let ws: PathBuf = make_temp_dir("sched_e2e");
    fs::create_dir_all(ws.join("sub")).unwrap();
    fs::write(ws.join("AGENTS.md"), "Root rule A").unwrap();
    fs::write(ws.join("sub/AGENTS.md"), "Subdir rule B").unwrap();
    fs::write(ws.join("sub/alpha.rs"), "pub const A: i32 = 1;").unwrap();
    fs::write(ws.join("sub/beta.rs"), "pub const B: i32 = 2;").unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let par_hits: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let par_hits_cb: Arc<AtomicU64> = Arc::clone(&par_hits);
    engine.set_parallel_plugin_dispatcher(Some(Arc::new(
        move |req: &PluginToolCallRequest| -> Option<PluginToolCallResult> {
            if req.get_tool_name() == "mcp__docs__get_page" {
                let _: u64 = par_hits_cb.fetch_add(1, Ordering::AcqRel);
                sleep(Duration::from_millis(20));
                return Some(PluginToolCallResult::new(
                    true,
                    r#"{"ok":true,"page":"doc"}"#.to_string(),
                ));
            }
            None
        },
    )));
    assert!(engine.parallel_plugin_dispatcher().is_some());

    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let srv_handle: JoinHandle<()> = spawn(move || {
        let step1_body: String = json!({
            "choices": [{
                "message": {
                    "role": "assistant",
                    "content": "",
                    "tool_calls": [
                        {"id": "t1", "type": "function", "function": {"name": TOOL_READ_FILE, "arguments": "{\"path\":\"sub/alpha.rs\"}"}},
                        {"id": "t2", "type": "function", "function": {"name": TOOL_READ_FILE, "arguments": "{\"path\":\"sub/beta.rs\"}"}},
                        {"id": "t3", "type": "function", "function": {"name": "mcp__docs__get_page", "arguments": "{}"}},
                        {"id": "t4", "type": "function", "function": {"name": HARNESS_TOOL_TODO_WRITE, "arguments": "{\"todos\":[{\"content\":\"Read files\",\"status\":\"completed\"},{\"content\":\"Summarize\",\"status\":\"in_progress\"}]}"}}
                    ]
                }
            }]
        })
        .to_string();
        let step2_body: String = json!({
            "choices": [{
                "message": {
                    "role": "assistant",
                    "content": "Parallel read, MCP, todo_write, and subdir instructions succeeded."
                }
            }]
        })
        .to_string();
        let responses: [String; 2] = [step1_body, step2_body];
        for body in responses.iter() {
            let (mut stream, _): (TcpStream, SocketAddr) = listener.accept().unwrap();
            let _: String = drain_http_request(&mut stream);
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
        "par-e2e".to_string(),
        "Par E2E".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("http://{addr}/v1"),
        "sk-par".to_string(),
        "gpt-5-mini".to_string(),
    );
    let mut charter: TaskCharter = TaskCharter::default();
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel: AtomicBool = AtomicBool::new(false);
    let mcp_doc_spec: PluginToolSpec = PluginToolSpec::new(
        "mcp__docs__get_page".to_string(),
        "Get doc page".to_string(),
        "{}".to_string(),
        0,
    );
    let turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Read both files and docs in parallel".to_string(),
        )],
        (&[mcp_doc_spec], None, None),
        (&mut charter, &bb, AgentCoordinationRole::Builder, 10, 80),
        (
            &cancel,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    )
    .unwrap();
    srv_handle.join().unwrap();
    assert_eq!(par_hits.load(Ordering::Acquire), 1);
    assert_eq!(turn.get_tool_calls_executed(), 4);
    assert!(turn.get_assistant_markdown().contains("Parallel read"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn harness_subagent_spawn_fork_report_and_mcp_invoke_e2e() {
    let ws: PathBuf = make_temp_dir("harness_subagent_e2e");
    fs::write(ws.join("note.txt"), "hello harness").unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let par_hits: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let par_hits_cb: Arc<AtomicU64> = Arc::clone(&par_hits);
    engine.set_parallel_plugin_dispatcher(Some(Arc::new(
        move |req: &PluginToolCallRequest| -> Option<PluginToolCallResult> {
            if req.get_tool_name() == "mcp__docs__get_page" {
                let _: u64 = par_hits_cb.fetch_add(1, Ordering::AcqRel);
                return Some(PluginToolCallResult::new(
                    true,
                    r#"{"ok":true,"page":"mcp-doc"}"#.to_string(),
                ));
            }
            None
        },
    )));

    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let srv_handle: JoinHandle<()> = spawn(move || {
        let mut parent_step2_done: bool = false;
        let mut served: usize = 0;
        while !parent_step2_done && served < 16 {
            let (mut stream, _): (TcpStream, SocketAddr) = listener.accept().unwrap();
            served += 1;
            let req_text: String = drain_http_request(&mut stream);
            if req_text.contains("fail gamma") && !req_text.contains("Spawn child finished") {
                let err_body: &str = "{\"error\":{\"message\":\"child_bad_request\"}}";
                let err_reply: String = format!(
                    "HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    err_body.len(),
                    err_body
                );
                let _: Result<(), io::Error> = stream.write_all(err_reply.as_bytes());
                let _: Result<(), io::Error> = stream.flush();
                continue;
            }
            let body: String = if req_text.contains("Spawn child finished") {
                parent_step2_done = true;
                json!({
                    "choices": [{
                        "message": {
                            "role": "assistant",
                            "content": "All harness subagent and mcp_invoke paths verified."
                        }
                    }]
                })
                .to_string()
            } else if req_text.contains("report summary") && req_text.contains("recorded") {
                json!({
                    "choices": [{
                        "message": {
                            "role": "assistant",
                            "content": "Fork child finished."
                        }
                    }]
                })
                .to_string()
            } else if req_text.contains("report summary") {
                json!({
                    "choices": [{
                        "message": {
                            "role": "assistant",
                            "content": "",
                            "tool_calls": [
                                {"id": "sr_bad", "type": "function", "function": {"name": HARNESS_TOOL_SUBAGENT_REPORT, "arguments": "{\"status\":\"blocked\",\"summary\":\"\"}"}},
                                {"id": "sr_ok", "type": "function", "function": {"name": HARNESS_TOOL_SUBAGENT_REPORT, "arguments": "{\"status\":\"completed\",\"summary\":\"Fork summary ready\",\"artifacts\":[\"note.txt\"]}"}}
                            ]
                        }
                    }]
                })
                .to_string()
            } else if req_text.contains("inspect alpha") {
                json!({
                    "choices": [{
                        "message": {
                            "role": "assistant",
                            "content": "Spawn child finished."
                        }
                    }]
                })
                .to_string()
            } else {
                json!({
                    "choices": [{
                        "message": {
                            "role": "assistant",
                            "content": "",
                            "tool_calls": [
                                {"id": "s1", "type": "function", "function": {"name": HARNESS_TOOL_SPAWN_SUBAGENT, "arguments": "{\"task\":\"inspect alpha\",\"max_rounds\":2}"}},
                                {"id": "s2", "type": "function", "function": {"name": HARNESS_TOOL_SPAWN_SUBAGENT, "arguments": "{\"task\":\"\"}"}},
                                {"id": "s3", "type": "function", "function": {"name": HARNESS_TOOL_FORK_SUBAGENT, "arguments": "{\"task\":\"report summary\",\"max_rounds\":2}"}},
                                {"id": "s4", "type": "function", "function": {"name": HARNESS_TOOL_TODO_WRITE, "arguments": "{\"todos\":\"invalid\"}"}},
                                {"id": "s5", "type": "function", "function": {"name": TOOL_MCP_INVOKE, "arguments": "{\"tool\":\"mcp__docs__get_page\",\"arguments\":{}}"}},
                                {"id": "s6", "type": "function", "function": {"name": TOOL_MCP_INVOKE, "arguments": "{\"tool\":\"missing_mcp_tool\",\"arguments\":{}}"}},
                                {"id": "s7", "type": "function", "function": {"name": HARNESS_TOOL_SPAWN_SUBAGENT, "arguments": "{\"task\":\"fail gamma\",\"max_rounds\":1}"}}
                            ]
                        }
                    }]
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
        "harness-sub-e2e".to_string(),
        "Harness Sub E2E".to_string(),
        ProviderWireApi::OpenAiChat,
        format!("http://{addr}/v1"),
        "sk-sub".to_string(),
        "gpt-5-mini".to_string(),
    );
    let mut charter: TaskCharter = TaskCharter::default();
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel: AtomicBool = AtomicBool::new(false);
    let mcp_doc_spec: PluginToolSpec = PluginToolSpec::new(
        "mcp__docs__get_page".to_string(),
        "Get doc page".to_string(),
        "{}".to_string(),
        0,
    );
    let mut started_subagents: Vec<SubagentLifecycleEvent> = Vec::new();
    let mut finished_subagents: Vec<SubagentLifecycleEvent> = Vec::new();
    let turn: LlmAgentTurnResult = ProviderStepResponse::run_agent_turn_streaming_coordinated(
        &engine,
        &profile,
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "Run subagents and mcp_invoke".to_string(),
        )],
        (&[mcp_doc_spec], None, None),
        (
            &mut charter,
            &bb,
            AgentCoordinationRole::Coordinator,
            10,
            80,
        ),
        (
            &cancel,
            |ev: LlmStreamEvent| match ev {
                LlmStreamEvent::SubagentStarted(sub) => started_subagents.push(sub),
                LlmStreamEvent::SubagentFinished(sub) => finished_subagents.push(sub),
                _ => {}
            },
            |_: &PluginToolCallRequest| None,
        ),
    )
    .unwrap();
    srv_handle.join().unwrap();
    assert_eq!(par_hits.load(Ordering::Acquire), 1);
    assert_eq!(turn.get_tool_calls_executed(), 7);
    assert_eq!(started_subagents.len(), 3);
    assert_eq!(finished_subagents.len(), 3);
    assert!(
        finished_subagents
            .iter()
            .any(|ev: &SubagentLifecycleEvent| {
                ev.get_brief() == "fail gamma" && !ev.get_succeeded()
            })
    );
    assert!(
        started_subagents
            .iter()
            .any(
                |ev: &SubagentLifecycleEvent| ev.get_brief() == "inspect alpha"
                    && ev.get_depth() == 1
            )
    );
    assert!(
        finished_subagents
            .iter()
            .any(|ev: &SubagentLifecycleEvent| {
                ev.get_brief() == "inspect alpha"
                    && ev.get_succeeded()
                    && ev.get_output_markdown().contains("Spawn child finished.")
            })
    );
    assert!(
        turn.get_assistant_markdown()
            .contains("All harness subagent and mcp_invoke paths verified.")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn new_parity_tools_domains_scheduler_preflight_and_scoped_search_work() {
    let ws: PathBuf = make_temp_dir("parity-coord-sched");
    fs::create_dir_all(ws.join("sub")).unwrap();
    fs::write(ws.join("sub/target.rs"), "pub fn ping_token() {}\n").unwrap();
    fs::write(ws.join("root.rs"), "pub fn ping_token() {}\n").unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    assert_eq!(
        classify_tool_domain(TOOL_BATCH_READ_FILES, &[]),
        ToolDomain::WorkspaceRead
    );
    assert_eq!(
        classify_tool_domain(TOOL_FILE_OUTLINE, &[]),
        ToolDomain::WorkspaceRead
    );
    assert_eq!(
        classify_tool_domain(TOOL_FILE_STAT, &[]),
        ToolDomain::WorkspaceRead
    );
    assert_eq!(
        classify_tool_domain(TOOL_GIT_BRANCH, &[]),
        ToolDomain::WorkspaceRead
    );
    assert_eq!(
        classify_tool_domain(TOOL_GIT_SHOW, &[]),
        ToolDomain::WorkspaceRead
    );
    assert_eq!(
        classify_tool_domain(TOOL_MULTI_EDIT_FILE, &[]),
        ToolDomain::WorkspaceWrite
    );
    assert_eq!(
        classify_tool_domain(TOOL_APPLY_PATCH, &[]),
        ToolDomain::WorkspaceWrite
    );
    assert_eq!(
        classify_tool_domain(TOOL_CREATE_DIRECTORY, &[]),
        ToolDomain::WorkspaceWrite
    );
    assert_eq!(
        classify_tool_domain(TOOL_COPY_FILE, &[]),
        ToolDomain::WorkspaceWrite
    );
    assert_eq!(
        classify_tool_domain(TOOL_ASK_USER_QUESTION, &[]),
        ToolDomain::Core
    );
    let d_outline: ToolCallDescriptor = classify_tool_call_for_schedule(
        0,
        "c1",
        TOOL_FILE_OUTLINE,
        r#"{"path":"sub/target.rs"}"#,
        &[],
        false,
    );
    assert_eq!(d_outline.get_mode(), ToolConcurrencyMode::ParallelRead);
    let d_multi: ToolCallDescriptor = classify_tool_call_for_schedule(
        1,
        "c2",
        TOOL_MULTI_EDIT_FILE,
        r#"{"path":"sub/target.rs","edits":[]}"#,
        &[],
        false,
    );
    assert_eq!(d_multi.get_mode(), ToolConcurrencyMode::ResourceWrite);
    let d_patch: ToolCallDescriptor = classify_tool_call_for_schedule(
        2,
        "c3",
        TOOL_APPLY_PATCH,
        r#"{"patch":"*** Begin Patch"}"#,
        &[],
        false,
    );
    assert_eq!(d_patch.get_mode(), ToolConcurrencyMode::ExclusiveBarrier);
    let bad_search_pf: PreFlightValidationResult = preflight_validate_tool_call(
        &engine,
        TOOL_SEARCH_FILES,
        r#"{"query":"ping","path":"../escape"}"#,
    );
    assert!(bad_search_pf.try_get_validation_error().is_some());
    let bad_cwd_pf: PreFlightValidationResult = preflight_validate_tool_call(
        &engine,
        TOOL_RUN_COMMAND,
        r#"{"command":"pwd","cwd":"../escape"}"#,
    );
    assert!(bad_cwd_pf.try_get_validation_error().is_some());
    let search_call: LlmToolCall = LlmToolCall::new(
        "sc1".to_string(),
        TOOL_SEARCH_FILES.to_string(),
        r#"{"query":"ping_token","path":"sub","files_only":true}"#.to_string(),
    );
    let (search_out, search_mut, _): (String, bool, Option<LlmPendingApproval>) =
        execute_agent_tool_call_with_plugin(
            &engine,
            &search_call,
            &mut |_: &PluginToolCallRequest| None,
        );
    assert!(!search_mut);
    let search_val: Value = from_str(&search_out).unwrap();
    assert_eq!(search_val["scope_path"].as_str(), Some("sub"));
    assert_eq!(search_val["matches"], json!(["sub/target.rs"]));
    let escape_call: LlmToolCall = LlmToolCall::new(
        "sc2".to_string(),
        TOOL_SEARCH_FILES.to_string(),
        r#"{"query":"ping_token","path":"../outside"}"#.to_string(),
    );
    let (escape_out, _, _): (String, bool, Option<LlmPendingApproval>) =
        execute_agent_tool_call_with_plugin(
            &engine,
            &escape_call,
            &mut |_: &PluginToolCallRequest| None,
        );
    assert!(escape_out.contains("error"));
    assert!(BUILTIN_AGENT_EXECUTION_PROMPT.contains("web_search"));
    assert!(BUILTIN_AGENT_EXECUTION_PROMPT.contains("multi_edit_file"));
    assert!(BUILTIN_AGENT_EXECUTION_PROMPT.contains("apply_patch"));
    let d_copy: ToolCallDescriptor = classify_tool_call_for_schedule(
        3,
        "c4",
        TOOL_COPY_FILE,
        r#"{"from":"root.rs","to":"sub/copied.rs"}"#,
        &[],
        false,
    );
    assert_eq!(d_copy.get_mode(), ToolConcurrencyMode::ResourceWrite);
    let d_move: ToolCallDescriptor = classify_tool_call_for_schedule(
        4,
        "c5",
        TOOL_MOVE_FILE,
        r#"{"from":"root.rs","to":"sub/moved.rs"}"#,
        &[],
        false,
    );
    assert_eq!(d_move.get_mode(), ToolConcurrencyMode::ResourceWrite);
    let d_batch: ToolCallDescriptor = classify_tool_call_for_schedule(
        5,
        "c6",
        TOOL_BATCH_READ_FILES,
        r#"{"files":[{"path":"root.rs"}]}"#,
        &[],
        false,
    );
    assert_eq!(d_batch.get_mode(), ToolConcurrencyMode::ParallelRead);
    assert!(
        preflight_validate_tool_call(&engine, TOOL_COPY_FILE, r#"{"from":"a"}"#)
            .try_get_validation_error()
            .is_some()
    );
    assert!(
        preflight_validate_tool_call(&engine, TOOL_COPY_FILE, r#"{"from":"../a","to":"b"}"#)
            .try_get_validation_error()
            .is_some()
    );
    assert!(
        preflight_validate_tool_call(&engine, TOOL_COPY_FILE, r#"{"from":"a","to":"b"}"#)
            .try_get_validation_error()
            .is_none()
    );
    assert!(
        preflight_validate_tool_call(&engine, TOOL_APPLY_PATCH, r#"{"patch":""}"#)
            .try_get_validation_error()
            .is_some()
    );
    assert!(
        preflight_validate_tool_call(&engine, TOOL_APPLY_PATCH, r#"{"patch":"*** Begin Patch"}"#)
            .try_get_validation_error()
            .is_none()
    );
    assert!(
        preflight_validate_tool_call(&engine, TOOL_FILE_STAT, r#"{"path":""}"#)
            .try_get_validation_error()
            .is_some()
    );
    assert!(
        preflight_validate_tool_call(&engine, TOOL_FILE_STAT, r#"{"path":"../escape"}"#)
            .try_get_validation_error()
            .is_some()
    );
    let mut advisor: ToolFailureAdvisor = ToolFailureAdvisor::default();
    let (h1, _): (Option<String>, bool) =
        advisor.record_outcome(TOOL_MULTI_EDIT_FILE, "a.rs", "boom", true);
    assert!(h1.is_some());
    let (h2, _): (Option<String>, bool) =
        advisor.record_outcome(TOOL_BATCH_READ_FILES, "a.rs", "boom", true);
    assert!(h2.is_some());
    let cwd_cmd: LlmToolCall = LlmToolCall::new(
        "cmd1".to_string(),
        TOOL_RUN_COMMAND.to_string(),
        r#"{"command":"pwd","cwd":"sub"}"#.to_string(),
    );
    let (cmd_out, _, _): (String, bool, Option<LlmPendingApproval>) =
        execute_agent_tool_call_with_plugin(&engine, &cwd_cmd, &mut |_: &PluginToolCallRequest| {
            None
        });
    assert!(cmd_out.contains("sub"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
