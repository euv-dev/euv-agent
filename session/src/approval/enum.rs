use super::*;

/// Structured resolution outcome returned by [`ApprovalCoordinator::resolve_approval`].
#[derive(Clone, Debug, PartialEq)]
pub enum ApprovalResolutionOutcome {
    /// No pending approval matched the supplied approval identifier.
    NotFound,
    /// Approval was explicitly denied by the user; any associated pending gate was cleared.
    Denied {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Denied approval identifier.
        approval_id: String,
        /// Human-readable denial reason.
        reason: String,
    },
    /// Approval executed cleanly, but sibling pending approvals remain on the same suspended turn.
    StillWaiting {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Count of unresolved sibling approvals still awaiting confirmation.
        remaining: usize,
    },
    /// All pending approvals for the suspended turn have resolved; caller should immediately resume the LLM turn with `convo`.
    ReadyToResume {
        /// Owning conversation thread identifier.
        thread_id: String,
        /// Updated protocol conversation history containing all resolved tool results aligned to the assistant step.
        convo: Vec<LlmChatMessage>,
    },
}
