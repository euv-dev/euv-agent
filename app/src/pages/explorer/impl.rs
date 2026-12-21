use super::*;

/// Embedded official `vscode-icons` bundle accessors for [`AgentEmbeddedVscodeIconsBundle`].
impl AgentEmbeddedVscodeIconsBundle {
    /// Decodes the compiled-in `vscode-icons` binary bundle rooted at `cache_root`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Cache root directory anchoring relative SVG icon paths.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Decoded embedded bundle, or `None` when the payload is malformed.
    #[must_use]
    pub fn decode_into(cache_root: &Path) -> Option<Self> {
        agent_decode_embedded_vscode_icons_bundle_into(cache_root)
    }

    /// Returns the process-wide lazily decoded embedded `vscode-icons` bundle.
    ///
    /// # Returns
    ///
    /// - `&'static Self` - Shared decoded bundle reference.
    #[must_use]
    pub fn shared() -> &'static Self {
        agent_embedded_vscode_icons_bundle()
    }

    /// Lazily writes a single resolved SVG icon from `&Self` to `svg_path` on native targets.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Decoded embedded bundle reference.
    /// - `&Path` - Resolved destination `.svg` icon path.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the SVG file is materialized on disk.
    #[must_use]
    pub fn materialize_icon(&self, svg_path: &Path) -> bool {
        materialize_vscode_icon_from_bundle(self, svg_path)
    }
}

/// Fluent prop setters and declarative rendering for [`CodeTreePane`].
impl CodeTreePane {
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

    /// Renders the workspace file tree pane into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted file tree pane root handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let Some(state) = self.try_get_state() else {
            return view! { fragment {} };
        };
        render_code_tree_pane(state, self.get_tokens())
    }
}

/// Fluent prop setters and declarative rendering for [`CodeEditorSurface`].
impl CodeEditorSurface {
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

    /// Renders the syntax-highlighted code editor surface into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted code editor surface root handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let Some(state) = self.try_get_state() else {
            return view! { fragment {} };
        };
        render_code_editor_surface(state, self.get_tokens(), self.get_is_mobile())
    }
}

/// Fluent prop setters and declarative rendering for [`CodeViewerModal`].
impl CodeViewerModal {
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

    /// Renders the mobile full-screen code viewer overlay into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted code viewer modal portal handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let Some(state) = self.try_get_state() else {
            return view! { fragment {} };
        };
        render_code_viewer_modal(state, self.get_tokens())
    }
}

/// Fluent prop setters and declarative rendering for [`MobileFilesDrawer`].
impl MobileFilesDrawer {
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

    /// Renders the mobile and tablet files explorer slide-over drawer into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted files drawer portal handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let Some(state) = self.try_get_state() else {
            return view! { fragment {} };
        };
        render_mobile_files_drawer(state, self.get_tokens())
    }
}
