use super::*;

/// Status formatting and loose parsing helpers for [`MilestoneStatus`].
impl MilestoneStatus {
    /// Returns the canonical snake-case string identifier for this status.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical status string.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => MILESTONE_STATUS_PENDING,
            Self::InProgress => MILESTONE_STATUS_IN_PROGRESS,
            Self::Done => MILESTONE_STATUS_DONE,
            Self::Blocked => MILESTONE_STATUS_BLOCKED,
        }
    }

    /// Returns the compact 3-character checklist marker (`[ ]`, `[>]`, `[x]`, or `[!]`).
    ///
    /// # Returns
    ///
    /// - `&'static str` - Compact ASCII checklist glyph.
    #[must_use]
    pub fn checkbox_marker(&self) -> &'static str {
        match self {
            Self::Pending => MILESTONE_MARK_PENDING,
            Self::InProgress => MILESTONE_MARK_IN_PROGRESS,
            Self::Done => MILESTONE_MARK_DONE,
            Self::Blocked => MILESTONE_MARK_BLOCKED,
        }
    }

    /// Parses a status label loosely from user or LLM tool input.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw status string.
    ///
    /// # Returns
    ///
    /// - `Self` - Parsed milestone status (defaults to `Pending`).
    #[must_use]
    pub fn from_str_loose(raw: &str) -> Self {
        let lower: String = raw.trim().to_ascii_lowercase();
        match lower.as_str() {
            MILESTONE_STATUS_IN_PROGRESS
            | MILESTONE_ALIAS_IN_PROGRESS_DASH
            | MILESTONE_ALIAS_ACTIVE
            | MILESTONE_ALIAS_WORKING
            | MILESTONE_ALIAS_WIP => Self::InProgress,
            MILESTONE_STATUS_DONE
            | MILESTONE_ALIAS_COMPLETE
            | MILESTONE_ALIAS_COMPLETED
            | MILESTONE_ALIAS_FINISHED
            | MILESTONE_ALIAS_PASSED => Self::Done,
            MILESTONE_STATUS_BLOCKED | MILESTONE_ALIAS_STUCK => Self::Blocked,
            _ => Self::Pending,
        }
    }
}

/// Role classification and read-only authority helpers for [`AgentCoordinationRole`].
impl AgentCoordinationRole {
    /// Returns the canonical snake-case identifier for this role.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical role string.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Coordinator => COORD_ROLE_COORDINATOR,
            Self::Builder => COORD_ROLE_BUILDER,
            Self::Researcher => COORD_ROLE_RESEARCHER,
            Self::Reviewer => COORD_ROLE_REVIEWER,
            Self::PlanReadOnly => COORD_ROLE_PLAN,
        }
    }

    /// Returns a human-readable display label for UI chips and summaries.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Display role label.
    #[must_use]
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Coordinator => COORD_ROLE_LABEL_COORDINATOR,
            Self::Builder => COORD_ROLE_LABEL_BUILDER,
            Self::Researcher => COORD_ROLE_LABEL_RESEARCHER,
            Self::Reviewer => COORD_ROLE_LABEL_REVIEWER,
            Self::PlanReadOnly => COORD_ROLE_LABEL_PLAN,
        }
    }

    /// Returns `true` when this role is strictly read-only and must never receive write or shell tools.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `Researcher`, `Reviewer`, and `PlanReadOnly`.
    #[must_use]
    pub fn is_read_only(&self) -> bool {
        matches!(self, Self::Researcher | Self::Reviewer | Self::PlanReadOnly)
    }

    /// Resolves an [`AgentCoordinationRole`] from a free-form role label and active [`PermissionMode`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Optional role string (for example `"Researcher"`, `"Reviewer"`, `"Coordinator"`, `"Coder"`).
    /// - `PermissionMode` - Active execution permission mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Resolved coordination role respecting read-only plan mode.
    #[must_use]
    pub fn from_role_and_permission(role_raw: &str, mode: PermissionMode) -> Self {
        let lower: String = role_raw.trim().to_ascii_lowercase();
        if lower.contains(ROLE_MATCH_RESEARCH)
            || lower.contains(ROLE_MATCH_EXPLOR)
            || lower.contains(ROLE_MATCH_ANALYST)
        {
            return Self::Researcher;
        }
        if lower.contains(ROLE_MATCH_REVIEW)
            || lower.contains(ROLE_MATCH_AUDIT)
            || lower.contains(ROLE_MATCH_VERIF)
        {
            return Self::Reviewer;
        }
        if mode == PermissionMode::PlanReadOnly || lower.contains(ROLE_MATCH_PLAN) {
            return Self::PlanReadOnly;
        }
        if lower.contains(ROLE_MATCH_COORD) || lower.contains(ROLE_MATCH_LEAD) {
            return Self::Coordinator;
        }
        Self::Builder
    }
}

