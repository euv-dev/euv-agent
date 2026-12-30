use super::*;

/// Compact serialized chat message snapshot preserved across `euv-agent` full-app WASM hot-swaps.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct AgentHotSwapMessageV1 {
    /// Compact `ChatRole` discriminant (`0 = User`, `1 = Assistant`, `2 = System`).
    #[get(type(copy))]
    pub(crate) role_tag: u8,
    /// Display author label for this message.
    pub(crate) author: String,
    /// Bounded UTF-8 message body preserved across hot-swaps.
    pub(crate) content: String,
}

/// Serializable v1 application state snapshot preserved losslessly across `euv-agent` full-app WASM hot-swaps and rollbacks.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct AgentHotSwapStateV1 {
    /// State schema version (`AGENT_HOT_SWAP_SCHEMA_V1`).
    #[get(type(copy))]
    pub(crate) schema_version: u32,
    /// Active conversation thread identifier.
    pub(crate) active_thread_id: String,
    /// Active center view identifier (e.g. `"core.chat"`, `"core.settings"`).
    pub(crate) active_route: String,
    /// Ordered navigation route history stack (capped at `AGENT_HOT_SWAP_MAX_ROUTE_STACK`).
    pub(crate) route_stack: Vec<String>,
    /// Active model provider profile identifier.
    pub(crate) active_model_profile_id: String,
    /// Unsent composer draft preserved across full-app hot-swaps.
    pub(crate) composer_draft: String,
    /// Active `DesignScheme::all()` palette index.
    #[get(type(copy))]
    pub(crate) theme_scheme_idx: usize,
    /// Active `ThemeModePreference` discriminant (`0 = Light`, `1 = Dark`, `2 = System`).
    #[get(type(copy))]
    pub(crate) theme_mode_pref: u8,
    /// Active locale tag (e.g. `"en"`, `"zh-CN"`).
    pub(crate) locale: String,
    /// Active host-managed LLM streaming request handle (`0` when idle) for zero-drop stream reattachment.
    #[get(type(copy))]
    pub(crate) active_llm_stream_id: u64,
    /// Active host-managed realtime voice call stream handle (`0` when idle) for zero-drop stream reattachment.
    #[get(type(copy))]
    pub(crate) active_voice_call_stream_id: u64,
    /// Preserved vertical scroll offset of the active chat stream in logical pixels.
    #[get(type(copy))]
    pub(crate) chat_scroll_offset: f32,
    /// Canonical wire key of the topmost active modal or drawer overlay (empty when none is open).
    pub(crate) active_overlay: String,
    /// Semantic focus target identifier preserved across full-app hot-swaps (e.g. `"composer"`).
    pub(crate) focused_target: String,
    /// Ordered `MobileWorkspacePane` discriminants parallel to `route_stack` (`0 = History`, `1 = Chat`, `2 = Tools`).
    pub(crate) route_stack_panes: Vec<u8>,
    /// Currently active `MobileWorkspacePane` discriminant (`0 = History`, `1 = Chat`, `2 = Tools`).
    #[get(type(copy))]
    pub(crate) active_mobile_pane: u8,
    /// Active workspace root directory path preserved across full-app hot-swaps.
    pub(crate) workspace_root: String,
    /// Bounded compact snapshot of the active conversation thread's messages.
    pub(crate) active_thread_messages: Vec<AgentHotSwapMessageV1>,
    /// Pending staged attachment paths/filenames preserved across full-app hot-swaps.
    pub(crate) pending_attachment_paths: Vec<String>,
}

/// Full-App Dynamic WASM ABI v2 guest implementation mounting the complete real `euv-agent` `App` and `AgentClientState`.
#[derive(Data)]
pub struct AgentGuestApp {
    /// Mounted real `euv::App` running the complete `euv-agent` workspace UI inside this guest instance.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) app: Option<Box<App>>,
    /// Live reactive [`AgentClientState`] backing the mounted `euv-agent` UI.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) agent_state: Option<AgentClientState>,
    /// Captured and live-mutated agent state transferred across hot-swaps.
    pub(crate) state: AgentHotSwapStateV1,
    /// Initial host environment metadata delivered via `euv_app_init`.
    pub(crate) host_init: GuestHostInit,
    /// Logical guest application version string.
    pub(crate) app_version: String,
    /// Most recent logical viewport width rendered.
    #[get(type(copy))]
    pub(crate) viewport_width: f32,
    /// Most recent logical viewport height rendered.
    #[get(type(copy))]
    pub(crate) viewport_height: f32,
    /// Most recent display DPI scale factor rendered.
    #[get(type(copy))]
    pub(crate) scale_factor: f32,
    /// Whether host OS dark mode is currently reported active.
    #[get(type(copy))]
    pub(crate) host_dark_mode: bool,
    /// Dirty flag requesting a fresh `DisplayList` on the next `render` call.
    #[get(type(copy))]
    pub(crate) dirty: bool,
    /// Cumulative elapsed simulation time in seconds.
    #[get(type(copy))]
    pub(crate) elapsed_secs: f32,
    /// Most recent host wall-clock timestamp in milliseconds.
    #[get(type(copy))]
    pub(crate) now_ms: f64,
    /// Total host events processed by this guest instance.
    #[get(type(copy))]
    pub(crate) event_count: u64,
    /// Total non-skipped display-list frames rendered by this guest instance.
    #[get(type(copy))]
    pub(crate) frame_count: u64,
    /// Total host LLM HTTP stream chunks received on the reattached `active_llm_stream_id` handle.
    #[get(type(copy))]
    pub(crate) reattached_llm_chunks: u64,
    /// Total host audio events received on the reattached `active_voice_call_stream_id` handle.
    #[get(type(copy))]
    pub(crate) reattached_voice_events: u64,
    /// Accumulated host tick delta in seconds forwarded into the next guest `render_guest_display_list_with_dt` call.
    #[get(type(copy))]
    pub(crate) pending_dt_secs: f32,
}
