use super::*;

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
    assert!(defaults.get_telemetry().get_show_composer_telemetry());
    assert_eq!(FontScalePreset::Scale90.factor(), FONT_SCALE_90_FACTOR);
    assert_eq!(FontScalePreset::Scale110.factor(), FONT_SCALE_110_FACTOR);
    assert_eq!(
        ReadingLaneWidth::Narrow.max_width_px(),
        Some(READING_LANE_NARROW_PX)
    );
    assert_eq!(ReadingLaneWidth::Full.max_width_px(), None);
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
    assert_eq!(
        partial.get_auto_compact_enabled(),
        DEFAULT_AUTO_COMPACT_ENABLED
    );
    assert_eq!(
        partial.get_auto_compact_threshold_pct(),
        DEFAULT_AUTO_COMPACT_THRESHOLD_PCT
    );
    assert_eq!(
        partial.get_auto_compact_keep_recent_turns(),
        DEFAULT_AUTO_COMPACT_KEEP_RECENT_TURNS
    );
    let legacy_with_override: UserPreferences = from_str::<UserPreferences>(
        r#"{"design_scheme":"linear","theme_mode":"dark","context_window_override_tokens":64000}"#,
    )
    .unwrap();
    assert_eq!(legacy_with_override.get_design_scheme(), "linear");
    assert!(legacy_with_override.is_dark_mode());
    let mut bounds_low: UserPreferences = defaults.clone();
    let _: &mut UserPreferences = bounds_low
        .set_auto_compact_threshold_pct(5)
        .set_auto_compact_keep_recent_turns(0);
    let clean_low: UserPreferences = bounds_low.sanitized();
    assert_eq!(
        clean_low.get_auto_compact_threshold_pct(),
        MIN_AUTO_COMPACT_THRESHOLD_PCT
    );
    assert_eq!(
        clean_low.get_auto_compact_keep_recent_turns(),
        MIN_AUTO_COMPACT_KEEP_RECENT_TURNS
    );
    let mut bounds_high: UserPreferences = defaults;
    let _: &mut UserPreferences = bounds_high
        .set_auto_compact_threshold_pct(100)
        .set_auto_compact_keep_recent_turns(999);
    let clean_high: UserPreferences = bounds_high.sanitized();
    assert_eq!(
        clean_high.get_auto_compact_threshold_pct(),
        MAX_AUTO_COMPACT_THRESHOLD_PCT
    );
    assert_eq!(
        clean_high.get_auto_compact_keep_recent_turns(),
        MAX_AUTO_COMPACT_KEEP_RECENT_TURNS
    );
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
    assert_eq!(defaults.get_output_level(), ChatOutputLevel::FullProcess);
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
    assert_eq!(legacy.get_output_level(), ChatOutputLevel::FullProcess);
    let mut customized: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = customized.set_output_level(ChatOutputLevel::AiOnly);
    let raw: String = to_string(&customized).unwrap();
    assert!(raw.contains("\"output_level\":\"ai_only\""));
    let roundtripped: UserPreferences = from_str::<UserPreferences>(&raw).unwrap();
    assert_eq!(roundtripped.get_output_level(), ChatOutputLevel::AiOnly);
}
