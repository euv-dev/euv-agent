use super::*;

/// Mandatory locked core plugin owning Agent Chat, Streaming Markdown, inline GenUI, and core slash commands.
#[derive(Clone, Debug, Getter)]
pub struct CoreChatPlugin {
    /// Immutable validated manifest for `core.chat`.
    pub(crate) manifest: PluginManifest,
}
