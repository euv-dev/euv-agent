/// Button label approving a single gated operation inside `ApprovalGate`.
pub const BTN_APPROVE_ONCE: &str = "Approve Once";

/// Button label promoting the active session into YOLO mode inside `ApprovalGate`.
pub const BTN_ENABLE_YOLO: &str = "Enable YOLO";

/// Button label denying a gated operation inside `ApprovalGate`.
pub const BTN_DENY_ACTION: &str = "Deny";

/// Stat card title for active swarm workers inside `SwarmSummary`.
pub const SWARM_KPI_ACTIVE: &str = "Working";

/// Stat card title for waiting swarm workers inside `SwarmSummary`.
pub const SWARM_KPI_WAITING: &str = "Waiting";

/// Stat card title for completed/killed swarm workers inside `SwarmSummary`.
pub const SWARM_KPI_DONE: &str = "Finished";

/// Caption for active swarm workers KPI card.
pub const SWARM_KPI_ACTIVE_CAP: &str = "Active turns";

/// Caption for waiting swarm workers KPI card.
pub const SWARM_KPI_WAITING_CAP: &str = "Asleep on board";

/// Caption for finished swarm workers KPI card.
pub const SWARM_KPI_DONE_CAP: &str = "Terminated / landed";

/// Card title shown while a fenced `euv-ui` block is still streaming from an AI model.
pub const STREAMING_UI_CARD_TITLE: &str = "Streaming Dynamic UI Component";

/// Subtitle shown on an `ApprovalGate` card.
pub const GATE_SUBTITLE: &str = "Interactive permission checkpoint";

/// Badge caption shown on `ProgressCard` when complete.
pub const PROGRESS_STATUS_COMPLETE: &str = "Complete";

/// Badge caption shown on `ProgressCard` while running.
pub const PROGRESS_STATUS_RUNNING: &str = "In Progress";

/// Default minimum width for dynamic table columns in logical pixels.
pub const DYN_TABLE_COL_WIDTH: f32 = 140.0;

/// High-visibility warning badge label shown on every `ApprovalGate` card.
pub(crate) const GATE_BADGE_REQUIRED: &str = "Permission Required";

/// Fallback heading when an `ApprovalGate` omits its title text.
pub(crate) const GATE_FALLBACK_TITLE: &str = "Action Requires Approval";

/// Fallback summary when an `ApprovalGate` omits its risk explanation.
pub(crate) const GATE_DEFAULT_RISK_SUMMARY: &str =
    "Review this operation before granting execution permission.";

/// Accessibility label for the sticky pending-approval dock above the composer.
pub(crate) const GATE_DOCK_A11Y: &str = "Pending agent permission approvals";

/// Header title displayed on the sticky pending-approval dock when multiple approvals queue.
pub(crate) const GATE_DOCK_MULTI_SUFFIX: &str = "pending approvals";

/// Caption suffix when additional queued approvals are waiting beyond the visible dock cards.
pub(crate) const GATE_DOCK_MORE_SUFFIX: &str = "more pending";

/// Left warning accent bar width in logical pixels on `ApprovalGate` cards.
pub(crate) const GATE_ACCENT_RAIL_PX: f32 = 3.0;

/// Maximum simultaneous `ApprovalGate` cards materialized inside the sticky composer dock.
pub(crate) const GATE_DOCK_MAX_VISIBLE: usize = 2;
