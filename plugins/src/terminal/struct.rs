use super::*;

/// Optional first-party plugin owning the command execution console, permission-gated runner, and logs.
#[derive(Clone, Debug, Getter)]
pub struct TerminalPlugin {
    /// Immutable validated manifest for `builtin.terminal`.
    pub(crate) manifest: PluginManifest,
}
