use super::*;

/// Accessible label for left Conversation History sidebar/drawer toggle icon button.
pub const SHELL_BTN_HISTORY: &str = "Threads";

/// Accessible label for right Code Explorer sidebar/drawer toggle icon button.
pub const SHELL_BTN_FILES: &str = "Files";

/// Accessible label for Custom Models & Providers icon button.
pub const SHELL_BTN_MODELS: &str = "Models";

/// Accessible label for Peer Interop & Theme Settings icon button.
pub const SHELL_BTN_SETTINGS: &str = "Settings";

/// Accessible label for Light/Dark Theme toggle icon button.
pub const SHELL_BTN_THEME: &str = "Theme";

/// Compact read-only indicator badge shown only when `/yolo on` is active.
pub const SHELL_BADGE_YOLO_ACTIVE: &str = "YOLO";

/// Overlay stack registration name for the Settings modal.
pub const SHELL_OVERLAY_SETTINGS: &str = "SettingsModal";

/// Overlay stack registration name for the Models configuration modal.
pub const SHELL_OVERLAY_MODELS: &str = "ModelsModal";

/// Overlay stack registration name for the Export Conversation sheet/modal.
pub const SHELL_OVERLAY_EXPORT: &str = "ExportModal";

/// Overlay stack registration name for the Attach File picker sheet/modal.
pub const SHELL_OVERLAY_ATTACH: &str = "AttachModal";

/// Standard square icon button edge dimension in logical pixels (`32px`, aligned with `euv` `SHELL_TOPBAR_CONTROL_HEIGHT`).
pub const SHELL_ICON_BTN_SIZE_PX: f32 = 32.0;

/// Compact square icon button edge dimension inside pane and modal headers (`30px`, aligned with `euv` `control_sm`).
pub const SHELL_ICON_BTN_SM_PX: f32 = 30.0;

/// Maximum logical width of compact configuration modals (`640px`).
pub const SHELL_CONFIG_MODAL_MAX_WIDTH_PX: f32 = 640.0;

/// Tablet and mobile slide-over drawer heading for Conversation History.
pub const SHELL_DRAWER_HISTORY_TITLE: &str = "Conversation History";

/// Mobile slide-over drawer heading for the VS Code Explorer directory tree.
pub const SHELL_DRAWER_FILES_TITLE: &str = "Files Explorer";

/// Settings modal window title.
pub const SHELL_MODAL_SETTINGS_TITLE: &str = "Settings";

/// Center workbench tab label for Chat.
pub const TAB_LABEL_CHAT: &str = "Chat";

/// Center workbench tab label for Scheduled Tasks.
pub const TAB_LABEL_SCHEDULES: &str = "Scheduled Tasks";

/// Center workbench tab label for Terminal & YOLO.
pub const TAB_LABEL_TERMINAL: &str = "Exec";

/// Center workbench tab label for Antigravity Swarm.
pub const TAB_LABEL_SWARM: &str = "Swarm";

/// Center workbench tab label for Progressive Rules & Skills.
pub const TAB_LABEL_SKILLS: &str = "Rules";

/// Overlay stack registration name for the Tablet and Mobile History drawer.
pub const SHELL_OVERLAY_TABLET_HISTORY: &str = "TabletHistoryDrawer";

/// Accessible label for the unified `Cmd+K` Command Palette header button.
pub const SHELL_BTN_PALETTE: &str = "Command Palette";

/// Icon lookup key for Chat views.
pub const ICON_KEY_CHAT: &str = "chat";

/// Icon lookup key for Scheduled Tasks views.
pub const ICON_KEY_CLOCK: &str = "clock";

/// Icon lookup key for Long-Term Memory views.
pub const ICON_KEY_MEMORY: &str = "memory";

/// Icon lookup key for DeepSearch and search views.
pub const ICON_KEY_SEARCH: &str = "search";

/// Icon lookup key for Replay and Audit views.
pub const ICON_KEY_REPLAY: &str = "replay";

/// Icon lookup key for Skills and Rules views.
pub const ICON_KEY_RULES: &str = "rules";

