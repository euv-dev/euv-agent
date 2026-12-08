/// Hidden completion sentinel emitted by an autonomous `/goal` turn only after verifying all criteria.
pub const GOAL_COMPLETE_MARKER: &str = "<!-- GOAL_COMPLETE -->";

/// Hidden cancellation sentinel emitted when a `/goal` run is explicitly aborted or unrecoverable.
pub const GOAL_CANCELLED_MARKER: &str = "<!-- GOAL_CANCELLED -->";

/// Default maximum autonomous audit-and-continue iterations for `/goal` mode.
pub const DEFAULT_GOAL_MAX_ITERATIONS: u32 = 12;

/// Upper bound on `/goal` iterations to prevent unbounded runaway loops.
pub const MAX_GOAL_ITERATIONS_CAP: u32 = 100;

/// Default cadence interval in seconds for `/loop` mode when no explicit duration is supplied.
pub const DEFAULT_LOOP_INTERVAL_SECS: u64 = 60;

/// Minimum allowed `/loop` cadence interval in seconds.
pub const MIN_LOOP_INTERVAL_SECS: u64 = 1;

/// Maximum allowed `/loop` cadence interval in seconds (24 hours).
pub const MAX_LOOP_INTERVAL_SECS: u64 = 86_400;

/// Default maximum run count for `/loop` mode (`0` means run continuously until `/loop stop`).
pub const DEFAULT_LOOP_MAX_ITERATIONS: u32 = 0;

/// Default board title assigned when starting an inline `/swarm` session without an explicit title.
pub const DEFAULT_SWARM_BOARD_TITLE: &str = "Swarm Session";

/// Canonical sender name used by the coordinator on the inline Swarm board.
pub const SWARM_BOARD_COORDINATOR_SENDER: &str = "coordinator";

/// Display label for a Swarm worker currently executing a turn.
pub const SWARM_WORKER_LABEL_WORKING: &str = "Working";

/// Display label for a Swarm worker parked and waiting on the board.
pub const SWARM_WORKER_LABEL_WAITING: &str = "Waiting";

/// Display label for a Swarm worker that has completed its deliverable.
pub const SWARM_WORKER_LABEL_DONE: &str = "Done";

/// Display label for a permanently terminated Swarm worker.
pub const SWARM_WORKER_LABEL_KILLED: &str = "Killed";

/// Display badge label for default standard chat execution mode.
pub const CHAT_MODE_LABEL_STANDARD: &str = "Standard";

/// Display badge label for inline `/swarm` multi-agent coordination mode.
pub const CHAT_MODE_LABEL_SWARM: &str = "Swarm";

/// Display badge label for autonomous `/goal` verification loop mode.
pub const CHAT_MODE_LABEL_GOAL: &str = "Goal";

/// Display badge label for recurring `/loop` scheduled prompt mode.
pub const CHAT_MODE_LABEL_LOOP: &str = "Loop";

/// Display badge label for read-only `/plan` architecture planning mode.
pub const CHAT_MODE_LABEL_PLAN: &str = "Plan";

/// Slash trigger activating or managing inline Antigravity Swarm mode inside Chat.
pub const CHAT_MODE_CMD_SWARM: &str = "/swarm";

/// Slash trigger activating or managing autonomous Goal verification mode inside Chat.
pub const CHAT_MODE_CMD_GOAL: &str = "/goal";

/// Slash trigger activating or managing recurring Loop prompt mode inside Chat.
pub const CHAT_MODE_CMD_LOOP: &str = "/loop";

/// Slash trigger activating or exiting read-only Plan mode inside Chat.
pub const CHAT_MODE_CMD_PLAN: &str = "/plan";

/// Suffix label appended to verified Goal mode badges.
pub(crate) const GOAL_BADGE_VERIFIED_SUFFIX: &str = "Verified";

/// Fallback summary text displayed for Plan mode when no explicit task objective was supplied.
pub(crate) const PLAN_DEFAULT_SUMMARY: &str = "Read-only planning mode active";

/// Compact seconds unit suffix for loop cadence formatting.
pub(crate) const LOOP_UNIT_SECONDS: &str = "s";

/// Compact minutes unit suffix for loop cadence formatting.
pub(crate) const LOOP_UNIT_MINUTES: &str = "m";

/// Compact hours unit suffix for loop cadence formatting.
pub(crate) const LOOP_UNIT_HOURS: &str = "h";
