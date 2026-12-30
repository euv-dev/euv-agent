use super::*;

/// Property-rights territory leasing and deduplicated fact ledger operations for [`CoordinationBlackboard`].
impl CoordinationBlackboard {
    /// Acquires a shared read guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockReadGuard<'_, CoordinationBlackboardInner>` - Shared read guard.
    fn read_inner(&self) -> RwLockReadGuard<'_, CoordinationBlackboardInner> {
        let Self { inner } = self;
        safe_rwlock_read(inner)
    }

    /// Acquires an exclusive write guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockWriteGuard<'_, CoordinationBlackboardInner>` - Exclusive write guard.
    fn write_inner(&self) -> RwLockWriteGuard<'_, CoordinationBlackboardInner> {
        let Self { inner } = self;
        safe_rwlock_write(inner)
    }

    /// Atomically claims one or more normalized workspace path prefixes for `owner_agent`, rejecting overlapping exclusive lease conflicts.
    ///
    /// # Arguments
    ///
    /// - `&str` - Claiming agent roster handle.
    /// - `&[String]` - Workspace-relative file or directory path prefixes to lease.
    /// - `bool` - `true` for exclusive write lease; `false` for shared read lease.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<TerritoryLease>, String>` - Acquired leases or conflict diagnostic naming the conflicting owner and path.
    pub fn claim_paths(
        &self,
        owner_agent: &str,
        paths: &[String],
        exclusive: bool,
    ) -> Result<Vec<TerritoryLease>, String> {
        let owner: &str = owner_agent.trim();
        if owner.is_empty() {
            return Err(ERR_LEASE_EMPTY_OWNER.to_string());
        }
        let mut normalized: Vec<String> = Vec::new();
        for raw in paths.iter() {
            let clean: String = normalize_lease_path(raw);
            if !clean.is_empty() && !normalized.iter().any(|p: &String| p == &clean) {
                normalized.push(clean);
            }
        }
        if normalized.is_empty() {
            return Ok(Vec::new());
        }
        let mut guard: RwLockWriteGuard<'_, CoordinationBlackboardInner> = self.write_inner();
        for candidate in normalized.iter() {
            for existing in guard.leases.iter() {
                if existing.get_owner_agent().eq_ignore_ascii_case(owner) {
                    continue;
                }
                if (exclusive || existing.get_exclusive())
                    && lease_paths_overlap(candidate, existing.get_path_prefix())
                {
                    return Err(format!(
                        "territory conflict on `{candidate}`: already leased by `@{}` (`{}`)",
                        existing.get_owner_agent(),
                        existing.get_path_prefix()
                    ));
                }
            }
        }
        guard.revision = guard.revision.saturating_add(1);
        let rev: u64 = guard.revision;
        let mut granted: Vec<TerritoryLease> = Vec::with_capacity(normalized.len());
        for path_prefix in normalized.into_iter() {
            if let Some(existing) = guard.leases.iter_mut().find(|l: &&mut TerritoryLease| {
                l.get_owner_agent().eq_ignore_ascii_case(owner)
                    && l.get_path_prefix() == &path_prefix
            }) {
                let _: &mut TerritoryLease = existing
                    .set_exclusive(existing.get_exclusive() || exclusive)
                    .set_acquired_revision(rev);
                granted.push(existing.clone());
            } else {
                let lease: TerritoryLease =
                    TerritoryLease::new(path_prefix, owner.to_string(), exclusive, rev);
                guard.leases.push(lease.clone());
                granted.push(lease);
            }
        }
        Ok(granted)
    }

    /// Releases all territory leases held by `owner_agent`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Agent roster handle whose leases should be released.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of released territory leases.
    pub fn release_paths(&self, owner_agent: &str) -> usize {
        let owner: &str = owner_agent.trim();
        let mut guard: RwLockWriteGuard<'_, CoordinationBlackboardInner> = self.write_inner();
        let before: usize = guard.leases.len();
        guard
            .leases
            .retain(|lease: &TerritoryLease| !lease.get_owner_agent().eq_ignore_ascii_case(owner));
        let released: usize = before.saturating_sub(guard.leases.len());
        if released > 0 {
            guard.revision = guard.revision.saturating_add(1);
        }
        released
    }

    /// Checks whether `owner_agent` accessing `path` conflicts with any existing lease held by another agent.
    ///
    /// # Arguments
    ///
    /// - `&str` - Requesting agent roster handle.
    /// - `&str` - Candidate workspace-relative path.
    /// - `bool` - `true` for a write access check, `false` for read access.
    ///
    /// # Returns
    ///
    /// - `Option<TerritoryLease>` - Conflicting lease when blocked by another owner.
    #[must_use]
    pub fn check_conflict(
        &self,
        owner_agent: &str,
        path: &str,
        write: bool,
    ) -> Option<TerritoryLease> {
        let clean: String = normalize_lease_path(path);
        if clean.is_empty() {
            return None;
        }
        let owner: &str = owner_agent.trim();
        let guard: RwLockReadGuard<'_, CoordinationBlackboardInner> = self.read_inner();
        guard
            .leases
            .iter()
            .find(|lease: &&TerritoryLease| {
                !lease.get_owner_agent().eq_ignore_ascii_case(owner)
                    && (write || lease.get_exclusive())
                    && lease_paths_overlap(&clean, lease.get_path_prefix())
            })
            .cloned()
    }

    /// Internal helper publishing a deduplicated fact while observing it into the shared associative memory and sparse SDR index.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical fact key.
    /// - `&str` - Compact verified fact value.
    /// - `&str` - Source agent roster handle.
    ///
    /// # Returns
    ///
    /// - `(BlackboardFact, Option<String>)` - Stored fact record paired with an optional conflict diagnostic when contradicting an existing grounded fact.
    fn publish_fact_inner(
        &self,
        key: &str,
        value: &str,
        source_agent: &str,
    ) -> (BlackboardFact, Option<String>) {
        let norm_key: String = key.trim().to_ascii_lowercase();
        let clean_val: String = TaskCharter::normalize_single_line(value, 220);
        let clean_src: String = if source_agent.trim().is_empty() {
            DEFAULT_COORD_ACTOR.to_string()
        } else {
            source_agent.trim().to_string()
        };
        let mut guard: RwLockWriteGuard<'_, CoordinationBlackboardInner> = self.write_inner();
        if let Some(existing) = guard.facts.get(&norm_key)
            && existing.get_value() == &clean_val
            && existing.get_source_agent() == &clean_src
        {
            return (existing.clone(), None);
        }
        let pre_conflict: Option<String> =
            guard
                .engram
                .check_claim_conflict(&norm_key, COORD_FACT_RELATION_IS, &clean_val);
        let entry_conflict: Option<String> = guard
            .engram
            .observe_entry(&norm_key, &clean_src, &clean_val);
        let _: Option<String> =
            guard
                .engram
                .observe_fact(&norm_key, COORD_FACT_RELATION_IS, &clean_val);
        let conflict: Option<String> = pre_conflict.or(entry_conflict);
        let sparse_doc: String = format!("{norm_key} {clean_val}");
        guard.sparse_router.upsert(&norm_key, &sparse_doc);
        guard.finding_router.upsert(&norm_key, &clean_val);
        guard.revision = guard.revision.saturating_add(1);
        let rev: u64 = guard.revision;
        let fact: BlackboardFact = BlackboardFact::new(norm_key.clone(), clean_val, clean_src, rev);
        let _: Option<BlackboardFact> = guard.facts.insert(norm_key, fact.clone());
        (fact, conflict)
    }

    /// Publishes or updates a deduplicated verified workspace fact keyed by normalized lowercase key.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical fact key.
    /// - `&str` - Compact verified fact value.
    /// - `&str` - Source agent roster handle.
    ///
    /// # Returns
    ///
    /// - `BlackboardFact` - Stored deduplicated fact record with assigned revision.
    pub fn publish_fact(&self, key: &str, value: &str, source_agent: &str) -> BlackboardFact {
        self.publish_fact_inner(key, value, source_agent).0
    }

    /// Publishes or updates a verified workspace fact while checking for contradictions against existing grounded blackboard facts.
    ///
    /// # Arguments
    ///
    /// - `String` - Canonical fact key.
    /// - `String` - Compact verified fact value.
    /// - `String` - Source agent roster handle.
    ///
    /// # Returns
    ///
    /// - `(BlackboardFact, Option<String>)` - Stored fact record and optional conflict diagnostic when contradicting an existing grounded fact.
    pub fn publish_fact_guarded(
        &self,
        key: String,
        value: String,
        source_agent: String,
    ) -> (BlackboardFact, Option<String>) {
        self.publish_fact_inner(&key, &value, &source_agent)
    }

    /// Checks whether a candidate `(subject, relation, object)` claim contradicts an existing grounded fact on this blackboard.
    ///
    /// # Arguments
    ///
    /// - `&str` - Subject symbol.
    /// - `&str` - Relation symbol.
    /// - `&str` - Proposed object symbol.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Conflict description when an existing grounded fact contradicts the claim.
    #[must_use]
    pub fn check_claim_conflict(
        &self,
        subject: &str,
        relation: &str,
        object: &str,
    ) -> Option<String> {
        let guard: RwLockReadGuard<'_, CoordinationBlackboardInner> = self.read_inner();
        guard.engram.check_claim_conflict(subject, relation, object)
    }

    /// Evaluates a batch of worker findings against published blackboard facts via sparse SDR batch retrieval, flagging strong duplicates.
    ///
    /// # Arguments
    ///
    /// - `&[&str]` - Candidate finding strings reported by one or more workers.
    ///
    /// # Returns
    ///
    /// - `Vec<bool>` - Per-finding boolean flags where `true` indicates a strong duplicate of an already-published blackboard fact.
    #[must_use]
    pub fn deduplicate_findings_batch(&self, findings: &[&str]) -> Vec<bool> {
        if findings.is_empty() {
            return Vec::new();
        }
        let guard: RwLockReadGuard<'_, CoordinationBlackboardInner> = self.read_inner();
        if guard.finding_router.is_empty() {
            return vec![false; findings.len()];
        }
        let (batch_hits, _): (Vec<Vec<SparseSearchHit>>, SparseBackendKind) = guard
            .finding_router
            .query_batch(findings, COORD_DEDUP_MIN_OVERLAP, 1);
        batch_hits
            .iter()
            .zip(findings.iter())
            .map(|(hits, finding): (&Vec<SparseSearchHit>, &&str)| {
                if finding.trim().is_empty() {
                    return false;
                }
                hits.first().is_some_and(|hit: &SparseSearchHit| {
                    hit.get_overlap() >= COORD_DEDUP_MIN_OVERLAP
                        && hit.get_score_bps() >= COORD_DEDUP_MIN_SCORE_BPS
                })
            })
            .collect()
    }

    /// Runs a strict closed-world grounded fact pre-check against the shared blackboard memory index.
    ///
    /// # Arguments
    ///
    /// - `&str` - Structured wildcard triple (`S R ?`), claim (`S R O`), or natural-language query.
    ///
    /// # Returns
    ///
    /// - `GroundedPreCheckResult` - Closed-world verdict (`Grounded`, `Uncertain`, `Unknown`, or `Contradicted`) with answer, citations, or conflict diagnostics.
    #[must_use]
    pub fn precheck_grounded_fact(&self, query: &str) -> GroundedPreCheckResult {
        let guard: RwLockReadGuard<'_, CoordinationBlackboardInner> = self.read_inner();
        guard.engram.ask_grounded(query)
    }

    /// Retrieves a verified fact by key (case-insensitive).
    ///
    /// # Arguments
    ///
    /// - `&str` - Fact key to look up.
    ///
    /// # Returns
    ///
    /// - `Option<BlackboardFact>` - Cloned fact when present.
    #[must_use]
    pub fn get_fact(&self, key: &str) -> Option<BlackboardFact> {
        let norm_key: String = key.trim().to_ascii_lowercase();
        let guard: RwLockReadGuard<'_, CoordinationBlackboardInner> = self.read_inner();
        guard.facts.get(&norm_key).cloned()
    }

    /// Returns up to `limit` relevant facts prioritized by keyword overlap fused with sparse SDR semantic/CJK overlap and recency revision.
    ///
    /// # Arguments
    ///
    /// - `&str` - Task objective or prompt text used to score relevance.
    /// - `usize` - Maximum number of facts returned.
    ///
    /// # Returns
    ///
    /// - `Vec<BlackboardFact>` - Ranked compact fact list for scoped delegation.
    #[must_use]
    pub fn relevant_facts(&self, query: &str, limit: usize) -> Vec<BlackboardFact> {
        if limit == 0 {
            return Vec::new();
        }
        let guard: RwLockReadGuard<'_, CoordinationBlackboardInner> = self.read_inner();
        let terms: Vec<String> = query
            .to_ascii_lowercase()
            .split(|c: char| !c.is_alphanumeric() && c != '_' && c != '.' && c != '/')
            .filter(|w: &&str| w.len() >= 3)
            .map(str::to_string)
            .collect();
        let sparse_hits: Vec<SparseSearchHit> =
            guard
                .sparse_router
                .query(query, COORD_RELEVANT_SPARSE_MIN_OVERLAP, guard.facts.len());
        let mut sparse_scores: HashMap<String, u16> = HashMap::with_capacity(sparse_hits.len());
        for hit in sparse_hits.into_iter() {
            let _: Option<u16> = sparse_scores.insert(hit.get_id().clone(), hit.get_score_bps());
        }
        let mut scored: Vec<(u64, u64, BlackboardFact)> = guard
            .facts
            .values()
            .map(|fact: &BlackboardFact| {
                let hay: String = format!(
                    "{} {}",
                    fact.get_key().to_ascii_lowercase(),
                    fact.get_value().to_ascii_lowercase()
                );
                let hits: usize = terms
                    .iter()
                    .filter(|term: &&String| hay.contains(term.as_str()))
                    .count();
                let sparse_bps: u16 = sparse_scores.get(fact.get_key()).copied().unwrap_or(0);
                let fused_score: u64 = (hits as u64)
                    .saturating_mul(COORD_RELEVANT_KEYWORD_WEIGHT)
                    .saturating_add(u64::from(sparse_bps));
                (fused_score, fact.get_revision(), fact.clone())
            })
            .collect();
        scored.sort_by(
            |a: &(u64, u64, BlackboardFact), b: &(u64, u64, BlackboardFact)| {
                b.0.cmp(&a.0)
                    .then_with(|| b.1.cmp(&a.1))
                    .then_with(|| a.2.get_key().cmp(b.2.get_key()))
            },
        );
        scored
            .into_iter()
            .take(limit)
            .map(|(_, _, fact): (u64, u64, BlackboardFact)| fact)
            .collect()
    }

    /// Returns an immutable UI-friendly snapshot of active leases and verified facts.
    ///
    /// # Returns
    ///
    /// - `CoordinationBlackboardSnapshot` - Cloned leases, sorted facts, and revision.
    #[must_use]
    pub fn snapshot(&self) -> CoordinationBlackboardSnapshot {
        let guard: RwLockReadGuard<'_, CoordinationBlackboardInner> = self.read_inner();
        let facts: Vec<BlackboardFact> = guard.facts.values().cloned().collect();
        CoordinationBlackboardSnapshot::new(guard.leases.clone(), facts, guard.revision)
    }

    /// Clears all leases and facts when resetting a conversation thread.
    pub fn clear(&self) {
        let mut guard: RwLockWriteGuard<'_, CoordinationBlackboardInner> = self.write_inner();
        guard.leases.clear();
        guard.facts.clear();
        guard.engram.clear();
        guard.sparse_router.clear();
        guard.finding_router.clear();
        guard.revision = guard.revision.saturating_add(1);
    }
}

