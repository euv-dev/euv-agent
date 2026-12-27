use super::*;

#[test]
fn agent_hot_swap_state_v1_binary_codec_and_envelope_roundtrip_and_error_guards() {
    let default_state: AgentHotSwapStateV1 = AgentHotSwapStateV1::default();
    assert_eq!(default_state.get_schema_version(), AGENT_HOT_SWAP_SCHEMA_V1);
    assert_eq!(default_state.get_active_route(), AGENT_GUEST_DEFAULT_ROUTE);
    assert_eq!(default_state.get_locale(), AGENT_GUEST_DEFAULT_LOCALE);
    assert!(!default_state.has_live_streams());

    assert_eq!(
        AgentHotSwapStateV1::mode_pref_to_u8(ThemeModePreference::Light),
        0
    );
    assert_eq!(
        AgentHotSwapStateV1::mode_pref_to_u8(ThemeModePreference::Dark),
        1
    );
    assert_eq!(
        AgentHotSwapStateV1::mode_pref_to_u8(ThemeModePreference::System),
        2
    );
    assert_eq!(
        AgentHotSwapStateV1::u8_to_mode_pref(0),
        Ok(ThemeModePreference::Light)
    );
    assert_eq!(
        AgentHotSwapStateV1::u8_to_mode_pref(1),
        Ok(ThemeModePreference::Dark)
    );
    assert_eq!(
        AgentHotSwapStateV1::u8_to_mode_pref(2),
        Ok(ThemeModePreference::System)
    );
    assert!(matches!(
        AgentHotSwapStateV1::u8_to_mode_pref(9),
        Err(GuestAbiError::InvalidTag { tag: 9, .. })
    ));

    let linear_idx: usize = AgentHotSwapStateV1::scheme_index(DesignScheme::Linear);
    assert_eq!(
        AgentHotSwapStateV1::scheme_from_index(linear_idx),
        DesignScheme::Linear
    );
    assert_eq!(
        AgentHotSwapStateV1::scheme_from_index(999),
        DesignScheme::default()
    );

    let mut state: AgentHotSwapStateV1 = AgentHotSwapStateV1::default();
    let _: &mut AgentHotSwapStateV1 = state
        .set_active_thread_id("thread-alpha-42".to_string())
        .set_active_route("core.swarm".to_string())
        .set_route_stack(vec!["core.chat".to_string(), "core.plugins".to_string()])
        .set_active_model_profile_id("gemini-2.5-pro".to_string())
        .set_composer_draft("继续执行热点重构与测试验证".to_string())
        .set_theme_scheme_idx(linear_idx)
        .set_theme_mode_pref(2)
        .set_locale("zh-CN".to_string())
        .set_active_llm_stream_id(7_001)
        .set_active_voice_call_stream_id(8_002);
    assert!(state.has_live_streams());
    assert_eq!(state.resolve_tokens(true).get_mode(), ThemeMode::Dark);
    assert_eq!(state.resolve_tokens(false).get_mode(), ThemeMode::Light);

    let mut light_state: AgentHotSwapStateV1 = state.clone();
    let _: &mut AgentHotSwapStateV1 = light_state.set_theme_mode_pref(0);
    assert_eq!(
        light_state.resolve_tokens(true).get_mode(),
        ThemeMode::Light
    );
    let mut dark_state: AgentHotSwapStateV1 = state.clone();
    let _: &mut AgentHotSwapStateV1 = dark_state.set_theme_mode_pref(1);
    assert_eq!(dark_state.resolve_tokens(false).get_mode(), ThemeMode::Dark);

    let encoded: Vec<u8> = state.encode_bytes();
    let decoded: AgentHotSwapStateV1 =
        AgentHotSwapStateV1::decode_bytes(&encoded).expect("decode valid state");
    assert_eq!(decoded, state);

    let envelope: GuestSwapEnvelope = state.to_swap_envelope("0.8.0");
    assert_eq!(envelope.get_schema_version(), AGENT_HOT_SWAP_SCHEMA_V1);
    assert_eq!(envelope.get_app_version(), "0.8.0");
    assert_eq!(
        envelope.get_active_streams(),
        &vec![
            GuestStreamHandle::new(7_001, "http".to_string(), String::new()),
            GuestStreamHandle::new(8_002, "audio".to_string(), String::new()),
        ]
    );
    let from_env: AgentHotSwapStateV1 =
        AgentHotSwapStateV1::from_swap_envelope(&envelope).expect("decode envelope");
    assert_eq!(from_env, state);

    let bad_env: GuestSwapEnvelope =
        GuestSwapEnvelope::new(99, "0.8.0".to_string(), encoded.clone(), Vec::new());
    assert_eq!(
        AgentHotSwapStateV1::from_swap_envelope(&bad_env),
        Err(GuestAbiError::UnsupportedVersion(99))
    );

    assert_eq!(
        AgentHotSwapStateV1::decode_bytes(&encoded[..2]),
        Err(GuestAbiError::UnexpectedEof)
    );
    let mut bad_magic: Vec<u8> = encoded.clone();
    bad_magic[0] = b'X';
    assert_eq!(
        AgentHotSwapStateV1::decode_bytes(&bad_magic),
        Err(GuestAbiError::InvalidMagic)
    );
    let mut bad_ver: Vec<u8> = encoded.clone();
    bad_ver[4..8].copy_from_slice(&2_u32.to_le_bytes());
    assert_eq!(
        AgentHotSwapStateV1::decode_bytes(&bad_ver),
        Err(GuestAbiError::UnsupportedVersion(2))
    );
    let mut oversized_str: Vec<u8> = Vec::new();
    oversized_str.extend_from_slice(&AGENT_HOT_SWAP_MAGIC);
    oversized_str.extend_from_slice(&AGENT_HOT_SWAP_SCHEMA_V1.to_le_bytes());
    oversized_str.extend_from_slice(&100_000_u32.to_le_bytes());
    assert!(matches!(
        AgentHotSwapStateV1::decode_bytes(&oversized_str),
        Err(GuestAbiError::LimitExceeded { .. })
    ));
    let mut invalid_utf8: Vec<u8> = Vec::new();
    invalid_utf8.extend_from_slice(&AGENT_HOT_SWAP_MAGIC);
    invalid_utf8.extend_from_slice(&AGENT_HOT_SWAP_SCHEMA_V1.to_le_bytes());
    invalid_utf8.extend_from_slice(&2_u32.to_le_bytes());
    invalid_utf8.extend_from_slice(&[0xff, 0xfe]);
    assert_eq!(
        AgentHotSwapStateV1::decode_bytes(&invalid_utf8),
        Err(GuestAbiError::InvalidUtf8)
    );
    let mut oversized_stack: Vec<u8> = Vec::new();
    oversized_stack.extend_from_slice(&AGENT_HOT_SWAP_MAGIC);
    oversized_stack.extend_from_slice(&AGENT_HOT_SWAP_SCHEMA_V1.to_le_bytes());
    oversized_stack.extend_from_slice(&0_u32.to_le_bytes());
    oversized_stack.extend_from_slice(&0_u32.to_le_bytes());
    oversized_stack.extend_from_slice(&99_u32.to_le_bytes());
    assert!(matches!(
        AgentHotSwapStateV1::decode_bytes(&oversized_stack),
        Err(GuestAbiError::LimitExceeded { .. })
    ));
    let mut trailing: Vec<u8> = encoded.clone();
    trailing.push(0xAA);
    assert_eq!(
        AgentHotSwapStateV1::decode_bytes(&trailing),
        Err(GuestAbiError::TrailingBytes(1))
    );
    let mut bad_pref: AgentHotSwapStateV1 = AgentHotSwapStateV1::default();
    let _: &mut AgentHotSwapStateV1 = bad_pref.set_theme_mode_pref(7);
    let bad_pref_bytes: Vec<u8> = bad_pref.encode_bytes();
    assert!(matches!(
        AgentHotSwapStateV1::decode_bytes(&bad_pref_bytes),
        Err(GuestAbiError::InvalidTag { tag: 7, .. })
    ));

    let mut deep_stack: AgentHotSwapStateV1 = AgentHotSwapStateV1::default();
    let many_routes: Vec<String> = (0..80_usize)
        .map(|idx: usize| format!("view.{idx}"))
        .collect();
    let _: &mut AgentHotSwapStateV1 = deep_stack.set_route_stack(many_routes);
    let clamped: AgentHotSwapStateV1 =
        AgentHotSwapStateV1::decode_bytes(&deep_stack.encode_bytes())
            .expect("clamped stack decode");
    assert_eq!(clamped.get_route_stack().len(), 64);
}

