use super::*;

fn sample_rgba_buffer(width: u32, height: u32, r: u8, g: u8, b: u8) -> Vec<u8> {
    let mut pixels: Vec<u8> = Vec::with_capacity((width * height * 4) as usize);
    for _ in 0..(width * height) {
        pixels.push(r);
        pixels.push(g);
        pixels.push(b);
        pixels.push(255);
    }
    pixels
}

fn collect_scene_text_and_a11y(app: &App) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for node in tree.get_nodes().iter() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(ref txt) = *node.get_kind()
                    && !txt.trim().is_empty()
                {
                    out.push(txt.clone());
                }
                if let Some(a11y) = node.a11y_props_ref()
                    && !a11y.get_label().trim().is_empty()
                {
                    out.push(a11y.get_label().clone());
                }
            }
        },
        (),
    );
    out
}

#[test]
fn vision_state_camera_flip_screen_share_mobile_capture_and_auto_attach() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let dir: PathBuf = make_app_temp_dir("vision-state-live");
    seed_sample_workspace(&dir);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        800,
        1.0,
        dir,
        PermissionMode::AutoSafe,
    )
    .expect("headless app should initialize");
    state.set_ui_locale(AppLocale::En);

    let captured_requests: Arc<Mutex<Vec<(VisionCaptureSource, CameraFacing)>>> =
        Arc::new(Mutex::new(Vec::new()));
    let cap_clone: Arc<Mutex<Vec<(VisionCaptureSource, CameraFacing)>>> =
        Arc::clone(&captured_requests);
    state.register_android_vision_capture_callback(
        move |source: VisionCaptureSource, facing: CameraFacing| {
            if let Ok(mut guard) = cap_clone.lock() {
                guard.push((source, facing));
            }
        },
    );

    assert!(!state.get_camera_active().get_untracked());
    assert!(!state.get_screen_share_active().get_untracked());
    assert_eq!(
        state.get_camera_facing().get_untracked(),
        CameraFacing::Front
    );
    assert!(!state.get_engine().vision_permissions().get_camera_enabled());
    assert!(
        !state
            .get_engine()
            .vision_permissions()
            .get_screen_share_enabled()
    );

    assert!(state.toggle_camera());
    assert!(state.get_camera_active().get_untracked());
    assert!(state.get_engine().vision_permissions().get_camera_enabled());

    let rgba: Vec<u8> = sample_rgba_buffer(64, 48, 36, 148, 220);
    let jpeg_bytes: Vec<u8> =
        DecodedRgbaImage::encode_jpeg_rgba(64, 48, &rgba, 80).expect("jpeg encode should work");
    let b64_jpeg: String = OmniMemoryStore::encode_base64_standard(&jpeg_bytes);
    assert!(AgentClientState::on_mobile_vision_frame_captured(
        &state, "camera", "front", &b64_jpeg
    ));
    let cam_frame: LiveVisionFrame = state
        .get_live_camera_frame()
        .get_untracked()
        .expect("live camera frame should be set");
    assert_eq!(cam_frame.get_source(), VisionCaptureSource::Camera);
    assert_eq!(cam_frame.try_get_facing(), Some(CameraFacing::Front));
    assert!(cam_frame.has_rgba_preview());
    assert!(cam_frame.to_llm_media_attachment().is_image());

    let next_facing: CameraFacing = state.flip_camera();
    assert_eq!(next_facing, CameraFacing::Back);
    assert_eq!(
        state.get_camera_facing().get_untracked(),
        CameraFacing::Back
    );
    assert_eq!(
        state.get_engine().vision_permissions().get_camera_facing(),
        CameraFacing::Back
    );

    assert!(state.toggle_screen_share());
    assert!(state.get_screen_share_active().get_untracked());
    assert!(
        state
            .get_engine()
            .vision_permissions()
            .get_screen_share_enabled()
    );
    let png_bytes: Vec<u8> =
        DecodedRgbaImage::encode_png_rgba(48, 32, &sample_rgba_buffer(48, 32, 22, 190, 96))
            .expect("png encode should work");
    let b64_png: String = OmniMemoryStore::encode_base64_standard(&png_bytes);
    assert!(AgentClientState::on_mobile_vision_frame_captured(
        &state, "screen", "", &b64_png
    ));

    let auto_atts: Vec<LlmMediaAttachment> = state.collect_active_live_vision_attachments(&[]);
    assert_eq!(auto_atts.len(), 2);
    assert!(auto_atts.iter().all(LlmMediaAttachment::is_image));

    assert!(state.snap_live_vision_frame_to_attachments(VisionCaptureSource::Camera));
    assert_eq!(state.get_pending_attachments().get_untracked().len(), 1);

    let dedup_atts: Vec<LlmMediaAttachment> = state
        .collect_active_live_vision_attachments(&state.get_pending_attachments().get_untracked());
    assert_eq!(dedup_atts.len(), 1);

    let reqs: Vec<(VisionCaptureSource, CameraFacing)> = captured_requests
        .lock()
        .map(|g: MutexGuard<'_, Vec<(VisionCaptureSource, CameraFacing)>>| g.clone())
        .unwrap_or_default();
    assert_eq!(
        reqs,
        vec![
            (VisionCaptureSource::Camera, CameraFacing::Front),
            (VisionCaptureSource::Camera, CameraFacing::Back),
            (VisionCaptureSource::Screen, CameraFacing::Back),
        ]
    );

    assert!(!state.toggle_camera());
    assert!(state.get_live_camera_frame().get_untracked().is_none());
    assert!(!state.get_engine().vision_permissions().get_camera_enabled());
    assert!(!state.toggle_screen_share());
    assert!(state.get_live_screen_frame().get_untracked().is_none());
    assert!(
        !state
            .get_engine()
            .vision_permissions()
            .get_screen_share_enabled()
    );
    let _: FrameStats = app.step_game_frame(0.016).expect("frame should step");
}

