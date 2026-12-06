pub(crate) const SWARM_NAME: &str = "Antigravity Swarm";

pub(crate) const SWARM_DESC: &str = "Multi-agent Antigravity Swarm orchestration, worker kanban, and shared @mention message board.";

pub(crate) const SWARM_ICON: &str = "network";

pub(crate) const SWARM_VIEW_TITLE: &str = "Swarm";

pub(crate) const CMD_SWARM: &str = "/swarm";

pub(crate) const CMD_SWARM_USAGE: &str = "/swarm [status|add <name>|post <msg>|kill <name>]";

pub(crate) const CMD_SWARM_DESC: &str =
    "Open the Antigravity Swarm orchestration board and manage workers.";

pub(crate) const TOOL_SWARM_STATUS: &str = "swarm_status";

pub(crate) const TOOL_SWARM_STATUS_DESC: &str =
    "Inspect active swarm workers, models, and message board sequence.";

pub(crate) const TOOL_SWARM_ADD: &str = "swarm_add";

pub(crate) const TOOL_SWARM_ADD_DESC: &str =
    "Spawn a new worker agent on the shared swarm message board.";

pub(crate) const TOOL_SWARM_POST: &str = "swarm_post";

pub(crate) const TOOL_SWARM_POST_DESC: &str =
    "Post an @mention update or deliverable to the shared swarm board.";

pub(crate) const TOOL_SWARM_KILL: &str = "swarm_kill";

pub(crate) const TOOL_SWARM_KILL_DESC: &str = "Terminate a completed or stuck swarm worker.";

pub(crate) const SCHEMA_SWARM_ADD: &str = r#"{"type":"object","properties":{"name":{"type":"string"},"brief":{"type":"string"}},"required":["name","brief"]}"#;

pub(crate) const SCHEMA_SWARM_POST: &str =
    r#"{"type":"object","properties":{"text":{"type":"string"}},"required":["text"]}"#;

pub(crate) const SCHEMA_SWARM_KILL: &str =
    r#"{"type":"object","properties":{"name":{"type":"string"}},"required":["name"]}"#;

pub(crate) const CALLOUT_SWARM_TITLE: &str = "Antigravity Swarm";

pub(crate) const SWARM_DEFAULT_SUBCMD: &str = "status";

pub(crate) const JSON_KEY_NAME: &str = "name";

pub(crate) const JSON_KEY_TEXT: &str = "text";