/// Domain token formatting and loose parsing helpers for [`ToolDomain`].
impl ToolDomain {
    /// Returns the canonical snake-case string token for this tool domain.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical tool domain name.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Core => TOOL_DOMAIN_CORE,
            Self::WorkspaceRead => TOOL_DOMAIN_WORKSPACE_READ,
            Self::WorkspaceWrite => TOOL_DOMAIN_WORKSPACE_WRITE,
            Self::Shell => TOOL_DOMAIN_SHELL,
            Self::ClientControl => TOOL_DOMAIN_CLIENT_CONTROL,
            Self::Schedule => TOOL_DOMAIN_SCHEDULE,
            Self::Voice => TOOL_DOMAIN_VOICE,
            Self::Analytics => TOOL_DOMAIN_ANALYTICS,
            Self::SubAgent => TOOL_DOMAIN_SUBAGENT,
            Self::Mcp => TOOL_DOMAIN_MCP,
            Self::A2a => TOOL_DOMAIN_A2A,
            Self::ComputerUse => TOOL_DOMAIN_COMPUTER_USE,
            Self::Network => TOOL_DOMAIN_NETWORK,
            Self::ExternalWrite => TOOL_DOMAIN_EXTERNAL_WRITE,
            Self::Memory => TOOL_DOMAIN_MEMORY,
            Self::System => TOOL_DOMAIN_SYSTEM,
        }
    }

    /// Parses a [`ToolDomain`] from user or `expand_toolset` model arguments.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw domain name or alias.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching [`ToolDomain`] when recognized.
    #[must_use]
    pub fn from_str_loose(raw: &str) -> Option<Self> {
        let lower: String = raw.trim().to_ascii_lowercase().replace('-', "_");
        match lower.as_str() {
            TOOL_DOMAIN_CORE => Some(Self::Core),
            TOOL_DOMAIN_WORKSPACE_READ | DOMAIN_ALIAS_READ | DOMAIN_ALIAS_FILES => {
                Some(Self::WorkspaceRead)
            }
            TOOL_DOMAIN_WORKSPACE_WRITE | DOMAIN_ALIAS_WRITE | DOMAIN_ALIAS_EDIT => {
                Some(Self::WorkspaceWrite)
            }
            TOOL_DOMAIN_SHELL | DOMAIN_ALIAS_EXEC | DOMAIN_ALIAS_TERMINAL => Some(Self::Shell),
            TOOL_DOMAIN_CLIENT_CONTROL | DOMAIN_ALIAS_CLIENT => Some(Self::ClientControl),
            TOOL_DOMAIN_SCHEDULE | DOMAIN_ALIAS_SCHEDULES | DOMAIN_ALIAS_CRON => {
                Some(Self::Schedule)
            }
            TOOL_DOMAIN_VOICE => Some(Self::Voice),
            TOOL_DOMAIN_ANALYTICS => Some(Self::Analytics),
            TOOL_DOMAIN_SUBAGENT | DOMAIN_ALIAS_SWARM => Some(Self::SubAgent),
            TOOL_DOMAIN_MCP => Some(Self::Mcp),
            TOOL_DOMAIN_A2A | DOMAIN_ALIAS_AGENT2AGENT => Some(Self::A2a),
            TOOL_DOMAIN_COMPUTER_USE | DOMAIN_ALIAS_DESKTOP => Some(Self::ComputerUse),
            TOOL_DOMAIN_NETWORK | DOMAIN_ALIAS_WEB | DOMAIN_ALIAS_HTTP => Some(Self::Network),
            TOOL_DOMAIN_EXTERNAL_WRITE | DOMAIN_ALIAS_EXTERNAL => Some(Self::ExternalWrite),
            TOOL_DOMAIN_MEMORY => Some(Self::Memory),
            TOOL_DOMAIN_SYSTEM => Some(Self::System),
            _ => None,
        }
    }

    /// Returns `true` when this domain is permitted for strictly read-only roles (fail-closed allowlist).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only for strictly read-only domains (`Core`, `WorkspaceRead`, `Analytics`).
    #[must_use]
    pub fn is_read_only_safe(&self) -> bool {
        matches!(self, Self::Core | Self::WorkspaceRead | Self::Analytics)
    }
}

/// Display label helper for [`BudgetTier`].
impl BudgetTier {
    /// Returns a concise human-readable label for UI telemetry.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Budget tier display label.
    #[must_use]
    pub fn display_label(&self) -> &'static str {
        match self {
            Self::Normal => BUDGET_TIER_NORMAL,
            Self::AggressiveFold => BUDGET_TIER_AGGRESSIVE_FOLD,
            Self::CompactRequired => BUDGET_TIER_COMPACT_REQUIRED,
        }
    }
}

