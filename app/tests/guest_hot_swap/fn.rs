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

#[test]
fn guest_updater_sync_applies_live_cli_hot_update_status_and_preserves_mobile_route_panes() {
    let _ui_guard: MutexGuard<'_, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let mut init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = init
        .set_viewport_width(412.0)
        .set_viewport_height(892.0)
        .set_scale_factor(2.0)
        .set_platform_name("android".to_string());
    let mut guest: AgentGuestApp = AgentGuestApp::init(init.clone());
    let mut hot_status: HotUpdateLiveStatus = HotUpdateLiveStatus::default();
    let _: &mut HotUpdateLiveStatus = hot_status
        .set_connected(true)
        .set_sse_live(true)
        .set_server_url("http://127.0.0.1:8788".to_string())
        .set_active_release_seq(3);
    let sync_state: GuestUpdaterSyncState =
        GuestUpdaterSyncState::new(ReleaseUpdateSnapshot::default(), hot_status);
    let payload: Vec<u8> = sync_state.encode_json().expect("encode sync state");
    guest.handle_event(GuestHostEvent::Custom {
        channel: GUEST_CHANNEL_UPDATER_SYNC.to_string(),
        payload,
    });
    let st: &AgentClientState = guest.agent_state.as_ref().expect("mounted agent state");
    let guest_hot_ui: String = st.get_hot_update_status().get_untracked();
    assert!(
        guest_hot_ui.contains("r3") || guest_hot_ui.contains("127.0.0.1:8788"),
        "GUEST_CHANNEL_UPDATER_SYNC must apply hot_update_status into guest state, got: {guest_hot_ui}"
    );
    let custom_routes: Vec<RouteEntry> = vec![
        RouteEntry::new(
            VIEW_ID_CORE_CHAT.to_string(),
            MobileWorkspacePane::History,
            VIEW_ID_CORE_CHAT.to_string(),
        ),
        RouteEntry::new(
            VIEW_ID_CORE_CHAT.to_string(),
            MobileWorkspacePane::Tools,
            VIEW_ID_CORE_CHAT.to_string(),
        ),
    ];
    let _: bool = st.get_route_stack().set(custom_routes);
    let _: bool = st.get_mobile_pane().set(MobileWorkspacePane::Tools);
    let env: GuestSwapEnvelope = guest.snapshot_state();
    drop(guest);
    ReactiveRuntime::reset();
    let mut guest2: AgentGuestApp = AgentGuestApp::init(init);
    assert_eq!(guest2.restore_state(env), Ok(()));
    let st2: &AgentClientState = guest2.agent_state.as_ref().expect("mounted agent state");
    let restored_stack: Vec<RouteEntry> = st2.get_route_stack().get_untracked();
    assert_eq!(restored_stack.len(), 2);
    assert_eq!(
        restored_stack[0].get_mobile_pane(),
        MobileWorkspacePane::History
    );
    assert_eq!(
        restored_stack[1].get_mobile_pane(),
        MobileWorkspacePane::Tools
    );
    assert_eq!(
        st2.get_mobile_pane().get_untracked(),
        MobileWorkspacePane::Tools
    );
}

