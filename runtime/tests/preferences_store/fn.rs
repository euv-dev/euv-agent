use super::*;

#[test]
fn preferences_store_round_trips_and_sanitizes_bounds() {
    let root: PathBuf = make_temp_dir("prefs-store");
    let def_path: PathBuf = default_preferences_path();
    assert!(def_path.to_string_lossy().ends_with(PREFERENCES_FILE_NAME));
    let missing_path: PathBuf = root.join("missing/preferences.json");
    let defaults: UserPreferences = load_user_preferences(&missing_path);
    assert_eq!(defaults, UserPreferences::default().sanitized());
    assert!(defaults.get_custom_system_persona().is_empty());
    let mut custom: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = custom
        .set_design_scheme("  LINEAR  ".to_string())
        .set_theme_mode("DARK".to_string())
        .set_density(UiDensity::Compact)
        .set_corner_radius(CornerRadiusPreset::Rounded)
        .set_font_scale(FontScalePreset::Scale110)
        .set_sidebar_width_px(999.0)
        .set_reading_lane_width(ReadingLaneWidth::Wide)
        .set_custom_system_persona("Be concise and cite files.".to_string())
        .set_reduced_motion(true);
    let saved_path: PathBuf = root.join(".euv-agent/preferences.json");
    save_user_preferences(&saved_path, &custom).unwrap();
    let loaded: UserPreferences = load_user_preferences(&saved_path);
    assert_eq!(loaded.get_design_scheme(), "linear");
    assert!(loaded.is_dark_mode());
    assert_eq!(loaded.get_density(), UiDensity::Compact);
    assert_eq!(loaded.get_corner_radius(), CornerRadiusPreset::Rounded);
    assert_eq!(loaded.get_font_scale(), FontScalePreset::Scale110);
    assert_eq!(loaded.get_sidebar_width_px(), MAX_SIDEBAR_WIDTH_PX);
    assert_eq!(loaded.get_reading_lane_width(), ReadingLaneWidth::Wide);
    assert_eq!(
        loaded.get_custom_system_persona(),
        "Be concise and cite files."
    );
    assert!(loaded.get_reduced_motion());
    let raw_low_path: PathBuf = root.join("low.json");
    fs::write(
        &raw_low_path,
        r#"{"design_scheme":"   ","theme_mode":"midnight","sidebar_width_px":12.0}"#,
    )
    .unwrap();
    let low_loaded: UserPreferences = load_user_preferences(&raw_low_path);
    assert_eq!(low_loaded.get_design_scheme(), DEFAULT_DESIGN_SCHEME);
    assert!(!low_loaded.is_dark_mode());
    assert_eq!(low_loaded.get_sidebar_width_px(), MIN_SIDEBAR_WIDTH_PX);
    let corrupt_path: PathBuf = root.join("corrupt.json");
    fs::write(&corrupt_path, "{broken-json").unwrap();
    let corrupt_loaded: UserPreferences = load_user_preferences(&corrupt_path);
    assert_eq!(corrupt_loaded, UserPreferences::default().sanitized());
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}
