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

/// Registers all 15 first-party plugins (5 mandatory locked core + 10 optional toggleable) into `registry`.
///
/// # Arguments
///
/// - `&mut PluginRegistry` - Target microkernel plugin registry.
pub fn register_all_first_party_plugins(registry: &mut PluginRegistry) {
    let memory_path: PathBuf = resolve_memory_path_for_registry(registry.get_config_path());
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
        Box::new(SwarmPlugin::create()),
        Box::new(PeerBridgePlugin::create()),
        Box::new(CommandPalettePlugin::create()),
        Box::new(MemoryPlugin::with_storage_path(memory_path)),
        Box::new(DeepSearchPlugin::create()),
        Box::new(ReplayPlugin::create()),
    ];
    for plugin in plugins.into_iter() {
        let _: Result<(), PluginActionError> = registry.register_plugin(plugin);
    }
}
