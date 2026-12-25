use super::*;

/// Behavioral methods for [`SwarmMemberState`].
impl SwarmMemberState {
    /// Returns the human-readable status label for UI lanes and badges.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Status label string.
    #[must_use]
    pub fn display_label(&self) -> &'static str {
        match self {
            Self::Waiting => SWARM_STATE_WAITING,
            Self::Working => SWARM_STATE_WORKING,
            Self::Stopped => SWARM_STATE_STOPPED,
            Self::Killed => SWARM_STATE_KILLED,
        }
    }
}

/// Behavioral methods for [`SwarmWorkspaceMode`].
impl SwarmWorkspaceMode {
    /// Parses a workspace isolation string (`inherit`, `share`, `branch`).
    ///
    /// # Arguments
    ///
    /// - `&str` - User or CLI workspace mode string.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed workspace mode variant if recognized.
    #[must_use]
    pub fn from_str_loose(raw: &str) -> Option<Self> {
        let normalized: String = raw.trim().to_ascii_lowercase();
        match normalized.as_str() {
            SWARM_WS_INHERIT => Some(Self::Inherit),
            SWARM_WS_SHARE => Some(Self::Share),
            SWARM_WS_BRANCH => Some(Self::Branch),
            _ => None,
        }
    }

    /// Returns the canonical lowercase identifier for this workspace mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Workspace mode identifier.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Inherit => SWARM_WS_INHERIT,
            Self::Share => SWARM_WS_SHARE,
            Self::Branch => SWARM_WS_BRANCH,
        }
    }
}

/// Behavioral methods for [`AsyncSubAgentTaskState`].
impl AsyncSubAgentTaskState {
    /// Returns the human-readable status label for UI badges and tables.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Status display label.
    #[must_use]
    pub fn display_label(&self) -> &'static str {
        match self {
            Self::Queued => ASYNC_TASK_LABEL_QUEUED,
            Self::Running => ASYNC_TASK_LABEL_RUNNING,
            Self::Waiting => ASYNC_TASK_LABEL_WAITING,
            Self::Completed => ASYNC_TASK_LABEL_COMPLETED,
            Self::Failed => ASYNC_TASK_LABEL_FAILED,
            Self::TimedOut => ASYNC_TASK_LABEL_TIMED_OUT,
            Self::Cancelled => ASYNC_TASK_LABEL_CANCELLED,
        }
    }

    /// Returns the canonical lowercase wire identifier for this task state.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Wire state string.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Queued => ASYNC_TASK_STATE_QUEUED,
            Self::Running => ASYNC_TASK_STATE_RUNNING,
            Self::Waiting => ASYNC_TASK_STATE_WAITING,
            Self::Completed => ASYNC_TASK_STATE_COMPLETED,
            Self::Failed => ASYNC_TASK_STATE_FAILED,
            Self::TimedOut => ASYNC_TASK_STATE_TIMED_OUT,
            Self::Cancelled => ASYNC_TASK_STATE_CANCELLED,
        }
    }

    /// Returns `true` when this task state is terminal and will no longer change.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `Completed`, `Failed`, `TimedOut`, or `Cancelled`.
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Failed | Self::TimedOut | Self::Cancelled
        )
    }
}

/// Behavioral methods for [`AsyncSubAgentWaitMode`].
impl AsyncSubAgentWaitMode {
    /// Parses a wait barrier mode string (`"all"` or `"any"`), defaulting to `All`.
    ///
    /// # Arguments
    ///
    /// - `&str` - User or tool wait mode string.
    ///
    /// # Returns
    ///
    /// - `Self` - Parsed wait barrier mode.
    #[must_use]
    pub fn from_str_loose(raw: &str) -> Self {
        let normalized: String = raw.trim().to_ascii_lowercase();
        if normalized == ASYNC_WAIT_MODE_ANY {
            Self::Any
        } else {
            Self::All
        }
    }

    /// Returns the canonical lowercase string identifier for this wait mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"all"` or `"any"`.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::All => ASYNC_WAIT_MODE_ALL,
            Self::Any => ASYNC_WAIT_MODE_ANY,
        }
    }
}

/// Behavioral methods for [`AiSubAgentDirectiveAction`].
impl AiSubAgentDirectiveAction {
    /// Parses an AI directive action verb loosely.
    ///
    /// # Arguments
    ///
    /// - `&str` - Action verb string (`define`, `spawn`, `dispatch_batch`, `wait`).
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching directive action if recognized.
    #[must_use]
    pub fn from_str_loose(raw: &str) -> Option<Self> {
        let normalized: String = raw.trim().to_ascii_lowercase();
        match normalized.as_str() {
            AI_DIRECTIVE_DEFINE => Some(Self::Define),
            AI_DIRECTIVE_SPAWN => Some(Self::Spawn),
            AI_DIRECTIVE_DISPATCH_BATCH | AI_DIRECTIVE_BATCH_ALIAS => Some(Self::DispatchBatch),
            AI_DIRECTIVE_WAIT => Some(Self::Wait),
            _ => None,
        }
    }

    /// Returns the canonical lowercase action verb string.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical action string.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Define => AI_DIRECTIVE_DEFINE,
            Self::Spawn => AI_DIRECTIVE_SPAWN,
            Self::DispatchBatch => AI_DIRECTIVE_DISPATCH_BATCH,
            Self::Wait => AI_DIRECTIVE_WAIT,
        }
    }
}