/// Optional validation error accessor for [`PreFlightValidationResult`].
impl PreFlightValidationResult {
    /// Returns the pre-flight contract error message when validation failed.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Validation diagnostic when rejected, or `None` when ready to execute.
    #[must_use]
    pub fn try_get_validation_error(&self) -> Option<&str> {
        let Self {
            validation_error, ..
        } = self;
        validation_error.as_deref()
    }
}

/// Escalating recovery coaching and circuit-breaking doom-loop prevention for [`ToolFailureAdvisor`].
impl ToolFailureAdvisor {
    /// Records a tool invocation outcome and returns `(optional_hint, doom_loop_prevented)`:
    /// - Success clears consecutive failure tracking for `(tool_name, target_key)`.
    /// - 1st error emits targeted recovery coaching tailored to `tool_name`.
    /// - 2nd+ repeated error triggers a circuit-breaking strategy pivot warning and marks `doom_loop_prevented = true`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Invoked tool name.
    /// - `&str` - Canonical normalized target identifier (`path`, `command`, `query`, or args).
    /// - `&str` - Brief error diagnostic from the tool result.
    /// - `bool` - `true` when the tool returned an error or failed pre-flight validation.
    ///
    /// # Returns
    ///
    /// - `(Option<String>, bool)` - `(actionable_coaching_or_circuit_break, doom_loop_prevented)`.
    pub fn record_outcome(
        &mut self,
        tool_name: &str,
        target_key: &str,
        error_summary: &str,
        is_error: bool,
    ) -> (Option<String>, bool) {
        let key: (String, String) = (tool_name.to_string(), target_key.to_string());
        if !is_error {
            let _: Option<usize> = self.get_mut_target_errors().remove(&key);
            let _: Option<usize> = self.get_mut_tool_errors().remove(tool_name);
            return (None, false);
        }
        let target_entry: &mut usize = self.get_mut_target_errors().entry(key).or_insert(0);
        *target_entry = target_entry.saturating_add(1);
        let target_count: usize = *target_entry;
        let tool_entry: &mut usize = self
            .get_mut_tool_errors()
            .entry(tool_name.to_string())
            .or_insert(0);
        *tool_entry = tool_entry.saturating_add(1);
        let snippet: String = TaskCharter::normalize_single_line(error_summary, 140);
        if target_count >= CIRCUIT_BREAK_FAILURE_THRESHOLD {
            let pivot: String = format!(
                "Circuit-breaker: `{tool_name}` failed {target_count} consecutive times on `{target_key}` ({snippet}). STOP repeating this call; switch strategy (inspect with `read_file`/`list_directory`, change approach, or report blocker to user)."
            );
            return (Some(pivot), true);
        }
        let coaching: &str = match tool_name {
            TOOL_EDIT_FILE | TOOL_MULTI_EDIT_FILE | TOOL_APPLY_PATCH => COACH_EDIT_FILE,
            TOOL_READ_FILE | TOOL_BATCH_READ_FILES | TOOL_FILE_OUTLINE | TOOL_FILE_STAT => {
                COACH_READ_FILE
            }
            TOOL_WRITE_FILE => COACH_WRITE_FILE,
            TOOL_RUN_COMMAND => COACH_RUN_COMMAND,
            TOOL_SEARCH_FILES => COACH_SEARCH_FILES,
            _ => COACH_GENERIC_TOOL,
        };
        (Some(coaching.to_string()), false)
    }
}