#[test]
fn agent_guest_app_lifecycle_navigation_stream_reattachment_rendering_and_swap() {
    let _ui_guard: MutexGuard<'_, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);

    let mut fallback_init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = fallback_init
        .set_viewport_width(0.0)
        .set_viewport_height(0.0)
        .set_scale_factor(0.0);
    let fallback_app: AgentGuestApp = AgentGuestApp::init(fallback_init);
    assert_eq!(fallback_app.get_viewport_width(), 320.0);
    assert_eq!(fallback_app.get_viewport_height(), 240.0);
    assert_eq!(fallback_app.get_scale_factor(), 1.0);
    assert!(!fallback_app.get_app_version().is_empty());
    drop(fallback_app);

    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let mut init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = init
        .set_viewport_width(1280.0)
        .set_viewport_height(800.0)
        .set_scale_factor(2.0)
        .set_dark_mode(true)
        .set_platform_name("macos".to_string())
        .set_locale("en".to_string())
        .set_app_version("0.8.0".to_string())
        .set_unix_time_ms(1_735_000_000_000);
    let mut app: AgentGuestApp = AgentGuestApp::init(init.clone());
    assert_eq!(app.get_app_version(), "0.8.0");
    assert_eq!(app.get_state().get_locale(), "en");
    assert!(app.get_dirty());

    let dirty_tick: GuestTickOutcome = app.tick(0.016, 1_735_000_001_000.0);
    assert_eq!(dirty_tick.get_flags(), GUEST_TICK_FLAG_NEEDS_RENDER);
    assert!(app.get_elapsed_secs() > 0.0);

    let mut dl: DisplayList = DisplayList::default();
    assert!(app.render(1280.0, 800.0, 2.0, &mut dl));
    assert!(dl.get_commands().len() > 20);
    let has_real_welcome: bool = dl.get_commands().iter().any(|cmd: &DrawCommand| {
        matches!(cmd, DrawCommand::TextRun { text, .. } if text.contains(CHAT_WELCOME_HEADLINE))
    });
    assert!(
        has_real_welcome,
        "Real mounted AgentGuestApp must render the live Chat welcome hero"
    );
    let has_static_stub: bool = dl.get_commands().iter().any(|cmd: &DrawCommand| {
        matches!(cmd, DrawCommand::TextRun { text, .. } if text == "Full-App Hot Update Active")
    });
    assert!(
        !has_static_stub,
        "AgentGuestApp must not render the deleted static card stub"
    );
    assert!(
        !dl.get_commands().iter().any(|cmd: &DrawCommand| matches!(
            cmd,
            DrawCommand::BoxShadow { shadow, .. } if shadow.get_blur_radius() > 0.0
        )),
        "AgentGuestApp must render with zero-blur crisp flat elevation"
    );

    let plugins_nav_rect: Rect = dl
        .get_commands()
        .iter()
        .find_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::TextRun { rect, text, .. }
                if text == PLG_PAGE_TITLE && rect.get_x() < 320.0 =>
            {
                Some(*rect)
            }
            _ => None,
        })
        .expect("real mounted AgentGuestApp desktop sidebar must render Plugins nav item");
    let nav_x: f32 = plugins_nav_rect.get_x() + plugins_nav_rect.get_width() * 0.5;
    let nav_y: f32 = plugins_nav_rect.get_y() + plugins_nav_rect.get_height() * 0.5;
    let win_id: WindowId = WindowId::new(1);
    app.handle_event(GuestHostEvent::Window(WindowEvent::PointerMove(
        win_id,
        PointerEvent::mouse(nav_x, nav_y),
    )));
    app.handle_event(GuestHostEvent::Window(WindowEvent::PointerDown(
        win_id,
        PointerEvent::mouse(nav_x, nav_y),
    )));
    app.handle_event(GuestHostEvent::Window(WindowEvent::PointerUp(
        win_id,
        PointerEvent::mouse(nav_x, nav_y),
    )));
    assert_eq!(app.get_state().get_active_route(), VIEW_ID_CORE_PLUGINS);
    assert_eq!(
        app.get_state().get_route_stack(),
        &vec![VIEW_ID_CORE_CHAT.to_string()]
    );
    assert!(app.render(1280.0, 800.0, 2.0, &mut dl));
    assert!(!dl.get_commands().is_empty());

    app.handle_event(GuestHostEvent::System(SystemEvent::BackPressed));
    assert_eq!(app.get_state().get_active_route(), VIEW_ID_CORE_CHAT);
    assert!(app.get_state().get_route_stack().is_empty());
    app.handle_event(GuestHostEvent::System(SystemEvent::BackPressed));
    assert_eq!(app.get_state().get_active_route(), VIEW_ID_CORE_CHAT);

    app.handle_event(GuestHostEvent::System(SystemEvent::ThemeChanged(
        ThemeMode::Light,
    )));
    assert!(!app.get_host_dark_mode());
    app.handle_event(GuestHostEvent::System(SystemEvent::LocaleChanged(
        "ja".to_string(),
    )));
    assert_eq!(app.get_state().get_locale(), "ja");
    app.handle_event(GuestHostEvent::System(SystemEvent::LocaleChanged(
        String::new(),
    )));
    assert_eq!(app.get_state().get_locale(), "ja");
    app.handle_event(GuestHostEvent::Window(WindowEvent::Resized(
        win_id, 1280, 800, 0.0,
    )));
    assert_eq!(app.get_scale_factor(), 1.0);
    app.handle_event(GuestHostEvent::System(SystemEvent::Resize {
        width: 1024.0,
        height: 768.0,
        scale_factor: 1.5,
    }));
    assert_eq!(app.get_viewport_width(), 1024.0);
    assert_eq!(app.get_scale_factor(), 1.5);
    app.handle_event(GuestHostEvent::System(SystemEvent::Resize {
        width: 1024.0,
        height: 768.0,
        scale_factor: -1.0,
    }));
    assert_eq!(app.get_scale_factor(), 1.0);
    app.handle_event(GuestHostEvent::Window(WindowEvent::RedrawRequested(win_id)));
    assert!(app.get_dirty());

    app.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_NAVIGATE.to_string(),
        payload: VIEW_ID_CORE_PLUGINS.as_bytes().to_vec(),
    });
    assert_eq!(app.get_state().get_active_route(), VIEW_ID_CORE_PLUGINS);
    app.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_NAVIGATE.to_string(),
        payload: VIEW_ID_CORE_PLUGINS.as_bytes().to_vec(),
    });
    for idx in 0..40_usize {
        app.handle_event(GuestHostEvent::Custom {
            channel: AGENT_GUEST_CHANNEL_NAVIGATE.to_string(),
            payload: format!("view.custom.{idx}").into_bytes(),
        });
    }
    assert_eq!(
        app.get_state().get_route_stack().len(),
        ROUTE_STACK_MAX_DEPTH
    );

    app.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_SELECT_THREAD.to_string(),
        payload: b"thread-live-9".to_vec(),
    });
    app.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_SET_DRAFT.to_string(),
        payload: b"Keep streaming without dropping tokens".to_vec(),
    });
    app.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_SET_MODEL.to_string(),
        payload: b"claude-sonnet".to_vec(),
    });
    app.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_LOCALE.to_string(),
        payload: b"fr".to_vec(),
    });
    app.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_TOGGLE_THEME.to_string(),
        payload: Vec::new(),
    });
    assert_eq!(app.get_state().get_theme_mode_pref(), 1);
    app.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_TOGGLE_THEME.to_string(),
        payload: Vec::new(),
    });
    assert_eq!(app.get_state().get_theme_mode_pref(), 0);

    let mut handles_payload: Vec<u8> = Vec::with_capacity(16);
    handles_payload.extend_from_slice(&7_001_u64.to_le_bytes());
    handles_payload.extend_from_slice(&8_002_u64.to_le_bytes());
    app.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_BIND_STREAMS.to_string(),
        payload: handles_payload,
    });
    assert_eq!(app.get_state().get_active_llm_stream_id(), 7_001);
    assert_eq!(app.get_state().get_active_voice_call_stream_id(), 8_002);

    let swap_env: GuestSwapEnvelope = app.snapshot_state();
    assert_eq!(swap_env.get_app_version(), "0.8.0");
    drop(app);
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let mut init_v2: GuestHostInit = init;
    let _: &mut GuestHostInit = init_v2.set_app_version("0.8.1".to_string());
    let mut swapped_app: AgentGuestApp = AgentGuestApp::init(init_v2);
    assert_eq!(swapped_app.get_app_version(), "0.8.1");
    swapped_app
        .restore_state(swap_env)
        .expect("restore swapped agent state");
    assert_eq!(
        swapped_app.get_state().get_active_thread_id(),
        "thread-live-9"
    );
    assert_eq!(
        swapped_app.get_state().get_active_model_profile_id(),
        "claude-sonnet"
    );
    assert_eq!(
        swapped_app.get_state().get_composer_draft(),
        "Keep streaming without dropping tokens"
    );
    assert_eq!(swapped_app.get_state().get_locale(), "fr");
    assert_eq!(swapped_app.get_state().get_theme_mode_pref(), 0);
    assert_eq!(swapped_app.get_state().get_active_llm_stream_id(), 7_001);
    assert_eq!(
        swapped_app.get_state().get_active_voice_call_stream_id(),
        8_002
    );

    swapped_app.handle_event(GuestHostEvent::HttpChunk {
        request_id: 7_001,
        status: 200,
        headers_json: "{}".to_string(),
        chunk: b"token-1".to_vec(),
        done: false,
    });
    assert_eq!(swapped_app.get_reattached_llm_chunks(), 1);
    assert_eq!(swapped_app.get_state().get_active_llm_stream_id(), 7_001);

    swapped_app.handle_event(GuestHostEvent::AudioEvent {
        handle: 8_002,
        kind: 1,
        position_ms: 420,
    });
    assert_eq!(swapped_app.get_reattached_voice_events(), 1);

    swapped_app.handle_event(GuestHostEvent::HttpChunk {
        request_id: 7_001,
        status: 200,
        headers_json: "{}".to_string(),
        chunk: b"token-final".to_vec(),
        done: true,
    });
    assert_eq!(swapped_app.get_reattached_llm_chunks(), 2);
    assert_eq!(swapped_app.get_state().get_active_llm_stream_id(), 0);

    let mut err_handles: Vec<u8> = Vec::with_capacity(16);
    err_handles.extend_from_slice(&7_002_u64.to_le_bytes());
    err_handles.extend_from_slice(&8_002_u64.to_le_bytes());
    swapped_app.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_BIND_STREAMS.to_string(),
        payload: err_handles,
    });
    swapped_app.handle_event(GuestHostEvent::HttpError {
        request_id: 7_002,
        message: "upstream closed".to_string(),
    });
    assert_eq!(swapped_app.get_state().get_active_llm_stream_id(), 0);

    swapped_app.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_NAVIGATE.to_string(),
        payload: VIEW_ID_CORE_CHAT.as_bytes().to_vec(),
    });
    assert!(swapped_app.render(0.0, 0.0, 0.0, &mut dl));
    assert!(swapped_app.render(390.0, 844.0, 2.0, &mut dl));
    assert!(!dl.get_commands().is_empty());
    assert!(!dl.get_commands().iter().any(|cmd: &DrawCommand| {
        matches!(cmd, DrawCommand::TextRun { text, .. } if text == "Full-App Hot Update Active")
    }));
    assert!(!dl.get_commands().iter().any(|cmd: &DrawCommand| matches!(
        cmd,
        DrawCommand::BoxShadow { shadow, .. } if shadow.get_blur_radius() > 0.0
    )));
    let _nan_tick: GuestTickOutcome = swapped_app.tick(f32::NAN, f64::NAN);
    ThemeTokens::set_reduced_motion(false);
}

