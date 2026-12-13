use super::*;

fn read_http_request_full(stream: &mut TcpStream) -> String {
    let mut raw: Vec<u8> = Vec::new();
    let mut buf: [u8; 4096] = [0_u8; 4096];
    let mut header_end: Option<usize> = None;
    let mut content_len: usize = 0;
    let _: Result<(), io::Error> = stream.set_read_timeout(Some(Duration::from_secs(5)));
    while let Ok(n) = stream.read(&mut buf) {
        if n == 0 {
            break;
        }
        raw.extend_from_slice(&buf[..n]);
        if header_end.is_none()
            && let Some(pos) = raw.windows(4).position(|w: &[u8]| w == b"\r\n\r\n")
        {
            let end_idx: usize = pos + 4;
            header_end = Some(end_idx);
            let head_str: String = String::from_utf8_lossy(&raw[..end_idx]).to_string();
            for line in head_str.lines() {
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
    String::from_utf8_lossy(&raw).to_string()
}

fn extract_http_body_str(raw_req: &str) -> &str {
    raw_req
        .split_once("\r\n\r\n")
        .map(|(_, body): (&str, &str)| body)
        .unwrap_or("")
}

fn send_sse_ok(stream: &mut TcpStream, sse_body: &str) {
    let resp: String = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        sse_body.len(),
        sse_body
    );
    let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
    let _: Result<(), io::Error> = stream.flush();
}

fn wait_state_llm_idle(state: &AgentClientState, max_ms: u64) -> (bool, bool) {
    let start: Instant = Instant::now();
    let mut saw_running: bool = state.has_any_running_thread();
    let mut saw_streaming_thinking: bool = false;
    let mut saw_streaming_call: bool = false;
    while start.elapsed() < Duration::from_millis(max_ms) {
        let _: bool = state.poll_pending_llm_turn();
        let _: bool = state.poll_voice_events();
        if !state
            .get_streaming_reasoning_content()
            .get_untracked()
            .is_empty()
        {
            saw_streaming_thinking = true;
        }
        if !state
            .get_streaming_call_records()
            .get_untracked()
            .is_empty()
        {
            saw_streaming_call = true;
        }
        let running: bool = state.has_any_running_thread();
        if running {
            saw_running = true;
        } else if saw_running {
            break;
        }
        sleep(Duration::from_millis(10));
    }
    let _: bool = state.poll_pending_llm_turn();
    let _: bool = state.poll_voice_events();
    assert!(!state.has_any_running_thread());
    (saw_streaming_thinking, saw_streaming_call)
}

fn assert_iso_18004_qr_matrix(matrix: &QrCodeMatrix) {
    let version: usize = matrix.version();
    assert!((1..=12).contains(&version));
    let size: usize = matrix.size();
    assert_eq!(size, 21 + 4 * (version - 1));
    assert_eq!(matrix.get_modules().len(), size * size);
    let finder_origins: [(usize, usize); 3] = [(0, 0), (0, size - 7), (size - 7, 0)];
    for (or, oc) in finder_origins.into_iter() {
        for dr in 0..7_usize {
            for dc in 0..7_usize {
                let expected: bool = dr == 0
                    || dr == 6
                    || dc == 0
                    || dc == 6
                    || ((2..=4).contains(&dr) && (2..=4).contains(&dc));
                assert_eq!(
                    matrix.module(or + dr, oc + dc),
                    expected,
                    "finder mismatch at ({}, {})",
                    or + dr,
                    oc + dc
                );
            }
        }
    }
    for i in 8..(size - 8) {
        let expected_timing: bool = i % 2 == 0;
        assert_eq!(matrix.module(6, i), expected_timing);
        assert_eq!(matrix.module(i, 6), expected_timing);
    }
    assert!(matrix.module(4 * version + 9, 8));
}

fn find_visible_text_center_w11(app: &App, exact: &str) -> Option<(NodeId, f32, f32)> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(ref txt) = *node.get_kind()
                    && txt == exact
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return Some((
                            nid,
                            bounds.get_x() + bounds.get_width() * 0.5,
                            bounds.get_y() + bounds.get_height() * 0.5,
                        ));
                    }
                }
            }
            None
        },
        None,
    )
}

fn find_visible_a11y_bounds_w11(app: &App, label: &str) -> Option<Rect> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == label)
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return Some(bounds);
                    }
                }
            }
            None
        },
        None,
    )
}