/// Status formatting and loose parsing helpers for [`HandoverStatus`].
impl HandoverStatus {
    /// Returns the canonical snake-case string for this handover status.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical handover status string.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Completed => HANDOVER_STATUS_COMPLETED,
            Self::Partial => HANDOVER_STATUS_PARTIAL,
            Self::Blocked => HANDOVER_STATUS_BLOCKED,
            Self::Failed => HANDOVER_STATUS_FAILED,
        }
    }

    /// Parses a [`HandoverStatus`] loosely from text.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw status string.
    ///
    /// # Returns
    ///
    /// - `Self` - Parsed status (defaults to `Completed`).
    #[must_use]
    pub fn from_str_loose(raw: &str) -> Self {
        let lower: String = raw.trim().to_ascii_lowercase();
        match lower.as_str() {
            HANDOVER_STATUS_PARTIAL => Self::Partial,
            HANDOVER_STATUS_BLOCKED => Self::Blocked,
            HANDOVER_STATUS_FAILED | HANDOVER_ALIAS_ERROR | HANDOVER_ALIAS_FAIL => Self::Failed,
            HANDOVER_STATUS_COMPLETED | HANDOVER_ALIAS_DONE => Self::Completed,
            _ => Self::Completed,
        }
    }
}

/// Mission Charter mutation, attention-anchor rendering, and compaction preservation for [`TaskCharter`].
impl TaskCharter {
    /// Increments the monotonic charter revision counter.
    fn bump_revision(&mut self) {
        let next_rev: u64 = self.get_revision().saturating_add(1);
        let _: &mut Self = self.set_revision(next_rev);
    }

    /// Returns `true` when the charter contains at least one pinned goal, constraint, milestone, decision, fact, or focus item.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when non-empty.
    #[must_use]
    pub fn has_active_content(&self) -> bool {
        !self.get_goal().trim().is_empty()
            || !self.get_hard_constraints().is_empty()
            || !self.get_milestones().is_empty()
            || !self.get_decisions_made().is_empty()
            || !self.get_verified_facts().is_empty()
            || !self.get_current_focus().trim().is_empty()
    }

    /// Auto-initializes `goal` from the first substantive user prompt when `goal` is still empty.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw user prompt text.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the goal was initialized from `prompt`.
    pub fn init_goal_if_empty(&mut self, prompt: &str) -> bool {
        if !self.get_goal().trim().is_empty() {
            return false;
        }
        let cleaned: String = normalize_single_line(prompt, CHARTER_GOAL_MAX_CHARS);
        if cleaned.is_empty() || cleaned.starts_with('/') || cleaned.starts_with('!') {
            return false;
        }
        let _: &mut Self = self.set_goal(cleaned);
        self.bump_revision();
        true
    }

    /// Explicitly sets or replaces the mission goal.
    ///
    /// # Arguments
    ///
    /// - `&str` - New mission goal text.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the goal changed.
    pub fn update_goal(&mut self, goal: &str) -> bool {
        let cleaned: String = normalize_single_line(goal, CHARTER_GOAL_MAX_CHARS);
        if cleaned.is_empty() || self.get_goal() == &cleaned {
            return false;
        }
        let _: &mut Self = self.set_goal(cleaned);
        self.bump_revision();
        true
    }

    /// Pins a deduplicated hard constraint that survives all context compactions.
    ///
    /// # Arguments
    ///
    /// - `&str` - Hard constraint text.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a new constraint was added.
    pub fn pin_constraint(&mut self, constraint: &str) -> bool {
        let cleaned: String = normalize_single_line(constraint, CHARTER_GOAL_MAX_CHARS);
        if cleaned.is_empty() {
            return false;
        }
        let exists: bool = self
            .get_hard_constraints()
            .iter()
            .any(|item: &String| item.eq_ignore_ascii_case(&cleaned));
        if exists {
            return false;
        }
        self.get_mut_hard_constraints().push(cleaned);
        self.bump_revision();
        true
    }

