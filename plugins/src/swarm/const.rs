pub(crate) const SWARM_NAME: &str = "Antigravity Swarm";
pub(crate) const SWARM_DESC: &str = "Multi-agent Antigravity Swarm orchestration, dynamic sub-agent profiles, async scheduling, and shared @mention message board.";
pub(crate) const SWARM_ICON: &str = "network";
pub(crate) const SWARM_VIEW_TITLE: &str = "Swarm";
pub(crate) const CMD_SWARM: &str = "/swarm";
pub(crate) const CMD_SWARM_USAGE: &str = "/swarm <task> | board | status | title <t> | stop";
pub(crate) const CMD_SWARM_DESC: &str =
    "Run Antigravity Swarm mode inline inside Chat and inspect the live board.";
pub(crate) const CMD_AGENT: &str = "/agent";
pub(crate) const CMD_AGENT_USAGE: &str = "/agent [list|add <name> <role>|template <researcher|coder|reviewer|verifier>|collab <targets> <goal>|tasks|cancel <task_id>]";
pub(crate) const CMD_AGENT_DESC: &str = "Configure sub-agent profiles, spawn async workers, and run multi-agent @mention collaboration.";
pub(crate) const TOOL_SWARM_STATUS: &str = "swarm_status";
pub(crate) const TOOL_SWARM_STATUS_DESC: &str =
    "Inspect active swarm workers, models, and message board sequence.";
pub(crate) const TOOL_SWARM_ADD: &str = "swarm_add";
pub(crate) const TOOL_SWARM_ADD_DESC: &str = "Spawn a new specialist worker agent on the shared swarm message board for multi-domain parallel work. Never delegate simple questions, single-file reads/edits, quick searches, or trivial 1-3 step tasks; execute those directly.";
pub(crate) const TOOL_SWARM_POST: &str = "swarm_post";
pub(crate) const TOOL_SWARM_POST_DESC: &str =
    "Post an @mention update or deliverable to the shared swarm board.";
pub(crate) const TOOL_SWARM_KILL: &str = "swarm_kill";
pub(crate) const TOOL_SWARM_KILL_DESC: &str = "Terminate a completed or stuck swarm worker.";
pub(crate) const TOOL_SUBAGENT_LIST_PROFILES: &str = "subagent_list_profiles";
pub(crate) const TOOL_SUBAGENT_LIST_PROFILES_DESC: &str =
    "List all configured and dynamically defined sub-agent profiles and collaboration limits.";
pub(crate) const TOOL_SUBAGENT_DEFINE: &str = "subagent_define";
pub(crate) const TOOL_SUBAGENT_DEFINE_DESC: &str = "Dynamically create or update a reusable sub-agent profile with role, model, workspace mode, and system prompt.";
pub(crate) const TOOL_SUBAGENT_SPAWN: &str = "subagent_spawn";
pub(crate) const TOOL_SUBAGENT_SPAWN_DESC: &str = "Spawn a configured or dynamic sub-agent onto the shared swarm roster and post its brief for substantial independent workstreams. Never delegate simple questions, single-file reads/edits, quick searches, or trivial 1-3 step tasks; handle those directly.";
pub(crate) const TOOL_SUBAGENT_SPAWN_ASYNC: &str = "subagent_spawn_async";
pub(crate) const TOOL_SUBAGENT_SPAWN_ASYNC_DESC: &str = "Dynamically create-if-missing and asynchronously dispatch a background sub-agent task for genuinely multi-domain parallel work or heavy exploratory research, returning its task_id immediately. Never spawn a background sub-agent for simple questions, single-file reads/edits, quick searches, or trivial 1-3 step tasks.";
pub(crate) const TOOL_SUBAGENT_WAIT: &str = "subagent_wait";
pub(crate) const TOOL_SUBAGENT_WAIT_DESC: &str = "Wait reactively (mode: all or any) with timeout_ms for asynchronous sub-agent tasks to finish and return their outputs.";
pub(crate) const TOOL_SUBAGENT_STATUS: &str = "subagent_status";
pub(crate) const TOOL_SUBAGENT_STATUS_DESC: &str =
    "Inspect all queued, running, completed, failed, and cancelled asynchronous sub-agent tasks.";
