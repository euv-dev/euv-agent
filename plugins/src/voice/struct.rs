use super::*;

/// Optional first-party plugin owning built-in offline TTS/STT models, slash commands, and voice tools.
#[derive(Clone)]
pub struct VoicePlugin {
    /// Immutable validated manifest for `builtin.voice`.
    pub(crate) manifest: PluginManifest,
    /// Shared thread-safe voice runtime engine handle.
    pub(crate) engine: VoiceEngineHandle,
}
