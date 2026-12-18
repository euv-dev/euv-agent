use super::*;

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
}
