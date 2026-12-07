use super::*;

/// Construction and summary block helpers for [`AnalyticsPlugin`].
impl AnalyticsPlugin {
    /// Creates the optional `builtin.analytics` plugin backed by the default `~/.euv-agent/analytics.json` store.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`AnalyticsPlugin`].
    #[must_use]
    pub fn create() -> Self {
        Self::with_store(AnalyticsStore::default_local())
    }

    /// Creates the optional `builtin.analytics` plugin wired to an explicit [`AnalyticsStore`].
    ///
    /// # Arguments
    ///
    /// - `AnalyticsStore` - Thread-safe local analytics store handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`AnalyticsPlugin`].
    #[must_use]
    pub fn with_store(store: AnalyticsStore) -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_BUILTIN_ANALYTICS.to_string(),
            ANALYTICS_PLUGIN_NAME.to_string(),
            ANALYTICS_PLUGIN_DESC.to_string(),
            PluginCategory::Knowledge,
            ANALYTICS_PLUGIN_ICON.to_string(),
            PluginLockPolicy::Optional,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::SidebarView,
            PluginCapability::SlashCommands,
            PluginCapability::AgentTools,
        ];
        let views: Vec<PluginViewSpec> = vec![make_sidebar_view(
            VIEW_ID_ANALYTICS,
            ANALYTICS_VIEW_TITLE,
            ANALYTICS_PLUGIN_ICON,
            SIDEBAR_ORDER_ANALYTICS,
        )];
        let commands: Vec<PluginSlashCommandSpec> = vec![
            make_slash_command(CMD_ANALYTICS, CMD_ANALYTICS_USAGE, CMD_ANALYTICS_DESC, &[]),
            make_slash_command(CMD_STATS, CMD_STATS_USAGE, CMD_STATS_DESC, &[]),
        ];
        let tools: Vec<PluginToolSpec> = vec![make_tool_spec(
            TOOL_ANALYTICS_SUMMARY,
            TOOL_ANALYTICS_SUMMARY_DESC,
            SCHEMA_ANALYTICS_SUMMARY,
            0,
        )];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, tools);
        Self { manifest, store }
    }

    /// Returns a cloned handle to the backing [`AnalyticsStore`].
    ///
    /// # Returns
    ///
    /// - `AnalyticsStore` - Shared analytics store handle.
    #[must_use]
    pub fn store(&self) -> AnalyticsStore {
        let Self { store, .. } = self;
        store.clone()
    }

    /// Parses a user granularity keyword into [`AnalyticsGranularity`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw granularity keyword (`min`, `hour`, `day`, `month`, `year`).
    ///
    /// # Returns
    ///
    /// - `Option<AnalyticsGranularity>` - Parsed granularity when recognized.
    fn parse_granularity(raw: &str) -> Option<AnalyticsGranularity> {
        match raw.trim().to_ascii_lowercase().as_str() {
            ANALYTICS_ARG_MIN | ANALYTICS_ARG_MINUTE => Some(AnalyticsGranularity::Minute),
            ANALYTICS_ARG_HOUR => Some(AnalyticsGranularity::Hour),
            ANALYTICS_ARG_DAY => Some(AnalyticsGranularity::Day),
            ANALYTICS_ARG_MONTH => Some(AnalyticsGranularity::Month),
            ANALYTICS_ARG_YEAR => Some(AnalyticsGranularity::Year),
            _ => None,
        }
    }

    /// Returns current UTC Unix epoch seconds on native hosts or `0` on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `u64` - Current Unix timestamp in seconds.
    fn current_epoch_secs() -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|dur: Duration| dur.as_secs())
                .unwrap_or(0)
        }
        #[cfg(target_arch = "wasm32")]
        {
            0
        }
    }

    /// Builds `MetricGrid` and `DataTable` dynamic UI blocks summarizing `snap`.
    ///
    /// # Arguments
    ///
    /// - `&AnalyticsDashboardSnapshot` - Aggregated analytics snapshot.
    ///
    /// # Returns
    ///
    /// - `Vec<DynamicUiBlock>` - KPI metric grid and model distribution table blocks.
    #[must_use]
    pub fn build_summary_blocks(snap: &AnalyticsDashboardSnapshot) -> Vec<DynamicUiBlock> {
        let top_model_label: String = if snap.get_top_model().is_empty() {
            ANALYTICS_NO_DATA_LABEL.to_string()
        } else {
            snap.get_top_model().clone()
        };
        let metrics: DynamicUiBlock = DynamicUiBlock::MetricGrid {
            title: format!(
                "{ANALYTICS_METRIC_TITLE} ({})",
                snap.get_granularity().label()
            ),
            items: vec![
                DynamicMetricItem::new(
                    ANALYTICS_METRIC_TOKENS.to_string(),
                    snap.get_total_tokens().to_string(),
                    format!(
                        "↑{} ↓{}",
                        snap.get_total_prompt_tokens(),
                        snap.get_total_completion_tokens()
                    ),
                    DynamicTone::Primary,
                ),
                DynamicMetricItem::new(
                    ANALYTICS_METRIC_TURNS.to_string(),
                    format!(
                        "{} turns / {} threads",
                        snap.get_total_turns(),
                        snap.get_active_threads()
                    ),
                    format!("{} tools", snap.get_total_tool_calls()),
                    DynamicTone::Success,
                ),
                DynamicMetricItem::new(
                    ANALYTICS_METRIC_LATENCY.to_string(),
                    format!("{}ms", snap.get_avg_latency_ms()),
                    format!("{:.0}% ok", snap.get_success_rate_pct()),
                    DynamicTone::Neutral,
                ),
                DynamicMetricItem::new(
                    ANALYTICS_METRIC_TOP_MODEL.to_string(),
                    top_model_label,
                    format!("{} models", snap.get_models().len()),
                    DynamicTone::Neutral,
                ),
            ],
        };
        let mut rows: Vec<Vec<String>> = Vec::with_capacity(snap.get_models().len());
        for model in snap.get_models().iter() {
            rows.push(vec![
                model.get_model_id().clone(),
                model.get_total_tokens().to_string(),
                format!("{:.1}%", model.get_share_pct()),
                model.get_turn_count().to_string(),
                format!("{}ms", model.get_avg_latency_ms()),
            ]);
        }
        let mut blocks: Vec<DynamicUiBlock> = vec![metrics];
        if !rows.is_empty() {
            blocks.push(DynamicUiBlock::DataTable {
                title: ANALYTICS_TABLE_MODELS_TITLE.to_string(),
                columns: vec![
                    ANALYTICS_COL_MODEL.to_string(),
                    ANALYTICS_COL_TOKENS.to_string(),
                    ANALYTICS_COL_SHARE.to_string(),
                    ANALYTICS_COL_TURNS.to_string(),
                    ANALYTICS_COL_LATENCY.to_string(),
                ],
                rows,
            });
        }
        blocks
    }
}

