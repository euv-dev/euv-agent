/// Right pane view identifier contributed by `builtin.explorer`.
pub const VIEW_ID_BUILTIN_EXPLORER_PANE: &str = "builtin.explorer.pane";

/// Fullscreen code and diff viewer overlay identifier contributed by `builtin.explorer`.
pub const VIEW_ID_BUILTIN_EXPLORER_VIEWER: &str = "builtin.explorer.viewer";

pub(crate) const EXPLORER_NAME: &str = "Code Explorer & Diff";

pub(crate) const EXPLORER_DESC: &str = "VS Code-grade workspace tree, git decorations, syntax-highlighted code viewer, and fullscreen diff.";

pub(crate) const EXPLORER_ICON: &str = "folder-tree";

pub(crate) const EXPLORER_PANE_TITLE: &str = "Explorer";

pub(crate) const EXPLORER_VIEWER_TITLE: &str = "Code & Diff Viewer";

pub(crate) const CMD_DIFF: &str = "/diff";

pub(crate) const CMD_DIFF_USAGE: &str = "/diff [path]";

pub(crate) const CMD_DIFF_DESC: &str =
    "Open fullscreen git diff preview for the workspace or file.";

pub(crate) const CMD_LS: &str = "/ls";

pub(crate) const CMD_LS_USAGE: &str = "/ls [path]";

pub(crate) const CMD_LS_DESC: &str = "List files and directories inside the active workspace.";

pub(crate) const CMD_READ: &str = "/read";

pub(crate) const CMD_READ_USAGE: &str = "/read <path>";

pub(crate) const CMD_READ_DESC: &str = "Preview a workspace file in the syntax-highlighted viewer.";

pub(crate) const CMD_EDIT: &str = "/edit";

pub(crate) const CMD_EDIT_USAGE: &str = "/edit <path>";

pub(crate) const CMD_EDIT_DESC: &str = "Prepare a scoped file edit inside the active workspace.";

pub(crate) const CMD_SEARCH: &str = "/search";

pub(crate) const CMD_SEARCH_USAGE: &str = "/search <pattern>";

pub(crate) const CMD_SEARCH_DESC: &str = "Search workspace filenames and source lines.";

pub(crate) const TOOL_LIST_DIRECTORY: &str = "list_directory";

pub(crate) const TOOL_LIST_DIRECTORY_DESC: &str = "List entries in a workspace-relative directory.";

pub(crate) const TOOL_READ_FILE: &str = "read_file";

pub(crate) const TOOL_READ_FILE_DESC: &str = "Read text contents of a workspace-relative file.";

pub(crate) const TOOL_WRITE_FILE: &str = "write_file";

pub(crate) const TOOL_WRITE_FILE_DESC: &str =
    "Write or update text contents of a workspace-relative file.";

pub(crate) const TOOL_SEARCH_WORKSPACE: &str = "search_workspace";

pub(crate) const TOOL_SEARCH_WORKSPACE_DESC: &str =
    "Search text occurrences across workspace source files.";

pub(crate) const TOOL_GIT_DIFF: &str = "git_diff";

pub(crate) const TOOL_GIT_DIFF_DESC: &str =
    "Inspect uncommitted git diff for the active workspace.";

pub(crate) const SCHEMA_PATH_ARG: &str =
    r#"{"type":"object","properties":{"path":{"type":"string"}}}"#;

pub(crate) const SCHEMA_WRITE_ARG: &str = r#"{"type":"object","properties":{"path":{"type":"string"},"content":{"type":"string"}},"required":["path","content"]}"#;

pub(crate) const SCHEMA_QUERY_ARG: &str =
    r#"{"type":"object","properties":{"query":{"type":"string"}},"required":["query"]}"#;

pub(crate) const CALLOUT_EXPLORER_TITLE: &str = "Code Explorer";

pub(crate) const TARGET_WORKSPACE_ROOT: &str = "workspace root";

pub(crate) const JSON_KEY_PATH: &str = "path";

pub(crate) const JSON_KEY_QUERY: &str = "query";