#[test]
fn chat_live_vision_preview_strip_renders_cleanly_light_dark_and_mobile() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    for (viewport_w, viewport_h, dark_mode) in [
        (1280u32, 800u32, false),
        (1280u32, 800u32, true),
        (360u32, 780u32, true),
    ] {
        let dir: PathBuf = make_app_temp_dir("vision-ui-strip");
        seed_sample_workspace(&dir);
        let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
            true,
            RenderMode::Software,
            viewport_w,
            viewport_h,
            1.0,
            dir,
            PermissionMode::AutoSafe,
        )
        .expect("headless app should mount");
        state.set_ui_locale(AppLocale::En);
        state
            .register_android_vision_capture_callback(|_: VisionCaptureSource, _: CameraFacing| {});
        let target_mode: ThemeMode = if dark_mode {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        let _: bool = state.get_theme().get_mode().set(target_mode);
        settle_app_animations(&mut app);

        let before_labels: Vec<String> = collect_scene_text_and_a11y(&app);
        assert!(
            before_labels
                .iter()
                .any(|s: &String| s == CHAT_ATTACH_A11Y_BTN)
        );
        assert!(
            !before_labels
                .iter()
                .any(|s: &String| s == CHAT_VISION_STRIP_A11Y)
        );
        let more_pos: Option<(f32, f32)> = app.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        a.get_role() == A11yRole::Button && a.get_label() == CHAT_ATTACH_A11Y_BTN
                    }) {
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
        let (mx, my): (f32, f32) = more_pos.expect("composer + popover toggle must be visible");
        let wid: WindowId = app.get_window_state().get_id();
        let ev: PointerEvent = PointerEvent::mouse(mx, my);
        app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
        app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
        settle_app_animations(&mut app);
        let popover_labels: Vec<String> = collect_scene_text_and_a11y(&app);
        assert!(popover_labels.iter().any(|s: &String| s == "Camera"));
        assert!(popover_labels.iter().any(|s: &String| s == "Screen Share"));
        app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
        settle_app_animations(&mut app);

        assert!(state.toggle_camera());
        let cam_jpeg: Vec<u8> = DecodedRgbaImage::encode_jpeg_rgba(
            64,
            48,
            &sample_rgba_buffer(64, 48, 80, 120, 200),
            80,
        )
        .expect("cam jpeg");
        assert!(AgentClientState::on_mobile_vision_frame_captured(
            &state,
            "camera",
            "front",
            &OmniMemoryStore::encode_base64_standard(&cam_jpeg)
        ));
        assert!(state.toggle_screen_share());
        let scr_png: Vec<u8> =
            DecodedRgbaImage::encode_png_rgba(64, 48, &sample_rgba_buffer(64, 48, 40, 180, 120))
                .expect("scr png");
        assert!(AgentClientState::on_mobile_vision_frame_captured(
            &state,
            "screen",
            "",
            &OmniMemoryStore::encode_base64_standard(&scr_png)
        ));
        settle_app_animations(&mut app);

        let active_labels: Vec<String> = collect_scene_text_and_a11y(&app);
        assert!(
            active_labels
                .iter()
                .any(|s: &String| s == CHAT_VISION_STRIP_A11Y)
        );
        assert!(active_labels.iter().any(|s: &String| s == "Camera · Front"));
        assert!(active_labels.iter().any(|s: &String| s == "Flip"));
        assert!(active_labels.iter().any(|s: &String| s == "Snap"));
        assert!(active_labels.iter().any(|s: &String| s == "Stop"));

        let _: CameraFacing = state.flip_camera();
        settle_app_animations(&mut app);
        let flipped_labels: Vec<String> = collect_scene_text_and_a11y(&app);
        assert!(flipped_labels.iter().any(|s: &String| s == "Camera · Back"));

        let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
        let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
        let high_count: usize = report
            .get_findings()
            .iter()
            .filter(|f: &&UiAnomalyFinding| f.get_severity() == UiAnomalySeverity::Error)
            .count();
        assert_eq!(
            high_count,
            0,
            "vision preview strip had layout errors at {viewport_w}x{viewport_h} dark={dark_mode}: {:?}",
            report.get_findings()
        );

        let _: bool = state.toggle_camera();
        let _: bool = state.toggle_screen_share();
        settle_app_animations(&mut app);
        let after_labels: Vec<String> = collect_scene_text_and_a11y(&app);
        assert!(
            !after_labels
                .iter()
                .any(|s: &String| s == CHAT_VISION_STRIP_A11Y)
        );
    }
}

