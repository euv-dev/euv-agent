use super::*;

/// Pure CLI argument parser, help/version formatter, and safe optional field readers on [`CliArgs`].
impl CliArgs {
    /// Parses CLI arguments from any iterator of string-like tokens (excluding `argv[0]`).
    ///
    /// # Arguments
    ///
    /// - `I` - Iterator yielding argument tokens excluding the executable name.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Validated [`CliArgs`] instance or actionable usage diagnostic.
    pub fn parse_from_iter<I, S>(iter: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let tokens: Vec<String> = iter.into_iter().map(Into::into).collect();
        parse_cli_args_vec(tokens)
    }

    /// Renders the complete CLI usage and help manual.
    ///
    /// # Returns
    ///
    /// - `String` - Multi-line CLI help documentation string.
    #[must_use]
    pub fn render_help() -> String {
        CLI_HELP_TEXT.to_string()
    }

    /// Renders the canonical CLI binary name and package version string.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted version banner (`euv-agent-cli <version>`).
    #[must_use]
    pub fn render_version() -> String {
        format!("{CLI_BIN_NAME} {CLI_PKG_VERSION}")
    }

    /// Returns the optional workspace root directory path override.
    ///
    /// # Returns
    ///
    /// - `Option<&Path>` - Configured workspace path slice when specified.
    #[must_use]
    pub fn try_get_workspace(&self) -> Option<&Path> {
        let Self { workspace, .. } = self;
        workspace.as_deref()
    }

    /// Returns the optional model profile identifier override.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Configured model profile identifier slice when specified.
    #[must_use]
    pub fn try_get_model(&self) -> Option<&str> {
        let Self { model, .. } = self;
        model.as_deref()
    }

    /// Returns the optional permission mode override.
    ///
    /// # Returns
    ///
    /// - `Option<PermissionMode>` - Configured permission mode when specified.
    #[must_use]
    pub fn try_get_permission_mode(&self) -> Option<PermissionMode> {
        let Self {
            permission_mode, ..
        } = self;
        *permission_mode
    }

    /// Returns the optional explicit thread identifier selector.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Target thread identifier slice when specified.
    #[must_use]
    pub fn try_get_thread_id(&self) -> Option<&str> {
        let Self { thread_id, .. } = self;
        thread_id.as_deref()
    }

    /// Returns the optional explicit persistent configuration directory override.
    ///
    /// # Returns
    ///
    /// - `Option<&Path>` - Custom config directory path slice when specified.
    #[must_use]
    pub fn try_get_config_dir(&self) -> Option<&Path> {
        let Self { config_dir, .. } = self;
        config_dir.as_deref()
    }
}
