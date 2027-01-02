use super::*;

/// Structured result returned by [`SlashCommandRouter::parse_and_execute`].
#[derive(Clone, Debug, PartialEq)]
pub enum SlashDispatchOutcome {
    /// Input was handled directly as a slash command with emitted session events and optional exit request.
    Handled {
        /// Ordered session events produced by executing the slash command.
        events: Vec<SessionEvent>,
        /// `true` when `/exit` or `/quit` requested ending the interactive frontend loop.
        should_exit: bool,
    },
    /// Input is a plain user prompt (or mode-seeded task prompt) that should be dispatched as an agent turn.
    DispatchPrompt {
        /// Clean user prompt text ready for turn dispatch.
        prompt: String,
    },
}
