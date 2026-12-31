use super::*;

#[test]
fn parses_all_client_control_tool_calls_and_executes_bridge() {
    let cases: Vec<(&str, &str, ClientControlAction)> = vec![
        (
            TOOL_CLIENT_LIST_THREADS,
            "{}",
            ClientControlAction::ListThreads,
        ),
        (
            TOOL_CLIENT_READ_THREAD,
            r#"{"thread_id":"thread-42","last_n":10}"#,
            ClientControlAction::ReadThread {
                thread_id: "thread-42".to_string(),
                last_n: Some(10),
            },
        ),
        (
            TOOL_CLIENT_TAKEOVER_THREAD,
            r#"{"thread_id":"thread-9","handoff_message":"Taking over now"}"#,
            ClientControlAction::TakeoverThread {
                thread_id: "thread-9".to_string(),
                handoff_message: Some("Taking over now".to_string()),
                switch_view: true,
            },
        ),
        (
            TOOL_CLIENT_CREATE_THREAD,
            r#"{"title":"Release Audit","initial_message":"Start audit","execution_target":"remote:pc-1"}"#,
            ClientControlAction::CreateThread {
                title: Some("Release Audit".to_string()),
                initial_message: Some("Start audit".to_string()),
                execution_target: Some("remote:pc-1".to_string()),
            },
        ),
        (
            TOOL_CLIENT_SCHEDULE_LIST,
            "",
            ClientControlAction::ScheduleList,
        ),
        (
            TOOL_CLIENT_SCHEDULE_CREATE,
            r#"{"name":"CI Watch","prompt":"Check build status","interval_secs":300}"#,
            ClientControlAction::ScheduleCreate {
                name: "CI Watch".to_string(),
                prompt: "Check build status".to_string(),
                interval_secs: 300,
                enabled: true,
            },
        ),
        (
            TOOL_CLIENT_SCHEDULE_UPDATE,
            r#"{"task_id":"sched-1","interval_secs":600,"enabled":false}"#,
            ClientControlAction::ScheduleUpdate {
                task_id: "sched-1".to_string(),
                name: None,
                prompt: None,
                interval_secs: Some(600),
                enabled: Some(false),
            },
        ),
        (
            TOOL_CLIENT_SCHEDULE_DELETE,
            r#"{"task_id":"sched-1"}"#,
            ClientControlAction::ScheduleDelete {
                task_id: "sched-1".to_string(),
            },
        ),
        (
            TOOL_CLIENT_SCHEDULE_RUN_NOW,
            r#"{"task_id":"sched-2"}"#,
            ClientControlAction::ScheduleRunNow {
                task_id: "sched-2".to_string(),
            },
        ),
        (
            TOOL_CLIENT_SET_THEME,
            r#"{"scheme":"Linear","mode":"Dark"}"#,
            ClientControlAction::SetTheme {
                scheme: Some("linear".to_string()),
                mode: Some("dark".to_string()),
            },
        ),
        (
            TOOL_CLIENT_SWITCH_VIEW,
            r#"{"view_id":"builtin.schedules"}"#,
            ClientControlAction::SwitchView {
                view_id: "builtin.schedules".to_string(),
            },
        ),
        (
            TOOL_CLIENT_OPEN_FILE,
            r#"{"path":"src/lib.rs","mode":"diff"}"#,
            ClientControlAction::OpenFile {
                path: "src/lib.rs".to_string(),
                mode: ClientFileOpenMode::Diff,
            },
        ),
        (
            TOOL_CLIENT_TOGGLE_PANE,
            r#"{"pane":"right","open":false}"#,
            ClientControlAction::TogglePane {
                pane: ClientPaneTarget::Right,
                open: false,
            },
        ),
        (
            TOOL_CLIENT_LIST_PLUGINS,
            "{}",
            ClientControlAction::ListPlugins,
        ),
        (
            TOOL_CLIENT_TOGGLE_PLUGIN,
            r#"{"plugin_id":"builtin.voice","enabled":true}"#,
            ClientControlAction::TogglePlugin {
                plugin_id: "builtin.voice".to_string(),
                enabled: true,
            },
        ),
        (
            TOOL_CLIENT_IMPORT_PLUGIN_JSON,
            r#"{"manifest_json":"{\"id\":\"ext.demo\"}"}"#,
            ClientControlAction::ImportPluginJson {
                manifest_json: r#"{"id":"ext.demo"}"#.to_string(),
            },
        ),
        (
            TOOL_CLIENT_LIST_MODELS,
            "{}",
            ClientControlAction::ListModels,
        ),
        (
            TOOL_CLIENT_SELECT_MODEL,
            r#"{"profile_id":"openai-gpt5"}"#,
            ClientControlAction::SelectModel {
                profile_id: "openai-gpt5".to_string(),
            },
        ),
        (
            TOOL_CLIENT_SET_PERMISSION_MODE,
            r#"{"mode":"yolo"}"#,
            ClientControlAction::SetPermissionMode {
                mode: PermissionMode::Yolo,
            },
        ),
        (
            TOOL_CLIENT_COMPACT_CONTEXT,
            r#"{"keep_ratio_pct":25}"#,
            ClientControlAction::CompactContext {
                keep_ratio_pct: Some(25),
            },
        ),
        (
            TOOL_CLIENT_VOICE_SPEAK,
            r#"{"text":"Hello from agent"}"#,
            ClientControlAction::VoiceSpeak {
                text: "Hello from agent".to_string(),
            },
        ),
        (TOOL_CLIENT_VOICE_STOP, "{}", ClientControlAction::VoiceStop),
    ];
    for (tool_name, args_json, expected) in cases.into_iter() {
        assert!(ClientControlAction::is_client_control_tool(tool_name));
        let parsed: ClientControlAction =
            ClientControlAction::from_tool_call(tool_name, args_json).unwrap();
        assert_eq!(parsed, expected);
        assert_eq!(parsed.tool_name(), tool_name);
    }
    let prefs_action: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_UPDATE_PREFERENCES,
        r#"{"density":"compact","corner_radius":"rounded","font_scale":"110","reading_lane_width":"wide","sidebar_width_px":280.0,"auto_compact_enabled":true,"auto_compact_threshold_pct":90,"auto_compact_keep_ratio_pct":15,"max_tool_calls":4096,"max_subagents":8,"custom_system_persona":"Be concise."}"#,
    )
    .unwrap();
    let ClientControlAction::UpdatePreferences(patch) = prefs_action else {
        panic!("expected UpdatePreferences");
    };
    assert_eq!(patch.try_get_density(), Some(UiDensity::Compact));
    assert_eq!(
        patch.try_get_corner_radius(),
        Some(CornerRadiusPreset::Rounded)
    );
    assert_eq!(patch.try_get_font_scale(), Some(FontScalePreset::Scale110));
    assert_eq!(
        patch.try_get_reading_lane_width(),
        Some(ReadingLaneWidth::Wide)
    );
    assert_eq!(patch.try_get_sidebar_width_px(), Some(280.0));
    assert_eq!(patch.try_get_auto_compact_enabled(), Some(true));
    assert_eq!(patch.try_get_auto_compact_threshold_pct(), Some(90));
    assert_eq!(patch.try_get_auto_compact_keep_ratio_pct(), Some(15));
    assert_eq!(patch.try_get_max_tool_calls(), Some(4096));
    assert_eq!(patch.try_get_max_subagents(), Some(8));
    assert_eq!(patch.try_get_custom_system_persona(), Some("Be concise."));
    let applied_prefs: UserPreferences = patch.apply_to_preferences(&UserPreferences::default());
    assert_eq!(applied_prefs.get_density(), UiDensity::Compact);
    assert_eq!(applied_prefs.get_sidebar_width_px(), 280.0);
    assert_eq!(applied_prefs.get_auto_compact_keep_ratio_pct(), 15);
    assert_eq!(applied_prefs.get_max_tool_calls(), 4096);
    assert_eq!(applied_prefs.get_max_subagents(), 8);
    let voice_action: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_VOICE_CONFIG,
        r#"{"active_tts_model_id":"builtin-os-tts-zh","active_stt_model_id":"local-whisper-tiny","tts_rate":1.25,"stt_language":"zh-CN","auto_speak_replies":true,"auto_submit_dictation":false}"#,
    )
    .unwrap();
    let ClientControlAction::VoiceConfig(v_patch) = voice_action else {
        panic!("expected VoiceConfig");
    };
    assert_eq!(
        v_patch.try_get_active_tts_model_id(),
        Some("builtin-os-tts-zh")
    );
    assert_eq!(
        v_patch.try_get_active_stt_model_id(),
        Some("local-whisper-tiny")
    );
    assert_eq!(v_patch.try_get_tts_rate(), Some(1.25));
    assert_eq!(v_patch.try_get_stt_language(), Some("zh-CN"));
    assert_eq!(v_patch.try_get_auto_speak_replies(), Some(true));
    assert_eq!(v_patch.try_get_auto_submit_dictation(), Some(false));
    let applied_voice: VoiceConfig = v_patch.apply_to_voice_config(&VoiceConfig::default());
    assert_eq!(applied_voice.get_tts_rate(), 1.25);
    assert!(applied_voice.get_auto_speak_replies());
    let obj_import: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_IMPORT_PLUGIN_JSON,
        r#"{"manifest_json":{"id":"ext.inline"}}"#,
    )
    .unwrap();
    assert!(matches!(
        obj_import,
        ClientControlAction::ImportPluginJson { .. }
    ));
    assert!(
        ClientControlAction::from_tool_call(
            TOOL_CLIENT_SCHEDULE_CREATE,
            r#"{"name":"Bad","prompt":"x","interval_secs":0}"#
        )
        .is_err()
    );
    assert!(ClientControlAction::from_tool_call(TOOL_CLIENT_SET_THEME, "{}").is_err());
    assert!(
        ClientControlAction::from_tool_call(TOOL_CLIENT_VOICE_CONFIG, r#"{"tts_rate":0.0}"#)
            .is_err()
    );
    let bridge: ClientControlBridge = ClientControlBridge::new(Arc::new(
        |action: ClientControlAction| -> Result<Value, String> {
            Ok(Value::String(action.tool_name().to_string()))
        },
    ));
    let out: Value = bridge.execute(ClientControlAction::ListThreads).unwrap();
    assert_eq!(out, Value::String(TOOL_CLIENT_LIST_THREADS.to_string()));
}