    /// Inserts a new milestone or updates an existing milestone matched by `id` or case-insensitive `title`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Optional milestone identifier (auto-generated as `m-N` when empty).
    /// - `&str` - Milestone title.
    /// - `MilestoneStatus` - Target lifecycle status.
    /// - `&str` - Optional owner handle.
    /// - `&str` - Optional verification evidence.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a milestone was inserted or updated.
    pub fn upsert_milestone(
        &mut self,
        id: &str,
        title: &str,
        status: MilestoneStatus,
        owner: &str,
        evidence: &str,
    ) -> bool {
        let clean_id: String = id.trim().to_string();
        let clean_title: String = normalize_single_line(title, 160);
        let clean_owner: String = owner.trim().to_string();
        let clean_evidence: String = normalize_single_line(evidence, 200);
        if clean_id.is_empty() && clean_title.is_empty() {
            return false;
        }
        let existing_idx: Option<usize> =
            self.get_milestones()
                .iter()
                .position(|m: &CharterMilestone| {
                    (!clean_id.is_empty() && m.get_id().eq_ignore_ascii_case(&clean_id))
                        || (!clean_title.is_empty()
                            && m.get_title().eq_ignore_ascii_case(&clean_title))
                });
        if let Some(idx) = existing_idx {
            if let Some(entry) = self.get_mut_milestones().get_mut(idx) {
                if !clean_title.is_empty() {
                    let _: &mut CharterMilestone = entry.set_title(clean_title);
                }
                let _: &mut CharterMilestone = entry.set_status(status);
                if !clean_owner.is_empty() {
                    let _: &mut CharterMilestone = entry.set_owner(clean_owner);
                }
                if !clean_evidence.is_empty() {
                    let _: &mut CharterMilestone = entry.set_evidence(clean_evidence);
                }
            }
            self.bump_revision();
            return true;
        }
        let assigned_id: String = if clean_id.is_empty() {
            format!(
                "{MILESTONE_ID_PREFIX}{}",
                self.get_milestones().len().saturating_add(1)
            )
        } else {
            clean_id
        };
        let resolved_title: String = if clean_title.is_empty() {
            assigned_id.clone()
        } else {
            clean_title
        };
        let mut item: CharterMilestone = CharterMilestone::new(assigned_id, resolved_title, status);
        if !clean_owner.is_empty() {
            let _: &mut CharterMilestone = item.set_owner(clean_owner);
        }
        if !clean_evidence.is_empty() {
            let _: &mut CharterMilestone = item.set_evidence(clean_evidence);
        }
        self.get_mut_milestones().push(item);
        self.bump_revision();
        true
    }

    /// Marks an existing milestone `Done` by ID or title match.
    ///
    /// # Arguments
    ///
    /// - `&str` - Milestone ID or title.
    /// - `&str` - Optional completion evidence.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching milestone was updated.
    pub fn complete_milestone(&mut self, id_or_title: &str, evidence: &str) -> bool {
        let needle: &str = id_or_title.trim();
        if needle.is_empty() {
            return false;
        }
        let found_idx: Option<usize> =
            self.get_milestones()
                .iter()
                .position(|m: &CharterMilestone| {
                    m.get_id().eq_ignore_ascii_case(needle)
                        || m.get_title().eq_ignore_ascii_case(needle)
                });
        let Some(idx) = found_idx else {
            return false;
        };
        let clean_ev: String = normalize_single_line(evidence, 200);
        if let Some(entry) = self.get_mut_milestones().get_mut(idx) {
            let _: &mut CharterMilestone = entry.set_status(MilestoneStatus::Done);
            if !clean_ev.is_empty() {
                let _: &mut CharterMilestone = entry.set_evidence(clean_ev);
            }
        }
        self.bump_revision();
        true
    }

    /// Records a deduplicated settled decision that must survive context compaction.
    ///
    /// # Arguments
    ///
    /// - `&str` - Decision summary text.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a new decision was recorded.
    pub fn record_decision(&mut self, decision: &str) -> bool {
        let cleaned: String = normalize_single_line(decision, CHARTER_GOAL_MAX_CHARS);
        if cleaned.is_empty() {
            return false;
        }
        let exists: bool = self
            .get_decisions_made()
            .iter()
            .any(|item: &String| item.eq_ignore_ascii_case(&cleaned));
        if exists {
            return false;
        }
        self.get_mut_decisions_made().push(cleaned);
        self.bump_revision();
        true
    }

