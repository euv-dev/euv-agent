use super::*;

/// Headless coordinator tracking suspended tool-approval turns and per-thread pre-YOLO sandbox policies.
#[derive(Clone, Debug, Default)]
pub struct ApprovalCoordinator {
    /// Suspended multi-tool LLM turns keyed by owning conversation thread ID.
    pub(crate) pending_resumes: BTreeMap<String, PendingToolResumeState>,
    /// Pre-YOLO sandbox policies preserved per thread so exiting YOLO restores exact confinement.
    pub(crate) pre_yolo_sandbox_modes: BTreeMap<String, SandboxPolicy>,
}
