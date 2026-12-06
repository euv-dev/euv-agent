/// Plugins Center page heading.
pub const PLG_PAGE_TITLE: &str = "Plugins";

/// Plugins Center subtitle explaining locked core plugins and dynamic import.
pub const PLG_PAGE_SUBTITLE: &str = "Manage core microkernel modules, toggle optional plugins live, or hot-import external plugin.json packs.";

/// Locked badge caption displayed on mandatory core plugins.
pub const PLG_BADGE_CORE_LOCKED: &str = "Core · Required";

/// Badge caption displayed on optional built-in plugins.
pub const PLG_BADGE_OPTIONAL: &str = "Optional";

/// Badge caption displayed on dynamically imported external plugins.
pub const PLG_BADGE_IMPORTED: &str = "Imported";

/// Toggle button label enabling a currently disabled optional plugin.
pub const PLG_BTN_ENABLE: &str = "Enable";

/// Toggle button label disabling a currently enabled optional plugin.
pub const PLG_BTN_DISABLE: &str = "Disable";

/// Action button label hot-reloading an imported external plugin.
pub const PLG_BTN_RELOAD: &str = "Reload";

/// Action button label uninstalling an imported external plugin.
pub const PLG_BTN_REMOVE: &str = "Remove";

/// One-click sample import button label for the Hello Wave sample plugin.
pub const PLG_BTN_SAMPLE_CMD: &str = "+ Sample Command";

/// One-click sample import button label for the read-only CLI tool bridge sample plugin.
pub const PLG_BTN_SAMPLE_CLI: &str = "+ Sample CLI Tool";

/// One-click sample import button label for the progressive skill pack sample plugin.
pub const PLG_BTN_SAMPLE_SKILL: &str = "+ Sample Skill Pack";

/// Filter tab label displaying every registered plugin.
pub const PLG_TAB_ALL: &str = "All";

/// Filter tab label displaying only mandatory locked core plugins.
pub const PLG_TAB_CORE: &str = "Core · Required";

/// Filter tab label displaying optional first-party plugins.
pub const PLG_TAB_OPTIONAL: &str = "Optional";

/// Filter tab label displaying dynamically imported external plugins.
pub const PLG_TAB_IMPORTED: &str = "Imported";

/// Search input placeholder filtering plugins by name, identifier, command, or tool.
pub const PLG_SEARCH_PLACEHOLDER: &str = "Search plugins, commands, tools, or categories...";

/// Dynamic Import Studio card heading.
pub const PLG_STUDIO_TITLE: &str = "Dynamic Plugin Import Studio";

/// Dynamic Import Studio card subtitle.
pub const PLG_STUDIO_SUBTITLE: &str = "Hot-import external plugin.json packs from a folder, paste raw manifest JSON, or launch a 1-click sample.";

/// Local folder path field label inside the Dynamic Import Studio.
pub const PLG_FIELD_PATH_LABEL: &str = "Local Plugin Folder or plugin.json Path";

/// Local folder path input placeholder inside the Dynamic Import Studio.
pub const PLG_FIELD_PATH_PLACEHOLDER: &str =
    "~/.euv-agent/plugins/my-plugin or /path/to/plugin.json";

/// Action button label importing a plugin from the entered local directory or manifest path.
pub const PLG_BTN_IMPORT_FOLDER: &str = "Import Folder";

/// Raw manifest JSON field label inside the Dynamic Import Studio.
pub const PLG_FIELD_JSON_LABEL: &str = "Raw plugin.json Manifest";

/// Raw manifest JSON textarea placeholder inside the Dynamic Import Studio.
pub const PLG_FIELD_JSON_PLACEHOLDER: &str = "Paste a plugin.json manifest or click a sample generator above to test dynamic import in 1 second...";

/// Action button label importing the raw manifest JSON from the editor.
pub const PLG_BTN_IMPORT_JSON: &str = "Import JSON";

/// Secondary button label clearing the raw manifest JSON editor.
pub const PLG_BTN_CLEAR_JSON: &str = "Clear";

