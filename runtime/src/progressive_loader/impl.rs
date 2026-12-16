use super::*;

/// Static associated API wrappers on `ProgressiveLoader`.
impl ProgressiveLoader {
    /// Performs Tier 0 metadata-only progressive discovery across mainstream agent rule and skill roots without loading bodies.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Workspace root directory to scan.
    /// - `Option<&Path>` - Optional user home directory for global user rules and skills (`None` keeps scan workspace-hermetic).
    ///
    /// # Returns
    ///
    /// - `ProgressiveContextState` - Discovered Tier 0 index with strictly zero built-ins and zero Tier 1 bodies loaded.
    #[must_use]
    pub fn scan_tier0_metadata(
        workspace_root: &Path,
        user_home: Option<&Path>,
    ) -> ProgressiveContextState {
        scan_tier0_metadata(workspace_root, user_home)
    }
}
