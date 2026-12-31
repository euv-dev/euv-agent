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

fn scroll_text_into_view_and_click_w11(app: &mut App, label: &str) {
    let found: Option<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut result: Option<(NodeId, Rect)> = None;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(ref txt) = *node.get_kind()
                    && txt == label
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        result = Some((nid, bounds));
                    }
                }
            }
            result
        },
        None,
    );
    let Some((nid, _)) = found else {
        return;
    };
    let scroll_ancestors: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| -> Vec<NodeId> {
            let mut out: Vec<NodeId> = Vec::new();
            let mut cur: Option<NodeId> = Some(nid);
            while let Some(id) = cur {
                let Some(n) = tree.get_node(id) else {
                    break;
                };
                if matches!(n.get_kind(), NodeKind::ScrollView) {
                    out.push(id);
                }
                cur = n.parent_id();
            }
            out.reverse();
            out
        },
        Vec::new(),
    );
    for scroll_id in scroll_ancestors.into_iter() {
        let pair: Option<(Rect, Rect)> = app.get_scene().with_read(
            |tree: &SceneTree| -> Option<(Rect, Rect)> {
                Some((
                    tree.node_screen_bounds(scroll_id)?,
                    tree.node_screen_bounds(nid)?,
                ))
            },
            None,
        );
        if let Some((sb, target_bounds)) = pair {
            let sx: f32 = sb.get_x() + sb.get_width() * 0.5;
            let sy: f32 = sb.get_y() + sb.get_height() * 0.5;
            let dx: f32 = target_bounds.get_x() + target_bounds.get_width() * 0.5 - sx;
            let dy: f32 = target_bounds.get_y() + target_bounds.get_height() * 0.5 - sy;
            if dx.abs() > 4.0 || dy.abs() > 4.0 {
                let wid: WindowId = app.get_window_state().get_id();
                app.dispatch_window_event(WindowEvent::PointerMove(
                    wid,
                    PointerEvent::mouse(sx, sy),
                ));
                app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(dx, dy)));
                let _: FrameStats = settle_app_animations(app);
            }
        }
    }
    if let Some((_, cx, cy)) = find_visible_text_center_w11(app, label) {
        click_point_w11(app, cx, cy);
        let _: FrameStats = settle_app_animations(app);
    }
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
    ReactiveRuntime::reset();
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
    let encoded_matrix: QrCodeMatrix = QrCodeMatrix::encode(&qr_uri).unwrap();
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
    let disk_paired_store: PairedPcStore = QrCodeMatrix::load_paired_pcs(&mobile_paired_path);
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

#[cfg(unix)]
#[test]
fn non_git_workspace_initialization_and_refresh_skip_git_subprocess() {
    if let Some(root) = env::var_os("EUV_PAIR_NON_GIT_PROBE") {
        let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
        let state: AgentClientState = AgentClientState::initialize(
            PathBuf::from(root),
            None,
            DevicePlatform::MacOs,
            PermissionMode::AutoSafe,
        );
        state.refresh_workspace_tree();
        return;
    }
    let ws: PathBuf = make_app_temp_dir("non-git-workspace");
    seed_sample_workspace(&ws);
    let fake_bin: PathBuf = make_app_temp_dir("non-git-fake-bin");
    let marker: PathBuf = fake_bin.join("git-invoked");
    let fake_git: PathBuf = fake_bin.join("git");
    fs::write(
        &fake_git,
        "#!/bin/sh\nprintf invoked > \"$EUV_PAIR_GIT_MARKER\"\nexit 1\n",
    )
    .unwrap();
    fs::set_permissions(&fake_git, fs::Permissions::from_mode(0o755)).unwrap();
    let result: Output = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "tests::wave11::r#fn::non_git_workspace_initialization_and_refresh_skip_git_subprocess",
            "--test-threads=1",
        ])
        .env("EUV_PAIR_NON_GIT_PROBE", &ws)
        .env("EUV_PAIR_GIT_MARKER", &marker)
        .env("PATH", &fake_bin)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .unwrap();
    let git_invoked: bool = marker.exists();
    let _: Result<(), io::Error> = fs::remove_dir_all(&fake_bin);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    assert!(result.status.success(), "{result:?}");
    assert!(
        String::from_utf8_lossy(&result.stdout).contains("1 passed"),
        "{result:?}"
    );
    assert!(
        !git_invoked,
        "non-Git workspace initialization and refresh must not spawn git"
    );
}

#[cfg(unix)]
#[test]
fn symlinked_workspace_uses_the_physical_git_parent() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let parent: PathBuf = make_app_temp_dir("git-real-parent");
    let repository: PathBuf = parent.join("repository");
    fs::create_dir_all(&repository).unwrap();
    init_test_git_repo(&repository);
    let nested: PathBuf = repository.join("nested");
    fs::create_dir_all(&nested).unwrap();
    fs::write(repository.join("dirty.txt"), "dirty\n").unwrap();
    let alias: PathBuf = parent.join("external-link");
    symlink(&nested, &alias).unwrap();
    let state: AgentClientState =
        AgentClientState::initialize(alias, None, DevicePlatform::MacOs, PermissionMode::AutoSafe);
    assert!(
        state
            .get_git_statuses()
            .get_untracked()
            .contains_key("dirty.txt")
    );
    state.refresh_workspace_tree();
    assert!(
        state
            .get_git_statuses()
            .get_untracked()
            .contains_key("dirty.txt")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&parent);
}

#[test]
fn git_workspace_statuses_survive_fast_path_for_root_and_nested_workspace() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let repo_root: PathBuf = make_app_temp_dir("git-status-workspace");
    init_test_git_repo(&repo_root);
    let nested_workspace: PathBuf = repo_root.join("nested");
    fs::create_dir_all(&nested_workspace).unwrap();
    fs::write(repo_root.join("dirty.txt"), "dirty\n").unwrap();
    for workspace in [repo_root.clone(), nested_workspace] {
        ReactiveRuntime::reset();
        let state: AgentClientState = AgentClientState::initialize(
            workspace,
            None,
            DevicePlatform::MacOs,
            PermissionMode::AutoSafe,
        );
        assert!(
            state
                .get_git_statuses()
                .get_untracked()
                .contains_key("dirty.txt")
        );
        state.refresh_workspace_tree();
        assert!(
            state
                .get_git_statuses()
                .get_untracked()
                .contains_key("dirty.txt")
        );
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&repo_root);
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
        ReactiveRuntime::reset();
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
            AgentClientState::create_app_for_platform(spec).unwrap();
        state.set_ui_locale(AppLocale::En);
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
        let remote_deadline: Instant = Instant::now() + Duration::from_secs(3);
        while Instant::now() < remote_deadline {
            if state.poll_async_workspace_tree_refresh() {
                break;
            }
            sleep(Duration::from_millis(10));
        }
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
                "[{tag}] Pair New Device action must be visible in picker"
            );
            all_violations.extend(collect_wave11_ui_violations(
                &app,
                &format!("{tag}-plus-target-picker"),
            ));
            let _: bool = state.get_new_chat_target_picker_open().set(false);
            let _: FrameStats = settle_app_animations(&mut app);
            state.select_plugin_view(VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS);
            let _: FrameStats = settle_app_animations(&mut app);
            let pair_loc: AppLocale = state.active_locale_untracked();
            scroll_text_into_view_and_click_w11(
                &mut app,
                t(pair_loc, I18N_KEY_SETTINGS_SEC_PAIRING),
            );
            assert!(
                scene_visible_text_contains_w11(&app, SET_SEC_QR_HOST_TITLE),
                "[{tag}] Host This PC section must render in Peer Bridge plugin view"
            );
            assert!(
                scene_visible_text_contains_w11(&app, SET_SEC_PAIR_PC_TITLE),
                "[{tag}] Pair With a PC section must render in Peer Bridge plugin view"
            );
            let qr_bounds: Option<Rect> = find_visible_a11y_bounds_w11(&app, SET_QR_CANVAS_A11Y);
            assert!(
                qr_bounds.is_some(),
                "[{tag}] Scannable QR canvas must render with positive bounds"
            );
            all_violations.extend(collect_wave11_ui_violations(
                &app,
                &format!("{tag}-peer-bridge-qr"),
            ));
            state.select_plugin_view(VIEW_ID_CORE_CHAT);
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