    /// Inserts or updates a deduplicated verified workspace fact keyed by normalized lowercase key.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical fact key.
    /// - `&str` - Verified fact value.
    /// - `&str` - Source agent roster handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the fact ledger was updated.
    pub fn upsert_fact(&mut self, key: &str, value: &str, source_agent: &str) -> bool {
        let clean_key: String = key.trim().to_ascii_lowercase();
        let clean_val: String = normalize_single_line(value, 200);
        if clean_key.is_empty() || clean_val.is_empty() {
            return false;
        }
        let clean_src: String = source_agent.trim().to_string();
        let next_rev: u64 = self.get_revision().saturating_add(1);
        if let Some(existing) = self
            .get_mut_verified_facts()
            .iter_mut()
            .find(|f: &&mut BlackboardFact| f.get_key() == &clean_key)
        {
            if existing.get_value() == &clean_val && existing.get_source_agent() == &clean_src {
                return false;
            }
            let _: &mut BlackboardFact = existing
                .set_value(clean_val)
                .set_source_agent(clean_src)
                .set_revision(next_rev);
            let _: &mut Self = self.set_revision(next_rev);
            return true;
        }
        let fact: BlackboardFact = BlackboardFact::new(clean_key, clean_val, clean_src, next_rev);
        self.get_mut_verified_facts().push(fact);
        let _: &mut Self = self.set_revision(next_rev);
        true
    }

    /// Updates the immediate active focus step anchored at the recency edge.
    ///
    /// # Arguments
    ///
    /// - `&str` - Concise next-step focus text.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when focus changed.
    pub fn update_focus(&mut self, focus: &str) -> bool {
        let cleaned: String = normalize_single_line(focus, 180);
        if self.get_current_focus() == &cleaned {
            return false;
        }
        let _: &mut Self = self.set_current_focus(cleaned);
        self.bump_revision();
        true
    }

    /// Records that this charter survived another context compaction pass.
    pub fn record_compaction(&mut self) {
        let next_cnt: u32 = self.get_compaction_count().saturating_add(1);
        let _: &mut Self = self.set_compaction_count(next_cnt);
        self.bump_revision();
    }

    /// Returns `(completed_count, total_count)` across all tracked milestones.
    ///
    /// # Returns
    ///
    /// - `(usize, usize)` - `(done, total)` milestone progress tuple.
    #[must_use]
    pub fn milestone_progress(&self) -> (usize, usize) {
        let total: usize = self.get_milestones().len();
        let done: usize = self
            .get_milestones()
            .iter()
            .filter(|m: &&CharterMilestone| m.get_status() == MilestoneStatus::Done)
            .count();
        (done, total)
    }

    /// Returns `true` when at least one tracked milestone is still `Pending` or `InProgress`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when actionable incomplete milestones remain on the charter.
    #[must_use]
    pub fn has_incomplete_milestones(&self) -> bool {
        self.get_milestones().iter().any(|m: &CharterMilestone| {
            matches!(
                m.get_status(),
                MilestoneStatus::Pending | MilestoneStatus::InProgress
            )
        })
    }

    /// Renders a compact, strictly token-capped `<mission_anchor>` block placed at the recency edge to defeat lost-in-the-middle drift.
    ///
    /// # Arguments
    ///
    /// - `usize` - Maximum token budget (defaults to `320` when `0`).
    ///
    /// # Returns
    ///
    /// - `String` - Compact `<mission_anchor>...</mission_anchor>` text capped within `max_tokens`, or empty string when charter is empty.
    #[must_use]
    pub fn render_mission_anchor(&self, max_tokens: usize) -> String {
        if !self.has_active_content() {
            return String::new();
        }
        let budget_tokens: usize = if max_tokens == 0 {
            DEFAULT_MISSION_ANCHOR_MAX_TOKENS
        } else {
            max_tokens
        };
        let max_chars: usize = budget_tokens.saturating_mul(COORD_CHARS_PER_TOKEN);
        let wrapper_overhead: usize =
            MISSION_ANCHOR_OPEN_TAG.len() + MISSION_ANCHOR_CLOSE_TAG.len() + 2;
        let inner_budget: usize = max_chars.saturating_sub(wrapper_overhead);
        let mut lines: Vec<String> = Vec::new();
        if !self.get_goal().trim().is_empty() {
            lines.push(format!("Goal: {}", self.get_goal().trim()));
        }
        if !self.get_hard_constraints().is_empty() {
            let joined: String = self.get_hard_constraints().join(" | ");
            lines.push(format!("Constraints: {joined}"));
        }
        if !self.get_milestones().is_empty() {
            let (done, total): (usize, usize) = self.milestone_progress();
            lines.push(format!("Milestones ({done}/{total}):"));
            for item in self.get_milestones().iter() {
                lines.push(format!(
                    "- {} {} {}",
                    item.get_status().checkbox_marker(),
                    item.get_id(),
                    item.get_title()
                ));
            }
        }
        if !self.get_decisions_made().is_empty() {
            let recent_decisions: Vec<&str> = self
                .get_decisions_made()
                .iter()
                .rev()
                .take(4)
                .map(String::as_str)
                .collect();
            lines.push(format!("Decisions: {}", recent_decisions.join("; ")));
        }
        if !self.get_verified_facts().is_empty() {
            let fact_pairs: Vec<String> = self
                .get_verified_facts()
                .iter()
                .rev()
                .take(4)
                .map(|f: &BlackboardFact| format!("{}={}", f.get_key(), f.get_value()))
                .collect();
            lines.push(format!("Facts: {}", fact_pairs.join("; ")));
        }
        let focus_line: Option<String> = if !self.get_current_focus().trim().is_empty() {
            Some(format!("Next: {}", self.get_current_focus().trim()))
        } else {
            self.get_milestones()
                .iter()
                .find(|m: &&CharterMilestone| {
                    matches!(
                        m.get_status(),
                        MilestoneStatus::InProgress | MilestoneStatus::Pending
                    )
                })
                .map(|m: &CharterMilestone| format!("Next: {} ({})", m.get_title(), m.get_id()))
        };
        if let Some(focus) = focus_line {
            lines.push(focus);
        }
        let mut body: String = String::new();
        for line in lines.iter() {
            let candidate_len: usize = if body.is_empty() {
                line.chars().count()
            } else {
                body.chars().count() + 1 + line.chars().count()
            };
            if candidate_len <= inner_budget {
                if !body.is_empty() {
                    body.push('\n');
                }
                body.push_str(line);
            } else {
                let remaining: usize = inner_budget.saturating_sub(body.chars().count() + 1);
                if remaining >= 16 {
                    if !body.is_empty() {
                        body.push('\n');
                    }
                    body.push_str(&truncate_chars_utf8(line, remaining));
                }
                break;
            }
        }
        format!("{MISSION_ANCHOR_OPEN_TAG}\n{body}\n{MISSION_ANCHOR_CLOSE_TAG}")
    }

