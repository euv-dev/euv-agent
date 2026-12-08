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
    let (mut app, state): (App, AgentClientState) = create_agent_app_with_viewport(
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
    let jpeg_bytes: Vec<u8> = encode_jpeg_rgba(64, 48, &rgba, 80).expect("jpeg encode should work");
    let b64_jpeg: String = encode_base64_standard(&jpeg_bytes);
    assert!(on_mobile_vision_frame_captured(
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
    let png_bytes: Vec<u8> = encode_png_rgba(48, 32, &sample_rgba_buffer(48, 32, 22, 190, 96))
        .expect("png encode should work");
    let b64_png: String = encode_base64_standard(&png_bytes);
    assert!(on_mobile_vision_frame_captured(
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
        let (mut app, state): (App, AgentClientState) = create_agent_app_with_viewport(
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
        assert!(before_labels.iter().any(|s: &String| s == "Camera"));
        assert!(before_labels.iter().any(|s: &String| s == "Screen Share"));
        assert!(
            !before_labels
                .iter()
                .any(|s: &String| s == CHAT_VISION_STRIP_A11Y)
        );

        assert!(state.toggle_camera());
        let cam_jpeg: Vec<u8> =
            encode_jpeg_rgba(64, 48, &sample_rgba_buffer(64, 48, 80, 120, 200), 80)
                .expect("cam jpeg");
        assert!(on_mobile_vision_frame_captured(
            &state,
            "camera",
            "front",
            &encode_base64_standard(&cam_jpeg)
        ));
        assert!(state.toggle_screen_share());
        let scr_png: Vec<u8> =
            encode_png_rgba(64, 48, &sample_rgba_buffer(64, 48, 40, 180, 120)).expect("scr png");
        assert!(on_mobile_vision_frame_captured(
            &state,
            "screen",
            "",
            &encode_base64_standard(&scr_png)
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
