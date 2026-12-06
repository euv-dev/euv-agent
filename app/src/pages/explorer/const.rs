/// Page title for the Code Workspace Explorer and Editor.
pub const EXP_PAGE_TITLE: &str = "Code Explorer & Editor";

/// Page subtitle explaining cross-device repository browsing, previewing, editing, and cloning.
pub const EXP_PAGE_SUBTITLE: &str = "Browse directory trees, syntax-preview source files, edit code atomically with diff inspection, and clone repositories on PC or Mobile";

/// Page eyebrow text.
pub const EXP_PAGE_EYEBROW: &str = "WORKSPACE FILESYSTEM & GIT";

/// Page badge label.
pub const EXP_PAGE_BADGE: &str = "Local / Peer";

/// Toolbar button refreshing the workspace directory tree.
pub const EXP_BTN_REFRESH: &str = "Refresh Tree";

/// Toolbar button opening the Git Clone modal.
pub const EXP_BTN_CLONE: &str = "Clone Repo";

/// Toolbar button computing a non-destructive live diff preview.
pub const EXP_BTN_DIFF: &str = "Preview Diff";

/// Toolbar button atomically saving the active editor buffer.
pub const EXP_BTN_SAVE: &str = "Save File";

/// Section title for the hierarchical directory explorer.
pub const EXP_SEC_TREE_TITLE: &str = "Directory Tree";

/// Section subtitle for the directory tree.
pub const EXP_SEC_TREE_SUB: &str =
    "Select any file node to load syntax-highlighted preview and editor buffer";

/// Section title for syntax-highlighted code preview.
pub const EXP_SEC_PREVIEW_TITLE: &str = "Syntax Preview";

/// Section subtitle for code preview.
pub const EXP_SEC_PREVIEW_SUB: &str =
    "Eva Light/Dark Bold syntax highlighting with line numbers, copy, and fullscreen";

/// Section title for inline source code editor and live diff.
pub const EXP_SEC_EDITOR_TITLE: &str = "Inline Code Editor & Diff";

/// Section subtitle for code editor.
pub const EXP_SEC_EDITOR_SUB: &str =
    "Edit source code on PC or Mobile and inspect before/after diffs before saving";

/// Placeholder inside the inline code editor textarea.
pub const EXP_EDITOR_PLACEHOLDER: &str =
    "Select a file from the Directory Tree to inspect and edit its contents...";

/// Empty preview heading before a file is selected.
pub const EXP_EMPTY_TITLE: &str = "No File Selected";

/// Empty preview guidance copy.
pub const EXP_EMPTY_DESC: &str =
    "Click a file in the Directory Tree or run /read <path> to preview source code.";

/// Git Clone modal dialog title.
pub const EXP_CLONE_MODAL_TITLE: &str = "Clone Git Repository";

/// Field label for Git repository URL input.
pub const EXP_FIELD_URL_LABEL: &str = "Repository URL or Local Path";

/// Placeholder for Git repository URL input.
pub const EXP_FIELD_URL_PLACEHOLDER: &str = "https://github.com/org/repo.git";

/// Field label for optional clone destination directory.
pub const EXP_FIELD_DIR_LABEL: &str = "Target Folder (Optional)";

/// Placeholder for optional clone destination directory.
pub const EXP_FIELD_DIR_PLACEHOLDER: &str = "my-repo";

/// Primary confirmation button inside the Git Clone modal.
pub const EXP_BTN_CLONE_CONFIRM: &str = "Clone Now";

/// Cancel button inside the Git Clone modal.
pub const EXP_BTN_CANCEL: &str = "Cancel";