#[test]
fn agent_guest_app_and_boot_platform_edge_branches_full_coverage() {
    ThemeTokens::set_reduced_motion(true);
    let platform_cases: [(&str, PlatformKind); 10] = [
        ("macos", PlatformKind::MacOs),
        ("windows", PlatformKind::Windows),
        ("linux", PlatformKind::Linux),
        ("android", PlatformKind::Android),
        ("ios", PlatformKind::Ios),
        ("ipados", PlatformKind::IpadOs),
        ("web", PlatformKind::Web),
        ("harmonyos", PlatformKind::HarmonyOs),
        ("wearable", PlatformKind::Wearable),
        ("unknown-os", PlatformKind::MacOs),
    ];
    for (raw_name, expected_kind) in platform_cases {
        assert_eq!(resolve_agent_guest_platform_kind(raw_name), expected_kind);
    }

    let mut nan_init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = nan_init
        .set_viewport_width(f32::NAN)
        .set_viewport_height(f32::NAN)
        .set_scale_factor(0.0)
        .set_locale("xx-CUSTOM".to_string())
        .set_app_version("".to_string())
        .set_platform_name("linux".to_string());
    let (mut boot_app, boot_state): (App, AgentClientState) =
        create_agent_guest_app(&nan_init).expect("create_agent_guest_app with NaN/empty fallback");
    assert!(!boot_state.get_active_thread_id().get_untracked().is_empty());
    let _boot_dl: usize = boot_app
        .render_guest_display_list(Size::new(640.0, 480.0), 1.0)
        .get_commands()
        .len();

    let mut guest: AgentGuestApp = AgentGuestApp::init(nan_init);
    let existing_thread_id: String = guest.get_state().get_active_thread_id().clone();
    let wid: WindowId = WindowId::new(1);
    guest.handle_event(GuestHostEvent::Window(WindowEvent::Resized(
        wid, 800, 600, 0.0,
    )));
    guest.handle_event(GuestHostEvent::Window(WindowEvent::Resized(
        wid, 800, 600, 2.0,
    )));
    guest.handle_event(GuestHostEvent::System(SystemEvent::Resize {
        width: 800.0,
        height: 600.0,
        scale_factor: f32::NAN,
    }));
    guest.handle_event(GuestHostEvent::System(SystemEvent::LocaleChanged(
        "".to_string(),
    )));
    guest.handle_event(GuestHostEvent::System(SystemEvent::LocaleChanged(
        "xx-UNKNOWN".to_string(),
    )));
    guest.handle_event(GuestHostEvent::HttpChunk {
        request_id: 99_999,
        status: 200,
        headers_json: String::new(),
        chunk: b"ignored".to_vec(),
        done: false,
    });
    guest.handle_event(GuestHostEvent::HttpError {
        request_id: 99_999,
        message: "ignored".to_string(),
    });
    guest.handle_event(GuestHostEvent::AudioEvent {
        handle: 99_999,
        kind: 1,
        position_ms: 0,
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_NAVIGATE.to_string(),
        payload: b"   ".to_vec(),
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_NAVIGATE.to_string(),
        payload: vec![0xff, 0xfe],
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_SELECT_THREAD.to_string(),
        payload: existing_thread_id.as_bytes().to_vec(),
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_SELECT_THREAD.to_string(),
        payload: vec![0xff, 0xfe],
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_SET_DRAFT.to_string(),
        payload: vec![0xff, 0xfe],
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_SET_MODEL.to_string(),
        payload: b"synthetic-model-id".to_vec(),
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_SET_MODEL.to_string(),
        payload: vec![0xff, 0xfe],
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_LOCALE.to_string(),
        payload: Vec::new(),
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_LOCALE.to_string(),
        payload: vec![0xff, 0xfe],
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_LOCALE.to_string(),
        payload: b"xx-CUSTOM".to_vec(),
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_TOGGLE_THEME.to_string(),
        payload: Vec::new(),
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_TOGGLE_THEME.to_string(),
        payload: Vec::new(),
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_BIND_STREAMS.to_string(),
        payload: vec![1, 2, 3],
    });
    let mut dl: DisplayList = DisplayList::default();
    assert!(guest.render(800.0, 600.0, 2.0, &mut dl));
    let _second_render: bool = guest.render(800.0, 600.0, 2.0, &mut dl);
    let snap_env: GuestSwapEnvelope = guest.snapshot_state();
    assert_eq!(guest.restore_state(snap_env.clone()), Ok(()));

    let mut unmounted: AgentGuestApp = AgentGuestApp::init(GuestHostInit::default());
    unmounted.app = None;
    unmounted.agent_state = None;
    let _: &mut AgentGuestApp = unmounted.set_app_version("".to_string());
    for idx in 0_usize..(AGENT_HOT_SWAP_MAX_ROUTE_STACK + 3) {
        let route_str: String = format!("route-{idx}");
        unmounted.handle_event(GuestHostEvent::Custom {
            channel: AGENT_GUEST_CHANNEL_NAVIGATE.to_string(),
            payload: route_str.as_bytes().to_vec(),
        });
    }
    let same_route: String = unmounted.get_state().get_active_route().clone();
    unmounted.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_NAVIGATE.to_string(),
        payload: same_route.as_bytes().to_vec(),
    });
    unmounted.handle_event(GuestHostEvent::System(SystemEvent::ThemeChanged(
        ThemeMode::Dark,
    )));
    unmounted.handle_event(GuestHostEvent::System(SystemEvent::LocaleChanged(
        "en-US".to_string(),
    )));
    unmounted.handle_event(GuestHostEvent::System(SystemEvent::BackPressed));
    let mut bind_ids: Vec<u8> = Vec::with_capacity(16);
    bind_ids.extend_from_slice(&42_u64.to_le_bytes());
    bind_ids.extend_from_slice(&43_u64.to_le_bytes());
    unmounted.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_BIND_STREAMS.to_string(),
        payload: bind_ids.clone(),
    });
    unmounted.handle_event(GuestHostEvent::HttpChunk {
        request_id: 42,
        status: 200,
        headers_json: String::new(),
        chunk: b"c".to_vec(),
        done: true,
    });
    unmounted.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_BIND_STREAMS.to_string(),
        payload: bind_ids,
    });
    unmounted.handle_event(GuestHostEvent::HttpError {
        request_id: 42,
        message: "err".to_string(),
    });
    unmounted.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_SELECT_THREAD.to_string(),
        payload: b"t-unmounted".to_vec(),
    });
    unmounted.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_SET_DRAFT.to_string(),
        payload: b"draft".to_vec(),
    });
    unmounted.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_SET_MODEL.to_string(),
        payload: b"m-unmounted".to_vec(),
    });
    unmounted.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_LOCALE.to_string(),
        payload: b"zh-CN".to_vec(),
    });
    unmounted.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_TOGGLE_THEME.to_string(),
        payload: Vec::new(),
    });
    let mut empty_dl: DisplayList = DisplayList::default();
    assert!(unmounted.render(400.0, 300.0, 1.0, &mut empty_dl));
    assert!(!unmounted.render(400.0, 300.0, 1.0, &mut empty_dl));
    let unmounted_env: GuestSwapEnvelope = unmounted.snapshot_state();
    assert_eq!(unmounted.restore_state(unmounted_env), Ok(()));
    ThemeTokens::set_reduced_motion(false);
}

