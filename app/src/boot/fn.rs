use super::*;

/// Resolves the `euv` [`AppMode`] corresponding to the requested headless execution flag.
///
/// # Arguments
///
/// - `bool` - `true` for offscreen headless execution, `false` for interactive windowed execution.
///
/// # Returns
///
/// - `AppMode` - Target application execution mode.
#[must_use]
pub(crate) fn resolve_agent_app_mode(headless: bool) -> AppMode {
    if headless {
        AppMode::Headless
    } else {
        AppMode::Windowed
    }
}

/// Resolves the live theme background [`Color`] from `state` so the host clear color matches the first frame.
///
/// # Arguments
///
/// - `&AgentClientState` - Initialized client state holding the resolved live theme.
///
/// # Returns
///
/// - `Color` - Initial viewport clear color matching the active theme background.
#[must_use]
pub(crate) fn resolve_state_initial_clear_color(state: &AgentClientState) -> Color {
    ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get())
        .get_palette()
        .get_background()
}

/// Builds the default high-performance `RenderConfig` for `euv-agent` (dirty rects enabled, analytical SDF AA, device-max-refresh `PresentMode::VSync`).
///
/// # Arguments
///
/// - `RenderMode` - Requested rendering pipeline mode.
/// - `bool` - When `true`, enables zero-readback GPU direct-draw on supported desktop/web targets.
///
/// # Returns
///
/// - `RenderConfig` - Configured high-performance rendering pipeline settings.
#[must_use]
pub(crate) fn default_agent_render_config(
    mode: RenderMode,
    prefer_direct_gpu: bool,
) -> RenderConfig {
    let mut cfg: RenderConfig = match mode {
        RenderMode::Software => RenderConfig::software(),
        RenderMode::Hardware => {
            if prefer_direct_gpu {
                RenderConfig::hardware_direct()
            } else {
                RenderConfig::hardware()
            }
        }
        RenderMode::Hybrid => RenderConfig::hybrid(),
        RenderMode::Auto => {
            if prefer_direct_gpu {
                RenderConfig::adaptive()
            } else {
                RenderConfig::default()
            }
        }
    };
    cfg.set_hdr(true)
        .set_present_mode(PresentMode::VSync)
        .set_antialiasing(AntialiasingMode::AnalyticalSdf)
        .set_dirty_rect_optimization(true)
        .set_max_fps(0);
    cfg
}

/// Maps an `euv` [`PlatformKind`] onto the protocol [`DevicePlatform`] classification.
///
/// # Arguments
///
/// - `PlatformKind` - Active `euv` platform backend identity.
///
/// # Returns
///
/// - `DevicePlatform` - Corresponding PC or Mobile protocol platform identity.
#[must_use]
pub(crate) fn map_euv_platform_kind(kind: PlatformKind) -> DevicePlatform {
    match kind {
        PlatformKind::MacOs => DevicePlatform::MacOs,
        PlatformKind::Windows => DevicePlatform::Windows,
        PlatformKind::Linux | PlatformKind::Terminal | PlatformKind::TerminalCli => {
            DevicePlatform::Linux
        }
        PlatformKind::Ios => DevicePlatform::Ios,
        PlatformKind::IpadOs => DevicePlatform::IpadOs,
        PlatformKind::Android | PlatformKind::Wearable => DevicePlatform::Android,
        PlatformKind::HarmonyOs => DevicePlatform::HarmonyOs,
        PlatformKind::Web
        | PlatformKind::MiniApp
        | PlatformKind::QuickApp
        | PlatformKind::Headless => AgentRuntimeEngine::detect_host_platform(),
    }
}

/// Builds an initialized `euv` [`App`] and [`AgentClientState`] with explicit viewport dimensions, DPR scale, and workspace root.
///
/// # Arguments
///
/// - `bool` - When `true`, uses deterministic `HeadlessPlatform`; otherwise uses the active native OS backend.
/// - `RenderMode` - Initial rendering pipeline mode.
/// - `u32` - Initial logical viewport width in pixels.
/// - `u32` - Initial logical viewport height in pixels.
/// - `f32` - Initial device pixel ratio (`>= 0.5`).
/// - `PathBuf` - Active workspace root directory.
/// - `PermissionMode` - Initial execution permission mode (`AskAlways` .. `Yolo`).
///
/// # Returns
///
/// - `Result<(App, AgentClientState), PlatformError>` - Mounted native app and reactive state.
pub(crate) fn create_agent_app_with_viewport(
    headless: bool,
    mode: RenderMode,
    logical_width: u32,
    logical_height: u32,
    initial_scale: f32,
    workspace_root: PathBuf,
    permission_mode: PermissionMode,
) -> Result<(App, AgentClientState), PlatformError> {
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let init_w: u32 = logical_width.max(APP_MIN_VIEWPORT_DIM);
    let init_h: u32 = logical_height.max(APP_MIN_VIEWPORT_DIM);
    let init_scale: f32 = if initial_scale.is_finite() && initial_scale > 0.0 {
        initial_scale.clamp(0.5, 6.0)
    } else {
        1.0
    };
    let host_platform: PlatformKind = PlatformKind::current();
    let is_apple_mobile: bool = matches!(host_platform, PlatformKind::Ios | PlatformKind::IpadOs);
    let prefer_direct_gpu: bool = [
        headless,
        host_platform.is_desktop(),
        host_platform.is_web(),
        is_apple_mobile,
    ]
    .into_iter()
    .any(|flag: bool| flag);
    let render_cfg: RenderConfig = default_agent_render_config(mode, prefer_direct_gpu);
    let mut window_cfg: WindowConfig = WindowConfig::default();
    window_cfg
        .set_title(APP_WINDOW_TITLE.to_string())
        .set_size(init_w, init_h)
        .set_render(render_cfg)
        .set_icon(Some(EuvBrandLogo::image()));
    if init_w >= 900 && init_h >= 640 {
        let _: &mut WindowConfig = window_cfg.set_min_window_size(900, 640);
    }
    let mut app_cfg: AppConfig =
        AppConfig::default().with_theme_clear_color(SystemCapabilities::query_system_theme_mode());
    let _: &mut AppConfig = app_cfg
        .set_window(window_cfg)
        .set_mode(resolve_agent_app_mode(headless));
    let user_home: Option<PathBuf> = if headless {
        None
    } else {
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            Some(PathBuf::from(WEB_STORAGE_HOME_DIR))
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            Some(PathBuf::from(GUEST_STORAGE_HOME_DIR))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            AgentConfigStore::resolve_persistent_home_dir()
        }
    };
    let (mut app, state): (App, AgentClientState) = if headless {
        let mut created_app: App = App::new(app_cfg)?;
        if (init_scale - 1.0).abs() > 0.005 {
            let phys_w: u32 = ((init_w as f64) * (init_scale as f64)).round().max(1.0) as u32;
            let phys_h: u32 = ((init_h as f64) * (init_scale as f64)).round().max(1.0) as u32;
            created_app.set_exact_physical_viewport(phys_w, phys_h, init_scale);
        }
        let dev_platform: DevicePlatform = map_euv_platform_kind(created_app.platform_kind());
        let created_state: AgentClientState =
            AgentClientState::initialize(workspace_root, user_home, dev_platform, permission_mode);
        let _: &mut AppConfig = created_app
            .get_mut_config()
            .set_clear_color(resolve_state_initial_clear_color(&created_state));
        (created_app, created_state)
    } else {
        let pre_platform: DevicePlatform = AgentRuntimeEngine::detect_host_platform();
        let created_state: AgentClientState = AgentClientState::initialize_deferred(
            workspace_root,
            user_home,
            pre_platform,
            permission_mode,
        );
        let _: &mut AppConfig =
            app_cfg.set_clear_color(resolve_state_initial_clear_color(&created_state));
        let mut created_app: App = App::new(app_cfg)?;
        if (init_scale - 1.0).abs() > 0.005 {
            let phys_w: u32 = ((init_w as f64) * (init_scale as f64)).round().max(1.0) as u32;
            let phys_h: u32 = ((init_h as f64) * (init_scale as f64)).round().max(1.0) as u32;
            created_app.set_exact_physical_viewport(phys_w, phys_h, init_scale);
        }
        (created_app, created_state)
    };
    wire_agent_guest_hot_swap(&mut app, &state);
    state.bind_dynamic_hub(app.get_dynamic_hub().clone());
    AgentClientState::install_release_update_http_handler();
    let mount_state: AgentClientState = state.clone();
    let _: NodeId = app.mount(move || {
        view! {
            AgentWorkspaceRoot {
                state: mount_state.clone()
            }
        }
    });
    Ok((app, state))
}

/// Wires `GuestHotSwapManager` and native `AgentHotSwapStateV1` snapshot/restore hooks onto `app`.
///
/// # Arguments
///
/// - `&mut App` - Agent client application host.
/// - `&AgentClientState` - Shared reactive client state owning the hot-swap manager.
pub(crate) fn wire_agent_guest_hot_swap(app: &mut App, state: &AgentClientState) {
    app.enable_guest_hot_swap(Rc::clone(state.get_guest_hot_swap()));
    let state_snap: AgentClientState = state.clone();
    let state_restore: AgentClientState = state.clone();
    let state_upd: AgentClientState = state.clone();
    app.set_native_state_hooks(
        Rc::new(move || -> GuestSwapEnvelope { state_snap.snapshot_hot_swap_envelope() }),
        Rc::new(
            move |envelope: GuestSwapEnvelope| -> Result<(), GuestAbiError> {
                state_restore.restore_hot_swap_envelope(&envelope)
            },
        ),
    );
    app.set_guest_updater_command_handler(Some(Rc::new(
        move |cmd: GuestUpdaterCommand| match cmd {
            GuestUpdaterCommand::CheckRelease => state_upd.start_release_update_check(),
            GuestUpdaterCommand::DownloadRelease { kind } => {
                state_upd.start_release_download(kind);
            }
            GuestUpdaterCommand::CancelReleaseDownload => state_upd.cancel_release_download(),
            GuestUpdaterCommand::InstallReadyRelease => state_upd.install_ready_release(),
            GuestUpdaterCommand::RollbackWasm => state_upd.rollback_release_app_wasm(),
            GuestUpdaterCommand::RestoreBuiltin => state_upd.restore_release_app_wasm(),
            GuestUpdaterCommand::SwitchVersion { sha256 } => {
                let _: Result<(), String> = state_upd.switch_release_wasm_version(&sha256);
            }
            GuestUpdaterCommand::ConnectProxy {
                server_url,
                proxy_url,
                channel,
            } => state_upd.connect_hot_update_from_guest(&server_url, &proxy_url, &channel),
            GuestUpdaterCommand::DisconnectProxy => state_upd.disconnect_hot_updates(),
            GuestUpdaterCommand::PullProxy => {
                let _: bool = state_upd.pull_hot_updates_now();
            }
        },
    )));
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    app.set_guest_http_handler(Some(Arc::new(HttpRetryPolicy::stream_get)));
}

/// Builds an `euv` [`App`] and [`AgentClientState`] emulating an explicit Desktop or Mobile [`PlatformKind`] from `spec`.
///
/// # Arguments
///
/// - `AgentBootSpec` - Platform, viewport, scale, safe-area, workspace, and permission boot configuration.
///
/// # Returns
///
/// - `Result<(App, AgentClientState), PlatformError>` - Mounted platform-emulated app and state.
pub(crate) fn create_agent_app_for_platform(
    spec: AgentBootSpec,
) -> Result<(App, AgentClientState), PlatformError> {
    create_agent_app_for_platform_with_home(spec, None)
}

/// Builds an `euv` [`App`] and [`AgentClientState`] emulating an explicit Desktop or Mobile [`PlatformKind`] with an explicit optional `user_home` persistence directory.
///
/// # Arguments
///
/// - `AgentBootSpec` - Platform, viewport, scale, safe-area, workspace, and permission boot configuration.
/// - `Option<PathBuf>` - Optional persistent user home directory (`None` isolates headless tests inside the workspace session folder).
///
/// # Returns
///
/// - `Result<(App, AgentClientState), PlatformError>` - Mounted platform-emulated app and state.
pub(crate) fn create_agent_app_for_platform_with_home(
    spec: AgentBootSpec,
    user_home: Option<PathBuf>,
) -> Result<(App, AgentClientState), PlatformError> {
    create_agent_app_for_platform_with_options(spec, user_home, false)
}

/// Builds an `euv` [`App`] and [`AgentClientState`] with explicit optional `user_home` and deferred post-Frame-1 startup control.
///
/// # Arguments
///
/// - `AgentBootSpec` - Platform, viewport, scale, safe-area, workspace, and permission boot configuration.
/// - `Option<PathBuf>` - Optional persistent user home directory.
/// - `bool` - When `true`, defers non-critical disk and git scans until after Frame 1 to eliminate cold-start white-screen stalls.
///
/// # Returns
///
/// - `Result<(App, AgentClientState), PlatformError>` - Mounted platform-emulated app and state.
pub(crate) fn create_agent_app_for_platform_with_options(
    spec: AgentBootSpec,
    user_home: Option<PathBuf>,
    defer_startup: bool,
) -> Result<(App, AgentClientState), PlatformError> {
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let init_w: u32 = spec.get_logical_width().max(APP_MIN_VIEWPORT_DIM);
    let init_h: u32 = spec.get_logical_height().max(APP_MIN_VIEWPORT_DIM);
    let raw_scale: f32 = spec.get_initial_scale();
    let init_scale: f32 = if raw_scale.is_finite() && raw_scale > 0.0 {
        raw_scale.clamp(0.5, 6.0)
    } else {
        1.0
    };
    let platform: PlatformKind = spec.get_platform();
    let safe_area: SafeAreaInsets = spec.get_safe_area();
    let render_cfg: RenderConfig = default_agent_render_config(spec.get_mode(), false);
    let mut window_cfg: WindowConfig = WindowConfig::default();
    window_cfg
        .set_title(APP_WINDOW_TITLE.to_string())
        .set_size(init_w, init_h)
        .set_render(render_cfg)
        .set_icon(Some(EuvBrandLogo::image()));
    if init_w >= 900 && init_h >= 640 {
        let _: &mut WindowConfig = window_cfg.set_min_window_size(900, 640);
    }
    let mut app_cfg: AppConfig =
        AppConfig::default().with_theme_clear_color(SystemCapabilities::query_system_theme_mode());
    app_cfg.set_window(window_cfg);
    let backend: Box<dyn PlatformBackend> =
        Box::new(HeadlessPlatform::emulating(platform, init_scale, safe_area));
    let mut app: App = App::with_platform(app_cfg, backend)?;
    let phys_w: u32 = ((init_w as f64) * (init_scale as f64)).round().max(1.0) as u32;
    let phys_h: u32 = ((init_h as f64) * (init_scale as f64)).round().max(1.0) as u32;
    app.set_exact_physical_viewport(phys_w, phys_h, init_scale);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe_area));
    app.dispatch_window_event(WindowEvent::System(SystemEvent::SafeAreaChanged(safe_area)));
    let dev_platform: DevicePlatform = map_euv_platform_kind(platform);
    let state: AgentClientState = if defer_startup {
        AgentClientState::initialize_deferred(
            spec.get_workspace_root().clone(),
            user_home,
            dev_platform,
            spec.get_permission_mode(),
        )
    } else {
        AgentClientState::initialize(
            spec.get_workspace_root().clone(),
            user_home,
            dev_platform,
            spec.get_permission_mode(),
        )
    };
    let _: &mut AppConfig = app
        .get_mut_config()
        .set_clear_color(resolve_state_initial_clear_color(&state));
    wire_agent_guest_hot_swap(&mut app, &state);
    state.bind_dynamic_hub(app.get_dynamic_hub().clone());
    AgentClientState::install_release_update_http_handler();
    let mount_state: AgentClientState = state.clone();
    let _: NodeId = app.mount(move || {
        view! {
            AgentWorkspaceRoot {
                state: mount_state.clone()
            }
        }
    });
    Ok((app, state))
}

/// Resolves a normalized Guest ABI v2 host platform string into an `euv` [`PlatformKind`].
///
/// # Arguments
///
/// - `&str` - Lowercase host platform identifier reported in `GuestHostInit::platform_name`.
///
/// # Returns
///
/// - `PlatformKind` - Matching emulated `euv` platform kind.
#[must_use]
pub(crate) fn resolve_agent_guest_platform_kind(raw: &str) -> PlatformKind {
    match raw.trim().to_ascii_lowercase().as_str() {
        AGENT_GUEST_PLAT_MACOS => PlatformKind::MacOs,
        AGENT_GUEST_PLAT_WINDOWS => PlatformKind::Windows,
        AGENT_GUEST_PLAT_LINUX => PlatformKind::Linux,
        AGENT_GUEST_PLAT_ANDROID => PlatformKind::Android,
        AGENT_GUEST_PLAT_IOS => PlatformKind::Ios,
        AGENT_GUEST_PLAT_IPADOS => PlatformKind::IpadOs,
        AGENT_GUEST_PLAT_WEB => PlatformKind::Web,
        AGENT_GUEST_PLAT_HARMONYOS => PlatformKind::HarmonyOs,
        AGENT_GUEST_PLAT_WEARABLE => PlatformKind::Wearable,
        AGENT_GUEST_PLAT_HEADLESS => PlatformKind::Headless,
        _ => PlatformKind::MacOs,
    }
}

/// Builds a 100% real mounted `euv` [`App`] + [`AgentClientState`] + `AgentWorkspaceRoot` inside a `guest-wasm` module (zero static stub), driven via `App::render_guest_display_list` and `App::dispatch_guest_host_event`.
///
/// # Arguments
///
/// - `&GuestHostInit` - Host viewport, scale, safe-area, theme, platform, and release version descriptor.
///
/// # Returns
///
/// - `Result<(App, AgentClientState), PlatformError>` - Real mounted guest application and reactive client state.
pub(crate) fn create_agent_guest_app(
    init: &GuestHostInit,
) -> Result<(App, AgentClientState), PlatformError> {
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let init_w: u32 = if init.get_viewport_width().is_finite() {
        (init
            .get_viewport_width()
            .round()
            .max(APP_MIN_VIEWPORT_DIM as f32)) as u32
    } else {
        APP_DEFAULT_WIDTH
    };
    let init_h: u32 = if init.get_viewport_height().is_finite() {
        (init
            .get_viewport_height()
            .round()
            .max(APP_MIN_VIEWPORT_DIM as f32)) as u32
    } else {
        APP_DEFAULT_HEIGHT
    };
    let init_scale: f32 = if init.get_scale_factor().is_finite() && init.get_scale_factor() > 0.0 {
        init.get_scale_factor().clamp(0.5, 6.0)
    } else {
        1.0
    };
    let sa_arr: [f32; 4] = init.get_safe_area();
    let safe_area: SafeAreaInsets = SafeAreaInsets::new(
        sa_arr[0].max(0.0),
        sa_arr[1].max(0.0),
        sa_arr[2].max(0.0),
        sa_arr[3].max(0.0),
    );
    let platform: PlatformKind = resolve_agent_guest_platform_kind(init.get_platform_name());
    PlatformKind::set_guest_host_platform(platform);
    let render_cfg: RenderConfig = default_agent_render_config(RenderMode::Software, false);
    let mut window_cfg: WindowConfig = WindowConfig::default();
    window_cfg
        .set_title(APP_WINDOW_TITLE.to_string())
        .set_size(init_w, init_h)
        .set_render(render_cfg)
        .set_icon(Some(EuvBrandLogo::image()));
    let mut app_cfg: AppConfig =
        AppConfig::default().with_theme_clear_color(if init.get_dark_mode() {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        });
    app_cfg.set_window(window_cfg);
    let mut headless: HeadlessPlatform =
        HeadlessPlatform::emulating(platform, init_scale, safe_area);
    headless.set_system_dark_mode(init.get_dark_mode());
    let backend: Box<dyn PlatformBackend> = Box::new(headless);
    let mut app: App = App::with_platform(app_cfg, backend)?;
    let phys_w: u32 = ((init_w as f64) * (init_scale as f64)).round().max(1.0) as u32;
    let phys_h: u32 = ((init_h as f64) * (init_scale as f64)).round().max(1.0) as u32;
    app.set_exact_physical_viewport(phys_w, phys_h, init_scale);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe_area));
    app.dispatch_window_event(WindowEvent::System(SystemEvent::SafeAreaChanged(safe_area)));
    let init_locale: &str = init.get_locale().trim();
    if !init_locale.is_empty() {
        app.dispatch_window_event(WindowEvent::System(SystemEvent::LocaleChanged(
            init_locale.to_string(),
        )));
    }
    let dev_platform: DevicePlatform = map_euv_platform_kind(platform);
    let guest_home: Option<PathBuf> = {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            Some(PathBuf::from(GUEST_STORAGE_HOME_DIR))
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            None
        }
    };
    let state: AgentClientState = AgentClientState::initialize(
        PathBuf::from(FALLBACK_WORKSPACE_DIR),
        guest_home,
        dev_platform,
        PermissionMode::AutoSafe,
    );
    if !init_locale.is_empty()
        && let Some(loc) = AppLocale::from_tag_loose(init_locale)
    {
        state.set_ui_locale(loc);
    }
    let effective_ver: &str = if init.get_app_version().trim().is_empty() {
        AGENT_GUEST_FALLBACK_VERSION
    } else {
        init.get_app_version().trim()
    };
    let clean_ver: String = effective_ver.trim_start_matches('v').to_string();
    let mut rel_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = rel_snap
        .set_current_version(clean_ver.clone())
        .set_latest_version(clean_ver)
        .set_full_app_wasm_active(true);
    let _: bool = state.get_release_update_snapshot().set(rel_snap);
    state.bind_dynamic_hub(app.get_dynamic_hub().clone());
    let mount_state: AgentClientState = state.clone();
    let _: NodeId = app.mount(move || {
        view! {
            AgentWorkspaceRoot {
                state: mount_state.clone()
            }
        }
    });
    Ok((app, state))
}