/// Default implementation for [`SubAgentProfile`].
impl Default for SubAgentProfile {
    /// Creates an enabled empty sub-agent profile with default step limits and zero built-in prompt text.
    ///
    /// # Returns
    ///
    /// - `Self` - Clean default profile.
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            role: String::new(),
            description: String::new(),
            model_profile_id: String::new(),
            system_prompt: String::new(),
            workspace_mode: SwarmWorkspaceMode::Inherit,
            read_only: false,
            allowed_tools: Vec::new(),
            max_tool_steps: SUBAGENT_DEFAULT_MAX_TOOL_STEPS,
            enabled: true,
            can_delegate: false,
        }
    }
}

/// Validation and sanitization operations for [`SubAgentProfile`].
impl SubAgentProfile {
    /// Returns a normalized, range-clamped copy of this sub-agent profile safe for persistence and runtime execution.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized sub-agent profile.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        let raw_name: &str = if self.get_name().trim().is_empty() {
            self.get_id().trim()
        } else {
            self.get_name().trim()
        };
        let norm_name: String = normalize_subagent_name(raw_name);
        let norm_id: String = if self.get_id().trim().is_empty() {
            norm_name.clone()
        } else {
            normalize_subagent_name(self.get_id())
        };
        let role: String = if self.get_role().trim().is_empty() {
            SUBAGENT_ROLE_GENERAL.to_string()
        } else {
            self.get_role().trim().to_string()
        };
        let mut dedup_tools: Vec<String> = Vec::new();
        for tool in self.get_allowed_tools().iter() {
            let trimmed: &str = tool.trim();
            if !trimmed.is_empty()
                && !dedup_tools
                    .iter()
                    .any(|existing: &String| existing == trimmed)
            {
                dedup_tools.push(trimmed.to_string());
            }
        }
        let raw_steps: usize = self.get_max_tool_steps();
        let clamped_steps: usize = if raw_steps == 0 {
            SUBAGENT_DEFAULT_MAX_TOOL_STEPS
        } else {
            raw_steps.clamp(SUBAGENT_MIN_TOOL_STEPS, SUBAGENT_MAX_TOOL_STEPS)
        };
        let mut out: Self = Self::new(
            norm_id,
            norm_name,
            role,
            self.get_workspace_mode(),
            self.get_read_only(),
        );
        let _: &mut Self = out
            .set_description(self.get_description().trim().to_string())
            .set_model_profile_id(self.get_model_profile_id().trim().to_string())
            .set_system_prompt(self.get_system_prompt().trim().to_string())
            .set_allowed_tools(dedup_tools)
            .set_max_tool_steps(clamped_steps)
            .set_enabled(self.get_enabled())
            .set_can_delegate(self.get_can_delegate());
        out
    }
}

/// Default implementation for [`SubAgentConfigStore`] with strictly zero built-in profiles or prompts.
impl Default for SubAgentConfigStore {
    /// Creates an empty sub-agent configuration store with safe concurrency and handoff limits.
    ///
    /// # Returns
    ///
    /// - `Self` - Clean empty sub-agent store.
    fn default() -> Self {
        Self {
            profiles: Vec::new(),
            max_concurrent_agents: SUBAGENT_DEFAULT_MAX_CONCURRENT,
            max_handoff_hops: SUBAGENT_DEFAULT_MAX_HANDOFF_HOPS,
            auto_route_mentions: true,
            coordinator_model_profile_id: String::new(),
            default_worker_model_profile_id: String::new(),
            execution_regime: SubAgentExecutionRegime::Auto,
        }
    }
}

