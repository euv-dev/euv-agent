use super::*;

/// Fine-grained visibility switches for composer and turn telemetry indicators.
#[derive(Clone, Copy, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct TelemetryVisibility {
    /// Show compact live composer telemetry caption (elapsed time and context usage).
    #[get(type(copy))]
    pub(crate) show_composer_telemetry: bool,
    /// Show per-message token consumption metadata.
    #[get(type(copy))]
    pub(crate) show_message_tokens: bool,
    /// Show wall-clock turn elapsed duration.
    #[get(type(copy))]
    pub(crate) show_elapsed_time: bool,
    /// Show active progressive skills badge in the workspace chrome.
    #[get(type(copy))]
    pub(crate) show_active_skills_badge: bool,
}

/// Tier-2 defaults inherited when creating new conversation sessions (and used as fallback when a session has no explicit override) without retroactively mutating existing sessions.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct NewSessionDefaults {
    /// Optional default local workspace directory path assigned to newly created sessions (empty falls back to host user home / boot workspace).
    pub(crate) default_workspace_path: String,
    /// Default permission posture assigned to newly created sessions (`AskAlways`, `AutoSafe`, `PlanReadOnly`, `Yolo`).
    #[get(type(copy))]
    pub(crate) default_permission_mode: PermissionMode,
    /// Optional default model profile ID assigned to newly created sessions (empty falls back to active global model profile).
    pub(crate) default_model_profile_id: String,
    /// Default Chat timeline output verbosity level inherited by newly created sessions.
    #[get(type(copy))]
    pub(crate) default_output_level: ChatOutputLevel,
    /// Default execution host (`Local` or paired `RemotePc`) inherited by newly created sessions.
    pub(crate) default_execution_target: ThreadExecutionTarget,
}

