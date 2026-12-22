use super::*;

/// Optional field accessors on [`WorkspaceSearchOptions`].
impl WorkspaceSearchOptions {
    /// Returns the optional workspace-relative subdirectory or file path scope.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Relative scope filter when provided.
    #[must_use]
    pub fn try_get_rel_path(&self) -> Option<&str> {
        let Self { rel_path, .. } = self;
        rel_path.as_deref()
    }

    /// Returns the optional workspace-relative glob filter.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Glob pattern filter when provided.
    #[must_use]
    pub fn try_get_glob(&self) -> Option<&str> {
        let Self { glob, .. } = self;
        glob.as_deref()
    }
}

/// Optional field accessors on [`WorkspaceSearchOutcome`].
impl WorkspaceSearchOutcome {
    /// Returns the optional advisory warning emitted when searching an un-scoped broad home or root directory.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Scope warning text when present.
    #[must_use]
    pub fn try_get_scope_warning(&self) -> Option<&str> {
        let Self { scope_warning, .. } = self;
        scope_warning.as_deref()
    }
}

/// Static associated API wrappers on `WorkspaceTools`.
impl WorkspaceTools {
    /// Computes a read-only [`FileDiffPayload`] comparing committed Git `HEAD` against `current_text` for `rel_path`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Workspace root directory.
    /// - `&str` - Workspace-relative POSIX file path.
    /// - `&str` - Current working-tree UTF-8 content on disk.
    ///
    /// # Returns
    ///
    /// - `FileDiffPayload` - Read-only diff payload between `HEAD` (or `current_text` when untracked) and `current_text`.
    #[must_use]
    pub fn compute_git_diff(
        workspace_root: &Path,
        rel_path: &str,
        current_text: &str,
    ) -> FileDiffPayload {
        compute_workspace_git_diff(workspace_root, rel_path, current_text)
    }

    /// Reads live `git status --porcelain=v1 --ignored=matching -uall` output for `workspace_root`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Workspace root directory.
    ///
    /// # Returns
    ///
    /// - `String` - Raw porcelain status lines, or empty string when not a Git repository.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn read_git_porcelain(workspace_root: &Path) -> String {
        read_workspace_git_porcelain(workspace_root)
    }

    /// WebAssembly stub returning an empty Git status string when native Git CLI is unavailable.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Workspace root directory (unused on WebAssembly).
    ///
    /// # Returns
    ///
    /// - `String` - Always returns an empty string on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn read_git_porcelain(_workspace_root: &Path) -> String {
        read_workspace_git_porcelain(_workspace_root)
    }

    /// Searches workspace text files for case-insensitive occurrences of `query` up to `max_hits`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Workspace root directory.
    /// - `&str` - Non-empty substring search query.
    /// - `usize` - Maximum number of matching lines returned.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<String>, String>` - Formatted `rel_path:line: content` hits.
    pub fn search_text(
        workspace_root: &Path,
        query: &str,
        max_hits: usize,
    ) -> Result<Vec<String>, String> {
        search_workspace_text(workspace_root, query, max_hits)
    }

    /// Searches workspace text files for case-insensitive occurrences of `query`, returning bounded `max_hits` lines alongside exact `total_matches` and `truncated` flag.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Workspace root directory.
    /// - `&str` - Non-empty substring search query.
    /// - `usize` - Maximum number of matching lines retained.
    ///
    /// # Returns
    ///
    /// - `Result<(Vec<String>, usize, bool), String>` - Tuple of `(hits, total_matches, truncated)`.
    pub fn search_text_counted(
        workspace_root: &Path,
        query: &str,
        max_hits: usize,
    ) -> Result<(Vec<String>, usize, bool), String> {
        search_workspace_text_counted(workspace_root, query, max_hits)
    }

    /// Searches workspace text files with strict workspace containment, optional relative path and glob filters, and wall-clock/file budgets.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Workspace root directory.
    /// - `&WorkspaceSearchOptions` - Scoped search parameters.
    ///
    /// # Returns
    ///
    /// - `Result<WorkspaceSearchOutcome, String>` - Bounded search results and scan telemetry.
    pub fn search_text_scoped(
        workspace_root: &Path,
        options: &WorkspaceSearchOptions,
    ) -> Result<WorkspaceSearchOutcome, String> {
        search_workspace_text_scoped(workspace_root, options)
    }

    /// Inspects metadata for a workspace-relative path strictly inside `workspace_root`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Workspace root directory.
    /// - `&str` - Workspace-relative path.
    ///
    /// # Returns
    ///
    /// - `Result<WorkspaceFileStat, String>` - Metadata snapshot or boundary error.
    pub fn stat_path(workspace_root: &Path, rel_path: &str) -> Result<WorkspaceFileStat, String> {
        stat_workspace_path(workspace_root, rel_path)
    }

    /// Extracts structural symbol and heading outline entries for a workspace source file.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Workspace root directory.
    /// - `&str` - Workspace-relative file path.
    /// - `usize` - Maximum outline items returned.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<WorkspaceOutlineEntry>, String>` - Ordered symbol/heading outline entries.
    pub fn outline_file(
        workspace_root: &Path,
        rel_path: &str,
        max_items: usize,
    ) -> Result<Vec<WorkspaceOutlineEntry>, String> {
        outline_workspace_file(workspace_root, rel_path, max_items)
    }
}
