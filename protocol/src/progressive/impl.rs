use super::*;

/// Behavioral methods for [`AgentRuleVendor`].
impl AgentRuleVendor {
    /// Returns the concise human-readable vendor display label.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical vendor display title.
    #[must_use]
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::AgentSkills => VENDOR_LABEL_AGENTSKILLS,
            Self::ClaudeCode => VENDOR_LABEL_CLAUDE,
            Self::Codex => VENDOR_LABEL_CODEX,
            Self::Antigravity => VENDOR_LABEL_ANTIGRAVITY,
            Self::GeminiCli => VENDOR_LABEL_GEMINI,
            Self::Cursor => VENDOR_LABEL_CURSOR,
            Self::Windsurf => VENDOR_LABEL_WINDSURF,
            Self::Copilot => VENDOR_LABEL_COPILOT,
            Self::Cline => VENDOR_LABEL_CLINE,
            Self::OpenCode => VENDOR_LABEL_OPENCODE,
        }
    }
}

/// Display helpers for [`RuleScope`].
impl RuleScope {
    /// Returns the concise human-readable scope badge label.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Scope display label (`"Global"`, `"Workspace"`, or `"Local"`).
    #[must_use]
    pub fn display_label(&self) -> &'static str {
        match self {
            Self::GlobalUser => SCOPE_LABEL_GLOBAL,
            Self::WorkspaceRoot => SCOPE_LABEL_WORKSPACE,
            Self::DirectoryLocal => SCOPE_LABEL_LOCAL,
        }
    }
}

/// Behavioral methods for [`ProgressiveContextState`].
impl ProgressiveContextState {
    /// Creates an empty progressive loading state with zero built-in prompts and zero built-in skills.
    ///
    /// # Returns
    ///
    /// - `Self` - Clean empty progressive context state.
    #[must_use]
    pub fn new_clean() -> Self {
        Self::new(Vec::new(), Vec::new(), Vec::new(), BTreeMap::new(), 0, 0)
    }

    /// Verifies the core client invariant that zero built-in prompts and zero built-in skills exist.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only when both built-in lists are strictly empty.
    #[must_use]
    pub fn has_zero_builtins(&self) -> bool {
        self.get_builtin_prompts().is_empty()
            && self.get_builtin_skills().is_empty()
            && BUILTIN_PROMPT_COUNT == 0
            && BUILTIN_SKILL_COUNT == 0
    }

    /// Registers or updates a Tier 0 skill or rule metadata entry without loading its body.
    ///
    /// # Arguments
    ///
    /// - `SkillMetadata` - Discovered Tier 0 metadata record.
    pub fn register_discovered(&mut self, meta: SkillMetadata) {
        let target_id: String = meta.get_id().clone();
        let list: &mut Vec<SkillMetadata> = self.get_mut_discovered();
        if let Some(existing) = list
            .iter_mut()
            .find(|item: &&mut SkillMetadata| item.get_id() == &target_id)
        {
            *existing = meta;
        } else {
            list.push(meta);
        }
        self.recompute_token_totals();
    }

    /// Registers or updates a read-only local MCP server entry without retaining secret env values.
    ///
    /// # Arguments
    ///
    /// - `DiscoveredMcpServer` - Read-only MCP server metadata descriptor.
    pub fn register_mcp_server(&mut self, server: DiscoveredMcpServer) {
        let target_name: String = server.get_name().clone();
        let target_src: String = server.get_source_path().clone();
        let list: &mut Vec<DiscoveredMcpServer> = self.get_mut_mcp_servers();
        if let Some(existing) = list.iter_mut().find(|item: &&mut DiscoveredMcpServer| {
            item.get_name() == &target_name && item.get_source_path() == &target_src
        }) {
            *existing = server;
        } else {
            list.push(server);
        }
    }

    /// Extracts the first MCP server mapping from a YAML configuration file as a JSON object string.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw UTF-8 YAML configuration text.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Serialized JSON map of server names to raw entries when present.
    #[must_use]
    pub fn extract_yaml_mcp_json(raw_yaml: &str) -> Option<String> {
        extract_yaml_mcp_json(raw_yaml)
    }

