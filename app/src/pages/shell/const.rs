use super::*;

/// Command palette modal heading title.
pub const SHELL_CMD_MODAL_TITLE: &str = "Agent Command Palette";

/// Command palette search box placeholder text.
pub const SHELL_CMD_PLACEHOLDER: &str = "Jump to route or run /yolo, /swarm, /clone, /skills...";

/// Command palette quick entry toggling Light and Dark modes.
pub const SHELL_CMD_TOGGLE_THEME: &str = "Toggle Light / Dark Theme";

/// Command palette quick entry toggling YOLO execution mode.
pub const SHELL_CMD_TOGGLE_YOLO: &str = "Toggle YOLO Auto-Approve Mode";

/// Topbar button label for launching the global Command Palette.
pub const SHELL_BTN_CMD: &str = "Cmd";

/// Topbar button label for toggling Light and Dark theme mode.
pub const SHELL_BTN_THEME: &str = "Theme";

/// Topbar compact button label when YOLO mode is active.
pub const SHELL_BTN_YOLO_ON: &str = "YOLO ON";

/// Topbar compact button label when YOLO mode is off.
pub const SHELL_BTN_YOLO_OFF: &str = "Safe";

/// Ordered mobile bottom navigation route list.
pub const MOBILE_BOTTOM_ROUTES: [&str; 5] = [
    ROUTE_CHAT,
    ROUTE_EXPLORER,
    ROUTE_TERMINAL,
    ROUTE_SWARM,
    ROUTE_PROGRESSIVE,
];

/// Single authoritative route registry table driving sidebar, router, swipe order, and command palette.
pub const AGENT_ROUTES: [AgentRouteSpec; 6] = [
    AgentRouteSpec {
        path: ROUTE_CHAT,
        label: NAV_LABEL_CHAT,
        section: NAV_SEC_WORKSPACE,
        mount: mount_chat_page,
    },
    AgentRouteSpec {
        path: ROUTE_EXPLORER,
        label: NAV_LABEL_EXPLORER,
        section: NAV_SEC_WORKSPACE,
        mount: mount_explorer_page,
    },
    AgentRouteSpec {
        path: ROUTE_TERMINAL,
        label: NAV_LABEL_TERMINAL,
        section: NAV_SEC_WORKSPACE,
        mount: mount_terminal_page,
    },
    AgentRouteSpec {
        path: ROUTE_SWARM,
        label: NAV_LABEL_SWARM,
        section: NAV_SEC_AGENT,
        mount: mount_swarm_page,
    },
    AgentRouteSpec {
        path: ROUTE_PROGRESSIVE,
        label: NAV_LABEL_PROGRESSIVE,
        section: NAV_SEC_AGENT,
        mount: mount_progressive_page,
    },
    AgentRouteSpec {
        path: ROUTE_SETTINGS,
        label: NAV_LABEL_SETTINGS,
        section: NAV_SEC_SYSTEM,
        mount: mount_settings_page,
    },
];
