/// Semantic ANSI terminal foreground tone used by [`TerminalRenderer`].
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TerminalTone {
    /// Unstyled terminal foreground text.
    #[default]
    Neutral,
    /// Bold emphasis for headings and primary identifiers.
    Bold,
    /// Dim secondary text for reasoning indicators and telemetry footers.
    Dim,
    /// Cyan accent for model headers and sub-agent badges.
    Cyan,
    /// Green accent for successful completions and active indicators.
    Green,
    /// Yellow accent for approvals, warnings, and ephemeral leases.
    Yellow,
    /// Red accent for errors and failed executions.
    Red,
}