/// [`AgentPlugin`] implementation for local session analytics reporting and LLM tool queries.
impl AgentPlugin for AnalyticsPlugin {
    /// Returns the immutable validated manifest for `builtin.analytics`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest metadata.
    fn manifest(&self) -> &PluginManifest {
        let Self { manifest, .. } = self;
        manifest
    }

    /// Dispatches `/analytics` and `/stats` slash commands and focuses `view.analytics`.
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Parsed trigger and argument text.
    /// - `&mut PluginHostContext` - Mutable host execution context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Summary Markdown and metric blocks when handled.
    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        let _: &mut PluginHostContext = host;
        let trigger: &str = request.get_trigger().as_str();
        if trigger != CMD_ANALYTICS && trigger != CMD_STATS {
            return None;
        }
        let mut tokens_iter: SplitWhitespace<'_> = request.get_args().split_whitespace();
        let first_arg: Option<&str> = tokens_iter.next();
        let (granularity, model_filter): (AnalyticsGranularity, Option<&str>) =
            if let Some(first) = first_arg {
                if let Some(parsed) = Self::parse_granularity(first) {
                    (parsed, tokens_iter.next())
                } else {
                    (AnalyticsGranularity::Day, Some(first))
                }
            } else {
                (AnalyticsGranularity::Day, None)
            };
        let snap: AnalyticsDashboardSnapshot =
            self.store()
                .aggregate(granularity, Self::current_epoch_secs(), model_filter);
        let summary: String = format!(
            "Session Analytics ({}): {} total tokens ({} prompt / {} completion) across {} turn(s) and {} thread(s).",
            snap.get_granularity().label(),
            snap.get_total_tokens(),
            snap.get_total_prompt_tokens(),
            snap.get_total_completion_tokens(),
            snap.get_total_turns(),
            snap.get_active_threads()
        );
        let mut res: PluginCommandResult = PluginCommandResult::new(true, summary);
        let _: &mut PluginCommandResult = res
            .set_blocks(Self::build_summary_blocks(&snap))
            .set_focus_view_id(Some(VIEW_ID_ANALYTICS.to_string()));
        Some(res)
    }

    /// Executes the `analytics_summary` LLM agent tool returning aggregated JSON metrics.
    ///
    /// # Arguments
    ///
    /// - `&PluginToolCallRequest` - Incoming tool call name and JSON arguments.
    /// - `&mut PluginHostContext` - Mutable host execution context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginToolCallResult>` - Structured JSON summary payload when handled.
    fn handle_tool_call(
        &mut self,
        request: &PluginToolCallRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginToolCallResult> {
        let _: &mut PluginHostContext = host;
        if request.get_tool_name().as_str() != TOOL_ANALYTICS_SUMMARY {
            return None;
        }
        let parsed: Value = from_str::<Value>(request.get_arguments_json()).unwrap_or(Value::Null);
        let granularity: AnalyticsGranularity = parsed
            .get(ANALYTICS_JSON_KEY_GRANULARITY)
            .and_then(Value::as_str)
            .and_then(Self::parse_granularity)
            .unwrap_or(AnalyticsGranularity::Day);
        let model_filter: Option<&str> = parsed
            .get(ANALYTICS_JSON_KEY_MODEL_ID)
            .and_then(Value::as_str);
        let snap: AnalyticsDashboardSnapshot =
            self.store()
                .aggregate(granularity, Self::current_epoch_secs(), model_filter);
        let json_out: String = to_string(&snap).unwrap_or_else(|_| "{}".to_string());
        Some(PluginToolCallResult::new(true, json_out))
    }
}
