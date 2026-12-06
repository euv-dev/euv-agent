use super::*;

/// Lock policy governing whether a plugin may be disabled or uninstalled at runtime.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum PluginLockPolicy {
    /// Mandatory system core plugin: permanently enabled and strictly forbidden to disable or uninstall.
    MandatoryLocked,
    /// Optional plugin that users may freely enable or disable live at runtime.
    #[default]
    Optional,
}

/// Functional grouping category displayed in the Plugins Center and Command Palette.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum PluginCategory {
    /// Essential core microkernel capability.
    #[default]
    Core,
    /// Workspace browsing, editing, terminal, and file inspection tools.
    Workspace,
    /// Scheduled tasks, background runners, and workflow automation.
    Automation,
    /// Multi-agent swarm coordination and sub-agent handoff.
    Orchestration,
    /// Progressive skills, RAG, memory, and knowledge pipelines.
    Knowledge,
    /// External bridges, peer sync, and MCP connectors.
    Integration,
    /// Visual themes, appearance packs, and layout presets.
    Appearance,
    /// User-imported custom plugin pack.
    Custom,
}

/// Origin classification distinguishing compiled first-party plugins from hot-imported external plugins.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum PluginOrigin {
    /// Compiled first-party plugin shipped with `euv-agent`.
    #[default]
    FirstPartyBuiltin,
    /// Dynamically imported external plugin loaded at runtime from `plugin.json`.
    ExternalDynamic,
}

/// Fine-grained capability flags declared by a plugin for O(1) slot indexing and auditing.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginCapability {
    /// Contributes one or more slash commands.
    SlashCommands,
    /// Contributes one or more LLM-callable agent tools.
    AgentTools,
    /// Contributes a navigable sidebar center view.
    SidebarView,
    /// Contributes a right-hand auxiliary pane.
    RightPane,
    /// Contributes a compact header chrome widget.
    HeaderWidget,
    /// Contributes a stack-managed overlay modal or drawer.
    OverlayModal,
    /// Contributes a settings tab or section.
    SettingsSection,
    /// Requires event-driven background ticks with explicit next-wakeup deadlines.
    BackgroundTick,
    /// Contributes progressive Tier 0/1/2 skill pack files.
    SkillPack,
    /// Contributes a custom theme pack override.
    ThemePack,
    /// Intercepts runtime lifecycle hooks (`PreToolUse`, `PostToolUse`, etc.).
    LifecycleHooks,
}

/// Target microkernel UI host slot where a plugin mounts its native `euv-ui` surface.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum PluginSlotKind {
    /// Primary center workbench stage view.
    #[default]
    CenterView,
    /// Right-hand auxiliary pane (e.g. Code Explorer).
    RightPane,
    /// Compact top header bar action or indicator widget.
    HeaderWidget,
    /// LIFO stack-managed modal or slide-over drawer.
    OverlayModal,
    /// Section inside the unified Settings modal.
    SettingsSection,
}