/// Persisted deep customization preferences stored atomically at `~/.euv-agent/preferences.json`.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct UserPreferences {
    /// Active `euv-ui` design language identifier across all 17 built-in schemes.
    pub(crate) design_scheme: String,
    /// Active appearance mode string (`"light"` or `"dark"`).
    pub(crate) theme_mode: String,
    /// Spacing and control density preset.
    #[get(type(copy))]
    pub(crate) density: UiDensity,
    /// Corner radius geometry preset.
    #[get(type(copy))]
    pub(crate) corner_radius: CornerRadiusPreset,
    /// Global typography scale preset.
    #[get(type(copy))]
    pub(crate) font_scale: FontScalePreset,
    /// Default desktop left sidebar width in logical pixels (`220.0..=340.0`).
    #[get(type(copy))]
    pub(crate) sidebar_width_px: f32,
    /// Whether the left sidebar starts open on Desktop boot.
    #[get(type(copy))]
    pub(crate) default_left_pane_open: bool,
    /// Whether the right Code Explorer pane starts open on Desktop/Tablet boot.
    #[get(type(copy))]
    pub(crate) default_right_pane_open: bool,
    /// Maximum reading lane width preset for chat and workbench cards.
    #[get(type(copy))]
    pub(crate) reading_lane_width: ReadingLaneWidth,
    /// Explicit user-authored system persona or instructions (empty by default: zero built-in prompts).
    pub(crate) custom_system_persona: String,
    /// Fine-grained telemetry visibility switches.
    #[get(type(copy))]
    pub(crate) telemetry: TelemetryVisibility,
    /// Reduced-motion accessibility preference.
    #[get(type(copy))]
    pub(crate) reduced_motion: bool,
    /// Whether automatic context compaction triggers when occupancy reaches `auto_compact_threshold_pct`.
    #[get(type(copy))]
    pub(crate) auto_compact_enabled: bool,
    /// Context occupancy percentage (`30..=95`) triggering automatic context compaction.
    #[get(type(copy))]
    pub(crate) auto_compact_threshold_pct: u8,
    /// Scheduling policy controlling whether prompts submitted while streaming are queued FIFO or interrupt the active turn immediately.
    #[get(type(copy))]
    pub(crate) send_dispatch_mode: SendDispatchMode,
    /// User interface language preference (`Auto` detects the host operating system language on startup).
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) ui_locale: AppLocale,
    /// Whether scrolling down the chat timeline automatically hides the top navigation bar and bottom composer dock.
    #[serde(default = "default_auto_hide_chrome")]
    #[get(type(copy))]
    pub(crate) auto_hide_chrome_on_scroll: bool,
    /// Active Chat timeline output verbosity level (`ai_only`, `tool_calls`, or `full_process`).
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) output_level: ChatOutputLevel,
    /// Desktop right Code Explorer panel width in logical pixels (`220.0..=520.0`).
    #[serde(default = "default_right_explorer_width_px")]
    #[get(type(copy))]
    pub(crate) right_explorer_width_px: f32,
    /// Desktop docked Code Viewer panel width in logical pixels (`320.0..=960.0`).
    #[serde(default = "default_code_viewer_width_px")]
    #[get(type(copy))]
    pub(crate) code_viewer_width_px: f32,
    /// Maximum concurrent sub-agents permitted for orchestration (`1..=32`).
    #[serde(default = "default_max_subagents")]
    #[get(type(copy))]
    pub(crate) max_subagents: usize,
    /// Maximum iterative tool-calling rounds permitted per agent turn (`1..=10_000_000`).
    #[serde(default = "default_max_tool_calls")]
    #[get(type(copy))]
    pub(crate) max_tool_calls: usize,
    /// Percentage of context window retained verbatim during context compaction (`10..=80`).
    #[serde(default = "default_auto_compact_keep_ratio_pct")]
    #[get(type(copy))]
    pub(crate) auto_compact_keep_ratio_pct: u8,
    /// Tier-2 defaults inherited by newly created conversation sessions without mutating existing threads.
    #[serde(default)]
    pub(crate) new_session_defaults: NewSessionDefaults,
    /// Optional explicit allowlist of canonical parent directories permitted as workspace roots (empty defers to runtime policy).
    #[serde(default)]
    pub(crate) allowed_workspace_roots: Vec<String>,
    /// Persisted sandbox confinement posture (`read_only`, `workspace_write`, `restricted`, `full_access`, `disabled`).
    #[serde(default = "default_sandbox_mode")]
    pub(crate) sandbox_mode: String,
    /// Additional persisted read-only filesystem paths allowed outside the active workspace.
    #[serde(default)]
    pub(crate) sandbox_allowed_read_paths: Vec<String>,
    /// Additional persisted read-write filesystem paths allowed outside the active workspace.
    #[serde(default)]
    pub(crate) sandbox_allowed_write_paths: Vec<String>,
    /// Explicit persisted filesystem paths always denied by the sandbox even inside the workspace.
    #[serde(default)]
    pub(crate) sandbox_denied_paths: Vec<String>,
    /// Persisted sandbox outbound network egress policy (`deny_all`, `loopback_only`, `allow_hosts:...`, `allow_all`).
    #[serde(default = "default_sandbox_network")]
    pub(crate) sandbox_network: String,
    /// Whether sandboxed command execution fails closed when no OS-enforced isolation wrapper is available.
    #[serde(default = "default_sandbox_require_os_isolation")]
    #[get(type(copy))]
    pub(crate) sandbox_require_os_isolation: bool,
    /// Ordered plugin view identifiers explicitly pinned by the user to appear as sidebar shortcuts.
    #[serde(default)]
    pub(crate) pinned_sidebar_plugin_ids: Vec<String>,
    /// Persisted distributed signaling server base URL (defaults to `https://devhub.vip`).
    #[serde(default = "default_signaling_server_url")]
    pub(crate) signaling_server_url: String,
    /// Optional configured CLI hot-update server base URL (`EUV_UPDATE_URL` overrides on boot).
    #[serde(default)]
    pub(crate) hot_update_url: String,
    /// Configured project identifier for matching-URL CLI hot updates.
    #[serde(default = "default_hot_update_project")]
    pub(crate) hot_update_project: String,
    /// Configured channel name for matching-URL CLI hot updates.
    #[serde(default = "default_hot_update_channel")]
    pub(crate) hot_update_channel: String,
}
