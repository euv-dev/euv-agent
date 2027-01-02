use super::*;

/// Startup configuration options controlling storage paths, workspace root, platform classification, and optional CLI/GUI overrides when booting [`AgentSessionController`].
#[derive(Clone, Data, Debug, Default, New)]
pub struct SessionBootOptions {
    /// Persistent or memory-only storage paths (`~/.euv-agent/*.json`).
    pub(crate) storage_paths: PersistentStoragePaths,
    /// Boot-time default local workspace root directory.
    pub(crate) workspace_root: PathBuf,
    /// Optional user home directory for Tier 0 global rule and skill discovery.
    #[new(skip)]
    #[get(skip)]
    pub(crate) user_home: Option<PathBuf>,
    /// Host operating system classification reported on peer device info.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) platform: DevicePlatform,
    /// Optional explicit permission posture override applied on boot.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) permission_mode_override: Option<PermissionMode>,
    /// Optional explicit model profile identifier override applied on boot.
    #[new(skip)]
    #[get(skip)]
    pub(crate) model_profile_override: Option<String>,
    /// When `true`, disables all host filesystem writes (uses [`InMemoryStorageHooks`] and in-memory analytics).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) isolated_memory: bool,
}

/// Serializable point-in-time session status snapshot powering CLI `status --json`, `/status`, and GUI telemetry headers.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct SessionStatusSnapshot {
    /// Active conversation thread identifier.
    pub(crate) active_thread_id: String,
    /// Active conversation thread human-readable title.
    pub(crate) active_thread_title: String,
    /// Total number of loaded conversation threads (including nested sub-agents).
    #[get(type(copy))]
    pub(crate) thread_count: usize,
    /// Effective local workspace root path for the active thread.
    pub(crate) workspace_path: String,
    /// Effective permission posture for the active thread.
    #[get(type(copy))]
    pub(crate) permission_mode: PermissionMode,
    /// Effective sandbox confinement mode label (`read_only`, `workspace_write`, `restricted`, `full_access`, `disabled`).
    pub(crate) sandbox_mode: String,
    /// Active inline chat execution mode (`Standard`, `Swarm`, `Goal`, `Loop`, `Plan`).
    pub(crate) chat_execution_mode: ChatExecutionMode,
    /// Effective model profile identifier for the active thread.
    pub(crate) active_model_profile_id: String,
    /// Effective upstream model identifier label for the active thread.
    pub(crate) active_model_id: String,
    /// Active thread model source (`Local` vs `Remote`).
    pub(crate) active_model_source: ThreadModelSource,
    /// Active thread execution host target (`Local` vs paired `RemotePc`).
    pub(crate) execution_target: ThreadExecutionTarget,
    /// Active paired remote PC identifier, if any.
    #[get(skip)]
    pub(crate) active_peer_id: Option<String>,
    /// Total count of paired remote PCs.
    #[get(type(copy))]
    pub(crate) paired_peer_count: usize,
    /// `true` when the local PC peer bridge host listener is active.
    #[get(type(copy))]
    pub(crate) local_host_running: bool,
    /// Bound HTTP endpoint URL of the local peer bridge host when running.
    #[get(skip)]
    pub(crate) local_host_endpoint: Option<String>,
    /// `true` when the active thread currently has an in-flight streaming turn.
    #[get(type(copy))]
    pub(crate) is_running: bool,
    /// Total pending tool approvals awaiting confirmation across all threads.
    #[get(type(copy))]
    pub(crate) pending_approval_count: usize,
    /// Total tracked active ephemeral RAM model leases across all threads.
    #[get(type(copy))]
    pub(crate) active_ephemeral_lease_count: usize,
    /// Count of discovered Tier 0 progressive rules.
    #[get(type(copy))]
    pub(crate) discovered_rules_count: usize,
    /// Count of discovered Tier 0 progressive skills.
    #[get(type(copy))]
    pub(crate) discovered_skills_count: usize,
    /// Count of discovered local MCP servers.
    #[get(type(copy))]
    pub(crate) discovered_mcp_count: usize,
    /// Count of currently enabled microkernel plugins.
    #[get(type(copy))]
    pub(crate) enabled_plugins_count: usize,
}

/// Unified GUI-free headless agent session controller shared by both Euv Agent GUI frontends and the Euv Agent CLI.
pub struct AgentSessionController {
    /// Persistent or memory-only file layout (`~/.euv-agent/*.json`).
    pub(crate) storage_paths: PersistentStoragePaths,
    /// Active persistence hooks backend (`NativeFsStorageHooks` or `InMemoryStorageHooks`).
    pub(crate) storage_hooks: Arc<dyn SessionStorageHooks>,
    /// Boot-time fallback workspace root directory.
    pub(crate) boot_workspace: PathBuf,
    /// Unified portable configuration bundle (preferences, models, plugins, voice, schedules, peer, subagents, permission).
    pub(crate) config_bundle: ClientConfigBundle,
    /// Separate local secrets vault holding API keys and pairing tokens.
    pub(crate) secrets_vault: SecretVaultStore,
    /// Thread-safe cross-platform runtime engine executing workspace tools and progressive discovery.
    pub(crate) engine: AgentRuntimeEngine,
    /// Shared microkernel plugin registry with all 18 first-party plugins registered.
    pub(crate) plugin_registry: Arc<RwLock<PluginRegistry>>,
    /// Shared thread coordination blackboard for territory leases and grounded facts.
    pub(crate) blackboard: CoordinationBlackboard,
    /// Shared asynchronous sub-agent scheduler.
    pub(crate) subagent_scheduler: AsyncSubAgentScheduler,
    /// Shared local session usage analytics store.
    pub(crate) analytics_store: AnalyticsStore,
    /// Shared cross-platform open-source voice engine handle.
    pub(crate) voice_engine: VoiceEngineHandle,
    /// Ordered collection of loaded conversation threads.
    pub(crate) threads: Vec<ConversationThread>,
    /// Identifier of the currently focused conversation thread.
    pub(crate) active_thread_id: String,
    /// Monotonic sequence counter for newly minted thread IDs.
    pub(crate) next_thread_seq: u64,
    /// Monotonic sequence counter for newly minted message IDs.
    pub(crate) next_msg_seq: u64,
    /// Remote peer pairing, ETag model catalog, AEAD ephemeral forwarding, and local host coordinator.
    pub(crate) remote_coordinator: RemotePeerCoordinator,
    /// Suspended tool-approval turn and pre-YOLO sandbox restore coordinator.
    pub(crate) approval_coordinator: ApprovalCoordinator,
    /// Recursive sub-agent child thread lifecycle coordinator.
    pub(crate) subagent_coordinator: SubagentTreeCoordinator,
    /// Local and remote streaming turn orchestrator.
    pub(crate) turn_orchestrator: TurnOrchestrator,
}