#[test]
fn guest_updater_sync_channel_propagates_live_progress_to_agent_state() {
    let mut init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = init
        .set_viewport_width(960.0)
        .set_viewport_height(640.0)
        .set_scale_factor(1.0);
    let mut guest: AgentGuestApp = AgentGuestApp::init(init);
    let mut snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = snap
        .set_current_version("0.10.0".to_string())
        .set_phase(ReleaseUpdatePhase::Downloading)
        .set_asset_name("euv-agent-web-wasm.tar.gz".to_string())
        .set_downloaded_bytes(512_000)
        .set_total_bytes(1_024_000);
    let sync_state: GuestUpdaterSyncState =
        GuestUpdaterSyncState::new(snap.clone(), HotUpdateLiveStatus::default());
    let payload: Vec<u8> = sync_state.encode_json().expect("encode guest updater sync");
    let _: &mut AgentGuestApp = guest.set_dirty(false);
    guest.handle_event(GuestHostEvent::Custom {
        channel: GUEST_CHANNEL_UPDATER_SYNC.to_string(),
        payload,
    });
    assert!(guest.get_dirty());
    let st: &AgentClientState = guest.agent_state.as_ref().expect("mounted agent state");
    let synced: ReleaseUpdateSnapshot = st.get_release_update_snapshot().get_untracked();
    assert_eq!(synced.get_phase(), ReleaseUpdatePhase::Downloading);
    assert_eq!(synced.get_downloaded_bytes(), 512_000);
    assert_eq!(synced.get_total_bytes(), 1_024_000);
    assert_eq!(
        synced.get_asset_name().as_str(),
        "euv-agent-web-wasm.tar.gz"
    );
    let rebuilt: GuestUpdaterSyncState = st.build_guest_updater_sync_state();
    assert_eq!(
        rebuilt.get_release_snapshot().get_downloaded_bytes(),
        512_000
    );
    assert_eq!(rebuilt.get_release_snapshot().get_total_bytes(), 1_024_000);
}

