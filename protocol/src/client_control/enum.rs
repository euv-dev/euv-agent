use super::*;

/// Workbench side pane targeted by `client_toggle_pane`.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum ClientPaneTarget {
    /// Left navigation and thread history sidebar pane.
    #[default]
    Left,
    /// Right Code Explorer and preview pane.
    Right,
}

/// Code Explorer file display mode targeted by `client_open_file`.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum ClientFileOpenMode {
    /// Standard syntax-highlighted file preview.
    #[default]
    Preview,
    /// Line-by-line diff inspection mode.
    Diff,
}

/// Sanitized transcript export format targeted by `client_export_thread`.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum ClientExportFormat {
    /// Human-readable Markdown transcript (`.md`).
    #[default]
    Markdown,
    /// Structured JSON transcript (`.json`).
    Json,
}

/// Complete typed action catalog allowing the AI to control every `euv-agent` client capability natively.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum ClientControlAction {
    /// Lists all local conversation threads with metadata and active indicator.
    ListThreads,
    /// Reads messages from another conversation thread.
    ReadThread {
        /// Target conversation thread identifier.
        thread_id: String,
        /// Optional maximum count of trailing messages to return.
        last_n: Option<usize>,
    },
    /// Switches to and takes over another conversation thread, optionally posting a handoff message.
    TakeoverThread {
        /// Target conversation thread identifier to take over.
        thread_id: String,
        /// Optional handoff note posted into the target thread.
        handoff_message: Option<String>,
        /// Whether to switch the active UI view to chat (defaults to `true`).
        switch_view: bool,
    },
    /// Creates a new conversation thread with optional title, initial message, and execution target.
    CreateThread {
        /// Optional display title for the newly created thread.
        title: Option<String>,
        /// Optional initial message to seed the new thread.
        initial_message: Option<String>,
        /// Optional execution target (`"local"`, `"remote:<pc_id>"`, or a paired PC identifier).
        execution_target: Option<String>,
    },
    /// Lists all agent-managed scheduled tasks stored in `~/.euv-agent/config.json`.
    ScheduleList,
    /// Creates a new agent-managed recurring scheduled task (never OS cron/launchctl).
    ScheduleCreate {
        /// Human-readable short task name.
        name: String,
        /// Agent prompt or slash command executed on each trigger.
        prompt: String,
        /// Recurrence interval in seconds.
        interval_secs: u64,
        /// Whether the created task starts enabled (defaults to `true`).
        enabled: bool,
    },
    /// Updates mutable fields on an existing agent-managed scheduled task.
    ScheduleUpdate {
        /// Target scheduled task identifier.
        task_id: String,
        /// Optional updated task title.
        name: Option<String>,
        /// Optional updated task prompt.
        prompt: Option<String>,
        /// Optional updated interval in seconds.
        interval_secs: Option<u64>,
        /// Optional updated enabled state.
        enabled: Option<bool>,
    },
    /// Deletes an existing agent-managed scheduled task by identifier.
    ScheduleDelete {
        /// Target scheduled task identifier.
        task_id: String,
    },
    /// Immediately triggers an existing agent-managed scheduled task.
    ScheduleRunNow {
        /// Target scheduled task identifier.
        task_id: String,
    },
    /// Updates the active design scheme and/or appearance mode (`light`, `dark`, or `toggle`).
    SetTheme {
        /// Optional `euv-ui` design scheme key across all 17 built-in schemes.
        scheme: Option<String>,
        /// Optional appearance mode (`"light"`, `"dark"`, or `"toggle"`).
        mode: Option<String>,
    },
    /// Applies a partial patch to persisted [`UserPreferences`].
    UpdatePreferences(ClientPreferencesPatch),
    /// Switches the active center workbench view by view identifier.
    SwitchView {
        /// Target view identifier (for example `core.chat`, `builtin.schedules`, `view.voice`).
        view_id: String,
    },
    /// Opens a workspace file in the right Code Explorer pane.
    OpenFile {
        /// Workspace-relative file path to display.
        path: String,
        /// Display mode (`Preview` or `Diff`).
        mode: ClientFileOpenMode,
    },
    /// Opens or closes the left or right workbench side pane.
    TogglePane {
        /// Side pane target (`Left` or `Right`).
        pane: ClientPaneTarget,
        /// Desired open state (`true` = open, `false` = collapsed).
        open: bool,
    },
    /// Lists all registered first-party and external plugins with status metadata.
    ListPlugins,
    /// Enables or disables an optional plugin by identifier.
    TogglePlugin {
        /// Target plugin identifier.
        plugin_id: String,
        /// Desired enabled state.
        enabled: bool,
    },
    /// Imports an external declarative `plugin.json` manifest string.
    ImportPluginJson {
        /// Raw JSON manifest string describing the external plugin.
        manifest_json: String,
    },
    /// Lists all configured LLM provider profiles and identifies the active selection.
    ListModels,
    /// Switches the active configured LLM model profile.
    SelectModel {
        /// Target configured model profile identifier.
        profile_id: String,
    },
    /// Updates the active execution permission posture (`AskAlways`, `AutoSafe`, `Yolo`, `PlanReadOnly`, `AcceptEdits`).
    SetPermissionMode {
        /// Target permission mode.
        mode: PermissionMode,
    },
    /// Compacts the active conversation context window while preserving a verbatim trailing ratio.
    CompactContext {
        /// Optional override for the verbatim retention percentage (`10..=80`, matching `UserPreferences::auto_compact_keep_ratio_pct`).
        keep_ratio_pct: Option<u8>,
    },
    /// Speaks text aloud using the client voice synthesis engine.
    VoiceSpeak {
        /// Plain text to speak aloud.
        text: String,
    },
    /// Stops any active voice synthesis playback immediately.
    VoiceStop,
    /// Applies a partial patch to persisted [`VoiceConfig`] settings.
    VoiceConfig(ClientVoiceConfigPatch),
    /// Switches the active client UI language live across `auto` and all 11 supported locales.
    SetLocale {
        /// Target UI locale preference.
        locale: AppLocale,
    },
    /// Exports the privacy-redacted full conversation transcript as Markdown or JSON.
    ExportThread {
        /// Output transcript format (`Markdown` or `Json`).
        format: ClientExportFormat,
    },
    /// Returns a complete structured snapshot of every user-visible client configuration, data store, and runtime state.
    GetClientSnapshot,
    /// Writes a persistent long-term memory entry and refreshes the live Memory view.
    MemoryRemember {
        /// Concrete fact, preference, decision, or playbook text to remember.
        content: String,
        /// Optional category label (`fact`, `preference`, `decision`, `playbook`).
        category: Option<String>,
    },
    /// Searches or lists all persisted long-term memory entries.
    MemoryRecall {
        /// Optional search query; omitted or empty returns all persisted entries.
        query: Option<String>,
    },
    /// Deletes a persisted long-term memory entry by identifier (or `"all"`).
    MemoryForget {
        /// Memory entry identifier or `"all"`.
        id: String,
    },
    /// Creates or updates a configured LLM provider profile.
    UpsertModel {
        /// Stable unique profile identifier.
        profile_id: String,
        /// Human-readable display name.
        name: String,
        /// Optional wire protocol label (`openai_chat`, `openai_responses`, `anthropic`, `gemini`).
        wire_api: Option<String>,
        /// Provider endpoint base URL.
        base_url: String,
        /// Exact upstream model identifier.
        model_id: String,
        /// Optional raw API key or `{env:VAR}` reference (preserves existing key when omitted on update).
        api_key: Option<String>,
        /// Optional context window size in tokens.
        context_window: Option<u32>,
        /// Optional generic JSON request body parameters (replaces existing map when provided; preserves existing when omitted).
        request_params: Option<BTreeMap<String, serde_json::Value>>,
        /// Optional custom HTTP headers forwarded on upstream requests (replaces existing map when provided; preserves existing when omitted).
        custom_headers: Option<BTreeMap<String, String>>,
        /// Whether to activate this profile immediately (defaults to `true`).
        set_active: bool,
    },
    /// Deletes a configured LLM provider profile by identifier.
    DeleteModel {
        /// Target model profile identifier to delete.
        profile_id: String,
    },
    /// Renames an existing conversation thread.
    RenameThread {
        /// Target conversation thread identifier.
        thread_id: String,
        /// New display title for the thread.
        title: String,
    },
    /// Deletes a conversation thread by identifier.
    DeleteThread {
        /// Target conversation thread identifier to delete.
        thread_id: String,
    },
    /// Switches the active workspace directory path.
    SetWorkspace {
        /// Absolute filesystem directory path to open as the active workspace.
        path: String,
    },
    /// Switches the active thread inline chat execution mode (`standard`, `swarm`, `goal`, `loop`, `plan`).
    SetChatMode {
        /// Target mode keyword.
        mode: String,
        /// Optional objective/title seed for `swarm`, `goal`, `loop`, or `plan` modes.
        objective: Option<String>,
    },
    /// Updates the active task charter goal, constraints, or acceptance criteria.
    UpdateCharter {
        /// Optional replacement goal statement.
        goal: Option<String>,
        /// Optional replacement constraint list.
        constraints: Option<Vec<String>>,
        /// Optional replacement acceptance criteria list.
        acceptance_criteria: Option<Vec<String>>,
    },
    /// Controls live real-time voice calls, voice model installation/removal, and live camera/screen share toggles.
    VoiceCallControl {
        /// Operation (`status`, `start`, `end`, `toggle_mute`, `toggle_speaker`, `minimize`, `restore`, `set_audio_route`, `set_endpointing`, `interrupt`, `flush_utterance`, `install_model`, `delete_model`, `toggle_camera`, `toggle_screen_share`).
        op: String,
        /// Optional target conversation thread identifier.
        thread_id: Option<String>,
        /// Optional audio output route (`speaker`, `earpiece`, `bluetooth`, `headphones`, `cycle`).
        audio_route: Option<String>,
        /// Optional endpointing profile (`turbo`, `balanced`, `relaxed`).
        endpointing_mode: Option<String>,
        /// Optional voice catalog model identifier for `install_model` or `delete_model`.
        model_id: Option<String>,
    },
    /// Controls release update checks, downloads, installation, rollback, and auto-install preference.
    UpdateControl {
        /// Operation (`status`, `check`, `download`, `cancel`, `install`, `rollback`, `restore_builtin`, `set_auto_install`).
        op: String,
        /// Optional artifact kind for `download` (`wasm` or `installer`).
        kind: Option<String>,
        /// Optional auto-install toggle for `set_auto_install`.
        auto_install: Option<bool>,
    },
    /// Inspects or configures local execution sandbox mode, paths, network policy, and audit log.
    SandboxControl {
        /// Operation (`status`, `set_mode`, `add_read_path`, `remove_read_path`, `add_write_path`, `remove_write_path`, `add_denied_path`, `remove_denied_path`, `set_network`, `clear_audit`).
        op: String,
        /// Optional sandbox mode (`read_only`, `workspace_write`, `restricted`, `full_access`, `disabled`).
        mode: Option<String>,
        /// Optional filesystem path for read/write/denied rules.
        path: Option<String>,
        /// Optional outbound network policy (`deny_all`, `loopback_only`, `allow_all`).
        network_policy: Option<String>,
        /// Explicit confirmation flag required for elevated modes (`full_access` / `disabled`).
        confirmed: Option<bool>,
    },
    /// Controls PC-mobile Peer Host, paired remote PCs, and A2A local server or remote peer entries.
    PeerA2aControl {
        /// Operation (`status`, `start_peer_host`, `stop_peer_host`, `disconnect_peer`, `probe_peer`, `pair_uri`, `remove_peer`, `start_a2a_server`, `stop_a2a_server`, `add_a2a_peer`, `remove_a2a_peer`, `refresh_a2a_peers`).
        op: String,
        /// Optional bind address (`host:port`) when starting Peer Host or A2A server.
        bind_addr: Option<String>,
        /// Optional shared bearer token.
        token: Option<String>,
        /// Optional peer identifier for probe or removal.
        peer_id: Option<String>,
        /// Optional display name for adding an A2A peer.
        peer_name: Option<String>,
        /// Optional endpoint URL for adding an A2A peer.
        peer_url: Option<String>,
        /// Optional pairing URI (`euv-pair://v1?...` or `euv-agent://pair?...`) for `pair_uri`.
        uri: Option<String>,
    },
    /// Controls active session turns, retries, attachments, logs, and sub-agent concurrency (never self-approves pending approvals).
    SessionControl {
        /// Operation (`status`, `cancel_turn`, `retry`, `regenerate`, `attach_file`, `clear_logs`, `list_subagents`, `set_max_subagents`).
        op: String,
        /// Optional target conversation thread identifier.
        thread_id: Option<String>,
        /// Optional maximum concurrent sub-agent limit.
        max_subagents: Option<usize>,
        /// Optional target chat message identifier for `retry` or `regenerate`.
        message_id: Option<String>,
        /// Optional local filesystem path for `attach_file`.
        path: Option<String>,
    },
    /// Controls progressive skills, managed `.agents` skills, MCP server probing, sidebar plugin pinning, and plugin lifecycle.
    ExtensionsControl {
        /// Operation (`list_skills`, `load_skill`, `unload_skill`, `install_skill`, `uninstall_skill`, `list_mcp`, `probe_mcp`, `probe_all_mcp`, `refresh_plugins`, `pin_sidebar`, `unpin_sidebar`, `uninstall_plugin`).
        op: String,
        /// Optional skill identifier, plugin/view identifier, or MCP server name.
        id: Option<String>,
        /// Optional managed `.agents` skill scope (`workspace` or `global`) for `install_skill` or `uninstall_skill`.
        scope: Option<String>,
        /// Optional remote `SKILL.md` URL for `install_skill`.
        url: Option<String>,
        /// Optional raw `SKILL.md` Markdown content for local `install_skill`.
        content: Option<String>,
    },
    /// Controls modal overlays, drawers, and Settings tabs.
    UiControl {
        /// Operation (`status`, `open_settings`, `close_settings`, `open_overlay`, `close_overlay`, `toggle_overlay`, `pop_overlay`).
        op: String,
        /// Optional overlay name (`settings`, `command_palette`, `voice_call`, `code_viewer`, `export`, `attach`, `topology`, `chart`, `history_drawer`, `files_drawer`).
        overlay: Option<String>,
        /// Optional 0-based Settings tab index for `open_settings`.
        settings_tab: Option<usize>,
    },
    /// Controls distributed multi-agent signaling pairing, topology inspection, invite management, and relay messaging.
    SignalMeshControl {
        /// Operation (`status`, `health`, `create`, `join`, `topology`, `create_invite`, `relay`, `kick`, `leave`, `close`, `set_server`).
        op: String,
        /// Optional signaling server base URL (defaults to persisted preference / `https://devhub.vip`).
        server_url: Option<String>,
        /// Optional topology mode (`direct`, `hub_spoke`, `mesh`, `hybrid`).
        topology_mode: Option<String>,
        /// Optional human-readable network display name.
        network_name: Option<String>,
        /// Optional node role (`hub`, `agent`, `worker`, `controller`, `relay`).
        role: Option<String>,
        /// Optional maximum node count (`2..=64`).
        max_nodes: Option<usize>,
        /// Optional `XXXX-XXXX` invite code or `euv-agent://signal?...` URI for `join`.
        join_code: Option<String>,
        /// Optional routing scope (`unicast`, `multicast`, `broadcast`, `hub`, `role`) for `relay`.
        scope: Option<String>,
        /// Optional target node ID for `relay` or `kick`.
        target_node_id: Option<String>,
        /// Optional target role for role-scoped `relay`.
        target_role: Option<String>,
        /// Optional text or JSON payload for `relay`.
        message: Option<String>,
    },
    /// Controls point-in-time session snapshots for the active conversation thread (`create`, `list`, `restore`, `delete`).
    SnapshotControl {
        /// Operation (`create`, `list`, `restore`, `delete`).
        op: String,
        /// Optional descriptive snapshot label when creating a snapshot.
        label: Option<String>,
        /// Optional snapshot identifier, unique prefix, `"latest"`, or 1-based index for `restore` or `delete`.
        selector: Option<String>,
    },
    /// Runs upstream LLM model catalog discovery or connectivity checks (`fetch_models`, `test_connection`).
    ModelsAdmin {
        /// Operation (`fetch_models` or `test_connection`).
        op: String,
        /// Optional configured model profile identifier (defaults to the active model form draft).
        profile_id: Option<String>,
    },
}