    /// Activates a previously discovered skill into Tier 1 with its on-demand Markdown body.
    ///
    /// # Arguments
    ///
    /// - `&str` - Discovered skill identifier.
    /// - `String` - Full Tier 1 Markdown instructions loaded from disk.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on success or an error if the skill is not discovered.
    pub fn activate_tier1(&mut self, skill_id: &str, body_markdown: String) -> Result<(), String> {
        let maybe_meta: Option<SkillMetadata> = self
            .get_discovered()
            .iter()
            .find(|item: &&SkillMetadata| item.get_id() == skill_id)
            .cloned();
        let Some(meta) = maybe_meta else {
            return Err(ERR_SKILL_NOT_DISCOVERED.to_string());
        };
        let body_tokens: usize = estimate_tokens(&body_markdown);
        let loaded: LoadedSkill =
            LoadedSkill::new(meta, body_markdown, body_tokens, BTreeMap::new());
        let _: Option<LoadedSkill> = self
            .get_mut_active_skills()
            .insert(skill_id.to_string(), loaded);
        self.recompute_token_totals();
        Ok(())
    }

    /// Attaches a lazily fetched Tier 2 resource document to an active Tier 1 skill.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active Tier 1 skill identifier.
    /// - `String` - Safe relative path under the skill root.
    /// - `String` - Raw resource file contents.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on success or validation/state error.
    pub fn attach_tier2_resource(
        &mut self,
        skill_id: &str,
        rel_path: String,
        content: String,
    ) -> Result<(), String> {
        if !is_safe_resource_rel_path(&rel_path) {
            return Err(ERR_INVALID_RESOURCE_PATH.to_string());
        }
        let Some(skill) = self.get_mut_active_skills().get_mut(skill_id) else {
            return Err(ERR_SKILL_NOT_LOADED.to_string());
        };
        let _: Option<String> = skill.get_mut_loaded_resources().insert(rel_path, content);
        let body_tokens: usize = estimate_tokens(skill.get_body_markdown());
        let resource_tokens: usize = skill
            .get_loaded_resources()
            .values()
            .map(|text: &String| estimate_tokens(text))
            .sum();
        skill.set_loaded_tokens(body_tokens.saturating_add(resource_tokens));
        self.recompute_token_totals();
        Ok(())
    }

    /// Unloads an active skill and its Tier 2 resources from working context while retaining Tier 0 metadata.
    ///
    /// # Arguments
    ///
    /// - `&str` - Skill identifier to unload.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the skill was active and removed.
    pub fn unload_skill(&mut self, skill_id: &str) -> bool {
        let removed: bool = self.get_mut_active_skills().remove(skill_id).is_some();
        if removed {
            self.recompute_token_totals();
        }
        removed
    }

    /// Returns the highest active progressive disclosure tier for `skill_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Skill identifier to inspect.
    ///
    /// # Returns
    ///
    /// - `Option<DisclosureTier>` - Current disclosure tier or `None` if undiscovered.
    #[must_use]
    pub fn disclosure_tier_of(&self, skill_id: &str) -> Option<DisclosureTier> {
        if let Some(active) = self.get_active_skills().get(skill_id) {
            if !active.get_loaded_resources().is_empty() {
                return Some(DisclosureTier::Tier2Resource);
            }
            return Some(DisclosureTier::Tier1Body);
        }
        if self
            .get_discovered()
            .iter()
            .any(|item: &SkillMetadata| item.get_id() == skill_id)
        {
            return Some(DisclosureTier::Tier0Metadata);
        }
        None
    }

    /// Returns identifiers of discovered rules whose activation condition matches `rel_path`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Workspace-relative path of the active file.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Matching rule identifiers in discovery order.
    #[must_use]
    pub fn matching_rule_ids_for_file(&self, rel_path: &str) -> Vec<String> {
        let mut matched: Vec<String> = Vec::new();
        for item in self.get_discovered().iter() {
            let is_match: bool = match item.get_activation() {
                RuleActivationKind::AlwaysOn => true,
                RuleActivationKind::GlobMatched => item
                    .get_globs()
                    .iter()
                    .any(|pattern: &String| matches_glob_pattern(pattern, rel_path)),
                RuleActivationKind::ModelDecision | RuleActivationKind::ManualOnly => false,
            };
            if is_match {
                matched.push(item.get_id().clone());
            }
        }
        matched
    }

