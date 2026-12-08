use super::*;

/// Builds the default high-performance `RenderConfig` for `euv-agent` (dirty rects enabled, analytical SDF AA, uncapped refresh).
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
pub fn default_agent_render_config(mode: RenderMode, prefer_direct_gpu: bool) -> RenderConfig {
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
pub fn map_euv_platform_kind(kind: PlatformKind) -> DevicePlatform {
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
        | PlatformKind::Headless => detect_host_platform(),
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
pub fn create_agent_app_with_viewport(
    headless: bool,
    mode: RenderMode,
    logical_width: u32,
    logical_height: u32,
    initial_scale: f32,
    workspace_root: PathBuf,
    permission_mode: PermissionMode,
) -> Result<(App, AgentClientState), PlatformError> {
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let init_w: u32 = logical_width.max(APP_MIN_VIEWPORT_DIM);
    let init_h: u32 = logical_height.max(APP_MIN_VIEWPORT_DIM);
    let init_scale: f32 = if initial_scale.is_finite() && initial_scale > 0.0 {
        initial_scale.clamp(0.5, 6.0)
    } else {
        1.0
    };
    let prefer_direct_gpu: bool = headless
        || cfg!(target_os = "macos")
        || cfg!(target_arch = "wasm32")
        || cfg!(target_os = "windows")
        || cfg!(target_os = "linux");
    let render_cfg: RenderConfig = default_agent_render_config(mode, prefer_direct_gpu);
    let mut window_cfg: WindowConfig = WindowConfig::default();
    window_cfg
        .set_title(APP_WINDOW_TITLE.to_string())
        .set_size(init_w, init_h)
        .set_render(render_cfg)
        .set_icon(Some(euv_brand_logo_image()));
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(window_cfg);
    let mut app: App = if headless {
        App::headless(app_cfg)?
    } else {
        App::new(app_cfg)?
    };
    if (init_scale - 1.0).abs() > 0.005 {
        let phys_w: u32 = ((init_w as f64) * (init_scale as f64)).round().max(1.0) as u32;
        let phys_h: u32 = ((init_h as f64) * (init_scale as f64)).round().max(1.0) as u32;
        app.set_exact_physical_viewport(phys_w, phys_h, init_scale);
    }
    let dev_platform: DevicePlatform = map_euv_platform_kind(app.platform_kind());
    let user_home: Option<PathBuf> = if headless {
        None
    } else {
        resolve_persistent_home_dir()
    };
    let state: AgentClientState =
        AgentClientState::initialize(workspace_root, user_home, dev_platform, permission_mode);
    let mount_state: AgentClientState = state.clone();
    let _: NodeId = app.mount(move || mount_agent_root(&mount_state));
    Ok((app, state))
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
pub fn create_agent_app_for_platform(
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
pub fn create_agent_app_for_platform_with_home(
    spec: AgentBootSpec,
    user_home: Option<PathBuf>,
) -> Result<(App, AgentClientState), PlatformError> {
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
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
        .set_icon(Some(euv_brand_logo_image()));
    let mut app_cfg: AppConfig = AppConfig::default();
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
    let state: AgentClientState = AgentClientState::initialize(
        spec.get_workspace_root().clone(),
        user_home,
        dev_platform,
        spec.get_permission_mode(),
    );
    let mount_state: AgentClientState = state.clone();
    let _: NodeId = app.mount(move || mount_agent_root(&mount_state));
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
        if let Some(home) = resolve_persistent_home_dir() {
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
pub fn create_agent_app_for_mobile_host(
    platform: PlatformKind,
    mode: RenderMode,
) -> Result<(App, AgentClientState), PlatformError> {
    install_panic_forensics_hook();
    let workspace_root: PathBuf = resolve_mobile_workspace_root();
    let mobile_home: Option<PathBuf> = if cfg!(any(target_os = "android", target_os = "ios")) {
        resolve_persistent_home_dir().or_else(|| Some(workspace_root.clone()))
    } else {
        resolve_persistent_home_dir()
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
        create_agent_app_for_platform_with_home(spec, mobile_home)?;
    if platform == PlatformKind::Android {
        state.register_android_folder_picker_callback(|| {
            let _: bool = dispatch_native_action(NATIVE_ACTION_PICK_DIRECTORY, "", "");
        });
        state.register_android_qr_scanner_callback(|| {
            let _: bool = dispatch_native_action(NATIVE_ACTION_SCAN_QR, "", "");
        });
        state.register_android_grant_persistent_storage_callback(|| {
            let _: bool = dispatch_native_action(NATIVE_ACTION_GRANT_PERSISTENT_STORAGE, "", "");
        });
        state.register_android_vision_capture_callback(
            |source: VisionCaptureSource, facing: CameraFacing| match source {
                VisionCaptureSource::Camera => {
                    let _: bool =
                        dispatch_native_action(NATIVE_ACTION_CAPTURE_CAMERA, facing.as_str(), "");
                }
                VisionCaptureSource::Screen => {
                    let _: bool = dispatch_native_action(NATIVE_ACTION_CAPTURE_SCREEN, "", "");
                }
            },
        );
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
pub fn on_mobile_foreground_resume(state: &AgentClientState) -> bool {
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
pub fn has_mobile_background_work(state: &AgentClientState) -> bool {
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
pub fn on_mobile_workspace_directory_picked(state: &AgentClientState, path: &str) -> bool {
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
pub fn on_mobile_qr_code_scanned(state: &AgentClientState, raw: &str) -> bool {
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
pub fn on_mobile_persistent_storage_ready(state: &AgentClientState, path: &str) -> bool {
    let trimmed: &str = path.trim();
    if trimmed.is_empty() {
        return false;
    }
    state.relocate_persistent_home(Path::new(trimmed)).is_ok()
}

/// Delivers a captured live camera or screen JPEG/PNG frame from a native mobile host (Android `Camera2` / `MediaProjection`) into `state`.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `&str` - Capture source identifier (`"camera"` or `"screen"`).
/// - `&str` - Optional camera facing identifier (`"front"` or `"back"`).
/// - `&str` - Base64-encoded JPEG/PNG payload or inline `data:image/...;base64,...` URI.
///
/// # Returns
///
/// - `bool` - `true` when the captured frame decoded cleanly and updated live preview & runtime cache.
#[must_use]
pub fn on_mobile_vision_frame_captured(
    state: &AgentClientState,
    source: &str,
    facing: &str,
    base64_jpeg: &str,
) -> bool {
    state.on_mobile_vision_frame_captured(source, facing, base64_jpeg)
}

/// Runs a deterministic single-frame headless render smoke check of the agent client.
///
/// # Arguments
///
/// - `RenderMode` - Rendering pipeline mode to verify.
/// - `PathBuf` - Workspace root directory.
///
/// # Returns
///
/// - `Result<FrameStats, PlatformError>` - Measured frame statistics and deterministic hash.
pub fn run_headless_agent_smoke(
    mode: RenderMode,
    workspace_root: PathBuf,
) -> Result<FrameStats, PlatformError> {
    let (mut app, _): (App, AgentClientState) = create_agent_app_with_viewport(
        true,
        mode,
        APP_DEFAULT_WIDTH,
        APP_DEFAULT_HEIGHT,
        1.0,
        workspace_root,
        PermissionMode::AutoSafe,
    )?;
    app.step_frame()
}

/// Initializes WebAssembly panic forensics and AI verification hooks on browser targets.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn euv_agent_web_boot() {
    install_panic_forensics_hook();
    install_wasm_ai_protocol_bridge();
}
