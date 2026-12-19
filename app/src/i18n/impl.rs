use super::*;

/// Localized label-resolution helpers for protocol enums and slash-command hints.
impl I18nLabels {
    /// Resolves the localized display label for a [`PermissionMode`] without modifying `protocol`.
    ///
    /// # Arguments
    ///
    /// - `AppLocale` - Active or preferred UI locale.
    /// - `PermissionMode` - Execution permission posture to label.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized permission mode display label.
    #[must_use]
    pub fn permission_mode(locale: AppLocale, mode: PermissionMode) -> &'static str {
        let key: &str = match mode {
            PermissionMode::AskAlways => I18N_KEY_PERM_ASK_ALWAYS,
            PermissionMode::PlanReadOnly => I18N_KEY_APPROVAL_PLAN_READONLY,
            PermissionMode::AcceptEdits => I18N_KEY_PERM_ACCEPT_EDITS,
            PermissionMode::AutoSafe => I18N_KEY_PERM_AUTO_SAFE,
            PermissionMode::Yolo => I18N_KEY_PERM_YOLO_FULL,
        };
        t(locale, key)
    }

    /// Resolves the localized display label for an [`AgentHarnessKind`], keeping product names intact.
    ///
    /// # Arguments
    ///
    /// - `AppLocale` - Active or preferred UI locale.
    /// - `AgentHarnessKind` - Selected agent execution harness.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized harness label or canonical CLI product name.
    #[must_use]
    pub fn harness_kind(locale: AppLocale, harness: AgentHarnessKind) -> &'static str {
        match harness {
            AgentHarnessKind::Native => t(locale, I18N_KEY_HARNESS_NATIVE_SHELL),
            AgentHarnessKind::ClaudeCode => HARNESS_LABEL_CLAUDE,
            AgentHarnessKind::Codex => HARNESS_LABEL_CODEX,
            AgentHarnessKind::GeminiCli => HARNESS_LABEL_GEMINI,
            AgentHarnessKind::Antigravity => HARNESS_LABEL_AGY,
            AgentHarnessKind::OpenCode => HARNESS_LABEL_OPENCODE,
        }
    }

    /// Resolves the localized base display name for a context [`BudgetTier`].
    ///
    /// # Arguments
    ///
    /// - `AppLocale` - Active or preferred UI locale.
    /// - `BudgetTier` - Context occupancy budget tier.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized tier name without a threshold suffix.
    #[must_use]
    pub fn budget_tier(locale: AppLocale, tier: BudgetTier) -> &'static str {
        let key: &str = match tier {
            BudgetTier::Normal => I18N_KEY_BUDGET_NORMAL,
            BudgetTier::AggressiveFold => I18N_KEY_BUDGET_AGGRESSIVE_FOLD,
            BudgetTier::CompactRequired => I18N_KEY_BUDGET_COMPACT_REQUIRED,
        };
        t(locale, key)
    }

    /// Formats a localized [`BudgetTier`] pill label using the active auto-compaction threshold.
    ///
    /// # Arguments
    ///
    /// - `AppLocale` - Active or preferred UI locale.
    /// - `BudgetTier` - Context occupancy budget tier.
    /// - `u8` - Configured auto-compact soft threshold percentage (`0` uses the default).
    ///
    /// # Returns
    ///
    /// - `String` - Localized tier label paired with the clamped threshold comparison.
    #[must_use]
    pub fn budget_tier_for_threshold(
        locale: AppLocale,
        tier: BudgetTier,
        threshold_pct: u8,
    ) -> String {
        let clean: u8 = if threshold_pct == 0 {
            DEFAULT_AUTO_COMPACT_THRESHOLD_PCT
        } else {
            threshold_pct.clamp(
                MIN_AUTO_COMPACT_THRESHOLD_PCT,
                MAX_AUTO_COMPACT_THRESHOLD_PCT,
            )
        };
        let key: &str = match tier {
            BudgetTier::Normal => I18N_KEY_BUDGET_NORMAL_FMT,
            BudgetTier::AggressiveFold => I18N_KEY_BUDGET_AGGRESSIVE_FOLD_FMT,
            BudgetTier::CompactRequired => I18N_KEY_BUDGET_COMPACT_REQUIRED_FMT,
        };
        let pct_text: String = clean.to_string();
        t_replace(locale, key, &[(I18N_PH_PCT, pct_text.as_str())])
    }

    /// Resolves the localized display label for an [`AsyncSubAgentTaskState`].
    ///
    /// # Arguments
    ///
    /// - `AppLocale` - Active or preferred UI locale.
    /// - `AsyncSubAgentTaskState` - Background async sub-agent execution state.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized compact status badge label.
    #[must_use]
    pub fn async_subagent_task_state(
        locale: AppLocale,
        task_state: AsyncSubAgentTaskState,
    ) -> &'static str {
        let key: &str = match task_state {
            AsyncSubAgentTaskState::Queued => I18N_KEY_SCHEDULES_STATE_QUEUED,
            AsyncSubAgentTaskState::Running => I18N_KEY_SIDEBAR_STATUS_RUNNING,
            AsyncSubAgentTaskState::Waiting => I18N_KEY_DYN_SWARM_WAITING,
            AsyncSubAgentTaskState::Completed => I18N_KEY_SWARM_TASK_STATE_COMPLETED,
            AsyncSubAgentTaskState::Failed => I18N_KEY_SIDEBAR_STATUS_FAILED,
            AsyncSubAgentTaskState::TimedOut => I18N_KEY_SWARM_TASK_STATE_TIMED_OUT,
            AsyncSubAgentTaskState::Cancelled => I18N_KEY_SWARM_TASK_STATE_CANCELLED,
        };
        t(locale, key)
    }

    /// Resolves the localized compact badge label for a [`SwarmWorkerState`].
    ///
    /// # Arguments
    ///
    /// - `AppLocale` - Active or preferred UI locale.
    /// - `SwarmWorkerState` - Inline Swarm board worker lifecycle state.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized worker state badge label.
    #[must_use]
    pub fn swarm_worker_state(locale: AppLocale, state: SwarmWorkerState) -> &'static str {
        let key: &str = match state {
            SwarmWorkerState::Working => I18N_KEY_DYN_SWARM_WORKING,
            SwarmWorkerState::Waiting => I18N_KEY_DYN_SWARM_WAITING,
            SwarmWorkerState::Done => I18N_KEY_DYN_SWARM_FINISHED,
            SwarmWorkerState::Killed => I18N_KEY_CHAT_MODES_WORKER_KILLED,
        };
        t(locale, key)
    }

    /// Resolves the localized compact uppercase badge tag for an [`AgentCallCategory`].
    ///
    /// # Arguments
    ///
    /// - `AppLocale` - Active or preferred UI locale.
    /// - `AgentCallCategory` - Agent call category.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized compact category badge label.
    #[must_use]
    pub fn agent_call_category_badge(
        locale: AppLocale,
        category: AgentCallCategory,
    ) -> &'static str {
        let key: &str = match category {
            AgentCallCategory::SkillLoad => I18N_KEY_CALL_CAT_BADGE_SKILL,
            AgentCallCategory::McpCall => I18N_KEY_INSPECTOR_FILTER_MCP,
            AgentCallCategory::ToolCall => I18N_KEY_CALL_CAT_BADGE_TOOL,
            AgentCallCategory::ClientControl => I18N_KEY_CALL_CAT_BADGE_CLIENT,
        };
        t(locale, key)
    }

    /// Resolves the localized descriptive title for an [`AgentCallCategory`].
    ///
    /// # Arguments
    ///
    /// - `AppLocale` - Active or preferred UI locale.
    /// - `AgentCallCategory` - Agent call category.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized human-readable category title.
    #[must_use]
    pub fn agent_call_category_display(
        locale: AppLocale,
        category: AgentCallCategory,
    ) -> &'static str {
        let key: &str = match category {
            AgentCallCategory::SkillLoad => I18N_KEY_CALL_CAT_DISPLAY_SKILL,
            AgentCallCategory::McpCall => I18N_KEY_CALL_CAT_DISPLAY_MCP,
            AgentCallCategory::ToolCall => I18N_KEY_CALL_CAT_DISPLAY_TOOL,
            AgentCallCategory::ClientControl => I18N_KEY_CALL_CAT_DISPLAY_CLIENT,
        };
        t(locale, key)
    }

    /// Resolves the localized compact badge text for an [`AgentCallStatus`].
    ///
    /// # Arguments
    ///
    /// - `AppLocale` - Active or preferred UI locale.
    /// - `AgentCallStatus` - Agent call lifecycle status.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized concise status badge label.
    #[must_use]
    pub fn agent_call_status_badge(locale: AppLocale, status: AgentCallStatus) -> &'static str {
        let key: &str = match status {
            AgentCallStatus::Running => I18N_KEY_SIDEBAR_STATUS_RUNNING,
            AgentCallStatus::Succeeded => I18N_KEY_CALL_STATUS_OK,
            AgentCallStatus::Failed => I18N_KEY_CALL_STATUS_ERR,
            AgentCallStatus::AwaitingApproval => I18N_KEY_SIDEBAR_STATUS_APPROVAL,
            AgentCallStatus::Cancelled => I18N_KEY_SWARM_TASK_STATE_CANCELLED,
        };
        t(locale, key)
    }

    /// Resolves the localized display label for a [`SessionSnapshotTrigger`].
    ///
    /// # Arguments
    ///
    /// - `AppLocale` - Active or preferred UI locale.
    /// - `SessionSnapshotTrigger` - Snapshot creation trigger kind.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized compact trigger badge label.
    #[must_use]
    pub fn snapshot_trigger(locale: AppLocale, trigger: SessionSnapshotTrigger) -> &'static str {
        let key: &str = match trigger {
            SessionSnapshotTrigger::Manual => I18N_KEY_CHAT_SNAPSHOT_TRIGGER_MANUAL,
            SessionSnapshotTrigger::AutoBeforeClear => I18N_KEY_CHAT_SNAPSHOT_TRIGGER_CLEAR,
            SessionSnapshotTrigger::AutoBeforeCompact => I18N_KEY_CHAT_SNAPSHOT_TRIGGER_COMPACT,
            SessionSnapshotTrigger::AutoBeforeRollback => I18N_KEY_CHAT_SNAPSHOT_TRIGGER_ROLLBACK,
        };
        t(locale, key)
    }

    /// Resolves the localized display label for a [`SkillCollisionResolution`] action.
    ///
    /// # Arguments
    ///
    /// - `AppLocale` - Active or preferred UI locale.
    /// - `SkillCollisionResolution` - Conflict resolution strategy for an incoming skill.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized resolution action label.
    #[must_use]
    pub fn skill_collision_resolution(
        locale: AppLocale,
        resolution: SkillCollisionResolution,
    ) -> &'static str {
        let key: &str = match resolution {
            SkillCollisionResolution::KeepExisting => I18N_KEY_SKILLS_RESOLUTION_KEEP,
            SkillCollisionResolution::OverwriteIncoming => I18N_KEY_SKILLS_RESOLUTION_OVERWRITE,
            SkillCollisionResolution::AutoRename => I18N_KEY_SKILLS_RESOLUTION_RENAME,
        };
        t(locale, key)
    }

    /// Resolves the localized source badge label for a managed or conflicting skill.
    ///
    /// # Arguments
    ///
    /// - `AppLocale` - Active or preferred UI locale.
    /// - `bool` - `true` when the skill originates from a remote URL, `false` when local.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized `"URL"` or `"Local"` source badge label.
    #[must_use]
    pub fn skill_source_label(locale: AppLocale, is_url: bool) -> &'static str {
        let key: &str = if is_url {
            I18N_KEY_SKILLS_SOURCE_URL
        } else {
            I18N_KEY_TERMINAL_TARGET_LOCAL
        };
        t(locale, key)
    }

    /// Resolves the localized display label for a [`SkillInstallScope`].
    ///
    /// # Arguments
    ///
    /// - `AppLocale` - Active or preferred UI locale.
    /// - `SkillInstallScope` - Target `.agents/skills/` installation scope.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Localized `"Global"` or `"Workspace"` scope badge label.
    #[must_use]
    pub fn skill_install_scope(locale: AppLocale, scope: SkillInstallScope) -> &'static str {
        let key: &str = match scope {
            SkillInstallScope::GlobalDotAgents => I18N_KEY_SKILLS_SCOPE_GLOBAL,
            SkillInstallScope::WorkspaceDotAgents => I18N_KEY_SKILLS_SCOPE_WORKSPACE,
        };
        t(locale, key)
    }

    /// Resolves the localized autocomplete usage hint for a built-in chat slash-command trigger.
    ///
    /// # Arguments
    ///
    /// - `AppLocale` - Active or preferred UI locale.
    /// - `&str` - Slash-command trigger token such as `"/swarm"` or `"/help"`.
    /// - `&str` - Fallback hint returned for unknown or custom triggers.
    ///
    /// # Returns
    ///
    /// - `String` - Localized slash-command hint, or `fallback` when unrecognized.
    #[must_use]
    pub fn slash_suggestion_hint(locale: AppLocale, trigger: &str, fallback: &str) -> String {
        let key: Option<&str> = match trigger {
            I18N_SLASH_SWARM => Some(I18N_KEY_SLASH_SWARM),
            I18N_SLASH_GOAL => Some(I18N_KEY_SLASH_GOAL),
            I18N_SLASH_LOOP => Some(I18N_KEY_SLASH_LOOP),
            I18N_SLASH_PLAN => Some(I18N_KEY_SLASH_PLAN),
            I18N_SLASH_YOLO => Some(I18N_KEY_SLASH_YOLO),
            I18N_SLASH_SENDMODE => Some(I18N_KEY_SLASH_SENDMODE),
            I18N_SLASH_MODE => Some(I18N_KEY_SLASH_MODE),
            I18N_SLASH_ASK => Some(I18N_KEY_SLASH_ASK),
            I18N_SLASH_AUTO => Some(I18N_KEY_SLASH_AUTO),
            I18N_SLASH_MODEL => Some(I18N_KEY_SLASH_MODEL),
            I18N_SLASH_MODELS => Some(I18N_KEY_SLASH_MODELS),
            I18N_SLASH_ATTACH => Some(I18N_KEY_SLASH_ATTACH),
            I18N_SLASH_EXPORT => Some(I18N_KEY_SLASH_EXPORT),
            I18N_SLASH_MCP => Some(I18N_KEY_SLASH_MCP),
            I18N_SLASH_SKILLS => Some(I18N_KEY_SLASH_SKILLS),
            I18N_SLASH_CLEAR => Some(I18N_KEY_SLASH_CLEAR),
            I18N_SLASH_NEW => Some(I18N_KEY_SLASH_NEW),
            I18N_SLASH_STATUS => Some(I18N_KEY_SLASH_STATUS),
            I18N_SLASH_DIFF => Some(I18N_KEY_SLASH_DIFF),
            I18N_SLASH_RUN => Some(I18N_KEY_SLASH_RUN),
            I18N_SLASH_CLONE => Some(I18N_KEY_SLASH_CLONE),
            I18N_SLASH_CHARTER => Some(I18N_KEY_SLASH_CHARTER),
            I18N_SLASH_COORD => Some(I18N_KEY_SLASH_COORD),
            I18N_SLASH_SETTINGS => Some(I18N_KEY_SLASH_SETTINGS),
            I18N_SLASH_HELP => Some(I18N_KEY_SLASH_HELP),
            I18N_SLASH_AGENT => Some(I18N_KEY_SLASH_AGENT),
            I18N_SLASH_ANALYTICS => Some(I18N_KEY_SLASH_ANALYTICS),
            I18N_SLASH_COMPACT => Some(I18N_KEY_SLASH_COMPACT),
            I18N_SLASH_COMPUTER => Some(I18N_KEY_SLASH_COMPUTER),
            I18N_SLASH_CONNECT => Some(I18N_KEY_SLASH_CONNECT),
            I18N_SLASH_DEEPSEARCH => Some(I18N_KEY_SLASH_DEEPSEARCH),
            I18N_SLASH_DISCONNECT => Some(I18N_KEY_SLASH_DISCONNECT),
            I18N_SLASH_EDIT => Some(I18N_KEY_SLASH_EDIT),
            I18N_SLASH_EFFORT => Some(I18N_KEY_SLASH_EFFORT),
            I18N_SLASH_EVALS => Some(I18N_KEY_SLASH_EVALS),
            I18N_SLASH_EXEC => Some(I18N_KEY_SLASH_EXEC),
            I18N_SLASH_FORGET => Some(I18N_KEY_SLASH_FORGET),
            I18N_SLASH_GIT => Some(I18N_KEY_SLASH_GIT),
            I18N_SLASH_HARNESS => Some(I18N_KEY_SLASH_HARNESS),
            I18N_SLASH_HOST => Some(I18N_KEY_SLASH_HOST),
            I18N_SLASH_LISTEN => Some(I18N_KEY_SLASH_LISTEN),
            I18N_SLASH_LOAD => Some(I18N_KEY_SLASH_LOAD),
            I18N_SLASH_LS => Some(I18N_KEY_SLASH_LS),
            I18N_SLASH_MEMORY => Some(I18N_KEY_SLASH_MEMORY),
            I18N_SLASH_PALETTE => Some(I18N_KEY_SLASH_PALETTE),
            I18N_SLASH_PEERS => Some(I18N_KEY_SLASH_PEERS),
            I18N_SLASH_PERMISSIONS => Some(I18N_KEY_SLASH_PERMISSIONS),
            I18N_SLASH_PLUGINS => Some(I18N_KEY_SLASH_PLUGINS),
            I18N_SLASH_READ => Some(I18N_KEY_SLASH_READ),
            I18N_SLASH_RECALL => Some(I18N_KEY_SLASH_RECALL),
            I18N_SLASH_RELOAD => Some(I18N_KEY_SLASH_RELOAD),
            I18N_SLASH_REMEMBER => Some(I18N_KEY_SLASH_REMEMBER),
            I18N_SLASH_REPLAY => Some(I18N_KEY_SLASH_REPLAY),
            I18N_SLASH_RULES => Some(I18N_KEY_SLASH_RULES),
            I18N_SLASH_SCHEDULE => Some(I18N_KEY_SLASH_SCHEDULE),
            I18N_SLASH_SEARCH => Some(I18N_KEY_SLASH_SEARCH),
            I18N_SLASH_SPEAK => Some(I18N_KEY_SLASH_SPEAK),
            I18N_SLASH_STATS => Some(I18N_KEY_SLASH_STATS),
            I18N_SLASH_STT => Some(I18N_KEY_SLASH_STT),
            I18N_SLASH_THEME => Some(I18N_KEY_SLASH_THEME),
            I18N_SLASH_UNLOAD => Some(I18N_KEY_SLASH_UNLOAD),
            I18N_SLASH_VOICE => Some(I18N_KEY_SLASH_VOICE),
            _ => None,
        };
        if let Some(lookup_key) = key {
            let translated: &str = t(locale, lookup_key);
            if !translated.is_empty() {
                return translated.to_string();
            }
        }
        fallback.to_string()
    }

    /// Resolves the localized description-only text for a built-in or plugin slash command.
    ///
    /// # Arguments
    ///
    /// - `AppLocale` - Active or preferred UI locale.
    /// - `&str` - Slash-command trigger token such as `"/analytics"` or `"/help"`.
    /// - `&str` - Fallback description returned for unknown or custom triggers.
    ///
    /// # Returns
    ///
    /// - `String` - Localized command description without a leading `"/cmd — "` usage prefix.
    #[must_use]
    pub fn slash_command_description(locale: AppLocale, trigger: &str, fallback: &str) -> String {
        let hint: String = Self::slash_suggestion_hint(locale, trigger, fallback);
        if hint.starts_with('/')
            && let Some((_, desc)) = hint.split_once(I18N_SLASH_DESC_SEP)
        {
            return desc.to_string();
        }
        hint
    }
}