fn find_vision_node_and_center(app: &App, a11y_label: &str) -> Option<(NodeId, f32, f32)> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == a11y_label)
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

fn dispatch_real_click_at(app: &mut App, x: f32, y: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::mouse(x, y);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
}

#[test]
fn flip_camera_button_preserves_stable_node_id_across_capture_ticks_and_flips_on_real_click() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let dir: PathBuf = make_app_temp_dir("vision-flip-stable");
    seed_sample_workspace(&dir);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        800,
        1.0,
        dir,
        PermissionMode::AutoSafe,
    )
    .expect("headless app should mount");
    state.set_ui_locale(AppLocale::En);
    state.register_android_vision_capture_callback(|_: VisionCaptureSource, _: CameraFacing| {});
    settle_app_animations(&mut app);

    assert!(state.toggle_camera());
    settle_app_animations(&mut app);
    let (flip_id_initial, flip_x, flip_y): (NodeId, f32, f32) =
        find_vision_node_and_center(&app, CHAT_VISION_A11Y_FLIP)
            .expect("flip button should mount when camera is active");

    let frame1_jpeg: Vec<u8> =
        DecodedRgbaImage::encode_jpeg_rgba(64, 48, &sample_rgba_buffer(64, 48, 20, 120, 220), 80)
            .expect("frame1 jpeg");
    assert!(AgentClientState::on_mobile_vision_frame_captured(
        &state,
        "camera",
        "front",
        &OmniMemoryStore::encode_base64_standard(&frame1_jpeg)
    ));
    let _: bool = state.get_vision_capture_busy().set(true);
    settle_app_animations(&mut app);
    let _: bool = state.get_vision_capture_busy().set(false);
    let frame2_jpeg: Vec<u8> =
        DecodedRgbaImage::encode_jpeg_rgba(80, 60, &sample_rgba_buffer(80, 60, 220, 80, 40), 80)
            .expect("frame2 jpeg");
    assert!(AgentClientState::on_mobile_vision_frame_captured(
        &state,
        "camera",
        "front",
        &OmniMemoryStore::encode_base64_standard(&frame2_jpeg)
    ));
    settle_app_animations(&mut app);

    let (flip_id_after_ticks, click_x, click_y): (NodeId, f32, f32) =
        find_vision_node_and_center(&app, CHAT_VISION_A11Y_FLIP)
            .expect("flip button should stay mounted after frame ticks");
    assert_eq!(
        flip_id_initial, flip_id_after_ticks,
        "flip button NodeId must remain stable across live frame & busy ticks"
    );
    assert!((flip_x - click_x).abs() < 40.0);
    assert!((flip_y - click_y).abs() < 40.0);

    dispatch_real_click_at(&mut app, click_x, click_y);
    settle_app_animations(&mut app);
    assert_eq!(
        state.get_camera_facing().get_untracked(),
        CameraFacing::Back
    );
    let (flip_id_after_flip, click_x2, click_y2): (NodeId, f32, f32) =
        find_vision_node_and_center(&app, CHAT_VISION_A11Y_FLIP)
            .expect("flip button should remain mounted after flip click");
    assert_eq!(
        flip_id_initial, flip_id_after_flip,
        "flip button NodeId must remain stable across facing flip"
    );
    let labels_back: Vec<String> = collect_scene_text_and_a11y(&app);
    assert!(labels_back.iter().any(|s: &String| s == "Camera · Back"));

    dispatch_real_click_at(&mut app, click_x2, click_y2);
    settle_app_animations(&mut app);
    assert_eq!(
        state.get_camera_facing().get_untracked(),
        CameraFacing::Front
    );
    let labels_front: Vec<String> = collect_scene_text_and_a11y(&app);
    assert!(labels_front.iter().any(|s: &String| s == "Camera · Front"));

    let (_, snap_x, snap_y): (NodeId, f32, f32) =
        find_vision_node_and_center(&app, CHAT_VISION_A11Y_SNAP)
            .expect("snap button should mount on camera card");
    dispatch_real_click_at(&mut app, snap_x, snap_y);
    settle_app_animations(&mut app);
    assert_eq!(state.get_pending_attachments().get_untracked().len(), 1);

    let (_, stop_cam_x, stop_cam_y): (NodeId, f32, f32) =
        find_vision_node_and_center(&app, CHAT_VISION_A11Y_STOP)
            .expect("stop button should mount on camera card");
    dispatch_real_click_at(&mut app, stop_cam_x, stop_cam_y);
    settle_app_animations(&mut app);
    assert!(!state.get_camera_active().get_untracked());

    assert!(state.toggle_screen_share());
    settle_app_animations(&mut app);
    let busy_labels: Vec<String> = collect_scene_text_and_a11y(&app);
    assert!(
        busy_labels
            .iter()
            .any(|s: &String| s == t(AppLocale::En, I18N_KEY_VISION_CAPTURING))
    );
    let _: bool = state.get_vision_capture_busy().set(false);
    settle_app_animations(&mut app);
    let live_labels: Vec<String> = collect_scene_text_and_a11y(&app);
    assert!(
        live_labels
            .iter()
            .any(|s: &String| s == t(AppLocale::En, I18N_KEY_VISION_LIVE_HINT))
    );
    let (_, stop_scr_x, stop_scr_y): (NodeId, f32, f32) =
        find_vision_node_and_center(&app, CHAT_VISION_A11Y_STOP)
            .expect("stop button should mount on screen share card");
    dispatch_real_click_at(&mut app, stop_scr_x, stop_scr_y);
    settle_app_animations(&mut app);
    assert!(!state.get_screen_share_active().get_untracked());
}