#[test]
fn guest_storage_kv_roundtrips_bundle_secrets_and_threads() {
    let kv: KeyValueStore = KeyValueStore::in_memory("euv_agent");
    let mut bundle: ClientConfigBundle = ClientConfigBundle::default();
    let mut models: ModelConfigStore = ModelConfigStore::default();
    let mut prof: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = prof
        .set_id("guest-openai".to_string())
        .set_name("Guest OpenAI".to_string())
        .set_base_url("https://api.example.invalid/v1".to_string())
        .set_api_key("sk-guest-secret-token-99".to_string())
        .set_model_id("gpt-5".to_string());
    let _: Result<(), String> = models.upsert_profile(prof, true);
    let _: &mut ClientConfigBundle = bundle.set_models(models);
    let (redacted, vault): (ClientConfigBundle, SecretVaultStore) =
        AgentClientState::save_guest_bundle_to_store(&kv, &bundle).expect("save guest bundle");
    let stored_key_ref: String = redacted
        .get_models()
        .active_profile()
        .expect("active profile")
        .get_api_key()
        .clone();
    assert!(stored_key_ref.starts_with("{secret:"));
    assert!(!vault.get_secrets().is_empty());
    let resolved: String = AgentClientState::resolve_guest_secret_from_store(&kv, &stored_key_ref);
    assert_eq!(resolved, "sk-guest-secret-token-99");
    let (reloaded, _): (ClientConfigBundle, SecretVaultStore) =
        AgentClientState::load_guest_bundle_from_store(&kv);
    assert_eq!(
        reloaded
            .get_models()
            .active_profile()
            .expect("reloaded profile")
            .get_model_id(),
        "gpt-5"
    );
    let mut thread: AgentConversationThread = AgentConversationThread::default();
    let _: &mut AgentConversationThread = thread
        .set_id("thread-guest-1".to_string())
        .set_title("Guest Chat".to_string())
        .set_messages(vec![ChatMessageData::new(
            "turn-1".to_string(),
            ChatRole::User,
            "You".to_string(),
            "10:00".to_string(),
            "Hello from guest WASM".to_string(),
        )]);
    let threads_bundle: PersistedThreadsBundle = PersistedThreadsBundle::new(
        THREADS_BUNDLE_VERSION,
        "thread-guest-1".to_string(),
        vec![thread],
    );
    AgentClientState::save_guest_threads_to_store(&kv, &threads_bundle)
        .expect("save guest threads");
    let restored_threads: PersistedThreadsBundle =
        AgentClientState::load_guest_threads_from_store(&kv).expect("load guest threads");
    assert_eq!(restored_threads.get_active_thread_id(), "thread-guest-1");
    assert_eq!(restored_threads.get_threads().len(), 1);
    assert_eq!(
        restored_threads.get_threads()[0].get_messages()[0].get_content(),
        "Hello from guest WASM"
    );
}