/// Static associated API wrappers on `CoordinationBlackboard`.
impl CoordinationBlackboard {
    /// Constructs a scoped [`WorkContract`] for a sub-agent pulling only relevant constraints and verified facts instead of raw parent chat history.
    ///
    /// # Arguments
    ///
    /// - `&SubAgentProfile` - Sub-agent profile supplying roster name, role, read-only policy, and step limit.
    /// - `&TaskCharter` - Parent thread mission charter supplying hard constraints.
    /// - `&CoordinationBlackboard` - Shared blackboard supplying relevant verified workspace facts.
    /// - `&str` - Assigned task identifier.
    /// - `&str` - Concise single-purpose assignment objective.
    /// - `Vec<String>` - Explicit workspace paths owned by this sub-agent.
    ///
    /// # Returns
    ///
    /// - `WorkContract` - Compact structured work order ready for isolated sub-agent execution.
    #[must_use]
    pub fn build_subagent_work_contract(
        profile: &SubAgentProfile,
        charter: &TaskCharter,
        blackboard: &CoordinationBlackboard,
        task_id: &str,
        objective: &str,
        owned_paths: Vec<String>,
    ) -> WorkContract {
        build_subagent_work_contract(
            profile,
            charter,
            blackboard,
            task_id,
            objective,
            owned_paths,
        )
    }