    /// Renders the full verbatim Mission Charter Markdown block preserved inside compacted conversation summaries.
    ///
    /// # Returns
    ///
    /// - `String` - Verbatim Markdown preservation section (empty when charter has no active items).
    #[must_use]
    pub fn render_compaction_section(&self) -> String {
        if !self.has_active_content() {
            return String::new();
        }
        let mut lines: Vec<String> = vec![COMPACT_CHARTER_HEADING.to_string()];
        if !self.get_goal().trim().is_empty() {
            lines.push(format!("- **Goal**: {}", self.get_goal().trim()));
        }
        if !self.get_current_focus().trim().is_empty() {
            lines.push(format!(
                "- **Active Focus**: {}",
                self.get_current_focus().trim()
            ));
        }
        if !self.get_hard_constraints().is_empty() {
            lines.push("#### Hard Constraints".to_string());
            for item in self.get_hard_constraints().iter() {
                lines.push(format!("- {item}"));
            }
        }
        if !self.get_milestones().is_empty() {
            let (done, total): (usize, usize) = self.milestone_progress();
            lines.push(format!("#### Milestones ({done}/{total})"));
            for item in self.get_milestones().iter() {
                let mut row: String = format!(
                    "- {} `{}` {}",
                    item.get_status().checkbox_marker(),
                    item.get_id(),
                    item.get_title()
                );
                if !item.get_owner().is_empty() {
                    row.push_str(&format!(" (@{})", item.get_owner()));
                }
                if !item.get_evidence().is_empty() {
                    row.push_str(&format!(" — {}", item.get_evidence()));
                }
                lines.push(row);
            }
        }
        if !self.get_decisions_made().is_empty() {
            lines.push("#### Decisions Made".to_string());
            for dec in self.get_decisions_made().iter() {
                lines.push(format!("- {dec}"));
            }
        }
        if !self.get_verified_facts().is_empty() {
            lines.push("#### Verified Facts".to_string());
            for fact in self.get_verified_facts().iter() {
                lines.push(format!(
                    "- `{}`: {} (source: {})",
                    fact.get_key(),
                    fact.get_value(),
                    fact.get_source_agent()
                ));
            }
        }
        lines.join("\n")
    }
}

