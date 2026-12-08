/// Accessibility label for the inline active Chat Mode Banner container.
pub const CHAT_MODE_BANNER_A11Y: &str = "Active chat execution mode banner";

/// Accessibility label for the collapsible inline Live Swarm Board card inside Chat.
pub const CHAT_MODE_BOARD_A11Y: &str = "Inline live Swarm message board";

/// Compact pill button label toggling the inline Swarm Board card.
pub const CHAT_MODE_BTN_BOARD: &str = "Board";

/// Compact pill button label stopping active Swarm, Goal, or Loop mode.
pub const CHAT_MODE_BTN_STOP: &str = "Stop";

/// Compact pill button label exiting read-only Plan mode.
pub const CHAT_MODE_BTN_EXIT_PLAN: &str = "Exit Plan";

/// Accessibility label for the Swarm Board toggle pill button.
pub const CHAT_MODE_A11Y_TOGGLE_BOARD: &str = "Toggle inline Swarm Board visibility";

/// Accessibility label for the Stop active mode pill button.
pub const CHAT_MODE_A11Y_STOP: &str = "Stop active chat execution mode";

/// Accessibility label for the Exit Plan mode pill button.
pub const CHAT_MODE_A11Y_EXIT_PLAN: &str = "Exit read-only Plan mode";

/// Empty roster placeholder caption inside the inline Live Swarm Board.
pub const CHAT_MODE_BOARD_EMPTY_WORKERS: &str =
    "No workers spawned yet — Coordinator will delegate tasks here.";

/// Empty message log placeholder caption inside the inline Live Swarm Board.
pub const CHAT_MODE_BOARD_EMPTY_MESSAGES: &str = "No board messages posted yet.";

/// Uniform height in logical pixels for all action buttons inside the Chat Mode Banner.
pub const CHAT_MODE_ACTION_BTN_HEIGHT_PX: f32 = 28.0;

/// Uniform height in logical pixels for the semantic mode pill badge inside the Chat Mode Banner.
pub const CHAT_MODE_BADGE_HEIGHT_PX: f32 = 22.0;

/// Uniform height in logical pixels for worker roster status badges inside the inline Swarm Board.
pub const CHAT_MODE_WORKER_PILL_HEIGHT_PX: f32 = 24.0;

/// Maximum scrollable height in logical pixels for the inline Swarm Board message log.
pub const CHAT_MODE_BOARD_MAX_HEIGHT_PX: f32 = 200.0;

/// Read-only suffix appended to the Plan mode pill badge.
pub(crate) const CHAT_MODE_PLAN_READ_ONLY_BADGE: &str = "Plan · Read-Only";

/// Subtle surface tint alpha for the active Chat Mode Banner strip.
pub(crate) const CHAT_MODE_STRIP_TINT_ALPHA: u8 = 18;

/// Subtle accent fill alpha for semantic mode badges and active toggle buttons.
pub(crate) const CHAT_MODE_BADGE_TINT_ALPHA: u8 = 36;

/// Subtle hover tint alpha for banner pill action buttons.
pub(crate) const CHAT_MODE_BTN_HOVER_ALPHA: u8 = 28;

/// Subtle surface tint alpha for individual Swarm Board post cards.
pub(crate) const CHAT_MODE_POST_BG_ALPHA: u8 = 14;

/// Status dot diameter in logical pixels for worker roster pills.
pub(crate) const CHAT_MODE_DOT_PX: f32 = 6.0;

/// Plural noun suffix for worker counts in the inline Swarm Board header.
pub(crate) const CHAT_MODE_WORKERS_SUFFIX: &str = "workers";

/// Singular noun suffix for a single worker in the inline Swarm Board header.
pub(crate) const CHAT_MODE_WORKER_SINGULAR: &str = "worker";
