use super::*;

/// Fluent prop setters and declarative rendering for [`ChatPanel`].
impl ChatPanel {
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

    /// Renders the chat stage panel into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted chat stage column handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let Some(state) = self.try_get_state() else {
            return view! { fragment {} };
        };
        render_chat_panel(
            state,
            self.get_tokens(),
            self.get_is_compact(),
            self.get_vp_height(),
        )
    }
}

/// Fluent prop setters and declarative rendering for [`AgentCallTopologyPanel`].
impl AgentCallTopologyPanel {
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

    /// Renders the interactive agent call topology graph panel into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted topology panel container handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let Some(state) = self.try_get_state() else {
            return view! { fragment {} };
        };
        render_agent_call_topology_panel(
            self.get_graph(),
            state,
            self.get_is_compact(),
            self.get_tokens(),
        )
    }
}

/// Fluent prop setters and declarative rendering for [`TopologyFullscreenModal`].
impl TopologyFullscreenModal {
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

    /// Renders the fullscreen live Agent Call Topology viewer into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted fullscreen topology overlay handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let Some(state) = self.try_get_state() else {
            return view! { fragment {} };
        };
        render_topology_fullscreen_modal(state, self.get_tokens())
    }
}

/// Zero-allocation [`fmt::Write`] implementation for [`HasherFmtSink`].
impl fmt::Write for HasherFmtSink<'_> {
    /// Streams formatted UTF-8 slices directly into the inner [`DefaultHasher`].
    ///
    /// # Arguments
    ///
    /// - `&Self` - Sink instance holding the mutable hasher reference.
    /// - `&str` - Formatted UTF-8 chunk emitted by `write!`.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Always `Ok(())`.
    fn write_str(&mut self, chunk: &str) -> fmt::Result {
        let Self { hasher } = self;
        hasher.write(chunk.as_bytes());
        Ok(())
    }
}