/// Query, mutation, and sanitization methods for [`SubAgentConfigStore`].
impl SubAgentConfigStore {
    /// Returns a deduplicated, range-clamped copy of this configuration store.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized sub-agent configuration store.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        let mut seen_names: Vec<String> = Vec::new();
        let mut cleaned_profiles: Vec<SubAgentProfile> = Vec::new();
        for profile in self.get_profiles().iter() {
            let clean: SubAgentProfile = profile.sanitized();
            if !seen_names
                .iter()
                .any(|existing: &String| existing == clean.get_name())
            {
                seen_names.push(clean.get_name().clone());
                cleaned_profiles.push(clean);
            }
        }
        let raw_concurrent: usize = self.get_max_concurrent_agents();
        let clamped_concurrent: usize = if raw_concurrent == 0 {
            SUBAGENT_DEFAULT_MAX_CONCURRENT
        } else {
            raw_concurrent.clamp(SUBAGENT_MIN_CONCURRENT, SUBAGENT_MAX_CONCURRENT)
        };
        let raw_hops: usize = self.get_max_handoff_hops();
        let clamped_hops: usize = if raw_hops == 0 {
            SUBAGENT_DEFAULT_MAX_HANDOFF_HOPS
        } else {
            raw_hops.clamp(SUBAGENT_MIN_HANDOFF_HOPS, SUBAGENT_MAX_HANDOFF_HOPS)
        };
        let mut clean_store: Self = Self::new(
            cleaned_profiles,
            clamped_concurrent,
            clamped_hops,
            self.get_auto_route_mentions(),
        );
        let _: &mut Self = clean_store
            .set_coordinator_model_profile_id(
                self.get_coordinator_model_profile_id().trim().to_string(),
            )
            .set_default_worker_model_profile_id(
                self.get_default_worker_model_profile_id()
                    .trim()
                    .to_string(),
            )
            .set_execution_regime(self.get_execution_regime());
        clean_store
    }

    /// Resolves the effective [`SubAgentExecutionRegime`] for `task_count` (`Auto` yields `Solo` when `task_count <= 1`).
    ///
    /// # Arguments
    ///
    /// - `usize` - Number of independent subtasks to execute.
    ///
    /// # Returns
    ///
    /// - `SubAgentExecutionRegime` - `Solo` or `Delegated`.
    #[must_use]
    pub fn effective_regime(&self, task_count: usize) -> SubAgentExecutionRegime {
        match self.get_execution_regime() {
            SubAgentExecutionRegime::Auto => {
                if task_count <= 1 {
                    SubAgentExecutionRegime::Solo
                } else {
                    SubAgentExecutionRegime::Delegated
                }
            }
            SubAgentExecutionRegime::Solo => SubAgentExecutionRegime::Solo,
            SubAgentExecutionRegime::Delegated => SubAgentExecutionRegime::Delegated,
        }
    }

    /// Finds a configured sub-agent profile by its `id` or roster `name` (case-insensitive).
    ///
    /// # Arguments
    ///
    /// - `&str` - Profile identifier or roster name.
    ///
    /// # Returns
    ///
    /// - `Option<&SubAgentProfile>` - Matching profile reference when present.
    #[must_use]
    pub fn find_profile(&self, id_or_name: &str) -> Option<&SubAgentProfile> {
        let target: String = id_or_name.trim().to_ascii_lowercase();
        if target.is_empty() {
            return None;
        }
        self.get_profiles().iter().find(|prof: &&SubAgentProfile| {
            prof.get_id().eq_ignore_ascii_case(&target)
                || prof.get_name().eq_ignore_ascii_case(&target)
        })
    }

    /// Inserts or replaces a sanitized sub-agent profile matched by `id` or `name`.
    ///
    /// # Arguments
    ///
    /// - `SubAgentProfile` - Profile to insert or update.
    pub fn upsert_profile(&mut self, profile: SubAgentProfile) {
        let clean: SubAgentProfile = profile.sanitized();
        let maybe_idx: Option<usize> =
            self.get_profiles()
                .iter()
                .position(|existing: &SubAgentProfile| {
                    existing.get_id() == clean.get_id() || existing.get_name() == clean.get_name()
                });
        match maybe_idx {
            Some(idx) => {
                self.get_mut_profiles()[idx] = clean;
            }
            None => {
                self.get_mut_profiles().push(clean);
            }
        }
    }

    /// Removes a sub-agent profile by `id` or `name`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Profile identifier or roster name.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching profile was removed.
    pub fn remove_profile(&mut self, id_or_name: &str) -> bool {
        let target: String = id_or_name.trim().to_ascii_lowercase();
        let before: usize = self.get_profiles().len();
        self.get_mut_profiles().retain(|prof: &SubAgentProfile| {
            !prof.get_id().eq_ignore_ascii_case(&target)
                && !prof.get_name().eq_ignore_ascii_case(&target)
        });
        self.get_profiles().len() != before
    }

    /// Returns references to all currently enabled sub-agent profiles.
    ///
    /// # Returns
    ///
    /// - `Vec<&SubAgentProfile>` - Enabled sub-agent profile references.
    #[must_use]
    pub fn enabled_profiles(&self) -> Vec<&SubAgentProfile> {
        self.get_profiles()
            .iter()
            .filter(|prof: &&SubAgentProfile| prof.get_enabled())
            .collect()
    }
}

/// Construction helpers for [`SubAgentDispatchRequest`].
impl SubAgentDispatchRequest {
    /// Builds a [`SubAgentDispatchRequest`] from a [`SubAgentProfile`], task brief, and requester actor.
    ///
    /// # Arguments
    ///
    /// - `&SubAgentProfile` - Configured sub-agent profile.
    /// - `String` - Assignment brief or handoff message.
    /// - `String` - Requesting roster actor (`coordinator` or delegating sub-agent).
    ///
    /// # Returns
    ///
    /// - `Self` - Populated dispatch request ready for synchronous or asynchronous execution.
    #[must_use]
    pub fn from_profile(profile: &SubAgentProfile, brief: String, requested_by: String) -> Self {
        let clean: SubAgentProfile = profile.sanitized();
        let mut req: Self = Self::new(
            clean.get_name().clone(),
            clean.get_role().clone(),
            brief,
            clean.get_workspace_mode(),
            clean.get_read_only(),
            requested_by,
        );
        let _: &mut Self = req
            .set_model_profile_id(clean.get_model_profile_id().clone())
            .set_system_prompt(clean.get_system_prompt().clone())
            .set_max_tool_steps(clean.get_max_tool_steps());
        req
    }
}