/// Resolves the default writable workspace root directory for native mobile hosts.
///
/// # Returns
///
/// - `PathBuf` - Resolved workspace directory path from `EUV_AGENT_WORKSPACE`, `EUV_AGENT_HOME`, `HOME`, `USERPROFILE`, or `"."`.
#[must_use]
fn resolve_mobile_workspace_root() -> PathBuf {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(raw_ws) = env::var_os(ENV_AGENT_WORKSPACE)
            && !raw_ws.is_empty()
        {
            return PathBuf::from(raw_ws);
        }
        if let Some(home) = AgentConfigStore::resolve_persistent_home_dir() {
            return home;
        }
        PathBuf::from(FALLBACK_WORKSPACE_DIR)
    }
    #[cfg(target_arch = "wasm32")]
    {
        PathBuf::from(FALLBACK_WORKSPACE_DIR)
    }
}

/// Builds an `euv` [`App`] and [`AgentClientState`] configured for a native mobile host (Android, Wear OS, iOS, or HarmonyOS).
///
/// # Arguments
///
/// - `PlatformKind` - Active native mobile host platform identity.
/// - `RenderMode` - Initial rendering pipeline mode (`Auto`, `Hardware`, `Hybrid`, or `Software`).
///
/// # Returns
///
/// - `Result<(App, AgentClientState), PlatformError>` - Mounted mobile host app and reactive state.
pub(crate) fn create_agent_app_for_mobile_host(
    platform: PlatformKind,
    mode: RenderMode,
) -> Result<(App, AgentClientState), PlatformError> {
    PanicForensicsRecord::install_hook();
    let workspace_root: PathBuf = resolve_mobile_workspace_root();
    let mobile_home: Option<PathBuf> = if PlatformKind::current().is_mobile() {
        AgentConfigStore::resolve_persistent_home_dir().or_else(|| Some(workspace_root.clone()))
    } else {
        AgentConfigStore::resolve_persistent_home_dir()
    };
    let spec: AgentBootSpec = AgentBootSpec::new(
        platform,
        mode,
        APP_DEFAULT_WIDTH,
        APP_DEFAULT_HEIGHT,
        workspace_root,
        PermissionMode::AutoSafe,
    );
    let (app, state): (App, AgentClientState) =
        create_agent_app_for_platform_with_options(spec, mobile_home, true)?;
    if platform == PlatformKind::Android {
        state.register_android_folder_picker_callback(|| {
            let _: bool =
                SystemCapabilities::dispatch_native_action(NATIVE_ACTION_PICK_DIRECTORY, "", "");
        });
        state.register_android_qr_scanner_callback(|| {
            let _: bool = SystemCapabilities::dispatch_native_action(NATIVE_ACTION_SCAN_QR, "", "");
        });
        state.register_android_grant_persistent_storage_callback(|| {
            let _: bool = SystemCapabilities::dispatch_native_action(
                NATIVE_ACTION_GRANT_PERSISTENT_STORAGE,
                "",
                "",
            );
        });
        state.register_android_vision_capture_callback(
            |source: VisionCaptureSource, facing: CameraFacing| match source {
                VisionCaptureSource::Camera => {
                    let _: bool = SystemCapabilities::dispatch_native_action(
                        NATIVE_ACTION_CAPTURE_CAMERA,
                        facing.as_str(),
                        "",
                    );
                }
                VisionCaptureSource::Screen => {
                    let _: bool = SystemCapabilities::dispatch_native_action(
                        NATIVE_ACTION_CAPTURE_SCREEN,
                        "",
                        "",
                    );
                }
            },
        );
        #[cfg(not(target_os = "android"))]
        AgentClientState::wire_platform_audio_bridge();
    }
    Ok((app, state))
}

/// Drains all pending asynchronous runtime events and refreshes reactive UI state when a mobile host returns to the foreground.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
///
/// # Returns
///
/// - `bool` - `true` when foreground resume produced reactive UI updates requiring an immediate redraw.
#[must_use]
pub(crate) fn on_mobile_foreground_resume(state: &AgentClientState) -> bool {
    state.on_foreground_resume()
}

/// Returns whether any asynchronous mobile background work (LLM streaming, voice downloads or sessions, schedules, or subagents) is currently active.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
///
/// # Returns
///
/// - `bool` - `true` while background tasks must remain alive across background transitions.
#[must_use]
pub(crate) fn has_mobile_background_work(state: &AgentClientState) -> bool {
    state.has_active_background_work()
}

/// Applies a native mobile directory-picker selection onto `state`, switching the active workspace root and refreshing the Explorer tree.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `&str` - Resolved filesystem directory path returned by the native mobile folder chooser, or empty when cancelled.
///
/// # Returns
///
/// - `bool` - `true` when the workspace root switched cleanly.
#[must_use]
pub(crate) fn on_mobile_workspace_directory_picked(state: &AgentClientState, path: &str) -> bool {
    let trimmed: &str = path.trim();
    let picked_opt: Option<&str> = if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    };
    state
        .on_android_folder_picked(picked_opt)
        .ok()
        .flatten()
        .is_some()
}

/// Delivers a scanned QR code payload from the native mobile camera scanner onto `state`, initiating non-blocking PC pairing.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `&str` - Raw scanned `euv-pair://v1?...` URI or JSON payload, or empty when cancelled.
///
/// # Returns
///
/// - `bool` - `true` when a non-empty payload was accepted for pairing.
#[must_use]
pub(crate) fn on_mobile_qr_code_scanned(state: &AgentClientState, raw: &str) -> bool {
    state.on_qr_code_scanned(raw)
}

/// Relocates and hot-reloads `state` when the mobile host grants uninstall-proof shared storage access (`Documents/EuvAgent`).
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `&str` - Newly granted persistent home root path (e.g. `/storage/emulated/0/Documents/EuvAgent`).
///
/// # Returns
///
/// - `bool` - `true` when persistent storage was relocated and hot-reloaded cleanly.
#[must_use]
pub(crate) fn on_mobile_persistent_storage_ready(state: &AgentClientState, path: &str) -> bool {
    let trimmed: &str = path.trim();
    if trimmed.is_empty() {
        return false;
    }
    state.relocate_persistent_home(Path::new(trimmed)).is_ok()
}

/// Runs a deterministic single-frame headless render smoke check of the agent client.
/// The synthetic blank thread uses a fixed display timestamp so repeated boots of the same workspace produce identical frame input.
///
/// # Arguments
///
/// - `RenderMode` - Rendering pipeline mode to verify.
/// - `PathBuf` - Workspace root directory.
///
/// # Returns
///
/// - `Result<FrameStats, PlatformError>` - Measured frame statistics and deterministic hash.
pub(crate) fn run_headless_agent_smoke(
    mode: RenderMode,
    workspace_root: PathBuf,
) -> Result<FrameStats, PlatformError> {
    let (mut app, state): (App, AgentClientState) = create_agent_app_with_viewport(
        true,
        mode,
        APP_DEFAULT_WIDTH,
        APP_DEFAULT_HEIGHT,
        1.0,
        workspace_root,
        PermissionMode::AutoSafe,
    )?;
    let _: bool = state
        .get_threads()
        .update(|threads: &mut Vec<AgentConversationThread>| {
            for thread in threads.iter_mut() {
                let _: &mut AgentConversationThread = thread
                    .set_created_at(HEADLESS_SMOKE_TIMESTAMP.to_string())
                    .set_updated_at(HEADLESS_SMOKE_TIMESTAMP.to_string());
            }
            true
        });
    app.step_frame()
}

/// Maps a browser `KeyboardEvent.key` and physical `KeyboardEvent.code` into a cross-platform `KeyCode`, ensuring modifier keys and multi-character DOM names never alias printable shortcuts.
///
/// # Arguments
///
/// - `&str` - Browser DOM `KeyboardEvent.key` string.
/// - `&str` - Browser DOM physical `KeyboardEvent.code` string (IME-independent).
///
/// # Returns
///
/// - `KeyCode` - Normalized `euv` key code.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
#[must_use]
pub(crate) fn map_web_dom_key(key: &str, code_str: &str) -> KeyCode {
    match code_str {
        WEB_CODE_SHIFT_LEFT
        | WEB_CODE_SHIFT_RIGHT
        | WEB_CODE_ALT_LEFT
        | WEB_CODE_ALT_RIGHT
        | WEB_CODE_CONTROL_LEFT
        | WEB_CODE_CONTROL_RIGHT
        | WEB_CODE_META_LEFT
        | WEB_CODE_META_RIGHT
        | WEB_CODE_CAPS_LOCK => return KeyCode::Unknown,
        WEB_CODE_KEY_A => return KeyCode::Character('a'),
        WEB_CODE_KEY_C => return KeyCode::Character('c'),
        WEB_CODE_KEY_F => return KeyCode::Character('f'),
        WEB_CODE_KEY_K => return KeyCode::Character('k'),
        WEB_CODE_KEY_R => return KeyCode::Character('r'),
        WEB_CODE_KEY_V => return KeyCode::Character('v'),
        WEB_CODE_KEY_W => return KeyCode::Character('w'),
        WEB_CODE_KEY_X => return KeyCode::Character('x'),
        WEB_CODE_KEY_Y => return KeyCode::Character('y'),
        WEB_CODE_KEY_Z => return KeyCode::Character('z'),
        WEB_CODE_SPACE => return KeyCode::Space,
        WEB_KEY_ARROW_LEFT => return KeyCode::ArrowLeft,
        WEB_KEY_ARROW_RIGHT => return KeyCode::ArrowRight,
        WEB_KEY_ARROW_UP => return KeyCode::ArrowUp,
        WEB_KEY_ARROW_DOWN => return KeyCode::ArrowDown,
        WEB_KEY_HOME => return KeyCode::Home,
        WEB_KEY_END => return KeyCode::End,
        WEB_KEY_PAGE_UP => return KeyCode::PageUp,
        WEB_KEY_PAGE_DOWN => return KeyCode::PageDown,
        WEB_KEY_F3 => return KeyCode::F3,
        _ => {}
    }
    match key {
        WEB_KEY_ENTER => KeyCode::Enter,
        WEB_KEY_BACKSPACE => KeyCode::Backspace,
        WEB_KEY_DELETE => KeyCode::Delete,
        WEB_KEY_ESCAPE => KeyCode::Escape,
        WEB_KEY_TAB => KeyCode::Tab,
        WEB_KEY_SPACE => KeyCode::Space,
        WEB_KEY_ARROW_LEFT => KeyCode::ArrowLeft,
        WEB_KEY_ARROW_RIGHT => KeyCode::ArrowRight,
        WEB_KEY_ARROW_UP => KeyCode::ArrowUp,
        WEB_KEY_ARROW_DOWN => KeyCode::ArrowDown,
        WEB_KEY_HOME => KeyCode::Home,
        WEB_KEY_END => KeyCode::End,
        WEB_KEY_PAGE_UP => KeyCode::PageUp,
        WEB_KEY_PAGE_DOWN => KeyCode::PageDown,
        WEB_KEY_F3 => KeyCode::F3,
        other if other.chars().count() == 1 => other
            .chars()
            .next()
            .map(KeyCode::Character)
            .unwrap_or(KeyCode::Unknown),
        _ => KeyCode::Unknown,
    }
}

/// Returns `true` when a browser `keydown` event belongs to an active IME composition and must not emit raw text.
///
/// # Arguments
///
/// - `bool` - DOM `KeyboardEvent.isComposing` flag.
/// - `&str` - DOM `KeyboardEvent.key` string.
/// - `u32` - DOM `KeyboardEvent.keyCode` value.
///
/// # Returns
///
/// - `bool` - `true` when the keystroke is being consumed by an active browser IME.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
#[must_use]
pub(crate) fn web_is_ime_composition_key(is_composing: bool, key: &str, key_code: u32) -> bool {
    is_composing || key == WEB_KEY_PROCESS || key_code == WEB_KEY_CODE_IME_PROCESS
}

/// Returns `true` when a browser `keydown` event should also emit a printable `WindowEvent::TextInput`.
///
/// # Arguments
///
/// - `bool` - Whether the hidden browser IME proxy `<input>` is currently focused.
/// - `Modifiers` - Active keyboard modifiers on the DOM `KeyboardEvent`.
/// - `&str` - DOM `KeyboardEvent.key` string.
///
/// # Returns
///
/// - `bool` - `true` only for unmodified printable keys (including multi-scalar emoji/combining clusters) while the IME proxy is inactive.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
#[must_use]
pub(crate) fn web_should_dispatch_text_input(ime_active: bool, mods: Modifiers, key: &str) -> bool {
    if ime_active || mods.get_ctrl() || mods.get_meta() || key.is_empty() {
        return false;
    }
    if key.chars().any(char::is_control) {
        return false;
    }
    let count: usize = key.chars().count();
    count == 1 || !key.is_ascii()
}

/// Parses a `x,y,width,height` CSV rectangle emitted by `NATIVE_ACTION_IME` into clamped CSS pixel coordinates.
///
/// # Arguments
///
/// - `&str` - Comma-separated `x,y,w,h` string.
///
/// # Returns
///
/// - `Option<(f32, f32, f32, f32)>` - Clamped `(x, y, width, height)` in CSS pixels when all four values are finite.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
#[must_use]
pub(crate) fn parse_web_ime_rect_csv(rect_csv: &str) -> Option<(f32, f32, f32, f32)> {
    let mut parts: Split<'_, char> = rect_csv.split(',');
    let x: f32 = parts.next()?.trim().parse::<f32>().ok()?;
    let y: f32 = parts.next()?.trim().parse::<f32>().ok()?;
    let w: f32 = parts.next()?.trim().parse::<f32>().ok()?;
    let h: f32 = parts.next()?.trim().parse::<f32>().ok()?;
    if parts.next().is_some()
        || !x.is_finite()
        || !y.is_finite()
        || !w.is_finite()
        || !h.is_finite()
    {
        return None;
    }
    Some((
        x.max(0.0),
        y.max(0.0),
        w.clamp(1.0, 4096.0),
        h.clamp(1.0, 4096.0),
    ))
}

/// Normalizes a single browser `WheelEvent` scroll axis delta across pixel, line, and page delta modes.
///
/// # Arguments
///
/// - `f32` - Raw DOM wheel delta value.
/// - `u32` - DOM `WheelEvent.deltaMode` (`0` = pixels, `1` = lines, `2` = pages).
///
/// # Returns
///
/// - `f32` - Bounded logical scroll delta in pixels.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
#[must_use]
pub(crate) fn normalize_web_wheel_delta(raw: f32, delta_mode: u32) -> f32 {
    if !raw.is_finite() || raw == 0.0 {
        return 0.0;
    }
    match delta_mode {
        1 => (raw * 18.0).clamp(-64.0, 64.0),
        2 => (raw * 180.0).clamp(-220.0, 220.0),
        _ => {
            let abs_val: f32 = raw.abs();
            if abs_val < 24.0 {
                raw
            } else {
                let scaled: f32 = (24.0 + (abs_val - 24.0) * 0.42).min(64.0);
                scaled.copysign(raw)
            }
        }
    }
}

/// Sanitizes browser CSS viewport dimensions and `devicePixelRatio` into exact logical and physical canvas dimensions.
///
/// # Arguments
///
/// - `f64` - Measured CSS viewport width in logical pixels.
/// - `f64` - Measured CSS viewport height in logical pixels.
/// - `f64` - Browser `window.devicePixelRatio` value.
///
/// # Returns
///
/// - `(u32, u32, u32, u32, f32)` - Sanitized `(logical_w, logical_h, phys_w, phys_h, dpr)` tuple.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
#[must_use]
pub(crate) fn resolve_web_viewport_dims(
    css_width: f64,
    css_height: f64,
    raw_dpr: f64,
) -> (u32, u32, u32, u32, f32) {
    let valid_w: f64 = if css_width.is_finite() && css_width >= WEB_AGENT_MIN_CSS_DIM {
        css_width
    } else {
        f64::from(APP_DEFAULT_WIDTH)
    };
    let valid_h: f64 = if css_height.is_finite() && css_height >= WEB_AGENT_MIN_CSS_DIM {
        css_height
    } else {
        f64::from(APP_DEFAULT_HEIGHT)
    };
    let dpr: f32 = if raw_dpr.is_finite() && raw_dpr > 0.0 {
        ViewportMetrics::clamp_scale(raw_dpr as f32).clamp(WEB_AGENT_DPR_MIN, WEB_AGENT_DPR_MAX)
    } else {
        WEB_AGENT_DPR_MIN
    };
    let logical_w: u32 = (valid_w.round() as u32).max(APP_MIN_VIEWPORT_DIM);
    let logical_h: u32 = (valid_h.round() as u32).max(APP_MIN_VIEWPORT_DIM);
    let metrics: ViewportMetrics = ViewportMetrics::from_logical(valid_w, valid_h, dpr);
    (
        logical_w,
        logical_h,
        metrics.get_physical_width(),
        metrics.get_physical_height(),
        dpr,
    )
}

/// Computes the soft-keyboard height reported in `SystemEvent::KeyboardVisibilityChanged` on Web targets so viewport-shrinking browsers never subtract keyboard height twice.
///
/// # Arguments
///
/// - `bool` - Whether the `<canvas>` height already tracks `window.visualViewport.height`.
/// - `bool` - Whether the browser soft keyboard is currently open.
/// - `f32` - Measured delta `innerHeight - visualViewport.height` in CSS pixels.
///
/// # Returns
///
/// - `f32` - Effective keyboard height padding (`0.0` when the canvas already tracks `visualViewport.height`).
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
#[must_use]
pub(crate) fn resolve_web_keyboard_event_height(
    canvas_tracks_visual_viewport: bool,
    visible: bool,
    kb_delta: f32,
) -> f32 {
    if canvas_tracks_visual_viewport {
        return 0.0;
    }
    if !visible || !kb_delta.is_finite() {
        return 0.0;
    }
    kb_delta.max(0.0)
}