#[test]
fn guest_mobile_custom_event_channels_dispatch_attachments_qr_workspace_and_vision() {
    let _ui_guard: MutexGuard<'_, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("guest-mobile-channels");
    seed_sample_workspace(&ws);
    let attach_file: PathBuf = ws.join("sample.txt");
    fs::write(&attach_file, "guest attachment body").unwrap();
    let mut init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = init
        .set_viewport_width(960.0)
        .set_viewport_height(640.0)
        .set_scale_factor(1.0);
    let mut guest: AgentGuestApp = AgentGuestApp::init(init);
    let _: &mut AgentGuestApp = guest.set_dirty(false);
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_MOBILE_ATTACHMENT_PICKED.to_string(),
        payload: attach_file.to_string_lossy().as_bytes().to_vec(),
    });
    assert!(guest.get_dirty());
    let st: &AgentClientState = guest.agent_state.as_ref().expect("mounted agent state");
    assert_eq!(st.get_pending_attachments().get_untracked().len(), 1);
    let _: &mut AgentGuestApp = guest.set_dirty(false);
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_MOBILE_WORKSPACE_PICKED.to_string(),
        payload: ws.to_string_lossy().as_bytes().to_vec(),
    });
    assert!(guest.get_dirty());
    let _: &mut AgentGuestApp = guest.set_dirty(false);
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_MOBILE_QR_SCANNED.to_string(),
        payload: b"not-a-valid-qr".to_vec(),
    });
    assert!(guest.get_dirty());
    let _: &mut AgentGuestApp = guest.set_dirty(false);
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_MOBILE_VISION_FRAME.to_string(),
        payload: b"camera\nfront\ninvalid-b64".to_vec(),
    });
    assert!(guest.get_dirty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn guest_app_syncs_clear_color_from_restored_and_live_theme_changes() {
    let _ui_guard: MutexGuard<'_, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let mut init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = init
        .set_viewport_width(640.0)
        .set_viewport_height(480.0)
        .set_scale_factor(1.0);
    let mut guest: AgentGuestApp = AgentGuestApp::init(init);
    let mut dark_state: AgentHotSwapStateV1 = AgentHotSwapStateV1::default();
    let linear_idx: usize = AgentHotSwapStateV1::scheme_index(DesignScheme::Linear);
    let _: &mut AgentHotSwapStateV1 = dark_state
        .set_theme_scheme_idx(linear_idx)
        .set_theme_mode_pref(AgentHotSwapStateV1::mode_pref_to_u8(
            ThemeModePreference::Dark,
        ));
    let expected_dark_bg: Color = ThemeTokens::resolve(DesignScheme::Linear, ThemeMode::Dark)
        .get_palette()
        .get_background();
    let env: GuestSwapEnvelope = dark_state.to_swap_envelope(env!("CARGO_PKG_VERSION"));
    assert_eq!(guest.restore_state(env), Ok(()));
    let mut dl: DisplayList = DisplayList::default();
    assert!(guest.render(640.0, 480.0, 1.0, &mut dl));
    assert_eq!(
        dl.get_commands().first(),
        Some(&DrawCommand::Clear(expected_dark_bg))
    );
    guest.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_TOGGLE_THEME.to_string(),
        payload: Vec::new(),
    });
    let expected_light_bg: Color = ThemeTokens::resolve(DesignScheme::Linear, ThemeMode::Light)
        .get_palette()
        .get_background();
    assert!(guest.render(640.0, 480.0, 1.0, &mut dl));
    assert_eq!(
        dl.get_commands().first(),
        Some(&DrawCommand::Clear(expected_light_bg))
    );
    assert_eq!(resolve_agent_app_mode(true), AppMode::Headless);
    assert_eq!(resolve_agent_app_mode(false), AppMode::Windowed);
    let mut unmounted: AgentGuestApp = guest;
    unmounted.app = None;
    unmounted.agent_state = None;
    let unmounted_env: GuestSwapEnvelope = dark_state.to_swap_envelope(env!("CARGO_PKG_VERSION"));
    assert_eq!(unmounted.restore_state(unmounted_env), Ok(()));
    assert!(unmounted.render(640.0, 480.0, 1.0, &mut dl));
}

