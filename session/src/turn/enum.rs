use super::*;

/// Terminal disposition classified after an active LLM turn finishes polling.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnCompletionKind {
    /// Turn completed cleanly with final assistant output.
    #[default]
    Finished,
    /// Turn paused awaiting one or more interactive user permission approvals.
    AwaitingApproval,
    /// Turn terminated with an error and may hold a reusable retry checkpoint.
    Failed,
    /// Turn was cooperatively cancelled by the user.
    Cancelled,
}