#[test]
fn guest_http_bridge_streams_llm_sse_chunks_handles_errors_and_model_probes() {
    let _ui_guard: MutexGuard<'_, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let mut init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = init
        .set_viewport_width(1024.0)
        .set_viewport_height(720.0)
        .set_scale_factor(1.0);
    let mut guest: AgentGuestApp = AgentGuestApp::init(init);
    let mut openai_prof: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = openai_prof
        .set_id("oa-1".to_string())
        .set_name("OpenAI".to_string())
        .set_wire_api(ProviderWireApi::OpenAiChat)
        .set_base_url("https://api.openai.com/v1".to_string())
        .set_api_key("sk-test".to_string())
        .set_model_id("gpt-5".to_string());
    let (oa_url, oa_req_bytes): (String, Vec<u8>) = AgentClientState::build_guest_llm_http_request(
        &openai_prof,
        "sk-test",
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "ping".to_string(),
        )],
        &[],
    )
    .expect("build openai guest http request");
    assert!(oa_url.contains("/chat/completions"));
    let oa_json: Value = from_str(from_utf8(&oa_req_bytes).unwrap()).unwrap();
    assert_eq!(oa_json.get("method").and_then(Value::as_str), Some("POST"));
    assert!(
        oa_json
            .get("body")
            .and_then(Value::as_str)
            .unwrap()
            .contains("gpt-5")
    );
    let mut anthropic_prof: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = anthropic_prof
        .set_id("ant-1".to_string())
        .set_name("Anthropic".to_string())
        .set_wire_api(ProviderWireApi::AnthropicMessages)
        .set_base_url("https://api.anthropic.com".to_string())
        .set_api_key("sk-ant".to_string())
        .set_model_id("claude-4".to_string());
    let (ant_url, _): (String, Vec<u8>) = AgentClientState::build_guest_llm_http_request(
        &anthropic_prof,
        "sk-ant",
        &[LlmChatMessage::new(
            LlmMessageRole::User,
            "hello".to_string(),
        )],
        &[],
    )
    .expect("build anthropic guest http request");
    assert!(ant_url.contains("/messages"));
    let (models_url, models_req_bytes): (String, Vec<u8>) =
        AgentClientState::build_guest_models_http_request(&openai_prof)
            .expect("build models guest request");
    assert!(models_url.contains("/models"));
    let models_json: Value = from_str(from_utf8(&models_req_bytes).unwrap()).unwrap();
    assert_eq!(
        models_json.get("method").and_then(Value::as_str),
        Some("GET")
    );
    let active_tid: String = {
        let st: &AgentClientState = guest.agent_state.as_ref().expect("mounted agent state");
        let tid: String = st.get_active_thread_id().get_untracked();
        st.register_guest_llm_stream(42, &tid, &openai_prof, oa_url.clone());
        assert!(st.get_composer_streaming().get_untracked());
        assert_eq!(st.get_active_llm_stream_handle().get_untracked(), 42);
        tid
    };
    let chunk1: &[u8] = b"data: {\"choices\":[{\"delta\":{\"content\":\"Hello \"}}]}\n\n";
    let chunk2: &[u8] =
        b"data: {\"choices\":[{\"delta\":{\"content\":\"Guest!\"}}]}\n\ndata: [DONE]\n\n";
    guest.handle_event(GuestHostEvent::HttpChunk {
        request_id: 42,
        status: 200,
        headers_json: String::new(),
        chunk: chunk1.to_vec(),
        done: false,
    });
    {
        let st: &AgentClientState = guest.agent_state.as_ref().expect("mounted agent state");
        assert_eq!(st.get_streaming_msg_content().get_untracked(), "Hello ");
    }
    guest.handle_event(GuestHostEvent::HttpChunk {
        request_id: 42,
        status: 200,
        headers_json: String::new(),
        chunk: chunk2.to_vec(),
        done: true,
    });
    {
        let st: &AgentClientState = guest.agent_state.as_ref().expect("mounted agent state");
        assert!(!st.get_composer_streaming().get_untracked());
        assert_eq!(st.get_active_llm_stream_handle().get_untracked(), 0);
        let msgs: Vec<ChatMessageData> = st.get_chat_messages().get_untracked();
        assert_eq!(
            msgs.last()
                .map(|m: &ChatMessageData| m.get_content().as_str()),
            Some("Hello Guest!")
        );
        st.register_guest_llm_stream(43, &active_tid, &openai_prof, oa_url);
    }
    guest.handle_event(GuestHostEvent::HttpError {
        request_id: 43,
        message: "upstream connection reset".to_string(),
    });
    {
        let st: &AgentClientState = guest.agent_state.as_ref().expect("mounted agent state");
        assert!(!st.get_composer_streaming().get_untracked());
        let msgs: Vec<ChatMessageData> = st.get_chat_messages().get_untracked();
        assert_eq!(
            msgs.last()
                .map(|m: &ChatMessageData| m.get_content().as_str()),
            Some("upstream connection reset")
        );
        st.register_guest_http_probe(77, true, &openai_prof, models_url);
    }
    guest.handle_event(GuestHostEvent::HttpChunk {
        request_id: 77,
        status: 200,
        headers_json: String::new(),
        chunk: br#"{"data":[{"id":"gpt-5"},{"id":"gpt-5-mini"}]}"#.to_vec(),
        done: true,
    });
    {
        let st: &AgentClientState = guest.agent_state.as_ref().expect("mounted agent state");
        let discovered: Vec<String> = st.get_model_discovered_list().get_untracked();
        assert!(discovered.contains(&"gpt-5".to_string()));
        assert!(discovered.contains(&"gpt-5-mini".to_string()));
        assert!(
            st.get_model_status_notice()
                .get_untracked()
                .contains("OpenAI")
        );
    }
}

