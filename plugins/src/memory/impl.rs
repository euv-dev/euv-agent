use super::*;

/// Default schema-versioned state for [`MemoryStoreFile`].
impl Default for MemoryStoreFile {
    /// Creates an empty [`MemoryStoreFile`] stamped with [`MEMORY_STORE_SCHEMA_VERSION`].
    ///
    /// # Returns
    ///
    /// - `Self` - Empty memory store.
    fn default() -> Self {
        Self {
            schema_version: MEMORY_STORE_SCHEMA_VERSION,
            next_seq: 1,
            entries: Vec::new(),
        }
    }
}

/// Construction, CRUD, and GenUI rendering helpers for [`MemoryPlugin`].
impl MemoryPlugin {
    /// Creates the optional `builtin.memory` plugin bound to the default `~/.euv-agent/memory.json` path.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`MemoryPlugin`].
    #[must_use]
    pub fn create() -> Self {
        Self::with_storage_path(default_memory_store_path())
    }

    /// Creates the optional `builtin.memory` plugin bound to an explicit JSON file path.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Target `memory.json` file path.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`MemoryPlugin`] hydrated from `storage_path` if present.
    #[must_use]
    pub fn with_storage_path(storage_path: PathBuf) -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_BUILTIN_MEMORY.to_string(),
            MEMORY_NAME.to_string(),
            MEMORY_DESC.to_string(),
            PluginCategory::Knowledge,
            MEMORY_ICON.to_string(),
            PluginLockPolicy::Optional,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::SidebarView,
            PluginCapability::SlashCommands,
            PluginCapability::AgentTools,
        ];
        let views: Vec<PluginViewSpec> = vec![make_center_view(
            VIEW_ID_MEMORY,
            MEMORY_VIEW_TITLE,
            MEMORY_ICON,
            SIDEBAR_ORDER_MEMORY,
        )];
        let commands: Vec<PluginSlashCommandSpec> = vec![
            make_slash_command(CMD_REMEMBER, CMD_REMEMBER_USAGE, CMD_REMEMBER_DESC, &[]),
            make_slash_command(CMD_RECALL, CMD_RECALL_USAGE, CMD_RECALL_DESC, &[]),
            make_slash_command(CMD_FORGET, CMD_FORGET_USAGE, CMD_FORGET_DESC, &[]),
            make_slash_command(CMD_MEMORY, CMD_MEMORY_USAGE, CMD_MEMORY_DESC, &[]),
        ];
        let tools: Vec<PluginToolSpec> = vec![
            make_tool_spec(
                TOOL_MEMORY_REMEMBER,
                TOOL_MEMORY_REMEMBER_DESC,
                SCHEMA_MEMORY_REMEMBER,
                1,
            ),
            make_tool_spec(
                TOOL_MEMORY_RECALL,
                TOOL_MEMORY_RECALL_DESC,
                SCHEMA_MEMORY_RECALL,
                0,
            ),
            make_tool_spec(
                TOOL_MEMORY_FORGET,
                TOOL_MEMORY_FORGET_DESC,
                SCHEMA_MEMORY_FORGET,
                1,
            ),
        ];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, tools);
        let store: MemoryStoreFile = load_memory_store(&storage_path);
        let engram_index: EngramMemoryIndex = hydrate_engram_index(&storage_path, &store);
        Self {
            manifest,
            storage_path,
            store,
            engram_index,
            last_conflict_note: None,
        }
    }

    /// Inserts a new memory entry and persists the store to disk.
    ///
    /// # Arguments
    ///
    /// - `String` - Category label (`"fact"`, `"preference"`, or `"playbook"`).
    /// - `String` - Memory text content.
    ///
    /// # Returns
    ///
    /// - `Result<MemoryEntry, PluginActionError>` - Newly stored entry or persistence error.
    pub fn remember_entry(
        &mut self,
        category: String,
        content: String,
    ) -> Result<MemoryEntry, PluginActionError> {
        let seq: u64 = self.get_store().get_next_seq().max(1);
        let id: String = format!("{MEMORY_ID_PREFIX}{seq}");
        let entry: MemoryEntry = MemoryEntry::new(id, category, content, current_epoch_ms(), 0);
        let mut store: MemoryStoreFile = self.get_store().clone();
        let _: &mut MemoryStoreFile = store.set_next_seq(seq.saturating_add(1));
        store.get_mut_entries().push(entry.clone());
        save_memory_store(self.get_storage_path(), &store)?;
        let _: &mut MemoryPlugin = self.set_store(store);
        let conflict: Option<String> = self.get_mut_engram_index().observe_entry(
            entry.get_id(),
            entry.get_category(),
            entry.get_content(),
        );
        let _: &mut MemoryPlugin = self.set_last_conflict_note(conflict);
        save_engram_sidecar_best_effort(self.get_storage_path(), self.get_engram_index());
        Ok(entry)
    }

    /// Returns the most recent contradiction warning recorded during [`Self::remember_entry`].
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Conflict note when the latest remembered entry contradicted prior knowledge.
    #[must_use]
    pub fn last_conflict_note(&self) -> Option<&str> {
        let Self {
            last_conflict_note, ..
        } = self;
        last_conflict_note.as_deref()
    }

    /// Consolidates episodic memories into long-term neocortical facts using [`EngramMemoryIndex::consolidate`].
    ///
    /// # Returns
    ///
    /// - `usize` - Number of episodes consolidated during this sleep cycle.
    pub fn consolidate_memories(&mut self) -> usize {
        let consolidated: usize = self.get_mut_engram_index().consolidate();
        if !self.get_store().get_entries().is_empty() {
            save_engram_sidecar_best_effort(self.get_storage_path(), self.get_engram_index());
        }
        consolidated
    }

    /// Evaluates a closed-world grounded pre-check against the plugin's [`EngramMemoryIndex`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Natural-language or structured memory query.
    ///
    /// # Returns
    ///
    /// - `GroundedPreCheckResult` - Grounded answer with citations or abstention diagnostics.
    #[must_use]
    pub fn ask_grounded(&self, query: &str) -> GroundedPreCheckResult {
        self.get_engram_index().ask_grounded(query)
    }

    /// Searches and ranks stored memory entries matching `query`, updating recall counts.
    ///
    /// # Arguments
    ///
    /// - `&str` - Search query string.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<(u32, MemoryEntry)>, PluginActionError>` - Ranked matches or persistence error.
    pub fn recall_entries(
        &mut self,
        query: &str,
    ) -> Result<Vec<(u32, MemoryEntry)>, PluginActionError> {
        let raw_trimmed: &str = query.trim();
        let is_wildcard: bool = raw_trimmed.is_empty() || raw_trimmed == "*";
        let query_lower: String = if is_wildcard {
            String::new()
        } else {
            raw_trimmed.to_ascii_lowercase()
        };
        let terms: Vec<String> = tokenize_memory_query(&query_lower);
        let engram_hits: Vec<EngramRecallHit> = if is_wildcard {
            Vec::new()
        } else {
            let recall_limit: usize = self.get_store().get_entries().len().max(1);
            self.get_engram_index()
                .recall_text(raw_trimmed, recall_limit)
        };
        let grounded: GroundedPreCheckResult = if is_wildcard {
            GroundedPreCheckResult::default()
        } else {
            self.get_engram_index().ask_grounded(raw_trimmed)
        };
        let mut matched_indices: Vec<(u32, usize)> = Vec::new();
        for (idx, entry) in self.get_store().get_entries().iter().enumerate() {
            let lexical_score: u32 = score_memory_entry(entry, &query_lower, &terms);
            let engram_bonus: u32 = if is_wildcard {
                0
            } else {
                compute_engram_bonus_for_entry(entry, &engram_hits, &grounded)
            };
            let score: u32 = lexical_score.saturating_add(engram_bonus);
            if score > 0 {
                matched_indices.push((score, idx));
            }
        }
        matched_indices.sort_by(|a: &(u32, usize), b: &(u32, usize)| {
            b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1))
        });
        let mut store: MemoryStoreFile = self.get_store().clone();
        let mut out: Vec<(u32, MemoryEntry)> = Vec::new();
        for (score, idx) in matched_indices.iter() {
            if let Some(entry) = store.get_mut_entries().get_mut(*idx) {
                let next_count: u64 = entry.get_recall_count().saturating_add(1);
                let _: &mut MemoryEntry = entry.set_recall_count(next_count);
                out.push((*score, entry.clone()));
            }
        }
        if !out.is_empty() {
            save_memory_store(self.get_storage_path(), &store)?;
            let _: &mut MemoryPlugin = self.set_store(store);
        }
        Ok(out)
    }

    /// Removes a memory entry matching `id` (or clears all entries when `id` equals `"all"`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Target entry identifier or `"all"`.
    ///
    /// # Returns
    ///
    /// - `Result<usize, PluginActionError>` - Removed entry count or persistence error.
    pub fn forget_entry(&mut self, id: &str) -> Result<usize, PluginActionError> {
        let target: &str = id.trim();
        let before: usize = self.get_store().get_entries().len();
        let mut store: MemoryStoreFile = self.get_store().clone();
        if target.eq_ignore_ascii_case(ARG_ALL) {
            store.get_mut_entries().clear();
        } else {
            store
                .get_mut_entries()
                .retain(|entry: &MemoryEntry| !entry.get_id().eq_ignore_ascii_case(target));
        }
        let removed: usize = before.saturating_sub(store.get_entries().len());
        if removed > 0 {
            save_memory_store(self.get_storage_path(), &store)?;
            let _: &mut MemoryPlugin = self.set_store(store);
            let rebuilt: EngramMemoryIndex = rebuild_engram_index(self.get_store());
            let _: &mut MemoryPlugin = self.set_engram_index(rebuilt).set_last_conflict_note(None);
            save_engram_sidecar_best_effort(self.get_storage_path(), self.get_engram_index());
        }
        Ok(removed)
    }

    /// Builds a [`DynamicUiBlock::MetricGrid`] summarizing stored memory counts.
    ///
    /// # Arguments
    ///
    /// - `Option<usize>` - Optional recall match count to display alongside store totals.
    ///
    /// # Returns
    ///
    /// - `DynamicUiBlock` - KPI metric grid block.
    #[must_use]
    fn build_metric_block(&self, matches: Option<usize>) -> DynamicUiBlock {
        let entries: &Vec<MemoryEntry> = self.get_store().get_entries();
        let total: usize = entries.len();
        let prefs: usize = entries
            .iter()
            .filter(|e: &&MemoryEntry| e.get_category() == CATEGORY_PREFERENCE)
            .count();
        let playbooks: usize = entries
            .iter()
            .filter(|e: &&MemoryEntry| e.get_category() == CATEGORY_PLAYBOOK)
            .count();
        let mut items: Vec<DynamicMetricItem> = vec![
            DynamicMetricItem::new(
                METRIC_LABEL_TOTAL.to_string(),
                total.to_string(),
                DELTA_PERSISTED.to_string(),
                DynamicTone::Primary,
            ),
            DynamicMetricItem::new(
                METRIC_LABEL_PREFS.to_string(),
                prefs.to_string(),
                DELTA_USER_RULES.to_string(),
                DynamicTone::Success,
            ),
            DynamicMetricItem::new(
                METRIC_LABEL_PLAYBOOKS.to_string(),
                playbooks.to_string(),
                DELTA_REUSABLE.to_string(),
                DynamicTone::Neutral,
            ),
        ];
        if let Some(count) = matches {
            items.push(DynamicMetricItem::new(
                METRIC_LABEL_MATCHES.to_string(),
                count.to_string(),
                DELTA_RANKED.to_string(),
                DynamicTone::Success,
            ));
        }
        DynamicUiBlock::MetricGrid {
            title: METRIC_MEMORY_TITLE.to_string(),
            items,
        }
    }

    /// Builds a [`DynamicUiBlock::DataTable`] listing all stored memory entries.
    ///
    /// # Returns
    ///
    /// - `DynamicUiBlock` - Memory entries table block.
    #[must_use]
    fn build_all_entries_table(&self) -> DynamicUiBlock {
        let columns: Vec<String> = vec![
            COL_MEM_ID.to_string(),
            COL_MEM_CATEGORY.to_string(),
            COL_MEM_CONTENT.to_string(),
            COL_MEM_HITS.to_string(),
        ];
        let rows: Vec<Vec<String>> = self
            .get_store()
            .get_entries()
            .iter()
            .map(|entry: &MemoryEntry| {
                vec![
                    entry.get_id().clone(),
                    entry.get_category().clone(),
                    entry.get_content().clone(),
                    entry.get_recall_count().to_string(),
                ]
            })
            .collect();
        DynamicUiBlock::DataTable {
            title: TABLE_MEMORY_TITLE.to_string(),
            columns,
            rows,
        }
    }

    /// Builds a [`DynamicUiBlock::DataTable`] listing ranked recall matches.
    ///
    /// # Arguments
    ///
    /// - `&[(u32, MemoryEntry)]` - Ranked recall results.
    ///
    /// # Returns
    ///
    /// - `DynamicUiBlock` - Ranked recall table block.
    #[must_use]
    fn build_recall_table(matches: &[(u32, MemoryEntry)]) -> DynamicUiBlock {
        let columns: Vec<String> = vec![
            COL_MEM_ID.to_string(),
            COL_MEM_SCORE.to_string(),
            COL_MEM_CATEGORY.to_string(),
            COL_MEM_CONTENT.to_string(),
        ];
        let rows: Vec<Vec<String>> = matches
            .iter()
            .map(|(score, entry): &(u32, MemoryEntry)| {
                vec![
                    entry.get_id().clone(),
                    score.to_string(),
                    entry.get_category().clone(),
                    entry.get_content().clone(),
                ]
            })
            .collect();
        DynamicUiBlock::DataTable {
            title: TABLE_RECALL_TITLE.to_string(),
            columns,
            rows,
        }
    }
}

