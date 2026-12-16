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
}