#[test]
fn hot_swap_state_v1_preserves_workspace_messages_attachments_and_sync_identity() {
    let _ui_guard: MutexGuard<'_, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("guest-rich-hotswap-ws");
    seed_sample_workspace(&ws);
    let att_file: PathBuf = ws.join("notes.txt");
    fs::write(&att_file, "guest attachment notes").unwrap();
    let mut init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = init
        .set_viewport_width(960.0)
        .set_viewport_height(640.0)
        .set_scale_factor(1.0);
    let guest_v1: AgentGuestApp = AgentGuestApp::init(init.clone());
    let env: GuestSwapEnvelope = {
        let st: &AgentClientState = guest_v1.agent_state.as_ref().expect("mounted agent state");
        st.get_engine().set_workspace_root(ws.clone());
        let tid: String = st.get_active_thread_id().get_untracked();
        let _: String = st.append_message_to_thread_returning_id(
            &tid,
            ChatRole::User,
            "You",
            ("Preserve this turn".to_string(), String::new()),
            Vec::new(),
            None,
        );
        let _: LlmMediaAttachment = st
            .attach_file_from_path(&att_file.to_string_lossy())
            .expect("attach file");
        let mut snap: ReleaseUpdateSnapshot = st.get_release_update_snapshot().get_untracked();
        let _: &mut ReleaseUpdateSnapshot = snap.set_active_sha256("sha-guest-v1".to_string());
        let _: bool = st.get_release_update_snapshot().set(snap);
        assert_eq!(st.active_guest_sync_identity(), "sha-guest-v1");
        guest_v1.snapshot_state()
    };
    let decoded: AgentHotSwapStateV1 =
        AgentHotSwapStateV1::from_swap_envelope(&env).expect("decode rich envelope");
    assert_eq!(
        decoded.get_workspace_root(),
        &ws.to_string_lossy().into_owned()
    );
    assert!(!decoded.get_active_thread_messages().is_empty());
    assert_eq!(
        decoded.get_pending_attachment_paths(),
        &vec!["notes.txt".to_string()]
    );
    let json_val: Value = decoded.to_json_value();
    assert_eq!(AgentHotSwapStateV1::from_json_value(&json_val), decoded);
    drop(guest_v1);
    ReactiveRuntime::reset();
    let mut guest_v2: AgentGuestApp = AgentGuestApp::init(init);
    assert_eq!(guest_v2.restore_state(env), Ok(()));
    let st2: &AgentClientState = guest_v2.agent_state.as_ref().expect("mounted agent state");
    assert_eq!(st2.get_engine().workspace_root(), ws);
    assert!(
        st2.get_chat_messages()
            .get_untracked()
            .iter()
            .any(|m: &ChatMessageData| m.get_content() == "Preserve this turn")
    );
    assert_eq!(st2.get_pending_attachments().get_untracked().len(), 1);
    let _: io::Result<()> = fs::remove_dir_all(&ws);
}

