use super::*;

/// Fluent prop setters and declarative rendering for [`AnalyticsDashboardView`].
impl AnalyticsDashboardView {
    /// Binds the reactive analytics snapshot signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `Signal<AnalyticsDashboardSnapshot>` - Reactive snapshot signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn snapshot_sig(mut self, value: Signal<AnalyticsDashboardSnapshot>) -> Self {
        self.set_snapshot_sig(Some(value));
        self
    }

    /// Binds the reactive granularity signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `Signal<AnalyticsGranularity>` - Reactive granularity signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn gran_sig(mut self, value: Signal<AnalyticsGranularity>) -> Self {
        self.set_gran_sig(Some(value));
        self
    }

    /// Binds the reactive model filter signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `Signal<Option<String>>` - Reactive optional model filter signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn model_filter_sig(mut self, value: Signal<Option<String>>) -> Self {
        self.set_model_filter_sig(Some(value));
        self
    }

    /// Binds the reactive available models list signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `Signal<Vec<String>>` - Reactive model names signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn available_models_sig(mut self, value: Signal<Vec<String>>) -> Self {
        self.set_available_models_sig(Some(value));
        self
    }

    /// Binds the thread-selection callback fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `SelectThreadFn` - Callback invoked with selected thread ID.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn on_select_thread<SelectThreadFn>(mut self, callback: SelectThreadFn) -> Self
    where
        SelectThreadFn: Fn(&str) + 'static,
    {
        self.set_on_select_thread(Some(Rc::new(callback)));
        self
    }

    /// Binds the manual refresh callback fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `RefreshFn` - Callback invoked on manual refresh.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn on_refresh<RefreshFn>(mut self, callback: RefreshFn) -> Self
    where
        RefreshFn: Fn() + 'static,
    {
        self.set_on_refresh(Some(Rc::new(callback)));
        self
    }

    /// Renders the analytics dashboard into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted scrollable analytics dashboard root handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let (
            Some(snapshot_sig),
            Some(gran_sig),
            Some(model_filter_sig),
            Some(available_models_sig),
        ) = (
            self.try_get_snapshot_sig(),
            self.try_get_gran_sig(),
            self.try_get_model_filter_sig(),
            self.try_get_available_models_sig(),
        )
        else {
            return view! { fragment {} };
        };
        let select_cb: AnalyticsSelectThreadHandler = self
            .try_get_on_select_thread()
            .clone()
            .unwrap_or_else(|| Rc::new(|_: &str| {}));
        let refresh_cb: AnalyticsRefreshHandler = self
            .try_get_on_refresh()
            .clone()
            .unwrap_or_else(|| Rc::new(|| {}));
        render_analytics_dashboard_view(
            *snapshot_sig,
            *gran_sig,
            *model_filter_sig,
            *available_models_sig,
            select_cb,
            refresh_cb,
            self.get_tokens(),
        )
    }
}