fn scene_visible_text_contains_w11(app: &App, needle: &str) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(ref txt) = *node.get_kind()
                    && txt.contains(needle)
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return true;
                    }
                }
            }
            false
        },
        false,
    )
}

fn click_point_w11(app: &mut App, x: f32, y: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::mouse(x, y);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
}

fn collect_wave11_ui_violations(app: &App, context_label: &str) -> Vec<String> {
    let mut violations: Vec<String> = Vec::new();
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(app, &UiAnomalyAuditConfig::default());
    for finding in report.get_findings().iter() {
        if finding.get_severity() == UiAnomalySeverity::Error {
            violations.push(format!("[{context_label}] UiAnomaly: {finding:?}"));
        }
    }
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                let Some(bounds) = tree.node_screen_bounds(nid) else {
                    continue;
                };
                if bounds.get_width() <= 0.0 || bounds.get_height() <= 0.0 {
                    continue;
                }
                if let Some(hover) = node.hover_paint() {
                    let base_r: CornerRadius = node.paint_ref().get_radius();
                    let hover_r: CornerRadius = hover.get_radius();
                    let effective_hover_r: CornerRadius = if hover_r.max_radius() <= 0.0 {
                        base_r
                    } else {
                        hover_r
                    };
                    if base_r != effective_hover_r {
                        violations.push(format!(
                            "[{context_label}] HoverRadiusMismatch node #{idx}: base={base_r:?} hover={hover_r:?}"
                        ));
                    }
                }
                let layout: LayoutStyle = node.style_ref().get_layout();
                if layout.get_flex_direction() == FlexDirection::Row {
                    let mut btn_children: Vec<(usize, Rect)> = Vec::new();
                    for child_id in tree.children_iter(nid) {
                        let Some(cnode) = tree.get_node(child_id) else {
                            continue;
                        };
                        if !cnode.get_alive() {
                            continue;
                        }
                        let is_btn: bool = cnode
                            .a11y_props_ref()
                            .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Button);
                        if is_btn
                            && let Some(cb) = tree.node_screen_bounds(child_id)
                            && cb.get_width() > 0.0
                            && cb.get_height() > 0.0
                        {
                            btn_children.push((child_id.get_index() as usize, cb));
                        }
                    }
                    if btn_children.len() >= 2 {
                        let pad: Edges = layout.get_padding();
                        let inner_w: f32 =
                            (bounds.get_width() - pad.get_left() - pad.get_right()).max(0.0);
                        let gap: f32 = layout.get_column_gap().max(0.0);
                        let sum_w: f32 = btn_children
                            .iter()
                            .map(|(_, r): &(usize, Rect)| r.get_width())
                            .sum::<f32>()
                            + gap * ((btn_children.len().saturating_sub(1)) as f32);
                        let mut distinct_rows: bool = false;
                        let first_y: f32 = btn_children[0].1.get_y();
                        for (cidx, cb) in btn_children.iter().skip(1) {
                            if (cb.get_y() - first_y).abs() > 1.0 {
                                distinct_rows = true;
                            } else if (cb.get_height() - btn_children[0].1.get_height()).abs() > 0.5
                            {
                                violations.push(format!(
                                    "[{context_label}] SiblingButtonHeightMismatch row #{idx}: #{} ({:.1}) vs #{cidx} ({:.1})",
                                    btn_children[0].0,
                                    btn_children[0].1.get_height(),
                                    cb.get_height()
                                ));
                            }
                        }
                        if distinct_rows && sum_w <= inner_w - 1.0 {
                            violations.push(format!(
                                "[{context_label}] UnnecessaryButtonWrap row #{idx}: sum_w={sum_w:.1} <= inner_w={inner_w:.1}"
                            ));
                        }
                    }
                }
            }
        },
        (),
    );
    violations
}

