/// Canonical JSON persistence filename for [`MemoryPlugin`] (`~/.euv-agent/memory.json`).
pub const MEMORY_STORE_FILE_NAME: &str = "memory.json";

/// Current schema version for `memory.json`.
pub const MEMORY_STORE_SCHEMA_VERSION: u32 = 1;

/// Sibling binary sidecar extension persisted alongside `memory.json`.
pub const MEMORY_ENGRAM_EXTENSION: &str = "engram";

pub(crate) const MEMORY_NAME: &str = "Long-Term Memory";
pub(crate) const MEMORY_DESC: &str = "Persistent long-term memory (~/.euv-agent/memory.json) for user preferences, facts, playbooks, and context recall.";
pub(crate) const MEMORY_ICON: &str = "brain";
pub(crate) const MEMORY_VIEW_TITLE: &str = "Memory";
pub(crate) const CMD_REMEMBER: &str = "/remember";
pub(crate) const CMD_REMEMBER_USAGE: &str = "/remember [preference|playbook|fact] <content>";
pub(crate) const CMD_REMEMBER_DESC: &str =
    "Persist a user preference, fact, or reusable playbook to long-term memory.";
pub(crate) const CMD_RECALL: &str = "/recall";
pub(crate) const CMD_RECALL_USAGE: &str = "/recall <query>";
pub(crate) const CMD_RECALL_DESC: &str = "Search and rank persisted memories matching a query.";
pub(crate) const CMD_FORGET: &str = "/forget";
pub(crate) const CMD_FORGET_USAGE: &str = "/forget <id|all>";
pub(crate) const CMD_FORGET_DESC: &str = "Delete a persisted memory entry by identifier.";
pub(crate) const CMD_MEMORY: &str = "/memory";
pub(crate) const CMD_MEMORY_USAGE: &str = "/memory [sleep]";
pub(crate) const CMD_MEMORY_DESC: &str =
    "Open the Long-Term Memory inspector, view persisted facts, or run sleep consolidation.";
pub(crate) const TOOL_MEMORY_REMEMBER: &str = "memory_remember";
pub(crate) const TOOL_MEMORY_REMEMBER_DESC: &str =
    "Store a durable fact, user preference, or playbook in long-term memory.";
pub(crate) const TOOL_MEMORY_RECALL: &str = "memory_recall";
pub(crate) const TOOL_MEMORY_RECALL_DESC: &str =
    "Retrieve relevant long-term memory entries matching a query.";
pub(crate) const TOOL_MEMORY_FORGET: &str = "memory_forget";
pub(crate) const TOOL_MEMORY_FORGET_DESC: &str = "Remove a stored memory entry by identifier.";
pub(crate) const SCHEMA_MEMORY_REMEMBER: &str = r#"{"type":"object","properties":{"content":{"type":"string"},"category":{"type":"string"}},"required":["content"]}"#;
pub(crate) const SCHEMA_MEMORY_RECALL: &str =
    r#"{"type":"object","properties":{"query":{"type":"string"}},"required":["query"]}"#;
pub(crate) const SCHEMA_MEMORY_FORGET: &str =
    r#"{"type":"object","properties":{"id":{"type":"string"}},"required":["id"]}"#;
pub(crate) const MEMORY_ID_PREFIX: &str = "mem-";
pub(crate) const CATEGORY_FACT: &str = "fact";
pub(crate) const CATEGORY_PREFERENCE: &str = "preference";
pub(crate) const CATEGORY_PLAYBOOK: &str = "playbook";
pub(crate) const PREFIX_PREFERENCE: &str = "preference:";
pub(crate) const PREFIX_PLAYBOOK: &str = "playbook:";
pub(crate) const PREFIX_FACT: &str = "fact:";
pub(crate) const ARG_ALL: &str = "all";
pub(crate) const CALLOUT_MEMORY_TITLE: &str = "Long-Term Memory";
pub(crate) const METRIC_MEMORY_TITLE: &str = "Memory Store Summary";
pub(crate) const TABLE_MEMORY_TITLE: &str = "Persisted Memory Entries";
pub(crate) const TABLE_RECALL_TITLE: &str = "Recalled Memories";
pub(crate) const METRIC_LABEL_TOTAL: &str = "Total Memories";
pub(crate) const METRIC_LABEL_PREFS: &str = "Preferences";
pub(crate) const METRIC_LABEL_PLAYBOOKS: &str = "Playbooks";
pub(crate) const METRIC_LABEL_MATCHES: &str = "Matches";
pub(crate) const DELTA_PERSISTED: &str = "memory.json";
pub(crate) const DELTA_USER_RULES: &str = "Preferences";
pub(crate) const DELTA_REUSABLE: &str = "Playbooks";
pub(crate) const DELTA_RANKED: &str = "Ranked";
pub(crate) const COL_MEM_ID: &str = "ID";
pub(crate) const COL_MEM_CATEGORY: &str = "Category";
pub(crate) const COL_MEM_CONTENT: &str = "Content";
pub(crate) const COL_MEM_HITS: &str = "Recalls";
pub(crate) const COL_MEM_SCORE: &str = "Score";
pub(crate) const EMPTY_MEMORY_MSG: &str =
    "No memories persisted yet. Use /remember <fact> to store durable preferences or playbooks.";
pub(crate) const JSON_KEY_CONTENT: &str = "content";
pub(crate) const JSON_KEY_CATEGORY: &str = "category";
pub(crate) const JSON_KEY_MEMORY_QUERY: &str = "query";
pub(crate) const JSON_KEY_ID: &str = "id";
pub(crate) const SUBCMD_MEMORY_SLEEP: &str = "sleep";
pub(crate) const CALLOUT_MEMORY_CONFLICT_TITLE: &str = "Memory Conflict Detected";
pub(crate) const CALLOUT_MEMORY_GROUNDED_TITLE: &str = "Grounded Citation";
pub(crate) const MEMORY_GROUNDED_CITATION_SEP: &str = "; ";
pub(crate) const MEMORY_TRIPLE_RELATION_IS: &str = "is";
pub(crate) const ENGRAM_RECALL_MIN_SCORE_BPS: u16 = 1_500;
pub(crate) const ENGRAM_RECALL_SCORE_DIVISOR: u32 = 250;
pub(crate) const ENGRAM_GROUNDED_MATCH_BONUS: u32 = 15;
pub(crate) const ENGRAM_CONFIDENCE_PERCENT_DIVISOR: u16 = 100;
