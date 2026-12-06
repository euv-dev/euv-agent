/// Canonical roster name for the swarm coordinator.
pub const SWARM_COORDINATOR_NAME: &str = "coordinator";

/// Reserved coordinator name prefix forbidden for spawned workers.
pub const SWARM_COORDINATOR_PREFIX: &str = "coordinator-";

/// Reserved broadcast target name forbidden for spawned workers.
pub const SWARM_RESERVED_ALL: &str = "all";

/// Maximum length of any swarm member name including numeric suffix.
pub const SWARM_MAX_MEMBER_NAME_LEN: usize = 24;

/// Maximum number of shared board messages retained per swarm session.
pub const SWARM_MAX_BOARD_MESSAGES: usize = 512;

/// Workspace mode tag for shared working copy inheritance.
pub const SWARM_WS_INHERIT: &str = "inherit";

/// Workspace mode tag for isolated working copy sharing repository object storage.
pub const SWARM_WS_SHARE: &str = "share";

/// Workspace mode tag for isolated git branch clone workspace.
pub const SWARM_WS_BRANCH: &str = "branch";

/// Display label for waiting swarm member state.
pub const SWARM_STATE_WAITING: &str = "Waiting";

/// Display label for actively working swarm member state.
pub const SWARM_STATE_WORKING: &str = "Working";

/// Display label for stopped revivable swarm member state.
pub const SWARM_STATE_STOPPED: &str = "Stopped";

/// Display label for permanently killed swarm member state.
pub const SWARM_STATE_KILLED: &str = "Killed";

/// Error when a non-coordinator attempts to rename the swarm.
pub const ERR_SWARM_COORDINATOR_ONLY_TITLE: &str = "only the coordinator may set the swarm title";

/// Error when a swarm member name is empty or exceeds 24 characters.
pub const ERR_SWARM_NAME_LENGTH: &str = "worker name must be 1 to 24 characters";

/// Error when a swarm member name contains disallowed characters or starts improperly.
pub const ERR_SWARM_NAME_CHARS: &str =
    "worker name must start with lowercase letter or digit and use only a-z, 0-9, -, _";

/// Error when a swarm member name collides with a reserved identifier.
pub const ERR_SWARM_NAME_RESERVED: &str =
    "worker name cannot be all, coordinator, or coordinator-*";

/// Error when attempting to spawn a worker with an already-existing roster name.
pub const ERR_SWARM_DUPLICATE_MEMBER: &str = "worker name already exists in swarm roster";

/// Error when referencing an unknown swarm member name.
pub const ERR_SWARM_MEMBER_NOT_FOUND: &str = "swarm member not found";

/// Error when a worker attempts to kill a member it did not spawn.
pub const ERR_SWARM_KILL_FORBIDDEN: &str = "worker may only kill helpers that it spawned";

/// Error when attempting to transition or revive a permanently killed worker.
pub const ERR_SWARM_MEMBER_KILLED: &str =
    "killed swarm worker cannot be revived; add a new worker instead";

/// Error when a brief or board message is empty.
pub const ERR_SWARM_EMPTY_BODY: &str = "swarm brief and board messages cannot be empty";

/// Default work group title created for newly spawned worker groups.
pub const SWARM_DEFAULT_GROUP_STATUS: &str = "active";
