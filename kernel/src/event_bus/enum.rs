/// Event classification broadcast over the synchronous [`PluginEventBus`].
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PluginEventKind {
    /// A plugin was registered into the microkernel registry.
    #[default]
    PluginRegistered,
    /// A plugin transitioned to the enabled state.
    PluginEnabled,
    /// An optional plugin transitioned to the disabled state.
    PluginDisabled,
    /// An external dynamic plugin was hot-imported at runtime.
    PluginImported,
    /// An external dynamic plugin was hot-reloaded.
    PluginReloaded,
    /// An external dynamic plugin was uninstalled.
    PluginUninstalled,
    /// A slash command was dispatched to an enabled plugin.
    CommandDispatched,
    /// An LLM tool call was executed by an enabled plugin.
    ToolExecuted,
    /// Custom plugin-emitted notification event.
    Custom,
}
