use super::*;

/// Static associated API wrappers on `AgentCommand`.
impl AgentCommand {
    /// Builds the full discoverable command catalog displayed in the Command Palette and help view.
    ///
    /// # Returns
    ///
    /// - `Vec<CommandCatalogItem>` - Ordered mainstream slash command descriptors.
    #[must_use]
    pub fn default_catalog() -> Vec<CommandCatalogItem> {
        default_command_catalog()
    }

    /// Parses user input into a typed [`AgentCommand`] supporting mainstream slash commands and `!<cmd>` shell shortcuts.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw composer or CLI input text.
    ///
    /// # Returns
    ///
    /// - `Result<AgentCommand, String>` - Parsed command or actionable syntax error.
    pub fn parse(raw: &str) -> Result<AgentCommand, String> {
        parse_agent_command(raw)
    }

    /// Splits raw composer input into sequential slash-command or plain-prompt items, preserving escapes, quotes, fences, and shell operators.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw composer input text.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Ordered segments to execute inside a single session.
    #[must_use]
    pub fn split_batch(raw: &str) -> Vec<String> {
        split_command_batch(raw)
    }

    /// Unescapes a leading `//`, `\/`, or `\!` prefix into a literal prompt when present.
    ///
    /// # Arguments
    ///
    /// - `&str` - Trimmed input text.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Literal unescaped prompt text, or `None` when not escaped.
    #[must_use]
    pub fn unescape_prefix(trimmed: &str) -> Option<String> {
        unescape_command_prefix(trimmed)
    }

    /// Formats an unknown slash command error including closest matching triggers from built-in and `extra_triggers`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Unrecognized slash command head.
    /// - `&[String]` - Optional plugin-registered slash command triggers.
    ///
    /// # Returns
    ///
    /// - `String` - Actionable error message with optional suggestions.
    #[must_use]
    pub fn format_unknown_error(unknown: &str, extra_triggers: &[String]) -> String {
        format_unknown_command_error(unknown, extra_triggers)
    }

    /// Returns `true` when `command` is safe to execute immediately without cancelling an in-flight LLM turn.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for non-destructive / read-only / session-control slash commands.
    #[must_use]
    pub const fn is_safe_while_busy(&self) -> bool {
        !matches!(
            self,
            Self::Prompt(_)
                | Self::Clear
                | Self::Rollback(_)
                | Self::Compact(_)
                | Self::Retry(_)
                | Self::EditFile { .. }
                | Self::CloneRepo { .. }
                | Self::ExecShell(_)
                | Self::RunWorkflow(_)
                | Self::Git(_)
        )
    }
}
