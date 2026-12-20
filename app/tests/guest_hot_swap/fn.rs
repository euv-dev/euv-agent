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

    let envelope: GuestSwapEnvelope = state.to_swap_envelope("0.7.0");
    assert_eq!(envelope.get_schema_version(), AGENT_HOT_SWAP_SCHEMA_V1);
    assert_eq!(envelope.get_app_version(), "0.7.0");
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
        GuestSwapEnvelope::new(99, "0.7.0".to_string(), encoded.clone(), Vec::new());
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
    let mut init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = init
        .set_viewport_width(1280.0)
        .set_viewport_height(800.0)
        .set_scale_factor(2.0)
        .set_dark_mode(true)
        .set_locale("zh-CN".to_string())
        .set_app_version("0.7.0".to_string())
        .set_unix_time_ms(1_735_000_000_000);
    let mut app: AgentGuestApp = AgentGuestApp::init(init);
    assert_eq!(app.get_app_version(), "0.7.0");
    assert_eq!(app.get_state().get_locale(), "zh-CN");
    assert!(app.get_dirty());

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

    let dirty_tick: GuestTickOutcome = app.tick(0.016, 1_735_000_001_000.0);
    assert_eq!(dirty_tick.get_flags(), GUEST_TICK_FLAG_NEEDS_RENDER);
    assert!(app.get_elapsed_secs() > 0.0);

    let mut dl: DisplayList = DisplayList::default();
    assert!(app.render(1280.0, 800.0, 2.0, &mut dl));
    assert!(!dl.get_commands().is_empty());
    assert!(
        !dl.get_commands()
            .iter()
            .any(|cmd: &DrawCommand| matches!(cmd, DrawCommand::BoxShadow { .. })),
        "AgentGuestApp must render with zero-blur crisp flat elevation"
    );
    assert!(!app.render(1280.0, 800.0, 2.0, &mut dl));
    let clean_tick: GuestTickOutcome = app.tick(f32::NAN, f64::NAN);
    assert_eq!(clean_tick.get_flags(), 0);
    assert_eq!(clean_tick.get_next_wakeup_ms(), u32::MAX);

    assert!(app.render(390.0, 844.0, 1.0, &mut dl));
    let win_id: WindowId = WindowId::new(1);
    app.handle_event(GuestHostEvent::Window(WindowEvent::PointerDown(
        win_id,
        PointerEvent::mouse(40.0, 120.0),
    )));
    assert_eq!(
        app.get_state().get_active_route(),
        AGENT_GUEST_DEFAULT_ROUTE
    );

    app.handle_event(GuestHostEvent::Window(WindowEvent::Resized(
        win_id, 1280, 800, 0.0,
    )));
    assert_eq!(app.get_scale_factor(), 1.0);
    app.handle_event(GuestHostEvent::Window(WindowEvent::PointerDown(
        win_id,
        PointerEvent::mouse(40.0, 108.0),
    )));
    assert_eq!(app.get_state().get_active_route(), "core.explorer");
    assert_eq!(
        app.get_state().get_route_stack(),
        &vec!["core.chat".to_string()]
    );
    app.handle_event(GuestHostEvent::Window(WindowEvent::PointerDown(
        win_id,
        PointerEvent::mouse(600.0, 108.0),
    )));
    assert_eq!(app.get_state().get_active_route(), "core.explorer");

    app.handle_event(GuestHostEvent::System(SystemEvent::BackPressed));
    assert_eq!(app.get_state().get_active_route(), "core.chat");
    assert!(app.get_state().get_route_stack().is_empty());
    app.handle_event(GuestHostEvent::System(SystemEvent::BackPressed));
    assert_eq!(app.get_state().get_active_route(), "core.chat");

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
        payload: b"core.settings".to_vec(),
    });
    assert_eq!(app.get_state().get_active_route(), "core.settings");
    app.handle_event(GuestHostEvent::Custom {
        channel: AGENT_GUEST_CHANNEL_NAVIGATE.to_string(),
        payload: b"core.settings".to_vec(),
    });
    for idx in 0..70_usize {
        app.handle_event(GuestHostEvent::Custom {
            channel: AGENT_GUEST_CHANNEL_NAVIGATE.to_string(),
            payload: format!("view.custom.{idx}").into_bytes(),
        });
    }
    assert_eq!(app.get_state().get_route_stack().len(), 64);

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
    let mut swapped_app: AgentGuestApp = AgentGuestApp::init(GuestHostInit::default());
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

    let _: &mut AgentHotSwapStateV1 = swapped_app.get_mut_state().set_active_llm_stream_id(7_002);
    swapped_app.handle_event(GuestHostEvent::HttpError {
        request_id: 7_002,
        message: "upstream closed".to_string(),
    });
    assert_eq!(swapped_app.get_state().get_active_llm_stream_id(), 0);

    assert!(swapped_app.render(0.0, 0.0, 0.0, &mut dl));
}
