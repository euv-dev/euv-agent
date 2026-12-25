use super::*;

#[test]
fn clean_defaults_focus_chat_and_hide_verbose_telemetry() {
    let defaults: UserPreferences = UserPreferences::default();
    assert!(defaults.get_default_left_pane_open());
    assert!(!defaults.get_default_right_pane_open());
    assert_eq!(defaults.get_output_level(), ChatOutputLevel::AiOnly);
    let telemetry: TelemetryVisibility = defaults.get_telemetry();
    assert!(!telemetry.get_show_composer_telemetry());
    assert!(!telemetry.get_show_message_tokens());
    assert!(!telemetry.get_show_elapsed_time());
    assert!(!telemetry.get_show_active_skills_badge());
}

#[test]
fn user_preferences_defaults_sanitizes_and_deserializes_partial_json() {
    let defaults: UserPreferences = UserPreferences::default();
    assert_eq!(defaults.get_design_scheme(), DEFAULT_DESIGN_SCHEME);
    assert!(!defaults.is_dark_mode());
    assert_eq!(defaults.get_density(), UiDensity::Comfortable);
    assert_eq!(defaults.get_corner_radius(), CornerRadiusPreset::Balanced);
    assert_eq!(defaults.get_font_scale(), FontScalePreset::Scale100);
    assert_eq!(defaults.get_sidebar_width_px(), DEFAULT_SIDEBAR_WIDTH_PX);
    assert!(defaults.get_custom_system_persona().is_empty());
    assert!(!defaults.get_telemetry().get_show_composer_telemetry());
    assert_eq!(FontScalePreset::Scale90.factor(), FONT_SCALE_90_FACTOR);
    assert_eq!(FontScalePreset::Scale110.factor(), FONT_SCALE_110_FACTOR);
    assert_eq!(
        ReadingLaneWidth::Narrow.max_width_px(),
        Some(READING_LANE_NARROW_PX)
    );
    assert_eq!(ReadingLaneWidth::Full.max_width_px(), None);
    assert_eq!(defaults.get_reading_lane_width(), ReadingLaneWidth::Full);
    let mut dirty: UserPreferences = defaults.clone();
    dirty
        .set_design_scheme("  LINEAR ".to_string())
        .set_theme_mode("DARK".to_string())
        .set_sidebar_width_px(999.0);
    let clean: UserPreferences = dirty.sanitized();
    assert_eq!(clean.get_design_scheme(), "linear");
    assert!(clean.is_dark_mode());
    assert_eq!(clean.get_sidebar_width_px(), MAX_SIDEBAR_WIDTH_PX);
    let partial: UserPreferences =
        from_str::<UserPreferences>(r#"{"design_scheme":"cupertino","theme_mode":"dark"}"#)
            .unwrap();
    assert_eq!(partial.get_design_scheme(), "cupertino");
    assert!(partial.is_dark_mode());
    assert_eq!(partial.get_sidebar_width_px(), DEFAULT_SIDEBAR_WIDTH_PX);
    assert!(partial.get_default_left_pane_open());
    assert_eq!(DEFAULT_AUTO_COMPACT_THRESHOLD_PCT, 90);
    assert_eq!(DEFAULT_AUTO_COMPACT_KEEP_RATIO_PCT, 10);
    assert_eq!(DEFAULT_MAX_SUBAGENTS, 8);
    assert_eq!(DEFAULT_MAX_TOOL_CALLS, 1_024_000);
    assert_eq!(defaults.get_auto_compact_threshold_pct(), 90);
    assert_eq!(defaults.get_auto_compact_keep_ratio_pct(), 10);
    assert_eq!(defaults.get_max_subagents(), 8);
    assert_eq!(defaults.get_max_tool_calls(), 1_024_000);
    assert_eq!(
        partial.get_auto_compact_enabled(),
        DEFAULT_AUTO_COMPACT_ENABLED
    );
    assert_eq!(
        partial.get_auto_compact_threshold_pct(),
        DEFAULT_AUTO_COMPACT_THRESHOLD_PCT
    );
    assert_eq!(
        partial.get_auto_compact_keep_ratio_pct(),
        DEFAULT_AUTO_COMPACT_KEEP_RATIO_PCT
    );
    assert_eq!(partial.get_max_tool_calls(), DEFAULT_MAX_TOOL_CALLS);
    let legacy_with_override: UserPreferences = from_str::<UserPreferences>(
        r#"{"design_scheme":"linear","theme_mode":"dark","context_window_override_tokens":64000}"#,
    )
    .unwrap();
    assert_eq!(legacy_with_override.get_design_scheme(), "linear");
    assert!(legacy_with_override.is_dark_mode());
    let mut bounds_low: UserPreferences = defaults.clone();
    let _: &mut UserPreferences = bounds_low
        .set_auto_compact_threshold_pct(5)
        .set_auto_compact_keep_ratio_pct(1)
        .set_max_tool_calls(0)
        .set_max_subagents(0);
    let clean_low: UserPreferences = bounds_low.sanitized();
    assert_eq!(
        clean_low.get_auto_compact_threshold_pct(),
        MIN_AUTO_COMPACT_THRESHOLD_PCT
    );
    assert_eq!(
        clean_low.get_auto_compact_keep_ratio_pct(),
        MIN_AUTO_COMPACT_KEEP_RATIO_PCT
    );
    assert_eq!(clean_low.get_max_tool_calls(), MIN_MAX_TOOL_CALLS);
    assert_eq!(clean_low.get_max_subagents(), MIN_MAX_SUBAGENTS);
    let mut bounds_high: UserPreferences = defaults;
    let _: &mut UserPreferences = bounds_high
        .set_auto_compact_threshold_pct(100)
        .set_auto_compact_keep_ratio_pct(100)
        .set_max_tool_calls(usize::MAX)
        .set_max_subagents(255);
    let clean_high: UserPreferences = bounds_high.sanitized();
    assert_eq!(
        clean_high.get_auto_compact_threshold_pct(),
        MAX_AUTO_COMPACT_THRESHOLD_PCT
    );
    assert_eq!(
        clean_high.get_auto_compact_keep_ratio_pct(),
        MAX_AUTO_COMPACT_KEEP_RATIO_PCT
    );
    assert_eq!(clean_high.get_max_tool_calls(), MAX_MAX_TOOL_CALLS);
    assert_eq!(clean_high.get_max_subagents(), MAX_MAX_SUBAGENTS);
}

#[test]
fn app_locale_defaults_to_auto_and_roundtrips_json() {
    let defaults: UserPreferences = UserPreferences::default();
    assert_eq!(defaults.get_ui_locale(), AppLocale::Auto);
    assert_eq!(AppLocale::Auto.tag(), LOCALE_TAG_AUTO);
    assert_eq!(AppLocale::En.tag(), LOCALE_TAG_EN);
    assert_eq!(AppLocale::ZhCn.tag(), LOCALE_TAG_ZH_CN);
    assert_eq!(AppLocale::ZhTw.tag(), LOCALE_TAG_ZH_TW);
    assert_eq!(AppLocale::Ja.tag(), LOCALE_TAG_JA);
    assert_eq!(AppLocale::Ko.tag(), LOCALE_TAG_KO);
    assert_eq!(AppLocale::Es.tag(), LOCALE_TAG_ES);
    assert_eq!(AppLocale::Fr.tag(), LOCALE_TAG_FR);
    assert_eq!(AppLocale::De.tag(), LOCALE_TAG_DE);
    assert_eq!(AppLocale::Pt.tag(), LOCALE_TAG_PT);
    assert_eq!(AppLocale::Ru.tag(), LOCALE_TAG_RU);
    assert_eq!(AppLocale::Ar.tag(), LOCALE_TAG_AR);
    assert!(AppLocale::Ar.is_rtl());
    assert!(!AppLocale::En.is_rtl());
    assert_eq!(AppLocale::all_concrete().len(), 11);
    assert_eq!(AppLocale::all_picker().len(), 12);
    assert_eq!(AppLocale::all_picker()[0], AppLocale::Auto);
    let legacy: UserPreferences =
        from_str::<UserPreferences>(r#"{"design_scheme":"shadcn","theme_mode":"light"}"#).unwrap();
    assert_eq!(legacy.get_ui_locale(), AppLocale::Auto);
    let mut customized: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = customized.set_ui_locale(AppLocale::ZhCn);
    let raw: String = to_string(&customized).unwrap();
    let roundtripped: UserPreferences = from_str::<UserPreferences>(&raw).unwrap();
    assert_eq!(roundtripped.get_ui_locale(), AppLocale::ZhCn);
}

#[test]
fn chat_output_level_defaults_filters_cycles_and_roundtrips_backward_compat() {
    let defaults: UserPreferences = UserPreferences::default();
    assert_eq!(defaults.get_output_level(), ChatOutputLevel::AiOnly);
    assert!(ChatOutputLevel::FullProcess.shows_reasoning());
    assert!(ChatOutputLevel::FullProcess.shows_tool_calls());
    assert!(ChatOutputLevel::FullProcess.shows_message_tokens());
    assert!(!ChatOutputLevel::ToolCalls.shows_reasoning());
    assert!(ChatOutputLevel::ToolCalls.shows_tool_calls());
    assert!(!ChatOutputLevel::ToolCalls.shows_message_tokens());
    assert!(!ChatOutputLevel::AiOnly.shows_reasoning());
    assert!(!ChatOutputLevel::AiOnly.shows_tool_calls());
    assert!(!ChatOutputLevel::AiOnly.shows_message_tokens());
    assert_eq!(ChatOutputLevel::AiOnly.to_index(), 0);
    assert_eq!(ChatOutputLevel::ToolCalls.to_index(), 1);
    assert_eq!(ChatOutputLevel::FullProcess.to_index(), 2);
    assert_eq!(ChatOutputLevel::from_index(0), ChatOutputLevel::AiOnly);
    assert_eq!(ChatOutputLevel::from_index(1), ChatOutputLevel::ToolCalls);
    assert_eq!(ChatOutputLevel::from_index(2), ChatOutputLevel::FullProcess);
    assert_eq!(
        ChatOutputLevel::from_index(99),
        ChatOutputLevel::FullProcess
    );
    assert_eq!(
        ChatOutputLevel::FullProcess.next(),
        ChatOutputLevel::ToolCalls
    );
    assert_eq!(ChatOutputLevel::ToolCalls.next(), ChatOutputLevel::AiOnly);
    assert_eq!(ChatOutputLevel::AiOnly.next(), ChatOutputLevel::FullProcess);
    let legacy: UserPreferences =
        from_str::<UserPreferences>(r#"{"design_scheme":"shadcn","theme_mode":"dark"}"#).unwrap();
    assert_eq!(legacy.get_output_level(), ChatOutputLevel::AiOnly);
    let mut customized: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = customized.set_output_level(ChatOutputLevel::AiOnly);
    let raw: String = to_string(&customized).unwrap();
    assert!(raw.contains("\"output_level\":\"ai_only\""));
    let roundtripped: UserPreferences = from_str::<UserPreferences>(&raw).unwrap();
    assert_eq!(roundtripped.get_output_level(), ChatOutputLevel::AiOnly);
}

#[test]
fn preferences_defaults_and_partial_json_roundtrip_with_quiet_ux() {
    let defaults: UserPreferences = UserPreferences::default();
    let encoded: String = to_string(&defaults).unwrap();
    let decoded: UserPreferences = from_str(&encoded).unwrap();
    assert_eq!(decoded, defaults);
    let empty: UserPreferences = from_str("{}").unwrap();
    assert_eq!(empty, defaults);
    assert_eq!(ChatOutputLevel::default(), ChatOutputLevel::AiOnly);
    assert_eq!(
        TelemetryVisibility::default(),
        TelemetryVisibility::new(false, false, false, false)
    );
    let partial: UserPreferences = from_str(
        r#"{"default_right_pane_open":true,"output_level":"full_process","telemetry":{"show_message_tokens":true}}"#,
    )
    .unwrap();
    assert!(partial.get_default_right_pane_open());
    assert_eq!(partial.get_output_level(), ChatOutputLevel::FullProcess);
    assert!(partial.get_telemetry().get_show_message_tokens());
    assert!(!partial.get_telemetry().get_show_composer_telemetry());
    assert!(!partial.get_telemetry().get_show_elapsed_time());
    assert!(!partial.get_telemetry().get_show_active_skills_badge());
    let partial_encoded: String = to_string(&partial).unwrap();
    let partial_decoded: UserPreferences = from_str(&partial_encoded).unwrap();
    assert_eq!(partial_decoded, partial);
}

#[test]
fn preferences_preserve_legacy_verbose_opt_ins_and_reject_invalid_values() {
    let legacy: UserPreferences = from_str(
        r#"{"default_left_pane_open":false,"default_right_pane_open":true,"output_level":"full_process","telemetry":{"show_composer_telemetry":true,"show_message_tokens":true,"show_elapsed_time":true,"show_active_skills_badge":true}}"#,
    )
    .unwrap();
    assert!(!legacy.get_default_left_pane_open());
    assert!(legacy.get_default_right_pane_open());
    assert_eq!(legacy.get_output_level(), ChatOutputLevel::FullProcess);
    let telemetry: TelemetryVisibility = legacy.get_telemetry();
    assert!(telemetry.get_show_composer_telemetry());
    assert!(telemetry.get_show_message_tokens());
    assert!(telemetry.get_show_elapsed_time());
    assert!(telemetry.get_show_active_skills_badge());
    let encoded: String = to_string(&legacy).unwrap();
    let decoded: UserPreferences = from_str(&encoded).unwrap();
    assert_eq!(decoded, legacy);
    let invalid: [&str; 3] = [
        r#"{"output_level":"everything"}"#,
        r#"{"telemetry":{"show_message_tokens":"yes"}}"#,
        r#"{"ui_locale":"not-a-locale"}"#,
    ];
    for raw in invalid {
        assert!(from_str::<UserPreferences>(raw).is_err(), "{raw}");
    }
}

#[test]
fn preferences_sanitize_empty_unknown_and_non_finite_values() {
    let mut dirty: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = dirty
        .set_design_scheme("  ".to_string())
        .set_theme_mode("unknown".to_string());
    let clean: UserPreferences = dirty.sanitized();
    assert_eq!(clean.get_design_scheme(), DEFAULT_DESIGN_SCHEME);
    assert_eq!(clean.get_theme_mode(), THEME_MODE_SYSTEM);
    assert!(clean.is_system_mode());
    assert!(!clean.is_light_mode());
    assert!(!clean.is_dark_mode());
    let mut explicit_light: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = explicit_light.set_theme_mode(" LIGHT ".to_string());
    let clean_light: UserPreferences = explicit_light.sanitized();
    assert_eq!(clean_light.get_theme_mode(), THEME_MODE_LIGHT);
    assert!(clean_light.is_light_mode());
    assert!(!clean_light.is_system_mode());
    let widths: [(f32, f32); 4] = [
        (f32::NAN, DEFAULT_SIDEBAR_WIDTH_PX),
        (f32::INFINITY, DEFAULT_SIDEBAR_WIDTH_PX),
        (MIN_SIDEBAR_WIDTH_PX - 50.0, MIN_SIDEBAR_WIDTH_PX),
        (MAX_SIDEBAR_WIDTH_PX + 50.0, MAX_SIDEBAR_WIDTH_PX),
    ];
    for (raw, expected) in widths {
        let mut candidate: UserPreferences = UserPreferences::default();
        let _: &mut UserPreferences = candidate
            .set_sidebar_width_px(raw)
            .set_theme_mode("  DARK  ".to_string());
        let sanitized: UserPreferences = candidate.sanitized();
        assert_eq!(sanitized.get_sidebar_width_px(), expected);
        assert!(sanitized.is_dark_mode());
    }
}

#[test]
fn preference_enum_helpers_cover_locale_aliases_and_layout_presets() {
    let locales: [(&str, Option<AppLocale>); 18] = [
        ("", None),
        (" AUTO ", Some(AppLocale::Auto)),
        ("EN", Some(AppLocale::En)),
        ("zh_TW", Some(AppLocale::ZhTw)),
        ("zh-HK", Some(AppLocale::ZhTw)),
        ("zh-MO", Some(AppLocale::ZhTw)),
        ("zh-Hant", Some(AppLocale::ZhTw)),
        ("zh", Some(AppLocale::ZhCn)),
        ("zh-CN", Some(AppLocale::ZhCn)),
        ("zh-Hans", Some(AppLocale::ZhCn)),
        ("ja", Some(AppLocale::Ja)),
        ("ko", Some(AppLocale::Ko)),
        ("es", Some(AppLocale::Es)),
        ("fr", Some(AppLocale::Fr)),
        ("de", Some(AppLocale::De)),
        ("pt", Some(AppLocale::Pt)),
        ("ru", Some(AppLocale::Ru)),
        ("unknown", None),
    ];
    for (raw, expected) in locales {
        assert_eq!(AppLocale::from_tag_loose(raw), expected, "{raw}");
    }
    assert_eq!(FontScalePreset::Scale100.factor(), FONT_SCALE_100_FACTOR);
    assert_eq!(
        ReadingLaneWidth::Standard.max_width_px(),
        Some(READING_LANE_STANDARD_PX)
    );
    assert_eq!(
        ReadingLaneWidth::Wide.max_width_px(),
        Some(READING_LANE_WIDE_PX)
    );
}

#[test]
fn client_control_set_theme_accepts_system_light_dark_toggle_and_rejects_invalid() {
    for mode in [
        THEME_MODE_SYSTEM,
        THEME_MODE_LIGHT,
        THEME_MODE_DARK,
        THEME_MODE_TOGGLE,
    ] {
        let payload: String = format!(r#"{{"mode":"{mode}"}}"#);
        let parsed: Result<ClientControlAction, String> =
            ClientControlAction::from_tool_call(TOOL_CLIENT_SET_THEME, &payload);
        assert!(parsed.is_ok(), "mode {mode} should parse: {parsed:?}");
    }
    let bad: Result<ClientControlAction, String> =
        ClientControlAction::from_tool_call(TOOL_CLIENT_SET_THEME, r#"{"mode":"sepia"}"#);
    assert!(bad.is_err());
    let patch_ok: Result<ClientControlAction, String> = ClientControlAction::from_tool_call(
        TOOL_CLIENT_UPDATE_PREFERENCES,
        r#"{"theme_mode":"system"}"#,
    );
    assert!(patch_ok.is_ok());
}

#[test]
fn user_preferences_sandbox_fields_default_sanitize_and_roundtrip() {
    let defaults: UserPreferences = UserPreferences::default();
    assert!(defaults.get_allowed_workspace_roots().is_empty());
    assert_eq!(defaults.get_sandbox_mode(), DEFAULT_SANDBOX_MODE);
    assert!(defaults.get_sandbox_allowed_read_paths().is_empty());
    assert!(defaults.get_sandbox_allowed_write_paths().is_empty());
    assert!(defaults.get_sandbox_denied_paths().is_empty());
    assert_eq!(defaults.get_sandbox_network(), DEFAULT_SANDBOX_NETWORK);
    assert!(defaults.get_sandbox_require_os_isolation());
    let legacy: UserPreferences = from_str::<UserPreferences>(r#"{"theme_mode":"dark"}"#).unwrap();
    assert_eq!(legacy.get_sandbox_mode(), DEFAULT_SANDBOX_MODE);
    assert_eq!(legacy.get_sandbox_network(), DEFAULT_SANDBOX_NETWORK);
    assert!(legacy.get_sandbox_require_os_isolation());
    let mut dirty: UserPreferences = defaults;
    let _: &mut UserPreferences = dirty
        .set_allowed_workspace_roots(vec![
            " /tmp/ws ".to_string(),
            String::new(),
            "/tmp/bad\0root".to_string(),
            "/tmp/ws".to_string(),
        ])
        .set_sandbox_mode(" READ-ONLY ".to_string())
        .set_sandbox_allowed_read_paths(vec![" /tmp/ro ".to_string(), "/tmp/ro".to_string()])
        .set_sandbox_allowed_write_paths(vec![" /tmp/rw ".to_string()])
        .set_sandbox_denied_paths(vec![" /tmp/ws/secret ".to_string()])
        .set_sandbox_network("  loopback_only  ".to_string())
        .set_sandbox_require_os_isolation(false);
    let clean: UserPreferences = dirty.sanitized();
    assert_eq!(
        clean.get_allowed_workspace_roots(),
        &vec!["/tmp/ws".to_string()]
    );
    assert_eq!(clean.get_sandbox_mode(), "read_only");
    assert_eq!(
        clean.get_sandbox_allowed_read_paths(),
        &vec!["/tmp/ro".to_string()]
    );
    assert_eq!(
        clean.get_sandbox_allowed_write_paths(),
        &vec!["/tmp/rw".to_string()]
    );
    assert_eq!(
        clean.get_sandbox_denied_paths(),
        &vec!["/tmp/ws/secret".to_string()]
    );
    assert_eq!(clean.get_sandbox_network(), "loopback_only");
    assert!(!clean.get_sandbox_require_os_isolation());
    let encoded: String = to_string(&clean).unwrap();
    let decoded: UserPreferences = from_str::<UserPreferences>(&encoded).unwrap();
    assert_eq!(decoded, clean);
    let mut invalid: UserPreferences = clean;
    let _: &mut UserPreferences = invalid
        .set_sandbox_mode("bogus_mode".to_string())
        .set_sandbox_network("   ".to_string());
    let reset: UserPreferences = invalid.sanitized();
    assert_eq!(reset.get_sandbox_mode(), DEFAULT_SANDBOX_MODE);
    assert_eq!(reset.get_sandbox_network(), DEFAULT_SANDBOX_NETWORK);
}

#[test]
fn user_preferences_pinned_sidebar_plugin_ids_default_empty_sanitize_and_roundtrip() {
    let defaults: UserPreferences = UserPreferences::default();
    assert!(defaults.get_pinned_sidebar_plugin_ids().is_empty());
    let legacy: UserPreferences = from_str::<UserPreferences>(r#"{"theme_mode":"light"}"#).unwrap();
    assert!(legacy.get_pinned_sidebar_plugin_ids().is_empty());
    let mut dirty: UserPreferences = defaults;
    let _: &mut UserPreferences = dirty.set_pinned_sidebar_plugin_ids(vec![
        " builtin.memory ".to_string(),
        String::new(),
        "bad\0id".to_string(),
        "builtin.memory".to_string(),
        "builtin.analytics".to_string(),
    ]);
    let clean: UserPreferences = dirty.sanitized();
    assert_eq!(
        clean.get_pinned_sidebar_plugin_ids(),
        &vec![
            "builtin.memory".to_string(),
            "builtin.analytics".to_string(),
        ]
    );
    let encoded: String = to_string(&clean).unwrap();
    let decoded: UserPreferences = from_str::<UserPreferences>(&encoded).unwrap();
    assert_eq!(decoded, clean);
}
