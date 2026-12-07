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

pub(crate) const SWARM_TAB_PROFILES: &str = "Profiles";

pub(crate) const SWARM_TAB_ROSTER: &str = "Roster & Kanban";

pub(crate) const SWARM_TAB_BOARD: &str = "Collaboration Board";

pub(crate) const SWARM_SEC_PROFILES_TITLE: &str = "Sub-Agent Profiles";

pub(crate) const SWARM_SEC_PROFILES_SUB: &str =
    "Configure reusable sub-agents or insert a 1-click starter template (zero built-in defaults)";

pub(crate) const SWARM_SEC_NEW_PROFILE_TITLE: &str = "Create / Update Sub-Agent Profile";

pub(crate) const SWARM_SEC_NEW_PROFILE_SUB: &str = "Define role, model override, workspace isolation, read-only guardrail, and custom instructions";

pub(crate) const SWARM_BTN_TPL_RESEARCHER: &str = "+ Researcher";

pub(crate) const SWARM_BTN_TPL_CODER: &str = "+ Coder";

pub(crate) const SWARM_BTN_TPL_REVIEWER: &str = "+ Reviewer";

pub(crate) const SWARM_BTN_TPL_VERIFIER: &str = "+ Verifier";

pub(crate) const SWARM_FIELD_PROF_NAME: &str = "Sub-Agent Name";

pub(crate) const SWARM_PLACEHOLDER_PROF_NAME: &str = "architect (lowercase, <=24 chars)";

pub(crate) const SWARM_FIELD_PROF_ROLE: &str = "Role";

pub(crate) const SWARM_PLACEHOLDER_PROF_ROLE: &str = "Architect / Researcher / Coder / Reviewer";

pub(crate) const SWARM_FIELD_PROF_MODEL: &str = "Model Profile ID (Optional)";

pub(crate) const SWARM_PLACEHOLDER_PROF_MODEL: &str = "Leave empty to inherit active model";

pub(crate) const SWARM_FIELD_PROF_PROMPT: &str = "Custom System Prompt";

pub(crate) const SWARM_PLACEHOLDER_PROF_PROMPT: &str =
    "Define ownership, constraints, and @mention handoff rules...";

pub(crate) const SWARM_ROW_READONLY_LABEL: &str = "Read-Only Guardrail";

pub(crate) const SWARM_ROW_READONLY_DESC: &str =
    "Enforce PlanReadOnly permission mode (blocks file writes and mutating shell commands)";

pub(crate) const SWARM_BTN_SAVE_PROFILE: &str = "Save Profile";

pub(crate) const SWARM_BTN_SPAWN_SHORT: &str = "Spawn";

pub(crate) const SWARM_BTN_DELETE_SHORT: &str = "Delete";

pub(crate) const SWARM_BTN_CANCEL_SHORT: &str = "Cancel";

pub(crate) const SWARM_BTN_REFRESH_SHORT: &str = "Refresh";

pub(crate) const SWARM_PROFILES_EMPTY_TITLE: &str = "No Sub-Agent Profiles Configured";

pub(crate) const SWARM_PROFILES_EMPTY_DESC: &str = "Use a 1-click starter template above or save a custom profile below to enable multi-agent collaboration.";

pub(crate) const SWARM_BADGE_READ_ONLY: &str = "Read-Only";

pub(crate) const SWARM_BADGE_READ_WRITE: &str = "Read-Write";

pub(crate) const SWARM_LABEL_INHERIT_MODEL: &str = "Inherit Active Model";

pub(crate) const SWARM_SEC_COLLAB_TITLE: &str = "Multi-Agent Collaboration";

pub(crate) const SWARM_SEC_COLLAB_SUB: &str =
    "Dispatch a shared goal to multiple sub-agents with automatic @mention coordination";

pub(crate) const SWARM_FIELD_COLLAB_TARGETS: &str = "Target Sub-Agents (Comma-Separated)";

pub(crate) const SWARM_PLACEHOLDER_COLLAB_TARGETS: &str =
    "researcher,coder,reviewer (empty = all enabled profiles)";

pub(crate) const SWARM_FIELD_COLLAB_GOAL: &str = "Collaboration Goal";

pub(crate) const SWARM_PLACEHOLDER_COLLAB_GOAL: &str =
    "Inspect module boundaries, implement changes, and review diff...";

pub(crate) const SWARM_BTN_COLLABORATE: &str = "Collaborate";

pub(crate) const SWARM_SEC_TASKS_TITLE: &str = "Async Sub-Agent Tasks";

pub(crate) const SWARM_SEC_TASKS_SUB: &str =
    "Live background sub-agent queue powered by tokio RwLock, Semaphore, and reactive Notify";

pub(crate) const SWARM_TASKS_EMPTY_TITLE: &str = "No Async Sub-Agent Tasks Yet";

pub(crate) const SWARM_TASKS_EMPTY_DESC: &str =
    "Spawn a sub-agent or run a collaboration goal above to track live async execution here.";

pub(crate) const SWARM_ERR_PROFILE_NAME_REQUIRED: &str = "Sub-agent name cannot be empty.";

pub(crate) const SWARM_ERR_COLLAB_GOAL_REQUIRED: &str = "Collaboration goal cannot be empty.";

pub(crate) const SWARM_ERR_NO_COLLAB_TARGETS: &str =
    "Specify at least one target sub-agent or create an enabled profile first.";

pub(crate) const SWARM_DEFAULT_SPAWN_BRIEF: &str =
    "Ready for @mention collaboration on the shared board.";

pub(crate) const SWARM_DEFAULT_ROLE_LABEL: &str = "Specialist";

pub(crate) const SWARM_ALL_BADGE_LABEL: &str = "@all";

pub(crate) const SWARM_TAB_SEG_WIDTH_PX: f32 = 420.0;