/// Reads the browser's live `visualViewport` scroll offset `(offsetLeft, offsetTop)` when not pinch-zoomed.
///
/// # Arguments
///
/// - `&Window` - Active browser window object.
///
/// # Returns
///
/// - `(f64, f64)` - Non-negative `(offset_left, offset_top)` in CSS pixels.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_read_visual_viewport_offset(win: &Window) -> (f64, f64) {
    if let Ok(vv) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_VISUAL_VIEWPORT))
        && !vv.is_null()
        && !vv.is_undefined()
    {
        let vv_scale: f64 = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_SCALE))
            .ok()
            .and_then(|val: JsValue| val.as_f64())
            .filter(|scale_val: &f64| scale_val.is_finite() && *scale_val > 0.0)
            .unwrap_or(1.0);
        if vv_scale <= WEB_PINCH_ZOOM_THRESHOLD {
            let off_left: f64 = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_OFFSET_LEFT))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|val: &f64| val.is_finite())
                .map(|val: f64| val.max(0.0))
                .unwrap_or(0.0);
            let off_top: f64 = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_OFFSET_TOP))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|val: &f64| val.is_finite())
                .map(|val: f64| val.max(0.0))
                .unwrap_or(0.0);
            return (off_left, off_top);
        }
    }
    (0.0, 0.0)
}

/// Pins the `<canvas>` CSS `left`, `top`, `width`, and `height` onto the live `visualViewport` rectangle so iOS Safari keyboard scroll shifts never clip the header or drift pointer coordinates.
///
/// # Arguments
///
/// - `&HtmlCanvasElement` - Active full-viewport canvas element.
/// - `f64` - Visual viewport horizontal offset in CSS pixels.
/// - `f64` - Visual viewport vertical offset in CSS pixels.
/// - `f64` - Visual viewport width in CSS pixels.
/// - `f64` - Visual viewport height in CSS pixels.
///
/// # Returns
///
/// - `bool` - `true` when any CSS box property changed.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_sync_canvas_css_rect(
    canvas: &HtmlCanvasElement,
    left: f64,
    top: f64,
    css_w: f64,
    css_h: f64,
) -> bool {
    let prev: (f64, f64, f64, f64) = WEB_AGENT_APPLIED_VIEWPORT_RECT.with(Cell::get);
    let changed: bool = (prev.0 - left).abs() > 0.25
        || (prev.1 - top).abs() > 0.25
        || (prev.2 - css_w).abs() > 0.25
        || (prev.3 - css_h).abs() > 0.25;
    if !changed {
        return false;
    }
    if let Ok(style_val) = Reflect::get(canvas.as_ref(), &JsValue::from_str(WEB_IME_ATTR_STYLE))
        && !style_val.is_null()
        && !style_val.is_undefined()
    {
        let left_css: String = format!("{left:.2}px");
        let top_css: String = format!("{top:.2}px");
        let w_css: String = format!("{css_w:.2}px");
        let h_css: String = format!("{css_h:.2}px");
        let _: Result<bool, JsValue> = Reflect::set(
            &style_val,
            &JsValue::from_str(WEB_CSS_PROP_LEFT),
            &JsValue::from_str(&left_css),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            &style_val,
            &JsValue::from_str(WEB_CSS_PROP_TOP),
            &JsValue::from_str(&top_css),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            &style_val,
            &JsValue::from_str(WEB_CSS_PROP_WIDTH),
            &JsValue::from_str(&w_css),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            &style_val,
            &JsValue::from_str(WEB_CSS_PROP_HEIGHT),
            &JsValue::from_str(&h_css),
        );
    }
    WEB_AGENT_APPLIED_VIEWPORT_RECT.with(|cell: &Cell<(f64, f64, f64, f64)>| {
        cell.set((left, top, css_w, css_h));
    });
    true
}

/// Reads the browser's live CSS viewport `(width, height)`, preferring `visualViewport` (when not pinch-zoomed) and `documentElement` client dimensions before `innerWidth`/`innerHeight`.
///
/// # Arguments
///
/// - `&Window` - Active browser window object.
///
/// # Returns
///
/// - `(f64, f64)` - Measured CSS viewport `(width, height)`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_read_window_css_viewport(win: &Window) -> (f64, f64) {
    if let Ok(vv) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_VISUAL_VIEWPORT))
        && !vv.is_null()
        && !vv.is_undefined()
    {
        let vv_scale: f64 = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_SCALE))
            .ok()
            .and_then(|val: JsValue| val.as_f64())
            .filter(|scale_val: &f64| scale_val.is_finite() && *scale_val > 0.0)
            .unwrap_or(1.0);
        if vv_scale <= WEB_PINCH_ZOOM_THRESHOLD {
            let vw: Option<f64> = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_WIDTH))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|extent: &f64| extent.is_finite() && *extent >= WEB_AGENT_MIN_CSS_DIM);
            let vh: Option<f64> = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_HEIGHT))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|extent: &f64| extent.is_finite() && *extent >= WEB_AGENT_MIN_CSS_DIM);
            if let (Some(width_val), Some(height_val)) = (vw, vh) {
                return (width_val, height_val);
            }
        }
    }
    if let Some(root) = win
        .document()
        .and_then(|doc: Document| doc.document_element())
    {
        let cw: f64 = f64::from(root.client_width());
        let ch: f64 = f64::from(root.client_height());
        if cw >= WEB_AGENT_MIN_CSS_DIM && ch >= WEB_AGENT_MIN_CSS_DIM {
            return (cw, ch);
        }
    }
    let inner_w: f64 = win
        .inner_width()
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .filter(|extent: &f64| extent.is_finite() && *extent >= WEB_AGENT_MIN_CSS_DIM)
        .unwrap_or(f64::from(APP_DEFAULT_WIDTH));
    let inner_h: f64 = win
        .inner_height()
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .filter(|extent: &f64| extent.is_finite() && *extent >= WEB_AGENT_MIN_CSS_DIM)
        .unwrap_or(f64::from(APP_DEFAULT_HEIGHT));
    (inner_w, inner_h)
}

/// Queries initial browser viewport geometry and `devicePixelRatio` before creating `App` so Frame 1 renders at exact physical pixels.
///
/// # Arguments
///
/// - `&Window` - Active browser window object.
///
/// # Returns
///
/// - `(f64, f64, f64, f64, f32)` - Initial `(left, top, css_width, css_height, dpr)` tuple.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_query_initial_viewport(win: &Window) -> (f64, f64, f64, f64, f32) {
    let (css_w, css_h): (f64, f64) = web_agent_read_window_css_viewport(win);
    let (off_left, off_top): (f64, f64) = web_agent_read_visual_viewport_offset(win);
    let (_, _, _, _, dpr): (u32, u32, u32, u32, f32) =
        resolve_web_viewport_dims(css_w, css_h, win.device_pixel_ratio());
    (off_left, off_top, css_w, css_h, dpr)
}

/// Refreshes `WEB_AGENT_CACHED_VIEWPORT` from DOM resize, visualViewport scroll, or DPR changes and flags the viewport dirty when metrics change.
///
/// # Arguments
///
/// - `&Window` - Active browser window object.
/// - `&HtmlCanvasElement` - Active full-viewport canvas element.
///
/// # Returns
///
/// - `bool` - `true` when position, logical CSS size, or DPR changed.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_refresh_cached_viewport(win: &Window, canvas: &HtmlCanvasElement) -> bool {
    let (win_w, win_h): (f64, f64) = web_agent_read_window_css_viewport(win);
    let (vv_left, vv_top): (f64, f64) = web_agent_read_visual_viewport_offset(win);
    let (left, top, css_w, css_h): (f64, f64, f64, f64) = if win_w.is_finite()
        && win_w >= WEB_AGENT_MIN_CSS_DIM
        && win_h.is_finite()
        && win_h >= WEB_AGENT_MIN_CSS_DIM
    {
        (vv_left, vv_top, win_w, win_h)
    } else {
        let rect: DomRect = canvas.get_bounding_client_rect();
        let rect_w: f64 = if rect.width().is_finite() && rect.width() >= WEB_AGENT_MIN_CSS_DIM {
            rect.width()
        } else {
            win_w
        };
        let rect_h: f64 = if rect.height().is_finite() && rect.height() >= WEB_AGENT_MIN_CSS_DIM {
            rect.height()
        } else {
            win_h
        };
        (rect.left(), rect.top(), rect_w, rect_h)
    };
    let (_, _, _, _, dpr): (u32, u32, u32, u32, f32) =
        resolve_web_viewport_dims(css_w, css_h, win.device_pixel_ratio());
    let prev: (f64, f64, f64, f64, f32) = WEB_AGENT_CACHED_VIEWPORT.with(Cell::get);
    let changed: bool = (prev.0 - left).abs() > 0.25
        || (prev.1 - top).abs() > 0.25
        || (prev.2 - css_w).abs() > 0.25
        || (prev.3 - css_h).abs() > 0.25
        || (prev.4 - dpr).abs() > 0.005;
    if changed {
        WEB_AGENT_CACHED_VIEWPORT.with(|cell: &Cell<(f64, f64, f64, f64, f32)>| {
            cell.set((left, top, css_w, css_h, dpr));
        });
        WEB_AGENT_VIEWPORT_DIRTY.with(|flag: &Cell<bool>| flag.set(true));
    }
    changed
}

/// Logs a diagnostic error string to browser `console.error` using pure `Reflect` APIs.
///
/// # Arguments
///
/// - `&str` - Diagnostic message text.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_log_console_error(msg: &str) {
    let g: Object = global();
    let Ok(console_val) = Reflect::get(g.as_ref(), &JsValue::from_str(WEB_PROP_CONSOLE)) else {
        return;
    };
    let Ok(err_val) = Reflect::get(&console_val, &JsValue::from_str(WEB_METHOD_ERROR)) else {
        return;
    };
    let Ok(err_fn) = err_val.dyn_into::<Function>() else {
        return;
    };
    drop(err_fn.call1(&console_val, &JsValue::from_str(msg)));
}

/// Buffers a browser event into the bounded FIFO deferred queue when `WEB_AGENT_RUNTIME` is contended and wakes the rAF pump.
///
/// # Arguments
///
/// - `WebAgentDeferredEvent` - Event to replay on the next non-contended runtime turn.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_push_deferred_event(event: WebAgentDeferredEvent) {
    WEB_AGENT_DEFERRED_EVENTS.with(|slot: &RefCell<VecDeque<WebAgentDeferredEvent>>| {
        if let Ok(mut q) = slot.try_borrow_mut() {
            if q.len() >= WEB_AGENT_MAX_DEFERRED_EVENTS {
                let _: Option<WebAgentDeferredEvent> = q.pop_front();
            }
            q.push_back(event);
        }
    });
    web_agent_mark_needs_frame();
}

/// Returns whether any deferred browser events are awaiting replay into `WEB_AGENT_RUNTIME`.
///
/// # Returns
///
/// - `bool` - `true` when at least one deferred event is buffered.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
fn web_agent_has_deferred_events() -> bool {
    WEB_AGENT_DEFERRED_EVENTS.with(|slot: &RefCell<VecDeque<WebAgentDeferredEvent>>| {
        slot.try_borrow()
            .map(|q: Ref<'_, VecDeque<WebAgentDeferredEvent>>| !q.is_empty())
            .unwrap_or(false)
    })
}

/// Drains buffered deferred browser events in strict FIFO order into `app` and `state`.
///
/// # Arguments
///
/// - `&mut App` - Active WebAssembly `App` instance.
/// - `&mut AgentClientState` - Active client state paired with `app`.
///
/// # Returns
///
/// - `bool` - `true` when at least one deferred event was dispatched.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_drain_deferred_events(app: &mut App, state: &mut AgentClientState) -> bool {
    let mut batch: VecDeque<WebAgentDeferredEvent> = VecDeque::new();
    WEB_AGENT_DEFERRED_EVENTS.with(|slot: &RefCell<VecDeque<WebAgentDeferredEvent>>| {
        if let Ok(mut q) = slot.try_borrow_mut() {
            batch = take(&mut *q);
        }
    });
    if batch.is_empty() {
        return false;
    }
    let wid: WindowId = app.get_window_state().get_id();
    for ev in batch {
        match ev {
            WebAgentDeferredEvent::PointerDown(ptr) => {
                let _: bool = web_agent_flush_pending_inputs(app);
                app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr));
            }
            WebAgentDeferredEvent::PointerUp(ptr) => {
                let _: bool = web_agent_flush_pending_inputs(app);
                app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
            }
            WebAgentDeferredEvent::PointerCancel(pointer_id) => {
                let _: bool = web_agent_flush_pending_inputs(app);
                app.dispatch_window_event(WindowEvent::PointerCancel(wid, pointer_id));
            }
            WebAgentDeferredEvent::KeyDown {
                key,
                code,
                mods,
                repeat,
                ime_active,
            } => {
                let mapped: KeyCode = map_web_dom_key(&key, &code);
                let key_ev: WindowEvent =
                    WindowEvent::KeyDown(wid, KeyEvent::new(mapped, mods, repeat));
                app.dispatch_window_event(key_ev);
                if web_should_dispatch_text_input(ime_active, mods, &key) {
                    app.dispatch_window_event(WindowEvent::TextInput(wid, key));
                }
            }
            WebAgentDeferredEvent::KeyUp { key, code, mods } => {
                let mapped: KeyCode = map_web_dom_key(&key, &code);
                app.dispatch_window_event(WindowEvent::KeyUp(
                    wid,
                    KeyEvent::new(mapped, mods, false),
                ));
            }
            WebAgentDeferredEvent::TextInput(text) => {
                app.dispatch_window_event(WindowEvent::TextInput(wid, text));
            }
            WebAgentDeferredEvent::Ime(ime_ev) => {
                app.dispatch_window_event(WindowEvent::Ime(wid, ime_ev));
            }
            WebAgentDeferredEvent::System(sys_ev) => {
                if matches!(sys_ev, SystemEvent::Foreground) {
                    let _: bool = state.on_foreground_resume();
                }
                app.dispatch_system_event(sys_ev);
                let pump: bool = app.should_pump_frames();
                WEB_AGENT_SHOULD_PUMP.with(|flag: &Cell<bool>| flag.set(pump));
            }
            WebAgentDeferredEvent::FontsReady => {
                app.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        let root_id: NodeId = tree.get_root();
                        let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(root_id, dirty_layout | DIRTY_PAINT);
                    },
                    (),
                );
            }
            WebAgentDeferredEvent::SafeAreaSync => {
                let measured: SafeAreaInsets = web_agent_query_effective_safe_area();
                let effective: SafeAreaInsets = if app.is_immersive_fullscreen() {
                    SafeAreaInsets::default()
                } else {
                    measured
                };
                let current: SafeAreaInsets = app.get_context().get_safe_area().get_untracked();
                if current != effective {
                    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, effective));
                }
            }
        }
    }
    true
}

/// Resolves the currently connected `<canvas>` element, querying `doc` if `WebPlatform` replaced the previous canvas during a backend handoff.
///
/// # Arguments
///
/// - `&Document` - Active browser document.
///
/// # Returns
///
/// - `Option<HtmlCanvasElement>` - Currently connected active `<canvas>` element.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_active_canvas(doc: &Document) -> Option<HtmlCanvasElement> {
    let cached: Option<HtmlCanvasElement> =
        WEB_AGENT_ACTIVE_CANVAS.with(|slot: &RefCell<Option<HtmlCanvasElement>>| {
            slot.try_borrow()
                .ok()
                .and_then(|guard: Ref<'_, Option<HtmlCanvasElement>>| guard.clone())
        });
    if let Some(canvas) = cached
        && canvas.is_connected()
    {
        return Some(canvas);
    }
    let found_el: Element = doc.query_selector(WEB_SELECTOR_CANVAS).ok()??;
    let found_canvas: HtmlCanvasElement = found_el.dyn_into::<HtmlCanvasElement>().ok()?;
    WEB_AGENT_ACTIVE_CANVAS.with(|slot: &RefCell<Option<HtmlCanvasElement>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(found_canvas.clone());
        }
    });
    Some(found_canvas)
}

/// Attaches `webglcontextlost` and `webglcontextrestored` recovery handlers onto `canvas`.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
/// - `&HtmlCanvasElement` - Target `<canvas>` element.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_attach_webgl_context_listeners(win: &Window, canvas: &HtmlCanvasElement) {
    let win_lost: Window = win.clone();
    let on_lost: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |ev: JsValue| {
        web_agent_prevent_default(&ev);
        WEB_AGENT_CONSECUTIVE_RENDER_ERRORS.with(|cell: &Cell<u32>| cell.set(0));
        WEB_AGENT_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
        web_agent_start_raf_pump(&win_lost);
    }) as Box<dyn FnMut(JsValue)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_WEBGL_CONTEXT_LOST,
        on_lost.as_ref().unchecked_ref(),
    ));
    on_lost.forget();
    let win_restored: Window = win.clone();
    let on_restored: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        WEB_AGENT_CONSECUTIVE_RENDER_ERRORS.with(|cell: &Cell<u32>| cell.set(0));
        WEB_AGENT_VIEWPORT_DIRTY.with(|flag: &Cell<bool>| flag.set(true));
        web_agent_push_deferred_event(WebAgentDeferredEvent::FontsReady);
        web_agent_start_raf_pump(&win_restored);
    }) as Box<dyn FnMut(JsValue)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_WEBGL_CONTEXT_RESTORED,
        on_restored.as_ref().unchecked_ref(),
    ));
    on_restored.forget();
}

