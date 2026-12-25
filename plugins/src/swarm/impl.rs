use super::*;

/// Construction and helper operations for [`SwarmPlugin`].
impl SwarmPlugin {
    /// Creates the optional `builtin.swarm` plugin backed by the default `~/.euv-agent/subagents.json` configuration path.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`SwarmPlugin`].
    #[must_use]
    pub fn create() -> Self {
        Self::with_config_path(AsyncSubAgentScheduler::default_config_path())
    }

    /// Creates the optional `builtin.swarm` plugin backed by an explicit sub-agent configuration file path.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Path to the persisted `subagents.json` file.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`SwarmPlugin`].
    #[must_use]
    pub fn with_config_path(config_path: PathBuf) -> Self {
        let store: SubAgentConfigStore = AsyncSubAgentScheduler::load_config_store(&config_path);
        let scheduler: AsyncSubAgentScheduler = AsyncSubAgentScheduler::with_store(store);
        Self::with_scheduler(scheduler, config_path)
    }

    /// Creates the optional `builtin.swarm` plugin attached to a shared [`AsyncSubAgentScheduler`].
    ///
    /// # Arguments
    ///
    /// - `AsyncSubAgentScheduler` - Shared asynchronous sub-agent scheduler handle.
    /// - `PathBuf` - Path to persist sub-agent profile changes.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`SwarmPlugin`].
    #[must_use]
    pub fn with_scheduler(scheduler: AsyncSubAgentScheduler, config_path: PathBuf) -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_BUILTIN_SWARM.to_string(),
            SWARM_NAME.to_string(),
            SWARM_DESC.to_string(),
            PluginCategory::Orchestration,
            SWARM_ICON.to_string(),
            PluginLockPolicy::Optional,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::OverlayModal,
            PluginCapability::SlashCommands,
            PluginCapability::AgentTools,
        ];
        let views: Vec<PluginViewSpec> = vec![make_slot_view(
            VIEW_ID_BUILTIN_SWARM,
            SWARM_VIEW_TITLE,
            SWARM_ICON,
            PluginSlotKind::OverlayModal,
            SIDEBAR_ORDER_SWARM,
        )];
        let commands: Vec<PluginSlashCommandSpec> = vec![
            make_slash_command(CMD_SWARM, CMD_SWARM_USAGE, CMD_SWARM_DESC, &[]),
            make_slash_command(CMD_AGENT, CMD_AGENT_USAGE, CMD_AGENT_DESC, &[]),
        ];
        let tools: Vec<PluginToolSpec> = vec![
            make_tool_spec(
                TOOL_SWARM_STATUS,
                TOOL_SWARM_STATUS_DESC,
                EMPTY_JSON_OBJECT_SCHEMA,
                0,
            ),
            make_tool_spec(TOOL_SWARM_ADD, TOOL_SWARM_ADD_DESC, SCHEMA_SWARM_ADD, 1),
            make_tool_spec(TOOL_SWARM_POST, TOOL_SWARM_POST_DESC, SCHEMA_SWARM_POST, 1),
            make_tool_spec(TOOL_SWARM_KILL, TOOL_SWARM_KILL_DESC, SCHEMA_SWARM_KILL, 2),
            make_tool_spec(
                TOOL_SUBAGENT_LIST_PROFILES,
                TOOL_SUBAGENT_LIST_PROFILES_DESC,
                EMPTY_JSON_OBJECT_SCHEMA,
                0,
            ),
            make_tool_spec(
                TOOL_SUBAGENT_DEFINE,
                TOOL_SUBAGENT_DEFINE_DESC,
                SCHEMA_SUBAGENT_DEFINE,
                1,
            ),
            make_tool_spec(
                TOOL_SUBAGENT_SPAWN,
                TOOL_SUBAGENT_SPAWN_DESC,
                SCHEMA_SUBAGENT_SPAWN,
                1,
            ),
            make_tool_spec(
                TOOL_SUBAGENT_SPAWN_ASYNC,
                TOOL_SUBAGENT_SPAWN_ASYNC_DESC,
                SCHEMA_SUBAGENT_SPAWN_ASYNC,
                1,
            ),
            make_tool_spec(
                TOOL_SUBAGENT_WAIT,
                TOOL_SUBAGENT_WAIT_DESC,
                SCHEMA_SUBAGENT_WAIT,
                0,
            ),
            make_tool_spec(
                TOOL_SUBAGENT_STATUS,
                TOOL_SUBAGENT_STATUS_DESC,
                EMPTY_JSON_OBJECT_SCHEMA,
                0,
            ),
            make_tool_spec(
                TOOL_SUBAGENT_CANCEL,
                TOOL_SUBAGENT_CANCEL_DESC,
                SCHEMA_SUBAGENT_CANCEL,
                1,
            ),
            make_tool_spec(
                TOOL_SUBAGENT_MESSAGE,
                TOOL_SUBAGENT_MESSAGE_DESC,
                SCHEMA_SUBAGENT_MESSAGE,
                1,
            ),
            make_tool_spec(
                TOOL_SUBAGENT_BOARD_READ,
                TOOL_SUBAGENT_BOARD_READ_DESC,
                SCHEMA_SUBAGENT_BOARD_READ,
                0,
            ),
        ];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, tools);
        let session: SwarmSession = SwarmSession::new_idle(SWARM_PLUGIN_DEFAULT_MODEL.to_string());
        Self {
            manifest,
            scheduler,
            session,
            config_path,
        }
    }

    /// Persists the current scheduler [`SubAgentConfigStore`] snapshot to `config_path`.
    fn persist_profiles(&self) {
        let Self {
            scheduler,
            config_path,
            ..
        } = self;
        let snapshot: SubAgentConfigStore = scheduler.config_store_snapshot();
        let _: Result<(), String> =
            AsyncSubAgentScheduler::save_config_store(config_path, &snapshot);
    }

    /// Builds a [`DynamicUiBlock::DataTable`] summarizing all registered sub-agent profiles.
    ///
    /// # Returns
    ///
    /// - `DynamicUiBlock` - Profiles summary table block.
    fn build_profiles_table(&self) -> DynamicUiBlock {
        let store: SubAgentConfigStore = self.get_scheduler().config_store_snapshot();
        let rows: Vec<Vec<String>> = store
            .get_profiles()
            .iter()
            .map(|prof: &SubAgentProfile| {
                vec![
                    format!("@{}", prof.get_name()),
                    prof.get_role().clone(),
                    prof.get_workspace_mode().as_str().to_string(),
                    if prof.get_read_only() {
                        LABEL_READ_ONLY.to_string()
                    } else {
                        LABEL_READ_WRITE.to_string()
                    },
                    if prof.get_model_profile_id().is_empty() {
                        LABEL_INHERIT_MODEL.to_string()
                    } else {
                        prof.get_model_profile_id().clone()
                    },
                ]
            })
            .collect();
        DynamicUiBlock::DataTable {
            title: TABLE_PROFILES_TITLE.to_string(),
            columns: vec![
                COL_NAME.to_string(),
                COL_ROLE.to_string(),
                COL_WORKSPACE.to_string(),
                COL_POLICY.to_string(),
                COL_MODEL.to_string(),
            ],
            rows,
        }
    }

    /// Builds a [`DynamicUiBlock::DataTable`] summarizing all asynchronous sub-agent tasks.
    ///
    /// # Returns
    ///
    /// - `DynamicUiBlock` - Tasks status table block.
    fn build_tasks_table(&self) -> DynamicUiBlock {
        let tasks: Vec<AsyncSubAgentTaskRecord> = self.get_scheduler().list_tasks();
        let rows: Vec<Vec<String>> = tasks
            .iter()
            .map(|task: &AsyncSubAgentTaskRecord| {
                vec![
                    task.get_task_id().clone(),
                    format!("@{}", task.get_agent_name()),
                    task.get_state().display_label().to_string(),
                    task.get_brief().clone(),
                ]
            })
            .collect();
        DynamicUiBlock::DataTable {
            title: TABLE_TASKS_TITLE.to_string(),
            columns: vec![
                COL_TASK_ID.to_string(),
                COL_NAME.to_string(),
                COL_STATE.to_string(),
                COL_BRIEF.to_string(),
            ],
            rows,
        }
    }

    /// Handles `/agent` slash command sub-actions (`list`, `add`, `template`, `collab`, `tasks`, `cancel`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Trimmed argument payload following `/agent`.
    /// - `&PluginHostContext` - Active host workspace context.
    ///
    /// # Returns
    ///
    /// - `PluginCommandResult` - Structured command response with dynamic UI blocks.
    fn handle_agent_command(
        &mut self,
        raw_args: &str,
        host: &PluginHostContext,
    ) -> PluginCommandResult {
        let mut parts: SplitWhitespace<'_> = raw_args.split_whitespace();
        let subcmd: String = parts
            .next()
            .unwrap_or(AGENT_SUBCMD_LIST)
            .to_ascii_lowercase();
        match subcmd.as_str() {
            AGENT_SUBCMD_LIST => {
                let count: usize = self
                    .get_scheduler()
                    .config_store_snapshot()
                    .get_profiles()
                    .len();
                let count_str: String = count.to_string();
                let mut res: PluginCommandResult = with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!("Listed {count} configured sub-agent profile(s)."),
                        CALLOUT_AGENT_TITLE,
                        format!(
                            "Profiles: {count} | Active async tasks: {}",
                            self.get_scheduler().active_task_count()
                        ),
                        DynamicTone::Primary,
                        Some(VIEW_ID_BUILTIN_SWARM),
                    ),
                    I18N_PLUGIN_REPLY_SWARM_PROFILES,
                    &[(I18N_ARG_COUNT, count_str.as_str())],
                );
                let mut blocks: Vec<DynamicUiBlock> = res.get_blocks().clone();
                blocks.push(self.build_profiles_table());
                let _: &mut PluginCommandResult = res.set_blocks(blocks);
                res
            }
            AGENT_SUBCMD_ADD => {
                let Some(name_raw) = parts.next() else {
                    return make_callout_result(
                        false,
                        ERR_MISSING_AGENT_NAME.to_string(),
                        CALLOUT_AGENT_TITLE,
                        ERR_MISSING_AGENT_NAME.to_string(),
                        DynamicTone::Warning,
                        None,
                    );
                };
                let role: String = parts.next().unwrap_or(SWARM_DEFAULT_ROLE).to_string();
                let prompt: String = parts.collect::<Vec<&str>>().join(" ");
                let mut profile: SubAgentProfile = SubAgentProfile::new(
                    name_raw.to_string(),
                    name_raw.to_string(),
                    role,
                    SwarmWorkspaceMode::Inherit,
                    false,
                );
                let _: &mut SubAgentProfile = profile
                    .set_description(prompt.clone())
                    .set_system_prompt(prompt)
                    .set_enabled(true)
                    .set_can_delegate(true);
                let clean: SubAgentProfile = profile.sanitized();
                self.get_scheduler().define_dynamic_profile(clean.clone());
                self.persist_profiles();
                let mut res: PluginCommandResult = with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!(
                            "Defined sub-agent `@{}` ({}).",
                            clean.get_name(),
                            clean.get_role()
                        ),
                        CALLOUT_AGENT_TITLE,
                        format!("Added @{} ({})", clean.get_name(), clean.get_role()),
                        DynamicTone::Success,
                        None,
                    ),
                    I18N_PLUGIN_REPLY_SWARM_ADDED,
                    &[
                        (I18N_ARG_NAME, clean.get_name().as_str()),
                        (I18N_ARG_ROLE, clean.get_role().as_str()),
                    ],
                );
                let mut blocks: Vec<DynamicUiBlock> = res.get_blocks().clone();
                blocks.push(self.build_profiles_table());
                let _: &mut PluginCommandResult = res.set_blocks(blocks);
                res
            }
            AGENT_SUBCMD_TEMPLATE => {
                let Some(kind) = parts.next() else {
                    return make_callout_result(
                        false,
                        ERR_MISSING_TEMPLATE_KIND.to_string(),
                        CALLOUT_AGENT_TITLE,
                        ERR_MISSING_TEMPLATE_KIND.to_string(),
                        DynamicTone::Warning,
                        Some(VIEW_ID_BUILTIN_SWARM),
                    );
                };
                let profile: SubAgentProfile = SwarmSession::starter_subagent_template(kind);
                self.get_scheduler().define_dynamic_profile(profile.clone());
                self.persist_profiles();
                let mut res: PluginCommandResult = with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!(
                            "Created starter sub-agent `@{}` ({}).",
                            profile.get_name(),
                            profile.get_role()
                        ),
                        CALLOUT_AGENT_TITLE,
                        format!("Template: {} -> @{}", kind, profile.get_name()),
                        DynamicTone::Success,
                        Some(VIEW_ID_BUILTIN_SWARM),
                    ),
                    I18N_PLUGIN_REPLY_SWARM_ADDED,
                    &[
                        (I18N_ARG_NAME, profile.get_name().as_str()),
                        (I18N_ARG_ROLE, profile.get_role().as_str()),
                    ],
                );
                let mut blocks: Vec<DynamicUiBlock> = res.get_blocks().clone();
                blocks.push(self.build_profiles_table());
                let _: &mut PluginCommandResult = res.set_blocks(blocks);
                res
            }
            AGENT_SUBCMD_COLLAB => {
                let Some(targets_raw) = parts.next() else {
                    return make_callout_result(
                        false,
                        ERR_MISSING_COLLAB_ARGS.to_string(),
                        CALLOUT_AGENT_TITLE,
                        ERR_MISSING_COLLAB_ARGS.to_string(),
                        DynamicTone::Warning,
                        None,
                    );
                };
                let goal: String = parts.collect::<Vec<&str>>().join(" ");
                if goal.trim().is_empty() {
                    return make_callout_result(
                        false,
                        ERR_MISSING_COLLAB_ARGS.to_string(),
                        CALLOUT_AGENT_TITLE,
                        ERR_MISSING_COLLAB_ARGS.to_string(),
                        DynamicTone::Warning,
                        None,
                    );
                }
                let targets: Vec<String> = targets_raw
                    .split(',')
                    .map(|part: &str| {
                        SwarmSession::normalize_subagent_name(part.trim().trim_start_matches('@'))
                    })
                    .filter(|part: &String| !part.is_empty())
                    .collect();
                let mention_prefix: String = targets
                    .iter()
                    .map(|name: &String| format!("@{name}"))
                    .collect::<Vec<String>>()
                    .join(" ");
                let board_text: String = format!("{mention_prefix} {goal}");
                let ws_text: String = host.get_workspace_root().to_string_lossy().to_string();
                let Self { session, .. } = self;
                for target_name in targets.iter() {
                    let already_spawned: bool = session
                        .get_members()
                        .iter()
                        .any(|m: &SwarmMember| m.get_name() == target_name);
                    if !already_spawned {
                        let mut spec: SwarmSpawnSpec = SwarmSpawnSpec::new(
                            target_name.clone(),
                            goal.clone(),
                            SwarmWorkspaceMode::Inherit,
                            SWARM_COORDINATOR_NAME.to_string(),
                        );
                        let _: &mut SwarmSpawnSpec = spec.set_count(1);
                        let _: Result<Vec<SwarmMember>, String> =
                            session.spawn_workers(spec, &ws_text, SWARM_PLUGIN_DEFAULT_TS);
                    }
                }
                let _: Result<SwarmBoardMessage, String> = session.post_message(
                    SWARM_COORDINATOR_NAME,
                    board_text.clone(),
                    SWARM_PLUGIN_DEFAULT_TS,
                );
                with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!("Dispatched multi-agent collaboration: `{board_text}`"),
                        CALLOUT_AGENT_TITLE,
                        format!("Targets: {mention_prefix}\nGoal: {goal}"),
                        DynamicTone::Primary,
                        None,
                    ),
                    I18N_PLUGIN_REPLY_SWARM_COLLAB,
                    &[(I18N_ARG_TEXT, board_text.as_str())],
                )
            }
            AGENT_SUBCMD_TASKS => {
                let total: usize = self.get_scheduler().list_tasks().len();
                let total_str: String = total.to_string();
                let mut res: PluginCommandResult = with_plugin_i18n(
                    make_callout_result(
                        true,
                        format!("Tracked {total} async sub-agent task(s)."),
                        CALLOUT_AGENT_TITLE,
                        format!(
                            "Active: {} | Total: {total}",
                            self.get_scheduler().active_task_count()
                        ),
                        DynamicTone::Primary,
                        Some(VIEW_ID_BUILTIN_SWARM),
                    ),
                    I18N_PLUGIN_REPLY_SWARM_TASKS,
                    &[(I18N_ARG_COUNT, total_str.as_str())],
                );
                let mut blocks: Vec<DynamicUiBlock> = res.get_blocks().clone();
                blocks.push(self.build_tasks_table());
                let _: &mut PluginCommandResult = res.set_blocks(blocks);
                res
            }
            AGENT_SUBCMD_CANCEL => {
                let Some(task_id) = parts.next() else {
                    return make_callout_result(
                        false,
                        ERR_MISSING_TASK_ID.to_string(),
                        CALLOUT_AGENT_TITLE,
                        ERR_MISSING_TASK_ID.to_string(),
                        DynamicTone::Warning,
                        None,
                    );
                };
                let cancelled: bool = self.get_scheduler().cancel_task(task_id);
                with_plugin_i18n(
                    make_callout_result(
                        cancelled,
                        if cancelled {
                            format!("Cancelled async sub-agent task `{task_id}`.")
                        } else {
                            format!("Task `{task_id}` not found or already finished.")
                        },
                        CALLOUT_AGENT_TITLE,
                        format!("Cancel `{task_id}`: {cancelled}"),
                        if cancelled {
                            DynamicTone::Success
                        } else {
                            DynamicTone::Warning
                        },
                        None,
                    ),
                    if cancelled {
                        I18N_PLUGIN_REPLY_SWARM_CANCELLED
                    } else {
                        I18N_PLUGIN_REPLY_SWARM_TASK_NOT_FOUND
                    },
                    &[(I18N_ARG_ID, task_id)],
                )
            }
            other => with_plugin_i18n(
                make_callout_result(
                    false,
                    format!("Unknown `/agent` subcommand `{other}`. {CMD_AGENT_USAGE}"),
                    CALLOUT_AGENT_TITLE,
                    CMD_AGENT_USAGE.to_string(),
                    DynamicTone::Warning,
                    Some(VIEW_ID_BUILTIN_SWARM),
                ),
                I18N_PLUGIN_REPLY_SWARM_UNKNOWN_SUBCMD,
                &[(I18N_ARG_CMD, other)],
            ),
        }
    }
}

