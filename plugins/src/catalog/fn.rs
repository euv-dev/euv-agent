use super::*;

/// Resolves the `memory.json` persistence path sibling to `config_path`, or falls back to `~/.euv-agent/memory.json`.
///
/// # Arguments
///
/// - `&Path` - Configured `plugins.json` file path from [`PluginRegistry`].
///
/// # Returns
///
/// - `PathBuf` - Isolated or canonical `memory.json` path.
#[must_use]
fn resolve_memory_path_for_registry(config_path: &Path) -> PathBuf {
    if let Some(parent) = config_path.parent()
        && !parent.as_os_str().is_empty()
    {
        return parent.join(MEMORY_STORE_FILE_NAME);
    }
    default_memory_store_path()
}

/// Resolves an isolated [`VoiceEngineHandle`] rooted alongside `config_path`, or falls back to `~/.euv-agent/`.
///
/// # Arguments
///
/// - `&Path` - Configured `plugins.json` file path from [`PluginRegistry`].
///
/// # Returns
///
/// - `VoiceEngineHandle` - Initialized thread-safe voice runtime handle.
#[cfg(test)]
#[must_use]
fn resolve_voice_engine_for_registry(config_path: &Path) -> VoiceEngineHandle {
    if let Some(parent) = config_path.parent()
        && !parent.as_os_str().is_empty()
    {
        let voice_cfg_path: PathBuf = parent.join(VOICE_CONFIG_FILE_NAME);
        let voice_models_dir: PathBuf = parent
            .join(VOICE_MODELS_PARENT_DIR)
            .join(VOICE_MODELS_SUBDIR_NAME);
        let cfg: VoiceConfig = VoiceEngineHandle::load_voice_config(&voice_cfg_path);
        return VoiceEngineHandle::new(cfg, voice_models_dir);
    }
    let cfg: VoiceConfig = VoiceConfig::default().sanitized();
    VoiceEngineHandle::new(cfg, VoiceEngineHandle::default_models_dir())
}

/// Resolves the `analytics.json` persistence path sibling to `config_path`, or falls back to `~/.euv-agent/analytics.json`.
///
/// # Arguments
///
/// - `&Path` - Configured `plugins.json` file path from [`PluginRegistry`].
///
/// # Returns
///
/// - `PathBuf` - Isolated or canonical `analytics.json` path.
#[cfg(test)]
#[must_use]
fn resolve_analytics_path_for_registry(config_path: &Path) -> PathBuf {
    if let Some(parent) = config_path.parent()
        && !parent.as_os_str().is_empty()
    {
        return parent.join(ANALYTICS_FILE_NAME);
    }
    AnalyticsStore::default_path()
}

/// Registers all 18 first-party plugins (7 mandatory locked core + 11 optional toggleable) into `registry`.
///
/// # Arguments
///
/// - `&mut PluginRegistry` - Target microkernel plugin registry.
#[cfg(test)]
pub(crate) fn register_all_first_party_plugins(registry: &mut PluginRegistry) {
    let subagents_path: PathBuf = registry
        .get_config_path()
        .parent()
        .filter(|p: &&Path| !p.as_os_str().is_empty())
        .map(|parent: &Path| parent.join(SUBAGENTS_CONFIG_FILE_NAME))
        .unwrap_or_else(AsyncSubAgentScheduler::default_config_path);
    let scheduler: AsyncSubAgentScheduler = AsyncSubAgentScheduler::with_store(
        AsyncSubAgentScheduler::load_config_store(&subagents_path),
    );
    register_all_first_party_plugins_with_scheduler(registry, scheduler);
}

/// Registers all 18 first-party plugins into `registry`, sharing `scheduler` with `SwarmPlugin`.
///
/// # Arguments
///
/// - `&mut PluginRegistry` - Target microkernel plugin registry.
/// - `AsyncSubAgentScheduler` - Shared asynchronous sub-agent scheduler owned by the host application.
#[cfg(test)]
pub(crate) fn register_all_first_party_plugins_with_scheduler(
    registry: &mut PluginRegistry,
    scheduler: AsyncSubAgentScheduler,
) {
    let analytics_path: PathBuf = resolve_analytics_path_for_registry(registry.get_config_path());
    let analytics_store: AnalyticsStore = AnalyticsStore::open(analytics_path);
    register_all_first_party_plugins_with_handles(registry, scheduler, analytics_store);
}

/// Registers all 18 first-party plugins into `registry`, sharing both `scheduler` and `analytics_store` with the host application.
///
/// # Arguments
///
/// - `&mut PluginRegistry` - Target microkernel plugin registry.
/// - `AsyncSubAgentScheduler` - Shared asynchronous sub-agent scheduler owned by the host application.
/// - `AnalyticsStore` - Shared local session usage analytics store owned by the host application.
#[cfg(test)]
pub(crate) fn register_all_first_party_plugins_with_handles(
    registry: &mut PluginRegistry,
    scheduler: AsyncSubAgentScheduler,
    analytics_store: AnalyticsStore,
) {
    let voice_engine: VoiceEngineHandle =
        resolve_voice_engine_for_registry(registry.get_config_path());
    register_all_first_party_plugins_with_voice(registry, scheduler, analytics_store, voice_engine);
}

/// Registers all 18 first-party plugins into `registry`, sharing `scheduler`, `analytics_store`, and the live `voice_engine` handle with the host application.
///
/// # Arguments
///
/// - `&mut PluginRegistry` - Target microkernel plugin registry.
/// - `AsyncSubAgentScheduler` - Shared asynchronous sub-agent scheduler owned by the host application.
/// - `AnalyticsStore` - Shared local session usage analytics store owned by the host application.
/// - `VoiceEngineHandle` - Shared cross-platform open-source voice engine handle owned by the host application.
pub(crate) fn register_all_first_party_plugins_with_voice(
    registry: &mut PluginRegistry,
    scheduler: AsyncSubAgentScheduler,
    analytics_store: AnalyticsStore,
    voice_engine: VoiceEngineHandle,
) {
    let memory_path: PathBuf = resolve_memory_path_for_registry(registry.get_config_path());
    let subagents_path: PathBuf = registry
        .get_config_path()
        .parent()
        .filter(|p: &&Path| !p.as_os_str().is_empty())
        .map(|parent: &Path| parent.join(SUBAGENTS_CONFIG_FILE_NAME))
        .unwrap_or_else(AsyncSubAgentScheduler::default_config_path);
    let plugins: Vec<BoxedAgentPlugin> = vec![
        Box::new(CoreChatPlugin::create()),
        Box::new(CoreModelsPlugin::create()),
        Box::new(CorePermissionsPlugin::create()),
        Box::new(CoreThemePlugin::create()),
        Box::new(CorePluginsPlugin::create()),
        Box::new(ExplorerPlugin::create()),
        Box::new(SchedulesPlugin::create()),
        Box::new(SkillsPlugin::create()),
        Box::new(TerminalPlugin::create()),
        Box::new(SwarmPlugin::with_scheduler(scheduler, subagents_path)),
        Box::new(PeerBridgePlugin::create()),
        Box::new(CommandPalettePlugin::create()),
        Box::new(MemoryPlugin::with_storage_path(memory_path)),
        Box::new(DeepSearchPlugin::create()),
        Box::new(ReplayPlugin::create()),
        Box::new(VoicePlugin::with_engine(voice_engine)),
        Box::new(ComputerUsePlugin::create()),
        Box::new(AnalyticsPlugin::with_store(analytics_store)),
    ];
    for plugin in plugins.into_iter() {
        let _: Result<(), PluginActionError> = registry.register_plugin(plugin);
    }
}