/// Default implementation for [`AiSubAgentDirective`].
impl Default for AiSubAgentDirective {
    /// Creates a default `Spawn` directive with standard timeout and inherit workspace mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Default directive payload.
    fn default() -> Self {
        Self {
            action: AiSubAgentDirectiveAction::Spawn,
            name: String::new(),
            role: String::new(),
            brief: String::new(),
            system_prompt: String::new(),
            model_profile_id: String::new(),
            workspace_mode: SwarmWorkspaceMode::Inherit,
            read_only: false,
            wait_mode: AsyncSubAgentWaitMode::All,
            timeout_ms: SUBAGENT_DEFAULT_WAIT_TIMEOUT_MS,
            task_ids: Vec::new(),
            agents: Vec::new(),
        }
    }
}

/// Conversion helpers for [`AiSubAgentDirective`].
impl AiSubAgentDirective {
    /// Converts this directive into a sanitized [`SubAgentProfile`] suitable for dynamic registration.
    ///
    /// # Returns
    ///
    /// - `SubAgentProfile` - Sanitized sub-agent profile populated from this directive.
    #[must_use]
    pub fn to_subagent_profile(&self) -> SubAgentProfile {
        let mut prof: SubAgentProfile = SubAgentProfile::new(
            self.get_name().clone(),
            self.get_name().clone(),
            self.get_role().clone(),
            self.get_workspace_mode(),
            self.get_read_only(),
        );
        let _: &mut SubAgentProfile = prof
            .set_description(self.get_brief().clone())
            .set_model_profile_id(self.get_model_profile_id().clone())
            .set_system_prompt(self.get_system_prompt().clone())
            .set_max_tool_steps(SUBAGENT_DEFAULT_MAX_TOOL_STEPS)
            .set_enabled(true)
            .set_can_delegate(true);
        prof.sanitized()
    }
}

/// Accessor helpers for optional fields on [`SwarmMember`].
impl SwarmMember {
    /// Returns the optional member name whose conversation history was forked.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Fork source member name if present.
    #[must_use]
    pub fn forked_from_name(&self) -> Option<&str> {
        let Self { forked_from, .. } = self;
        forked_from.as_deref()
    }
}

/// Model tier classification helpers for [`SubAgentModelTier`].
impl SubAgentModelTier {
    /// Classifies a model identifier or display label into `Small`, `Frontier`, or `Standard`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Model identifier or display label.
    ///
    /// # Returns
    ///
    /// - `Self` - Inferred capability/cost tier.
    #[must_use]
    pub fn classify_model_id(model_id: &str) -> Self {
        let lower: String = model_id.trim().to_ascii_lowercase();
        if MODEL_TIER_SMALL_TOKENS
            .iter()
            .any(|tok: &&str| lower.contains(*tok))
        {
            return Self::Small;
        }
        if MODEL_TIER_FRONTIER_TOKENS
            .iter()
            .any(|tok: &&str| lower.contains(*tok))
        {
            return Self::Frontier;
        }
        Self::Standard
    }

    /// Returns a numeric rank ordering `Small (0) < Standard (1) < Frontier (2)`.
    ///
    /// # Returns
    ///
    /// - `u8` - Ordinal tier rank.
    #[must_use]
    pub fn rank(&self) -> u8 {
        match self {
            Self::Small => 0,
            Self::Standard => 1,
            Self::Frontier => 2,
        }
    }
}

/// Weighted unit-cost and 90/10 preset builders for [`SubAgentModelPairingPreset`].
impl SubAgentModelPairingPreset {
    /// Computes weighted unit cost `p_u + 0.2 * p_c + 4.0 * p_o` when a profile defines positive pricing.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Candidate provider profile.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - Weighted per-million-token cost when configured and positive.
    #[must_use]
    fn weighted_unit_cost(profile: &ModelProviderProfile) -> Option<f64> {
        let pricing: &ModelPricingPerMillion = profile.try_get_pricing()?;
        let weighted: f64 =
            pricing.get_input() + (0.2 * pricing.get_cache_read()) + (4.0 * pricing.get_output());
        if weighted.is_finite() && weighted > 0.0 {
            Some(weighted)
        } else {
            None
        }
    }