#[test]
fn real_compiled_agent_guest_wasm_wasmi_hotswap_e2e_when_env_provided() {
    let Ok(wasm_path) = env::var("EUV_AGENT_E2E_GUEST_WASM") else {
        return;
    };
    let wasm_bytes: Vec<u8> = fs::read(&wasm_path).expect("read compiled agent guest wasm");
    assert!(wasm_bytes.starts_with(b"\0asm"));
    let _ui_guard: MutexGuard<'_, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let home: PathBuf = make_app_temp_dir("real-agent-wasmi-hotswap-home");
    let ws: PathBuf = make_app_temp_dir("real-agent-wasmi-hotswap-ws");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone()))
            .expect("create host agent app");
    assert!(!app.is_guest_hot_swap_active());
    let _: Result<FrameStats, PlatformError> = app.step_game_frame(0.016);
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = state.get_guest_hot_swap().clone();
    {
        mgr_rc
            .borrow_mut()
            .stage_wasm_bytes_async(wasm_bytes.clone(), "99.10.11".to_string(), None, None)
            .expect("stage real compiled agent guest wasm v1");
    }
    let deadline: Instant = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline && !app.is_guest_hot_swap_active() {
        let _: bool = state.poll_release_updater();
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(0.016);
        if !app.is_guest_hot_swap_active() {
            sleep(Duration::from_millis(20));
        }
    }
    assert!(
        app.is_guest_hot_swap_active(),
        "real compiled agent guest wasm v1 failed to activate inside wasmi"
    );
    let v1_sha: String = mgr_rc.borrow().active_sha256().to_string();
    assert!(!v1_sha.is_empty());
    let sync_state: GuestUpdaterSyncState = state.build_guest_updater_sync_state();
    assert!(app.push_guest_updater_sync(&sync_state));
    let stats_v1: FrameStats = app
        .step_game_frame(0.016)
        .expect("step real guest v1 frame");
    assert!(stats_v1.get_draw_batches() > 0 || stats_v1.get_frame_index() > 0);
    let mut wasm_v2: Vec<u8> = wasm_bytes;
    let payload: &[u8] = b"\x0feuv.e2e.v2.testv2";
    wasm_v2.push(0);
    wasm_v2.push(payload.len() as u8);
    wasm_v2.extend_from_slice(payload);
    {
        mgr_rc
            .borrow_mut()
            .stage_wasm_bytes_async(wasm_v2, "99.10.12".to_string(), None, None)
            .expect("stage real compiled agent guest wasm v2");
    }
    let v2_deadline: Instant = Instant::now() + Duration::from_secs(60);
    let mut swapped_to_v2: bool = false;
    while Instant::now() < v2_deadline {
        let _: bool = state.poll_release_updater();
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(0.016);
        let cur_sha: String = mgr_rc.borrow().active_sha256().to_string();
        if !cur_sha.is_empty() && cur_sha != v1_sha {
            swapped_to_v2 = true;
            break;
        }
        sleep(Duration::from_millis(20));
    }
    assert!(
        swapped_to_v2,
        "real compiled agent guest wasm failed to hot-swap v1 -> v2"
    );
    state.rollback_release_app_wasm();
    let _: bool = state.poll_release_updater();
    let _: Result<FrameStats, PlatformError> = app.step_game_frame(0.016);
    let rolled_sha: String = mgr_rc.borrow().active_sha256().to_string();
    assert_eq!(rolled_sha, v1_sha);
    state.restore_release_wasm();
    let _: bool = state.poll_release_updater();
    let _: Result<FrameStats, PlatformError> = app.step_game_frame(0.016);
    assert!(!app.is_guest_hot_swap_active());
    state.disconnect_hot_updates();
    let _: io::Result<()> = fs::remove_dir_all(&home);
    let _: io::Result<()> = fs::remove_dir_all(&ws);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn external_file_drop_routes_into_chat_attachments_across_host_and_guest() {
    let _ui_guard: MutexGuard<'_, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let home: PathBuf = make_app_temp_dir("file-drop-host-home");
    let ws: PathBuf = make_app_temp_dir("file-drop-host-ws");
    seed_sample_workspace(&ws);
    let drop_file: PathBuf = ws.join("euv-agent-drop-sample.txt");
    fs::write(&drop_file, b"dropped file payload for chat attachment").expect("write drop file");

    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut host_app, host_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone()))
            .expect("create host app for file drop");
    let wid: WindowId = host_app.get_window_state().get_id();
    let drop_path_str: String = drop_file.to_string_lossy().into_owned();
    let _: Result<FrameStats, PlatformError> = host_app.step_game_frame(0.016);
    host_app.dispatch_window_event(WindowEvent::FileDrop(
        wid,
        FileDropEvent::Dropped(vec![drop_path_str.clone()], Point::new(360.0, 280.0)),
    ));
    let host_pending: Vec<LlmMediaAttachment> =
        host_state.get_pending_attachments().get_untracked();
    assert!(
        host_pending
            .iter()
            .any(|att: &LlmMediaAttachment| att.get_filename() == "euv-agent-drop-sample.txt")
    );
    assert_eq!(
        host_state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_CHAT
    );
    host_state.disconnect_hot_updates();
    drop(host_app);

    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let mut guest_init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = guest_init
        .set_viewport_width(1280.0)
        .set_viewport_height(800.0)
        .set_scale_factor(1.0)
        .set_app_version("0.10.11".to_string());
    let mut guest_app: AgentGuestApp = AgentGuestApp::init(guest_init);
    guest_app.handle_event(GuestHostEvent::System(SystemEvent::FileDrop(
        FileDropEvent::Dropped(vec![drop_path_str], Point::new(400.0, 300.0)),
    )));
    let guest_snap: GuestSwapEnvelope = guest_app.snapshot_state();
    let decoded: AgentHotSwapStateV1 =
        AgentHotSwapStateV1::decode_bytes(guest_snap.get_state_bytes())
            .expect("decode guest snapshot after drop");
    assert_eq!(decoded.get_active_route(), VIEW_ID_CORE_CHAT);
    assert!(
        decoded
            .get_pending_attachment_paths()
            .iter()
            .any(|path: &String| path.ends_with("euv-agent-drop-sample.txt"))
    );
    drop(guest_app);
    ReactiveRuntime::reset();
    let _: io::Result<()> = fs::remove_dir_all(&home);
    let _: io::Result<()> = fs::remove_dir_all(&ws);
}

