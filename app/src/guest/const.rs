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

/// Custom event channel forwarding a mobile native scanned QR payload into the active guest WASM runtime.
pub const AGENT_GUEST_CHANNEL_MOBILE_QR_SCANNED: &str = "mobile_qr_scanned";

/// Custom event channel forwarding a mobile native picked attachment path into the active guest WASM runtime.
pub const AGENT_GUEST_CHANNEL_MOBILE_ATTACHMENT_PICKED: &str = "mobile_attachment_picked";

/// Custom event channel forwarding a mobile native picked workspace directory into the active guest WASM runtime.
pub const AGENT_GUEST_CHANNEL_MOBILE_WORKSPACE_PICKED: &str = "mobile_workspace_picked";

/// Custom event channel forwarding a mobile native captured vision frame (`source\nfacing\nbase64_jpeg`) into the active guest WASM runtime.
pub const AGENT_GUEST_CHANNEL_MOBILE_VISION_FRAME: &str = "mobile_vision_frame";

/// Optional binary extension magic prefix for extended `AgentHotSwapStateV1` continuity fields.
pub(crate) const AGENT_HOT_SWAP_EXT_MAGIC: [u8; 4] = *b"EGX2";

/// Maximum UTF-8 string byte length accepted inside a decoded `AgentHotSwapStateV1` field.
pub(crate) const AGENT_HOT_SWAP_MAX_STR_BYTES: usize = 65_536;

/// Maximum route stack depth accepted inside a decoded `AgentHotSwapStateV1` snapshot.
pub(crate) const AGENT_HOT_SWAP_MAX_ROUTE_STACK: usize = 64;

/// Maximum active-thread messages preserved inside a compact `AgentHotSwapStateV1` snapshot.
pub(crate) const AGENT_HOT_SWAP_MAX_MESSAGES: usize = 64;

/// Maximum pending attachment paths preserved inside an `AgentHotSwapStateV1` snapshot.
pub(crate) const AGENT_HOT_SWAP_MAX_ATTACHMENTS: usize = 32;

/// Maximum UTF-8 byte length preserved per individual message content inside `AgentHotSwapStateV1`.
pub(crate) const AGENT_HOT_SWAP_MAX_MSG_BYTES: usize = 16_384;

/// Diagnostic field name for oversized string fields during snapshot decode.
pub(crate) const AGENT_GUEST_FIELD_SNAPSHOT_STR: &str = "agent_snapshot_str";

/// Diagnostic field name for oversized route stack arrays during snapshot decode.
pub(crate) const AGENT_GUEST_FIELD_ROUTE_STACK: &str = "agent_route_stack";

/// Diagnostic field name for oversized route stack pane arrays during snapshot decode.
pub(crate) const AGENT_GUEST_FIELD_ROUTE_PANES: &str = "agent_route_stack_panes";

/// Diagnostic field name for invalid mobile workspace pane discriminant tags.
pub(crate) const AGENT_GUEST_FIELD_MOBILE_PANE: &str = "agent_mobile_pane";

/// Diagnostic field name for oversized active thread message arrays during snapshot decode.
pub(crate) const AGENT_GUEST_FIELD_MESSAGES: &str = "agent_active_thread_messages";

/// Diagnostic field name for oversized pending attachment arrays during snapshot decode.
pub(crate) const AGENT_GUEST_FIELD_ATTACHMENTS: &str = "agent_pending_attachment_paths";

/// Diagnostic field name for invalid theme mode preference tags.
pub(crate) const AGENT_GUEST_FIELD_THEME_MODE_PREF: &str = "theme_mode_pref";

/// Stream category tag for host-managed LLM HTTP streams preserved across hot-swaps.
pub(crate) const AGENT_GUEST_STREAM_KIND_HTTP: &str = "http";

/// Stream category tag for host-managed realtime voice call audio streams preserved across hot-swaps.
pub(crate) const AGENT_GUEST_STREAM_KIND_AUDIO: &str = "audio";

/// JSON field key `schema_version` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_SCHEMA_VERSION: &str = "schema_version";

/// JSON field key `active_thread_id` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_ACTIVE_THREAD_ID: &str = "active_thread_id";

/// JSON field key `active_route` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_ACTIVE_ROUTE: &str = "active_route";

/// JSON field key `route_stack` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_ROUTE_STACK: &str = "route_stack";

/// JSON field key `active_model_profile_id` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_ACTIVE_MODEL_PROFILE_ID: &str = "active_model_profile_id";

/// JSON field key `composer_draft` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_COMPOSER_DRAFT: &str = "composer_draft";

/// JSON field key `theme_scheme_idx` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_THEME_SCHEME_IDX: &str = "theme_scheme_idx";

/// JSON field key `theme_mode_pref` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_THEME_MODE_PREF: &str = "theme_mode_pref";

/// JSON field key `locale` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_LOCALE: &str = "locale";

/// JSON field key `active_llm_stream_id` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_ACTIVE_LLM_STREAM_ID: &str = "active_llm_stream_id";

/// JSON field key `active_voice_call_stream_id` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_ACTIVE_VOICE_CALL_STREAM_ID: &str = "active_voice_call_stream_id";

/// JSON field key `chat_scroll_offset` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_CHAT_SCROLL_OFFSET: &str = "chat_scroll_offset";

/// JSON field key `active_overlay` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_ACTIVE_OVERLAY: &str = "active_overlay";

/// JSON field key `focused_target` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_FOCUSED_TARGET: &str = "focused_target";

/// JSON field key `route_stack_panes` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_ROUTE_STACK_PANES: &str = "route_stack_panes";

/// JSON field key `active_mobile_pane` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_ACTIVE_MOBILE_PANE: &str = "active_mobile_pane";

/// JSON field key `workspace_root` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_WORKSPACE_ROOT: &str = "workspace_root";

/// JSON field key `active_thread_messages` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_ACTIVE_THREAD_MESSAGES: &str = "active_thread_messages";

/// JSON field key `pending_attachment_paths` for [`AgentHotSwapStateV1`].
pub(crate) const AGENT_HS_JSON_PENDING_ATTACHMENT_PATHS: &str = "pending_attachment_paths";

/// JSON field key `role` for compact [`AgentHotSwapMessageV1`] entries.
pub(crate) const AGENT_HS_JSON_MSG_ROLE: &str = "role";

/// JSON field key `author` for compact [`AgentHotSwapMessageV1`] entries.
pub(crate) const AGENT_HS_JSON_MSG_AUTHOR: &str = "author";

/// JSON field key `content` for compact [`AgentHotSwapMessageV1`] entries.
pub(crate) const AGENT_HS_JSON_MSG_CONTENT: &str = "content";
