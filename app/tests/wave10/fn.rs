use super::*;

fn read_full_http_request(stream: &mut TcpStream) -> String {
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
            && raw.len() >= end_idx + content_len
        {
            break;
        }
    }
    String::from_utf8_lossy(&raw).to_string()
}

fn extract_http_body(raw_req: &str) -> &str {
    raw_req
        .split_once("\r\n\r\n")
        .map(|(_, body): (&str, &str)| body)
        .unwrap_or("")
}

fn send_http_sse_response(stream: &mut TcpStream, sse_body: &str) {
    let resp: String = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        sse_body.len(),
        sse_body
    );
    let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
    let _: Result<(), io::Error> = stream.flush();
}

fn send_http_json_response(stream: &mut TcpStream, json_body: &str) {
    let resp: String = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        json_body.len(),
        json_body
    );
    let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
    let _: Result<(), io::Error> = stream.flush();
}

fn count_cache_control_markers(val: &Value) -> usize {
    match val {
        Value::Object(map) => {
            let here: usize = usize::from(map.contains_key("cache_control"));
            let children: usize = map.values().map(count_cache_control_markers).sum();
            here.saturating_add(children)
        }
        Value::Array(items) => items.iter().map(count_cache_control_markers).sum(),
        _ => 0,
    }
}

fn strip_cache_control_fields(val: &Value) -> Value {
    match val {
        Value::Object(map) => {
            let mut out: Map<String, Value> = Map::new();
            for (k, v) in map.iter() {
                if k != "cache_control" {
                    let _: Option<Value> = out.insert(k.clone(), strip_cache_control_fields(v));
                }
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(strip_cache_control_fields).collect()),
        other => other.clone(),
    }
}

fn find_visible_text_center(app: &App, exact: &str) -> Option<(NodeId, f32, f32)> {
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

fn scene_visible_text_contains(app: &App, needle: &str) -> bool {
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

fn find_dynamic_webview_sheet_bounds(app: &App) -> Option<Rect> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if !node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_role() == A11yRole::Button && a.get_label() == "Close WebView"
                }) {
                    continue;
                }
                let mut ancestor: NodeId = NodeId::new(idx as u32, node.get_generation());
                for _ in 0..8_usize {
                    let Some(ancestor_node) = tree.get_node(ancestor) else {
                        break;
                    };
                    let Some(parent_id) = ancestor_node.parent_id() else {
                        break;
                    };
                    if tree.get_node(parent_id).is_some_and(|parent: &SceneNode| {
                        matches!(parent.get_kind(), NodeKind::Portal)
                    }) {
                        return tree.node_screen_bounds(ancestor);
                    }
                    ancestor = parent_id;
                }
            }
            None
        },
        None,
    )
}

fn click_at(app: &mut App, x: f32, y: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::mouse(x, y);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
}

fn poll_until_idle(state: &AgentClientState, app: &mut App, max_ms: u64) {
    let start: Instant = Instant::now();
    let mut saw_running: bool = state.has_any_running_thread();
    while start.elapsed() < Duration::from_millis(max_ms) {
        let _: bool = state.poll_pending_llm_turn();
        let _: bool = state.poll_voice_events();
        let _: FrameStats = app.step_frame().unwrap();
        let running: bool = state.has_any_running_thread();
        if running {
            saw_running = true;
        } else if saw_running {
            break;
        }
        sleep(Duration::from_millis(12));
    }
    let _: FrameStats = settle_app_animations(app);
}

fn write_valid_tiny_png(path: &Path) {
    let png_bytes: [u8; 67] = [
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49,
        0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];
    fs::write(path, png_bytes).unwrap();
}

