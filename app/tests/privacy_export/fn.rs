use super::*;

#[test]
fn app_export_active_thread_scrubs_all_live_secrets_and_exports_full_chronological_record() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("app-privacy-export-full");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        800,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let vault_secret: &str = "vault-live-secret-99887766";
    let model_secret: &str = "custom-model-live-key-55443322";
    let voice_secret: &str = "voice-live-api-secret-11223344";
    let peer_secret: &str = "peer-bridge-live-token-66778899";
    let paired_pc_secret: &str = "paired-pc-live-token-33445566";
    let a2a_secret: &str = "a2a-peer-live-bearer-77889900";
    let mut vault: SecretVaultStore = SecretVaultStore::default();
    let _: Option<String> = vault
        .get_mut_secrets()
        .insert("custom.vault.secret".to_string(), vault_secret.to_string());
    let vault_path: PathBuf = state.active_secrets_vault_path();
    AgentConfigStore::save_secret_vault(&vault_path, &vault).unwrap();
    let mut store: ModelConfigStore = state.get_model_store().get_untracked();
    let mut profile: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = profile
        .set_id("test-prov".to_string())
        .set_name("Test Provider".to_string())
        .set_api_key(model_secret.to_string());
    store.get_mut_profiles().push(profile);
    let _: bool = state.get_model_store().set(store);
    let mut voice_cfg: VoiceConfig = state.get_voice_config().get_untracked();
    let _: &mut VoiceConfig = voice_cfg.set_api_key(voice_secret.to_string());
    let _: bool = state.get_voice_config().set(voice_cfg);
    let mut peer_cfg: PeerConnectionConfig = state.get_peer_connection().get_untracked();
    let _: &mut PeerConnectionConfig = peer_cfg.set_auth_token(peer_secret.to_string());
    let _: bool = state.get_peer_connection().set(peer_cfg);
    let mut paired_pc: PairedPcProfile = PairedPcProfile::default();
    let _: &mut PairedPcProfile = paired_pc
        .set_id("pc-1".to_string())
        .set_name("Office Mac".to_string())
        .set_token(paired_pc_secret.to_string());
    let _: bool = state.get_paired_pcs().set(vec![paired_pc]);
    let mut a2a_peer: A2aPeerProfile = A2aPeerProfile::default();
    let _: &mut A2aPeerProfile = a2a_peer
        .set_name("Remote Agent".to_string())
        .set_bearer_token(a2a_secret.to_string());
    let _: bool = state.get_a2a_peers().set(vec![a2a_peer]);
    let mut user_msg: ChatMessageData = ChatMessageData::new(
        "m-user-1".to_string(),
        ChatRole::User,
        "You".to_string(),
        format!(
            "Debug {vault_secret} {model_secret} {voice_secret} on /Users/alice/repo email alice@example.com phone 13812345678 ip 192.168.1.50"
        ),
        "14:00:00".to_string(),
    );
    let _: &mut ChatMessageData = user_msg.set_attachments(vec![ChatAttachment::new(
        "/Users/alice/secret.png".to_string(),
        "image/png".to_string(),
        "12 KB".to_string(),
    )]);
    let mut asst_msg: ChatMessageData = ChatMessageData::new(
        "m-asst-1".to_string(),
        ChatRole::Assistant,
        "Agent".to_string(),
        format!("Checked {peer_secret} and {paired_pc_secret} on v0.1.0 (127.0.0.1)."),
        "14:00:05".to_string(),
    );
    let _: &mut ChatMessageData = asst_msg.set_citations(vec![CitationSource::new(
        1,
        "Private Git".to_string(),
        "https://alice:topsecret@git.example.com/repo".to_string(),
        "repo snippet".to_string(),
    )]);
    let _: bool = state.get_chat_messages().set(vec![user_msg, asst_msg]);
    let mut call_rec: AgentCallRecord = AgentCallRecord::new(
        "call-exp-1".to_string(),
        AgentCallCategory::ToolCall,
        "shell".to_string(),
        "run_command".to_string(),
        format!("{{\"cmd\":\"echo {a2a_secret}\"}}"),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = call_rec
        .set_message_id("m-asst-1".to_string())
        .set_output_text("token=sk-proj-1234567890abcdefABCDEF".to_string())
        .set_duration_ms(42)
        .set_timestamp("14:00:02".to_string());
    let _: bool = state.get_thread_call_records().set(vec![call_rec]);
    let mut reasonings: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = reasonings.insert(
        "m-asst-1".to_string(),
        format!("Thinking about {vault_secret} and 123-45-6789."),
    );
    let _: bool = state.get_message_reasonings().set(reasonings);
    let mut timelines: BTreeMap<String, Vec<ChatTimelineSegment>> = BTreeMap::new();
    let _: Option<Vec<ChatTimelineSegment>> = timelines.insert(
        "m-asst-1".to_string(),
        vec![
            ChatTimelineSegment::Reasoning {
                text: format!("Step 1 reasoning with {vault_secret}"),
            },
            ChatTimelineSegment::Call {
                call_id: "call-exp-1".to_string(),
            },
            ChatTimelineSegment::Text {
                markdown: format!(
                    "Step 3 summary with {peer_secret} and {paired_pc_secret} on v0.1.0 127.0.0.1."
                ),
            },
            ChatTimelineSegment::DynamicBlock { block_index: 0 },
        ],
    );
    let _: bool = state.get_message_timelines().set(timelines);
    let mut blocks: BTreeMap<String, Vec<DynamicUiBlock>> = BTreeMap::new();
    let _: Option<Vec<DynamicUiBlock>> = blocks.insert(
        "m-asst-1".to_string(),
        vec![DynamicUiBlock::KeyValues {
            title: "Diagnostics".to_string(),
            items: vec![DynamicKeyValue::new(
                "Auth".to_string(),
                a2a_secret.to_string(),
            )],
        }],
    );
    let _: bool = state.get_message_blocks().set(blocks);
    let mut charter: TaskCharter =
        TaskCharter::new(format!("Protect {model_secret} during export"));
    let _: &mut TaskCharter = charter.set_current_focus("Audit exports".to_string());
    let _: bool = state.get_task_charter().set(charter);
    let mut metrics: CoordinationMetrics = CoordinationMetrics::default();
    let _: &mut CoordinationMetrics = metrics
        .set_tool_calls_attempted(1)
        .set_tool_calls_succeeded(1);
    let _: bool = state.get_coordination_metrics().set(metrics);
    let (md_path, md_stats): (PathBuf, RedactionStats) = state
        .export_active_thread_with_notice(ExportFormat::Markdown)
        .unwrap();
    let (json_path, json_stats): (PathBuf, RedactionStats) = state
        .export_active_thread_with_notice(ExportFormat::Json)
        .unwrap();
    assert_eq!(
        md_path.parent(),
        Some(ws.join(PRIVACY_EXPORT_DIR_NAME).as_path())
    );
    assert_eq!(
        json_path.parent(),
        Some(ws.join(PRIVACY_EXPORT_DIR_NAME).as_path())
    );
    assert!(md_stats.total() >= 10);
    assert!(json_stats.total() >= 10);
    let notice: String = state.get_export_notice().get_untracked();
    assert!(notice.contains(&json_path.display().to_string()));
    assert!(notice.contains("redacted"));
    let _: FrameStats = settle_app_animations(&mut app);
    state.dismiss_export_notice();
    assert!(state.get_export_notice().get_untracked().is_empty());
    let md_raw: String = fs::read_to_string(&md_path).unwrap();
    let json_raw: String = fs::read_to_string(&json_path).unwrap();
    let all_live_secrets: [&str; 12] = [
        vault_secret,
        model_secret,
        voice_secret,
        peer_secret,
        paired_pc_secret,
        a2a_secret,
        "sk-proj-1234567890abcdefABCDEF",
        "/Users/alice",
        "alice@example.com",
        "13812345678",
        "192.168.1.50",
        "topsecret",
    ];
    for &(kind, text) in &[("markdown", md_raw.as_str()), ("json", json_raw.as_str())] {
        for secret in all_live_secrets.iter() {
            assert!(!text.contains(secret), "{kind} export leaked: {secret}");
        }
        assert!(text.contains("v0.1.0"));
        assert!(text.contains("127.0.0.1"));
        assert!(text.contains(REDACTED_SECRET_MARKER));
    }
    let parsed: Value = from_str::<Value>(&json_raw).unwrap();
    assert!(parsed["redaction_summary"]["total"].as_u64().unwrap() >= 10);
    assert!(parsed["task_charter"].is_object());
    assert!(parsed["coordination_metrics"].is_object());
    assert_eq!(
        parsed["messages"][1]["timeline"].as_array().unwrap().len(),
        4
    );
    state.submit_user_input("/export json");
    let _: FrameStats = settle_app_animations(&mut app);
    let chat_msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    let last_reply: &str = chat_msgs.last().unwrap().get_content().as_str();
    assert!(last_reply.contains("Exported privacy-redacted conversation"));
    assert!(last_reply.contains("redacted"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn app_header_export_button_triggers_sanitized_export_and_renders_confirmation_banner() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("app-privacy-export-ui");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        800,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let more_btn_pos: Option<(f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_role() == A11yRole::Button && a.get_label() == SHELL_BTN_MORE_ACTIONS
                });
                if matched {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid) {
                        return Some((
                            bounds.get_x() + bounds.get_width() * 0.5,
                            bounds.get_y() + bounds.get_height() * 0.5,
                        ));
                    }
                }
            }
            None
        },
        None,
    );
    let (mx, my): (f32, f32) = more_btn_pos.expect("More Actions header button must be mounted");
    let wid: WindowId = app.get_window_state().get_id();
    let more_ev: PointerEvent = PointerEvent::mouse(mx, my);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, more_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, more_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, more_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    let export_btn_pos: Option<(f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_role() == A11yRole::Button && a.get_label() == SHELL_BTN_EXPORT
                });
                if matched {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid) {
                        return Some((
                            bounds.get_x() + bounds.get_width() * 0.5,
                            bounds.get_y() + bounds.get_height() * 0.5,
                        ));
                    }
                }
            }
            None
        },
        None,
    );
    let (bx, by): (f32, f32) =
        export_btn_pos.expect("Export button must be visible inside header overflow menu");
    let ev: PointerEvent = PointerEvent::mouse(bx, by);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        state.get_export_modal_open().get_untracked(),
        "clicking header Export button must open the interactive Export Conversation modal"
    );
    let save_lbl: &str = t(state.active_locale_untracked(), I18N_KEY_EXPORT_BTN_SAVE);
    let save_btn_pos: Option<(f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool =
                    matches!(node.get_kind(), NodeKind::Text(txt) if txt == save_lbl)
                        || node
                            .a11y_props_ref()
                            .is_some_and(|a: &A11yProps| a.get_label() == save_lbl);
                if matched {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid) {
                        return Some((
                            bounds.get_x() + bounds.get_width() * 0.5,
                            bounds.get_y() + bounds.get_height() * 0.5,
                        ));
                    }
                }
            }
            None
        },
        None,
    );
    let (sx, sy): (f32, f32) =
        save_btn_pos.expect("Save to File button must be visible in Export modal");
    let save_ev: PointerEvent = PointerEvent::mouse(sx, sy);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, save_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, save_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, save_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    let notice: String = state.get_export_notice().get_untracked();
    assert!(notice.contains("Exported sanitized transcript to"));
    assert!(notice.contains(PRIVACY_EXPORT_DIR_NAME));
    let exports_dir: PathBuf = ws.join(PRIVACY_EXPORT_DIR_NAME);
    assert!(exports_dir.is_dir());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn export_modal_renders_code_block_preview_and_keeps_modal_open_on_share() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("app-export-codeblock-share");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        800,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    state.push_overlay(OverlayLayer::ExportModal);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_export_modal_open().get_untracked());
    let has_code_block_file: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|n: &SceneNode| {
                n.get_alive()
                    && matches!(n.get_kind(), NodeKind::Text(txt) if txt.contains("conversation-export.md"))
            })
        },
        false,
    );
    assert!(
        has_code_block_file,
        "Export modal preview must render using EuvCodeBlock with conversation-export.md filename"
    );
    let share_lbl: &str = t(state.active_locale_untracked(), I18N_KEY_EXPORT_BTN_SHARE);
    let share_pos: (f32, f32) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let matched: bool =
                        matches!(node.get_kind(), NodeKind::Text(txt) if txt == share_lbl)
                            || node
                                .a11y_props_ref()
                                .is_some_and(|a: &A11yProps| a.get_label() == share_lbl);
                    if matched {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if let Some(bounds) = tree.node_screen_bounds(nid) {
                            return Some((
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
        .expect("Share button must be visible in Export modal");
    let wid: WindowId = app.get_window_state().get_id();
    let share_ev: PointerEvent = PointerEvent::mouse(share_pos.0, share_pos.1);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, share_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, share_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, share_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        state.get_export_modal_open().get_untracked(),
        "clicking Share must keep ExportModal open"
    );
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report.get_error_count(),
        0,
        "Export modal audit failed: {:?}",
        report.get_findings()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn export_modal_fullscreen_persists_across_frame0_resize_messages_copy_and_escape() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("app-export-fullscreen-persist");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1360,
        840,
        2.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    state.set_ui_locale(AppLocale::En);
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "Export fullscreen regression check".to_string(),
        Vec::new(),
    );
    let _: FrameStats = settle_app_animations(&mut app);
    state.push_overlay(OverlayLayer::ExportModal);
    let _: FrameStats = app.step_frame().unwrap();
    let find_a11y_center: fn(&App, &str) -> Option<(f32, f32)> =
        |app_ref: &App, target_label: &str| -> Option<(f32, f32)> {
            app_ref.get_scene().with_read(
                |tree: &SceneTree| {
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if !node.get_alive() {
                            continue;
                        }
                        let matched: bool = node
                            .a11y_props_ref()
                            .is_some_and(|a: &A11yProps| a.get_label() == target_label);
                        if matched {
                            let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                            if let Some(bounds) = tree.node_screen_bounds(nid)
                                && bounds.get_width() > 0.5
                                && bounds.get_height() > 0.5
                            {
                                return Some((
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
        };
    let wid: WindowId = app.get_window_state().get_id();
    let click_at: fn(&mut App, WindowId, f32, f32) =
        |app_ref: &mut App, target_wid: WindowId, x: f32, y: f32| {
            let ev: PointerEvent = PointerEvent::mouse(x, y);
            app_ref.dispatch_window_event(WindowEvent::PointerMove(target_wid, ev));
            app_ref.dispatch_window_event(WindowEvent::PointerDown(target_wid, ev));
            app_ref.dispatch_window_event(WindowEvent::PointerUp(target_wid, ev));
        };
    let (fs_x, fs_y): (f32, f32) = find_a11y_center(&app, "Fullscreen")
        .expect("Export preview EuvCodeBlock must expose Fullscreen button on frame 0");
    click_at(&mut app, wid, fs_x, fs_y);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        EuvOverlayStack::has_fullscreen(),
        "Export preview Fullscreen must open cleanly even during modal entrance animation"
    );
    assert!(
        state.get_export_modal_open().get_untracked(),
        "ExportModal must stay open beneath fullscreen preview"
    );
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, SafeAreaInsets::default()));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1520, 960, 2.0));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        EuvOverlayStack::has_fullscreen(),
        "Export preview fullscreen must survive macOS/Web borderless fullscreen resize"
    );
    assert!(state.get_export_modal_open().get_untracked());
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Background update arriving while export preview is fullscreen".to_string(),
        Vec::new(),
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        EuvOverlayStack::has_fullscreen(),
        "New chat messages must not auto-close Export preview fullscreen"
    );
    assert!(state.get_export_modal_open().get_untracked());
    click_at(&mut app, wid, 6.0, 6.0);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        state.get_export_modal_open().get_untracked(),
        "Clicking viewport edge while fullscreen is active must not close ExportModal"
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        !EuvOverlayStack::has_fullscreen(),
        "Single Escape press must close Export preview fullscreen"
    );
    assert!(
        state.get_export_modal_open().get_untracked(),
        "Single Escape press from fullscreen must keep ExportModal open"
    );
    let copy_lbl: &str = t(state.active_locale_untracked(), I18N_KEY_EXPORT_BTN_COPY);
    let copy_pos: (f32, f32) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate().rev() {
                    if !node.get_alive() {
                        continue;
                    }
                    let matched: bool =
                        matches!(node.get_kind(), NodeKind::Text(txt) if txt == copy_lbl);
                    if matched {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if let Some(bounds) = tree.node_screen_bounds(nid)
                            && bounds.get_width() > 0.5
                            && bounds.get_height() > 0.5
                        {
                            let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
                            let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
                            let mut cur: Option<NodeId> = Some(nid);
                            let mut in_dialog: bool = false;
                            while let Some(anc) = cur {
                                if tree
                                    .get_node(anc)
                                    .and_then(SceneNode::a11y_props_ref)
                                    .is_some_and(|p: &A11yProps| p.get_role() == A11yRole::Dialog)
                                {
                                    in_dialog = true;
                                    break;
                                }
                                cur = tree.get_node(anc).and_then(SceneNode::parent_id);
                            }
                            if in_dialog {
                                return Some((cx, cy));
                            }
                        }
                    }
                }
                None
            },
            None,
        )
        .expect("Copy button must be visible and hit-testable in ExportModal");
    click_at(&mut app, wid, copy_pos.0, copy_pos.1);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_export_modal_open().get_untracked());
    assert!(!state.get_export_notice().get_untracked().is_empty());
    let (fs2_x, fs2_y): (f32, f32) = find_a11y_center(&app, "Fullscreen")
        .expect("Fullscreen button must remain mounted after clicking Copy");
    click_at(&mut app, wid, fs2_x, fs2_y);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(EuvOverlayStack::has_fullscreen());
    assert!(state.pop_top_overlay());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!EuvOverlayStack::has_fullscreen());
    assert!(state.get_export_modal_open().get_untracked());
    app.set_immersive_fullscreen(true);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        state.get_export_modal_open().get_untracked(),
        "ExportModal must stay open while host app is in immersive fullscreen"
    );
    app.set_immersive_fullscreen(false);
    let _: FrameStats = settle_app_animations(&mut app);
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report.get_error_count(),
        0,
        "Export modal fullscreen audit failed: {:?}",
        report.get_findings()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
