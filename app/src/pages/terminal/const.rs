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

/// Approval tier label for always confirming actions.
pub(crate) const TERM_TIER_ASK: &str = "Ask";

/// Approval tier label for auto-approving safe workspace actions.
pub(crate) const TERM_TIER_AUTO: &str = "Auto";

/// Approval tier label for autonomous unrestricted execution.
pub(crate) const TERM_TIER_YOLO: &str = "YOLO";

/// Orthogonal workflow posture toggle label for read-only planning mode.
pub(crate) const TERM_PLAN_READONLY_LABEL: &str = "Plan (Read-Only)";

/// Accessibility label for toggling read-only plan posture.
pub(crate) const TERM_PLAN_READONLY_A11Y: &str = "Toggle Plan Read-Only mode";

/// Filter pill label displaying all log severity levels.
pub(crate) const TERM_FILTER_ALL: &str = "All";

/// Filter pill label displaying Info entries.
pub(crate) const TERM_FILTER_INFO: &str = "Info";

/// Filter pill label displaying Warn entries.
pub(crate) const TERM_FILTER_WARN: &str = "Warn";

/// Filter pill label displaying Error entries.
pub(crate) const TERM_FILTER_ERROR: &str = "Error";

/// Placeholder text for the log stream substring search input.
pub(crate) const TERM_SEARCH_PLACEHOLDER: &str = "Filter logs...";

/// Button label collapsing all currently expanded log entries.
pub(crate) const TERM_BTN_COLLAPSE_ALL: &str = "Collapse All";

/// Action button label copying an expanded log entry to the clipboard.
pub(crate) const TERM_BTN_COPY: &str = "Copy";

/// Action button feedback label immediately after copying a log entry.
pub(crate) const TERM_BTN_COPIED: &str = "Copied";

/// Accessibility label prefix for expanding a collapsed log entry.
pub(crate) const TERM_ROW_A11Y_EXPAND: &str = "Expand log entry";

/// Accessibility label prefix for collapsing an expanded log entry.
pub(crate) const TERM_ROW_A11Y_COLLAPSE: &str = "Collapse log entry";

/// Accessibility label for copying a log entry payload.
pub(crate) const TERM_COPY_A11Y: &str = "Copy full log entry to clipboard";

/// Empty state message shown when no log entries exist yet.
pub(crate) const TERM_EMPTY_NO_LOGS: &str =
    "No execution logs yet. Run a command above — click any entry to expand full output.";

/// Empty state message shown when filters exclude all log entries.
pub(crate) const TERM_EMPTY_FILTERED: &str =
    "No log entries match the active level or search filter.";

/// Suffix for singular entry count summary.
pub(crate) const TERM_COUNT_SINGULAR: &str = "entry";

/// Suffix for plural entry count summary.
pub(crate) const TERM_COUNT_PLURAL: &str = "entries";

/// Fallback source tag shown when a log entry omits its source field.
pub(crate) const TERM_FALLBACK_SOURCE: &str = "runtime";

/// Fixed width for the Local/Remote target segmented switcher.
pub(crate) const TERM_TARGET_SEG_WIDTH: f32 = 176.0;

/// Fixed width for the 3-tier Ask/Auto/YOLO approval segmented switcher.
pub(crate) const TERM_APPROVAL_SEG_WIDTH: f32 = 216.0;

/// Disclosure chevron icon size inside each log row.
pub(crate) const TERM_CHEVRON_PX: f32 = 12.0;

/// Height of the clickable single-line log header row.
pub(crate) const TERM_LOG_ROW_HEIGHT: f32 = 32.0;

/// Compact pill button height for filter chips and row copy actions.
pub(crate) const TERM_PILL_HEIGHT: f32 = 28.0;

/// Status dot diameter inside the orthogonal Plan (Read-Only) toggle pill.
pub(crate) const TERM_PLAN_DOT_PX: f32 = 7.0;

/// Maximum number of most-recent matching log rows materialized in the scroll list.
pub(crate) const TERM_MAX_RENDERED_LOGS: usize = 250;

/// Template token replaced with the interrupted command line in the terminal recovery banner.
pub(crate) const TERM_RECOVERY_TPL_CMD: &str = "{cmd}";

/// Template token replaced with the restored command count in the terminal recovery banner.
pub(crate) const TERM_RECOVERY_TPL_COUNT: &str = "{count}";

/// Template token replaced with the restored working directory in the terminal recovery banner.
pub(crate) const TERM_RECOVERY_TPL_CWD: &str = "{cwd}";

/// Accessibility label for the cold-start terminal session recovery banner.
pub(crate) const TERM_RECOVERY_BANNER_A11Y: &str = "Restored terminal session recovery banner";
