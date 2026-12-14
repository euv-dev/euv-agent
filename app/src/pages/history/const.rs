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

/// Footer button label opening the unified Settings modal.
pub const HIST_BTN_SETTINGS: &str = "Settings";

/// Collapsible sidebar group label housing secondary power tools.
pub const HIST_TOOLS_GROUP_LABEL: &str = "Tools";

/// Accessible label for the collapsible secondary Tools section toggle button.
pub const HIST_TOOLS_TOGGLE_A11Y: &str = "Toggle secondary tools";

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

/// Long-press hold duration in milliseconds required on a conversation thread row to activate multi-select mode.
pub const HIST_LONG_PRESS_HOLD_MS: u64 = 320;

/// Template token replaced with the active selected thread count in localized multi-select labels.
pub const HIST_COUNT_PLACEHOLDER: &str = "{count}";

/// Accessible dialog/menu label for the sidebar thread right-click context menu.
pub const HIST_CONTEXT_MENU_A11Y: &str = "Thread actions";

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

/// Maximum pointer drag distance in logical pixels before an armed long-press hold is cancelled for scrolling.
pub(crate) const HIST_LONG_PRESS_DRAG_CANCEL_PX: f32 = 10.0;

/// Logical width and height in pixels for the leading history multi-select checkbox.
pub(crate) const HIST_CHECKBOX_SIZE_PX: f32 = 16.0;

/// Corner radius in logical pixels for the leading history multi-select checkbox.
pub(crate) const HIST_CHECKBOX_RADIUS_PX: f32 = 4.0;

/// Vector checkmark icon size in logical pixels inside a checked multi-select checkbox.
pub(crate) const HIST_CHECKBOX_ICON_PX: f32 = 10.0;

/// Primary tint alpha applied to selected thread rows while history multi-select mode is active.
pub(crate) const HIST_SELECTED_BG_ALPHA: u8 = 36;

/// Primary hover tint alpha applied to selected thread rows while history multi-select mode is active.
pub(crate) const HIST_SELECTED_HOVER_ALPHA: u8 = 54;

/// Border stroke thickness in logical pixels highlighting a checked thread row in multi-select mode.
pub(crate) const HIST_SELECTED_BORDER_PX: f32 = 1.0;

/// Subtle accent tint alpha applied to the multi-select action toolbar surface.
pub(crate) const HIST_TOOLBAR_BG_ALPHA: u8 = 24;

/// Collapsed disclosure chevron rendered beside the collapsible Tools group heading.
pub(crate) const HIST_GLYPH_COLLAPSED: &str = "▸";

/// Expanded disclosure chevron rendered beside the collapsible Tools group heading.
pub(crate) const HIST_GLYPH_EXPANDED: &str = "▾";

/// Balanced height in logical pixels (`34px`) for primary sidebar footer and navigation row targets.
pub(crate) const HIST_TOUCH_TARGET_PX: f32 = 34.0;

/// Vector icon size in logical pixels inside the prominent sidebar footer action buttons.
pub(crate) const HIST_FOOTER_ICON_PX: f32 = 16.0;

/// Logical width in pixels of the floating sidebar thread context menu card.
pub(crate) const HIST_CONTEXT_MENU_WIDTH_PX: f32 = 188.0;

/// Estimated height in pixels of the floating sidebar thread context menu card used for viewport edge clamping.
pub(crate) const HIST_CONTEXT_MENU_EST_HEIGHT_PX: f32 = 132.0;

/// Vector icon size in logical pixels inside sidebar context menu action rows.
pub(crate) const HIST_CONTEXT_MENU_ICON_PX: f32 = 14.0;

/// Z-index offset above `Z_INDEX_MODAL` for the floating sidebar thread context menu portal.
pub(crate) const HIST_CONTEXT_MENU_Z_OFFSET: i32 = 30;
