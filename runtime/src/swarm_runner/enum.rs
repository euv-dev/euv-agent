use super::*;

/// Step execution outcome returned by a resumable asynchronous sub-agent worker.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SubAgentStepOutcome {
    /// Worker completed its objective with final output text.
    Done(String),
    /// Worker suspended awaiting external human input and must release its concurrency slot immediately.
    WaitingForHuman(String),
    /// Worker terminated with an error diagnostic.
    Failed(String),
}