    /// Composes currently active Tier 1 and Tier 2 instructions strictly without injecting built-in prompts.
    ///
    /// # Returns
    ///
    /// - `String` - Concatenated external instructions, or an empty string when none are loaded.
    #[must_use]
    pub fn compose_active_instructions(&self) -> String {
        if self.get_active_skills().is_empty() {
            return String::new();
        }
        let mut sections: Vec<String> = Vec::new();
        for skill in self.get_active_skills().values() {
            sections.push(skill.get_body_markdown().clone());
            for resource_body in skill.get_loaded_resources().values() {
                sections.push(resource_body.clone());
            }
        }
        sections.join(INSTRUCTION_SECTION_SEP)
    }

    /// Recalculates aggregate Tier 0 and Tier 1/2 token counters after state mutations.
    fn recompute_token_totals(&mut self) {
        let tier0: usize = self
            .get_discovered()
            .iter()
            .map(|item: &SkillMetadata| item.get_estimated_meta_tokens())
            .sum();
        let loaded: usize = self
            .get_active_skills()
            .values()
            .map(|item: &LoadedSkill| item.get_loaded_tokens())
            .sum();
        self.set_total_tier0_tokens(tier0);
        self.set_total_loaded_tokens(loaded);
    }

    /// Builds ordered [`LoadedSkillSummary`] items from real discovered and active progressive skills (active skills first).
    ///
    /// # Returns
    ///
    /// - `Vec<LoadedSkillSummary>` - Deterministic summary list with zero synthetic or mock entries.
    #[must_use]
    pub fn skill_summaries(&self) -> Vec<LoadedSkillSummary> {
        let mut summaries: Vec<LoadedSkillSummary> =
            Vec::with_capacity(self.get_discovered().len());
        for meta in self.get_discovered().iter() {
            let active_entry: Option<&LoadedSkill> = self.get_active_skills().get(meta.get_id());
            let is_active: bool = active_entry.is_some();
            let est_tokens: usize = active_entry
                .map(|loaded: &LoadedSkill| loaded.get_loaded_tokens())
                .unwrap_or_else(|| meta.get_estimated_meta_tokens());
            let source_label: String = format!(
                "{} · {}",
                meta.get_vendor().display_name(),
                meta.get_scope().display_label()
            );
            let mut summary: LoadedSkillSummary = LoadedSkillSummary::new(
                meta.get_id().clone(),
                meta.get_name().clone(),
                meta.get_description().clone(),
                source_label,
                meta.get_entry_path().clone(),
                is_active,
            );
            summary.set_estimated_tokens(est_tokens);
            summary.set_resource_count(meta.get_resource_paths().len());
            summaries.push(summary);
        }
        summaries.sort_by(|a: &LoadedSkillSummary, b: &LoadedSkillSummary| {
            b.get_active().cmp(&a.get_active()).then_with(|| {
                a.get_name()
                    .to_ascii_lowercase()
                    .cmp(&b.get_name().to_ascii_lowercase())
            })
        });
        summaries
    }