/// Icon lookup key for Terminal views.
pub const ICON_KEY_TERMINAL: &str = "terminal";

/// Icon lookup key for Swarm views.
pub const ICON_KEY_SWARM: &str = "swarm";

/// Icon lookup key for Plugins Center views.
pub const ICON_KEY_PLUGINS: &str = "plugins";

/// Icon lookup key for Command Palette widgets.
pub const ICON_KEY_PALETTE: &str = "palette";

/// Icon lookup key for Locked core indicators.
pub const ICON_KEY_LOCK: &str = "lock";

/// Icon lookup key for Sparkles and dynamic plugin views.
pub const ICON_KEY_SPARKLES: &str = "sparkles";

/// Icon lookup key for Built-in Voice / Microphone controls.
pub const ICON_KEY_VOICE: &str = "voice";

/// Icon lookup key for Speaker / TTS playback controls.
pub const ICON_KEY_VOLUME: &str = "volume";

/// Mobile viewport width ratio for the left sidebar slide-over drawer (`82%`).
pub const SHELL_DRAWER_LEFT_MOBILE_RATIO: f32 = 0.82;

/// Maximum logical width in pixels for the left sidebar slide-over drawer on Mobile (`320px`).
pub const SHELL_DRAWER_LEFT_MOBILE_MAX_PX: f32 = 320.0;

/// Tablet viewport width ratio for the left sidebar slide-over drawer (`46%`).
pub const SHELL_DRAWER_LEFT_TABLET_RATIO: f32 = 0.46;

/// Maximum logical width in pixels for the left sidebar slide-over drawer on Tablet (`340px`).
pub const SHELL_DRAWER_LEFT_TABLET_MAX_PX: f32 = 340.0;

/// Mobile and Tablet viewport width ratio for the right code/files slide-over drawer (`88%`).
pub const SHELL_DRAWER_RIGHT_RATIO: f32 = 0.88;

/// Maximum logical width in pixels for the right code/files slide-over drawer (`420px`).
pub const SHELL_DRAWER_RIGHT_MAX_PX: f32 = 420.0;

/// Minimum logical width in pixels for responsive slide-over drawers (`240px`).
pub const SHELL_DRAWER_MIN_WIDTH_PX: f32 = 240.0;

/// Width in logical pixels of the interactive edge drag-grabber strip inside slide-over drawers (`20px`).
pub const SHELL_DRAWER_GRABBER_WIDTH_PX: f32 = 20.0;

/// Visual pill width in logical pixels for the drawer edge drag indicator.
pub const SHELL_DRAWER_GRABBER_PILL_W_PX: f32 = 4.0;

/// Visual pill height in logical pixels for the drawer edge drag indicator (`46px`).
pub const SHELL_DRAWER_GRABBER_PILL_H_PX: f32 = 46.0;

/// Outward horizontal drag distance in logical pixels that expands a slide-over drawer (`40px`, aligned with `euv`).
pub const SHELL_DRAWER_EXPAND_THRESHOLD_PX: f32 = 40.0;

/// Inward horizontal drag distance in logical pixels that collapses or closes a slide-over drawer (`52px`, aligned with `euv`).
pub const SHELL_DRAWER_COLLAPSE_THRESHOLD_PX: f32 = 52.0;

/// Maximum viewport width ratio when a slide-over drawer is dragged outward into expanded width (`88%`).
pub const SHELL_DRAWER_MAX_EXPAND_RATIO: f32 = 0.88;

/// Minimum balanced Desktop left sidebar width in logical pixels (`248px`).
pub const SHELL_DESKTOP_SIDEBAR_MIN_PX: f32 = 248.0;

/// Maximum balanced Desktop left sidebar width in logical pixels (`268px`).
pub const SHELL_DESKTOP_SIDEBAR_MAX_PX: f32 = 268.0;

/// Balanced Desktop right files explorer width in logical pixels when code preview is closed (`268px`).
pub const SHELL_DESKTOP_FILES_WIDTH_PX: f32 = 268.0;

/// Compact Desktop right files explorer width in logical pixels while code preview is open (`248px`).
pub const SHELL_DESKTOP_FILES_SPLIT_WIDTH_PX: f32 = 248.0;

