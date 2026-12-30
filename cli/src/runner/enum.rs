/// Terminal disposition of a single agent turn execution loop inside [`CliApp`].
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) enum TurnLoopOutcome {
    /// Turn finished cleanly without error or pending approval gates.
    #[default]
    Completed,
    /// Turn terminated with a runtime or upstream provider error.
    Failed,
    /// Turn was interrupted or cooperatively cancelled.
    Cancelled,
    /// Turn paused or ended because an approval gate was denied or blocked in non-interactive mode.
    ApprovalBlocked,
}
