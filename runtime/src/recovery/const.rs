/// Filename storing persisted cold-start interrupted task and terminal session checkpoints.
pub const COLD_START_RECOVERY_FILE_NAME: &str = "cold_start_recovery.json";

/// Temporary filename extension used for atomic cold-start recovery file writes.
pub const COLD_START_RECOVERY_TMP_EXT: &str = "json.tmp";

/// Maximum persisted task checkpoints retained in [`ColdStartRecoveryBundle`].
pub const COLD_START_RECOVERY_MAX_TASKS: usize = 32;

/// Maximum persisted terminal session checkpoints retained in [`ColdStartRecoveryBundle`].
pub const COLD_START_RECOVERY_MAX_TERMINALS: usize = 16;

/// Maximum command history lines retained per persisted [`TerminalSessionCheckpoint`].
pub const COLD_START_RECOVERY_MAX_CMD_HISTORY: usize = 64;

/// Maximum output tail lines retained per persisted [`TerminalSessionCheckpoint`].
pub const COLD_START_RECOVERY_MAX_OUTPUT_TAIL: usize = 128;

/// Maximum persisted sub-agent delivery watermarks retained in [`ColdStartRecoveryBundle`].
pub const COLD_START_RECOVERY_MAX_WATERMARKS: usize = 64;