/// Minimum Desktop viewport width required to keep both files tree and split code viewer docked simultaneously (`1180px`).
pub const SHELL_DESKTOP_HIDE_TREE_WHEN_CODE_BELOW_PX: f32 = 1180.0;

/// Minimum viewport width in logical pixels where Desktop may mount persistent sidebars (`1280px`).
pub const SHELL_DESKTOP_DOCKED_MIN_PX: f32 = 1280.0;

/// Content height in logical pixels for the responsive Mobile bottom navigation dock (`64px`).
pub const SHELL_MOBILE_NAV_HEIGHT_PX: f32 = 64.0;

/// Accessibility label for the responsive Mobile primary navigation dock.
pub const SHELL_MOBILE_NAV_A11Y: &str = "Primary navigation";

/// Mobile bottom navigation destination label for Chat.
pub const SHELL_MOBILE_NAV_CHAT: &str = "Chat";

/// Mobile bottom navigation destination label for Workspace files.
pub const SHELL_MOBILE_NAV_WORKSPACE: &str = "Workspace";

/// Mobile bottom navigation destination label for scheduled tasks and swarm work.
pub const SHELL_MOBILE_NAV_TASKS: &str = "Tasks";

/// Mobile bottom navigation destination label for skills, memory, and voice tools.
pub const SHELL_MOBILE_NAV_TOOLS: &str = "Tools";

/// Mobile bottom navigation destination label for secondary app actions.
pub const SHELL_MOBILE_NAV_MORE: &str = "More";

/// Mobile navigation route key for the Workspace files destination.
pub const SHELL_MOBILE_ROUTE_WORKSPACE: &str = "workspace";

/// Mobile navigation route key for the Tasks destination.
pub const SHELL_MOBILE_ROUTE_TASKS: &str = "tasks";

/// Mobile navigation route key for the More menu destination.
pub const SHELL_MOBILE_ROUTE_MORE: &str = "more";

/// Accessibility label for the Mobile More actions menu.
pub const SHELL_MOBILE_MORE_MENU_A11Y: &str = "More destinations";

/// Accessible label for opening the Plugins Center from the Mobile More menu.
pub const SHELL_BTN_PLUGINS: &str = "Plugins";

/// Left/right screen edge zone width in logical pixels that arms edge-swipe drawer opening (`32px`).
pub const SHELL_SWIPE_EDGE_ZONE_PX: f32 = 32.0;

/// Horizontal displacement threshold in logical pixels required to trigger a swipe open or close (`48px`).
pub const SHELL_SWIPE_TRIGGER_PX: f32 = 48.0;

/// Minimum directional horizontal movement in logical pixels before live drawer drag tracking engages (`10px`).
pub const SHELL_SWIPE_DRAG_START_PX: f32 = 10.0;

/// Vertical displacement threshold in logical pixels that aborts horizontal swipe tracking to preserve scrolling (`16px`).
pub const SHELL_SWIPE_VERTICAL_LOCK_PX: f32 = 16.0;

/// Accessible label for the interactive top-bar brand and title home button returning to Chat.
pub const SHELL_BTN_HOME_CHAT: &str = "Back to Chat";

/// Square logical dimension in pixels for the top-bar and drawer Euv brand logo badge (`28px` inside the `32px` topbar home button).
pub const SHELL_BRAND_BADGE_SIZE_PX: f32 = 28.0;

/// Compact square logical dimension in pixels for the mobile top-bar Euv brand logo badge (`26px`).
pub const SHELL_BRAND_BADGE_COMPACT_PX: f32 = 26.0;

/// Target height in logical pixels for the top-bar interactive brand home button (`32px`, matching `SHELL_ICON_BTN_SIZE_PX`).
pub const SHELL_BRAND_TARGET_H_PX: f32 = 32.0;

/// Minimum horizontal-to-vertical dominance ratio (`|dx| > |dy| * 1.3`) guarding against diagonal scroll hijacking.
pub const SHELL_SWIPE_DIR_RATIO: f32 = 1.3;