/// Attaches a pure-`Reflect` browser `ResizeObserver` onto `canvas` with zero `new Function` / `eval` so strict CSP passes cleanly.
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
/// - `&HtmlCanvasElement` - Active `<canvas>` element.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_attach_canvas_resize_observer(win: &Window, canvas: &HtmlCanvasElement) {
    WEB_AGENT_RESIZE_OBSERVER.with(|slot: &RefCell<Option<JsValue>>| {
        if let Ok(mut guard) = slot.try_borrow_mut()
            && let Some(prev_ro) = guard.take()
            && let Ok(disc_val) = Reflect::get(&prev_ro, &JsValue::from_str(WEB_METHOD_DISCONNECT))
            && let Ok(disc_fn) = disc_val.dyn_into::<Function>()
        {
            drop(disc_fn.call0(&prev_ro));
        }
    });
    let Ok(ctor_val) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_CTOR_RESIZE_OBSERVER))
    else {
        return;
    };
    let Ok(ctor_fn) = ctor_val.dyn_into::<Function>() else {
        return;
    };
    let win_ro: Window = win.clone();
    let on_entries: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |entries: JsValue| {
        if !Array::is_array(&entries) {
            return;
        }
        let arr: Array = Array::from(&entries);
        let len: u32 = arr.length();
        if len == 0 {
            return;
        }
        let entry: JsValue = arr.get(len - 1);
        let mut phys_w: f64 = 0.0;
        let mut phys_h: f64 = 0.0;
        if let Ok(dp_box) = Reflect::get(
            &entry,
            &JsValue::from_str(WEB_PROP_DEVICE_PIXEL_CONTENT_BOX),
        ) && Array::is_array(&dp_box)
        {
            let dp_arr: Array = Array::from(&dp_box);
            if dp_arr.length() > 0 {
                let first: JsValue = dp_arr.get(0);
                phys_w = Reflect::get(&first, &JsValue::from_str(WEB_PROP_INLINE_SIZE))
                    .ok()
                    .and_then(|val: JsValue| val.as_f64())
                    .unwrap_or(0.0);
                phys_h = Reflect::get(&first, &JsValue::from_str(WEB_PROP_BLOCK_SIZE))
                    .ok()
                    .and_then(|val: JsValue| val.as_f64())
                    .unwrap_or(0.0);
            }
        }
        let mut css_w: f64 = 0.0;
        let mut css_h: f64 = 0.0;
        if let Ok(rect) = Reflect::get(&entry, &JsValue::from_str(WEB_PROP_CONTENT_RECT))
            && !rect.is_null()
            && !rect.is_undefined()
        {
            css_w = Reflect::get(&rect, &JsValue::from_str(WEB_PROP_WIDTH))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .unwrap_or(0.0);
            css_h = Reflect::get(&rect, &JsValue::from_str(WEB_PROP_HEIGHT))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .unwrap_or(0.0);
        }
        let mut metrics_changed: bool = false;
        if phys_w.is_finite()
            && phys_h.is_finite()
            && phys_w >= WEB_AGENT_MIN_CSS_DIM
            && phys_h >= WEB_AGENT_MIN_CSS_DIM
        {
            let obs_w: u32 = phys_w.round().max(1.0) as u32;
            let obs_h: u32 = phys_h.round().max(1.0) as u32;
            let prev_phys: (u32, u32) = WEB_AGENT_OBSERVED_PHYS_SIZE.with(Cell::get);
            if prev_phys != (obs_w, obs_h) {
                WEB_AGENT_OBSERVED_PHYS_SIZE
                    .with(|cell: &Cell<(u32, u32)>| cell.set((obs_w, obs_h)));
                metrics_changed = true;
            }
        }
        if css_w.is_finite()
            && css_h.is_finite()
            && css_w >= WEB_AGENT_MIN_CSS_DIM
            && css_h >= WEB_AGENT_MIN_CSS_DIM
        {
            let (_, _, _, _, next_dpr): (u32, u32, u32, u32, f32) =
                resolve_web_viewport_dims(css_w, css_h, win_ro.device_pixel_ratio());
            let (left_c, top_c, prev_css_w, prev_css_h, prev_dpr): (f64, f64, f64, f64, f32) =
                WEB_AGENT_CACHED_VIEWPORT.with(Cell::get);
            if (prev_css_w - css_w).abs() > 0.25
                || (prev_css_h - css_h).abs() > 0.25
                || (prev_dpr - next_dpr).abs() > 0.005
            {
                WEB_AGENT_CACHED_VIEWPORT.with(|cell: &Cell<(f64, f64, f64, f64, f32)>| {
                    cell.set((left_c, top_c, css_w, css_h, next_dpr));
                });
                metrics_changed = true;
            }
            WEB_AGENT_OBSERVER_HAS_RECT.with(|flag: &Cell<bool>| flag.set(true));
        }
        if metrics_changed {
            web_agent_schedule_viewport_resize(&win_ro);
        }
    }) as Box<dyn FnMut(JsValue)>);
    let ctor_args: Array = Array::of1(on_entries.as_ref().unchecked_ref());
    let Ok(ro_val) = Reflect::construct(&ctor_fn, &ctor_args) else {
        return;
    };
    let Ok(obs_val) = Reflect::get(&ro_val, &JsValue::from_str(WEB_METHOD_OBSERVE)) else {
        return;
    };
    let Ok(obs_fn) = obs_val.dyn_into::<Function>() else {
        return;
    };
    let opts: Object = Object::new();
    let _: Result<bool, JsValue> = Reflect::set(
        opts.as_ref(),
        &JsValue::from_str(WEB_PROP_BOX),
        &JsValue::from_str(WEB_BOX_DEVICE_PIXEL_CONTENT),
    );
    let attached: bool = obs_fn
        .call2(&ro_val, canvas.as_ref(), opts.as_ref())
        .is_ok()
        || obs_fn.call1(&ro_val, canvas.as_ref()).is_ok();
    if attached {
        on_entries.forget();
        WEB_AGENT_RESIZE_OBSERVER.with(|slot: &RefCell<Option<JsValue>>| {
            if let Ok(mut guard) = slot.try_borrow_mut() {
                *guard = Some(ro_val);
            }
        });
    }
}

/// Arms an event-driven `matchMedia("(resolution: <dpr>dppx)")` watcher in pure Rust without `new Function` / `eval`.
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_arm_dpr_media_watcher(win: &Window) {
    let raw_dpr: f64 = win.device_pixel_ratio();
    let safe_dpr: f64 = if raw_dpr.is_finite() && raw_dpr > 0.0 {
        raw_dpr
    } else {
        1.0
    };
    let query: String = format!("(resolution: {safe_dpr}dppx)");
    let Ok(Some(mql)) = win.match_media(&query) else {
        return;
    };
    let win_next: Window = win.clone();
    let on_change: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        WEB_AGENT_OBSERVED_PHYS_SIZE.with(|cell: &Cell<(u32, u32)>| cell.set((0, 0)));
        web_agent_schedule_viewport_resize(&win_next);
        web_agent_arm_dpr_media_watcher(&win_next);
    }) as Box<dyn FnMut(JsValue)>);
    if mql
        .add_event_listener_with_callback(WEB_EVENT_CHANGE, on_change.as_ref().unchecked_ref())
        .is_ok()
    {
        WEB_AGENT_DPR_WATCHER.with(|slot: &WebDprWatcher| {
            if let Ok(mut guard) = slot.try_borrow_mut() {
                if let Some((prev_mql, prev_cb)) = guard.take() {
                    drop(prev_mql.remove_event_listener_with_callback(
                        WEB_EVENT_CHANGE,
                        prev_cb.as_ref().unchecked_ref(),
                    ));
                }
                *guard = Some((mql, on_change));
            }
        });
    }
}

/// Attaches a one-shot `document.fonts.ready` Promise callback in pure Rust with rejection handling and zero `new Function` / `eval`.
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
/// - `&Document` - Active browser `Document`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_attach_fonts_ready_listener(win: &Window, doc: &Document) {
    let Ok(fonts) = Reflect::get(doc.as_ref(), &JsValue::from_str(WEB_PROP_FONTS)) else {
        return;
    };
    if fonts.is_null() || fonts.is_undefined() {
        return;
    }
    let Ok(ready_val) = Reflect::get(&fonts, &JsValue::from_str(WEB_PROP_READY)) else {
        return;
    };
    let Ok(promise) = ready_val.dyn_into::<Promise>() else {
        return;
    };
    let win_fonts: Window = win.clone();
    let on_ready: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        let mut applied: bool = false;
        WEB_AGENT_RUNTIME.with(|slot: &RefCell<Option<(App, AgentClientState)>>| {
            if let Ok(mut borrow) = slot.try_borrow_mut()
                && let Some((app, _)) = borrow.as_mut()
            {
                app.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        let root_id: NodeId = tree.get_root();
                        let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(root_id, dirty_layout | DIRTY_PAINT);
                    },
                    (),
                );
                applied = true;
            }
        });
        if !applied {
            web_agent_push_deferred_event(WebAgentDeferredEvent::FontsReady);
            return;
        }
        WEB_AGENT_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
        if web_agent_should_pump_frames() {
            web_agent_start_raf_pump(&win_fonts);
        }
    }) as Box<dyn FnMut(JsValue)>);
    let on_err: Closure<dyn FnMut(JsValue)> =
        Closure::wrap(Box::new(move |_: JsValue| {}) as Box<dyn FnMut(JsValue)>);
    let _: Promise = promise.then2(&on_ready, &on_err);
    on_ready.forget();
    on_err.forget();
}

/// Ensures `WEB_AGENT_ACTIVE_CANVAS` points to the live connected `<canvas>` and rebinds observers after a backend canvas handoff.
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
/// - `&Document` - Active browser `Document`.
///
/// # Returns
///
/// - `Option<HtmlCanvasElement>` - Currently connected active `<canvas>` element.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_sync_active_canvas(win: &Window, doc: &Document) -> Option<HtmlCanvasElement> {
    let was_connected: bool =
        WEB_AGENT_ACTIVE_CANVAS.with(|slot: &RefCell<Option<HtmlCanvasElement>>| {
            slot.try_borrow()
                .ok()
                .and_then(|guard: Ref<'_, Option<HtmlCanvasElement>>| {
                    guard.as_ref().map(|c: &HtmlCanvasElement| c.is_connected())
                })
                .unwrap_or(false)
        });
    let active: HtmlCanvasElement = web_agent_active_canvas(doc)?;
    if !was_connected {
        WEB_AGENT_APPLIED_VIEWPORT_RECT.with(|cell: &Cell<(f64, f64, f64, f64)>| {
            cell.set((0.0, 0.0, 0.0, 0.0));
        });
        WEB_AGENT_OBSERVED_PHYS_SIZE.with(|cell: &Cell<(u32, u32)>| cell.set((0, 0)));
        WEB_AGENT_OBSERVER_HAS_RECT.with(|flag: &Cell<bool>| flag.set(false));
        WEB_AGENT_VIEWPORT_DIRTY.with(|flag: &Cell<bool>| flag.set(true));
        web_agent_attach_canvas_resize_observer(win, &active);
        web_agent_attach_webgl_context_listeners(win, &active);
    }
    Some(active)
}

/// Applies the cached `(css_w, css_h, dpr)` metrics to the `<canvas>` backing store and `App`.
///
/// # Arguments
///
/// - `&HtmlCanvasElement` - Active full-viewport canvas element.
///
/// # Returns
///
/// - `Option<bool>` - `Some(changed)` when applied to `App`, or `None` when `WEB_AGENT_RUNTIME` was mutably borrowed.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_apply_cached_viewport(canvas: &HtmlCanvasElement) -> Option<bool> {
    let (left, top, css_w, css_h, dpr): (f64, f64, f64, f64, f32) =
        WEB_AGENT_CACHED_VIEWPORT.with(Cell::get);
    let css_changed: bool = web_agent_sync_canvas_css_rect(canvas, left, top, css_w, css_h);
    let safe_dpr: f32 =
        ViewportMetrics::clamp_scale(dpr).clamp(WEB_AGENT_DPR_MIN, WEB_AGENT_DPR_MAX);
    let est_w: u32 = ViewportMetrics::compute_lossless_physical_dim(css_w, safe_dpr);
    let est_h: u32 = ViewportMetrics::compute_lossless_physical_dim(css_h, safe_dpr);
    let (obs_w, obs_h): (u32, u32) = WEB_AGENT_OBSERVED_PHYS_SIZE.with(Cell::get);
    let has_obs: bool =
        obs_w >= 64 && obs_h >= 64 && obs_w.abs_diff(est_w) <= 2 && obs_h.abs_diff(est_h) <= 2;
    let (phys_w, phys_h): (u32, u32) = if has_obs {
        (obs_w, obs_h)
    } else {
        (est_w, est_h)
    };
    let metrics: ViewportMetrics =
        ViewportMetrics::from_exact(css_w, css_h, phys_w, phys_h, safe_dpr);
    WEB_AGENT_RUNTIME.with(|slot: &RefCell<Option<(App, AgentClientState)>>| {
        let Ok(mut borrow) = slot.try_borrow_mut() else {
            return None;
        };
        let Some((app, _)) = borrow.as_mut() else {
            return Some(css_changed);
        };
        let ws: WindowState = app.get_window_state();
        let prev_metrics: ViewportMetrics = ViewportMetrics::from_exact(
            f64::from(ws.get_logical_width()),
            f64::from(ws.get_logical_height()),
            ws.get_physical_width(),
            ws.get_physical_height(),
            ws.get_scale_factor(),
        );
        let size_diff: bool = metrics.has_changed(prev_metrics)
            || canvas.width() != phys_w
            || canvas.height() != phys_h;
        if !size_diff {
            return Some(css_changed);
        }
        if canvas.width() != phys_w {
            canvas.set_width(phys_w);
        }
        if canvas.height() != phys_h {
            canvas.set_height(phys_h);
        }
        app.set_exact_physical_viewport(phys_w, phys_h, safe_dpr);
        Some(true)
    })
}

/// Checks whether the browser document is in installed PWA standalone/fullscreen/minimal-ui mode or active DOM Fullscreen.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
/// - `&Document` - Active browser document.
///
/// # Returns
///
/// - `bool` - `true` when no browser top toolbar separates the canvas from the physical screen top.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
fn web_agent_is_standalone_or_fullscreen(win: &Window, doc: &Document) -> bool {
    if doc.fullscreen_element().is_some() {
        return true;
    }
    let webkit_fs: bool = Reflect::get(
        doc.as_ref(),
        &JsValue::from_str(WEB_PROP_WEBKIT_FULLSCREEN_ELEMENT),
    )
    .ok()
    .is_some_and(|val: JsValue| !val.is_null() && !val.is_undefined());
    if webkit_fs {
        return true;
    }
    for query in [
        WEB_MEDIA_DISPLAY_STANDALONE,
        WEB_MEDIA_DISPLAY_FULLSCREEN,
        WEB_MEDIA_DISPLAY_MINIMAL_UI,
    ] {
        if let Ok(Some(mql)) = win.match_media(query)
            && mql.matches()
        {
            return true;
        }
    }
    let nav: Navigator = win.navigator();
    Reflect::get(nav.as_ref(), &JsValue::from_str(WEB_PROP_STANDALONE))
        .ok()
        .and_then(|val: JsValue| val.as_bool())
        .unwrap_or(false)
}

/// Measures the browser's `100lvh` CSS height in logical pixels via a hidden zero-size DOM probe.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
/// - `&Document` - Active browser document.
///
/// # Returns
///
/// - `f32` - Resolved `100lvh` height in CSS pixels (`0.0` when unsupported).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
fn web_agent_query_lvh_px(win: &Window, doc: &Document) -> f32 {
    let probe: Element = if let Some(existing) = doc.get_element_by_id(WEB_LVH_PROBE_ID) {
        existing
    } else {
        let Ok(el) = doc.create_element(WEB_TAG_DIV) else {
            return 0.0;
        };
        drop(el.set_attribute(WEB_IME_ATTR_ID, WEB_LVH_PROBE_ID));
        drop(el.set_attribute(WEB_IME_ATTR_STYLE, WEB_LVH_PROBE_STYLE));
        let Some(parent): Option<Element> = doc
            .body()
            .map(|body: HtmlElement| body.into())
            .or_else(|| doc.document_element())
        else {
            return 0.0;
        };
        drop(parent.append_child(el.as_ref()));
        el
    };
    let Ok(get_style_val) = Reflect::get(
        win.as_ref(),
        &JsValue::from_str(WEB_METHOD_GET_COMPUTED_STYLE),
    ) else {
        return 0.0;
    };
    let Ok(get_style_fn) = get_style_val.dyn_into::<Function>() else {
        return 0.0;
    };
    let Ok(style_decl) = get_style_fn.call1(win.as_ref(), probe.as_ref()) else {
        return 0.0;
    };
    let Ok(get_prop_val) = Reflect::get(
        &style_decl,
        &JsValue::from_str(WEB_METHOD_GET_PROPERTY_VALUE),
    ) else {
        return 0.0;
    };
    let Ok(get_prop_fn) = get_prop_val.dyn_into::<Function>() else {
        return 0.0;
    };
    let Ok(raw_val) = get_prop_fn.call1(&style_decl, &JsValue::from_str(WEB_CSS_PROP_MAX_HEIGHT))
    else {
        return 0.0;
    };
    let Some(text) = raw_val.as_string() else {
        return 0.0;
    };
    let trimmed: &str = text.trim();
    let numeric: &str = trimmed
        .strip_suffix(WEB_CSS_PX_SUFFIX)
        .unwrap_or(trimmed)
        .trim();
    let parsed: f32 = numeric.parse::<f32>().unwrap_or(0.0);
    if parsed.is_finite() && parsed >= 64.0 {
        parsed
    } else {
        0.0
    }
}

/// Queries browser CSS `env(safe-area-inset-*)` and sanitizes non-obstructing top insets in normal mobile browser tabs.
///
/// # Returns
///
/// - `SafeAreaInsets` - Effective safe-area insets for the active browser `<canvas>`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
fn web_agent_query_effective_safe_area() -> SafeAreaInsets {
    let raw: SafeAreaInsets = WebPlatform::query_safe_area_insets();
    let Some(win) = window() else {
        return raw;
    };
    let Some(doc) = win.document() else {
        return raw;
    };
    let (vp_w, vp_h): (f64, f64) = web_agent_read_window_css_viewport(&win);
    let lvh_h: f32 = web_agent_query_lvh_px(&win, &doc);
    let eff_vp_h: f32 = (vp_h as f32).max(lvh_h);
    let screen_axis_h: f32 = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_SCREEN))
        .ok()
        .filter(|val: &JsValue| !val.is_null() && !val.is_undefined())
        .map_or(0.0, |scr: JsValue| {
            let sw: f32 = Reflect::get(&scr, &JsValue::from_str(WEB_PROP_WIDTH))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|val: &f64| val.is_finite() && *val >= 64.0)
                .map_or(0.0, |val: f64| val as f32);
            let sh: f32 = Reflect::get(&scr, &JsValue::from_str(WEB_PROP_HEIGHT))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|val: &f64| val.is_finite() && *val >= 64.0)
                .map_or(0.0, |val: f64| val as f32);
            if sw <= 0.0 || sh <= 0.0 {
                0.0
            } else if (vp_w as f32) > eff_vp_h {
                sw.min(sh)
            } else {
                sw.max(sh)
            }
        });
    let canvas_top: f32 = doc
        .query_selector(WEB_SELECTOR_CANVAS)
        .ok()
        .flatten()
        .map_or(0.0, |el: Element| {
            let top: f64 = el.get_bounding_client_rect().top();
            if top.is_finite() && top > 0.0 {
                top as f32
            } else {
                0.0
            }
        });
    let standalone_or_fs: bool = web_agent_is_standalone_or_fullscreen(&win, &doc);
    PlatformCapabilities::sanitize_web_safe_area_insets(
        raw,
        standalone_or_fs,
        eff_vp_h,
        screen_axis_h,
        canvas_top,
    )
}

/// Re-queries browser CSS `env(safe-area-inset-*)` values and dispatches `WindowEvent::SafeAreaChanged` when changed.
///
/// # Returns
///
/// - `bool` - `true` when effective safe-area insets changed.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_sync_safe_area() -> bool {
    let measured: SafeAreaInsets = web_agent_query_effective_safe_area();
    let mut contended: bool = false;
    let changed: bool =
        WEB_AGENT_RUNTIME.with(|slot: &RefCell<Option<(App, AgentClientState)>>| {
            let Ok(mut borrow) = slot.try_borrow_mut() else {
                contended = true;
                return false;
            };
            let Some((app, _)) = borrow.as_mut() else {
                return false;
            };
            let effective: SafeAreaInsets = if app.is_immersive_fullscreen() {
                SafeAreaInsets::default()
            } else {
                measured
            };
            let current: SafeAreaInsets = app.get_context().get_safe_area().get_untracked();
            if current == effective {
                return false;
            }
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, effective));
            true
        });
    if contended {
        web_agent_push_deferred_event(WebAgentDeferredEvent::SafeAreaSync);
    }
    changed
}

/// Returns whether the active WebAssembly `App` should pump `requestAnimationFrame` frames.
///
/// # Returns
///
/// - `bool` - `false` while background-frozen or shutting down.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_should_pump_frames() -> bool {
    WEB_AGENT_RUNTIME.with(|slot: &RefCell<Option<(App, AgentClientState)>>| {
        match slot.try_borrow() {
            Ok(guard) => {
                let pump: bool = guard
                    .as_ref()
                    .map(|(app, _): &(App, AgentClientState)| app.should_pump_frames())
                    .unwrap_or(false);
                WEB_AGENT_SHOULD_PUMP.with(|flag: &Cell<bool>| flag.set(pump));
                pump
            }
            Err(_) => WEB_AGENT_SHOULD_PUMP.with(Cell::get),
        }
    })
}