    /// Constructs a scoped [`WorkContract`] for a sub-agent while preserving the inherited parent [`PermissionMode`] (including [`PermissionMode::Yolo`]) unless the profile enforces read-only execution.
    ///
    /// # Arguments
    ///
    /// - `&SubAgentProfile` - Sub-agent profile supplying roster name, role, read-only policy, and step limit.
    /// - `&TaskCharter` - Parent thread mission charter supplying hard constraints.
    /// - `&CoordinationBlackboard` - Shared blackboard supplying relevant verified workspace facts.
    /// - `&str` - Assigned task identifier.
    /// - `&str` - Concise single-purpose assignment objective.
    /// - `Vec<String>` - Explicit workspace paths owned by this sub-agent.
    /// - `PermissionMode` - Inherited parent permission posture preserved when writable.
    ///
    /// # Returns
    ///
    /// - `WorkContract` - Compact structured work order preserving effective permission mode and scoped context.
    #[must_use]
    pub fn build_subagent_work_contract_with_permission(
        profile: &SubAgentProfile,
        charter: &TaskCharter,
        blackboard: &CoordinationBlackboard,
        task_id: &str,
        objective: &str,
        owned_paths: Vec<String>,
        parent_mode: PermissionMode,
    ) -> WorkContract {
        build_subagent_work_contract_with_permission(
            profile,
            charter,
            blackboard,
            task_id,
            objective,
            owned_paths,
            parent_mode,
        )
    }
}