#[test]
fn stale_inflight_camera_frame_from_old_facing_cannot_clobber_flipped_facing() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let dir: PathBuf = make_app_temp_dir("vision-stale-facing");
    seed_sample_workspace(&dir);
    let (_app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        800,
        1.0,
        dir,
        PermissionMode::AutoSafe,
    )
    .expect("headless app should mount");
    state.register_android_vision_capture_callback(|_: VisionCaptureSource, _: CameraFacing| {});

    assert!(state.toggle_camera());
    let front_jpeg: Vec<u8> =
        DecodedRgbaImage::encode_jpeg_rgba(64, 48, &sample_rgba_buffer(64, 48, 30, 140, 210), 80)
            .expect("front jpeg");
    let front_b64: String = OmniMemoryStore::encode_base64_standard(&front_jpeg);
    assert!(AgentClientState::on_mobile_vision_frame_captured(
        &state, "camera", "front", &front_b64
    ));

    let next_facing: CameraFacing = state.flip_camera();
    assert_eq!(next_facing, CameraFacing::Back);

    let stale_accepted: bool =
        AgentClientState::on_mobile_vision_frame_captured(&state, "camera", "front", &front_b64);
    assert!(
        !stale_accepted,
        "late frame from old front facing must be rejected after user flipped to back"
    );
    assert_eq!(
        state.get_camera_facing().get_untracked(),
        CameraFacing::Back,
        "camera_facing must not revert to Front when stale in-flight frame arrives"
    );

    let back_jpeg: Vec<u8> =
        DecodedRgbaImage::encode_jpeg_rgba(64, 48, &sample_rgba_buffer(64, 48, 210, 90, 40), 80)
            .expect("back jpeg");
    let back_b64: String = OmniMemoryStore::encode_base64_standard(&back_jpeg);
    assert!(AgentClientState::on_mobile_vision_frame_captured(
        &state, "camera", "back", &back_b64
    ));
    let latest_cam: LiveVisionFrame = state
        .get_live_camera_frame()
        .get_untracked()
        .expect("back camera frame should apply");
    assert_eq!(latest_cam.try_get_facing(), Some(CameraFacing::Back));

    let _: CameraFacing = state.get_engine().flip_camera_facing();
    assert!(state.poll_live_vision_capture());
    assert_eq!(
        state.get_camera_facing().get_untracked(),
        CameraFacing::Front
    );
    assert!(!AgentClientState::on_mobile_vision_frame_captured(
        &state,
        "camera",
        "front",
        "!!!not-valid-base64!!!"
    ));
    let _: bool = state.toggle_camera();
    assert!(!AgentClientState::on_mobile_vision_frame_captured(
        &state, "camera", "front", &front_b64
    ));
}

