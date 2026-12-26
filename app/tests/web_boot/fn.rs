use super::*;

#[test]
fn web_dom_key_mapping_covers_navigation_shortcuts_modifiers_and_text() {
    assert_eq!(map_web_dom_key("Enter", "Enter"), KeyCode::Enter);
    assert_eq!(
        map_web_dom_key("Backspace", "Backspace"),
        KeyCode::Backspace
    );
    assert_eq!(map_web_dom_key("Delete", "Delete"), KeyCode::Delete);
    assert_eq!(map_web_dom_key("Escape", "Escape"), KeyCode::Escape);
    assert_eq!(map_web_dom_key("Tab", "Tab"), KeyCode::Tab);
    assert_eq!(map_web_dom_key(" ", "Space"), KeyCode::Space);
    assert_eq!(map_web_dom_key(" ", ""), KeyCode::Space);
    assert_eq!(
        map_web_dom_key("ArrowLeft", "ArrowLeft"),
        KeyCode::ArrowLeft
    );
    assert_eq!(
        map_web_dom_key("ArrowRight", "ArrowRight"),
        KeyCode::ArrowRight
    );
    assert_eq!(map_web_dom_key("ArrowUp", "ArrowUp"), KeyCode::ArrowUp);
    assert_eq!(
        map_web_dom_key("ArrowDown", "ArrowDown"),
        KeyCode::ArrowDown
    );
    assert_eq!(map_web_dom_key("Home", "Home"), KeyCode::Home);
    assert_eq!(map_web_dom_key("End", "End"), KeyCode::End);
    assert_eq!(map_web_dom_key("PageUp", "PageUp"), KeyCode::PageUp);
    assert_eq!(map_web_dom_key("PageDown", "PageDown"), KeyCode::PageDown);
    assert_eq!(map_web_dom_key("ArrowLeft", ""), KeyCode::ArrowLeft);
    assert_eq!(map_web_dom_key("ArrowRight", ""), KeyCode::ArrowRight);
    assert_eq!(map_web_dom_key("ArrowUp", ""), KeyCode::ArrowUp);
    assert_eq!(map_web_dom_key("ArrowDown", ""), KeyCode::ArrowDown);
    assert_eq!(map_web_dom_key("Home", ""), KeyCode::Home);
    assert_eq!(map_web_dom_key("End", ""), KeyCode::End);
    assert_eq!(map_web_dom_key("PageUp", ""), KeyCode::PageUp);
    assert_eq!(map_web_dom_key("PageDown", ""), KeyCode::PageDown);
    assert_eq!(map_web_dom_key("k", "KeyK"), KeyCode::Character('k'));
    assert_eq!(map_web_dom_key("ƒ", "KeyF"), KeyCode::Character('f'));
    assert_eq!(map_web_dom_key("®", "KeyR"), KeyCode::Character('r'));
    assert_eq!(map_web_dom_key("∑", "KeyW"), KeyCode::Character('w'));
    assert_eq!(map_web_dom_key("a", "KeyA"), KeyCode::Character('a'));
    assert_eq!(map_web_dom_key("c", "KeyC"), KeyCode::Character('c'));
    assert_eq!(map_web_dom_key("v", "KeyV"), KeyCode::Character('v'));
    assert_eq!(map_web_dom_key("x", "KeyX"), KeyCode::Character('x'));
    assert_eq!(map_web_dom_key("z", "KeyZ"), KeyCode::Character('z'));
    assert_eq!(map_web_dom_key("y", "KeyY"), KeyCode::Character('y'));
    assert_eq!(map_web_dom_key("Shift", "ShiftLeft"), KeyCode::Unknown);
    assert_eq!(map_web_dom_key("Shift", "ShiftRight"), KeyCode::Unknown);
    assert_eq!(map_web_dom_key("Alt", "AltLeft"), KeyCode::Unknown);
    assert_eq!(map_web_dom_key("Alt", "AltRight"), KeyCode::Unknown);
    assert_eq!(map_web_dom_key("Control", "ControlLeft"), KeyCode::Unknown);
    assert_eq!(map_web_dom_key("Control", "ControlRight"), KeyCode::Unknown);
    assert_eq!(map_web_dom_key("Meta", "MetaLeft"), KeyCode::Unknown);
    assert_eq!(map_web_dom_key("Meta", "MetaRight"), KeyCode::Unknown);
    assert_eq!(map_web_dom_key("CapsLock", "CapsLock"), KeyCode::Unknown);
    assert_eq!(map_web_dom_key("q", ""), KeyCode::Character('q'));
    assert_eq!(map_web_dom_key("Dead", ""), KeyCode::Unknown);
}

