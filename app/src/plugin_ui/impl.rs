use super::*;

/// Fluent prop setters and declarative rendering for [`PluginView`].
impl PluginView {
    /// Binds the shared [`AgentClientState`] prop fluently.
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

    /// Renders the resolved center plugin view into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted native `euv-ui` plugin view node handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let Some(state) = self.try_get_state() else {
            return view! { fragment {} };
        };
        render_plugin_view(
            self.get_view_id(),
            state,
            self.get_tokens(),
            self.get_is_compact(),
            self.get_vp_height(),
        )
    }
}

/// Fluent prop setters and declarative rendering for [`DynamicPluginView`].
impl DynamicPluginView {
    /// Binds the shared [`AgentClientState`] prop fluently.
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

    /// Renders the resolved dynamic plugin view into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted scrollable dynamic plugin view handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let Some(state) = self.try_get_state() else {
            return view! { fragment {} };
        };
        render_dynamic_plugin_view(state, self.get_view_id(), self.get_tokens())
    }
}
