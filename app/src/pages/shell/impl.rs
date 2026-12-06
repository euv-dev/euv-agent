use super::*;

/// Declarative `#[component(retention = Freeze)]` lifecycle and render implementation for [`AgentPage`].
#[component(retention = Freeze)]
impl AgentPage {
    /// Renders the page corresponding to `self.get_path()`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted page scaffold handle.
    fn render(&self) -> NodeId {
        let live_tok: ThemeTokens = live_tokens_untracked(self.get_tokens());
        mount_route_by_name(self.get_path(), self.get_state(), live_tok)
    }
}
