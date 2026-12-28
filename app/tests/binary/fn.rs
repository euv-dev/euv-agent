use super::*;

#[test]
fn version_query_reports_the_packaged_binary_and_ignores_option_values() {
    let args: Vec<String> = vec!["renamed-client".to_string(), "--version".to_string()];
    let expected: String = format!("euv-agent {}", env!("CARGO_PKG_VERSION"));
    assert_eq!(binary_version(&args), Some(expected.as_str()));
    assert_eq!(binary_version(&args[..1]), None);
    let value: Vec<String> = vec![
        "renamed-client".to_string(),
        "--workspace".to_string(),
        "--version".to_string(),
    ];
    assert_eq!(binary_version(&value), None);
}

#[test]
fn default_workspace_root_prefers_explicit_flag_then_user_home_directory() {
    let explicit_args: Vec<String> = vec![
        "euv-agent".to_string(),
        "--workspace".to_string(),
        "/tmp/custom-workspace".to_string(),
    ];
    assert_eq!(
        resolve_default_workspace_root(&explicit_args),
        PathBuf::from("/tmp/custom-workspace")
    );
    let empty_args: Vec<String> = vec!["euv-agent".to_string()];
    let resolved: PathBuf = resolve_default_workspace_root(&empty_args);
    if let Ok(home) = env::var("HOME")
        && !home.trim().is_empty()
    {
        assert_eq!(resolved, PathBuf::from(home.trim()));
        assert_ne!(resolved, PathBuf::from("/"));
    }
}

#[test]
fn interactive_frame_deadline_paces_default_and_explicit_fps_caps() {
    let base: Instant = Instant::now();
    let (dl_wait, wait_ms): (Instant, Option<u32>) =
        compute_interactive_frame_deadline(None, base, base, base + Duration::from_millis(2));
    assert!(dl_wait > base);
    assert!(wait_ms.is_some_and(|ms: u32| (10..=20).contains(&ms)));
    let (dl_on_time, wait_none): (Instant, Option<u32>) =
        compute_interactive_frame_deadline(Some(120), base, base, base + Duration::from_millis(10));
    assert!(wait_none.is_none());
    assert!(dl_on_time > base);
    let far_now: Instant = base + Duration::from_millis(250);
    let (dl_clamped, wait_far): (Instant, Option<u32>) =
        compute_interactive_frame_deadline(Some(60), base, base, far_now);
    assert!(wait_far.is_none());
    assert_eq!(dl_clamped, far_now);
}

#[test]
fn sync_idle_frame_pump_paused_toggles_platform_frame_pump_idempotently() {
    let mut win_cfg: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win_cfg
        .set_size(320, 200)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(win_cfg).set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("headless app");
    let mut idle_pump_paused: bool = false;
    assert!(!app.is_platform_frame_pump_paused());
    sync_idle_frame_pump_paused(&mut app, &mut idle_pump_paused, false);
    assert!(!idle_pump_paused);
    assert!(!app.is_platform_frame_pump_paused());
    sync_idle_frame_pump_paused(&mut app, &mut idle_pump_paused, true);
    assert!(idle_pump_paused);
    assert!(app.is_platform_frame_pump_paused());
    sync_idle_frame_pump_paused(&mut app, &mut idle_pump_paused, true);
    assert!(idle_pump_paused);
    assert!(app.is_platform_frame_pump_paused());
    app.dispatch_system_event(SystemEvent::Background);
    sync_idle_frame_pump_paused(&mut app, &mut idle_pump_paused, true);
    assert!(!idle_pump_paused);
    app.dispatch_system_event(SystemEvent::Foreground);
    sync_idle_frame_pump_paused(&mut app, &mut idle_pump_paused, true);
    assert!(idle_pump_paused);
    assert!(app.is_platform_frame_pump_paused());
    sync_idle_frame_pump_paused(&mut app, &mut idle_pump_paused, false);
    assert!(!idle_pump_paused);
    assert!(!app.is_platform_frame_pump_paused());
    let _: bool = app.get_context().set_exit_requested(true);
    let _: FrameStats = app.step_frame().expect("exit frame");
    assert!(!app.get_running());
    sync_idle_frame_pump_paused(&mut app, &mut idle_pump_paused, true);
    assert!(!idle_pump_paused);
    let tmp_ws: PathBuf =
        env::temp_dir().join(format!("euv-agent-bin-interactive-exit-{}", process::id()));
    let _: io::Result<()> = fs::create_dir_all(&tmp_ws);
    let (mut interactive_app, state): (App, AgentClientState) =
        AgentClientState::create_app_with_viewport(
            true,
            RenderMode::Software,
            320,
            200,
            1.0,
            tmp_ws.clone(),
            PermissionMode::AutoSafe,
        )
        .expect("interactive headless app");
    let _: bool = interactive_app.get_context().set_exit_requested(true);
    let stats: FrameStats = run_interactive_agent(&mut interactive_app, &state);
    assert!(!interactive_app.get_running());
    assert!(stats.get_layout_nodes() > 0);
    let _: io::Result<()> = fs::remove_dir_all(&tmp_ws);
}
