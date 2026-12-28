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
        let view_id: String = self.get_view_id().clone();
        let state_owned: AgentClientState = state.clone();
        let tokens: ThemeTokens = self.get_tokens();
        let is_compact: bool = self.get_is_compact();
        let vp_height: f32 = self.get_vp_height();
        let host_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Height::Min(Length::Number(0.0))
        };
        let is_chat_view: bool = view_id.as_str() == VIEW_ID_CORE_CHAT;
        let content_fn = move || -> NodeId {
            render_plugin_view(&view_id, &state_owned, tokens, is_compact, vp_height)
        };
        let fallback_fn = move |record: &FaultRecord,
                                telemetry: ErrorBoundaryTelemetry,
                                retry: ErrorBoundaryRetryHandle|
              -> NodeId {
            let top_clearance: f32 = if is_chat_view {
                let ctx: Context = Context::current();
                compute_chat_error_boundary_top_clearance(
                    ctx.get_viewport_size().get_untracked(),
                    ctx.get_safe_area().get_untracked(),
                    ctx.get_platform(),
                )
            } else {
                SPACE_MD
            };
            mount_safe_error_boundary_fallback(record, telemetry, retry, tokens, top_clearance)
        };
        let mut boundary: EuvErrorBoundary =
            EuvErrorBoundary::new(EB_NAME_PLUGIN_VIEW.to_string(), tokens)
                .content(content_fn)
                .fallback(fallback_fn);
        let _: &mut EuvErrorBoundary = boundary.set_style(Some(host_style));
        boundary.mount()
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
        let state_owned: AgentClientState = state.clone();
        let view_id: String = self.get_view_id().clone();
        let tokens: ThemeTokens = self.get_tokens();
        let host_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Height::Min(Length::Number(0.0))
        };
        let content_fn = move || render_dynamic_plugin_view(&state_owned, &view_id, tokens);
        let mut boundary: EuvErrorBoundary =
            EuvErrorBoundary::new(EB_NAME_DYNAMIC_PLUGIN_VIEW.to_string(), tokens)
                .content(content_fn);
        let _: &mut EuvErrorBoundary = boundary.set_style(Some(host_style));
        boundary.mount()
    }
}