    /// Builds ordered [`LoadedMcpSummary`] entries merging discovered MCP server configs with active MCP-bridge plugin tools.
    ///
    /// # Arguments
    ///
    /// - `&[PluginToolSpec]` - Active plugin tool specifications inspected for [`DynamicToolTransport::McpBridge`] bindings.
    ///
    /// # Returns
    ///
    /// - `Vec<LoadedMcpSummary>` - Deterministic summary list of real configured and plugin-bridged MCP servers.
    #[must_use]
    pub fn mcp_summaries(&self, plugin_tools: &[PluginToolSpec]) -> Vec<LoadedMcpSummary> {
        let mut by_server: BTreeMap<String, LoadedMcpSummary> = BTreeMap::new();
        let mut seen_scopes: BTreeMap<String, RuleScope> = BTreeMap::new();
        for srv in self.get_mcp_servers().iter() {
            let key: String = srv.get_name().clone();
            let scope: RuleScope = srv.get_scope();
            let should_insert: bool = seen_scopes
                .get(&key)
                .is_none_or(|prev: &RuleScope| scope > *prev);
            if !should_insert {
                continue;
            }
            let entry: LoadedMcpSummary = LoadedMcpSummary::new(
                key.clone(),
                srv.get_transport().clone(),
                srv.get_command_or_url().clone(),
                srv.get_source_path().clone(),
                !srv.get_disabled(),
            );
            let _: Option<RuleScope> = seen_scopes.insert(key.clone(), scope);
            let _: Option<LoadedMcpSummary> = by_server.insert(key, entry);
        }
        for tool in plugin_tools.iter() {
            if let Some(DynamicToolTransport::McpBridge {
                server_name,
                mcp_transport,
                command_or_url,
                ..
            }) = tool.transport_ref()
            {
                let clean_srv: String = server_name.trim().to_string();
                if clean_srv.is_empty() {
                    continue;
                }
                let entry: &mut LoadedMcpSummary =
                    by_server.entry(clean_srv.clone()).or_insert_with(|| {
                        let tr: String = if mcp_transport.trim().is_empty() {
                            MCP_TRANSPORT_UNKNOWN.to_string()
                        } else {
                            mcp_transport.trim().to_ascii_lowercase()
                        };
                        LoadedMcpSummary::new(
                            clean_srv,
                            tr,
                            command_or_url.trim().to_string(),
                            MCP_SOURCE_PLUGIN_BRIDGE.to_string(),
                            true,
                        )
                    });
                let tool_name: String = tool.get_name().trim().to_string();
                if !tool_name.is_empty() && !entry.get_exposed_tools().contains(&tool_name) {
                    entry.get_mut_exposed_tools().push(tool_name);
                }
            }
        }
        let mut out: Vec<LoadedMcpSummary> = by_server.into_values().collect();
        for item in out.iter_mut() {
            item.get_mut_exposed_tools().sort();
        }
        out.sort_by(|a: &LoadedMcpSummary, b: &LoadedMcpSummary| {
            b.get_enabled().cmp(&a.get_enabled()).then_with(|| {
                a.get_name()
                    .to_ascii_lowercase()
                    .cmp(&b.get_name().to_ascii_lowercase())
            })
        });
        out
    }
}

/// Static associated API wrappers on `ParsedFrontmatter`.
impl ParsedFrontmatter {
    /// Estimates the token count of UTF-8 text deterministically using a four-character heuristic.
    ///
    /// # Arguments
    ///
    /// - `&str` - Text content to measure.
    ///
    /// # Returns
    ///
    /// - `usize` - Estimated non-negative token count.
    #[must_use]
    pub fn estimate_tokens(text: &str) -> usize {
        estimate_tokens(text)
    }

    /// Validates that a Tier 2 relative resource path stays strictly inside the owning skill root.
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate relative resource path.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the path is non-empty, relative, and contains no parent-directory traversal.
    #[must_use]
    pub fn is_safe_resource_rel_path(rel_path: &str) -> bool {
        is_safe_resource_rel_path(rel_path)
    }

    /// Parses optional YAML frontmatter from a Markdown skill or rule document.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw UTF-8 document text.
    ///
    /// # Returns
    ///
    /// - `ParsedFrontmatter` - Extracted metadata fields, globs, activation policy, and stripped body.
    #[must_use]
    pub fn parse(raw: &str) -> ParsedFrontmatter {
        parse_frontmatter(raw)
    }

    /// Resolves a mainstream agent vendor identifier string into its typed `AgentRuleVendor` variant.
    ///
    /// # Arguments
    ///
    /// - `&str` - Lowercase vendor identifier tag.
    ///
    /// # Returns
    ///
    /// - `AgentRuleVendor` - Matched vendor variant defaulting to `AgentRuleVendor::AgentSkills`.
    #[must_use]
    pub fn vendor_from_tag(tag: &str) -> AgentRuleVendor {
        vendor_from_tag(tag)
    }
}