    /// Builds a recommended 90/10 Coordinator/Worker pairing preset from configured provider `profiles`.
    ///
    /// # Arguments
    ///
    /// - `&[ModelProviderProfile]` - Available user-configured provider profiles.
    ///
    /// # Returns
    ///
    /// - `Self` - Preset selecting the strongest profile for the coordinator and cheapest/fastest profile for workers.
    #[must_use]
    pub fn recommended_90_10(profiles: &[ModelProviderProfile]) -> Self {
        if profiles.is_empty() {
            return Self::new(
                SUBAGENT_PAIRING_PRESET_NAME.to_string(),
                String::new(),
                String::new(),
                SUBAGENT_PAIRING_COORD_TRAFFIC_PCT,
                SUBAGENT_PAIRING_WORKER_TRAFFIC_PCT,
                SUBAGENT_PAIRING_EMPTY_RATIONALE.to_string(),
            );
        }
        let mut coord_idx: usize = 0;
        let mut worker_idx: usize = 0;
        for (idx, prof) in profiles.iter().enumerate().skip(1) {
            let cur_coord: &ModelProviderProfile = &profiles[coord_idx];
            let prof_tier: u8 = SubAgentModelTier::classify_model_id(&format!(
                "{} {}",
                prof.get_model_id(),
                prof.get_name()
            ))
            .rank();
            let coord_tier: u8 = SubAgentModelTier::classify_model_id(&format!(
                "{} {}",
                cur_coord.get_model_id(),
                cur_coord.get_name()
            ))
            .rank();
            let prof_cost: f64 = Self::weighted_unit_cost(prof).unwrap_or(0.0);
            let coord_cost: f64 = Self::weighted_unit_cost(cur_coord).unwrap_or(0.0);
            if prof_tier > coord_tier || (prof_tier == coord_tier && prof_cost > coord_cost) {
                coord_idx = idx;
            }
            let cur_worker: &ModelProviderProfile = &profiles[worker_idx];
            let worker_tier: u8 = SubAgentModelTier::classify_model_id(&format!(
                "{} {}",
                cur_worker.get_model_id(),
                cur_worker.get_name()
            ))
            .rank();
            let worker_cost: f64 = Self::weighted_unit_cost(cur_worker).unwrap_or(f64::INFINITY);
            let cand_worker_cost: f64 = Self::weighted_unit_cost(prof).unwrap_or(f64::INFINITY);
            if prof_tier < worker_tier
                || (prof_tier == worker_tier && cand_worker_cost < worker_cost)
            {
                worker_idx = idx;
            }
        }
        let coord: &ModelProviderProfile = &profiles[coord_idx];
        let worker: &ModelProviderProfile = &profiles[worker_idx];
        Self::new(
            SUBAGENT_PAIRING_PRESET_NAME.to_string(),
            coord.get_id().clone(),
            worker.get_id().clone(),
            SUBAGENT_PAIRING_COORD_TRAFFIC_PCT,
            SUBAGENT_PAIRING_WORKER_TRAFFIC_PCT,
            format!(
                "Assign `{}` to Coordinator (~10% tokens) and `{}` to Workers (~90% tokens) to minimize cost while preserving intent fidelity.",
                coord.get_model_id(),
                worker.get_model_id()
            ),
        )
    }
}

/// Inverted-pairing diagnostic evaluation for [`SubAgentPairingCheck`].
impl SubAgentPairingCheck {
    /// Checks whether pairing `coordinator` with `worker` inverts the 90/10 cost/capability rule.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Profile assigned to the coordinator (~10% tokens).
    /// - `&ModelProviderProfile` - Profile assigned to workers (~90% tokens).
    ///
    /// # Returns
    ///
    /// - `Self` - Diagnostic verdict with classified tiers, optional cost ratio percent, and warning text.
    #[must_use]
    pub fn evaluate(coordinator: &ModelProviderProfile, worker: &ModelProviderProfile) -> Self {
        let coord_tier: SubAgentModelTier = SubAgentModelTier::classify_model_id(&format!(
            "{} {}",
            coordinator.get_model_id(),
            coordinator.get_name()
        ));
        let worker_tier: SubAgentModelTier = SubAgentModelTier::classify_model_id(&format!(
            "{} {}",
            worker.get_model_id(),
            worker.get_name()
        ));
        let coord_cost: Option<f64> = SubAgentModelPairingPreset::weighted_unit_cost(coordinator);
        let worker_cost: Option<f64> = SubAgentModelPairingPreset::weighted_unit_cost(worker);
        let ratio_pct: u32 = match (coord_cost, worker_cost) {
            (Some(c), Some(w)) if c > 0.0 => ((w / c) * 100.0).round().clamp(0.0, 100_000.0) as u32,
            _ => 0,
        };
        let tier_inverted: bool = coord_tier.rank() < worker_tier.rank();
        let cost_inverted: bool = ratio_pct >= SUBAGENT_PAIRING_INVERSION_PCT;
        let inverted: bool = tier_inverted || cost_inverted;
        let warning: String = if inverted {
            format!(
                "Inverted 90/10 pairing: Coordinator `{}` ({coord_tier:?}) is weaker/cheaper than Worker `{}` ({worker_tier:?}). Because workers consume ~90% of tokens, consider swapping them.",
                coordinator.get_model_id(),
                worker.get_model_id()
            )
        } else {
            String::new()
        };
        Self::new(inverted, coord_tier, worker_tier, ratio_pct, warning)
    }
}

/// Construction and rendering helpers for [`ReviewerImmutableSnapshot`].
impl ReviewerImmutableSnapshot {
    /// Captures an immutable snapshot directly from `contract` and raw persisted worker output without coordinator paraphrasing.
    ///
    /// # Arguments
    ///
    /// - `&WorkContract` - Originating scoped work contract.
    /// - `&str` - Raw unparaphrased worker output string.
    /// - `Vec<String>` - Produced file or artifact references.
    /// - `Option<String>` - Optional archived transcript pointer.
    /// - `u64` - Unix epoch timestamp in milliseconds when captured.
    ///
    /// # Returns
    ///
    /// - `Self` - Frozen reviewer handoff snapshot.
    #[must_use]
    pub fn from_contract_and_output(
        contract: &WorkContract,
        raw_output: &str,
        artifact_refs: Vec<String>,
        transcript_ref: Option<String>,
        captured_at_ms: u64,
    ) -> Self {
        let mut snap: Self = Self::new(
            contract.get_task_id().clone(),
            contract.get_agent_name().clone(),
            contract.get_objective().clone(),
            contract.get_done_when().clone(),
            contract.get_user_words().clone(),
            raw_output.to_string(),
            artifact_refs,
        );
        let _: &mut Self = snap
            .set_transcript_ref(transcript_ref)
            .set_captured_at_ms(captured_at_ms);
        snap
    }

