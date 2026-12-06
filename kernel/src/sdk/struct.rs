use super::*;

/// Default fallback [`ExternalToolExecutor`] supporting `StaticTemplate` everywhere and cleanly rejecting native bridges when unconfigured.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopExternalToolExecutor;

/// Capability-scoped host context passed into plugins during lifecycle events, commands, tools, and ticks.
#[derive(Clone, CustomDebug, Data)]
pub struct PluginHostContext {
    /// Active workspace root directory path.
    pub(crate) workspace_root: PathBuf,
    /// Optional currently previewed workspace-relative file path.
    #[get(skip)]
    pub(crate) active_file: Option<String>,
    /// Active permission policy posture.
    #[get(type(copy))]
    pub(crate) permission_mode: PermissionMode,
    /// Synchronous pub/sub plugin event bus.
    pub(crate) event_bus: PluginEventBus,
    /// Per-plugin isolated string key-value scratchpad storage.
    pub(crate) kv_store: BTreeMap<String, BTreeMap<String, String>>,
    /// Out-of-band native dynamic UI blocks emitted by plugins during commands or ticks.
    pub(crate) emitted_blocks: Vec<DynamicUiBlock>,
    /// Structured `(plugin_id, message)` host diagnostic logs.
    pub(crate) log_lines: Vec<(String, String)>,
    /// Shared external tool transport executor injected by the runtime layer.
    #[debug(skip)]
    pub(crate) tool_executor: SharedToolExecutor,
}