#[test]
fn screen_share_forwards_live_image_and_hint_over_remote_pc_chat_stream() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let dir: PathBuf = make_app_temp_dir("vision-remote-pc-stream");
    seed_sample_workspace(&dir);
    let (_app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        800,
        1.0,
        dir.clone(),
        PermissionMode::AutoSafe,
    )
    .expect("headless app should mount");
    state.set_ui_locale(AppLocale::En);
    state.register_android_vision_capture_callback(|_: VisionCaptureSource, _: CameraFacing| {});

    let remote_engine: AgentRuntimeEngine =
        AgentRuntimeEngine::create(dir, None, DevicePlatform::MacOs, PermissionMode::AutoSafe);
    let server: PeerBridgeServer = PeerBridgeServer::start(
        "127.0.0.1:0",
        "vision-pair-token".to_string(),
        remote_engine,
    )
    .expect("local peer bridge should start");
    let received_messages: Arc<Mutex<Vec<LlmChatMessage>>> = Arc::new(Mutex::new(Vec::new()));
    let rec_clone: Arc<Mutex<Vec<LlmChatMessage>>> = Arc::clone(&received_messages);
    server.set_chat_executor(Arc::new(
        move |req: RemoteChatStreamRequest,
              _resolved: Option<ResolvedRemoteChatModel>,
              _cancel: Arc<AtomicBool>,
              mut on_event: Box<dyn FnMut(RemoteStreamEvent) -> bool + Send>| {
            if let Ok(mut guard) = rec_clone.lock() {
                *guard = req.get_messages().clone();
            }
            let reply: String = "I can see the attached green screen.".to_string();
            let _: bool = on_event(RemoteStreamEvent::Delta(reply.clone()));
            let _: bool = on_event(RemoteStreamEvent::Completed(Box::new(Ok(
                LlmAgentTurnResult::new(reply, String::new(), 0, 10, 12, 1),
            ))));
        },
    ));
    let pair_uri: String = format!(
        "{PAIR_URI_SCHEME}?{PAIR_QUERY_KEY_ID}=pc-test-vision&{PAIR_QUERY_KEY_URL}={}&{PAIR_QUERY_KEY_TOKEN}=vision-pair-token&{PAIR_QUERY_KEY_NAME}=TestPC",
        server.endpoint_url()
    );
    let paired: PairedPcProfile = state
        .pair_pc_from_uri(&pair_uri)
        .expect("pairing with local test PC should succeed");
    let _: String = state.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
        pc_id: paired.get_id().clone(),
        pc_name: paired.get_name().clone(),
    });

    assert!(state.toggle_screen_share());
    let scr_png: Vec<u8> =
        DecodedRgbaImage::encode_png_rgba(64, 48, &sample_rgba_buffer(64, 48, 30, 210, 90))
            .expect("scr png");
    assert!(AgentClientState::on_mobile_vision_frame_captured(
        &state,
        "screen",
        "",
        &OmniMemoryStore::encode_base64_standard(&scr_png)
    ));
    assert!(state.toggle_camera());
    let cam_jpg: Vec<u8> =
        DecodedRgbaImage::encode_jpeg_rgba(64, 48, &sample_rgba_buffer(64, 48, 90, 120, 210), 80)
            .expect("cam jpg");
    assert!(AgentClientState::on_mobile_vision_frame_captured(
        &state,
        "camera",
        "front",
        &OmniMemoryStore::encode_base64_standard(&cam_jpg)
    ));

    state.submit_user_input("What is on my screen right now?");
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        let _: bool = state.poll_mobile_runtime();
        let captured_empty: bool = received_messages
            .lock()
            .map(|g: MutexGuard<'_, Vec<LlmChatMessage>>| g.is_empty())
            .unwrap_or(true);
        if !captured_empty && !state.get_composer_streaming().get_untracked() {
            break;
        }
        sleep(Duration::from_millis(20));
    }

    let wire_msgs: Vec<LlmChatMessage> = received_messages
        .lock()
        .map(|g: MutexGuard<'_, Vec<LlmChatMessage>>| g.clone())
        .unwrap_or_default();
    let last_user: &LlmChatMessage = wire_msgs
        .iter()
        .rev()
        .find(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::User)
        .expect("remote PC bridge should receive trailing user message");
    assert!(
        last_user
            .get_attachments()
            .iter()
            .any(LlmMediaAttachment::is_image),
        "remote PC stream must receive live screen image attachment"
    );
    assert!(
        last_user
            .get_content()
            .contains(LIVE_SCREEN_SHARE_USER_HINT),
        "remote PC stream trailing user message must carry live screen share hint"
    );
    assert!(
        last_user.get_content().contains(LIVE_CAMERA_USER_HINT),
        "remote PC stream trailing user message must carry live camera hint"
    );
}