    /// Returns the optional archived transcript pointer without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Transcript reference when present.
    #[must_use]
    pub fn try_get_transcript_ref(&self) -> Option<&str> {
        let Self { transcript_ref, .. } = self;
        transcript_ref.as_deref()
    }

    /// Renders this immutable snapshot as a self-contained reviewer prompt.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted reviewer prompt preserving verbatim goal, user words, acceptance criteria, and raw output.
    #[must_use]
    pub fn render_review_prompt(&self) -> String {
        let mut lines: Vec<String> = vec![
            format!(
                "Immutable Review Snapshot | Task: `{}` | Worker: @{}",
                self.get_task_id(),
                self.get_worker_agent()
            ),
            format!("Goal: {}", self.get_goal()),
        ];
        if !self.get_user_words().trim().is_empty() {
            lines.push(format!("User Words: {}", self.get_user_words().trim()));
        }
        if !self.get_done_when().is_empty() {
            lines.push(REVIEWER_SNAPSHOT_DONE_WHEN_HEADING.to_string());
            for item in self.get_done_when().iter() {
                lines.push(format!("- {item}"));
            }
        }
        if !self.get_artifact_refs().is_empty() {
            lines.push(format!(
                "Artifacts: {}",
                self.get_artifact_refs().join(", ")
            ));
        }
        if let Some(tref) = self.try_get_transcript_ref() {
            lines.push(format!("Transcript Ref: {tref}"));
        }
        lines.push(format!("Raw Output:\n{}", self.get_raw_output()));
        lines.join("\n")
    }
}

/// Accessor helpers for optional fields on [`SwarmSpawnSpec`].
impl SwarmSpawnSpec {
    /// Returns the optional requested model override.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Requested model name if supplied.
    #[must_use]
    pub fn requested_model(&self) -> Option<&str> {
        let Self { model, .. } = self;
        model.as_deref()
    }

    /// Returns the optional fork source member name.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Fork source name if supplied.
    #[must_use]
    pub fn fork_source(&self) -> Option<&str> {
        let Self { fork, .. } = self;
        fork.as_deref()
    }
}

/// State-machine operations for [`SwarmSession`].
impl SwarmSession {
    /// Initializes an idle swarm session bound to `coordinator_model`.
    ///
    /// # Arguments
    ///
    /// - `String` - Coordinator model identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Clean inactive swarm session ready for activation.
    #[must_use]
    pub fn new_idle(coordinator_model: String) -> Self {
        let mut session: Self = Self::new(String::new(), String::new(), false, coordinator_model);
        session.set_next_msg_id(1);
        session
    }

    /// Sets the swarm title (coordinator-only invariant).
    ///
    /// # Arguments
    ///
    /// - `&str` - Roster actor requesting the title update.
    /// - `String` - New swarm title.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on success or permission error.
    pub fn rename_swarm(&mut self, actor: &str, title: String) -> Result<(), String> {
        if actor != SWARM_COORDINATOR_NAME {
            return Err(ERR_SWARM_COORDINATOR_ONLY_TITLE.to_string());
        }
        self.set_title(title);
        self.set_active(true);
        Ok(())
    }

