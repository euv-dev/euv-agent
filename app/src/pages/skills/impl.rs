use super::*;

/// Fluent prop setters and declarative rendering for [`SkillsManagerSection`].
impl SkillsManagerSection {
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

    /// Renders the skills registry manager section into the ambient `euv` scene context.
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
        render_skills_manager_section(state, self.get_tokens())
    }
}
