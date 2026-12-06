/// Top uppercase VS Code sidebar title for the Code Explorer pane.
pub const EXP_TREE_PANE_TITLE: &str = "EXPLORER";

/// Placeholder text for the compact VS Code Explorer file search input.
pub const EXP_TREE_FILTER_PLACEHOLDER: &str = "Filter files...";

/// Empty-state label shown when the file filter matches zero workspace files.
pub const EXP_TREE_NO_MATCHES: &str = "No matching files";

/// Footer label when no file is selected yet.
pub const EXP_FOOTER_NO_FILE: &str = "Click any file to view (read-only)";

/// Toolbar button label to refresh the workspace directory tree.
pub const EXP_BTN_REFRESH: &str = "Sync";

/// Toolbar button label to open the Git Clone modal.
pub const EXP_BTN_CLONE: &str = "Clone";

/// Modal button label dismissing the read-only Code Viewer overlay.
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

/// Modal title for cloning a remote or local Git repository.
pub const EXP_CLONE_MODAL_TITLE: &str = "Clone Git Repository";

/// Field label for Git repository URL.
pub const EXP_FIELD_URL_LABEL: &str = "Repository URL";

/// Field placeholder for Git repository URL.
pub const EXP_FIELD_URL_PLACEHOLDER: &str = "https://github.com/org/repo.git";

/// Field label for optional destination directory.
pub const EXP_FIELD_DIR_LABEL: &str = "Destination Directory (optional)";

/// Field placeholder for optional destination directory.
pub const EXP_FIELD_DIR_PLACEHOLDER: &str = "Leave empty for repository name";

/// Primary modal confirm button label for cloning.
pub const EXP_BTN_CLONE_CONFIRM: &str = "Clone Repository";

/// Outline modal cancel button label.
pub const EXP_BTN_CANCEL: &str = "Cancel";

/// Official VS Code Explorer row height in logical pixels (`22px`).
pub const VSC_TREE_ROW_HEIGHT: f32 = 22.0;

/// Official VS Code Explorer base left padding in logical pixels (`8px`).
pub const VSC_TREE_BASE_PAD_LEFT: f32 = 8.0;

/// Official VS Code Explorer indentation width per depth level in logical pixels (`12px`).
pub const VSC_TREE_INDENT_STEP: f32 = 12.0;

/// Official VS Code Explorer chevron and file icon square size in logical pixels (`16px`).
pub const VSC_TREE_ICON_SIZE: f32 = 16.0;

/// Official VS Code Explorer label font size in logical pixels (`13px`).
pub const VSC_TREE_FONT_SIZE: f32 = 13.0;

/// Official VS Code Explorer uppercase section header font size in logical pixels (`11px`).
pub const VSC_TREE_HEADER_FONT_SIZE: f32 = 11.0;

/// Maximum logical width of the wide read-only Code Viewer modal dialog (`1120px`).
pub const EXP_CODE_MODAL_MAX_WIDTH: f32 = 1120.0;

/// VS Code Light Modern sidebar background (`#F8F8F8`).
pub const VSC_LIGHT_BG: u32 = 0xF8F8F8;

/// VS Code Light Modern sidebar hairline border (`#E5E5E5`).
pub const VSC_LIGHT_BORDER: u32 = 0xE5E5E5;

/// VS Code Light Modern foreground text (`#3B3B3B`).
pub const VSC_LIGHT_FG: u32 = 0x3B3B3B;

/// VS Code Light Modern muted/chevron foreground (`#616161`).
pub const VSC_LIGHT_MUTED: u32 = 0x616161;

/// VS Code Light Modern row hover background (`#F2F2F2`).
pub const VSC_LIGHT_HOVER_BG: u32 = 0xF2F2F2;

/// VS Code Light Modern active selected row background (`#0060C0`).
pub const VSC_LIGHT_ACTIVE_BG: u32 = 0x0060C0;

/// VS Code Light Modern active selected row border (`#005FB8`).
pub const VSC_LIGHT_ACTIVE_BORDER: u32 = 0x005FB8;

/// VS Code Light Modern tree indent guide stroke (`#D3D3D3`).
pub const VSC_LIGHT_GUIDE: u32 = 0xD3D3D3;

/// VS Code Light Modern closed folder icon tint (`#6E7781`).
pub const VSC_LIGHT_FOLDER_ICON: u32 = 0x6E7781;

/// VS Code Light Modern open folder icon tint (`#4B5563`).
pub const VSC_LIGHT_FOLDER_OPEN_ICON: u32 = 0x4B5563;

/// VS Code Dark Modern sidebar background (`#181818`).
pub const VSC_DARK_BG: u32 = 0x181818;

/// VS Code Dark Modern sidebar hairline border (`#2B2B2B`).
pub const VSC_DARK_BORDER: u32 = 0x2B2B2B;

/// VS Code Dark Modern foreground text (`#CCCCCC`).
pub const VSC_DARK_FG: u32 = 0xCCCCCC;

/// VS Code Dark Modern WCAG-safe muted foreground (`#9D9D9D`).
pub const VSC_DARK_MUTED: u32 = 0x9D9D9D;