pub(crate) const TOOL_SUBAGENT_CANCEL: &str = "subagent_cancel";
pub(crate) const TOOL_SUBAGENT_CANCEL_DESC: &str =
    "Cooperatively cancel a queued or running asynchronous sub-agent task by task_id.";
pub(crate) const TOOL_SUBAGENT_MESSAGE: &str = "subagent_message";
pub(crate) const TOOL_SUBAGENT_MESSAGE_DESC: &str =
    "Send a peer-to-peer @mention collaboration message on the shared multi-agent message board.";
pub(crate) const TOOL_SUBAGENT_BOARD_READ: &str = "subagent_board_read";
pub(crate) const TOOL_SUBAGENT_BOARD_READ_DESC: &str =
    "Read chronological shared multi-agent board messages after an optional since_seq cursor.";
pub(crate) const SCHEMA_SWARM_ADD: &str = r#"{"type":"object","properties":{"name":{"type":"string"},"brief":{"type":"string"}},"required":["name","brief"]}"#;
pub(crate) const SCHEMA_SWARM_POST: &str =
    r#"{"type":"object","properties":{"text":{"type":"string"}},"required":["text"]}"#;
pub(crate) const SCHEMA_SWARM_KILL: &str =
    r#"{"type":"object","properties":{"name":{"type":"string"}},"required":["name"]}"#;
pub(crate) const SCHEMA_SUBAGENT_DEFINE: &str = r#"{"type":"object","properties":{"name":{"type":"string"},"role":{"type":"string"},"description":{"type":"string"},"system_prompt":{"type":"string"},"model_profile_id":{"type":"string"},"workspace_mode":{"type":"string","enum":["inherit","share","branch"]},"read_only":{"type":"boolean"},"can_delegate":{"type":"boolean"}},"required":["name"]}"#;
pub(crate) const SCHEMA_SUBAGENT_SPAWN: &str = r#"{"type":"object","properties":{"name":{"type":"string"},"brief":{"type":"string"},"role":{"type":"string"},"workspace_mode":{"type":"string","enum":["inherit","share","branch"]},"read_only":{"type":"boolean"}},"required":["name","brief"]}"#;
pub(crate) const SCHEMA_SUBAGENT_SPAWN_ASYNC: &str = r#"{"type":"object","properties":{"name":{"type":"string"},"brief":{"type":"string"},"role":{"type":"string"},"system_prompt":{"type":"string"},"model_profile_id":{"type":"string"},"workspace_mode":{"type":"string","enum":["inherit","share","branch"]},"read_only":{"type":"boolean"}},"required":["name","brief"]}"#;
pub(crate) const SCHEMA_SUBAGENT_WAIT: &str = r#"{"type":"object","properties":{"task_ids":{"type":"array","items":{"type":"string"}},"mode":{"type":"string","enum":["all","any"]},"timeout_ms":{"type":"integer"}},"required":["task_ids"]}"#;
pub(crate) const SCHEMA_SUBAGENT_CANCEL: &str =
    r#"{"type":"object","properties":{"task_id":{"type":"string"}},"required":["task_id"]}"#;
pub(crate) const SCHEMA_SUBAGENT_MESSAGE: &str = r#"{"type":"object","properties":{"from":{"type":"string"},"to":{"type":"string"},"text":{"type":"string"}},"required":["text"]}"#;
pub(crate) const SCHEMA_SUBAGENT_BOARD_READ: &str =
    r#"{"type":"object","properties":{"since_seq":{"type":"integer"},"limit":{"type":"integer"}}}"#;