#[test]
fn state_deferred_init_debounced_threads_and_active_title_sync() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let root: PathBuf = make_app_temp_dir("state-deferred-init");
    let ws: PathBuf = root.join("ws");
    let home: PathBuf = root.join("home");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&home).unwrap();
    init_test_git_repo(&ws);
    fs::write(ws.join("dirty.txt"), "changed\n").unwrap();
    fs::write(ws.join("AGENTS.md"), "# Rules\nKeep state clean.\n").unwrap();
    let headless_state: AgentClientState = AgentClientState::initialize_deferred(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    assert!(headless_state.get_git_statuses().get_untracked().is_empty());
    assert!(
        headless_state
            .get_progressive_state()
            .get_untracked()
            .get_discovered()
            .is_empty()
    );
    headless_state.schedule_persist_threads_store();
    headless_state.flush_debounced_threads_store();
    headless_state.run_deferred_post_frame1_init();
    assert!(
        headless_state
            .get_git_statuses()
            .get_untracked()
            .contains_key("dirty.txt")
    );
    assert!(
        !headless_state
            .get_progressive_state()
            .get_untracked()
            .get_discovered()
            .is_empty()
    );
    headless_state.run_deferred_post_frame1_init();
    ReactiveRuntime::reset();
    let state: AgentClientState = AgentClientState::initialize_deferred(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    assert!(state.get_git_statuses().get_untracked().is_empty());
    state.run_deferred_post_frame1_init();
    for _ in 0..200 {
        if state.poll_deferred_post_frame1_init() || !state.has_pending_deferred_startup() {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(
        state
            .get_git_statuses()
            .get_untracked()
            .contains_key("dirty.txt")
    );
    state.flush_debounced_threads_store();
    let first_tid: String = state.get_active_thread_id().get_untracked();
    assert_eq!(
        state.get_active_thread_title().get_untracked(),
        DEFAULT_THREAD_TITLE
    );
    state.schedule_persist_threads_store();
    assert!(state.active_threads_store_path().is_file());
    state.schedule_persist_threads_store();
    state.flush_debounced_threads_store();
    sleep(Duration::from_millis(THREADS_PERSIST_DEBOUNCE_MS + 40));
    state.flush_debounced_threads_store();
    sleep(Duration::from_millis(THREADS_PERSIST_DEBOUNCE_MS + 40));
    state.schedule_persist_threads_store();
    let second_tid: String = state.create_new_thread();
    assert_eq!(
        state.get_active_thread_title().get_untracked(),
        DEFAULT_THREAD_TITLE
    );
    let bg_msg_id: String = state.append_message_to_thread_returning_id(
        &first_tid,
        ChatRole::User,
        CHAT_AUTHOR_USER,
        ("Background thread title seed".to_string(), String::new()),
        Vec::new(),
        None,
    );
    assert!(!bg_msg_id.is_empty());
    assert!(state.rename_thread(&second_tid, "Active Renamed Title"));
    assert_eq!(
        state.get_active_thread_title().get_untracked(),
        "Active Renamed Title"
    );
    assert!(state.rename_thread(&first_tid, "Background Renamed Title"));
    assert_eq!(
        state.get_active_thread_title().get_untracked(),
        "Active Renamed Title"
    );
    state.select_thread(&first_tid);
    assert_eq!(
        state.get_active_thread_title().get_untracked(),
        "Background Renamed Title"
    );
    state.set_permission_mode(PermissionMode::Yolo);
    let mut sub_store: SubAgentConfigStore = state.subagent_config_store_snapshot();
    let _: &mut SubAgentConfigStore = sub_store.set_max_concurrent_agents(4);
    state.save_subagent_config_store(sub_store);
    assert_eq!(
        state
            .subagent_config_store_snapshot()
            .get_max_concurrent_agents(),
        4
    );
    ReactiveRuntime::reset();
    let reloaded: AgentClientState = AgentClientState::initialize_deferred(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    assert_eq!(
        reloaded.get_permission_policy().get_untracked().get_mode(),
        PermissionMode::Yolo
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn state_voice_config_setters_secret_resolution_read_aloud_and_events() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let root: PathBuf = make_app_temp_dir("state-voice-setters");
    let ws: PathBuf = root.join("ws");
    let home: PathBuf = root.join("home");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&home).unwrap();
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    state.set_ui_locale(AppLocale::En);
    state.speak_latest_assistant_reply();
    assert_eq!(
        state.get_voice_notice().get_untracked(),
        MSG_VOICE_NO_REPLY_TO_SPEAK
    );
    assert_eq!(
        state.get_voice_studio_notice().get_untracked(),
        MSG_VOICE_NO_REPLY_TO_SPEAK
    );
    state.speak_text_now("   ");
    assert!(state.get_speaking_message_id().get_untracked().is_none());
    state.speak_message_now("   ", "   ");
    assert!(state.get_speaking_message_id().get_untracked().is_none());
    state.select_tts_model("   ");
    state.select_stt_model("   ");
    state.set_voice_api_base_url("http://127.0.0.1:1/v1");
    state.set_voice_api_key("sk-voice-secret-test-key");
    state.set_voice_api_tts_model("gpt-4o-mini-tts");
    state.set_voice_api_stt_model("whisper-1");
    state.set_voice_tts_voice_name("nova");
    state.set_voice_tts_rate(1.35);
    state.set_voice_tts_rate(f32::NAN);
    state.set_voice_tts_rate(1.25);
    state.set_voice_auto_speak_replies(true);
    state.set_voice_stt_language("en-US");
    state.select_tts_model(VOICE_MODEL_ID_API_TTS);
    state.select_stt_model(VOICE_MODEL_ID_API_STT);
    let voice_cfg: VoiceConfig = state.get_voice_config().get_untracked();
    assert_eq!(voice_cfg.get_api_base_url(), "http://127.0.0.1:1/v1");
    assert_eq!(voice_cfg.get_api_tts_model(), "gpt-4o-mini-tts");
    assert_eq!(voice_cfg.get_api_stt_model(), "whisper-1");
    assert_eq!(voice_cfg.get_tts_voice_name(), "nova");
    assert!((voice_cfg.get_tts_rate() - 1.25).abs() < 0.01);
    assert!(voice_cfg.get_auto_speak_replies());
    assert_eq!(voice_cfg.get_stt_language(), "en-US");
    assert_eq!(voice_cfg.get_active_tts_model_id(), VOICE_MODEL_ID_API_TTS);
    assert_eq!(voice_cfg.get_active_stt_model_id(), VOICE_MODEL_ID_API_STT);
    assert_eq!(
        state.get_voice_notice().get_untracked(),
        state.get_voice_studio_notice().get_untracked()
    );
    let presets: Vec<ProviderPresetSpec> = ModelConfigStore::default_provider_presets();
    state.apply_provider_preset(&presets[0]);
    let _: bool = state
        .get_model_form_base_url()
        .set("http://127.0.0.1:1/v1".to_string());
    let _: bool = state
        .get_model_form_api_key()
        .set("sk-fallback-llm-key".to_string());
    state.save_model_form_and_activate().unwrap();
    state.push_chat_turn(
        ChatRole::Assistant,
        "Assistant",
        "Testing live speech synthesis fallback path.".to_string(),
        Vec::new(),
    );
    state.toggle_speak_message("turn-1", "Hello from read aloud.");
    assert_eq!(
        state.get_speaking_message_id().get_untracked().as_deref(),
        Some("turn-1")
    );
    state.toggle_speak_message("turn-1", "Hello from read aloud.");
    assert!(state.get_speaking_message_id().get_untracked().is_none());
    assert!(!state.get_voice_is_speaking().get_untracked());
    assert_eq!(state.get_voice_notice().get_untracked(), MSG_VOICE_STOPPED);
    assert_eq!(
        state.get_voice_studio_notice().get_untracked(),
        MSG_VOICE_STOPPED
    );
    state.speak_latest_assistant_reply();
    let deadline: Instant = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        let _: bool = state.poll_voice_events();
        if !state.get_voice_busy().get_untracked() {
            break;
        }
        sleep(Duration::from_millis(20));
    }
    assert_eq!(
        state.get_voice_notice().get_untracked(),
        state.get_voice_studio_notice().get_untracked()
    );
    let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
    {
        let AgentClientState {
            pending_voice_rxs, ..
        } = &state;
        pending_voice_rxs.borrow_mut().push(rx);
    }
    let _: Result<(), SendError<VoiceAsyncEvent>> = tx.send(VoiceAsyncEvent::DownloadProgress {
        model_id: VOICE_RUNTIME_DOWNLOAD_KEY.to_string(),
        message: "50%".to_string(),
    });
    let _: Result<(), SendError<VoiceAsyncEvent>> = tx.send(VoiceAsyncEvent::DownloadProgress {
        model_id: VOICE_MODEL_ID_KOKORO_V1.to_string(),
        message: "75%".to_string(),
    });
    let _: Result<(), SendError<VoiceAsyncEvent>> = tx.send(
        VoiceAsyncEvent::RuntimeInstallFinished(Ok(ws.join("sherpa"))),
    );
    let _: Result<(), SendError<VoiceAsyncEvent>> = tx.send(
        VoiceAsyncEvent::RuntimeInstallFinished(Err("runtime err".to_string())),
    );
    let _: Result<(), SendError<VoiceAsyncEvent>> = tx.send(VoiceAsyncEvent::SynthesisFinished {
        generation: 0,
        outcome: Ok(VoiceSynthesisResult::new(
            VOICE_MODEL_ID_SYSTEM_NATIVE.to_string(),
            "default".to_string(),
            String::new(),
            12,
            "os-native".to_string(),
            true,
        )),
    });
    let _: Result<(), SendError<VoiceAsyncEvent>> = tx.send(VoiceAsyncEvent::SynthesisFinished {
        generation: 0,
        outcome: Err("tts err".to_string()),
    });
    let _: Result<(), SendError<VoiceAsyncEvent>> =
        tx.send(VoiceAsyncEvent::TranscriptionFinished {
            generation: 0,
            outcome: Ok(VoiceTranscriptionResult::new(
                VOICE_MODEL_ID_API_STT.to_string(),
                "en-US".to_string(),
                "dictated first".to_string(),
                45,
                "api-stt".to_string(),
            )),
            apply_to_composer: true,
        });
    let _: Result<(), SendError<VoiceAsyncEvent>> =
        tx.send(VoiceAsyncEvent::TranscriptionFinished {
            generation: 0,
            outcome: Ok(VoiceTranscriptionResult::new(
                VOICE_MODEL_ID_API_STT.to_string(),
                "en-US".to_string(),
                "dictated second".to_string(),
                30,
                "api-stt".to_string(),
            )),
            apply_to_composer: true,
        });
    let _: Result<(), SendError<VoiceAsyncEvent>> =
        tx.send(VoiceAsyncEvent::TranscriptionFinished {
            generation: 0,
            outcome: Err("stt err".to_string()),
            apply_to_composer: false,
        });
    let _: Result<(), SendError<VoiceAsyncEvent>> =
        tx.send(VoiceAsyncEvent::ModelDownloadFinished {
            model_id: VOICE_MODEL_ID_KOKORO_V1.to_string(),
            outcome: Ok(ws.join("kokoro.onnx")),
        });
    let _: Result<(), SendError<VoiceAsyncEvent>> =
        tx.send(VoiceAsyncEvent::ModelDownloadFinished {
            model_id: VOICE_MODEL_ID_KOKORO_V1.to_string(),
            outcome: Err("download err".to_string()),
        });
    drop(tx);
    assert!(state.poll_voice_events());
    assert_eq!(
        state.get_composer_draft().get_untracked(),
        "dictated first dictated second"
    );
    assert!(
        state
            .get_voice_notice()
            .get_untracked()
            .contains("Download")
    );
    assert_eq!(
        state.get_voice_notice().get_untracked(),
        state.get_voice_studio_notice().get_untracked()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn state_voice_call_orb_telemetry_and_mic_error_surfacing() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("state-orb-telemetry");
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    assert!(!state.tick_voice_call_audio_frame(f32::NAN));
    assert!((state.orb_last_dt_secs() - ORB_FRAME_DT_DEFAULT_SECS).abs() < 1e-4);
    assert!(!state.tick_voice_call_audio_frame(5.0));
    assert!((state.orb_last_dt_secs() - ORB_FRAME_DT_MAX_SECS).abs() < 1e-4);
    assert!(!state.tick_voice_call_audio_frame(0.0));
    assert_eq!(
        state.get_orb_audio_source().get_untracked(),
        OrbAudioSource::Silent
    );
    state.start_voice_call();
    let tid: String = state.get_active_thread_id().get_untracked();
    assert!(state.tick_voice_call_audio_frame(1.0 / 60.0));
    let loud_pcm: Vec<i16> = (0..320)
        .map(|idx: usize| {
            let phase: f32 = (idx as f32) * 0.25;
            (phase.sin() * 24_000.0) as i16
        })
        .collect();
    state
        .voice_engine()
        .publish_audio_meter_pcm(&loud_pcm, VoiceAudioMeterSource::Mic);
    assert!(state.tick_voice_call_audio_frame(1.0 / 60.0));
    assert!(state.get_orb_audio_rms().get_untracked() > 0.0);
    assert_eq!(
        state.get_orb_audio_source().get_untracked(),
        OrbAudioSource::Mic
    );
    state
        .voice_engine()
        .publish_audio_meter_pcm(&loud_pcm, VoiceAudioMeterSource::Tts);
    assert!(state.tick_voice_call_audio_frame(1.0 / 60.0));
    assert_eq!(
        state.get_orb_audio_source().get_untracked(),
        OrbAudioSource::Tts
    );
    state.voice_engine().reset_audio_meter();
    assert!(state.tick_voice_call_audio_frame(1.0 / 60.0));
    assert_eq!(
        state.get_orb_audio_source().get_untracked(),
        OrbAudioSource::Silent
    );
    let (err_tx, err_rx): VoiceCallUtteranceChannel = channel();
    {
        let AgentClientState { voice_calls, .. } = &state;
        if let Some(sess) = voice_calls.borrow_mut().get_mut(&tid) {
            sess.utterance_rx = Some(err_rx);
        }
    }
    let _: Result<(), SendError<Result<String, String>>> =
        err_tx.send(Err("Microphone unavailable: denied".to_string()));
    drop(err_tx);
    assert!(state.poll_voice_call());
    assert!(
        state
            .get_voice_notice()
            .get_untracked()
            .contains("Microphone unavailable")
    );
    assert_eq!(
        state.get_voice_notice().get_untracked(),
        state.get_voice_studio_notice().get_untracked()
    );
    state.end_voice_call();
    assert_eq!(state.get_orb_audio_rms().get_untracked(), 0.0);
    assert_eq!(state.get_orb_audio_bands().get_untracked(), [0.0; 8]);
    assert_eq!(
        state.get_orb_audio_source().get_untracked(),
        OrbAudioSource::Silent
    );
    assert!(!state.tick_voice_call_audio_frame(1.0 / 60.0));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn agent_defaults_to_system_theme_and_updates_dynamically_without_restart() {
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("sys-theme-agent");
    let mut window_cfg: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = window_cfg
        .set_title(APP_WINDOW_TITLE.to_string())
        .set_size(1280, 800)
        .set_render(RenderConfig::default());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(window_cfg);
    let mut headless: HeadlessPlatform = HeadlessPlatform::default();
    headless.set_system_dark_mode(true);
    let backend: Box<dyn PlatformBackend> = Box::new(headless);
    let mut app: App = App::with_platform(app_cfg, backend).unwrap();
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let mount_state: AgentClientState = state.clone();
    let mount_root = move || -> NodeId { render_agent_root(&mount_state) };
    let _: NodeId = app.mount(mount_root);
    let dark_stats: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        state.get_theme().get_mode_preference().get_untracked(),
        ThemeModePreference::System
    );
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Light));
    let light_stats: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Light
    );
    assert_ne!(
        light_stats.get_frame_hash(),
        dark_stats.get_frame_hash(),
        "live OS theme switch must repaint agent UI without restart"
    );
    app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Dark));
    let back_dark_stats: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    assert_ne!(
        back_dark_stats.get_frame_hash(),
        light_stats.get_frame_hash()
    );
    state.toggle_theme_mode();
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        state.get_theme().get_mode_preference().get_untracked(),
        ThemeModePreference::Light
    );
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Light
    );
    app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Dark));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Light,
        "manual Light preference must not be overridden by OS theme changes"
    );
    state.set_theme_mode_preference(ThemeModePreference::System, true);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_theme_mode(),
        THEME_MODE_SYSTEM
    );
    state.submit_user_input("/theme light");
    assert_eq!(
        state.get_theme().get_mode_preference().get_untracked(),
        ThemeModePreference::Light
    );
    state.submit_user_input("/theme dark");
    assert_eq!(
        state.get_theme().get_mode_preference().get_untracked(),
        ThemeModePreference::Dark
    );
    state.submit_user_input("/theme");
    assert_eq!(
        state.get_theme().get_mode_preference().get_untracked(),
        ThemeModePreference::Light
    );
    state.submit_user_input("/theme");
    assert_eq!(
        state.get_theme().get_mode_preference().get_untracked(),
        ThemeModePreference::Dark
    );
    state.submit_user_input("/theme system");
    assert_eq!(
        state.get_theme().get_mode_preference().get_untracked(),
        ThemeModePreference::System
    );
    let rpc_light: Result<Value, String> =
        state.execute_client_control_action(ClientControlAction::SetTheme {
            scheme: None,
            mode: Some(THEME_MODE_LIGHT.to_string()),
        });
    assert!(rpc_light.is_ok());
    let rpc_dark: Result<Value, String> =
        state.execute_client_control_action(ClientControlAction::SetTheme {
            scheme: None,
            mode: Some(THEME_MODE_DARK.to_string()),
        });
    assert!(rpc_dark.is_ok());
    let rpc_toggle: Result<Value, String> =
        state.execute_client_control_action(ClientControlAction::SetTheme {
            scheme: None,
            mode: Some(THEME_MODE_TOGGLE.to_string()),
        });
    assert!(rpc_toggle.is_ok());
    let rpc_sys: Result<Value, String> =
        state.execute_client_control_action(ClientControlAction::SetTheme {
            scheme: None,
            mode: Some(THEME_MODE_SYSTEM.to_string()),
        });
    assert!(rpc_sys.is_ok());
    let fresh_ws: PathBuf = make_app_temp_dir("sys-theme-persist");
    let fresh_state: AgentClientState = AgentClientState::initialize(
        fresh_ws.clone(),
        Some(fresh_ws.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let threads_file: PathBuf = fresh_state.active_threads_store_path();
    let _: Result<(), io::Error> = fs::remove_file(&threads_file);
    fresh_state.schedule_persist_threads_store();
    assert!(threads_file.is_file());
    let _: Result<(), io::Error> = fs::remove_dir_all(&fresh_ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn voice_call_background_barge_in_cancels_turn_and_idle_poll_avoids_churn() {
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("voice-bargein-bg");
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(ws.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let active_tid: String = state.get_active_thread_id().get_untracked();
    assert!(!state.cancel_llm_turn_for_thread(&active_tid));
    assert!(!state.cancel_llm_turn_for_thread("nonexistent-thread"));
    let _: bool = state.get_composer_streaming().set(true);
    assert!(state.cancel_llm_turn_for_thread(&active_tid));
    assert!(!state.get_composer_streaming().get_untracked());
    state.create_new_thread();
    let bg_tid: String = state.get_active_thread_id().get_untracked();
    assert_ne!(bg_tid, active_tid);
    state.select_thread(&active_tid);
    assert_eq!(state.get_active_thread_id().get_untracked(), active_tid);
    let (_tx, rx): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
    let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let mut call_rec: AgentCallRecord = AgentCallRecord::default();
    let _: &mut AgentCallRecord = call_rec
        .set_id("call-bg-1".to_string())
        .set_name("read_file".to_string())
        .set_status(AgentCallStatus::Running);
    let bg_ctrl: VoiceCallController = VoiceCallController::new(state.voice_engine().clone());
    let bg_snap: VoiceCallSnapshot = bg_ctrl.snapshot();
    let _: Option<ThreadVoiceCallSession> = state.voice_calls.borrow_mut().insert(
        bg_tid.clone(),
        ThreadVoiceCallSession {
            thread_title: "BG Voice".to_string(),
            controller: bg_ctrl,
            capture_stop: None,
            utterance_rx: None,
            capture_restarts: 0,
            elapsed_secs: bg_snap.get_elapsed_secs(),
            snapshot: bg_snap,
        },
    );
    assert!(state.poll_voice_call());
    assert!(!state.poll_voice_call());
    let _: bool = state
        .get_expanded_voice_call_thread_id()
        .set_if_changed(Some(bg_tid.clone()));
    assert!(state.poll_voice_call());
    assert!(!state.poll_voice_call());
    let bg_run: ActiveThreadRun = ActiveThreadRun {
        generation: 1,
        rx,
        cancel_flag: Arc::clone(&cancel_flag),
        started_at: Instant::now(),
        streaming_author: String::new(),
        streaming_text: "Partial background voice reply".to_string(),
        streaming_reasoning: String::new(),
        live_call_records: vec![call_rec],
        streaming_dynamic_blocks: Vec::new(),
        live_timeline: vec![ChatTimelineSegment::Text {
            markdown: "Partial background voice reply".to_string(),
        }],
        client_control_rx: None,
        queued_prompts: Vec::new(),
        active_tool_hint: String::new(),
        provider_name: String::new(),
        model_id: String::new(),
        voice_call_bound: true,
        last_checkpoint_convo: Vec::new(),
    };
    let _: Option<ActiveThreadRun> = state
        .active_thread_runs
        .borrow_mut()
        .insert(bg_tid.clone(), bg_run);
    assert!(state.cancel_llm_turn_for_thread(&bg_tid));
    assert!(cancel_flag.load(Ordering::Acquire));
    assert!(!state.active_thread_runs.borrow().contains_key(&bg_tid));
    let threads: Vec<AgentConversationThread> = state.get_threads().get_untracked();
    let bg_thread: &AgentConversationThread = threads
        .iter()
        .find(|t: &&AgentConversationThread| t.get_id().as_str() == bg_tid.as_str())
        .expect("background thread exists");
    assert!(
        bg_thread
            .get_messages()
            .iter()
            .any(|m: &ChatMessageData| m.get_content().contains("Partial background voice reply"))
    );
    assert!(
        bg_thread
            .get_call_records()
            .iter()
            .any(|c: &AgentCallRecord| c.get_status() == AgentCallStatus::Cancelled)
    );
    state.end_voice_call_for_thread(&bg_tid);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn chat_bubble_shrink_wraps_and_sidebar_footer_stays_pinned_outside_scroll() {
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("chat-wrap-sidebar-pin");
    let mut window_cfg: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = window_cfg
        .set_title(APP_WINDOW_TITLE.to_string())
        .set_size(1440, 860)
        .set_render(RenderConfig::default());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(window_cfg).set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(ws.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    state.set_ui_locale(AppLocale::En);
    for idx in 0..24usize {
        state.create_new_thread();
        state.push_chat_turn(ChatRole::User, "You", format!("Thread {idx}"), Vec::new());
    }
    state.push_chat_turn(ChatRole::User, "You", "Hi".to_string(), Vec::new());
    let mount_state: AgentClientState = state.clone();
    let mount_root = move || -> NodeId { render_agent_root(&mount_state) };
    let _: NodeId = app.mount(mount_root);
    let _: FrameStats = settle_app_animations(&mut app);
    let settings_rect: Rect =
        find_visible_a11y_bounds_w11(&app, HIST_BTN_SETTINGS).expect("Settings button visible");
    assert!(
        find_visible_a11y_bounds_w11(&app, HIST_BTN_MODELS).is_none(),
        "Duplicate Models button must be consolidated under Settings"
    );
    assert!(
        settings_rect.get_y() + settings_rect.get_height() <= 860.5,
        "Pinned sidebar footer must stay visible at the bottom of the viewport: {settings_rect:?}"
    );
    let hi_bubble_w: Option<f32> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found_w: Option<f32> = None;
            let mut stack: Vec<(Option<NodeId>, NodeId)> = vec![(None, tree.get_root())];
            while let Some((parent_opt, nid)) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if let NodeKind::Text(t) = node.get_kind()
                        && t.as_str() == "Hi"
                        && let Some(parent_id) = parent_opt
                        && let Some(pnode) = tree.get_node(parent_id)
                    {
                        let bw: f32 = pnode.get_layout_box().get_bounds().get_width();
                        if bw > 20.0 {
                            found_w = Some(bw);
                            break;
                        }
                    }
                    for cid in tree.children_vec(nid) {
                        stack.push((Some(nid), cid));
                    }
                }
            }
            found_w
        },
        None,
    );
    let bubble_w: f32 = hi_bubble_w.expect("short user message bubble must be rendered");
    assert!(
        bubble_w < 320.0,
        "Short chat message bubble must shrink-wrap instead of stretching to max width (got {bubble_w:.1}px)"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn topology_dag_layout_cache_reuses_and_invalidates_and_emoji_renders_verbatim() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let coord: AgentTopologyNode = AgentTopologyNode::new(
        "coord".to_string(),
        "Coordinator".to_string(),
        "Main".to_string(),
        TopologyNodeLayer::Coordinator,
        TopologyNodeStatus::Running,
    );
    let peer: AgentTopologyNode = AgentTopologyNode::new(
        "peer-1".to_string(),
        "Worker 1".to_string(),
        "Swarm".to_string(),
        TopologyNodeLayer::AgentPeer,
        TopologyNodeStatus::Succeeded,
    );
    let tool: AgentTopologyNode = AgentTopologyNode::new(
        "tool-1".to_string(),
        "Shell".to_string(),
        "Tool".to_string(),
        TopologyNodeLayer::ToolDomain,
        TopologyNodeStatus::Idle,
    );
    let edge: AgentTopologyEdge = AgentTopologyEdge::new(
        "coord".to_string(),
        "peer-1".to_string(),
        2,
        true,
        0,
        42,
        "delegate".to_string(),
    );
    let mut graph: AgentCallTopologyGraph =
        AgentCallTopologyGraph::new(vec![coord, peer.clone()], vec![edge], true);
    let bounds_a: Rect = Rect::new(0.0, 0.0, 480.0, 260.0);
    let layout_a: BTreeMap<String, Rect> = compute_topology_dag_layout(&graph, bounds_a);
    let peer_rect_a: Rect = *layout_a.get("peer-1").expect("peer rect in bounds_a");
    let center_a: Point = Point::new(
        peer_rect_a.get_x() + peer_rect_a.get_width() * 0.5,
        peer_rect_a.get_y() + peer_rect_a.get_height() * 0.5,
    );
    assert_eq!(
        hit_test_topology_node(&graph, bounds_a, center_a).as_deref(),
        Some("peer-1")
    );
    assert_eq!(
        hit_test_topology_node(&graph, bounds_a, center_a).as_deref(),
        Some("peer-1")
    );
    assert_eq!(
        hit_test_topology_node(&graph, bounds_a, Point::new(1.0, 1.0)),
        None
    );
    let bounds_b: Rect = Rect::new(20.0, 10.0, 680.0, 340.0);
    let layout_b: BTreeMap<String, Rect> = compute_topology_dag_layout(&graph, bounds_b);
    let peer_rect_b: Rect = *layout_b.get("peer-1").expect("peer rect in bounds_b");
    let center_b: Point = Point::new(
        peer_rect_b.get_x() + peer_rect_b.get_width() * 0.5,
        peer_rect_b.get_y() + peer_rect_b.get_height() * 0.5,
    );
    assert_eq!(
        hit_test_topology_node(&graph, bounds_b, center_b).as_deref(),
        Some("peer-1")
    );
    graph.get_mut_nodes().push(tool);
    let layout_c: BTreeMap<String, Rect> = compute_topology_dag_layout(&graph, bounds_b);
    let tool_rect_c: Rect = *layout_c
        .get("tool-1")
        .expect("tool rect after graph update");
    let center_c: Point = Point::new(
        tool_rect_c.get_x() + tool_rect_c.get_width() * 0.5,
        tool_rect_c.get_y() + tool_rect_c.get_height() * 0.5,
    );
    assert_eq!(
        hit_test_topology_node(&graph, bounds_b, center_c).as_deref(),
        Some("tool-1")
    );

    let ws: PathBuf = make_app_temp_dir("round6-emoji-verbatim");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1120,
        760,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let emoji_sample: &str = "Ship 🚀👨‍👩‍👧‍👦👍🏽🇨🇳";
    state.push_chat_turn(ChatRole::User, "You", emoji_sample.to_string(), Vec::new());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        scene_visible_text_contains_w11(&app, emoji_sample),
        "Chat message must render complex emoji clusters verbatim"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn round7_session_isolation_yolo_swarm_subagent_sticky_and_toolbar_overflow() {
    let ws: PathBuf = make_app_temp_dir("round7-isolation-sticky-overflow");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1200,
        780,
        ws.clone(),
        PermissionMode::AskAlways,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    state.set_ui_locale(AppLocale::En);
    let presets: Vec<ProviderPresetSpec> = ModelConfigStore::default_provider_presets();
    state.apply_provider_preset(&presets[0]);
    assert!(
        state.get_model_form_api_key().get_untracked().is_empty(),
        "Provider preset must not prefill placeholder template text into password field"
    );
    let t1_id: String = state.get_active_thread_id().get_untracked();
    let resp1: AgentRpcResponse = state.dispatch_rpc_for_thread(
        &t1_id,
        AgentRpcRequest::ExecuteCommand {
            command: "echo first-ok".to_string(),
            cwd: None,
            harness: AgentHarnessKind::Native,
            origin_device: "macos".to_string(),
        },
    );
    let apr1: String = match resp1 {
        AgentRpcResponse::CommandResult(out) => out.pending_approval_id().unwrap().to_string(),
        other => panic!("expected gated cmd 1, got {other:?}"),
    };
    let resp2: AgentRpcResponse = state.dispatch_rpc_for_thread(
        &t1_id,
        AgentRpcRequest::ExecuteCommand {
            command: "echo second-ok".to_string(),
            cwd: None,
            harness: AgentHarnessKind::Native,
            origin_device: "macos".to_string(),
        },
    );
    let apr2: String = match resp2 {
        AgentRpcResponse::CommandResult(out) => out.pending_approval_id().unwrap().to_string(),
        other => panic!("expected gated cmd 2, got {other:?}"),
    };
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "Run both checks".to_string(),
        Vec::new(),
    );
    state.push_chat_turn(
        ChatRole::Assistant,
        "Agent",
        "Pending two approvals".to_string(),
        vec![
            DynamicUiBlock::ApprovalGate {
                approval_id: apr1.clone(),
                title: GATE_TITLE_APPROVAL.to_string(),
                command_or_path: "echo first-ok".to_string(),
                risk_summary: "test 1".to_string(),
                allow_yolo_shortcut: true,
            },
            DynamicUiBlock::ApprovalGate {
                approval_id: apr2.clone(),
                title: GATE_TITLE_APPROVAL.to_string(),
                command_or_path: "echo second-ok".to_string(),
                risk_summary: "test 2".to_string(),
                allow_yolo_shortcut: true,
            },
        ],
    );
    let t2_id: String = state.create_new_thread();
    let resp3: AgentRpcResponse = state.dispatch_rpc_for_thread(
        &t2_id,
        AgentRpcRequest::ExecuteCommand {
            command: "echo third-ok".to_string(),
            cwd: None,
            harness: AgentHarnessKind::Native,
            origin_device: "macos".to_string(),
        },
    );
    let apr3: String = match resp3 {
        AgentRpcResponse::CommandResult(out) => out.pending_approval_id().unwrap().to_string(),
        other => panic!("expected gated cmd 3, got {other:?}"),
    };
    state.push_chat_turn(
        ChatRole::Assistant,
        "Agent",
        "Pending third approval".to_string(),
        vec![DynamicUiBlock::ApprovalGate {
            approval_id: apr3.clone(),
            title: GATE_TITLE_APPROVAL.to_string(),
            command_or_path: "echo third-ok".to_string(),
            risk_summary: "test 3".to_string(),
            allow_yolo_shortcut: true,
        }],
    );
    state.select_thread(&t1_id);
    state.resolve_approval_async(&apr1, true, true);
    let t1_has_gate: bool = state
        .get_message_blocks()
        .get_untracked()
        .values()
        .flatten()
        .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::ApprovalGate { .. }));
    assert!(
        !t1_has_gate,
        "Clicking YOLO once must immediately close all simultaneous approval popups in the owning session"
    );
    assert_eq!(
        state.get_permission_policy().get_untracked().get_mode(),
        PermissionMode::Yolo
    );
    let deadline: Instant = Instant::now() + Duration::from_secs(4);
    while state.has_active_background_work() && Instant::now() < deadline {
        let _: bool = state.poll_voice_events();
        sleep(Duration::from_millis(15));
    }
    state.submit_user_input("/swarm Audit UI layout");
    let _: u64 =
        state
            .swarm_board_engine()
            .add_worker("layout-auditor", "Auditor", "Check sticky banner");
    state.refresh_swarm_board_snapshot();
    let _: bool = state
        .get_composer_draft()
        .set("thread-1-draft-only".to_string());
    assert!(matches!(
        state.get_chat_execution_mode().get_untracked(),
        ChatExecutionMode::Swarm { .. }
    ));
    let _: usize = state.dispatch_ai_subagent_directives_for_thread(
        &t1_id,
        "```subagent\n{\"action\":\"spawn\",\"name\":\"worker-alpha\",\"role\":\"Reviewer\",\"brief\":\"Inspect thread 1 only\"}\n```",
    );
    state.select_thread(&t2_id);
    assert_eq!(
        state.get_permission_policy().get_untracked().get_mode(),
        PermissionMode::Yolo,
        "Global YOLO permission policy applies across local threads"
    );
    assert_eq!(
        state.get_chat_execution_mode().get_untracked(),
        ChatExecutionMode::Standard,
        "Swarm mode enabled in thread 1 must never bleed into thread 2"
    );
    assert!(
        state
            .get_swarm_board_snapshot()
            .get_untracked()
            .get_workers()
            .is_empty(),
        "Swarm worker roster from thread 1 must never bleed into thread 2"
    );
    assert!(
        state.get_composer_draft().get_untracked().is_empty(),
        "Composer draft from thread 1 must never bleed into thread 2"
    );
    let t2_has_gate: bool = state
        .get_message_blocks()
        .get_untracked()
        .values()
        .flatten()
        .any(|b: &DynamicUiBlock| {
            matches!(b, DynamicUiBlock::ApprovalGate { approval_id, .. } if approval_id == &apr3)
        });
    assert!(
        !t2_has_gate,
        "Activating global YOLO must clear pending local approval gates across local threads"
    );
    let _: bool = state.poll_async_subagents();
    let t2_subagent_leaked: bool = state
        .get_chat_messages()
        .get_untracked()
        .iter()
        .any(is_subagent_dispatched_message);
    assert!(
        !t2_subagent_leaked,
        "Sub-agent spawned from thread 1 must never deliver results into thread 2"
    );
    let t3_id: String = state.create_new_thread();
    assert_eq!(
        state.get_permission_policy().get_untracked().get_mode(),
        PermissionMode::Yolo
    );
    assert_eq!(
        state.get_chat_execution_mode().get_untracked(),
        ChatExecutionMode::Standard
    );
    assert!(state.get_composer_draft().get_untracked().is_empty());
    let _: bool = state.delete_thread(&t3_id);
    state.select_thread(&t1_id);
    assert_eq!(
        state.get_permission_policy().get_untracked().get_mode(),
        PermissionMode::Yolo,
        "Switching back to thread 1 must restore its isolated YOLO mode"
    );
    assert!(
        matches!(
            state.get_chat_execution_mode().get_untracked(),
            ChatExecutionMode::Swarm { .. }
        ),
        "Switching back to thread 1 must restore its isolated Swarm mode"
    );
    assert_eq!(
        state
            .get_swarm_board_snapshot()
            .get_untracked()
            .get_workers()
            .len(),
        1
    );
    assert_eq!(
        state.get_composer_draft().get_untracked(),
        "thread-1-draft-only"
    );
    state.push_chat_turn(
        ChatRole::Assistant,
        "@worker-alpha",
        "**Sub-agent `@worker-alpha`** (Reviewer · `sub-1` · 12ms)\n\nDone.".to_string(),
        Vec::new(),
    );
    let t1_msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    let sub_msg: &ChatMessageData = t1_msgs
        .iter()
        .find(|m: &&ChatMessageData| is_subagent_dispatched_message(m))
        .expect("sub-agent report must exist in thread 1");
    assert!(
        !state.regenerate_message(sub_msg.get_id().as_str()),
        "Sub-agent dispatched messages must refuse Regenerate"
    );
    for idx in 0..16 {
        state.push_chat_turn(
            ChatRole::Assistant,
            "Agent",
            format!("Scroll filler message {idx} with enough text to scroll cleanly."),
            Vec::new(),
        );
    }
    let _: FrameStats = app.step_frame().unwrap();
    let (banner_y_before, scroll_id, regen_count, non_sub_assistant_count): (
        f32,
        NodeId,
        usize,
        usize,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| -> (f32, NodeId, usize, usize) {
            let mut banner_y: f32 = -1.0;
            let mut scroll_nid: NodeId = NodeId::default();
            let mut regens: usize = 0;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(a11y) = node.a11y_props_ref() {
                    if a11y.get_label().as_str() == CHAT_MODE_BANNER_A11Y
                        && let Some(bounds) = tree.node_screen_bounds(nid)
                    {
                        banner_y = bounds.get_y();
                    } else if a11y.get_label().as_str() == CHAT_STREAM_SCROLL_A11Y {
                        scroll_nid = nid;
                    } else if a11y.get_label().as_str() == CHAT_MSG_REGEN_A11Y {
                        regens += 1;
                    }
                }
            }
            let non_sub: usize = state
                .get_chat_messages()
                .get_untracked()
                .iter()
                .filter(|m: &&ChatMessageData| {
                    m.get_role() == ChatRole::Assistant
                        && !m.get_content().trim().is_empty()
                        && !is_subagent_dispatched_message(m)
                })
                .count();
            (banner_y, scroll_nid, regens, non_sub)
        },
        (-1.0, NodeId::default(), 0, 0),
    );
    assert!(
        banner_y_before >= 0.0,
        "Swarm banner must be visibly mounted"
    );
    assert_eq!(
        regen_count, non_sub_assistant_count,
        "Sub-agent dispatched bubble must NOT render a Regenerate button"
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_id, Point::new(0.0, 320.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let banner_y_after: f32 = app.get_scene().with_read(
        |tree: &SceneTree| -> f32 {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label().as_str() == CHAT_MODE_BANNER_A11Y)
                    && let Some(bounds) = tree.node_screen_bounds(nid)
                {
                    return bounds.get_y();
                }
            }
            -1.0
        },
        -1.0,
    );
    assert!(
        (banner_y_after - banner_y_before).abs() < 1.0,
        "Swarm mode top banner must stay pinned (sticky) when chat scrolls: before={banner_y_before}, after={banner_y_after}"
    );
    let mobile_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        360,
        780,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut mobile_app, mobile_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(mobile_spec).unwrap();
    let _: bool = mobile_state
        .get_queued_user_prompts()
        .set(vec!["queued narrow test".to_string()]);
    let _: bool = mobile_state
        .get_voice_notice()
        .set("Recording audio notice".to_string());
    let _: FrameStats = mobile_app.step_frame().unwrap();
    let (visible_toolbar_count, clipped_toolbar_btns): (usize, Vec<String>) =
        mobile_app.get_scene().with_read(
            |tree: &SceneTree| -> (usize, Vec<String>) {
                let mut visible_count: usize = 0;
                let mut clipped: Vec<String> = Vec::new();
                let mut toolbar_id: Option<NodeId> = None;
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        a.get_label().as_str() == CHAT_COMPOSER_TOOLBAR_A11Y
                    }) {
                        toolbar_id = Some(NodeId::new(idx as u32, node.get_generation()));
                        break;
                    }
                }
                if let Some(tb_nid) = toolbar_id {
                    for child_id in tree.children_vec(tb_nid) {
                        if let Some(child) = tree.get_node(child_id)
                            && child.style_ref().get_layout().get_display() != Display::None
                            && (child.a11y_props_ref().is_some()
                                || !tree.children_vec(child_id).is_empty())
                        {
                            visible_count += 1;
                            if let Some(bounds) = tree.node_screen_bounds(child_id)
                                && (bounds.get_width() <= 0.0 || bounds.right() > 361.0)
                            {
                                clipped.push(format!("{bounds:?}"));
                            }
                        }
                    }
                }
                (visible_count, clipped)
            },
            (0, Vec::new()),
        );
    assert!(
        visible_toolbar_count >= 5,
        "Expected >= 5 visible composer toolbar controls on 360px mobile, got {visible_toolbar_count}"
    );
    assert!(
        clipped_toolbar_btns.is_empty(),
        "Composer toolbar buttons must wrap cleanly with zero right-edge clipping on 360px mobile: {clipped_toolbar_btns:?}"
    );
    let ve: VoiceEngineHandle = mobile_state.voice_engine();
    assert_eq!(ve.try_is_speaking(), Some(false));
    assert_eq!(ve.try_is_recording(), Some(false));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn round7_session_isolation_remote_approval_async_and_voice_poll_throttle_coverage() {
    ReactiveRuntime::reset();
    let ws: PathBuf = env::temp_dir().join(format!(
        "euv-agent-round7-cov-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d: Duration| d.as_nanos())
            .unwrap_or(0)
    ));
    let _: Result<(), io::Error> = fs::create_dir_all(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AskAlways,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let tid_a: String = state.get_active_thread_id().get_untracked();
    let tid_b: String = state.create_new_thread();
    assert_eq!(
        state.effective_permission_mode_for_thread(&tid_a),
        PermissionMode::AskAlways
    );
    assert_eq!(
        state.effective_chat_mode_for_thread(&tid_a),
        ChatExecutionMode::Standard
    );
    let mut threads_with_uncached: Vec<AgentConversationThread> =
        state.get_threads().get_untracked();
    let mut extra_thread: AgentConversationThread = AgentConversationThread::new(
        "thread-uncached-cov".to_string(),
        "Uncached".to_string(),
        "2026-12-15T00:00:00Z".to_string(),
        Vec::new(),
        Vec::new(),
    );
    let plan_mode: ChatExecutionMode = ChatExecutionMode::Plan {
        objective: "Ship release".to_string(),
    };
    let _: &mut AgentConversationThread = extra_thread
        .set_permission_mode(Some(PermissionMode::AutoSafe))
        .set_chat_execution_mode(plan_mode.clone());
    threads_with_uncached.push(extra_thread);
    let _: bool = state.get_threads().set(threads_with_uncached);
    assert_eq!(
        state.effective_permission_mode_for_thread("thread-uncached-cov"),
        PermissionMode::AskAlways
    );
    assert_eq!(
        state.effective_chat_mode_for_thread("thread-uncached-cov"),
        plan_mode
    );
    assert_eq!(
        state.effective_permission_mode_for_thread("thread-missing-cov"),
        PermissionMode::AskAlways
    );
    assert_eq!(
        state.effective_chat_mode_for_thread("thread-missing-cov"),
        ChatExecutionMode::Standard
    );
    state.submit_user_input("/swarm Coverage audit");
    assert!(matches!(
        state.effective_chat_mode_for_thread(&tid_b),
        ChatExecutionMode::Swarm { .. }
    ));
    state.select_thread(&tid_a);
    assert!(matches!(
        state.effective_chat_mode_for_thread(&tid_b),
        ChatExecutionMode::Swarm { .. }
    ));
    let gate_dyn: DynamicUiBlock = DynamicUiBlock::ApprovalGate {
        approval_id: "apr-cov-dyn".to_string(),
        title: "Approval".to_string(),
        command_or_path: "echo dyn".to_string(),
        risk_summary: "test".to_string(),
        allow_yolo_shortcut: true,
    };
    let gate_msg_1: DynamicUiBlock = DynamicUiBlock::ApprovalGate {
        approval_id: "apr-cov-msg-1".to_string(),
        title: "Approval".to_string(),
        command_or_path: "echo msg1".to_string(),
        risk_summary: "test".to_string(),
        allow_yolo_shortcut: true,
    };
    let gate_msg_2: DynamicUiBlock = DynamicUiBlock::ApprovalGate {
        approval_id: "apr-cov-msg-2".to_string(),
        title: "Approval".to_string(),
        command_or_path: "echo msg2".to_string(),
        risk_summary: "test".to_string(),
        allow_yolo_shortcut: true,
    };
    let _: bool = state.get_dynamic_blocks().set(vec![gate_dyn.clone()]);
    let mut msg_blocks: BTreeMap<String, Vec<DynamicUiBlock>> = BTreeMap::new();
    let _: Option<Vec<DynamicUiBlock>> = msg_blocks.insert(
        "msg-cov-1".to_string(),
        vec![gate_msg_1.clone(), gate_msg_2],
    );
    let _: bool = state.get_message_blocks().set(msg_blocks.clone());
    state.sync_active_thread_snapshot();
    state.resolve_approval("apr-cov-dyn", true, true);
    assert_eq!(
        state.effective_permission_mode_for_thread(&tid_a),
        PermissionMode::Yolo
    );
    assert!(state.get_dynamic_blocks().get_untracked().is_empty());
    assert!(
        state
            .get_message_blocks()
            .get_untracked()
            .values()
            .all(|v: &Vec<DynamicUiBlock>| {
                v.iter()
                    .all(|b: &DynamicUiBlock| !matches!(b, DynamicUiBlock::ApprovalGate { .. }))
            })
    );
    let _: bool = state.get_voice_is_speaking().set(true);
    let _: bool = state.get_voice_is_recording().set(true);
    let _: bool = state.poll_voice_events();
    let _: bool = state.get_voice_is_speaking().set(true);
    let _: bool = state.get_voice_is_recording().set(true);
    let _: bool = state.poll_voice_events();
    sleep(Duration::from_millis(165));
    let _: bool = state.poll_voice_events();
    assert!(!state.get_voice_is_speaking().get_untracked());
    assert!(!state.get_voice_is_recording().get_untracked());
    let remote_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let mut server: PeerBridgeServer =
        PeerBridgeServer::start("127.0.0.1:0", "tok-cov-remote".to_string(), remote_engine)
            .unwrap();
    let missing_peer_tid: String =
        state.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
            pc_id: "pc-missing-cov".to_string(),
            pc_name: "Missing PC".to_string(),
        });
    assert!(!missing_peer_tid.is_empty());
    state.resolve_approval_async("apr-remote-missing", true, false);
    let mut live_peer: PairedPcProfile = PairedPcProfile::new(
        "pc-live-cov".to_string(),
        "Live PC".to_string(),
        server.endpoint_url(),
        "tok-cov-remote".to_string(),
        "ws".to_string(),
        "gpt-4.1".to_string(),
    );
    let _: &mut PairedPcProfile = live_peer.set_online(true);
    let _: bool = state.get_paired_pcs().set(vec![live_peer]);
    let live_peer_tid: String =
        state.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
            pc_id: "pc-live-cov".to_string(),
            pc_name: "Live PC".to_string(),
        });
    assert!(!live_peer_tid.is_empty());
    state.resolve_approval_async("apr-remote-live", false, false);
    state.select_thread(&tid_b);
    let _: bool = state
        .get_execution_target()
        .set(ExecutionTarget::RemotePeer);
    let mut disconnected_conn: PeerConnectionConfig = PeerConnectionConfig::default();
    let _: &mut PeerConnectionConfig = disconnected_conn.set_connected(false);
    let _: bool = state.get_peer_connection().set(disconnected_conn);
    state.resolve_approval_async("apr-legacy-disc", true, false);
    let mut connected_conn: PeerConnectionConfig = PeerConnectionConfig::default();
    let _: &mut PeerConnectionConfig = connected_conn
        .set_connected(true)
        .set_endpoint_url(server.endpoint_url())
        .set_auth_token("tok-cov-remote".to_string());
    let _: bool = state.get_peer_connection().set(connected_conn);
    state.resolve_approval_async("apr-legacy-conn", false, false);
    let mut dead_peer: PairedPcProfile = PairedPcProfile::new(
        "pc-dead-cov".to_string(),
        "Dead PC".to_string(),
        "http://127.0.0.1:1".to_string(),
        "tok-dead".to_string(),
        "ws".to_string(),
        "gpt-4.1".to_string(),
    );
    let _: &mut PairedPcProfile = dead_peer.set_online(true);
    let _: bool = state.get_paired_pcs().set(vec![dead_peer]);
    let dead_peer_tid: String =
        state.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
            pc_id: "pc-dead-cov".to_string(),
            pc_name: "Dead PC".to_string(),
        });
    assert!(!dead_peer_tid.is_empty());
    state.resolve_approval_async("apr-remote-dead", false, false);
    state.select_thread(&tid_b);
    let mut dead_legacy_conn: PeerConnectionConfig = PeerConnectionConfig::default();
    let _: &mut PeerConnectionConfig = dead_legacy_conn
        .set_connected(true)
        .set_endpoint_url("http://127.0.0.1:1".to_string())
        .set_auth_token("tok-dead".to_string());
    let _: bool = state.get_peer_connection().set(dead_legacy_conn);
    state.resolve_approval_async("apr-legacy-dead", false, false);
    let bg_gate_1: DynamicUiBlock = DynamicUiBlock::ApprovalGate {
        approval_id: "apr-bg-cov-1".to_string(),
        title: "Approval".to_string(),
        command_or_path: "echo bg1".to_string(),
        risk_summary: "test".to_string(),
        allow_yolo_shortcut: true,
    };
    let bg_gate_2: DynamicUiBlock = DynamicUiBlock::ApprovalGate {
        approval_id: "apr-bg-cov-2".to_string(),
        title: "Approval".to_string(),
        command_or_path: "echo bg2".to_string(),
        risk_summary: "test".to_string(),
        allow_yolo_shortcut: true,
    };
    let bg_tid: String = state.create_new_thread();
    let _: bool = state.get_dynamic_blocks().set(vec![bg_gate_1.clone()]);
    let mut bg_msg_blocks: BTreeMap<String, Vec<DynamicUiBlock>> = BTreeMap::new();
    let _: Option<Vec<DynamicUiBlock>> =
        bg_msg_blocks.insert("msg-bg-1".to_string(), vec![bg_gate_2.clone()]);
    let _: bool = state.get_message_blocks().set(bg_msg_blocks);
    state.sync_active_thread_snapshot();
    state.select_thread(&tid_a);
    let _: bool = state.get_execution_target().set(ExecutionTarget::Local);
    let pending_item: LlmPendingApproval = LlmPendingApproval::new(
        "apr-bg-pending-3".to_string(),
        "echo bg3".to_string(),
        "needs approval".to_string(),
    );
    let resume_entry: PendingToolResumeState =
        PendingToolResumeState::new(bg_tid.clone(), Vec::new(), vec![pending_item]);
    let _: Option<PendingToolResumeState> = state
        .pending_tool_resumes
        .borrow_mut()
        .insert(bg_tid.clone(), resume_entry);
    state.resolve_approval("apr-bg-cov-1", true, true);
    assert_eq!(
        state.effective_permission_mode_for_thread(&bg_tid),
        PermissionMode::Yolo
    );
    state.set_chat_mode_for_thread("thread-uncached-cov", ChatExecutionMode::Standard);
    for _ in 0..40 {
        let _: bool = state.poll_voice_events();
        sleep(Duration::from_millis(15));
    }
    server.stop();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn round7_subagent_batch_dispatch_binds_results_to_origin_thread_only() {
    let ws: PathBuf = make_app_temp_dir("round7_subagent_batch_iso");
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let tid_a: String = state.get_active_thread_id().get_untracked();
    let tid_b: String = state.create_new_thread();
    state.select_thread(&tid_b);
    let batch_md: &str = "```subagent\n{\"action\":\"define\",\"name\":\"batch-cov\",\"role\":\"Auditor\",\"read_only\":true,\"system_prompt\":\"Check isolation.\"}\n```\n```subagent\n{\"action\":\"dispatch_batch\",\"agents\":[{\"action\":\"spawn\",\"name\":\"batch-cov\",\"brief\":\"Verify thread A isolation\",\"workspace_mode\":\"inherit\"}]}\n```";
    let dispatched: usize = state.dispatch_ai_subagent_directives_for_thread(&tid_a, batch_md);
    assert!(dispatched >= 2);
    let mut delivered: bool = false;
    for _ in 0..80 {
        if state.poll_async_subagents() {
            delivered = true;
            break;
        }
        sleep(Duration::from_millis(20));
    }
    assert!(delivered);
    let tid_b_msgs: usize = state.get_chat_messages().get_untracked().len();
    assert_eq!(tid_b_msgs, 0);
    state.select_thread(&tid_a);
    let tid_a_msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(
        tid_a_msgs
            .iter()
            .any(|m: &ChatMessageData| m.get_content().contains("batch-cov"))
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn round8_ai_full_client_control_memory_and_ui_layout_invariants() {
    let ws: PathBuf = make_app_temp_dir("round8_ai_ctrl_mem");
    let alt_ws: PathBuf = make_app_temp_dir("round8_ai_ctrl_alt");
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let active_tid: String = state.get_active_thread_id().get_untracked();
    let second_tid: String = state.create_new_thread();
    state.select_thread(&active_tid);
    let mut prog_seed: ProgressiveContextState = state.get_progressive_state().get_untracked();
    let mut mcp_srv: DiscoveredMcpServer = DiscoveredMcpServer::default();
    let _: &mut DiscoveredMcpServer = mcp_srv
        .set_name("r8-mcp".to_string())
        .set_transport("stdio".to_string())
        .set_command_or_url("echo".to_string())
        .set_args(vec!["ok".to_string()]);
    let _: &mut ProgressiveContextState = prog_seed.set_mcp_servers(vec![mcp_srv]);
    let _: bool = state.get_progressive_state().set(prog_seed);
    let _: bool = state.get_paired_pcs().set(vec![PairedPcProfile::new(
        "pc-r8-snap".to_string(),
        "Snap PC".to_string(),
        "http://127.0.0.1:1".to_string(),
        "tok".to_string(),
        "ws".to_string(),
        "gpt-5".to_string(),
    )]);
    let _: Result<(), PluginActionError> = state.toggle_plugin(PLUGIN_ID_BUILTIN_MEMORY, false);
    for tool_name in [
        TOOL_CLIENT_GET_SNAPSHOT,
        TOOL_CLIENT_MEMORY_REMEMBER,
        TOOL_CLIENT_MEMORY_RECALL,
        TOOL_CLIENT_MEMORY_FORGET,
        TOOL_CLIENT_UPSERT_MODEL,
        TOOL_CLIENT_DELETE_MODEL,
        TOOL_CLIENT_RENAME_THREAD,
        TOOL_CLIENT_DELETE_THREAD,
        TOOL_CLIENT_SET_WORKSPACE,
        TOOL_CLIENT_SET_CHAT_MODE,
        TOOL_CLIENT_UPDATE_CHARTER,
    ] {
        assert!(ClientControlAction::is_client_control_tool(tool_name));
    }
    let snap_action: ClientControlAction =
        ClientControlAction::from_tool_call(TOOL_CLIENT_GET_SNAPSHOT, "{}").unwrap();
    assert_eq!(snap_action.tool_name(), TOOL_CLIENT_GET_SNAPSHOT);
    let snap_val: Value = state
        .execute_client_control_action_for_thread(&active_tid, snap_action)
        .unwrap();
    assert_eq!(snap_val.get("ok").and_then(Value::as_bool), Some(true));
    assert!(snap_val.get("models").is_some());
    assert!(snap_val.get("plugins").is_some());
    assert!(snap_val.get("long_term_memory").is_some());
    assert!(snap_val.get("analytics").is_some());
    assert!(snap_val.get("task_charter").is_some());
    let mem_add: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_MEMORY_REMEMBER,
        r#"{"content":"Always prefer rust-standards strict types","category":"preference"}"#,
    )
    .unwrap();
    assert_eq!(mem_add.tool_name(), TOOL_CLIENT_MEMORY_REMEMBER);
    let mem_add_out: Value = state
        .execute_client_control_action_for_thread(&active_tid, mem_add)
        .unwrap();
    assert_eq!(mem_add_out.get("ok").and_then(Value::as_bool), Some(true));
    let mem_recall_all: ClientControlAction =
        ClientControlAction::from_tool_call(TOOL_CLIENT_MEMORY_RECALL, "{}").unwrap();
    assert_eq!(mem_recall_all.tool_name(), TOOL_CLIENT_MEMORY_RECALL);
    let mem_list_val: Value = state
        .execute_client_control_action_for_thread(&active_tid, mem_recall_all)
        .unwrap();
    assert!(
        mem_list_val
            .to_string()
            .contains("Always prefer rust-standards strict types")
    );
    let mem_recall_q: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_MEMORY_RECALL,
        r#"{"query":"rust-standards"}"#,
    )
    .unwrap();
    let mem_q_val: Value = state
        .execute_client_control_action_for_thread(&active_tid, mem_recall_q)
        .unwrap();
    assert!(mem_q_val.to_string().contains("rust-standards"));
    let mem_id: String = mem_add_out
        .get("entry")
        .and_then(|e: &Value| e.get("id"))
        .and_then(Value::as_str)
        .unwrap_or("all")
        .to_string();
    let mem_forget: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_MEMORY_FORGET,
        &format!(r#"{{"id":"{mem_id}"}}"#),
    )
    .unwrap();
    assert_eq!(mem_forget.tool_name(), TOOL_CLIENT_MEMORY_FORGET);
    let mem_forget_out: Value = state
        .execute_client_control_action_for_thread(&active_tid, mem_forget)
        .unwrap();
    assert_eq!(
        mem_forget_out.get("ok").and_then(Value::as_bool),
        Some(true)
    );
    let upsert_payload: String = json!({
        "profile_id": "r8-model",
        "name": "Round8 LLM",
        "wire_api": "openai_chat",
        "base_url": "https://api.example.com/v1",
        "model_id": "gpt-5",
        "api_key": "sk-r8-secret",
        "context_window": 128000,
        "request_params": {
            "max_completion_tokens": 4096,
            "top_p": 0.9,
        },
        "custom_headers": {
            "X-Org": "euv-test",
            "X-Api-Key": "secret-hdr-99",
        },
        "set_active": true,
    })
    .to_string();
    let upsert_model: ClientControlAction =
        ClientControlAction::from_tool_call(TOOL_CLIENT_UPSERT_MODEL, &upsert_payload).unwrap();
    assert_eq!(upsert_model.tool_name(), TOOL_CLIENT_UPSERT_MODEL);
    let upsert_out: Value = state
        .execute_client_control_action_for_thread(&active_tid, upsert_model)
        .unwrap();
    assert_eq!(upsert_out.get("ok").and_then(Value::as_bool), Some(true));
    let upsert_update_payload: String = json!({
        "profile_id": "r8-model",
        "name": "Round8 LLM Updated",
        "base_url": "https://api.example.com/v1",
        "model_id": "gpt-5-mini",
        "set_active": false,
    })
    .to_string();
    let upsert_update: ClientControlAction =
        ClientControlAction::from_tool_call(TOOL_CLIENT_UPSERT_MODEL, &upsert_update_payload)
            .unwrap();
    let upsert_update_out: Value = state
        .execute_client_control_action_for_thread(&active_tid, upsert_update)
        .unwrap();
    assert_eq!(
        upsert_update_out.get("active").and_then(Value::as_bool),
        Some(false)
    );
    let snap_after_model: Value = state
        .execute_client_control_action_for_thread(
            &active_tid,
            ClientControlAction::GetClientSnapshot,
        )
        .unwrap();
    let snap_str: String = snap_after_model.to_string();
    assert!(!snap_str.contains("sk-r8-secret"));
    assert!(!snap_str.contains("secret-hdr-99"));
    assert!(snap_str.contains("euv-test"));
    assert!(snap_str.contains("max_completion_tokens"));
    let del_missing: Result<Value, String> = state.execute_client_control_action_for_thread(
        &active_tid,
        ClientControlAction::DeleteModel {
            profile_id: "nonexistent-r8".to_string(),
        },
    );
    assert!(del_missing.is_err());
    let del_model: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_DELETE_MODEL,
        r#"{"profile_id":"r8-model"}"#,
    )
    .unwrap();
    assert_eq!(del_model.tool_name(), TOOL_CLIENT_DELETE_MODEL);
    let del_out: Value = state
        .execute_client_control_action_for_thread(&active_tid, del_model)
        .unwrap();
    assert_eq!(del_out.get("ok").and_then(Value::as_bool), Some(true));
    let rename_ok: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_RENAME_THREAD,
        &format!(r#"{{"thread_id":"{second_tid}","title":"Renamed R8"}}"#),
    )
    .unwrap();
    assert_eq!(rename_ok.tool_name(), TOOL_CLIENT_RENAME_THREAD);
    assert!(
        state
            .execute_client_control_action_for_thread(&active_tid, rename_ok)
            .is_ok()
    );
    assert!(
        state
            .execute_client_control_action_for_thread(
                &active_tid,
                ClientControlAction::RenameThread {
                    thread_id: "missing-tid".to_string(),
                    title: "Nope".to_string(),
                },
            )
            .is_err()
    );
    let del_thread: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_DELETE_THREAD,
        &format!(r#"{{"thread_id":"{second_tid}"}}"#),
    )
    .unwrap();
    assert_eq!(del_thread.tool_name(), TOOL_CLIENT_DELETE_THREAD);
    assert!(
        state
            .execute_client_control_action_for_thread(&active_tid, del_thread)
            .is_ok()
    );
    assert!(
        state
            .execute_client_control_action_for_thread(
                &active_tid,
                ClientControlAction::DeleteThread {
                    thread_id: "missing-tid".to_string(),
                },
            )
            .is_err()
    );
    let alt_ws_str: String = alt_ws.to_string_lossy().to_string();
    let set_ws: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_SET_WORKSPACE,
        &json!({ "path": alt_ws_str }).to_string(),
    )
    .unwrap();
    assert_eq!(set_ws.tool_name(), TOOL_CLIENT_SET_WORKSPACE);
    assert!(
        state
            .execute_client_control_action_for_thread(&active_tid, set_ws.clone())
            .is_err()
    );
    let added_ws_root: String = state
        .add_allowed_workspace_root(&ws.to_string_lossy())
        .unwrap();
    let added_alt_root: String = state.add_allowed_workspace_root(&alt_ws_str).unwrap();
    assert!(
        state
            .execute_client_control_action_for_thread(&active_tid, set_ws)
            .is_ok()
    );
    let blocked_ws: PathBuf = make_app_temp_dir("round8_ai_ctrl_blocked");
    let blocked_set_ws: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_SET_WORKSPACE,
        &json!({ "path": blocked_ws.to_string_lossy().to_string() }).to_string(),
    )
    .unwrap();
    assert!(
        state
            .execute_client_control_action_for_thread(&active_tid, blocked_set_ws)
            .is_err()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&blocked_ws);
    let _: bool = state.remove_allowed_workspace_root(&added_ws_root);
    let _: bool = state.remove_allowed_workspace_root(&added_alt_root);
    for (mode_raw, obj_json) in [
        ("swarm_default", r#"{"mode":"swarm"}"#),
        ("swarm", r#"{"mode":"swarm","objective":"Ship R8"}"#),
        ("goal", r#"{"mode":"goal","objective":"Zero overflows"}"#),
        ("loop", r#"{"mode":"loop","objective":"Check CI"}"#),
        ("plan", r#"{"mode":"plan","objective":"Design UI"}"#),
        ("standard", r#"{"mode":"standard"}"#),
    ] {
        let mode_act: ClientControlAction =
            ClientControlAction::from_tool_call(TOOL_CLIENT_SET_CHAT_MODE, obj_json).unwrap();
        assert_eq!(mode_act.tool_name(), TOOL_CLIENT_SET_CHAT_MODE);
        let mode_res: Value = state
            .execute_client_control_action_for_thread(&active_tid, mode_act)
            .unwrap();
        assert_eq!(mode_res.get("ok").and_then(Value::as_bool), Some(true));
        assert!(!mode_raw.is_empty());
    }
    assert!(
        state
            .execute_client_control_action_for_thread(
                &active_tid,
                ClientControlAction::SetChatMode {
                    mode: "bogus".to_string(),
                    objective: None,
                },
            )
            .is_err()
    );
    let charter_act: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_UPDATE_CHARTER,
        r#"{"goal":"Full self-configuration","constraints":["Keep zero overflow"],"acceptance_criteria":["All tests green"]}"#,
    )
    .unwrap();
    assert_eq!(charter_act.tool_name(), TOOL_CLIENT_UPDATE_CHARTER);
    let charter_out: Value = state
        .execute_client_control_action_for_thread(&active_tid, charter_act)
        .unwrap();
    assert_eq!(charter_out.get("ok").and_then(Value::as_bool), Some(true));
    assert_eq!(
        state.get_task_charter().get_untracked().get_goal().as_str(),
        "Full self-configuration"
    );
    let remote_tid: String = state.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
        pc_id: "pc-r8-iso".to_string(),
        pc_name: "Remote R8".to_string(),
    });
    assert!(
        state
            .execute_client_control_action_for_thread(
                &remote_tid,
                ClientControlAction::MemoryRemember {
                    content: "blocked".to_string(),
                    category: None,
                },
            )
            .is_err()
    );
    assert!(!compute_chat_has_unread_below(
        SmartScrollAction::UserScrolledAway,
        0.0,
        600.0,
        600.0,
        true
    ));
    assert!(!compute_chat_has_unread_below(
        SmartScrollAction::UserScrolledAway,
        400.0,
        600.0,
        1000.0,
        true
    ));
    assert!(compute_chat_has_unread_below(
        SmartScrollAction::UserScrolledAway,
        120.0,
        600.0,
        1200.0,
        true
    ));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&alt_ws);
}

#[test]
fn round9_resource_pool_isolation_dispatches_voice_jobs_off_ui_thread() {
    let ws: PathBuf = make_app_temp_dir("round9_res_pool");
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let (workers, before, _): (usize, u64, u64) = state.voice_resource_pool_metrics();
    assert!(workers >= 1);
    let missing_wav: PathBuf = ws.join("missing.wav");
    state.transcribe_voice_file_async(&missing_wav.to_string_lossy());
    let (_, after_submit, _): (usize, u64, u64) = state.voice_resource_pool_metrics();
    assert!(after_submit > before);
    let mut drained: bool = false;
    for _ in 0..80 {
        if state.poll_voice_events() {
            drained = true;
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(drained);
    let (_, _, completed_after): (usize, u64, u64) = state.voice_resource_pool_metrics();
    assert!(completed_after >= 1);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn round10_full_feature_stress_isolation_and_multi_viewport_capstone() {
    let ws: PathBuf = make_app_temp_dir("round10_capstone");
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AskAlways,
    );
    let started: Instant = Instant::now();
    let base_tid: String = state.get_active_thread_id().get_untracked();
    let mut created_ids: Vec<String> = Vec::with_capacity(16);
    for idx in 0..16usize {
        let tid: String = state.create_new_thread();
        let title: String = format!("Stress Thread {idx}");
        assert!(state.rename_thread(&tid, &title));
        if idx % 2 == 0 {
            state.set_permission_mode(PermissionMode::Yolo);
            state.set_chat_mode_for_thread(
                &tid,
                ChatExecutionMode::Swarm {
                    title: format!("Swarm {idx}"),
                    board_open: false,
                },
            );
        } else {
            state.set_permission_mode(PermissionMode::AskAlways);
            state.set_chat_mode_for_thread(&tid, ChatExecutionMode::Standard);
        }
        created_ids.push(tid);
    }
    for (idx, tid) in created_ids.iter().enumerate() {
        assert_eq!(
            state.effective_permission_mode_for_thread(tid),
            PermissionMode::AskAlways
        );
        let expected_swarm: bool = idx % 2 == 0;
        assert_eq!(
            matches!(
                state.effective_chat_mode_for_thread(tid),
                ChatExecutionMode::Swarm { .. }
            ),
            expected_swarm
        );
    }
    let snap: Value = state
        .execute_client_control_action_for_thread(&base_tid, ClientControlAction::GetClientSnapshot)
        .unwrap();
    assert_eq!(snap.get("ok").and_then(Value::as_bool), Some(true));
    assert!(
        snap.get("threads")
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0)
            >= 17
    );
    for idx in 0..8usize {
        let add_out: Value = state
            .execute_client_control_action_for_thread(
                &base_tid,
                ClientControlAction::MemoryRemember {
                    content: format!("Round10 stress fact {idx}"),
                    category: Some("fact".to_string()),
                },
            )
            .unwrap();
        assert_eq!(add_out.get("ok").and_then(Value::as_bool), Some(true));
    }
    let recall_out: Value = state
        .execute_client_control_action_for_thread(
            &base_tid,
            ClientControlAction::MemoryRecall { query: None },
        )
        .unwrap();
    assert!(recall_out.to_string().contains("Round10 stress fact 7"));
    let clear_out: Value = state
        .execute_client_control_action_for_thread(
            &base_tid,
            ClientControlAction::MemoryForget {
                id: "all".to_string(),
            },
        )
        .unwrap();
    assert_eq!(clear_out.get("ok").and_then(Value::as_bool), Some(true));
    for tid in created_ids.iter() {
        assert!(state.delete_thread(tid));
    }
    let (workers, _, _): (usize, u64, u64) = state.voice_resource_pool_metrics();
    assert!(workers >= 1);
    assert!(started.elapsed() < Duration::from_secs(10));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn layout_containment_tabs_equal_buttons_slots_and_transitions_audit() {
    let ws: PathBuf = make_app_temp_dir("layout_containment_audit");
    seed_sample_workspace(&ws);
    for (plat, w, h) in [
        (PlatformKind::Android, 360u32, 800u32),
        (PlatformKind::MacOs, 1280u32, 820u32),
    ] {
        ReactiveRuntime::reset();
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            plat,
            RenderMode::Software,
            w,
            h,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        spec.set_initial_scale(1.0);
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform(spec).unwrap();
        let mut reduced_prefs: UserPreferences = state.get_user_preferences().get_untracked();
        let _: &mut UserPreferences = reduced_prefs.set_reduced_motion(true);
        state.update_preferences(reduced_prefs);
        let _: FrameStats = app.step_frame().unwrap();
        for view_id in [
            VIEW_ID_ANALYTICS,
            VIEW_ID_BUILTIN_SWARM,
            VIEW_ID_BUILTIN_TERMINAL,
            VIEW_ID_BUILTIN_SKILLS,
            VIEW_ID_BUILTIN_SCHEDULES,
            VIEW_ID_CORE_PLUGINS,
            VIEW_ID_REPLAY,
            VIEW_ID_VOICE,
            VIEW_ID_COMPUTER_USE,
            VIEW_ID_DEEPSEARCH,
            VIEW_ID_MEMORY,
        ] {
            state.select_plugin_view(view_id);
            let _: FrameStats = app.step_frame().unwrap();
            let report: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            assert_eq!(
                report.get_error_count(),
                0,
                "View {view_id} at {w}x{h} reported anomalies: {:?}",
                report.get_findings()
            );
        }
        state.push_overlay(OverlayLayer::SettingsModal);
        let _: FrameStats = app.step_frame().unwrap();
        let set_report: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            set_report.get_error_count(),
            0,
            "SettingsModal at {w}x{h} reported anomalies: {:?}",
            set_report.get_findings()
        );
        state.close_overlay(OverlayLayer::SettingsModal);
        let _: FrameStats = app.step_frame().unwrap();
        let root_id: NodeId = app
            .get_scene()
            .with_read(|t: &SceneTree| t.get_root(), NodeId::default());
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let b: NodeId = tree.create_node(NodeKind::View, Style::default());
                let p: NodeId = tree.create_node(NodeKind::View, Style::default());
                tree.append_child(root_id, b);
                tree.append_child(b, p);
                animate_bottom_sheet_enter(tree, b, p, false);
                animate_bottom_sheet_exit(tree, b, p, false);
                animate_bottom_sheet_enter(tree, b, p, true);
                animate_bottom_sheet_exit(tree, b, p, true);
                animate_tab_content_enter(tree, p, false);
                animate_tab_content_enter(tree, p, true);
                animate_drawer_snap_back(tree, b, p, false);
                animate_drawer_snap_back(tree, b, p, true);
                animate_drawer_exit(tree, b, p, -120.0, false);
                animate_drawer_exit(tree, b, p, -120.0, true);
            },
            (),
        );
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn euv_agent_all_pages_overlays_and_events_headless_suite() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("all_pages_overlays_headless");
    seed_sample_workspace(&ws);
    let view_ids: [&str; 12] = [
        VIEW_ID_CORE_CHAT,
        VIEW_ID_ANALYTICS,
        VIEW_ID_BUILTIN_SWARM,
        VIEW_ID_BUILTIN_TERMINAL,
        VIEW_ID_BUILTIN_SKILLS,
        VIEW_ID_BUILTIN_SCHEDULES,
        VIEW_ID_CORE_PLUGINS,
        VIEW_ID_REPLAY,
        VIEW_ID_VOICE,
        VIEW_ID_COMPUTER_USE,
        VIEW_ID_DEEPSEARCH,
        VIEW_ID_MEMORY,
    ];
    let overlays: [OverlayLayer; 8] = [
        OverlayLayer::SettingsModal,
        OverlayLayer::CommandPalette,
        OverlayLayer::CodeViewer,
        OverlayLayer::ExportModal,
        OverlayLayer::AttachModal,
        OverlayLayer::VoiceCallOverlay,
        OverlayLayer::TopologyFullscreenModal,
        OverlayLayer::ChartFullscreenModal,
    ];
    for (plat, w, h, dark, safe) in [
        (
            PlatformKind::MacOs,
            1280u32,
            820u32,
            false,
            SafeAreaInsets::default(),
        ),
        (
            PlatformKind::Android,
            390u32,
            844u32,
            true,
            SafeAreaInsets::new(44.0, 0.0, 34.0, 0.0),
        ),
    ] {
        ReactiveRuntime::reset();
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            plat,
            RenderMode::Software,
            w,
            h,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        spec.set_initial_scale(1.0);
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform(spec).unwrap();
        let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
        let _: &mut UserPreferences = prefs.set_reduced_motion(true).set_theme_mode(if dark {
            "dark".to_string()
        } else {
            "light".to_string()
        });
        state.update_preferences(prefs);
        let wid: WindowId = app.get_window_state().get_id();
        let mut bot: UiAutomator<'_> = UiAutomator::new(&mut app);
        let _: FrameStats = bot.set_safe_area(safe).unwrap();
        let _: FrameStats = bot
            .set_theme(if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            })
            .unwrap();
        let _: FrameStats = bot.set_window_focused(true).unwrap();
        let _: usize = bot.settle_animations(8).unwrap();
        let hash_initial: u64 = bot.capture_frame_hash().unwrap();
        assert_ne!(hash_initial, 0);
        let (snap_w, snap_h, snap_rgba): (u32, u32, Vec<u8>) = bot.capture_rgba_snapshot().unwrap();
        assert_eq!(snap_w, w);
        assert_eq!(snap_h, h);
        assert_eq!(snap_rgba.len(), (w * h * 4) as usize);

        for vid in view_ids.iter().copied() {
            state.select_plugin_view(vid);
            let _: FrameStats = bot.app_mut().step_frame().unwrap();
            let _: usize = bot.settle_animations(8).unwrap();
            let report: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(bot.app_mut(), &UiAnomalyAuditConfig::default());
            assert_eq!(
                report.get_error_count(),
                0,
                "Headless audit failed on view {vid} ({w}x{h} dark={dark}): {:?}",
                report.get_findings()
            );
            let _: FrameStats = bot
                .dispatch_event(WindowEvent::Scroll(wid, Point::new(0.0, 96.0)))
                .unwrap();
            let _: FrameStats = bot
                .right_click_at((w as f32) * 0.5, (h as f32) * 0.5)
                .unwrap();
            let _: FrameStats = bot
                .press_key_with_modifiers(KeyCode::Escape, Modifiers::default())
                .unwrap();
            if vid == VIEW_ID_COMPUTER_USE && !dark {
                assert_eq!(normalize_computer_use_command("  "), PUI_CMD_COMPUTER_APPS);
                assert_eq!(normalize_computer_use_command("/a11y tree"), "/a11y tree");
                assert_eq!(
                    normalize_computer_use_command("tree Finder 3"),
                    format!("{PUI_CMD_COMPUTER_PREFIX}tree Finder 3")
                );
                let cu_loc: AppLocale = state.active_locale_untracked();
                let _: Result<FrameStats, AutomationError> = bot.click(&UiSelector::text(t(
                    cu_loc,
                    I18N_KEY_WORKBENCH_COMPUTER_USE_LIST_APPS,
                )));
                let _: Result<FrameStats, AutomationError> = bot.click(&UiSelector::text(t(
                    cu_loc,
                    I18N_KEY_WORKBENCH_COMPUTER_USE_FOREGROUND,
                )));
                let _: Result<FrameStats, AutomationError> = bot.click(&UiSelector::text(t(
                    cu_loc,
                    I18N_KEY_WORKBENCH_COMPUTER_USE_INSPECT,
                )));
                let _: FrameStats = bot.app_mut().step_frame().unwrap();
            }
            let _: FrameStats = bot.pointer_leave().unwrap();
        }

        state.select_plugin_view(VIEW_ID_CORE_CHAT);
        let _: FrameStats = bot.app_mut().step_frame().unwrap();
        let _: usize = bot.settle_animations(6).unwrap();
        let _: FrameStats = bot
            .dispatch_ime(ImeEvent::Preedit("nihao".to_string(), Some((0, 5))))
            .unwrap();
        let _: FrameStats = bot
            .dispatch_ime(ImeEvent::Commit("hello".to_string()))
            .unwrap();
        let _: FrameStats = bot
            .press_key_name_with_modifiers("k", Modifiers::new(false, false, false, true))
            .unwrap();
        let _: FrameStats = bot
            .press_key_with_modifiers(KeyCode::Escape, Modifiers::default())
            .unwrap();

        for layer in overlays.iter().copied() {
            state.push_overlay(layer);
            let _: FrameStats = bot.app_mut().step_frame().unwrap();
            let _: usize = bot.settle_animations(8).unwrap();
            if layer == OverlayLayer::SettingsModal && !dark {
                state.toggle_theme_mode();
                let _: FrameStats = bot.app_mut().step_frame().unwrap();
                state.toggle_theme_mode();
                let _: FrameStats = bot.app_mut().step_frame().unwrap();
                let qr: QrCodeMatrix = QrCodeMatrix::new(2, vec![true, false, false, true]);
                let qr_empty: QrCodeMatrix = QrCodeMatrix::default();
                let mut dl_small: DisplayList = DisplayList::default();
                draw_qr_matrix_canvas(&qr, Rect::new(0.0, 0.0, 2.0, 2.0), &mut dl_small);
                assert!(dl_small.get_commands().is_empty());
                let mut dl_empty: DisplayList = DisplayList::default();
                draw_qr_matrix_canvas(&qr_empty, Rect::new(0.0, 0.0, 180.0, 180.0), &mut dl_empty);
                assert!(!dl_empty.get_commands().is_empty());
                let mut dl_ok: DisplayList = DisplayList::default();
                draw_qr_matrix_canvas(&qr, Rect::new(0.0, 0.0, 180.0, 180.0), &mut dl_ok);
                assert!(!dl_ok.get_commands().is_empty());
                assert!(AgentClientState::is_supported_qr_payload(&format!(
                    "{PAIR_URI_SCHEME}127.0.0.1"
                )));
                assert!(AgentClientState::is_supported_qr_payload(&format!(
                    "{UNIFIED_QR_PAIR_PREFIX}abc"
                )));
                assert!(AgentClientState::is_supported_qr_payload(&format!(
                    "{UNIFIED_QR_CONFIG_SYNC_PREFIX}abc"
                )));
                assert!(AgentClientState::is_supported_qr_payload(&format!(
                    "{UNIFIED_QR_CONFIG_INLINE_PREFIX}abc"
                )));
                assert!(AgentClientState::is_supported_qr_payload("{\"v\":1}"));
                assert!(!AgentClientState::is_supported_qr_payload(""));
                assert!(!AgentClientState::is_supported_qr_payload("plain text"));
                let mut updated_prefs: UserPreferences =
                    state.get_user_preferences().get_untracked();
                let _: &mut UserPreferences = updated_prefs
                    .set_auto_compact_threshold_pct(72)
                    .set_auto_compact_keep_ratio_pct(15)
                    .set_max_tool_calls(2048)
                    .set_max_subagents(6);
                state.update_preferences(updated_prefs);
                let _: FrameStats = bot.app_mut().step_frame().unwrap();
                assert!(!state.has_pending_deferred_startup());
                assert!(!state.poll_deferred_post_frame1_init());
                state.poll_runtime_background_ticks();
            }
            let ov_report: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(bot.app_mut(), &UiAnomalyAuditConfig::default());
            assert_eq!(
                ov_report.get_error_count(),
                0,
                "Headless audit failed on overlay {layer:?} ({w}x{h} dark={dark}): {:?}",
                ov_report.get_findings()
            );
            state.close_overlay(layer);
            let _: FrameStats = bot.app_mut().step_frame().unwrap();
            let _: usize = bot.settle_animations(8).unwrap();
        }

        let script: UiTestScript = UiTestScript::new(
            "agent_headless_events".to_string(),
            vec![
                UiTestStep::SetSafeArea {
                    top: safe.get_top(),
                    right: safe.get_right(),
                    bottom: safe.get_bottom(),
                    left: safe.get_left(),
                },
                UiTestStep::SetTheme { dark },
                UiTestStep::SetWindowFocused { focused: true },
                UiTestStep::SettleAnimations { max_frames: 6 },
                UiTestStep::AssertNoActiveAnimations,
                UiTestStep::PressKey {
                    key: "Tab".to_string(),
                },
            ],
        );
        let script_report: UiTestReport = bot.run_script(&script);
        assert!(
            script_report.get_passed(),
            "UiTestScript failed ({w}x{h} dark={dark}): {script_report:?}"
        );
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn round5_voice_download_throttle_coalescing_and_imported_plugin_card_coverage() {
    let t0: Instant = Instant::now();
    let mut last_emit: Option<Instant> = None;
    let mut last_stage: String = String::new();
    assert!(should_emit_voice_download_progress(
        t0,
        &mut last_emit,
        &mut last_stage,
        10,
        Some(100),
        "downloading"
    ));
    assert!(!should_emit_voice_download_progress(
        t0 + Duration::from_millis(50),
        &mut last_emit,
        &mut last_stage,
        20,
        Some(100),
        "downloading"
    ));
    assert!(should_emit_voice_download_progress(
        t0 + Duration::from_millis(60),
        &mut last_emit,
        &mut last_stage,
        25,
        Some(100),
        "extracting"
    ));
    assert!(should_emit_voice_download_progress(
        t0 + Duration::from_millis(70),
        &mut last_emit,
        &mut last_stage,
        100,
        Some(100),
        "extracting"
    ));
    assert!(should_emit_voice_download_progress(
        t0 + Duration::from_millis(350),
        &mut last_emit,
        &mut last_stage,
        10,
        None,
        "extracting"
    ));
    let ws: PathBuf = env::temp_dir().join(format!(
        "euv_agent_round5_cov_{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d: Duration| d.as_nanos())
            .unwrap_or(0)
    ));
    let _: Result<(), io::Error> = fs::create_dir_all(&ws);
    ReactiveRuntime::reset();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec.set_initial_scale(1.0);
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).expect("agent app");
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs.set_reduced_motion(true);
    state.update_preferences(prefs);
    {
        let mut active: RefMut<'_, BTreeSet<String>> = state.active_voice_downloads.borrow_mut();
        let _: bool = active.insert("piper-en-amy".to_string());
    }
    let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
    state.pending_voice_rxs.borrow_mut().push(rx);
    let _: Result<(), _> = tx.send(VoiceAsyncEvent::DownloadProgress {
        model_id: "piper-en-amy".to_string(),
        message: "10%".to_string(),
    });
    let _: Result<(), _> = tx.send(VoiceAsyncEvent::DownloadProgress {
        model_id: "piper-en-amy".to_string(),
        message: "42%".to_string(),
    });
    assert!(state.poll_voice_events());
    assert_eq!(
        state.get_voice_downloading_model_id().get_untracked(),
        Some("piper-en-amy".to_string())
    );
    assert_eq!(state.get_voice_download_progress().get_untracked(), "42%");
    let _: Result<(), _> = tx.send(VoiceAsyncEvent::DownloadProgress {
        model_id: "piper-en-amy".to_string(),
        message: "42%".to_string(),
    });
    assert!(!state.poll_voice_events());
    let _: Result<(), _> = tx.send(VoiceAsyncEvent::DownloadProgress {
        model_id: "stale-model".to_string(),
        message: "99%".to_string(),
    });
    assert!(!state.poll_voice_events());
    let _: Result<(), _> = tx.send(VoiceAsyncEvent::RuntimeInstallFinished(Ok(
        ws.join("sherpa-bin")
    )));
    let _: Result<(), _> = tx.send(VoiceAsyncEvent::RuntimeInstallFinished(Err(
        "net err".to_string()
    )));
    let _: Result<(), _> = tx.send(VoiceAsyncEvent::ModelDownloadFinished {
        model_id: "piper-en-amy".to_string(),
        outcome: Ok(ws.join("piper")),
    });
    let _: Result<(), _> = tx.send(VoiceAsyncEvent::ModelDownloadFinished {
        model_id: "piper-other".to_string(),
        outcome: Err("404".to_string()),
    });
    let _: Result<(), _> = tx.send(VoiceAsyncEvent::ModelDiscoveryFinished {
        base_url: "https://example.invalid".to_string(),
        outcome: Ok(vec!["m1".to_string()]),
    });
    let _: Result<(), _> = tx.send(VoiceAsyncEvent::ModelDiscoveryFinished {
        base_url: "https://example.invalid".to_string(),
        outcome: Err("timeout".to_string()),
    });
    let _: Result<(), _> = tx.send(VoiceAsyncEvent::WorkspacePicked(Ok(None)));
    let _: Result<(), _> = tx.send(VoiceAsyncEvent::WorkspacePicked(Err("cancel".to_string())));
    let _: Result<(), _> = tx.send(VoiceAsyncEvent::AttachmentPicked(Ok(None)));
    let _: Result<(), _> = tx.send(VoiceAsyncEvent::AttachmentPicked(Err("denied".to_string())));
    let _: Result<(), _> = tx.send(VoiceAsyncEvent::PairPcClaimed(Err("expired".to_string())));
    let _: Result<(), _> = tx.send(VoiceAsyncEvent::ConfigSyncFetched(
        Err("bad qr".to_string()),
    ));
    drop(tx);
    assert!(state.poll_voice_events());
    state.activate_yolo_for_thread("explicit-missing-thread", None, false);
    assert_eq!(
        state.get_permission_policy().get_untracked().get_mode(),
        PermissionMode::Yolo
    );
    let custom_manifest_json: &str = r#"{
        "id": "ext.round5.demo",
        "name": "Round5 Custom Demo",
        "version": "1.0.0",
        "description": "Custom imported plugin for card coverage",
        "category": "custom",
        "views": [],
        "commands": [],
        "tools": [],
        "skill_packs": [
            {
                "id": "ext.round5.skill",
                "name": "Demo Skill",
                "description": "Skill chip test",
                "relative_markdown_path": "skills/SKILL.md"
            }
        ]
    }"#;
    let import_res: Result<DynamicImportOutcome, PluginActionError> =
        state.import_plugin_from_json(custom_manifest_json, true);
    assert!(
        import_res.is_ok(),
        "external plugin import failed: {import_res:?}"
    );
    state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    let mut bot: UiAutomator<'_> = UiAutomator::new(&mut app);
    let _: usize = bot.settle_animations(4).expect("settle");
    let _: FrameStats = bot.app_mut().step_frame().expect("frame");
    let mut all_texts: Vec<String> = Vec::new();
    bot.app_mut().get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if let NodeKind::Text(text_str) = node.get_kind() {
                        all_texts.push(text_str.clone());
                    }
                    for &child in tree.children_vec(nid).iter().rev() {
                        stack.push(child);
                    }
                }
            }
        },
        (),
    );
    let texts: String = all_texts.join("\n");
    let loc: AppLocale = state.active_locale_untracked();
    assert!(texts.contains("Round5 Custom Demo"), "texts={texts}");
    assert!(
        texts.contains(t(loc, I18N_KEY_PLUGINS_BADGE_IMPORTED)),
        "texts={texts}"
    );
    assert!(
        texts.contains(t(loc, I18N_KEY_PLUGINS_BTN_RELOAD)),
        "texts={texts}"
    );
    assert!(
        texts.contains(t(loc, I18N_KEY_PLUGINS_BTN_REMOVE)),
        "texts={texts}"
    );
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(bot.app_mut(), &UiAnomalyAuditConfig::default());
    assert_eq!(
        report.get_error_count(),
        0,
        "Plugins Center imported card UI audit errors: {:?}",
        report.get_findings()
    );
    let _: Result<(), PluginActionError> = state.uninstall_plugin("ext.round5.demo");
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn generic_model_kv_params_headers_form_crud_effort_snapshot_and_ui_layout() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let home: PathBuf = make_app_temp_dir("generic-model-kv-home");
    let ws: PathBuf = make_app_temp_dir("generic-model-kv-ws");
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let presets: Vec<ProviderPresetSpec> = ModelConfigStore::default_provider_presets();
    let anth_preset: &ProviderPresetSpec = presets
        .iter()
        .find(|p: &&ProviderPresetSpec| p.get_wire_api() == ProviderWireApi::AnthropicMessages)
        .expect("anthropic preset");
    state.apply_provider_preset(anth_preset);
    assert_eq!(state.get_model_form_wire_idx().get_untracked(), 2);
    assert_eq!(
        state.get_model_form_request_params().get_untracked(),
        vec![("max_tokens".to_string(), "8192".to_string())]
    );
    let gem_preset: &ProviderPresetSpec = presets
        .iter()
        .find(|p: &&ProviderPresetSpec| p.get_wire_api() == ProviderWireApi::GeminiGenerateContent)
        .expect("gemini preset");
    state.apply_provider_preset(gem_preset);
    assert_eq!(state.get_model_form_wire_idx().get_untracked(), 3);
    assert!(
        state
            .get_model_form_request_params()
            .get_untracked()
            .is_empty()
    );
    state.open_empty_model_form();
    let _: bool = state
        .get_model_form_id()
        .set_if_changed("custom-kv".to_string());
    let _: bool = state
        .get_model_form_name()
        .set_if_changed("Custom KV".to_string());
    let _: bool = state.get_model_form_wire_idx().set_if_changed(0);
    let _: bool = state
        .get_model_form_base_url()
        .set_if_changed("https://api.example.com/v1".to_string());
    let _: bool = state
        .get_model_form_api_key()
        .set_if_changed("sk-kv-key".to_string());
    let _: bool = state
        .get_model_form_model_id()
        .set_if_changed("gpt-5".to_string());
    let rev_before_add: u64 = state.get_model_form_request_params_rev().get_untracked();
    state.add_model_form_request_param("max_completion_tokens".to_string(), "16384".to_string());
    state.add_model_form_request_param("top_p".to_string(), "0.9".to_string());
    state.add_model_form_request_param("temp_delete".to_string(), "true".to_string());
    let rev_after_add: u64 = state.get_model_form_request_params_rev().get_untracked();
    assert_eq!(rev_after_add, rev_before_add + 3);
    state.update_model_form_request_param(1, "reasoning.effort".to_string(), "high".to_string());
    state.update_model_form_request_param(1, "reasoning.effort".to_string(), "high".to_string());
    state.update_model_form_request_param(99, "oob".to_string(), "1".to_string());
    assert_eq!(
        state.get_model_form_request_params_rev().get_untracked(),
        rev_after_add
    );
    state.remove_model_form_request_param(99);
    state.remove_model_form_request_param(2);
    state.add_model_form_request_param("   ".to_string(), "ignored".to_string());
    assert_eq!(
        state.get_model_form_request_params_rev().get_untracked(),
        rev_after_add + 2
    );
    let h_rev_before: u64 = state.get_model_form_custom_headers_rev().get_untracked();
    state.add_model_form_custom_header("X-Org".to_string(), "euv".to_string());
    state.add_model_form_custom_header("X-Drop".to_string(), "drop".to_string());
    let h_rev_after_add: u64 = state.get_model_form_custom_headers_rev().get_untracked();
    assert_eq!(h_rev_after_add, h_rev_before + 2);
    state.update_model_form_custom_header(0, "X-Org".to_string(), "euv-prod".to_string());
    state.update_model_form_custom_header(0, "X-Org".to_string(), "euv-prod".to_string());
    state.update_model_form_custom_header(99, "X-Oob".to_string(), "x".to_string());
    assert_eq!(
        state.get_model_form_custom_headers_rev().get_untracked(),
        h_rev_after_add
    );
    state.remove_model_form_custom_header(99);
    state.remove_model_form_custom_header(1);
    state.add_model_form_custom_header("   ".to_string(), "ignored".to_string());
    assert_eq!(
        state.get_model_form_custom_headers_rev().get_untracked(),
        h_rev_after_add + 2
    );
    state.save_model_form_and_activate().unwrap();
    let saved_profile: ModelProviderProfile = state
        .get_model_store()
        .get_untracked()
        .active_profile()
        .cloned()
        .expect("saved active profile");
    assert_eq!(
        saved_profile
            .get_request_params()
            .get("max_completion_tokens"),
        Some(&json!(16384))
    );
    assert_eq!(
        saved_profile.get_request_params().get("reasoning.effort"),
        Some(&json!("high"))
    );
    assert!(
        saved_profile
            .get_request_params()
            .get("temp_delete")
            .is_none()
    );
    assert_eq!(
        saved_profile
            .get_custom_headers()
            .get("X-Org")
            .map(String::as_str),
        Some("euv-prod")
    );
    assert!(saved_profile.get_custom_headers().get("X-Drop").is_none());
    let msgs: Vec<LlmChatMessage> = vec![LlmChatMessage::new(
        LlmMessageRole::User,
        "ping".to_string(),
    )];
    let (_url, body): (String, Value) =
        ProviderStepResponse::build_provider_request_payload(&saved_profile, &msgs, &[], false);
    assert_eq!(body["max_completion_tokens"], json!(16384));
    assert_eq!(body["reasoning"]["effort"], json!("high"));
    assert!(body.get("max_tokens").is_none());
    let headers: Vec<(String, String)> =
        ProviderStepResponse::build_provider_request_headers(&saved_profile, "sk-kv-key", true);
    assert!(headers.contains(&("X-Org".to_string(), "euv-prod".to_string())));
    state.submit_user_input("/effort");
    state.submit_user_input("/effort low");
    let after_low: ModelProviderProfile = state
        .get_model_store()
        .get_untracked()
        .active_profile()
        .cloned()
        .expect("profile after /effort low");
    assert_eq!(
        after_low.get_request_params().get("reasoning_effort"),
        Some(&json!("low"))
    );
    state.submit_user_input("/effort medium");
    state.submit_user_input("/effort high");
    state.submit_user_input("/effort default");
    let after_default: ModelProviderProfile = state
        .get_model_store()
        .get_untracked()
        .active_profile()
        .cloned()
        .expect("profile after /effort default");
    assert!(
        after_default
            .get_request_params()
            .get("reasoning_effort")
            .is_none()
    );
    let resp_prof: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "resp-kv".to_string(),
        "Responses KV".to_string(),
        ProviderWireApi::OpenAiResponses,
        "https://api.example.com/v1".to_string(),
        "sk-resp".to_string(),
        "gpt-5-codex".to_string(),
    );
    state.load_profile_into_form(&resp_prof);
    state.save_model_form_and_activate().unwrap();
    state.submit_user_input("/effort high");
    let after_resp_high: ModelProviderProfile = state
        .get_model_store()
        .get_untracked()
        .active_profile()
        .cloned()
        .expect("responses profile after /effort high");
    assert_eq!(
        after_resp_high.get_request_params().get("reasoning.effort"),
        Some(&json!("high"))
    );
    state.submit_user_input("/effort");
    state.submit_user_input("/effort default");
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs.set_reduced_motion(true);
    state.update_preferences(prefs);
    state.load_profile_into_form(&saved_profile);
    state.open_settings_tab(1);
    let _: FrameStats = settle_app_animations(&mut app);
    let add_kv_label: &str = t(AppLocale::En, I18N_KEY_MODELS_BTN_ADD_KV);
    let remove_param_label: &str = t(AppLocale::En, I18N_KEY_MODELS_BTN_REMOVE_PARAM);
    let remove_header_label: &str = t(AppLocale::En, I18N_KEY_MODELS_BTN_REMOVE_HEADER);
    let mut add_btn_ids: Vec<NodeId> = Vec::new();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if let NodeKind::Text(txt) = node.get_kind()
                        && txt == add_kv_label
                        && let Some(parent_id) = node.parent_id()
                    {
                        add_btn_ids.push(parent_id);
                    }
                    for &ch in tree.children_vec(nid).iter().rev() {
                        stack.push(ch);
                    }
                }
            }
        },
        (),
    );
    assert_eq!(
        add_btn_ids.len(),
        2,
        "expected Add buttons for params and headers"
    );
    let params_count_before: usize = state.get_model_form_request_params().get_untracked().len();
    let headers_count_before: usize = state.get_model_form_custom_headers().get_untracked().len();
    let click_node_id: fn(&mut App, NodeId) = |app_ref: &mut App, node_id: NodeId| {
        let handler_opt: Option<EventHandler> = app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(node_id).and_then(|n: &SceneNode| {
                    n.get_handlers()
                        .handler_for(&EventKind::Click(Point::default()))
                })
            },
            None,
        );
        if let Some(handler) = handler_opt
            && let Ok(mut guard) = handler.try_borrow_mut()
        {
            let ev: Event = Event::new(node_id, EventKind::Click(Point::default()));
            (guard)(&ev);
        }
    };
    for btn_id in add_btn_ids.into_iter() {
        click_node_id(&mut app, btn_id);
    }
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state.get_model_form_request_params().get_untracked().len(),
        params_count_before + 1
    );
    assert_eq!(
        state.get_model_form_custom_headers().get_untracked().len(),
        headers_count_before + 1
    );
    let mut rm_param_btn: Option<NodeId> = None;
    let mut rm_header_btn: Option<NodeId> = None;
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if let Some(a11y) = node.a11y_props_ref() {
                        if a11y.get_label() == remove_param_label && rm_param_btn.is_none() {
                            rm_param_btn = Some(nid);
                        } else if a11y.get_label() == remove_header_label && rm_header_btn.is_none()
                        {
                            rm_header_btn = Some(nid);
                        }
                    }
                    for &ch in tree.children_vec(nid).iter().rev() {
                        stack.push(ch);
                    }
                }
            }
        },
        (),
    );
    for target_btn in [
        rm_param_btn.expect("remove param button"),
        rm_header_btn.expect("remove header button"),
    ] {
        click_node_id(&mut app, target_btn);
    }
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state.get_model_form_request_params().get_untracked().len(),
        params_count_before
    );
    assert_eq!(
        state.get_model_form_custom_headers().get_untracked().len(),
        headers_count_before
    );
    let wid: WindowId = app.get_window_state().get_id();
    for dark in [false, true] {
        let mut t_prefs: UserPreferences = state.get_user_preferences().get_untracked();
        let _: &mut UserPreferences = t_prefs
            .set_reduced_motion(true)
            .set_theme_mode(if dark { "dark" } else { "light" }.to_string());
        state.update_preferences(t_prefs);
        for (w, h, locale) in [
            (1280u32, 820u32, AppLocale::En),
            (390u32, 844u32, AppLocale::ZhCn),
            (360u32, 800u32, AppLocale::De),
            (320u32, 568u32, AppLocale::En),
        ] {
            state.set_ui_locale(locale);
            app.dispatch_window_event(WindowEvent::Resized(wid, w, h, 1.0));
            let _: FrameStats = settle_app_animations(&mut app);
            let report: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            assert_eq!(
                report.get_error_count(),
                0,
                "Models modal generic KV audit failed at {w}x{h} (dark={dark}, {}): {:?}",
                locale.tag(),
                report.get_findings()
            );
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