/// Exponential 30-day half-life decay calculation for [`SkillUsageEntry`].
impl SkillUsageEntry {
    /// Returns the decayed usage score evaluated at `now_epoch_secs` (`score * 2^(-dt / 30d)`).
    ///
    /// # Arguments
    ///
    /// - `u64` - Reference Unix UTC timestamp in seconds.
    ///
    /// # Returns
    ///
    /// - `f64` - Non-negative finite decayed usage score.
    #[must_use]
    pub fn decayed_score(&self, now_epoch_secs: u64) -> f64 {
        let base: f64 = self.get_score();
        if !base.is_finite() || base <= 0.0 {
            return 0.0;
        }
        let elapsed_secs: f64 =
            now_epoch_secs.saturating_sub(self.get_last_used_epoch_secs()) as f64;
        let factor: f64 = (-elapsed_secs / SKILL_USAGE_HALF_LIFE_SECS).exp2();
        let decayed: f64 = base * factor;
        if decayed.is_finite() && decayed > 0.0 {
            decayed
        } else {
            0.0
        }
    }
}

/// Usage recording, ranking lookup, and pin helpers for [`SkillUsageStore`].
impl SkillUsageStore {
    /// Returns the current 30-day half-life decayed usage score for `skill_id` (`0.0` when unseen).
    ///
    /// # Arguments
    ///
    /// - `&str` - External skill identifier.
    /// - `u64` - Reference Unix UTC timestamp in seconds.
    ///
    /// # Returns
    ///
    /// - `f64` - Decayed usage score.
    #[must_use]
    pub fn score_for(&self, skill_id: &str, now_epoch_secs: u64) -> f64 {
        self.get_entries()
            .get(skill_id)
            .map_or(0.0, |entry: &SkillUsageEntry| {
                entry.decayed_score(now_epoch_secs)
            })
    }

    /// Returns `true` when `skill_id` is explicitly pinned for priority description retention.
    ///
    /// # Arguments
    ///
    /// - `&str` - External skill identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when pinned.
    #[must_use]
    pub fn is_pinned(&self, skill_id: &str) -> bool {
        self.get_pinned_ids().contains(skill_id)
    }

    /// Records a single load of `skill_id` at `now_epoch_secs` using `s <- s * 2^(-dt / 30d) + 1`.
    ///
    /// # Arguments
    ///
    /// - `&str` - External skill identifier.
    /// - `u64` - Unix UTC timestamp in seconds when the skill was loaded.
    pub fn record_use(&mut self, skill_id: &str, now_epoch_secs: u64) {
        let trimmed: &str = skill_id.trim();
        if trimmed.is_empty() {
            return;
        }
        let prev_decayed: f64 = self.score_for(trimmed, now_epoch_secs);
        let prev_count: u64 = self
            .get_entries()
            .get(trimmed)
            .map_or(0, SkillUsageEntry::get_use_count);
        let mut updated: SkillUsageEntry = SkillUsageEntry::default();
        let _: &mut SkillUsageEntry = updated
            .set_score(prev_decayed + 1.0)
            .set_last_used_epoch_secs(now_epoch_secs)
            .set_use_count(prev_count.saturating_add(1));
        let _: Option<SkillUsageEntry> =
            self.get_mut_entries().insert(trimmed.to_string(), updated);
    }

    /// Adds or removes `skill_id` from the explicitly pinned skill identifier set.
    ///
    /// # Arguments
    ///
    /// - `&str` - External skill identifier.
    /// - `bool` - `true` to pin, `false` to unpin.
    pub fn set_pinned(&mut self, skill_id: &str, pinned: bool) {
        let trimmed: &str = skill_id.trim();
        if trimmed.is_empty() {
            return;
        }
        if pinned {
            let _: bool = self.get_mut_pinned_ids().insert(trimmed.to_string());
        } else {
            let _: bool = self.get_mut_pinned_ids().remove(trimmed);
        }
    }
}