/// Static associated helpers on [`ToolFilterOutcome`] for deferred tool loading and depth-scoped discovery.
#[cfg(not(target_arch = "wasm32"))]
impl ToolFilterOutcome {
    /// Returns `true` when extended tool schemas exceed the inline count (`64`) or token (`min(27_500, 15% * window)`) threshold.
    ///
    /// # Arguments
    ///
    /// - `&[Value]` - Extended (MCP and plugin) tool schemas.
    /// - `u64` - Effective model context window size in tokens.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when extended tools should be deferred behind a frozen server-grouped catalog.
    #[must_use]
    pub fn should_defer_extended_tools(extended_tools: &[Value], effective_window: u64) -> bool {
        should_defer_extended_tools(extended_tools, effective_window)
    }

    /// Builds a canonically sorted, all-or-count server-grouped frozen catalog capped at `max_tokens`.
    ///
    /// # Arguments
    ///
    /// - `&[Value]` - Deferred tool schema definitions.
    /// - `&[PluginToolSpec]` - Active plugin tool specs for MCP bridge server lookup.
    /// - `usize` - Maximum estimated token budget for the rendered catalog.
    ///
    /// # Returns
    ///
    /// - `String` - Deterministic frozen catalog text with all-or-count server lines.
    #[must_use]
    pub fn build_frozen_tool_catalog(
        deferred_tools: &[Value],
        plugin_tools: &[PluginToolSpec],
        max_tokens: usize,
    ) -> String {
        build_frozen_tool_catalog(deferred_tools, plugin_tools, max_tokens)
    }

