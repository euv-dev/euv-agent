use super::*;

/// Declarative UI view contribution mounted into a microkernel host slot.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct PluginViewSpec {
    /// Stable view identifier (e.g. `"core.chat"`, `"builtin.schedules"`, `"sample.hello-wave.view"`).
    pub(crate) id: String,
    /// Human-readable navigation label.
    pub(crate) title: String,
    /// Vector icon key mapped by the native UI shell.
    pub(crate) icon: String,
    /// Target UI host slot for mounting.
    #[get(type(copy))]
    pub(crate) slot: PluginSlotKind,
    /// Ascending sort order among sibling slot items.
    #[get(type(copy))]
    pub(crate) order: u16,
    /// Whether this view appears as a navigable item in the left sidebar.
    #[get(type(copy))]
    pub(crate) show_in_sidebar: bool,
    /// Optional declarative native UI blocks rendered automatically for external dynamic plugins.
    #[new(skip)]
    pub(crate) default_blocks: Vec<DynamicUiBlock>,
}

/// Declarative slash command contributed by a plugin.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct PluginSlashCommandSpec {
    /// Primary slash trigger (normalized with leading `/`, e.g. `"/swarm"`).
    pub(crate) trigger: String,
    /// Concise usage synopsis shown in Command Palette and `/help`.
    pub(crate) usage: String,
    /// Short single-line description.
    pub(crate) description: String,
    /// Optional alternate slash trigger aliases.
    #[new(skip)]
    pub(crate) aliases: Vec<String>,
    /// Optional declarative response template used by external dynamic plugins.
    #[new(skip)]
    pub(crate) response_template: String,
    /// Optional declarative native UI blocks emitted when this command runs.
    #[new(skip)]
    pub(crate) blocks: Vec<DynamicUiBlock>,
}

/// LLM-callable agent tool contributed by a plugin.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct PluginToolSpec {
    /// Unique tool function name exposed to the model.
    pub(crate) name: String,
    /// Human-readable description guiding model tool selection.
    pub(crate) description: String,
    /// JSON Schema object string describing accepted tool parameters.
    pub(crate) parameters_schema_json: String,
    /// Risk tier (`0=ReadOnly`, `1=ScopedWrite`, `2=ExternalOrDestructive`).
    #[get(type(copy))]
    pub(crate) risk_tier: u8,
    /// Optional declarative execution transport for external dynamic plugins.
    #[new(skip)]
    #[get(skip)]
    pub(crate) transport: Option<DynamicToolTransport>,
}

/// Optional visual theme pack contributed by a plugin while enabled.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct PluginThemePack {
    /// Unique theme pack identifier.
    pub(crate) id: String,
    /// Display title shown in the Appearance picker.
    pub(crate) label: String,
    /// Base `euv-ui` design scheme name (`"shadcn"`, `"linear"`, etc.).
    pub(crate) base_scheme: String,
    /// Whether dark mode is preferred by this theme pack.
    #[get(type(copy))]
    pub(crate) prefer_dark: bool,
    /// Optional primary accent hex hint.
    pub(crate) accent_hex: String,
    /// Corner radius multiplier (`0.5..=2.0`).
    #[get(type(copy))]
    pub(crate) radius_scale: f32,
}

/// Progressive Tier 0/1/2 skill pack file contributed by a plugin while enabled.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct PluginSkillPackSpec {
    /// Unique skill identifier within the plugin namespace.
    pub(crate) id: String,
    /// Human-readable skill title.
    pub(crate) name: String,
    /// Concise Tier 0 discovery summary.
    pub(crate) description: String,
    /// Safe relative path to the `SKILL.md` file within the plugin directory.
    pub(crate) relative_markdown_path: String,
}

/// Runtime source metadata attached to dynamically imported external plugins.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct PluginDynamicEntrypoint {
    /// Manifest schema version (`1`).
    #[get(type(copy))]
    pub(crate) schema_version: u32,
    /// Canonical or managed plugin directory path (empty for pure in-memory JSON imports).
    pub(crate) source_dir: String,
    /// Canonical `plugin.json` file path (empty for pure in-memory JSON imports).
    pub(crate) manifest_path: String,
    /// Whether live reload from disk is supported for this plugin.
    #[get(type(copy))]
    pub(crate) hot_reloadable: bool,
}

/// Complete declarative and runtime manifest describing any first-party or dynamically imported plugin.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct PluginManifest {
    /// Manifest schema version (`1`).
    #[get(type(copy))]
    pub(crate) schema_version: u32,
    /// Stable reverse-dot plugin identifier (e.g. `"core.chat"`, `"builtin.swarm"`, `"sample.hello-wave"`).
    pub(crate) id: String,
    /// Human-readable display title.
    pub(crate) name: String,
    /// Semantic version string (e.g. `"1.0.0"`).
    pub(crate) version: String,
    /// Concise single-sentence description shown in Plugins Manager and Command Palette.
    pub(crate) description: String,
    /// Functional grouping category.
    #[get(type(copy))]
    pub(crate) category: PluginCategory,
    /// Author or publisher name.
    pub(crate) author: String,
    /// Vector icon key mapped by the native UI shell.
    pub(crate) icon: String,
    /// Origin distinguishing compiled first-party plugins from external dynamic imports.
    #[get(type(copy))]
    pub(crate) origin: PluginOrigin,
    /// Lock policy (`MandatoryLocked` plugins are permanently enabled and cannot be disabled).
    #[get(type(copy))]
    pub(crate) lock_policy: PluginLockPolicy,
    /// Default enabled state on initial launch (always forced `true` for mandatory core plugins).
    #[get(type(copy))]
    pub(crate) default_enabled: bool,
    /// Declared capability flags used for O(1) indexing and auditing.
    pub(crate) capabilities: Vec<PluginCapability>,
    /// Contributed native UI views, panes, header widgets, overlays, and settings sections.
    pub(crate) views: Vec<PluginViewSpec>,
    /// Contributed slash commands.
    pub(crate) commands: Vec<PluginSlashCommandSpec>,
    /// Contributed LLM-callable agent tools.
    pub(crate) tools: Vec<PluginToolSpec>,
    /// Optional theme pack contributed while enabled.
    #[get(skip)]
    pub(crate) theme_pack: Option<PluginThemePack>,
    /// Optional progressive skill packs contributed while enabled.
    pub(crate) skill_packs: Vec<PluginSkillPackSpec>,
    /// Optional runtime source entrypoint for external dynamic plugins.
    #[get(skip)]
    pub(crate) entrypoint: Option<PluginDynamicEntrypoint>,
}