#[test]
fn wave11_real_two_instance_pc_mobile_qr_pair_proxy_approval_and_cold_restart() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let temp_pc_ws: PathBuf = make_app_temp_dir("wave11-pc-ws");
    let temp_mobile_ws: PathBuf = make_app_temp_dir("wave11-mobile-ws");
    let temp_pc_home: PathBuf = make_app_temp_dir("wave11-pc-home");
    let temp_mobile_home: PathBuf = make_app_temp_dir("wave11-mobile-home");
    seed_sample_workspace(&temp_pc_ws);
    seed_sample_workspace(&temp_mobile_ws);
    reset_reactive_runtime();
    let llm_listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let llm_addr: SocketAddr = llm_listener.local_addr().unwrap();
    let llm_base_url: String = format!("http://{llm_addr}/v1");
    let llm_handle: JoinHandle<Vec<Value>> = spawn(move || {
        let mut captured: Vec<Value> = Vec::new();
        for step in 0..4_usize {
            let (mut stream, _): (TcpStream, SocketAddr) = llm_listener.accept().unwrap();
            let raw_req: String = read_http_request_full(&mut stream);
            let parsed: Value = from_str::<Value>(extract_http_body_str(&raw_req)).unwrap();
            captured.push(parsed);
            let sse: String = match step {
                0 => {
                    let args_str: &str = r#"{"path":"pc_remote_proof.txt","content":"executed-on-pc-workspace-wave11"}"#;
                    let args_escaped: String = to_string(args_str).unwrap();
                    format!(
                        concat!(
                            "data: {{\"choices\":[{{\"delta\":{{\"reasoning_content\":\"Planning remote write to pc_remote_proof.txt on PC.\"}}}}]}}\n\n",
                            "data: {{\"choices\":[{{\"delta\":{{\"tool_calls\":[{{\"index\":0,\"id\":\"call_pc_write_1\",\"type\":\"function\",\"function\":{{\"name\":\"write_file\",\"arguments\":{args_escaped}}}}}]}}}}]}}\n\n",
                            "data: {{\"choices\":[{{\"delta\":{{}},\"finish_reason\":\"tool_calls\"}}]}}\n\n",
                            "data: [DONE]\n\n"
                        ),
                        args_escaped = args_escaped
                    )
                }
                1 => concat!(
                    "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"Verified pc_remote_proof.txt exists on PC.\"}}]}\n\n",
                    "data: {\"choices\":[{\"delta\":{\"content\":\"Created pc_remote_proof.txt directly inside your PC workspace.\"}}]}\n\n",
                    "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
                    "data: [DONE]\n\n"
                )
                .to_string(),
                2 => {
                    let args_str: &str = r#"{"command":"echo remote_pc_approved_proof > pc_approved_cmd.txt && echo remote_pc_approved_ok"}"#;
                    let args_escaped: String = to_string(args_str).unwrap();
                    format!(
                        concat!(
                            "data: {{\"choices\":[{{\"delta\":{{\"reasoning_content\":\"Requesting approval to execute shell command on PC.\"}}}}]}}\n\n",
                            "data: {{\"choices\":[{{\"delta\":{{\"tool_calls\":[{{\"index\":0,\"id\":\"call_pc_cmd_2\",\"type\":\"function\",\"function\":{{\"name\":\"run_command\",\"arguments\":{args_escaped}}}}}]}}}}]}}\n\n",
                            "data: {{\"choices\":[{{\"delta\":{{}},\"finish_reason\":\"tool_calls\"}}]}}\n\n",
                            "data: [DONE]\n\n"
                        ),
                        args_escaped = args_escaped
                    )
                }
                _ => concat!(
                    "data: {\"choices\":[{\"delta\":{\"content\":\"Approved command executed cleanly on PC: remote_pc_approved_ok\"}}]}\n\n",
                    "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
                    "data: [DONE]\n\n"
                )
                .to_string(),
            };
            send_sse_ok(&mut stream, &sse);
        }
        captured
    });
    let pc_state: AgentClientState = AgentClientState::initialize(
        temp_pc_ws.clone(),
        Some(temp_pc_home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let mut pc_profile: ModelProviderProfile = ModelProviderProfile::new(
        "pc-openai-loopback".to_string(),
        "PC Loopback OpenAI".to_string(),
        ProviderWireApi::OpenAiChat,
        llm_base_url,
        "sk-pc-wave11".to_string(),
        "gpt-4.1-pc".to_string(),
    );
    let _: &mut ModelProviderProfile = pc_profile.set_context_window(128_000);
    let mut pc_store: ModelConfigStore = ModelConfigStore::default();
    let _: &mut ModelConfigStore = pc_store
        .set_profiles(vec![pc_profile])
        .set_active_profile_id("pc-openai-loopback".to_string());
    let _: bool = pc_state.get_model_store().set(pc_store);
    pc_state.select_model_profile("pc-openai-loopback");
    let _: bool = pc_state
        .get_host_bind_input()
        .set("127.0.0.1:0".to_string());
    let _: bool = pc_state
        .get_peer_token_input()
        .set("wave11-real-pair-token".to_string());
    let qr_uri: String = pc_state.start_local_pc_bridge_with_qr().unwrap();
    assert!(qr_uri.starts_with(PAIR_URI_SCHEME));
    let parsed_payload: PeerPairingPayload = PeerPairingPayload::from_pairing_uri(&qr_uri).unwrap();
    assert_eq!(parsed_payload.get_token(), "wave11-real-pair-token");
    assert_eq!(parsed_payload.get_version(), PAIR_PAYLOAD_VERSION);
    let pc_qr_matrix: QrCodeMatrix = pc_state
        .get_local_pair_qr_matrix()
        .get_untracked()
        .expect("PC QR matrix must be populated");
    assert_iso_18004_qr_matrix(&pc_qr_matrix);
    let encoded_matrix: QrCodeMatrix = encode_qr_matrix(&qr_uri).unwrap();
    assert_eq!(pc_qr_matrix, encoded_matrix);
    let mobile_state: AgentClientState = AgentClientState::initialize(
        temp_mobile_ws.clone(),
        Some(temp_mobile_home.clone()),
        DevicePlatform::Android,
        PermissionMode::AutoSafe,
    );
    assert!(
        mobile_state
            .get_model_store()
            .get_untracked()
            .active_profile()
            .is_none()
    );
    let paired_pc: PairedPcProfile = mobile_state.pair_pc_from_uri(&qr_uri).unwrap();
    assert!(paired_pc.get_online());
    assert_eq!(paired_pc.get_token(), "wave11-real-pair-token");
    assert_eq!(mobile_state.get_paired_pcs().get_untracked().len(), 1);
    let mobile_paired_path: PathBuf = mobile_state.active_paired_pcs_path();
    assert!(mobile_paired_path.exists());
    let disk_paired_store: PairedPcStore = load_paired_pcs(&mobile_paired_path);
    assert_eq!(disk_paired_store.get_peers().len(), 1);
    assert_eq!(
        disk_paired_store.get_peers()[0].get_id(),
        paired_pc.get_id()
    );
    assert!(
        !mobile_state
            .get_new_chat_target_picker_open()
            .get_untracked()
    );
    mobile_state.request_new_chat_from_plus_button();
    assert!(
        mobile_state
            .get_new_chat_target_picker_open()
            .get_untracked()
    );
    let remote_target: ThreadExecutionTarget = ThreadExecutionTarget::RemotePc {
        pc_id: paired_pc.get_id().clone(),
        pc_name: paired_pc.get_name().clone(),
    };
    let remote_tid: String = mobile_state.create_new_thread_with_target(remote_target.clone());
    assert!(
        !mobile_state
            .get_new_chat_target_picker_open()
            .get_untracked()
    );
    assert_eq!(
        mobile_state.get_active_thread_id().get_untracked(),
        remote_tid
    );
    assert_eq!(
        mobile_state.get_active_thread_target().get_untracked(),
        remote_target
    );
    mobile_state.submit_user_input("Create pc_remote_proof.txt on my PC workspace.");
    let (_saw_think_stream, _saw_call_stream): (bool, bool) =
        wait_state_llm_idle(&mobile_state, 12_000);
    let pc_proof_file: PathBuf = temp_pc_ws.join("pc_remote_proof.txt");
    let mobile_proof_file: PathBuf = temp_mobile_ws.join("pc_remote_proof.txt");
    assert!(pc_proof_file.exists());
    assert!(!mobile_proof_file.exists());
    assert_eq!(
        fs::read_to_string(&pc_proof_file).unwrap(),
        "executed-on-pc-workspace-wave11"
    );
    let msgs_turn1: Vec<ChatMessageData> = mobile_state.get_chat_messages().get_untracked();
    let assistant_turn1: &ChatMessageData = msgs_turn1
        .iter()
        .rev()
        .find(|m: &&ChatMessageData| m.get_role() == ChatRole::Assistant)
        .expect("assistant message after Turn 1");
    assert!(
        assistant_turn1
            .get_content()
            .contains("Created pc_remote_proof.txt directly inside your PC workspace.")
    );
    let reasonings_turn1: BTreeMap<String, String> =
        mobile_state.get_message_reasonings().get_untracked();
    let turn1_thinking: &String = reasonings_turn1
        .get(assistant_turn1.get_id())
        .expect("assistant message reasoning trace after Turn 1");
    assert!(turn1_thinking.contains("Planning remote write to pc_remote_proof.txt on PC."));
    let turn1_calls: Vec<AgentCallRecord> = mobile_state.get_thread_call_records().get_untracked();
    assert!(turn1_calls.iter().any(|rec: &AgentCallRecord| {
        rec.get_name() == TOOL_WRITE_FILE
            && rec.get_arguments_json().contains("pc_remote_proof.txt")
            && rec.get_output_text().contains("pc_remote_proof.txt")
    }));
    pc_state.set_permission_mode(PermissionMode::AskAlways);
    mobile_state.submit_user_input("Run the approval-gated proof shell command on PC.");
    let _: (bool, bool) = wait_state_llm_idle(&mobile_state, 12_000);
    let pc_cmd_proof_file: PathBuf = temp_pc_ws.join("pc_approved_cmd.txt");
    let mobile_cmd_proof_file: PathBuf = temp_mobile_ws.join("pc_approved_cmd.txt");
    assert!(!pc_cmd_proof_file.exists());
    assert!(!mobile_cmd_proof_file.exists());
    let resume_snap: PendingToolResumeState = mobile_state
        .pending_tool_resume_snapshot()
        .expect("Mobile must hold pending PC ApprovalGate");
    assert_eq!(resume_snap.get_pending().len(), 1);
    let pending_approval: &LlmPendingApproval = &resume_snap.get_pending()[0];
    assert_eq!(pending_approval.get_tool_name(), TOOL_RUN_COMMAND);
    let approval_id: String = pending_approval.get_approval_id().clone();
    assert!(
        mobile_state
            .get_dynamic_blocks()
            .get_untracked()
            .iter()
            .any(|b: &DynamicUiBlock| {
                matches!(
                    b,
                    DynamicUiBlock::ApprovalGate {
                        approval_id: bid,
                        ..
                    } if bid.as_str() == approval_id.as_str()
                )
            })
    );
    mobile_state.resolve_approval(&approval_id, true, false);
    let _: (bool, bool) = wait_state_llm_idle(&mobile_state, 12_000);
    assert!(mobile_state.pending_tool_resume_snapshot().is_none());
    assert!(pc_cmd_proof_file.exists());
    assert!(!mobile_cmd_proof_file.exists());
    assert!(
        fs::read_to_string(&pc_cmd_proof_file)
            .unwrap()
            .contains("remote_pc_approved_proof")
    );
    let msgs_turn2: Vec<ChatMessageData> = mobile_state.get_chat_messages().get_untracked();
    assert!(msgs_turn2.iter().any(|m: &ChatMessageData| {
        m.get_role() == ChatRole::Assistant
            && m.get_content()
                .contains("Approved command executed cleanly on PC: remote_pc_approved_ok")
    }));
    let captured_llm_reqs: Vec<Value> = llm_handle.join().unwrap();
    assert_eq!(captured_llm_reqs.len(), 4);
    let step2_tool_json: String = to_string(&captured_llm_reqs[1]).unwrap();
    assert!(step2_tool_json.contains("pc_remote_proof.txt"));
    let step4_tool_json: String = to_string(&captured_llm_reqs[3]).unwrap();
    assert!(step4_tool_json.contains("remote_pc_approved_ok"));
    let mobile_restarted: AgentClientState = AgentClientState::initialize(
        temp_mobile_ws.clone(),
        Some(temp_mobile_home.clone()),
        DevicePlatform::Android,
        PermissionMode::AutoSafe,
    );
    assert_eq!(mobile_restarted.get_paired_pcs().get_untracked().len(), 1);
    assert_eq!(
        mobile_restarted.get_paired_pcs().get_untracked()[0].get_id(),
        paired_pc.get_id()
    );
    assert_eq!(
        mobile_restarted.get_active_thread_id().get_untracked(),
        remote_tid
    );
    assert_eq!(
        mobile_restarted.get_active_thread_target().get_untracked(),
        remote_target
    );
    let restored_thread: AgentConversationThread = mobile_restarted
        .get_threads()
        .get_untracked()
        .into_iter()
        .find(|t: &AgentConversationThread| t.get_id().as_str() == remote_tid.as_str())
        .expect("restored RemotePc thread after cold restart");
    assert_eq!(*restored_thread.get_execution_target(), remote_target);
    assert!(
        restored_thread
            .get_messages()
            .iter()
            .any(|m: &ChatMessageData| {
                m.get_content()
                    .contains("Approved command executed cleanly on PC: remote_pc_approved_ok")
            })
    );
    pc_state.stop_local_pc_bridge();
    assert!(pc_state.get_local_pair_qr_uri().get_untracked().is_empty());
    assert!(
        pc_state
            .get_local_pair_qr_matrix()
            .get_untracked()
            .is_none()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&temp_pc_ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&temp_mobile_ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&temp_pc_home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&temp_mobile_home);
}

#[test]
fn wave11_all_viewports_pair_ui_light_dark_consistency_audit() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave11-pair-ui-audit");
    seed_sample_workspace(&ws);
    let viewports: [(PlatformKind, u32, u32, SafeAreaInsets); 8] = [
        (
            PlatformKind::Android,
            320,
            640,
            SafeAreaInsets::new(24.0, 16.0, 0.0, 0.0),
        ),
        (
            PlatformKind::Android,
            360,
            800,
            SafeAreaInsets::new(28.0, 20.0, 0.0, 0.0),
        ),
        (
            PlatformKind::Ios,
            390,
            844,
            SafeAreaInsets::new(47.0, 34.0, 0.0, 0.0),
        ),
        (
            PlatformKind::IpadOs,
            768,
            1024,
            SafeAreaInsets::new(24.0, 20.0, 0.0, 0.0),
        ),
        (PlatformKind::MacOs, 1024, 768, SafeAreaInsets::default()),
        (PlatformKind::MacOs, 1280, 800, SafeAreaInsets::default()),
        (PlatformKind::Windows, 1440, 900, SafeAreaInsets::default()),
        (PlatformKind::Linux, 1920, 1080, SafeAreaInsets::default()),
    ];
    let remote_ws: PathBuf = make_app_temp_dir("wave11-ui-remote");
    fs::write(remote_ws.join("remote-only.txt"), "remote tree").unwrap();
    let remote_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        remote_ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let mut studio: PeerBridgeServer = PeerBridgeServer::start(
        "127.0.0.1:0",
        "tok-studio-1".to_string(),
        remote_engine.clone(),
    )
    .unwrap();
    let mut work: PeerBridgeServer =
        PeerBridgeServer::start("127.0.0.1:0", "tok-work-2".to_string(), remote_engine).unwrap();
    let mut peer_a: PairedPcProfile = PairedPcProfile::new(
        "pc-studio-mac".to_string(),
        "Studio Mac".to_string(),
        studio.endpoint_url(),
        "tok-studio-1".to_string(),
        "euv-agent".to_string(),
        "claude-sonnet-4-5".to_string(),
    );
    let _: &mut PairedPcProfile = peer_a.set_online(true);
    let mut peer_b: PairedPcProfile = PairedPcProfile::new(
        "pc-work-linux".to_string(),
        "Work Linux".to_string(),
        work.endpoint_url(),
        "tok-work-2".to_string(),
        "backend-monorepo".to_string(),
        "gpt-4.1".to_string(),
    );
    let _: &mut PairedPcProfile = peer_b.set_online(true);
    for peer in [&peer_a, &peer_b] {
        assert!(
            peer.get_endpoint_url().starts_with("http://127.0.0.1:"),
            "pair UI must not contact LAN peers"
        );
    }
    let mut all_violations: Vec<String> = Vec::new();
    for (platform, vw, vh, safe_area) in viewports.into_iter() {
        reset_reactive_runtime();
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            vw,
            vh,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        spec.set_safe_area(safe_area);
        let (mut app, state): (App, AgentClientState) =
            create_agent_app_for_platform(spec).unwrap();
        let _: bool = state
            .get_paired_pcs()
            .set(vec![peer_a.clone(), peer_b.clone()]);
        let _: bool = state.get_host_bind_input().set("127.0.0.1:0".to_string());
        let _: bool = state
            .get_peer_token_input()
            .set("wave11-ui-audit-token".to_string());
        let qr_uri: String = state.start_local_pc_bridge_with_qr().unwrap();
        assert!(qr_uri.starts_with(PAIR_URI_SCHEME));
        let remote_tid: String =
            state.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
                pc_id: peer_a.get_id().clone(),
                pc_name: peer_a.get_name().clone(),
            });
        assert!(!remote_tid.is_empty());
        let tree: FileTreeNode = state.get_workspace_tree().get_untracked();
        assert!(
            tree.get_children()
                .iter()
                .any(|node: &FileTreeNode| node.get_name() == "remote-only.txt"),
            "{platform:?}: remote tree must load before the UI audit"
        );
        assert!(
            !tree
                .get_children()
                .iter()
                .any(|node: &FileTreeNode| node.get_name() == "AGENTS.md")
        );
        state.push_chat_turn(
            ChatRole::User,
            "You",
            "Run cargo test on my Studio Mac.".to_string(),
            Vec::new(),
        );
        state.push_chat_turn(
            ChatRole::Assistant,
            "Assistant",
            "Executed remotely on Studio Mac: all tests green.".to_string(),
            Vec::new(),
        );
        for theme_pass in ["light", "dark"] {
            if theme_pass == "dark" {
                state.toggle_theme_mode();
                let _: FrameStats = settle_app_animations(&mut app);
            }
            let tag: String = format!("{vw}x{vh}-{theme_pass}");
            let _: FrameStats = settle_app_animations(&mut app);
            assert!(
                scene_visible_text_contains_w11(&app, CHAT_REMOTE_PC_BADGE_PREFIX),
                "[{tag}] Remote PC chat badge must be visible"
            );
            all_violations.extend(collect_wave11_ui_violations(
                &app,
                &format!("{tag}-remote-pc-chat"),
            ));
            state.request_new_chat_from_plus_button();
            let _: FrameStats = settle_app_animations(&mut app);
            assert!(state.get_new_chat_target_picker_open().get_untracked());
            let loc: AppLocale = state.active_locale_untracked();
            assert!(
                scene_visible_text_contains_w11(&app, t(loc, I18N_KEY_SHELL_PICKER_TITLE)),
                "[{tag}] New Chat Target Picker title must be visible"
            );
            assert!(
                scene_visible_text_contains_w11(&app, t(loc, I18N_KEY_SHELL_PICKER_LOCAL_TITLE)),
                "[{tag}] Local Device option must be visible in picker"
            );
            assert!(
                scene_visible_text_contains_w11(&app, "Studio Mac"),
                "[{tag}] Paired PC option must be visible in picker"
            );
            assert!(
                scene_visible_text_contains_w11(&app, t(loc, I18N_KEY_SHELL_PICKER_PAIR_NEW)),
                "[{tag}] Pair New PC action must be visible in picker"
            );
            all_violations.extend(collect_wave11_ui_violations(
                &app,
                &format!("{tag}-plus-target-picker"),
            ));
            let _: bool = state.get_new_chat_target_picker_open().set(false);
            let _: FrameStats = settle_app_animations(&mut app);
            state.push_overlay(OverlayLayer::SettingsModal);
            let _: FrameStats = settle_app_animations(&mut app);
            if let Some((_, px, py)) =
                find_visible_text_center_w11(&app, t(loc, I18N_KEY_SET_TAB_PEER))
            {
                click_point_w11(&mut app, px, py);
                let _: FrameStats = settle_app_animations(&mut app);
            }
            assert!(
                scene_visible_text_contains_w11(&app, SET_SEC_QR_HOST_TITLE),
                "[{tag}] Host This PC section must render in Settings Peer tab"
            );
            assert!(
                scene_visible_text_contains_w11(&app, SET_SEC_PAIR_PC_TITLE),
                "[{tag}] Pair With a PC section must render in Settings Peer tab"
            );
            let qr_bounds: Option<Rect> = find_visible_a11y_bounds_w11(&app, SET_QR_CANVAS_A11Y);
            assert!(
                qr_bounds.is_some(),
                "[{tag}] Scannable QR canvas must render with positive bounds"
            );
            all_violations.extend(collect_wave11_ui_violations(
                &app,
                &format!("{tag}-settings-peer-qr"),
            ));
            let _: bool = state.pop_top_overlay();
            let _: FrameStats = settle_app_animations(&mut app);
        }
        state.stop_local_pc_bridge();
    }
    studio.stop();
    work.stop();
    fs::remove_dir_all(&remote_ws).unwrap();
    assert!(
        all_violations.is_empty(),
        "Wave 11 8-viewport x Pair UI x light/dark audit found {} violation(s):\n{}",
        all_violations.len(),
        all_violations.join("\n")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
