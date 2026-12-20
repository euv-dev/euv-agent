use super::*;

/// Construction, accessor, and GenUI rendering helpers for [`DeepSearchPlugin`].
impl DeepSearchPlugin {
    /// Creates the optional `builtin.deepsearch` plugin instance.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`DeepSearchPlugin`].
    #[must_use]
    pub fn create() -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_BUILTIN_DEEPSEARCH.to_string(),
            DEEPSEARCH_NAME.to_string(),
            DEEPSEARCH_DESC.to_string(),
            PluginCategory::Knowledge,
            DEEPSEARCH_ICON.to_string(),
            PluginLockPolicy::Optional,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::SidebarView,
            PluginCapability::SlashCommands,
            PluginCapability::AgentTools,
        ];
        let views: Vec<PluginViewSpec> = vec![make_center_view(
            VIEW_ID_DEEPSEARCH,
            DEEPSEARCH_VIEW_TITLE,
            DEEPSEARCH_ICON,
            SIDEBAR_ORDER_DEEPSEARCH,
        )];
        let commands: Vec<PluginSlashCommandSpec> = vec![make_slash_command(
            CMD_DEEPSEARCH,
            CMD_DEEPSEARCH_USAGE,
            CMD_DEEPSEARCH_DESC,
            &[CMD_DS_ALIAS],
        )];
        let tools: Vec<PluginToolSpec> = vec![make_tool_spec(
            TOOL_DEEPSEARCH_WORKSPACE,
            TOOL_DEEPSEARCH_WORKSPACE_DESC,
            SCHEMA_DEEPSEARCH_WORKSPACE,
            0,
        )];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, tools);
        Self {
            manifest,
            last_report: None,
            #[cfg(not(target_arch = "wasm32"))]
            cache: DeepSearchWorkspaceCache::default(),
        }
    }

    /// Returns the number of readable workspace text files currently cached in the incremental index.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of cached workspace text files.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn cached_file_count(&self) -> usize {
        self.get_cache().get_files().len()
    }

    /// Returns `0` on WebAssembly where local workspace file caching is unavailable.
    ///
    /// # Returns
    ///
    /// - `usize` - Always `0` on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn cached_file_count(&self) -> usize {
        0
    }

    /// Runs an incrementally cached single-query workspace DeepSearch backed by [`SparseIndexRouter`].
    ///
    /// # Arguments
    ///
    /// - `&Path` - Workspace root directory to synchronize and search.
    /// - `&str` - Search query string.
    /// - `usize` - Maximum number of deduplicated hits to return.
    ///
    /// # Returns
    ///
    /// - `DeepSearchReport` - Complete DeepSearch telemetry and ranked evidence citations.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn run_workspace_deepsearch_cached(
        &mut self,
        root: &Path,
        query: &str,
        max_results: usize,
    ) -> DeepSearchReport {
        sync_deepsearch_cache(self.get_mut_cache(), root);
        let coarse_top_k: usize = max_results
            .saturating_mul(DEEPSEARCH_COARSE_MULTIPLIER)
            .max(DEEPSEARCH_COARSE_MIN_CANDIDATES);
        let shortlist: Vec<SparseSearchHit> = self.get_cache().get_router().query(
            query.trim(),
            DEEPSEARCH_COARSE_MIN_OVERLAP,
            coarse_top_k,
        );
        scan_cached_files_for_query(self.get_cache(), query, Some(&shortlist), max_results)
    }

    /// Runs a zero-I/O DeepSearch stub on WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Ignored workspace root path.
    /// - `&str` - Search query string.
    /// - `usize` - Maximum number of deduplicated hits requested.
    ///
    /// # Returns
    ///
    /// - `DeepSearchReport` - Empty-scan report on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn run_workspace_deepsearch_cached(
        &mut self,
        root: &Path,
        query: &str,
        max_results: usize,
    ) -> DeepSearchReport {
        run_workspace_deepsearch_wasm_stub(root, query, max_results)
    }

    /// Runs a batch of workspace DeepSearch queries against the incremental sparse index, using desktop GPU acceleration when eligible.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Workspace root directory to synchronize once for the batch.
    /// - `&[&str]` - Ordered slice of query strings.
    /// - `usize` - Maximum number of deduplicated hits per query.
    ///
    /// # Returns
    ///
    /// - `(Vec<DeepSearchReport>, SparseBackendKind)` - Per-query DeepSearch reports paired with the executed sparse backend.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn run_workspace_deepsearch_batch(
        &mut self,
        root: &Path,
        queries: &[&str],
        max_results: usize,
    ) -> (Vec<DeepSearchReport>, SparseBackendKind) {
        sync_deepsearch_cache(self.get_mut_cache(), root);
        let coarse_top_k: usize = max_results
            .saturating_mul(DEEPSEARCH_COARSE_MULTIPLIER)
            .max(DEEPSEARCH_COARSE_MIN_CANDIDATES);
        let (batch_hits, backend): (Vec<Vec<SparseSearchHit>>, SparseBackendKind) = self
            .get_cache()
            .get_router()
            .query_batch(queries, DEEPSEARCH_COARSE_MIN_OVERLAP, coarse_top_k);
        let reports: Vec<DeepSearchReport> = queries
            .iter()
            .zip(batch_hits.iter())
            .map(|(query, hits): (&&str, &Vec<SparseSearchHit>)| {
                scan_cached_files_for_query(self.get_cache(), query, Some(hits), max_results)
            })
            .collect();
        (reports, backend)
    }

    /// Runs a zero-I/O batch DeepSearch stub on WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Ignored workspace root path.
    /// - `&[&str]` - Ordered slice of query strings.
    /// - `usize` - Maximum number of deduplicated hits requested per query.
    ///
    /// # Returns
    ///
    /// - `(Vec<DeepSearchReport>, SparseBackendKind)` - Empty-scan reports paired with [`SparseBackendKind::CpuSingle`].
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn run_workspace_deepsearch_batch(
        &mut self,
        root: &Path,
        queries: &[&str],
        max_results: usize,
    ) -> (Vec<DeepSearchReport>, SparseBackendKind) {
        let reports: Vec<DeepSearchReport> = queries
            .iter()
            .map(|query: &&str| run_workspace_deepsearch_wasm_stub(root, query, max_results))
            .collect();
        (reports, SparseBackendKind::CpuSingle)
    }

    /// Returns a reference to the most recent [`DeepSearchReport`] produced by this plugin.
    ///
    /// # Returns
    ///
    /// - `Option<&DeepSearchReport>` - Latest report reference if a search has run.
    #[must_use]
    pub fn last_report_ref(&self) -> Option<&DeepSearchReport> {
        let Self { last_report, .. } = self;
        last_report.as_ref()
    }

    /// Renders `report` into native [`DynamicUiBlock`] telemetry, citation table, and evidence synthesis callout.
    ///
    /// # Arguments
    ///
    /// - `&DeepSearchReport` - Completed DeepSearch report.
    ///
    /// # Returns
    ///
    /// - `Vec<DynamicUiBlock>` - Ordered `MetricGrid`, `DataTable`, and `Callout` blocks.
    #[must_use]
    fn build_report_blocks(report: &DeepSearchReport) -> Vec<DynamicUiBlock> {
        let top_score: u32 = report
            .get_hits()
            .first()
            .map(|h: &DeepSearchHit| h.get_score())
            .unwrap_or(0);
        let metrics: DynamicUiBlock = DynamicUiBlock::MetricGrid {
            title: METRIC_DEEPSEARCH_TITLE.to_string(),
            items: vec![
                DynamicMetricItem::new(
                    LABEL_FILES_SCANNED.to_string(),
                    report.get_files_scanned().to_string(),
                    DELTA_WORKSPACE.to_string(),
                    DynamicTone::Neutral,
                ),
                DynamicMetricItem::new(
                    LABEL_DEDUP_HITS.to_string(),
                    report.get_hits().len().to_string(),
                    DELTA_DEDUPED.to_string(),
                    DynamicTone::Primary,
                ),
                DynamicMetricItem::new(
                    LABEL_TOP_SCORE.to_string(),
                    top_score.to_string(),
                    DELTA_RELEVANCE.to_string(),
                    DynamicTone::Success,
                ),
                DynamicMetricItem::new(
                    LABEL_QUERY_TERMS.to_string(),
                    report.get_terms().len().to_string(),
                    DELTA_TOKENS.to_string(),
                    DynamicTone::Neutral,
                ),
            ],
        };
        let columns: Vec<String> = vec![
            COL_RANK.to_string(),
            COL_SCORE.to_string(),
            COL_LOCATION.to_string(),
            COL_EVIDENCE.to_string(),
        ];
        let rows: Vec<Vec<String>> = report
            .get_hits()
            .iter()
            .enumerate()
            .map(|(idx, hit): (usize, &DeepSearchHit)| {
                let rank: usize = idx.saturating_add(1);
                vec![
                    format!("#{rank}"),
                    hit.get_score().to_string(),
                    format!("{}:{}", hit.get_relative_path(), hit.get_line_number()),
                    hit.get_snippet().clone(),
                ]
            })
            .collect();
        let table: DynamicUiBlock = DynamicUiBlock::DataTable {
            title: TABLE_DEEPSEARCH_TITLE.to_string(),
            columns,
            rows,
        };
        let (tone, synthesis): (DynamicTone, String) = if cfg!(target_arch = "wasm32") {
            (
                DynamicTone::Warning,
                WASM_DEEPSEARCH_FALLBACK_NOTE.to_string(),
            )
        } else if let Some(top) = report.get_hits().first() {
            (
                DynamicTone::Success,
                format!(
                    "Synthesized {} deduplicated citation(s) from {} raw match(es) across {} file(s). Top citation: {}:{} (score {}).",
                    report.get_hits().len(),
                    report.get_raw_match_count(),
                    report.get_files_scanned(),
                    top.get_relative_path(),
                    top.get_line_number(),
                    top.get_score()
                ),
            )
        } else {
            (
                DynamicTone::Neutral,
                format!(
                    "Scanned {} workspace file(s) for `{}` with 0 matching evidence citations.",
                    report.get_files_scanned(),
                    report.get_query()
                ),
            )
        };
        let callout: DynamicUiBlock = DynamicUiBlock::Callout {
            title: CALLOUT_DEEPSEARCH_TITLE.to_string(),
            description: synthesis,
            tone,
        };
        vec![metrics, table, callout]
    }
}

