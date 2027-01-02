use super::*;

/// Internal mutable runtime state guarded by `tokio::sync::RwLock` inside [`AgentRuntimeEngine`].
#[derive(Clone, Data, Debug, New)]
pub(crate) struct RuntimeInner {
    /// Local device identity metadata.
    pub(crate) device: PeerDeviceInfo,
    /// Active workspace root path.
    pub(crate) workspace_root: PathBuf,
    /// Optional user home path for global progressive rule discovery.
    #[new(skip)]
    #[get(skip)]
    pub(crate) user_home: Option<PathBuf>,
    /// Active permission policy and audit trail (supporting YOLO mode).
    pub(crate) permission: PermissionPolicy,
    /// Progressive 3-tier disclosure state (zero built-ins).
    pub(crate) progressive: ProgressiveContextState,
    /// Active Antigravity Swarm session state.
    pub(crate) swarm: SwarmSession,
    /// Cross-platform security sandbox enforcing path, command, network, and OS isolation (automatically bypassed while YOLO mode is active).
    pub(crate) sandbox: SandboxEngine,
    /// Preserved pre-YOLO sandbox policy restored cleanly when leaving `PermissionMode::Yolo`.
    #[new(skip)]
    #[get(skip)]
    pub(crate) pre_yolo_sandbox_policy: Option<SandboxPolicy>,
    /// Pending gated operations indexed by approval identifier.
    #[new(skip)]
    pub(crate) deferred_ops: BTreeMap<String, DeferredOperation>,
    /// Synchronized chat messages exchanged across PC and Mobile peers.
    #[new(skip)]
    pub(crate) shared_chat: Vec<AgentMessageRecord>,
    /// Ordered ring buffer of peer sync events.
    #[new(skip)]
    pub(crate) events: VecDeque<PeerSyncEvent>,
    /// Next monotonic sync event sequence identifier.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) next_event_seq: u64,
    /// Strict user-opt-in consent and camera facing state for live multimodal vision tools.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) vision_permissions: VisionSessionPermissions,
    /// Most recent live camera frame captured by desktop backend or native mobile host.
    #[new(skip)]
    pub(crate) latest_camera_frame: Option<LiveVisionFrame>,
    /// Most recent live screen share frame captured by desktop backend or native mobile host.
    #[new(skip)]
    pub(crate) latest_screen_frame: Option<LiveVisionFrame>,
    /// Live reactive state, scroll metrics, and event snapshots indexed by dynamic `app_id`.
    #[new(skip)]
    pub(crate) dynamic_apps: BTreeMap<String, DynamicAppRuntimeSnapshot>,
    /// Registered named logic handlers per mounted dynamic `app_id` for headless/tool invocation.
    #[new(skip)]
    pub(crate) dynamic_app_handlers: BTreeMap<String, BTreeMap<String, Vec<DynamicLogicOp>>>,
    /// Initial state snapshots per mounted dynamic `app_id` supporting `ResetState`.
    #[new(skip)]
    pub(crate) dynamic_app_initial_states: BTreeMap<String, BTreeMap<String, Value>>,
    /// Global bounded ring buffer of recent dynamic UI interaction and logic telemetry events.
    #[new(skip)]
    pub(crate) dynamic_ui_events: VecDeque<DynamicUiEventRecord>,
    /// Next monotonic sequence number assigned to recorded dynamic UI events.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) next_dynamic_event_seq: u64,
    /// Optional lock-free thread-safe plugin/MCP dispatcher enabling parallel worker-thread MCP calls.
    #[new(skip)]
    #[get(skip)]
    #[set(skip)]
    pub(crate) parallel_plugin_dispatcher: ParallelPluginDispatcherHandle,
}

/// Thread-safe unified execution engine driving both local UI actions and remote PC/Mobile RPC calls.
#[derive(Clone, Debug)]
pub struct AgentRuntimeEngine {
    /// Synchronized runtime state handle shared across UI and peer bridge worker threads.
    pub(crate) inner: Arc<RwLock<RuntimeInner>>,
}
