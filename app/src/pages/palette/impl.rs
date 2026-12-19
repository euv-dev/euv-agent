use super::*;

/// Fluent prop setters and declarative rendering for [`CommandPaletteBody`].
impl CommandPaletteBody {
    /// Binds the shared [`AgentClientState`] prop fluently for declarative `view!` mounting.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `AgentClientState` - Shared reactive client state.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn state(mut self, value: AgentClientState) -> Self {
        self.set_state(Some(value));
        self
    }

    /// Renders the unified command palette modal body into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let Some(state) = self.try_get_state() else {
            return view! { fragment {} };
        };
        render_command_palette_body(state, self.get_tokens())
    }

    /// Evaluates whether `haystack` matches `query` lexically or via bilingual [`PaletteSparseMatcher`] natural-language fallback.
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate text combining item title, description, and category metadata.
    /// - `&str` - Raw user search query.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the candidate matches the query.
    #[must_use]
    pub fn matches_query(haystack: &str, query: &str) -> bool {
        palette_fuzzy_matches(haystack, query)
    }
}
