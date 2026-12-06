/// Header widget view identifier contributed by `core.permissions`.
pub const VIEW_ID_CORE_PERMISSIONS_HEADER: &str = "core.permissions.header";

pub(crate) const CORE_PERMISSIONS_NAME: &str = "Permissions & HITL";

pub(crate) const CORE_PERMISSIONS_DESC: &str = "HITL approval gates and 5-tier execution permission security policy including Plan and YOLO modes.";

pub(crate) const CORE_PERMISSIONS_ICON: &str = "shield";

pub(crate) const CORE_PERMISSIONS_HEADER_TITLE: &str = "Permission Mode";

pub(crate) const CMD_YOLO: &str = "/yolo";

pub(crate) const CMD_YOLO_USAGE: &str = "/yolo";

pub(crate) const CMD_YOLO_DESC: &str = "Toggle unattended YOLO execution mode with audit logging.";

pub(crate) const CMD_MODE: &str = "/mode";

pub(crate) const CMD_MODE_USAGE: &str = "/mode <ask|plan|edits|auto|yolo>";

pub(crate) const CMD_MODE_DESC: &str = "Inspect or switch the active 5-tier permission mode.";

pub(crate) const CMD_PLAN: &str = "/plan";

pub(crate) const CMD_PLAN_USAGE: &str = "/plan";

pub(crate) const CMD_PLAN_DESC: &str = "Switch to strict read-only Plan mode.";

pub(crate) const CMD_ASK: &str = "/ask";

pub(crate) const CMD_ASK_USAGE: &str = "/ask";

pub(crate) const CMD_ASK_DESC: &str = "Require explicit HITL approval before mutating actions.";

pub(crate) const CMD_AUTO: &str = "/auto";

pub(crate) const CMD_AUTO_USAGE: &str = "/auto";

pub(crate) const CMD_AUTO_DESC: &str = "Auto-approve safe workspace reads and scoped edits.";

pub(crate) const CMD_PERMISSIONS: &str = "/permissions";

pub(crate) const CMD_PERMISSIONS_USAGE: &str = "/permissions";

pub(crate) const CMD_PERMISSIONS_DESC: &str =
    "Display active permission posture and security tiers.";

pub(crate) const ARG_ASK: &str = "ask";

pub(crate) const ARG_ASK_ALWAYS: &str = "ask_always";

pub(crate) const ARG_PLAN: &str = "plan";

pub(crate) const ARG_PLAN_READ_ONLY: &str = "plan_read_only";

pub(crate) const ARG_EDITS: &str = "edits";

pub(crate) const ARG_ACCEPT_EDITS: &str = "accept_edits";

pub(crate) const ARG_AUTO: &str = "auto";

pub(crate) const ARG_AUTO_SAFE: &str = "auto_safe";

pub(crate) const ARG_YOLO: &str = "yolo";

pub(crate) const CALLOUT_PERMISSIONS_TITLE: &str = "Permission Security Policy";

pub(crate) const MUTATING_TOOLS: [&str; 4] =
    ["write_file", "run_command", "swarm_kill", "memory_forget"];

pub(crate) const DENY_PLAN_MODE_REASON: &str =
    "Mutating tool blocked while core.permissions is in PlanReadOnly mode.";

pub(crate) const ANNOTATE_YOLO_AUDIT: &str = "Approved under YOLO mode with audit logging.";