/// Schedules the retained browser `requestAnimationFrame` callback if no frame is already pending.
///
/// # Arguments
///
/// - `&Window` - Active browser window object.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_start_raf_pump(win: &Window) {
    if !web_agent_should_pump_frames() {
        return;
    }
    let already_scheduled: bool =
        WEB_AGENT_RAF_ID.with(|id_cell: &Cell<Option<i32>>| id_cell.get().is_some());
    if already_scheduled {
        return;
    }
    WEB_AGENT_RAF_CALLBACK.with(|slot: &RefCell<Option<WebRafCallback>>| {
        if let Ok(cb_ref) = slot.try_borrow()
            && let Some(callback_fn) = cb_ref.as_ref()
        {
            let func: &Function = callback_fn.as_ref().unchecked_ref();
            if let Ok(req_id) = win.request_animation_frame(func) {
                WEB_AGENT_RAF_ID.with(|id_cell: &Cell<Option<i32>>| id_cell.set(Some(req_id)));
            }
        }
    });
}

/// Cancels any pending browser `requestAnimationFrame` callback for zero-CPU background sleep.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_stop_raf_pump() {
    let pending_id: Option<i32> =
        WEB_AGENT_RAF_ID.with(|id_cell: &Cell<Option<i32>>| id_cell.take());
    if let Some(req_id) = pending_id
        && let Some(win) = window()
    {
        drop(win.cancel_animation_frame(req_id));
    }
    WEB_AGENT_RAF_LAST_TS.with(|ts_cell: &Cell<f64>| ts_cell.set(0.0));
}

/// Marks the coalesced Web animation-frame dirty flag and wakes the demand-driven `requestAnimationFrame` pump.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_mark_needs_frame() {
    WEB_AGENT_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
    let idle: bool = WEB_AGENT_RAF_ID.with(|id_cell: &Cell<Option<i32>>| id_cell.get().is_none());
    if idle && let Some(win) = window() {
        web_agent_start_raf_pump(&win);
    }
}

/// Marks viewport geometry dirty and schedules one coalesced resize update on the next `requestAnimationFrame`.
///
/// # Arguments
///
/// - `&Window` - Active browser window object.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_schedule_viewport_resize(win: &Window) {
    WEB_AGENT_PENDING_RESIZE.with(|flag: &Cell<bool>| flag.set(true));
    WEB_AGENT_VIEWPORT_DIRTY.with(|flag: &Cell<bool>| flag.set(true));
    WEB_AGENT_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
    web_agent_start_raf_pump(win);
}

/// Attaches a non-passive browser DOM event listener so `preventDefault()` works on `wheel` events.
///
/// # Arguments
///
/// - `&EventTarget` - Target DOM node receiving the listener.
/// - `&str` - DOM event name.
/// - `&Function` - JavaScript callback function.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_add_non_passive_listener(target: &EventTarget, event: &str, callback: &Function) {
    let opts: Object = Object::new();
    let _: Result<bool, JsValue> = Reflect::set(
        opts.as_ref(),
        &JsValue::from_str(WEB_OPT_PASSIVE),
        &JsValue::FALSE,
    );
    if let Ok(add_val) = Reflect::get(
        target.as_ref(),
        &JsValue::from_str(WEB_METHOD_ADD_EVENT_LISTENER),
    ) && let Ok(add_fn) = add_val.dyn_into::<Function>()
        && add_fn
            .call3(
                target.as_ref(),
                &JsValue::from_str(event),
                callback.as_ref(),
                opts.as_ref(),
            )
            .is_ok()
    {
        return;
    }
    drop(target.add_event_listener_with_callback(event, callback));
}

/// Dispatches a browser-originated `SystemEvent` into the active WebAssembly `App` and manages the rAF pump accordingly.
///
/// # Arguments
///
/// - `SystemEvent` - Cross-platform system or lifecycle event.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_dispatch_system_event(event: SystemEvent) {
    let was_paused: bool = !WEB_AGENT_SHOULD_PUMP.with(Cell::get);
    let mut should_pump: bool = false;
    let mut has_work: bool = false;
    let mut handled: bool = false;
    let mut pending_event: Option<SystemEvent> = Some(event);
    WEB_AGENT_RUNTIME.with(|slot: &RefCell<Option<(App, AgentClientState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, state)) = borrow.as_mut()
            && let Some(ev) = pending_event.take()
        {
            let _: bool = web_agent_drain_deferred_events(app, state);
            if matches!(ev, SystemEvent::Foreground) {
                WEB_AGENT_CONSECUTIVE_RENDER_ERRORS.with(|cell: &Cell<u32>| cell.set(0));
                let _: bool = state.on_foreground_resume();
            }
            app.dispatch_system_event(ev);
            should_pump = app.should_pump_frames();
            has_work = app.has_pending_work() || state.has_pending_mobile_runtime_work();
            handled = true;
        }
    });
    if !handled {
        if let Some(ev) = pending_event {
            web_agent_push_deferred_event(WebAgentDeferredEvent::System(ev));
        }
        return;
    }
    WEB_AGENT_SHOULD_PUMP.with(|flag: &Cell<bool>| flag.set(should_pump));
    if !should_pump {
        web_agent_stop_raf_pump();
    } else if was_paused
        || has_work
        || Context::is_frame_needed()
        || WEB_AGENT_NEEDS_FRAME.with(Cell::get)
        || WEB_AGENT_VIEWPORT_DIRTY.with(Cell::get)
    {
        WEB_AGENT_RAF_LAST_TS.with(|ts_cell: &Cell<f64>| ts_cell.set(0.0));
        web_agent_mark_needs_frame();
        if let Some(win) = window() {
            web_agent_start_raf_pump(&win);
        }
    }
}

/// Wakes the WebAssembly runtime back to `Foreground` when user input arrives on a visible tab whose rAF pump was parked.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_ensure_visible_foreground() {
    if WEB_AGENT_SHOULD_PUMP.with(Cell::get) {
        return;
    }
    let is_hidden: bool = window()
        .and_then(|win: Window| win.document())
        .map(|doc: Document| doc.hidden())
        .unwrap_or(false);
    if !is_hidden {
        web_agent_dispatch_system_event(SystemEvent::Foreground);
    }
}

/// Normalizes a browser `PointerEvent.pointerId` into a non-zero cross-platform pointer identifier.
///
/// # Arguments
///
/// - `&web_sys::PointerEvent` - Browser DOM pointer event.
///
/// # Returns
///
/// - `u64` - Stable non-zero pointer identifier.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_pointer_id_from_dom(ev: &web_sys::PointerEvent) -> u64 {
    (ev.pointer_id() as i64).unsigned_abs().saturating_add(1)
}

/// Converts a browser DOM `PointerEvent` into an `euv::PointerEvent` using cached canvas coordinates.
///
/// # Arguments
///
/// - `&web_sys::PointerEvent` - Browser DOM pointer event.
/// - `Option<bool>` - Explicit pressed override (`Some(true)` on down, `Some(false)` on up, `None` to inspect `buttons()`).
///
/// # Returns
///
/// - `PointerEvent` - Normalized cross-platform pointer event.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_pointer_from_dom(
    ev: &web_sys::PointerEvent,
    force_pressed: Option<bool>,
) -> PointerEvent {
    let (left, top, _, _, _): (f64, f64, f64, f64, f32) = WEB_AGENT_CACHED_VIEWPORT.with(Cell::get);
    let pos_x: f32 = (f64::from(ev.client_x()) - left) as f32;
    let pos_y: f32 = (f64::from(ev.client_y()) - top) as f32;
    let pid: u64 = web_agent_pointer_id_from_dom(ev);
    let ptype: String = ev.pointer_type();
    let device: PointerDevice = if ptype == WEB_PTR_TYPE_TOUCH {
        PointerDevice::Touch
    } else if ptype == WEB_PTR_TYPE_PEN {
        PointerDevice::Stylus
    } else {
        PointerDevice::Mouse
    };
    let is_pressed: bool =
        force_pressed.unwrap_or_else(|| ev.buttons() != 0 || device == PointerDevice::Touch);
    let pressure: f32 = if is_pressed { 1.0 } else { 0.0 };
    let mods: Modifiers =
        Modifiers::new(ev.shift_key(), ev.ctrl_key(), ev.alt_key(), ev.meta_key());
    let button: PointerButton = match ev.button() {
        2 => PointerButton::Secondary,
        1 => PointerButton::Auxiliary,
        _ => PointerButton::Primary,
    };
    PointerEvent::new(
        pid,
        device,
        Point::new(pos_x, pos_y),
        button,
        pressure,
        mods,
    )
}

/// Flushes coalesced pointer-move and wheel scroll slots into `app` once per rAF or before a discrete pointer event.
///
/// # Arguments
///
/// - `&mut App` - Active WebAssembly `App`.
///
/// # Returns
///
/// - `bool` - `true` when drained inputs require rendering a new frame.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_flush_pending_inputs(app: &mut App) -> bool {
    let mut needs_redraw: bool = false;
    let pending_move: Option<PointerEvent> =
        WEB_AGENT_PENDING_POINTER_MOVE.with(|cell: &Cell<Option<PointerEvent>>| cell.take());
    if let Some(ptr) = pending_move {
        let rev_before: u64 = app.get_scene().with_read(SceneTree::get_revision, 0);
        let cursor_before: CursorIcon = app.get_last_cursor();
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerMove(wid, ptr));
        let rev_after: u64 = app.get_scene().with_read(SceneTree::get_revision, 0);
        let cursor_after: CursorIcon = app.get_last_cursor();
        let active_drag: bool =
            ptr.get_pressure() > 0.0 || ptr.get_device() != PointerDevice::Mouse;
        let has_anim: bool = app
            .get_scene()
            .with_read(SceneTree::has_active_transitions, false);
        needs_redraw = rev_after != rev_before
            || cursor_after != cursor_before
            || active_drag
            || has_anim
            || Context::is_frame_needed();
    }
    let pending_scroll: Option<(f32, f32, f32, f32)> =
        WEB_AGENT_PENDING_SCROLL.with(|cell: &Cell<Option<(f32, f32, f32, f32)>>| cell.take());
    if let Some((pos_x, pos_y, dx, dy)) = pending_scroll {
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(pos_x, pos_y),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(dx, dy)));
        needs_redraw = true;
    }
    needs_redraw
}

/// Drains coalesced pointer-move and wheel scroll slots once at the start of a browser `requestAnimationFrame` tick.
///
/// # Returns
///
/// - `bool` - `true` when drained inputs require rendering a new frame.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_drain_pending_inputs_for_raf() -> bool {
    let has_pending: bool = WEB_AGENT_PENDING_POINTER_MOVE
        .with(|cell: &Cell<Option<PointerEvent>>| cell.get().is_some())
        || WEB_AGENT_PENDING_SCROLL
            .with(|cell: &Cell<Option<(f32, f32, f32, f32)>>| cell.get().is_some());
    if !has_pending {
        return false;
    }
    WEB_AGENT_RUNTIME.with(|slot: &RefCell<Option<(App, AgentClientState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, _)) = borrow.as_mut()
        {
            web_agent_flush_pending_inputs(app)
        } else {
            false
        }
    })
}

/// Coalesces a browser pointer move into a single rAF-drained slot and wakes the rAF pump if idle.
///
/// # Arguments
///
/// - `PointerEvent` - Normalized pointer move event.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_queue_pointer_move(ptr: PointerEvent) {
    WEB_AGENT_PENDING_POINTER_MOVE.with(|cell: &Cell<Option<PointerEvent>>| cell.set(Some(ptr)));
    let idle: bool = WEB_AGENT_RAF_ID.with(|id_cell: &Cell<Option<i32>>| id_cell.get().is_none());
    if idle && let Some(win) = window() {
        web_agent_start_raf_pump(&win);
    }
}

/// Dispatches a browser pointer press into the active WebAssembly runtime and schedules a redraw.
///
/// # Arguments
///
/// - `PointerEvent` - Normalized pointer press event.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_queue_pointer_down(ptr: PointerEvent) {
    WEB_AGENT_CONSECUTIVE_RENDER_ERRORS.with(|cell: &Cell<u32>| cell.set(0));
    web_agent_ensure_visible_foreground();
    let mut queued: bool = false;
    WEB_AGENT_RUNTIME.with(|slot: &RefCell<Option<(App, AgentClientState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, state)) = borrow.as_mut()
        {
            let _: bool = web_agent_drain_deferred_events(app, state);
            let _: bool = web_agent_flush_pending_inputs(app);
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr));
            queued = true;
        }
    });
    if queued {
        web_agent_mark_needs_frame();
    } else {
        web_agent_push_deferred_event(WebAgentDeferredEvent::PointerDown(ptr));
    }
}

/// Dispatches a browser pointer release into the active WebAssembly runtime and schedules a redraw.
///
/// # Arguments
///
/// - `PointerEvent` - Normalized pointer release event.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_queue_pointer_up(ptr: PointerEvent) {
    WEB_AGENT_CONSECUTIVE_RENDER_ERRORS.with(|cell: &Cell<u32>| cell.set(0));
    let mut queued: bool = false;
    WEB_AGENT_RUNTIME.with(|slot: &RefCell<Option<(App, AgentClientState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, state)) = borrow.as_mut()
        {
            let _: bool = web_agent_drain_deferred_events(app, state);
            let _: bool = web_agent_flush_pending_inputs(app);
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
            queued = true;
        }
    });
    if queued {
        web_agent_mark_needs_frame();
    } else {
        web_agent_push_deferred_event(WebAgentDeferredEvent::PointerUp(ptr));
    }
}

/// Dispatches a browser pointer cancel (`0` cancels all contacts) into the active WebAssembly runtime.
///
/// # Arguments
///
/// - `u64` - Cancelled pointer identifier (`0` cancels all active pointers).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_queue_pointer_cancel(pointer_id: u64) {
    let mut queued: bool = false;
    WEB_AGENT_RUNTIME.with(|slot: &RefCell<Option<(App, AgentClientState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, state)) = borrow.as_mut()
        {
            let _: bool = web_agent_drain_deferred_events(app, state);
            let _: bool = web_agent_flush_pending_inputs(app);
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::PointerCancel(wid, pointer_id));
            queued = true;
        }
    });
    if queued {
        web_agent_mark_needs_frame();
    } else {
        web_agent_push_deferred_event(WebAgentDeferredEvent::PointerCancel(pointer_id));
    }
}

/// Coalesces a normalized browser wheel scroll delta at `(pos_x, pos_y)` into a single rAF-drained slot.
///
/// # Arguments
///
/// - `f32` - Pointer X coordinate inside the canvas.
/// - `f32` - Pointer Y coordinate inside the canvas.
/// - `f32` - Normalized horizontal scroll delta.
/// - `f32` - Normalized vertical scroll delta.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_queue_scroll(pos_x: f32, pos_y: f32, dx: f32, dy: f32) {
    WEB_AGENT_CONSECUTIVE_RENDER_ERRORS.with(|cell: &Cell<u32>| cell.set(0));
    web_agent_ensure_visible_foreground();
    WEB_AGENT_PENDING_SCROLL.with(|cell: &Cell<Option<(f32, f32, f32, f32)>>| {
        let next: (f32, f32, f32, f32) = match cell.get() {
            Some((_, _, prev_dx, prev_dy)) => (pos_x, pos_y, prev_dx + dx, prev_dy + dy),
            None => (pos_x, pos_y, dx, dy),
        };
        cell.set(Some(next));
    });
    web_agent_mark_needs_frame();
}

/// Dispatches a browser key-down and optional printable text event into the active WebAssembly runtime.
///
/// # Arguments
///
/// - `&str` - DOM `KeyboardEvent.key` string.
/// - `&str` - DOM physical `KeyboardEvent.code` string.
/// - `Modifiers` - Active Shift/Ctrl/Alt/Meta modifiers.
/// - `bool` - Whether the event is a key auto-repeat.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_queue_key_down(key: &str, code_str: &str, mods: Modifiers, repeat: bool) {
    if WEB_AGENT_IME_COMPOSING.with(Cell::get) {
        return;
    }
    WEB_AGENT_CONSECUTIVE_RENDER_ERRORS.with(|cell: &Cell<u32>| cell.set(0));
    web_agent_ensure_visible_foreground();
    let ime_active: bool = WEB_AGENT_IME_ACTIVE.with(Cell::get);
    let mut queued: bool = false;
    WEB_AGENT_RUNTIME.with(|slot: &RefCell<Option<(App, AgentClientState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, state)) = borrow.as_mut()
        {
            let _: bool = web_agent_drain_deferred_events(app, state);
            let wid: WindowId = app.get_window_state().get_id();
            let code: KeyCode = map_web_dom_key(key, code_str);
            let key_ev: WindowEvent = WindowEvent::KeyDown(wid, KeyEvent::new(code, mods, repeat));
            app.dispatch_window_event(key_ev);
            if web_should_dispatch_text_input(ime_active, mods, key) {
                app.dispatch_window_event(WindowEvent::TextInput(wid, key.to_string()));
            }
            queued = true;
        }
    });
    if queued {
        web_agent_mark_needs_frame();
    } else {
        web_agent_push_deferred_event(WebAgentDeferredEvent::KeyDown {
            key: key.to_string(),
            code: code_str.to_string(),
            mods,
            repeat,
            ime_active,
        });
    }
}

/// Dispatches a browser key-up event into the active WebAssembly runtime.
///
/// # Arguments
///
/// - `&str` - DOM `KeyboardEvent.key` string.
/// - `&str` - DOM physical `KeyboardEvent.code` string.
/// - `Modifiers` - Active Shift/Ctrl/Alt/Meta modifiers.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_queue_key_up(key: &str, code_str: &str, mods: Modifiers) {
    let mut queued: bool = false;
    WEB_AGENT_RUNTIME.with(|slot: &RefCell<Option<(App, AgentClientState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, state)) = borrow.as_mut()
        {
            let _: bool = web_agent_drain_deferred_events(app, state);
            let wid: WindowId = app.get_window_state().get_id();
            let code: KeyCode = map_web_dom_key(key, code_str);
            app.dispatch_window_event(WindowEvent::KeyUp(wid, KeyEvent::new(code, mods, false)));
            queued = true;
        }
    });
    if !queued {
        web_agent_push_deferred_event(WebAgentDeferredEvent::KeyUp {
            key: key.to_string(),
            code: code_str.to_string(),
            mods,
        });
    }
}

/// Dispatches committed IME, virtual keyboard, or clipboard paste text into the active WebAssembly runtime.
///
/// # Arguments
///
/// - `String` - Non-empty UTF-8 text payload.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_queue_text_input(text: String) {
    if text.is_empty() {
        return;
    }
    WEB_AGENT_CONSECUTIVE_RENDER_ERRORS.with(|cell: &Cell<u32>| cell.set(0));
    let mut queued: bool = false;
    let mut pending_text: Option<String> = Some(text);
    WEB_AGENT_RUNTIME.with(|slot: &RefCell<Option<(App, AgentClientState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, state)) = borrow.as_mut()
            && let Some(payload) = pending_text.take()
        {
            let _: bool = web_agent_drain_deferred_events(app, state);
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::TextInput(wid, payload));
            queued = true;
        }
    });
    if queued {
        web_agent_mark_needs_frame();
    } else if let Some(payload) = pending_text {
        web_agent_push_deferred_event(WebAgentDeferredEvent::TextInput(payload));
    }
}

