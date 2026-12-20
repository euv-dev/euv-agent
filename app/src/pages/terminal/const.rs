/// Page title for the Command Execution and Permission/YOLO Console.
pub const TERM_PAGE_TITLE: &str = "Command & Permission Console";

/// Page subtitle summarizing cross-device command execution and YOLO safety controls.
pub const TERM_PAGE_SUBTITLE: &str = "Run local or remote PC/Mobile commands, switch mainstream agent CLI harnesses, manage YOLO mode, and review audit logs";

/// Page eyebrow text.
pub const TERM_PAGE_EYEBROW: &str = "EXECUTION & PERMISSIONS";

/// Page badge label.
pub const TERM_PAGE_BADGE: &str = "YOLO Ready";

/// Section title for target device and permission posture controls.
pub const TERM_SEC_POLICY_TITLE: &str = "Execution Target & Permission Policy";

/// Section subtitle for target and permission posture.
pub const TERM_SEC_POLICY_SUB: &str = "Execute on Local device or paired Remote Peer with Ask, Auto, or YOLO approval plus orthogonal Plan (Read-Only) mode";

/// Setting row label for Local vs Remote Peer target switcher.
pub const TERM_ROW_TARGET_LABEL: &str = "Execution Target";

/// Setting row helper text for target switcher.
pub const TERM_ROW_TARGET_DESC: &str =
    "Route commands, repo clones, and file edits to Local or paired PC/Mobile peer";

/// Setting row label for permission mode selector.
pub const TERM_ROW_PERM_LABEL: &str = "Approval Policy";

/// Setting row helper text for permission mode selector.
pub const TERM_ROW_PERM_DESC: &str =
    "Same-level approval tiers (Ask / Auto / YOLO) orthogonal to Plan (Read-Only) mode";

/// Section title for interactive shell and harness execution.
pub const TERM_SEC_RUN_TITLE: &str = "Run Command";

/// Section subtitle for command runner.
pub const TERM_SEC_RUN_SUB: &str =
    "Executes directly via native shell or selected mainstream agent harness";

/// Placeholder for shell command input box.
pub const TERM_CMD_PLACEHOLDER: &str =
    "git status --short  (or any command for Local / Remote Peer)";

/// Primary button label executing the entered command.
pub const TERM_BTN_RUN: &str = "Execute";

/// Outline button label running `git status --short`.
pub const TERM_BTN_GIT_STATUS: &str = "git status";

/// Outline button label clearing execution logs.
pub const TERM_BTN_CLEAR_LOGS: &str = "Clear";

/// Quick git status command executed by shortcut button.
pub const TERM_QUICK_GIT_STATUS: &str = "git status --short";

/// Section title for virtualized execution output log stream.
pub const TERM_SEC_LOGS_TITLE: &str = "Execution & Audit Stream";

/// Section subtitle for virtualized logs.
pub const TERM_SEC_LOGS_SUB: &str =
    "Click any entry to inspect complete untruncated output, full metadata, and copy to clipboard";

/// Header title displayed on the terminal log stream.
pub const TERM_LOG_VIEWER_TITLE: &str = "Agent Runtime Console";

/// Fallback source tag shown when a log entry omits its source field.
pub(crate) const TERM_FALLBACK_SOURCE: &str = "runtime";

/// Disclosure chevron icon size inside each log row.
pub(crate) const TERM_CHEVRON_PX: f32 = 12.0;

/// Leading search icon size inside the terminal log filter input.
pub(crate) const TERM_SEARCH_ICON_PX: f32 = 16.0;

/// Height of the clickable single-line log header row.
pub(crate) const TERM_LOG_ROW_HEIGHT: f32 = 32.0;

/// Compact pill button height for filter chips and row copy actions.
pub(crate) const TERM_PILL_HEIGHT: f32 = 28.0;

/// Status dot diameter inside the orthogonal Plan (Read-Only) toggle pill.
pub(crate) const TERM_PLAN_DOT_PX: f32 = 7.0;

/// Maximum number of most-recent matching log rows materialized in the scroll list.
pub(crate) const TERM_MAX_RENDERED_LOGS: usize = 250;