/// VS Code Dark Modern disclosure chevron foreground (`#C5C5C5`).
pub const VSC_DARK_CHEVRON: u32 = 0xC5C5C5;

/// VS Code Dark Modern row hover background (`#2A2D2E`).
pub const VSC_DARK_HOVER_BG: u32 = 0x2A2D2E;

/// VS Code Dark Modern active selected row background (`#04395E`).
pub const VSC_DARK_ACTIVE_BG: u32 = 0x04395E;

/// VS Code Dark Modern active selected row focus border (`#0078D4`).
pub const VSC_DARK_ACTIVE_BORDER: u32 = 0x0078D4;

/// VS Code Dark Modern tree indent guide stroke (`#404040`).
pub const VSC_DARK_GUIDE: u32 = 0x404040;

/// VS Code Dark Modern closed folder icon tint (`#90A4AE`).
pub const VSC_DARK_FOLDER_ICON: u32 = 0x90A4AE;

/// VS Code Dark Modern open folder icon tint (`#B0BEC5`).
pub const VSC_DARK_FOLDER_OPEN_ICON: u32 = 0xB0BEC5;

/// Pure white foreground for active VS Code selection rows in both Light and Dark themes (`#FFFFFF`).
pub const VSC_ACTIVE_FG: u32 = 0xFFFFFF;

/// File icon accent for Rust sources in Light Modern (`#CE422B`).
pub const VSC_ICON_RUST_LIGHT: u32 = 0xCE422B;

/// File icon accent for Rust sources in Dark Modern (`#DEA584`).
pub const VSC_ICON_RUST_DARK: u32 = 0xDEA584;

/// File icon accent for TOML/config manifests in Light Modern (`#6E7781`).
pub const VSC_ICON_TOML_LIGHT: u32 = 0x6E7781;

/// File icon accent for TOML/config manifests in Dark Modern (`#9DA5B4`).
pub const VSC_ICON_TOML_DARK: u32 = 0x9DA5B4;

/// File icon accent for JSON files in Light Modern (`#B08800`).
pub const VSC_ICON_JSON_LIGHT: u32 = 0xB08800;

/// File icon accent for JSON files in Dark Modern (`#E5C07B`).
pub const VSC_ICON_JSON_DARK: u32 = 0xE5C07B;

/// File icon accent for Markdown files in Light Modern (`#0969DA`).
pub const VSC_ICON_MD_LIGHT: u32 = 0x0969DA;

/// File icon accent for Markdown files in Dark Modern (`#519ABA`).
pub const VSC_ICON_MD_DARK: u32 = 0x519ABA;

/// File icon accent for TypeScript/JavaScript files in Light Modern (`#3178C6`).
pub const VSC_ICON_TS_LIGHT: u32 = 0x3178C6;

/// File icon accent for TypeScript/JavaScript files in Dark Modern (`#4FC1FF`).
pub const VSC_ICON_TS_DARK: u32 = 0x4FC1FF;

/// File icon accent for Python files in Light Modern (`#3572A5`).
pub const VSC_ICON_PY_LIGHT: u32 = 0x3572A5;

/// File icon accent for Python files in Dark Modern (`#4B8BBE`).
pub const VSC_ICON_PY_DARK: u32 = 0x4B8BBE;

/// File icon accent for YAML files in Light Modern (`#C92A2A`).
pub const VSC_ICON_YAML_LIGHT: u32 = 0xC92A2A;

/// File icon accent for YAML files in Dark Modern (`#E06C75`).
pub const VSC_ICON_YAML_DARK: u32 = 0xE06C75;

/// File icon accent for Shell scripts in Light Modern (`#2B8A3E`).
pub const VSC_ICON_SH_LIGHT: u32 = 0x2B8A3E;

/// File icon accent for Shell scripts in Dark Modern (`#89D185`).
pub const VSC_ICON_SH_DARK: u32 = 0x89D185;

/// Extension suffix `.rs`.
pub const VSC_EXT_RS: &str = ".rs";

/// Extension suffix `.toml`.
pub const VSC_EXT_TOML: &str = ".toml";

/// Extension suffix `.json`.
pub const VSC_EXT_JSON: &str = ".json";

/// Extension suffix `.md`.
pub const VSC_EXT_MD: &str = ".md";

/// Extension suffix `.ts`.
pub const VSC_EXT_TS: &str = ".ts";

/// Extension suffix `.tsx`.
pub const VSC_EXT_TSX: &str = ".tsx";

/// Extension suffix `.js`.
pub const VSC_EXT_JS: &str = ".js";

/// Extension suffix `.jsx`.
pub const VSC_EXT_JSX: &str = ".jsx";

/// Extension suffix `.py`.
pub const VSC_EXT_PY: &str = ".py";

/// Extension suffix `.yml`.
pub const VSC_EXT_YML: &str = ".yml";

/// Extension suffix `.yaml`.
pub const VSC_EXT_YAML: &str = ".yaml";

/// Extension suffix `.sh`.
pub const VSC_EXT_SH: &str = ".sh";
