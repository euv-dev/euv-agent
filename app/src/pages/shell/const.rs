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

/// Standard square icon button edge dimension in logical pixels (`28px`).
pub const SHELL_ICON_BTN_SIZE_PX: f32 = 28.0;

/// Compact square icon button edge dimension inside pane headers (`24px`).
pub const SHELL_ICON_BTN_SM_PX: f32 = 24.0;

/// Maximum logical width of compact configuration modals (`640px`).
pub const SHELL_CONFIG_MODAL_MAX_WIDTH_PX: f32 = 640.0;

/// Tablet and mobile slide-over drawer heading for Conversation History.
pub const SHELL_DRAWER_HISTORY_TITLE: &str = "Conversation History";

/// Mobile slide-over drawer heading for the VS Code Explorer directory tree.
pub const SHELL_DRAWER_FILES_TITLE: &str = "Files Explorer";

/// Settings modal window title.
pub const SHELL_MODAL_SETTINGS_TITLE: &str = "Peer Interop & Settings";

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

/// Width in logical pixels of the interactive edge drag-grabber strip inside slide-over drawers.
pub const SHELL_DRAWER_GRABBER_WIDTH_PX: f32 = 16.0;

/// Visual pill width in logical pixels for the drawer edge drag indicator.
pub const SHELL_DRAWER_GRABBER_PILL_W_PX: f32 = 4.0;

/// Visual pill height in logical pixels for the drawer edge drag indicator.
pub const SHELL_DRAWER_GRABBER_PILL_H_PX: f32 = 44.0;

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

/// Square logical dimension in pixels for the top-bar and drawer Euv brand logo badge (`24px`).
pub const SHELL_BRAND_BADGE_SIZE_PX: f32 = 24.0;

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

/// Maximum logical width in pixels for the New Chat Target Picker dialog card.
pub(crate) const SHELL_PICKER_MAX_W_PX: f32 = 340.0;

/// Uniform logical row height in pixels for target options inside the New Chat Target Picker.
pub(crate) const SHELL_PICKER_ROW_H_PX: f32 = 52.0;

/// Uniform logical height in pixels for the `Pair New PC (Scan QR)` quick-action button.
pub(crate) const SHELL_PICKER_FOOTER_H_PX: f32 = 36.0;

/// Square logical badge edge size in pixels wrapping each target vector icon in the picker.
pub(crate) const SHELL_PICKER_ICON_BOX_PX: f32 = 28.0;

/// Logical vector icon edge size in pixels drawn inside each target picker icon badge.
pub(crate) const SHELL_PICKER_ICON_PX: f32 = 15.0;

/// Logical diameter in pixels of the paired PC online status dot inside the target picker.
pub(crate) const SHELL_PICKER_DOT_PX: f32 = 6.0;

/// Accessible label for dismissing the sanitized export confirmation banner.
pub(crate) const SHELL_BTN_DISMISS_EXPORT: &str = "Dismiss Export Notice";

/// Logical square icon size in pixels for the export confirmation check icon.
pub(crate) const SHELL_EXPORT_ICON_PX: f32 = 14.0;
