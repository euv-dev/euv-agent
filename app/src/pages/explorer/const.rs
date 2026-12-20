use super::*;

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

/// Compiled-in zlib-compressed complete official `vscode-icons` 13.0.0 bundle (`vsicons-icon-theme.json`, VS Code language mappings, and all 1,664 `.svg` icons).
pub const AGENT_VSCODE_ICONS_BUNDLE_BYTES: &[u8] = VSCODE_ICONS_BUNDLE_BYTES;

/// Expected 4-byte magic header prefix (`"EVIC"`) of the embedded `vscode-icons` binary bundle.
pub const AGENT_VSCODE_ICONS_BUNDLE_MAGIC: [u8; 4] = *b"EVIC";

/// Binary format version of the embedded `vscode-icons` bundle.
pub const AGENT_VSCODE_ICONS_BUNDLE_VERSION: u32 = 1;

/// Embedded icon theme identifier passed to `VscodeIconTheme::from_manifest_json`.
pub const AGENT_VSCODE_ICONS_THEME_ID: &str = "vscode-icons";

/// Total number of official `.svg` icon files packed into `AGENT_VSCODE_ICONS_BUNDLE_BYTES`.
pub const AGENT_VSCODE_ICONS_EXPECTED_SVG_COUNT: usize = 1664;

#[cfg(target_arch = "wasm32")]
pub(crate) const EXP_EXT_RUST: [&str; 1] = ["rs"];

#[cfg(target_arch = "wasm32")]
pub(crate) const EXP_EXT_CONFIG: [&str; 8] =
    ["toml", "json", "yaml", "yml", "lock", "ini", "cfg", "env"];

#[cfg(target_arch = "wasm32")]
pub(crate) const EXP_EXT_DOCS: [&str; 4] = ["md", "txt", "rst", "adoc"];

#[cfg(target_arch = "wasm32")]
pub(crate) const EXP_EXT_SCRIPT: [&str; 5] = ["sh", "bash", "zsh", "py", "rb"];

#[cfg(target_arch = "wasm32")]
pub(crate) const EXP_EXT_WEB: [&str; 8] = ["ts", "tsx", "js", "jsx", "html", "css", "scss", "svg"];

#[cfg(target_arch = "wasm32")]
pub(crate) const EXP_EXT_CODE: [&str; 11] = [
    "c", "h", "cpp", "cc", "go", "java", "kt", "swift", "zig", "wgsl", "sql",
];

#[cfg(target_arch = "wasm32")]
pub(crate) const EXP_EXT_IMAGE: [&str; 9] = [
    "png", "jpg", "jpeg", "webp", "gif", "ico", "bmp", "wav", "mp3",
];

#[cfg(target_arch = "wasm32")]
pub(crate) const EXP_SPECIAL_CONFIG_NAMES: [&str; 4] =
    ["makefile", "dockerfile", "justfile", ".gitignore"];

#[cfg(target_arch = "wasm32")]
pub(crate) const EXP_SPECIAL_DOC_NAMES: [&str; 3] = ["readme", "license", "changelog"];
pub(crate) const EXP_TOP_BAR_HEIGHT_PX: f32 = 36.0;
pub(crate) const EXP_CODE_HDR_DESKTOP_H: f32 = 36.0;
pub(crate) const EXP_CODE_HDR_MOBILE_H: f32 = 40.0;
pub(crate) const EXP_SWITCH_PILL_H: f32 = 20.0;
pub(crate) const EXP_SEARCH_ICON_SIZE_PX: f32 = 16.0;
pub(crate) const EXP_PREVIEW_MAX_LINES: usize = 1_500;
pub(crate) const EXP_PREVIEW_MAX_BYTES: usize = 128 * 1024;
pub(crate) const EXP_PREVIEW_MAX_LINE_BYTES: usize = 2_048;
pub(crate) const EXP_PREVIEW_LINE_CLIP_SUFFIX: &str = " …";
pub(crate) const EXP_PREVIEW_BINARY_SENTINEL: &str = "__euv_preview_binary__";
pub(crate) const EXP_PREVIEW_ERROR_SENTINEL: &str = "__euv_preview_error__";
pub(crate) const EB_NAME_CODE_VIEWER: &str = "CodeViewerSurface";
pub(crate) const EXP_BYTES_UNIT_B: &str = "B";
pub(crate) const EXP_BYTES_UNIT_KIB: &str = "KiB";
pub(crate) const EXP_BYTES_UNIT_MIB: &str = "MiB";
pub(crate) const VSCODE_ICONS_BUNDLE_HEADER_LEN: usize = 8;
pub(crate) const VSCODE_ICONS_MANIFEST_DIST_DIR: &str = "dist";
pub(crate) const VSCODE_ICONS_MANIFEST_SRC_DIR: &str = "src";
pub(crate) const VSCODE_ICONS_SUBDIR_NAME: &str = "icons";
pub(crate) const VSCODE_ICONS_CACHE_THEME_DIR: &str = "vscode-icons-13.0.0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_ICONS_CACHE_ROOT_DIR: &str = ".euv-agent";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_ICONS_CACHE_SUBDIR: &str = "cache";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_ICONS_TEMP_DIR_NAME: &str = "euv-agent-vscode-icons-13.0.0";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_ICONS_ENV_AGENT_HOME: &str = "EUV_AGENT_HOME";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_ICONS_ENV_APP_FILES_DIR: &str = "EUV_AGENT_APP_FILES_DIR";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_ICONS_ENV_HOME: &str = "HOME";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_ICONS_ENV_USERPROFILE: &str = "USERPROFILE";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VSCODE_ICONS_TMP_EXT: &str = "tmp";
