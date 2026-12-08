use super::*;

#[test]
fn chrome_scroll_auto_hide_tracker_hysteresis_and_guards() {
    let mut tracker: ChromeScrollAutoHideTracker = ChromeScrollAutoHideTracker::default();
    assert_eq!(tracker.on_scroll(20.0, 12.0, false, true, false), None);
    assert_eq!(tracker.on_scroll(40.0, 20.0, false, true, false), None);
    assert_eq!(
        tracker.on_scroll(64.0, 24.0, false, true, false),
        Some(true)
    );
    assert_eq!(tracker.on_scroll(56.0, -8.0, true, true, false), None);
    assert_eq!(
        tracker.on_scroll(40.0, -16.0, true, true, false),
        Some(false)
    );
    assert_eq!(
        tracker.on_scroll(80.0, 40.0, false, true, false),
        Some(true)
    );
    assert_eq!(
        tracker.on_scroll(12.0, -68.0, true, true, false),
        Some(false)
    );
    assert_eq!(tracker.on_scroll(100.0, 50.0, false, false, false), None);
    assert_eq!(
        tracker.on_scroll(100.0, 50.0, true, false, false),
        Some(false)
    );
    assert_eq!(
        tracker.on_scroll(100.0, 50.0, true, true, true),
        Some(false)
    );
}

#[test]
fn scroll_to_hide_chrome_hides_topbar_and_composer_and_passes_audit_across_viewports() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("chrome-hide-home");
    let ws: PathBuf = make_app_temp_dir("chrome-hide-ws");
    seed_sample_workspace(&ws);
    let matrix: [(PlatformKind, u32, u32, bool); 6] = [
        (PlatformKind::Ios, 320, 640, false),
        (PlatformKind::Ios, 390, 844, true),
        (PlatformKind::IpadOs, 768, 1024, false),
        (PlatformKind::MacOs, 1280, 800, false),
        (PlatformKind::MacOs, 1280, 800, true),
        (PlatformKind::MacOs, 1920, 1080, false),
    ];
    for (idx_vp, (platform, width, height, dark_mode)) in matrix.into_iter().enumerate() {
        let iter_home: PathBuf = home.join(format!("vp-{idx_vp}"));
        reset_reactive_runtime();
        let spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            width,
            height,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let (mut app, state): (App, AgentClientState) =
            create_agent_app_for_platform_with_home(spec, Some(iter_home)).unwrap();
        if dark_mode != state.get_user_preferences().get_untracked().is_dark_mode() {
            state.toggle_theme_mode();
        }
        assert!(
            state
                .get_user_preferences()
                .get_untracked()
                .get_auto_hide_chrome_on_scroll()
        );
        for idx in 0..8 {
            state.push_chat_turn(
                ChatRole::User,
                CHAT_AUTHOR_USER,
                format!("Scroll test message {idx} with enough text to fill reading space."),
                Vec::new(),
            );
        }
        let _: FrameStats = settle_app_animations(&mut app);
        assert!(!state.get_chrome_hidden().get_untracked());

        state.handle_chat_scroll(0.0, 0.0, false, false);
        state.handle_chat_scroll(64.0, 64.0, false, false);
        assert!(
            state.get_chrome_hidden().get_untracked(),
            "chrome must hide on downward scroll past threshold at {width}x{height}"
        );
        let _: FrameStats = settle_app_animations(&mut app);
        let hidden_report: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            hidden_report.get_error_count(),
            0,
            "hidden chrome audit failed at {width}x{height} dark={dark_mode}: {:?}",
            hidden_report.get_findings()
        );

        state.handle_chat_scroll(40.0, -24.0, false, false);
        assert!(
            !state.get_chrome_hidden().get_untracked(),
            "chrome must reveal on upward scroll"
        );
        let _: FrameStats = settle_app_animations(&mut app);
        let visible_report: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            visible_report.get_error_count(),
            0,
            "visible chrome audit failed at {width}x{height} dark={dark_mode}: {:?}",
            visible_report.get_findings()
        );

        state.handle_chat_scroll(96.0, 56.0, false, false);
        assert!(state.get_chrome_hidden().get_untracked());
        state.handle_chat_scroll(96.0, 0.0, true, false);
        assert!(
            !state.get_chrome_hidden().get_untracked(),
            "keyboard open must immediately reveal chrome"
        );

        state.handle_chat_scroll(140.0, 44.0, false, false);
        assert!(state.get_chrome_hidden().get_untracked());
        let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
        let _: &mut UserPreferences = prefs.set_auto_hide_chrome_on_scroll(false);
        state.update_preferences(prefs);
        assert!(
            !state.get_chrome_hidden().get_untracked(),
            "disabling auto_hide_chrome_on_scroll must reveal chrome"
        );
        state.handle_chat_scroll(200.0, 60.0, false, false);
        assert!(
            !state.get_chrome_hidden().get_untracked(),
            "chrome must remain visible when preference is off"
        );
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}
