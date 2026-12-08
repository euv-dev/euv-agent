/// Primary top sidebar button label creating a clean new conversation thread.
pub const HIST_BTN_NEW: &str = "+ New thread";

/// Section heading for workspace views inside the left Codex sidebar.
pub const HIST_SEC_WORKSPACE: &str = "WORKSPACE";

/// Section heading for conversation history threads inside the left Codex sidebar.
pub const HIST_SEC_THREADS: &str = "THREADS";

/// Sidebar navigation row label for Agent Chat.
pub const HIST_NAV_CHAT: &str = "Chat";

/// Sidebar navigation row label for Scheduled Tasks directly under Chat.
pub const HIST_NAV_SCHEDULES: &str = "Scheduled Tasks";

/// Sidebar navigation row label for Terminal & YOLO Policy console.
pub const HIST_NAV_TERMINAL: &str = "Terminal";

/// Sidebar navigation row label for Antigravity Swarm orchestration.
pub const HIST_NAV_SWARM: &str = "Swarm";

/// Sidebar navigation row label for read-only Local Skills & MCP inspector.
pub const HIST_NAV_RULES: &str = "Skills & MCP";

/// Footer button label opening the Custom Models & Providers modal.
pub const HIST_BTN_MODELS: &str = "Models";

/// Footer button label opening the Peer Interop & 17-Scheme Settings modal.
pub const HIST_BTN_SETTINGS: &str = "Settings";

/// Empty-state text when no conversation threads exist.
pub const HIST_EMPTY_LABEL: &str = "No threads yet";

/// Suffix label for per-thread message count caption.
pub const HIST_MSG_SUFFIX: &str = "msgs";

/// Compact amber warning badge label when a thread is paused awaiting user permission approval.
pub const HIST_STATUS_APPROVAL: &str = "Approval";

/// Compact live status label when a thread has an active agent turn running.
pub const HIST_STATUS_RUNNING: &str = "Running";

/// Compact status label when a thread's latest agent turn failed.
pub const HIST_STATUS_FAILED: &str = "Failed";

/// Indicator glyph rendered beside a running thread's live elapsed timer.
pub const HIST_GLYPH_RUNNING: &str = "●";

/// Warning glyph rendered inside a paused approval-awaiting thread badge.
pub const HIST_GLYPH_APPROVAL: &str = "!";

/// Success checkmark glyph rendered inside a completed thread badge.
pub const HIST_GLYPH_DONE: &str = "✓";

/// Failure cross glyph rendered inside a failed thread badge.
pub const HIST_GLYPH_FAILED: &str = "✕";

/// Compact accent pill prefix rendered on sidebar thread rows executing on a paired remote PC.
pub const HIST_REMOTE_PC_PREFIX: &str = "PC · ";

/// Subtle amber warning surface fill alpha (`~0.14`) applied to inactive threads awaiting approval.
pub(crate) const HIST_APPROVAL_BG_ALPHA: u8 = 36;

/// Elevated amber warning surface fill alpha (`~0.21`) applied to the active thread when awaiting approval.
pub(crate) const HIST_APPROVAL_ACTIVE_BG_ALPHA: u8 = 54;

/// Amber warning hover surface fill alpha (`~0.25`) preserving clear readability on pointer hover.
pub(crate) const HIST_APPROVAL_HOVER_ALPHA: u8 = 64;

/// Subtle semantic tint alpha used for compact sidebar status badge pills.
pub(crate) const HIST_BADGE_TINT_ALPHA: u8 = 32;

/// Slightly stronger amber tint alpha used for the approval warning badge pill.
pub(crate) const HIST_APPROVAL_BADGE_ALPHA: u8 = 52;

/// Border stroke thickness in logical pixels highlighting a paused approval-awaiting thread row.
pub(crate) const HIST_APPROVAL_BORDER_PX: f32 = 1.0;

/// Built-in vector workspace folder icon size in logical pixels beside the sidebar brand title.
pub(crate) const HIST_BRAND_ICON_PX: f32 = 15.0;

/// Built-in vector status glyph icon size in logical pixels inside thread status badges.
pub(crate) const HIST_STATUS_ICON_PX: f32 = 10.0;

/// Maximum logical width in pixels for the compact `PC · <name>` sidebar pill badge.
pub(crate) const HIST_REMOTE_BADGE_MAX_W_PX: f32 = 126.0;
