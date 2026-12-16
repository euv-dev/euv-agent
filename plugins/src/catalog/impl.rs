use super::*;

/// Static associated API wrappers on `FirstPartyPlugins`.
impl FirstPartyPlugins {
    /// Registers all 18 first-party plugins into `registry`, sharing `scheduler`, `analytics_store`, and the live `voice_engine` handle with the host application.
    ///
    /// # Arguments
    ///
    /// - `&mut PluginRegistry` - Target microkernel plugin registry.
    /// - `AsyncSubAgentScheduler` - Shared asynchronous sub-agent scheduler owned by the host application.
    /// - `AnalyticsStore` - Shared local session usage analytics store owned by the host application.
    /// - `VoiceEngineHandle` - Shared cross-platform open-source voice engine handle owned by the host application.
    pub fn register_all_with_voice(
        registry: &mut PluginRegistry,
        scheduler: AsyncSubAgentScheduler,
        analytics_store: AnalyticsStore,
        voice_engine: VoiceEngineHandle,
    ) {
        register_all_first_party_plugins_with_voice(
            registry,
            scheduler,
            analytics_store,
            voice_engine,
        )
    }

    /// Opens a native OS folder selection dialog on Desktop (macOS `osascript`, Linux `zenity`/`kdialog`, Windows PowerShell `FolderBrowserDialog`), returning `Ok(None)` when cancelled.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Optional starting directory hint for platforms that accept an initial path.
    ///
    /// # Returns
    ///
    /// - `Result<Option<String>, String>` - Selected absolute directory path, `Ok(None)` on cancel, or actionable platform message.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn pick_native_directory_dialog(initial_dir: &Path) -> Result<Option<String>, String> {
        pick_native_directory_dialog(initial_dir)
    }

    /// WebAssembly stub informing callers that native directory pickers are unavailable in browsers.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Ignored initial directory on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<Option<String>, String>` - Actionable unsupported diagnostic.
    #[cfg(target_arch = "wasm32")]
    pub fn pick_native_directory_dialog(initial_dir: &Path) -> Result<Option<String>, String> {
        pick_native_directory_dialog(initial_dir)
    }
}
