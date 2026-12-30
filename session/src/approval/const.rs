/// Default denial reason recorded when a user rejects a pending tool approval.
pub(crate) const MSG_APPROVAL_DENIED_BY_USER: &str = "Permission approval denied by user";

/// Fallback error message when a tool approval was cancelled before execution.
pub(crate) const MSG_APPROVAL_CANCELLED_BEFORE_EXEC: &str =
    "Pending tool call was cancelled before execution";

/// Machine-readable error code emitted when approval execution fails locally or remotely.
pub(crate) const ERR_CODE_APPROVAL_EXEC_FAILED: &str = "execution_failed";
