use super::*;

/// Fluent prop setters and declarative rendering for [`AgentWorkspaceRoot`].
impl AgentWorkspaceRoot {
    /// Binds the shared [`AgentClientState`] prop fluently for declarative `view! { AgentWorkspaceRoot { state: ... } }` mounting.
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

    /// Renders the root adaptive workspace shell into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root workspace scene node handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let Some(state) = self.try_get_state() else {
            return view! { fragment {} };
        };
        render_agent_root(state)
    }
}

/// Lifecycle hooks enforcing `PageRetention::Freeze` and recording global mount, activate, and freeze telemetry for [`AgentWorkspaceRoot`].
impl Lifecycle for AgentWorkspaceRoot {
    /// Declares `PageRetention::Freeze` so workspace state and reactive scopes survive route suspension losslessly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `PageRetention` - Freeze retention policy.
    fn retention_policy(&self) -> PageRetention {
        PageRetention::Freeze
    }

    /// Records root workspace mount activity in the global [`WorkspaceRuntimeStore`].
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    /// - `NodeId` - Mounted root scene node handle.
    fn on_mount(&self, _node: NodeId) {
        let store_sig: Signal<WorkspaceRuntimeStore> =
            state!(global WorkspaceRuntimeStore = WorkspaceRuntimeStore::default());
        let mut next: WorkspaceRuntimeStore = store_sig.get_untracked();
        next.set_mount_count(next.get_mount_count().saturating_add(1));
        let _: bool = store_sig.set(next);
    }

    /// Records root workspace activation in the global [`WorkspaceRuntimeStore`].
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    /// - `NodeId` - Active root scene node handle.
    fn on_activate(&self, _node: NodeId) {
        let store_sig: Signal<WorkspaceRuntimeStore> =
            state!(global WorkspaceRuntimeStore = WorkspaceRuntimeStore::default());
        let mut next: WorkspaceRuntimeStore = store_sig.get_untracked();
        next.set_activate_count(next.get_activate_count().saturating_add(1));
        let _: bool = store_sig.set(next);
    }

    /// Records root workspace freeze suspension in the global [`WorkspaceRuntimeStore`].
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    /// - `NodeId` - Frozen root scene node handle.
    fn on_freeze(&self, _node: NodeId) {
        let store_sig: Signal<WorkspaceRuntimeStore> =
            state!(global WorkspaceRuntimeStore = WorkspaceRuntimeStore::default());
        let mut next: WorkspaceRuntimeStore = store_sig.get_untracked();
        next.set_freeze_count(next.get_freeze_count().saturating_add(1));
        let _: bool = store_sig.set(next);
    }
}