#[test]
fn web_ime_and_text_input_guards_prevent_duplicate_or_shortcut_text() {
    assert!(web_is_ime_composition_key(true, "a", 65));
    assert!(web_is_ime_composition_key(false, "Process", 0));
    assert!(web_is_ime_composition_key(false, "a", 229));
    assert!(!web_is_ime_composition_key(false, "a", 65));
    let plain: Modifiers = Modifiers::new(false, false, false, false);
    let shifted: Modifiers = Modifiers::new(true, false, false, false);
    let ctrl: Modifiers = Modifiers::new(false, true, false, false);
    let meta: Modifiers = Modifiers::new(false, false, false, true);
    assert!(web_should_dispatch_text_input(false, plain, "h"));
    assert!(web_should_dispatch_text_input(false, shifted, "H"));
    assert!(!web_should_dispatch_text_input(true, plain, "h"));
    assert!(!web_should_dispatch_text_input(false, ctrl, "c"));
    assert!(!web_should_dispatch_text_input(false, meta, "k"));
    assert!(!web_should_dispatch_text_input(false, plain, "Enter"));
    assert!(!web_should_dispatch_text_input(false, plain, "ArrowLeft"));
    assert!(!web_should_dispatch_text_input(false, plain, "F12"));
    assert!(!web_should_dispatch_text_input(false, plain, "Dead"));
    assert!(!web_should_dispatch_text_input(false, plain, "\u{0007}"));
    assert!(!web_should_dispatch_text_input(false, plain, ""));
    assert!(web_should_dispatch_text_input(false, plain, "❤\u{fe0f}"));
    assert!(web_should_dispatch_text_input(false, plain, "👩\u{200d}💻"));
    assert!(web_should_dispatch_text_input(false, plain, "👍\u{1f3fd}"));
    assert!(web_should_dispatch_text_input(
        false,
        plain,
        "1\u{fe0f}\u{20e3}"
    ));
    assert!(web_should_dispatch_text_input(false, plain, "e\u{0301}"));
    assert!(!web_should_dispatch_text_input(true, plain, "❤\u{fe0f}"));
    assert!(!web_should_dispatch_text_input(false, ctrl, "❤\u{fe0f}"));
    assert_eq!(
        parse_web_ime_rect_csv("12.5, 24.0, 2.0, 18.5"),
        Some((12.5, 24.0, 2.0, 18.5))
    );
    assert_eq!(
        parse_web_ime_rect_csv("-5, -1, 0, 9999"),
        Some((0.0, 0.0, 1.0, 4096.0))
    );
    assert_eq!(parse_web_ime_rect_csv(""), None);
    assert_eq!(parse_web_ime_rect_csv("1,2,3"), None);
    assert_eq!(parse_web_ime_rect_csv("1,2,3,4,5"), None);
    assert_eq!(parse_web_ime_rect_csv("NaN,0,1,1"), None);
    assert_eq!(parse_web_ime_rect_csv("0,inf,1,1"), None);
}

#[test]
fn web_wheel_delta_and_viewport_resolution_sanitize_edge_inputs() {
    assert_eq!(normalize_web_wheel_delta(0.0, 0), 0.0);
    assert_eq!(normalize_web_wheel_delta(f32::NAN, 0), 0.0);
    assert_eq!(normalize_web_wheel_delta(f32::INFINITY, 0), 0.0);
    assert_eq!(normalize_web_wheel_delta(12.0, 0), 12.0);
    assert_eq!(normalize_web_wheel_delta(-12.0, 0), -12.0);
    assert!(normalize_web_wheel_delta(100.0, 0) <= 64.0);
    assert!(normalize_web_wheel_delta(100.0, 0) > 24.0);
    assert!(normalize_web_wheel_delta(-100.0, 0) >= -64.0);
    assert!(normalize_web_wheel_delta(-100.0, 0) < -24.0);
    assert_eq!(normalize_web_wheel_delta(2.0, 1), 36.0);
    assert_eq!(normalize_web_wheel_delta(10.0, 1), 64.0);
    assert_eq!(normalize_web_wheel_delta(-10.0, 1), -64.0);
    assert_eq!(normalize_web_wheel_delta(1.0, 2), 180.0);
    assert_eq!(normalize_web_wheel_delta(3.0, 2), 220.0);
    assert_eq!(normalize_web_wheel_delta(-3.0, 2), -220.0);

    let (lw, lh, pw, ph, dpr): (u32, u32, u32, u32, f32) =
        resolve_web_viewport_dims(1280.0, 720.0, 2.0);
    assert_eq!((lw, lh, pw, ph, dpr), (1280, 720, 2560, 1440, 2.0));

    let (flw, flh, fpw, fph, fdpr): (u32, u32, u32, u32, f32) =
        resolve_web_viewport_dims(f64::NAN, 10.0, -1.0);
    assert_eq!(flw, APP_DEFAULT_WIDTH);
    assert_eq!(flh, APP_DEFAULT_HEIGHT);
    assert_eq!(fpw, APP_DEFAULT_WIDTH);
    assert_eq!(fph, APP_DEFAULT_HEIGHT);
    assert_eq!(fdpr, 1.0);

    let (clw, clh, cpw, cph, cdpr): (u32, u32, u32, u32, f32) =
        resolve_web_viewport_dims(390.0, 844.0, 9.0);
    assert_eq!((clw, clh, cdpr), (390, 844, 4.0));
    assert_eq!((cpw, cph), (1560, 3376));
}

#[test]
fn web_platform_boot_renders_full_interactive_ui_frame() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("web-boot-smoke");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Web,
        RenderMode::Software,
        1280,
        800,
        ws,
        PermissionMode::AutoSafe,
    );
    let (mut app, _state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(spec).unwrap();
    let stats: FrameStats = app.step_frame().unwrap();
    assert!(stats.get_draw_commands() > 100);
    assert!(stats.get_layout_nodes() > 100);
    assert_ne!(stats.get_frame_hash(), 0);
}

#[test]
fn persisted_dark_theme_sets_initial_app_clear_color_before_first_frame() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("boot-clear-color-ws");
    let home: PathBuf = make_app_temp_dir("boot-clear-color-home");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let first_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_first_app, first_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(first_spec, Some(home.clone()))
            .unwrap();
    first_state.select_design_scheme(DesignScheme::Linear);
    first_state.set_theme_mode_preference(ThemeModePreference::Dark, true);
    let expected_bg: Color = ThemeTokens::resolve(DesignScheme::Linear, ThemeMode::Dark)
        .get_palette()
        .get_background();
    ReactiveRuntime::reset();
    let second_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (second_app, _second_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(second_spec, Some(home.clone()))
            .unwrap();
    assert_eq!(second_app.get_config().get_clear_color(), expected_bg);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}
