/// Prefix assigned to newly allocated conversation thread identifiers.
pub const SESSION_THREAD_ID_PREFIX: &str = "thread-";

/// Prefix assigned to newly allocated conversation message identifiers.
pub const SESSION_MSG_ID_PREFIX: &str = "msg-";

/// Analytics storage filename inside the persistent data directory.
pub(crate) const FILE_ANALYTICS_JSON: &str = "analytics.json";

/// Voice models subdirectory name inside the persistent data directory.
pub(crate) const DIR_VOICE_MODELS: &str = "voice-models";

/// Snapshot label used automatically immediately before `/clear`.
pub(crate) const SNAPSHOT_LABEL_BEFORE_CLEAR: &str = "Before clear";

/// Snapshot label used automatically immediately before `/compact`.
pub(crate) const SNAPSHOT_LABEL_BEFORE_COMPACT: &str = "Before compact";

/// Default prefix for newly created custom model profile identifiers.
pub(crate) const CUSTOM_PROFILE_ID_PREFIX: &str = "custom-";

/// Diagnostic returned when attempting to dispatch a turn without any configured model profile.
pub(crate) const ERR_NO_ACTIVE_MODEL_PROFILE: &str = "No model provider profile is configured; run `/model set <base_url> <model_id> [api_key]` first";

/// Diagnostic returned when switching to a thread ID that does not exist.
pub(crate) const ERR_THREAD_NOT_FOUND: &str = "Conversation thread not found";

/// Diagnostic returned when attempting to delete the sole remaining conversation thread.
pub(crate) const ERR_CANNOT_DELETE_LAST_THREAD: &str =
    "Cannot delete the last remaining conversation thread";

/// Diagnostic returned when `/retry` has no failed checkpoint or previous user prompt to retry.
pub(crate) const ERR_NOTHING_TO_RETRY: &str = "No previous turn available to retry";

/// Diagnostic returned when `/compact` has too few messages to compact.
pub(crate) const ERR_NOTHING_TO_COMPACT: &str = "Conversation has too few messages to compact";

/// Diagnostic returned when explicitly requesting `FullAccess` or `Disabled` sandbox mode without confirmation.
pub(crate) const ERR_SANDBOX_CONFIRM_REQUIRED: &str =
    "Explicit confirmation is required to enable `full_access` or `disabled` sandbox mode";
