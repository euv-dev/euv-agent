/// Top uppercase VS Code sidebar title for the Code Explorer pane.
pub const EXP_TREE_PANE_TITLE: &str = "EXPLORER";

/// Placeholder text for the compact VS Code Explorer file search input.
pub const EXP_TREE_FILTER_PLACEHOLDER: &str = "Filter files...";

/// Empty-state label shown when the file filter matches zero workspace files.
pub const EXP_TREE_NO_MATCHES: &str = "No matching files";

/// Footer label when no file is selected yet.
pub const EXP_FOOTER_NO_FILE: &str = "Click any file to view (read-only)";

/// Toolbar button accessible label to refresh the workspace directory tree.
pub const EXP_BTN_REFRESH: &str = "Refresh Explorer";

/// Modal button accessible label dismissing the read-only Code Viewer overlay.
pub const EXP_BTN_CLOSE_MODAL: &str = "Close";

/// Read-only status badge displayed in the Code Viewer modal header.
pub const EXP_BADGE_READ_ONLY: &str = "Read-only";

/// Segmented tab label for read-only Eva syntax-highlighted code viewer.
pub const EXP_MODE_PREVIEW: &str = "Code";

/// Segmented tab label for read-only Git diff viewer.
pub const EXP_MODE_DIFF: &str = "Diff";

/// Overlay stack registration name for the read-only Code Viewer modal.
pub const EXP_CODE_MODAL_OVERLAY_NAME: &str = "CodeViewerModal";

/// Overlay stack registration name for the safe-area Mobile Files Explorer drawer.
pub const EXP_MOBILE_FILES_OVERLAY_NAME: &str = "MobileFilesDrawer";

/// Accessible dialog label for the read-only Code Viewer modal.
pub const EXP_CODE_MODAL_A11Y: &str = "Read-only Code and Diff Viewer";

/// Accessible dialog label for the Mobile Files Explorer drawer.
pub const EXP_MOBILE_FILES_A11Y: &str = "Mobile Files Explorer Drawer";

/// Empty-state heading when no file is currently selected for viewing.
pub const EXP_EMPTY_TITLE: &str = "Select a file from Explorer";

/// Empty-state description guiding read-only code and diff inspection.
pub const EXP_EMPTY_DESC: &str = "Click any file in the Explorer tree to inspect syntax-highlighted code or review Git diffs (read-only)";

/// Empty-state heading when no Git diff has been computed yet.
pub const EXP_DIFF_EMPTY_TITLE: &str = "No diff available";

/// Empty-state description for the read-only Git diff viewer.
pub const EXP_DIFF_EMPTY_DESC: &str =
    "Select a tracked file in the Explorer tree to inspect working-tree changes against HEAD";

/// Maximum logical width of the wide adaptive read-only Code Viewer modal dialog (`1480px`).
pub const EXP_CODE_MODAL_MAX_WIDTH: f32 = 1480.0;

/// Compact header pill label toggling the inline workspace directory switcher.
pub const EXP_WS_BTN_SWITCH: &str = "Switch";

/// Accessible label for toggling the inline workspace directory switcher bar.
pub const EXP_WS_A11Y_SWITCH: &str = "Switch Workspace Directory";

/// Placeholder text for the inline workspace directory path input.
pub const EXP_WS_INPUT_PLACEHOLDER: &str = "/path/to/workspace";

/// Button label applying the entered workspace directory path.
pub const EXP_WS_BTN_OPEN: &str = "Open";

/// Button label navigating to the parent directory (`..`).
pub const EXP_WS_BTN_PARENT: &str = "..";

/// Button label opening the native desktop directory picker.
pub const EXP_WS_BTN_BROWSE: &str = "Browse";

/// Section caption above clickable recent workspace directory chips.
pub const EXP_WS_RECENT_LABEL: &str = "Recent";

/// Relative parent directory argument passed to `switch_workspace_root`.
pub const EXP_WS_PARENT_PATH: &str = "..";

pub(crate) const EXP_EXT_RUST: [&str; 1] = ["rs"];

pub(crate) const EXP_EXT_CONFIG: [&str; 8] =
    ["toml", "json", "yaml", "yml", "lock", "ini", "cfg", "env"];

pub(crate) const EXP_EXT_DOCS: [&str; 4] = ["md", "txt", "rst", "adoc"];

pub(crate) const EXP_EXT_SCRIPT: [&str; 5] = ["sh", "bash", "zsh", "py", "rb"];

pub(crate) const EXP_EXT_WEB: [&str; 8] = ["ts", "tsx", "js", "jsx", "html", "css", "scss", "svg"];

pub(crate) const EXP_EXT_CODE: [&str; 11] = [
    "c", "h", "cpp", "cc", "go", "java", "kt", "swift", "zig", "wgsl", "sql",
];

pub(crate) const EXP_EXT_IMAGE: [&str; 9] = [
    "png", "jpg", "jpeg", "webp", "gif", "ico", "bmp", "wav", "mp3",
];

pub(crate) const EXP_SPECIAL_CONFIG_NAMES: [&str; 4] =
    ["makefile", "dockerfile", "justfile", ".gitignore"];

pub(crate) const EXP_SPECIAL_DOC_NAMES: [&str; 3] = ["readme", "license", "changelog"];

pub(crate) const EXP_TOP_BAR_HEIGHT_PX: f32 = 36.0;

pub(crate) const EXP_CODE_HDR_DESKTOP_H: f32 = 36.0;

pub(crate) const EXP_CODE_HDR_MOBILE_H: f32 = 40.0;

pub(crate) const EXP_SWITCH_PILL_H: f32 = 20.0;
