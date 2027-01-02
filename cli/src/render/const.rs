/// Environment variable disabling ANSI terminal color output when present.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENV_NO_COLOR: &str = "NO_COLOR";

/// ANSI reset sequence.
pub(crate) const ANSI_RESET: &str = "\x1b[0m";

/// ANSI bold sequence.
pub(crate) const ANSI_BOLD: &str = "\x1b[1m";

/// ANSI dim sequence.
pub(crate) const ANSI_DIM: &str = "\x1b[2m";

/// ANSI cyan sequence.
pub(crate) const ANSI_CYAN: &str = "\x1b[36m";

/// ANSI green sequence.
pub(crate) const ANSI_GREEN: &str = "\x1b[32m";

/// ANSI yellow sequence.
pub(crate) const ANSI_YELLOW: &str = "\x1b[33m";

/// ANSI red sequence.
pub(crate) const ANSI_RED: &str = "\x1b[31m";

/// Dim reasoning indicator emitted once when model thinking deltas arrive.
pub(crate) const LABEL_THINKING_INDICATOR: &str = "[thinking...]";

/// Ephemeral local-model forwarding badge text.
pub(crate) const LABEL_EPHEMERAL_FORWARD_BADGE: &str = "Local -> Remote · ephemeral lease active";

/// Section heading for local model profiles in categorized tables.
pub(crate) const HEADING_LOCAL_MODELS: &str = "Local Models";

/// Section heading prefix for remote model profiles in categorized tables.
pub(crate) const HEADING_REMOTE_MODELS: &str = "Remote Models";

/// Placeholder label when no remote peer is connected.
pub(crate) const LABEL_DISCONNECTED: &str = "disconnected";

/// Placeholder label when a model section has no configured entries.
pub(crate) const LABEL_NONE_CONFIGURED: &str = "(none)";

/// Status label for a running sub-agent entry.
pub(crate) const LABEL_SUBAGENT_RUNNING: &str = "running";

/// Status label for a completed sub-agent entry.
pub(crate) const LABEL_SUBAGENT_COMPLETED: &str = "completed";

/// Status label for a failed sub-agent entry.
pub(crate) const LABEL_SUBAGENT_FAILED: &str = "failed";

/// Tree branch prefix for non-final sub-agent rows.
pub(crate) const TREE_BRANCH_MID: &str = "├─";

/// Tree branch prefix for final sub-agent rows.
pub(crate) const TREE_BRANCH_LAST: &str = "└─";

/// Short success badge for completed tool calls.
pub(crate) const LABEL_CALL_OK: &str = "ok";

/// Short failure badge for failed tool calls.
pub(crate) const LABEL_CALL_ERR: &str = "err";

/// Short approval badge for gated tool calls.
pub(crate) const LABEL_CALL_APPROVAL: &str = "approval";

/// Short cancelled badge for cancelled tool calls.
pub(crate) const LABEL_CALL_CANCELLED: &str = "cancelled";

/// Short running badge for active tool calls.
pub(crate) const LABEL_CALL_RUNNING: &str = "running";

/// Label indicating an API key reference is configured.
pub(crate) const LABEL_KEY_SET: &str = "set";

/// Label indicating no API key is configured.
pub(crate) const LABEL_KEY_NONE: &str = "none";

/// Label for local model origin.
pub(crate) const LABEL_ORIGIN_LOCAL: &str = "local";

/// Label for remote model origin.
pub(crate) const LABEL_ORIGIN_REMOTE: &str = "remote";

/// Label for approved decision output.
pub(crate) const LABEL_DECISION_APPROVED: &str = "approved";

/// Label for denied decision output.
pub(crate) const LABEL_DECISION_DENIED: &str = "denied";

/// Label appended when a failed turn is resumable via `/retry`.
pub(crate) const LABEL_RESUMABLE_HINT: &str = "(resumable via /retry)";

/// Label emitted when a turn is cancelled.
pub(crate) const LABEL_TURN_CANCELLED: &str = "[cancelled]";

/// Label emitted when a local peer bridge host is stopped.
pub(crate) const LABEL_HOST_STOPPED: &str = "stopped";

/// Diagnostic prefix when JSON serialization fails during rendering.
pub(crate) const ERR_RENDER_JSON_FAILED: &str = "failed to serialize JSON output";

/// Diagnostic prefix when writing rendered output to a stream fails.
pub(crate) const ERR_RENDER_WRITE_FAILED: &str = "failed to write terminal output";