/// Immediate status hint shown inside Voice Call when the user taps Download Voice Models.
pub const SHELL_VCALL_DOWNLOADING_HINT: &str = "Downloading voice models...";

/// Actionable status hint shown inside Voice Call when the user taps Send before speaking or entering a draft.
pub const SHELL_VCALL_FLUSH_IDLE_HINT: &str = "Speak now or type a message in Chat to send";

/// Accessible label for the Mobile/Compact topbar `+` New Chat button.
pub const SHELL_BTN_NEW_CHAT: &str = "New Chat";

/// Title displayed in the `+` New Chat Target Picker sheet header.
pub const SHELL_PICKER_TITLE: &str = "New Chat Target";

/// Option title creating a new conversation thread executing locally on this device.
pub const SHELL_PICKER_LOCAL_TITLE: &str = "Local Device";

/// Option subtitle explaining local execution inside the New Chat Target Picker.
pub const SHELL_PICKER_LOCAL_SUB: &str = "Run messages & tools on this device";

/// Footer quick-action label opening Peer settings / triggering mobile QR pairing scan.
pub const SHELL_PICKER_PAIR_NEW: &str = "Pair New PC (Scan QR)";

/// Accessible label for closing the New Chat Target Picker popover.
pub const SHELL_PICKER_CLOSE_A11Y: &str = "Close New Chat Target Picker";

/// Accessible label for the New Chat Target Picker dialog surface.
pub const SHELL_PICKER_DIALOG_A11Y: &str = "Select New Chat Execution Target";

/// Accessible label for the 1-click sanitized conversation export header button.
pub const SHELL_BTN_EXPORT: &str = "Export";

/// Modal window title for the Export Conversation sheet.
pub const SHELL_MODAL_EXPORT_TITLE: &str = "Export Conversation";

/// Modal window title for the Attach File picker sheet.
pub const SHELL_MODAL_ATTACH_TITLE: &str = "Attach File";

/// Mobile bottom-sheet Files drawer height ratio relative to viewport height (`72%`).
pub const SHELL_BOTTOM_SHEET_HEIGHT_RATIO: f32 = 0.72;

/// Minimum logical height in pixels for the mobile bottom-sheet Files drawer (`220px`).
pub const SHELL_BOTTOM_SHEET_MIN_H_PX: f32 = 220.0;

/// Minimum top backdrop breathing room in logical pixels above the mobile bottom-sheet Files drawer (`48px`).
pub const SHELL_BOTTOM_SHEET_TOP_MARGIN_PX: f32 = 48.0;

/// Top corner radius in logical pixels for the mobile bottom-sheet Files drawer (`16px`).
pub const SHELL_BOTTOM_SHEET_TOP_RADIUS_PX: f32 = 16.0;

/// Drag handle bar height in logical pixels at the top of the mobile bottom-sheet Files drawer (`20px`).
pub const SHELL_BOTTOM_SHEET_HANDLE_BAR_H_PX: f32 = 20.0;

/// Visual centered drag handle pill width in logical pixels for the mobile bottom-sheet Files drawer (`36px`).
pub const SHELL_BOTTOM_SHEET_HANDLE_W_PX: f32 = 36.0;

/// Visual centered drag handle pill height in logical pixels for the mobile bottom-sheet Files drawer (`4px`).
pub const SHELL_BOTTOM_SHEET_HANDLE_H_PX: f32 = 4.0;

/// Accessible label for the mobile bottom-sheet drag handle bar.
pub const SHELL_BOTTOM_SHEET_HANDLE_A11Y: &str = "Drag handle for Files bottom sheet";

/// Compact mobile icon button edge dimension in logical pixels (`32px`, aligned with `SHELL_ICON_BTN_SIZE_PX` and `euv` `SHELL_TOPBAR_CONTROL_HEIGHT`).
pub const SHELL_MOBILE_TOUCH_TARGET_PX: f32 = 32.0;

/// Viewport logical width threshold below which compact modals switch to a full-width mobile sheet (`640px`).
pub const SHELL_MOBILE_SHEET_BREAKPOINT_PX: f32 = 640.0;