/// Scoped prompt rendering for [`WorkContract`].
impl WorkContract {
    /// Renders a compact structured work order prompt containing only scoped objective, owned paths, constraints, and shared facts.
    ///
    /// # Returns
    ///
    /// - `String` - Compact sub-agent prompt eliminating parent chat history bloat.
    #[must_use]
    pub fn render_scoped_prompt(&self) -> String {
        let mut lines: Vec<String> = vec![
            format!(
                "WorkContract `{}` | Agent: @{} | Role: {}",
                self.get_task_id(),
                self.get_agent_name(),
                self.get_role().display_name()
            ),
            format!("Objective: {}", self.get_objective().trim()),
        ];
        if self.get_owned_paths().is_empty() {
            lines.push(format!("Owned Paths: {WORK_CONTRACT_PATHS_ANY}"));
        } else {
            lines.push(format!(
                "Owned Paths: {}",
                self.get_owned_paths().join(", ")
            ));
        }
        if !self.get_constraints().is_empty() {
            lines.push("Hard Constraints:".to_string());
            for item in self.get_constraints().iter() {
                lines.push(format!("- {item}"));
            }
        }
        if !self.get_relevant_facts().is_empty() {
            lines.push("Shared Verified Facts:".to_string());
            for fact in self.get_relevant_facts().iter() {
                lines.push(format!("- `{}` = {}", fact.get_key(), fact.get_value()));
            }
        }
        let max_rounds: usize = if self.get_max_tool_rounds() == 0 {
            DEFAULT_WORK_CONTRACT_MAX_ROUNDS
        } else {
            self.get_max_tool_rounds()
        };
        let budget: u32 = if self.get_token_budget() == 0 {
            DEFAULT_WORK_CONTRACT_TOKEN_BUDGET
        } else {
            self.get_token_budget()
        };
        lines.push(format!(
            "Limits: max_tool_rounds={max_rounds}, token_budget={budget}"
        ));
        lines.push(format!("Handover: {WORK_CONTRACT_HANDOVER_DIRECTIVE}"));
        lines.join("\n")
    }
}

/// Bounded sanitization, parsing, and Markdown formatting for [`HandoverReport`].
impl HandoverReport {
    /// Returns a sanitized copy enforcing `summary <= 600` characters and non-empty compact fields.
    ///
    /// # Returns
    ///
    /// - `Self` - Bounded handover report safe to inject into parent context.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        let mut out: Self = self.clone();
        let trimmed: String =
            truncate_chars_utf8(out.get_summary().trim(), HANDOVER_SUMMARY_MAX_CHARS);
        let final_summary: String = if trimmed.is_empty() {
            HANDOVER_EMPTY_SUMMARY.to_string()
        } else {
            trimmed
        };
        let _: &mut Self = out.set_summary(final_summary);
        out
    }

    /// Parses a structured JSON handover payload or distills raw sub-agent Markdown into a bounded [`HandoverReport`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Originating task identifier.
    /// - `&str` - Reporting sub-agent roster name.
    /// - `&str` - Raw output produced by the sub-agent.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized [`HandoverReport`] strictly capped to `<= 600` summary chars.
    #[must_use]
    pub fn from_raw_output(task_id: &str, agent_name: &str, raw_output: &str) -> Self {
        let trimmed: &str = raw_output.trim();
        if trimmed.starts_with('{')
            && let Ok(mut parsed) = from_str::<Self>(trimmed)
        {
            if parsed.get_task_id().trim().is_empty() {
                let _: &mut Self = parsed.set_task_id(task_id.to_string());
            }
            if parsed.get_agent_name().trim().is_empty() {
                let _: &mut Self = parsed.set_agent_name(agent_name.to_string());
            }
            return parsed.sanitized();
        }
        let lower: String = trimmed.to_ascii_lowercase();
        let status: HandoverStatus = if lower.contains(HANDOVER_DETECT_FAILED) {
            HandoverStatus::Failed
        } else if lower.contains(HANDOVER_DETECT_BLOCKED) {
            HandoverStatus::Blocked
        } else {
            HandoverStatus::Completed
        };
        let distilled: String = normalize_single_line(trimmed, HANDOVER_SUMMARY_MAX_CHARS);
        Self::new(
            task_id.to_string(),
            agent_name.to_string(),
            status,
            distilled,
        )
        .sanitized()
    }

    /// Formats a concise multi-line handover summary suitable for parent agent consumption.
    ///
    /// # Returns
    ///
    /// - `String` - Compact handover Markdown card.
    #[must_use]
    pub fn render_compact_markdown(&self) -> String {
        let clean: Self = self.sanitized();
        let mut lines: Vec<String> = vec![format!(
            "**Handover `@{}`** (`{}` · `{}`): {}",
            clean.get_agent_name(),
            clean.get_task_id(),
            clean.get_status().as_str(),
            clean.get_summary()
        )];
        if !clean.get_touched_files().is_empty() {
            lines.push(format!("- Files: {}", clean.get_touched_files().join(", ")));
        }
        if !clean.get_verified_evidence().is_empty() {
            lines.push(format!(
                "- Verified: {}",
                clean.get_verified_evidence().join("; ")
            ));
        }
        if !clean.get_open_risks().is_empty() {
            lines.push(format!("- Risks: {}", clean.get_open_risks().join("; ")));
        }
        lines.join("\n")
    }
}