#[test]
fn agent_hot_swap_state_v1_preserves_scroll_overlay_focus_and_decodes_legacy_payloads() {
    let _ui_guard: MutexGuard<'_, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let mut snap: AgentHotSwapStateV1 = AgentHotSwapStateV1::default();
    let _: &mut AgentHotSwapStateV1 = snap
        .set_active_thread_id("thread-continuity-1".to_string())
        .set_active_route(VIEW_ID_CORE_CHAT.to_string())
        .set_chat_scroll_offset(428.5)
        .set_active_overlay(OVERLAY_KEY_SETTINGS_MODAL.to_string())
        .set_focused_target(HOT_SWAP_FOCUS_COMPOSER.to_string());
    let encoded: Vec<u8> = snap.encode_bytes();
    let decoded: AgentHotSwapStateV1 =
        AgentHotSwapStateV1::decode_bytes(&encoded).expect("decode v1 with continuity fields");
    assert_eq!(decoded.get_chat_scroll_offset(), 428.5);
    assert_eq!(decoded.get_active_overlay(), OVERLAY_KEY_SETTINGS_MODAL);
    assert_eq!(decoded.get_focused_target(), HOT_SWAP_FOCUS_COMPOSER);
    assert_eq!(decoded, snap);
    let json_val: Value = snap.to_json_value();
    let from_json: AgentHotSwapStateV1 = AgentHotSwapStateV1::from_json_value(&json_val);
    assert_eq!(from_json, snap);
    let legacy_json: Value = json!({
        "schema_version": 1,
        "active_thread_id": "legacy-thread",
        "active_route": "core.chat",
        "route_stack": [],
        "active_model_profile_id": "gpt-4.1",
        "composer_draft": "legacy draft",
        "theme_scheme_idx": 0,
        "theme_mode_pref": 2,
        "locale": "en",
        "active_llm_stream_id": 0,
        "active_voice_call_stream_id": 0
    });
    let from_legacy_json: AgentHotSwapStateV1 = AgentHotSwapStateV1::from_json_value(&legacy_json);
    assert_eq!(from_legacy_json.get_active_thread_id(), "legacy-thread");
    assert_eq!(from_legacy_json.get_chat_scroll_offset(), 0.0);
    assert!(from_legacy_json.get_active_overlay().is_empty());
    assert!(from_legacy_json.get_focused_target().is_empty());
    let suffix_len: usize =
        4 + 4 + OVERLAY_KEY_SETTINGS_MODAL.len() + 4 + HOT_SWAP_FOCUS_COMPOSER.len();
    let legacy_bin: &[u8] = &encoded[..encoded.len() - suffix_len];
    let decoded_legacy_bin: AgentHotSwapStateV1 =
        AgentHotSwapStateV1::decode_bytes(legacy_bin).expect("decode legacy v1 binary payload");
    assert_eq!(
        decoded_legacy_bin.get_active_thread_id(),
        "thread-continuity-1"
    );
    assert_eq!(decoded_legacy_bin.get_chat_scroll_offset(), 0.0);
    assert!(decoded_legacy_bin.get_active_overlay().is_empty());
    assert!(decoded_legacy_bin.get_focused_target().is_empty());
    let mut init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = init
        .set_viewport_width(1024.0)
        .set_viewport_height(720.0)
        .set_scale_factor(1.0)
        .set_locale("en".to_string())
        .set_app_version("0.10.7".to_string());
    let guest_v1: AgentGuestApp = AgentGuestApp::init(init.clone());
    if let Some(st) = guest_v1.agent_state.as_ref() {
        st.handle_chat_scroll(312.25, 24.0, false, false);
        st.push_overlay(OverlayLayer::SettingsModal);
        st.request_composer_focus();
    }
    let env: GuestSwapEnvelope = guest_v1.snapshot_state();
    drop(guest_v1);
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let mut guest_v2: AgentGuestApp = AgentGuestApp::init(init);
    assert_eq!(guest_v2.restore_state(env), Ok(()));
    assert_eq!(guest_v2.get_state().get_chat_scroll_offset(), 312.25);
    assert_eq!(
        guest_v2.get_state().get_active_overlay(),
        OVERLAY_KEY_SETTINGS_MODAL
    );
    assert_eq!(
        guest_v2.get_state().get_focused_target(),
        HOT_SWAP_FOCUS_COMPOSER
    );
    let restored_st: &AgentClientState =
        guest_v2.agent_state.as_ref().expect("mounted agent state");
    assert_eq!(restored_st.get_chat_scroll_offset().get_untracked(), 312.25);
    assert!(restored_st.get_settings_modal_open().get_untracked());
    assert_eq!(
        restored_st.get_focused_target().get_untracked(),
        HOT_SWAP_FOCUS_COMPOSER
    );
    assert!(restored_st.get_composer_focus_nonce().get_untracked() >= 1);
    let _: bool = restored_st
        .get_pending_chat_scroll_restore()
        .set(Some(f32::NAN));
    let _: bool = restored_st
        .get_pending_chat_scroll_restore()
        .set(Some(128.0));
    let _: bool = restored_st.get_pending_chat_scroll_restore().set(Some(0.0));
    ThemeTokens::set_reduced_motion(false);
}

#[test]
fn overlay_layer_wire_key_round_trips_all_variants_and_rejects_unknown() {
    let variants: [OverlayLayer; 10] = [
        OverlayLayer::TabletHistoryDrawer,
        OverlayLayer::MobileFilesDrawer,
        OverlayLayer::SettingsModal,
        OverlayLayer::CodeViewer,
        OverlayLayer::CommandPalette,
        OverlayLayer::VoiceCallOverlay,
        OverlayLayer::ExportModal,
        OverlayLayer::AttachModal,
        OverlayLayer::TopologyFullscreenModal,
        OverlayLayer::ChartFullscreenModal,
    ];
    for layer in variants {
        let key: &'static str = layer.as_wire_key();
        assert!(!key.is_empty());
        assert_eq!(OverlayLayer::from_wire_key(key), Some(layer));
        let padded: String = format!("  {key}\n");
        assert_eq!(OverlayLayer::from_wire_key(&padded), Some(layer));
    }
    assert_eq!(OverlayLayer::from_wire_key(""), None);
    assert_eq!(OverlayLayer::from_wire_key("unknown_overlay"), None);
}