/// Accessible label for the top header overflow actions menu button.
pub const SHELL_BTN_MORE_ACTIONS: &str = "More Actions";

/// Maximum logical width in pixels for the New Chat Target Picker dialog card.
pub(crate) const SHELL_PICKER_MAX_W_PX: f32 = 340.0;

/// Uniform logical row height in pixels for target options inside the New Chat Target Picker.
pub(crate) const SHELL_PICKER_ROW_H_PX: f32 = 46.0;

/// Uniform logical height in pixels for the `Pair New PC (Scan QR)` quick-action button.
pub(crate) const SHELL_PICKER_FOOTER_H_PX: f32 = 32.0;

/// Square logical badge edge size in pixels wrapping each target vector icon in the picker.
pub(crate) const SHELL_PICKER_ICON_BOX_PX: f32 = 28.0;

/// Logical vector icon edge size in pixels drawn inside each target picker icon badge.
pub(crate) const SHELL_PICKER_ICON_PX: f32 = 15.0;

/// Logical diameter in pixels of the paired PC online status dot inside the target picker.
pub(crate) const SHELL_PICKER_DOT_PX: f32 = 6.0;

/// Accessible label for dismissing the sanitized export confirmation banner.
pub(crate) const SHELL_BTN_DISMISS_EXPORT: &str = "Dismiss Export Notice";

/// Preview filename label displayed on the Markdown export code block.
pub(crate) const SHELL_EXPORT_PREVIEW_MD_FILE: &str = "conversation-export.md";

/// Preview filename label displayed on the JSON export code block.
pub(crate) const SHELL_EXPORT_PREVIEW_JSON_FILE: &str = "conversation-export.json";

/// Logical square icon size in pixels for the export confirmation check icon.
pub(crate) const SHELL_EXPORT_ICON_PX: f32 = 14.0;

/// Logical icon size inside `32px` topbar action buttons (`17px`, aligned 1-to-1 with `euv-example`).
pub(crate) const SHELL_TOPBAR_ICON_PX: f32 = 17.0;

/// Logical icon size inside compact `24-30px` icon action buttons (`14px`, aligned with `euv-ui`).
pub(crate) const SHELL_COMPACT_ICON_PX: f32 = 14.0;

/// Z-index layer hosting the root double-back exit confirmation toast pill above modals and fullscreen overlays.
pub(crate) const SHELL_EXIT_TOAST_Z_INDEX: i32 = 1260;

/// Width percentage for compact configuration modals rendered as a mobile full-width sheet (`98%`).
pub(crate) const SHELL_MOBILE_SHEET_WIDTH_PERCENT: f32 = 98.0;

/// Maximum height percentage for compact configuration modals rendered as a mobile full-width sheet (`94%`).
pub(crate) const SHELL_MOBILE_SHEET_MAX_H_PERCENT: f32 = 94.0;

/// Logical width in pixels for the top header overflow actions popover menu (`232px`).
pub(crate) const SHELL_OVERFLOW_MENU_WIDTH_PX: f32 = 268.0;

/// Compact logical row height in pixels for top header overflow menu items (`34px`).
pub(crate) const SHELL_OVERFLOW_MENU_ITEM_H_PX: f32 = 34.0;

/// Z-index layer hosting the top header overflow actions popover above workspace chrome.
pub(crate) const SHELL_OVERFLOW_MENU_Z_INDEX: i32 = 940;

/// Accessibility label for the top header overflow actions popover container.
pub(crate) const SHELL_OVERFLOW_MENU_A11Y: &str = "Header Actions Menu";

/// Overflow menu action label switching the workspace theme to Light mode.
pub(crate) const SHELL_OVERFLOW_THEME_LIGHT: &str = "Light Mode";

/// Overflow menu action label switching the workspace theme to Dark mode.
pub(crate) const SHELL_OVERFLOW_THEME_DARK: &str = "Dark Mode";

var! {
    pub(crate) const SHELL_WORKSPACE_BORDER_PX: f32 = 1.0;
    pub(crate) const SHELL_WORKSPACE_FULL_PERCENT: f32 = 100.0;
}
