/// CLI flag launching a single-frame headless render smoke pass.
pub const CLI_FLAG_HEADLESS: &str = "--headless";

/// CLI flag launching the interactive native event loop.
pub const CLI_FLAG_INTERACTIVE: &str = "--interactive";

/// CLI flag selecting deterministic software rendering.
pub const CLI_FLAG_SOFTWARE: &str = "--software";

/// CLI flag selecting hardware GPU rendering.
pub const CLI_FLAG_HARDWARE: &str = "--hardware";

/// CLI flag selecting hybrid rendering.
pub const CLI_FLAG_HYBRID: &str = "--hybrid";

/// CLI flag overriding the workspace root directory.
pub const CLI_FLAG_WORKSPACE: &str = "--workspace";

/// CLI flag enabling YOLO auto-approve mode on startup.
pub const CLI_FLAG_YOLO: &str = "--yolo";

/// CLI flag starting the PC/Mobile peer interop bridge host on startup.
pub const CLI_FLAG_HOST: &str = "--host";

/// CLI flag specifying the shared pairing token for peer interop.
pub const CLI_FLAG_TOKEN: &str = "--token";

/// CLI flag connecting to a remote PC/Mobile peer bridge on startup.
pub const CLI_FLAG_CONNECT: &str = "--connect";

/// Environment variable overriding the `devtools`-gated `DevAutomationBridge` bind address.
pub const ENV_AGENT_INSPECTOR_ADDR: &str = "EUV_AGENT_INSPECTOR_ADDR";

/// Environment variable overriding the writable workspace directory on native mobile hosts.
pub const ENV_AGENT_WORKSPACE: &str = "EUV_AGENT_WORKSPACE";

/// Unix home directory environment variable key.
pub const ENV_HOME: &str = "HOME";

/// Windows user profile directory environment variable key.
pub const ENV_USERPROFILE: &str = "USERPROFILE";

/// Relative fallback workspace path when no host workspace environment variable is set.
pub const FALLBACK_WORKSPACE_DIR: &str = ".";

/// Minimum non-zero frame delta preventing division-by-zero on high-refresh displays.
pub const AGENT_MIN_FRAME_DT_SECS: f32 = 1.0e-6;

/// Millisecond throttle interval between remote peer sync polls when paired over LAN/loopback.
pub const PEER_EVENT_POLL_INTERVAL_MS: u64 = 500;

/// Millisecond wait cap while an upstream LLM agent turn is streaming on a background worker thread.
pub const LLM_STREAM_POLL_INTERVAL_MS: u32 = 30;

/// Native action bridge command name requesting the host OS directory picker on Android.
pub const NATIVE_ACTION_PICK_DIRECTORY: &str = "pick_directory";

/// Native action bridge command name requesting the host camera QR scanner on Android.
pub const NATIVE_ACTION_SCAN_QR: &str = "scan_qr";
