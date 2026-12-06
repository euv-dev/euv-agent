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
}