    /// Spawns one worker, `n` homogeneous copies, or sharded task workers, posting each brief publicly on the board.
    ///
    /// # Arguments
    ///
    /// - `SwarmSpawnSpec` - Spawn specification including brief, workspace mode, count/tasks, and requester.
    /// - `&str` - Base workspace directory path for inherited workspaces.
    /// - `&str` - Formatted timestamp string.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<SwarmMember>, String>` - Newly created roster entries or validation error.
    pub fn spawn_workers(
        &mut self,
        spec: SwarmSpawnSpec,
        base_workspace: &str,
        timestamp: &str,
    ) -> Result<Vec<SwarmMember>, String> {
        let trimmed_brief: &str = spec.get_brief().trim();
        if trimmed_brief.is_empty() {
            return Err(ERR_SWARM_EMPTY_BODY.to_string());
        }
        let requester: String = if spec.get_requested_by().trim().is_empty() {
            SWARM_COORDINATOR_NAME.to_string()
        } else {
            spec.get_requested_by().trim().to_string()
        };
        let pinned_model: String = if requester == SWARM_COORDINATOR_NAME {
            spec.requested_model()
                .filter(|val: &&str| !val.trim().is_empty())
                .map(|val: &str| val.trim().to_string())
                .unwrap_or_else(|| self.get_coordinator_model().clone())
        } else {
            self.get_coordinator_model().clone()
        };
        let mut planned: Vec<(String, String)> = Vec::new();
        if !spec.get_tasks().is_empty() {
            for (idx, slice_target) in spec.get_tasks().iter().enumerate() {
                let worker_name: String = format!("{}-{}", spec.get_name(), idx + 1);
                let combined: String = format!("{trimmed_brief}\nTarget slice: {slice_target}");
                planned.push((worker_name, combined));
            }
        } else if spec.get_count() > 1 {
            for idx in 1..=spec.get_count() {
                let worker_name: String = format!("{}-{idx}", spec.get_name());
                planned.push((worker_name, trimmed_brief.to_string()));
            }
        } else {
            planned.push((spec.get_name().clone(), trimmed_brief.to_string()));
        }
        for (candidate_name, _) in planned.iter() {
            validate_swarm_member_name(candidate_name)?;
            if self
                .get_members()
                .iter()
                .any(|existing: &SwarmMember| existing.get_name() == candidate_name)
            {
                return Err(ERR_SWARM_DUPLICATE_MEMBER.to_string());
            }
        }
        let ws_mode: SwarmWorkspaceMode = spec.get_workspace();
        let fork_ref: Option<String> = spec.fork_source().map(|val: &str| val.to_string());
        let mut spawned: Vec<SwarmMember> = Vec::with_capacity(planned.len());
        let mut group_members: Vec<String> = Vec::with_capacity(planned.len());
        for (worker_name, worker_brief) in planned.into_iter() {
            let ws_path: String = match ws_mode {
                SwarmWorkspaceMode::Inherit => base_workspace.to_string(),
                SwarmWorkspaceMode::Share | SwarmWorkspaceMode::Branch => {
                    format!("{base_workspace}/.euv-swarm/{worker_name}")
                }
            };
            let mut member: SwarmMember = SwarmMember::new(
                worker_name.clone(),
                requester.clone(),
                pinned_model.clone(),
                SwarmMemberState::Working,
                ws_mode,
                worker_brief.clone(),
            );
            member.set_workspace_path(ws_path);
            member.set_forked_from(fork_ref.clone());
            member.set_started_at(timestamp.to_string());
            member.set_last_activity(timestamp.to_string());
            self.get_mut_members().push(member.clone());
            spawned.push(member);
            group_members.push(worker_name.clone());
            let post_text: String = format!("@{worker_name} {worker_brief}");
            let _: SwarmBoardMessage = self.post_message(&requester, post_text, timestamp)?;
        }
        let group_id: String = format!("grp-{}", self.get_work_groups().len() + 1);
        self.get_mut_work_groups().push(SwarmWorkGroup::new(
            group_id,
            spec.get_name().clone(),
            group_members,
            SWARM_DEFAULT_GROUP_STATUS.to_string(),
        ));
        self.set_active(true);
        Ok(spawned)
    }

    /// Posts a public message onto the shared Swarm board, reviving `Stopped` mentioned workers.
    ///
    /// # Arguments
    ///
    /// - `&str` - Sender roster name.
    /// - `String` - Message body text.
    /// - `&str` - Formatted timestamp string.
    ///
    /// # Returns
    ///
    /// - `Result<SwarmBoardMessage, String>` - Recorded board message or validation error.
    pub fn post_message(
        &mut self,
        sender: &str,
        body: String,
        timestamp: &str,
    ) -> Result<SwarmBoardMessage, String> {
        let trimmed: &str = body.trim();
        if trimmed.is_empty() {
            return Err(ERR_SWARM_EMPTY_BODY.to_string());
        }
        let (mentions, broadcast_all): (Vec<String>, bool) = extract_board_mentions(trimmed);
        for member in self.get_mut_members().iter_mut() {
            let targeted: bool = broadcast_all
                || mentions
                    .iter()
                    .any(|target: &String| target == member.get_name());
            if targeted && member.get_state() != SwarmMemberState::Killed {
                if member.get_state() == SwarmMemberState::Stopped
                    || member.get_state() == SwarmMemberState::Waiting
                {
                    member.set_state(SwarmMemberState::Working);
                }
                member.set_last_activity(timestamp.to_string());
            }
        }
        let msg_id: u64 = self.get_next_msg_id();
        self.set_next_msg_id(msg_id.saturating_add(1));
        let record: SwarmBoardMessage = SwarmBoardMessage::new(
            msg_id,
            sender.to_string(),
            mentions,
            broadcast_all,
            trimmed.to_string(),
            timestamp.to_string(),
        );
        let board: &mut Vec<SwarmBoardMessage> = self.get_mut_board();
        board.push(record.clone());
        if board.len() > SWARM_MAX_BOARD_MESSAGES {
            let overflow: usize = board.len() - SWARM_MAX_BOARD_MESSAGES;
            let _: Vec<SwarmBoardMessage> = board.drain(0..overflow).collect();
        }
        self.set_active(true);
        Ok(record)
    }

    /// Permanently kills `target` if authorized (`coordinator` may kill any worker; workers may kill only helpers they spawned).
    ///
    /// # Arguments
    ///
    /// - `&str` - Actor requesting termination.
    /// - `&str` - Target worker roster name.
    /// - `&str` - Formatted timestamp string.
    ///
    /// # Returns
    ///
    /// - `Result<SwarmMember, String>` - Updated killed member snapshot for workspace cleanup.
    pub fn kill_worker(
        &mut self,
        actor: &str,
        target: &str,
        timestamp: &str,
    ) -> Result<SwarmMember, String> {
        let maybe_idx: Option<usize> = self
            .get_members()
            .iter()
            .position(|member: &SwarmMember| member.get_name() == target);
        let Some(idx) = maybe_idx else {
            return Err(ERR_SWARM_MEMBER_NOT_FOUND.to_string());
        };
        let owner_matches: bool =
            actor == SWARM_COORDINATOR_NAME || self.get_members()[idx].get_owner() == actor;
        if !owner_matches {
            return Err(ERR_SWARM_KILL_FORBIDDEN.to_string());
        }
        let member: &mut SwarmMember = &mut self.get_mut_members()[idx];
        member.set_state(SwarmMemberState::Killed);
        member.set_last_activity(timestamp.to_string());
        Ok(member.clone())
    }