    /// Executes `tool_search`, returning ranked matching tool metadata and JSON schemas strictly inside the JSON result string.
    ///
    /// # Arguments
    ///
    /// - `&[Value]` - Full catalog of OpenAI-compatible tool schemas.
    /// - `AgentCoordinationRole` - Active agent role governing domain authorization.
    /// - `u8` - Current sub-agent delegation depth (`0` for root).
    /// - `&Value` - Parsed `tool_search` arguments object.
    /// - `&[PluginToolSpec]` - Active plugin tool specs for server grouping and classification.
    ///
    /// # Returns
    ///
    /// - `String` - Compact JSON tool result payload containing matching schemas without altering top-level `tools`.
    #[must_use]
    pub fn execute_tool_search(
        all_tools: &[Value],
        role: AgentCoordinationRole,
        depth: u8,
        args: &Value,
        plugin_tools: &[PluginToolSpec],
    ) -> String {
        execute_tool_search_tool(all_tools, role, depth, args, plugin_tools)
    }
}

/// Static associated preparation helpers on [`PreparedMcpInvoke`].
#[cfg(not(target_arch = "wasm32"))]
impl PreparedMcpInvoke {
    /// Validates, authorizes, checks live availability, and losslessly coerces arguments for an `mcp_invoke` call.
    ///
    /// # Arguments
    ///
    /// - `&[Value]` - Frozen session catalog of OpenAI-compatible tool schemas.
    /// - `Option<&HashSet<String>>` - Optional live tool name set detecting frozen-but-removed tools.
    /// - `AgentCoordinationRole` - Active agent role governing domain authorization.
    /// - `u8` - Current sub-agent delegation depth (`0` for root).
    /// - `&Value` - Parsed `mcp_invoke` arguments object.
    /// - `&[PluginToolSpec]` - Active plugin tool specs for server grouping and classification.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Prepared invocation payload or structured JSON error payload.
    pub fn prepare(
        all_tools: &[Value],
        live_tool_names: Option<&HashSet<String>>,
        role: AgentCoordinationRole,
        depth: u8,
        args: &Value,
        plugin_tools: &[PluginToolSpec],
    ) -> Result<Self, String> {
        prepare_mcp_invoke_call(all_tools, live_tool_names, role, depth, args, plugin_tools)
    }
}