/// Execution transport for an LLM-callable tool contributed by an external dynamic plugin.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "transport", rename_all = "snake_case")]
pub enum DynamicToolTransport {
    /// Pure declarative template response (100% `wasm32`-safe with zero OS/network side effects).
    StaticTemplate {
        /// Response template supporting `{{args_json}}`, `{{workspace}}`, and `{{workspace_name}}`.
        response_template: String,
        /// Optional native dynamic UI blocks emitted alongside the tool output.
        #[serde(default)]
        blocks: Vec<DynamicUiBlock>,
    },
    /// Native CLI subprocess bridge executed under `core.permissions` gating.
    Cli {
        /// Executable program name or path.
        program: String,
        /// Argument templates supporting `{{args_json}}` and `{{workspace}}`.
        #[serde(default)]
        args_template: Vec<String>,
        /// Optional safe workspace-relative working directory.
        #[serde(default)]
        cwd_relative: String,
        /// Maximum wall-clock execution timeout in milliseconds.
        #[serde(default)]
        timeout_ms: u64,
        /// Whether this command is declared read-only for Tier 0 permission evaluation.
        #[serde(default)]
        read_only: bool,
    },
    /// Native HTTP endpoint bridge executed under `core.permissions` gating.
    Http {
        /// HTTP method (`GET`, `POST`, `PUT`, `DELETE`).
        method: String,
        /// Target URL template.
        url_template: String,
        /// Static HTTP request headers.
        #[serde(default)]
        headers: BTreeMap<String, String>,
        /// Optional JSON body template.
        #[serde(default)]
        body_template: String,
        /// Maximum wall-clock timeout in milliseconds.
        #[serde(default)]
        timeout_ms: u64,
    },
    /// MCP server descriptor contributed dynamically by the external plugin.
    McpBridge {
        /// Logical MCP server identifier.
        server_name: String,
        /// MCP transport kind (`stdio`, `http`, or `sse`).
        mcp_transport: String,
        /// Executable command or remote endpoint URL.
        command_or_url: String,
        /// Optional CLI arguments for stdio MCP servers.
        #[serde(default)]
        args: Vec<String>,
        /// Required environment variable key names (never stores secret values).
        #[serde(default)]
        env_keys: Vec<String>,
    },
}

/// Lifecycle hook event kinds dispatched synchronously to enabled hook-capable plugins.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum PluginHookKind {
    /// Fired when a new session initializes.
    #[default]
    OnSessionStart,
    /// Fired immediately prior to executing a tool call.
    PreToolUse,
    /// Fired immediately after a tool call completes.
    PostToolUse,
    /// Fired immediately prior to dispatching a slash command.
    PreCommandDispatch,
}

/// Synchronous interception decision returned by a plugin lifecycle hook.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginHookDecision {
    /// Allow the operation to proceed unchanged.
    #[default]
    Allow,
    /// Block the operation with an explanatory reason.
    Deny {
        /// Human-readable denial reason.
        reason: String,
    },
    /// Allow the operation while attaching an audit or context note.
    Annotate {
        /// Annotation note recorded by the host.
        note: String,
    },
}

/// Outcome returned by a plugin background tick invocation.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum PluginTickOutcome {
    /// No state changed; UI does not need a redraw.
    #[default]
    Idle,
    /// Plugin state or host outputs updated; schedule UI synchronization.
    Updated,
}

/// Typed error contract returned by [`PluginRegistry`] and dynamic import operations.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum PluginActionError {
    /// Target plugin identifier was not found in the registry.
    NotFound {
        /// Missing plugin identifier.
        plugin_id: String,
    },
    /// Attempted to register or import a plugin identifier that already exists.
    DuplicateId {
        /// Conflicting plugin identifier.
        plugin_id: String,
    },
    /// Attempted to disable or uninstall a mandatory locked core plugin.
    CorePluginLocked {
        /// Locked core plugin identifier.
        plugin_id: String,
    },
    /// Attempted to uninstall a compiled first-party built-in plugin.
    CannotUninstallBuiltin {
        /// Built-in plugin identifier.
        plugin_id: String,
    },
    /// Manifest failed structural, identifier, or path-traversal validation.
    InvalidManifest {
        /// Human-readable validation failure detail.
        reason: String,
    },
    /// External plugin attempted to hijack a slash command reserved by a mandatory core plugin.
    ReservedTriggerConflict {
        /// Conflicting normalized slash trigger.
        trigger: String,
        /// Owning mandatory core plugin identifier.
        owner_id: String,
    },
    /// Filesystem read or atomic write failed.
    IoFailure {
        /// Detailed I/O error message.
        detail: String,
    },
    /// External command or tool execution failed.
    ExecutionFailed {
        /// Detailed execution error message.
        detail: String,
    },
    /// Requested native capability is unavailable on `wasm32-unknown-unknown`.
    UnsupportedOnWasm {
        /// Name of the native-only capability.
        feature: String,
    },
}