#[cfg(target_os = "macos")]
#[test]
fn desktop_screen_share_collect_captures_real_frame_when_cache_empty_or_stale() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let dir: PathBuf = make_app_temp_dir("vision-desktop-screen-fallback");
    seed_sample_workspace(&dir);
    let (_app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        800,
        1.0,
        dir,
        PermissionMode::AutoSafe,
    )
    .expect("headless app should mount");

    assert!(state.toggle_screen_share());
    if let Err(err_msg) = LiveVisionFrame::capture_screen_frame() {
        assert!(
            err_msg.contains("Screen Recording") || err_msg == ERR_VISION_SCREEN_CAPTURE_FAILED,
            "unexpected macOS screen capture failure: {err_msg}"
        );
        let expected_banner: &str = t(
            state.active_locale_untracked(),
            I18N_KEY_STATE_MSG_VISION_UNAVAILABLE,
        );
        let deadline: Instant = Instant::now() + Duration::from_secs(4);
        while Instant::now() < deadline
            && state.get_status_banner().get_untracked() != expected_banner
        {
            let _: bool = state.poll_live_vision_capture();
            sleep(Duration::from_millis(25));
        }
        assert_eq!(state.get_status_banner().get_untracked(), expected_banner);
        let _: bool = state.toggle_screen_share();
        return;
    }
    let deadline: Instant = Instant::now() + Duration::from_secs(4);
    while Instant::now() < deadline && state.get_live_screen_frame().get_untracked().is_none() {
        let _: bool = state.poll_live_vision_capture();
        sleep(Duration::from_millis(25));
    }
    assert!(
        state.get_live_screen_frame().get_untracked().is_some(),
        "desktop async toggle_screen_share capture should deliver a real frame via poll_live_vision_capture"
    );

    let _: bool = state.get_live_screen_frame().set(None);
    state
        .get_engine()
        .clear_live_vision_frame(VisionCaptureSource::Screen);

    let atts: Vec<LlmMediaAttachment> = state.collect_active_live_vision_attachments(&[]);
    assert_eq!(atts.len(), 1);
    assert!(atts[0].is_image());
    assert_eq!(atts[0].get_filename(), "live-screen.jpg");
    assert!(state.get_live_screen_frame().get_untracked().is_some());
    let _: bool = state.toggle_screen_share();
}

