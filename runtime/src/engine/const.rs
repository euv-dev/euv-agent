/// Maximum synchronization events retained in the in-memory ring buffer.
pub const MAX_SYNC_EVENTS: usize = 512;

/// Default coordinator model identifier stored on a new Swarm session.
pub const DEFAULT_SWARM_MODEL: &str = "coordinator-default";

/// Default local device identifier prefix when none is explicitly configured.
pub const DEFAULT_LOCAL_DEVICE_ID: &str = "local-node";

/// Default display name for a newly initialized runtime engine.
pub const DEFAULT_LOCAL_DISPLAY_NAME: &str = "euv-agent Node";

/// Timestamp format string used across runtime audit logs and peer sync events.
pub const RUNTIME_TS_FORMAT: &str = "%H:%M:%S";

/// Message returned when a pending operation is rejected by the user.
pub const MSG_APPROVAL_REJECTED: &str = "Operation rejected by user";

/// Error returned when a pending approval identifier cannot be found.
pub const ERR_APPROVAL_NOT_FOUND: &str = "pending approval identifier not found";

/// Error returned when the internal runtime mutex is poisoned.
pub const ERR_RUNTIME_LOCK_POISONED: &str = "runtime state lock poisoned";

/// Message returned when a mutating operation is denied by policy.
pub const MSG_DENIED_BY_POLICY: &str = "Operation denied by active permission policy";

/// Message returned when an operation requires interactive approval or YOLO mode.
pub const MSG_AWAITING_APPROVAL: &str = "Operation queued awaiting approval or YOLO mode";
