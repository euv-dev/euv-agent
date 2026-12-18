use super::*;

/// Fluent prop setters and declarative rendering for [`DynamicUiBlockView`].
impl DynamicUiBlockView {
    /// Binds the [`DynamicUiBlock`] payload fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `DynamicUiBlock` - Validated dynamic UI block specification.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn block(mut self, value: DynamicUiBlock) -> Self {
        self.set_block(Some(value));
        self
    }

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

    /// Renders the dynamic UI block into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted native `euv-ui` scene node handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let (Some(block), Some(state)) = (self.try_get_block(), self.try_get_state()) else {
            return view! { fragment {} };
        };
        let block_owned: DynamicUiBlock = block.clone();
        let state_owned: AgentClientState = state.clone();
        let tokens: ThemeTokens = self.get_tokens();
        let host_style: Style = style! {
            Width::Min(Length::Number(0.0))
            Flex::Shrink(FlexFactor::None)
        };
        let content_fn = move || render_dynamic_ui_block(&block_owned, &state_owned, tokens);
        let mut boundary: EuvErrorBoundary =
            EuvErrorBoundary::new(EB_NAME_DYNAMIC_BLOCK.to_string(), tokens).content(content_fn);
        let _: &mut EuvErrorBoundary = boundary.set_style(Some(host_style));
        boundary.mount()
    }
}

/// Fluent prop setters and declarative rendering for [`ApprovalGateCard`].
impl ApprovalGateCard {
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

    /// Renders the approval gate card into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted approval gate card root handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let Some(state) = self.try_get_state() else {
            return view! { fragment {} };
        };
        render_approval_gate_card(
            self.get_approval_id(),
            self.get_title(),
            self.get_command_or_path(),
            self.get_risk_summary(),
            self.get_allow_yolo_shortcut(),
            state,
            self.get_tokens(),
        )
    }
}

/// Fluent prop setters and declarative rendering for [`PendingApprovalDock`].
impl PendingApprovalDock {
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

    /// Renders the pending approval dock into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted approval dock container handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let Some(state) = self.try_get_state() else {
            return view! { fragment {} };
        };
        render_pending_approval_dock(state, self.get_tokens())
    }
}

/// Declarative rendering for [`StreamingUiPlaceholder`].
impl StreamingUiPlaceholder {
    /// Renders the streaming UI placeholder card into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted placeholder card handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        render_streaming_ui_placeholder(
            self.get_tag(),
            self.get_bytes_received(),
            self.get_tokens(),
        )
    }
}

/// Fluent prop setters and declarative rendering for [`WebviewSurfaceCard`].
impl WebviewSurfaceCard {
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

    /// Renders the webview surface launch card into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted webview surface card handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let Some(state) = self.try_get_state() else {
            return view! { fragment {} };
        };
        render_webview_surface_card(
            self.get_title(),
            self.get_url(),
            self.get_height_px(),
            state,
            self.get_tokens(),
        )
    }
}

/// Fluent prop setters and declarative rendering for [`LiveEuvAppView`].
impl LiveEuvAppView {
    /// Binds the declarative [`EuvDynamicNode`] root fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `EuvDynamicNode` - Root dynamic node specification.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn root(mut self, value: EuvDynamicNode) -> Self {
        self.set_root(Some(value));
        self
    }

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

    /// Renders the live sandboxed dynamic app into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted live app root handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let (Some(root), Some(state)) = (self.try_get_root(), self.try_get_state()) else {
            return view! { fragment {} };
        };
        let app_id: String = self.get_app_id().clone();
        let title: String = self.get_title().clone();
        let initial_state: BTreeMap<String, Value> = self.get_initial_state().clone();
        let root_owned: EuvDynamicNode = root.clone();
        let handlers: BTreeMap<String, Vec<DynamicLogicOp>> = self.get_handlers().clone();
        let state_owned: AgentClientState = state.clone();
        let tokens: ThemeTokens = self.get_tokens();
        let host_style: Style = style! {
            Width::Min(Length::Number(0.0))
            Flex::Shrink(FlexFactor::None)
        };
        let content_fn = move || -> NodeId {
            render_live_euv_app(
                &app_id,
                &title,
                &initial_state,
                &root_owned,
                &handlers,
                &state_owned,
                tokens,
            )
        };
        let mut boundary: EuvErrorBoundary =
            EuvErrorBoundary::new(EB_NAME_LIVE_EUV_APP.to_string(), tokens).content(content_fn);
        let _: &mut EuvErrorBoundary = boundary.set_style(Some(host_style));
        boundary.mount()
    }
}