/// [`AgentPlugin`] implementation for [`DeepSearchPlugin`].
impl AgentPlugin for DeepSearchPlugin {
    /// Returns the immutable manifest for `builtin.deepsearch`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Executes `/deepsearch <query>` (and `/ds`) against the active workspace and emits structured evidence blocks.
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Parsed slash command payload.
    /// - `&mut PluginHostContext` - Mutable host context providing workspace root.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Ranked evidence synthesis result.
    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        let trigger: String = PluginManifest::normalize_slash_trigger(request.get_trigger());
        if trigger != CMD_DEEPSEARCH && trigger != CMD_DS_ALIAS {
            return None;
        }
        let query: &str = request.get_args().trim();
        if query.is_empty() {
            return Some(with_plugin_i18n(
                make_callout_result(
                    false,
                    format!("Usage: `{CMD_DEEPSEARCH_USAGE}`"),
                    CALLOUT_DEEPSEARCH_TITLE,
                    format!(
                        "Provide a query to search workspace evidence. Usage: {CMD_DEEPSEARCH_USAGE}"
                    ),
                    DynamicTone::Warning,
                    Some(VIEW_ID_DEEPSEARCH),
                ),
                I18N_PLUGIN_REPLY_DS_USAGE_DESC,
                &[(I18N_ARG_CMD, CMD_DEEPSEARCH_USAGE)],
            ));
        }
        let report: DeepSearchReport = self.run_workspace_deepsearch_cached(
            host.get_workspace_root(),
            query,
            DEFAULT_DEEPSEARCH_MAX_RESULTS,
        );
        let blocks: Vec<DynamicUiBlock> = Self::build_report_blocks(&report);
        let markdown: String = format!(
            "DeepSearch for `{query}` found {} deduplicated evidence citation(s) across {} scanned file(s).",
            report.get_hits().len(),
            report.get_files_scanned()
        );
        let _: &mut Self = self.set_last_report(Some(report));
        let mut res: PluginCommandResult = PluginCommandResult::new(true, markdown);
        let _: &mut PluginCommandResult = res
            .set_blocks(blocks)
            .set_focus_view_id(Some(VIEW_ID_DEEPSEARCH.to_string()));
        Some(res)
    }

    /// Executes the `deepsearch_workspace` LLM tool and emits ranked evidence blocks.
    ///
    /// # Arguments
    ///
    /// - `&PluginToolCallRequest` - Tool identifier and JSON arguments.
    /// - `&mut PluginHostContext` - Mutable host context providing workspace root.
    ///
    /// # Returns
    ///
    /// - `Option<PluginToolCallResult>` - Serialized [`DeepSearchReport`] JSON plus evidence UI blocks.
    fn handle_tool_call(
        &mut self,
        request: &PluginToolCallRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginToolCallResult> {
        if request.get_tool_name() != TOOL_DEEPSEARCH_WORKSPACE {
            return None;
        }
        let args_json: &str = request.get_arguments_json().as_str();
        let Some(query) = extract_json_string(args_json, JSON_KEY_DS_QUERY) else {
            return Some(PluginToolCallResult::new(
                false,
                format!("Missing `{JSON_KEY_DS_QUERY}` argument."),
            ));
        };
        let max_results: usize = extract_json_usize(args_json, JSON_KEY_DS_MAX_RESULTS)
            .unwrap_or(DEFAULT_DEEPSEARCH_MAX_RESULTS);
        let report: DeepSearchReport =
            self.run_workspace_deepsearch_cached(host.get_workspace_root(), &query, max_results);
        let blocks: Vec<DynamicUiBlock> = Self::build_report_blocks(&report);
        let payload: String = to_string(&report).unwrap_or_default();
        let _: &mut Self = self.set_last_report(Some(report));
        let mut res: PluginToolCallResult = PluginToolCallResult::new(true, payload);
        let _: &mut PluginToolCallResult = res.set_blocks(blocks);
        Some(res)
    }
}