#[test]
fn guest_http_stream_probes_updater_sync_and_kv_storage_branches() {
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let home: PathBuf = make_app_temp_dir("guest-http-cov-home");
    let ws: PathBuf = make_app_temp_dir("guest-http-cov-ws");
    seed_sample_workspace(&ws);

    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone()))
            .expect("create host app for guest http cov");
    let mut profile: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = profile
        .set_name("Test OpenAI".to_string())
        .set_base_url("https://api.example.invalid/v1".to_string())
        .set_model_id("gpt-test".to_string())
        .set_wire_api(ProviderWireApi::OpenAiChat);

    state.register_guest_http_probe(
        101,
        true,
        &profile,
        "https://api.example.invalid/v1/models".to_string(),
    );
    assert!(state.ingest_guest_http_chunk(101, 200, b"{\"data\":", false));
    assert!(state.ingest_guest_http_chunk(101, 200, b"[{\"id\":\"m1\"}]}", true));
    assert_eq!(state.get_model_discovered_list().get_untracked().len(), 1);

    state.register_guest_http_probe(
        102,
        false,
        &profile,
        "https://api.example.invalid/v1/models".to_string(),
    );
    assert!(state.ingest_guest_http_chunk(102, 200, b"{\"data\":[{\"id\":\"m2\"}]}", true));
    assert_eq!(state.get_model_discovered_list().get_untracked().len(), 1);

    state.register_guest_http_probe(
        103,
        false,
        &profile,
        "https://api.example.invalid/v1/models".to_string(),
    );
    assert!(state.ingest_guest_http_chunk(103, 401, b"unauthorized", true));

    state.register_guest_http_probe(
        104,
        false,
        &profile,
        "https://api.example.invalid/v1/models".to_string(),
    );
    assert!(state.ingest_guest_http_chunk(104, 200, b"not-json", true));

    state.register_guest_http_probe(
        105,
        true,
        &profile,
        "https://api.example.invalid/v1/models".to_string(),
    );
    assert!(state.ingest_guest_http_error(105, "network timeout"));
    assert!(!state.ingest_guest_http_error(999_999, "unknown"));
    assert!(!state.ingest_guest_http_chunk(999_999, 200, b"x", true));

    let tid: String = state.get_active_thread_id().get_untracked();
    state.register_guest_llm_stream(
        201,
        &tid,
        &profile,
        "https://api.example.invalid/v1/chat/completions".to_string(),
    );
    let sse_chunk_1: &[u8] =
        b"data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"think\"}}]}\n\n";
    let sse_chunk_2: &[u8] = b"data: {\"choices\":[{\"delta\":{\"content\":\"hello\"}}]}\n\n";
    let sse_done: &[u8] = b"data: [DONE]\n\n";
    assert!(state.ingest_guest_http_chunk(201, 200, sse_chunk_1, false));
    assert!(state.ingest_guest_http_chunk(201, 200, sse_chunk_2, false));
    assert!(state.ingest_guest_http_chunk(201, 200, sse_done, true));
    assert_eq!(state.get_active_llm_stream_handle().get_untracked(), 0);

    state.register_guest_llm_stream(
        202,
        &tid,
        &profile,
        "https://api.example.invalid/v1/chat/completions".to_string(),
    );
    assert!(state.ingest_guest_http_chunk(202, 500, b"server boom", true));

    state.register_guest_llm_stream(
        203,
        &tid,
        &profile,
        "https://api.example.invalid/v1/chat/completions".to_string(),
    );
    assert!(state.ingest_guest_http_chunk(203, 200, b"   ", true));

    state.register_guest_llm_stream(
        204,
        &tid,
        &profile,
        "https://api.example.invalid/v1/chat/completions".to_string(),
    );
    assert!(state.ingest_guest_http_chunk(
        204,
        200,
        b"{\"choices\":[{\"message\":{\"content\":\"json reply\"}}]}",
        true
    ));

    state.register_guest_llm_stream(
        205,
        &tid,
        &profile,
        "https://api.example.invalid/v1/chat/completions".to_string(),
    );
    assert!(state.ingest_guest_http_chunk(205, 200, b"plain fallback text", true));

    state.register_guest_llm_stream(
        206,
        &tid,
        &profile,
        "https://api.example.invalid/v1/chat/completions".to_string(),
    );
    assert!(state.ingest_guest_http_error(206, "stream dropped"));
    assert_eq!(state.get_active_llm_stream_handle().get_untracked(), 0);

    state.on_mobile_background_pause();
    let _: String = state.active_guest_sync_identity();
    let mut sha_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = sha_snap.set_active_sha256("abc123def".to_string());
    let _: bool = state.get_release_update_snapshot().set(sha_snap);
    assert_eq!(state.active_guest_sync_identity(), "abc123def");

    assert!(state.switch_release_wasm_version("").is_err());
    assert!(state.switch_release_wasm_version("missing-sha").is_err());
    let _: bool = state.pull_hot_updates_now();
    state.connect_hot_update_from_guest("", "", "");
    state.connect_hot_update_from_guest("http://127.0.0.1:1", "", "canary");
    state.connect_hot_update_from_guest("http://127.0.0.1:1", "http://127.0.0.1:8080", "prod");

    let mut hu_err: HotUpdateLiveStatus = HotUpdateLiveStatus::default();
    let _: &mut HotUpdateLiveStatus = hu_err
        .set_server_url("http://127.0.0.1:9999".to_string())
        .set_last_error("offline".to_string());
    state.apply_guest_hot_update_status(&hu_err);
    let mut hu_seq: HotUpdateLiveStatus = HotUpdateLiveStatus::default();
    let _: &mut HotUpdateLiveStatus = hu_seq.set_connected(true).set_active_release_seq(7);
    state.apply_guest_hot_update_status(&hu_seq);
    let mut hu_live_no_url: HotUpdateLiveStatus = HotUpdateLiveStatus::default();
    let _: &mut HotUpdateLiveStatus = hu_live_no_url.set_connected(true).set_sse_live(true);
    state.apply_guest_hot_update_status(&hu_live_no_url);
    let mut hu_live_url: HotUpdateLiveStatus = HotUpdateLiveStatus::default();
    let _: &mut HotUpdateLiveStatus = hu_live_url
        .set_connected(true)
        .set_sse_live(true)
        .set_server_url("http://127.0.0.1:9999".to_string());
    state.apply_guest_hot_update_status(&hu_live_url);
    let mut hu_disc_no_url: HotUpdateLiveStatus = HotUpdateLiveStatus::default();
    let _: &mut HotUpdateLiveStatus = hu_disc_no_url.set_connected(true).set_sse_live(false);
    state.apply_guest_hot_update_status(&hu_disc_no_url);
    let mut hu_disc_url: HotUpdateLiveStatus = HotUpdateLiveStatus::default();
    let _: &mut HotUpdateLiveStatus = hu_disc_url
        .set_connected(true)
        .set_sse_live(false)
        .set_server_url("http://127.0.0.1:9999".to_string());
    state.apply_guest_hot_update_status(&hu_disc_url);
    state.apply_guest_hot_update_status(&HotUpdateLiveStatus::default());

    let kv: KeyValueStore = KeyValueStore::in_memory("guest-cov");
    let mut bundle_with_key: ClientConfigBundle = ClientConfigBundle::default();
    let mut p_secret: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = p_secret
        .set_id("p-sec".to_string())
        .set_name("Secret Provider".to_string())
        .set_api_key("sk-super-secret-value-12345".to_string());
    let _: &mut ModelConfigStore = bundle_with_key
        .get_mut_models()
        .set_profiles(vec![p_secret]);
    let (redacted_1, vault_1): (ClientConfigBundle, SecretVaultStore) =
        save_bundle_to_kv(&kv, &bundle_with_key).expect("save bundle with secret");
    assert!(!vault_1.get_secrets().is_empty());
    let sec_ref: String = redacted_1.get_models().get_profiles()[0]
        .get_api_key()
        .clone();
    assert_eq!(
        resolve_secret_from_kv(&kv, &sec_ref),
        "sk-super-secret-value-12345"
    );
    assert_eq!(resolve_secret_from_kv(&kv, "literal-key"), "literal-key");
    let (_, vault_2): (ClientConfigBundle, SecretVaultStore) =
        save_bundle_to_kv(&kv, &ClientConfigBundle::default()).expect("save clean bundle");
    assert_eq!(vault_2.get_secrets().len(), vault_1.get_secrets().len());
    let (_, loaded_vault): (ClientConfigBundle, SecretVaultStore) = load_bundle_from_kv(&kv);
    assert_eq!(
        loaded_vault.get_secrets().len(),
        vault_1.get_secrets().len()
    );
    let empty_threads: PersistedThreadsBundle = PersistedThreadsBundle::default();
    save_threads_to_kv(&kv, &empty_threads).expect("save empty threads");
    assert!(load_threads_from_kv(&kv).is_none());

    let mut snap_utd: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = snap_utd
        .set_phase(ReleaseUpdatePhase::UpToDate)
        .set_current_version("0.10.11".to_string());
    assert!(localized_updater_detail(AppLocale::En, &snap_utd).contains("0.10.11"));
    let mut snap_aw: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = snap_aw
        .set_phase(ReleaseUpdatePhase::AppliedWasm)
        .set_latest_version("0.10.12".to_string())
        .set_wasm_version(0);
    assert!(localized_updater_detail(AppLocale::En, &snap_aw).contains("0.10.12"));

    state.disconnect_hot_updates();
    drop(app);
    ReactiveRuntime::reset();
    let _: io::Result<()> = fs::remove_dir_all(&home);
    let _: io::Result<()> = fs::remove_dir_all(&ws);
}

