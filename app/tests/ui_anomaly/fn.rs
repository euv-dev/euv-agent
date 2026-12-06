use super::*;

#[test]
fn desktop_and_mobile_all_routes_light_and_dark_pass_ui_anomaly_auditor() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("anomaly");
    seed_sample_workspace(&ws);
    let viewports: [(PlatformKind, u32, u32, f32, SafeAreaInsets); 2] = [
        (
            PlatformKind::MacOs,
            1280,
            820,
            2.0,
            SafeAreaInsets::default(),
        ),
        (
            PlatformKind::Ios,
            390,
            844,
            3.0,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
        ),
    ];
    for (platform, w, h, scale, safe_area) in viewports.into_iter() {
        reset_reactive_runtime();
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            w,
            h,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        spec.set_initial_scale(scale);
        spec.set_safe_area(safe_area);
        let (mut app, state): (App, AgentClientState) =
            create_agent_app_for_platform(spec).unwrap();
        state.open_file_preview("src/lib.rs");
        for dark_mode in [false, true] {
            if dark_mode {
                state.toggle_theme_mode();
            }
            for route_spec in AGENT_ROUTES.iter() {
                let _: bool = state
                    .get_route()
                    .set_if_changed(route_spec.get_path().to_string());
                let mut stats: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
                for _ in 0..45 {
                    if !app.has_active_animations() {
                        break;
                    }
                    stats = app.step_game_frame(1.0 / 60.0).unwrap();
                }
                assert!(
                    !app.has_active_animations(),
                    "Route {} did not settle to static Idle on {:?}",
                    route_spec.get_path(),
                    platform
                );
                assert!(stats.get_layout_nodes() > 0);
                let report: UiAnomalyReport =
                    UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
                assert_eq!(
                    report.get_error_count(),
                    0,
                    "UI anomaly errors on {:?} {}x{} dark={} route={}: {:?}",
                    platform,
                    w,
                    h,
                    dark_mode,
                    route_spec.get_path(),
                    report.get_findings()
                );
            }
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn headless_smoke_renders_deterministic_frame_hash() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("smoke");
    seed_sample_workspace(&ws);
    let first: FrameStats = run_headless_agent_smoke(RenderMode::Software, ws.clone()).unwrap();
    reset_reactive_runtime();
    let second: FrameStats = run_headless_agent_smoke(RenderMode::Software, ws.clone()).unwrap();
    assert!(first.get_draw_commands() > 0);
    assert_eq!(first.get_frame_hash(), second.get_frame_hash());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