#[test]
fn parses_client_set_locale_export_thread_and_auto_hide_chrome_preference() {
    let locale_cases: [(&str, AppLocale); 12] = [
        ("auto", AppLocale::Auto),
        ("en", AppLocale::En),
        ("zh-CN", AppLocale::ZhCn),
        ("zh-TW", AppLocale::ZhTw),
        ("ja", AppLocale::Ja),
        ("ko", AppLocale::Ko),
        ("es", AppLocale::Es),
        ("fr", AppLocale::Fr),
        ("de", AppLocale::De),
        ("pt", AppLocale::Pt),
        ("ru", AppLocale::Ru),
        ("ar", AppLocale::Ar),
    ];
    assert!(ClientControlAction::is_client_control_tool(
        TOOL_CLIENT_SET_LOCALE
    ));
    for (tag, expected_locale) in locale_cases {
        let parsed: ClientControlAction = ClientControlAction::from_tool_call(
            TOOL_CLIENT_SET_LOCALE,
            &format!("{{\"locale\":\"{tag}\"}}"),
        )
        .unwrap();
        assert_eq!(
            parsed,
            ClientControlAction::SetLocale {
                locale: expected_locale
            }
        );
        assert_eq!(parsed.tool_name(), TOOL_CLIENT_SET_LOCALE);
    }
    assert!(
        ClientControlAction::from_tool_call(TOOL_CLIENT_SET_LOCALE, r#"{"locale":"zz-ZZ"}"#)
            .is_err()
    );
    assert!(ClientControlAction::is_client_control_tool(
        TOOL_CLIENT_EXPORT_THREAD
    ));
    let export_default: ClientControlAction =
        ClientControlAction::from_tool_call(TOOL_CLIENT_EXPORT_THREAD, "{}").unwrap();
    assert_eq!(
        export_default,
        ClientControlAction::ExportThread {
            format: ClientExportFormat::Markdown
        }
    );
    let export_json: ClientControlAction =
        ClientControlAction::from_tool_call(TOOL_CLIENT_EXPORT_THREAD, r#"{"format":"json"}"#)
            .unwrap();
    assert_eq!(
        export_json,
        ClientControlAction::ExportThread {
            format: ClientExportFormat::Json
        }
    );
    assert!(
        ClientControlAction::from_tool_call(TOOL_CLIENT_EXPORT_THREAD, r#"{"format":"pdf"}"#)
            .is_err()
    );
    let prefs_default: UserPreferences = UserPreferences::default();
    assert!(prefs_default.get_auto_hide_chrome_on_scroll());
    let partial: UserPreferences = from_str::<UserPreferences>(r#"{"theme_mode":"dark"}"#).unwrap();
    assert!(partial.get_auto_hide_chrome_on_scroll());
    let disabled: UserPreferences =
        from_str::<UserPreferences>(r#"{"auto_hide_chrome_on_scroll":false}"#).unwrap();
    assert!(!disabled.get_auto_hide_chrome_on_scroll());
    let patch_action: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_UPDATE_PREFERENCES,
        r#"{"auto_hide_chrome_on_scroll":false}"#,
    )
    .unwrap();
    let ClientControlAction::UpdatePreferences(patch) = patch_action else {
        panic!("expected UpdatePreferences");
    };
    assert_eq!(patch.try_get_auto_hide_chrome_on_scroll(), Some(false));
    let patched: UserPreferences = patch.apply_to_preferences(&prefs_default);
    assert!(!patched.get_auto_hide_chrome_on_scroll());
}

#[test]
fn parses_all_seven_domain_grouped_self_control_tools() {
    let tools: [(&str, &str); 7] = [
        (
            TOOL_CLIENT_VOICE_CALL,
            r#"{"op":"set_audio_route","thread_id":"t1","audio_route":"bluetooth","endpointing_mode":"balanced"}"#,
        ),
        (
            TOOL_CLIENT_UPDATE,
            r#"{"op":"set_auto_install","kind":"wasm","auto_install":true}"#,
        ),
        (
            TOOL_CLIENT_SANDBOX,
            r#"{"op":"set_mode","mode":"workspace_write","path":"/tmp","network_policy":"deny_all","confirmed":false}"#,
        ),
        (
            TOOL_CLIENT_PEER_A2A,
            concat!(
                r#"{"op":"add_a2a_peer","bind_addr":"127.0.0.1:8080","token":"tok","peer_id":"p1","peer_name":"Peer","peer_url":"http:/"#,
                r#"/127.0.0.1:9000"}"#
            ),
        ),
        (
            TOOL_CLIENT_SESSION_CONTROL,
            r#"{"op":"set_max_subagents","thread_id":"t1","max_subagents":4}"#,
        ),
        (TOOL_CLIENT_EXTENSIONS, r#"{"op":"load_skill","id":"rust"}"#),
        (
            TOOL_CLIENT_UI,
            r#"{"op":"open_settings","overlay":"settings","settings_tab":2}"#,
        ),
    ];
    for (tool_name, args_json) in tools {
        assert!(ClientControlAction::is_client_control_tool(tool_name));
        let parsed: ClientControlAction =
            ClientControlAction::from_tool_call(tool_name, args_json).expect("valid action");
        assert_eq!(parsed.tool_name(), tool_name);
        assert!(ClientControlAction::from_tool_call(tool_name, "{}").is_err());
    }
}

#[test]
fn parses_client_upsert_model_generic_request_params_and_custom_headers() {
    let args: &str = concat!(
        r#"{"profile_id":"openai-gpt5","name":"OpenAI GPT-5","wire_api":"openai_chat","#,
        r#""base_url":"https:/"#,
        r#"/api.openai.com/v1","model_id":"gpt-5","context_window":256000,"#,
        r#""request_params":{"max_completion_tokens":16384,"reasoning_effort":"high","top_p":0.95},"#,
        r#""custom_headers":{"X-Org":"euv","X-Trace":"1"},"set_active":true}"#
    );
    let parsed: ClientControlAction =
        ClientControlAction::from_tool_call(TOOL_CLIENT_UPSERT_MODEL, args).unwrap();
    let ClientControlAction::UpsertModel {
        profile_id,
        name,
        wire_api,
        base_url,
        model_id,
        api_key,
        context_window,
        request_params,
        custom_headers,
        set_active,
    } = parsed
    else {
        panic!("expected UpsertModel");
    };
    assert_eq!(profile_id, "openai-gpt5");
    assert_eq!(name, "OpenAI GPT-5");
    assert_eq!(wire_api.as_deref(), Some("openai_chat"));
    assert_eq!(base_url, concat!("https:/", "/api.openai.com/v1"));
    assert_eq!(model_id, "gpt-5");
    assert!(api_key.is_none());
    assert_eq!(context_window, Some(256_000));
    let params: BTreeMap<String, Value> = request_params.unwrap();
    assert_eq!(params.get("max_completion_tokens"), Some(&json!(16384)));
    assert_eq!(params.get("reasoning_effort"), Some(&json!("high")));
    assert_eq!(params.get("top_p"), Some(&json!(0.95)));
    let headers: BTreeMap<String, String> = custom_headers.unwrap();
    assert_eq!(headers.get("X-Org").map(String::as_str), Some("euv"));
    assert_eq!(headers.get("X-Trace").map(String::as_str), Some("1"));
    assert!(set_active);
    let bad_params: &str = concat!(
        r#"{"profile_id":"p1","base_url":"https:/"#,
        r#"/api.example.com/v1","model_id":"m1","request_params":[1,2,3]}"#
    );
    assert!(ClientControlAction::from_tool_call(TOOL_CLIENT_UPSERT_MODEL, bad_params).is_err());
    let bad_headers: &str = concat!(
        r#"{"profile_id":"p1","base_url":"https:/"#,
        r#"/api.example.com/v1","model_id":"m1","custom_headers":{"X-Bad":123}}"#
    );
    assert!(ClientControlAction::from_tool_call(TOOL_CLIENT_UPSERT_MODEL, bad_headers).is_err());
}

#[test]
fn parses_compact_keep_ratio_clamping_snapshots_models_admin_and_extended_controls() {
    let clamped_low: ClientControlAction =
        ClientControlAction::from_tool_call(TOOL_CLIENT_COMPACT_CONTEXT, r#"{"keep_ratio_pct":2}"#)
            .unwrap();
    assert_eq!(
        clamped_low,
        ClientControlAction::CompactContext {
            keep_ratio_pct: Some(MIN_AUTO_COMPACT_KEEP_RATIO_PCT),
        }
    );
    let clamped_high: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_COMPACT_CONTEXT,
        r#"{"keep_ratio_pct":95}"#,
    )
    .unwrap();
    assert_eq!(
        clamped_high,
        ClientControlAction::CompactContext {
            keep_ratio_pct: Some(MAX_AUTO_COMPACT_KEEP_RATIO_PCT),
        }
    );
    assert!(
        ClientControlAction::from_tool_call(
            TOOL_CLIENT_COMPACT_CONTEXT,
            r#"{"keep_ratio_pct":"bad"}"#
        )
        .is_err()
    );
    assert!(ClientControlAction::is_client_control_tool(
        TOOL_CLIENT_SNAPSHOT
    ));
    let snap: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_SNAPSHOT,
        r#"{"op":"create","label":"pre-refactor","selector":"latest"}"#,
    )
    .unwrap();
    assert_eq!(snap.tool_name(), TOOL_CLIENT_SNAPSHOT);
    assert_eq!(
        snap,
        ClientControlAction::SnapshotControl {
            op: "create".to_string(),
            label: Some("pre-refactor".to_string()),
            selector: Some("latest".to_string()),
        }
    );
    assert!(ClientControlAction::from_tool_call(TOOL_CLIENT_SNAPSHOT, "{}").is_err());
    assert!(ClientControlAction::is_client_control_tool(
        TOOL_CLIENT_MODELS_ADMIN
    ));
    let models_admin: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_MODELS_ADMIN,
        r#"{"op":"fetch_models","profile_id":"openai-gpt5"}"#,
    )
    .unwrap();
    assert_eq!(models_admin.tool_name(), TOOL_CLIENT_MODELS_ADMIN);
    assert_eq!(
        models_admin,
        ClientControlAction::ModelsAdmin {
            op: "fetch_models".to_string(),
            profile_id: Some("openai-gpt5".to_string()),
        }
    );
    assert!(ClientControlAction::from_tool_call(TOOL_CLIENT_MODELS_ADMIN, "{}").is_err());
    let voice_install: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_VOICE_CALL,
        r#"{"op":"install_model","model_id":"local-whisper-tiny"}"#,
    )
    .unwrap();
    assert_eq!(
        voice_install,
        ClientControlAction::VoiceCallControl {
            op: "install_model".to_string(),
            thread_id: None,
            audio_route: None,
            endpointing_mode: None,
            model_id: Some("local-whisper-tiny".to_string()),
        }
    );
    let peer_pair: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_PEER_A2A,
        concat!(r#"{"op":"pair_uri","uri":"euv-pair:/"#, r#"/v1?id=pc-1"}"#),
    )
    .unwrap();
    assert_eq!(
        peer_pair,
        ClientControlAction::PeerA2aControl {
            op: "pair_uri".to_string(),
            bind_addr: None,
            token: None,
            peer_id: None,
            peer_name: None,
            peer_url: None,
            uri: Some(concat!("euv-pair:/", "/v1?id=pc-1").to_string()),
        }
    );
    let session_attach: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_SESSION_CONTROL,
        r#"{"op":"attach_file","message_id":"msg-9","path":"/tmp/spec.md"}"#,
    )
    .unwrap();
    assert_eq!(
        session_attach,
        ClientControlAction::SessionControl {
            op: "attach_file".to_string(),
            thread_id: None,
            max_subagents: None,
            message_id: Some("msg-9".to_string()),
            path: Some("/tmp/spec.md".to_string()),
        }
    );
    let ext_skill: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_EXTENSIONS,
        concat!(
            r#"{"op":"install_skill","id":"demo","scope":"workspace","url":"https:/"#,
            r#"/example.com/SKILL.md","content":"---\nname: demo\n---\n"}"#
        ),
    )
    .unwrap();
    assert_eq!(
        ext_skill,
        ClientControlAction::ExtensionsControl {
            op: "install_skill".to_string(),
            id: Some("demo".to_string()),
            scope: Some("workspace".to_string()),
            url: Some(concat!("https:/", "/example.com/SKILL.md").to_string()),
            content: Some("---\nname: demo\n---".to_string()),
        }
    );
    let extended_prefs_json: &str = concat!(
        r#"{"reduced_motion":true,"send_dispatch_mode":"interrupt","#,
        r#""default_left_pane_open":false,"default_right_pane_open":true,"#,
        r#""allowed_workspace_roots":["/tmp/a","/tmp/b"],"sandbox_require_os_isolation":true,"#,
        r#""hot_update_url":"https:/"#,
        r#"/updates.example.com/","hot_update_project":"custom-agent","hot_update_channel":"beta"}"#
    );
    let prefs_action: ClientControlAction =
        ClientControlAction::from_tool_call(TOOL_CLIENT_UPDATE_PREFERENCES, extended_prefs_json)
            .unwrap();
    let ClientControlAction::UpdatePreferences(patch) = prefs_action else {
        panic!("expected UpdatePreferences");
    };
    assert_eq!(patch.try_get_reduced_motion(), Some(true));
    assert_eq!(
        patch.try_get_send_dispatch_mode(),
        Some(SendDispatchMode::Interrupt)
    );
    assert_eq!(patch.try_get_default_left_pane_open(), Some(false));
    assert_eq!(patch.try_get_default_right_pane_open(), Some(true));
    assert_eq!(
        patch.try_get_allowed_workspace_roots(),
        Some(["/tmp/a".to_string(), "/tmp/b".to_string()].as_slice())
    );
    assert_eq!(patch.try_get_sandbox_require_os_isolation(), Some(true));
    assert_eq!(
        patch.try_get_hot_update_url(),
        Some(concat!("https:/", "/updates.example.com/"))
    );
    assert_eq!(patch.try_get_hot_update_project(), Some("custom-agent"));
    assert_eq!(patch.try_get_hot_update_channel(), Some("beta"));
    let applied: UserPreferences = patch.apply_to_preferences(&UserPreferences::default());
    assert!(applied.get_reduced_motion());
    assert_eq!(
        applied.get_send_dispatch_mode(),
        SendDispatchMode::Interrupt
    );
    assert!(!applied.get_default_left_pane_open());
    assert!(applied.get_default_right_pane_open());
    assert_eq!(
        applied.get_allowed_workspace_roots(),
        &vec!["/tmp/a".to_string(), "/tmp/b".to_string()]
    );
    assert!(applied.get_sandbox_require_os_isolation());
    assert_eq!(
        applied.get_hot_update_url(),
        concat!("https:/", "/updates.example.com")
    );
    assert_eq!(applied.get_hot_update_project(), "custom-agent");
    assert_eq!(applied.get_hot_update_channel(), "beta");
    let clear_hot: ClientControlAction = ClientControlAction::from_tool_call(
        TOOL_CLIENT_UPDATE_PREFERENCES,
        r#"{"hot_update_url":"","send_dispatch_mode":"queue"}"#,
    )
    .unwrap();
    let ClientControlAction::UpdatePreferences(clear_patch) = clear_hot else {
        panic!("expected UpdatePreferences");
    };
    let cleared: UserPreferences = clear_patch.apply_to_preferences(&applied);
    assert_eq!(cleared.get_hot_update_url(), "");
    assert_eq!(cleared.get_send_dispatch_mode(), SendDispatchMode::Queue);
    assert!(
        ClientControlAction::from_tool_call(
            TOOL_CLIENT_UPDATE_PREFERENCES,
            r#"{"send_dispatch_mode":"bogus"}"#
        )
        .is_err()
    );
    assert!(
        ClientControlAction::from_tool_call(
            TOOL_CLIENT_UPDATE_PREFERENCES,
            r#"{"hot_update_url":123}"#
        )
        .is_err()
    );
    assert!(
        ClientControlAction::from_tool_call(
            TOOL_CLIENT_UPDATE_PREFERENCES,
            r#"{"hot_update_project":false}"#
        )
        .is_err()
    );
    assert!(
        ClientControlAction::from_tool_call(
            TOOL_CLIENT_UPDATE_PREFERENCES,
            r#"{"hot_update_channel":[]}"#
        )
        .is_err()
    );
}
