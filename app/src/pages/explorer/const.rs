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

/// Maximum logical width of the wide read-only Code Viewer modal dialog (`1120px`).
pub const EXP_CODE_MODAL_MAX_WIDTH: f32 = 1120.0;
