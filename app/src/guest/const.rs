/// Binary magic prefix for serialized `AgentHotSwapStateV1` payloads.
pub const AGENT_HOT_SWAP_MAGIC: [u8; 4] = *b"EAHS";

/// Current schema version for `AgentHotSwapStateV1`.
pub const AGENT_HOT_SWAP_SCHEMA_V1: u32 = 1;

/// Default locale tag used by `AgentGuestApp` when host locale is unset.
pub const AGENT_GUEST_DEFAULT_LOCALE: &str = "en";

/// Default active center view route used when `AgentHotSwapStateV1` is constructed cleanly.
pub const AGENT_GUEST_DEFAULT_ROUTE: &str = "core.chat";

/// Custom event channel navigating `AgentGuestApp` to a view identifier payload.
pub const AGENT_GUEST_CHANNEL_NAVIGATE: &str = "navigate";

/// Custom event channel switching `AgentGuestApp` to a conversation thread ID payload.
pub const AGENT_GUEST_CHANNEL_SELECT_THREAD: &str = "select_thread";

/// Custom event channel updating the active composer draft text inside `AgentGuestApp`.
pub const AGENT_GUEST_CHANNEL_SET_DRAFT: &str = "set_draft";

/// Custom event channel updating the active model profile ID inside `AgentGuestApp`.
pub const AGENT_GUEST_CHANNEL_SET_MODEL: &str = "set_model";

/// Custom event channel switching `AgentGuestApp` locale to a UTF-8 tag payload.
pub const AGENT_GUEST_CHANNEL_LOCALE: &str = "locale";

/// Custom event channel toggling light/dark theme mode inside `AgentGuestApp`.
pub const AGENT_GUEST_CHANNEL_TOGGLE_THEME: &str = "toggle_theme";

/// Custom event channel rebinding live `(llm_stream_id, voice_call_stream_id)` little-endian `u64` handles.
pub const AGENT_GUEST_CHANNEL_BIND_STREAMS: &str = "bind_streams";

/// Maximum UTF-8 string byte length accepted inside a decoded `AgentHotSwapStateV1` field.
pub(crate) const AGENT_HOT_SWAP_MAX_STR_BYTES: usize = 65_536;

/// Maximum route stack depth accepted inside a decoded `AgentHotSwapStateV1` snapshot.
pub(crate) const AGENT_HOT_SWAP_MAX_ROUTE_STACK: usize = 64;

/// Diagnostic field name for oversized string fields during snapshot decode.
pub(crate) const AGENT_GUEST_FIELD_SNAPSHOT_STR: &str = "agent_snapshot_str";

/// Diagnostic field name for oversized route stack arrays during snapshot decode.
pub(crate) const AGENT_GUEST_FIELD_ROUTE_STACK: &str = "agent_route_stack";

/// Diagnostic field name for invalid theme mode preference tags.
pub(crate) const AGENT_GUEST_FIELD_THEME_MODE_PREF: &str = "theme_mode_pref";

/// Stream category tag for host-managed LLM HTTP streams preserved across hot-swaps.
pub(crate) const AGENT_GUEST_STREAM_KIND_HTTP: &str = "http";

/// Stream category tag for host-managed realtime voice call audio streams preserved across hot-swaps.
pub(crate) const AGENT_GUEST_STREAM_KIND_AUDIO: &str = "audio";

/// Header brand prefix rendered by `AgentGuestApp`.
pub(crate) const AGENT_GUEST_UI_BRAND: &str = "Euv Agent";

/// Status badge text rendered in the `AgentGuestApp` topbar.
pub(crate) const AGENT_GUEST_UI_BADGE_ACTIVE: &str = "Full-App Hot Update Active";

/// Topbar height in logical pixels for the guest display-list shell.
pub(crate) const AGENT_GUEST_UI_TOPBAR_HEIGHT: f32 = 52.0;

/// Sidebar width in logical pixels on desktop viewports.
pub(crate) const AGENT_GUEST_UI_SIDEBAR_WIDTH: f32 = 224.0;

/// Breakpoint width in logical pixels above which `AgentGuestApp` renders its sidebar.
pub(crate) const AGENT_GUEST_UI_DESKTOP_BREAKPOINT: f32 = 768.0;

/// Ordered navigation views rendered in the `AgentGuestApp` sidebar.
pub(crate) const AGENT_GUEST_NAV_VIEWS: [(&str, &str); 6] = [
    ("core.chat", "Chat"),
    ("core.explorer", "Explorer"),
    ("core.skills", "Skills"),
    ("core.plugins", "Plugins"),
    ("core.swarm", "Swarm"),
    ("core.settings", "Settings"),
];
