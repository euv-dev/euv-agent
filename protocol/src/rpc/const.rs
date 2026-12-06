/// Protocol wire version shared by PC and Mobile peer nodes.
pub const RPC_PROTOCOL_VERSION: &str = "euv-agent-rpc/v1";

/// HTTP path handling JSON RPC requests on the peer interop bridge.
pub const RPC_HTTP_PATH: &str = "/api/v1/rpc";

/// HTTP path handling health probes on the peer interop bridge.
pub const RPC_HEALTH_PATH: &str = "/api/v1/health";

/// HTTP header carrying the shared peer pairing token.
pub const RPC_TOKEN_HEADER: &str = "X-Agent-Token";

/// Default local loopback bridge bind address for PC/Mobile interop.
pub const DEFAULT_BRIDGE_BIND_ADDR: &str = "127.0.0.1:47890";

/// Default maximum bytes returned for a single file preview read (512 KiB).
pub const DEFAULT_MAX_PREVIEW_BYTES: usize = 512 * 1024;

/// Default maximum recursive depth when scanning directory trees.
pub const DEFAULT_TREE_MAX_DEPTH: usize = 5;

/// Error code emitted when pairing token authentication fails.
pub const RPC_ERR_UNAUTHORIZED: &str = "unauthorized";

/// Error code emitted when a request payload cannot be decoded.
pub const RPC_ERR_BAD_REQUEST: &str = "bad_request";

/// Error code emitted when permission policy denies an operation.
pub const RPC_ERR_PERMISSION_DENIED: &str = "permission_denied";

/// Error code emitted when a filesystem, git, or command error occurs.
pub const RPC_ERR_EXECUTION_FAILED: &str = "execution_failed";

/// Platform label for macOS desktop hosts.
pub const PLATFORM_LABEL_MACOS: &str = "macOS";

/// Platform label for Windows desktop hosts.
pub const PLATFORM_LABEL_WINDOWS: &str = "Windows";

/// Platform label for Linux desktop hosts.
pub const PLATFORM_LABEL_LINUX: &str = "Linux";

/// Platform label for iOS mobile hosts.
pub const PLATFORM_LABEL_IOS: &str = "iOS";

/// Platform label for iPadOS mobile hosts.
pub const PLATFORM_LABEL_IPADOS: &str = "iPadOS";

/// Platform label for Android mobile hosts.
pub const PLATFORM_LABEL_ANDROID: &str = "Android";

/// Platform label for HarmonyOS hosts.
pub const PLATFORM_LABEL_HARMONYOS: &str = "HarmonyOS";

/// Platform label for Web/WASM hosts.
pub const PLATFORM_LABEL_WEB: &str = "Web";