fn collect_wave10_ui_violations(app: &App, context_label: &str) -> Vec<String> {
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

fn configure_test_profile(
    state: &AgentClientState,
    id: &str,
    base_url: &str,
    model_id: &str,
    wire: ProviderWireApi,
) {
    let mut profile: ModelProviderProfile = ModelProviderProfile::new(
        id.to_string(),
        id.to_string(),
        wire,
        base_url.to_string(),
        "test-key".to_string(),
        model_id.to_string(),
    );
    let _: &mut ModelProviderProfile = profile.set_context_window(200_000);
    let mut store: ModelConfigStore = ModelConfigStore::default();
    let _: &mut ModelConfigStore = store
        .set_profiles(vec![profile])
        .set_active_profile_id(id.to_string());
    let _: bool = state.get_model_store().set(store);
}

#[test]
fn wave10_kv_cache_live_charter_display_and_six_step_anthropic_loop() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave10-kv-cache-e2e");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let base_url: String = format!("http://{addr}/v1");
    let server_handle: JoinHandle<Vec<Value>> = spawn(move || {
        let mut captured: Vec<Value> = Vec::new();
        for step in 0..6_usize {
            let (mut stream, _): (TcpStream, SocketAddr) = listener.accept().unwrap();
            let raw_req: String = read_full_http_request(&mut stream);
            let parsed: Value = from_str::<Value>(extract_http_body(&raw_req)).unwrap();
            captured.push(parsed);
            let sse: String = if step < 5 {
                let call_id: String = format!("toolu_step_{step}");
                let tool_name: &str = if step % 2 == 0 {
                    TOOL_LIST_DIRECTORY
                } else {
                    TOOL_READ_FILE
                };
                let args_json: &str = if step % 2 == 0 {
                    r#"{"path":""}"#
                } else {
                    r#"{"path":"README.md"}"#
                };
                let args_escaped: String = to_string(args_json).unwrap();
                format!(
                    concat!(
                        "event: message_start\n",
                        "data: {{\"type\":\"message_start\",\"message\":{{\"usage\":{{\"input_tokens\":120,\"cache_read_input_tokens\":1200,\"cache_creation_input_tokens\":80}}}}}}\n\n",
                        "event: content_block_start\n",
                        "data: {{\"type\":\"content_block_start\",\"index\":0,\"content_block\":{{\"type\":\"tool_use\",\"id\":\"{call_id}\",\"name\":\"{tool_name}\"}}}}\n\n",
                        "event: content_block_delta\n",
                        "data: {{\"type\":\"content_block_delta\",\"index\":0,\"delta\":{{\"type\":\"input_json_delta\",\"partial_json\":{args_escaped}}}}}\n\n",
                        "event: message_delta\n",
                        "data: {{\"type\":\"message_delta\",\"delta\":{{\"stop_reason\":\"tool_use\"}},\"usage\":{{\"output_tokens\":40}}}}\n\n",
                        "event: message_stop\n",
                        "data: {{\"type\":\"message_stop\"}}\n\n"
                    ),
                    call_id = call_id,
                    tool_name = tool_name,
                    args_escaped = args_escaped
                )
            } else {
                concat!(
                    "event: message_start\n",
                    "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":100,\"cache_read_input_tokens\":1500,\"cache_creation_input_tokens\":0}}}\n\n",
                    "event: content_block_delta\n",
                    "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"All 6 KV-cache steps completed cleanly.\"}}\n\n",
                    "event: message_delta\n",
                    "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":28}}\n\n",
                    "event: message_stop\n",
                    "data: {\"type\":\"message_stop\"}\n\n"
                )
                .to_string()
            };
            send_http_sse_response(&mut stream, &sse);
        }
        captured
    });
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    state.set_ui_locale(AppLocale::En);
    configure_test_profile(
        &state,
        "anthropic-kv",
        &base_url,
        "claude-sonnet-4-5",
        ProviderWireApi::AnthropicMessages,
    );
    let _: FrameStats = settle_app_animations(&mut app);
    state.submit_user_input("Inspect workspace files across a 6-step tool loop.");
    poll_until_idle(&state, &mut app, 10_000);
    let captured_reqs: Vec<Value> = server_handle.join().unwrap();
    assert_eq!(captured_reqs.len(), 6);
    let first_system: &Value = captured_reqs[0].get("system").unwrap();
    let first_tools: &Value = captured_reqs[0].get("tools").unwrap();
    let system_blocks: &[Value] = first_system.as_array().expect("system blocks");
    assert_eq!(system_blocks.len(), 2);
    assert_eq!(count_cache_control_markers(first_system), 1);
    assert!(system_blocks[0].get("cache_control").is_none());
    assert_eq!(
        system_blocks[1]
            .pointer("/cache_control/type")
            .and_then(Value::as_str),
        Some("ephemeral")
    );
    assert!(
        first_tools
            .as_array()
            .unwrap()
            .last()
            .unwrap()
            .get("cache_control")
            .and_then(|v: &Value| v.get("type"))
            .and_then(|v: &Value| v.as_str())
            == Some("ephemeral")
    );
    for step in 0..6_usize {
        let req: &Value = &captured_reqs[step];
        assert_eq!(req.get("system").unwrap(), first_system);
        assert_eq!(req.get("tools").unwrap(), first_tools);
        let bp_count: usize = count_cache_control_markers(req);
        assert!((2..=4).contains(&bp_count));
        if step > 0 {
            let prev_msgs: &Vec<Value> = captured_reqs[step - 1]
                .get("messages")
                .and_then(|v: &Value| v.as_array())
                .unwrap();
            let curr_msgs: &Vec<Value> = req
                .get("messages")
                .and_then(|v: &Value| v.as_array())
                .unwrap();
            assert!(curr_msgs.len() > prev_msgs.len());
            for i in 0..prev_msgs.len() {
                assert_eq!(
                    strip_cache_control_fields(&curr_msgs[i]),
                    strip_cache_control_fields(&prev_msgs[i])
                );
            }
        }
    }
    let metrics: CoordinationMetrics = state.get_coordination_metrics().get_untracked();
    assert!(metrics.get_cache_read_tokens() >= 6_000);
    assert!(metrics.cache_hit_rate_pct() >= 70);
    let _: bool = state
        .get_chat_inspector_tab()
        .set(Some(ChatInspectorTab::Charter));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(scene_visible_text_contains(&app, "Cache Hit:"));
    let violations: Vec<String> = collect_wave10_ui_violations(&app, "kv-cache-charter");
    assert!(violations.is_empty(), "{violations:?}");
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn wave10_live_render_euv_ui_webview_sheet_and_interactive_live_euv_app() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave10-dynamic-euv-e2e");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let llm_listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let llm_addr: SocketAddr = llm_listener.local_addr().unwrap();
    let llm_base_url: String = format!("http://{llm_addr}/v1");
    let llm_handle: JoinHandle<()> = spawn(move || {
        for step in 0..2_usize {
            let (mut stream, _): (TcpStream, SocketAddr) = llm_listener.accept().unwrap();
            let _raw: String = read_full_http_request(&mut stream);
            let sse: String = if step == 0 {
                let args_payload: &str = "{\"openui\":\"title = \\\"Example Site\\\"\\nroot = WebView(\\\"https://example.com\\\", \\\"Example Site\\\", 420, true)\"}";
                let args_escaped: String = to_string(args_payload).unwrap();
                format!(
                    concat!(
                        "data: {{\"choices\":[{{\"delta\":{{\"tool_calls\":[{{\"index\":0,\"id\":\"call_wv_1\",\"type\":\"function\",\"function\":{{\"name\":\"render_euv_ui\",\"arguments\":{args_escaped}}}}}]}}}}]}}\n\n",
                        "data: {{\"choices\":[{{\"delta\":{{}},\"finish_reason\":\"tool_calls\"}}]}}\n\n",
                        "data: [DONE]\n\n"
                    ),
                    args_escaped = args_escaped
                )
            } else {
                concat!(
                    "data: {\"choices\":[{\"delta\":{\"content\":\"Opened https://example.com in native euv WebView.\"}}]}\n\n",
                    "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
                    "data: [DONE]\n\n"
                )
                .to_string()
            };
            send_http_sse_response(&mut stream, &sse);
        }
    });
    let fetch_listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let fetch_addr: SocketAddr = fetch_listener.local_addr().unwrap();
    let fetch_url: String = format!("http://{fetch_addr}/live-data");
    let fetch_handle: JoinHandle<()> = spawn(move || {
        let (mut stream, _): (TcpStream, SocketAddr) = fetch_listener.accept().unwrap();
        let _req: String = read_full_http_request(&mut stream);
        send_http_json_response(&mut stream, r#"{"status":"fetched-live-42"}"#);
    });
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec.set_safe_area(SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0));
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    configure_test_profile(
        &state,
        "openai-dyn",
        &llm_base_url,
        "gpt-4.1",
        ProviderWireApi::OpenAiChat,
    );
    let _: FrameStats = settle_app_animations(&mut app);
    state.submit_user_input("用 euv webview 打开 https://example.com");
    poll_until_idle(&state, &mut app, 10_000);
    llm_handle.join().unwrap();
    assert!(state.get_dynamic_webview_open().get_untracked());
    assert_eq!(
        state.get_dynamic_webview_url().get_untracked(),
        "https://example.com"
    );
    for (vw, vh) in [(1280_u32, 800_u32), (360_u32, 800_u32)] {
        app.dispatch_window_event(WindowEvent::Resized(
            app.get_window_state().get_id(),
            vw,
            vh,
            1.0,
        ));
        let _: FrameStats = settle_app_animations(&mut app);
        let sheet_bounds: Rect =
            find_dynamic_webview_sheet_bounds(&app).expect("dynamic WebView sheet bounds");
        assert!(
            (sheet_bounds.get_x()).abs() <= 1.0
                && (sheet_bounds.get_width() - vw as f32).abs() <= 1.0,
            "WebView sheet must fill the viewport width at {vw}x{vh}: {sheet_bounds:?}"
        );
        assert!(
            (sheet_bounds.get_y() + sheet_bounds.get_height() - vh as f32).abs() <= 1.0,
            "WebView sheet must stay bottom-anchored at {vw}x{vh}: {sheet_bounds:?}"
        );
        let (webview_bounds, _): (Rect, f32) =
            SystemCapabilities::last_webview_sheet_frame().expect("native WebView sheet frame");
        assert!(
            (webview_bounds.get_y() + webview_bounds.get_height() - vh as f32).abs() <= 1.0,
            "Native WebView frame must stay bottom-anchored at {vw}x{vh}: {webview_bounds:?}"
        );
        let light_v: Vec<String> =
            collect_wave10_ui_violations(&app, &format!("webview-{vw}x{vh}-light"));
        assert!(light_v.is_empty(), "{light_v:?}");
        state.toggle_theme_mode();
        let _: FrameStats = settle_app_animations(&mut app);
        let dark_v: Vec<String> =
            collect_wave10_ui_violations(&app, &format!("webview-{vw}x{vh}-dark"));
        assert!(dark_v.is_empty(), "{dark_v:?}");
        state.toggle_theme_mode();
        let _: FrameStats = settle_app_animations(&mut app);
    }
    state.close_dynamic_webview();
    app.dispatch_window_event(WindowEvent::Resized(
        app.get_window_state().get_id(),
        1280,
        800,
        1.0,
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_dynamic_webview_open().get_untracked());
    let live_app_spec: Value = json!({
        "component": "live_euv_app",
        "app_id": "calc-launcher-1",
        "title": "Dynamic Reactive Calculator",
        "initial_state": {
            "count": 0,
            "step": 5,
            "flag": false,
            "target_url": "https://example.com",
            "fetched": "idle"
        },
        "root": {
            "type": "column",
            "gap": 8.0,
            "children": [
                { "type": "text", "text": "Count: {{state.count}}" },
                { "type": "text", "text": "Flag: {{state.flag}}" },
                { "type": "text", "text": "Fetched: {{state.fetched}}" },
                {
                    "type": "row",
                    "gap": 8.0,
                    "children": [
                        { "type": "button", "label": "Add Step", "action_id": "add_step" },
                        { "type": "button", "label": "Launch URL", "action_id": "launch_url" },
                        { "type": "button", "label": "Live Fetch", "action_id": "live_fetch" }
                    ]
                }
            ]
        },
        "handlers": {
            "add_step": [
                { "op": "eval_expr", "target_key": "count", "expr": "state.count + state.step" },
                { "op": "toggle_state", "key": "flag" }
            ],
            "launch_url": [
                {
                    "op": "if",
                    "condition_expr": "state.count >= 5",
                    "then_ops": [
                        { "op": "open_webview", "url_expr": "state.target_url", "title_expr": "\"Dynamic Launch\"" }
                    ],
                    "else_ops": [
                        { "op": "set_state", "key": "fetched", "value": "too-low" }
                    ]
                }
            ],
            "live_fetch": [
                {
                    "op": "http_fetch",
                    "url_expr": format!("\"{fetch_url}\""),
                    "target_key": "fetched"
                }
            ]
        }
    });
    let live_block: DynamicUiBlock =
        from_str::<DynamicUiBlock>(&live_app_spec.to_string()).unwrap();
    state.push_chat_turn(
        ChatRole::Assistant,
        "Assistant",
        "Mounted interactive app.".to_string(),
        vec![live_block],
    );
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(scene_visible_text_contains(&app, "Count: 0"));
    assert!(scene_visible_text_contains(&app, "Flag: false"));
    let (_, add_x, add_y): (NodeId, f32, f32) =
        find_visible_text_center(&app, "Add Step").expect("Add Step button");
    click_at(&mut app, add_x, add_y);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(scene_visible_text_contains(&app, "Count: 5"));
    assert!(scene_visible_text_contains(&app, "Flag: true"));
    let (_, launch_x, launch_y): (NodeId, f32, f32) =
        find_visible_text_center(&app, "Launch URL").expect("Launch URL button");
    click_at(&mut app, launch_x, launch_y);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_dynamic_webview_open().get_untracked());
    assert_eq!(
        state.get_dynamic_webview_url().get_untracked(),
        "https://example.com"
    );
    state.close_dynamic_webview();
    let _: FrameStats = settle_app_animations(&mut app);
    let (_, fetch_x, fetch_y): (NodeId, f32, f32) =
        find_visible_text_center(&app, "Live Fetch").expect("Live Fetch button");
    click_at(&mut app, fetch_x, fetch_y);
    let fetch_start: Instant = Instant::now();
    while fetch_start.elapsed() < Duration::from_secs(5) {
        let _: bool = state.poll_voice_events();
        let _: FrameStats = app.step_frame().unwrap();
        if scene_visible_text_contains(&app, "fetched-live-42") {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    fetch_handle.join().unwrap();
    assert!(scene_visible_text_contains(&app, "fetched-live-42"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn wave10_chat_modes_swarm_goal_loop_plan_attach_export_and_no_sidebar_swarm() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave10-chat-modes-e2e");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    let sidebar_ids: Vec<String> = state
        .get_plugin_snapshots()
        .get_untracked()
        .into_iter()
        .filter(|snap: &PluginStatusSnapshot| snap.get_enabled())
        .flat_map(|snap: PluginStatusSnapshot| snap.get_manifest().get_views().clone())
        .filter(|view: &PluginViewSpec| view.get_show_in_sidebar())
        .map(|view: PluginViewSpec| view.get_id().clone())
        .collect();
    assert!(
        !sidebar_ids
            .iter()
            .any(|id: &String| id == VIEW_ID_BUILTIN_SWARM)
    );
    assert!(find_visible_text_center(&app, "Swarm").is_none());
    state.submit_user_input("/swarm Audit omni-agent modules");
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(matches!(
        state.get_chat_execution_mode().get_untracked(),
        ChatExecutionMode::Swarm { .. }
    ));
    let _: u64 = state.swarm_board_engine().add_worker(
        "verifier",
        "QA Engineer",
        "Verify all tools cleanly.",
    );
    let _: u64 = state
        .swarm_board_engine()
        .post_message("verifier", "@coordinator [done] All checks passed.");
    state.submit_user_input("/swarm board");
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        state
            .get_chat_execution_mode()
            .get_untracked()
            .is_swarm_board_open()
    );
    assert!(scene_visible_text_contains(&app, "verifier"));
    assert!(scene_visible_text_contains(&app, "#2"));
    state.submit_user_input("/swarm stop");
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state.get_chat_execution_mode().get_untracked(),
        ChatExecutionMode::Standard
    );
    let goal_listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let goal_addr: SocketAddr = goal_listener.local_addr().unwrap();
    let goal_base: String = format!("http://{goal_addr}/v1");
    let goal_handle: JoinHandle<usize> = spawn(move || {
        let mut turns: usize = 0;
        for turn_idx in 0..2_usize {
            let (mut stream, _): (TcpStream, SocketAddr) = goal_listener.accept().unwrap();
            let _raw: String = read_full_http_request(&mut stream);
            turns = turns.saturating_add(1);
            let reply_text: &str = if turn_idx == 0 {
                "Initial pass completed, continuing verification."
            } else {
                "All tests verified cleanly. <!-- GOAL_COMPLETE -->"
            };
            let sse: String = format!(
                concat!(
                    "data: {{\"choices\":[{{\"delta\":{{\"content\":\"{reply_text}\"}}}}]}}\n\n",
                    "data: {{\"choices\":[{{\"delta\":{{}},\"finish_reason\":\"stop\"}}]}}\n\n",
                    "data: [DONE]\n\n"
                ),
                reply_text = reply_text
            );
            send_http_sse_response(&mut stream, &sse);
        }
        turns
    });
    configure_test_profile(
        &state,
        "goal-loop-srv",
        &goal_base,
        "gpt-4.1",
        ProviderWireApi::OpenAiChat,
    );
    state.submit_user_input("/goal 4x Verify omni calculator");
    let goal_start: Instant = Instant::now();
    while goal_start.elapsed() < Duration::from_secs(10) {
        let _: bool = state.poll_pending_llm_turn();
        let _: FrameStats = app.step_frame().unwrap();
        if matches!(
            state.get_chat_execution_mode().get_untracked(),
            ChatExecutionMode::Goal { verified: true, .. }
        ) {
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert_eq!(goal_handle.join().unwrap(), 2);
    assert!(matches!(
        state.get_chat_execution_mode().get_untracked(),
        ChatExecutionMode::Goal {
            iteration: 2,
            verified: true,
            ..
        }
    ));
    state.stop_active_chat_mode();
    let loop_listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let loop_addr: SocketAddr = loop_listener.local_addr().unwrap();
    let loop_base: String = format!("http://{loop_addr}/v1");
    let loop_handle: JoinHandle<usize> = spawn(move || {
        let mut ticks: usize = 0;
        for tick_idx in 0..2_usize {
            let (mut stream, _): (TcpStream, SocketAddr) = loop_listener.accept().unwrap();
            let _raw: String = read_full_http_request(&mut stream);
            ticks = ticks.saturating_add(1);
            let sse: String = format!(
                concat!(
                    "data: {{\"choices\":[{{\"delta\":{{\"content\":\"Loop tick {} ok.\"}}}}]}}\n\n",
                    "data: {{\"choices\":[{{\"delta\":{{}},\"finish_reason\":\"stop\"}}]}}\n\n",
                    "data: [DONE]\n\n"
                ),
                tick_idx + 1
            );
            send_http_sse_response(&mut stream, &sse);
        }
        ticks
    });
    configure_test_profile(
        &state,
        "loop-srv",
        &loop_base,
        "gpt-4.1",
        ProviderWireApi::OpenAiChat,
    );
    state.submit_user_input("/loop 2x 1s Check workspace health");
    let loop_start: Instant = Instant::now();
    while loop_start.elapsed() < Duration::from_secs(10) {
        let _: bool = state.poll_pending_llm_turn();
        let _: FrameStats = app.step_frame().unwrap();
        if state.get_chat_execution_mode().get_untracked() == ChatExecutionMode::Standard
            && !state.has_any_running_thread()
        {
            break;
        }
        sleep(Duration::from_millis(25));
    }
    assert_eq!(loop_handle.join().unwrap(), 2);
    assert_eq!(
        state.get_chat_execution_mode().get_untracked(),
        ChatExecutionMode::Standard
    );
    state.submit_user_input("/plan");
    assert_eq!(
        state.get_permission_policy().get_untracked().get_mode(),
        PermissionMode::PlanReadOnly
    );
    assert!(matches!(
        state.get_chat_execution_mode().get_untracked(),
        ChatExecutionMode::Plan { .. }
    ));
    state.submit_user_input("/plan off");
    assert_eq!(
        state.get_permission_policy().get_untracked().get_mode(),
        PermissionMode::AutoSafe
    );
    assert_eq!(
        state.get_chat_execution_mode().get_untracked(),
        ChatExecutionMode::Standard
    );
    let sample_png: PathBuf = ws.join("sample.png");
    write_valid_tiny_png(&sample_png);
    state.submit_user_input(&format!("/attach {}", sample_png.display()));
    let _: FrameStats = settle_app_animations(&mut app);
    let staged: Vec<LlmMediaAttachment> = state.get_pending_attachments().get_untracked();
    assert_eq!(staged.len(), 1);
    assert_eq!(staged[0].get_mime_type(), "image/png");
    assert!(!staged[0].get_base64_data().is_empty());
    let exported_md: PathBuf = state.export_active_thread(false).unwrap();
    let exported_json: PathBuf = state.export_active_thread(true).unwrap();
    assert!(fs::read_to_string(&exported_md).unwrap().contains("##"));
    let parsed_export: Value =
        from_str::<Value>(&fs::read_to_string(&exported_json).unwrap()).unwrap();
    assert!(
        parsed_export
            .get("messages")
            .and_then(|v: &Value| v.as_array())
            .is_some()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn wave10_all_viewports_wave10_surfaces_light_dark_ui_consistency_audit() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("wave10-ui-audit");
    seed_sample_workspace(&ws);
    let sample_png: PathBuf = ws.join("thumb.png");
    write_valid_tiny_png(&sample_png);
    let viewports: [(PlatformKind, u32, u32, SafeAreaInsets); 8] = [
        (PlatformKind::Android, 320, 640, SafeAreaInsets::default()),
        (PlatformKind::Android, 360, 800, SafeAreaInsets::default()),
        (
            PlatformKind::Ios,
            390,
            844,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
        ),
        (
            PlatformKind::Android,
            412,
            915,
            SafeAreaInsets::new(28.0, 0.0, 24.0, 0.0),
        ),
        (
            PlatformKind::IpadOs,
            768,
            1024,
            SafeAreaInsets::new(24.0, 0.0, 20.0, 0.0),
        ),
        (
            PlatformKind::IpadOs,
            1024,
            768,
            SafeAreaInsets::new(20.0, 0.0, 16.0, 0.0),
        ),
        (PlatformKind::MacOs, 1280, 800, SafeAreaInsets::default()),
        (PlatformKind::MacOs, 1920, 1080, SafeAreaInsets::default()),
    ];
    let live_block: DynamicUiBlock = from_str::<DynamicUiBlock>(
        &json!({
            "component": "live_euv_app",
            "app_id": "audit-widget",
            "title": "Audit Counter",
            "initial_state": { "n": 1 },
            "root": {
                "type": "column",
                "gap": 6.0,
                "children": [
                    { "type": "text", "text": "Counter: {{state.n}}" },
                    {
                        "type": "row",
                        "gap": 8.0,
                        "children": [
                            { "type": "button", "label": "Inc", "action_id": "inc" },
                            { "type": "button", "label": "Reset", "action_id": "reset" }
                        ]
                    }
                ]
            },
            "handlers": {
                "inc": [{ "op": "increment", "key": "n", "delta": 1 }],
                "reset": [{ "op": "set_state", "key": "n", "value": 0 }]
            }
        })
        .to_string(),
    )
    .unwrap();
    let webview_block: DynamicUiBlock = DynamicUiBlock::WebViewSurface {
        title: "Docs Preview".to_string(),
        url: "https://example.com".to_string(),
        height_px: 420.0,
        auto_open_sheet: false,
    };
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
        let _: LlmMediaAttachment = state
            .attach_file_from_path(sample_png.to_string_lossy().as_ref())
            .unwrap();
        let mut metrics: CoordinationMetrics = CoordinationMetrics::default();
        let _: &mut CoordinationMetrics = metrics
            .set_cache_read_tokens(8_000)
            .set_total_prompt_tokens(10_000);
        let _: bool = state.get_coordination_metrics().set(metrics);
        state.push_chat_turn(
            ChatRole::Assistant,
            "Assistant",
            "Live dynamic UI widgets mounted.".to_string(),
            vec![live_block.clone(), webview_block.clone()],
        );
        let _: SwarmBoardSnapshot = state
            .swarm_board_engine()
            .start_swarm("Release Verification", "Verify all surfaces");
        let _: u64 =
            state
                .swarm_board_engine()
                .add_worker("auditor", "UI Verifier", "Check layout parity");
        state.refresh_swarm_board_snapshot();
        for theme_pass in ["light", "dark"] {
            if theme_pass == "dark" {
                state.toggle_theme_mode();
                let _: FrameStats = settle_app_animations(&mut app);
            }
            let tag: String = format!("{vw}x{vh}-{theme_pass}");
            let _: bool = state.get_chat_inspector_tab().set(None);
            let _: bool = state
                .get_chat_execution_mode()
                .set(ChatExecutionMode::Swarm {
                    title: "Release Verification".to_string(),
                    board_open: true,
                });
            let _: FrameStats = settle_app_animations(&mut app);
            all_violations.extend(collect_wave10_ui_violations(
                &app,
                &format!("{tag}-swarm-board-live-app"),
            ));
            let _: bool = state
                .get_chat_execution_mode()
                .set(ChatExecutionMode::Swarm {
                    title: "Release Verification".to_string(),
                    board_open: false,
                });
            let _: bool = state
                .get_chat_inspector_tab()
                .set(Some(ChatInspectorTab::Charter));
            let _: FrameStats = settle_app_animations(&mut app);
            all_violations.extend(collect_wave10_ui_violations(
                &app,
                &format!("{tag}-charter-cache-hit"),
            ));
            let _: bool = state.get_chat_inspector_tab().set(None);
            let _: bool = state
                .get_chat_execution_mode()
                .set(ChatExecutionMode::Goal {
                    objective: "Verify all tests pass".to_string(),
                    iteration: 2,
                    max_iterations: 12,
                    verified: false,
                });
            let _: FrameStats = settle_app_animations(&mut app);
            all_violations.extend(collect_wave10_ui_violations(
                &app,
                &format!("{tag}-goal-banner"),
            ));
            let _: bool = state
                .get_chat_execution_mode()
                .set(ChatExecutionMode::Loop {
                    prompt: "Check build status".to_string(),
                    interval_secs: 60,
                    max_iterations: 5,
                    completed_runs: 1,
                    next_tick_epoch_secs: 0,
                });
            let _: FrameStats = settle_app_animations(&mut app);
            all_violations.extend(collect_wave10_ui_violations(
                &app,
                &format!("{tag}-loop-banner"),
            ));
            let _: bool = state
                .get_chat_execution_mode()
                .set(ChatExecutionMode::Plan {
                    objective: "Design API schema".to_string(),
                });
            let _: FrameStats = settle_app_animations(&mut app);
            all_violations.extend(collect_wave10_ui_violations(
                &app,
                &format!("{tag}-plan-banner"),
            ));
            let _: bool = state.open_dynamic_webview("https://example.com", "Docs Preview");
            let _: FrameStats = settle_app_animations(&mut app);
            all_violations.extend(collect_wave10_ui_violations(
                &app,
                &format!("{tag}-webview-sheet"),
            ));
            state.close_dynamic_webview();
            let _: FrameStats = settle_app_animations(&mut app);
        }
    }
    assert!(
        all_violations.is_empty(),
        "Wave 10 8-viewport x all-surfaces x light/dark audit found {} violation(s):\n{}",
        all_violations.len(),
        all_violations.join("\n")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