/// [`AgentPlugin`] implementation for [`MemoryPlugin`].
impl AgentPlugin for MemoryPlugin {
    /// Returns the immutable manifest for `builtin.memory`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Handles `/remember`, `/recall`, `/forget`, and `/memory` slash commands with native `DynamicUiBlock` output.
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Parsed slash command payload.
    /// - `&mut PluginHostContext` - Mutable host context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Structured command result with memory blocks.
    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        let _: &mut PluginHostContext = host;
        let trigger: String = PluginManifest::normalize_slash_trigger(request.get_trigger());
        let args: &str = request.get_args().trim();
        match trigger.as_str() {
            CMD_REMEMBER => {
                if args.is_empty() {
                    return Some(with_plugin_i18n(
                        make_callout_result(
                            false,
                            format!("Usage: `{CMD_REMEMBER_USAGE}`"),
                            CALLOUT_MEMORY_TITLE,
                            format!("Provide a fact to store. Usage: {CMD_REMEMBER_USAGE}"),
                            DynamicTone::Warning,
                            Some(VIEW_ID_MEMORY),
                        ),
                        I18N_PLUGIN_REPLY_USAGE,
                        &[(I18N_ARG_CMD, CMD_REMEMBER_USAGE)],
                    ));
                }
                let (category, content): (String, String) = parse_memory_category_and_content(args);
                if content.is_empty() {
                    return Some(with_plugin_i18n(
                        make_callout_result(
                            false,
                            format!("Usage: `{CMD_REMEMBER_USAGE}`"),
                            CALLOUT_MEMORY_TITLE,
                            format!("Memory content cannot be empty. Usage: {CMD_REMEMBER_USAGE}"),
                            DynamicTone::Warning,
                            Some(VIEW_ID_MEMORY),
                        ),
                        I18N_PLUGIN_REPLY_USAGE,
                        &[(I18N_ARG_CMD, CMD_REMEMBER_USAGE)],
                    ));
                }
                let saved: MemoryEntry = match self.remember_entry(category, content) {
                    Ok(entry) => entry,
                    Err(error) => {
                        let summary: String = error.summary();
                        return Some(make_callout_result(
                            false,
                            summary.clone(),
                            CALLOUT_MEMORY_TITLE,
                            summary,
                            DynamicTone::Destructive,
                            Some(VIEW_ID_MEMORY),
                        ));
                    }
                };
                let callout: DynamicUiBlock = DynamicUiBlock::Callout {
                    title: CALLOUT_MEMORY_TITLE.to_string(),
                    description: format!(
                        "Saved [{}] {}: {}",
                        saved.get_category(),
                        saved.get_id(),
                        saved.get_content()
                    ),
                    tone: DynamicTone::Success,
                };
                let table: DynamicUiBlock = self.build_all_entries_table();
                let mut blocks: Vec<DynamicUiBlock> = vec![callout];
                let mut markdown: String = format!(
                    "Remembered `{}` (`{}`): {}",
                    saved.get_id(),
                    saved.get_category(),
                    saved.get_content()
                );
                if let Some(conflict_note) = self.last_conflict_note() {
                    blocks.push(DynamicUiBlock::Callout {
                        title: CALLOUT_MEMORY_CONFLICT_TITLE.to_string(),
                        description: conflict_note.to_string(),
                        tone: DynamicTone::Warning,
                    });
                    markdown = format!("{markdown} (Warning: {conflict_note})");
                }
                blocks.push(table);
                let mut res: PluginCommandResult = PluginCommandResult::new(true, markdown);
                let _: &mut PluginCommandResult = res
                    .set_blocks(blocks)
                    .set_focus_view_id(Some(VIEW_ID_MEMORY.to_string()))
                    .set_i18n_payload(
                        I18N_PLUGIN_REPLY_MEMORY_SAVED,
                        &[
                            (I18N_ARG_ID, saved.get_id().as_str()),
                            (I18N_ARG_CATEGORY, saved.get_category().as_str()),
                            (I18N_ARG_TEXT, saved.get_content().as_str()),
                        ],
                    );
                Some(res)
            }
            CMD_RECALL => {
                let matches: Vec<(u32, MemoryEntry)> = match self.recall_entries(args) {
                    Ok(matches) => matches,
                    Err(error) => {
                        let summary: String = error.summary();
                        return Some(make_callout_result(
                            false,
                            summary.clone(),
                            CALLOUT_MEMORY_TITLE,
                            summary,
                            DynamicTone::Destructive,
                            Some(VIEW_ID_MEMORY),
                        ));
                    }
                };
                let metrics: DynamicUiBlock = self.build_metric_block(Some(matches.len()));
                let table: DynamicUiBlock = Self::build_recall_table(&matches);
                let mut blocks: Vec<DynamicUiBlock> = vec![metrics, table];
                let match_count: String = matches.len().to_string();
                let mut markdown: String = if matches.is_empty() {
                    format!("No persisted memories matched `{args}`.")
                } else {
                    format!("Recalled {match_count} memory entry(ies) for `{args}`.")
                };
                if !args.is_empty() && args != "*" {
                    let grounded: GroundedPreCheckResult = self.ask_grounded(args);
                    if grounded.get_verdict() == GroundedVerdictKind::Grounded
                        && !grounded.get_answer().is_empty()
                    {
                        let pct: u16 =
                            grounded.get_confidence_bps() / ENGRAM_CONFIDENCE_PERCENT_DIVISOR;
                        let citations: String =
                            grounded.get_citations().join(MEMORY_GROUNDED_CITATION_SEP);
                        let summary_text: String = if citations.is_empty() {
                            format!("Grounded answer ({pct}%): {}", grounded.get_answer())
                        } else {
                            format!(
                                "Grounded answer ({pct}%): {} [{}]",
                                grounded.get_answer(),
                                citations
                            )
                        };
                        blocks.push(DynamicUiBlock::Callout {
                            title: CALLOUT_MEMORY_GROUNDED_TITLE.to_string(),
                            description: summary_text.clone(),
                            tone: DynamicTone::Primary,
                        });
                        markdown = format!("{markdown} {summary_text}");
                    }
                }
                let mut res: PluginCommandResult = PluginCommandResult::new(true, markdown);
                let _: &mut PluginCommandResult = res
                    .set_blocks(blocks)
                    .set_focus_view_id(Some(VIEW_ID_MEMORY.to_string()));
                if matches.is_empty() {
                    let _: &mut PluginCommandResult = res.set_i18n_payload(
                        I18N_PLUGIN_REPLY_MEMORY_NO_MATCH,
                        &[(I18N_ARG_TEXT, args)],
                    );
                } else {
                    let _: &mut PluginCommandResult = res.set_i18n_payload(
                        I18N_PLUGIN_REPLY_MEMORY_RECALLED,
                        &[
                            (I18N_ARG_COUNT, match_count.as_str()),
                            (I18N_ARG_TEXT, args),
                        ],
                    );
                }
                Some(res)
            }
            CMD_FORGET => {
                if args.is_empty() {
                    return Some(with_plugin_i18n(
                        make_callout_result(
                            false,
                            format!("Usage: `{CMD_FORGET_USAGE}`"),
                            CALLOUT_MEMORY_TITLE,
                            format!("Specify a memory ID or `all`. Usage: {CMD_FORGET_USAGE}"),
                            DynamicTone::Warning,
                            Some(VIEW_ID_MEMORY),
                        ),
                        I18N_PLUGIN_REPLY_USAGE,
                        &[(I18N_ARG_CMD, CMD_FORGET_USAGE)],
                    ));
                }
                let removed: usize = match self.forget_entry(args) {
                    Ok(removed) => removed,
                    Err(error) => {
                        let summary: String = error.summary();
                        return Some(make_callout_result(
                            false,
                            summary.clone(),
                            CALLOUT_MEMORY_TITLE,
                            summary,
                            DynamicTone::Destructive,
                            Some(VIEW_ID_MEMORY),
                        ));
                    }
                };
                if removed == 0 {
                    return Some(with_plugin_i18n(
                        make_callout_result(
                            false,
                            format!("Memory `{args}` was not found."),
                            CALLOUT_MEMORY_TITLE,
                            format!("No memory entry matched `{args}`."),
                            DynamicTone::Warning,
                            Some(VIEW_ID_MEMORY),
                        ),
                        I18N_PLUGIN_REPLY_MEMORY_NOT_FOUND,
                        &[(I18N_ARG_ID, args)],
                    ));
                }
                let removed_str: String = removed.to_string();
                let callout: DynamicUiBlock = DynamicUiBlock::Callout {
                    title: CALLOUT_MEMORY_TITLE.to_string(),
                    description: format!("Removed {removed} memory entry(ies) matching `{args}`."),
                    tone: DynamicTone::Neutral,
                };
                let table: DynamicUiBlock = self.build_all_entries_table();
                let mut res: PluginCommandResult =
                    PluginCommandResult::new(true, format!("Forgot {removed} memory entry(ies)."));
                let _: &mut PluginCommandResult = res
                    .set_blocks(vec![callout, table])
                    .set_focus_view_id(Some(VIEW_ID_MEMORY.to_string()))
                    .set_i18n_payload(
                        I18N_PLUGIN_REPLY_MEMORY_FORGOT,
                        &[
                            (I18N_ARG_COUNT, removed_str.as_str()),
                            (I18N_ARG_TEXT, args),
                        ],
                    );
                Some(res)
            }
            CMD_MEMORY => {
                if args.eq_ignore_ascii_case(SUBCMD_MEMORY_SLEEP) {
                    let consolidated: usize = self.consolidate_memories();
                    let count: usize = self.get_store().get_entries().len();
                    let callout: DynamicUiBlock = DynamicUiBlock::Callout {
                        title: CALLOUT_MEMORY_TITLE.to_string(),
                        description: format!(
                            "Sleep consolidation processed {consolidated} episode(s) across {count} stored memory entry(ies)."
                        ),
                        tone: DynamicTone::Success,
                    };
                    let metrics: DynamicUiBlock = self.build_metric_block(None);
                    let table: DynamicUiBlock = self.build_all_entries_table();
                    let mut res: PluginCommandResult = PluginCommandResult::new(
                        true,
                        format!(
                            "Consolidated {consolidated} memory episode(s) across {count} persisted entry(ies)."
                        ),
                    );
                    let _: &mut PluginCommandResult = res
                        .set_blocks(vec![callout, metrics, table])
                        .set_focus_view_id(Some(VIEW_ID_MEMORY.to_string()));
                    return Some(res);
                }
                let metrics: DynamicUiBlock = self.build_metric_block(None);
                let table: DynamicUiBlock = self.build_all_entries_table();
                let count: usize = self.get_store().get_entries().len();
                let markdown: String = if count == 0 {
                    EMPTY_MEMORY_MSG.to_string()
                } else {
                    format!("Long-term memory store contains {count} persisted entry(ies).")
                };
                let mut res: PluginCommandResult = PluginCommandResult::new(true, markdown);
                let _: &mut PluginCommandResult = res
                    .set_blocks(vec![metrics, table])
                    .set_focus_view_id(Some(VIEW_ID_MEMORY.to_string()));
                Some(res)
            }
            _ => None,
        }
    }

    /// Executes `memory_remember`, `memory_recall`, and `memory_forget` LLM tool calls.
    ///
    /// # Arguments
    ///
    /// - `&PluginToolCallRequest` - Tool identifier and JSON arguments.
    /// - `&mut PluginHostContext` - Mutable host context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginToolCallResult>` - Structured tool result with emitted blocks.
    fn handle_tool_call(
        &mut self,
        request: &PluginToolCallRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginToolCallResult> {
        let _: &mut PluginHostContext = host;
        let args_json: &str = request.get_arguments_json().as_str();
        match request.get_tool_name().as_str() {
            TOOL_MEMORY_REMEMBER => {
                let Some(content) = extract_json_string(args_json, JSON_KEY_CONTENT) else {
                    return Some(PluginToolCallResult::new(
                        false,
                        format!("Missing `{JSON_KEY_CONTENT}` argument."),
                    ));
                };
                let category: String = extract_json_string(args_json, JSON_KEY_CATEGORY)
                    .unwrap_or_else(|| CATEGORY_FACT.to_string());
                let saved: MemoryEntry = match self.remember_entry(category, content) {
                    Ok(entry) => entry,
                    Err(error) => return Some(PluginToolCallResult::new(false, error.summary())),
                };
                let payload: String = to_string(&saved).unwrap_or_else(|_| saved.get_id().clone());
                let mut res: PluginToolCallResult = PluginToolCallResult::new(true, payload);
                let _: &mut PluginToolCallResult =
                    res.set_blocks(vec![self.build_all_entries_table()]);
                Some(res)
            }
            TOOL_MEMORY_RECALL => {
                let Some(query) = extract_json_string(args_json, JSON_KEY_MEMORY_QUERY) else {
                    return Some(PluginToolCallResult::new(
                        false,
                        format!("Missing `{JSON_KEY_MEMORY_QUERY}` argument."),
                    ));
                };
                let matches: Vec<(u32, MemoryEntry)> = match self.recall_entries(&query) {
                    Ok(matches) => matches,
                    Err(error) => return Some(PluginToolCallResult::new(false, error.summary())),
                };
                let entries: Vec<MemoryEntry> = matches
                    .iter()
                    .map(|(_, entry): &(u32, MemoryEntry)| entry.clone())
                    .collect();
                let payload: String = to_string(&entries).unwrap_or_default();
                let mut res: PluginToolCallResult = PluginToolCallResult::new(true, payload);
                let _: &mut PluginToolCallResult =
                    res.set_blocks(vec![Self::build_recall_table(&matches)]);
                Some(res)
            }
            TOOL_MEMORY_FORGET => {
                let Some(id) = extract_json_string(args_json, JSON_KEY_ID) else {
                    return Some(PluginToolCallResult::new(
                        false,
                        format!("Missing `{JSON_KEY_ID}` argument."),
                    ));
                };
                let removed: usize = match self.forget_entry(&id) {
                    Ok(removed) => removed,
                    Err(error) => return Some(PluginToolCallResult::new(false, error.summary())),
                };
                let ok: bool = removed > 0;
                Some(PluginToolCallResult::new(
                    ok,
                    format!("Removed {removed} memory entry(ies) for `{id}`."),
                ))
            }
            _ => None,
        }
    }
}

/// Static associated API wrappers on `MemoryPlugin`.
impl MemoryPlugin {
    /// Resolves the canonical `~/.euv-agent/memory.json` storage path.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Default memory persistence file path.
    #[must_use]
    pub fn default_store_path() -> PathBuf {
        default_memory_store_path()
    }
}