/// Extracts plain UTF-8 text from a browser DOM `paste` event.
///
/// # Arguments
///
/// - `&JsValue` - Browser DOM `paste` event.
///
/// # Returns
///
/// - `Option<String>` - Plain text payload when available and non-empty.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_extract_paste_text(ev: &JsValue) -> Option<String> {
    let data: JsValue = Reflect::get(ev, &JsValue::from_str(WEB_PROP_CLIPBOARD_DATA)).ok()?;
    if data.is_null() || data.is_undefined() {
        return None;
    }
    let get_fn_val: JsValue = Reflect::get(&data, &JsValue::from_str(WEB_PROP_GET_DATA)).ok()?;
    let get_fn: Function = get_fn_val.dyn_into::<Function>().ok()?;
    let result: JsValue = get_fn
        .call1(&data, &JsValue::from_str(WEB_MIME_TEXT_PLAIN))
        .ok()?;
    result
        .as_string()
        .filter(|text_val: &String| !text_val.is_empty())
}

/// Extracts all browser `File` objects carried inside a DOM `DataTransfer` (`clipboardData` or `dataTransfer`).
///
/// # Arguments
///
/// - `&JsValue` - DOM `DataTransfer` object.
///
/// # Returns
///
/// - `Vec<File>` - Ordered list of pasted or dropped browser files.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_extract_files_from_transfer(transfer: &JsValue) -> Vec<File> {
    let mut out: Vec<File> = Vec::new();
    if let Ok(files_val) = Reflect::get(transfer, &JsValue::from_str(WEB_PROP_FILES))
        && let Ok(file_list) = files_val.dyn_into::<FileList>()
    {
        let count: u32 = file_list.length();
        for idx in 0..count {
            if let Some(file) = file_list.get(idx) {
                out.push(file);
            }
        }
    }
    if !out.is_empty() {
        return out;
    }
    if let Ok(items_val) = Reflect::get(transfer, &JsValue::from_str(WEB_PROP_ITEMS))
        && !items_val.is_null()
        && !items_val.is_undefined()
        && let Ok(len_val) = Reflect::get(&items_val, &JsValue::from_str(WEB_PROP_LENGTH))
    {
        let count: u32 = len_val.as_f64().unwrap_or(0.0).max(0.0) as u32;
        for idx in 0..count {
            let Ok(item) = Reflect::get(&items_val, &JsValue::from_f64(idx as f64)) else {
                continue;
            };
            let is_file_kind: bool = Reflect::get(&item, &JsValue::from_str(WEB_PROP_KIND))
                .ok()
                .and_then(|v: JsValue| v.as_string())
                .is_some_and(|k: String| k == WEB_ITEM_KIND_FILE);
            if !is_file_kind {
                continue;
            }
            if let Ok(get_fn_val) = Reflect::get(&item, &JsValue::from_str(WEB_METHOD_GET_AS_FILE))
                && let Ok(get_fn) = get_fn_val.dyn_into::<Function>()
                && let Ok(file_val) = get_fn.call0(&item)
                && let Ok(file) = file_val.dyn_into::<File>()
            {
                out.push(file);
            }
        }
    }
    out
}

/// Reads pasted or externally dropped browser `File` objects asynchronously via `FileReader` and stages them into the active `AgentClientState`.
///
/// # Arguments
///
/// - `Vec<File>` - Browser `File` handles collected from a `paste` or `drop` event.
/// - `bool` - `true` for external drag-and-drop (creates a new thread when outside Chat); `false` for direct clipboard paste into the active composer.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_ingest_browser_files(files: Vec<File>, from_external_drop: bool) {
    if files.is_empty() {
        return;
    }
    let state_opt: Option<AgentClientState> = WEB_AGENT_RUNTIME.with(
        |slot: &RefCell<Option<(App, AgentClientState)>>| -> Option<AgentClientState> {
            slot.try_borrow()
                .ok()
                .and_then(|b: Ref<'_, Option<(App, AgentClientState)>>| {
                    b.as_ref()
                        .map(|pair: &(App, AgentClientState)| pair.1.clone())
                })
        },
    );
    let Some(state) = state_opt else {
        return;
    };
    let batch_state: WebFileIngestBatch = Rc::new(RefCell::new((
        files.len(),
        Vec::with_capacity(files.len()),
        None,
    )));
    for file in files {
        let file_name: String = file.name();
        let file_mime: String = file.type_();
        let Ok(reader) = FileReader::new() else {
            if let Ok(mut guard) = batch_state.try_borrow_mut() {
                guard.0 = guard.0.saturating_sub(1);
            }
            continue;
        };
        let reader_done: FileReader = reader.clone();
        let st_done: AgentClientState = state.clone();
        let shared_batch: WebFileIngestBatch = Rc::clone(&batch_state);
        let on_load: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
            let loc: AppLocale = st_done.active_locale_untracked();
            let parsed_att: Option<Result<LlmMediaAttachment, String>> = reader_done
                .result()
                .ok()
                .and_then(|res_val: JsValue| res_val.dyn_into::<ArrayBuffer>().ok())
                .map(|buf: ArrayBuffer| {
                    let arr: Uint8Array = Uint8Array::new(&buf);
                    let mut bytes: Vec<u8> = vec![0; arr.length() as usize];
                    arr.copy_to(&mut bytes);
                    build_web_attachment_from_bytes_localized(loc, &file_name, &file_mime, &bytes)
                });
            let finished: Option<(Vec<LlmMediaAttachment>, Option<String>)> =
                if let Ok(mut guard) = shared_batch.try_borrow_mut() {
                    if let Some(outcome) = parsed_att {
                        match outcome {
                            Ok(att) => guard.1.push(att),
                            Err(err_msg) => guard.2 = Some(err_msg),
                        }
                    }
                    guard.0 = guard.0.saturating_sub(1);
                    if guard.0 == 0 {
                        Some((take(&mut guard.1), guard.2.take()))
                    } else {
                        None
                    }
                } else {
                    None
                };
            if let Some((collected, last_err)) = finished {
                if !collected.is_empty() {
                    if from_external_drop {
                        let _: usize = st_done.handle_external_dropped_attachments(collected);
                    } else {
                        let count: usize = collected.len();
                        let last_name: String = collected
                            .last()
                            .map(|a: &LlmMediaAttachment| a.get_filename().clone())
                            .unwrap_or_default();
                        let mut staged: Vec<LlmMediaAttachment> =
                            st_done.get_pending_attachments().get_untracked();
                        staged.extend(collected);
                        let _: bool = st_done.get_pending_attachments().set(staged);
                        st_done.close_overlay(OverlayLayer::AttachModal);
                        let label: String = if count == 1 {
                            last_name
                        } else {
                            format!("{last_name} (+{})", count.saturating_sub(1))
                        };
                        let notice: String = t_replace(
                            loc,
                            I18N_KEY_WEB_MSG_ATTACHED_FILE,
                            &[(I18N_PH_LABEL, label.as_str())],
                        );
                        let _: bool = st_done.get_status_banner().set_if_changed(notice);
                        st_done.request_composer_focus();
                    }
                } else if let Some(err_msg) = last_err {
                    let _: bool = st_done.get_status_banner().set_if_changed(err_msg);
                }
                web_agent_mark_needs_frame();
            }
        })
            as Box<dyn FnMut(JsValue)>);
        let _: Result<(), JsValue> = reader.add_event_listener_with_callback(
            WEB_BOOT_EVENT_LOADEND,
            on_load.as_ref().unchecked_ref(),
        );
        on_load.forget();
        let _: Result<(), JsValue> = reader.read_as_array_buffer(&file);
    }
}

/// Dispatches an [`ImeEvent`] into the active WebAssembly runtime and schedules a repaint.
///
/// # Arguments
///
/// - `ImeEvent` - IME lifecycle or pre-edit event payload.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_queue_ime_event(event: ImeEvent) {
    let mut queued: bool = false;
    let mut pending_ev: Option<ImeEvent> = Some(event);
    WEB_AGENT_RUNTIME.with(|slot: &RefCell<Option<(App, AgentClientState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, state)) = borrow.as_mut()
            && let Some(ev) = pending_ev.take()
        {
            let _: bool = web_agent_drain_deferred_events(app, state);
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::Ime(wid, ev));
            queued = true;
        }
    });
    if queued {
        web_agent_mark_needs_frame();
    } else if let Some(ev) = pending_ev {
        web_agent_push_deferred_event(WebAgentDeferredEvent::Ime(ev));
    }
}

/// Positions the hidden browser IME proxy `<input>` at the parsed caret rectangle in fixed CSS pixels.
///
/// # Arguments
///
/// - `&HtmlElement` - Hidden browser IME proxy element.
/// - `&str` - Comma-separated `x,y,width,height` logical CSS rectangle.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_position_ime_element(el: &HtmlElement, rect_csv: &str) {
    let Some((x, y, w, h)) = parse_web_ime_rect_csv(rect_csv) else {
        return;
    };
    let (vp_left, vp_top, _, _, _): (f64, f64, f64, f64, f32) =
        WEB_AGENT_CACHED_VIEWPORT.with(Cell::get);
    let left: f32 = (vp_left as f32 + x).max(0.0);
    let top: f32 = (vp_top as f32 + y).max(0.0);
    let style_str: String = format!(
        "position:fixed;left:{left:.1}px;top:{top:.1}px;width:{w:.1}px;height:{h:.1}px;opacity:0;border:0;padding:0;margin:0;pointer-events:none;font-size:16px;z-index:-1;"
    );
    drop(el.set_attribute(WEB_IME_ATTR_STYLE, &style_str));
}

/// Focuses the hidden browser IME proxy element with `{ preventScroll: true }` when supported.
///
/// # Arguments
///
/// - `&HtmlElement` - Hidden browser IME proxy element.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_focus_no_scroll(el: &HtmlElement) {
    let opts: Object = Object::new();
    let _: Result<bool, JsValue> = Reflect::set(
        opts.as_ref(),
        &JsValue::from_str(WEB_PROP_PREVENT_SCROLL),
        &JsValue::TRUE,
    );
    if let Ok(focus_val) = Reflect::get(el.as_ref(), &JsValue::from_str(WEB_PROP_FOCUS))
        && let Ok(focus_fn) = focus_val.dyn_into::<Function>()
        && focus_fn.call1(el.as_ref(), opts.as_ref()).is_ok()
    {
        return;
    }
    drop(el.focus());
}

/// Reads and clears the hidden browser IME proxy `<input>` value and dispatches any committed text into `App`.
///
/// # Arguments
///
/// - `&HtmlElement` - Hidden browser IME proxy input element.
/// - `Option<String>` - Optional `CompositionEvent.data` fallback.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_flush_ime_element(el: &HtmlElement, fallback: Option<String>) {
    let key: JsValue = JsValue::from_str(WEB_PROP_VALUE);
    let el_text: Option<String> = Reflect::get(el.as_ref(), &key)
        .ok()
        .and_then(|val: JsValue| val.as_string())
        .filter(|text_val: &String| !text_val.is_empty());
    let _: Result<bool, JsValue> = Reflect::set(el.as_ref(), &key, &JsValue::from_str(""));
    let committed: Option<String> =
        el_text.or_else(|| fallback.filter(|text_val: &String| !text_val.is_empty()));
    if let Some(text) = committed {
        web_agent_queue_text_input(text);
    }
}

/// Returns `true` when a DOM `InputEvent` reports `isComposing === true`.
///
/// # Arguments
///
/// - `&JsValue` - Browser DOM `input` event.
///
/// # Returns
///
/// - `bool` - `true` while an IME composition is active.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_event_is_composing(ev: &JsValue) -> bool {
    Reflect::get(ev, &JsValue::from_str(WEB_PROP_IS_COMPOSING))
        .ok()
        .and_then(|val: JsValue| val.as_bool())
        .unwrap_or(false)
}

/// Extracts `CompositionEvent.data` as an optional non-empty UTF-8 string.
///
/// # Arguments
///
/// - `&JsValue` - Browser DOM `compositionend` event.
///
/// # Returns
///
/// - `Option<String>` - Committed composition string if present and non-empty.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_event_data_string(ev: &JsValue) -> Option<String> {
    Reflect::get(ev, &JsValue::from_str(WEB_PROP_DATA))
        .ok()
        .and_then(|val: JsValue| val.as_string())
        .filter(|text_val: &String| !text_val.is_empty())
}

/// Invokes `event.preventDefault()` safely on a browser DOM event handle.
///
/// # Arguments
///
/// - `&JsValue` - Browser DOM event handle.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_prevent_default(ev: &JsValue) {
    if let Ok(fn_val) = Reflect::get(ev, &JsValue::from_str(WEB_PROP_PREVENT_DEFAULT))
        && let Ok(func) = fn_val.dyn_into::<Function>()
    {
        let _: Result<JsValue, JsValue> = func.call0(ev);
    }
}

/// Attaches a hidden DOM `<input>` element so mobile browsers and CJK IMEs open native keyboards on input focus.
///
/// # Arguments
///
/// - `&Document` - Active browser DOM document.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_attach_ime_proxy(doc: &Document) {
    let Ok(raw_el) = doc.create_element(WEB_IME_INPUT_TAG) else {
        return;
    };
    let el: Element = raw_el;
    drop(el.set_attribute(WEB_IME_ATTR_ID, WEB_IME_INPUT_ID));
    drop(el.set_attribute(WEB_IME_ATTR_TYPE, WEB_IME_ATTR_TEXT));
    drop(el.set_attribute(WEB_IME_ATTR_AUTOCOMPLETE, WEB_IME_ATTR_OFF));
    drop(el.set_attribute(WEB_IME_ATTR_AUTOCORRECT, WEB_IME_ATTR_OFF));
    drop(el.set_attribute(WEB_IME_ATTR_AUTOCAPITALIZE, WEB_IME_ATTR_OFF));
    drop(el.set_attribute(WEB_IME_ATTR_SPELLCHECK, WEB_IME_ATTR_FALSE));
    let ime_aria_label: &str = t_or(
        current_ui_locale(),
        I18N_KEY_BOOT_A11Y_IME_INPUT,
        WEB_IME_ARIA_LABEL,
    );
    drop(el.set_attribute(WEB_IME_ATTR_ARIA_LABEL, ime_aria_label));
    drop(el.set_attribute(WEB_IME_ATTR_STYLE, WEB_IME_STYLE));
    let Ok(html_el) = el.dyn_into::<HtmlElement>() else {
        return;
    };
    if let Some(body) = doc.body() {
        drop(body.append_child(&html_el));
    }
    let on_ime_focus: WebEventCallback = Closure::wrap(Box::new(move |_: JsValue| {
        WEB_AGENT_IME_ACTIVE.with(|flag: &Cell<bool>| flag.set(true));
    }) as Box<dyn FnMut(JsValue)>);
    drop(
        html_el.add_event_listener_with_callback(
            WEB_EVENT_FOCUS,
            on_ime_focus.as_ref().unchecked_ref(),
        ),
    );
    let comp_start: WebEventCallback = Closure::wrap(Box::new(move |_: JsValue| {
        WEB_AGENT_IME_COMPOSING.with(|flag: &Cell<bool>| flag.set(true));
    }) as Box<dyn FnMut(JsValue)>);
    drop(html_el.add_event_listener_with_callback(
        WEB_EVENT_COMPOSITION_START,
        comp_start.as_ref().unchecked_ref(),
    ));
    let comp_update: WebEventCallback = Closure::wrap(Box::new(move |ev: JsValue| {
        WEB_AGENT_IME_COMPOSING.with(|flag: &Cell<bool>| flag.set(true));
        let preedit: String = web_agent_event_data_string(&ev).unwrap_or_default();
        let end_bytes: usize = preedit.len();
        web_agent_queue_ime_event(ImeEvent::Preedit(preedit, Some((end_bytes, end_bytes))));
    }) as Box<dyn FnMut(JsValue)>);
    drop(html_el.add_event_listener_with_callback(
        WEB_EVENT_COMPOSITION_UPDATE,
        comp_update.as_ref().unchecked_ref(),
    ));
    let comp_el: HtmlElement = html_el.clone();
    let comp_end: WebEventCallback = Closure::wrap(Box::new(move |ev: JsValue| {
        WEB_AGENT_IME_COMPOSING.with(|flag: &Cell<bool>| flag.set(false));
        web_agent_queue_ime_event(ImeEvent::Preedit(String::new(), None));
        let fallback: Option<String> = web_agent_event_data_string(&ev);
        web_agent_flush_ime_element(&comp_el, fallback);
    }) as Box<dyn FnMut(JsValue)>);
    drop(html_el.add_event_listener_with_callback(
        WEB_EVENT_COMPOSITION_END,
        comp_end.as_ref().unchecked_ref(),
    ));
    let inp_el: HtmlElement = html_el.clone();
    let on_input: WebEventCallback = Closure::wrap(Box::new(move |ev: JsValue| {
        if !WEB_AGENT_IME_COMPOSING.with(Cell::get) && !web_agent_event_is_composing(&ev) {
            web_agent_flush_ime_element(&inp_el, None);
        }
    }) as Box<dyn FnMut(JsValue)>);
    drop(
        html_el
            .add_event_listener_with_callback(WEB_EVENT_INPUT, on_input.as_ref().unchecked_ref()),
    );
    let on_ime_blur: WebEventCallback = Closure::wrap(Box::new(move |_: JsValue| {
        WEB_AGENT_IME_ACTIVE.with(|flag: &Cell<bool>| flag.set(false));
        WEB_AGENT_IME_COMPOSING.with(|flag: &Cell<bool>| flag.set(false));
        web_agent_queue_ime_event(ImeEvent::Disabled);
    }) as Box<dyn FnMut(JsValue)>);
    drop(
        html_el
            .add_event_listener_with_callback(WEB_EVENT_BLUR, on_ime_blur.as_ref().unchecked_ref()),
    );
    WEB_AGENT_IME_LISTENERS.with(|slot: &RefCell<Vec<WebEventCallback>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            guard.clear();
            guard.push(on_ime_focus);
            guard.push(comp_start);
            guard.push(comp_update);
            guard.push(comp_end);
            guard.push(on_input);
            guard.push(on_ime_blur);
        }
    });
    WEB_AGENT_IME_ELEMENT.with(|slot: &RefCell<Option<HtmlElement>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(html_el);
        }
    });
}

