use super::*;

/// Contiguous registry slot holding a live [`BoxedAgentPlugin`] and its runtime status.
#[derive(CustomDebug, Data)]
pub struct RegisteredPluginSlot {
    /// Live runtime plugin instance.
    #[debug(skip)]
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) plugin: BoxedAgentPlugin,
    /// Current runtime enabled flag (always `true` for mandatory locked core plugins).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) enabled: bool,
    /// Optional most recent load, reload, or execution error message.
    #[get(skip)]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) last_error: Option<String>,
    /// Optional raw `plugin.json` retained for external dynamic plugin persistence and reload.
    #[get(skip)]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) raw_manifest_json: Option<String>,
}

/// High-performance `dsh`-inspired microkernel plugin registry with O(1) dispatch tables, mandatory core locks, and atomic `~/.euv-agent/plugins.json` persistence.
#[derive(CustomDebug, Data)]
pub struct PluginRegistry {
    /// Contiguous slot storage preserving deterministic registration order.
    #[debug(skip)]
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) slots: Vec<RegisteredPluginSlot>,
    /// O(1) lookup from plugin identifier to slot index.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) id_index: HashMap<String, usize>,
    /// O(1) lookup from normalized slash trigger to enabled plugin slot index.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) command_index: HashMap<String, usize>,
    /// O(1) lookup from normalized slash trigger to any registered plugin slot index (including disabled).
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) all_command_index: HashMap<String, usize>,
    /// O(1) lookup from LLM tool name to enabled plugin slot index.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) tool_index: HashMap<String, usize>,
    /// O(1) lookup from UI view identifier to enabled plugin slot index.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) view_index: HashMap<String, usize>,
    /// Compact list of slot indices for ONLY enabled plugins declaring [`PluginCapability::BackgroundTick`].
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) tick_slots: Vec<usize>,
    /// Compact list of slot indices for ONLY enabled plugins declaring [`PluginCapability::LifecycleHooks`].
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) hook_slots: Vec<usize>,
    /// Monotonic topology revision bumped on every register, toggle, import, reload, or uninstall.
    #[get(type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) revision: u64,
    /// Persistent JSON path for plugin enablement and imported plugin records (`~/.euv-agent/plugins.json`).
    pub(crate) config_path: PathBuf,
    /// Managed local directory storing dynamically imported plugin folders (`~/.euv-agent/plugins/`).
    pub(crate) plugins_dir: PathBuf,
    /// Shared capability-scoped host context passed to plugin callbacks.
    pub(crate) host: PluginHostContext,
}

/// Lock-free snapshot of a validated external plugin tool invocation (MCP, HTTP, CLI, or StaticTemplate) ready to run on a parallel worker thread outside the [`PluginRegistry`] mutex.
#[derive(Clone, CustomDebug, Data, New)]
pub struct PreparedExternalToolCall {
    /// Owning dynamic plugin identifier.
    #[get(pub)]
    pub(crate) plugin_id: String,
    /// Invoked tool name.
    #[get(pub)]
    pub(crate) tool_name: String,
    /// Cloned transport specification (`McpBridge`, `Http`, `Cli`, or `StaticTemplate`).
    #[get(pub)]
    pub(crate) transport: DynamicToolTransport,
    /// Shared thread-safe external transport executor.
    #[debug(skip)]
    #[get(pub)]
    pub(crate) tool_executor: SharedToolExecutor,
    /// Active workspace root directory path.
    #[get(pub)]
    pub(crate) workspace_root: PathBuf,
    /// Active execution permission posture.
    #[get(pub, type(copy))]
    pub(crate) permission_mode: PermissionMode,
}
