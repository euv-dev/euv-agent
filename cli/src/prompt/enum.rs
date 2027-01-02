/// Interactive decision returned by [`InteractiveTerminal::prompt_approval`].
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ApprovalPromptChoice {
    /// Deny the gated tool invocation and keep the workspace untouched.
    #[default]
    Deny,
    /// Approve and execute the gated tool invocation under the active sandbox policy.
    Approve,
    /// Approve with a one-shot unrestricted sandbox bypass strictly for this invocation.
    ApproveBypassSandbox,
    /// Approve and promote the active thread into unattended YOLO mode.
    YoloThread,
    /// Print the full JSON approval payload and re-prompt for a terminal decision.
    InspectJson,
}
