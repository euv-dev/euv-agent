use super::*;

/// Stateful cross-platform terminal renderer supporting ANSI styling, streaming deltas, NDJSON events, categorized model tables, and Unicode half-block ASCII QR codes.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct TerminalRenderer {
    /// Active output mode (`Human`, `Json`, or `StreamJson`).
    #[get(type(copy))]
    pub(crate) format: CliOutputFormat,
    /// `true` when ANSI escape styling is permitted on output streams.
    #[get(type(copy))]
    pub(crate) color_enabled: bool,
    /// `true` when non-essential status headers and footers are suppressed.
    #[get(type(copy))]
    pub(crate) quiet: bool,
    /// `true` when extended reasoning text and coordination telemetry are printed.
    #[get(type(copy))]
    pub(crate) verbose: bool,
    /// Tracks whether incremental `TextDelta` chunks were written without a terminating newline.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) streamed_text_active: bool,
    /// Tracks whether the dim reasoning indicator has already been emitted for the current turn.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) reasoning_header_printed: bool,
    /// Ordered live sub-agent status rows `(agent_id, agent_name, status)` for tree rendering.
    #[new(skip)]
    pub(crate) active_subagents: Vec<(String, String, String)>,
}