/// [`AgentPlugin`] implementation for [`SwarmPlugin`].
impl AgentPlugin for SwarmPlugin {
    /// Returns the immutable manifest for `builtin.swarm`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Handles `/swarm` and `/agent` orchestration commands.
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Parsed slash command payload.
    /// - `&mut PluginHostContext` - Mutable host context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Structured command response when matched.
    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        let trigger: String = PluginManifest::normalize_slash_trigger(request.get_trigger());
        if trigger == CMD_AGENT {
            return Some(self.handle_agent_command(request.get_args().trim(), host));
        }
        if trigger != CMD_SWARM {
            return None;
        }
        let args: &str = request.get_args().trim();
        let action: &str = if args.is_empty() {
            SWARM_DEFAULT_SUBCMD
        } else {
            args
        };
        Some(with_plugin_i18n(
            make_callout_result(
                true,
                format!("Swarm orchestration command `{action}` dispatched inline in Chat."),
                CALLOUT_SWARM_TITLE,
                format!("Action: {action}"),
                DynamicTone::Primary,
                None,
            ),
            I18N_PLUGIN_REPLY_SWARM_INLINE,
            &[(I18N_ARG_CMD, action)],
        ))
    }

    /// Handles Swarm and dynamic Sub-Agent LLM tool invocations including async dispatch, reactive `Notify` waiting, and shared board messaging.
    ///
    /// # Arguments
    ///
    /// - `&PluginToolCallRequest` - Tool identifier and serialized JSON arguments.
    /// - `&mut PluginHostContext` - Mutable host context.
    ///
    /// # Returns
    ///
    /// - `Option<PluginToolCallResult>` - Structured tool result when handled.
    fn handle_tool_call(
        &mut self,
        request: &PluginToolCallRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginToolCallResult> {
        let name: &str = request.get_tool_name().as_str();
        let args: &str = request.get_arguments_json().as_str();
        match name {
            TOOL_SWARM_STATUS => Some(PluginToolCallResult::new(
                true,
                format!("Swarm status queried via `{TOOL_SWARM_STATUS}`."),
            )),
            TOOL_SWARM_ADD | TOOL_SWARM_KILL => {
                let worker: String = extract_json_string(args, JSON_KEY_NAME)
                    .unwrap_or_else(|| VALUE_NONE.to_string());
                Some(PluginToolCallResult::new(
                    true,
                    format!("Swarm tool `{name}` routed for worker `{worker}`."),
                ))
            }
            TOOL_SWARM_POST => {
                let text: String = extract_json_string(args, JSON_KEY_TEXT).unwrap_or_default();
                Some(PluginToolCallResult::new(
                    true,
                    format!("Swarm board post routed ({} bytes).", text.len()),
                ))
            }
            TOOL_SUBAGENT_LIST_PROFILES => {
                let store: SubAgentConfigStore = self.get_scheduler().config_store_snapshot();
                let payload: String = to_string(&store).unwrap_or_default();
                Some(PluginToolCallResult::new(true, payload))
            }
            TOOL_SUBAGENT_DEFINE => {
                let raw_name: String = extract_json_string(args, JSON_KEY_NAME).unwrap_or_default();
                let role: String = extract_json_string(args, JSON_KEY_ROLE)
                    .unwrap_or_else(|| SWARM_DEFAULT_ROLE.to_string());
                let desc: String =
                    extract_json_string(args, JSON_KEY_DESCRIPTION).unwrap_or_default();
                let sys_prompt: String =
                    extract_json_string(args, JSON_KEY_SYSTEM_PROMPT).unwrap_or_default();
                let model_id: String =
                    extract_json_string(args, JSON_KEY_MODEL_PROFILE_ID).unwrap_or_default();
                let ws_mode: SwarmWorkspaceMode =
                    extract_json_string(args, JSON_KEY_WORKSPACE_MODE)
                        .and_then(|raw: String| SwarmWorkspaceMode::from_str_loose(&raw))
                        .unwrap_or(SwarmWorkspaceMode::Inherit);
                let read_only: bool = extract_json_bool(args, JSON_KEY_READ_ONLY, false);
                let can_delegate: bool = extract_json_bool(args, JSON_KEY_CAN_DELEGATE, true);
                let mut profile: SubAgentProfile =
                    SubAgentProfile::new(raw_name.clone(), raw_name, role, ws_mode, read_only);
                let _: &mut SubAgentProfile = profile
                    .set_description(desc)
                    .set_model_profile_id(model_id)
                    .set_system_prompt(sys_prompt)
                    .set_enabled(true)
                    .set_can_delegate(can_delegate);
                let clean: SubAgentProfile = profile.sanitized();
                self.get_scheduler().define_dynamic_profile(clean.clone());
                self.persist_profiles();
                let payload: String = to_string(&clean).unwrap_or_default();
                Some(PluginToolCallResult::new(true, payload))
            }
            TOOL_SUBAGENT_SPAWN => {
                let raw_name: String = extract_json_string(args, JSON_KEY_NAME).unwrap_or_default();
                let brief: String = extract_json_string(args, JSON_KEY_BRIEF).unwrap_or_default();
                let profile: SubAgentProfile = match self.get_scheduler().find_profile(&raw_name) {
                    Some(existing) => existing,
                    None => {
                        let role: String = extract_json_string(args, JSON_KEY_ROLE)
                            .unwrap_or_else(|| SWARM_DEFAULT_ROLE.to_string());
                        let ws_mode: SwarmWorkspaceMode =
                            extract_json_string(args, JSON_KEY_WORKSPACE_MODE)
                                .and_then(|raw: String| SwarmWorkspaceMode::from_str_loose(&raw))
                                .unwrap_or(SwarmWorkspaceMode::Inherit);
                        let read_only: bool = extract_json_bool(args, JSON_KEY_READ_ONLY, false);
                        let mut dyn_prof: SubAgentProfile = SubAgentProfile::new(
                            raw_name.clone(),
                            raw_name,
                            role,
                            ws_mode,
                            read_only,
                        );
                        let _: &mut SubAgentProfile = dyn_prof
                            .set_description(brief.clone())
                            .set_enabled(true)
                            .set_can_delegate(true);
                        let clean: SubAgentProfile = dyn_prof.sanitized();
                        self.get_scheduler().define_dynamic_profile(clean.clone());
                        clean
                    }
                };
                let mut spec: SwarmSpawnSpec = SwarmSpawnSpec::new(
                    profile.get_name().clone(),
                    brief,
                    profile.get_workspace_mode(),
                    SWARM_COORDINATOR_NAME.to_string(),
                );
                let _: &mut SwarmSpawnSpec = spec.set_count(1);
                let ws_text: String = host.get_workspace_root().to_string_lossy().to_string();
                let Self { session, .. } = self;
                match session.spawn_workers(spec, &ws_text, SWARM_PLUGIN_DEFAULT_TS) {
                    Ok(spawned) => {
                        let payload: String = to_string(&spawned).unwrap_or_default();
                        Some(PluginToolCallResult::new(true, payload))
                    }
                    Err(err_msg) => Some(PluginToolCallResult::new(false, err_msg)),
                }
            }
            TOOL_SUBAGENT_SPAWN_ASYNC => {
                let raw_name: String = extract_json_string(args, JSON_KEY_NAME).unwrap_or_default();
                let brief: String = extract_json_string(args, JSON_KEY_BRIEF).unwrap_or_default();
                let profile: SubAgentProfile = match self.get_scheduler().find_profile(&raw_name) {
                    Some(existing) => existing,
                    None => {
                        let role: String = extract_json_string(args, JSON_KEY_ROLE)
                            .unwrap_or_else(|| SWARM_DEFAULT_ROLE.to_string());
                        let sys_prompt: String =
                            extract_json_string(args, JSON_KEY_SYSTEM_PROMPT).unwrap_or_default();
                        let model_id: String = extract_json_string(args, JSON_KEY_MODEL_PROFILE_ID)
                            .unwrap_or_default();
                        let ws_mode: SwarmWorkspaceMode =
                            extract_json_string(args, JSON_KEY_WORKSPACE_MODE)
                                .and_then(|raw: String| SwarmWorkspaceMode::from_str_loose(&raw))
                                .unwrap_or(SwarmWorkspaceMode::Inherit);
                        let read_only: bool = extract_json_bool(args, JSON_KEY_READ_ONLY, false);
                        let mut dyn_prof: SubAgentProfile = SubAgentProfile::new(
                            raw_name.clone(),
                            raw_name,
                            role,
                            ws_mode,
                            read_only,
                        );
                        let _: &mut SubAgentProfile = dyn_prof
                            .set_description(brief.clone())
                            .set_model_profile_id(model_id)
                            .set_system_prompt(sys_prompt)
                            .set_enabled(true)
                            .set_can_delegate(true);
                        let clean: SubAgentProfile = dyn_prof.sanitized();
                        self.get_scheduler().define_dynamic_profile(clean.clone());
                        clean
                    }
                };
                let mut dispatch_req: SubAgentDispatchRequest =
                    SubAgentDispatchRequest::from_profile(
                        &profile,
                        brief,
                        SWARM_COORDINATOR_NAME.to_string(),
                    );
                let parent_tid_opt: Option<String> =
                    extract_json_string(args, JSON_KEY_PARENT_THREAD_ID)
                        .filter(|tid: &String| !tid.trim().is_empty())
                        .or_else(|| {
                            request
                                .try_get_caller_thread_id()
                                .map(str::trim)
                                .filter(|tid: &&str| !tid.is_empty())
                                .map(str::to_string)
                        });
                if let Some(parent_tid) = parent_tid_opt {
                    let _: &mut SubAgentDispatchRequest = dispatch_req
                        .set_thread_id(parent_tid.clone())
                        .set_parent_thread_id(Some(parent_tid));
                }
                let rec: AsyncSubAgentTaskRecord =
                    self.get_scheduler().spawn_configured_async(dispatch_req);
                let payload: String = to_string(&rec).unwrap_or_default();
                Some(PluginToolCallResult::new(true, payload))
            }
            TOOL_SUBAGENT_WAIT => {
                let task_ids: Vec<String> = extract_json_string_array(args, JSON_KEY_TASK_IDS);
                let mode: AsyncSubAgentWaitMode = extract_json_string(args, JSON_KEY_MODE)
                    .map(|raw: String| AsyncSubAgentWaitMode::from_str_loose(&raw))
                    .unwrap_or(AsyncSubAgentWaitMode::All);
                let timeout_ms: u64 =
                    extract_json_u64(args, JSON_KEY_TIMEOUT_MS, SUBAGENT_DEFAULT_WAIT_TIMEOUT_MS);
                let wait_res: AsyncSubAgentWaitResult = self.get_scheduler().wait_tasks(
                    &task_ids,
                    mode,
                    Duration::from_millis(timeout_ms),
                );
                let payload: String = to_string(&wait_res).unwrap_or_default();
                Some(PluginToolCallResult::new(true, payload))
            }
            TOOL_SUBAGENT_STATUS => {
                let tasks: Vec<AsyncSubAgentTaskRecord> = self.get_scheduler().list_tasks();
                let payload: String = to_string(&tasks).unwrap_or_default();
                Some(PluginToolCallResult::new(true, payload))
            }
            TOOL_SUBAGENT_CANCEL => {
                let task_id: String =
                    extract_json_string(args, JSON_KEY_TASK_ID).unwrap_or_default();
                let cancelled: bool = self.get_scheduler().cancel_task(&task_id);
                Some(PluginToolCallResult::new(
                    cancelled,
                    format!("{{\"task_id\":\"{task_id}\",\"cancelled\":{cancelled}}}"),
                ))
            }
            TOOL_SUBAGENT_MESSAGE => {
                let sender: String = extract_json_string(args, JSON_KEY_FROM)
                    .filter(|s: &String| !s.trim().is_empty())
                    .unwrap_or_else(|| SWARM_COORDINATOR_NAME.to_string());
                let target: String = extract_json_string(args, JSON_KEY_TO).unwrap_or_default();
                let text: String = extract_json_string(args, JSON_KEY_TEXT).unwrap_or_default();
                if text.trim().is_empty() {
                    return Some(PluginToolCallResult::new(
                        false,
                        ERR_EMPTY_BOARD_TEXT.to_string(),
                    ));
                }
                let body: String = if target.trim().is_empty() {
                    text
                } else {
                    format!("@{} {}", target.trim().trim_start_matches('@'), text)
                };
                let Self { session, .. } = self;
                match session.post_message(&sender, body, SWARM_PLUGIN_DEFAULT_TS) {
                    Ok(msg) => {
                        let payload: String = to_string(&msg).unwrap_or_default();
                        Some(PluginToolCallResult::new(true, payload))
                    }
                    Err(err_msg) => Some(PluginToolCallResult::new(false, err_msg)),
                }
            }
            TOOL_SUBAGENT_BOARD_READ => {
                let since_seq: u64 = extract_json_u64(args, JSON_KEY_SINCE_SEQ, 0);
                let limit: usize =
                    extract_json_u64(args, JSON_KEY_LIMIT, DEFAULT_BOARD_READ_LIMIT as u64)
                        as usize;
                let msgs: Vec<SwarmBoardMessage> = self
                    .get_session()
                    .get_board()
                    .iter()
                    .filter(|msg: &&SwarmBoardMessage| msg.get_id() > since_seq)
                    .take(limit.max(1))
                    .cloned()
                    .collect();
                let payload: String = to_string(&msgs).unwrap_or_default();
                Some(PluginToolCallResult::new(true, payload))
            }
            _ => None,
        }
    }
}