/// Secondary action button label jumping straight into an enabled plugin's view.
pub const PLG_BTN_OPEN_VIEW: &str = "Open View";

/// Header button label refreshing live plugin registry snapshots.
pub const PLG_BTN_REFRESH: &str = "Refresh";

pub(crate) const PLG_KPI_CORE_LABEL: &str = "Core Locked";

pub(crate) const PLG_KPI_CORE_CAPTION: &str = "Mandatory · Always ON";

pub(crate) const PLG_KPI_OPT_LABEL: &str = "Optional Active";

pub(crate) const PLG_KPI_OPT_CAPTION: &str = "Live toggleable";

pub(crate) const PLG_KPI_IMP_LABEL: &str = "Imported";

pub(crate) const PLG_KPI_IMP_CAPTION: &str = "Dynamic plugin.json";

pub(crate) const PLG_KPI_CAP_LABEL: &str = "Active Surface";

pub(crate) const PLG_KPI_CAP_CAPTION: &str = "Commands & LLM tools";

pub(crate) const PLG_STUDIO_SAMPLES_LABEL: &str = "1-Click Sample Templates";

pub(crate) const PLG_EMPTY_TITLE: &str = "No matching plugins";

pub(crate) const PLG_EMPTY_DESC: &str = "Try clearing the search query, switching filter tabs, or click + Sample Command above to hot-import a dynamic plugin.";

pub(crate) const PLG_ERR_EMPTY_PATH: &str =
    "Enter a local plugin folder or plugin.json path first.";

pub(crate) const PLG_ERR_EMPTY_JSON: &str =
    "Paste a plugin.json manifest or click a 1-click sample template first.";

pub(crate) const PLG_STATUS_ON: &str = "ON";

pub(crate) const PLG_STATUS_OFF: &str = "OFF";

pub(crate) const PLG_LOCKED_A11Y_SUFFIX: &str = "is a required core plugin and cannot be disabled";

pub(crate) const PLG_ORIGIN_CORE: &str = "Core";

pub(crate) const PLG_ORIGIN_BUILTIN: &str = "Built-in";

pub(crate) const PLG_CHIP_THEME_PACK: &str = "Theme Pack";

pub(crate) const PLG_CAT_CORE: &str = "Core";

pub(crate) const PLG_CAT_WORKSPACE: &str = "Workspace";

pub(crate) const PLG_CAT_AUTOMATION: &str = "Automation";

pub(crate) const PLG_CAT_ORCHESTRATION: &str = "Orchestration";

pub(crate) const PLG_CAT_KNOWLEDGE: &str = "Knowledge";

pub(crate) const PLG_CAT_INTEGRATION: &str = "Integration";

pub(crate) const PLG_CAT_APPEARANCE: &str = "Appearance";

pub(crate) const PLG_CAT_CUSTOM: &str = "Custom";

pub(crate) const PLG_ERR_MARKER_FAILED: &str = "failed";

pub(crate) const PLG_ERR_MARKER_ERROR: &str = "error";

pub(crate) const PLG_ERR_MARKER_LOCKED: &str = "locked";

pub(crate) const PLG_ERR_MARKER_INVALID: &str = "invalid";

pub(crate) const PLG_ERR_MARKER_MISSING: &str = "not found";

pub(crate) const PLG_ERR_MARKER_ENTER: &str = "enter a ";

pub(crate) const PLG_ERR_MARKER_PASTE: &str = "paste a ";

pub(crate) const PLG_MAX_WIDTH_DEFAULT_PX: f32 = 1040.0;

pub(crate) const PLG_SWITCH_WIDTH_PX: f32 = 38.0;

pub(crate) const PLG_SWITCH_HEIGHT_PX: f32 = 20.0;

pub(crate) const PLG_SWITCH_THUMB_PX: f32 = 14.0;

pub(crate) const PLG_ICON_TILE_PX: f32 = 36.0;

pub(crate) const PLG_TEXTAREA_HEIGHT_PX: f32 = 112.0;
