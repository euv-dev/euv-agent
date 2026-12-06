/// Page title for Peer Interop, Permission, and Appearance Settings.
pub const SET_PAGE_TITLE: &str = "Peer Interop & Settings";

/// Page subtitle describing bidirectional PC-Mobile bridge pairing, themes, and runtime toggles.
pub const SET_PAGE_SUBTITLE: &str = "Host a local peer bridge or connect to a paired PC/Mobile device, manage YOLO permissions, and select any of 17 euv-ui themes";

/// Page eyebrow text.
pub const SET_PAGE_EYEBROW: &str = "INTEROP & APPEARANCE";

/// Page badge label.
pub const SET_PAGE_BADGE: &str = "PC <-> Mobile";

/// Section title for hosting the local peer interop bridge.
pub const SET_SEC_HOST_TITLE: &str = "Local Peer Bridge Host";

/// Section subtitle for local peer host.
pub const SET_SEC_HOST_SUB: &str = "Expose this device securely with X-Agent-Token so a paired Mobile or PC client can run commands, clone repos, and edit code";

/// Field label for bridge bind address.
pub const SET_FIELD_BIND_LABEL: &str = "Bind Address";

/// Placeholder for bridge bind address.
pub const SET_FIELD_BIND_PLACEHOLDER: &str = "0.0.0.0:47890 or 127.0.0.1:47890";

/// Field label for shared pairing token.
pub const SET_FIELD_TOKEN_LABEL: &str = "Shared Pairing Token";

/// Placeholder for shared pairing token.
pub const SET_FIELD_TOKEN_PLACEHOLDER: &str = "Enter secret pairing token";

/// Primary button starting the local peer bridge host.
pub const SET_BTN_START_HOST: &str = "Start Bridge Host";

/// Outline button stopping the local peer bridge host.
pub const SET_BTN_STOP_HOST: &str = "Stop Host";

/// Section title for connecting to a remote PC or Mobile peer.
pub const SET_SEC_REMOTE_TITLE: &str = "Connect Remote Peer";

/// Section subtitle for remote peer pairing.
pub const SET_SEC_REMOTE_SUB: &str = "Connect Mobile to PC or PC to Mobile over LAN/loopback to execute commands, clone repos, and edit files remotely";

/// Field label for remote peer endpoint URL.
pub const SET_FIELD_ENDPOINT_LABEL: &str = "Remote Peer URL";

/// Placeholder for remote peer endpoint URL.
pub const SET_FIELD_ENDPOINT_PLACEHOLDER: &str = "http://192.168.1.10:47890";

/// Primary button connecting to remote peer.
pub const SET_BTN_CONNECT: &str = "Connect Peer";

/// Outline button polling remote sync events.
pub const SET_BTN_SYNC: &str = "Sync Events";

/// Outline button disconnecting remote peer.
pub const SET_BTN_DISCONNECT: &str = "Disconnect";

/// Section title for 17-scheme euv-ui theme and runtime chrome settings.
pub const SET_SEC_APPEARANCE_TITLE: &str = "Theme & Shell Preferences";

/// Section subtitle for appearance settings.
pub const SET_SEC_APPEARANCE_SUB: &str = "All 17 euv-ui design schemes in Light & Dark modes with WCAG >= 4.5:1 and hover-invariant controls";

/// Setting row label for Light/Dark mode toggle.
pub const SET_ROW_DARK_LABEL: &str = "Dark Mode";

/// Setting row description for Dark mode toggle.
pub const SET_ROW_DARK_DESC: &str = "Synchronized live across all retained pages and overlays";

/// Setting row label for FPS HUD toggle.
pub const SET_ROW_FPS_LABEL: &str = "Topbar FPS & Idle Telemetry Pill";

/// Setting row description for FPS HUD toggle.
pub const SET_ROW_FPS_DESC: &str = "Settles cleanly to Idle (0.0 FPS) when static";

/// Setting row label for reduced-motion accessibility preference.
pub const SET_ROW_MOTION_LABEL: &str = "Reduced Motion";

/// Setting row description for reduced motion toggle.
pub const SET_ROW_MOTION_DESC: &str = "Shortens UI enter/exit transitions to 1ms";
