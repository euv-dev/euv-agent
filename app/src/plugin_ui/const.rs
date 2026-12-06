/// Fallback title shown when a dynamic plugin view cannot be resolved.
pub const PUI_FALLBACK_TITLE: &str = "Plugin View";

/// Badge label shown on first-party built-in plugin views.
pub const PUI_BADGE_BUILTIN: &str = "Built-in";

/// Badge label shown on dynamically imported external plugin views.
pub const PUI_BADGE_IMPORTED: &str = "Imported";

/// Action button label hot-reloading an external dynamic plugin in place.
pub const PUI_BTN_RELOAD: &str = "Reload";

/// Section heading for clickable quick slash commands contributed by a dynamic plugin.
pub const PUI_SEC_COMMANDS: &str = "Quick Commands";

/// Section heading for live dynamic UI cards emitted by a plugin.
pub const PUI_SEC_OUTPUTS: &str = "Live Plugin Canvas";

/// Hint caption shown before a plugin view has emitted any custom blocks.
pub const PUI_EMPTY_HINT: &str =
    "Run an action above or invoke this plugin from Chat to populate live native GPU cards.";

/// Memory workbench section title.
pub const PUI_MEM_WORKBENCH_TITLE: &str = "Long-Term Memory Controls";

/// Memory add-fact field label.
pub const PUI_MEM_ADD_LABEL: &str = "Add Memory Fact";

/// Memory add-fact input placeholder.
pub const PUI_MEM_ADD_PLACEHOLDER: &str =
    "Store a user preference, project rule, or reusable playbook...";

/// Memory add-fact primary action button label.
pub const PUI_MEM_BTN_REMEMBER: &str = "Remember";

/// Memory recall search field label.
pub const PUI_MEM_RECALL_LABEL: &str = "Search Memory";

/// Memory recall input placeholder.
pub const PUI_MEM_RECALL_PLACEHOLDER: &str = "Recall stored facts or playbooks by keyword...";

/// Memory recall action button label.
pub const PUI_MEM_BTN_RECALL: &str = "Recall";

/// Memory refresh action button label.
pub const PUI_MEM_BTN_REFRESH: &str = "Refresh Memory";

/// DeepSearch workbench section title.
pub const PUI_DS_WORKBENCH_TITLE: &str = "Workspace Multi-Source DeepSearch";

/// DeepSearch query input placeholder.
pub const PUI_DS_QUERY_PLACEHOLDER: &str =
    "Search workspace symbols, files, contracts, or error paths...";

/// DeepSearch primary execute button label.
pub const PUI_DS_BTN_RUN: &str = "Run DeepSearch";

/// Replay & Evals workbench section title.
pub const PUI_RPL_WORKBENCH_TITLE: &str = "Execution Ledger & Agent Evals";

/// Replay refresh ledger primary button label.
pub const PUI_RPL_BTN_REFRESH: &str = "Refresh Ledger";

/// Replay evals scorecard button label.
pub const PUI_RPL_BTN_EVALS: &str = "Run Evals Scorecard";

/// Replay record evaluation button label.
pub const PUI_RPL_BTN_RECORD: &str = "Record Eval";

/// Replay evaluation suite input placeholder.
pub const PUI_RPL_SUITE_PLACEHOLDER: &str = "Eval suite name (e.g. microkernel-smoke)";

/// Replay evaluation score input placeholder.
pub const PUI_RPL_SCORE_PLACEHOLDER: &str = "Score (0-100)";

pub(crate) const PUI_CMD_REMEMBER_PREFIX: &str = "/remember ";

pub(crate) const PUI_CMD_RECALL_PREFIX: &str = "/recall ";

pub(crate) const PUI_CMD_MEMORY_LIST: &str = "/memory";

pub(crate) const PUI_CMD_DEEPSEARCH_PREFIX: &str = "/deepsearch ";

pub(crate) const PUI_CMD_REPLAY_SHOW: &str = "/replay";

pub(crate) const PUI_CMD_EVALS_SHOW: &str = "/evals";

pub(crate) const PUI_CMD_EVALS_ADD_PREFIX: &str = "/evals add ";

pub(crate) const PUI_DS_QUICK_LABEL: &str = "Quick Workspace Queries";

pub(crate) const PUI_DS_SAMPLE_1: &str = "PluginRegistry";

pub(crate) const PUI_DS_SAMPLE_2: &str = "UserPreferences";

pub(crate) const PUI_DS_SAMPLE_3: &str = "DynamicUiBlock";

pub(crate) const PUI_EMPTY_TITLE: &str = "Ready for Live Output";

pub(crate) const PUI_RPL_RECORD_LABEL: &str = "Record Evaluation Score";

pub(crate) const PUI_RPL_DEFAULT_SCORE: &str = "95";

pub(crate) const PUI_MAX_WIDTH_DEFAULT_PX: f32 = 1040.0;

pub(crate) const PUI_HEADER_ICON_PX: f32 = 40.0;

pub(crate) const PUI_FALLBACK_VP_HEIGHT_PX: f32 = 720.0;