/// Efficiency and reliability calculations for [`CoordinationMetrics`].
impl CoordinationMetrics {
    /// Returns total estimated tokens saved across schema filtering, observation folding, and compaction.
    ///
    /// # Returns
    ///
    /// - `u64` - Total estimated saved tokens.
    #[must_use]
    pub fn total_tokens_saved(&self) -> u64 {
        self.get_schema_tokens_saved()
            .saturating_add(self.get_folded_tokens_saved())
            .saturating_add(self.get_compaction_tokens_saved())
    }

    /// Returns the integer tool-call success rate percentage (`0..=100`, `100` when zero calls attempted).
    ///
    /// # Returns
    ///
    /// - `u8` - Tool-call success percentage.
    #[must_use]
    pub fn tool_success_rate_pct(&self) -> u8 {
        let attempted: u64 = self.get_tool_calls_attempted();
        if attempted == 0 {
            return 100;
        }
        let succeeded: u64 = self.get_tool_calls_succeeded().min(attempted);
        ((succeeded.saturating_mul(100)) / attempted).min(100) as u8
    }

    /// Returns the integer KV/prompt cache hit-rate percentage (`0..=100`, `0` when zero prompt tokens recorded).
    ///
    /// # Returns
    ///
    /// - `u8` - Prompt cache hit-rate percentage.
    #[must_use]
    pub fn cache_hit_rate_pct(&self) -> u8 {
        let total: u64 = self.get_total_prompt_tokens();
        if total == 0 {
            return 0;
        }
        let read: u64 = self.get_cache_read_tokens().min(total);
        ((read.saturating_mul(100)) / total).min(100) as u8
    }

    /// Accumulates per-turn counters from `delta` into this thread-level metrics record.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Turn delta metrics to merge.
    pub fn merge_turn_delta(&mut self, delta: &Self) {
        let schema: u64 = self
            .get_schema_tokens_saved()
            .saturating_add(delta.get_schema_tokens_saved());
        let folded: u64 = self
            .get_folded_tokens_saved()
            .saturating_add(delta.get_folded_tokens_saved());
        let compact: u64 = self
            .get_compaction_tokens_saved()
            .saturating_add(delta.get_compaction_tokens_saved());
        let attempted: u64 = self
            .get_tool_calls_attempted()
            .saturating_add(delta.get_tool_calls_attempted());
        let succeeded: u64 = self
            .get_tool_calls_succeeded()
            .saturating_add(delta.get_tool_calls_succeeded());
        let repaired: u64 = self
            .get_tool_calls_repaired()
            .saturating_add(delta.get_tool_calls_repaired());
        let loops: u64 = self
            .get_doom_loops_prevented()
            .saturating_add(delta.get_doom_loops_prevented());
        let cache_read: u64 = self
            .get_cache_read_tokens()
            .saturating_add(delta.get_cache_read_tokens());
        let cache_create: u64 = self
            .get_cache_creation_tokens()
            .saturating_add(delta.get_cache_creation_tokens());
        let total_prompt: u64 = self
            .get_total_prompt_tokens()
            .saturating_add(delta.get_total_prompt_tokens());
        let _: &mut Self = self
            .set_schema_tokens_saved(schema)
            .set_folded_tokens_saved(folded)
            .set_compaction_tokens_saved(compact)
            .set_tool_calls_attempted(attempted)
            .set_tool_calls_succeeded(succeeded)
            .set_tool_calls_repaired(repaired)
            .set_doom_loops_prevented(loops)
            .set_cache_read_tokens(cache_read)
            .set_cache_creation_tokens(cache_create)
            .set_total_prompt_tokens(total_prompt);
        if delta.get_total_tool_count() > 0 {
            let _: &mut Self = self
                .set_active_tool_count(delta.get_active_tool_count())
                .set_total_tool_count(delta.get_total_tool_count());
        }
        let _: &mut Self = self.set_budget_tier(delta.get_budget_tier());
    }
}

/// Static associated API wrappers on `TaskCharter`.
impl TaskCharter {
    /// Estimates approximate LLM token count for `text` using a deterministic 4-char heuristic.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source text slice.
    ///
    /// # Returns
    ///
    /// - `u64` - Estimated token count (`0` for empty input).
    #[must_use]
    pub fn estimate_tokens(text: &str) -> u64 {
        estimate_coordination_tokens(text)
    }

    /// Collapses arbitrary whitespace in `raw` into single spaces and truncates cleanly to `max_chars`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source text slice.
    /// - `usize` - Maximum output character length.
    ///
    /// # Returns
    ///
    /// - `String` - Normalized single-line string.
    #[must_use]
    pub fn normalize_single_line(raw: &str, max_chars: usize) -> String {
        normalize_single_line(raw, max_chars)
    }
}