/// Handles `euv` native action requests on WebAssembly (fullscreen, external URLs, and hidden IME proxy focus).
///
/// # Arguments
///
/// - `&str` - Action category identifier.
/// - `&str` - Action subcommand or external URL.
/// - `&str` - Secondary payload argument.
///
/// # Returns
///
/// - `bool` - `true` when handled by the browser bridge.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_native_action_bridge(kind: &str, arg1: &str, rect_csv: &str) -> bool {
    if kind == NATIVE_ACTION_FULLSCREEN {
        if arg1 == WEB_FS_ACTION_ON {
            WebPlatform::set_fullscreen(true);
            return true;
        }
        if arg1 == WEB_FS_ACTION_OFF {
            WebPlatform::set_fullscreen(false);
            return true;
        }
        return false;
    }
    if kind == NATIVE_ACTION_OPEN_URL {
        if !SystemCapabilities::is_valid_external_url(arg1) {
            return false;
        }
        let Some(win) = window() else {
            return false;
        };
        return win
            .open_with_url_and_target_and_features(
                arg1.trim(),
                WEB_OPEN_TARGET_BLANK,
                WEB_OPEN_FEATURES_SAFE,
            )
            .is_ok();
    }
    if kind == NATIVE_ACTION_LAUNCH_BG {
        if arg1.len() != 6 || !arg1.bytes().all(|b: u8| b.is_ascii_hexdigit()) {
            return false;
        }
        let hex_css: String = format!("#{arg1}");
        let is_dark: bool = rect_csv == "1";
        let dark_flag: &str = if is_dark { "1" } else { "0" };
        let scheme: &str = if is_dark {
            WEB_LAUNCH_COLOR_SCHEME_DARK
        } else {
            WEB_LAUNCH_COLOR_SCHEME_LIGHT
        };
        if let Some(win) = window() {
            if let Ok(Some(ls)) = win.local_storage() {
                let _: Result<(), JsValue> = ls.set_item(WEB_LAUNCH_BG_STORAGE_KEY, &hex_css);
                let _: Result<(), JsValue> = ls.set_item(WEB_LAUNCH_DARK_STORAGE_KEY, dark_flag);
            }
            if let Some(doc) = win.document()
                && let Some(root_el) = doc.document_element()
            {
                let root_style: String = format!(
                    "{WEB_LAUNCH_BG_CSS_VAR}:{hex_css};{WEB_LAUNCH_BG_BODY_PROP}:{hex_css};{WEB_LAUNCH_COLOR_SCHEME_PROP}:{scheme};"
                );
                let _: Result<(), JsValue> = root_el.set_attribute(WEB_IME_ATTR_STYLE, &root_style);
            }
        }
        return true;
    }
    if kind != NATIVE_ACTION_IME {
        return false;
    }
    WEB_AGENT_IME_ELEMENT.with(|slot: &RefCell<Option<HtmlElement>>| {
        let Ok(guard) = slot.try_borrow() else {
            return false;
        };
        let Some(el) = guard.as_ref() else {
            return false;
        };
        if arg1 == WEB_IME_ACTION_SHOW {
            WEB_AGENT_IME_ACTIVE.with(|flag: &Cell<bool>| flag.set(true));
            web_agent_position_ime_element(el, rect_csv);
            let already_focused: bool = window()
                .and_then(|win: Window| win.document())
                .and_then(|doc: Document| doc.active_element())
                .map(|active_el: Element| active_el.id() == WEB_IME_INPUT_ID)
                .unwrap_or(false);
            if !already_focused {
                web_agent_focus_no_scroll(el);
            }
            true
        } else if arg1 == WEB_IME_ACTION_HIDE {
            WEB_AGENT_IME_ACTIVE.with(|flag: &Cell<bool>| flag.set(false));
            WEB_AGENT_IME_COMPOSING.with(|flag: &Cell<bool>| flag.set(false));
            let key: JsValue = JsValue::from_str(WEB_PROP_VALUE);
            let _: Result<bool, JsValue> = Reflect::set(el.as_ref(), &key, &JsValue::from_str(""));
            drop(el.blur());
            true
        } else {
            false
        }
    })
}

/// Attaches browser lifecycle, focus, network, theme, and soft-keyboard listeners for the WebAssembly runtime.
///
/// # Arguments
///
/// - `&Window` - Active browser window object.
/// - `&Document` - Active browser DOM document.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_attach_system_listeners(win: &Window, doc: &Document) {
    let doc_vis: Document = doc.clone();
    let win_vis: Window = win.clone();
    let on_vis: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        if doc_vis.hidden() {
            web_agent_queue_pointer_cancel(0);
            web_agent_dispatch_system_event(SystemEvent::Background);
        } else {
            if let Some(active_canvas) = web_agent_sync_active_canvas(&win_vis, &doc_vis) {
                let _: bool = web_agent_refresh_cached_viewport(&win_vis, &active_canvas);
            }
            let _: bool = web_agent_sync_safe_area();
            web_agent_dispatch_system_event(SystemEvent::Foreground);
        }
    }) as Box<dyn FnMut(JsValue)>);
    drop(doc.add_event_listener_with_callback(
        WEB_EVENT_VISIBILITY_CHANGE,
        on_vis.as_ref().unchecked_ref(),
    ));
    on_vis.forget();
    let win_focus: Window = win.clone();
    let doc_focus: Document = doc.clone();
    let on_focus: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        if let Some(active_canvas) = web_agent_sync_active_canvas(&win_focus, &doc_focus) {
            let _: bool = web_agent_refresh_cached_viewport(&win_focus, &active_canvas);
        }
        let _: bool = web_agent_sync_safe_area();
        web_agent_dispatch_system_event(SystemEvent::Foreground);
        web_agent_dispatch_system_event(SystemEvent::FocusChanged(true));
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(WEB_EVENT_FOCUS, on_focus.as_ref().unchecked_ref()));
    on_focus.forget();
    let win_ps: Window = win.clone();
    let doc_ps: Document = doc.clone();
    let on_pageshow: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        if let Some(active_canvas) = web_agent_sync_active_canvas(&win_ps, &doc_ps) {
            let _: bool = web_agent_refresh_cached_viewport(&win_ps, &active_canvas);
        }
        let _: bool = web_agent_sync_safe_area();
        web_agent_dispatch_system_event(SystemEvent::Foreground);
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_PAGE_SHOW,
        on_pageshow.as_ref().unchecked_ref(),
    ));
    on_pageshow.forget();
    let on_pagehide: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_agent_queue_pointer_cancel(0);
        web_agent_dispatch_system_event(SystemEvent::Background);
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_PAGE_HIDE,
        on_pagehide.as_ref().unchecked_ref(),
    ));
    on_pagehide.forget();
    let on_unload: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_agent_dispatch_system_event(SystemEvent::Terminate);
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_BEFORE_UNLOAD,
        on_unload.as_ref().unchecked_ref(),
    ));
    on_unload.forget();
    let on_online: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_agent_dispatch_system_event(SystemEvent::NetworkStatusChanged(NetworkStatus::Online));
    }) as Box<dyn FnMut(JsValue)>);
    drop(
        win.add_event_listener_with_callback(WEB_EVENT_ONLINE, on_online.as_ref().unchecked_ref()),
    );
    on_online.forget();
    let on_offline: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_agent_dispatch_system_event(SystemEvent::NetworkStatusChanged(NetworkStatus::Offline));
    }) as Box<dyn FnMut(JsValue)>);
    drop(
        win.add_event_listener_with_callback(
            WEB_EVENT_OFFLINE,
            on_offline.as_ref().unchecked_ref(),
        ),
    );
    on_offline.forget();
    if let Ok(Some(mql)) = win.match_media(WEB_DARK_MEDIA_QUERY) {
        let mql_cb: MediaQueryList = mql.clone();
        let on_theme: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
            let next_mode: ThemeMode = if mql_cb.matches() {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };
            web_agent_dispatch_system_event(SystemEvent::ThemeChanged(next_mode));
        })
            as Box<dyn FnMut(JsValue)>);
        drop(
            mql.add_event_listener_with_callback(
                WEB_EVENT_CHANGE,
                on_theme.as_ref().unchecked_ref(),
            ),
        );
        on_theme.forget();
    }
    let vv_key: JsValue = JsValue::from_str(WEB_PROP_VISUAL_VIEWPORT);
    if let Ok(vv_val) = Reflect::get(win.as_ref(), &vv_key)
        && let Ok(vv_target) = vv_val.clone().dyn_into::<EventTarget>()
    {
        let win_vv: Window = win.clone();
        let vv_obj: JsValue = vv_val;
        let on_vv_change: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
            let inner_h: f32 = win_vv
                .inner_height()
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .unwrap_or(0.0) as f32;
            let vv_scale: f64 = Reflect::get(&vv_obj, &JsValue::from_str(WEB_PROP_SCALE))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|val: &f64| val.is_finite() && *val > 0.0)
                .unwrap_or(1.0);
            let h_key: JsValue = JsValue::from_str(WEB_PROP_HEIGHT);
            let vv_h: f32 = Reflect::get(&vv_obj, &h_key)
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .unwrap_or(f64::from(inner_h)) as f32;
            let not_zoomed: bool = vv_scale <= WEB_PINCH_ZOOM_THRESHOLD;
            let canvas_tracks_vv: bool = not_zoomed && f64::from(vv_h) >= WEB_AGENT_MIN_CSS_DIM;
            let kb_delta: f32 = if not_zoomed {
                (inner_h - vv_h).max(0.0)
            } else {
                0.0
            };
            let visible: bool = kb_delta >= WEB_KEYBOARD_MIN_DELTA_PX;
            let height: f32 =
                resolve_web_keyboard_event_height(canvas_tracks_vv, visible, kb_delta);
            web_agent_dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
                visible,
                height,
            });
            WEB_AGENT_OBSERVER_HAS_RECT.with(|flag: &Cell<bool>| flag.set(false));
            web_agent_schedule_viewport_resize(&win_vv);
            if web_agent_sync_safe_area() {
                web_agent_mark_needs_frame();
            }
        })
            as Box<dyn FnMut(JsValue)>);
        drop(vv_target.add_event_listener_with_callback(
            WEB_EVENT_RESIZE,
            on_vv_change.as_ref().unchecked_ref(),
        ));
        drop(vv_target.add_event_listener_with_callback(
            WEB_EVENT_SCROLL,
            on_vv_change.as_ref().unchecked_ref(),
        ));
        on_vv_change.forget();
    }
    let doc_fs: Document = doc.clone();
    let win_fs: Window = win.clone();
    let on_fs_change: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        let webkit_fs_none: bool = Reflect::get(
            doc_fs.as_ref(),
            &JsValue::from_str(WEB_PROP_WEBKIT_FULLSCREEN_ELEMENT),
        )
        .ok()
        .is_none_or(|val: JsValue| val.is_null() || val.is_undefined());
        if doc_fs.fullscreen_element().is_none() && webkit_fs_none {
            WEB_AGENT_RUNTIME.with(|slot: &RefCell<Option<(App, AgentClientState)>>| {
                if let Ok(mut borrow) = slot.try_borrow_mut()
                    && let Some((app, _)) = borrow.as_mut()
                {
                    app.set_immersive_fullscreen(false);
                }
            });
            let _: usize = EuvFullscreenContext::sync_external_exit();
            web_agent_mark_needs_frame();
            web_agent_start_raf_pump(&win_fs);
        }
    })
        as Box<dyn FnMut(JsValue)>);
    drop(doc.add_event_listener_with_callback(
        WEB_EVENT_FULLSCREEN_CHANGE,
        on_fs_change.as_ref().unchecked_ref(),
    ));
    drop(doc.add_event_listener_with_callback(
        WEB_EVENT_WEBKIT_FULLSCREEN_CHANGE,
        on_fs_change.as_ref().unchecked_ref(),
    ));
    on_fs_change.forget();
}

/// Polls asynchronous agent client runtimes and steps one WebAssembly frame with real elapsed `dt_secs`.
///
/// # Arguments
///
/// - `f32` - Elapsed seconds since the previous animation frame.
/// - `bool` - When `true`, forces a frame step even if no reactive dirty flag was raised.
///
/// # Returns
///
/// - `bool` - `true` when additional animation frames should continue pumping.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_agent_tick_and_present(dt_secs: f32, force_present: bool) -> bool {
    WEB_AGENT_RUNTIME.with(|slot: &RefCell<Option<(App, AgentClientState)>>| {
        let mut borrow: RefMut<'_, Option<(App, AgentClientState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => {
                WEB_AGENT_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
                return true;
            }
        };
        let Some((app, state)) = borrow.as_mut() else {
            return false;
        };
        let deferred_drained: bool = web_agent_drain_deferred_events(app, state);
        let runtime_changed: bool = state.poll_mobile_runtime();
        let guest_updater_pushed: bool = if app.is_guest_hot_swap_active() {
            let sync_key: (u64, String, GuestUpdaterSyncState) = (
                app.guest_swap_generation(),
                state.active_guest_sync_identity(),
                state.build_guest_updater_sync_state(),
            );
            let should_push: bool = WEB_AGENT_LAST_GUEST_UPDATER_SYNC.with(
                |cell: &RefCell<Option<(u64, String, GuestUpdaterSyncState)>>| {
                    if let Ok(mut guard) = cell.try_borrow_mut() {
                        if guard.as_ref() != Some(&sync_key) {
                            *guard = Some(sync_key.clone());
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                },
            );
            if should_push {
                app.push_guest_updater_sync(&sync_key.2)
            } else {
                false
            }
        } else {
            WEB_AGENT_LAST_GUEST_UPDATER_SYNC.with(
                |cell: &RefCell<Option<(u64, String, GuestUpdaterSyncState)>>| {
                    if let Ok(mut guard) = cell.try_borrow_mut()
                        && guard.is_some()
                    {
                        *guard = None;
                    }
                },
            );
            false
        };
        let voice_call_active: bool = state.get_voice_call_open().get_untracked()
            && !state.get_voice_call_minimized().get_untracked();
        let orb_ticked: bool = if voice_call_active {
            state.tick_voice_call_audio_frame(dt_secs)
        } else {
            false
        };
        let has_render_work: bool = app.has_active_animations()
            || app.has_active_scroll_motion()
            || app.has_dirty_scene()
            || app.has_pending_work()
            || app.get_idle_badge_paint_pending();
        let dirty: bool = WEB_AGENT_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.replace(false))
            || Context::is_frame_needed();
        let needs_step: bool = force_present
            || deferred_drained
            || runtime_changed
            || guest_updater_pushed
            || has_render_work
            || dirty
            || orb_ticked;
        let mut render_backoff_tripped: bool = false;
        if needs_step {
            match app.step_game_frame(dt_secs) {
                Ok(_) => {
                    WEB_AGENT_CONSECUTIVE_RENDER_ERRORS.with(|cell: &Cell<u32>| cell.set(0));
                }
                Err(err) => {
                    let count: u32 = WEB_AGENT_CONSECUTIVE_RENDER_ERRORS.with(|cell: &Cell<u32>| {
                        let next: u32 = cell.get().saturating_add(1);
                        cell.set(next);
                        next
                    });
                    let diag: String = format!(
                        "Web frame render error ({count}/{WEB_AGENT_MAX_CONSECUTIVE_RENDER_ERRORS}): {err}"
                    );
                    web_agent_log_console_error(&diag);
                    state.push_log(LogLevel::Error, WEB_LOG_SOURCE, diag);
                    if count < WEB_AGENT_MAX_CONSECUTIVE_RENDER_ERRORS {
                        WEB_AGENT_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
                    } else {
                        render_backoff_tripped = true;
                    }
                }
            }
        }
        let pump: bool = app.should_pump_frames();
        WEB_AGENT_SHOULD_PUMP.with(|flag: &Cell<bool>| flag.set(pump));
        if render_backoff_tripped {
            return false;
        }
        pump && (app.has_active_animations()
            || app.has_active_scroll_motion()
            || app.has_dirty_scene()
            || app.get_idle_badge_paint_pending()
            || voice_call_active
            || state.has_pending_mobile_runtime_work()
            || web_agent_has_deferred_events()
            || WEB_AGENT_NEEDS_FRAME.with(Cell::get)
            || WEB_AGENT_PENDING_RESIZE.with(Cell::get)
            || WEB_AGENT_VIEWPORT_DIRTY.with(Cell::get)
            || WEB_AGENT_PENDING_POINTER_MOVE
                .with(|cell: &Cell<Option<PointerEvent>>| cell.get().is_some())
            || WEB_AGENT_PENDING_SCROLL
                .with(|cell: &Cell<Option<(f32, f32, f32, f32)>>| cell.get().is_some())
            || Context::is_frame_needed())
    })
}