#[test]
fn guest_hot_swap_ext_codec_limits_and_host_http_event_dispatch() {
    let base: Vec<u8> = AgentHotSwapStateV1::default().encode_bytes();
    let prefix: &[u8] = match base
        .windows(AGENT_HOT_SWAP_EXT_MAGIC.len())
        .position(|w: &[u8]| w == AGENT_HOT_SWAP_EXT_MAGIC)
    {
        Some(ext_pos) => &base[..ext_pos],
        None => &base[..],
    };

    let mut over_panes: Vec<u8> = prefix.to_vec();
    over_panes.extend_from_slice(&AGENT_HOT_SWAP_EXT_MAGIC);
    over_panes.extend_from_slice(&((AGENT_HOT_SWAP_MAX_ROUTE_STACK + 1) as u32).to_le_bytes());
    assert!(matches!(
        AgentHotSwapStateV1::decode_bytes(&over_panes),
        Err(GuestAbiError::LimitExceeded { .. })
    ));

    let mut over_msgs: Vec<u8> = prefix.to_vec();
    over_msgs.extend_from_slice(&AGENT_HOT_SWAP_EXT_MAGIC);
    over_msgs.extend_from_slice(&0_u32.to_le_bytes());
    over_msgs.push(1);
    over_msgs.extend_from_slice(&0_u32.to_le_bytes());
    over_msgs.extend_from_slice(&((AGENT_HOT_SWAP_MAX_MESSAGES + 1) as u32).to_le_bytes());
    assert!(matches!(
        AgentHotSwapStateV1::decode_bytes(&over_msgs),
        Err(GuestAbiError::LimitExceeded { .. })
    ));

    let mut over_atts: Vec<u8> = prefix.to_vec();
    over_atts.extend_from_slice(&AGENT_HOT_SWAP_EXT_MAGIC);
    over_atts.extend_from_slice(&0_u32.to_le_bytes());
    over_atts.push(1);
    over_atts.extend_from_slice(&0_u32.to_le_bytes());
    over_atts.extend_from_slice(&0_u32.to_le_bytes());
    over_atts.extend_from_slice(&((AGENT_HOT_SWAP_MAX_ATTACHMENTS + 1) as u32).to_le_bytes());
    assert!(matches!(
        AgentHotSwapStateV1::decode_bytes(&over_atts),
        Err(GuestAbiError::LimitExceeded { .. })
    ));

    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let mut guest_init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = guest_init
        .set_viewport_width(1280.0)
        .set_viewport_height(800.0)
        .set_scale_factor(1.0)
        .set_app_version("0.10.11".to_string());
    let mut guest_app: AgentGuestApp = AgentGuestApp::init(guest_init);
    guest_app.handle_event(GuestHostEvent::HttpChunk {
        request_id: 777,
        status: 200,
        headers_json: String::new(),
        chunk: b"chunk".to_vec(),
        done: true,
    });
    guest_app.handle_event(GuestHostEvent::HttpError {
        request_id: 778,
        message: "err".to_string(),
    });
    drop(guest_app);
    ReactiveRuntime::reset();
}