pub(crate) const CALLOUT_SWARM_TITLE: &str = "Antigravity Swarm";
pub(crate) const CALLOUT_AGENT_TITLE: &str = "Sub-Agents & Multi-Agent Collaboration";
pub(crate) const SWARM_DEFAULT_SUBCMD: &str = "status";
pub(crate) const AGENT_SUBCMD_LIST: &str = "list";
pub(crate) const AGENT_SUBCMD_ADD: &str = "add";
pub(crate) const AGENT_SUBCMD_TEMPLATE: &str = "template";
pub(crate) const AGENT_SUBCMD_COLLAB: &str = "collab";
pub(crate) const AGENT_SUBCMD_TASKS: &str = "tasks";
pub(crate) const AGENT_SUBCMD_CANCEL: &str = "cancel";
pub(crate) const JSON_KEY_NAME: &str = "name";
pub(crate) const JSON_KEY_ROLE: &str = "role";
pub(crate) const JSON_KEY_DESCRIPTION: &str = "description";
pub(crate) const JSON_KEY_BRIEF: &str = "brief";
pub(crate) const JSON_KEY_SYSTEM_PROMPT: &str = "system_prompt";
pub(crate) const JSON_KEY_MODEL_PROFILE_ID: &str = "model_profile_id";
pub(crate) const JSON_KEY_WORKSPACE_MODE: &str = "workspace_mode";
pub(crate) const JSON_KEY_READ_ONLY: &str = "read_only";
pub(crate) const JSON_KEY_CAN_DELEGATE: &str = "can_delegate";
pub(crate) const JSON_KEY_TASK_ID: &str = "task_id";
pub(crate) const JSON_KEY_TASK_IDS: &str = "task_ids";
pub(crate) const JSON_KEY_MODE: &str = "mode";
pub(crate) const JSON_KEY_TIMEOUT_MS: &str = "timeout_ms";
pub(crate) const JSON_KEY_FROM: &str = "from";
pub(crate) const JSON_KEY_TO: &str = "to";
pub(crate) const JSON_KEY_TEXT: &str = "text";
pub(crate) const JSON_KEY_SINCE_SEQ: &str = "since_seq";
pub(crate) const JSON_KEY_LIMIT: &str = "limit";
pub(crate) const JSON_KEY_PARENT_THREAD_ID: &str = "parent_thread_id";
pub(crate) const SWARM_PLUGIN_DEFAULT_MODEL: &str = "active";
pub(crate) const SWARM_PLUGIN_DEFAULT_TS: &str = "now";
pub(crate) const SWARM_DEFAULT_ROLE: &str = "Specialist";
pub(crate) const TABLE_PROFILES_TITLE: &str = "Configured Sub-Agent Profiles";
pub(crate) const TABLE_TASKS_TITLE: &str = "Async Sub-Agent Tasks";
pub(crate) const COL_NAME: &str = "Name";
pub(crate) const COL_ROLE: &str = "Role";
pub(crate) const COL_WORKSPACE: &str = "Workspace";
pub(crate) const COL_POLICY: &str = "Policy";
pub(crate) const COL_MODEL: &str = "Model";
pub(crate) const COL_TASK_ID: &str = "Task ID";
pub(crate) const COL_STATE: &str = "State";
pub(crate) const COL_BRIEF: &str = "Brief";
pub(crate) const LABEL_READ_ONLY: &str = "Read-Only";
pub(crate) const LABEL_READ_WRITE: &str = "Read-Write";
pub(crate) const LABEL_INHERIT_MODEL: &str = "Inherit Active";
pub(crate) const DEFAULT_BOARD_READ_LIMIT: usize = 50;
pub(crate) const ERR_MISSING_AGENT_NAME: &str = "Usage: /agent add <name> <role> [prompt]";
pub(crate) const ERR_MISSING_TEMPLATE_KIND: &str =
    "Usage: /agent template <researcher|coder|reviewer|verifier>";
pub(crate) const ERR_MISSING_COLLAB_ARGS: &str = "Usage: /agent collab <targets> <goal>";
pub(crate) const ERR_MISSING_TASK_ID: &str = "Usage: /agent cancel <task_id>";
pub(crate) const ERR_EMPTY_BOARD_TEXT: &str = "Board message text cannot be empty.";