/// Mounts the interactive `euv-agent` WebAssembly UI onto a full-viewport HTML5 `<canvas>`, paints Frame 1, wires all browser events, and starts the demand-driven `requestAnimationFrame` loop.
///
/// Safe to invoke multiple times: an idempotent mount guard ensures the `<canvas>` and listeners are initialized at most once.
///
/// # Returns
///
/// - `Result<(), JsValue>` - `Ok(())` once mounted, or an error string describing why browser startup failed.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen]
pub fn mount_euv_agent_web() -> Result<(), JsValue> {
    PanicForensicsRecord::install_hook();
    VerifyProtocolReportV1::install_wasm_ai_protocol_bridge();
    if WEB_AGENT_MOUNTED.with(|flag: &Cell<bool>| flag.replace(true)) {
        return Ok(());
    }
    let Some(win): Option<Window> = window() else {
        WEB_AGENT_MOUNTED.with(|flag: &Cell<bool>| flag.set(false));
        return Err(JsValue::from_str(WEB_ERR_NO_WINDOW));
    };
    let Some(doc): Option<Document> = win.document() else {
        WEB_AGENT_MOUNTED.with(|flag: &Cell<bool>| flag.set(false));
        return Err(JsValue::from_str(WEB_ERR_NO_DOCUMENT));
    };
    ReactiveRuntime::reset();
    Context::register_frame_wakeup(web_agent_mark_needs_frame);
    let (left, top, css_w, css_h, dpr): (f64, f64, f64, f64, f32) =
        web_agent_query_initial_viewport(&win);
    WEB_AGENT_CACHED_VIEWPORT.with(|cell: &Cell<(f64, f64, f64, f64, f32)>| {
        cell.set((left, top, css_w, css_h, dpr));
    });
    WEB_AGENT_VIEWPORT_DIRTY.with(|flag: &Cell<bool>| flag.set(false));
    WEB_AGENT_CONSECUTIVE_RENDER_ERRORS.with(|cell: &Cell<u32>| cell.set(0));
    let (logical_w, logical_h, phys_w, phys_h, safe_dpr): (u32, u32, u32, u32, f32) =
        resolve_web_viewport_dims(css_w, css_h, f64::from(dpr));
    let (mut app, state): (App, AgentClientState) = match create_agent_app_with_viewport(
        false,
        RenderMode::Auto,
        logical_w,
        logical_h,
        safe_dpr,
        PathBuf::from(FALLBACK_WORKSPACE_DIR),
        PermissionMode::AutoSafe,
    ) {
        Ok(pair) => pair,
        Err(err) => {
            WEB_AGENT_MOUNTED.with(|flag: &Cell<bool>| flag.set(false));
            let diag: String = format!("{WEB_ERR_APP_INIT_FAILED}: {err}");
            web_agent_log_console_error(&diag);
            return Err(JsValue::from_str(&diag));
        }
    };
    app.set_exact_physical_viewport(phys_w, phys_h, safe_dpr);
    let safe_area: SafeAreaInsets = web_agent_query_effective_safe_area();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe_area));
    if let Err(err) = app.step_frame() {
        let diag: String = format!("Web Frame 1 render error: {err}");
        web_agent_log_console_error(&diag);
        state.push_log(LogLevel::Error, WEB_LOG_SOURCE, diag);
    }
    let initial_pump: bool = app.should_pump_frames();
    WEB_AGENT_SHOULD_PUMP.with(|flag: &Cell<bool>| flag.set(initial_pump));
    WEB_AGENT_RUNTIME.with(|slot: &RefCell<Option<(App, AgentClientState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut() {
            *borrow = Some((app, state));
        }
    });
    let Some(canvas): Option<HtmlCanvasElement> = web_agent_active_canvas(&doc) else {
        WEB_AGENT_MOUNTED.with(|flag: &Cell<bool>| flag.set(false));
        web_agent_log_console_error(WEB_ERR_NO_CANVAS);
        return Err(JsValue::from_str(WEB_ERR_NO_CANVAS));
    };
    if let Some(loader) = doc.get_element_by_id(WEB_LOADER_ELEMENT_ID) {
        loader.remove();
    }
    web_agent_attach_ime_proxy(&doc);
    web_audio_install_gesture_unlock();
    SystemCapabilities::register_native_action_bridge(web_agent_native_action_bridge);
    let refreshed_boot: bool = web_agent_refresh_cached_viewport(&win, &canvas);
    let safe_boot: bool = web_agent_sync_safe_area();
    let applied_boot: bool = web_agent_apply_cached_viewport(&canvas).unwrap_or(false);
    if (refreshed_boot || safe_boot) || applied_boot {
        WEB_AGENT_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
    }
    let win_raf: Window = win.clone();
    let doc_raf: Document = doc.clone();
    WEB_AGENT_RAF_CALLBACK.with(|slot: &RefCell<Option<WebRafCallback>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(Closure::wrap(Box::new(move |timestamp_val: f64| {
                WEB_AGENT_RAF_ID.with(|id_cell: &Cell<Option<i32>>| id_cell.set(None));
                if !web_agent_should_pump_frames() {
                    WEB_AGENT_RAF_LAST_TS.with(|ts_cell: &Cell<f64>| ts_cell.set(0.0));
                    return;
                }
                let prev_ts: f64 = WEB_AGENT_RAF_LAST_TS
                    .with(|ts_cell: &Cell<f64>| ts_cell.replace(timestamp_val));
                let dt: f32 = if prev_ts > 0.0 {
                    let raw_dt: f64 = (timestamp_val - prev_ts) * 0.001;
                    if raw_dt.is_finite() && raw_dt > 0.0 {
                        (raw_dt as f32).clamp(WEB_RAF_MIN_DT_SECS, WEB_RAF_MAX_STEP_SECS)
                    } else {
                        1.0 / 60.0
                    }
                } else {
                    1.0 / 60.0
                };
                let active_canvas: Option<HtmlCanvasElement> =
                    web_agent_sync_active_canvas(&win_raf, &doc_raf);
                let (_, _, _, _, live_dpr): (u32, u32, u32, u32, f32) = resolve_web_viewport_dims(
                    f64::from(APP_DEFAULT_WIDTH),
                    f64::from(APP_DEFAULT_HEIGHT),
                    win_raf.device_pixel_ratio(),
                );
                let cached_dpr: f32 = WEB_AGENT_CACHED_VIEWPORT.with(Cell::get).4;
                let resize_pending: bool = WEB_AGENT_PENDING_RESIZE.with(Cell::get)
                    || (live_dpr - cached_dpr).abs() > 0.001;
                let mut resized_or_scaled: bool = false;
                if resize_pending {
                    let refreshed: bool = if WEB_AGENT_OBSERVER_HAS_RECT.with(Cell::get) {
                        let (left_c, top_c, cur_w, cur_h, prev_dpr): (f64, f64, f64, f64, f32) =
                            WEB_AGENT_CACHED_VIEWPORT.with(Cell::get);
                        if (live_dpr - prev_dpr).abs() > 0.001 {
                            WEB_AGENT_OBSERVED_PHYS_SIZE
                                .with(|cell: &Cell<(u32, u32)>| cell.set((0, 0)));
                            WEB_AGENT_CACHED_VIEWPORT.with(
                                |cell: &Cell<(f64, f64, f64, f64, f32)>| {
                                    cell.set((left_c, top_c, cur_w, cur_h, live_dpr));
                                },
                            );
                            true
                        } else {
                            false
                        }
                    } else if let Some(ref c) = active_canvas {
                        web_agent_refresh_cached_viewport(&win_raf, c)
                    } else {
                        false
                    };
                    let safe_changed: bool = web_agent_sync_safe_area();
                    if let Some(ref c) = active_canvas {
                        if let Some(applied) = web_agent_apply_cached_viewport(c) {
                            WEB_AGENT_PENDING_RESIZE.with(|flag: &Cell<bool>| flag.set(false));
                            WEB_AGENT_VIEWPORT_DIRTY.with(|flag: &Cell<bool>| flag.set(false));
                            resized_or_scaled = (refreshed || safe_changed) || applied;
                        }
                    } else {
                        WEB_AGENT_PENDING_RESIZE.with(|flag: &Cell<bool>| flag.set(false));
                        resized_or_scaled = refreshed || safe_changed;
                    }
                } else if WEB_AGENT_VIEWPORT_DIRTY.with(Cell::get)
                    && let Some(ref c) = active_canvas
                    && let Some(applied) = web_agent_apply_cached_viewport(c)
                {
                    WEB_AGENT_VIEWPORT_DIRTY.with(|flag: &Cell<bool>| flag.set(false));
                    resized_or_scaled = applied;
                }
                let input_changed: bool = web_agent_drain_pending_inputs_for_raf();
                let still_active: bool =
                    web_agent_tick_and_present(dt, resized_or_scaled || input_changed);
                if still_active && web_agent_should_pump_frames() {
                    web_agent_start_raf_pump(&win_raf);
                } else {
                    WEB_AGENT_RAF_LAST_TS.with(|ts_cell: &Cell<f64>| ts_cell.set(0.0));
                }
            }) as Box<dyn FnMut(f64)>));
        }
    });
    let on_move: Closure<dyn FnMut(web_sys::PointerEvent)> =
        Closure::wrap(Box::new(move |ev: web_sys::PointerEvent| {
            let is_canvas: bool = ev
                .target()
                .and_then(|t: EventTarget| t.dyn_into::<HtmlCanvasElement>().ok())
                .is_some();
            if !is_canvas {
                return;
            }
            let ptype: String = ev.pointer_type();
            if ptype == WEB_PTR_TYPE_TOUCH {
                WEB_AGENT_LAST_TOUCH_TS_MS.with(|cell: &Cell<f64>| cell.set(ev.time_stamp()));
            } else if ev.buttons() == 0
                && (ev.time_stamp() - WEB_AGENT_LAST_TOUCH_TS_MS.with(Cell::get)).abs() < 600.0
            {
                return;
            }
            let ptr: PointerEvent = web_agent_pointer_from_dom(&ev, None);
            web_agent_queue_pointer_move(ptr);
        }) as Box<dyn FnMut(web_sys::PointerEvent)>);
    drop(doc.add_event_listener_with_callback(
        WEB_EVENT_POINTER_MOVE,
        on_move.as_ref().unchecked_ref(),
    ));
    on_move.forget();
    let on_down: Closure<dyn FnMut(web_sys::PointerEvent)> =
        Closure::wrap(Box::new(move |ev: web_sys::PointerEvent| {
            let Some(target_canvas) = ev
                .target()
                .and_then(|t: EventTarget| t.dyn_into::<HtmlCanvasElement>().ok())
            else {
                return;
            };
            web_tts_unlock_audio();
            if ev.pointer_type() == WEB_PTR_TYPE_TOUCH {
                WEB_AGENT_LAST_TOUCH_TS_MS.with(|cell: &Cell<f64>| cell.set(ev.time_stamp()));
            }
            drop(target_canvas.set_pointer_capture(ev.pointer_id()));
            let ptr: PointerEvent = web_agent_pointer_from_dom(&ev, Some(true));
            web_agent_queue_pointer_down(ptr);
            if !WEB_AGENT_IME_ACTIVE.with(Cell::get) {
                drop(target_canvas.focus());
            }
        }) as Box<dyn FnMut(web_sys::PointerEvent)>);
    drop(doc.add_event_listener_with_callback(
        WEB_EVENT_POINTER_DOWN,
        on_down.as_ref().unchecked_ref(),
    ));
    on_down.forget();
    let on_context_menu: Closure<dyn FnMut(MouseEvent)> =
        Closure::wrap(Box::new(move |ev: MouseEvent| {
            if ev
                .target()
                .and_then(|t: EventTarget| t.dyn_into::<HtmlCanvasElement>().ok())
                .is_some()
            {
                ev.prevent_default();
            }
        }) as Box<dyn FnMut(MouseEvent)>);
    drop(doc.add_event_listener_with_callback(
        WEB_EVENT_CONTEXT_MENU,
        on_context_menu.as_ref().unchecked_ref(),
    ));
    on_context_menu.forget();
    let on_up: Closure<dyn FnMut(web_sys::PointerEvent)> =
        Closure::wrap(Box::new(move |ev: web_sys::PointerEvent| {
            let Some(target_canvas) = ev
                .target()
                .and_then(|t: EventTarget| t.dyn_into::<HtmlCanvasElement>().ok())
            else {
                return;
            };
            web_tts_unlock_audio();
            ev.stop_propagation();
            if ev.pointer_type() == WEB_PTR_TYPE_TOUCH {
                WEB_AGENT_LAST_TOUCH_TS_MS.with(|cell: &Cell<f64>| cell.set(ev.time_stamp()));
            }
            let ptr: PointerEvent = web_agent_pointer_from_dom(&ev, Some(false));
            web_agent_queue_pointer_up(ptr);
            drop(target_canvas.release_pointer_capture(ev.pointer_id()));
        }) as Box<dyn FnMut(web_sys::PointerEvent)>);
    drop(
        doc.add_event_listener_with_callback(WEB_EVENT_POINTER_UP, on_up.as_ref().unchecked_ref()),
    );
    on_up.forget();
    let on_cancel: Closure<dyn FnMut(web_sys::PointerEvent)> =
        Closure::wrap(Box::new(move |ev: web_sys::PointerEvent| {
            if ev
                .target()
                .and_then(|t: EventTarget| t.dyn_into::<HtmlCanvasElement>().ok())
                .is_none()
            {
                return;
            }
            ev.stop_propagation();
            web_agent_queue_pointer_cancel(web_agent_pointer_id_from_dom(&ev));
        }) as Box<dyn FnMut(web_sys::PointerEvent)>);
    drop(doc.add_event_listener_with_callback(
        WEB_EVENT_POINTER_CANCEL,
        on_cancel.as_ref().unchecked_ref(),
    ));
    drop(doc.add_event_listener_with_callback(
        WEB_EVENT_LOST_POINTER_CAPTURE,
        on_cancel.as_ref().unchecked_ref(),
    ));
    on_cancel.forget();
    let on_win_up: Closure<dyn FnMut(web_sys::PointerEvent)> =
        Closure::wrap(Box::new(move |ev: web_sys::PointerEvent| {
            if ev.pointer_type() == WEB_PTR_TYPE_TOUCH {
                WEB_AGENT_LAST_TOUCH_TS_MS.with(|cell: &Cell<f64>| cell.set(ev.time_stamp()));
            }
            let ptr: PointerEvent = web_agent_pointer_from_dom(&ev, Some(false));
            web_agent_queue_pointer_up(ptr);
        }) as Box<dyn FnMut(web_sys::PointerEvent)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_POINTER_UP,
        on_win_up.as_ref().unchecked_ref(),
    ));
    on_win_up.forget();
    let on_win_cancel: Closure<dyn FnMut(web_sys::PointerEvent)> =
        Closure::wrap(Box::new(move |ev: web_sys::PointerEvent| {
            web_agent_queue_pointer_cancel(web_agent_pointer_id_from_dom(&ev));
        }) as Box<dyn FnMut(web_sys::PointerEvent)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_POINTER_CANCEL,
        on_win_cancel.as_ref().unchecked_ref(),
    ));
    on_win_cancel.forget();
    let on_touch_gesture: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_tts_unlock_audio();
    })
        as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_TOUCH_START,
        on_touch_gesture.as_ref().unchecked_ref(),
    ));
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_TOUCH_END,
        on_touch_gesture.as_ref().unchecked_ref(),
    ));
    on_touch_gesture.forget();
    let on_touch_cancel: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_agent_queue_pointer_cancel(0);
    })
        as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_TOUCH_CANCEL,
        on_touch_cancel.as_ref().unchecked_ref(),
    ));
    on_touch_cancel.forget();
    let on_blur: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_agent_queue_pointer_cancel(0);
        web_agent_dispatch_system_event(SystemEvent::FocusChanged(false));
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(WEB_EVENT_BLUR, on_blur.as_ref().unchecked_ref()));
    on_blur.forget();
    web_agent_attach_system_listeners(&win, &doc);
    let on_wheel: Closure<dyn FnMut(WheelEvent)> = Closure::wrap(Box::new(move |ev: WheelEvent| {
        if ev
            .target()
            .and_then(|t: EventTarget| t.dyn_into::<HtmlCanvasElement>().ok())
            .is_none()
        {
            return;
        }
        ev.prevent_default();
        let (left, top, _, _, _): (f64, f64, f64, f64, f32) =
            WEB_AGENT_CACHED_VIEWPORT.with(Cell::get);
        let pos_x: f32 = (f64::from(ev.client_x()) - left) as f32;
        let pos_y: f32 = (f64::from(ev.client_y()) - top) as f32;
        let delta_mode: u32 = ev.delta_mode();
        let norm_dx: f32 = normalize_web_wheel_delta(ev.delta_x() as f32, delta_mode);
        let norm_dy: f32 = normalize_web_wheel_delta(ev.delta_y() as f32, delta_mode);
        web_agent_queue_scroll(pos_x, pos_y, norm_dx, norm_dy);
    })
        as Box<dyn FnMut(WheelEvent)>);
    web_agent_add_non_passive_listener(
        doc.as_ref(),
        WEB_EVENT_WHEEL,
        on_wheel.as_ref().unchecked_ref(),
    );
    on_wheel.forget();
    let on_key: Closure<dyn FnMut(KeyboardEvent)> =
        Closure::wrap(Box::new(move |ev: KeyboardEvent| {
            web_tts_unlock_audio();
            let key: String = ev.key();
            if WEB_AGENT_IME_COMPOSING.with(Cell::get)
                || web_is_ime_composition_key(ev.is_composing(), &key, ev.key_code())
            {
                return;
            }
            let code_str: String = ev.code();
            let mods: Modifiers =
                Modifiers::new(ev.shift_key(), ev.ctrl_key(), ev.alt_key(), ev.meta_key());
            let ime_active: bool = WEB_AGENT_IME_ACTIVE.with(Cell::get);
            let cmd_or_ctrl: bool = mods.get_ctrl() || mods.get_meta();
            let is_nav_or_edit_key: bool = matches!(
                key.as_str(),
                WEB_KEY_ARROW_UP
                    | WEB_KEY_ARROW_DOWN
                    | WEB_KEY_ARROW_LEFT
                    | WEB_KEY_ARROW_RIGHT
                    | WEB_KEY_HOME
                    | WEB_KEY_END
                    | WEB_KEY_BACKSPACE
                    | WEB_KEY_DELETE
            );
            let is_f3_key: bool = key.as_str() == WEB_KEY_F3 || code_str.as_str() == WEB_KEY_F3;
            let should_prevent: bool = if is_f3_key {
                true
            } else if cmd_or_ctrl {
                [WEB_CODE_KEY_K, WEB_CODE_KEY_A, WEB_CODE_KEY_F].contains(&code_str.as_str())
                    || (ime_active && is_nav_or_edit_key)
            } else if ime_active {
                is_nav_or_edit_key || key.as_str() == WEB_KEY_TAB
            } else {
                is_nav_or_edit_key
                    || key.as_str() == WEB_KEY_PAGE_UP
                    || key.as_str() == WEB_KEY_PAGE_DOWN
                    || key.as_str() == WEB_KEY_SPACE
            };
            if should_prevent {
                ev.prevent_default();
            }
            web_agent_queue_key_down(&key, &code_str, mods, ev.repeat());
        }) as Box<dyn FnMut(KeyboardEvent)>);
    drop(win.add_event_listener_with_callback(WEB_EVENT_KEY_DOWN, on_key.as_ref().unchecked_ref()));
    on_key.forget();
    let on_key_up: Closure<dyn FnMut(KeyboardEvent)> =
        Closure::wrap(Box::new(move |ev: KeyboardEvent| {
            let key: String = ev.key();
            let code_str: String = ev.code();
            let mods: Modifiers =
                Modifiers::new(ev.shift_key(), ev.ctrl_key(), ev.alt_key(), ev.meta_key());
            web_agent_queue_key_up(&key, &code_str, mods);
        }) as Box<dyn FnMut(KeyboardEvent)>);
    drop(
        win.add_event_listener_with_callback(WEB_EVENT_KEY_UP, on_key_up.as_ref().unchecked_ref()),
    );
    on_key_up.forget();
    let on_paste: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |ev: JsValue| {
        if let Ok(data) = Reflect::get(&ev, &JsValue::from_str(WEB_PROP_CLIPBOARD_DATA))
            && !data.is_null()
            && !data.is_undefined()
        {
            let files: Vec<File> = web_agent_extract_files_from_transfer(&data);
            if !files.is_empty() {
                web_agent_prevent_default(&ev);
                web_agent_ingest_browser_files(files, false);
                return;
            }
        }
        if let Some(pasted) = web_agent_extract_paste_text(&ev)
            && !pasted.is_empty()
        {
            web_agent_prevent_default(&ev);
            web_agent_queue_text_input(pasted);
        }
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(WEB_EVENT_PASTE, on_paste.as_ref().unchecked_ref()));
    on_paste.forget();
    let on_drag_over: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |ev: JsValue| {
        web_agent_prevent_default(&ev);
        if let Ok(dt) = Reflect::get(&ev, &JsValue::from_str(WEB_PROP_DATA_TRANSFER))
            && !dt.is_null()
            && !dt.is_undefined()
        {
            let _: Result<bool, JsValue> = Reflect::set(
                &dt,
                &JsValue::from_str(WEB_PROP_DROP_EFFECT),
                &JsValue::from_str(WEB_DROP_EFFECT_COPY),
            );
        }
    })
        as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_DRAG_OVER,
        on_drag_over.as_ref().unchecked_ref(),
    ));
    on_drag_over.forget();
    let on_drop: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |ev: JsValue| {
        web_agent_prevent_default(&ev);
        if let Ok(dt) = Reflect::get(&ev, &JsValue::from_str(WEB_PROP_DATA_TRANSFER))
            && !dt.is_null()
            && !dt.is_undefined()
        {
            let files: Vec<File> = web_agent_extract_files_from_transfer(&dt);
            if !files.is_empty() {
                web_agent_ingest_browser_files(files, true);
            }
        }
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback(WEB_EVENT_DROP, on_drop.as_ref().unchecked_ref()));
    on_drop.forget();
    let win_resize: Window = win.clone();
    let on_resize: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        WEB_AGENT_OBSERVER_HAS_RECT.with(|flag: &Cell<bool>| flag.set(false));
        web_agent_schedule_viewport_resize(&win_resize);
    }) as Box<dyn FnMut(JsValue)>);
    drop(
        win.add_event_listener_with_callback(WEB_EVENT_RESIZE, on_resize.as_ref().unchecked_ref()),
    );
    if let Ok(vv) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_VISUAL_VIEWPORT))
        && let Ok(vv_target) = vv.dyn_into::<EventTarget>()
    {
        drop(vv_target.add_event_listener_with_callback(
            WEB_EVENT_RESIZE,
            on_resize.as_ref().unchecked_ref(),
        ));
        drop(vv_target.add_event_listener_with_callback(
            WEB_EVENT_SCROLL,
            on_resize.as_ref().unchecked_ref(),
        ));
    }
    on_resize.forget();
    web_agent_attach_canvas_resize_observer(&win, &canvas);
    web_agent_attach_webgl_context_listeners(&win, &canvas);
    web_agent_arm_dpr_media_watcher(&win);
    web_agent_attach_fonts_ready_listener(&win, &doc);
    if doc.hidden() {
        web_agent_dispatch_system_event(SystemEvent::Background);
    } else {
        WEB_AGENT_NEEDS_FRAME.with(|flag: &Cell<bool>| flag.set(true));
        web_agent_start_raf_pump(&win);
    }
    Ok(())
}

/// Initializes WebAssembly panic forensics, AI verification hooks, and mounts the interactive `euv-agent` `<canvas>` runtime on browser targets.
///
/// # Returns
///
/// - `Result<(), JsValue>` - `Ok(())` once booted, or an explicit startup error surfaced to the host page.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[wasm_bindgen(start)]
pub fn euv_agent_web_boot() -> Result<(), JsValue> {
    PanicForensicsRecord::install_hook();
    VerifyProtocolReportV1::install_wasm_ai_protocol_bridge();
    mount_euv_agent_web()
}
