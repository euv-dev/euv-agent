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
    assert_eq!(
        partial.get_context_window_override_tokens(),
        DEFAULT_CONTEXT_WINDOW_OVERRIDE_TOKENS
    );
    let mut bounds_low: UserPreferences = defaults.clone();
    let _: &mut UserPreferences = bounds_low
        .set_auto_compact_threshold_pct(5)
        .set_auto_compact_keep_recent_turns(0)
        .set_context_window_override_tokens(128);
    let clean_low: UserPreferences = bounds_low.sanitized();
    assert_eq!(
        clean_low.get_auto_compact_threshold_pct(),
        MIN_AUTO_COMPACT_THRESHOLD_PCT
    );
    assert_eq!(
        clean_low.get_auto_compact_keep_recent_turns(),
        MIN_AUTO_COMPACT_KEEP_RECENT_TURNS
    );
    assert_eq!(
        clean_low.get_context_window_override_tokens(),
        MIN_CONTEXT_WINDOW_OVERRIDE_TOKENS
    );
    let mut bounds_high: UserPreferences = defaults;
    let _: &mut UserPreferences = bounds_high
        .set_auto_compact_threshold_pct(100)
        .set_auto_compact_keep_recent_turns(999)
        .set_context_window_override_tokens(9_999_999);
    let clean_high: UserPreferences = bounds_high.sanitized();
    assert_eq!(
        clean_high.get_auto_compact_threshold_pct(),
        MAX_AUTO_COMPACT_THRESHOLD_PCT
    );
    assert_eq!(
        clean_high.get_auto_compact_keep_recent_turns(),
        MAX_AUTO_COMPACT_KEEP_RECENT_TURNS
    );
    assert_eq!(
        clean_high.get_context_window_override_tokens(),
        MAX_CONTEXT_WINDOW_OVERRIDE_TOKENS
    );
}
