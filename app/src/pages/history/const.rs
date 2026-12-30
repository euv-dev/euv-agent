/// Primary top sidebar button label creating a clean new conversation thread.
pub const HIST_BTN_NEW: &str = "+ New thread";

/// Section heading for workspace views inside the left Codex sidebar.
pub const HIST_SEC_WORKSPACE: &str = "WORKSPACE";

/// Section heading for conversation history threads inside the left Codex sidebar.
pub const HIST_SEC_THREADS: &str = "THREADS";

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

/// Balanced height in logical pixels (`34px`) for primary sidebar footer and navigation row targets.
pub(crate) const HIST_TOUCH_TARGET_PX: f32 = 34.0;

/// Vector icon size in logical pixels inside the prominent sidebar footer action buttons.
pub(crate) const HIST_FOOTER_ICON_PX: f32 = 16.0;

/// Logical width in pixels of the floating sidebar thread context menu card.
pub(crate) const HIST_CONTEXT_MENU_WIDTH_PX: f32 = 188.0;

/// Estimated height in pixels of the floating sidebar thread context menu card used for viewport edge clamping.
pub(crate) const HIST_CONTEXT_MENU_EST_HEIGHT_PX: f32 = 196.0;

/// Vector icon size in logical pixels inside sidebar context menu action rows.
pub(crate) const HIST_CONTEXT_MENU_ICON_PX: f32 = 14.0;

/// Z-index offset above `Z_INDEX_MODAL` for the floating sidebar thread context menu portal.
pub(crate) const HIST_CONTEXT_MENU_Z_OFFSET: i32 = 30;

/// Maximum percentage of the middle sidebar height allocated to the workspace section before scrolling.
pub(crate) const HIST_WORKSPACE_MAX_HEIGHT_PCT: f32 = 38.0;

/// Maximum recursive traversal depth guarded in the sidebar sub-agent thread tree.
pub(crate) const HIST_SUBTREE_MAX_DEPTH: usize = 16;

/// Horizontal indentation per sub-agent hierarchy depth level in logical pixels.
pub(crate) const HIST_SUBTREE_INDENT_STEP_PX: f32 = 12.0;

/// Maximum visual indentation depth clamped so deep subtrees remain legible (`SPACE_SM + 4 * 12 = 56px` max).
pub(crate) const HIST_SUBTREE_MAX_INDENT_LEVELS: usize = 4;

/// Compact pill height in logical pixels for the right-aligned `[▸ +N]` / `[▾ +N]` subtree toggle button.
pub(crate) const HIST_SUBTREE_PILL_HEIGHT_PX: f32 = 24.0;

/// Crisp stroke width in logical pixels for continuous sidebar tree rail lines and curved L-elbows.
pub(crate) const HIST_SUBTREE_RAIL_STROKE_PX: f32 = 1.0;

/// Quarter-circle elbow radius in logical pixels joining a vertical tree rail to a child row.
pub(crate) const HIST_SUBTREE_RAIL_CURVE_R_PX: f32 = 3.5;

/// Diameter in logical pixels for leading child-row status dots and collapsed subtree rollup dots.
pub(crate) const HIST_SUBTREE_DOT_SIZE_PX: f32 = 6.0;

/// Leading active indicator bar width in logical pixels on root sidebar thread rows.
pub(crate) const HIST_ACTIVE_BAR_W_PX: f32 = 3.0;

/// Leading active indicator bar height in logical pixels on root sidebar thread rows.
pub(crate) const HIST_ACTIVE_BAR_H_PX: f32 = 16.0;

/// Title font size in logical pixels for root conversation thread rows.
pub(crate) const HIST_ROOT_ROW_FONT_PX: f32 = 13.0;

/// Compact title font size in logical pixels for nested child sub-session rows.
pub(crate) const HIST_CHILD_ROW_FONT_PX: f32 = 12.0;

/// Legacy arrow prefix stripped from persisted or imported sub-session thread titles.
pub(crate) const HIST_LEGACY_CHILD_ARROW_PREFIX: &str = "↳";

/// Accessibility label preserved for test-mode lookup of the workspace navigation scroll viewport.
#[cfg(test)]
pub(crate) const HIST_WORKSPACE_SCROLL_A11Y: &str = "Workspace navigation scroll viewport";

/// Accessibility label preserved for test-mode lookup of the conversation history scroll viewport.
#[cfg(test)]
pub(crate) const HIST_THREADS_SCROLL_A11Y: &str = "Conversation history scroll viewport";
