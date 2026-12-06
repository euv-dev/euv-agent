use super::*;

/// Immutable audit record capturing every evaluated permission check across local and remote devices.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct PermissionAuditEntry {
    /// Monotonic audit entry identifier.
    #[get(type(copy))]
    pub(crate) id: u64,
    /// Formatted timestamp string.
    pub(crate) timestamp: String,
    /// Active permission mode at evaluation time.
    #[get(type(copy))]
    pub(crate) mode: PermissionMode,
    /// Evaluated operation category.
    #[get(type(copy))]
    pub(crate) category: OperationCategory,
    /// Target path, repository URL, or shell command string.
    pub(crate) target: String,
    /// Human-readable decision rationale.
    pub(crate) summary: String,
    /// Resulting permission verdict.
    #[get(type(copy))]
    pub(crate) verdict: PermissionVerdict,
    /// Originating device identifier (local or peer).
    #[new(skip)]
    pub(crate) origin_device: String,
}

/// Pending interactive approval item awaiting user confirmation or YOLO promotion.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct PendingApproval {
    /// Stable approval identifier used by UI gates and remote peers.
    pub(crate) id: String,
    /// Category of the gated operation.
    #[get(type(copy))]
    pub(crate) category: OperationCategory,
    /// Command string, target file path, or repository URL awaiting confirmation.
    pub(crate) command_or_path: String,
    /// Concise explanation of why confirmation is required.
    pub(crate) reason: String,
    /// Originating device identifier requesting execution.
    pub(crate) origin_device: String,
    /// Creation timestamp string.
    pub(crate) timestamp: String,
}

/// Stateful permission policy evaluator supporting YOLO bypass, allow/deny rules, approvals, and auditing.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct PermissionPolicy {
    /// Active execution approval posture.
    #[get(type(copy))]
    pub(crate) mode: PermissionMode,
    /// Explicit indicator that YOLO mode has been consciously activated.
    #[get(type(copy))]
    pub(crate) yolo_confirmed: bool,
    /// Substring patterns explicitly pre-approved across sessions.
    pub(crate) allow_patterns: Vec<String>,
    /// Substring patterns explicitly denied regardless of non-override modes.
    pub(crate) deny_patterns: Vec<String>,
    /// Operations currently paused awaiting user confirmation.
    pub(crate) pending: Vec<PendingApproval>,
    /// Bounded audit log of recent permission decisions.
    pub(crate) audit_log: Vec<PermissionAuditEntry>,
    /// Monotonic counter generating audit and approval identifiers.
    #[get(type(copy))]
    pub(crate) next_seq: u64,
}
