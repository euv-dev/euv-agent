/// Page title for the Antigravity Swarm Control Center.
pub const SWARM_PAGE_TITLE: &str = "Antigravity Swarm";

/// Page subtitle describing multi-agent coordination, isolated worktrees, and shared board.
pub const SWARM_PAGE_SUBTITLE: &str = "Coordinate parallel workers with inherit, share, or branch workspace isolation, @mention revival, and live Kanban tracking";

/// Page eyebrow text.
pub const SWARM_PAGE_EYEBROW: &str = "AGY SWARM ORCHESTRATION";

/// Page header badge label.
pub const SWARM_PAGE_BADGE: &str = "Swarm Mode";

/// Section title for spawning new swarm workers.
pub const SWARM_SEC_SPAWN_TITLE: &str = "Spawn Swarm Workers";

/// Section subtitle for spawning workers.
pub const SWARM_SEC_SPAWN_SUB: &str =
    "Create single workers or sharded task groups with workspace isolation and model-guard pinning";

/// Input field label for base worker roster name.
pub const SWARM_FIELD_NAME: &str = "Worker Base Name";

/// Placeholder for worker base name input.
pub const SWARM_PLACEHOLDER_NAME: &str = "coder (lowercase, <=24 chars)";

/// Input field label for worker assignment brief.
pub const SWARM_FIELD_BRIEF: &str = "Assignment Brief";

/// Placeholder for worker assignment brief input.
pub const SWARM_PLACEHOLDER_BRIEF: &str = "Describe ownership and completion criteria...";

/// Input field label for optional sharded task list.
pub const SWARM_FIELD_TASKS: &str = "Sharded Tasks (Comma-Separated Optional)";

/// Placeholder for sharded tasks input.
pub const SWARM_PLACEHOLDER_TASKS: &str = "protocol,runtime,ui";

/// Setting row label for workspace isolation mode selector.
pub const SWARM_ROW_WS_LABEL: &str = "Workspace Isolation";

/// Setting row helper copy for workspace isolation selector.
pub const SWARM_ROW_WS_DESC: &str =
    "inherit shares working copy; share/branch create isolated git worktrees";

/// Primary button label spawning worker(s).
pub const SWARM_BTN_SPAWN: &str = "Spawn Worker";

/// Section title for live Kanban board view.
pub const SWARM_SEC_KANBAN_TITLE: &str = "Worker Lifecycle Board";

/// Section subtitle for Kanban lanes.
pub const SWARM_SEC_KANBAN_SUB: &str =
    "Real-time lanes across Working, Waiting, Stopped, and Killed states";

/// Section title for shared public message board.
pub const SWARM_SEC_BOARD_TITLE: &str = "Shared Message Board";

/// Section subtitle for message board.
pub const SWARM_SEC_BOARD_SUB: &str =
    "Public @mention and @all coordination channel reviving Stopped workers automatically";

/// Placeholder for board post input.
pub const SWARM_POST_PLACEHOLDER: &str = "@coder-1 report progress or @all sync before merge";

/// Primary button label posting a board message.
pub const SWARM_BTN_POST: &str = "Post to Board";

/// Empty board message heading.
pub const SWARM_BOARD_EMPTY_TITLE: &str = "No Swarm Board Posts Yet";

/// Empty board guidance caption.
pub const SWARM_BOARD_EMPTY_DESC: &str = "Spawn a worker above or run `/swarm add coder --workspace share --brief ...` to start coordinating.";

pub(crate) const SWARM_ALL_BADGE_LABEL: &str = "@all";

/// Minimum flex-basis width in logical pixels for paired Swarm form fields before wrapping to one column.
pub(crate) const SWARM_PAIR_FIELD_MIN_PX: f32 = 160.0;

/// Minimum flex-basis width in logical pixels for the wider secondary field in asymmetric Swarm form pairs.
pub(crate) const SWARM_WIDE_FIELD_MIN_PX: f32 = 200.0;

/// Minimum flex-basis width in logical pixels for paired segmented workspace controls to avoid cramped labels.
pub(crate) const SWARM_SEG_FIELD_MIN_PX: f32 = 220.0;

/// Relative flex-grow weight assigned to the wider secondary field in asymmetric Swarm form pairs.
pub(crate) const SWARM_WIDE_FIELD_GROW: f32 = 1.6;