/// Typed slash command dispatch payload routed in O(1) to the owning enabled plugin.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct PluginCommandRequest {
    /// Normalized slash trigger including leading `/` (e.g. `"/wave"`).
    pub(crate) trigger: String,
    /// Trimmed argument text following the trigger.
    pub(crate) args: String,
    /// Original raw input line entered by the user.
    pub(crate) raw_input: String,
}

/// Structured result returned by a plugin after handling a slash command.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
#[serde(default)]
pub struct PluginCommandResult {
    /// Whether the command completed without error.
    #[get(type(copy))]
    pub(crate) ok: bool,
    /// Markdown summary rendered into the conversation stream or status notice.
    pub(crate) markdown: String,
    /// Optional native dynamic UI blocks emitted by the command.
    #[new(skip)]
    pub(crate) blocks: Vec<DynamicUiBlock>,
    /// Optional view identifier to focus after command completion.
    #[new(skip)]
    #[get(skip)]
    pub(crate) focus_view_id: Option<String>,
    /// Optional i18n catalog key (`plugin_reply.*`) used to localize `markdown` at presentation time.
    #[new(skip)]
    #[get(skip)]
    pub(crate) i18n_key: Option<String>,
    /// Ordered `(placeholder_name, value)` substitution pairs associated with `i18n_key`.
    #[new(skip)]
    pub(crate) i18n_args: Vec<(String, String)>,
}

/// Typed LLM tool invocation payload routed in O(1) to the owning enabled plugin.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct PluginToolCallRequest {
    /// Tool identifier requested by the model.
    pub(crate) tool_name: String,
    /// Raw JSON object string of tool arguments.
    pub(crate) arguments_json: String,
    /// Optional calling conversation thread identifier propagated so spawned subagents attach under the invoking thread.
    #[new(skip)]
    #[get(skip)]
    #[serde(default)]
    pub(crate) caller_thread_id: Option<String>,
}

/// Structured result returned by a plugin after executing an LLM tool call.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct PluginToolCallResult {
    /// Whether the tool call succeeded.
    #[get(type(copy))]
    pub(crate) ok: bool,
    /// Text or JSON payload returned back to the LLM conversation loop.
    pub(crate) output: String,
    /// Optional native dynamic UI blocks rendered inline for the user.
    #[new(skip)]
    pub(crate) blocks: Vec<DynamicUiBlock>,
}

/// Lifecycle hook event payload passed to enabled hook-capable plugins.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct PluginHookEvent {
    /// Lifecycle hook point being evaluated.
    #[get(type(copy))]
    pub(crate) kind: PluginHookKind,
    /// Target tool name, command trigger, or session identifier.
    pub(crate) subject: String,
    /// Serialized JSON payload describing hook arguments or output.
    pub(crate) payload_json: String,
}

/// Persisted external dynamic plugin reference saved inside `~/.euv-agent/plugins.json`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ImportedPluginRecord {
    /// Stable plugin identifier.
    pub(crate) id: String,
    /// Canonical `plugin.json` path on disk (empty for inline JSON imports).
    pub(crate) manifest_path: String,
    /// Source directory containing auxiliary plugin assets.
    pub(crate) source_dir: String,
    /// Optional raw `plugin.json` text retained for portable/WASM restore.
    #[new(skip)]
    #[get(skip)]
    pub(crate) inline_manifest_json: Option<String>,
    /// Human-readable timestamp when this plugin was imported.
    pub(crate) imported_at: String,
}

/// Persisted plugin enablement overrides and imported external plugin index (`~/.euv-agent/plugins.json`).
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct PluginRegistryConfig {
    /// Configuration schema version (`1`).
    #[get(type(copy))]
    pub(crate) schema_version: u32,
    /// User-configured enable/disable states keyed by plugin ID (ignored for mandatory locked core plugins).
    pub(crate) enabled_overrides: BTreeMap<String, bool>,
    /// External dynamic plugins imported by the user.
    pub(crate) imported_plugins: Vec<ImportedPluginRecord>,
}

/// Read-only UI snapshot summarizing a registered plugin for Plugins Center and Command Palette.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct PluginStatusSnapshot {
    /// Full validated plugin manifest.
    pub(crate) manifest: PluginManifest,
    /// Current runtime enablement flag (`true` always for mandatory locked core plugins).
    #[get(type(copy))]
    pub(crate) enabled: bool,
    /// `true` when this plugin is a mandatory locked core plugin forbidden from being disabled.
    #[get(type(copy))]
    pub(crate) locked: bool,
    /// `true` when this plugin may be uninstalled (`ExternalDynamic` and not locked).
    #[get(type(copy))]
    pub(crate) can_uninstall: bool,
    /// `true` when this plugin supports live hot-reload from disk.
    #[get(type(copy))]
    pub(crate) can_reload: bool,
    /// Optional most recent load, reload, or execution error caption.
    #[new(skip)]
    #[get(skip)]
    pub(crate) last_error: Option<String>,
}