    /// Transitions a non-killed worker between `Waiting`, `Working`, and `Stopped`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target worker roster name.
    /// - `SwarmMemberState` - Next lifecycle state.
    /// - `&str` - Formatted timestamp string.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when updated or error when unknown/already killed.
    pub fn update_member_state(
        &mut self,
        name: &str,
        next_state: SwarmMemberState,
        timestamp: &str,
    ) -> Result<(), String> {
        let Some(member) = self
            .get_mut_members()
            .iter_mut()
            .find(|item: &&mut SwarmMember| item.get_name() == name)
        else {
            return Err(ERR_SWARM_MEMBER_NOT_FOUND.to_string());
        };
        if member.get_state() == SwarmMemberState::Killed && next_state != SwarmMemberState::Killed
        {
            return Err(ERR_SWARM_MEMBER_KILLED.to_string());
        }
        member.set_state(next_state);
        member.set_last_activity(timestamp.to_string());
        Ok(())
    }
}

/// Static associated API wrappers on `SwarmSession`.
impl SwarmSession {
    /// Returns a flat deduplicated list of mentioned roster names (including `"all"` when `@all` is present).
    ///
    /// # Arguments
    ///
    /// - `&str` - Board message or assistant output text.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Ordered deduplicated list of `@mention` targets.
    #[must_use]
    pub fn extract_mention_targets(text: &str) -> Vec<String> {
        extract_mention_targets(text)
    }

    /// Sanitizes an arbitrary label into a valid lowercase Swarm roster name (`<= 24` chars, non-reserved).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw user or AI-generated sub-agent name.
    ///
    /// # Returns
    ///
    /// - `String` - Valid lowercase roster identifier.
    #[must_use]
    pub fn normalize_subagent_name(raw: &str) -> String {
        normalize_subagent_name(raw)
    }

    /// Builds a user-triggered starter [`SubAgentProfile`] template (`"researcher"`, `"coder"`, `"reviewer"`, or `"verifier"`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Starter template kind identifier.
    ///
    /// # Returns
    ///
    /// - `SubAgentProfile` - Ready-to-save sanitized starter profile.
    #[must_use]
    pub fn starter_subagent_template(kind: &str) -> SubAgentProfile {
        starter_subagent_template(kind)
    }
}

/// Optional thread-lineage and permission accessors for [`SubAgentDispatchRequest`].
impl SubAgentDispatchRequest {
    /// Returns the optional parent conversation thread identifier when spawned beneath a thread.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Parent thread identifier if configured.
    #[must_use]
    pub fn try_get_parent_thread_id(&self) -> Option<&str> {
        let Self {
            parent_thread_id, ..
        } = self;
        parent_thread_id.as_deref()
    }

    /// Returns the optional dedicated child conversation thread identifier assigned to this sub-agent.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Child thread identifier if configured.
    #[must_use]
    pub fn try_get_child_thread_id(&self) -> Option<&str> {
        let Self {
            child_thread_id, ..
        } = self;
        child_thread_id.as_deref()
    }

    /// Returns the optional explicit permission mode inherited from the parent thread.
    ///
    /// # Returns
    ///
    /// - `Option<PermissionMode>` - Explicit inherited permission mode if provided.
    #[must_use]
    pub fn try_get_permission_mode(&self) -> Option<PermissionMode> {
        let Self {
            permission_mode, ..
        } = self;
        *permission_mode
    }
}

/// Optional thread-lineage accessors for [`AsyncSubAgentTaskRecord`].
impl AsyncSubAgentTaskRecord {
    /// Returns the optional parent conversation thread identifier when spawned beneath a thread.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Parent thread identifier if recorded.
    #[must_use]
    pub fn try_get_parent_thread_id(&self) -> Option<&str> {
        let Self {
            parent_thread_id, ..
        } = self;
        parent_thread_id.as_deref()
    }

    /// Returns the optional dedicated child conversation thread identifier created for this task.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Child thread identifier if recorded.
    #[must_use]
    pub fn try_get_child_thread_id(&self) -> Option<&str> {
        let Self {
            child_thread_id, ..
        } = self;
        child_thread_id.as_deref()
    }
}

/// Optional parent-lineage accessors for [`SubAgentTurnLimits`].
impl SubAgentTurnLimits {
    /// Returns the optional hierarchical parent subagent identifier carried into recursive turns.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Subagent turn limits reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Parent subagent identifier when executing inside a child subagent.
    #[must_use]
    pub fn try_get_parent_agent_id(&self) -> Option<&str> {
        let Self {
            parent_agent_id, ..
        } = self;
        parent_agent_id.as_deref()
    }
}
