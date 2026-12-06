/// Heading text for the right persistent Code Tree pane.
pub const EXP_TREE_PANE_TITLE: &str = "Files";

/// Toolbar button label to refresh the workspace directory tree.
pub const EXP_BTN_REFRESH: &str = "Refresh";

/// Toolbar button label to open the Git Clone modal.
pub const EXP_BTN_CLONE: &str = "Clone";

/// Primary button label to save editor modifications atomically.
pub const EXP_BTN_SAVE: &str = "Save";

/// Compact button label returning from Code view to Chat view.
pub const EXP_BTN_BACK_CHAT: &str = "Chat";

/// Segmented tab label for Eva syntax-highlighted code preview.
pub const EXP_MODE_PREVIEW: &str = "Preview";

/// Segmented tab label for inline source code editor.
pub const EXP_MODE_EDIT: &str = "Edit";

/// Segmented tab label for unified code diff viewer.
pub const EXP_MODE_DIFF: &str = "Diff";

/// Placeholder text for inline code editor textarea.
pub const EXP_EDITOR_PLACEHOLDER: &str =
    "Select a file from the right code tree to inspect or edit...";

/// Empty-state heading when no file is currently selected for preview.
pub const EXP_EMPTY_TITLE: &str = "Click any file in the code tree";

/// Empty-state description guiding code inspection and editing.
pub const EXP_EMPTY_DESC: &str = "Select a source file on the right to preview syntax-highlighted code, edit inline, or inspect unified diffs";

/// Empty-state heading when no diff has been computed yet.
pub const EXP_DIFF_EMPTY_TITLE: &str = "No unsaved diff yet";

/// Empty-state description for the diff viewer.
pub const EXP_DIFF_EMPTY_DESC: &str =
    "Switch to Edit mode and modify the file to preview live unified diffs before saving";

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