#[test]
fn live_vision_bar_expands_bottom_spacer_without_occluding_latest_message() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let dir: PathBuf = make_app_temp_dir("vision-bottom-spacer-clear");
    seed_sample_workspace(&dir);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        800,
        1.0,
        dir,
        PermissionMode::AutoSafe,
    )
    .expect("headless app should mount");
    state.register_android_vision_capture_callback(|_: VisionCaptureSource, _: CameraFacing| {});

    settle_app_animations(&mut app);
    let find_a11y_rect: fn(&App, &str) -> Option<Rect> =
        |app_ref: &App, label: &str| -> Option<Rect> {
            app_ref.get_scene().with_read(
                |tree: &SceneTree| {
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if !node.get_alive() {
                            continue;
                        }
                        if node
                            .a11y_props_ref()
                            .is_some_and(|p: &A11yProps| p.get_label() == label)
                        {
                            let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                            return tree.node_screen_bounds(nid);
                        }
                    }
                    None
                },
                None,
            )
        };
    let spacer_before: Rect = find_a11y_rect(&app, CHAT_BOTTOM_SPACER_A11Y)
        .expect("bottom safe spacer should mount in chat panel");
    assert!(state.toggle_screen_share());
    settle_app_animations(&mut app);
    let spacer_after: Rect = find_a11y_rect(&app, CHAT_BOTTOM_SPACER_A11Y)
        .expect("bottom safe spacer should stay mounted with screen share active");
    let strip_rect: Rect = find_a11y_rect(&app, CHAT_VISION_STRIP_A11Y)
        .expect("live vision strip should mount when screen share is active");
    assert!(
        spacer_after.get_height() >= spacer_before.get_height() + 40.0,
        "bottom safe spacer must expand when live screen share bar mounts: before={}, after={}",
        spacer_before.get_height(),
        spacer_after.get_height(),
    );
    assert!(
        strip_rect.get_height() <= 64.0,
        "desktop single-row live screen share strip should stay sleek and compact, got {}px",
        strip_rect.get_height(),
    );
    let _: bool = state.toggle_screen_share();
}
