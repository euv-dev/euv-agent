/// Heading text for the right persistent Code Tree pane.
pub const EXP_TREE_PANE_TITLE: &str = "Files";

/// Placeholder text for the instant right-pane file search input.
pub const EXP_TREE_FILTER_PLACEHOLDER: &str = "Filter files...";

/// Empty-state label shown when the file filter matches zero workspace files.
pub const EXP_TREE_NO_MATCHES: &str = "No matching files";

/// Disclosure marker rendered for expanded directories in the Code Tree.
pub const EXP_DIR_OPEN_MARK: &str = "v";

/// Disclosure marker rendered for collapsed directories in the Code Tree.
pub const EXP_DIR_CLOSED_MARK: &str = ">";

/// Subtle bullet marker rendered for leaf file rows in the Code Tree.
pub const EXP_FILE_MARK: &str = "·";

/// Footer label when no file is selected yet.
pub const EXP_FOOTER_NO_FILE: &str = "Click any file to view (read-only)";

/// Toolbar button label to refresh the workspace directory tree.
pub const EXP_BTN_REFRESH: &str = "Sync";

/// Toolbar button label to open the Git Clone modal.
pub const EXP_BTN_CLONE: &str = "Clone";

/// Compact button label returning from Code view to Chat view.
pub const EXP_BTN_BACK_CHAT: &str = "<- Chat";

/// Read-only status badge displayed in the Code Viewer header.
pub const EXP_BADGE_READ_ONLY: &str = "Read-only";

/// Segmented tab label for read-only Eva syntax-highlighted code viewer.
pub const EXP_MODE_PREVIEW: &str = "Code";

/// Segmented tab label for read-only Git diff viewer.
pub const EXP_MODE_DIFF: &str = "Diff";

/// Empty-state heading when no file is currently selected for viewing.
pub const EXP_EMPTY_TITLE: &str = "Click any file in the code tree";

/// Empty-state description guiding read-only code and diff inspection.
pub const EXP_EMPTY_DESC: &str = "Select a source file on the right to inspect syntax-highlighted code or review Git diffs (read-only)";

/// Empty-state heading when no Git diff has been computed yet.
pub const EXP_DIFF_EMPTY_TITLE: &str = "No diff available";

/// Empty-state description for the read-only Git diff viewer.
pub const EXP_DIFF_EMPTY_DESC: &str =
    "Select a tracked file in the code tree to inspect working-tree changes against HEAD";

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
