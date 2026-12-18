use super::*;

/// Hysteresis state machine helpers for [`ChromeScrollAutoHideTracker`].
impl ChromeScrollAutoHideTracker {
    /// Clears accumulated scroll deltas and suppresses `ticks` subsequent downward coasting events after a reveal.
    ///
    /// # Arguments
    ///
    /// - `u8` - Number of residual downward inertia samples to absorb.
    pub fn reset_with_suppression(&mut self, ticks: u8) {
        let _: &mut Self = self
            .set_has_sample(false)
            .set_last_scroll_y(0.0)
            .set_accum_delta_y(0.0)
            .set_suppress_hide_ticks(ticks);
    }

    /// Processes a vertical scroll sample and returns `Some(next_hidden)` when topbar and composer chrome visibility should change.
    ///
    /// # Arguments
    ///
    /// - `f32` - Latest vertical scroll offset in logical pixels.
    /// - `f32` - Signed vertical scroll event delta in logical pixels (positive = scrolling down).
    /// - `bool` - Current chrome hidden state.
    /// - `bool` - Whether `auto_hide_chrome_on_scroll` preference is enabled.
    /// - `bool` - Whether active interaction forces chrome to stay visible (keyboard, focus, streaming, recording, vision, non-chat view).
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Desired next `chrome_hidden` state, or `None` when unchanged.
    #[must_use]
    pub fn on_scroll(
        &mut self,
        scroll_y: f32,
        event_dy: f32,
        currently_hidden: bool,
        enabled: bool,
        force_visible: bool,
    ) -> Option<bool> {
        if !enabled || force_visible {
            let _: &mut Self = self.set_accum_delta_y(0.0).set_suppress_hide_ticks(0);
            return if currently_hidden { Some(false) } else { None };
        }
        let clamped_y: f32 = if scroll_y.is_finite() {
            scroll_y.max(0.0)
        } else {
            0.0
        };
        let clean_event_dy: f32 = if event_dy.is_finite() { event_dy } else { 0.0 };
        let dy: f32 = if !self.get_has_sample() {
            let _: &mut Self = self
                .set_has_sample(true)
                .set_last_scroll_y(clamped_y)
                .set_accum_delta_y(0.0);
            if clean_event_dy.abs() > 0.5 && (clamped_y > 0.5 || clean_event_dy < 0.0) {
                clean_event_dy
            } else {
                0.0
            }
        } else {
            let prev_y: f32 = self.get_last_scroll_y();
            let _: &mut Self = self.set_last_scroll_y(clamped_y);
            let raw_dy: f32 = clamped_y - prev_y;
            if raw_dy.abs() > 0.5 {
                raw_dy
            } else if clean_event_dy.abs() > 0.5 {
                clean_event_dy
            } else {
                0.0
            }
        };
        if clamped_y <= CHROME_AUTO_HIDE_TOP_REVEAL_Y {
            let _: &mut Self = self.set_accum_delta_y(0.0).set_suppress_hide_ticks(0);
            return if currently_hidden { Some(false) } else { None };
        }
        if dy.abs() <= 0.5 {
            return None;
        }
        let suppress: u8 = self.get_suppress_hide_ticks();
        if dy > 0.0 && suppress > 0 {
            let _: &mut Self = self
                .set_suppress_hide_ticks(suppress - 1)
                .set_accum_delta_y(0.0);
            return None;
        }
        if dy < 0.0 && suppress > 0 {
            let _: &mut Self = self.set_suppress_hide_ticks(0);
        }
        let prev_acc: f32 = self.get_accum_delta_y();
        let next_acc: f32 = if (prev_acc > 0.0 && dy < 0.0) || (prev_acc < 0.0 && dy > 0.0) {
            dy
        } else {
            prev_acc + dy
        };
        let _: &mut Self = self.set_accum_delta_y(next_acc);
        if !currently_hidden
            && clamped_y > CHROME_AUTO_HIDE_MIN_SCROLL_Y
            && next_acc >= CHROME_AUTO_HIDE_DOWN_THRESHOLD
        {
            let _: &mut Self = self.set_accum_delta_y(0.0);
            return Some(true);
        }
        if currently_hidden && next_acc <= -CHROME_AUTO_HIDE_UP_THRESHOLD {
            let _: &mut Self = self.set_accum_delta_y(0.0);
            return Some(false);
        }
        None
    }
}

/// Non-blocking channel drainage helpers for [`ActiveThreadRun`].
#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`ActiveThreadRun`].
impl ActiveThreadRun {
    /// Non-blockingly drains any pending `ClientControlAction` requests from this thread's worker channel.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<PendingClientControlRequest>` - Output queue receiving drained client-control requests.
    pub(crate) fn drain_client_control_requests(
        &mut self,
        out: &mut Vec<PendingClientControlRequest>,
    ) {
        let Self {
            client_control_rx, ..
        } = self;
        let mut disconnected: bool = false;
        if let Some(rx) = client_control_rx.as_ref() {
            loop {
                match rx.try_recv() {
                    Ok(req) => out.push(req),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        if disconnected {
            *client_control_rx = None;
        }
    }
}

/// Behavioral methods and runtime orchestration for [`AgentClientState`].
impl AgentClientState {
    /// Initializes clean reactive client state rooted at `workspace_root` with strictly zero built-in skills or prompts.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Active workspace root directory.
    /// - `Option<PathBuf>` - Optional user home directory for Tier 0 progressive discovery.
    /// - `DevicePlatform` - Active host device platform.
    /// - `PermissionMode` - Initial execution permission mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized reactive agent client state.
    #[must_use]
    pub fn initialize(
        workspace_root: PathBuf,
        user_home: Option<PathBuf>,
        platform: DevicePlatform,
        mode: PermissionMode,
    ) -> Self {
        Self::initialize_internal(workspace_root, user_home, platform, mode, false)
    }

    /// Initializes reactive client state while deferring non-critical startup scans (git statuses, progressive rules scan, analytics aggregation) until `run_deferred_post_frame1_init()` runs after Frame 1.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Active workspace root directory.
    /// - `Option<PathBuf>` - Optional user home directory for Tier 0 progressive discovery.
    /// - `DevicePlatform` - Active host device platform.
    /// - `PermissionMode` - Initial execution permission mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Fast-boot initialized reactive agent client state.
    #[must_use]
    pub fn initialize_deferred(
        workspace_root: PathBuf,
        user_home: Option<PathBuf>,
        platform: DevicePlatform,
        mode: PermissionMode,
    ) -> Self {
        Self::initialize_internal(workspace_root, user_home, platform, mode, true)
    }

    /// Internal constructor shared by eager and deferred post-Frame-1 startup paths.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Active workspace root directory.
    /// - `Option<PathBuf>` - Optional user home directory for Tier 0 progressive discovery.
    /// - `DevicePlatform` - Active host device platform.
    /// - `PermissionMode` - Initial execution permission mode.
    /// - `bool` - When `true`, defers git status, progressive rules scan, and analytics aggregation until post-Frame-1.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized reactive agent client state.
    #[must_use]
    fn initialize_internal(
        workspace_root: PathBuf,
        user_home: Option<PathBuf>,
        platform: DevicePlatform,
        mode: PermissionMode,
        defer_startup_scans: bool,
    ) -> Self {
        let (
            client_config_path,
            preferences_path,
            plugins_config_path,
            plugins_dir,
            voice_config_path,
            voice_models_dir,
            model_config_path,
            schedule_config_path,
        ): (
            PathBuf,
            PathBuf,
            PathBuf,
            PathBuf,
            PathBuf,
            PathBuf,
            PathBuf,
            PathBuf,
        ) = if let Some(ref home_dir) = user_home {
            let base_dir: PathBuf = home_dir.join(AGENT_CONFIG_DIR_NAME);
            (
                base_dir.join(CLIENT_CONFIG_FILE_NAME),
                base_dir.join(PREFERENCES_FILE_NAME),
                base_dir.join(PLUGINS_CONFIG_FILE_NAME),
                base_dir.join(PLUGINS_DIR_NAME),
                base_dir.join(VOICE_CONFIG_FILE_NAME),
                base_dir
                    .join(VOICE_MODELS_PARENT_DIR)
                    .join(VOICE_MODELS_SUBDIR_NAME),
                base_dir.join(MODEL_CONFIG_FILE_NAME),
                base_dir.join(SCHEDULE_FILE_NAME),
            )
        } else {
            let session_dir: PathBuf = workspace_root.join(HEADLESS_SESSION_CONFIG_DIR);
            (
                session_dir.join(CLIENT_CONFIG_FILE_NAME),
                session_dir.join(PREFERENCES_FILE_NAME),
                session_dir.join(PLUGINS_CONFIG_FILE_NAME),
                session_dir.join(PLUGINS_DIR_NAME),
                session_dir.join(VOICE_CONFIG_FILE_NAME),
                session_dir
                    .join(VOICE_MODELS_PARENT_DIR)
                    .join(VOICE_MODELS_SUBDIR_NAME),
                session_dir.join(MODEL_CONFIG_FILE_NAME),
                session_dir.join(SCHEDULE_FILE_NAME),
            )
        };
        let (
            initial_bundle,
            _initial_vault,
            config_loaded_from_disk,
            config_persist_blocked,
            config_load_warning,
        ): (
            ClientConfigBundle,
            SecretVaultStore,
            bool,
            bool,
            Option<String>,
        ) = {
            #[cfg(target_arch = "wasm32")]
            {
                let (b, v): (ClientConfigBundle, SecretVaultStore) = if user_home.is_some() {
                    web_load_client_config_bundle()
                } else {
                    AgentConfigStore::load_bundle(&client_config_path)
                };
                (b, v, user_home.is_some(), false, None)
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                match AgentConfigStore::try_load_bundle_strict(&client_config_path) {
                    Ok(Some(_)) => {
                        let (b, v): (ClientConfigBundle, SecretVaultStore) =
                            AgentConfigStore::load_bundle(&client_config_path);
                        (b, v, true, false, None)
                    }
                    Ok(None) => {
                        let (b, v): (ClientConfigBundle, SecretVaultStore) =
                            AgentConfigStore::load_bundle(&client_config_path);
                        let migrated: bool = client_config_path.is_file();
                        (b, v, migrated, false, None)
                    }
                    Err(err_msg) => (
                        ClientConfigBundle::default(),
                        SecretVaultStore::default(),
                        false,
                        true,
                        Some(format!(
                            "Kept unreadable config.json untouched (quarantined copy saved): {err_msg}"
                        )),
                    ),
                }
            }
        };
        let secrets_vault_path: PathBuf =
            AgentConfigStore::resolve_secrets_vault_path(&client_config_path, &initial_bundle);
        let initial_voice_config: VoiceConfig = initial_bundle.get_voice().sanitized();
        let voice_engine: VoiceEngineHandle =
            VoiceEngineHandle::new(initial_voice_config.clone(), voice_models_dir);
        let initial_voice_status: VoiceEngineStatus = if defer_startup_scans {
            VoiceEngineStatus::new(
                false,
                false,
                initial_voice_config.get_active_tts_model_id().clone(),
                initial_voice_config.get_active_stt_model_id().clone(),
                Vec::new(),
                Vec::new(),
                None,
            )
        } else {
            voice_engine.status()
        };
        let initial_prefs: UserPreferences = initial_bundle.get_preferences().sanitized();
        let initial_scheme: DesignScheme =
            resolve_design_scheme_by_name(initial_prefs.get_design_scheme());
        let initial_pref: ThemeModePreference = if initial_prefs.is_dark_mode() {
            ThemeModePreference::Dark
        } else if initial_prefs.is_light_mode() {
            ThemeModePreference::Light
        } else {
            ThemeModePreference::System
        };
        let initial_sys_dark: bool = if Context::has() {
            Context::current().get_system_prefers_dark().get_untracked()
        } else {
            false
        };
        let theme: UiThemeState =
            UiThemeState::new_with_preference(initial_scheme, initial_pref, initial_sys_dark);
        let initial_git_statuses: BTreeMap<String, VscodeGitStatus> = if defer_startup_scans {
            BTreeMap::new()
        } else {
            Self::read_workspace_git_statuses(&workspace_root)
        };
        let has_user_home: bool = user_home.is_some();
        let initial_bundle_mode: PermissionMode = initial_bundle.get_permission_mode();
        let effective_boot_mode: PermissionMode = if has_user_home && config_loaded_from_disk {
            initial_bundle_mode
        } else {
            mode
        };
        let analytics_path: PathBuf = if let Some(ref home_dir) = user_home {
            home_dir
                .join(AGENT_CONFIG_DIR_NAME)
                .join(ANALYTICS_FILE_NAME)
        } else {
            workspace_root
                .join(HEADLESS_SESSION_CONFIG_DIR)
                .join(ANALYTICS_FILE_NAME)
        };
        let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
            workspace_root.clone(),
            user_home,
            platform,
            effective_boot_mode,
        );
        let tool_executor: SharedToolExecutor =
            RuntimeExternalToolExecutor::create_shared(engine.clone());
        let subagent_scheduler: AsyncSubAgentScheduler =
            AsyncSubAgentScheduler::with_store(initial_bundle.get_subagents().sanitized());
        let analytics_store: AnalyticsStore = AnalyticsStore::open(analytics_path);
        let a2a_registry: A2aPeerRegistry = A2aServerHandle::registry_for_engine(&engine);
        let initial_a2a_peers: Vec<A2aPeerProfile> = a2a_registry.list_peers();
        let initial_a2a_srv: A2aServerConfig = a2a_registry.server_config();
        let initial_a2a_bind: String = if initial_a2a_srv.get_bind_addr().trim().is_empty() {
            A2A_DEFAULT_BIND_ADDR.to_string()
        } else {
            initial_a2a_srv.get_bind_addr().clone()
        };
        let initial_a2a_token: String = initial_a2a_srv.get_auth_token().clone();
        let initial_analytics_gran: AnalyticsGranularity = AnalyticsGranularity::Day;
        let initial_analytics_snap: AnalyticsDashboardSnapshot = if defer_startup_scans {
            AnalyticsDashboardSnapshot::default()
        } else {
            analytics_store.aggregate(initial_analytics_gran, current_epoch_secs(), None)
        };
        let initial_analytics_models: Vec<String> = initial_analytics_snap
            .get_models()
            .iter()
            .map(|row: &AnalyticsModelBreakdown| row.get_model_id().clone())
            .collect();
        let mut registry: PluginRegistry = PluginRegistry::create(
            workspace_root,
            effective_boot_mode,
            plugins_config_path,
            plugins_dir,
            tool_executor,
        );
        FirstPartyPlugins::register_all_with_voice(
            &mut registry,
            subagent_scheduler.clone(),
            analytics_store.clone(),
            voice_engine.clone(),
        );
        registry.apply_persisted_config(initial_bundle.get_plugins());
        if !defer_startup_scans {
            let _: usize = engine.sync_registry_skill_packs(&registry);
        }
        let initial_plugin_snapshots: Vec<PluginStatusSnapshot> = registry.snapshots();
        let plugin_registry: SharedPluginRegistry = Arc::new(RwLock::new(registry));
        let initial_boot_workspace: PathBuf = engine.workspace_root();
        let initial_ws_path_str: String = initial_boot_workspace.to_string_lossy().into_owned();
        let initial_recent_ws: Vec<String> =
            load_recent_workspaces(&client_config_path, &initial_ws_path_str);
        let initial_tree: FileTreeNode = if defer_startup_scans {
            FileTreeNode::default()
        } else {
            match engine.dispatch_rpc(AgentRpcRequest::ListDirectory {
                path: String::new(),
                max_depth: DEFAULT_TREE_MAX_DEPTH,
            }) {
                AgentRpcResponse::DirectoryTree(tree) => tree,
                _ => FileTreeNode::default(),
            }
        };
        let initial_expanded: BTreeSet<String> = collect_default_expanded_dirs(&initial_tree);
        let initial_progressive: ProgressiveContextState = if defer_startup_scans {
            ProgressiveContextState::new_clean()
        } else {
            match engine.dispatch_rpc(AgentRpcRequest::ScanProgressiveRules {
                workspace_root: None,
            }) {
                AgentRpcResponse::ProgressiveState(state) => state,
                _ => ProgressiveContextState::new_clean(),
            }
        };
        let initial_swarm: SwarmSession = match engine.dispatch_rpc(AgentRpcRequest::SwarmStatus) {
            AgentRpcResponse::SwarmState(session) => session,
            _ => SwarmSession::new_idle(DEFAULT_SWARM_MODEL.to_string()),
        };
        let initial_kanban: Vec<EuvKanbanColumn> = build_swarm_kanban_columns(&initial_swarm);
        let initial_policy: PermissionPolicy = PermissionPolicy::with_mode(effective_boot_mode);
        let initial_peer_bind: String = initial_bundle.get_peer().get_host_bind_addr().clone();
        let initial_peer_endpoint: String = initial_bundle.get_peer().get_remote_endpoint().clone();
        let initial_peer_token: String = if initial_bundle
            .get_peer()
            .get_pairing_token_ref()
            .trim()
            .is_empty()
        {
            DEFAULT_PAIRING_TOKEN.to_string()
        } else {
            initial_bundle.get_peer().get_pairing_token_ref().clone()
        };
        let initial_peer: PeerConnectionConfig = PeerConnectionConfig::new(
            initial_peer_endpoint.clone(),
            initial_peer_token.clone(),
            false,
            None,
        );
        let initial_model_store: ModelConfigStore = initial_bundle.get_models().clone();
        let initial_active_model_label: String = initial_model_store
            .active_profile()
            .map(|p: &ModelProviderProfile| p.get_model_id().clone())
            .unwrap_or_else(|| MODEL_UNCONFIGURED_LABEL.to_string());
        let init_form_id: String = String::new();
        let init_form_name: String = String::new();
        let init_form_wire: usize = 0;
        let init_form_url: String = String::new();
        let init_form_key: String = String::new();
        let init_form_model: String = String::new();
        let init_form_ctx_win: String = String::new();
        let init_form_max_tok: String = String::new();
        let init_form_temp: String = String::new();
        let init_form_effort: usize = 0;
        let init_discovered: Vec<String> = Vec::new();
        let headless_isolated: bool = !has_user_home;
        let threads_store_path: PathBuf = resolve_threads_store_path(&client_config_path);
        let paired_pcs_path: PathBuf = resolve_paired_pcs_store_path(&client_config_path);
        let cold_start_recovery_path: PathBuf =
            resolve_cold_start_recovery_path(&client_config_path);
        let initial_recovery_bundle: ColdStartRecoveryBundle = if headless_isolated {
            ColdStartRecoveryBundle::default()
        } else {
            #[cfg(target_arch = "wasm32")]
            {
                web_load_cold_start_recovery()
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                ColdStartRecoveryBundle::load_and_mark_interrupted(&cold_start_recovery_path)
            }
        };
        let initial_interrupted_tasks: Vec<InFlightTaskCheckpoint> =
            initial_recovery_bundle.interrupted_tasks();
        let initial_recovered_terminals: Vec<TerminalSessionCheckpoint> = initial_recovery_bundle
            .get_terminal_sessions()
            .iter()
            .filter(|s: &&TerminalSessionCheckpoint| {
                s.get_was_running_at_exit() || !s.get_command_history().is_empty()
            })
            .cloned()
            .collect();
        let initial_terminal_cmd_seed: String = initial_recovered_terminals
            .first()
            .and_then(|s: &TerminalSessionCheckpoint| {
                s.last_running_command()
                    .map(|c: &str| c.to_string())
                    .or_else(|| s.get_command_history().last().cloned())
            })
            .unwrap_or_default();
        let initial_paired_pcs: Vec<PairedPcProfile> = if headless_isolated {
            Vec::new()
        } else {
            #[cfg(target_arch = "wasm32")]
            {
                web_load_paired_pcs().get_peers().clone()
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                QrCodeMatrix::load_paired_pcs(&paired_pcs_path)
                    .get_peers()
                    .clone()
            }
        };
        let (restored_bundle, threads_persist_blocked, threads_load_warning): (
            Option<PersistedThreadsBundle>,
            bool,
            Option<String>,
        ) = if headless_isolated {
            (None, false, None)
        } else {
            match try_load_threads_bundle(&threads_store_path) {
                Ok(bundle_opt) => (bundle_opt, false, None),
                Err(err_msg) => (
                    None,
                    true,
                    Some(format!(
                        "Kept unreadable threads.json untouched (quarantined copy saved): {err_msg}"
                    )),
                ),
            }
        };
        let (
            initial_threads,
            initial_active_thread_id,
            initial_thread_run_states,
            initial_next_thread_seq,
            initial_next_msg_seq,
            initial_chat_messages,
            initial_dynamic_blocks,
            initial_message_blocks,
            initial_message_reasonings,
            initial_message_timelines,
            initial_call_records,
            initial_task_charter,
            initial_coord_metrics,
            initial_queued_prompts,
            initial_active_thread_target,
        ): RestoredThreadsBootState = if let Some(bundle) = restored_bundle {
            let threads_list: Vec<AgentConversationThread> = bundle.get_threads().clone();
            let active_id: String = if threads_list
                .iter()
                .any(|t: &AgentConversationThread| t.get_id() == bundle.get_active_thread_id())
            {
                bundle.get_active_thread_id().clone()
            } else {
                threads_list
                    .first()
                    .map(|t: &AgentConversationThread| t.get_id().clone())
                    .unwrap_or_else(|| format!("{DEFAULT_THREAD_ID_PREFIX}1"))
            };
            let mut max_thread_num: u64 = threads_list.len() as u64;
            let mut max_msg_num: u64 = 0;
            let mut run_map: BTreeMap<String, ThreadSidebarRuntime> = BTreeMap::new();
            for item in threads_list.iter() {
                if let Some(suffix) = item.get_id().strip_prefix(DEFAULT_THREAD_ID_PREFIX)
                    && let Ok(parsed_num) = suffix.parse::<u64>()
                {
                    max_thread_num = max_thread_num.max(parsed_num);
                }
                for msg in item.get_messages().iter() {
                    if let Some(suffix) = msg.get_id().strip_prefix(TURN_MSG_ID_PREFIX)
                        && let Ok(parsed_msg) = suffix.parse::<u64>()
                    {
                        max_msg_num = max_msg_num.max(parsed_msg);
                    }
                }
                let _: Option<ThreadSidebarRuntime> = run_map.insert(
                    item.get_id().clone(),
                    ThreadSidebarRuntime::new(
                        item.get_last_run_status(),
                        item.get_last_run_duration_secs(),
                        0,
                        String::new(),
                    ),
                );
            }
            let active_entry: Option<&AgentConversationThread> = threads_list
                .iter()
                .find(|t: &&AgentConversationThread| t.get_id().as_str() == active_id.as_str());
            let (
                msgs,
                dyn_blocks,
                msg_blocks,
                msg_reasonings,
                msg_timelines,
                call_recs,
                charter,
                metrics,
                queued,
                active_target,
            ): RestoredActiveThreadFields = if let Some(entry) = active_entry {
                (
                    entry.get_messages().clone(),
                    entry.get_dynamic_blocks().clone(),
                    entry.get_message_blocks().clone(),
                    entry.get_message_reasonings().clone(),
                    entry.get_message_timelines().clone(),
                    entry.get_call_records().clone(),
                    entry.get_task_charter().clone(),
                    entry.get_coordination_metrics().clone(),
                    entry.get_queued_prompts().clone(),
                    entry.get_execution_target().clone(),
                )
            } else {
                (
                    Vec::new(),
                    Vec::new(),
                    BTreeMap::new(),
                    BTreeMap::new(),
                    BTreeMap::new(),
                    Vec::new(),
                    TaskCharter::default(),
                    CoordinationMetrics::default(),
                    Vec::new(),
                    ThreadExecutionTarget::Local,
                )
            };
            (
                threads_list,
                active_id,
                run_map,
                max_thread_num.saturating_add(1),
                max_msg_num.saturating_add(1),
                msgs,
                dyn_blocks,
                msg_blocks,
                msg_reasonings,
                msg_timelines,
                call_recs,
                charter,
                metrics,
                queued,
                active_target,
            )
        } else {
            let now_ts: String = AgentRuntimeEngine::current_timestamp();
            let first_thread_id: String = format!("{DEFAULT_THREAD_ID_PREFIX}1");
            let mut first_thread: AgentConversationThread = AgentConversationThread::new(
                first_thread_id.clone(),
                DEFAULT_THREAD_TITLE.to_string(),
                now_ts.clone(),
                Vec::new(),
                Vec::new(),
            );
            let _: &mut AgentConversationThread = first_thread.set_created_at(now_ts);
            let mut run_map: BTreeMap<String, ThreadSidebarRuntime> = BTreeMap::new();
            let _: Option<ThreadSidebarRuntime> =
                run_map.insert(first_thread_id.clone(), ThreadSidebarRuntime::default());
            (
                vec![first_thread],
                first_thread_id,
                run_map,
                2,
                1,
                Vec::new(),
                Vec::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                Vec::new(),
                TaskCharter::default(),
                CoordinationMetrics::default(),
                Vec::new(),
                ThreadExecutionTarget::Local,
            )
        };
        let (initial_chat_execution_mode, initial_composer_draft): (ChatExecutionMode, String) =
            initial_threads
                .iter()
                .find(|t: &&AgentConversationThread| {
                    t.get_id().as_str() == initial_active_thread_id.as_str()
                })
                .map(|t: &AgentConversationThread| {
                    (
                        t.get_chat_execution_mode().clone(),
                        t.get_composer_draft().clone(),
                    )
                })
                .unwrap_or((ChatExecutionMode::Standard, String::new()));
        let initial_schedules: Vec<ScheduledAgentTask> = initial_bundle.get_schedules().clone();
        let init_sched_seq: u64 = (initial_schedules.len() as u64).saturating_add(1);
        let schedule_engine: LongRunningScheduleEngine = LongRunningScheduleEngine::default();
        schedule_engine.sync_tasks(initial_schedules.clone());
        let voice_call_controller: VoiceCallController =
            VoiceCallController::new(voice_engine.clone());
        let initial_voice_call_snapshot: VoiceCallSnapshot = voice_call_controller.snapshot();
        let initial_user_home: Option<PathBuf> = engine.user_home();
        let initial_survives_uninstall: bool =
            is_persistent_home_uninstall_proof(initial_user_home.as_deref(), platform);
        let initial_storage_note: String = if initial_survives_uninstall {
            PERSISTENT_STORAGE_NOTE_SURVIVES.to_string()
        } else {
            PERSISTENT_STORAGE_NOTE_SANDBOX.to_string()
        };
        let initial_data_dir_display: String = client_config_path
            .parent()
            .filter(|p: &&Path| !p.as_os_str().is_empty())
            .unwrap_or(client_config_path.as_path())
            .to_string_lossy()
            .into_owned();
        let initial_cfg_display: String = client_config_path.to_string_lossy().into_owned();
        let initial_vault_display: String = secrets_vault_path.to_string_lossy().into_owned();
        let persistent_paths: SharedPersistentStoragePaths =
            Rc::new(RefCell::new(PersistentStoragePaths {
                user_home: initial_user_home,
                platform,
                client_config_path,
                secrets_vault_path,
                model_config_path,
                threads_store_path,
                paired_pcs_path,
                schedule_config_path,
                preferences_path,
                voice_config_path,
                cold_start_recovery_path,
                headless_isolated,
                custom_model_config_path_override: false,
                config_persist_blocked,
                threads_persist_blocked,
            }));
        let initial_active_thread_title: String = initial_threads
            .iter()
            .find(|t: &&AgentConversationThread| {
                t.get_id().as_str() == initial_active_thread_id.as_str()
            })
            .map(|t: &AgentConversationThread| t.get_title().clone())
            .unwrap_or_else(|| DEFAULT_THREAD_TITLE.to_string());
        #[cfg(not(target_arch = "wasm32"))]
        let (remote_mirror_tx, remote_mirror_rx_raw): RemoteMirrorChannel = channel();
        let client: Self = Self {
            theme,
            settings_modal_open: Signal::new(false),
            settings_active_tab: Signal::new(0),
            persistent_paths,
            model_store: Signal::new(initial_model_store),
            model_form_id: Signal::new(init_form_id),
            model_form_name: Signal::new(init_form_name),
            model_form_wire_idx: Signal::new(init_form_wire),
            model_form_base_url: Signal::new(init_form_url),
            model_form_api_key: Signal::new(init_form_key),
            model_form_model_id: Signal::new(init_form_model),
            model_form_context_window: Signal::new(init_form_ctx_win),
            model_form_max_tokens: Signal::new(init_form_max_tok),
            model_form_temperature: Signal::new(init_form_temp),
            model_form_effort_idx: Signal::new(init_form_effort),
            model_form_open: Signal::new(false),
            model_discovered_list: Signal::new(init_discovered),
            model_status_notice: Signal::new(String::new()),
            #[cfg(not(target_arch = "wasm32"))]
            pending_llm_rx: Rc::new(RefCell::new(None)),
            #[cfg(not(target_arch = "wasm32"))]
            llm_cancel_flag: Rc::new(RefCell::new(None)),
            #[cfg(not(target_arch = "wasm32"))]
            active_thread_runs: Rc::new(RefCell::new(BTreeMap::new())),
            #[cfg(target_arch = "wasm32")]
            web_active_thread_runs: Rc::new(RefCell::new(BTreeMap::new())),
            pending_tool_resumes: Rc::new(RefCell::new(BTreeMap::new())),
            thread_run_states: Signal::new(initial_thread_run_states),
            left_pane_open: Signal::new(initial_prefs.get_default_left_pane_open()),
            right_pane_open: Signal::new(initial_prefs.get_default_right_pane_open()),
            tablet_history_drawer_open: Signal::new(false),
            mobile_files_drawer_open: Signal::new(false),
            composer_plus_menu_open: Signal::new(false),
            code_modal_open: Signal::new(false),
            overlay_stack: Signal::new(Vec::new()),
            center_view: Signal::new(WorkspaceCenterView::Chat),
            code_stage_mode: Signal::new(CodeStageMode::Preview),
            mobile_pane: Signal::new(MobileWorkspacePane::Chat),
            mobile_nav_key: Signal::new(MOBILE_TAB_CHAT.to_string()),
            threads: Signal::new(initial_threads),
            active_thread_id: Signal::new(initial_active_thread_id),
            active_thread_title: Signal::new(initial_active_thread_title),
            history_multi_select: Signal::new(false),
            history_selected_ids: Signal::new(BTreeSet::new()),
            next_thread_seq: Rc::new(Cell::new(initial_next_thread_seq)),
            reduced_motion: Signal::new(initial_prefs.get_reduced_motion()),
            engine,
            bridge_host: Rc::new(RefCell::new(None)),
            execution_target: Signal::new(ExecutionTarget::Local),
            host_bind_input: Signal::new(initial_peer_bind),
            host_bridge_url: Signal::new(STATUS_BRIDGE_STOPPED.to_string()),
            peer_token_input: Signal::new(initial_peer_token),
            peer_endpoint_input: Signal::new(initial_peer_endpoint),
            peer_connection: Signal::new(initial_peer),
            last_peer_event_seq: Signal::new(0),
            paired_pcs: Signal::new(initial_paired_pcs),
            remote_peer_health: Signal::new(BTreeMap::new()),
            #[cfg(not(target_arch = "wasm32"))]
            remote_mirror_tx,
            #[cfg(not(target_arch = "wasm32"))]
            remote_mirror_rx: Rc::new(RefCell::new(remote_mirror_rx_raw)),
            #[cfg(not(target_arch = "wasm32"))]
            remote_events_poll_rx: Rc::new(RefCell::new(None)),
            #[cfg(not(target_arch = "wasm32"))]
            pending_computer_use_rx: Rc::new(RefCell::new(None)),
            active_thread_target: Signal::new(initial_active_thread_target),
            local_pair_qr_uri: Signal::new(String::new()),
            local_pair_qr_matrix: Signal::new(None),
            qr_generator_mode: Signal::new(QR_GEN_MODE_CONTROL),
            shared_config_export: Arc::new(RwLock::new(FullConfigTransferEnvelope::default())),
            new_chat_target_picker_open: Signal::new(false),
            android_qr_scanner_cb: Rc::new(RefCell::new(None)),
            pc_bridge_model_profile: Arc::new(RwLock::new(None)),
            permission_policy: Signal::new(initial_policy),
            active_harness: Signal::new(AgentHarnessKind::Native),
            active_model: Signal::new(initial_active_model_label),
            chat_messages: Signal::new(initial_chat_messages),
            dynamic_blocks: Signal::new(initial_dynamic_blocks),
            message_blocks: Signal::new(initial_message_blocks),
            message_reasonings: Signal::new(initial_message_reasonings),
            message_timelines: Signal::new(initial_message_timelines),
            thread_call_records: Signal::new(initial_call_records),
            task_charter: Signal::new(initial_task_charter),
            coordination_metrics: Signal::new(initial_coord_metrics),
            coordination_blackboard: CoordinationBlackboard::default(),
            blackboard_snapshot: Signal::new(CoordinationBlackboardSnapshot::default()),
            chat_inspector_tab: Signal::new(None),
            chat_trace_filter: Signal::new(ChatTraceFilter::All),
            expanded_call_ids: Signal::new(BTreeSet::new()),
            expanded_call_group_ids: Signal::new(BTreeSet::new()),
            selected_topology_node_id: Signal::new(None),
            next_call_seq: Rc::new(Cell::new(1)),
            streaming_msg_content: Signal::new(String::new()),
            streaming_reasoning_content: Signal::new(String::new()),
            streaming_call_records: Signal::new(Vec::new()),
            streaming_dynamic_blocks: Signal::new(Vec::new()),
            streaming_timeline: Signal::new(Vec::new()),
            dynamic_webview_open: Signal::new(false),
            dynamic_webview_url: Signal::new(String::new()),
            dynamic_webview_title: Signal::new(DEFAULT_SHELL_WEBVIEW_TITLE.to_string()),
            pending_attachments: Signal::new(Vec::new()),
            #[cfg(not(target_arch = "wasm32"))]
            pending_dynamic_fetches: Rc::new(RefCell::new(Vec::new())),
            streaming_msg_author: Signal::new(CHAT_AUTHOR_CLIENT.to_string()),
            composer_draft: Signal::new(initial_composer_draft),
            composer_streaming: Signal::new(false),
            queued_user_prompts: Signal::new(initial_queued_prompts),
            active_llm_generation: Rc::new(Cell::new(0)),
            turn_metrics_baselines: Rc::new(RefCell::new(BTreeMap::new())),
            composer_telemetry: Signal::new(String::new()),
            session_total_tokens: Rc::new(Cell::new(0)),
            last_turn_elapsed_ms: Rc::new(Cell::new(0)),
            last_context_tokens: Rc::new(Cell::new(0)),
            selected_model_idx: Signal::new(0),
            status_banner: Signal::new(STATUS_READY.to_string()),
            export_notice: Signal::new(String::new()),
            workspace_tree: Signal::new(initial_tree),
            workspace_path: Signal::new(initial_ws_path_str),
            android_folder_picker_cb: Rc::new(RefCell::new(None)),
            recent_workspaces: Signal::new(initial_recent_ws),
            git_statuses: Signal::new(initial_git_statuses),
            tree_filter_query: Signal::new(String::new()),
            expanded_dirs: Signal::new(initial_expanded),
            selected_file_path: Signal::new(None),
            file_preview: Signal::new(None),
            latest_diff: Signal::new(None),
            terminal_cmd_input: Signal::new(initial_terminal_cmd_seed),
            log_entries: Signal::new(Vec::new()),
            next_log_id: Rc::new(Cell::new(1)),
            progressive_state: Signal::new(initial_progressive),
            selected_skill_id: Signal::new(String::new()),
            swarm_session: Signal::new(initial_swarm),
            chat_execution_mode: Signal::new(initial_chat_execution_mode),
            swarm_board_snapshot: Signal::new(SwarmBoardSnapshot::default()),
            swarm_board_engine: SwarmBoardEngine::create(),
            swarm_kanban_columns: Signal::new(initial_kanban),
            swarm_name_input: Signal::new(String::new()),
            swarm_brief_input: Signal::new(String::new()),
            swarm_tasks_input: Signal::new(String::new()),
            swarm_post_input: Signal::new(String::new()),
            swarm_ws_mode_idx: Signal::new(0),
            next_msg_seq: Rc::new(Cell::new(initial_next_msg_seq)),
            scheduled_tasks: Signal::new(initial_schedules),
            schedule_form_name: Signal::new(String::new()),
            schedule_form_prompt: Signal::new(String::new()),
            schedule_form_interval_idx: Signal::new(1),
            next_schedule_seq: Rc::new(Cell::new(init_sched_seq)),
            plugin_registry,
            plugin_snapshots: Signal::new(initial_plugin_snapshots),
            active_plugin_view_id: Signal::new(VIEW_ID_CORE_CHAT.to_string()),
            active_locale: Signal::new({
                let init_loc: AppLocale = resolve_effective_locale(initial_prefs.get_ui_locale());
                set_current_ui_locale(init_loc);
                init_loc
            }),
            user_preferences: Signal::new(initial_prefs),
            command_palette_open: Signal::new(false),
            export_modal_open: Signal::new(false),
            attach_modal_open: Signal::new(false),
            #[cfg(any(target_os = "android", target_os = "ios"))]
            mobile_mic_wav_path: Rc::new(RefCell::new(None)),
            voice_tts_generation: Rc::new(Cell::new(0)),
            voice_stt_generation: Rc::new(Cell::new(0)),
            active_voice_downloads: Rc::new(RefCell::new(BTreeSet::new())),
            command_palette_query: Signal::new(String::new()),
            plugin_filter_tab: Signal::new(0),
            plugin_search_query: Signal::new(String::new()),
            plugin_import_path_input: Signal::new(String::new()),
            plugin_import_json_input: Signal::new(String::new()),
            plugin_status_notice: Signal::new(String::new()),
            plugin_view_outputs: Signal::new(BTreeMap::new()),
            voice_engine,
            voice_config: Signal::new(initial_voice_config),
            voice_status: Signal::new(initial_voice_status),
            voice_is_speaking: Signal::new(false),
            speaking_message_id: Signal::new(None),
            voice_is_recording: Signal::new(false),
            voice_busy: Signal::new(false),
            voice_downloading_model_id: Signal::new(None),
            voice_download_progress: Signal::new(String::new()),
            voice_notice: Signal::new(String::new()),
            voice_studio_notice: Signal::new(String::new()),
            #[cfg(not(target_arch = "wasm32"))]
            pending_voice_rxs: Rc::new(RefCell::new(Vec::new())),
            #[cfg(not(target_arch = "wasm32"))]
            voice_status_last_poll_ms: Rc::new(Cell::new(0)),
            subagent_scheduler,
            analytics_store,
            analytics_granularity: Signal::new(initial_analytics_gran),
            analytics_model_filter: Signal::new(None),
            analytics_available_models: Signal::new(initial_analytics_models),
            analytics_snapshot: Signal::new(initial_analytics_snap),
            schedule_engine,
            voice_call_open: Signal::new(false),
            voice_call_minimized: Signal::new(false),
            voice_call_speaker_enabled: Signal::new(
                VoiceEngineHandle::detect_active_audio_output_route().is_speaker(),
            ),
            voice_call_audio_route: Signal::new(
                VoiceEngineHandle::detect_active_audio_output_route(),
            ),
            voice_call_elapsed_secs: Signal::new(0),
            voice_call_controller,
            voice_call_snapshot: Signal::new(initial_voice_call_snapshot),
            voice_calls: Rc::new(RefCell::new(BTreeMap::new())),
            expanded_voice_call_thread_id: Signal::new(None),
            voice_call_sessions: Signal::new(Vec::new()),
            a2a_registry,
            a2a_server_host: Rc::new(RefCell::new(None)),
            a2a_peers: Signal::new(initial_a2a_peers),
            a2a_server_running: Signal::new(false),
            a2a_server_url: Signal::new(STATUS_BRIDGE_STOPPED.to_string()),
            a2a_bind_input: Signal::new(initial_a2a_bind),
            a2a_token_input: Signal::new(initial_a2a_token),
            a2a_peer_name_input: Signal::new(String::new()),
            a2a_peer_url_input: Signal::new(String::new()),
            a2a_peer_token_input: Signal::new(String::new()),
            a2a_send_msg_input: Signal::new(String::new()),
            a2a_status_notice: Signal::new(String::new()),
            persistent_home_path: Signal::new(initial_data_dir_display),
            client_config_display_path: Signal::new(initial_cfg_display),
            secrets_vault_display_path: Signal::new(initial_vault_display),
            persistent_storage_survives_uninstall: Signal::new(initial_survives_uninstall),
            persistent_storage_status_note: Signal::new(initial_storage_note),
            android_grant_storage_cb: Rc::new(RefCell::new(None)),
            camera_active: Signal::new(false),
            camera_facing: Signal::new(CameraFacing::Front),
            camera_facing_generation: Rc::new(Cell::new(0)),
            screen_share_active: Signal::new(false),
            live_camera_frame: Signal::new(None),
            live_screen_frame: Signal::new(None),
            vision_capture_busy: Signal::new(false),
            android_vision_capture_cb: Rc::new(RefCell::new(None)),
            #[cfg(not(target_arch = "wasm32"))]
            pending_vision_captures: Rc::new(RefCell::new(Vec::new())),
            #[cfg(not(target_arch = "wasm32"))]
            last_vision_refresh: Rc::new(Cell::new(None)),
            chrome_hidden: Signal::new(false),
            composer_focus_nonce: Signal::new(0),
            voice_call_mini_pill_pos: Signal::new(None),
            topology_fullscreen_open: Signal::new(false),
            chart_fullscreen_open: Signal::new(false),
            analytics_fullscreen_chart: Signal::new(None),
            cold_start_recovery_bundle: Signal::new(initial_recovery_bundle),
            recovered_interrupted_tasks: Signal::new(initial_interrupted_tasks),
            recovered_terminal_sessions: Signal::new(initial_recovered_terminals.clone()),
            chrome_scroll_tracker: Rc::new(Cell::new(ChromeScrollAutoHideTracker::default())),
            live_config_fingerprints: Rc::new(RefCell::new(BTreeMap::new())),
            #[cfg(not(target_arch = "wasm32"))]
            last_config_hot_reload: Rc::new(Cell::new(None)),
            orb_audio_rms: Signal::new(0.0),
            orb_audio_bands: Signal::new([0.0; 8]),
            orb_audio_source: Signal::new(OrbAudioSource::Silent),
            orb_frame_tick: Signal::new(0),
            orb_last_dt_secs: Rc::new(Cell::new(ORB_FRAME_DT_DEFAULT_SECS)),
            threads_persist_dirty: Rc::new(Cell::new(false)),
            #[cfg(not(target_arch = "wasm32"))]
            threads_last_persisted_at: Rc::new(Cell::new(None)),
            deferred_post_frame1_done: Rc::new(Cell::new(!defer_startup_scans)),
            #[cfg(not(target_arch = "wasm32"))]
            deferred_startup_rx: Rc::new(RefCell::new(None)),
            session_isolations: Rc::new(RefCell::new(BTreeMap::new())),
            subagent_task_threads: Rc::new(RefCell::new(BTreeMap::new())),
            default_boot_workspace: initial_boot_workspace,
            #[cfg(not(target_arch = "wasm32"))]
            workspace_tree_refresh_rx: Rc::new(RefCell::new(None)),
        };
        client.capture_active_session_isolation();
        client.sync_voice_engine_fallback_credentials();
        client.sync_pc_bridge_active_model();
        client.sync_shared_config_export();
        client.register_live_subagent_work_executor();
        client.refresh_live_config_fingerprints();
        client.refresh_composer_telemetry();
        for term_cp in initial_recovered_terminals.iter() {
            for line in term_cp.get_output_tail().iter() {
                if !line.trim().is_empty() {
                    client.push_log(LogLevel::Info, LOG_SRC_RECOVERY, line.clone());
                }
            }
        }
        if let Some(warn_msg) = config_load_warning {
            let _: bool = client.get_status_banner().set_if_changed(warn_msg.clone());
            client.push_log(LogLevel::Warn, LOG_SRC_STORAGE, warn_msg);
        }
        if let Some(warn_msg) = threads_load_warning {
            let _: bool = client.get_status_banner().set_if_changed(warn_msg.clone());
            client.push_log(LogLevel::Warn, LOG_SRC_STORAGE, warn_msg);
        }
        client.push_log(LogLevel::Info, LOG_SRC_POLICY, STATUS_READY.to_string());
        client
    }

    /// Executes deferred non-critical startup scans (git statuses, directory tree, progressive rules, analytics, and voice runners) off the UI thread after Frame 1 so cold start never stalls on a blank window.
    pub fn run_deferred_post_frame1_init(&self) {
        let already_done: bool = {
            let Self {
                deferred_post_frame1_done,
                ..
            } = self;
            if deferred_post_frame1_done.get() {
                true
            } else {
                deferred_post_frame1_done.set(true);
                false
            }
        };
        if already_done {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if !self.is_headless_isolated() {
            let ws_root: PathBuf = self.get_engine().workspace_root();
            let engine_bg: AgentRuntimeEngine = self.get_engine().clone();
            let (analytics_bg, voice_bg, registry_bg): (
                AnalyticsStore,
                VoiceEngineHandle,
                SharedPluginRegistry,
            ) = {
                let Self {
                    analytics_store,
                    voice_engine,
                    plugin_registry,
                    ..
                } = self;
                (
                    analytics_store.clone(),
                    voice_engine.clone(),
                    Arc::clone(plugin_registry),
                )
            };
            let analytics_gran: AnalyticsGranularity =
                self.get_analytics_granularity().get_untracked();
            let analytics_filter: Option<String> =
                self.get_analytics_model_filter().get_untracked();
            let (tx, rx): (
                Sender<DeferredStartupResult>,
                Receiver<DeferredStartupResult>,
            ) = channel();
            {
                let Self {
                    deferred_startup_rx,
                    ..
                } = self;
                *deferred_startup_rx.borrow_mut() = Some(rx);
            }
            ResourceIsolationPool::global().submit(ResourcePriority::Background, move || {
                let reg_guard: RwLockReadGuard<'_, PluginRegistry> =
                    AgentSafeSync::rwlock_read(&registry_bg);
                let _: usize = engine_bg.sync_registry_skill_packs(&reg_guard);
                drop(reg_guard);
                let tree: FileTreeNode =
                    match engine_bg.dispatch_rpc(AgentRpcRequest::ListDirectory {
                        path: String::new(),
                        max_depth: DEFAULT_TREE_MAX_DEPTH,
                    }) {
                        AgentRpcResponse::DirectoryTree(node) => node,
                        _ => FileTreeNode::default(),
                    };
                let git_statuses: BTreeMap<String, VscodeGitStatus> =
                    Self::read_workspace_git_statuses(&ws_root);
                let progressive: ProgressiveContextState =
                    match engine_bg.dispatch_rpc(AgentRpcRequest::ScanProgressiveRules {
                        workspace_root: None,
                    }) {
                        AgentRpcResponse::ProgressiveState(state) => state,
                        _ => ProgressiveContextState::new_clean(),
                    };
                let analytics_snap: AnalyticsDashboardSnapshot = analytics_bg.aggregate(
                    analytics_gran,
                    current_epoch_secs(),
                    analytics_filter.as_deref(),
                );
                let analytics_models: Vec<String> = analytics_snap
                    .get_models()
                    .iter()
                    .map(|row: &AnalyticsModelBreakdown| row.get_model_id().clone())
                    .collect();
                let voice_status: VoiceEngineStatus = voice_bg.status();
                let _: Result<(), SendError<DeferredStartupResult>> =
                    tx.send(DeferredStartupResult {
                        workspace_root: ws_root,
                        tree,
                        git_statuses,
                        progressive,
                        analytics_snap,
                        analytics_models,
                        voice_status,
                    });
            });
            return;
        }
        self.refresh_workspace_tree();
        self.rescan_progressive_rules();
        self.refresh_analytics_snapshot();
        self.refresh_voice_status();
    }

    /// Polls all non-blocking runtime background subsystems once after Frame 1 has been presented.
    pub fn poll_runtime_background_ticks(&self) {
        #[cfg(target_arch = "wasm32")]
        {
            let _: bool = self.poll_client_control_requests();
        }
        let _: bool = self.poll_pending_llm_turn();
        let _: bool = self.poll_live_config_hot_reload_if_due();
        let _: bool = self.poll_scheduled_tasks();
        let _: bool = self.poll_plugin_background_ticks();
        let _: bool = self.poll_pending_computer_use();
        let _: bool = self.poll_voice_events();
        let _: bool = self.poll_voice_call();
        let _: bool = self.poll_async_subagents();
        let _: bool = self.poll_live_vision_capture();
        let _: bool = self.poll_async_workspace_tree_refresh();
        let _: bool = self.poll_remote_mirrored_turns();
    }

    /// Drains the off-thread post-Frame-1 startup scan result non-blockingly and applies it to reactive UI signals.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when deferred startup data arrived and updated reactive UI signals.
    pub fn poll_deferred_post_frame1_init(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let outcome: Option<Result<DeferredStartupResult, TryRecvError>> = {
                let Self {
                    deferred_startup_rx,
                    ..
                } = self;
                let mut slot: RefMut<'_, Option<Receiver<DeferredStartupResult>>> =
                    deferred_startup_rx.borrow_mut();
                match slot.as_ref() {
                    Some(rx) => match rx.try_recv() {
                        Ok(payload) => {
                            *slot = None;
                            Some(Ok(payload))
                        }
                        Err(TryRecvError::Empty) => None,
                        Err(TryRecvError::Disconnected) => {
                            *slot = None;
                            Some(Err(TryRecvError::Disconnected))
                        }
                    },
                    None => None,
                }
            };
            let Some(Ok(payload)) = outcome else {
                return false;
            };
            if self.get_engine().workspace_root() == payload.workspace_root {
                let _: bool = self.get_workspace_tree().set(payload.tree);
                let _: bool = self.get_git_statuses().set(payload.git_statuses);
                let _: bool = self.get_progressive_state().set(payload.progressive);
            }
            let _: bool = self
                .get_analytics_available_models()
                .set(payload.analytics_models);
            let _: bool = self.get_analytics_snapshot().set(payload.analytics_snap);
            let _: bool = self.get_voice_status().set(payload.voice_status);
            Context::notify_frame_needed();
            true
        }
    }

    /// Returns whether an off-thread post-Frame-1 startup scan is still in flight.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while awaiting delivery of the deferred startup scan payload.
    #[must_use]
    pub fn has_pending_deferred_startup(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                deferred_startup_rx,
                ..
            } = self;
            deferred_startup_rx.borrow().is_some()
        }
    }

    /// Classifies a logical viewport width into `Desktop`, `Tablet`, or `Mobile` responsive layout mode.
    ///
    /// # Arguments
    ///
    /// - `f32` - Logical viewport width in pixels.
    ///
    /// # Returns
    ///
    /// - `WorkspaceViewportMode` - Active responsive workspace tier.
    #[must_use]
    pub fn classify_viewport(width: f32) -> WorkspaceViewportMode {
        if width >= VIEWPORT_DESKTOP_MIN_PX {
            WorkspaceViewportMode::Desktop
        } else if width >= VIEWPORT_TABLET_MIN_PX {
            WorkspaceViewportMode::Tablet
        } else {
            WorkspaceViewportMode::Mobile
        }
    }

    /// Updates the granular `active_thread_title` signal strictly when the active thread title changes.
    ///
    /// # Arguments
    ///
    /// - `&str` - Latest display title for the active conversation thread.
    fn sync_active_thread_title(&self, title: &str) {
        let next: String = if title.trim().is_empty() {
            DEFAULT_THREAD_TITLE.to_string()
        } else {
            title.to_string()
        };
        let _: bool = self.get_active_thread_title().set_if_changed(next);
    }

    /// Atomically persists all conversation threads and active selection to `~/.euv-agent/threads.json` (skipped during headless isolated test sessions).
    pub fn persist_threads_store(&self) {
        {
            let Self {
                threads_persist_dirty,
                ..
            } = self;
            threads_persist_dirty.set(false);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                threads_last_persisted_at,
                ..
            } = self;
            threads_last_persisted_at.set(Some(Instant::now()));
        }
        if self.is_headless_isolated() || self.is_threads_persist_blocked() {
            return;
        }
        let bundle: PersistedThreadsBundle = PersistedThreadsBundle::new(
            THREADS_BUNDLE_VERSION,
            self.get_active_thread_id().get_untracked(),
            self.get_threads().get_untracked(),
        );
        let threads_path: PathBuf = self.active_threads_store_path();
        if let Err(err) = drain_and_save_threads_bundle(&threads_path, &bundle) {
            self.push_log(
                LogLevel::Warn,
                LOG_SRC_PREFS,
                format!("Failed to persist threads store: {err}"),
            );
        }
    }

    /// Schedules a debounced (`>= 500ms`) `threads.json` persistence flush so high-frequency background coordination updates never serialize all threads on every event.
    pub fn schedule_persist_threads_store(&self) {
        if self.is_headless_isolated() {
            return;
        }
        let should_flush_now: bool = {
            #[cfg(not(target_arch = "wasm32"))]
            {
                let Self {
                    threads_last_persisted_at,
                    ..
                } = self;
                match threads_last_persisted_at.get() {
                    Some(prev) => {
                        prev.elapsed() >= Duration::from_millis(THREADS_PERSIST_DEBOUNCE_MS)
                    }
                    None => true,
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                false
            }
        };
        if should_flush_now {
            self.persist_threads_store_debounced();
        } else {
            let Self {
                threads_persist_dirty,
                ..
            } = self;
            threads_persist_dirty.set(true);
        }
    }

    /// Flushes any pending debounced `threads.json` write once the `>= 500ms` debounce window has elapsed.
    pub fn flush_debounced_threads_store(&self) {
        let is_dirty: bool = {
            let Self {
                threads_persist_dirty,
                ..
            } = self;
            threads_persist_dirty.get()
        };
        if !is_dirty {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let due: bool = {
                let Self {
                    threads_last_persisted_at,
                    ..
                } = self;
                match threads_last_persisted_at.get() {
                    Some(prev) => {
                        prev.elapsed() >= Duration::from_millis(THREADS_PERSIST_DEBOUNCE_MS)
                    }
                    None => true,
                }
            };
            if !due {
                return;
            }
        }
        self.persist_threads_store_debounced();
    }

    /// Offloads debounced `threads.json` serialization to a background thread once the initial store file exists, falling back to synchronous write on first creation or WebAssembly.
    fn persist_threads_store_debounced(&self) {
        {
            let Self {
                threads_persist_dirty,
                ..
            } = self;
            threads_persist_dirty.set(false);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                threads_last_persisted_at,
                ..
            } = self;
            threads_last_persisted_at.set(Some(Instant::now()));
        }
        if self.is_headless_isolated() || self.is_threads_persist_blocked() {
            return;
        }
        let threads_path: PathBuf = self.active_threads_store_path();
        let bundle: PersistedThreadsBundle = PersistedThreadsBundle::new(
            THREADS_BUNDLE_VERSION,
            self.get_active_thread_id().get_untracked(),
            self.get_threads().get_untracked(),
        );
        #[cfg(not(target_arch = "wasm32"))]
        if threads_path.is_file() {
            enqueue_threads_bundle_write(threads_path, bundle);
            return;
        }
        let _: Result<(), String> = save_threads_bundle(&threads_path, &bundle);
    }

    /// Captures all session-scoped runtime and UI state from the active foreground signals into [`Self::session_isolations`] for the current thread.
    pub fn capture_active_session_isolation(&self) {
        let active_id: String = self.get_active_thread_id().get_untracked();
        if active_id.is_empty() {
            return;
        }
        let mut iso: ThreadSessionIsolation = ThreadSessionIsolation::default();
        let _: &mut ThreadSessionIsolation = iso
            .set_permission_mode(self.get_permission_policy().get_untracked().get_mode())
            .set_chat_execution_mode(self.get_chat_execution_mode().get_untracked())
            .set_swarm_board_active(self.swarm_board_engine().is_active())
            .set_swarm_board_snapshot(self.swarm_board_engine().snapshot())
            .set_swarm_session(self.get_swarm_session().get_untracked())
            .set_composer_draft(self.get_composer_draft().get_untracked())
            .set_pending_attachments(self.get_pending_attachments().get_untracked())
            .set_chat_inspector_tab(self.get_chat_inspector_tab().get_untracked())
            .set_session_total_tokens(self.get_session_total_tokens().get())
            .set_last_turn_elapsed_ms(self.get_last_turn_elapsed_ms().get())
            .set_last_context_tokens(self.get_last_context_tokens().get())
            .set_workspace_path(Some(self.get_workspace_path().get_untracked()));
        let Self {
            session_isolations, ..
        } = self;
        let existing_prev: Option<ThreadSessionIsolation> =
            session_isolations.borrow().get(&active_id).cloned();
        if let Some(prev) = existing_prev {
            let _: &mut ThreadSessionIsolation = iso
                .set_model_profile_id(prev.try_get_model_profile_id().clone())
                .set_output_level(prev.try_get_output_level());
        }
        let _: Option<ThreadSessionIsolation> =
            session_isolations.borrow_mut().insert(active_id, iso);
    }

    /// Resolves the deterministic 3-tier effective configuration (`Tier 3 Per-Session > Tier 2 New-Session Defaults > Tier 1 Global Fallback`) for `thread_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `ResolvedSessionConfig` - Effective workspace, permission posture, model profile ID, output level, and execution target.
    #[must_use]
    pub fn resolve_thread_effective_config(&self, thread_id: &str) -> ResolvedSessionConfig {
        let prefs: UserPreferences = self.get_user_preferences().get_untracked().sanitized();
        let nsd: &NewSessionDefaults = prefs.get_new_session_defaults();
        let threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        let thread_opt: Option<&AgentConversationThread> = threads
            .iter()
            .find(|t: &&AgentConversationThread| t.get_id().as_str() == thread_id);
        let iso_opt: Option<ThreadSessionIsolation> = {
            let Self {
                session_isolations, ..
            } = self;
            session_isolations.borrow().get(thread_id).cloned()
        };
        let tier3_ws: Option<String> = thread_opt
            .and_then(|t: &AgentConversationThread| t.try_get_workspace_path().clone())
            .or_else(|| {
                iso_opt
                    .as_ref()
                    .and_then(|i: &ThreadSessionIsolation| i.try_get_workspace_path().clone())
            })
            .filter(|s: &String| !s.trim().is_empty());
        let tier2_ws: Option<String> = {
            let raw: &str = nsd.get_default_workspace_path().trim();
            if raw.is_empty() {
                None
            } else {
                Some(raw.to_string())
            }
        };
        let tier1_ws: String = self
            .get_default_boot_workspace()
            .to_string_lossy()
            .into_owned();
        let workspace_path: String = tier3_ws.or(tier2_ws).unwrap_or(tier1_ws);
        let permission_mode: PermissionMode = thread_opt
            .and_then(|t: &AgentConversationThread| t.try_get_permission_mode())
            .unwrap_or_else(|| nsd.get_default_permission_mode());
        let tier3_model: Option<String> = thread_opt
            .and_then(|t: &AgentConversationThread| t.try_get_model_profile_id().clone())
            .or_else(|| {
                iso_opt
                    .as_ref()
                    .and_then(|i: &ThreadSessionIsolation| i.try_get_model_profile_id().clone())
            })
            .filter(|s: &String| !s.trim().is_empty());
        let tier2_model: Option<String> = {
            let raw: &str = nsd.get_default_model_profile_id().trim();
            if raw.is_empty() {
                None
            } else {
                Some(raw.to_string())
            }
        };
        let tier1_model: String = self
            .get_model_store()
            .get_untracked()
            .active_profile()
            .map(|p: &ModelProviderProfile| p.get_id().clone())
            .unwrap_or_default();
        let model_profile_id: String = tier3_model.or(tier2_model).unwrap_or(tier1_model);
        let output_level: ChatOutputLevel = thread_opt
            .and_then(|t: &AgentConversationThread| t.try_get_output_level())
            .or_else(|| {
                iso_opt
                    .as_ref()
                    .and_then(|i: &ThreadSessionIsolation| i.try_get_output_level())
            })
            .unwrap_or_else(|| prefs.get_output_level());
        let execution_target: ThreadExecutionTarget = thread_opt
            .map(|t: &AgentConversationThread| t.get_execution_target().clone())
            .unwrap_or_else(|| nsd.get_default_execution_target().clone());
        ResolvedSessionConfig {
            workspace_path,
            permission_mode,
            model_profile_id,
            output_level,
            execution_target,
        }
    }

    /// Resolves the local filesystem workspace path owned by `thread_opt` following strict 3-tier precedence (`Thread > NewSessionDefaults > BootFallback`).
    ///
    /// # Arguments
    ///
    /// - `Option<&AgentConversationThread>` - Target thread metadata.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Resolved local workspace directory path.
    #[must_use]
    fn resolve_thread_local_workspace(
        &self,
        thread_opt: Option<&AgentConversationThread>,
    ) -> PathBuf {
        let fallback: PathBuf = self.get_default_boot_workspace().clone();
        if let Some(raw) = thread_opt
            .and_then(|t: &AgentConversationThread| t.try_get_workspace_path().clone())
            .filter(|s: &String| !s.trim().is_empty())
        {
            let cand: PathBuf = PathBuf::from(raw.trim());
            #[cfg(not(target_arch = "wasm32"))]
            if cand.is_dir() {
                return cand;
            }
            #[cfg(target_arch = "wasm32")]
            return cand;
        }
        let prefs: UserPreferences = self.get_user_preferences().get_untracked().sanitized();
        let nsd_raw: &str = prefs
            .get_new_session_defaults()
            .get_default_workspace_path()
            .trim();
        if !nsd_raw.is_empty() {
            let cand: PathBuf = PathBuf::from(nsd_raw);
            #[cfg(not(target_arch = "wasm32"))]
            if cand.is_dir() {
                return cand;
            }
            #[cfg(target_arch = "wasm32")]
            return cand;
        }
        fallback
    }

    /// Restores every session-scoped signal and engine handle strictly for `thread_id` so Swarm, drafts, attachments, telemetry, and inspector tabs never bleed across sessions while preserving the global local permission policy.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier being activated.
    /// - `Option<&AgentConversationThread>` - Optional persisted thread metadata providing cold-start defaults when no in-memory snapshot exists yet.
    fn restore_session_isolation(
        &self,
        thread_id: &str,
        thread_opt: Option<&AgentConversationThread>,
    ) {
        let restored: ThreadSessionIsolation = {
            let Self {
                session_isolations, ..
            } = self;
            if let Some(existing) = session_isolations.borrow().get(thread_id).cloned() {
                existing
            } else {
                let exec_mode: ChatExecutionMode = thread_opt
                    .map(|t: &AgentConversationThread| t.get_chat_execution_mode().clone())
                    .unwrap_or(ChatExecutionMode::Standard);
                let draft: String = thread_opt
                    .map(|t: &AgentConversationThread| t.get_composer_draft().clone())
                    .unwrap_or_default();
                let ws_opt: Option<String> = thread_opt
                    .and_then(|t: &AgentConversationThread| t.try_get_workspace_path().clone())
                    .or_else(|| {
                        Some(
                            self.resolve_thread_local_workspace(thread_opt)
                                .to_string_lossy()
                                .into_owned(),
                        )
                    });
                let model_opt: Option<String> = thread_opt
                    .and_then(|t: &AgentConversationThread| t.try_get_model_profile_id().clone());
                let out_lvl_opt: Option<ChatOutputLevel> =
                    thread_opt.and_then(|t: &AgentConversationThread| t.try_get_output_level());
                let mut fresh: ThreadSessionIsolation = ThreadSessionIsolation::default();
                let _: &mut ThreadSessionIsolation = fresh
                    .set_permission_mode(self.get_permission_policy().get_untracked().get_mode())
                    .set_chat_execution_mode(exec_mode)
                    .set_swarm_board_active(false)
                    .set_swarm_board_snapshot(SwarmBoardSnapshot::default())
                    .set_swarm_session(SwarmSession::default())
                    .set_composer_draft(draft)
                    .set_pending_attachments(Vec::new())
                    .set_chat_inspector_tab(None)
                    .set_session_total_tokens(0)
                    .set_last_turn_elapsed_ms(0)
                    .set_last_context_tokens(0)
                    .set_workspace_path(ws_opt)
                    .set_model_profile_id(model_opt)
                    .set_output_level(out_lvl_opt);
                let _: Option<ThreadSessionIsolation> = session_isolations
                    .borrow_mut()
                    .insert(thread_id.to_string(), fresh.clone());
                fresh
            }
        };
        let _: bool = self
            .get_chat_execution_mode()
            .set(restored.get_chat_execution_mode().clone());
        self.swarm_board_engine().restore_snapshot(
            restored.get_swarm_board_snapshot(),
            restored.get_swarm_board_active(),
        );
        self.refresh_swarm_board_snapshot();
        let next_kanban: Vec<EuvKanbanColumn> =
            build_swarm_kanban_columns(restored.get_swarm_session());
        let _: bool = self
            .get_swarm_session()
            .set(restored.get_swarm_session().clone());
        let _: bool = self.get_swarm_kanban_columns().set(next_kanban);
        let _: bool = self
            .get_composer_draft()
            .set_if_changed(restored.get_composer_draft().clone());
        let _: bool = self
            .get_pending_attachments()
            .set(restored.get_pending_attachments().clone());
        let _: bool = self
            .get_chat_inspector_tab()
            .set_if_changed(restored.try_get_chat_inspector_tab());
        let _: bool = self.get_composer_plus_menu_open().set_if_changed(false);
        let _: bool = self.get_voice_notice().set_if_changed(String::new());
        self.get_session_total_tokens()
            .set(restored.get_session_total_tokens());
        self.get_last_turn_elapsed_ms()
            .set(restored.get_last_turn_elapsed_ms());
        self.get_last_context_tokens()
            .set(restored.get_last_context_tokens());
        if let Some(model_id) = restored
            .try_get_model_profile_id()
            .clone()
            .filter(|m: &String| !m.trim().is_empty())
        {
            let store: ModelConfigStore = self.get_model_store().get_untracked();
            if store
                .get_profiles()
                .iter()
                .any(|p: &ModelProviderProfile| p.get_id().as_str() == model_id.as_str())
                && store.get_active_profile_id().as_str() != model_id.as_str()
            {
                let mut next_store: ModelConfigStore = store;
                let _: &mut ModelConfigStore = next_store.set_active_profile_id(model_id);
                let _: bool = self.get_model_store().set(next_store);
            }
        }
    }

    /// Removes isolated session state and sub-agent ownership entries associated with a deleted conversation thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Deleted conversation thread identifier.
    fn remove_session_isolation(&self, thread_id: &str) {
        let Self {
            session_isolations,
            subagent_task_threads,
            ..
        } = self;
        let _: Option<ThreadSessionIsolation> = session_isolations.borrow_mut().remove(thread_id);
        subagent_task_threads
            .borrow_mut()
            .retain(|_: &String, owner: &mut String| owner.as_str() != thread_id);
    }

    /// Resolves the authoritative global local workspace [`PermissionMode`] applicable to `thread_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier to inspect.
    ///
    /// # Returns
    ///
    /// - `PermissionMode` - Authoritative global local workspace permission posture.
    #[must_use]
    pub fn effective_permission_mode_for_thread(&self, _thread_id: &str) -> PermissionMode {
        self.get_permission_policy().get_untracked().get_mode()
    }

    /// Resolves the authoritative isolated [`ChatExecutionMode`] owned by `thread_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier to inspect.
    ///
    /// # Returns
    ///
    /// - `ChatExecutionMode` - Inline execution mode (`Standard`, `Swarm`, `Goal`, `Loop`, `Plan`) owned by `thread_id`.
    #[must_use]
    pub fn effective_chat_mode_for_thread(&self, thread_id: &str) -> ChatExecutionMode {
        if self.get_active_thread_id().get_untracked().as_str() == thread_id {
            return self.get_chat_execution_mode().get_untracked();
        }
        {
            let Self {
                session_isolations, ..
            } = self;
            if let Some(iso) = session_isolations.borrow().get(thread_id) {
                return iso.get_chat_execution_mode().clone();
            }
        }
        self.get_threads()
            .get_untracked()
            .iter()
            .find(|t: &&AgentConversationThread| t.get_id().as_str() == thread_id)
            .map(|t: &AgentConversationThread| t.get_chat_execution_mode().clone())
            .unwrap_or(ChatExecutionMode::Standard)
    }

    /// Updates the isolated [`ChatExecutionMode`] for `thread_id` without mutating any other active conversation thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning conversation thread identifier.
    /// - `ChatExecutionMode` - Replacement execution mode for `thread_id`.
    pub(crate) fn set_chat_mode_for_thread(&self, thread_id: &str, next_mode: ChatExecutionMode) {
        if self.get_active_thread_id().get_untracked().as_str() == thread_id {
            let _: bool = self.get_chat_execution_mode().set(next_mode.clone());
        }
        let tier2_perm: PermissionMode = self
            .get_user_preferences()
            .get_untracked()
            .get_new_session_defaults()
            .get_default_permission_mode();
        {
            let Self {
                session_isolations, ..
            } = self;
            let mut map: RefMut<'_, BTreeMap<String, ThreadSessionIsolation>> =
                session_isolations.borrow_mut();
            let entry: &mut ThreadSessionIsolation =
                map.entry(thread_id.to_string()).or_insert_with(|| {
                    let mut fresh: ThreadSessionIsolation = ThreadSessionIsolation::default();
                    let _: &mut ThreadSessionIsolation = fresh.set_permission_mode(tier2_perm);
                    fresh
                });
            let _: &mut ThreadSessionIsolation = entry.set_chat_execution_mode(next_mode.clone());
        }
        let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        if let Some(entry) = threads
            .iter_mut()
            .find(|t: &&mut AgentConversationThread| t.get_id().as_str() == thread_id)
        {
            let _: &mut AgentConversationThread = entry.set_chat_execution_mode(next_mode);
            let _: bool = self.get_threads().set(threads);
        }
    }

    /// Persists the active chat messages, reasonings, call traces, and dynamic UI blocks back into the thread history list.
    /// Captures the active thread's in-memory signals into `threads` and persists synchronously to disk.
    pub fn sync_active_thread_snapshot(&self) {
        self.sync_active_thread_snapshot_inner(true);
    }

    /// Captures the active thread's in-memory signals into `threads` without blocking on synchronous disk writes when `flush_now` is `false`.
    ///
    /// # Arguments
    ///
    /// - `bool` - When `true`, writes `threads.json` immediately; when `false`, skips the blocking flush so the caller can batch one debounced write.
    fn sync_active_thread_snapshot_inner(&self, flush_now: bool) {
        self.capture_active_session_isolation();
        let active_id: String = self.get_active_thread_id().get_untracked();
        let messages: Vec<ChatMessageData> = self.get_chat_messages().get_untracked();
        let blocks: Vec<DynamicUiBlock> = self.get_dynamic_blocks().get_untracked();
        let msg_blocks: BTreeMap<String, Vec<DynamicUiBlock>> =
            self.get_message_blocks().get_untracked();
        let msg_reasonings: BTreeMap<String, String> =
            self.get_message_reasonings().get_untracked();
        let msg_timelines: BTreeMap<String, Vec<ChatTimelineSegment>> =
            self.get_message_timelines().get_untracked();
        let call_records: Vec<AgentCallRecord> = self.get_thread_call_records().get_untracked();
        let charter: TaskCharter = self.get_task_charter().get_untracked();
        let coord_metrics: CoordinationMetrics = self.get_coordination_metrics().get_untracked();
        let queued_prompts: Vec<String> = self.get_queued_user_prompts().get_untracked();
        let run_snap: Option<ThreadSidebarRuntime> = self
            .get_thread_run_states()
            .get_untracked()
            .get(&active_id)
            .cloned();
        let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        if let Some(entry) = threads
            .iter_mut()
            .find(|item: &&mut AgentConversationThread| {
                item.get_id().as_str() == active_id.as_str()
            })
        {
            if entry.get_title().as_str() == DEFAULT_THREAD_TITLE
                && let Some(first_user) = messages
                    .iter()
                    .find(|msg: &&ChatMessageData| msg.get_role() == ChatRole::User)
            {
                let raw: &str = first_user.get_content().trim();
                let compact: String = raw
                    .chars()
                    .take(THREAD_TITLE_MAX_CHARS)
                    .collect::<String>()
                    .replace('\n', " ");
                if !compact.is_empty() {
                    entry.set_title(compact.clone());
                    self.sync_active_thread_title(&compact);
                }
            }
            let now_ts: String = AgentRuntimeEngine::current_timestamp();
            if entry.get_created_at().trim().is_empty() {
                entry.set_created_at(now_ts.clone());
            }
            entry.set_updated_at(now_ts);
            entry.set_messages(messages);
            entry.set_dynamic_blocks(blocks);
            entry.set_message_blocks(msg_blocks);
            entry.set_message_reasonings(msg_reasonings);
            entry.set_message_timelines(msg_timelines);
            entry.set_call_records(call_records);
            entry.set_task_charter(charter);
            entry.set_coordination_metrics(coord_metrics);
            entry.set_queued_prompts(queued_prompts);
            if !entry.get_execution_target().is_remote() {
                entry.set_permission_mode(Some(
                    self.get_permission_policy().get_untracked().get_mode(),
                ));
            }
            entry.set_chat_execution_mode(self.get_chat_execution_mode().get_untracked());
            entry.set_composer_draft(self.get_composer_draft().get_untracked());
            if !entry.get_execution_target().is_remote() && entry.try_get_workspace_path().is_none()
            {
                let cur_ws: String = self.get_workspace_path().get_untracked();
                if !cur_ws.trim().is_empty() {
                    entry.set_workspace_path(Some(cur_ws));
                }
            }
            if let Some(rt) = run_snap {
                entry.set_last_run_status(rt.get_status());
                entry.set_last_run_duration_secs(rt.get_elapsed_secs());
            }
        }
        let _: bool = self.get_threads().set(threads);
        if flush_now {
            self.persist_threads_store();
        }
    }

    /// Creates a clean new local conversation thread (strictly 0 built-in skills/prompts) and activates it without cancelling or pausing any running background threads.
    ///
    /// # Returns
    ///
    /// - `String` - Newly allocated thread identifier.
    pub fn create_new_thread(&self) -> String {
        let default_target: ThreadExecutionTarget = self
            .get_user_preferences()
            .get_untracked()
            .sanitized()
            .get_new_session_defaults()
            .get_default_execution_target()
            .clone();
        self.create_new_thread_with_target(default_target)
    }

    /// Creates a clean new conversation thread bound to `target` (`Local` or `RemotePc`), inheriting Tier-2 [`NewSessionDefaults`] without mutating existing threads, and refreshes Explorer asynchronously.
    ///
    /// # Arguments
    ///
    /// - `ThreadExecutionTarget` - Target execution host for this conversation thread.
    ///
    /// # Returns
    ///
    /// - `String` - Newly allocated thread identifier.
    pub fn create_new_thread_with_target(&self, target: ThreadExecutionTarget) -> String {
        let _: bool = self.get_new_chat_target_picker_open().set_if_changed(false);
        self.adopt_legacy_test_llm_slot();
        self.sync_active_thread_snapshot_inner(false);
        let prev_target: ThreadExecutionTarget = self.get_active_thread_target().get_untracked();
        let prefs: UserPreferences = self.get_user_preferences().get_untracked().sanitized();
        let nsd: &NewSessionDefaults = prefs.get_new_session_defaults();
        let default_ws_path: PathBuf = self.resolve_thread_local_workspace(None);
        let default_ws_str: String = default_ws_path.to_string_lossy().into_owned();
        let default_model_override: Option<String> = {
            let m: &str = nsd.get_default_model_profile_id().trim();
            if m.is_empty() {
                None
            } else {
                Some(m.to_string())
            }
        };
        let default_perm: PermissionMode = nsd.get_default_permission_mode();
        let seq: u64 = self.get_next_thread_seq().get();
        self.get_next_thread_seq().set(seq.saturating_add(1));
        let next_id: String = format!("{DEFAULT_THREAD_ID_PREFIX}{seq}");
        let now_ts: String = AgentRuntimeEngine::current_timestamp();
        let mut new_thread: AgentConversationThread = AgentConversationThread::new(
            next_id.clone(),
            DEFAULT_THREAD_TITLE.to_string(),
            now_ts.clone(),
            Vec::new(),
            Vec::new(),
        );
        let _: &mut AgentConversationThread = new_thread
            .set_created_at(now_ts)
            .set_execution_target(target.clone())
            .set_permission_mode(Some(default_perm))
            .set_chat_execution_mode(ChatExecutionMode::Standard)
            .set_composer_draft(String::new())
            .set_workspace_path(Some(default_ws_str.clone()))
            .set_model_profile_id(default_model_override)
            .set_output_level(Some(nsd.get_default_output_level()));
        let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        threads.insert(0, new_thread.clone());
        let _: bool = self.get_threads().set(threads);
        let mut run_states: BTreeMap<String, ThreadSidebarRuntime> =
            self.get_thread_run_states().get_untracked();
        let _: Option<ThreadSidebarRuntime> =
            run_states.insert(next_id.clone(), ThreadSidebarRuntime::default());
        let _: bool = self.get_thread_run_states().set_if_changed(run_states);
        let _: bool = self.get_active_thread_id().set_if_changed(next_id.clone());
        self.sync_active_thread_title(DEFAULT_THREAD_TITLE);
        let _: bool = self
            .get_active_thread_target()
            .set_if_changed(target.clone());
        let _: bool = self.get_chat_messages().set(Vec::new());
        let _: bool = self.get_dynamic_blocks().set(Vec::new());
        let _: bool = self.get_message_blocks().set(BTreeMap::new());
        let _: bool = self.get_message_reasonings().set(BTreeMap::new());
        let _: bool = self.get_message_timelines().set(BTreeMap::new());
        let _: bool = self.get_thread_call_records().set(Vec::new());
        let _: bool = self.get_expanded_call_ids().set(BTreeSet::new());
        let _: bool = self.get_expanded_call_group_ids().set(BTreeSet::new());
        let _: bool = self.get_selected_topology_node_id().set_if_changed(None);
        let _: bool = self.get_task_charter().set(TaskCharter::default());
        let _: bool = self
            .get_coordination_metrics()
            .set(CoordinationMetrics::default());
        if !self.has_any_running_thread() {
            self.coordination_blackboard().clear();
            self.refresh_blackboard_snapshot();
        }
        let _: bool = self.get_composer_streaming().set_if_changed(false);
        let _: bool = self
            .get_streaming_msg_author()
            .set_if_changed(CHAT_AUTHOR_CLIENT.to_string());
        let _: bool = self
            .get_streaming_msg_content()
            .set_if_changed(String::new());
        let _: bool = self
            .get_streaming_reasoning_content()
            .set_if_changed(String::new());
        let _: bool = self.get_streaming_call_records().set(Vec::new());
        let _: bool = self.get_streaming_dynamic_blocks().set(Vec::new());
        let _: bool = self.get_streaming_timeline().set(Vec::new());
        let _: bool = self.get_queued_user_prompts().set(Vec::new());
        self.restore_session_isolation(&next_id, Some(&new_thread));
        self.refresh_composer_telemetry();
        let _: bool = self
            .get_center_view()
            .set_if_changed(WorkspaceCenterView::Chat);
        let _: bool = self
            .get_active_plugin_view_id()
            .set_if_changed(VIEW_ID_CORE_CHAT.to_string());
        let _: bool = self
            .get_mobile_pane()
            .set_if_changed(MobileWorkspacePane::Chat);
        let _: bool = self
            .get_mobile_nav_key()
            .set_if_changed(MOBILE_TAB_CHAT.to_string());
        self.close_overlay(OverlayLayer::TabletHistoryDrawer);
        let ws_changed: bool =
            if !target.is_remote() && self.get_engine().workspace_root() != default_ws_path {
                self.get_engine().set_workspace_root(default_ws_path);
                let _: bool = self.get_workspace_path().set_if_changed(default_ws_str);
                let _: bool = self.get_selected_file_path().set(None);
                let _: bool = self.get_file_preview().set(None);
                let _: bool = self.get_latest_diff().set(None);
                true
            } else {
                false
            };
        if target.is_remote() {
            self.refresh_workspace_tree();
        } else if prev_target != target || ws_changed {
            self.refresh_workspace_tree_async();
        }
        self.persist_threads_store_debounced();
        next_id
    }

    /// Handles clicking the `+` New Chat button: creates a Local thread immediately when no paired PCs exist, or toggles the target picker popover when paired PCs are available.
    pub fn request_new_chat_from_plus_button(&self) {
        if self.get_paired_pcs().get_untracked().is_empty() {
            let _: bool = self.get_new_chat_target_picker_open().set_if_changed(false);
            let _: String = self.create_new_thread_with_target(ThreadExecutionTarget::Local);
        } else {
            let next_open: bool = !self.get_new_chat_target_picker_open().get_untracked();
            let _: bool = self
                .get_new_chat_target_picker_open()
                .set_if_changed(next_open);
        }
    }

    /// Returns the open visibility signal bound to `layer`.
    ///
    /// # Arguments
    ///
    /// - `OverlayLayer` - Target modal or drawer layer.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive open visibility signal for `layer`.
    #[must_use]
    pub fn overlay_signal(&self, layer: OverlayLayer) -> Signal<bool> {
        match layer {
            OverlayLayer::TabletHistoryDrawer => self.get_tablet_history_drawer_open(),
            OverlayLayer::MobileFilesDrawer => self.get_mobile_files_drawer_open(),
            OverlayLayer::SettingsModal => self.get_settings_modal_open(),
            OverlayLayer::CodeViewer => self.get_code_modal_open(),
            OverlayLayer::CommandPalette => self.get_command_palette_open(),
            OverlayLayer::VoiceCallOverlay => self.get_voice_call_open(),
            OverlayLayer::ExportModal => self.get_export_modal_open(),
            OverlayLayer::AttachModal => self.get_attach_modal_open(),
            OverlayLayer::TopologyFullscreenModal => self.get_topology_fullscreen_open(),
            OverlayLayer::ChartFullscreenModal => self.get_chart_fullscreen_open(),
        }
    }

    /// Opens the fullscreen 2D-scrollable Agent Call Topology viewer on top of the overlay stack.
    pub fn open_topology_fullscreen(&self) {
        self.push_overlay(OverlayLayer::TopologyFullscreenModal);
    }

    /// Returns a snapshot of all live and completed asynchronous sub-agent tasks for topology inspection.
    ///
    /// # Returns
    ///
    /// - `Vec<AsyncSubAgentTaskRecord>` - Snapshot of scheduled sub-agent tasks.
    #[must_use]
    pub fn list_subagent_tasks(&self) -> Vec<AsyncSubAgentTaskRecord> {
        let Self {
            subagent_scheduler, ..
        } = self;
        subagent_scheduler.list_tasks()
    }

    /// Closes the fullscreen Agent Call Topology viewer, popping only its own overlay layer.
    pub fn close_topology_fullscreen(&self) {
        self.close_overlay(OverlayLayer::TopologyFullscreenModal);
    }

    /// Opens the unified fullscreen data chart viewer for `kind` on top of the overlay stack.
    ///
    /// # Arguments
    ///
    /// - `AnalyticsFullscreenChartKind` - Chart kind to expand.
    pub fn open_chart_fullscreen(&self, kind: AnalyticsFullscreenChartKind) {
        let _: bool = self
            .get_analytics_fullscreen_chart()
            .set_if_changed(Some(kind));
        self.push_overlay(OverlayLayer::ChartFullscreenModal);
    }

    /// Closes the unified fullscreen data chart viewer, popping only its own overlay layer.
    pub fn close_chart_fullscreen(&self) {
        self.close_overlay(OverlayLayer::ChartFullscreenModal);
    }

    /// Opens the unified Settings modal directly on the requested tab index (`0=General`, `1=Models`, `2=Agent`).
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based Settings tab index to activate.
    pub fn open_settings_tab(&self, tab_index: usize) {
        let _: bool = self.get_settings_active_tab().set_if_changed(tab_index);
        self.push_overlay(OverlayLayer::SettingsModal);
    }

    /// Opens the unified Settings modal directly on the Models configuration tab.
    pub fn open_models_settings(&self) {
        self.open_settings_tab(SETTINGS_TAB_MODELS_IDX);
    }

    /// Pushes `layer` onto the top of the LIFO overlay stack without closing underlying layers.
    ///
    /// # Arguments
    ///
    /// - `OverlayLayer` - Modal or drawer layer to open on top of the stack.
    pub fn push_overlay(&self, layer: OverlayLayer) {
        let mut stack: Vec<OverlayLayer> = self.get_overlay_stack().get_untracked();
        stack.retain(|entry: &OverlayLayer| *entry != layer);
        stack.push(layer);
        let _: bool = self.get_overlay_stack().set(stack);
        let _: bool = self.overlay_signal(layer).set_if_changed(true);
    }

    /// Closes a specific `layer` and removes it from the LIFO overlay stack without affecting other layers.
    ///
    /// # Arguments
    ///
    /// - `OverlayLayer` - Modal or drawer layer to close.
    pub fn close_overlay(&self, layer: OverlayLayer) {
        if layer == OverlayLayer::TabletHistoryDrawer
            && self.get_history_multi_select().get_untracked()
        {
            self.exit_history_multi_select();
        }
        let mut stack: Vec<OverlayLayer> = self.get_overlay_stack().get_untracked();
        let before: usize = stack.len();
        stack.retain(|entry: &OverlayLayer| *entry != layer);
        if stack.len() != before {
            let _: bool = self.get_overlay_stack().set(stack);
        }
        let _: bool = self.overlay_signal(layer).set_if_changed(false);
    }

    /// Toggles `layer` on the LIFO overlay stack.
    ///
    /// # Arguments
    ///
    /// - `OverlayLayer` - Modal or drawer layer to toggle.
    pub fn toggle_overlay(&self, layer: OverlayLayer) {
        if self.overlay_signal(layer).get_untracked() {
            self.close_overlay(layer);
        } else {
            self.push_overlay(layer);
        }
    }

    /// Returns `true` when `layer` is the topmost active overlay and no framework fullscreen portal sits above it.
    ///
    /// # Arguments
    ///
    /// - `OverlayLayer` - Layer to check against the top of the stack.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only when `layer` owns the next Escape/Back dismissal.
    #[must_use]
    pub fn is_top_overlay(&self, layer: OverlayLayer) -> bool {
        if EuvOverlayStack::has_fullscreen() {
            return false;
        }
        self.get_overlay_stack().get_untracked().last().copied() == Some(layer)
    }

    /// Returns `true` when `layer` is open and currently the topmost layer on the LIFO overlay stack (reactive).
    ///
    /// # Arguments
    ///
    /// - `OverlayLayer` - Layer to evaluate for active foreground visibility.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `layer` should be painted as `Display::Flex`.
    #[must_use]
    pub fn is_layer_visible(&self, layer: OverlayLayer) -> bool {
        let is_open: bool = self.overlay_signal(layer).get();
        if !is_open {
            return false;
        }
        if layer == OverlayLayer::VoiceCallOverlay && self.get_voice_call_minimized().get() {
            return false;
        }
        let stack: Vec<OverlayLayer> = self.get_overlay_stack().get();
        if stack.is_empty() {
            return true;
        }
        if stack.last().copied() == Some(layer) {
            return true;
        }
        matches!(
            layer,
            OverlayLayer::MobileFilesDrawer | OverlayLayer::TabletHistoryDrawer
        ) && stack.last().copied() == Some(OverlayLayer::CodeViewer)
    }

    /// Computes the reactive z-index for `layer` from its position in the LIFO overlay stack.
    ///
    /// # Arguments
    ///
    /// - `OverlayLayer` - Layer whose stack depth determines its z-order.
    ///
    /// # Returns
    ///
    /// - `i32` - Strictly increasing z-index reflecting push order.
    #[must_use]
    pub fn overlay_z_index(&self, layer: OverlayLayer) -> i32 {
        let stack: Vec<OverlayLayer> = self.get_overlay_stack().get();
        let pos: usize = stack
            .iter()
            .position(|entry: &OverlayLayer| *entry == layer)
            .unwrap_or(0);
        Z_INDEX_MODAL + ((pos as i32) + 1) * 10
    }

    /// Dismisses strictly the single topmost active overlay (fullscreen portal first, then LIFO modal/drawer stack).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if a single topmost overlay was dismissed; `false` if no overlay was open.
    pub fn pop_top_overlay(&self) -> bool {
        if EuvOverlayStack::has_fullscreen() {
            let _: usize = EuvOverlayStack::dismiss_fullscreen();
            return true;
        }
        let mut stack: Vec<OverlayLayer> = self.get_overlay_stack().get_untracked();
        if let Some(top) = stack.pop() {
            let _: bool = self.get_overlay_stack().set(stack);
            if top == OverlayLayer::VoiceCallOverlay {
                self.end_voice_call();
            } else {
                let _: bool = self.overlay_signal(top).set_if_changed(false);
            }
            return true;
        }
        for fallback in [
            OverlayLayer::ChartFullscreenModal,
            OverlayLayer::TopologyFullscreenModal,
            OverlayLayer::VoiceCallOverlay,
            OverlayLayer::ExportModal,
            OverlayLayer::AttachModal,
            OverlayLayer::CommandPalette,
            OverlayLayer::CodeViewer,
            OverlayLayer::SettingsModal,
            OverlayLayer::MobileFilesDrawer,
            OverlayLayer::TabletHistoryDrawer,
        ]
        .into_iter()
        {
            if self.overlay_signal(fallback).get_untracked() {
                if fallback == OverlayLayer::VoiceCallOverlay {
                    if self.get_voice_call_minimized().get_untracked() {
                        continue;
                    }
                    self.end_voice_call();
                } else {
                    let _: bool = self.overlay_signal(fallback).set_if_changed(false);
                }
                return true;
            }
        }
        false
    }

    /// Executes tiers 1-3 of the unified System Back hierarchy (`EuvOverlayStack` / app overlays / sheets / inspector -> non-Chat view or mobile pane back to Chat).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when Back was consumed by dismissing an overlay or navigating back; `false` at Chat root (eligible for double-back exit).
    pub fn handle_system_back_step(&self) -> bool {
        if EuvOverlayStack::has_fullscreen() {
            let _: usize = EuvOverlayStack::dismiss_fullscreen();
            return true;
        }
        if self.get_history_multi_select().get_untracked() {
            self.exit_history_multi_select();
            return true;
        }
        if self.pop_top_overlay() {
            return true;
        }
        if self.get_new_chat_target_picker_open().get_untracked() {
            let _: bool = self.get_new_chat_target_picker_open().set_if_changed(false);
            return true;
        }
        if self.get_composer_plus_menu_open().get_untracked() {
            let _: bool = self.get_composer_plus_menu_open().set_if_changed(false);
            return true;
        }
        if self.get_dynamic_webview_open().get_untracked() {
            let _: bool = self.get_dynamic_webview_open().set_if_changed(false);
            return true;
        }
        if self.get_chat_inspector_tab().get_untracked().is_some() {
            let _: bool = self.get_chat_inspector_tab().set_if_changed(None);
            return true;
        }
        if EuvOverlayStack::dismiss_top() {
            return true;
        }
        if self.get_active_plugin_view_id().get_untracked().as_str() != VIEW_ID_CORE_CHAT {
            self.select_plugin_view(VIEW_ID_CORE_CHAT);
            self.reveal_chrome();
            return true;
        }
        if self.get_mobile_pane().get_untracked() != MobileWorkspacePane::Chat {
            let _: bool = self
                .get_mobile_pane()
                .set_if_changed(MobileWorkspacePane::Chat);
            self.reveal_chrome();
            return true;
        }
        false
    }

    /// Switches the workspace to an existing conversation thread from the left history list without cancelling any running threads, immediately hydrating the target thread's persisted messages and live streaming state.
    ///
    /// Switches the active conversation thread by identifier and immediately reveals auto-hidden chrome.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    pub fn select_thread(&self, thread_id: &str) {
        self.reveal_chrome();
        self.adopt_legacy_test_llm_slot();
        self.sync_active_thread_snapshot_inner(false);
        let threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        if let Some(target) = threads
            .iter()
            .find(|item: &&AgentConversationThread| item.get_id().as_str() == thread_id)
        {
            let target_id: String = target.get_id().clone();
            let prev_target: ThreadExecutionTarget =
                self.get_active_thread_target().get_untracked();
            let next_target: ThreadExecutionTarget = target.get_execution_target().clone();
            let _: bool = self.get_new_chat_target_picker_open().set_if_changed(false);
            let _: bool = self
                .get_active_thread_id()
                .set_if_changed(target_id.clone());
            self.sync_active_thread_title(target.get_title());
            let _: bool = self
                .get_active_thread_target()
                .set_if_changed(next_target.clone());
            let _: bool = self.get_chat_messages().set(target.get_messages().clone());
            let _: bool = self
                .get_dynamic_blocks()
                .set(target.get_dynamic_blocks().clone());
            let _: bool = self
                .get_message_blocks()
                .set(target.get_message_blocks().clone());
            let _: bool = self
                .get_message_reasonings()
                .set(target.get_message_reasonings().clone());
            let _: bool = self
                .get_message_timelines()
                .set(target.get_message_timelines().clone());
            let _: bool = self
                .get_thread_call_records()
                .set(target.get_call_records().clone());
            let _: bool = self
                .get_task_charter()
                .set(target.get_task_charter().clone());
            let _: bool = self
                .get_coordination_metrics()
                .set(target.get_coordination_metrics().clone());
            let _: bool = self.get_expanded_call_ids().set(BTreeSet::new());
            let _: bool = self.get_expanded_call_group_ids().set(BTreeSet::new());
            let _: bool = self.get_selected_topology_node_id().set_if_changed(None);
            let persisted_queued: Vec<String> = target.get_queued_prompts().clone();
            self.hydrate_active_thread_live_signals(&target_id);
            if !self.is_thread_running(&target_id) && !persisted_queued.is_empty() {
                let _: bool = self.get_queued_user_prompts().set(persisted_queued);
            }
            self.restore_session_isolation(&target_id, Some(target));
            self.refresh_composer_telemetry();
            let _: bool = self
                .get_center_view()
                .set_if_changed(WorkspaceCenterView::Chat);
            let _: bool = self
                .get_active_plugin_view_id()
                .set_if_changed(VIEW_ID_CORE_CHAT.to_string());
            let _: bool = self
                .get_mobile_pane()
                .set_if_changed(MobileWorkspacePane::Chat);
            let _: bool = self
                .get_mobile_nav_key()
                .set_if_changed(MOBILE_TAB_CHAT.to_string());
            self.close_overlay(OverlayLayer::TabletHistoryDrawer);
            let ws_changed: bool = if !next_target.is_remote() {
                let target_ws: PathBuf = self.resolve_thread_local_workspace(Some(target));
                if self.get_engine().workspace_root() != target_ws {
                    let target_ws_str: String = target_ws.to_string_lossy().into_owned();
                    self.get_engine().set_workspace_root(target_ws);
                    let _: bool = self.get_workspace_path().set_if_changed(target_ws_str);
                    let _: bool = self.get_selected_file_path().set(None);
                    let _: bool = self.get_file_preview().set(None);
                    let _: bool = self.get_latest_diff().set(None);
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if prev_target != next_target || ws_changed {
                self.refresh_workspace_tree_async();
            }
            self.persist_threads_store_debounced();
        }
    }

    /// Renames a conversation thread in place when `new_title` is non-empty.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    /// - `&str` - Replacement thread title.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the target thread was found and renamed.
    pub fn rename_thread(&self, thread_id: &str, new_title: &str) -> bool {
        let clean_title: String = new_title
            .trim()
            .chars()
            .take(THREAD_TITLE_MAX_CHARS)
            .collect::<String>()
            .replace('\n', " ");
        if clean_title.is_empty() {
            return false;
        }
        let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        let Some(entry) = threads
            .iter_mut()
            .find(|item: &&mut AgentConversationThread| item.get_id().as_str() == thread_id)
        else {
            return false;
        };
        let _: &mut AgentConversationThread = entry.set_title(clean_title.clone());
        let _: bool = self.get_threads().set(threads);
        if self.get_active_thread_id().get_untracked().as_str() == thread_id {
            self.sync_active_thread_title(&clean_title);
        }
        self.persist_threads_store();
        true
    }

    /// Activates conversation history multi-select mode and pre-selects `initial_thread_id` when present in the current thread list.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier to pre-select upon entering multi-select mode.
    pub fn enter_history_multi_select(&self, initial_thread_id: &str) {
        let threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        let was_active: bool = self.get_history_multi_select().get_untracked();
        let mut selected: BTreeSet<String> = if was_active {
            self.get_history_selected_ids().get_untracked()
        } else {
            BTreeSet::new()
        };
        if threads
            .iter()
            .any(|item: &AgentConversationThread| item.get_id().as_str() == initial_thread_id)
        {
            let _: bool = selected.insert(initial_thread_id.to_string());
        }
        let _: bool = self.get_history_selected_ids().set_if_changed(selected);
        let _: bool = self.get_history_multi_select().set_if_changed(true);
    }

    /// Exits conversation history multi-select mode and clears all selected thread identifiers.
    pub fn exit_history_multi_select(&self) {
        let _: bool = self
            .get_history_selected_ids()
            .set_if_changed(BTreeSet::new());
        let _: bool = self.get_history_multi_select().set_if_changed(false);
    }

    /// Toggles selection of `thread_id` while staying in conversation history multi-select mode.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier to select or deselect.
    pub fn toggle_history_thread_selection(&self, thread_id: &str) {
        let mut selected: BTreeSet<String> = self.get_history_selected_ids().get_untracked();
        if selected.contains(thread_id) {
            let _: bool = selected.remove(thread_id);
        } else {
            let threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
            if threads
                .iter()
                .any(|item: &AgentConversationThread| item.get_id().as_str() == thread_id)
            {
                let _: bool = selected.insert(thread_id.to_string());
            }
        }
        let _: bool = self.get_history_selected_ids().set_if_changed(selected);
    }

    /// Toggles selecting all visible conversation threads or clearing the entire selection when all threads are already selected.
    pub fn toggle_history_select_all(&self) {
        let threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        let all_ids: BTreeSet<String> = threads
            .iter()
            .map(|item: &AgentConversationThread| item.get_id().clone())
            .collect();
        let current: BTreeSet<String> = self.get_history_selected_ids().get_untracked();
        let all_selected: bool =
            !all_ids.is_empty() && all_ids.iter().all(|id: &String| current.contains(id));
        let next_selected: BTreeSet<String> = if all_selected {
            BTreeSet::new()
        } else {
            all_ids
        };
        let _: bool = self
            .get_history_selected_ids()
            .set_if_changed(next_selected);
    }

    /// Deletes every matching conversation thread in `ids`, cancelling their active runs, purging runtime state, preserving a valid active thread, and persisting once cleanly.
    ///
    /// # Arguments
    ///
    /// - `&[String]` - Slice of conversation thread identifiers to delete.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of matching conversation threads removed.
    pub fn delete_threads_batch(&self, ids: &[String]) -> usize {
        let targets: BTreeSet<&str> = ids.iter().map(|id: &String| id.as_str()).collect();
        if targets.is_empty() {
            return 0;
        }
        self.adopt_legacy_test_llm_slot();
        let active_id: String = self.get_active_thread_id().get_untracked();
        let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        let mut removed_ids: Vec<String> = Vec::new();
        threads.retain(|item: &AgentConversationThread| {
            let item_id: &str = item.get_id().as_str();
            if targets.contains(item_id) {
                removed_ids.push(item_id.to_string());
                false
            } else {
                true
            }
        });
        let removed_count: usize = removed_ids.len();
        if removed_count == 0 {
            return 0;
        }
        let mut run_states: BTreeMap<String, ThreadSidebarRuntime> =
            self.get_thread_run_states().get_untracked();
        let mut selected: BTreeSet<String> = self.get_history_selected_ids().get_untracked();
        for removed_id in removed_ids.iter() {
            let _: u64 = self.bump_llm_generation_and_cancel_thread(removed_id);
            self.clear_pending_tool_resume_for_thread(removed_id);
            self.remove_session_isolation(removed_id);
            let _: Option<ThreadSidebarRuntime> = run_states.remove(removed_id.as_str());
            let _: bool = selected.remove(removed_id.as_str());
        }
        let _: bool = self.get_thread_run_states().set_if_changed(run_states);
        let _: bool = self.get_history_selected_ids().set_if_changed(selected);
        let _: bool = self.get_threads().set(threads.clone());
        let active_deleted: bool = removed_ids
            .iter()
            .any(|id: &String| id.as_str() == active_id.as_str());
        if threads.is_empty() {
            let _: String = self.create_new_thread();
        } else if active_deleted {
            if let Some(first) = threads.first() {
                self.select_thread(first.get_id());
            }
        } else {
            self.persist_threads_store();
        }
        removed_count
    }

    /// Deletes all currently selected conversation threads in history multi-select mode and exits multi-select mode cleanly after deletion.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of selected conversation threads deleted.
    pub fn delete_selected_history_threads(&self) -> usize {
        let selected_ids: Vec<String> = self
            .get_history_selected_ids()
            .get_untracked()
            .into_iter()
            .collect();
        if selected_ids.is_empty() {
            return 0;
        }
        let deleted: usize = self.delete_threads_batch(&selected_ids);
        self.exit_history_multi_select();
        deleted
    }

    /// Deletes a conversation thread by ID, cancelling ONLY that specific thread's active run and switching cleanly to another thread (or creating a fresh thread if the last one was deleted).
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier to remove.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching thread was removed.
    pub fn delete_thread(&self, thread_id: &str) -> bool {
        self.delete_threads_batch(&[thread_id.to_string()]) > 0
    }

    /// Switches the active center workbench view and keeps mobile navigation synchronized.
    ///
    /// # Arguments
    ///
    /// - `WorkspaceCenterView` - Target center workbench view.
    pub fn switch_center_view(&self, view: WorkspaceCenterView) {
        if view != WorkspaceCenterView::Chat {
            let _: bool = self.get_voice_notice().set_if_changed(String::new());
        }
        let _: bool = self.get_center_view().set_if_changed(view);
        let _: bool = self
            .get_active_plugin_view_id()
            .set_if_changed(view_id_for_center_view(view).to_string());
        let (pane, key): (MobileWorkspacePane, &str) = match view {
            WorkspaceCenterView::Chat => (MobileWorkspacePane::Chat, MOBILE_TAB_CHAT),
            WorkspaceCenterView::Schedules
            | WorkspaceCenterView::Terminal
            | WorkspaceCenterView::Swarm
            | WorkspaceCenterView::Skills => (MobileWorkspacePane::Tools, MOBILE_TAB_TOOLS),
        };
        let _: bool = self.get_mobile_pane().set_if_changed(pane);
        let _: bool = self.get_mobile_nav_key().set_if_changed(key.to_string());
        self.close_overlay(OverlayLayer::TabletHistoryDrawer);
    }

    /// Switches the active mobile bottom pane and synchronizes center workbench state.
    ///
    /// # Arguments
    ///
    /// - `&str` - Mobile tab key (`history`, `chat`, or `tools`).
    pub fn select_mobile_tab(&self, tab_key: &str) {
        let pane: MobileWorkspacePane = match tab_key {
            MOBILE_TAB_HISTORY => MobileWorkspacePane::History,
            MOBILE_TAB_TOOLS => {
                let cur: WorkspaceCenterView = self.get_center_view().get_untracked();
                if cur == WorkspaceCenterView::Chat {
                    let _: bool = self
                        .get_center_view()
                        .set_if_changed(WorkspaceCenterView::Terminal);
                }
                MobileWorkspacePane::Tools
            }
            _ => {
                let _: bool = self
                    .get_center_view()
                    .set_if_changed(WorkspaceCenterView::Chat);
                MobileWorkspacePane::Chat
            }
        };
        if pane != MobileWorkspacePane::Chat {
            let _: bool = self.get_voice_notice().set_if_changed(String::new());
        }
        let _: bool = self.get_mobile_pane().set_if_changed(pane);
        let _: bool = self
            .get_mobile_nav_key()
            .set_if_changed(tab_key.to_string());
    }

    /// Builds a candidate [`ModelProviderProfile`] from the current Model Configuration form signals.
    ///
    /// # Returns
    ///
    /// - `ModelProviderProfile` - Draft profile assembled from form inputs.
    #[must_use]
    pub fn draft_profile_from_form(&self) -> ModelProviderProfile {
        let wire_api: ProviderWireApi = match self.get_model_form_wire_idx().get_untracked() {
            1 => ProviderWireApi::OpenAiResponses,
            2 => ProviderWireApi::AnthropicMessages,
            3 => ProviderWireApi::GeminiGenerateContent,
            _ => ProviderWireApi::OpenAiChat,
        };
        let effort: ReasoningEffort = match self.get_model_form_effort_idx().get_untracked() {
            1 => ReasoningEffort::Low,
            2 => ReasoningEffort::Medium,
            3 => ReasoningEffort::High,
            _ => ReasoningEffort::Default,
        };
        let context_window: u32 = self
            .get_model_form_context_window()
            .get_untracked()
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|v: &u32| *v > 0)
            .unwrap_or(DEFAULT_MODEL_CONTEXT_WINDOW)
            .clamp(MIN_MODEL_CONTEXT_WINDOW, MAX_MODEL_CONTEXT_WINDOW);
        let max_tokens: u32 = self
            .get_model_form_max_tokens()
            .get_untracked()
            .trim()
            .parse::<u32>()
            .unwrap_or(DEFAULT_MODEL_MAX_TOKENS);
        let temperature: f32 = self
            .get_model_form_temperature()
            .get_untracked()
            .trim()
            .parse::<f32>()
            .unwrap_or(DEFAULT_MODEL_TEMPERATURE)
            .clamp(0.0, 2.0);
        let raw_id: String = self.get_model_form_id().get_untracked().trim().to_string();
        let raw_name: String = self
            .get_model_form_name()
            .get_untracked()
            .trim()
            .to_string();
        let effective_id: String = if raw_id.is_empty() {
            raw_name
                .to_ascii_lowercase()
                .chars()
                .map(|ch: char| {
                    if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                        ch
                    } else {
                        '-'
                    }
                })
                .collect()
        } else {
            raw_id
        };
        let mut profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
            effective_id,
            raw_name,
            wire_api,
            self.get_model_form_base_url()
                .get_untracked()
                .trim()
                .to_string(),
            self.get_model_form_api_key()
                .get_untracked()
                .trim()
                .to_string(),
            self.get_model_form_model_id()
                .get_untracked()
                .trim()
                .to_string(),
        );
        profile.set_context_window(context_window);
        profile.set_max_tokens(max_tokens);
        profile.set_temperature(temperature);
        profile.set_reasoning_effort(effort);
        profile.set_available_models(self.get_model_discovered_list().get_untracked());
        profile
    }

    /// Populates the custom model form from a quick-fill [`ProviderPresetSpec`].
    ///
    /// # Arguments
    ///
    /// - `&ProviderPresetSpec` - Selected provider preset template.
    pub fn apply_provider_preset(&self, preset: &ProviderPresetSpec) {
        let wire_idx: usize = match preset.get_wire_api() {
            ProviderWireApi::OpenAiChat => 0,
            ProviderWireApi::OpenAiResponses => 1,
            ProviderWireApi::AnthropicMessages => 2,
            ProviderWireApi::GeminiGenerateContent => 3,
        };
        let _: bool = self
            .get_model_form_id()
            .set_if_changed(preset.get_id().clone());
        let _: bool = self
            .get_model_form_name()
            .set_if_changed(preset.get_name().clone());
        let _: bool = self.get_model_form_wire_idx().set_if_changed(wire_idx);
        let _: bool = self
            .get_model_form_base_url()
            .set_if_changed(preset.get_base_url().clone());
        let _: bool = self.get_model_form_api_key().set_if_changed(String::new());
        let _: bool = self
            .get_model_form_model_id()
            .set_if_changed(preset.get_default_model_id().clone());
        let _: bool = self.get_model_discovered_list().set(Vec::new());
        let _: bool = self.get_model_status_notice().set_if_changed(format!(
            "Loaded preset: {} ({})",
            preset.get_name(),
            preset.get_wire_api().display_label()
        ));
    }

    /// Clears all Model Configuration editor inputs to empty strings and opens the editor form for creating a new provider profile.
    pub fn open_empty_model_form(&self) {
        let _: bool = self.get_model_form_id().set_if_changed(String::new());
        let _: bool = self.get_model_form_name().set_if_changed(String::new());
        let _: bool = self.get_model_form_wire_idx().set_if_changed(0);
        let _: bool = self.get_model_form_base_url().set_if_changed(String::new());
        let _: bool = self.get_model_form_api_key().set_if_changed(String::new());
        let _: bool = self.get_model_form_model_id().set_if_changed(String::new());
        let _: bool = self
            .get_model_form_context_window()
            .set_if_changed(String::new());
        let _: bool = self
            .get_model_form_max_tokens()
            .set_if_changed(String::new());
        let _: bool = self
            .get_model_form_temperature()
            .set_if_changed(String::new());
        let _: bool = self.get_model_form_effort_idx().set_if_changed(0);
        let _: bool = self.get_model_discovered_list().set(Vec::new());
        let _: bool = self.get_model_status_notice().set_if_changed(String::new());
        let _: bool = self.get_model_form_open().set_if_changed(true);
    }

    /// Closes the Model Configuration editor form and returns to the saved profiles list view.
    pub fn close_model_form(&self) {
        let _: bool = self.get_model_form_open().set_if_changed(false);
    }

    /// Loads an existing saved [`ModelProviderProfile`] into the Model Configuration editor form.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Saved profile to inspect or edit.
    pub fn load_profile_into_form(&self, profile: &ModelProviderProfile) {
        let wire_idx: usize = match profile.get_wire_api() {
            ProviderWireApi::OpenAiChat | ProviderWireApi::GeminiGenerateContent => 0,
            ProviderWireApi::OpenAiResponses => 1,
            ProviderWireApi::AnthropicMessages => 2,
        };
        let effort_idx: usize = match profile.get_reasoning_effort() {
            ReasoningEffort::Default => 0,
            ReasoningEffort::Low => 1,
            ReasoningEffort::Medium => 2,
            ReasoningEffort::High => 3,
        };
        let _: bool = self
            .get_model_form_id()
            .set_if_changed(profile.get_id().clone());
        let _: bool = self
            .get_model_form_name()
            .set_if_changed(profile.get_name().clone());
        let _: bool = self.get_model_form_wire_idx().set_if_changed(wire_idx);
        let _: bool = self
            .get_model_form_base_url()
            .set_if_changed(profile.get_base_url().clone());
        let _: bool = self
            .get_model_form_api_key()
            .set_if_changed(profile.get_api_key().clone());
        let _: bool = self
            .get_model_form_model_id()
            .set_if_changed(profile.get_model_id().clone());
        let ctx_win: u32 = if profile.get_context_window() > 0 {
            profile.get_context_window()
        } else {
            DEFAULT_MODEL_CONTEXT_WINDOW
        };
        let _: bool = self
            .get_model_form_context_window()
            .set_if_changed(ctx_win.to_string());
        let _: bool = self
            .get_model_form_max_tokens()
            .set_if_changed(profile.get_max_tokens().to_string());
        let _: bool = self
            .get_model_form_temperature()
            .set_if_changed(format!("{:.2}", profile.get_temperature()));
        let _: bool = self.get_model_form_effort_idx().set_if_changed(effort_idx);
        let _: bool = self
            .get_model_discovered_list()
            .set(profile.get_available_models().clone());
        let _: bool = self.get_model_form_open().set_if_changed(true);
    }

    /// Synchronizes `active_model` and `selected_model_idx` signals from `store` and persists to disk.
    ///
    /// # Arguments
    ///
    /// - `ModelConfigStore` - Updated model configuration store.
    fn commit_model_store(&self, store: ModelConfigStore) {
        let active_label: String = store
            .active_profile()
            .map(|p: &ModelProviderProfile| p.get_model_id().clone())
            .unwrap_or_else(|| MODEL_UNCONFIGURED_LABEL.to_string());
        let active_idx: usize = store
            .get_profiles()
            .iter()
            .position(|p: &ModelProviderProfile| {
                p.get_id().as_str() == store.get_active_profile_id().as_str()
            })
            .unwrap_or(0);
        let _: bool = self.get_active_model().set_if_changed(active_label);
        let _: bool = self.get_selected_model_idx().set_if_changed(active_idx);
        let _: bool = self.get_model_store().set(store);
        self.persist_unified_client_config();
        let redacted_store: ModelConfigStore = self.get_model_store().get_untracked();
        let has_custom_model_path: bool = {
            let Self {
                persistent_paths, ..
            } = self;
            persistent_paths.borrow().custom_model_config_path_override
        };
        if has_custom_model_path {
            let model_path: PathBuf = self.active_model_config_path();
            if let Err(err_msg) =
                ProviderStepResponse::save_model_config_store(&model_path, &redacted_store)
            {
                self.push_log(LogLevel::Error, LOG_SRC_MODEL, err_msg);
            }
        }
        if let Some(active) = redacted_store.active_profile() {
            let _: bool = self
                .get_model_form_api_key()
                .set_if_changed(active.get_api_key().clone());
        }
        self.sync_voice_engine_fallback_credentials();
        self.sync_pc_bridge_active_model();
        self.refresh_composer_telemetry();
    }

    /// Validates, saves, and activates the custom model profile currently entered in the editor form.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on save or validation error.
    pub fn save_model_form_and_activate(&self) -> Result<(), String> {
        let profile: ModelProviderProfile = self.draft_profile_from_form();
        let label: String = format!("{} ({})", profile.get_name(), profile.get_model_id());
        let mut store: ModelConfigStore = self.get_model_store().get_untracked();
        if let Err(err_msg) = store.upsert_profile(profile, true) {
            let _: bool = self
                .get_model_status_notice()
                .set_if_changed(err_msg.clone());
            return Err(err_msg);
        }
        self.commit_model_store(store);
        let msg: String = format!("Saved and activated custom model: {label}");
        let _: bool = self.get_model_status_notice().set_if_changed(msg.clone());
        self.push_log(LogLevel::Info, LOG_SRC_MODEL, msg);
        Ok(())
    }

    /// Activates an existing saved custom model profile by ID or name and persists the selection.
    ///
    /// # Arguments
    ///
    /// - `&str` - Profile ID or display name.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching profile was activated.
    pub fn select_model_profile(&self, query: &str) -> bool {
        let mut store: ModelConfigStore = self.get_model_store().get_untracked();
        if !store.select_profile(query) {
            return false;
        }
        if let Some(active) = store.active_profile().cloned() {
            self.load_profile_into_form(&active);
            let _: bool = self.get_model_status_notice().set_if_changed(format!(
                "Active model: {} ({})",
                active.get_name(),
                active.get_model_id()
            ));
        }
        self.commit_model_store(store);
        true
    }

    /// Deletes a saved custom model profile by ID, syncs the editor form to the next active profile, and persists the updated configuration store.
    ///
    /// # Arguments
    ///
    /// - `&str` - Profile ID to remove.
    pub fn delete_model_profile(&self, profile_id: &str) {
        let mut store: ModelConfigStore = self.get_model_store().get_untracked();
        if store.remove_profile(profile_id) {
            if let Some(next_active) = store.active_profile().cloned() {
                self.load_profile_into_form(&next_active);
            } else {
                let _: bool = self.get_model_form_id().set_if_changed(String::new());
                let _: bool = self.get_model_form_name().set_if_changed(String::new());
                let _: bool = self.get_model_form_model_id().set_if_changed(String::new());
                let _: bool = self
                    .get_model_form_context_window()
                    .set_if_changed(DEFAULT_MODEL_CONTEXT_WINDOW.to_string());
                let _: bool = self.get_model_discovered_list().set(Vec::new());
            }
            self.commit_model_store(store);
            let _: bool = self
                .get_model_status_notice()
                .set_if_changed(format!("Deleted model profile `{profile_id}`."));
        }
    }

    /// Queries the upstream provider `/models` endpoint asynchronously without blocking the UI thread and populates selectable model chips.
    pub fn fetch_models_from_form(&self) {
        let mut profile: ModelProviderProfile = self.draft_profile_from_form();
        let resolved_key: String = self.resolve_runtime_secret(profile.get_api_key());
        profile.set_api_key(resolved_key);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let base_url: String = profile.normalized_base_url();
            let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
            {
                let Self {
                    pending_voice_rxs, ..
                } = self;
                pending_voice_rxs.borrow_mut().push(rx);
            }
            let _: bool = self.get_voice_busy().set_if_changed(true);
            let _: bool = self
                .get_model_status_notice()
                .set_if_changed(MSG_MODEL_FETCHING.to_string());
            let _: JoinHandle<()> = spawn(move || {
                let outcome: Result<Vec<String>, String> =
                    ProviderStepResponse::fetch_provider_models(&profile);
                let _: Result<(), _> =
                    tx.send(VoiceAsyncEvent::ModelDiscoveryFinished { base_url, outcome });
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            web_fetch_models_async(self.clone(), profile);
        }
    }

    /// Tests connectivity and authentication asynchronously against the current form's custom provider endpoint without freezing the UI thread.
    pub fn test_connection_from_form(&self) {
        let mut profile: ModelProviderProfile = self.draft_profile_from_form();
        let resolved_key: String = self.resolve_runtime_secret(profile.get_api_key());
        profile.set_api_key(resolved_key);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
            {
                let Self {
                    pending_voice_rxs, ..
                } = self;
                pending_voice_rxs.borrow_mut().push(rx);
            }
            let _: bool = self.get_voice_busy().set_if_changed(true);
            let _: bool = self
                .get_model_status_notice()
                .set_if_changed(MSG_MODEL_TESTING.to_string());
            let _: JoinHandle<()> = spawn(move || {
                let probe: ModelConnectionTestResult =
                    ProviderStepResponse::test_provider_connection(&profile);
                let _: Result<(), _> = tx.send(VoiceAsyncEvent::ModelConnectionTested(probe));
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            web_test_connection_async(self.clone(), profile);
        }
    }

    /// Imports custom model providers discovered in local `~/.codex/config.toml`, `~/.config/opencode/opencode.json`, and `~/.cline/data/settings/providers.json`.
    pub fn import_local_agent_configs(&self) {
        let home_dir: Option<PathBuf> = self
            .active_persistent_home_dir()
            .or_else(AgentConfigStore::resolve_persistent_home_dir);
        let Some(home) = home_dir else {
            let _: bool = self
                .get_model_status_notice()
                .set_if_changed(ERR_IMPORT_HOME_UNAVAILABLE.to_string());
            return;
        };
        let discovered: Vec<ModelProviderProfile> =
            ProviderStepResponse::import_external_agent_model_configs(&home);
        if discovered.is_empty() {
            let _: bool = self
                .get_model_status_notice()
                .set_if_changed(MSG_IMPORT_NO_PROVIDERS.to_string());
            return;
        }
        let imported_count: usize = discovered.len();
        let mut store: ModelConfigStore = self.get_model_store().get_untracked();
        for profile in discovered.into_iter() {
            let _: Result<(), String> = store.upsert_profile(profile, false);
        }
        if let Some(active) = store.active_profile().cloned() {
            self.load_profile_into_form(&active);
        }
        self.commit_model_store(store);
        let msg: String = format!(
            "Imported {imported_count} custom model profile(s) from local Codex/OpenCode/Cline configs."
        );
        let _: bool = self.get_model_status_notice().set_if_changed(msg.clone());
        self.push_log(LogLevel::Info, LOG_SRC_MODEL, msg);
    }

    /// Builds ordered model profile labels for the bottom `EuvChatComposer` dropdown.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Display labels of configured custom models (or a setup prompt if empty).
    #[must_use]
    pub fn composer_model_labels(&self) -> Vec<String> {
        let store: ModelConfigStore = self.get_model_store().get_untracked();
        if store.get_profiles().is_empty() {
            return vec![MODEL_UNCONFIGURED_LABEL.to_string()];
        }
        store
            .get_profiles()
            .iter()
            .map(|p: &ModelProviderProfile| format!("{} · {}", p.get_name(), p.get_model_id()))
            .collect()
    }

    /// Formats an elapsed duration in whole seconds into a compact sidebar badge string (`0s`, `12s`, `1m 05s`).
    ///
    /// # Arguments
    ///
    /// - `u64` - Elapsed duration in whole seconds.
    ///
    /// # Returns
    ///
    /// - `String` - Compact formatted duration string.
    #[must_use]
    pub fn format_elapsed_compact(secs: u64) -> String {
        format_elapsed_compact(secs)
    }

    /// Returns `true` when at least one conversation thread currently has an in-flight background LLM stream.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while any foreground or background thread is actively running.
    #[must_use]
    pub fn has_any_running_thread(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                active_thread_runs,
                pending_llm_rx,
                ..
            } = self;
            !active_thread_runs.borrow().is_empty() || pending_llm_rx.borrow().is_some()
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self {
                web_active_thread_runs,
                ..
            } = self;
            !web_active_thread_runs.borrow().is_empty()
        }
    }

    /// Returns `true` when any background voice, download, model discovery, or A2A async receiver channel is still open.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one async receiver channel is pending.
    #[must_use]
    fn has_pending_voice_async_channels(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                pending_voice_rxs, ..
            } = self;
            !pending_voice_rxs.borrow().is_empty()
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }

    /// Returns `true` when ANY background agent LLM turn, voice model/runtime download, speech synthesis/capture, scheduled task execution, sub-agent task, or A2A/model async probe is currently active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while lightweight background polling must stay active even when unfocused or minimized.
    #[must_use]
    pub fn has_active_background_work(&self) -> bool {
        let has_dynamic_fetches: bool = {
            #[cfg(not(target_arch = "wasm32"))]
            {
                let Self {
                    pending_dynamic_fetches,
                    ..
                } = self;
                !pending_dynamic_fetches.borrow().is_empty()
            }
            #[cfg(target_arch = "wasm32")]
            {
                false
            }
        };
        let has_threads_dirty: bool = {
            let Self {
                threads_persist_dirty,
                ..
            } = self;
            threads_persist_dirty.get()
        };
        let has_pending_io: bool = {
            #[cfg(not(target_arch = "wasm32"))]
            {
                let Self {
                    workspace_tree_refresh_rx,
                    remote_events_poll_rx,
                    pending_computer_use_rx,
                    ..
                } = self;
                workspace_tree_refresh_rx.borrow().is_some()
                    || remote_events_poll_rx.borrow().is_some()
                    || pending_computer_use_rx.borrow().is_some()
            }
            #[cfg(target_arch = "wasm32")]
            {
                false
            }
        };
        let loop_due_now: bool = match self.get_chat_execution_mode().get_untracked() {
            ChatExecutionMode::Loop {
                next_tick_epoch_secs,
                ..
            } => next_tick_epoch_secs == 0 || current_epoch_secs() >= next_tick_epoch_secs,
            _ => false,
        };
        self.has_any_running_thread()
            || has_dynamic_fetches
            || has_threads_dirty
            || has_pending_io
            || self
                .get_voice_downloading_model_id()
                .get_untracked()
                .is_some()
            || self.get_voice_busy().get_untracked()
            || self.get_voice_is_recording().get_untracked()
            || self.get_voice_is_speaking().get_untracked()
            || self.has_pending_voice_async_channels()
            || self.get_voice_call_open().get_untracked()
            || self.has_any_voice_call()
            || self.get_camera_active().get_untracked()
            || self.get_screen_share_active().get_untracked()
            || loop_due_now
            || self.schedule_engine().running_count() > 0
            || self.subagent_scheduler().active_task_count() > 0
            || self.get_peer_connection().get_untracked().get_connected()
    }

    /// Returns milliseconds remaining until the next `/loop` execution tick when scheduled in the future, or `None` when not waiting on a loop timer.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Delay in milliseconds until the next `/loop` tick, or `None` when inactive.
    #[must_use]
    pub fn next_chat_loop_delay_ms(&self) -> Option<u64> {
        let ChatExecutionMode::Loop {
            next_tick_epoch_secs,
            ..
        } = self.get_chat_execution_mode().get_untracked()
        else {
            return None;
        };
        if next_tick_epoch_secs == 0 {
            return Some(0);
        }
        Some(
            next_tick_epoch_secs
                .saturating_sub(current_epoch_secs())
                .saturating_mul(1_000),
        )
    }

    /// Immediately drains all pending background LLM, voice, download, schedule, plugin, sub-agent, and remote-peer events upon foreground resume and re-syncs all active UI signals so the first foreground frame is guaranteed fresh.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when any state or UI signal changed during foreground synchronization.
    pub fn on_foreground_resume(&self) -> bool {
        Context::notify_frame_needed();
        self.run_deferred_post_frame1_init();
        let mut changed: bool = false;
        if self.poll_client_control_requests() {
            changed = true;
        }
        if self.poll_live_config_hot_reload() {
            changed = true;
        }
        if self.poll_pending_llm_turn() {
            changed = true;
        }
        if self.poll_chat_loop_mode() {
            changed = true;
        }
        if self.poll_voice_events() {
            changed = true;
        }
        if self.poll_voice_call() {
            changed = true;
        }
        if self.poll_scheduled_tasks() {
            changed = true;
        }
        if self.poll_plugin_background_ticks() {
            changed = true;
        }
        if self.poll_pending_computer_use() {
            changed = true;
        }
        if self.poll_async_subagents() {
            changed = true;
        }
        if self.poll_live_vision_capture() {
            changed = true;
        }
        if self.get_peer_connection().get_untracked().get_connected()
            && self.poll_remote_events() > 0
        {
            changed = true;
        }
        if self.refresh_thread_run_timers() {
            changed = true;
        }
        let active_id: String = self.get_active_thread_id().get_untracked();
        self.hydrate_active_thread_live_signals(&active_id);
        self.refresh_composer_telemetry();
        changed
    }

    /// Returns `true` when the specific `thread_id` currently has an active in-flight LLM stream.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier to check.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if `thread_id` is actively running.
    #[must_use]
    pub fn is_thread_running(&self, thread_id: &str) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.adopt_legacy_test_llm_slot();
            let Self {
                active_thread_runs, ..
            } = self;
            active_thread_runs.borrow().contains_key(thread_id)
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: &str = thread_id;
            false
        }
    }

    /// Returns the latest reactive [`ThreadSidebarRuntime`] snapshot for `thread_id` (defaulting to `Idle`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `ThreadSidebarRuntime` - Current sidebar lifecycle state and elapsed timer snapshot.
    #[must_use]
    pub fn thread_runtime_state(&self, thread_id: &str) -> ThreadSidebarRuntime {
        self.get_thread_run_states()
            .get_untracked()
            .get(thread_id)
            .cloned()
            .unwrap_or_default()
    }

    /// Returns the persisted model thinking/reasoning text associated with `message_id` in the active thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Stable assistant chat message identifier.
    ///
    /// # Returns
    ///
    /// - `String` - Persisted reasoning trace or empty string when absent.
    #[must_use]
    pub fn message_reasoning_for(&self, message_id: &str) -> String {
        self.get_message_reasonings()
            .get_untracked()
            .get(message_id)
            .cloned()
            .unwrap_or_default()
    }

    /// Returns the persisted chronological [`ChatTimelineSegment`] sequence associated with `message_id` in the active thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Stable assistant chat message identifier.
    ///
    /// # Returns
    ///
    /// - `Vec<ChatTimelineSegment>` - Chronological timeline segments or empty list when absent.
    #[must_use]
    pub fn message_timeline_for(&self, message_id: &str) -> Vec<ChatTimelineSegment> {
        self.get_message_timelines()
            .get_untracked()
            .get(message_id)
            .cloned()
            .unwrap_or_default()
    }

    /// Updates a single thread's [`ThreadSidebarRuntime`] entry in `thread_run_states` and mirrors terminal metadata onto `threads`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    /// - `ThreadSidebarRuntime` - Next sidebar runtime status snapshot.
    fn set_thread_run_state(&self, thread_id: &str, runtime: ThreadSidebarRuntime) {
        let next_status: ThreadRunStatus = runtime.get_status();
        let next_secs: u64 = runtime.get_elapsed_secs();
        let unchanged_active: bool = next_status.is_active()
            && self.get_thread_run_states().with_ref(
                |states: &BTreeMap<String, ThreadSidebarRuntime>| {
                    states.get(thread_id) == Some(&runtime)
                },
            );
        if unchanged_active {
            return;
        }
        let mut states: BTreeMap<String, ThreadSidebarRuntime> =
            self.get_thread_run_states().get_untracked();
        let prev_status: Option<ThreadRunStatus> = states
            .get(thread_id)
            .map(|item: &ThreadSidebarRuntime| item.get_status());
        let _: Option<ThreadSidebarRuntime> = states.insert(thread_id.to_string(), runtime);
        let _: bool = self.get_thread_run_states().set_if_changed(states);
        if prev_status != Some(next_status) || !next_status.is_active() {
            let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
            let mut changed_thread: bool = false;
            if let Some(entry) = threads
                .iter_mut()
                .find(|item: &&mut AgentConversationThread| item.get_id().as_str() == thread_id)
                && (entry.get_last_run_status() != next_status
                    || entry.get_last_run_duration_secs() != next_secs)
            {
                let _: &mut AgentConversationThread = entry
                    .set_last_run_status(next_status)
                    .set_last_run_duration_secs(next_secs);
                changed_thread = true;
            }
            if changed_thread {
                let _: bool = self.get_threads().set(threads);
            }
        }
    }

    /// Refreshes live 1-second ticking elapsed timers in `thread_run_states` for all currently running threads without causing idle redraws.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one running thread's elapsed seconds or sidebar runtime changed.
    pub fn refresh_thread_run_timers(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let snapshots: Vec<(String, u64, String)> = {
                let Self {
                    active_thread_runs, ..
                } = self;
                active_thread_runs
                    .borrow()
                    .iter()
                    .map(|(tid, run): (&String, &ActiveThreadRun)| {
                        (
                            tid.clone(),
                            run.get_started_at().elapsed().as_secs(),
                            run.get_active_tool_hint().clone(),
                        )
                    })
                    .collect()
            };
            if snapshots.is_empty() {
                return false;
            }
            let any_changed: bool = self.get_thread_run_states().with_ref(
                |states: &BTreeMap<String, ThreadSidebarRuntime>| {
                    snapshots
                        .iter()
                        .any(|(tid, elapsed_secs, hint): &(String, u64, String)| {
                            states.get(tid).is_none_or(|cur: &ThreadSidebarRuntime| {
                                cur.get_status() != ThreadRunStatus::Running
                                    || cur.get_elapsed_secs() != *elapsed_secs
                                    || cur.get_pending_approval_count() != 0
                                    || cur.get_active_tool_hint().as_str() != hint.as_str()
                            })
                        })
                },
            );
            if !any_changed {
                return false;
            }
            let mut states: BTreeMap<String, ThreadSidebarRuntime> =
                self.get_thread_run_states().get_untracked();
            for (tid, elapsed_secs, hint) in snapshots.into_iter() {
                let next_rt: ThreadSidebarRuntime =
                    ThreadSidebarRuntime::new(ThreadRunStatus::Running, elapsed_secs, 0, hint);
                let _: Option<ThreadSidebarRuntime> = states.insert(tid, next_rt);
            }
            let _: bool = self.get_thread_run_states().set_if_changed(states);
            if self.get_composer_streaming().get_untracked() {
                self.refresh_composer_telemetry();
            }
            true
        }
    }

    /// Adopts any legacy test-injected receiver in `pending_llm_rx` / `llm_cancel_flag` into `active_thread_runs` for the active thread.
    #[cfg(not(target_arch = "wasm32"))]
    fn adopt_legacy_test_llm_slot(&self) {
        let adopted: Option<(u64, Receiver<LlmStreamEvent>, Arc<AtomicBool>)> = {
            let Self {
                pending_llm_rx,
                llm_cancel_flag,
                ..
            } = self;
            let maybe_rx: Option<(u64, Receiver<LlmStreamEvent>)> =
                pending_llm_rx.borrow_mut().take();
            let maybe_flag: Option<Arc<AtomicBool>> = llm_cancel_flag.borrow_mut().take();
            maybe_rx.map(|(gen_id, rx): (u64, Receiver<LlmStreamEvent>)| {
                let flag: Arc<AtomicBool> =
                    maybe_flag.unwrap_or_else(|| Arc::new(AtomicBool::new(false)));
                (gen_id, rx, flag)
            })
        };
        if let Some((gen_id, rx, cancel_flag)) = adopted {
            let active_id: String = self.get_active_thread_id().get_untracked();
            let author: String = self.get_streaming_msg_author().get_untracked();
            let text: String = self.get_streaming_msg_content().get_untracked();
            let reasoning: String = self.get_streaming_reasoning_content().get_untracked();
            let live_calls: Vec<AgentCallRecord> =
                self.get_streaming_call_records().get_untracked();
            let live_dyn_blocks: Vec<DynamicUiBlock> =
                self.get_streaming_dynamic_blocks().get_untracked();
            let live_timeline: Vec<ChatTimelineSegment> =
                self.get_streaming_timeline().get_untracked();
            let queued: Vec<String> = self.get_queued_user_prompts().get_untracked();
            let active_model: String = self.get_active_model().get_untracked();
            let run: ActiveThreadRun = ActiveThreadRun {
                generation: gen_id,
                rx,
                cancel_flag,
                started_at: Instant::now(),
                streaming_author: author,
                streaming_text: text,
                streaming_reasoning: reasoning,
                live_call_records: live_calls,
                streaming_dynamic_blocks: live_dyn_blocks,
                live_timeline,
                client_control_rx: None,
                queued_prompts: queued,
                active_tool_hint: THREAD_RUN_HINT_STARTING.to_string(),
                provider_name: ANALYTICS_FALLBACK_MODEL_ID.to_string(),
                model_id: active_model,
                voice_call_bound: false,
            };
            {
                let Self {
                    active_thread_runs, ..
                } = self;
                let _: Option<ActiveThreadRun> = active_thread_runs
                    .borrow_mut()
                    .insert(active_id.clone(), run);
            }
            self.set_thread_run_state(
                &active_id,
                ThreadSidebarRuntime::new(
                    ThreadRunStatus::Running,
                    0,
                    0,
                    THREAD_RUN_HINT_STARTING.to_string(),
                ),
            );
        }
    }

    /// No-op legacy slot adoption stub on WebAssembly targets.
    #[cfg(target_arch = "wasm32")]
    fn adopt_legacy_test_llm_slot(&self) {}

    /// Hydrates the active thread's live streaming UI signals (`composer_streaming`, `streaming_msg_*`, `streaming_reasoning_content`, `streaming_call_records`, `queued_user_prompts`) from `active_thread_runs`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Newly selected active conversation thread identifier.
    fn hydrate_active_thread_live_signals(&self, thread_id: &str) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let live_snap: Option<ActiveThreadLiveSnapshot> = {
                let Self {
                    active_thread_runs, ..
                } = self;
                active_thread_runs
                    .borrow()
                    .get(thread_id)
                    .map(|run: &ActiveThreadRun| {
                        (
                            run.get_streaming_author().clone(),
                            run.get_streaming_text().clone(),
                            run.get_streaming_reasoning().clone(),
                            run.get_live_call_records().clone(),
                            run.get_queued_prompts().clone(),
                            run.get_streaming_dynamic_blocks().clone(),
                            run.get_live_timeline().clone(),
                        )
                    })
            };
            if let Some((author, text, reasoning, live_calls, queued, live_blocks, live_timeline)) =
                live_snap
            {
                let _: bool = self.get_composer_streaming().set_if_changed(true);
                let _: bool = self.get_streaming_msg_author().set_if_changed(author);
                let _: bool = self.get_streaming_msg_content().set_if_changed(text);
                let _: bool = self
                    .get_streaming_reasoning_content()
                    .set_if_changed(reasoning);
                let _: bool = self.get_streaming_call_records().set(live_calls);
                let _: bool = self.get_streaming_dynamic_blocks().set(live_blocks);
                let _: bool = self.get_streaming_timeline().set(live_timeline);
                let _: bool = self.get_queued_user_prompts().set(queued);
                return;
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let live_snap: Option<ActiveThreadLiveSnapshot> = {
                let Self {
                    web_active_thread_runs,
                    ..
                } = self;
                web_active_thread_runs
                    .borrow()
                    .get(thread_id)
                    .map(|run: &WebActiveThreadRun| {
                        (
                            run.get_streaming_author().clone(),
                            run.get_streaming_text().clone(),
                            run.get_streaming_reasoning().clone(),
                            run.get_live_call_records().clone(),
                            run.get_queued_prompts().clone(),
                            run.get_streaming_dynamic_blocks().clone(),
                            run.get_live_timeline().clone(),
                        )
                    })
            };
            if let Some((author, text, reasoning, live_calls, queued, live_blocks, live_timeline)) =
                live_snap
            {
                let _: bool = self.get_composer_streaming().set_if_changed(true);
                let _: bool = self.get_streaming_msg_author().set_if_changed(author);
                let _: bool = self.get_streaming_msg_content().set_if_changed(text);
                let _: bool = self
                    .get_streaming_reasoning_content()
                    .set_if_changed(reasoning);
                let _: bool = self.get_streaming_call_records().set(live_calls);
                let _: bool = self.get_streaming_dynamic_blocks().set(live_blocks);
                let _: bool = self.get_streaming_timeline().set(live_timeline);
                let _: bool = self.get_queued_user_prompts().set(queued);
                return;
            }
        }
        let _: bool = self.get_composer_streaming().set_if_changed(false);
        let _: bool = self
            .get_streaming_msg_author()
            .set_if_changed(CHAT_AUTHOR_CLIENT.to_string());
        let _: bool = self
            .get_streaming_msg_content()
            .set_if_changed(String::new());
        let _: bool = self
            .get_streaming_reasoning_content()
            .set_if_changed(String::new());
        let _: bool = self.get_streaming_call_records().set(Vec::new());
        let _: bool = self.get_streaming_dynamic_blocks().set(Vec::new());
        let _: bool = self.get_streaming_timeline().set(Vec::new());
        let _: bool = self.get_queued_user_prompts().set(Vec::new());
    }

    /// Increments the monotonic LLM generation counter and cooperatively cancels/detaches ONLY `thread_id`'s active worker without disturbing any other running thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier whose in-flight worker should be cancelled and detached.
    ///
    /// # Returns
    ///
    /// - `u64` - Newly allocated monotonic LLM generation counter.
    fn bump_llm_generation_and_cancel_thread(&self, thread_id: &str) -> u64 {
        self.adopt_legacy_test_llm_slot();
        let next_gen: u64 = self.get_active_llm_generation().get().wrapping_add(1);
        self.get_active_llm_generation().set(next_gen);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let removed: Option<ActiveThreadRun> = {
                let Self {
                    active_thread_runs, ..
                } = self;
                active_thread_runs.borrow_mut().remove(thread_id)
            };
            if let Some(run) = removed {
                run.get_cancel_flag().store(true, Ordering::Release);
                self.dispatch_remote_chat_cancel_async(thread_id);
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let removed: Option<WebActiveThreadRun> = {
                let Self {
                    web_active_thread_runs,
                    ..
                } = self;
                web_active_thread_runs.borrow_mut().remove(thread_id)
            };
            if let Some(run) = removed {
                run.get_cancel_flag().set(true);
                run.get_abort_controller().abort();
                if let Some(peer) = run.try_get_remote_peer().clone() {
                    web_dispatch_remote_chat_cancel(peer, thread_id.to_string());
                }
            }
        }
        next_gen
    }

    /// Updates the persisted send dispatch scheduling policy (`Queue` vs `Interrupt`) applied when submitting prompts during an active stream.
    ///
    /// # Arguments
    ///
    /// - `SendDispatchMode` - Target send dispatch scheduling policy.
    pub fn set_send_dispatch_mode(&self, mode: SendDispatchMode) {
        let mut prefs: UserPreferences = self.get_user_preferences().get_untracked();
        let _: &mut UserPreferences = prefs.set_send_dispatch_mode(mode);
        let clean: UserPreferences = prefs.sanitized();
        let _: bool = self.get_user_preferences().set_if_changed(clean);
        self.persist_unified_client_config();
        let mode_label: &str = match mode {
            SendDispatchMode::Queue => SENDMODE_LABEL_QUEUE,
            SendDispatchMode::Interrupt => SENDMODE_LABEL_INTERRUPT,
        };
        let _: bool = self
            .get_status_banner()
            .set_if_changed(format!("Send dispatch mode: {mode_label}"));
    }

    /// Toggles the persisted send dispatch scheduling policy between `Queue` and `Interrupt`.
    ///
    /// # Returns
    ///
    /// - `SendDispatchMode` - Newly activated send dispatch policy.
    pub fn toggle_send_dispatch_mode(&self) -> SendDispatchMode {
        let current: SendDispatchMode = self
            .get_user_preferences()
            .get_untracked()
            .get_send_dispatch_mode();
        let next: SendDispatchMode = match current {
            SendDispatchMode::Queue => SendDispatchMode::Interrupt,
            SendDispatchMode::Interrupt => SendDispatchMode::Queue,
        };
        self.set_send_dispatch_mode(next);
        next
    }

    /// Clears all pending queued user prompts waiting behind the active thread's running LLM stream.
    pub fn clear_queued_user_prompts(&self) {
        let active_id: String = self.get_active_thread_id().get_untracked();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                active_thread_runs, ..
            } = self;
            if let Ok(mut runs) = active_thread_runs.try_borrow_mut()
                && let Some(run) = runs.get_mut(&active_id)
            {
                run.get_mut_queued_prompts().clear();
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self {
                web_active_thread_runs,
                ..
            } = self;
            if let Ok(mut runs) = web_active_thread_runs.try_borrow_mut()
                && let Some(run) = runs.get_mut(&active_id)
            {
                run.get_mut_queued_prompts().clear();
            }
        }
        let _: bool = self.get_queued_user_prompts().set(Vec::new());
    }

    /// Regenerates an assistant response (or retries from a specific user message) on the active thread without disturbing background threads, pruning truncated turns/blocks/reasonings and re-dispatching from the preceding user prompt.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target chat message identifier clicked for retry/regenerate.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the target turn was located and re-dispatched; `false` if invalid or lacking a preceding user prompt.
    pub fn regenerate_message(&self, message_id: &str) -> bool {
        let target_id: &str = message_id.trim();
        if target_id.is_empty() {
            return false;
        }
        let active_id: String = self.get_active_thread_id().get_untracked();
        let mut messages: Vec<ChatMessageData> = self.get_chat_messages().get_untracked();
        let Some(target_idx) = messages
            .iter()
            .position(|msg: &ChatMessageData| msg.get_id().as_str() == target_id)
        else {
            return false;
        };
        if is_subagent_dispatched_message(&messages[target_idx]) {
            return false;
        }
        let keep_len: usize = match messages[target_idx].get_role() {
            ChatRole::Assistant => {
                let mut walk: usize = target_idx;
                while walk > 0 && messages[walk - 1].get_role() != ChatRole::User {
                    walk -= 1;
                }
                if walk == 0 {
                    return false;
                }
                walk
            }
            ChatRole::User => target_idx + 1,
            ChatRole::System => return false,
        };
        let fallback_prompt: String = messages[..keep_len]
            .iter()
            .rev()
            .find(|msg: &&ChatMessageData| msg.get_role() == ChatRole::User)
            .map(|msg: &ChatMessageData| msg.get_content().clone())
            .unwrap_or_default();
        if fallback_prompt.trim().is_empty() {
            return false;
        }
        let _: u64 = self.bump_llm_generation_and_cancel_thread(&active_id);
        self.clear_pending_tool_resume_for_thread(&active_id);
        let _: bool = self
            .get_streaming_msg_content()
            .set_if_changed(String::new());
        let _: bool = self
            .get_streaming_reasoning_content()
            .set_if_changed(String::new());
        let _: bool = self.get_streaming_call_records().set(Vec::new());
        let _: bool = self.get_streaming_dynamic_blocks().set(Vec::new());
        let _: bool = self.get_streaming_timeline().set(Vec::new());
        let _: bool = self.get_composer_streaming().set_if_changed(false);
        let removed_ids: Vec<String> = messages[keep_len..]
            .iter()
            .map(|msg: &ChatMessageData| msg.get_id().clone())
            .collect();
        messages.truncate(keep_len);
        let mut blocks_map: BTreeMap<String, Vec<DynamicUiBlock>> =
            self.get_message_blocks().get_untracked();
        let mut reasonings_map: BTreeMap<String, String> =
            self.get_message_reasonings().get_untracked();
        let mut timelines_map: BTreeMap<String, Vec<ChatTimelineSegment>> =
            self.get_message_timelines().get_untracked();
        for removed_id in removed_ids.iter() {
            let _: Option<Vec<DynamicUiBlock>> = blocks_map.remove(removed_id);
            let _: Option<String> = reasonings_map.remove(removed_id);
            let _: Option<Vec<ChatTimelineSegment>> = timelines_map.remove(removed_id);
        }
        let mut rebuilt_dyn: Vec<DynamicUiBlock> = Vec::new();
        for msg in messages.iter() {
            if let Some(msg_blks) = blocks_map.get(msg.get_id()) {
                rebuilt_dyn.extend(msg_blks.iter().cloned());
            }
        }
        let _: bool = self.get_chat_messages().set(messages);
        let _: bool = self.get_message_blocks().set(blocks_map);
        let _: bool = self.get_message_reasonings().set(reasonings_map);
        let _: bool = self.get_message_timelines().set(timelines_map);
        let _: bool = self.get_dynamic_blocks().set(rebuilt_dyn);
        self.sync_active_thread_snapshot();
        let _: bool = self
            .get_status_banner()
            .set_if_changed(MSG_REGENERATING_TURN.to_string());
        let store: ModelConfigStore = self.get_model_store().get_untracked();
        if !self.thread_execution_target(&active_id).is_remote() && store.active_profile().is_none()
        {
            let action: DynamicUiBlock = DynamicUiBlock::ActionPanel {
                title: MSG_NO_MODEL_TITLE.to_string(),
                subtitle: MSG_NO_MODEL_DESC.to_string(),
                actions: vec![DynamicActionItem::new(
                    BTN_CONFIGURE_MODEL_NOW.to_string(),
                    CMD_MODELS.to_string(),
                    DynamicButtonVariant::Primary,
                )],
            };
            self.push_chat_turn(
                ChatRole::Assistant,
                CHAT_AUTHOR_CLIENT,
                MSG_NO_MODEL_DESC.to_string(),
                vec![action],
            );
            return true;
        }
        self.spawn_llm_turn_for_thread(&active_id, &fallback_prompt, Vec::new());
        true
    }

    /// Retries a failed or completed turn cleanly from its preceding user prompt without pushing a duplicate user message.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional target message ID; when omitted, retries the latest message in the active thread.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a preceding user prompt was located and re-dispatched.
    pub fn retry_failed_turn(&self, message_id: Option<&str>) -> bool {
        if let Some(explicit_id) = message_id.map(str::trim).filter(|s: &&str| !s.is_empty())
            && self.regenerate_message(explicit_id)
        {
            return true;
        }
        let messages: Vec<ChatMessageData> = self.get_chat_messages().get_untracked();
        if let Some(last_msg) = messages.last()
            && self.regenerate_message(last_msg.get_id().as_str())
        {
            return true;
        }
        let _: bool = self
            .get_status_banner()
            .set_if_changed(MSG_RETRY_NO_FAILED_TURN.to_string());
        false
    }

    /// Marks any in-flight `Running` or `AwaitingApproval` call records inside `records` as `Cancelled`.
    ///
    /// # Arguments
    ///
    /// - `&mut [AgentCallRecord]` - Mutable call record slice to sanitize on user cancellation or voice barge-in.
    fn mark_in_flight_calls_cancelled(records: &mut [AgentCallRecord]) {
        for rec in records.iter_mut() {
            if matches!(
                rec.get_status(),
                AgentCallStatus::Running | AgentCallStatus::AwaitingApproval
            ) {
                let _: &mut AgentCallRecord = rec.set_status(AgentCallStatus::Cancelled);
                if rec.get_output_text().trim().is_empty() {
                    let _: &mut AgentCallRecord =
                        rec.set_output_text(MSG_CALL_CANCELLED_BY_USER.to_string());
                }
            }
        }
    }

    /// Persists any non-empty partial streamed assistant reply, reasoning, calls, and timeline for a cancelled turn onto `thread_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Client state reference.
    /// - `&str` - Target conversation thread identifier.
    /// - `(String, String, String)` - Partial `(author, content, reasoning)` strings.
    /// - `CancelledRunRichParts` - Partial call records, dynamic UI blocks, and timeline segments.
    fn persist_cancelled_turn_partial(
        &self,
        thread_id: &str,
        text_parts: (String, String, String),
        rich_parts: CancelledRunRichParts,
    ) {
        let (streaming_author, streaming_text, streaming_reasoning): (String, String, String) =
            text_parts;
        let (live_call_records, streaming_dynamic_blocks, live_timeline): (
            Vec<AgentCallRecord>,
            Vec<DynamicUiBlock>,
            Vec<ChatTimelineSegment>,
        ) = rich_parts;
        let has_text: bool =
            !streaming_text.trim().is_empty() || !streaming_reasoning.trim().is_empty();
        let has_calls_or_blocks: bool =
            !live_call_records.is_empty() || !streaming_dynamic_blocks.is_empty();
        let has_rich: bool = has_calls_or_blocks || !live_timeline.is_empty();
        if !has_text && !has_rich {
            return;
        }
        let author_label: &str = if streaming_author.trim().is_empty() {
            CHAT_AUTHOR_CLIENT
        } else {
            streaming_author.as_str()
        };
        let partial_msg_id: String = self.append_message_to_thread_returning_id(
            thread_id,
            ChatRole::Assistant,
            author_label,
            (streaming_text.clone(), streaming_reasoning.clone()),
            streaming_dynamic_blocks.clone(),
            None,
        );
        self.bind_turn_call_records_to_thread_message(
            thread_id,
            &partial_msg_id,
            &live_call_records,
        );
        let persisted_partial_blocks: Vec<DynamicUiBlock> =
            self.message_blocks_for_thread(thread_id, &partial_msg_id);
        let partial_timeline: Vec<ChatTimelineSegment> = reconcile_final_timeline(
            live_timeline,
            (&streaming_text, &streaming_reasoning),
            &live_call_records,
            &streaming_dynamic_blocks,
            &persisted_partial_blocks,
        );
        if !partial_timeline.is_empty() {
            self.set_message_timeline_for_thread(thread_id, &partial_msg_id, partial_timeline);
        }
    }

    /// Cancels an active or background streaming LLM turn for `thread_id`, preserving any partial output and marking in-flight calls `Cancelled`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Client state reference.
    /// - `&str` - Target conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an in-flight turn on `thread_id` was cancelled.
    pub fn cancel_llm_turn_for_thread(&self, thread_id: &str) -> bool {
        let active_id: String = self.get_active_thread_id().get_untracked();
        if thread_id == active_id.as_str() {
            if self.get_composer_streaming().get_untracked() {
                self.cancel_active_llm_turn();
                return true;
            }
            return false;
        }
        #[cfg(not(target_arch = "wasm32"))]
        let extracted: Option<CancelledRunPayload> = {
            let removed_run: Option<ActiveThreadRun> = {
                let Self {
                    active_thread_runs, ..
                } = self;
                active_thread_runs.borrow_mut().remove(thread_id)
            };
            removed_run.map(|run: ActiveThreadRun| {
                run.get_cancel_flag().store(true, Ordering::Release);
                let ActiveThreadRun {
                    streaming_author,
                    streaming_text,
                    streaming_reasoning,
                    live_call_records,
                    streaming_dynamic_blocks,
                    live_timeline,
                    voice_call_bound,
                    ..
                } = run;
                (
                    (streaming_author, streaming_text, streaming_reasoning),
                    (live_call_records, streaming_dynamic_blocks, live_timeline),
                    voice_call_bound,
                )
            })
        };
        #[cfg(target_arch = "wasm32")]
        let extracted: Option<CancelledRunPayload> = {
            let removed_run: Option<WebActiveThreadRun> = {
                let Self {
                    web_active_thread_runs,
                    ..
                } = self;
                web_active_thread_runs.borrow_mut().remove(thread_id)
            };
            removed_run.map(|run: WebActiveThreadRun| {
                run.get_cancel_flag().set(true);
                run.get_abort_controller().abort();
                if let Some(peer) = run.try_get_remote_peer().clone() {
                    web_dispatch_remote_chat_cancel(peer, thread_id.to_string());
                }
                let WebActiveThreadRun {
                    streaming_author,
                    streaming_text,
                    streaming_reasoning,
                    live_call_records,
                    streaming_dynamic_blocks,
                    live_timeline,
                    voice_call_bound,
                    ..
                } = run;
                (
                    (streaming_author, streaming_text, streaming_reasoning),
                    (live_call_records, streaming_dynamic_blocks, live_timeline),
                    voice_call_bound,
                )
            })
        };
        let Some((text_parts, (mut call_records, dynamic_blocks, timeline), voice_call_bound)) =
            extracted
        else {
            return false;
        };
        self.complete_in_flight_task_checkpoint(thread_id);
        Self::mark_in_flight_calls_cancelled(&mut call_records);
        self.persist_cancelled_turn_partial(
            thread_id,
            text_parts,
            (call_records, dynamic_blocks, timeline),
        );
        self.clear_pending_tool_resume_for_thread(thread_id);
        self.set_thread_run_state(
            thread_id,
            ThreadSidebarRuntime::new(ThreadRunStatus::Idle, 0, 0, String::new()),
        );
        #[cfg(not(target_arch = "wasm32"))]
        self.dispatch_remote_chat_cancel_async(thread_id);
        if voice_call_bound && let Some(ctrl) = self.voice_call_controller_for_thread(thread_id) {
            let _: VoiceCallSnapshot = ctrl.interrupt_ai_speech();
            self.sync_voice_call_snapshot();
        }
        self.persist_threads_store();
        true
    }

    /// Immediately stops the active thread's streaming LLM turn, detaching any blocked worker thread, preserving partial streamed content/reasoning/timeline/calls (marking in-flight calls `Cancelled`), and resetting foreground streaming state without affecting background threads.
    pub fn cancel_active_llm_turn(&self) {
        let next_gen: u64 = self.get_active_llm_generation().get().wrapping_add(1);
        self.get_active_llm_generation().set(next_gen);
        let active_id: String = self.get_active_thread_id().get_untracked();
        self.complete_in_flight_task_checkpoint(&active_id);
        #[cfg(not(target_arch = "wasm32"))]
        let (
            streaming_author,
            streaming_text,
            streaming_reasoning,
            mut live_call_records,
            streaming_dynamic_blocks,
            live_timeline,
            voice_call_bound,
        ): (
            String,
            String,
            String,
            Vec<AgentCallRecord>,
            Vec<DynamicUiBlock>,
            Vec<ChatTimelineSegment>,
            bool,
        ) = {
            self.adopt_legacy_test_llm_slot();
            let removed_run: Option<ActiveThreadRun> = {
                let Self {
                    active_thread_runs, ..
                } = self;
                active_thread_runs.borrow_mut().remove(&active_id)
            };
            if let Some(mut run) = removed_run {
                run.get_cancel_flag().store(true, Ordering::Release);
                loop {
                    match run.get_rx().try_recv() {
                        Ok(LlmStreamEvent::Delta(chunk)) => {
                            run.get_mut_streaming_text().push_str(&chunk);
                            push_timeline_text_delta(run.get_mut_live_timeline(), &chunk);
                        }
                        Ok(LlmStreamEvent::ReasoningDelta(chunk)) => {
                            run.get_mut_streaming_reasoning().push_str(&chunk);
                            push_timeline_reasoning_delta(run.get_mut_live_timeline(), &chunk);
                        }
                        Ok(LlmStreamEvent::CallStarted(record))
                        | Ok(LlmStreamEvent::CallFinished(record)) => {
                            push_timeline_call(run.get_mut_live_timeline(), record.get_id());
                            upsert_call_record_in_vec(run.get_mut_live_call_records(), record);
                        }
                        Ok(LlmStreamEvent::DynamicUiMounted(block)) => {
                            if !run.get_streaming_dynamic_blocks().contains(&block) {
                                let blk_idx: usize = run.get_streaming_dynamic_blocks().len();
                                run.get_mut_streaming_dynamic_blocks().push(block);
                                push_timeline_dynamic_block(run.get_mut_live_timeline(), blk_idx);
                            }
                        }
                        Ok(LlmStreamEvent::ToolStarted(_))
                        | Ok(LlmStreamEvent::CharterUpdated(_))
                        | Ok(LlmStreamEvent::MetricsUpdated(_)) => {}
                        Ok(LlmStreamEvent::Completed(_))
                        | Err(TryRecvError::Empty)
                        | Err(TryRecvError::Disconnected) => break,
                    }
                }
                let ActiveThreadRun {
                    streaming_author,
                    streaming_text,
                    streaming_reasoning,
                    live_call_records,
                    streaming_dynamic_blocks,
                    live_timeline,
                    voice_call_bound,
                    ..
                } = run;
                (
                    streaming_author,
                    streaming_text,
                    streaming_reasoning,
                    live_call_records,
                    streaming_dynamic_blocks,
                    live_timeline,
                    voice_call_bound,
                )
            } else {
                (
                    self.get_streaming_msg_author().get_untracked(),
                    self.get_streaming_msg_content().get_untracked(),
                    self.get_streaming_reasoning_content().get_untracked(),
                    self.get_streaming_call_records().get_untracked(),
                    self.get_streaming_dynamic_blocks().get_untracked(),
                    self.get_streaming_timeline().get_untracked(),
                    false,
                )
            }
        };
        #[cfg(target_arch = "wasm32")]
        let (
            streaming_author,
            streaming_text,
            streaming_reasoning,
            mut live_call_records,
            streaming_dynamic_blocks,
            live_timeline,
            voice_call_bound,
        ): (
            String,
            String,
            String,
            Vec<AgentCallRecord>,
            Vec<DynamicUiBlock>,
            Vec<ChatTimelineSegment>,
            bool,
        ) = {
            let removed_run: Option<WebActiveThreadRun> = {
                let Self {
                    web_active_thread_runs,
                    ..
                } = self;
                web_active_thread_runs.borrow_mut().remove(&active_id)
            };
            if let Some(run) = removed_run {
                run.get_cancel_flag().set(true);
                run.get_abort_controller().abort();
                if let Some(peer) = run.try_get_remote_peer().clone() {
                    web_dispatch_remote_chat_cancel(peer, active_id.clone());
                }
                let WebActiveThreadRun {
                    streaming_author,
                    streaming_text,
                    streaming_reasoning,
                    live_call_records,
                    streaming_dynamic_blocks,
                    live_timeline,
                    voice_call_bound,
                    ..
                } = run;
                (
                    streaming_author,
                    streaming_text,
                    streaming_reasoning,
                    live_call_records,
                    streaming_dynamic_blocks,
                    live_timeline,
                    voice_call_bound,
                )
            } else {
                (
                    self.get_streaming_msg_author().get_untracked(),
                    self.get_streaming_msg_content().get_untracked(),
                    self.get_streaming_reasoning_content().get_untracked(),
                    self.get_streaming_call_records().get_untracked(),
                    self.get_streaming_dynamic_blocks().get_untracked(),
                    self.get_streaming_timeline().get_untracked(),
                    false,
                )
            }
        };
        Self::mark_in_flight_calls_cancelled(&mut live_call_records);
        let mut active_records: Vec<AgentCallRecord> =
            self.get_thread_call_records().get_untracked();
        let mut records_changed: bool = false;
        for rec in active_records.iter_mut() {
            if rec.get_message_id().is_empty()
                && matches!(
                    rec.get_status(),
                    AgentCallStatus::Running | AgentCallStatus::AwaitingApproval
                )
            {
                let _: &mut AgentCallRecord = rec.set_status(AgentCallStatus::Cancelled);
                if rec.get_output_text().trim().is_empty() {
                    let _: &mut AgentCallRecord =
                        rec.set_output_text(MSG_CALL_CANCELLED_BY_USER.to_string());
                }
                records_changed = true;
            }
        }
        if records_changed {
            let _: bool = self.get_thread_call_records().set(active_records);
        }
        let _: bool = self
            .get_streaming_msg_content()
            .set_if_changed(String::new());
        let _: bool = self
            .get_streaming_reasoning_content()
            .set_if_changed(String::new());
        let _: bool = self.get_streaming_call_records().set(Vec::new());
        let _: bool = self.get_streaming_dynamic_blocks().set(Vec::new());
        let _: bool = self.get_streaming_timeline().set(Vec::new());
        let _: bool = self.get_composer_streaming().set_if_changed(false);
        self.persist_cancelled_turn_partial(
            &active_id,
            (streaming_author, streaming_text, streaming_reasoning),
            (live_call_records, streaming_dynamic_blocks, live_timeline),
        );
        self.clear_pending_tool_resume_for_thread(&active_id);
        let _: bool = self.get_queued_user_prompts().set(Vec::new());
        let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        if let Some(entry) = threads
            .iter_mut()
            .find(|item: &&mut AgentConversationThread| {
                item.get_id().as_str() == active_id.as_str()
            })
        {
            entry.get_mut_queued_prompts().clear();
        }
        let _: bool = self.get_threads().set(threads);
        match self.get_chat_execution_mode().get_untracked() {
            ChatExecutionMode::Swarm { .. } => {
                self.swarm_board_engine().stop_swarm();
                self.refresh_swarm_board_snapshot();
                let _: bool = self
                    .get_chat_execution_mode()
                    .set(ChatExecutionMode::Standard);
            }
            ChatExecutionMode::Goal { .. } | ChatExecutionMode::Loop { .. } => {
                let _: bool = self
                    .get_chat_execution_mode()
                    .set(ChatExecutionMode::Standard);
            }
            ChatExecutionMode::Plan { .. } | ChatExecutionMode::Standard => {}
        }
        self.set_thread_run_state(
            &active_id,
            ThreadSidebarRuntime::new(ThreadRunStatus::Idle, 0, 0, String::new()),
        );
        #[cfg(not(target_arch = "wasm32"))]
        self.dispatch_remote_chat_cancel_async(&active_id);
        if voice_call_bound && let Some(ctrl) = self.voice_call_controller_for_thread(&active_id) {
            let _: VoiceCallSnapshot = ctrl.interrupt_ai_speech();
            self.sync_voice_call_snapshot();
        }
        if voice_call_bound || self.get_voice_is_speaking().get_untracked() {
            self.stop_voice_speaking();
        }
        let _: bool = self
            .get_status_banner()
            .set_if_changed(MSG_LLM_STREAM_STOPPED.to_string());
        self.persist_threads_store();
        self.refresh_composer_telemetry();
    }

    /// Returns live elapsed milliseconds for the currently active thread's streaming LLM turn (`0` when idle or on WebAssembly).
    ///
    /// # Returns
    ///
    /// - `u64` - Active thread stream elapsed milliseconds.
    #[must_use]
    fn active_stream_elapsed_ms(&self) -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let active_id: String = self.get_active_thread_id().get_untracked();
            let Self {
                active_thread_runs, ..
            } = self;
            active_thread_runs
                .borrow()
                .get(&active_id)
                .map(|run: &ActiveThreadRun| run.get_started_at().elapsed().as_millis() as u64)
                .unwrap_or(0)
        }
        #[cfg(target_arch = "wasm32")]
        {
            let active_id: String = self.get_active_thread_id().get_untracked();
            let Self {
                web_active_thread_runs,
                ..
            } = self;
            web_active_thread_runs
                .borrow()
                .get(&active_id)
                .map(|run: &WebActiveThreadRun| {
                    current_epoch_ms().saturating_sub(run.get_started_at_ms())
                })
                .unwrap_or(0)
        }
    }

    /// Polls ALL in-flight background streaming LLM agent turns concurrently, routing foreground deltas/reasoning/calls to active UI signals and persisting background thread completions cleanly without clobbering the active thread.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when any thread's streaming deltas, reasoning, call records, elapsed timer, or turn completion updated state.
    pub fn poll_pending_llm_turn(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            let mut changed: bool = false;
            let now_ms: u64 = current_epoch_ms();
            let updates: Vec<(String, u64, String)> = {
                let Self {
                    web_active_thread_runs,
                    ..
                } = self;
                web_active_thread_runs
                    .borrow()
                    .iter()
                    .map(|(tid, run): (&String, &WebActiveThreadRun)| {
                        (
                            tid.clone(),
                            now_ms.saturating_sub(run.get_started_at_ms()) / 1000,
                            run.get_active_tool_hint().clone(),
                        )
                    })
                    .collect()
            };
            if !updates.is_empty() {
                let current_map: BTreeMap<String, ThreadSidebarRuntime> =
                    self.get_thread_run_states().get_untracked();
                for (tid, elapsed_secs, hint) in updates.into_iter() {
                    let prev_elapsed: u64 = current_map
                        .get(&tid)
                        .map(|r: &ThreadSidebarRuntime| r.get_elapsed_secs())
                        .unwrap_or(u64::MAX);
                    if prev_elapsed != elapsed_secs {
                        self.set_thread_run_state(
                            &tid,
                            ThreadSidebarRuntime::new(
                                ThreadRunStatus::Running,
                                elapsed_secs,
                                0,
                                hint,
                            ),
                        );
                        changed = true;
                    }
                }
            }
            if self.poll_chat_loop_mode() {
                changed = true;
            }
            changed
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.adopt_legacy_test_llm_slot();
            let cc_handled: bool = self.poll_client_control_requests();
            let active_id: String = self.get_active_thread_id().get_untracked();
            let mut live_ticks: Vec<LiveThreadTick> = Vec::new();
            let mut finished_turns: Vec<FinishedThreadTurn> = Vec::new();
            {
                let Self {
                    active_thread_runs, ..
                } = self;
                let mut runs_map: RefMut<'_, BTreeMap<String, ActiveThreadRun>> =
                    active_thread_runs.borrow_mut();
                let thread_ids: Vec<String> = runs_map.keys().cloned().collect();
                for tid in thread_ids.into_iter() {
                    let mut delta_chunk: String = String::new();
                    let mut reasoning_chunk: String = String::new();
                    let mut tool_notice: Option<String> = None;
                    let mut call_events: Vec<(bool, AgentCallRecord)> = Vec::new();
                    let mut live_charter_update: Option<TaskCharter> = None;
                    let mut live_metrics_update: Option<CoordinationMetrics> = None;
                    let mut newly_mounted_blocks: Vec<DynamicUiBlock> = Vec::new();
                    let mut completed_outcome: Option<LlmTurnOutcome> = None;
                    let mut live_tick_opt: Option<LiveThreadTick> = None;
                    if let Some(run) = runs_map.get_mut(&tid) {
                        loop {
                            match run.get_rx().try_recv() {
                                Ok(LlmStreamEvent::Delta(chunk)) => {
                                    delta_chunk.push_str(&chunk);
                                    run.get_mut_streaming_text().push_str(&chunk);
                                    push_timeline_text_delta(run.get_mut_live_timeline(), &chunk);
                                    let _: &mut ActiveThreadRun = run.set_active_tool_hint(
                                        THREAD_RUN_HINT_STREAMING.to_string(),
                                    );
                                }
                                Ok(LlmStreamEvent::ReasoningDelta(chunk)) => {
                                    reasoning_chunk.push_str(&chunk);
                                    run.get_mut_streaming_reasoning().push_str(&chunk);
                                    push_timeline_reasoning_delta(
                                        run.get_mut_live_timeline(),
                                        &chunk,
                                    );
                                    if run.get_streaming_text().is_empty() {
                                        let _: &mut ActiveThreadRun = run.set_active_tool_hint(
                                            THREAD_RUN_HINT_THINKING.to_string(),
                                        );
                                    }
                                }
                                Ok(LlmStreamEvent::ToolStarted(tool_name)) => {
                                    let _: &mut ActiveThreadRun =
                                        run.set_active_tool_hint(tool_name.clone());
                                    tool_notice = Some(tool_name);
                                }
                                Ok(LlmStreamEvent::CallStarted(record)) => {
                                    let target_label: String = record.display_target();
                                    let _: &mut ActiveThreadRun =
                                        run.set_active_tool_hint(target_label.clone());
                                    tool_notice = Some(target_label);
                                    push_timeline_call(
                                        run.get_mut_live_timeline(),
                                        record.get_id(),
                                    );
                                    upsert_call_record_in_vec(
                                        run.get_mut_live_call_records(),
                                        record.clone(),
                                    );
                                    call_events.push((false, record));
                                }
                                Ok(LlmStreamEvent::CallFinished(record)) => {
                                    push_timeline_call(
                                        run.get_mut_live_timeline(),
                                        record.get_id(),
                                    );
                                    upsert_call_record_in_vec(
                                        run.get_mut_live_call_records(),
                                        record.clone(),
                                    );
                                    call_events.push((true, record));
                                }
                                Ok(LlmStreamEvent::CharterUpdated(updated_charter)) => {
                                    live_charter_update = Some(updated_charter);
                                }
                                Ok(LlmStreamEvent::MetricsUpdated(updated_metrics)) => {
                                    live_metrics_update = Some(updated_metrics);
                                }
                                Ok(LlmStreamEvent::DynamicUiMounted(block)) => {
                                    let block_idx: usize = run.get_streaming_dynamic_blocks().len();
                                    run.get_mut_streaming_dynamic_blocks().push(block.clone());
                                    push_timeline_dynamic_block(
                                        run.get_mut_live_timeline(),
                                        block_idx,
                                    );
                                    newly_mounted_blocks.push(block);
                                }
                                Ok(LlmStreamEvent::Completed(outcome)) => {
                                    completed_outcome = Some(outcome);
                                    break;
                                }
                                Err(TryRecvError::Empty) => break,
                                Err(TryRecvError::Disconnected) => {
                                    completed_outcome =
                                        Some(Err(MSG_LLM_WORKER_DISCONNECTED.to_string()));
                                    break;
                                }
                            }
                        }
                        let has_delta: bool = !delta_chunk.is_empty();
                        let has_reasoning: bool = !reasoning_chunk.is_empty();
                        let has_calls: bool = !call_events.is_empty();
                        let has_blocks: bool = !newly_mounted_blocks.is_empty();
                        let timeline_changed: bool =
                            (has_delta || has_reasoning) || (has_calls || has_blocks);
                        let had_events: bool = timeline_changed
                            || live_charter_update.is_some()
                            || live_metrics_update.is_some()
                            || tool_notice.is_some();
                        let elapsed_secs: u64 = run.get_started_at().elapsed().as_secs();
                        let runtime_changed: bool = self.get_thread_run_states().with_ref(
                            |states: &BTreeMap<String, ThreadSidebarRuntime>| {
                                states.get(&tid).is_none_or(|cur: &ThreadSidebarRuntime| {
                                    cur.get_status() != ThreadRunStatus::Running
                                        || cur.get_elapsed_secs() != elapsed_secs
                                        || cur.get_pending_approval_count() != 0
                                        || cur.get_active_tool_hint()
                                            != run.get_active_tool_hint().as_str()
                                })
                            },
                        );
                        if completed_outcome.is_none() && !had_events && !runtime_changed {
                            continue;
                        }
                        if completed_outcome.is_none() {
                            let is_foreground: bool = tid.as_str() == active_id.as_str();
                            let streaming_text_snap: Option<String> = if is_foreground && has_calls
                            {
                                Some(run.get_streaming_text().clone())
                            } else {
                                None
                            };
                            let live_calls_snap: Vec<AgentCallRecord> =
                                if is_foreground && has_calls {
                                    run.get_live_call_records().clone()
                                } else {
                                    Vec::new()
                                };
                            let streaming_dynamic_blocks_snap: Vec<DynamicUiBlock> =
                                if is_foreground && has_blocks {
                                    run.get_streaming_dynamic_blocks().clone()
                                } else {
                                    Vec::new()
                                };
                            let needs_full_timeline_snap: bool = if has_calls || has_blocks {
                                true
                            } else {
                                has_delta && has_reasoning
                            };
                            let live_timeline_snap: Option<Vec<ChatTimelineSegment>> =
                                if is_foreground && timeline_changed && needs_full_timeline_snap {
                                    Some(run.get_live_timeline().clone())
                                } else {
                                    None
                                };
                            live_tick_opt = Some(LiveThreadTick {
                                thread_id: tid.clone(),
                                delta_chunk: take(&mut delta_chunk),
                                reasoning_chunk: take(&mut reasoning_chunk),
                                tool_notice: tool_notice.take(),
                                call_events: take(&mut call_events),
                                live_charter_update: live_charter_update.take(),
                                live_metrics_update: live_metrics_update.take(),
                                newly_mounted_blocks: take(&mut newly_mounted_blocks),
                                streaming_text_snap,
                                live_calls_snap,
                                streaming_dynamic_blocks_snap,
                                live_timeline_snap,
                                active_tool_hint: run.get_active_tool_hint().clone(),
                                elapsed_secs,
                                voice_call_bound: run.get_voice_call_bound(),
                            });
                        }
                    }
                    if let Some(outcome) = completed_outcome {
                        if let Some(run) = runs_map.remove(&tid) {
                            let elapsed_secs: u64 = run.get_started_at().elapsed().as_secs();
                            finished_turns.push(FinishedThreadTurn {
                                thread_id: tid,
                                outcome,
                                partial_stream: run.get_streaming_text().clone(),
                                partial_reasoning: run.get_streaming_reasoning().clone(),
                                final_delta_chunk: delta_chunk,
                                streaming_author: run.get_streaming_author().clone(),
                                provider_name: run.get_provider_name().clone(),
                                model_id: run.get_model_id().clone(),
                                elapsed_secs,
                                queued_prompts: run.get_queued_prompts().clone(),
                                call_events,
                                live_charter_update,
                                live_metrics_update,
                                mounted_dynamic_blocks: run.get_streaming_dynamic_blocks().clone(),
                                newly_mounted_blocks,
                                live_timeline: run.get_live_timeline().clone(),
                                voice_call_bound: run.get_voice_call_bound(),
                            });
                        }
                    } else if let Some(tick) = live_tick_opt {
                        live_ticks.push(tick);
                    }
                }
            }
            let mut changed: bool = cc_handled;
            for tick in live_ticks.into_iter() {
                let LiveThreadTick {
                    thread_id,
                    delta_chunk,
                    reasoning_chunk,
                    tool_notice,
                    call_events,
                    live_charter_update,
                    live_metrics_update,
                    newly_mounted_blocks,
                    streaming_text_snap,
                    live_calls_snap,
                    streaming_dynamic_blocks_snap,
                    live_timeline_snap,
                    active_tool_hint,
                    elapsed_secs,
                    voice_call_bound,
                } = tick;
                let is_foreground: bool = thread_id.as_str() == active_id.as_str();
                let has_new_dynamic_blocks: bool = !newly_mounted_blocks.is_empty();
                let had_events: bool = !delta_chunk.is_empty()
                    || !reasoning_chunk.is_empty()
                    || !call_events.is_empty()
                    || has_new_dynamic_blocks
                    || live_charter_update.is_some()
                    || live_metrics_update.is_some()
                    || tool_notice.is_some();
                if had_events {
                    changed = true;
                }
                if voice_call_bound
                    && !delta_chunk.is_empty()
                    && let Some(ctrl) = self.voice_call_controller_for_thread(&thread_id)
                {
                    let _: Vec<String> = ctrl.push_llm_delta(&delta_chunk);
                    self.sync_voice_call_snapshot();
                }
                self.set_thread_run_state(
                    &thread_id,
                    ThreadSidebarRuntime::new(
                        ThreadRunStatus::Running,
                        elapsed_secs,
                        0,
                        active_tool_hint,
                    ),
                );
                let has_call_events: bool = !call_events.is_empty();
                let refresh_prog_needed: bool =
                    call_events
                        .iter()
                        .any(|(finished_call, rec): &(bool, AgentCallRecord)| {
                            *finished_call && rec.get_category() == AgentCallCategory::SkillLoad
                        });
                if has_call_events
                    && self.upsert_call_records_for_thread_deferred(&thread_id, call_events)
                {
                    self.sync_active_thread_snapshot();
                }
                if refresh_prog_needed {
                    self.rescan_progressive_rules();
                }
                if is_foreground {
                    if let Some(updated_charter) = live_charter_update {
                        let _: bool = self.get_task_charter().set(updated_charter);
                        self.refresh_blackboard_snapshot();
                    }
                    if let Some(live_metrics) = live_metrics_update {
                        let baseline: CoordinationMetrics = {
                            let Self {
                                turn_metrics_baselines,
                                ..
                            } = self;
                            let mut map: RefMut<'_, BTreeMap<String, CoordinationMetrics>> =
                                turn_metrics_baselines.borrow_mut();
                            map.entry(thread_id.clone())
                                .or_insert_with(|| self.get_coordination_metrics().get_untracked())
                                .clone()
                        };
                        let mut merged: CoordinationMetrics = baseline;
                        merged.merge_turn_delta(&live_metrics);
                        let _: &mut CoordinationMetrics = merged
                            .set_active_tool_count(live_metrics.get_active_tool_count())
                            .set_total_tool_count(live_metrics.get_total_tool_count())
                            .set_budget_tier(live_metrics.get_budget_tier());
                        let _: bool = self.get_coordination_metrics().set(merged);
                    }
                    if let Some(tool_name) = tool_notice {
                        let _: bool = self
                            .get_status_banner()
                            .set_if_changed(format!("Running `{tool_name}`…"));
                    }
                    let timeline_changed: bool = !delta_chunk.is_empty()
                        || !reasoning_chunk.is_empty()
                        || has_call_events
                        || has_new_dynamic_blocks;
                    let text_for_cp: String = streaming_text_snap.unwrap_or_default();
                    let calls_count_for_cp: usize = live_calls_snap.len();
                    if !delta_chunk.is_empty() {
                        let _: bool =
                            self.get_streaming_msg_content().update(|buf: &mut String| {
                                buf.push_str(&delta_chunk);
                                true
                            });
                    }
                    if !reasoning_chunk.is_empty() {
                        let _: bool =
                            self.get_streaming_reasoning_content()
                                .update(|buf: &mut String| {
                                    buf.push_str(&reasoning_chunk);
                                    true
                                });
                    }
                    if has_call_events {
                        let _: bool = self.get_streaming_call_records().set(live_calls_snap);
                    }
                    if has_new_dynamic_blocks {
                        let _: bool = self
                            .get_streaming_dynamic_blocks()
                            .set(streaming_dynamic_blocks_snap);
                        for blk in newly_mounted_blocks.iter() {
                            if let Some((url, title)) = DynamicUiBlock::find_auto_open_webview(blk)
                            {
                                let _: bool = self.open_dynamic_webview(&url, &title);
                            }
                        }
                    }
                    if let Some(full_timeline) = live_timeline_snap {
                        let _: bool = self.get_streaming_timeline().set(full_timeline);
                    } else if timeline_changed {
                        let _: bool = self.get_streaming_timeline().update(
                            |tl: &mut Vec<ChatTimelineSegment>| {
                                if !reasoning_chunk.is_empty() {
                                    push_timeline_reasoning_delta(tl, &reasoning_chunk);
                                }
                                if !delta_chunk.is_empty() {
                                    push_timeline_text_delta(tl, &delta_chunk);
                                }
                                true
                            },
                        );
                    }
                    if had_events {
                        self.refresh_composer_telemetry();
                        if has_call_events {
                            self.checkpoint_in_flight_task(
                                &thread_id,
                                &thread_id,
                                "",
                                &text_for_cp,
                                calls_count_for_cp,
                            );
                        }
                    }
                } else if live_charter_update.is_some() || live_metrics_update.is_some() {
                    self.apply_background_thread_coord_updates(
                        &thread_id,
                        live_charter_update,
                        live_metrics_update,
                    );
                }
            }
            for finished in finished_turns.into_iter() {
                changed = true;
                self.finalize_thread_llm_turn(finished);
            }
            if self.refresh_thread_run_timers() {
                changed = true;
            }
            if self.poll_chat_loop_mode() {
                changed = true;
            }
            changed
        }
    }

    /// Applies incremental Mission Charter and coordination metrics updates directly onto a background thread in `threads` without touching foreground UI signals.
    ///
    /// # Arguments
    ///
    /// - `&str` - Background conversation thread identifier.
    /// - `Option<TaskCharter>` - Optional updated Mission Charter.
    /// - `Option<CoordinationMetrics>` - Optional live coordination metrics snapshot.
    fn apply_background_thread_coord_updates(
        &self,
        thread_id: &str,
        live_charter_update: Option<TaskCharter>,
        live_metrics_update: Option<CoordinationMetrics>,
    ) {
        let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        if let Some(entry) = threads
            .iter_mut()
            .find(|item: &&mut AgentConversationThread| item.get_id().as_str() == thread_id)
        {
            if let Some(updated_charter) = live_charter_update {
                let _: &mut AgentConversationThread = entry.set_task_charter(updated_charter);
            }
            if let Some(live_metrics) = live_metrics_update {
                let mut merged: CoordinationMetrics = entry.get_coordination_metrics().clone();
                let _: &mut CoordinationMetrics = merged
                    .set_active_tool_count(live_metrics.get_active_tool_count())
                    .set_total_tool_count(live_metrics.get_total_tool_count())
                    .set_budget_tier(live_metrics.get_budget_tier());
                let _: &mut AgentConversationThread = entry.set_coordination_metrics(merged);
            }
        }
        let _: bool = self.get_threads().set(threads);
        self.schedule_persist_threads_store();
    }

    /// Finalizes a completed or failed per-thread LLM turn, persisting messages, reasoning traces, call records, approvals, analytics, sidebar runtime status, and per-thread FIFO queue drain for either foreground or background threads.
    ///
    /// # Arguments
    ///
    /// - `FinishedThreadTurn` - Detached completed thread run payload.
    fn finalize_thread_llm_turn(&self, finished: FinishedThreadTurn) {
        self.complete_in_flight_task_checkpoint(finished.thread_id.as_str());
        let FinishedThreadTurn {
            thread_id,
            outcome,
            partial_stream,
            partial_reasoning,
            final_delta_chunk,
            streaming_author,
            provider_name,
            model_id,
            elapsed_secs,
            mut queued_prompts,
            call_events,
            live_charter_update,
            live_metrics_update,
            mounted_dynamic_blocks,
            newly_mounted_blocks,
            live_timeline,
            voice_call_bound,
        } = finished;
        if let ThreadExecutionTarget::RemotePc { pc_id, .. } =
            self.thread_execution_target(&thread_id)
        {
            self.set_remote_peer_online(&pc_id, outcome.is_ok());
        }
        let active_id: String = self.get_active_thread_id().get_untracked();
        let is_foreground: bool = thread_id.as_str() == active_id.as_str();
        let voice_call_active: bool = self.has_voice_call_for_thread(&thread_id);
        if voice_call_bound
            && !final_delta_chunk.is_empty()
            && let Some(ctrl) = self.voice_call_controller_for_thread(&thread_id)
        {
            let _: Vec<String> = ctrl.push_llm_delta(&final_delta_chunk);
            self.sync_voice_call_snapshot();
        }
        for (_, rec) in call_events.into_iter() {
            self.upsert_call_record_for_thread(&thread_id, rec);
        }
        if is_foreground {
            if let Some(updated_charter) = live_charter_update {
                let _: bool = self.get_task_charter().set(updated_charter);
                self.refresh_blackboard_snapshot();
            }
            if let Some(live_metrics) = live_metrics_update {
                let mut merged: CoordinationMetrics =
                    self.get_coordination_metrics().get_untracked();
                let _: &mut CoordinationMetrics = merged
                    .set_active_tool_count(live_metrics.get_active_tool_count())
                    .set_total_tool_count(live_metrics.get_total_tool_count())
                    .set_budget_tier(live_metrics.get_budget_tier());
                let _: bool = self.get_coordination_metrics().set(merged);
            }
            let _: bool = self
                .get_streaming_msg_content()
                .set_if_changed(String::new());
            let _: bool = self
                .get_streaming_reasoning_content()
                .set_if_changed(String::new());
            let _: bool = self.get_streaming_call_records().set(Vec::new());
            let _: bool = self.get_streaming_dynamic_blocks().set(Vec::new());
            let _: bool = self.get_streaming_timeline().set(Vec::new());
            let _: bool = self.get_composer_streaming().set_if_changed(false);
            for blk in newly_mounted_blocks.iter() {
                if let Some((url, title)) = DynamicUiBlock::find_auto_open_webview(blk) {
                    let _: bool = self.open_dynamic_webview(&url, &title);
                }
            }
        } else if live_charter_update.is_some() || live_metrics_update.is_some() {
            self.apply_background_thread_coord_updates(
                &thread_id,
                live_charter_update,
                live_metrics_update,
            );
        }
        match outcome {
            Ok(turn) => {
                let pending_count: usize = turn.get_pending_approvals().len();
                let final_secs: u64 = elapsed_secs.max(turn.get_elapsed_ms() / 1000);
                let thread_yolo_active: bool = self
                    .effective_permission_mode_for_thread(&thread_id)
                    .is_yolo();
                let auto_approve_ids: Vec<String> = if pending_count > 0 && thread_yolo_active {
                    turn.get_pending_approvals()
                        .iter()
                        .map(|p: &LlmPendingApproval| p.get_approval_id().clone())
                        .collect()
                } else {
                    Vec::new()
                };
                if pending_count > 0 {
                    let resume_state: PendingToolResumeState = PendingToolResumeState::new(
                        thread_id.clone(),
                        turn.get_suspended_convo().clone(),
                        turn.get_pending_approvals().clone(),
                    );
                    let Self {
                        pending_tool_resumes,
                        ..
                    } = self;
                    let _: Option<PendingToolResumeState> = pending_tool_resumes
                        .borrow_mut()
                        .insert(thread_id.clone(), resume_state);
                    if thread_yolo_active {
                        self.set_thread_run_state(
                            &thread_id,
                            ThreadSidebarRuntime::new(
                                ThreadRunStatus::Running,
                                final_secs,
                                0,
                                THREAD_RUN_HINT_APPROVAL_EXEC.to_string(),
                            ),
                        );
                    } else {
                        self.set_thread_run_state(
                            &thread_id,
                            ThreadSidebarRuntime::new(
                                ThreadRunStatus::AwaitingApproval,
                                final_secs,
                                pending_count,
                                THREAD_RUN_HINT_APPROVAL.to_string(),
                            ),
                        );
                    }
                } else {
                    self.clear_pending_tool_resume_for_thread(&thread_id);
                    self.set_thread_run_state(
                        &thread_id,
                        ThreadSidebarRuntime::new(
                            ThreadRunStatus::Completed,
                            final_secs,
                            0,
                            String::new(),
                        ),
                    );
                }
                let mut extra_blocks: Vec<DynamicUiBlock> = Vec::new();
                for blk in mounted_dynamic_blocks.iter() {
                    if !extra_blocks.contains(blk) {
                        extra_blocks.push(blk.clone());
                    }
                }
                for blk in turn.get_dynamic_blocks().iter() {
                    if !extra_blocks.contains(blk) {
                        if is_foreground
                            && !mounted_dynamic_blocks.contains(blk)
                            && let Some((url, title)) = DynamicUiBlock::find_auto_open_webview(blk)
                        {
                            let _: bool = self.open_dynamic_webview(&url, &title);
                        }
                        extra_blocks.push(blk.clone());
                    }
                }
                if !thread_yolo_active {
                    for pending in turn.get_pending_approvals().iter() {
                        let already_present: bool =
                            extra_blocks.iter().any(|blk: &DynamicUiBlock| {
                                matches!(
                                    blk,
                                    DynamicUiBlock::ApprovalGate { approval_id, .. }
                                        if approval_id.as_str() == pending.get_approval_id().as_str()
                                )
                            });
                        if !already_present {
                            extra_blocks.push(DynamicUiBlock::ApprovalGate {
                                approval_id: pending.get_approval_id().clone(),
                                title: GATE_TITLE_APPROVAL.to_string(),
                                command_or_path: pending.get_command_or_path().clone(),
                                risk_summary: pending.get_reason().clone(),
                                allow_yolo_shortcut: true,
                            });
                        }
                    }
                }
                if !auto_approve_ids.is_empty() {
                    for apr_id in auto_approve_ids.iter() {
                        self.resolve_approval_async(apr_id, true, false);
                    }
                }
                let author: String = turn.get_model_id().clone();
                let body: String = if turn.get_assistant_markdown().trim().is_empty() {
                    if let Some(first_pending) = turn.get_pending_approvals().first() {
                        if pending_count == 1 {
                            format!(
                                "Awaiting permission approval to run `{}`.",
                                first_pending.get_command_or_path()
                            )
                        } else {
                            format!(
                                "Awaiting permission approval for {pending_count} pending operation(s)."
                            )
                        }
                    } else if turn.get_tool_calls_executed() > 0 {
                        format!("Completed {} tool call(s).", turn.get_tool_calls_executed())
                    } else {
                        String::new()
                    }
                } else {
                    turn.get_assistant_markdown().clone()
                };
                let final_reasoning: String = if !turn.get_reasoning_content().trim().is_empty() {
                    turn.get_reasoning_content().clone()
                } else {
                    partial_reasoning
                };
                let p_tok: u64 = u64::from(turn.get_prompt_tokens());
                let c_tok: u64 = u64::from(turn.get_completion_tokens());
                let turn_tokens: u64 = if p_tok + c_tok > 0 {
                    p_tok.saturating_add(c_tok)
                } else {
                    Self::estimate_text_tokens(body.as_str())
                };
                let usage_label: String = if p_tok + c_tok > 0 {
                    format!(
                        "↑{} ↓{} tok",
                        Self::format_compact_tokens(p_tok),
                        Self::format_compact_tokens(c_tok)
                    )
                } else {
                    format!("~{} tok", Self::format_compact_tokens(turn_tokens))
                };
                self.get_session_total_tokens().set(
                    self.get_session_total_tokens()
                        .get()
                        .saturating_add(turn_tokens),
                );
                let baseline_opt: Option<CoordinationMetrics> = {
                    let Self {
                        turn_metrics_baselines,
                        ..
                    } = self;
                    turn_metrics_baselines.borrow_mut().remove(&thread_id)
                };
                if is_foreground {
                    self.get_last_turn_elapsed_ms().set(turn.get_elapsed_ms());
                    let last_step_ctx: u64 = u64::from(turn.get_last_step_prompt_tokens())
                        .saturating_add(u64::from(turn.get_last_step_completion_tokens()));
                    let live_ctx_tokens: u64 = if last_step_ctx > 0 {
                        last_step_ctx
                    } else {
                        turn_tokens
                    };
                    self.get_last_context_tokens().set(live_ctx_tokens);
                    let mut thread_metrics: CoordinationMetrics = baseline_opt
                        .unwrap_or_else(|| self.get_coordination_metrics().get_untracked());
                    thread_metrics.merge_turn_delta(turn.get_coordination_metrics());
                    let _: bool = self.get_coordination_metrics().set(thread_metrics);
                    if let Some(updated_charter) = turn.try_get_updated_charter() {
                        let _: bool = self.get_task_charter().set(updated_charter.clone());
                    }
                    self.refresh_blackboard_snapshot();
                } else {
                    let mut threads: Vec<AgentConversationThread> =
                        self.get_threads().get_untracked();
                    if let Some(entry) =
                        threads
                            .iter_mut()
                            .find(|item: &&mut AgentConversationThread| {
                                item.get_id().as_str() == thread_id.as_str()
                            })
                    {
                        let mut bg_metrics: CoordinationMetrics =
                            entry.get_coordination_metrics().clone();
                        bg_metrics.merge_turn_delta(turn.get_coordination_metrics());
                        let _: &mut AgentConversationThread =
                            entry.set_coordination_metrics(bg_metrics);
                        if let Some(updated_charter) = turn.try_get_updated_charter() {
                            let _: &mut AgentConversationThread =
                                entry.set_task_charter(updated_charter.clone());
                        }
                    }
                    let _: bool = self.get_threads().set(threads);
                }
                let cache_read_tok: u64 = turn
                    .get_cache_read_tokens()
                    .max(turn.get_coordination_metrics().get_cache_read_tokens());
                let cache_create_tok: u64 = turn
                    .get_cache_creation_tokens()
                    .max(turn.get_coordination_metrics().get_cache_creation_tokens());
                let remote_pc_id: Option<String> = self
                    .thread_execution_target(&thread_id)
                    .pc_id_ref()
                    .map(str::to_string);
                let is_remote_turn: bool = remote_pc_id.is_some();
                let mut usage_ev: SessionUsageEvent = SessionUsageEvent::default();
                let _: &mut SessionUsageEvent = usage_ev
                    .set_timestamp_epoch_secs(current_epoch_secs())
                    .set_thread_id(thread_id.clone())
                    .set_thread_title(self.thread_title_by_id(&thread_id))
                    .set_provider_name(provider_name)
                    .set_model_id(turn.get_model_id().clone())
                    .set_prompt_tokens(p_tok)
                    .set_completion_tokens(c_tok)
                    .set_total_tokens(turn_tokens)
                    .set_cache_read_tokens(cache_read_tok)
                    .set_cache_creation_tokens(cache_create_tok)
                    .set_remote_pc_id(remote_pc_id)
                    .set_elapsed_ms(turn.get_elapsed_ms())
                    .set_tool_calls(turn.get_tool_calls_executed())
                    .set_success(true)
                    .set_source(UsageEventSource::Chat);
                self.record_usage_event(usage_ev);
                if !is_remote_turn && turn.get_tool_calls_executed() > 0 {
                    let _: bool = self.poll_live_config_hot_reload();
                }
                if voice_call_bound
                    && let Some(ctrl) = self.voice_call_controller_for_thread(&thread_id)
                {
                    let _: Option<String> = ctrl.finish_llm_stream();
                    self.sync_voice_call_snapshot();
                    #[cfg(target_arch = "wasm32")]
                    if self.get_voice_call_speaker_enabled().get_untracked() {
                        let spoken_reply: String =
                            VoiceEngineHandle::prepare_spoken_response_text(&body);
                        if !spoken_reply.is_empty() {
                            self.speak_text_now(&spoken_reply);
                        }
                    }
                }
                let auto_speak_body: Option<String> = if is_foreground
                    && !voice_call_active
                    && pending_count == 0
                    && self.is_plugin_enabled(PLUGIN_ID_BUILTIN_VOICE)
                    && self
                        .get_voice_config()
                        .get_untracked()
                        .get_auto_speak_replies()
                {
                    let cleaned_auto: String =
                        VoiceEngineHandle::prepare_spoken_response_text(&body);
                    if cleaned_auto.is_empty() {
                        None
                    } else {
                        Some(cleaned_auto)
                    }
                } else {
                    None
                };
                let directive_source: String = body.clone();
                if is_foreground {
                    let parsed_fenced: ParsedAiResponse =
                        DynamicUiBlock::parse_ai_response_segments(&body);
                    for seg in parsed_fenced.get_segments().iter() {
                        if let ParsedResponseSegment::UiBlock(blk) = seg
                            && !extra_blocks.contains(blk)
                            && let Some((url, title)) = DynamicUiBlock::find_auto_open_webview(blk)
                        {
                            let _: bool = self.open_dynamic_webview(&url, &title);
                        }
                    }
                }
                let turn_msg_id: String = self.append_message_to_thread_returning_id(
                    &thread_id,
                    ChatRole::Assistant,
                    &author,
                    (body.clone(), final_reasoning.clone()),
                    extra_blocks,
                    Some(usage_label),
                );
                self.bind_turn_call_records_to_thread_message(
                    &thread_id,
                    &turn_msg_id,
                    turn.get_call_records(),
                );
                let persisted_blocks: Vec<DynamicUiBlock> =
                    self.message_blocks_for_thread(&thread_id, &turn_msg_id);
                let final_timeline: Vec<ChatTimelineSegment> = reconcile_final_timeline(
                    live_timeline,
                    (&body, &final_reasoning),
                    turn.get_call_records(),
                    &mounted_dynamic_blocks,
                    &persisted_blocks,
                );
                if !final_timeline.is_empty() {
                    self.set_message_timeline_for_thread(&thread_id, &turn_msg_id, final_timeline);
                }
                let had_skill_load: bool = turn
                    .get_call_records()
                    .iter()
                    .any(|r: &AgentCallRecord| r.get_category() == AgentCallCategory::SkillLoad);
                if had_skill_load && !turn.get_workspace_mutated() {
                    self.rescan_progressive_rules();
                }
                if let Some(spoken_text) = auto_speak_body {
                    self.speak_text_now(&spoken_text);
                }
                self.push_log(
                    LogLevel::Info,
                    LOG_SRC_MODEL,
                    format!(
                        "[{}] Model {} responded in {}ms ({} tools, {} in / {} out tok)",
                        thread_id,
                        turn.get_model_id(),
                        turn.get_elapsed_ms(),
                        turn.get_tool_calls_executed(),
                        turn.get_prompt_tokens(),
                        turn.get_completion_tokens()
                    ),
                );
                if turn.get_workspace_mutated() {
                    self.refresh_workspace_tree();
                    self.rescan_progressive_rules();
                }
                if pending_count == 0 {
                    let _: usize = self
                        .dispatch_ai_subagent_directives_for_thread(&thread_id, &directive_source);
                    if is_foreground {
                        let _: bool = self.maybe_auto_compact_context();
                        self.refresh_composer_telemetry();
                    }
                    if !queued_prompts.is_empty() {
                        let next_prompt: String = queued_prompts.remove(0);
                        if is_foreground {
                            let _: bool =
                                self.get_queued_user_prompts().set(queued_prompts.clone());
                        }
                        self.dispatch_user_prompt_for_thread(
                            &thread_id,
                            &next_prompt,
                            queued_prompts,
                        );
                    } else {
                        self.advance_chat_mode_after_turn(&thread_id, &directive_source);
                    }
                }
                self.persist_threads_store();
            }
            Err(err_msg) => {
                {
                    let Self {
                        turn_metrics_baselines,
                        ..
                    } = self;
                    let _: Option<CoordinationMetrics> =
                        turn_metrics_baselines.borrow_mut().remove(&thread_id);
                }
                self.set_thread_run_state(
                    &thread_id,
                    ThreadSidebarRuntime::new(
                        ThreadRunStatus::Failed,
                        elapsed_secs,
                        0,
                        String::new(),
                    ),
                );
                let fail_remote_pc_id: Option<String> = self
                    .thread_execution_target(&thread_id)
                    .pc_id_ref()
                    .map(str::to_string);
                let mut fail_ev: SessionUsageEvent = SessionUsageEvent::default();
                let _: &mut SessionUsageEvent = fail_ev
                    .set_timestamp_epoch_secs(current_epoch_secs())
                    .set_thread_id(thread_id.clone())
                    .set_thread_title(self.thread_title_by_id(&thread_id))
                    .set_provider_name(provider_name)
                    .set_model_id(model_id)
                    .set_remote_pc_id(fail_remote_pc_id)
                    .set_success(false)
                    .set_source(UsageEventSource::Chat);
                self.record_usage_event(fail_ev);
                if voice_call_bound
                    && let Some(ctrl) = self.voice_call_controller_for_thread(&thread_id)
                {
                    ctrl.set_error(&err_msg);
                    self.sync_voice_call_snapshot();
                }
                if !partial_stream.trim().is_empty()
                    || !partial_reasoning.trim().is_empty()
                    || !live_timeline.is_empty()
                {
                    let author_label: &str = if streaming_author.trim().is_empty() {
                        CHAT_AUTHOR_CLIENT
                    } else {
                        streaming_author.as_str()
                    };
                    let partial_msg_id: String = self.append_message_to_thread_returning_id(
                        &thread_id,
                        ChatRole::Assistant,
                        author_label,
                        (partial_stream.clone(), partial_reasoning.clone()),
                        mounted_dynamic_blocks.clone(),
                        None,
                    );
                    self.bind_turn_call_records_to_thread_message(&thread_id, &partial_msg_id, &[]);
                    let persisted_partial_blocks: Vec<DynamicUiBlock> =
                        self.message_blocks_for_thread(&thread_id, &partial_msg_id);
                    let partial_timeline: Vec<ChatTimelineSegment> = reconcile_final_timeline(
                        live_timeline,
                        (&partial_stream, &partial_reasoning),
                        &[],
                        &mounted_dynamic_blocks,
                        &persisted_partial_blocks,
                    );
                    if !partial_timeline.is_empty() {
                        self.set_message_timeline_for_thread(
                            &thread_id,
                            &partial_msg_id,
                            partial_timeline,
                        );
                    }
                }
                if is_foreground {
                    let _: bool = self.get_queued_user_prompts().set(Vec::new());
                }
                let err_block: DynamicUiBlock = DynamicUiBlock::Callout {
                    title: MSG_LLM_ERROR_TITLE.to_string(),
                    description: err_msg.clone(),
                    tone: DynamicTone::Destructive,
                };
                let retry_panel: DynamicUiBlock = DynamicUiBlock::ActionPanel {
                    title: MSG_LLM_ERROR_TITLE.to_string(),
                    subtitle: err_msg.clone(),
                    actions: vec![
                        DynamicActionItem::new(
                            BTN_RETRY_REQUEST.to_string(),
                            CMD_RETRY_TRIGGER.to_string(),
                            DynamicButtonVariant::Primary,
                        ),
                        DynamicActionItem::new(
                            BTN_CONFIGURE_MODEL_NOW.to_string(),
                            CMD_MODELS.to_string(),
                            DynamicButtonVariant::Outline,
                        ),
                    ],
                };
                let _: String = self.append_message_to_thread_returning_id(
                    &thread_id,
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    (format!("Model request error: {err_msg}"), String::new()),
                    vec![err_block, retry_panel],
                    None,
                );
                self.push_log(LogLevel::Error, LOG_SRC_MODEL, err_msg);
                self.persist_threads_store();
            }
        }
    }

    /// Sets the appearance mode preference (`System`, `Light`, or `Dark`), resolves live `ThemeMode`, and persists to user preferences.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared reactive client state reference.
    /// - `ThemeModePreference` - Desired appearance preference.
    /// - `bool` - Active host OS dark-mode flag used when `pref == ThemeModePreference::System`.
    pub fn set_theme_mode_preference(&self, pref: ThemeModePreference, system_prefers_dark: bool) {
        self.get_theme()
            .set_mode_preference(pref, system_prefers_dark);
        let mode_str: &str = match pref {
            ThemeModePreference::System => THEME_MODE_SYSTEM,
            ThemeModePreference::Light => THEME_MODE_LIGHT,
            ThemeModePreference::Dark => THEME_MODE_DARK,
        };
        let mut prefs: UserPreferences = self.get_user_preferences().get_untracked();
        let _: &mut UserPreferences = prefs.set_theme_mode(mode_str.to_string());
        let clean: UserPreferences = prefs.sanitized();
        let _: bool = self.get_user_preferences().set_if_changed(clean);
        self.refresh_composer_telemetry();
        self.persist_unified_client_config();
        Context::notify_frame_needed();
    }

    /// Toggles Light and Dark theme modes cleanly in place and persists to user preferences.
    pub fn toggle_theme_mode(&self) {
        self.get_theme().toggle_mode();
        let next_mode: ThemeMode = self.get_theme().get_mode().get_untracked();
        let mut prefs: UserPreferences = self.get_user_preferences().get_untracked();
        let mode_str: &str = if next_mode == ThemeMode::Dark {
            THEME_MODE_DARK
        } else {
            THEME_MODE_LIGHT
        };
        let _: &mut UserPreferences = prefs.set_theme_mode(mode_str.to_string());
        let clean: UserPreferences = prefs.sanitized();
        let _: bool = self.get_user_preferences().set_if_changed(clean);
        self.refresh_composer_telemetry();
        self.persist_unified_client_config();
        Context::notify_frame_needed();
    }

    /// Selects one of the 17 built-in `euv-ui` design schemes live and persists to user preferences.
    ///
    /// # Arguments
    ///
    /// - `DesignScheme` - Target design scheme variant.
    pub fn select_design_scheme(&self, scheme: DesignScheme) {
        self.get_theme().select_scheme(scheme);
        let mut prefs: UserPreferences = self.get_user_preferences().get_untracked();
        let _: &mut UserPreferences = prefs.set_design_scheme(scheme.as_str().to_string());
        let clean: UserPreferences = prefs.sanitized();
        let _: bool = self.get_user_preferences().set_if_changed(clean);
        self.refresh_composer_telemetry();
        self.persist_unified_client_config();
        Context::notify_frame_needed();
    }

    /// Dispatches an RPC request to either the local runtime engine or the connected remote PC/Mobile peer.
    ///
    /// # Arguments
    ///
    /// - `AgentRpcRequest` - Typed RPC request to execute.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Response from the local engine or remote peer bridge.
    pub fn dispatch_target_rpc(&self, request: AgentRpcRequest) -> AgentRpcResponse {
        let active_id: String = self.get_active_thread_id().get_untracked();
        self.dispatch_rpc_for_thread(&active_id, request)
    }

    /// Dispatches an [`AgentRpcRequest`] scoped to `thread_id`'s execution target (`RemotePc` paired PC, legacy `RemotePeer`, or `Local` engine).
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier owning the operation.
    /// - `AgentRpcRequest` - Typed RPC request to execute.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Response returned by the target PC or local engine.
    pub fn dispatch_rpc_for_thread(
        &self,
        thread_id: &str,
        request: AgentRpcRequest,
    ) -> AgentRpcResponse {
        if let ThreadExecutionTarget::RemotePc { pc_id, .. } =
            self.thread_execution_target(thread_id)
        {
            let Some(peer) = self.find_paired_pc(&pc_id) else {
                return AgentRpcResponse::Error {
                    code: RPC_ERR_EXECUTION_FAILED.to_string(),
                    message: ERR_PAIRED_PC_NOT_FOUND.to_string(),
                };
            };
            let client: PeerBridgeClient =
                PeerBridgeClient::new(peer.get_endpoint_url().clone(), peer.get_token().clone());
            return match client.call(&request) {
                Ok(resp) => {
                    self.set_remote_peer_online(&pc_id, true);
                    resp
                }
                Err(message) => {
                    self.set_remote_peer_online(&pc_id, false);
                    AgentRpcResponse::Error {
                        code: RPC_ERR_EXECUTION_FAILED.to_string(),
                        message,
                    }
                }
            };
        }
        let target: ExecutionTarget = self.get_execution_target().get_untracked();
        if target == ExecutionTarget::RemotePeer {
            let conn: PeerConnectionConfig = self.get_peer_connection().get_untracked();
            if !conn.get_connected() {
                return AgentRpcResponse::Error {
                    code: RPC_ERR_EXECUTION_FAILED.to_string(),
                    message: MSG_REMOTE_NOT_CONNECTED.to_string(),
                };
            }
            let client: PeerBridgeClient = PeerBridgeClient::new(
                conn.get_endpoint_url().clone(),
                conn.get_auth_token().clone(),
            );
            match client.call(&request) {
                Ok(resp) => resp,
                Err(message) => AgentRpcResponse::Error {
                    code: RPC_ERR_EXECUTION_FAILED.to_string(),
                    message,
                },
            }
        } else {
            self.get_engine().dispatch_rpc(request)
        }
    }

    /// Appends a structured log row to the virtualized `EuvLogViewer` buffer.
    ///
    /// # Arguments
    ///
    /// - `LogLevel` - Log severity level.
    /// - `&str` - Originating subsystem tag.
    /// - `String` - Log line text.
    pub fn push_log(&self, level: LogLevel, source: &str, message: String) {
        let next_id: u64 = self.get_next_log_id().get();
        self.get_next_log_id().set(next_id.saturating_add(1));
        let entry: LogEntry = LogEntry::new(
            next_id,
            AgentRuntimeEngine::current_timestamp(),
            level,
            source.to_string(),
            message,
        );
        let mut entries: Vec<LogEntry> = self.get_log_entries().get_untracked();
        entries.push(entry);
        if entries.len() > MAX_CLIENT_LOG_ENTRIES {
            let overflow: usize = entries.len() - MAX_CLIENT_LOG_ENTRIES;
            let _: Vec<LogEntry> = entries.drain(0..overflow).collect();
        }
        let _: bool = self.get_log_entries().set(entries);
    }

    /// Estimates token count for arbitrary UTF-8 text (CJK ~1.5 chars/token, ASCII ~4 chars/token).
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 text.
    ///
    /// # Returns
    ///
    /// - `u64` - Estimated token count (`>= 1` when non-empty).
    #[must_use]
    pub fn estimate_text_tokens(text: &str) -> u64 {
        let trimmed: &str = text.trim();
        if trimmed.is_empty() {
            return 0;
        }
        let mut ascii_chars: u64 = 0;
        let mut non_ascii_chars: u64 = 0;
        for ch in trimmed.chars() {
            if ch.is_ascii() {
                ascii_chars += 1;
            } else {
                non_ascii_chars += 1;
            }
        }
        let ascii_tok: u64 = ascii_chars.div_ceil(4);
        let cjk_tok: u64 = (non_ascii_chars.saturating_mul(2)).div_ceil(3);
        ascii_tok.saturating_add(cjk_tok).max(1)
    }

    /// Formats a token count concisely (`940` -> `"940"`, `2450` -> `"2.5k"`).
    ///
    /// # Arguments
    ///
    /// - `u64` - Token count.
    ///
    /// # Returns
    ///
    /// - `String` - Compact human-readable token count string.
    #[must_use]
    pub fn format_compact_tokens(tokens: u64) -> String {
        if tokens >= 1_000_000 {
            format!("{:.1}M", (tokens as f64) / 1_000_000.0)
        } else if tokens >= 1_000 {
            format!("{:.1}k", (tokens as f64) / 1_000.0)
        } else {
            tokens.to_string()
        }
    }

    /// Formats elapsed duration concisely (`420` -> `"420ms"`, `1420` -> `"1.4s"`).
    ///
    /// # Arguments
    ///
    /// - `u64` - Elapsed duration in milliseconds.
    ///
    /// # Returns
    ///
    /// - `String` - Compact human-readable duration string.
    #[must_use]
    pub fn format_compact_duration(ms: u64) -> String {
        if ms >= 1_000 {
            format!("{:.1}s", (ms as f64) / 1_000.0)
        } else {
            format!("{ms}ms")
        }
    }

    /// Resolves the active model profile's configured context window token capacity, falling back to [`DEFAULT_MODEL_CONTEXT_WINDOW`] when unset or `0`.
    ///
    /// # Returns
    ///
    /// - `u64` - Context window size in tokens.
    #[must_use]
    pub fn active_context_window_tokens(&self) -> u64 {
        let store: ModelConfigStore = self.get_model_store().get_untracked();
        if let Some(profile) = store.active_profile()
            && profile.get_context_window() > 0
        {
            return u64::from(profile.get_context_window());
        }
        u64::from(DEFAULT_MODEL_CONTEXT_WINDOW)
    }

    /// Computes current conversation context occupancy as an integer percentage (`0..=100`).
    ///
    /// # Returns
    ///
    /// - `u8` - Current context occupancy percentage clamped to `0..=100`.
    #[must_use]
    pub fn context_occupancy_pct(&self) -> u8 {
        let messages: Vec<ChatMessageData> = self.get_chat_messages().get_untracked();
        let est_ctx: u64 = messages
            .iter()
            .map(|m: &ChatMessageData| Self::estimate_text_tokens(m.get_content().as_str()))
            .sum::<u64>();
        let last_ctx: u64 = self.get_last_context_tokens().get();
        let ctx_tokens: u64 = last_ctx.max(est_ctx);
        let ctx_limit: u64 = self.active_context_window_tokens().max(1);
        ctx_tokens
            .saturating_mul(100)
            .checked_div(ctx_limit)
            .unwrap_or(0)
            .min(100) as u8
    }

    /// Truncates a multi-line message into a compact single-line summary snippet bounded by `max_chars`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw message text.
    /// - `usize` - Maximum UTF-8 character budget.
    ///
    /// # Returns
    ///
    /// - `String` - Normalized concise single-line snippet.
    #[must_use]
    fn truncate_compact_line(raw: &str, max_chars: usize) -> String {
        let collapsed: String = raw
            .lines()
            .map(str::trim)
            .filter(|line: &&str| !line.is_empty())
            .collect::<Vec<&str>>()
            .join(" ");
        let count: usize = collapsed.chars().count();
        if count <= max_chars {
            return collapsed;
        }
        let prefix: String = collapsed.chars().take(max_chars).collect();
        format!("{prefix}…")
    }

    /// Extracts deduplicated workspace-relative file paths referenced inside `text` into `out`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Turn text to scan for file path tokens.
    /// - `&mut Vec<String>` - Output list receiving unique paths up to `COMPACT_MAX_PATH_ITEMS`.
    fn extract_referenced_paths(text: &str, out: &mut Vec<String>) {
        if out.len() >= COMPACT_MAX_PATH_ITEMS {
            return;
        }
        for raw_token in text.split_whitespace() {
            if out.len() >= COMPACT_MAX_PATH_ITEMS {
                break;
            }
            let cleaned: &str = raw_token.trim_matches(|ch: char| {
                matches!(
                    ch,
                    '`' | '"' | '\'' | '(' | ')' | '[' | ']' | '{' | '}' | ',' | ';' | ':'
                )
            });
            if cleaned.len() < 4
                || cleaned.contains(COMPACT_URL_SCHEME_MARKER)
                || cleaned.starts_with('/')
            {
                continue;
            }
            let has_sep_and_ext: bool = cleaned.contains('/') && cleaned.contains('.');
            if !has_sep_and_ext {
                continue;
            }
            if !out.iter().any(|existing: &String| existing == cleaned) {
                out.push(cleaned.to_string());
            }
        }
    }

    /// Synthesizes a concise structured `[Context Compacted]` Markdown summary from archived conversation turns.
    ///
    /// # Arguments
    ///
    /// - `&[ChatMessageData]` - Older messages being archived out of the active window.
    /// - `usize` - Number of most recent turns retained verbatim.
    /// - `&str` - Compaction trigger label (`"auto-threshold"` or `"manual"`).
    ///
    /// # Returns
    ///
    /// - `String` - Structured summary Markdown preserving goals, findings, paths, and command outcomes.
    #[must_use]
    fn build_compacted_summary_markdown(
        older: &[ChatMessageData],
        kept_count: usize,
        trigger_label: &str,
    ) -> String {
        let mut goals: Vec<String> = Vec::new();
        let mut findings: Vec<String> = Vec::new();
        let mut paths: Vec<String> = Vec::new();
        let mut commands: Vec<String> = Vec::new();
        for msg in older.iter() {
            let body: &str = msg.get_content().as_str();
            Self::extract_referenced_paths(body, &mut paths);
            let trimmed: &str = body.trim();
            if trimmed.is_empty() {
                continue;
            }
            if trimmed.starts_with('!') || trimmed.starts_with('/') {
                if commands.len() < COMPACT_MAX_CMD_ITEMS {
                    commands.push(Self::truncate_compact_line(trimmed, COMPACT_MAX_GOAL_CHARS));
                }
                continue;
            }
            match msg.get_role() {
                ChatRole::User => {
                    if goals.len() < COMPACT_MAX_GOAL_ITEMS {
                        goals.push(Self::truncate_compact_line(trimmed, COMPACT_MAX_GOAL_CHARS));
                    }
                }
                ChatRole::Assistant | ChatRole::System => {
                    if findings.len() < COMPACT_MAX_FINDING_ITEMS {
                        findings.push(Self::truncate_compact_line(
                            trimmed,
                            COMPACT_MAX_FINDING_CHARS,
                        ));
                    }
                }
            }
        }
        let mut lines: Vec<String> = vec![format!(
            "**{COMPACT_HEADER_MARKER}** ({trigger_label}) · summarized {} earlier turn(s), kept {kept_count} recent turn(s).",
            older.len()
        )];
        if !goals.is_empty() {
            lines.push("### User Goals".to_string());
            for item in goals.iter() {
                lines.push(format!("- {item}"));
            }
        }
        if !findings.is_empty() {
            lines.push("### Key Findings".to_string());
            for item in findings.iter() {
                lines.push(format!("- {item}"));
            }
        }
        if !paths.is_empty() {
            let path_joined: String = paths
                .iter()
                .map(|p: &String| format!("`{p}`"))
                .collect::<Vec<String>>()
                .join(", ");
            lines.push(format!("### Referenced Paths\n{path_joined}"));
        }
        if !commands.is_empty() {
            lines.push("### Commands & Outcomes".to_string());
            for cmd in commands.iter() {
                lines.push(format!("- `{cmd}`"));
            }
        }
        lines.join("\n")
    }

    /// Trims an oversized chat message body down to `max_chars`, preserving head and tail context around a truncation notice.
    ///
    /// # Arguments
    ///
    /// - `&str` - Original message text.
    /// - `usize` - Maximum UTF-8 character budget to preserve.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Trimmed message text when `raw` exceeded `max_chars`, or `None` when already within budget.
    #[must_use]
    fn trim_oversized_chat_body(raw: &str, max_chars: usize) -> Option<String> {
        let count: usize = raw.chars().count();
        if count <= max_chars || max_chars < 256 {
            return None;
        }
        let head_len: usize = (max_chars * 2) / 3;
        let tail_len: usize = max_chars.saturating_sub(head_len);
        let head: String = raw.chars().take(head_len).collect();
        let tail: String = raw.chars().skip(count.saturating_sub(tail_len)).collect();
        Some(format!("{head}{COMPACT_BODY_TRUNCATED_NOTE}{tail}"))
    }

    /// Compacts older turns in the active conversation into a single structured `[Context Compacted]` summary while preserving the newest turns verbatim, lowering `effective_keep` or trimming oversized bodies when overflowing with few messages.
    ///
    /// # Arguments
    ///
    /// - `&str` - Trigger label (`"auto-threshold"`, `"overflow-protection"`, or `"manual"`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when older turns were compacted or oversized bodies were trimmed; `false` when nothing could be compacted.
    pub fn compact_active_conversation(&self, trigger_label: &str) -> bool {
        let prefs: UserPreferences = self.get_user_preferences().get_untracked().sanitized();
        let keep_recent: usize = prefs.get_auto_compact_keep_recent_turns();
        let keep_ratio_pct: u8 = prefs.get_auto_compact_keep_ratio_pct();
        let threshold: u8 = prefs.get_auto_compact_threshold_pct();
        let msgs: Vec<ChatMessageData> = self.get_chat_messages().get_untracked();
        if msgs.is_empty() {
            return false;
        }
        let cur_occ: u8 = self.context_occupancy_pct();
        let is_overflowing: bool = cur_occ >= threshold || cur_occ >= COMPACT_OVERFLOW_PROTECT_PCT;
        let ctx_limit: u64 = self.active_context_window_tokens().max(1);
        let keep_token_budget: u64 = ctx_limit
            .saturating_mul(u64::from(keep_ratio_pct))
            .checked_div(100)
            .unwrap_or(ctx_limit / 3)
            .max(1);
        let per_msg_char_budget: usize = ((ctx_limit.saturating_mul(2))
            .checked_div((msgs.len() as u64).max(2))
            .unwrap_or(2_048))
        .clamp(512, 16_000) as usize;
        let mut ratio_fit_turns: usize = 0;
        let mut ratio_acc_tokens: u64 = 0;
        for item in msgs.iter().rev() {
            let tok: u64 = Self::estimate_text_tokens(item.get_content().as_str());
            if ratio_fit_turns >= COMPACT_MIN_KEEP_TURNS
                && ratio_acc_tokens.saturating_add(tok) > keep_token_budget
            {
                break;
            }
            ratio_acc_tokens = ratio_acc_tokens.saturating_add(tok);
            ratio_fit_turns += 1;
        }
        let mut effective_keep: usize =
            keep_recent.min(ratio_fit_turns.max(COMPACT_MIN_KEEP_TURNS));
        if msgs.len() <= effective_keep && is_overflowing {
            effective_keep = COMPACT_MIN_KEEP_TURNS.min(msgs.len().saturating_sub(1));
        }
        let before_tokens: u64 = msgs
            .iter()
            .map(|m: &ChatMessageData| Self::estimate_text_tokens(m.get_content().as_str()))
            .sum::<u64>();
        if msgs.len() <= effective_keep || effective_keep == 0 {
            if !is_overflowing && trigger_label != COMPACT_TRIGGER_MANUAL {
                return false;
            }
            let mut trimmed_msgs: Vec<ChatMessageData> = msgs.clone();
            let mut trimmed_any: bool = false;
            for item in trimmed_msgs.iter_mut() {
                if let Some(shorter) =
                    Self::trim_oversized_chat_body(item.get_content(), per_msg_char_budget)
                {
                    let _: &mut ChatMessageData = item.set_content(shorter);
                    trimmed_any = true;
                }
            }
            if !trimmed_any {
                return false;
            }
            let mut charter: TaskCharter = self.get_task_charter().get_untracked();
            charter.record_compaction();
            let _: bool = self.get_task_charter().set(charter);
            let compacted_tokens: u64 = trimmed_msgs
                .iter()
                .map(|m: &ChatMessageData| Self::estimate_text_tokens(m.get_content().as_str()))
                .sum::<u64>();
            let saved_compact: u64 = before_tokens.saturating_sub(compacted_tokens);
            if saved_compact > 0 {
                let mut metrics: CoordinationMetrics =
                    self.get_coordination_metrics().get_untracked();
                let total_saved: u64 = metrics
                    .get_compaction_tokens_saved()
                    .saturating_add(saved_compact);
                let _: &mut CoordinationMetrics = metrics.set_compaction_tokens_saved(total_saved);
                let _: bool = self.get_coordination_metrics().set(metrics);
            }
            let _: bool = self.get_chat_messages().set(trimmed_msgs);
            self.get_last_context_tokens().set(compacted_tokens);
            self.refresh_composer_telemetry();
            self.sync_active_thread_snapshot();
            let new_pct: u8 = self.context_occupancy_pct();
            self.push_log(
                LogLevel::Info,
                LOG_SRC_MODEL,
                format!(
                    "Compacted oversized context ({trigger_label}): trimmed bodies, est {compacted_tokens} tok ({new_pct}%)"
                ),
            );
            return true;
        }
        let mut split_idx: usize = msgs.len().saturating_sub(effective_keep);
        let mut recent: Vec<ChatMessageData> = msgs[split_idx..].to_vec();
        let recent_tokens: u64 = recent
            .iter()
            .map(|m: &ChatMessageData| Self::estimate_text_tokens(m.get_content().as_str()))
            .sum::<u64>();
        let recent_occ: u8 = recent_tokens
            .saturating_mul(100)
            .checked_div(ctx_limit)
            .unwrap_or(0)
            .min(100) as u8;
        if is_overflowing
            && (recent_occ >= threshold || recent_occ >= COMPACT_OVERFLOW_PROTECT_PCT)
            && effective_keep > COMPACT_MIN_KEEP_TURNS
        {
            effective_keep = COMPACT_MIN_KEEP_TURNS;
            split_idx = msgs.len().saturating_sub(effective_keep);
            recent = msgs[split_idx..].to_vec();
        }
        let older: &[ChatMessageData] = &msgs[..split_idx];
        let mut charter: TaskCharter = self.get_task_charter().get_untracked();
        if charter.get_goal().trim().is_empty()
            && let Some(first_user) = msgs
                .iter()
                .find(|m: &&ChatMessageData| m.get_role() == ChatRole::User)
        {
            let _: bool = charter.init_goal_if_empty(first_user.get_content().as_str());
        }
        charter.record_compaction();
        let mut summary_md: String =
            Self::build_compacted_summary_markdown(older, recent.len(), trigger_label);
        let charter_block: String = charter.render_compaction_section();
        if !charter_block.is_empty() {
            summary_md = format!("{charter_block}\n\n{summary_md}");
        }
        let _: bool = self.get_task_charter().set(charter);
        let seq: u64 = self.get_next_msg_seq().get();
        self.get_next_msg_seq().set(seq.saturating_add(1));
        let summary_id: String = format!("turn-{seq}");
        let summary_est: u64 = Self::estimate_text_tokens(summary_md.as_str());
        let mut summary_msg: ChatMessageData = ChatMessageData::new(
            summary_id,
            ChatRole::Assistant,
            CHAT_AUTHOR_CLIENT.to_string(),
            AgentRuntimeEngine::current_timestamp(),
            summary_md,
        );
        let _: &mut ChatMessageData = summary_msg
            .set_token_usage(format!("~{} tok", Self::format_compact_tokens(summary_est)));
        let post_split_tokens: u64 = summary_est.saturating_add(
            recent
                .iter()
                .map(|m: &ChatMessageData| Self::estimate_text_tokens(m.get_content().as_str()))
                .sum::<u64>(),
        );
        let post_split_occ: u8 = post_split_tokens
            .saturating_mul(100)
            .checked_div(ctx_limit)
            .unwrap_or(0)
            .min(100) as u8;
        if is_overflowing
            && (post_split_occ >= threshold || post_split_occ >= COMPACT_OVERFLOW_PROTECT_PCT)
        {
            let kept_budget: usize = ((ctx_limit.saturating_mul(2))
                .checked_div((recent.len() as u64).saturating_add(1))
                .unwrap_or(2_048))
            .clamp(512, 16_000) as usize;
            for item in recent.iter_mut() {
                if let Some(shorter) =
                    Self::trim_oversized_chat_body(item.get_content(), kept_budget)
                {
                    let _: &mut ChatMessageData = item.set_content(shorter);
                }
            }
        }
        let mut compacted: Vec<ChatMessageData> = Vec::with_capacity(recent.len() + 1);
        compacted.push(summary_msg);
        compacted.extend(recent);
        let kept_ids: Vec<String> = compacted
            .iter()
            .map(|m: &ChatMessageData| m.get_id().clone())
            .collect();
        let mut per_msg: BTreeMap<String, Vec<DynamicUiBlock>> =
            self.get_message_blocks().get_untracked();
        per_msg.retain(|id: &String, _: &mut Vec<DynamicUiBlock>| {
            kept_ids.iter().any(|kept: &String| kept == id)
        });
        let _: bool = self.get_message_blocks().set(per_msg);
        let mut per_reason: BTreeMap<String, String> =
            self.get_message_reasonings().get_untracked();
        per_reason
            .retain(|id: &String, _: &mut String| kept_ids.iter().any(|kept: &String| kept == id));
        let _: bool = self.get_message_reasonings().set(per_reason);
        let mut per_timeline: BTreeMap<String, Vec<ChatTimelineSegment>> =
            self.get_message_timelines().get_untracked();
        per_timeline.retain(|id: &String, _: &mut Vec<ChatTimelineSegment>| {
            kept_ids.iter().any(|kept: &String| kept == id)
        });
        let _: bool = self.get_message_timelines().set(per_timeline);
        let compacted_tokens: u64 = compacted
            .iter()
            .map(|m: &ChatMessageData| Self::estimate_text_tokens(m.get_content().as_str()))
            .sum::<u64>();
        let saved_compact: u64 = before_tokens.saturating_sub(compacted_tokens);
        if saved_compact > 0 {
            let mut metrics: CoordinationMetrics = self.get_coordination_metrics().get_untracked();
            let total_saved: u64 = metrics
                .get_compaction_tokens_saved()
                .saturating_add(saved_compact);
            let _: &mut CoordinationMetrics = metrics.set_compaction_tokens_saved(total_saved);
            let _: bool = self.get_coordination_metrics().set(metrics);
        }
        let _: bool = self.get_chat_messages().set(compacted);
        self.get_last_context_tokens().set(compacted_tokens);
        self.refresh_composer_telemetry();
        self.sync_active_thread_snapshot();
        let new_pct: u8 = self.context_occupancy_pct();
        self.push_log(
            LogLevel::Info,
            LOG_SRC_MODEL,
            format!(
                "Compacted context ({trigger_label}): archived {split_idx} turn(s), kept {effective_keep}, est {compacted_tokens} tok ({new_pct}%)"
            ),
        );
        true
    }

    /// Evaluates configured auto-compaction thresholds and hard 95% overflow protection, automatically compacting the active conversation when exceeded.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when automatic context compaction executed.
    pub fn maybe_auto_compact_context(&self) -> bool {
        let prefs: UserPreferences = self.get_user_preferences().get_untracked().sanitized();
        let occupancy: u8 = self.context_occupancy_pct();
        let threshold: u8 = prefs.get_auto_compact_threshold_pct();
        let hard_overflow: bool = occupancy >= COMPACT_OVERFLOW_PROTECT_PCT;
        if !hard_overflow && (!prefs.get_auto_compact_enabled() || occupancy < threshold) {
            return false;
        }
        let trigger: &str = if !prefs.get_auto_compact_enabled() && hard_overflow {
            COMPACT_TRIGGER_OVERFLOW
        } else {
            COMPACT_TRIGGER_AUTO
        };
        if self.compact_active_conversation(trigger) {
            let banner: String = if trigger == COMPACT_TRIGGER_OVERFLOW {
                format!(
                    "Auto-compacted context (overflow protection {COMPACT_OVERFLOW_PROTECT_PCT}%)"
                )
            } else {
                format!("Auto-compacted context (threshold {threshold}%)")
            };
            let _: bool = self.get_status_banner().set_if_changed(banner);
            return true;
        }
        false
    }

    /// Recomputes and updates `composer_telemetry` displayed directly to the left of the Send button.
    pub fn refresh_composer_telemetry(&self) {
        let streaming: bool = self.get_composer_streaming().get_untracked();
        let stream_est: u64 = if streaming {
            self.get_streaming_msg_content()
                .with_ref(|stream_buf: &String| Self::estimate_text_tokens(stream_buf.as_str()))
        } else {
            0
        };
        let (est_ctx, messages_empty): (u64, bool) =
            self.get_chat_messages()
                .with_ref(|messages: &Vec<ChatMessageData>| {
                    let estimated: u64 = messages
                        .iter()
                        .map(|m: &ChatMessageData| {
                            Self::estimate_text_tokens(m.get_content().as_str())
                        })
                        .sum::<u64>()
                        .saturating_add(stream_est);
                    (estimated, messages.is_empty())
                });
        let last_ctx: u64 = self.get_last_context_tokens().get();
        let ctx_tokens: u64 = last_ctx.max(est_ctx);
        let total_tokens: u64 = self
            .get_session_total_tokens()
            .get()
            .saturating_add(stream_est)
            .max(est_ctx);
        let elapsed_ms: u64 = if streaming {
            self.active_stream_elapsed_ms()
        } else {
            self.get_last_turn_elapsed_ms().get()
        };
        if !streaming && messages_empty && total_tokens == 0 && elapsed_ms == 0 {
            let _: bool = self.get_composer_telemetry().set_if_changed(String::new());
            return;
        }
        let ctx_limit: u64 = self.active_context_window_tokens().max(1);
        let pct_f: f64 = ((ctx_tokens as f64) * 100.0) / (ctx_limit as f64);
        let ctx_pct: String = if ctx_tokens == 0 {
            "0%".to_string()
        } else if pct_f < 1.0 {
            "<1%".to_string()
        } else {
            format!("{}%", pct_f.round().min(100.0) as u64)
        };
        let tok_str: String = format!("{} tok", Self::format_compact_tokens(total_tokens));
        let next_caption: String = if streaming {
            if elapsed_ms > 0 {
                format!(
                    "{} · {tok_str} · ctx {ctx_pct}",
                    Self::format_compact_duration(elapsed_ms)
                )
            } else {
                format!("Streaming… · {tok_str} · ctx {ctx_pct}")
            }
        } else if elapsed_ms > 0 {
            format!(
                "{} · {tok_str} · ctx {ctx_pct}",
                Self::format_compact_duration(elapsed_ms)
            )
        } else {
            format!("{tok_str} · ctx {ctx_pct}")
        };
        let _: bool = self.get_composer_telemetry().set_if_changed(next_caption);
    }

    /// Appends a chat message and extracts any embedded native `euv-ui` dynamic UI blocks.
    ///
    /// # Arguments
    ///
    /// - `ChatRole` - Participant role (`User`, `Assistant`, or `System`).
    /// - `&str` - Display author label.
    /// - `String` - Raw Markdown content (optionally containing fenced `euv-ui` blocks).
    /// - `Vec<DynamicUiBlock>` - Additional structured dynamic UI blocks emitted programmatically.
    pub fn push_chat_turn(
        &self,
        role: ChatRole,
        author: &str,
        content: String,
        extra_blocks: Vec<DynamicUiBlock>,
    ) {
        self.push_chat_turn_with_usage(role, author, content, extra_blocks, None);
    }

    /// Appends a chat message with an explicit or estimated per-message token usage caption shown on hover.
    ///
    /// # Arguments
    ///
    /// - `ChatRole` - Participant role (`User`, `Assistant`, or `System`).
    /// - `&str` - Display author label.
    /// - `String` - Raw Markdown content (optionally containing fenced `euv-ui` blocks).
    /// - `Vec<DynamicUiBlock>` - Additional structured dynamic UI blocks emitted programmatically.
    /// - `Option<String>` - Optional explicit token usage caption (falls back to estimated tokens when `None`).
    pub fn push_chat_turn_with_usage(
        &self,
        role: ChatRole,
        author: &str,
        content: String,
        extra_blocks: Vec<DynamicUiBlock>,
        token_usage_override: Option<String>,
    ) {
        let _: String = self.push_chat_turn_with_usage_returning_id(
            role,
            author,
            content,
            extra_blocks,
            token_usage_override,
        );
    }

    /// Appends a chat message with an explicit or estimated per-message token usage caption and returns its stable message identifier.
    ///
    /// # Arguments
    ///
    /// - `ChatRole` - Participant role (`User`, `Assistant`, or `System`).
    /// - `&str` - Display author label.
    /// - `String` - Raw Markdown content (optionally containing fenced `euv-ui` blocks).
    /// - `Vec<DynamicUiBlock>` - Additional structured dynamic UI blocks emitted programmatically.
    /// - `Option<String>` - Optional explicit token usage caption (falls back to estimated tokens when `None`).
    ///
    /// # Returns
    ///
    /// - `String` - Newly assigned stable chat message identifier.
    pub fn push_chat_turn_with_usage_returning_id(
        &self,
        role: ChatRole,
        author: &str,
        content: String,
        extra_blocks: Vec<DynamicUiBlock>,
        token_usage_override: Option<String>,
    ) -> String {
        let active_id: String = self.get_active_thread_id().get_untracked();
        self.append_message_to_thread_returning_id(
            &active_id,
            role,
            author,
            (content, String::new()),
            extra_blocks,
            token_usage_override,
        )
    }

    /// Appends a chat message with optional persisted reasoning text and dynamic UI blocks to `thread_id`, updating foreground reactive signals when visible or mutating the background thread snapshot directly without clobbering the active view.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    /// - `ChatRole` - Participant role (`User`, `Assistant`, or `System`).
    /// - `&str` - Display author label.
    /// - `(String, String)` - `(markdown_content, reasoning_content)` pair for the message.
    /// - `Vec<DynamicUiBlock>` - Additional structured dynamic UI blocks emitted programmatically.
    /// - `Option<String>` - Optional explicit token usage caption (falls back to estimated tokens when `None`).
    ///
    /// # Returns
    ///
    /// - `String` - Newly assigned stable chat message identifier.
    pub fn append_message_to_thread_returning_id(
        &self,
        thread_id: &str,
        role: ChatRole,
        author: &str,
        body_and_reasoning: (String, String),
        extra_blocks: Vec<DynamicUiBlock>,
        token_usage_override: Option<String>,
    ) -> String {
        let (content, reasoning_content): (String, String) = body_and_reasoning;
        let seq: u64 = self.get_next_msg_seq().get();
        self.get_next_msg_seq().set(seq.saturating_add(1));
        let msg_id: String = format!("turn-{seq}");
        let parsed: ParsedAiResponse = DynamicUiBlock::parse_ai_response_segments(&content);
        let mut turn_blocks: Vec<DynamicUiBlock> = Vec::new();
        for seg in parsed.get_segments().iter() {
            if let ParsedResponseSegment::UiBlock(block) = seg {
                turn_blocks.push(block.clone());
            }
        }
        let mut seen_approval_ids: BTreeSet<String> = BTreeSet::new();
        for block in extra_blocks.into_iter() {
            if DynamicUiBlock::validate_block(&block).is_ok() {
                if let DynamicUiBlock::ApprovalGate {
                    ref approval_id, ..
                } = block
                    && !seen_approval_ids.insert(approval_id.clone())
                {
                    continue;
                }
                turn_blocks.push(block);
            }
        }
        let usage_text: String = token_usage_override.unwrap_or_else(|| {
            let est: u64 = Self::estimate_text_tokens(content.as_str());
            if est > 0 {
                format!("~{} tok", Self::format_compact_tokens(est))
            } else {
                String::new()
            }
        });
        let mut msg: ChatMessageData = ChatMessageData::new(
            msg_id.clone(),
            role,
            author.to_string(),
            AgentRuntimeEngine::current_timestamp(),
            content,
        );
        let _: &mut ChatMessageData = msg.set_token_usage(usage_text);
        let has_reasoning: bool = !reasoning_content.trim().is_empty();
        let active_id: String = self.get_active_thread_id().get_untracked();
        if thread_id == active_id.as_str() {
            if !turn_blocks.is_empty() {
                let mut blocks: Vec<DynamicUiBlock> = self.get_dynamic_blocks().get_untracked();
                for blk in turn_blocks.iter() {
                    if let DynamicUiBlock::ApprovalGate { approval_id, .. } = blk
                        && blocks.iter().any(|existing: &DynamicUiBlock| {
                            matches!(
                                existing,
                                DynamicUiBlock::ApprovalGate {
                                    approval_id: existing_id,
                                    ..
                                } if existing_id.as_str() == approval_id.as_str()
                            )
                        })
                    {
                        continue;
                    }
                    blocks.push(blk.clone());
                }
                if blocks.len() > 24 {
                    let overflow: usize = blocks.len() - 24;
                    let _: Vec<DynamicUiBlock> = blocks.drain(0..overflow).collect();
                }
                let _: bool = self.get_dynamic_blocks().set(blocks);
                let mut per_msg: BTreeMap<String, Vec<DynamicUiBlock>> =
                    self.get_message_blocks().get_untracked();
                let _: Option<Vec<DynamicUiBlock>> = per_msg.insert(msg_id.clone(), turn_blocks);
                let _: bool = self.get_message_blocks().set(per_msg);
            }
            if has_reasoning {
                let mut reasonings: BTreeMap<String, String> =
                    self.get_message_reasonings().get_untracked();
                let _: Option<String> = reasonings.insert(msg_id.clone(), reasoning_content);
                let _: bool = self.get_message_reasonings().set(reasonings);
            }
            let mut messages: Vec<ChatMessageData> = self.get_chat_messages().get_untracked();
            messages.push(msg);
            let _: bool = self.get_chat_messages().set(messages);
            self.refresh_composer_telemetry();
            self.sync_active_thread_snapshot();
            return msg_id;
        }
        let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        if let Some(entry) = threads
            .iter_mut()
            .find(|item: &&mut AgentConversationThread| item.get_id().as_str() == thread_id)
        {
            if entry.get_title().as_str() == DEFAULT_THREAD_TITLE
                && msg.get_role() == ChatRole::User
            {
                let compact: String = msg
                    .get_content()
                    .trim()
                    .chars()
                    .take(THREAD_TITLE_MAX_CHARS)
                    .collect::<String>()
                    .replace('\n', " ");
                if !compact.is_empty() {
                    let _: &mut AgentConversationThread = entry.set_title(compact.clone());
                    if self.get_active_thread_id().get_untracked().as_str() == thread_id {
                        self.sync_active_thread_title(&compact);
                    }
                }
            }
            let _: &mut AgentConversationThread =
                entry.set_updated_at(AgentRuntimeEngine::current_timestamp());
            entry.get_mut_messages().push(msg);
            if !turn_blocks.is_empty() {
                let dyn_list: &mut Vec<DynamicUiBlock> = entry.get_mut_dynamic_blocks();
                dyn_list.extend(turn_blocks.iter().cloned());
                if dyn_list.len() > 24 {
                    let overflow: usize = dyn_list.len() - 24;
                    let _: Vec<DynamicUiBlock> = dyn_list.drain(0..overflow).collect();
                }
                let _: Option<Vec<DynamicUiBlock>> = entry
                    .get_mut_message_blocks()
                    .insert(msg_id.clone(), turn_blocks);
            }
            if has_reasoning {
                let _: Option<String> = entry
                    .get_mut_message_reasonings()
                    .insert(msg_id.clone(), reasoning_content);
            }
        }
        let _: bool = self.get_threads().set(threads);
        self.persist_threads_store();
        msg_id
    }

    /// Returns the persisted inline dynamic UI blocks bound to `message_id` inside `thread_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    /// - `&str` - Stable chat message identifier.
    ///
    /// # Returns
    ///
    /// - `Vec<DynamicUiBlock>` - Ordered dynamic UI blocks associated with `message_id`.
    #[must_use]
    fn message_blocks_for_thread(&self, thread_id: &str, message_id: &str) -> Vec<DynamicUiBlock> {
        let active_id: String = self.get_active_thread_id().get_untracked();
        if thread_id == active_id.as_str() {
            return self
                .get_message_blocks()
                .get_untracked()
                .get(message_id)
                .cloned()
                .unwrap_or_default();
        }
        self.get_threads()
            .get_untracked()
            .iter()
            .find(|item: &&AgentConversationThread| item.get_id().as_str() == thread_id)
            .and_then(|item: &AgentConversationThread| item.get_message_blocks().get(message_id))
            .cloned()
            .unwrap_or_default()
    }

    /// Persists an exact chronological [`ChatTimelineSegment`] sequence for `message_id` on `thread_id` (foreground or background).
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    /// - `&str` - Stable chat message identifier owning this timeline.
    /// - `Vec<ChatTimelineSegment>` - Chronological segments to store.
    pub fn set_message_timeline_for_thread(
        &self,
        thread_id: &str,
        message_id: &str,
        timeline: Vec<ChatTimelineSegment>,
    ) {
        let active_id: String = self.get_active_thread_id().get_untracked();
        if thread_id == active_id.as_str() {
            let mut map: BTreeMap<String, Vec<ChatTimelineSegment>> =
                self.get_message_timelines().get_untracked();
            let _: Option<Vec<ChatTimelineSegment>> = map.insert(message_id.to_string(), timeline);
            let _: bool = self.get_message_timelines().set(map);
            self.sync_active_thread_snapshot();
            return;
        }
        let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        if let Some(entry) = threads
            .iter_mut()
            .find(|item: &&mut AgentConversationThread| item.get_id().as_str() == thread_id)
        {
            let _: Option<Vec<ChatTimelineSegment>> = entry
                .get_mut_message_timelines()
                .insert(message_id.to_string(), timeline);
        }
        let _: bool = self.get_threads().set(threads);
        self.persist_threads_store();
    }

    /// Finds the pending LLM approval metadata matching `approval_id` on `thread_id`, if this approval belongs to a suspended LLM tool call.
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning conversation thread identifier.
    /// - `&str` - Pending approval identifier (`apr-...`).
    ///
    /// # Returns
    ///
    /// - `Option<LlmPendingApproval>` - Cloned suspended LLM approval metadata when present.
    #[must_use]
    fn find_pending_llm_approval(
        &self,
        thread_id: &str,
        approval_id: &str,
    ) -> Option<LlmPendingApproval> {
        let Self {
            pending_tool_resumes,
            ..
        } = self;
        pending_tool_resumes
            .borrow()
            .get(thread_id)
            .and_then(|st: &PendingToolResumeState| {
                st.get_pending()
                    .iter()
                    .find(|item: &&LlmPendingApproval| {
                        item.get_approval_id().as_str() == approval_id
                    })
                    .cloned()
            })
    }

    /// Removes resolved `ApprovalGate` blocks matching `approval_id` across foreground signals and `owner_thread_id`, keeping timeline block indices consistent.
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning conversation thread identifier.
    /// - `&str` - Resolved approval identifier to prune.
    fn prune_approval_gate_for_thread(&self, owner_thread_id: &str, approval_id: &str) {
        let active_id: String = self.get_active_thread_id().get_untracked();
        let mut remaining_blocks: Vec<DynamicUiBlock> = self.get_dynamic_blocks().get_untracked();
        remaining_blocks.retain(|b: &DynamicUiBlock| match b {
            DynamicUiBlock::ApprovalGate {
                approval_id: bid, ..
            } => bid.as_str() != approval_id,
            _ => true,
        });
        let _: bool = self.get_dynamic_blocks().set(remaining_blocks);
        let mut per_msg: BTreeMap<String, Vec<DynamicUiBlock>> =
            self.get_message_blocks().get_untracked();
        let mut per_timelines: BTreeMap<String, Vec<ChatTimelineSegment>> =
            self.get_message_timelines().get_untracked();
        prune_approval_gates_from_blocks_and_timelines(
            approval_id,
            &mut per_msg,
            &mut per_timelines,
        );
        let _: bool = self.get_message_blocks().set(per_msg);
        let _: bool = self.get_message_timelines().set(per_timelines);
        if owner_thread_id != active_id.as_str() {
            let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
            if let Some(entry) = threads
                .iter_mut()
                .find(|t: &&mut AgentConversationThread| t.get_id().as_str() == owner_thread_id)
            {
                entry
                    .get_mut_dynamic_blocks()
                    .retain(|b: &DynamicUiBlock| match b {
                        DynamicUiBlock::ApprovalGate {
                            approval_id: bid, ..
                        } => bid.as_str() != approval_id,
                        _ => true,
                    });
                let mut bg_blocks: BTreeMap<String, Vec<DynamicUiBlock>> =
                    entry.get_message_blocks().clone();
                let mut bg_timelines: BTreeMap<String, Vec<ChatTimelineSegment>> =
                    entry.get_message_timelines().clone();
                prune_approval_gates_from_blocks_and_timelines(
                    approval_id,
                    &mut bg_blocks,
                    &mut bg_timelines,
                );
                let _: &mut AgentConversationThread = entry
                    .set_message_blocks(bg_blocks)
                    .set_message_timelines(bg_timelines);
            }
            let _: bool = self.get_threads().set(threads);
        }
    }

    /// Updates the suspended LLM tool call's existing [`AgentCallRecord`] in-place (or attaches one to the pre-approval assistant turn) without emitting standalone prose or code-wall bubbles.
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning conversation thread identifier.
    /// - `&LlmPendingApproval` - Suspended LLM tool approval metadata.
    /// - `(AgentCallStatus, u64)` - Terminal `(status, duration_ms)` tuple.
    /// - `(Option<String>, String)` - Tuple of `(optional_updated_arguments_json, output_text)`.
    fn update_approved_llm_call_record(
        &self,
        owner_thread_id: &str,
        pending: &LlmPendingApproval,
        status_and_dur: (AgentCallStatus, u64),
        args_and_output: (Option<String>, String),
    ) {
        let (status, duration_ms): (AgentCallStatus, u64) = status_and_dur;
        let (updated_args, output_text): (Option<String>, String) = args_and_output;
        let active_id: String = self.get_active_thread_id().get_untracked();
        let target_call_id: &str = pending.get_tool_call_id().as_str();
        let approval_id: &str = pending.get_approval_id().as_str();
        if owner_thread_id == active_id.as_str() {
            let mut records: Vec<AgentCallRecord> = self.get_thread_call_records().get_untracked();
            let found_idx: Option<usize> = records.iter().position(|rec: &AgentCallRecord| {
                (!target_call_id.is_empty() && rec.get_id().as_str() == target_call_id)
                    || (rec.get_status() == AgentCallStatus::AwaitingApproval
                        && rec.get_output_text().contains(approval_id))
            });
            if let Some(idx) = found_idx {
                let rec: &mut AgentCallRecord = &mut records[idx];
                let _: &mut AgentCallRecord = rec
                    .set_status(status)
                    .set_duration_ms(duration_ms)
                    .set_output_text(output_text);
                if let Some(args_json) = updated_args {
                    let _: &mut AgentCallRecord = rec.set_arguments_json(args_json);
                }
                let _: bool = self.get_thread_call_records().set(records);
                self.sync_active_thread_snapshot();
                return;
            }
            let owner_msg_id: String = self
                .get_chat_messages()
                .get_untracked()
                .iter()
                .rev()
                .find(|m: &&ChatMessageData| m.get_role() == ChatRole::Assistant)
                .map(|m: &ChatMessageData| m.get_id().clone())
                .unwrap_or_default();
            let call_id: String = if !target_call_id.is_empty() {
                target_call_id.to_string()
            } else {
                approval_id.to_string()
            };
            let args_json: String = updated_args.unwrap_or_else(|| {
                format_command_call_input_json(pending.get_command_or_path(), "")
            });
            let mut record: AgentCallRecord = AgentCallRecord::new(
                call_id.clone(),
                AgentCallCategory::ToolCall,
                CALL_SOURCE_SHELL.to_string(),
                pending.get_tool_name().clone(),
                args_json,
                status,
            );
            let _: &mut AgentCallRecord = record
                .set_message_id(owner_msg_id.clone())
                .set_duration_ms(duration_ms)
                .set_output_text(output_text)
                .set_timestamp(AgentRuntimeEngine::current_timestamp());
            upsert_call_record_in_vec(&mut records, record);
            let _: bool = self.get_thread_call_records().set(records);
            if !owner_msg_id.is_empty() {
                let mut timelines: BTreeMap<String, Vec<ChatTimelineSegment>> =
                    self.get_message_timelines().get_untracked();
                let entry_tl: &mut Vec<ChatTimelineSegment> =
                    timelines.entry(owner_msg_id).or_default();
                push_timeline_call(entry_tl, &call_id);
                let _: bool = self.get_message_timelines().set(timelines);
            }
            self.sync_active_thread_snapshot();
            return;
        }
        let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        if let Some(entry) = threads
            .iter_mut()
            .find(|item: &&mut AgentConversationThread| item.get_id().as_str() == owner_thread_id)
        {
            let records: &mut Vec<AgentCallRecord> = entry.get_mut_call_records();
            let found_idx: Option<usize> = records.iter().position(|rec: &AgentCallRecord| {
                (!target_call_id.is_empty() && rec.get_id().as_str() == target_call_id)
                    || (rec.get_status() == AgentCallStatus::AwaitingApproval
                        && rec.get_output_text().contains(approval_id))
            });
            if let Some(idx) = found_idx {
                let rec: &mut AgentCallRecord = &mut records[idx];
                let _: &mut AgentCallRecord = rec
                    .set_status(status)
                    .set_duration_ms(duration_ms)
                    .set_output_text(output_text);
                if let Some(args_json) = updated_args {
                    let _: &mut AgentCallRecord = rec.set_arguments_json(args_json);
                }
            } else {
                let owner_msg_id: String = entry
                    .get_messages()
                    .iter()
                    .rev()
                    .find(|m: &&ChatMessageData| m.get_role() == ChatRole::Assistant)
                    .map(|m: &ChatMessageData| m.get_id().clone())
                    .unwrap_or_default();
                let call_id: String = if !target_call_id.is_empty() {
                    target_call_id.to_string()
                } else {
                    approval_id.to_string()
                };
                let args_json: String = updated_args.unwrap_or_else(|| {
                    format_command_call_input_json(pending.get_command_or_path(), "")
                });
                let mut record: AgentCallRecord = AgentCallRecord::new(
                    call_id.clone(),
                    AgentCallCategory::ToolCall,
                    CALL_SOURCE_SHELL.to_string(),
                    pending.get_tool_name().clone(),
                    args_json,
                    status,
                );
                let _: &mut AgentCallRecord = record
                    .set_message_id(owner_msg_id.clone())
                    .set_duration_ms(duration_ms)
                    .set_output_text(output_text)
                    .set_timestamp(AgentRuntimeEngine::current_timestamp());
                upsert_call_record_in_vec(entry.get_mut_call_records(), record);
                if !owner_msg_id.is_empty() {
                    let entry_tl: &mut Vec<ChatTimelineSegment> = entry
                        .get_mut_message_timelines()
                        .entry(owner_msg_id)
                        .or_default();
                    push_timeline_call(entry_tl, &call_id);
                }
            }
        }
        let _: bool = self.get_threads().set(threads);
        self.schedule_persist_threads_store();
    }

    /// Emits a compact collapsible [`AgentCallRecord`] Tool Call card turn on `thread_id` with empty prose so direct `/run`, `git clone`, and manual approvals render uniformly without flooding chat.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    /// - `AgentCallRecord` - Completed execution call record to mount.
    fn emit_direct_call_record_turn(&self, thread_id: &str, mut record: AgentCallRecord) {
        let call_id: String = record.get_id().clone();
        let msg_id: String = self.append_message_to_thread_returning_id(
            thread_id,
            ChatRole::Assistant,
            CHAT_AUTHOR_CLIENT,
            (String::new(), String::new()),
            Vec::new(),
            Some(String::new()),
        );
        let _: &mut AgentCallRecord = record.set_message_id(msg_id.clone());
        self.upsert_call_record_for_thread(thread_id, record);
        self.set_message_timeline_for_thread(
            thread_id,
            &msg_id,
            vec![ChatTimelineSegment::Call { call_id }],
        );
    }

    /// Logs a [`CommandExecutionOutcome`] summary and bounded stdout/stderr lines into `EuvLogViewer`.
    ///
    /// # Arguments
    ///
    /// - `&CommandExecutionOutcome` - Completed shell command outcome.
    fn log_command_outcome_to_viewer(&self, outcome: &CommandExecutionOutcome) {
        let level: LogLevel = if outcome.get_exit_code() == 0 {
            LogLevel::Info
        } else {
            LogLevel::Error
        };
        self.push_log(
            level,
            LOG_SRC_EXEC,
            format!(
                "$ {} -> exit {} ({}ms)",
                outcome.get_command(),
                outcome.get_exit_code(),
                outcome.get_duration_ms()
            ),
        );
        for line in outcome.get_stdout().lines().take(40) {
            self.push_log(LogLevel::Info, LOG_SRC_EXEC, line.to_string());
        }
        for line in outcome.get_stderr().lines().take(20) {
            self.push_log(LogLevel::Warn, LOG_SRC_EXEC, line.to_string());
        }
    }

    /// Returns real discovered and actively loaded progressive skills ordered with active skills first.
    ///
    /// # Returns
    ///
    /// - `Vec<LoadedSkillSummary>` - Real skill summaries derived from `progressive_state`.
    #[must_use]
    pub fn loaded_skill_summaries(&self) -> Vec<LoadedSkillSummary> {
        self.get_progressive_state()
            .get_untracked()
            .skill_summaries()
    }

    /// Returns real configured and plugin-bridged MCP servers together with their exposed tool names.
    ///
    /// # Returns
    ///
    /// - `Vec<LoadedMcpSummary>` - Real MCP server summaries derived from `progressive_state` and enabled plugins.
    #[must_use]
    pub fn loaded_mcp_summaries(&self) -> Vec<LoadedMcpSummary> {
        let plugin_tools: Vec<PluginToolSpec> = self
            .read_plugin_registry()
            .active_tools()
            .into_iter()
            .map(|(_, spec): (String, PluginToolSpec)| spec)
            .collect();
        self.get_progressive_state()
            .get_untracked()
            .mcp_summaries(&plugin_tools)
    }

    /// Toggles an expandable tab inside the Chat Agent Context & Trace Strip, collapsing if already open.
    ///
    /// # Arguments
    ///
    /// - `ChatInspectorTab` - Target inspector tab (`Skills`, `Mcp`, or `Calls`).
    pub fn toggle_chat_inspector_tab(&self, tab: ChatInspectorTab) {
        let current: Option<ChatInspectorTab> = self.get_chat_inspector_tab().get_untracked();
        let next: Option<ChatInspectorTab> = if current == Some(tab) {
            None
        } else {
            Some(tab)
        };
        let _: bool = self.get_chat_inspector_tab().set_if_changed(next);
    }

    /// Collapses the Chat Agent Context & Trace Strip detail drawer back to its single-row chip strip.
    pub fn close_chat_inspector(&self) {
        let _: bool = self.get_chat_inspector_tab().set_if_changed(None);
    }

    /// Updates the active category filter inside the Chat Execution Trace Drawer.
    ///
    /// # Arguments
    ///
    /// - `ChatTraceFilter` - Category filter selection (`All`, `Mcp`, `Tools`, or `Skills`).
    pub fn select_chat_trace_filter(&self, filter: ChatTraceFilter) {
        let _: bool = self.get_chat_trace_filter().set_if_changed(filter);
    }

    /// Toggles the expanded JSON input/output body for a single [`AgentCallRecord`] by identifier.
    ///
    /// # Arguments
    ///
    /// - `&str` - Call record identifier to expand or collapse.
    pub fn toggle_call_record_expanded(&self, call_id: &str) {
        let mut set: BTreeSet<String> = self.get_expanded_call_ids().get_untracked();
        if !set.remove(call_id) {
            let _: bool = set.insert(call_id.to_string());
        }
        let _: bool = self.get_expanded_call_ids().set(set);
    }

    /// Toggles the expanded individual tool-call list for a grouped call burst drawer by group identifier.
    ///
    /// # Arguments
    ///
    /// - `&str` - Stable call burst group identifier to expand or collapse.
    pub fn toggle_call_group_expanded(&self, group_id: &str) {
        let mut set: BTreeSet<String> = self.get_expanded_call_group_ids().get_untracked();
        if !set.remove(group_id) {
            let _: bool = set.insert(group_id.to_string());
        }
        let _: bool = self.get_expanded_call_group_ids().set(set);
    }

    /// Updates or clears the currently selected node inside the live Agent Call Topology graph inspector.
    ///
    /// # Arguments
    ///
    /// - `Option<String>` - Selected topology node identifier, or `None` to clear selection.
    pub fn select_topology_node(&self, node_id: Option<String>) {
        let _: bool = self.get_selected_topology_node_id().set_if_changed(node_id);
    }

    /// Inserts or updates one [`AgentCallRecord`] in the active thread's reactive trace list.
    ///
    /// # Arguments
    ///
    /// - `AgentCallRecord` - Live or completed execution trace record.
    pub fn upsert_call_record(&self, record: AgentCallRecord) {
        self.upsert_call_record_deferred(record);
        self.sync_active_thread_snapshot();
    }

    /// Updates the active reactive call trace without synchronizing or persisting the whole thread snapshot.
    ///
    /// # Arguments
    ///
    /// - `AgentCallRecord` - Live or completed execution trace record.
    fn upsert_call_record_deferred(&self, record: AgentCallRecord) {
        let mut records: Vec<AgentCallRecord> = self.get_thread_call_records().get_untracked();
        upsert_call_record_in_vec(&mut records, record);
        let _: bool = self.get_thread_call_records().set(records);
    }

    /// Inserts or updates one [`AgentCallRecord`] on `thread_id`, updating foreground reactive signals when visible or mutating the background thread directly.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    /// - `AgentCallRecord` - Live or completed execution trace record.
    pub fn upsert_call_record_for_thread(&self, thread_id: &str, record: AgentCallRecord) {
        if self.upsert_call_record_for_thread_deferred(thread_id, record) {
            self.sync_active_thread_snapshot();
        }
    }

    /// Updates one thread's call records without synchronizing or persisting the whole thread snapshot.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    /// - `AgentCallRecord` - Live or completed execution trace record.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the active foreground thread was updated.
    fn upsert_call_record_for_thread_deferred(
        &self,
        thread_id: &str,
        record: AgentCallRecord,
    ) -> bool {
        let active_id: String = self.get_active_thread_id().get_untracked();
        if thread_id == active_id.as_str() {
            self.upsert_call_record_deferred(record);
            return true;
        }
        let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        if let Some(entry) = threads
            .iter_mut()
            .find(|item: &&mut AgentConversationThread| item.get_id().as_str() == thread_id)
        {
            upsert_call_record_in_vec(entry.get_mut_call_records(), record);
        }
        let _: bool = self.get_threads().set(threads);
        false
    }

    #[cfg(not(target_arch = "wasm32"))]
    /// Updates a batch of call records with one reactive publish per target thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    /// - `Vec<(bool, AgentCallRecord)>` - Ordered finished flags and call records drained in one poll.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the active foreground thread was updated.
    fn upsert_call_records_for_thread_deferred(
        &self,
        thread_id: &str,
        call_events: Vec<(bool, AgentCallRecord)>,
    ) -> bool {
        let active_id: String = self.get_active_thread_id().get_untracked();
        if thread_id == active_id.as_str() {
            let mut records: Vec<AgentCallRecord> = self.get_thread_call_records().get_untracked();
            for (_, record) in call_events.into_iter() {
                upsert_call_record_in_vec(&mut records, record);
            }
            let _: bool = self.get_thread_call_records().set(records);
            return true;
        }
        let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        if let Some(entry) = threads
            .iter_mut()
            .find(|item: &&mut AgentConversationThread| item.get_id().as_str() == thread_id)
        {
            for (_, record) in call_events.into_iter() {
                upsert_call_record_in_vec(entry.get_mut_call_records(), record);
            }
        }
        let _: bool = self.get_threads().set(threads);
        false
    }

    /// Binds all completed and in-flight call records from an assistant turn to `message_id` on the active thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Stable assistant chat message identifier owning these calls.
    /// - `&[AgentCallRecord]` - Finalized call records returned by the completed LLM turn.
    pub fn bind_turn_call_records_to_message(
        &self,
        message_id: &str,
        final_records: &[AgentCallRecord],
    ) {
        let mut records: Vec<AgentCallRecord> = self.get_thread_call_records().get_untracked();
        for fin in final_records.iter() {
            let mut bound: AgentCallRecord = fin.clone();
            let _: &mut AgentCallRecord = bound.set_message_id(message_id.to_string());
            upsert_call_record_in_vec(&mut records, bound);
        }
        for rec in records.iter_mut() {
            if rec.get_message_id().is_empty() {
                let _: &mut AgentCallRecord = rec.set_message_id(message_id.to_string());
            }
        }
        let _: bool = self.get_thread_call_records().set(records);
        self.sync_active_thread_snapshot();
    }

    /// Binds all completed and in-flight call records from an assistant turn to `message_id` on `thread_id` (foreground or background).
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    /// - `&str` - Stable assistant chat message identifier owning these calls.
    /// - `&[AgentCallRecord]` - Finalized call records returned by the completed LLM turn.
    pub fn bind_turn_call_records_to_thread_message(
        &self,
        thread_id: &str,
        message_id: &str,
        final_records: &[AgentCallRecord],
    ) {
        let active_id: String = self.get_active_thread_id().get_untracked();
        if thread_id == active_id.as_str() {
            self.bind_turn_call_records_to_message(message_id, final_records);
            return;
        }
        let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        if let Some(entry) = threads
            .iter_mut()
            .find(|item: &&mut AgentConversationThread| item.get_id().as_str() == thread_id)
        {
            let records: &mut Vec<AgentCallRecord> = entry.get_mut_call_records();
            for fin in final_records.iter() {
                let mut bound: AgentCallRecord = fin.clone();
                let _: &mut AgentCallRecord = bound.set_message_id(message_id.to_string());
                upsert_call_record_in_vec(records, bound);
            }
            for rec in records.iter_mut() {
                if rec.get_message_id().is_empty() {
                    let _: &mut AgentCallRecord = rec.set_message_id(message_id.to_string());
                }
            }
        }
        let _: bool = self.get_threads().set(threads);
        self.persist_threads_store();
    }

    /// Records a local interactive progressive skill load attempt in the active thread execution trace.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target progressive skill identifier.
    /// - `bool` - `true` when Tier 1 activation succeeded.
    /// - `String` - Concise output or error diagnostic.
    fn record_skill_activation_trace(&self, skill_id: &str, ok: bool, detail: String) {
        let seq: u64 = self.get_next_call_seq().get();
        self.get_next_call_seq().set(seq.saturating_add(1));
        let rec_id: String = format!("skill-load-{seq}");
        let args_json: String = json!({ "skill_id": skill_id }).to_string();
        let mut record: AgentCallRecord = AgentCallRecord::new(
            rec_id,
            AgentCallCategory::SkillLoad,
            CALL_SOURCE_SKILL.to_string(),
            skill_id.to_string(),
            args_json,
            if ok {
                AgentCallStatus::Succeeded
            } else {
                AgentCallStatus::Failed
            },
        );
        record.set_output_text(detail);
        record.set_timestamp(AgentRuntimeEngine::current_timestamp());
        self.upsert_call_record(record);
    }

    /// Switches permission mode (including YOLO) on the active Local or Remote Peer target.
    ///
    /// # Arguments
    ///
    /// - `PermissionMode` - Next permission posture.
    pub fn set_permission_mode(&self, mode: PermissionMode) {
        let is_remote_thread: bool = self.get_active_thread_target().get_untracked().is_remote();
        let resp: AgentRpcResponse =
            self.dispatch_target_rpc(AgentRpcRequest::SetPermissionMode { mode });
        match resp {
            AgentRpcResponse::PermissionState(policy) => {
                if !is_remote_thread {
                    let active_tid: String = self.get_active_thread_id().get_untracked();
                    if mode.is_yolo() {
                        self.activate_yolo_for_thread(&active_tid, None, true);
                    } else {
                        let _: bool = self.get_permission_policy().set(policy);
                        self.persist_unified_client_config();
                    }
                }
                let msg: String = format!("Permission mode: {}", mode.display_label());
                let _: bool = self.get_status_banner().set_if_changed(msg.clone());
                self.push_log(LogLevel::Warn, LOG_SRC_POLICY, msg);
            }
            AgentRpcResponse::Error { message, .. } => {
                self.push_log(LogLevel::Error, LOG_SRC_POLICY, message);
            }
            _ => {}
        }
    }

    /// Toggles YOLO mode on or off cleanly on the active target.
    ///
    /// # Arguments
    ///
    /// - `Option<bool>` - Explicit enable/disable flag or `None` to flip current state.
    pub fn toggle_yolo(&self, explicit: Option<bool>) {
        let cur: PermissionMode = self.get_permission_policy().get_untracked().get_mode();
        let enable: bool = explicit.unwrap_or(!cur.is_yolo());
        let next: PermissionMode = if enable {
            PermissionMode::Yolo
        } else {
            PermissionMode::AutoSafe
        };
        self.set_permission_mode(next);
    }

    /// Returns a cloned snapshot of any suspended LLM tool turn awaiting permission approval on the currently active thread.
    ///
    /// # Returns
    ///
    /// - `Option<PendingToolResumeState>` - Active thread's suspended tool turn, if any.
    #[must_use]
    pub fn pending_tool_resume_snapshot(&self) -> Option<PendingToolResumeState> {
        let active_id: String = self.get_active_thread_id().get_untracked();
        self.pending_tool_resume_for_thread(&active_id)
    }

    /// Returns a cloned snapshot of any suspended LLM tool turn awaiting permission approval on `thread_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier to inspect.
    ///
    /// # Returns
    ///
    /// - `Option<PendingToolResumeState>` - Suspended tool turn owned by `thread_id`, if any.
    #[must_use]
    pub fn pending_tool_resume_for_thread(
        &self,
        thread_id: &str,
    ) -> Option<PendingToolResumeState> {
        let Self {
            pending_tool_resumes,
            ..
        } = self;
        pending_tool_resumes.borrow().get(thread_id).cloned()
    }

    /// Clears any suspended LLM tool turn waiting on permission approvals for `thread_id` without affecting other threads.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier whose pending resume entry should be removed.
    fn clear_pending_tool_resume_for_thread(&self, thread_id: &str) {
        let Self {
            pending_tool_resumes,
            ..
        } = self;
        let _: Option<PendingToolResumeState> = pending_tool_resumes.borrow_mut().remove(thread_id);
    }

    /// Locates the conversation thread identifier that owns `approval_id` across `pending_tool_resumes` and stored `ApprovalGate` blocks.
    ///
    /// # Arguments
    ///
    /// - `&str` - Pending approval identifier (`apr-...`).
    ///
    /// # Returns
    ///
    /// - `String` - Owning conversation thread identifier (falling back to the active thread ID).
    #[must_use]
    fn find_approval_owner_thread(&self, approval_id: &str) -> String {
        let found_in_resumes: Option<String> = {
            let Self {
                pending_tool_resumes,
                ..
            } = self;
            pending_tool_resumes.borrow().iter().find_map(
                |(tid, st): (&String, &PendingToolResumeState)| {
                    if st.get_pending().iter().any(|item: &LlmPendingApproval| {
                        item.get_approval_id().as_str() == approval_id
                    }) {
                        Some(tid.clone())
                    } else {
                        None
                    }
                },
            )
        };
        if let Some(owner_tid) = found_in_resumes {
            return owner_tid;
        }
        let threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        for thread in threads.iter() {
            let has_gate: bool = thread
                .get_dynamic_blocks()
                .iter()
                .any(|b: &DynamicUiBlock| {
                    matches!(
                        b,
                        DynamicUiBlock::ApprovalGate {
                            approval_id: bid, ..
                        } if bid.as_str() == approval_id
                    )
                })
                || thread
                    .get_message_blocks()
                    .values()
                    .any(|list: &Vec<DynamicUiBlock>| {
                        list.iter().any(|b: &DynamicUiBlock| {
                            matches!(
                                b,
                                DynamicUiBlock::ApprovalGate {
                                    approval_id: bid, ..
                                } if bid.as_str() == approval_id
                            )
                        })
                    });
            if has_gate {
                return thread.get_id().clone();
            }
        }
        self.get_active_thread_id().get_untracked()
    }

    /// Appends a resolved approval's structured tool result to the owning thread's suspended LLM turn and returns `(thread_id, resumed_convo)` once all pending approvals for that thread are resolved.
    ///
    /// # Arguments
    ///
    /// - `&str` - Resolved approval identifier (`apr-...`).
    /// - `String` - Structured JSON tool result payload to pair with the suspended `tool_call_id`.
    ///
    /// # Returns
    ///
    /// - `Option<(String, Vec<LlmChatMessage>)>` - Owning thread ID and complete resumed protocol conversation when ready to resume, or `None` if unrelated or still waiting on sibling approvals.
    #[must_use]
    pub fn apply_resolved_approval_to_pending_turn_with_thread(
        &self,
        approval_id: &str,
        tool_result_json: String,
    ) -> Option<(String, Vec<LlmChatMessage>)> {
        let mut remaining_for_thread: Option<(String, usize)> = None;
        let resolved: Option<(String, Vec<LlmChatMessage>)> = {
            let Self {
                pending_tool_resumes,
                ..
            } = self;
            let mut map: RefMut<'_, BTreeMap<String, PendingToolResumeState>> =
                pending_tool_resumes.try_borrow_mut().ok()?;
            let owner_tid: String =
                map.iter()
                    .find_map(|(tid, st): (&String, &PendingToolResumeState)| {
                        if st.get_pending().iter().any(|item: &LlmPendingApproval| {
                            item.get_approval_id().as_str() == approval_id
                        }) {
                            Some(tid.clone())
                        } else {
                            None
                        }
                    })?;
            let mut state: PendingToolResumeState = map.remove(&owner_tid)?;
            let pos: usize = state
                .get_pending()
                .iter()
                .position(|item: &LlmPendingApproval| {
                    item.get_approval_id().as_str() == approval_id
                })?;
            let matched: LlmPendingApproval = state.get_mut_pending().remove(pos);
            let mut tool_msg: LlmChatMessage =
                LlmChatMessage::new(LlmMessageRole::Tool, tool_result_json);
            let _: &mut LlmChatMessage = tool_msg
                .set_tool_call_id(matched.get_tool_call_id().clone())
                .set_tool_name(matched.get_tool_name().clone());
            state.get_mut_convo().push(tool_msg);
            if state.get_pending().is_empty() {
                align_trailing_tool_results_to_assistant(state.get_mut_convo());
                Some((owner_tid, state.get_convo().clone()))
            } else {
                let rem: usize = state.get_pending().len();
                remaining_for_thread = Some((owner_tid.clone(), rem));
                let _: Option<PendingToolResumeState> = map.insert(owner_tid, state);
                None
            }
        };
        if let Some((tid, rem_count)) = remaining_for_thread {
            let cur_secs: u64 = self.thread_runtime_state(&tid).get_elapsed_secs();
            self.set_thread_run_state(
                &tid,
                ThreadSidebarRuntime::new(
                    ThreadRunStatus::AwaitingApproval,
                    cur_secs,
                    rem_count,
                    THREAD_RUN_HINT_APPROVAL.to_string(),
                ),
            );
        }
        resolved
    }

    /// Appends a resolved approval's structured tool result to its owning suspended LLM turn and returns the complete resumed history once all pending approvals from that step are resolved.
    ///
    /// # Arguments
    ///
    /// - `&str` - Resolved approval identifier (`apr-...`).
    /// - `String` - Structured JSON tool result payload to pair with the suspended `tool_call_id`.
    ///
    /// # Returns
    ///
    /// - `Option<Vec<LlmChatMessage>>` - Complete resumed protocol conversation when ready to resume, or `None` if unrelated or still waiting on sibling approvals.
    #[must_use]
    pub fn apply_resolved_approval_to_pending_turn(
        &self,
        approval_id: &str,
        tool_result_json: String,
    ) -> Option<Vec<LlmChatMessage>> {
        self.apply_resolved_approval_to_pending_turn_with_thread(approval_id, tool_result_json)
            .map(|(_, convo): (String, Vec<LlmChatMessage>)| convo)
    }

    /// Collects every currently pending approval identifier owned strictly by `thread_id` (across suspended LLM resumes and open approval gates).
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning conversation thread identifier.
    /// - `Option<&str>` - Optional approval identifier already being resolved to exclude from the returned list.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Deduplicated pending approval identifiers owned by `thread_id`.
    #[must_use]
    fn collect_pending_approval_ids_for_thread(
        &self,
        thread_id: &str,
        exclude_id: Option<&str>,
    ) -> Vec<String> {
        let mut collected: Vec<String> = Vec::new();
        let is_foreground: bool = self.get_active_thread_id().get_untracked().as_str() == thread_id;
        {
            let Self {
                pending_tool_resumes,
                ..
            } = self;
            if let Ok(map) = pending_tool_resumes.try_borrow()
                && let Some(resume) = map.get(thread_id)
            {
                for item in resume.get_pending().iter() {
                    let apr_id: &str = item.get_approval_id().as_str();
                    if exclude_id != Some(apr_id)
                        && !apr_id.is_empty()
                        && !collected.iter().any(|existing: &String| existing == apr_id)
                    {
                        collected.push(apr_id.to_string());
                    }
                }
            }
        }
        if is_foreground {
            for blk in self.get_dynamic_blocks().get_untracked().iter() {
                if let DynamicUiBlock::ApprovalGate { approval_id, .. } = blk {
                    let apr_id: &str = approval_id.as_str();
                    if exclude_id != Some(apr_id)
                        && !apr_id.is_empty()
                        && !collected.iter().any(|existing: &String| existing == apr_id)
                    {
                        collected.push(apr_id.to_string());
                    }
                }
            }
            for blocks in self.get_message_blocks().get_untracked().values() {
                for blk in blocks.iter() {
                    if let DynamicUiBlock::ApprovalGate { approval_id, .. } = blk {
                        let apr_id: &str = approval_id.as_str();
                        if exclude_id != Some(apr_id)
                            && !apr_id.is_empty()
                            && !collected.iter().any(|existing: &String| existing == apr_id)
                        {
                            collected.push(apr_id.to_string());
                        }
                    }
                }
            }
        }
        for thread in self.get_threads().get_untracked().iter() {
            if thread.get_id().as_str() != thread_id {
                continue;
            }
            for blk in thread.get_dynamic_blocks().iter() {
                if let DynamicUiBlock::ApprovalGate { approval_id, .. } = blk {
                    let apr_id: &str = approval_id.as_str();
                    if exclude_id != Some(apr_id)
                        && !apr_id.is_empty()
                        && !collected.iter().any(|existing: &String| existing == apr_id)
                    {
                        collected.push(apr_id.to_string());
                    }
                }
            }
            for blocks in thread.get_message_blocks().values() {
                for blk in blocks.iter() {
                    if let DynamicUiBlock::ApprovalGate { approval_id, .. } = blk {
                        let apr_id: &str = approval_id.as_str();
                        if exclude_id != Some(apr_id)
                            && !apr_id.is_empty()
                            && !collected.iter().any(|existing: &String| existing == apr_id)
                        {
                            collected.push(apr_id.to_string());
                        }
                    }
                }
            }
        }
        collected
    }

    /// Removes every open `DynamicUiBlock::ApprovalGate` belonging strictly to `thread_id` while keeping all other sessions isolated and untouched.
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning conversation thread identifier whose simultaneous approval popups should be closed.
    fn prune_all_approval_gates_for_thread(&self, thread_id: &str) {
        let is_foreground: bool = self.get_active_thread_id().get_untracked().as_str() == thread_id;
        if is_foreground {
            let mut active_blocks: Vec<DynamicUiBlock> = self.get_dynamic_blocks().get_untracked();
            let mut all_ids: Vec<String> = Vec::new();
            for blk in active_blocks.iter() {
                if let DynamicUiBlock::ApprovalGate { approval_id, .. } = blk {
                    all_ids.push(approval_id.clone());
                }
            }
            active_blocks
                .retain(|b: &DynamicUiBlock| !matches!(b, DynamicUiBlock::ApprovalGate { .. }));
            let _: bool = self.get_dynamic_blocks().set(active_blocks);
            let mut per_msg: BTreeMap<String, Vec<DynamicUiBlock>> =
                self.get_message_blocks().get_untracked();
            let mut per_timelines: BTreeMap<String, Vec<ChatTimelineSegment>> =
                self.get_message_timelines().get_untracked();
            for blocks in per_msg.values() {
                for blk in blocks.iter() {
                    if let DynamicUiBlock::ApprovalGate { approval_id, .. } = blk
                        && !all_ids.contains(approval_id)
                    {
                        all_ids.push(approval_id.clone());
                    }
                }
            }
            for apr_id in all_ids.iter() {
                prune_approval_gates_from_blocks_and_timelines(
                    apr_id,
                    &mut per_msg,
                    &mut per_timelines,
                );
            }
            let _: bool = self.get_message_blocks().set(per_msg);
            let _: bool = self.get_message_timelines().set(per_timelines);
        }
        let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        for entry in threads.iter_mut() {
            if entry.get_id().as_str() != thread_id {
                continue;
            }
            let mut thread_ids: Vec<String> = Vec::new();
            for blk in entry.get_dynamic_blocks().iter() {
                if let DynamicUiBlock::ApprovalGate { approval_id, .. } = blk {
                    thread_ids.push(approval_id.clone());
                }
            }
            entry
                .get_mut_dynamic_blocks()
                .retain(|b: &DynamicUiBlock| !matches!(b, DynamicUiBlock::ApprovalGate { .. }));
            let mut bg_blocks: BTreeMap<String, Vec<DynamicUiBlock>> =
                entry.get_message_blocks().clone();
            let mut bg_timelines: BTreeMap<String, Vec<ChatTimelineSegment>> =
                entry.get_message_timelines().clone();
            for blocks in bg_blocks.values() {
                for blk in blocks.iter() {
                    if let DynamicUiBlock::ApprovalGate { approval_id, .. } = blk
                        && !thread_ids.contains(approval_id)
                    {
                        thread_ids.push(approval_id.clone());
                    }
                }
            }
            for apr_id in thread_ids.iter() {
                prune_approval_gates_from_blocks_and_timelines(
                    apr_id,
                    &mut bg_blocks,
                    &mut bg_timelines,
                );
            }
            let _: &mut AgentConversationThread = entry
                .set_message_blocks(bg_blocks)
                .set_message_timelines(bg_timelines);
        }
        let _: bool = self.get_threads().set(threads);
    }

    /// Promotes the global local workspace policy into persistent YOLO mode and immediately dismisses and approves all simultaneous pending local approval gates while keeping remote PC sessions strictly isolated.
    ///
    /// # Arguments
    ///
    /// - `&str` - Triggering local conversation thread identifier.
    /// - `Option<&str>` - Optional approval identifier currently being resolved by the caller so it is not double-dispatched.
    /// - `bool` - When `true`, dispatches remaining pending approvals asynchronously off the UI thread.
    pub(crate) fn activate_yolo_for_thread(
        &self,
        thread_id: &str,
        exclude_approval_id: Option<&str>,
        async_dispatch: bool,
    ) {
        let yolo_resp: AgentRpcResponse =
            self.get_engine()
                .dispatch_rpc(AgentRpcRequest::SetPermissionMode {
                    mode: PermissionMode::Yolo,
                });
        let next_policy: PermissionPolicy = match yolo_resp {
            AgentRpcResponse::PermissionState(policy) => policy,
            _ => PermissionPolicy::with_mode(PermissionMode::Yolo),
        };
        let _: bool = self.get_permission_policy().set(next_policy);
        let mut local_thread_ids: Vec<String> = self
            .get_threads()
            .get_untracked()
            .iter()
            .filter(|t: &&AgentConversationThread| !t.get_execution_target().is_remote())
            .map(|t: &AgentConversationThread| t.get_id().clone())
            .collect();
        if !thread_id.is_empty() && !local_thread_ids.iter().any(|id: &String| id == thread_id) {
            local_thread_ids.push(thread_id.to_string());
        }
        let mut remaining_ids: Vec<String> = Vec::new();
        for tid in local_thread_ids.iter() {
            for apr_id in self.collect_pending_approval_ids_for_thread(tid, exclude_approval_id) {
                if !remaining_ids.contains(&apr_id) {
                    remaining_ids.push(apr_id);
                }
            }
            self.prune_all_approval_gates_for_thread(tid);
        }
        self.persist_threads_store();
        self.persist_unified_client_config();
        self.sync_shared_config_export();
        for apr_id in remaining_ids.iter() {
            if async_dispatch {
                self.resolve_approval_async(apr_id, true, false);
            } else {
                self.resolve_approval(apr_id, true, false);
            }
        }
    }

    /// Resolves a pending gated approval request asynchronously on a background worker thread so UI button clicks NEVER freeze the main render thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Pending approval identifier.
    /// - `bool` - `true` to approve and execute, `false` to deny.
    /// - `bool` - When `true`, promotes the client and all threads into persistent YOLO mode and dismisses/approves all simultaneous popups.
    pub fn resolve_approval_async(&self, approval_id: &str, approve: bool, switch_to_yolo: bool) {
        #[cfg(target_arch = "wasm32")]
        {
            self.resolve_approval(approval_id, approve, switch_to_yolo);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let owner_thread_id: String = self.find_approval_owner_thread(approval_id);
            let owner_target: ThreadExecutionTarget =
                self.thread_execution_target(&owner_thread_id);
            let is_remote_owner: bool = owner_target.is_remote();
            let pending_llm_match: Option<LlmPendingApproval> =
                self.find_pending_llm_approval(&owner_thread_id, approval_id);
            self.prune_approval_gate_for_thread(&owner_thread_id, approval_id);
            if approve && switch_to_yolo && !is_remote_owner {
                self.activate_yolo_for_thread(&owner_thread_id, Some(approval_id), true);
            }
            let cur_rt: ThreadSidebarRuntime = self.thread_runtime_state(&owner_thread_id);
            self.set_thread_run_state(
                &owner_thread_id,
                ThreadSidebarRuntime::new(
                    ThreadRunStatus::Running,
                    cur_rt.get_elapsed_secs(),
                    0,
                    THREAD_RUN_HINT_APPROVAL_EXEC.to_string(),
                ),
            );
            let approval_owned: String = approval_id.to_string();
            let owner_tid_bg: String = owner_thread_id.clone();
            let engine_bg: AgentRuntimeEngine = self.get_engine().clone();
            let remote_peer_opt: Option<PairedPcProfile> = match owner_target {
                ThreadExecutionTarget::RemotePc { ref pc_id, .. } => self.find_paired_pc(pc_id),
                ThreadExecutionTarget::Local => None,
            };
            let legacy_target: ExecutionTarget = self.get_execution_target().get_untracked();
            let legacy_conn: PeerConnectionConfig = self.get_peer_connection().get_untracked();
            let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
            {
                let Self {
                    pending_voice_rxs, ..
                } = self;
                pending_voice_rxs.borrow_mut().push(rx);
            }
            let _: JoinHandle<()> = spawn(move || {
                let response: AgentRpcResponse = if is_remote_owner {
                    if let Some(peer) = remote_peer_opt {
                        let client: PeerBridgeClient = PeerBridgeClient::new(
                            peer.get_endpoint_url().clone(),
                            peer.get_token().clone(),
                        );
                        let req: RemoteApprovalResolveRequest = RemoteApprovalResolveRequest::new(
                            approval_owned.clone(),
                            approve,
                            switch_to_yolo,
                        );
                        match client.resolve_remote_approval(&req) {
                            Ok(ok_resp) => ok_resp,
                            Err(message) => AgentRpcResponse::Error {
                                code: RPC_ERR_EXECUTION_FAILED.to_string(),
                                message,
                            },
                        }
                    } else {
                        AgentRpcResponse::Error {
                            code: RPC_ERR_EXECUTION_FAILED.to_string(),
                            message: ERR_PAIRED_PC_NOT_FOUND.to_string(),
                        }
                    }
                } else if legacy_target == ExecutionTarget::RemotePeer {
                    if !legacy_conn.get_connected() {
                        AgentRpcResponse::Error {
                            code: RPC_ERR_EXECUTION_FAILED.to_string(),
                            message: MSG_REMOTE_NOT_CONNECTED.to_string(),
                        }
                    } else {
                        let client: PeerBridgeClient = PeerBridgeClient::new(
                            legacy_conn.get_endpoint_url().clone(),
                            legacy_conn.get_auth_token().clone(),
                        );
                        match client.call(&AgentRpcRequest::ResolveApproval {
                            approval_id: approval_owned.clone(),
                            approve,
                            switch_to_yolo,
                        }) {
                            Ok(ok_resp) => ok_resp,
                            Err(message) => AgentRpcResponse::Error {
                                code: RPC_ERR_EXECUTION_FAILED.to_string(),
                                message,
                            },
                        }
                    }
                } else {
                    engine_bg.dispatch_rpc(AgentRpcRequest::ResolveApproval {
                        approval_id: approval_owned.clone(),
                        approve,
                        switch_to_yolo,
                    })
                };
                let _: Result<(), SendError<VoiceAsyncEvent>> =
                    tx.send(VoiceAsyncEvent::ApprovalResolved {
                        owner_thread_id: owner_tid_bg,
                        approval_id: approval_owned,
                        approve,
                        switch_to_yolo,
                        is_remote_owner,
                        pending_llm_match,
                        response,
                    });
            });
        }
    }

    /// Resolves a pending gated approval request on its exact owning conversation thread and resumes ONLY that thread without interrupting any other running thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Pending approval identifier.
    /// - `bool` - `true` to approve and execute, `false` to deny.
    /// - `bool` - When `true`, also switches the client and all threads into persistent YOLO mode and dismisses/approves all simultaneous pending approvals.
    pub fn resolve_approval(&self, approval_id: &str, approve: bool, switch_to_yolo: bool) {
        let owner_thread_id: String = self.find_approval_owner_thread(approval_id);
        let owner_target: ThreadExecutionTarget = self.thread_execution_target(&owner_thread_id);
        let is_remote_owner: bool = owner_target.is_remote();
        let pending_llm_match: Option<LlmPendingApproval> =
            self.find_pending_llm_approval(&owner_thread_id, approval_id);
        self.prune_approval_gate_for_thread(&owner_thread_id, approval_id);
        let resp: AgentRpcResponse =
            if let ThreadExecutionTarget::RemotePc { ref pc_id, .. } = owner_target {
                if let Some(peer) = self.find_paired_pc(pc_id) {
                    let client: PeerBridgeClient = PeerBridgeClient::new(
                        peer.get_endpoint_url().clone(),
                        peer.get_token().clone(),
                    );
                    let req: RemoteApprovalResolveRequest = RemoteApprovalResolveRequest::new(
                        approval_id.to_string(),
                        approve,
                        switch_to_yolo,
                    );
                    match client.resolve_remote_approval(&req) {
                        Ok(ok_resp) => ok_resp,
                        Err(message) => AgentRpcResponse::Error {
                            code: RPC_ERR_EXECUTION_FAILED.to_string(),
                            message,
                        },
                    }
                } else {
                    AgentRpcResponse::Error {
                        code: RPC_ERR_EXECUTION_FAILED.to_string(),
                        message: ERR_PAIRED_PC_NOT_FOUND.to_string(),
                    }
                }
            } else {
                self.dispatch_rpc_for_thread(
                    &owner_thread_id,
                    AgentRpcRequest::ResolveApproval {
                        approval_id: approval_id.to_string(),
                        approve,
                        switch_to_yolo,
                    },
                )
            };
        self.finalize_resolved_approval(
            (&owner_thread_id, approval_id),
            (approve, switch_to_yolo, is_remote_owner, false),
            pending_llm_match,
            resp,
        );
    }

    /// Commits a completed approval execution response onto the owning thread's call records, workspace tree, YOLO persistence, and suspended LLM conversation resume.
    ///
    /// # Arguments
    ///
    /// - `(&str, &str)` - Tuple `(owner_thread_id, approval_id)` identifying the owning thread and resolved approval.
    /// - `(bool, bool, bool, bool)` - Tuple `(approve, switch_to_yolo, is_remote_owner, async_yolo_cascade)` control flags.
    /// - `Option<LlmPendingApproval>` - Matching suspended LLM tool call descriptor when present.
    /// - `AgentRpcResponse` - Execution response returned by local engine or remote peer.
    fn finalize_resolved_approval(
        &self,
        ids: (&str, &str),
        flags: (bool, bool, bool, bool),
        pending_llm_match: Option<LlmPendingApproval>,
        resp: AgentRpcResponse,
    ) {
        let (owner_thread_id, approval_id): (&str, &str) = ids;
        let (approve, switch_to_yolo, is_remote_owner, async_yolo_cascade): (
            bool,
            bool,
            bool,
            bool,
        ) = flags;
        let tool_result_json: String = match resp {
            AgentRpcResponse::CommandResult(outcome) => {
                if let Some(ref pending_info) = pending_llm_match {
                    self.log_command_outcome_to_viewer(&outcome);
                    let call_status: AgentCallStatus = if approve
                        && outcome.get_verdict() == PermissionVerdict::Allow
                        && outcome.get_exit_code() == 0
                    {
                        AgentCallStatus::Succeeded
                    } else {
                        AgentCallStatus::Failed
                    };
                    let args_json: String =
                        format_command_call_input_json(outcome.get_command(), outcome.get_cwd());
                    let output_text: String = if approve {
                        format_command_call_output_text(&outcome)
                    } else {
                        MSG_TOOL_APPROVAL_DENIED.to_string()
                    };
                    self.update_approved_llm_call_record(
                        owner_thread_id,
                        pending_info,
                        (call_status, outcome.get_duration_ms()),
                        (Some(args_json), output_text),
                    );
                } else {
                    self.record_command_outcome_for_thread(owner_thread_id, &outcome);
                }
                if approve {
                    ProviderStepResponse::format_command_outcome_tool_json(&outcome)
                } else {
                    ProviderStepResponse::format_approval_denied_tool_json()
                }
            }
            AgentRpcResponse::FileWriteResult(outcome) => {
                if !is_remote_owner {
                    let _: bool = self.get_latest_diff().set(Some(outcome.get_diff().clone()));
                }
                self.push_log(
                    LogLevel::Info,
                    LOG_SRC_EXEC,
                    format!(
                        "Approved write {} ({} bytes)",
                        outcome.get_rel_path(),
                        outcome.get_bytes_written()
                    ),
                );
                let write_json: String =
                    ProviderStepResponse::format_file_write_outcome_tool_json(&outcome);
                if let Some(ref pending_info) = pending_llm_match {
                    let call_status: AgentCallStatus =
                        if approve && outcome.get_verdict() == PermissionVerdict::Allow {
                            AgentCallStatus::Succeeded
                        } else {
                            AgentCallStatus::Failed
                        };
                    let out_text: String = if approve {
                        write_json.clone()
                    } else {
                        MSG_TOOL_APPROVAL_DENIED.to_string()
                    };
                    self.update_approved_llm_call_record(
                        owner_thread_id,
                        pending_info,
                        (call_status, 0),
                        (None, out_text),
                    );
                } else {
                    let seq: u64 = self.get_next_call_seq().get();
                    self.get_next_call_seq().set(seq.saturating_add(1));
                    let call_id: String = format!("{CALL_ID_PREFIX_WRITE}{seq}");
                    let mut args_map: Map<String, Value> = Map::new();
                    let _: Option<Value> = args_map.insert(
                        JKEY_REL_PATH.to_string(),
                        Value::String(outcome.get_rel_path().clone()),
                    );
                    let mut record: AgentCallRecord = AgentCallRecord::new(
                        call_id,
                        AgentCallCategory::ToolCall,
                        CALL_SOURCE_FILE.to_string(),
                        format!("{TOOL_WRITE_FILE} {}", outcome.get_rel_path()),
                        Value::Object(args_map).to_string(),
                        if approve && outcome.get_verdict() == PermissionVerdict::Allow {
                            AgentCallStatus::Succeeded
                        } else {
                            AgentCallStatus::Failed
                        },
                    );
                    let _: &mut AgentCallRecord = record
                        .set_output_text(if approve {
                            write_json.clone()
                        } else {
                            MSG_TOOL_APPROVAL_DENIED.to_string()
                        })
                        .set_timestamp(AgentRuntimeEngine::current_timestamp());
                    self.emit_direct_call_record_turn(owner_thread_id, record);
                }
                if approve {
                    write_json
                } else {
                    ProviderStepResponse::format_approval_denied_tool_json()
                }
            }
            AgentRpcResponse::Error { code, message } => {
                self.push_log(LogLevel::Warn, LOG_SRC_POLICY, message.clone());
                if let Some(ref pending_info) = pending_llm_match {
                    let out_text: String = if !approve {
                        MSG_TOOL_APPROVAL_DENIED.to_string()
                    } else {
                        message.clone()
                    };
                    self.update_approved_llm_call_record(
                        owner_thread_id,
                        pending_info,
                        (AgentCallStatus::Failed, 0),
                        (None, out_text),
                    );
                    if !approve {
                        ProviderStepResponse::format_approval_denied_tool_json()
                    } else {
                        ProviderStepResponse::format_tool_error_json(&code, &message)
                    }
                } else if !approve {
                    let seq: u64 = self.get_next_call_seq().get();
                    self.get_next_call_seq().set(seq.saturating_add(1));
                    let call_id: String = format!("{CALL_ID_PREFIX_CMD}{seq}");
                    let mut record: AgentCallRecord = AgentCallRecord::new(
                        call_id,
                        AgentCallCategory::ToolCall,
                        CALL_SOURCE_SHELL.to_string(),
                        approval_id.to_string(),
                        EMPTY_JSON_OBJ.to_string(),
                        AgentCallStatus::Failed,
                    );
                    let _: &mut AgentCallRecord = record
                        .set_output_text(MSG_TOOL_APPROVAL_DENIED.to_string())
                        .set_timestamp(AgentRuntimeEngine::current_timestamp());
                    self.emit_direct_call_record_turn(owner_thread_id, record);
                    ProviderStepResponse::format_approval_denied_tool_json()
                } else {
                    ProviderStepResponse::format_tool_error_json(&code, &message)
                }
            }
            _ => {
                if let Some(ref pending_info) = pending_llm_match {
                    let out_text: String = if approve {
                        MSG_TOOL_CANCELLED_BEFORE_EXEC.to_string()
                    } else {
                        MSG_TOOL_APPROVAL_DENIED.to_string()
                    };
                    self.update_approved_llm_call_record(
                        owner_thread_id,
                        pending_info,
                        (AgentCallStatus::Failed, 0),
                        (None, out_text),
                    );
                }
                if approve {
                    ProviderStepResponse::format_tool_error_json(
                        RPC_ERR_EXECUTION_FAILED,
                        MSG_TOOL_CANCELLED_BEFORE_EXEC,
                    )
                } else {
                    ProviderStepResponse::format_approval_denied_tool_json()
                }
            }
        };
        if !is_remote_owner {
            if approve && switch_to_yolo {
                self.activate_yolo_for_thread(
                    owner_thread_id,
                    Some(approval_id),
                    async_yolo_cascade,
                );
            }
            let active_tid: String = self.get_active_thread_id().get_untracked();
            let active_mode: PermissionMode =
                self.effective_permission_mode_for_thread(&active_tid);
            let _: AgentRpcResponse = self
                .get_engine()
                .dispatch_rpc(AgentRpcRequest::SetPermissionMode { mode: active_mode });
            self.refresh_workspace_tree();
        }
        self.sync_active_thread_snapshot();
        if let Some((resumed_tid, resumed_convo)) =
            self.apply_resolved_approval_to_pending_turn_with_thread(approval_id, tool_result_json)
        {
            self.spawn_llm_turn_for_thread_with_exact_history(
                &resumed_tid,
                resumed_convo,
                Vec::new(),
            );
        } else if self
            .pending_tool_resume_for_thread(owner_thread_id)
            .is_none()
            && !self.is_thread_running(owner_thread_id)
        {
            let cur_rt: ThreadSidebarRuntime = self.thread_runtime_state(owner_thread_id);
            if cur_rt.get_status() == ThreadRunStatus::AwaitingApproval
                || cur_rt.get_status() == ThreadRunStatus::Running
            {
                self.set_thread_run_state(
                    owner_thread_id,
                    ThreadSidebarRuntime::new(
                        ThreadRunStatus::Idle,
                        cur_rt.get_elapsed_secs(),
                        0,
                        String::new(),
                    ),
                );
            }
        }
    }

    /// Reads Git decoration statuses without spawning Git outside repositories.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Workspace root directory.
    ///
    /// # Returns
    ///
    /// - `BTreeMap<String, VscodeGitStatus>` - Parsed statuses, empty outside Git workspaces.
    fn read_workspace_git_statuses(workspace_root: &Path) -> BTreeMap<String, VscodeGitStatus> {
        #[cfg(target_arch = "wasm32")]
        {
            let _: &Path = workspace_root;
            BTreeMap::new()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let has_explicit_git_context: bool = env::var_os(GIT_DIR_ENV_NAME).is_some()
                || env::var_os(GIT_WORK_TREE_ENV_NAME).is_some();
            if !has_explicit_git_context
                && let Ok(root) = workspace_root.canonicalize()
                && root.ancestors().all(|dir: &Path| {
                    matches!(dir.join(WORKSPACE_GIT_DIR_NAME).try_exists(), Ok(false))
                })
            {
                return BTreeMap::new();
            }
            let porcelain: String = WorkspaceTools::read_git_porcelain(workspace_root);
            VscodeIconTheme::parse_git_porcelain(&porcelain)
        }
    }

    /// Refreshes the directory tree from the active Local or Remote Peer target.
    pub fn refresh_workspace_tree(&self) {
        let resp: AgentRpcResponse = self.dispatch_target_rpc(AgentRpcRequest::ListDirectory {
            path: String::new(),
            max_depth: DEFAULT_TREE_MAX_DEPTH,
        });
        match resp {
            AgentRpcResponse::DirectoryTree(tree) => {
                let _: bool = self.get_workspace_tree().set(tree);
            }
            AgentRpcResponse::Error { message, .. } => {
                self.push_log(LogLevel::Error, LOG_SRC_EXEC, message);
            }
            _ => {}
        }
        let ws_root: PathBuf = self.get_engine().workspace_root();
        let statuses: BTreeMap<String, VscodeGitStatus> =
            Self::read_workspace_git_statuses(&ws_root);
        let _: bool = self.get_git_statuses().set(statuses);
    }

    /// Launches a non-blocking background refresh of the workspace directory tree and Git statuses so switching between Remote Control and Local sessions never stalls the UI thread.
    pub fn refresh_workspace_tree_async(&self) {
        #[cfg(target_arch = "wasm32")]
        {
            self.refresh_workspace_tree();
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let target: ThreadExecutionTarget = self.get_active_thread_target().get_untracked();
            let ws_root: PathBuf = self.get_engine().workspace_root();
            let engine_bg: AgentRuntimeEngine = self.get_engine().clone();
            let paired_pcs: Vec<PairedPcProfile> = self.get_paired_pcs().get_untracked();
            let (tx, rx): (
                Sender<AsyncWorkspaceTreeRefresh>,
                Receiver<AsyncWorkspaceTreeRefresh>,
            ) = channel();
            {
                let Self {
                    workspace_tree_refresh_rx,
                    ..
                } = self;
                *workspace_tree_refresh_rx.borrow_mut() = Some(rx);
            }
            let _: JoinHandle<()> = spawn(move || {
                let req: AgentRpcRequest = AgentRpcRequest::ListDirectory {
                    path: String::new(),
                    max_depth: DEFAULT_TREE_MAX_DEPTH,
                };
                let (tree, error_message): (Option<FileTreeNode>, Option<String>) = match &target {
                    ThreadExecutionTarget::Local => match engine_bg.dispatch_rpc(req) {
                        AgentRpcResponse::DirectoryTree(t) => (Some(t), None),
                        AgentRpcResponse::Error { message, .. } => (None, Some(message)),
                        _ => (None, None),
                    },
                    ThreadExecutionTarget::RemotePc { pc_id, .. } => {
                        let peer_opt: Option<&PairedPcProfile> = paired_pcs
                            .iter()
                            .find(|p: &&PairedPcProfile| p.get_id().as_str() == pc_id.as_str());
                        match peer_opt {
                            Some(peer) => {
                                let client: PeerBridgeClient = PeerBridgeClient::new(
                                    peer.get_endpoint_url().clone(),
                                    peer.get_token().clone(),
                                );
                                match client.call(&req) {
                                    Ok(AgentRpcResponse::DirectoryTree(t)) => (Some(t), None),
                                    Ok(AgentRpcResponse::Error { message, .. }) => {
                                        (None, Some(message))
                                    }
                                    Ok(_) => (None, None),
                                    Err(err) => (None, Some(err)),
                                }
                            }
                            None => (None, Some("Paired remote PC not found".to_string())),
                        }
                    }
                };
                let git_statuses: BTreeMap<String, VscodeGitStatus> = if target.is_remote() {
                    BTreeMap::new()
                } else {
                    Self::read_workspace_git_statuses(&ws_root)
                };
                let _: Result<(), SendError<AsyncWorkspaceTreeRefresh>> =
                    tx.send(AsyncWorkspaceTreeRefresh {
                        workspace_root: ws_root,
                        execution_target: target,
                        tree,
                        git_statuses,
                        error_message,
                    });
            });
        }
    }

    /// Drains any completed off-thread workspace tree refresh non-blockingly and applies it to Explorer signals when still matching the active workspace and target.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an async refresh result was applied.
    pub fn poll_async_workspace_tree_refresh(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let outcome: Option<AsyncWorkspaceTreeRefresh> = {
                let Self {
                    workspace_tree_refresh_rx,
                    ..
                } = self;
                let mut slot: RefMut<'_, Option<Receiver<AsyncWorkspaceTreeRefresh>>> =
                    workspace_tree_refresh_rx.borrow_mut();
                match slot.as_ref() {
                    Some(rx) => match rx.try_recv() {
                        Ok(payload) => {
                            *slot = None;
                            Some(payload)
                        }
                        Err(TryRecvError::Empty) => None,
                        Err(TryRecvError::Disconnected) => {
                            *slot = None;
                            None
                        }
                    },
                    None => None,
                }
            };
            let Some(payload) = outcome else {
                return false;
            };
            let cur_target: ThreadExecutionTarget = self.get_active_thread_target().get_untracked();
            if cur_target != payload.execution_target
                || (!cur_target.is_remote()
                    && self.get_engine().workspace_root() != payload.workspace_root)
            {
                return false;
            }
            if let Some(tree) = payload.tree {
                let expanded: BTreeSet<String> = collect_default_expanded_dirs(&tree);
                let _: bool = self.get_workspace_tree().set(tree);
                let _: bool = self.get_expanded_dirs().set(expanded);
            }
            if let Some(err_msg) = payload.error_message {
                self.push_log(LogLevel::Error, LOG_SRC_EXEC, err_msg);
            }
            let _: bool = self.get_git_statuses().set(payload.git_statuses);
            Context::notify_frame_needed();
            true
        }
    }

    /// Validates, canonicalizes, and switches the active local workspace directory, clearing stale file previews/diffs, refreshing the directory tree and Git statuses, rescanning `.agents/skills/` and progressive rules, and persisting recent workspace history.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target directory path (absolute, relative, `..`, or `~/...`).
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Canonicalized new workspace path string on success or actionable validation error.
    pub fn switch_workspace_root(&self, path: &str) -> Result<String, String> {
        let trimmed: &str = path.trim();
        if trimmed.is_empty() {
            return Err(ERR_WORKSPACE_EMPTY_PATH.to_string());
        }
        #[cfg(target_arch = "wasm32")]
        {
            Err(ERR_WORKSPACE_WASM_UNSUPPORTED.to_string())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let current_root: PathBuf = self.get_engine().workspace_root();
            let candidate: PathBuf = resolve_candidate_workspace_path(&current_root, trimmed);
            if !candidate.exists() {
                return Err(format!("Directory does not exist: {}", candidate.display()));
            }
            if !candidate.is_dir() {
                return Err(format!("Path is not a directory: {}", candidate.display()));
            }
            let canonical: PathBuf = fs::canonicalize(&candidate).unwrap_or(candidate);
            let canonical_str: String = canonical.to_string_lossy().into_owned();
            self.get_engine().set_workspace_root(canonical.clone());
            let _: bool = self
                .get_workspace_path()
                .set_if_changed(canonical_str.clone());
            let active_id: String = self.get_active_thread_id().get_untracked();
            if !active_id.is_empty() {
                let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
                if let Some(entry) =
                    threads
                        .iter_mut()
                        .find(|item: &&mut AgentConversationThread| {
                            item.get_id().as_str() == active_id.as_str()
                        })
                {
                    let _: &mut AgentConversationThread =
                        entry.set_workspace_path(Some(canonical_str.clone()));
                    let _: bool = self.get_threads().set(threads);
                }
                let Self {
                    session_isolations, ..
                } = self;
                if let Some(iso) = session_isolations.borrow_mut().get_mut(&active_id) {
                    let _: &mut ThreadSessionIsolation =
                        iso.set_workspace_path(Some(canonical_str.clone()));
                }
            }
            let _: bool = self.get_selected_file_path().set(None);
            let _: bool = self.get_file_preview().set(None);
            let _: bool = self.get_latest_diff().set(None);
            let _: bool = self.get_tree_filter_query().set_if_changed(String::new());
            self.refresh_workspace_tree();
            let next_tree: FileTreeNode = self.get_workspace_tree().get_untracked();
            let next_expanded: BTreeSet<String> = collect_default_expanded_dirs(&next_tree);
            let _: bool = self.get_expanded_dirs().set(next_expanded);
            self.rescan_progressive_rules();
            let mut recent: Vec<String> = self.get_recent_workspaces().get_untracked();
            recent.retain(|item: &String| item != &canonical_str);
            recent.insert(0, canonical_str.clone());
            recent.truncate(MAX_RECENT_WORKSPACES);
            let _: bool = self.get_recent_workspaces().set(recent.clone());
            let cfg_path: PathBuf = self.active_client_config_path();
            save_recent_workspaces(&cfg_path, &recent);
            self.persist_threads_store_debounced();
            let banner: String = format!("Workspace switched to {canonical_str}");
            let _: bool = self.get_status_banner().set_if_changed(banner.clone());
            self.push_log(LogLevel::Info, LOG_SRC_EXEC, banner);
            Ok(canonical_str)
        }
    }

    /// Registers an optional host-native directory picker launcher callback (such as Android `ACTION_OPEN_DOCUMENT_TREE`) invoked immediately when the user clicks `Switch`.
    ///
    /// # Arguments
    ///
    /// - `PickerFn` - Zero-argument callback that launches the platform's native directory picker UI.
    pub fn register_android_folder_picker_callback<PickerFn>(&self, callback: PickerFn)
    where
        PickerFn: Fn() + Send + Sync + 'static,
    {
        let Self {
            android_folder_picker_cb,
            ..
        } = self;
        *android_folder_picker_cb.borrow_mut() = Some(Arc::new(callback));
    }

    /// Delivers the directory path resolved by an external host folder picker (such as Android `ACTION_OPEN_DOCUMENT_TREE` via JNI) and immediately switches the active workspace.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Resolved filesystem directory path, or `None` when the user cancelled the picker.
    ///
    /// # Returns
    ///
    /// - `Result<Option<String>, String>` - `Ok(Some(canonical_path))` on switch, `Ok(None)` on cancel, or diagnostic error string.
    pub fn on_android_folder_picked(
        &self,
        picked_path: Option<&str>,
    ) -> Result<Option<String>, String> {
        match picked_path.map(str::trim).filter(|p: &&str| !p.is_empty()) {
            Some(chosen) => match self.switch_workspace_root(chosen) {
                Ok(canonical) => Ok(Some(canonical)),
                Err(err_msg) => {
                    let _: bool = self.get_status_banner().set_if_changed(err_msg.clone());
                    self.push_log(LogLevel::Error, LOG_SRC_EXEC, err_msg.clone());
                    Err(err_msg)
                }
            },
            None => {
                let _: bool = self
                    .get_status_banner()
                    .set_if_changed(STATUS_READY.to_string());
                Ok(None)
            }
        }
    }

    /// Launches a non-blocking native OS directory picker dialog (macOS `osascript`, Linux `zenity`/`kdialog`, Windows `FolderBrowserDialog`, or registered Android `ACTION_OPEN_DOCUMENT_TREE` callback) and automatically switches the active workspace upon selection.
    pub fn pick_workspace_directory_native(&self) {
        let registered_cb: Option<AndroidFolderPickerCallback> = {
            let Self {
                android_folder_picker_cb,
                ..
            } = self;
            android_folder_picker_cb.borrow().clone()
        };
        if let Some(cb) = registered_cb {
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _: bool = self
                    .get_status_banner()
                    .set_if_changed(MSG_WORKSPACE_PICKER_OPEN.to_string());
            }
            cb();
            return;
        }
        #[cfg(target_os = "android")]
        {
            if SystemCapabilities::dispatch_native_action(NATIVE_ACTION_PICK_DIRECTORY, "", "") {
                let _: bool = self
                    .get_status_banner()
                    .set_if_changed(MSG_WORKSPACE_PICKER_OPEN.to_string());
                return;
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let initial_dir: PathBuf = self.get_engine().workspace_root();
            let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
            {
                let Self {
                    pending_voice_rxs, ..
                } = self;
                pending_voice_rxs.borrow_mut().push(rx);
            }
            let _: bool = self.get_voice_busy().set_if_changed(true);
            let _: bool = self
                .get_status_banner()
                .set_if_changed(MSG_WORKSPACE_PICKER_OPEN.to_string());
            let _: JoinHandle<()> = spawn(move || {
                let outcome: Result<Option<String>, String> =
                    FirstPartyPlugins::pick_native_directory_dialog(&initial_dir);
                let _: Result<(), _> = tx.send(VoiceAsyncEvent::WorkspacePicked(outcome));
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: bool = self
                .get_status_banner()
                .set_if_changed(ERR_WORKSPACE_WASM_UNSUPPORTED.to_string());
        }
    }

    /// Loads and previews a source file from the active Local or Remote Peer target.
    ///
    /// # Arguments
    ///
    /// - `&str` - Workspace-relative file path.
    pub fn open_file_preview(&self, rel_path: &str) {
        let trimmed: &str = rel_path.trim();
        if trimmed.is_empty() {
            return;
        }
        let resp: AgentRpcResponse = self.dispatch_target_rpc(AgentRpcRequest::ReadFile {
            path: trimmed.to_string(),
            max_bytes: DEFAULT_MAX_PREVIEW_BYTES,
        });
        match resp {
            AgentRpcResponse::FilePreview(preview) => {
                let _: bool = self
                    .get_selected_file_path()
                    .set_if_changed(Some(preview.get_rel_path().clone()));
                let _: bool = self.get_file_preview().set(Some(preview.clone()));
                let _: bool = self
                    .get_code_stage_mode()
                    .set_if_changed(CodeStageMode::Preview);
                self.refresh_active_file_git_diff();
                self.push_overlay(OverlayLayer::CodeViewer);
                let _: bool = self.get_status_banner().set_if_changed(format!(
                    "Viewing {} ({}, {} lines)",
                    preview.get_rel_path(),
                    preview.get_language(),
                    preview.get_line_count()
                ));
            }
            AgentRpcResponse::Error { message, .. } => {
                self.push_log(LogLevel::Error, LOG_SRC_EXEC, message);
            }
            _ => {}
        }
    }

    /// Loads and previews a read-only local document (such as a discovered `SKILL.md` or MCP config file) directly in the Code Viewer.
    ///
    /// # Arguments
    ///
    /// - `&str` - Absolute or local filesystem path to inspect read-only.
    /// - `&str` - Concise display label shown in the viewer header.
    pub fn open_local_file_preview(&self, full_path: &str, display_title: &str) {
        let Ok(raw) = fs::read_to_string(full_path) else {
            self.push_log(
                LogLevel::Error,
                LOG_SRC_EXEC,
                format!("Unable to read local document: {full_path}"),
            );
            return;
        };
        let line_count: usize = raw.lines().count().max(1);
        let size_bytes: u64 = raw.len() as u64;
        let ext: String = Path::new(full_path)
            .extension()
            .and_then(|val: &OsStr| val.to_str())
            .map(|val: &str| val.to_ascii_lowercase())
            .unwrap_or_default();
        let lang: String = match ext.as_str() {
            "rs" => "rust",
            "py" => "python",
            "sh" | "zsh" | FILE_LANG_BASH => FILE_LANG_BASH,
            "ts" | "tsx" => "typescript",
            "js" | "mjs" | "jsx" => "javascript",
            FILE_LANG_JSON | "jsonc" => FILE_LANG_JSON,
            FILE_LANG_TOML => FILE_LANG_TOML,
            FILE_LANG_YAML | "yml" => FILE_LANG_YAML,
            "css" => "css",
            FILE_LANG_HTML | "htm" => FILE_LANG_HTML,
            "sql" => "sql",
            "txt" => "text",
            _ => "markdown",
        }
        .to_string();
        let preview: FilePreviewPayload = FilePreviewPayload::new(
            display_title.to_string(),
            lang.clone(),
            raw,
            line_count,
            size_bytes,
            false,
        );
        let _: bool = self.get_latest_diff().set(None);
        let _: bool = self.get_file_preview().set(Some(preview));
        let _: bool = self
            .get_code_stage_mode()
            .set_if_changed(CodeStageMode::Preview);
        self.push_overlay(OverlayLayer::CodeViewer);
        let _: bool = self.get_status_banner().set_if_changed(format!(
            "Viewing {display_title} ({lang}, {line_count} lines)"
        ));
    }

    /// Computes a read-only Git `HEAD` vs working-tree diff for the currently viewed file without modifying disk.
    pub fn refresh_active_file_git_diff(&self) {
        let Some(preview) = self.get_file_preview().get_untracked() else {
            return;
        };
        let rel_path: String = preview.get_rel_path().clone();
        let ws_root_str: String = self.get_engine().device_info().get_workspace_root().clone();
        let diff: FileDiffPayload = WorkspaceTools::compute_git_diff(
            Path::new(&ws_root_str),
            &rel_path,
            preview.get_content(),
        );
        let _: bool = self.get_latest_diff().set(Some(diff));
    }

    /// Writes `content` to `rel_path` on the active target, updating preview, diff, and approval gates.
    ///
    /// # Arguments
    ///
    /// - `&str` - Workspace-relative file path.
    /// - `String` - Replacement file text.
    pub fn write_file_content(&self, rel_path: &str, content: String) {
        let origin: String = self.get_engine().device_info().get_device_id().clone();
        let resp: AgentRpcResponse = self.dispatch_target_rpc(AgentRpcRequest::WriteFile {
            path: rel_path.to_string(),
            content,
            origin_device: origin,
        });
        match resp {
            AgentRpcResponse::FileWriteResult(outcome) => {
                let _: bool = self.get_latest_diff().set(Some(outcome.get_diff().clone()));
                if outcome.get_verdict() == PermissionVerdict::Allow {
                    self.push_log(
                        LogLevel::Info,
                        LOG_SRC_EXEC,
                        format!(
                            "Saved {} ({} B, +{} / -{})",
                            outcome.get_rel_path(),
                            outcome.get_bytes_written(),
                            outcome.get_diff().get_added_lines(),
                            outcome.get_diff().get_removed_lines()
                        ),
                    );
                    self.open_file_preview(rel_path);
                    self.refresh_workspace_tree();
                } else if let Some(apr_id) = outcome.pending_approval_id() {
                    self.emit_approval_gate_block(apr_id, rel_path, REASON_APPROVAL_REQUIRED);
                } else {
                    self.push_log(
                        LogLevel::Warn,
                        LOG_SRC_POLICY,
                        format!("Write denied for {rel_path}"),
                    );
                }
            }
            AgentRpcResponse::Error { message, .. } => {
                self.push_log(LogLevel::Error, LOG_SRC_EXEC, message);
            }
            _ => {}
        }
    }

    /// Clones a Git repository onto the active Local or Remote Peer target.
    ///
    /// # Arguments
    ///
    /// - `&str` - Repository URL or local bare path.
    /// - `Option<String>` - Optional destination directory name.
    pub fn clone_repository(&self, url: &str, target_dir: Option<String>) {
        let origin: String = self.get_engine().device_info().get_device_id().clone();
        let resp: AgentRpcResponse = self.dispatch_target_rpc(AgentRpcRequest::GitClone {
            url: url.to_string(),
            target_dir,
            origin_device: origin,
        });
        match resp {
            AgentRpcResponse::CommandResult(outcome) => {
                self.record_command_outcome(&outcome);
                if outcome.get_verdict() == PermissionVerdict::Allow && outcome.get_exit_code() == 0
                {
                    self.refresh_workspace_tree();
                    self.rescan_progressive_rules();
                }
            }
            AgentRpcResponse::Error { message, .. } => {
                self.push_log(LogLevel::Error, LOG_SRC_GIT, message);
            }
            _ => {}
        }
    }

    /// Executes a shell or mainstream agent harness command on the active Local or Remote Peer target.
    ///
    /// # Arguments
    ///
    /// - `&str` - Command text to execute.
    pub fn run_command(&self, command: &str) {
        let trimmed: &str = command.trim();
        if trimmed.is_empty() {
            return;
        }
        let cwd_now: String = self.get_workspace_path().get_untracked();
        self.checkpoint_terminal_command_start(trimmed, &cwd_now);
        let harness: AgentHarnessKind = self.get_active_harness().get_untracked();
        let origin: String = self.get_engine().device_info().get_device_id().clone();
        let resp: AgentRpcResponse = self.dispatch_target_rpc(AgentRpcRequest::ExecuteCommand {
            command: trimmed.to_string(),
            cwd: None,
            harness,
            origin_device: origin,
        });
        match resp {
            AgentRpcResponse::CommandResult(outcome) => {
                let mut out_lines: Vec<String> = Vec::new();
                for line in outcome.get_stdout().lines().take(24) {
                    out_lines.push(line.to_string());
                }
                for line in outcome.get_stderr().lines().take(12) {
                    out_lines.push(line.to_string());
                }
                self.checkpoint_terminal_command_finish(
                    trimmed,
                    outcome.get_cwd(),
                    out_lines,
                    Some(outcome.get_exit_code()),
                );
                self.record_command_outcome(&outcome);
            }
            AgentRpcResponse::Error { message, .. } => {
                self.checkpoint_terminal_command_finish(
                    trimmed,
                    &cwd_now,
                    vec![message.clone()],
                    Some(1),
                );
                self.push_log(LogLevel::Error, LOG_SRC_EXEC, message);
            }
            _ => {
                self.checkpoint_terminal_command_finish(trimmed, &cwd_now, Vec::new(), None);
            }
        }
    }

    /// Rescans external workspace and user directories in Tier 0 metadata-only progressive mode.
    pub fn rescan_progressive_rules(&self) {
        let resp: AgentRpcResponse =
            self.dispatch_target_rpc(AgentRpcRequest::ScanProgressiveRules {
                workspace_root: None,
            });
        match resp {
            AgentRpcResponse::ProgressiveState(state) => {
                let count: usize = state.get_discovered().len();
                let _: bool = self.get_progressive_state().set(state);
                self.push_log(
                    LogLevel::Info,
                    LOG_SRC_PROGRESSIVE,
                    format!("Discovered {count} Tier 0 external rules/skills (0 built-ins)"),
                );
            }
            AgentRpcResponse::Error { message, .. } => {
                self.push_log(LogLevel::Error, LOG_SRC_PROGRESSIVE, message);
            }
            _ => {}
        }
    }

    /// Loads a discovered Tier 0 skill into Tier 1 working context on demand.
    ///
    /// # Arguments
    ///
    /// - `&str` - Discovered skill identifier.
    pub fn load_progressive_skill(&self, skill_id: &str) {
        let resp: AgentRpcResponse =
            self.dispatch_target_rpc(AgentRpcRequest::LoadProgressiveSkill {
                skill_id: skill_id.to_string(),
            });
        match resp {
            AgentRpcResponse::ProgressiveState(state) => {
                let loaded_tok: usize = state
                    .get_active_skills()
                    .get(skill_id)
                    .map(|loaded: &LoadedSkill| loaded.get_loaded_tokens())
                    .unwrap_or(0);
                let _: bool = self.get_progressive_state().set(state);
                let _: bool = self
                    .get_selected_skill_id()
                    .set_if_changed(skill_id.to_string());
                let detail: String =
                    format!("Loaded Tier 1 skill `{skill_id}` (~{loaded_tok} tokens)");
                self.record_skill_activation_trace(skill_id, true, detail.clone());
                self.push_log(LogLevel::Info, LOG_SRC_PROGRESSIVE, detail);
            }
            AgentRpcResponse::Error { message, .. } => {
                self.record_skill_activation_trace(skill_id, false, message.clone());
                self.push_log(LogLevel::Error, LOG_SRC_PROGRESSIVE, message);
            }
            _ => {}
        }
    }

    /// Lazily loads a Tier 2 resource file inside an active Tier 1 skill.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active skill identifier.
    /// - `&str` - Safe relative path under the skill root.
    pub fn load_progressive_resource(&self, skill_id: &str, rel_path: &str) {
        let resp: AgentRpcResponse =
            self.dispatch_target_rpc(AgentRpcRequest::LoadProgressiveResource {
                skill_id: skill_id.to_string(),
                rel_path: rel_path.to_string(),
            });
        match resp {
            AgentRpcResponse::ProgressiveState(state) => {
                let _: bool = self.get_progressive_state().set(state);
                self.push_log(
                    LogLevel::Info,
                    LOG_SRC_PROGRESSIVE,
                    format!("Loaded Tier 2 resource `{skill_id}/{rel_path}`"),
                );
            }
            AgentRpcResponse::Error { message, .. } => {
                self.push_log(LogLevel::Error, LOG_SRC_PROGRESSIVE, message);
            }
            _ => {}
        }
    }

    /// Unloads an active Tier 1 skill back to Tier 0 metadata.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active skill identifier.
    pub fn unload_progressive_skill(&self, skill_id: &str) {
        let resp: AgentRpcResponse =
            self.dispatch_target_rpc(AgentRpcRequest::UnloadProgressiveSkill {
                skill_id: skill_id.to_string(),
            });
        if let AgentRpcResponse::ProgressiveState(state) = resp {
            let _: bool = self.get_progressive_state().set(state);
            self.push_log(
                LogLevel::Info,
                LOG_SRC_PROGRESSIVE,
                format!("Unloaded skill `{skill_id}` back to Tier 0"),
            );
        }
    }

    /// Dispatches an Antigravity Swarm command and synchronizes the Kanban board signal.
    ///
    /// # Arguments
    ///
    /// - `SwarmCommand` - Structured swarm action.
    /// - `&str` - Roster actor name (`coordinator` or worker).
    pub fn dispatch_swarm_command(&self, command: SwarmCommand, actor: &str) {
        let resp: AgentRpcResponse = self.dispatch_target_rpc(AgentRpcRequest::SwarmDispatch {
            command,
            actor: actor.to_string(),
        });
        match resp {
            AgentRpcResponse::SwarmState(session) => {
                let columns: Vec<EuvKanbanColumn> = build_swarm_kanban_columns(&session);
                let _: bool = self.get_swarm_kanban_columns().set(columns);
                let _: bool = self.get_swarm_session().set(session);
                self.push_log(LogLevel::Info, LOG_SRC_SWARM, DYN_TITLE_SWARM.to_string());
            }
            AgentRpcResponse::Error { message, .. } => {
                self.push_log(LogLevel::Error, LOG_SRC_SWARM, message);
            }
            _ => {}
        }
    }

    /// Starts or restarts the local PC/Mobile peer interop HTTP bridge host.
    ///
    /// # Arguments
    ///
    /// - `&str` - Socket bind address (for example `"127.0.0.1:47890"` or `"0.0.0.0:47890"`).
    /// - `String` - Shared pairing token string.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Advertised endpoint URL on success or bind error.
    pub fn start_local_peer_host(&self, bind_addr: &str, token: String) -> Result<String, String> {
        let resolved_token: String = self.resolve_runtime_secret(&token);
        let Self { bridge_host, .. } = self;
        let server: PeerBridgeServer =
            PeerBridgeServer::start(bind_addr, resolved_token, self.get_engine().clone())?;
        let endpoint: String = server.endpoint_url();
        *bridge_host.borrow_mut() = Some(server);
        let _: bool = self
            .get_host_bind_input()
            .set_if_changed(bind_addr.trim().to_string());
        let _: bool = self.get_peer_token_input().set_if_changed(token);
        let _: bool = self.get_host_bridge_url().set_if_changed(endpoint.clone());
        self.persist_unified_client_config();
        self.push_log(
            LogLevel::Info,
            LOG_SRC_PEER,
            format!("Peer host listening at {endpoint}"),
        );
        Ok(endpoint)
    }

    /// Stops the local PC/Mobile peer bridge host cleanly, releasing its socket and thread.
    pub fn stop_local_peer_host(&self) {
        let Self { bridge_host, .. } = self;
        if let Some(mut server) = bridge_host.borrow_mut().take() {
            server.stop();
        }
        let _: bool = self
            .get_host_bridge_url()
            .set_if_changed(STATUS_BRIDGE_STOPPED.to_string());
        let _: bool = self.get_local_pair_qr_uri().set_if_changed(String::new());
        let _: bool = self.get_local_pair_qr_matrix().set(None);
        self.push_log(
            LogLevel::Info,
            LOG_SRC_PEER,
            STATUS_BRIDGE_STOPPED.to_string(),
        );
    }

    /// Returns the persisted [`ThreadExecutionTarget`] (`Local` or `RemotePc`) bound to `thread_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `ThreadExecutionTarget` - Execution target for `thread_id`, defaulting to `Local`.
    #[must_use]
    pub fn thread_execution_target(&self, thread_id: &str) -> ThreadExecutionTarget {
        let threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        threads
            .iter()
            .find(|item: &&AgentConversationThread| item.get_id().as_str() == thread_id)
            .map(|item: &AgentConversationThread| item.get_execution_target().clone())
            .unwrap_or_default()
    }

    /// Finds a paired remote PC profile by its stable `pc_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired PC device identifier.
    ///
    /// # Returns
    ///
    /// - `Option<PairedPcProfile>` - Cloned paired PC profile when found.
    #[must_use]
    pub fn find_paired_pc(&self, pc_id: &str) -> Option<PairedPcProfile> {
        let peers: Vec<PairedPcProfile> = self.get_paired_pcs().get_untracked();
        peers
            .into_iter()
            .find(|peer: &PairedPcProfile| peer.get_id().as_str() == pc_id)
    }

    /// Atomically persists the paired PCs store to `~/.euv-agent/paired_pcs.json` (skipped during headless isolated test sessions).
    pub fn persist_paired_pcs_store(&self) {
        if self.is_headless_isolated() {
            return;
        }
        let store: PairedPcStore = PairedPcStore::new(
            PAIRED_PC_STORE_VERSION,
            self.get_paired_pcs().get_untracked(),
        );
        let paired_path: PathBuf = self.active_paired_pcs_path();
        let save_res: Result<(), String> = {
            #[cfg(target_arch = "wasm32")]
            {
                let _: &Path = paired_path.as_path();
                web_save_paired_pcs(&store)
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                QrCodeMatrix::save_paired_pcs(&paired_path, &store)
            }
        };
        if let Err(err) = save_res {
            self.push_log(
                LogLevel::Warn,
                LOG_SRC_PEER,
                format!("Failed to persist paired PCs store: {err}"),
            );
        }
        self.sync_shared_config_export();
        self.refresh_live_config_fingerprints();
    }

    /// Synchronizes the resolved active [`ModelProviderProfile`] into the shared PC bridge slot and updates any live bridge's advertised model label.
    fn sync_pc_bridge_active_model(&self) {
        let store: ModelConfigStore = self.get_model_store().get_untracked();
        let resolved_profile: Option<ModelProviderProfile> =
            store
                .active_profile()
                .cloned()
                .map(|mut prof: ModelProviderProfile| {
                    let resolved_key: String = self.resolve_runtime_secret(prof.get_api_key());
                    let _: &mut ModelProviderProfile = prof.set_api_key(resolved_key);
                    prof
                });
        let active_label: String = self.get_active_model().get_untracked();
        let Self {
            pc_bridge_model_profile,
            bridge_host,
            ..
        } = self;
        if let Ok(mut guard) = pc_bridge_model_profile.try_write() {
            *guard = resolved_profile;
        }
        if let Some(server) = bridge_host.borrow().as_ref() {
            server.set_active_model_label(active_label);
        }
    }

    /// Constructs the PC-side [`RemoteChatExecutor`] wired to this PC's active model, runtime engine, plugins, and coordinated streaming turn runner.
    ///
    /// # Returns
    ///
    /// - `RemoteChatExecutor` - Thread-safe remote chat executor callback for [`PeerBridgeServer`].
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    fn build_pc_remote_chat_executor(&self) -> RemoteChatExecutor {
        let bg_engine: AgentRuntimeEngine = self.get_engine().clone();
        let Self {
            plugin_registry,
            pc_bridge_model_profile,
            remote_mirror_tx,
            ..
        } = self;
        let bg_registry: SharedPluginRegistry = Arc::clone(plugin_registry);
        let bg_model_slot: SharedPcModelProfile = Arc::clone(pc_bridge_model_profile);
        let bg_mirror_tx: Sender<(String, String, String, String)> = remote_mirror_tx.clone();
        let bg_blackboard: CoordinationBlackboard = self.coordination_blackboard();
        Arc::new(
            move |req: &RemoteChatStreamRequest,
                  cancel_flag: &AtomicBool,
                  on_event: &mut dyn FnMut(LlmStreamEvent)|
                  -> Result<LlmAgentTurnResult, String> {
                let Some(profile) = bg_model_slot.blocking_read().clone() else {
                    return Err(ERR_PC_NO_ACTIVE_MODEL.to_string());
                };
                let active_plugin_tools: Vec<PluginToolSpec> = bg_registry
                    .blocking_read()
                    .active_tools()
                    .into_iter()
                    .map(|(_, spec): (String, PluginToolSpec)| spec)
                    .collect();
                let effective_perm: PermissionMode = bg_engine.device_info().get_permission_mode();
                let role: AgentCoordinationRole = AgentCoordinationRole::from_role_and_permission(
                    DEFAULT_MAIN_AGENT_ROLE,
                    effective_perm,
                );
                let mut charter: TaskCharter = req.get_charter().clone();
                let tool_registry: SharedPluginRegistry = Arc::clone(&bg_registry);
                let persona_opt: Option<&str> = req.try_get_custom_system_persona().as_deref();
                let last_user_text: String = req
                    .get_messages()
                    .iter()
                    .rev()
                    .find(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::User)
                    .map(|m: &LlmChatMessage| m.get_content().clone())
                    .unwrap_or_default();
                let raw_tid: &str = req.get_thread_id().trim();
                let mirror_thread_id: String = if raw_tid.is_empty() {
                    "remote-mirror-mobile".to_string()
                } else {
                    format!("remote-mirror-{raw_tid}")
                };
                let mirror_title: String = if raw_tid.is_empty() {
                    "Remote: Mobile Peer".to_string()
                } else {
                    format!("Remote: {raw_tid}")
                };
                let outcome: Result<LlmAgentTurnResult, String> =
                    ProviderStepResponse::run_agent_turn_streaming_coordinated(
                        &bg_engine,
                        &profile,
                        req.get_messages(),
                        (&active_plugin_tools, persona_opt, None),
                        (
                            &mut charter,
                            &bg_blackboard,
                            role,
                            req.get_occupancy_pct(),
                            req.get_compact_threshold_pct(),
                        ),
                        (
                            cancel_flag,
                            move |ev: LlmStreamEvent| {
                                on_event(ev);
                            },
                            move |tool_req: &PluginToolCallRequest| -> Option<PluginToolCallResult> {
                                let mut guard: RwLockWriteGuard<'_, PluginRegistry> =
                                    tool_registry.blocking_write();
                                guard.dispatch_tool_call(tool_req)
                            },
                        ),
                    );
                if let Ok(ref turn_res) = outcome
                    && !last_user_text.trim().is_empty()
                {
                    let _: Result<(), SendError<(String, String, String, String)>> = bg_mirror_tx
                        .send((
                            mirror_thread_id,
                            mirror_title,
                            last_user_text,
                            turn_res.get_assistant_markdown().clone(),
                        ));
                }
                outcome
            },
        )
    }

    /// Updates live reachability state (`online` / `offline`) for a paired remote PC so the Chat remote banner reacts immediately to disconnects and reconnects.
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired PC identifier.
    /// - `bool` - `true` when reachable, `false` when disconnected.
    pub fn set_remote_peer_online(&self, pc_id: &str, online: bool) {
        let mut map: BTreeMap<String, bool> = self.get_remote_peer_health().get_untracked();
        if map.get(pc_id).copied() != Some(online) {
            let _: Option<bool> = map.insert(pc_id.to_string(), online);
            let _: bool = self.get_remote_peer_health().set(map);
        }
    }

    /// Probes a paired remote PC via `PeerBridgeClient::call(GetDeviceInfo)` and refreshes its live online/offline indicator without stalling on success.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target paired PC identifier.
    pub fn probe_remote_peer_health(&self, pc_id: &str) {
        let Some(peer) = self.find_paired_pc(pc_id) else {
            self.set_remote_peer_online(pc_id, false);
            return;
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let client: PeerBridgeClient =
                PeerBridgeClient::new(peer.get_endpoint_url().clone(), peer.get_token().clone());
            let ok: bool = client.call(&AgentRpcRequest::GetDeviceInfo).is_ok();
            self.set_remote_peer_online(pc_id, ok);
            if ok {
                self.refresh_workspace_tree_async();
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: PairedPcProfile = peer;
            self.set_remote_peer_online(pc_id, true);
        }
    }

    /// Drains mirrored mobile remote-control turns executed on this controlled PC and appends them into visible local PC threads so controlled clients stay in full sync.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one mirrored remote turn was ingested.
    pub fn poll_remote_mirrored_turns(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut drained: Vec<(String, String, String, String)> = Vec::new();
            {
                let Self {
                    remote_mirror_rx, ..
                } = self;
                let rx_guard: Ref<'_, Receiver<(String, String, String, String)>> =
                    remote_mirror_rx.borrow();
                while let Ok(item) = rx_guard.try_recv() {
                    drained.push(item);
                }
            }
            if drained.is_empty() {
                return false;
            }
            let active_id: String = self.get_active_thread_id().get_untracked();
            let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
            let now_ts: String = AgentRuntimeEngine::current_timestamp();
            for (mirror_id, title, user_prompt, assistant_reply) in drained.into_iter() {
                let seq_u: u64 = self.get_next_msg_seq().get();
                self.get_next_msg_seq().set(seq_u.saturating_add(2));
                let user_msg: ChatMessageData = ChatMessageData::new(
                    format!("msg-{seq_u}"),
                    ChatRole::User,
                    user_prompt,
                    title.clone(),
                    now_ts.clone(),
                );
                let asst_msg: ChatMessageData = ChatMessageData::new(
                    format!("msg-{}", seq_u.saturating_add(1)),
                    ChatRole::Assistant,
                    assistant_reply,
                    CHAT_AUTHOR_CLIENT.to_string(),
                    now_ts.clone(),
                );
                if let Some(existing) =
                    threads.iter_mut().find(|t: &&mut AgentConversationThread| {
                        t.get_id().as_str() == mirror_id.as_str()
                    })
                {
                    existing.get_mut_messages().push(user_msg.clone());
                    existing.get_mut_messages().push(asst_msg.clone());
                    let _: &mut AgentConversationThread = existing
                        .set_updated_at(now_ts.clone())
                        .set_last_run_status(ThreadRunStatus::Completed);
                } else {
                    let mut created: AgentConversationThread = AgentConversationThread::new(
                        mirror_id.clone(),
                        title,
                        now_ts.clone(),
                        vec![user_msg.clone(), asst_msg.clone()],
                        Vec::new(),
                    );
                    let _: &mut AgentConversationThread = created
                        .set_created_at(now_ts.clone())
                        .set_last_run_status(ThreadRunStatus::Completed);
                    threads.insert(0, created);
                }
                if active_id == mirror_id {
                    let mut cur_msgs: Vec<ChatMessageData> =
                        self.get_chat_messages().get_untracked();
                    cur_msgs.push(user_msg);
                    cur_msgs.push(asst_msg);
                    let _: bool = self.get_chat_messages().set(cur_msgs);
                }
            }
            let _: bool = self.get_threads().set(threads);
            self.persist_threads_store_debounced();
            true
        }
    }

    /// Starts the local PC [`PeerBridgeServer`] on a LAN-reachable `0.0.0.0:<port>` socket wired to this PC's live chat executor, generates a scannable ISO/IEC 18004 QR matrix, and updates `local_pair_qr_uri` and `local_pair_qr_matrix`.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Generated `euv-pair://v1?...` pairing URI on success or diagnostic error string.
    pub fn start_local_pc_bridge_with_qr(&self) -> Result<String, String> {
        #[cfg(target_arch = "wasm32")]
        {
            let msg: String = ERR_WASM_REMOTE_PAIR_UNSUPPORTED.to_string();
            let _: bool = self.get_status_banner().set_if_changed(msg.clone());
            Err(msg)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.stop_local_peer_host();
            self.sync_pc_bridge_active_model();
            let raw_bind: String = self.get_host_bind_input().get_untracked();
            let bind_addr: String = normalize_lan_bridge_bind_addr(&raw_bind);
            let raw_token: String = self.get_peer_token_input().get_untracked();
            let token_source: String = if raw_token.trim().is_empty() {
                DEFAULT_PAIRING_TOKEN.to_string()
            } else {
                raw_token
            };
            let resolved_token: String = self.resolve_runtime_secret(&token_source);
            let active_model_label: String = self.get_active_model().get_untracked();
            let executor: RemoteChatExecutor = self.build_pc_remote_chat_executor();
            let server: PeerBridgeServer = PeerBridgeServer::start_with_chat_executor(
                &bind_addr,
                resolved_token.clone(),
                self.get_engine().clone(),
                active_model_label,
                executor,
            )?;
            self.sync_shared_config_export();
            let export_slot: SharedConfigExportSlot = {
                let Self {
                    shared_config_export,
                    ..
                } = self;
                Arc::clone(shared_config_export)
            };
            server.set_config_exporter(Arc::new(move || {
                let snap: FullConfigTransferEnvelope = export_slot.blocking_read().clone();
                Ok(snap)
            }));
            let bound_port: u16 = server.bound_port();
            let (device_id, device_name): (String, String) = match self
                .get_engine()
                .dispatch_rpc(AgentRpcRequest::GetDeviceInfo)
            {
                AgentRpcResponse::DeviceInfo(info) => (
                    if info.get_device_id().trim().is_empty() {
                        DEFAULT_LOCAL_PC_DEVICE_ID.to_string()
                    } else {
                        info.get_device_id().clone()
                    },
                    if info.get_display_name().trim().is_empty() {
                        QrCodeMatrix::detect_local_device_name()
                    } else {
                        info.get_display_name().clone()
                    },
                ),
                _ => (
                    DEFAULT_LOCAL_PC_DEVICE_ID.to_string(),
                    QrCodeMatrix::detect_local_device_name(),
                ),
            };
            let workspace_name: String = self.workspace_folder_name();
            let payload: PeerPairingPayload = QrCodeMatrix::build_local_pairing_payload(
                &device_id,
                &device_name,
                bound_port,
                &resolved_token,
                &workspace_name,
            );
            let pair_uri: String = payload.to_pairing_uri();
            let qr_matrix: Option<QrCodeMatrix> = QrCodeMatrix::encode(&pair_uri).ok();
            let advertised_url: String = payload.get_endpoint_url().clone();
            {
                let Self { bridge_host, .. } = self;
                *bridge_host.borrow_mut() = Some(server);
            }
            let _: bool = self.get_host_bind_input().set_if_changed(bind_addr);
            let _: bool = self.get_peer_token_input().set_if_changed(token_source);
            let _: bool = self
                .get_host_bridge_url()
                .set_if_changed(advertised_url.clone());
            let _: bool = self
                .get_local_pair_qr_uri()
                .set_if_changed(pair_uri.clone());
            let _: bool = self.get_local_pair_qr_matrix().set(qr_matrix);
            let status_msg: String = format!("PC pair bridge listening at {advertised_url}");
            let _: bool = self.get_status_banner().set_if_changed(status_msg.clone());
            self.persist_unified_client_config();
            self.push_log(LogLevel::Info, LOG_SRC_PEER, status_msg);
            Ok(pair_uri)
        }
    }

    /// Stops the local PC QR pairing bridge and clears the advertised QR URI and matrix signals.
    pub fn stop_local_pc_bridge(&self) {
        self.stop_local_peer_host();
        let _: bool = self
            .get_status_banner()
            .set_if_changed(PAIR_STATUS_BRIDGE_STOPPED.to_string());
    }

    /// Upserts a verified [`PairedPcProfile`] into `paired_pcs`, persists `paired_pcs.json`, and updates the status banner.
    ///
    /// # Arguments
    ///
    /// - `PairedPcProfile` - Verified paired PC profile.
    ///
    /// # Returns
    ///
    /// - `PairedPcProfile` - Saved paired PC profile.
    fn apply_paired_pc_profile(&self, profile: PairedPcProfile) -> PairedPcProfile {
        let mut store: PairedPcStore = PairedPcStore::new(
            PAIRED_PC_STORE_VERSION,
            self.get_paired_pcs().get_untracked(),
        );
        store.upsert_peer(profile.clone());
        let _: bool = self.get_paired_pcs().set(store.get_peers().clone());
        self.persist_paired_pcs_store();
        let msg: String = format!(
            "Paired PC `{}` ({})",
            profile.get_name(),
            profile.get_endpoint_url()
        );
        let _: bool = self.get_status_banner().set_if_changed(msg.clone());
        self.push_log(LogLevel::Info, LOG_SRC_PEER, msg);
        profile
    }

    /// Parses a scanned or pasted `euv-pair://v1?...` URI (or raw JSON payload), verifies reachability via `PeerBridgeClient::claim_pairing`, persists the PC in `paired_pcs.json`, and returns the verified [`PairedPcProfile`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw `euv-pair://v1?...` URI or JSON [`PeerPairingPayload`] string.
    ///
    /// # Returns
    ///
    /// - `Result<PairedPcProfile, String>` - Verified paired PC profile or diagnostic error string.
    pub fn pair_pc_from_uri(&self, raw_uri: &str) -> Result<PairedPcProfile, String> {
        let payload: PeerPairingPayload = PeerPairingPayload::from_pairing_uri(raw_uri)?;
        let client: PeerBridgeClient = PeerBridgeClient::new(
            payload.get_endpoint_url().clone(),
            payload.get_token().clone(),
        );
        let claim: RemotePairClaimResponse = client.claim_pairing()?;
        let profile: PairedPcProfile = build_paired_pc_profile_from_claim(&payload, &claim);
        Ok(self.apply_paired_pc_profile(profile))
    }

    /// Non-blocking background version of [`Self::pair_pc_from_uri`] that verifies and claims the PC off the UI thread and updates `paired_pcs` on completion.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw `euv-pair://v1?...` URI or JSON [`PeerPairingPayload`] string.
    pub fn pair_pc_from_uri_async(&self, raw_uri: &str) {
        let payload: PeerPairingPayload = match PeerPairingPayload::from_pairing_uri(raw_uri) {
            Ok(parsed) => parsed,
            Err(err_msg) => {
                let notice: String = format!("Invalid pair URI: {err_msg}");
                let _: bool = self.get_status_banner().set_if_changed(notice.clone());
                self.push_log(LogLevel::Error, LOG_SRC_PEER, notice);
                return;
            }
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
            {
                let Self {
                    pending_voice_rxs, ..
                } = self;
                pending_voice_rxs.borrow_mut().push(rx);
            }
            let _: bool = self.get_voice_busy().set_if_changed(true);
            let _: bool = self
                .get_status_banner()
                .set_if_changed(MSG_PAIRING_IN_PROGRESS.to_string());
            let _: JoinHandle<()> = spawn(move || {
                let client: PeerBridgeClient = PeerBridgeClient::new(
                    payload.get_endpoint_url().clone(),
                    payload.get_token().clone(),
                );
                let outcome: Result<PairedPcProfile, String> =
                    client
                        .claim_pairing()
                        .map(|claim: RemotePairClaimResponse| {
                            build_paired_pc_profile_from_claim(&payload, &claim)
                        });
                let _: Result<(), SendError<VoiceAsyncEvent>> =
                    tx.send(VoiceAsyncEvent::PairPcClaimed(outcome));
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            web_pair_pc_from_uri_async(self.clone(), payload);
        }
    }

    /// Removes a paired remote PC by `pc_id` from `paired_pcs` and persists the updated `paired_pcs.json` store.
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired PC identifier to remove.
    pub fn remove_paired_pc(&self, pc_id: &str) {
        let mut store: PairedPcStore = PairedPcStore::new(
            PAIRED_PC_STORE_VERSION,
            self.get_paired_pcs().get_untracked(),
        );
        if store.remove_peer(pc_id) {
            let remaining: Vec<PairedPcProfile> = store.get_peers().clone();
            let empty_now: bool = remaining.is_empty();
            let _: bool = self.get_paired_pcs().set(remaining);
            if empty_now {
                let _: bool = self.get_new_chat_target_picker_open().set_if_changed(false);
            }
            self.persist_paired_pcs_store();
            let msg: String = format!("Removed paired PC `{pc_id}`.");
            let _: bool = self.get_status_banner().set_if_changed(msg.clone());
            self.push_log(LogLevel::Info, LOG_SRC_PEER, msg);
        }
    }

    /// Registers an optional host-provided native QR scanner launcher callback (such as Android camera QR intent via JNI).
    ///
    /// # Arguments
    ///
    /// - `ScanFn` - Zero-argument callback that launches the platform's native QR scanner UI.
    pub fn register_android_qr_scanner_callback<ScanFn>(&self, callback: ScanFn)
    where
        ScanFn: Fn() + Send + Sync + 'static,
    {
        let Self {
            android_qr_scanner_cb,
            ..
        } = self;
        *android_qr_scanner_cb.borrow_mut() = Some(Arc::new(callback));
    }

    /// Returns whether `trimmed` starts with a recognized pairing, config-sync, or inline JSON QR payload prefix.
    ///
    /// # Arguments
    ///
    /// - `&str` - Trimmed clipboard or scanned QR text.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the payload can be handled by `on_qr_code_scanned`.
    #[must_use]
    pub fn is_supported_qr_payload(trimmed: &str) -> bool {
        !trimmed.is_empty()
            && (trimmed.starts_with(PAIR_URI_SCHEME)
                || trimmed.starts_with(UNIFIED_QR_PAIR_PREFIX)
                || trimmed.starts_with(UNIFIED_QR_CONFIG_SYNC_PREFIX)
                || trimmed.starts_with(UNIFIED_QR_CONFIG_INLINE_PREFIX)
                || trimmed.starts_with('{'))
    }

    /// Launches the native mobile QR code scanner (when registered or running on Android) to scan a PC's pairing QR code.
    pub fn scan_qr_to_pair_pc(&self) {
        let registered_cb: Option<AndroidQrScannerCallback> = {
            let Self {
                android_qr_scanner_cb,
                ..
            } = self;
            android_qr_scanner_cb.borrow().clone()
        };
        if let Some(cb) = registered_cb {
            let _: bool = self
                .get_status_banner()
                .set_if_changed(MSG_QR_SCANNER_OPEN.to_string());
            cb();
            return;
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            if SystemCapabilities::dispatch_native_action(NATIVE_ACTION_SCAN_QR, "", "") {
                let _: bool = self
                    .get_status_banner()
                    .set_if_changed(MSG_QR_SCANNER_OPEN.to_string());
                return;
            }
        }
        let state_clip: Self = self.clone();
        SystemCapabilities::request_clipboard(Rc::new(move |clip: Option<String>| {
            if let Some(text) = clip {
                let trimmed: &str = text.trim();
                if Self::is_supported_qr_payload(trimmed) {
                    let _: bool = state_clip.on_qr_code_scanned(trimmed);
                    return;
                }
            }
            let msg: String = ERR_QR_SCANNER_UNAVAILABLE.to_string();
            let _: bool = state_clip.get_status_banner().set_if_changed(msg.clone());
            state_clip.push_log(LogLevel::Info, LOG_SRC_PEER, msg);
        }));
    }

    /// Handles a raw QR code string delivered by the native mobile scanner (or JNI bridge), initiating non-blocking PC pairing when non-empty.
    ///
    /// # Arguments
    ///
    /// - `&str` - Scanned QR code payload (`euv-pair://v1?...` or JSON), or empty when cancelled.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a non-empty scanned payload was accepted for pairing.
    pub fn on_qr_code_scanned(&self, raw: &str) -> bool {
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() {
            let _: bool = self
                .get_status_banner()
                .set_if_changed(MSG_PAIRING_CANCELLED.to_string());
            return false;
        }
        let _: Result<QrScanDispatchOutcome, String> = self.handle_scanned_qr_payload(trimmed);
        true
    }

    /// Fires a non-blocking remote turn cancellation request to the paired PC owning `thread_id` when `thread_id` is a `RemotePc` thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier being cancelled.
    #[cfg(not(target_arch = "wasm32"))]
    fn dispatch_remote_chat_cancel_async(&self, thread_id: &str) {
        if let ThreadExecutionTarget::RemotePc { pc_id, .. } =
            self.thread_execution_target(thread_id)
            && let Some(peer) = self.find_paired_pc(&pc_id)
        {
            let tid: String = thread_id.to_string();
            let endpoint: String = peer.get_endpoint_url().clone();
            let token: String = peer.get_token().clone();
            let _: JoinHandle<()> = spawn(move || {
                let client: PeerBridgeClient = PeerBridgeClient::new(endpoint, token);
                let _: Result<(), String> = client.cancel_remote_chat(&tid);
            });
        }
    }

    /// Connects to a remote PC or Mobile peer bridge endpoint, verifying token handshake and pulling remote device info.
    ///
    /// # Arguments
    ///
    /// - `&str` - Remote peer HTTP base URL.
    /// - `&str` - Shared pairing token string.
    ///
    /// # Returns
    ///
    /// - `Result<PeerDeviceInfo, String>` - Remote device identity on success or connection/auth error.
    pub fn connect_remote_peer(
        &self,
        endpoint_url: &str,
        auth_token: &str,
    ) -> Result<PeerDeviceInfo, String> {
        let resolved_token: String = self.resolve_runtime_secret(auth_token);
        let client: PeerBridgeClient =
            PeerBridgeClient::new(endpoint_url.trim().to_string(), resolved_token.clone());
        let resp: AgentRpcResponse = client.call(&AgentRpcRequest::GetDeviceInfo)?;
        match resp {
            AgentRpcResponse::DeviceInfo(info) => {
                let conn: PeerConnectionConfig = PeerConnectionConfig::new(
                    endpoint_url.trim().to_string(),
                    resolved_token,
                    true,
                    Some(info.clone()),
                );
                let _: bool = self
                    .get_peer_endpoint_input()
                    .set_if_changed(endpoint_url.trim().to_string());
                let _: bool = self
                    .get_peer_token_input()
                    .set_if_changed(auth_token.trim().to_string());
                let _: bool = self.get_peer_connection().set(conn);
                let _: bool = self
                    .get_execution_target()
                    .set_if_changed(ExecutionTarget::RemotePeer);
                self.persist_unified_client_config();
                self.push_log(
                    LogLevel::Info,
                    LOG_SRC_PEER,
                    format!(
                        "Connected to peer {} ({})",
                        info.get_display_name(),
                        info.get_platform().display_label()
                    ),
                );
                self.refresh_workspace_tree();
                self.rescan_progressive_rules();
                Ok(info)
            }
            AgentRpcResponse::Error { message, .. } => Err(message),
            _ => Err(MSG_REMOTE_NOT_CONNECTED.to_string()),
        }
    }

    /// Disconnects from the paired remote peer and restores local execution target.
    pub fn disconnect_remote_peer(&self) {
        let mut conn: PeerConnectionConfig = self.get_peer_connection().get_untracked();
        conn.set_connected(false);
        conn.set_remote_device(None);
        let _: bool = self.get_peer_connection().set(conn);
        let _: bool = self
            .get_execution_target()
            .set_if_changed(ExecutionTarget::Local);
        self.push_log(LogLevel::Info, LOG_SRC_PEER, TARGET_LABEL_LOCAL.to_string());
        self.refresh_workspace_tree();
    }

    /// Non-blockingly polls incremental peer synchronization events via a background worker so TCP I/O never stalls the UI thread.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of newly received sync events drained on this call.
    pub fn poll_remote_events(&self) -> usize {
        #[cfg(target_arch = "wasm32")]
        {
            0
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut drained_items: Vec<PeerSyncEvent> = Vec::new();
            let mut in_flight: bool = false;
            {
                let Self {
                    remote_events_poll_rx,
                    ..
                } = self;
                let mut slot: RefMut<'_, Option<Receiver<Vec<PeerSyncEvent>>>> =
                    remote_events_poll_rx.borrow_mut();
                if let Some(rx) = slot.as_ref() {
                    match rx.try_recv() {
                        Ok(items) => {
                            drained_items = items;
                            *slot = None;
                        }
                        Err(TryRecvError::Empty) => {
                            in_flight = true;
                        }
                        Err(TryRecvError::Disconnected) => {
                            *slot = None;
                        }
                    }
                }
            }
            let count: usize = drained_items.len();
            for ev in drained_items.into_iter() {
                let _: bool = self.get_last_peer_event_seq().set_if_changed(ev.get_seq());
                self.push_log(
                    LogLevel::Info,
                    LOG_SRC_PEER,
                    format!("[{}] {}", ev.get_origin_device(), ev.get_summary()),
                );
            }
            let conn: PeerConnectionConfig = self.get_peer_connection().get_untracked();
            if conn.get_connected() && !in_flight {
                let cursor: u64 = self.get_last_peer_event_seq().get_untracked();
                let endpoint: String = conn.get_endpoint_url().clone();
                let token: String = conn.get_auth_token().clone();
                let (tx, rx): (Sender<Vec<PeerSyncEvent>>, Receiver<Vec<PeerSyncEvent>>) =
                    channel();
                {
                    let Self {
                        remote_events_poll_rx,
                        ..
                    } = self;
                    *remote_events_poll_rx.borrow_mut() = Some(rx);
                }
                let _: JoinHandle<()> = spawn(move || {
                    let client: PeerBridgeClient = PeerBridgeClient::new(endpoint, token);
                    let items: Vec<PeerSyncEvent> =
                        match client.call(&AgentRpcRequest::PollEvents { after_seq: cursor }) {
                            Ok(AgentRpcResponse::Events { items }) => items,
                            _ => Vec::new(),
                        };
                    let _: Result<(), SendError<Vec<PeerSyncEvent>>> = tx.send(items);
                });
            }
            count
        }
    }

    /// Executes a user composer input (slash command, `!<cmd>` shell shortcut, or plain prompt with zero built-in prompt injection).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw input string from the chat composer or command palette.
    pub fn submit_user_input(&self, raw: &str) {
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() {
            return;
        }
        let _: bool = self.get_composer_draft().set(String::new());
        if trimmed.starts_with('/') {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            let head: &str = parts.first().copied().unwrap_or("");
            if head.eq_ignore_ascii_case(CMD_SENDMODE_TRIGGER) {
                self.handle_send_mode_command(trimmed, parts.get(1).copied());
                return;
            }
            if head.eq_ignore_ascii_case(CMD_RETRY_TRIGGER) {
                let _: bool = self.retry_failed_turn(parts.get(1).copied());
                return;
            }
            if head.eq_ignore_ascii_case(CMD_WORKSPACE_TRIGGER)
                || head.eq_ignore_ascii_case(CMD_CD_TRIGGER)
            {
                let rest: &str = trimmed.strip_prefix(head).unwrap_or("").trim();
                self.handle_workspace_command(trimmed, rest);
                return;
            }
            if head.eq_ignore_ascii_case(CMD_A2A_TRIGGER) {
                let rest: &str = trimmed.strip_prefix(head).unwrap_or("").trim();
                self.handle_a2a_command(trimmed, rest);
                return;
            }
            if head.eq_ignore_ascii_case(CMD_ATTACH_TRIGGER) {
                let rest: &str = trimmed.strip_prefix(head).unwrap_or("").trim();
                self.handle_attach_command(trimmed, rest);
                return;
            }
            if head.eq_ignore_ascii_case(CMD_EXPORT_TRIGGER) {
                let rest: &str = trimmed.strip_prefix(head).unwrap_or("").trim();
                self.handle_export_command(trimmed, rest);
                return;
            }
            let is_legacy_swarm_rpc: bool = head.eq_ignore_ascii_case(CHAT_MODE_CMD_SWARM)
                && parts.get(1).copied().is_some_and(|sub: &str| {
                    LEGACY_SWARM_RPC_SUBCMDS
                        .iter()
                        .any(|kw: &&str| sub.eq_ignore_ascii_case(kw))
                });
            if !is_legacy_swarm_rpc
                && let Some(mode_cmd) = SwarmBoardEngine::parse_chat_mode_command(trimmed)
            {
                self.handle_chat_mode_command(trimmed, mode_cmd);
                return;
            }
            self.push_chat_turn(
                ChatRole::User,
                CHAT_AUTHOR_USER,
                trimmed.to_string(),
                Vec::new(),
            );
            if self.dispatch_plugin_command(trimmed) {
                return;
            }
            match AgentCommand::parse(trimmed) {
                Ok(cmd) => self.execute_parsed_command(cmd),
                Err(err_msg) => {
                    let block: DynamicUiBlock = DynamicUiBlock::Callout {
                        title: CAT_EXECUTION.to_string(),
                        description: err_msg.clone(),
                        tone: DynamicTone::Warning,
                    };
                    self.push_chat_turn(
                        ChatRole::Assistant,
                        CHAT_AUTHOR_CLIENT,
                        err_msg,
                        vec![block],
                    );
                }
            }
            return;
        }
        self.adopt_legacy_test_llm_slot();
        let active_id: String = self.get_active_thread_id().get_untracked();
        if self.is_thread_running(&active_id) || self.get_composer_streaming().get_untracked() {
            let mode: SendDispatchMode = self
                .get_user_preferences()
                .get_untracked()
                .get_send_dispatch_mode();
            match mode {
                SendDispatchMode::Queue => {
                    let mut queue: Vec<String> = self.get_queued_user_prompts().get_untracked();
                    queue.push(trimmed.to_string());
                    let pending_count: usize = queue.len();
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let Self {
                            active_thread_runs, ..
                        } = self;
                        if let Some(run) = active_thread_runs.borrow_mut().get_mut(&active_id) {
                            let _: &mut ActiveThreadRun = run.set_queued_prompts(queue.clone());
                        }
                    }
                    let _: bool = self.get_queued_user_prompts().set(queue);
                    let _: bool = self.get_status_banner().set_if_changed(format!(
                        "Queued prompt ({pending_count} pending) — dispatches after current turn"
                    ));
                    return;
                }
                SendDispatchMode::Interrupt => {
                    let partial_stream: String = self.get_streaming_msg_content().get_untracked();
                    let partial_reasoning: String =
                        self.get_streaming_reasoning_content().get_untracked();
                    let partial_author: String = self.get_streaming_msg_author().get_untracked();
                    let partial_blocks: Vec<DynamicUiBlock> =
                        self.get_streaming_dynamic_blocks().get_untracked();
                    let mut partial_timeline: Vec<ChatTimelineSegment> =
                        self.get_streaming_timeline().get_untracked();
                    let _: u64 = self.bump_llm_generation_and_cancel_thread(&active_id);
                    self.clear_pending_tool_resume_for_thread(&active_id);
                    let _: bool = self
                        .get_streaming_msg_content()
                        .set_if_changed(String::new());
                    let _: bool = self
                        .get_streaming_reasoning_content()
                        .set_if_changed(String::new());
                    let _: bool = self.get_streaming_call_records().set(Vec::new());
                    let _: bool = self.get_streaming_dynamic_blocks().set(Vec::new());
                    let _: bool = self.get_streaming_timeline().set(Vec::new());
                    let _: bool = self.get_composer_streaming().set_if_changed(false);
                    if !partial_stream.trim().is_empty() || !partial_timeline.is_empty() {
                        let author_label: &str = if partial_author.trim().is_empty() {
                            CHAT_AUTHOR_CLIENT
                        } else {
                            partial_author.as_str()
                        };
                        let interrupted_body: String = if partial_stream.trim().is_empty() {
                            String::new()
                        } else {
                            format!("{partial_stream}{MSG_INTERRUPTED_SUFFIX}")
                        };
                        if !interrupted_body.is_empty() {
                            push_timeline_text_delta(&mut partial_timeline, MSG_INTERRUPTED_SUFFIX);
                        }
                        let partial_msg_id: String = self.append_message_to_thread_returning_id(
                            &active_id,
                            ChatRole::Assistant,
                            author_label,
                            (interrupted_body.clone(), partial_reasoning.clone()),
                            partial_blocks.clone(),
                            None,
                        );
                        self.bind_turn_call_records_to_thread_message(
                            &active_id,
                            &partial_msg_id,
                            &[],
                        );
                        let persisted_blks: Vec<DynamicUiBlock> =
                            self.message_blocks_for_thread(&active_id, &partial_msg_id);
                        let final_tl: Vec<ChatTimelineSegment> = reconcile_final_timeline(
                            partial_timeline,
                            (&interrupted_body, &partial_reasoning),
                            &[],
                            &partial_blocks,
                            &persisted_blks,
                        );
                        if !final_tl.is_empty() {
                            self.set_message_timeline_for_thread(
                                &active_id,
                                &partial_msg_id,
                                final_tl,
                            );
                        }
                    }
                    self.dispatch_user_prompt_now(trimmed);
                    return;
                }
            }
        }
        self.dispatch_user_prompt_now(trimmed);
    }

    /// Handles the `/sendmode [queue|interrupt]` slash command immediately without interfering with active LLM streaming.
    ///
    /// # Arguments
    ///
    /// - `&str` - Full raw trimmed slash command string.
    /// - `Option<&str>` - Optional target mode argument (`queue` or `interrupt`).
    fn handle_send_mode_command(&self, trimmed: &str, mode_arg: Option<&str>) {
        self.push_chat_turn(
            ChatRole::User,
            CHAT_AUTHOR_USER,
            trimmed.to_string(),
            Vec::new(),
        );
        if let Some(arg) = mode_arg {
            if arg.eq_ignore_ascii_case(SENDMODE_WORD_QUEUE) {
                self.set_send_dispatch_mode(SendDispatchMode::Queue);
            } else if arg.eq_ignore_ascii_case(SENDMODE_WORD_INTERRUPT) {
                self.set_send_dispatch_mode(SendDispatchMode::Interrupt);
            } else {
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    SENDMODE_USAGE_ERR.to_string(),
                    Vec::new(),
                );
                return;
            }
        }
        let active: SendDispatchMode = self
            .get_user_preferences()
            .get_untracked()
            .get_send_dispatch_mode();
        let label: &str = match active {
            SendDispatchMode::Queue => SENDMODE_LABEL_QUEUE,
            SendDispatchMode::Interrupt => SENDMODE_LABEL_INTERRUPT,
        };
        let queued_len: usize = self.get_queued_user_prompts().get_untracked().len();
        self.push_chat_turn(
            ChatRole::Assistant,
            CHAT_AUTHOR_CLIENT,
            format!("Active send dispatch mode: **{label}** ({queued_len} queued)."),
            Vec::new(),
        );
    }

    /// Handles `/workspace [path]` and `/cd [path]` slash commands to inspect or switch the active workspace root directory.
    ///
    /// # Arguments
    ///
    /// - `&str` - Full raw trimmed slash command string.
    /// - `&str` - Optional destination directory path argument.
    fn handle_workspace_command(&self, trimmed: &str, path_arg: &str) {
        self.push_chat_turn(
            ChatRole::User,
            CHAT_AUTHOR_USER,
            trimmed.to_string(),
            Vec::new(),
        );
        if path_arg.is_empty() {
            let current: String = self.get_workspace_path().get_untracked();
            let recent: Vec<String> = self.get_recent_workspaces().get_untracked();
            let recent_list: String = recent
                .iter()
                .map(|p: &String| format!("- `{p}`"))
                .collect::<Vec<String>>()
                .join("\n");
            let reply: String = if recent_list.is_empty() {
                format!(
                    "Active workspace: `{current}` (use `/workspace <path>` or `/cd <path>` to switch)."
                )
            } else {
                format!(
                    "Active workspace: `{current}`\n\nRecent workspaces:\n{recent_list}\n\nRun `/workspace <path>` or `/cd ..` to switch."
                )
            };
            self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, reply, Vec::new());
            return;
        }
        let reply: String = match self.switch_workspace_root(path_arg) {
            Ok(next_root) => format!("Switched active workspace to `{next_root}`."),
            Err(err_msg) => format!("Workspace switch failed: {err_msg}"),
        };
        self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, reply, Vec::new());
    }

    /// Appends a non-slash user prompt to the active chat thread and immediately dispatches an LLM agent turn.
    ///
    /// # Arguments
    ///
    /// - `&str` - Trimmed non-empty user prompt text.
    fn dispatch_user_prompt_now(&self, trimmed: &str) {
        self.push_chat_turn(
            ChatRole::User,
            CHAT_AUTHOR_USER,
            trimmed.to_string(),
            Vec::new(),
        );
        self.execute_parsed_command(AgentCommand::Prompt(trimmed.to_string()));
    }

    /// Appends a queued follow-up user prompt to `thread_id` (foreground or background) and dispatches an LLM turn carrying any remaining queued prompts.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    /// - `&str` - Trimmed user prompt popped from `thread_id`'s FIFO queue.
    /// - `Vec<String>` - Remaining follow-up prompts to attach to the new thread run.
    fn dispatch_user_prompt_for_thread(
        &self,
        thread_id: &str,
        trimmed: &str,
        carry_queued_prompts: Vec<String>,
    ) {
        let _: String = self.append_message_to_thread_returning_id(
            thread_id,
            ChatRole::User,
            CHAT_AUTHOR_USER,
            (trimmed.to_string(), String::new()),
            Vec::new(),
            None,
        );
        let store: ModelConfigStore = self.get_model_store().get_untracked();
        if !self.thread_execution_target(thread_id).is_remote() && store.active_profile().is_none()
        {
            let action: DynamicUiBlock = DynamicUiBlock::ActionPanel {
                title: MSG_NO_MODEL_TITLE.to_string(),
                subtitle: MSG_NO_MODEL_DESC.to_string(),
                actions: vec![DynamicActionItem::new(
                    BTN_CONFIGURE_MODEL_NOW.to_string(),
                    CMD_MODELS.to_string(),
                    DynamicButtonVariant::Primary,
                )],
            };
            let _: String = self.append_message_to_thread_returning_id(
                thread_id,
                ChatRole::Assistant,
                CHAT_AUTHOR_CLIENT,
                (MSG_NO_MODEL_DESC.to_string(), String::new()),
                vec![action],
                None,
            );
            return;
        }
        self.clear_pending_tool_resume_for_thread(thread_id);
        self.spawn_llm_turn_for_thread(thread_id, trimmed, carry_queued_prompts);
    }

    /// Executes a parsed [`AgentCommand`] and emits native `euv-ui` dynamic UI cards summarizing results.
    ///
    /// # Arguments
    ///
    /// - `AgentCommand` - Parsed command variant.
    fn execute_parsed_command(&self, command: AgentCommand) {
        match command {
            AgentCommand::Yolo(explicit) => {
                self.toggle_yolo(explicit);
                let mode: PermissionMode = self.get_permission_policy().get_untracked().get_mode();
                let block: DynamicUiBlock = DynamicUiBlock::Callout {
                    title: mode.display_label().to_string(),
                    description: format!(
                        "Harness flags ({}): {}",
                        self.get_active_harness().get_untracked().display_label(),
                        mode.to_cli_flags(self.get_active_harness().get_untracked())
                            .join(" ")
                    ),
                    tone: if mode.is_yolo() {
                        DynamicTone::Warning
                    } else {
                        DynamicTone::Success
                    },
                };
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!(
                        "Switched permission posture to **{}**.",
                        mode.display_label()
                    ),
                    vec![block],
                );
            }
            AgentCommand::Permissions(maybe_mode) => {
                if let Some(mode) = maybe_mode {
                    self.set_permission_mode(mode);
                }
                let active: PermissionMode =
                    self.get_permission_policy().get_untracked().get_mode();
                let block: DynamicUiBlock = DynamicUiBlock::ActionPanel {
                    title: METRIC_LABEL_PERMISSION.to_string(),
                    subtitle: format!("Active: {}", active.display_label()),
                    actions: vec![
                        DynamicActionItem::new(
                            PERM_LABEL_YOLO.to_string(),
                            format!("{CMD_YOLO} {BOOL_WORD_ON}"),
                            DynamicButtonVariant::Primary,
                        ),
                        DynamicActionItem::new(
                            PERM_LABEL_AUTO_SAFE.to_string(),
                            format!("{CMD_PERMISSIONS} {PERM_KEY_AUTO}"),
                            DynamicButtonVariant::Outline,
                        ),
                        DynamicActionItem::new(
                            PERM_LABEL_PLAN_READ_ONLY.to_string(),
                            CMD_PLAN.to_string(),
                            DynamicButtonVariant::Outline,
                        ),
                    ],
                };
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!("Active permission mode: **{}**.", active.display_label()),
                    vec![block],
                );
            }
            AgentCommand::Plan => {
                self.set_permission_mode(PermissionMode::PlanReadOnly);
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!("Switched to **{}**.", PERM_LABEL_PLAN_READ_ONLY),
                    Vec::new(),
                );
            }
            AgentCommand::Model(maybe_model) => {
                if let Some(model_arg) = maybe_model
                    && !self.select_model_profile(&model_arg)
                {
                    let mut store: ModelConfigStore = self.get_model_store().get_untracked();
                    let active_id: String = store.get_active_profile_id().clone();
                    if let Some(active) =
                        store
                            .get_mut_profiles()
                            .iter_mut()
                            .find(|p: &&mut ModelProviderProfile| {
                                p.get_id().as_str() == active_id.as_str()
                            })
                    {
                        active.set_model_id(model_arg.clone());
                        let _: bool = self.get_model_form_model_id().set_if_changed(model_arg);
                        self.commit_model_store(store);
                    } else {
                        let _: bool = self.get_active_model().set_if_changed(model_arg);
                    }
                }
                let active: String = self.get_active_model().get_untracked();
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!("Active model: `{active}` (run `/models` to manage custom providers)."),
                    Vec::new(),
                );
            }
            AgentCommand::ConfigureModel {
                base_url,
                model_id,
                api_key,
                wire_api,
            } => {
                let mut store: ModelConfigStore = self.get_model_store().get_untracked();
                let slug: String = model_id
                    .chars()
                    .map(|ch: char| {
                        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                            ch.to_ascii_lowercase()
                        } else {
                            '-'
                        }
                    })
                    .collect();
                let profile_id: String = if slug.trim_matches('-').is_empty() {
                    format!("model-{}", store.get_profiles().len() + 1)
                } else {
                    slug.trim_matches('-').to_string()
                };
                let profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
                    profile_id.clone(),
                    model_id.clone(),
                    wire_api,
                    base_url.clone(),
                    api_key,
                    model_id.clone(),
                );
                let reply: String = match store.upsert_profile(profile.clone(), true) {
                    Ok(()) => {
                        self.commit_model_store(store);
                        self.load_profile_into_form(&profile);
                        format!(
                            "Configured & activated model `{model_id}` at `{base_url}` ({}).",
                            wire_api.display_label()
                        )
                    }
                    Err(err_msg) => format!("Invalid model configuration: {err_msg}"),
                };
                self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, reply, Vec::new());
            }
            AgentCommand::Models => {
                self.open_models_settings();
            }
            AgentCommand::Effort(maybe_effort) => {
                let (next_effort, effort_idx): (ReasoningEffort, usize) = match maybe_effort
                    .as_deref()
                    .map(|s: &str| s.trim().to_ascii_lowercase())
                {
                    Some(ref w) if w == EFFORT_WORD_LOW => (ReasoningEffort::Low, 1),
                    Some(ref w) if w == EFFORT_WORD_MEDIUM => (ReasoningEffort::Medium, 2),
                    Some(ref w) if w == EFFORT_WORD_HIGH => (ReasoningEffort::High, 3),
                    Some(ref w) if w == EFFORT_WORD_DEFAULT => (ReasoningEffort::Default, 0),
                    _ => {
                        let cur_idx: usize = self.get_model_form_effort_idx().get_untracked();
                        let cur_label: &str = match cur_idx {
                            1 => EFFORT_WORD_LOW,
                            2 => EFFORT_WORD_MEDIUM,
                            3 => EFFORT_WORD_HIGH,
                            _ => EFFORT_WORD_DEFAULT,
                        };
                        self.push_chat_turn(
                                ChatRole::Assistant,
                                CHAT_AUTHOR_CLIENT,
                                format!("Active reasoning effort: `{cur_label}` (use `/effort default|low|medium|high`)."),
                                Vec::new(),
                            );
                        return;
                    }
                };
                let _: bool = self.get_model_form_effort_idx().set_if_changed(effort_idx);
                let mut store: ModelConfigStore = self.get_model_store().get_untracked();
                let active_id: String = store.get_active_profile_id().clone();
                if let Some(active) = store
                    .get_mut_profiles()
                    .iter_mut()
                    .find(|p: &&mut ModelProviderProfile| p.get_id().as_str() == active_id.as_str())
                {
                    let _: &mut ModelProviderProfile = active.set_reasoning_effort(next_effort);
                    self.commit_model_store(store);
                }
                let eff_label: &str = match effort_idx {
                    1 => EFFORT_WORD_LOW,
                    2 => EFFORT_WORD_MEDIUM,
                    3 => EFFORT_WORD_HIGH,
                    _ => EFFORT_WORD_DEFAULT,
                };
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!("Reasoning effort updated to `{eff_label}` and persisted."),
                    Vec::new(),
                );
            }
            AgentCommand::Harness(maybe_harness) => {
                if let Some(harness) = maybe_harness {
                    let _: bool = self.get_active_harness().set_if_changed(harness);
                }
                let cur: AgentHarnessKind = self.get_active_harness().get_untracked();
                let mode: PermissionMode = self.get_permission_policy().get_untracked().get_mode();
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!(
                        "Active CLI harness: **{}** (`{}`)",
                        cur.display_label(),
                        mode.to_cli_flags(cur).join(" ")
                    ),
                    Vec::new(),
                );
            }
            AgentCommand::Compact(maybe_arg) => {
                self.handle_compact_command(maybe_arg.as_deref());
            }
            AgentCommand::Charter(maybe_arg) => {
                self.handle_charter_command(maybe_arg.as_deref());
            }
            AgentCommand::Clear => {
                let active_id: String = self.get_active_thread_id().get_untracked();
                let _: u64 = self.bump_llm_generation_and_cancel_thread(&active_id);
                self.clear_queued_user_prompts();
                self.clear_pending_tool_resume_for_thread(&active_id);
                self.set_thread_run_state(&active_id, ThreadSidebarRuntime::default());
                let _: bool = self.get_composer_streaming().set_if_changed(false);
                let _: bool = self.get_chat_messages().set(Vec::new());
                let _: bool = self.get_dynamic_blocks().set(Vec::new());
                let _: bool = self.get_message_blocks().set(BTreeMap::new());
                let _: bool = self.get_message_reasonings().set(BTreeMap::new());
                let _: bool = self.get_message_timelines().set(BTreeMap::new());
                let _: bool = self.get_thread_call_records().set(Vec::new());
                let _: bool = self.get_expanded_call_ids().set(BTreeSet::new());
                let _: bool = self.get_expanded_call_group_ids().set(BTreeSet::new());
                let _: bool = self.get_selected_topology_node_id().set_if_changed(None);
                let _: bool = self.get_task_charter().set(TaskCharter::default());
                let _: bool = self
                    .get_coordination_metrics()
                    .set(CoordinationMetrics::default());
                if !self.has_any_running_thread() {
                    self.coordination_blackboard().clear();
                    self.refresh_blackboard_snapshot();
                }
                let _: bool = self
                    .get_streaming_msg_content()
                    .set_if_changed(String::new());
                let _: bool = self
                    .get_streaming_reasoning_content()
                    .set_if_changed(String::new());
                let _: bool = self.get_streaming_call_records().set(Vec::new());
                let _: bool = self.get_streaming_dynamic_blocks().set(Vec::new());
                let _: bool = self.get_streaming_timeline().set(Vec::new());
                self.sync_active_thread_snapshot();
            }
            AgentCommand::Status => {
                let block: DynamicUiBlock = self.build_status_metric_grid();
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    STATUS_READY.to_string(),
                    vec![block],
                );
            }
            AgentCommand::Diff(maybe_path) => {
                if let Some(path) = maybe_path {
                    self.open_file_preview(&path);
                }
                self.refresh_active_file_git_diff();
                if let Some(diff) = self.get_latest_diff().get_untracked() {
                    let block: DynamicUiBlock = DynamicUiBlock::DiffPreview {
                        title: format!("{DYN_TITLE_FILE_DIFF}: {}", diff.get_rel_path()),
                        old_title: DIFF_HEADER_BEFORE.to_string(),
                        new_title: DIFF_HEADER_AFTER.to_string(),
                        old_text: diff.get_old_text().clone(),
                        new_text: diff.get_new_text().clone(),
                        side_by_side: false,
                    };
                    self.push_chat_turn(
                        ChatRole::Assistant,
                        CHAT_AUTHOR_CLIENT,
                        format!(
                            "Diff ready for `{}` (+{} / -{}).",
                            diff.get_rel_path(),
                            diff.get_added_lines(),
                            diff.get_removed_lines()
                        ),
                        vec![block],
                    );
                }
            }
            AgentCommand::CloneRepo { url, target_dir } => {
                self.clone_repository(&url, target_dir);
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!("Dispatched repository clone for `{url}`."),
                    Vec::new(),
                );
            }
            AgentCommand::ListDir(_) => {
                self.refresh_workspace_tree();
                let tree: FileTreeNode = self.get_workspace_tree().get_untracked();
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!(
                        "Workspace `{}` has {} top-level entries.",
                        tree.get_name(),
                        tree.get_children().len()
                    ),
                    Vec::new(),
                );
            }
            AgentCommand::ReadFile(path) => {
                self.open_file_preview(&path);
                if let Some(preview) = self.get_file_preview().get_untracked() {
                    let block: DynamicUiBlock = DynamicUiBlock::CodePreview {
                        title: DYN_TITLE_CODE_PREVIEW.to_string(),
                        filename: preview.get_rel_path().clone(),
                        language: preview.get_language().clone(),
                        code: preview.get_content().clone(),
                        highlight_lines: Vec::new(),
                    };
                    self.push_chat_turn(
                        ChatRole::Assistant,
                        CHAT_AUTHOR_CLIENT,
                        format!("Opened `{}`.", preview.get_rel_path()),
                        vec![block],
                    );
                }
            }
            AgentCommand::EditFile { path, content } => {
                self.write_file_content(&path, content);
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!("Submitted edit for `{path}`."),
                    Vec::new(),
                );
            }
            AgentCommand::ExecShell(cmd) => {
                self.run_command(&cmd);
            }
            AgentCommand::Git(args) => {
                self.run_command(&format!("{GIT_BIN} {args}"));
            }
            AgentCommand::Search(query) => {
                let root: PathBuf = self.get_engine().workspace_root();
                let hits: Vec<String> =
                    WorkspaceTools::search_text(&root, &query, 40).unwrap_or_default();
                let summary: String = if hits.is_empty() {
                    format!("No matches found for `{query}`.")
                } else {
                    format!(
                        "Found {} match(es) for `{query}`:\n{}",
                        hits.len(),
                        hits.join("\n")
                    )
                };
                self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, summary, Vec::new());
            }
            AgentCommand::Rules | AgentCommand::Skills => {
                self.rescan_progressive_rules();
                let prog: ProgressiveContextState = self.get_progressive_state().get_untracked();
                let block: DynamicUiBlock = DynamicUiBlock::KeyValues {
                    title: DYN_TITLE_PROGRESSIVE.to_string(),
                    items: vec![
                        DynamicKeyValue::new(
                            METRIC_LABEL_BUILTINS.to_string(),
                            METRIC_VALUE_ZERO_BUILTINS.to_string(),
                        ),
                        DynamicKeyValue::new(
                            METRIC_LABEL_RULES.to_string(),
                            format!(
                                "{} discovered / {} loaded",
                                prog.get_discovered().len(),
                                prog.get_active_skills().len()
                            ),
                        ),
                    ],
                };
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!(
                        "Progressive index: **{}** external entries discovered, **{}** loaded (Tier 0 = {} tok, Tier 1/2 = {} tok).",
                        prog.get_discovered().len(),
                        prog.get_active_skills().len(),
                        prog.get_total_tier0_tokens(),
                        prog.get_total_loaded_tokens()
                    ),
                    vec![block],
                );
            }
            AgentCommand::LoadSkill(id) => {
                self.load_progressive_skill(&id);
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!("Loaded Tier 1 progressive skill `{id}`."),
                    Vec::new(),
                );
            }
            AgentCommand::UnloadSkill(id) => {
                self.unload_progressive_skill(&id);
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!("Unloaded skill `{id}` back to Tier 0 metadata."),
                    Vec::new(),
                );
            }
            AgentCommand::ReloadRules => {
                self.rescan_progressive_rules();
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    MSG_RELOAD_DONE.to_string(),
                    Vec::new(),
                );
            }
            AgentCommand::Swarm(swarm_cmd) => {
                self.dispatch_swarm_command(swarm_cmd, SWARM_COORDINATOR_NAME);
                let session: SwarmSession = self.get_swarm_session().get_untracked();
                let working: usize = session
                    .get_members()
                    .iter()
                    .filter(|m: &&SwarmMember| m.get_state() == SwarmMemberState::Working)
                    .count();
                let waiting: usize = session
                    .get_members()
                    .iter()
                    .filter(|m: &&SwarmMember| m.get_state() == SwarmMemberState::Waiting)
                    .count();
                let killed: usize = session
                    .get_members()
                    .iter()
                    .filter(|m: &&SwarmMember| m.get_state() == SwarmMemberState::Killed)
                    .count();
                let block: DynamicUiBlock = DynamicUiBlock::SwarmSummary {
                    title: if session.get_title().is_empty() {
                        DYN_TITLE_SWARM.to_string()
                    } else {
                        session.get_title().clone()
                    },
                    goal: session.get_goal().clone(),
                    active_workers: working,
                    waiting_workers: waiting,
                    completed_tasks: killed,
                };
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!(
                        "Swarm updated: {} member(s), {} board post(s).",
                        session.get_members().len(),
                        session.get_board().len()
                    ),
                    vec![block],
                );
            }
            AgentCommand::ConnectPeer { endpoint, token } => {
                let effective_token: String =
                    token.unwrap_or_else(|| self.get_peer_token_input().get_untracked());
                let reply: String = match self.connect_remote_peer(&endpoint, &effective_token) {
                    Ok(info) => format!(
                        "Connected to **{}** ({}) at `{endpoint}`.",
                        info.get_display_name(),
                        info.get_platform().display_label()
                    ),
                    Err(err_msg) => format!("Peer connection failed: {err_msg}"),
                };
                self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, reply, Vec::new());
            }
            AgentCommand::DisconnectPeer => {
                self.disconnect_remote_peer();
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    MSG_PEER_DISCONNECTED.to_string(),
                    Vec::new(),
                );
            }
            AgentCommand::HostPeer { bind_addr, token } => {
                let addr: String =
                    bind_addr.unwrap_or_else(|| self.get_host_bind_input().get_untracked());
                let tok: String =
                    token.unwrap_or_else(|| self.get_peer_token_input().get_untracked());
                let reply: String = match self.start_local_peer_host(&addr, tok) {
                    Ok(url) => format!("Peer bridge host active at `{url}`."),
                    Err(err_msg) => format!("Failed to start peer bridge: {err_msg}"),
                };
                self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, reply, Vec::new());
            }
            AgentCommand::Peers => {
                let synced: usize = self.poll_remote_events();
                let host_url: String = self.get_host_bridge_url().get_untracked();
                let conn: PeerConnectionConfig = self.get_peer_connection().get_untracked();
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!(
                        "Local bridge: `{host_url}` · Remote peer connected: `{}` · Synced {synced} event(s).",
                        conn.get_connected()
                    ),
                    Vec::new(),
                );
            }
            AgentCommand::Mcp => {
                self.rescan_progressive_rules();
                let prog: ProgressiveContextState = self.get_progressive_state().get_untracked();
                let rows: Vec<Vec<String>> = prog
                    .get_mcp_servers()
                    .iter()
                    .map(|srv: &DiscoveredMcpServer| {
                        let scope_label: &str = match srv.get_scope() {
                            RuleScope::GlobalUser => "user",
                            _ => "workspace",
                        };
                        let cmd_full: String = if srv.get_args().is_empty() {
                            srv.get_command_or_url().clone()
                        } else {
                            format!("{} {}", srv.get_command_or_url(), srv.get_args().join(" "))
                        };
                        vec![
                            srv.get_name().clone(),
                            srv.get_transport().clone(),
                            scope_label.to_string(),
                            cmd_full,
                        ]
                    })
                    .collect();
                let count: usize = rows.len();
                let block: DynamicUiBlock = DynamicUiBlock::DataTable {
                    title: DYN_TITLE_MCP.to_string(),
                    columns: vec![
                        "Server".to_string(),
                        "Transport".to_string(),
                        "Scope".to_string(),
                        "Target".to_string(),
                    ],
                    rows,
                };
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!("Discovered **{count}** local MCP server(s) (read-only)."),
                    vec![block],
                );
            }
            AgentCommand::Settings => {
                self.open_settings_tab(0);
            }
            AgentCommand::Theme(maybe_mode) => {
                let sys_dark: bool =
                    Context::has() && Context::current().get_system_prefers_dark().get_untracked();
                let next_pref: ThemeModePreference = match maybe_mode.as_deref() {
                    Some(raw) if raw.eq_ignore_ascii_case(THEME_MODE_SYSTEM) => {
                        ThemeModePreference::System
                    }
                    Some(raw) if raw.eq_ignore_ascii_case(THEME_WORD_LIGHT) => {
                        ThemeModePreference::Light
                    }
                    Some(raw) if raw.eq_ignore_ascii_case(THEME_WORD_DARK) => {
                        ThemeModePreference::Dark
                    }
                    _ => match self.get_theme().get_mode().get_untracked() {
                        ThemeMode::Light => ThemeModePreference::Dark,
                        ThemeMode::Dark => ThemeModePreference::Light,
                    },
                };
                self.set_theme_mode_preference(next_pref, sys_dark);
                let next_mode: ThemeMode = self.get_theme().get_mode().get_untracked();
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!("Switched UI theme to **{next_mode:?}** ({next_pref:?}, persisted)."),
                    Vec::new(),
                );
            }
            AgentCommand::Help => {
                let catalog: Vec<CommandCatalogItem> = AgentCommand::default_catalog();
                let rows: Vec<Vec<String>> = catalog
                    .into_iter()
                    .map(|item: CommandCatalogItem| {
                        vec![
                            item.get_trigger().clone(),
                            item.get_usage().clone(),
                            item.get_category().clone(),
                            item.get_mainstream_equivalents().join(", "),
                        ]
                    })
                    .collect();
                let block: DynamicUiBlock = DynamicUiBlock::DataTable {
                    title: DYN_TITLE_HELP.to_string(),
                    columns: vec![
                        COL_COMMAND.to_string(),
                        COL_USAGE.to_string(),
                        COL_CATEGORY.to_string(),
                        COL_MAINSTREAM.to_string(),
                    ],
                    rows,
                };
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    DYN_TITLE_HELP.to_string(),
                    vec![block],
                );
            }
            AgentCommand::Prompt(prompt_text) => {
                let mut charter: TaskCharter = self.get_task_charter().get_untracked();
                if charter.init_goal_if_empty(&prompt_text) {
                    let _: bool = self.get_task_charter().set(charter);
                    self.sync_active_thread_snapshot();
                }
                let active_id: String = self.get_active_thread_id().get_untracked();
                let store: ModelConfigStore = self.get_model_store().get_untracked();
                if !self.thread_execution_target(&active_id).is_remote()
                    && store.active_profile().is_none()
                {
                    let action: DynamicUiBlock = DynamicUiBlock::ActionPanel {
                        title: MSG_NO_MODEL_TITLE.to_string(),
                        subtitle: MSG_NO_MODEL_DESC.to_string(),
                        actions: vec![DynamicActionItem::new(
                            BTN_CONFIGURE_MODEL_NOW.to_string(),
                            CMD_MODELS.to_string(),
                            DynamicButtonVariant::Primary,
                        )],
                    };
                    self.push_chat_turn(
                        ChatRole::Assistant,
                        CHAT_AUTHOR_CLIENT,
                        MSG_NO_MODEL_DESC.to_string(),
                        vec![action],
                    );
                    return;
                }
                self.clear_pending_tool_resume_for_thread(&active_id);
                self.spawn_llm_turn_for_thread(&active_id, &prompt_text, Vec::new());
            }
        }
    }

    /// Dispatches an asynchronous LLM agent turn for `thread_id` using its clean alternating chat history.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    /// - `&str` - Fallback user instruction appended when history is empty or ends with an assistant turn.
    /// - `Vec<String>` - Remaining FIFO follow-up user prompts to attach to the spawned thread run.
    fn spawn_llm_turn_for_thread(
        &self,
        thread_id: &str,
        fallback_prompt: &str,
        carry_queued_prompts: Vec<String>,
    ) {
        let active_id: String = self.get_active_thread_id().get_untracked();
        let messages: Vec<ChatMessageData> = if thread_id == active_id.as_str() {
            let _: bool = self.maybe_auto_compact_context();
            self.get_chat_messages().get_untracked()
        } else {
            self.get_threads()
                .get_untracked()
                .iter()
                .find(|t: &&AgentConversationThread| t.get_id().as_str() == thread_id)
                .map(|t: &AgentConversationThread| t.get_messages().clone())
                .unwrap_or_default()
        };
        let mut llm_history: Vec<LlmChatMessage> =
            build_llm_history_from_messages(&messages, fallback_prompt);
        if thread_id == active_id.as_str() {
            let mut staged_attachments: Vec<LlmMediaAttachment> = self.take_pending_attachments();
            let auto_vision: Vec<LlmMediaAttachment> =
                self.collect_active_live_vision_attachments(&staged_attachments);
            staged_attachments.extend(auto_vision);
            if let Some(last_user) = llm_history
                .iter_mut()
                .rev()
                .find(|msg: &&mut LlmChatMessage| msg.get_role() == LlmMessageRole::User)
            {
                if !staged_attachments.is_empty() {
                    let _: &mut LlmChatMessage = last_user.set_attachments(staged_attachments);
                }
                for (active, hint) in [
                    (
                        self.get_screen_share_active().get_untracked(),
                        LIVE_SCREEN_SHARE_USER_HINT,
                    ),
                    (
                        self.get_camera_active().get_untracked(),
                        LIVE_CAMERA_USER_HINT,
                    ),
                ] {
                    if active && !last_user.get_content().contains(hint) {
                        let updated: String = if last_user.get_content().trim().is_empty() {
                            hint.to_string()
                        } else {
                            format!("{}\n\n{hint}", last_user.get_content())
                        };
                        let _: &mut LlmChatMessage = last_user.set_content(updated);
                    }
                }
            }
        }
        self.spawn_llm_turn_for_thread_with_exact_history(
            thread_id,
            llm_history,
            carry_queued_prompts,
        );
    }

    /// Dispatches an asynchronous LLM agent turn for `thread_id` with an exact protocol-level message sequence without cancelling any OTHER running threads.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    /// - `Vec<LlmChatMessage>` - Exact protocol-level conversation messages to send to the active model provider.
    /// - `Vec<String>` - Remaining FIFO queued follow-up prompts owned by `thread_id`.
    fn spawn_llm_turn_for_thread_with_exact_history(
        &self,
        thread_id: &str,
        llm_history: Vec<LlmChatMessage>,
        carry_queued_prompts: Vec<String>,
    ) {
        if let ThreadExecutionTarget::RemotePc { pc_id, pc_name } =
            self.thread_execution_target(thread_id)
        {
            self.spawn_remote_pc_llm_turn(
                thread_id,
                &pc_id,
                &pc_name,
                llm_history,
                carry_queued_prompts,
            );
            return;
        }
        let store: ModelConfigStore = self.get_model_store().get_untracked();
        let Some(mut profile) = store.active_profile().cloned() else {
            return;
        };
        let prompt_preview: String = llm_history
            .iter()
            .rev()
            .find(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::User)
            .map(|m: &LlmChatMessage| m.get_content().clone())
            .unwrap_or_default();
        self.checkpoint_in_flight_task(thread_id, thread_id, &prompt_preview, "", 0);
        let resolved_key: String = self.resolve_runtime_secret(profile.get_api_key());
        profile.set_api_key(resolved_key);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let next_gen: u64 = self.bump_llm_generation_and_cancel_thread(thread_id);
            let (tx, rx): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
            let (cc_tx, cc_rx): (
                Sender<PendingClientControlRequest>,
                Receiver<PendingClientControlRequest>,
            ) = channel();
            let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
            let cc_cancel: Arc<AtomicBool> = Arc::clone(&cancel_flag);
            let cc_handler: ClientControlHandler = Arc::new(
                move |action: ClientControlAction| -> Result<Value, String> {
                    if cc_cancel.load(Ordering::Acquire) {
                        return Err(ERR_CLIENT_CONTROL_CLOSED.to_string());
                    }
                    let (resp_tx, resp_rx): ClientControlResponseChannel = channel();
                    cc_tx.send((action, resp_tx)).map_err(
                        |_: SendError<PendingClientControlRequest>| {
                            ERR_CLIENT_CONTROL_CLOSED.to_string()
                        },
                    )?;
                    resp_rx
                        .recv_timeout(Duration::from_secs(CLIENT_CONTROL_TIMEOUT_SECS))
                        .map_err(|_: RecvTimeoutError| ERR_CLIENT_CONTROL_TIMEOUT.to_string())?
                },
            );
            let active_id: String = self.get_active_thread_id().get_untracked();
            let is_foreground: bool = thread_id == active_id.as_str();
            let model_label: String = profile.get_model_id().clone();
            let provider_name: String = profile.get_name().clone();
            let voice_call_live: bool = self.has_voice_call_for_thread(thread_id);
            let new_run: ActiveThreadRun = ActiveThreadRun {
                generation: next_gen,
                rx,
                cancel_flag: Arc::clone(&cancel_flag),
                started_at: Instant::now(),
                streaming_author: model_label.clone(),
                streaming_text: String::new(),
                streaming_reasoning: String::new(),
                live_call_records: Vec::new(),
                streaming_dynamic_blocks: Vec::new(),
                live_timeline: Vec::new(),
                client_control_rx: Some(cc_rx),
                queued_prompts: carry_queued_prompts.clone(),
                active_tool_hint: THREAD_RUN_HINT_STARTING.to_string(),
                provider_name: provider_name.clone(),
                model_id: model_label.clone(),
                voice_call_bound: voice_call_live,
            };
            {
                let Self {
                    active_thread_runs, ..
                } = self;
                let _: Option<ActiveThreadRun> = active_thread_runs
                    .borrow_mut()
                    .insert(thread_id.to_string(), new_run);
            }
            self.set_thread_run_state(
                thread_id,
                ThreadSidebarRuntime::new(
                    ThreadRunStatus::Running,
                    0,
                    0,
                    THREAD_RUN_HINT_STARTING.to_string(),
                ),
            );
            if is_foreground {
                let _: bool = self
                    .get_streaming_msg_author()
                    .set_if_changed(model_label.clone());
                let _: bool = self
                    .get_streaming_msg_content()
                    .set_if_changed(String::new());
                let _: bool = self
                    .get_streaming_reasoning_content()
                    .set_if_changed(String::new());
                let _: bool = self.get_streaming_call_records().set(Vec::new());
                let _: bool = self.get_streaming_dynamic_blocks().set(Vec::new());
                let _: bool = self.get_streaming_timeline().set(Vec::new());
                let _: bool = self.get_queued_user_prompts().set(carry_queued_prompts);
                let _: bool = self.get_composer_streaming().set_if_changed(true);
                self.refresh_composer_telemetry();
            }
            let bg_engine: AgentRuntimeEngine = self.get_engine().clone();
            let Self {
                plugin_registry, ..
            } = self;
            let bg_registry: SharedPluginRegistry = Arc::clone(plugin_registry);
            let active_plugin_tools: Vec<PluginToolSpec> = self
                .read_plugin_registry()
                .active_tools()
                .into_iter()
                .map(|(_, spec): (String, PluginToolSpec)| spec)
                .collect();
            let prefs_snap: UserPreferences = self.get_user_preferences().get_untracked();
            let persona_trimmed: String = prefs_snap.get_custom_system_persona().trim().to_string();
            if voice_call_live && let Some(ctrl) = self.voice_call_controller_for_thread(thread_id)
            {
                ctrl.mark_llm_request_sent();
            }
            let custom_persona: Option<String> = match (persona_trimmed.is_empty(), voice_call_live)
            {
                (true, false) => None,
                (true, true) => Some(VOICE_CALL_FAST_SYSTEM_DIRECTIVE.to_string()),
                (false, false) => Some(persona_trimmed),
                (false, true) => Some(format!(
                    "{persona_trimmed}\n\n{VOICE_CALL_FAST_SYSTEM_DIRECTIVE}"
                )),
            };
            self.push_log(
                LogLevel::Info,
                LOG_SRC_MODEL,
                format!(
                    "[{thread_id}] Dispatching streaming agent turn to {provider_name} ({model_label} · {})",
                    profile.get_wire_api().display_label()
                ),
            );
            let bg_blackboard: CoordinationBlackboard = self.coordination_blackboard();
            let mut bg_charter: TaskCharter = if is_foreground {
                self.get_task_charter().get_untracked()
            } else {
                self.get_threads()
                    .get_untracked()
                    .iter()
                    .find(|t: &&AgentConversationThread| t.get_id().as_str() == thread_id)
                    .map(|t: &AgentConversationThread| t.get_task_charter().clone())
                    .unwrap_or_default()
            };
            let active_perm_mode: PermissionMode =
                self.get_permission_policy().get_untracked().get_mode();
            let bg_role: AgentCoordinationRole = AgentCoordinationRole::from_role_and_permission(
                DEFAULT_MAIN_AGENT_ROLE,
                active_perm_mode,
            );
            let bg_occupancy: u8 = self.context_occupancy_pct();
            let bg_threshold: u8 = prefs_snap.sanitized().get_auto_compact_threshold_pct();
            let _: JoinHandle<()> = spawn(move || {
                let tx_stream: Sender<LlmStreamEvent> = tx.clone();
                let res: LlmTurnOutcome = run_guarded_llm_worker(move || {
                    ProviderStepResponse::run_agent_turn_streaming_coordinated(
                        &bg_engine,
                        &profile,
                        &llm_history,
                        (
                            &active_plugin_tools,
                            custom_persona.as_deref(),
                            Some(&cc_handler),
                        ),
                        (
                            &mut bg_charter,
                            &bg_blackboard,
                            bg_role,
                            bg_occupancy,
                            bg_threshold,
                        ),
                        (
                            &cancel_flag,
                            move |ev: LlmStreamEvent| {
                                let _: Result<(), SendError<LlmStreamEvent>> = tx_stream.send(ev);
                                Context::notify_frame_needed();
                            },
                            move |req: &PluginToolCallRequest| -> Option<PluginToolCallResult> {
                                let mut guard: RwLockWriteGuard<'_, PluginRegistry> =
                                    bg_registry.blocking_write();
                                guard.dispatch_tool_call(req)
                            },
                        ),
                    )
                });
                let _: Result<(), SendError<LlmStreamEvent>> =
                    tx.send(LlmStreamEvent::Completed(res));
                Context::notify_frame_needed();
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            let next_gen: u64 = self.bump_llm_generation_and_cancel_thread(thread_id);
            let Ok(abort_ctrl) = AbortController::new() else {
                let _: String = self.append_message_to_thread_returning_id(
                    thread_id,
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    (ERR_WEB_NO_WINDOW.to_string(), String::new()),
                    Vec::new(),
                    None,
                );
                return;
            };
            let cancel_flag: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let active_id: String = self.get_active_thread_id().get_untracked();
            let is_foreground: bool = thread_id == active_id.as_str();
            let model_label: String = profile.get_model_id().clone();
            let provider_name: String = profile.get_name().clone();
            let voice_call_live: bool = self.has_voice_call_for_thread(thread_id);
            let new_run: WebActiveThreadRun = WebActiveThreadRun {
                generation: next_gen,
                abort_controller: abort_ctrl.clone(),
                cancel_flag: Rc::clone(&cancel_flag),
                started_at_ms: current_epoch_ms(),
                streaming_author: model_label.clone(),
                streaming_text: String::new(),
                streaming_reasoning: String::new(),
                live_call_records: Vec::new(),
                streaming_dynamic_blocks: Vec::new(),
                live_timeline: Vec::new(),
                queued_prompts: carry_queued_prompts.clone(),
                active_tool_hint: THREAD_RUN_HINT_STARTING.to_string(),
                provider_name: provider_name.clone(),
                model_id: model_label.clone(),
                voice_call_bound: voice_call_live,
                remote_peer: None,
            };
            {
                let Self {
                    web_active_thread_runs,
                    ..
                } = self;
                let _: Option<WebActiveThreadRun> = web_active_thread_runs
                    .borrow_mut()
                    .insert(thread_id.to_string(), new_run);
            }
            self.set_thread_run_state(
                thread_id,
                ThreadSidebarRuntime::new(
                    ThreadRunStatus::Running,
                    0,
                    0,
                    THREAD_RUN_HINT_STARTING.to_string(),
                ),
            );
            if is_foreground {
                let _: bool = self
                    .get_streaming_msg_author()
                    .set_if_changed(model_label.clone());
                let _: bool = self
                    .get_streaming_msg_content()
                    .set_if_changed(String::new());
                let _: bool = self
                    .get_streaming_reasoning_content()
                    .set_if_changed(String::new());
                let _: bool = self.get_streaming_call_records().set(Vec::new());
                let _: bool = self.get_streaming_dynamic_blocks().set(Vec::new());
                let _: bool = self.get_streaming_timeline().set(Vec::new());
                let _: bool = self.get_queued_user_prompts().set(carry_queued_prompts);
                let _: bool = self.get_composer_streaming().set_if_changed(true);
                self.refresh_composer_telemetry();
            }
            let prefs_snap: UserPreferences = self.get_user_preferences().get_untracked();
            let persona_trimmed: String = prefs_snap.get_custom_system_persona().trim().to_string();
            let custom_persona: Option<String> = match (persona_trimmed.is_empty(), voice_call_live)
            {
                (true, false) => None,
                (true, true) => Some(VOICE_CALL_FAST_SYSTEM_DIRECTIVE.to_string()),
                (false, false) => Some(persona_trimmed),
                (false, true) => Some(format!(
                    "{persona_trimmed}\n\n{VOICE_CALL_FAST_SYSTEM_DIRECTIVE}"
                )),
            };
            let mut outbound_history: Vec<LlmChatMessage> = llm_history;
            let _: usize = ProviderStepResponse::attach_active_live_vision_frames_to_convo(
                self.get_engine(),
                &mut outbound_history,
                false,
            );
            self.push_log(
                LogLevel::Info,
                LOG_SRC_MODEL,
                format!(
                    "[{thread_id}] Dispatching browser streaming turn to {provider_name} ({model_label} · {})",
                    profile.get_wire_api().display_label()
                ),
            );
            web_spawn_direct_llm_turn(
                self.clone(),
                thread_id.to_string(),
                next_gen,
                profile,
                outbound_history,
                custom_persona,
                (cancel_flag, abort_ctrl),
            );
        }
    }

    /// Proxies an asynchronous streaming LLM agent turn for `thread_id` to the paired remote PC over `POST /api/v1/chat/stream`, feeding every live [`LlmStreamEvent`] into `active_thread_runs`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    /// - `&str` - Target paired PC identifier.
    /// - `&str` - Human-readable paired PC display name.
    /// - `Vec<LlmChatMessage>` - Exact protocol-level conversation messages to execute on the PC.
    /// - `Vec<String>` - Remaining FIFO queued follow-up prompts owned by `thread_id`.
    fn spawn_remote_pc_llm_turn(
        &self,
        thread_id: &str,
        pc_id: &str,
        pc_name: &str,
        llm_history: Vec<LlmChatMessage>,
        carry_queued_prompts: Vec<String>,
    ) {
        let Some(peer) = self.find_paired_pc(pc_id) else {
            let err_msg: String = ERR_PAIRED_PC_NOT_FOUND.to_string();
            let _: bool = self.get_status_banner().set_if_changed(err_msg.clone());
            let _: String = self.append_message_to_thread_returning_id(
                thread_id,
                ChatRole::Assistant,
                CHAT_AUTHOR_CLIENT,
                (err_msg, String::new()),
                Vec::new(),
                None,
            );
            return;
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let next_gen: u64 = self.bump_llm_generation_and_cancel_thread(thread_id);
            let (tx, rx): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
            let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
            let active_id: String = self.get_active_thread_id().get_untracked();
            let is_foreground: bool = thread_id == active_id.as_str();
            let display_pc_name: String = if peer.get_name().trim().is_empty() {
                pc_name.to_string()
            } else {
                peer.get_name().clone()
            };
            let model_label: String = if peer.get_model_label().trim().is_empty() {
                format!("{PAIR_REMOTE_AUTHOR_PREFIX} · {display_pc_name}")
            } else {
                format!(
                    "{PAIR_REMOTE_AUTHOR_PREFIX} · {display_pc_name} ({})",
                    peer.get_model_label()
                )
            };
            let voice_call_live: bool = self.has_voice_call_for_thread(thread_id);
            let new_run: ActiveThreadRun = ActiveThreadRun {
                generation: next_gen,
                rx,
                cancel_flag: Arc::clone(&cancel_flag),
                started_at: Instant::now(),
                streaming_author: model_label.clone(),
                streaming_text: String::new(),
                streaming_reasoning: String::new(),
                live_call_records: Vec::new(),
                streaming_dynamic_blocks: Vec::new(),
                live_timeline: Vec::new(),
                client_control_rx: None,
                queued_prompts: carry_queued_prompts.clone(),
                active_tool_hint: THREAD_RUN_HINT_STARTING.to_string(),
                provider_name: display_pc_name.clone(),
                model_id: model_label.clone(),
                voice_call_bound: voice_call_live,
            };
            {
                let Self {
                    active_thread_runs, ..
                } = self;
                let _: Option<ActiveThreadRun> = active_thread_runs
                    .borrow_mut()
                    .insert(thread_id.to_string(), new_run);
            }
            self.set_thread_run_state(
                thread_id,
                ThreadSidebarRuntime::new(
                    ThreadRunStatus::Running,
                    0,
                    0,
                    THREAD_RUN_HINT_STARTING.to_string(),
                ),
            );
            if is_foreground {
                let _: bool = self
                    .get_streaming_msg_author()
                    .set_if_changed(model_label.clone());
                let _: bool = self
                    .get_streaming_msg_content()
                    .set_if_changed(String::new());
                let _: bool = self
                    .get_streaming_reasoning_content()
                    .set_if_changed(String::new());
                let _: bool = self.get_streaming_call_records().set(Vec::new());
                let _: bool = self.get_streaming_dynamic_blocks().set(Vec::new());
                let _: bool = self.get_streaming_timeline().set(Vec::new());
                let _: bool = self.get_queued_user_prompts().set(carry_queued_prompts);
                let _: bool = self.get_composer_streaming().set_if_changed(true);
                self.refresh_composer_telemetry();
            }
            let prefs_snap: UserPreferences = self.get_user_preferences().get_untracked();
            let persona_trimmed: String = prefs_snap.get_custom_system_persona().trim().to_string();
            if voice_call_live && let Some(ctrl) = self.voice_call_controller_for_thread(thread_id)
            {
                ctrl.mark_llm_request_sent();
            }
            let custom_persona: Option<String> = match (persona_trimmed.is_empty(), voice_call_live)
            {
                (true, false) => None,
                (true, true) => Some(VOICE_CALL_FAST_SYSTEM_DIRECTIVE.to_string()),
                (false, false) => Some(persona_trimmed),
                (false, true) => Some(format!(
                    "{persona_trimmed}\n\n{VOICE_CALL_FAST_SYSTEM_DIRECTIVE}"
                )),
            };
            let bg_charter: TaskCharter = if is_foreground {
                self.get_task_charter().get_untracked()
            } else {
                self.get_threads()
                    .get_untracked()
                    .iter()
                    .find(|t: &&AgentConversationThread| t.get_id().as_str() == thread_id)
                    .map(|t: &AgentConversationThread| t.get_task_charter().clone())
                    .unwrap_or_default()
            };
            let active_perm_mode: PermissionMode =
                self.get_permission_policy().get_untracked().get_mode();
            let bg_occupancy: u8 = self.context_occupancy_pct();
            let bg_threshold: u8 = prefs_snap.sanitized().get_auto_compact_threshold_pct();
            let bg_engine: AgentRuntimeEngine = self.get_engine().clone();
            let allow_native_vision: bool = !self.has_mobile_vision_callback();
            let thread_id_owned: String = thread_id.to_string();
            let endpoint_url: String = peer.get_endpoint_url().clone();
            let auth_token: String = peer.get_token().clone();
            self.push_log(
                LogLevel::Info,
                LOG_SRC_PEER,
                format!("[{thread_id}] Proxying streaming turn to PC `{display_pc_name}` ({endpoint_url})"),
            );
            let _: JoinHandle<()> = spawn(move || {
                let mut outbound_history: Vec<LlmChatMessage> = llm_history;
                let _: usize = ProviderStepResponse::attach_active_live_vision_frames_to_convo(
                    &bg_engine,
                    &mut outbound_history,
                    allow_native_vision,
                );
                let stream_req: RemoteChatStreamRequest = RemoteChatStreamRequest::new(
                    thread_id_owned,
                    outbound_history,
                    active_perm_mode,
                    custom_persona,
                    bg_charter,
                    bg_occupancy,
                    bg_threshold,
                );
                let client: PeerBridgeClient = PeerBridgeClient::new(endpoint_url, auth_token);
                let tx_stream: Sender<LlmStreamEvent> = tx.clone();
                let res: LlmTurnOutcome = run_guarded_llm_worker(move || {
                    client.stream_remote_chat(
                        &stream_req,
                        &cancel_flag,
                        move |ev: LlmStreamEvent| {
                            let _: Result<(), SendError<LlmStreamEvent>> = tx_stream.send(ev);
                        },
                    )
                });
                let _: Result<(), SendError<LlmStreamEvent>> =
                    tx.send(LlmStreamEvent::Completed(res));
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            let next_gen: u64 = self.bump_llm_generation_and_cancel_thread(thread_id);
            let Ok(abort_ctrl) = AbortController::new() else {
                let _: String = self.append_message_to_thread_returning_id(
                    thread_id,
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    (ERR_WEB_NO_WINDOW.to_string(), String::new()),
                    Vec::new(),
                    None,
                );
                return;
            };
            let cancel_flag: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let active_id: String = self.get_active_thread_id().get_untracked();
            let is_foreground: bool = thread_id == active_id.as_str();
            let display_pc_name: String = if peer.get_name().trim().is_empty() {
                pc_name.to_string()
            } else {
                peer.get_name().clone()
            };
            let model_label: String = if peer.get_model_label().trim().is_empty() {
                format!("{PAIR_REMOTE_AUTHOR_PREFIX} · {display_pc_name}")
            } else {
                format!(
                    "{PAIR_REMOTE_AUTHOR_PREFIX} · {display_pc_name} ({})",
                    peer.get_model_label()
                )
            };
            let voice_call_live: bool = self.has_voice_call_for_thread(thread_id);
            let new_run: WebActiveThreadRun = WebActiveThreadRun {
                generation: next_gen,
                abort_controller: abort_ctrl.clone(),
                cancel_flag: Rc::clone(&cancel_flag),
                started_at_ms: current_epoch_ms(),
                streaming_author: model_label.clone(),
                streaming_text: String::new(),
                streaming_reasoning: String::new(),
                live_call_records: Vec::new(),
                streaming_dynamic_blocks: Vec::new(),
                live_timeline: Vec::new(),
                queued_prompts: carry_queued_prompts.clone(),
                active_tool_hint: THREAD_RUN_HINT_STARTING.to_string(),
                provider_name: display_pc_name.clone(),
                model_id: model_label.clone(),
                voice_call_bound: voice_call_live,
                remote_peer: Some(peer.clone()),
            };
            {
                let Self {
                    web_active_thread_runs,
                    ..
                } = self;
                let _: Option<WebActiveThreadRun> = web_active_thread_runs
                    .borrow_mut()
                    .insert(thread_id.to_string(), new_run);
            }
            self.set_thread_run_state(
                thread_id,
                ThreadSidebarRuntime::new(
                    ThreadRunStatus::Running,
                    0,
                    0,
                    THREAD_RUN_HINT_STARTING.to_string(),
                ),
            );
            if is_foreground {
                let _: bool = self
                    .get_streaming_msg_author()
                    .set_if_changed(model_label.clone());
                let _: bool = self
                    .get_streaming_msg_content()
                    .set_if_changed(String::new());
                let _: bool = self
                    .get_streaming_reasoning_content()
                    .set_if_changed(String::new());
                let _: bool = self.get_streaming_call_records().set(Vec::new());
                let _: bool = self.get_streaming_dynamic_blocks().set(Vec::new());
                let _: bool = self.get_streaming_timeline().set(Vec::new());
                let _: bool = self.get_queued_user_prompts().set(carry_queued_prompts);
                let _: bool = self.get_composer_streaming().set_if_changed(true);
                self.refresh_composer_telemetry();
            }
            let prefs_snap: UserPreferences = self.get_user_preferences().get_untracked();
            let persona_trimmed: String = prefs_snap.get_custom_system_persona().trim().to_string();
            let custom_persona: Option<String> = match (persona_trimmed.is_empty(), voice_call_live)
            {
                (true, false) => None,
                (true, true) => Some(VOICE_CALL_FAST_SYSTEM_DIRECTIVE.to_string()),
                (false, false) => Some(persona_trimmed),
                (false, true) => Some(format!(
                    "{persona_trimmed}\n\n{VOICE_CALL_FAST_SYSTEM_DIRECTIVE}"
                )),
            };
            let bg_charter: TaskCharter = if is_foreground {
                self.get_task_charter().get_untracked()
            } else {
                self.get_threads()
                    .get_untracked()
                    .iter()
                    .find(|t: &&AgentConversationThread| t.get_id().as_str() == thread_id)
                    .map(|t: &AgentConversationThread| t.get_task_charter().clone())
                    .unwrap_or_default()
            };
            let active_perm_mode: PermissionMode =
                self.get_permission_policy().get_untracked().get_mode();
            let bg_occupancy: u8 = self.context_occupancy_pct();
            let bg_threshold: u8 = prefs_snap.sanitized().get_auto_compact_threshold_pct();
            let mut outbound_history: Vec<LlmChatMessage> = llm_history;
            let _: usize = ProviderStepResponse::attach_active_live_vision_frames_to_convo(
                self.get_engine(),
                &mut outbound_history,
                false,
            );
            let stream_req: RemoteChatStreamRequest = RemoteChatStreamRequest::new(
                thread_id.to_string(),
                outbound_history,
                active_perm_mode,
                custom_persona,
                bg_charter,
                bg_occupancy,
                bg_threshold,
            );
            self.push_log(
                LogLevel::Info,
                LOG_SRC_PEER,
                format!(
                    "[{thread_id}] Proxying browser streaming turn to PC `{display_pc_name}` ({})",
                    peer.get_endpoint_url()
                ),
            );
            web_spawn_remote_pc_llm_turn(
                self.clone(),
                thread_id.to_string(),
                next_gen,
                peer,
                stream_req,
                cancel_flag,
                abort_ctrl,
            );
        }
    }

    /// Applies one incremental text or reasoning chunk from a WebAssembly `ReadableStream` onto the active thread run and live foreground signals.
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning conversation thread identifier.
    /// - `u64` - Monotonic generation token guarding against cancelled runs.
    /// - `bool` - `true` when `slice` is model reasoning text, `false` for visible Markdown text.
    /// - `&str` - Newly received UTF-8 delta chunk.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn apply_web_stream_chunk(
        &self,
        thread_id: &str,
        generation: u64,
        is_reasoning: bool,
        slice: &str,
    ) {
        let ev: LlmStreamEvent = if is_reasoning {
            LlmStreamEvent::ReasoningDelta(slice.to_string())
        } else {
            LlmStreamEvent::Delta(slice.to_string())
        };
        self.apply_web_stream_event(thread_id, generation, ev);
    }

    /// Applies one incremental [`LlmStreamEvent`] emitted by a WebAssembly direct LLM or remote-PC stream onto `web_active_thread_runs` and reactive UI signals.
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning conversation thread identifier.
    /// - `u64` - Monotonic generation token guarding against cancelled runs.
    /// - `LlmStreamEvent` - Incremental streaming event.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn apply_web_stream_event(
        &self,
        thread_id: &str,
        generation: u64,
        event: LlmStreamEvent,
    ) {
        let mut delta_changed: bool = false;
        let mut reasoning_changed: bool = false;
        let mut call_event: Option<(bool, AgentCallRecord)> = None;
        let mut tool_notice: Option<String> = None;
        let mut charter_update: Option<TaskCharter> = None;
        let mut metrics_update: Option<CoordinationMetrics> = None;
        let mut mounted_block: Option<DynamicUiBlock> = None;
        let snap: Option<WebStreamTickSnapshot> = {
            let Self {
                web_active_thread_runs,
                ..
            } = self;
            let mut map: RefMut<'_, BTreeMap<String, WebActiveThreadRun>> =
                web_active_thread_runs.borrow_mut();
            let Some(run) = map.get_mut(thread_id) else {
                return;
            };
            if run.get_generation() != generation {
                return;
            }
            match event {
                LlmStreamEvent::Delta(chunk) => {
                    run.get_mut_streaming_text().push_str(&chunk);
                    push_timeline_text_delta(run.get_mut_live_timeline(), &chunk);
                    let _: &mut WebActiveThreadRun =
                        run.set_active_tool_hint(THREAD_RUN_HINT_STREAMING.to_string());
                    delta_changed = true;
                }
                LlmStreamEvent::ReasoningDelta(chunk) => {
                    run.get_mut_streaming_reasoning().push_str(&chunk);
                    push_timeline_reasoning_delta(run.get_mut_live_timeline(), &chunk);
                    if run.get_streaming_text().is_empty() {
                        let _: &mut WebActiveThreadRun =
                            run.set_active_tool_hint(THREAD_RUN_HINT_THINKING.to_string());
                    }
                    reasoning_changed = true;
                }
                LlmStreamEvent::ToolStarted(tool_name) => {
                    let _: &mut WebActiveThreadRun = run.set_active_tool_hint(tool_name.clone());
                    tool_notice = Some(tool_name);
                }
                LlmStreamEvent::CallStarted(record) => {
                    let target_label: String = record.display_target();
                    let _: &mut WebActiveThreadRun = run.set_active_tool_hint(target_label.clone());
                    tool_notice = Some(target_label);
                    push_timeline_call(run.get_mut_live_timeline(), record.get_id());
                    upsert_call_record_in_vec(run.get_mut_live_call_records(), record.clone());
                    call_event = Some((false, record));
                }
                LlmStreamEvent::CallFinished(record) => {
                    push_timeline_call(run.get_mut_live_timeline(), record.get_id());
                    upsert_call_record_in_vec(run.get_mut_live_call_records(), record.clone());
                    call_event = Some((true, record));
                }
                LlmStreamEvent::CharterUpdated(updated) => {
                    charter_update = Some(updated);
                }
                LlmStreamEvent::MetricsUpdated(updated) => {
                    metrics_update = Some(updated);
                }
                LlmStreamEvent::DynamicUiMounted(block) => {
                    let blk_idx: usize = run.get_streaming_dynamic_blocks().len();
                    run.get_mut_streaming_dynamic_blocks().push(block.clone());
                    push_timeline_dynamic_block(run.get_mut_live_timeline(), blk_idx);
                    mounted_block = Some(block);
                }
                LlmStreamEvent::Completed(_) => return,
            }
            let elapsed_secs: u64 =
                current_epoch_ms().saturating_sub(run.get_started_at_ms()) / 1000;
            Some((
                run.get_streaming_text().clone(),
                run.get_streaming_reasoning().clone(),
                run.get_live_call_records().clone(),
                run.get_streaming_dynamic_blocks().clone(),
                run.get_live_timeline().clone(),
                run.get_active_tool_hint().clone(),
                elapsed_secs,
            ))
        };
        let Some((
            text_snap,
            reasoning_snap,
            calls_snap,
            blocks_snap,
            timeline_snap,
            tool_hint,
            elapsed_secs,
        )) = snap
        else {
            return;
        };
        self.set_thread_run_state(
            thread_id,
            ThreadSidebarRuntime::new(ThreadRunStatus::Running, elapsed_secs, 0, tool_hint),
        );
        let has_call: bool = call_event.is_some();
        if let Some((_, rec)) = call_event {
            self.upsert_call_record_for_thread(thread_id, rec);
        }
        let active_id: String = self.get_active_thread_id().get_untracked();
        let is_foreground: bool = thread_id == active_id.as_str();
        if is_foreground {
            if let Some(updated_charter) = charter_update {
                let _: bool = self.get_task_charter().set(updated_charter);
                self.refresh_blackboard_snapshot();
            }
            if let Some(live_metrics) = metrics_update {
                let mut merged: CoordinationMetrics =
                    self.get_coordination_metrics().get_untracked();
                let _: &mut CoordinationMetrics = merged
                    .set_active_tool_count(live_metrics.get_active_tool_count())
                    .set_total_tool_count(live_metrics.get_total_tool_count())
                    .set_budget_tier(live_metrics.get_budget_tier());
                let _: bool = self.get_coordination_metrics().set(merged);
            }
            if let Some(tool_name) = tool_notice {
                let _: bool = self
                    .get_status_banner()
                    .set_if_changed(format!("Running `{tool_name}`…"));
            }
            if delta_changed {
                let _: bool = self.get_streaming_msg_content().set(text_snap);
            }
            if reasoning_changed {
                let _: bool = self.get_streaming_reasoning_content().set(reasoning_snap);
            }
            if has_call {
                let _: bool = self.get_streaming_call_records().set(calls_snap);
            }
            if let Some(blk) = mounted_block {
                let _: bool = self.get_streaming_dynamic_blocks().set(blocks_snap);
                if let Some((url, title)) = DynamicUiBlock::find_auto_open_webview(&blk) {
                    let _: bool = self.open_dynamic_webview(&url, &title);
                }
            }
            let _: bool = self.get_streaming_timeline().set(timeline_snap);
            self.refresh_composer_telemetry();
        } else if charter_update.is_some() || metrics_update.is_some() {
            self.apply_background_thread_coord_updates(thread_id, charter_update, metrics_update);
        }
    }

    /// Finalizes a completed or failed WebAssembly streaming turn through the exact same `finalize_thread_llm_turn` pipeline as desktop and mobile hosts.
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning conversation thread identifier.
    /// - `u64` - Monotonic generation token guarding against cancelled runs.
    /// - `LlmTurnOutcome` - Terminal turn result or formatted error string.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn complete_web_llm_turn(
        &self,
        thread_id: &str,
        generation: u64,
        outcome: LlmTurnOutcome,
    ) {
        let removed: Option<WebActiveThreadRun> = {
            let Self {
                web_active_thread_runs,
                ..
            } = self;
            let mut map: RefMut<'_, BTreeMap<String, WebActiveThreadRun>> =
                web_active_thread_runs.borrow_mut();
            let matches_gen: bool = map
                .get(thread_id)
                .is_some_and(|run: &WebActiveThreadRun| run.get_generation() == generation);
            if matches_gen {
                map.remove(thread_id)
            } else {
                None
            }
        };
        let Some(run) = removed else {
            return;
        };
        let elapsed_secs: u64 = current_epoch_ms().saturating_sub(run.get_started_at_ms()) / 1000;
        let finished: FinishedThreadTurn = FinishedThreadTurn {
            thread_id: thread_id.to_string(),
            outcome,
            partial_stream: run.get_streaming_text().clone(),
            partial_reasoning: run.get_streaming_reasoning().clone(),
            final_delta_chunk: String::new(),
            streaming_author: run.get_streaming_author().clone(),
            provider_name: run.get_provider_name().clone(),
            model_id: run.get_model_id().clone(),
            elapsed_secs,
            queued_prompts: run.get_queued_prompts().clone(),
            call_events: Vec::new(),
            live_charter_update: None,
            live_metrics_update: None,
            mounted_dynamic_blocks: run.get_streaming_dynamic_blocks().clone(),
            newly_mounted_blocks: Vec::new(),
            live_timeline: run.get_live_timeline().clone(),
            voice_call_bound: run.get_voice_call_bound(),
        };
        self.finalize_thread_llm_turn(finished);
    }

    /// Upserts a paired PC claimed asynchronously via WebAssembly `fetch()` and persists to `localStorage`.
    ///
    /// # Arguments
    ///
    /// - `PairedPcProfile` - Verified paired PC profile.
    ///
    /// # Returns
    ///
    /// - `PairedPcProfile` - Saved paired PC profile.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn apply_paired_pc_profile_from_web(
        &self,
        profile: PairedPcProfile,
    ) -> PairedPcProfile {
        self.apply_paired_pc_profile(profile)
    }

    /// Applies a browser-captured [`LiveVisionFrame`] onto live preview signals and runtime cache with generation guarding.
    ///
    /// # Arguments
    ///
    /// - `LiveVisionFrame` - Freshly captured browser camera or screen frame.
    /// - `Option<u64>` - Optional camera-facing generation counter.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the frame was accepted and applied.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn apply_web_captured_vision_frame(
        &self,
        frame: LiveVisionFrame,
        frame_gen: Option<u64>,
    ) -> bool {
        self.apply_captured_vision_frame_with_gen(frame, frame_gen)
    }

    /// Records a [`CommandExecutionOutcome`] into the log viewer and active chat thread as a collapsible Tool Call card (or interactive ApprovalGate if gated).
    ///
    /// # Arguments
    ///
    /// - `&CommandExecutionOutcome` - Command outcome returned by local or remote execution.
    fn record_command_outcome(&self, outcome: &CommandExecutionOutcome) {
        let active_id: String = self.get_active_thread_id().get_untracked();
        self.record_command_outcome_for_thread(&active_id, outcome);
    }

    /// Records a [`CommandExecutionOutcome`] into `thread_id` as a compact collapsible [`AgentCallRecord`] Tool Call card (never emitting standalone code-wall blocks or redundant prose bubbles).
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    /// - `&CommandExecutionOutcome` - Command outcome returned by local or remote execution.
    fn record_command_outcome_for_thread(
        &self,
        thread_id: &str,
        outcome: &CommandExecutionOutcome,
    ) {
        if outcome.get_verdict() == PermissionVerdict::RequireApproval {
            if let Some(apr_id) = outcome.pending_approval_id() {
                self.emit_approval_gate_block(apr_id, outcome.get_command(), outcome.get_stderr());
            }
            self.push_log(
                LogLevel::Warn,
                LOG_SRC_POLICY,
                format!("Approval required: {}", outcome.get_command()),
            );
            return;
        }
        if outcome.get_verdict() == PermissionVerdict::Deny {
            self.push_log(
                LogLevel::Error,
                LOG_SRC_POLICY,
                format!(
                    "Denied: {} ({})",
                    outcome.get_command(),
                    outcome.get_stderr()
                ),
            );
            return;
        }
        self.log_command_outcome_to_viewer(outcome);
        let seq: u64 = self.get_next_call_seq().get();
        self.get_next_call_seq().set(seq.saturating_add(1));
        let call_id: String = format!("{CALL_ID_PREFIX_CMD}{seq}");
        let (source_label, target_name): (&'static str, String) =
            format_command_call_target_label(outcome.get_command());
        let args_json: String =
            format_command_call_input_json(outcome.get_command(), outcome.get_cwd());
        let output_text: String = format_command_call_output_text(outcome);
        let status: AgentCallStatus = if outcome.get_exit_code() == 0 {
            AgentCallStatus::Succeeded
        } else {
            AgentCallStatus::Failed
        };
        let mut record: AgentCallRecord = AgentCallRecord::new(
            call_id,
            AgentCallCategory::ToolCall,
            source_label.to_string(),
            target_name,
            args_json,
            status,
        );
        let _: &mut AgentCallRecord = record
            .set_duration_ms(outcome.get_duration_ms())
            .set_output_text(output_text)
            .set_timestamp(AgentRuntimeEngine::current_timestamp());
        self.emit_direct_call_record_turn(thread_id, record);
    }

    /// Emits a native interactive `DynamicUiBlock::ApprovalGate` into the chat stream so PC or Mobile users can approve or promote to YOLO in one click.
    ///
    /// # Arguments
    ///
    /// - `&str` - Pending approval identifier.
    /// - `&str` - Command string or target file path.
    /// - `&str` - Policy rationale caption.
    fn emit_approval_gate_block(&self, approval_id: &str, target: &str, reason: &str) {
        let already_pending: bool =
            self.get_dynamic_blocks()
                .get_untracked()
                .iter()
                .any(|blk: &DynamicUiBlock| {
                    matches!(
                        blk,
                        DynamicUiBlock::ApprovalGate {
                            approval_id: existing_id,
                            ..
                        } if existing_id.as_str() == approval_id
                    )
                });
        if already_pending {
            return;
        }
        let gate: DynamicUiBlock = DynamicUiBlock::ApprovalGate {
            approval_id: approval_id.to_string(),
            title: GATE_TITLE_APPROVAL.to_string(),
            command_or_path: target.to_string(),
            risk_summary: reason.to_string(),
            allow_yolo_shortcut: true,
        };
        let active_id: String = self.get_active_thread_id().get_untracked();
        let cur_rt: ThreadSidebarRuntime = self.thread_runtime_state(&active_id);
        self.set_thread_run_state(
            &active_id,
            ThreadSidebarRuntime::new(
                ThreadRunStatus::AwaitingApproval,
                cur_rt.get_elapsed_secs(),
                cur_rt.get_pending_approval_count().saturating_add(1),
                THREAD_RUN_HINT_APPROVAL.to_string(),
            ),
        );
        self.push_chat_turn(
            ChatRole::Assistant,
            CHAT_AUTHOR_CLIENT,
            format!("Action `{target}` requires approval (`{approval_id}`)."),
            vec![gate],
        );
    }

    /// Builds a native `DynamicUiBlock::MetricGrid` summarizing zero built-ins, permissions, rules, and peer interop.
    ///
    /// # Returns
    ///
    /// - `DynamicUiBlock` - Validated status metric grid payload.
    #[must_use]
    pub fn build_status_metric_grid(&self) -> DynamicUiBlock {
        let mode: PermissionMode = self.get_permission_policy().get_untracked().get_mode();
        let prog: ProgressiveContextState = self.get_progressive_state().get_untracked();
        let conn: PeerConnectionConfig = self.get_peer_connection().get_untracked();
        let peer_val: String = if conn.get_connected() {
            conn.remote_device_ref()
                .map(|dev: &PeerDeviceInfo| dev.get_display_name().clone())
                .unwrap_or_else(|| TARGET_LABEL_REMOTE.to_string())
        } else {
            TARGET_LABEL_LOCAL.to_string()
        };
        DynamicUiBlock::MetricGrid {
            title: DYN_TITLE_STATUS.to_string(),
            items: vec![
                DynamicMetricItem::new(
                    METRIC_LABEL_BUILTINS.to_string(),
                    METRIC_VALUE_ZERO_BUILTINS.to_string(),
                    METRIC_CAPTION_PROGRESSIVE.to_string(),
                    DynamicTone::Success,
                ),
                DynamicMetricItem::new(
                    METRIC_LABEL_PERMISSION.to_string(),
                    mode.display_label().to_string(),
                    self.get_active_harness()
                        .get_untracked()
                        .display_label()
                        .to_string(),
                    if mode.is_yolo() {
                        DynamicTone::Warning
                    } else {
                        DynamicTone::Primary
                    },
                ),
                DynamicMetricItem::new(
                    METRIC_LABEL_RULES.to_string(),
                    format!(
                        "{} / {}",
                        prog.get_discovered().len(),
                        prog.get_active_skills().len()
                    ),
                    format!(
                        "T0 {} tok · T1/2 {} tok",
                        prog.get_total_tier0_tokens(),
                        prog.get_total_loaded_tokens()
                    ),
                    DynamicTone::Neutral,
                ),
                DynamicMetricItem::new(
                    METRIC_LABEL_PEER.to_string(),
                    peer_val,
                    self.get_host_bridge_url().get_untracked(),
                    if conn.get_connected() {
                        DynamicTone::Success
                    } else {
                        DynamicTone::Neutral
                    },
                ),
            ],
        }
    }

    /// Toggles expand/collapse state for directory `rel_path` in the right Code Explorer.
    ///
    /// # Arguments
    ///
    /// - `&str` - Workspace-relative directory path to toggle.
    pub fn toggle_tree_dir(&self, rel_path: &str) {
        let mut dirs: BTreeSet<String> = self.get_expanded_dirs().get_untracked();
        if dirs.contains(rel_path) {
            let _: bool = dirs.remove(rel_path);
        } else {
            let _: bool = dirs.insert(rel_path.to_string());
        }
        let _: bool = self.get_expanded_dirs().set_if_changed(dirs);
    }

    /// Returns the clean workspace folder basename displayed in the Codex sidebar and header.
    ///
    /// # Returns
    ///
    /// - `String` - Workspace directory basename or fallback brand name.
    #[must_use]
    pub fn workspace_folder_name(&self) -> String {
        let root_str: String = self.get_engine().device_info().get_workspace_root().clone();
        Path::new(&root_str)
            .file_name()
            .and_then(|s: &OsStr| s.to_str())
            .filter(|s: &&str| !s.trim().is_empty())
            .unwrap_or(APP_BRAND_NAME)
            .to_string()
    }

    /// Returns the active conversation thread title for the Codex center header.
    ///
    /// # Returns
    ///
    /// - `String` - Active thread title string.
    #[must_use]
    pub fn active_thread_title(&self) -> String {
        let active_id: String = self.get_active_thread_id().get_untracked();
        self.thread_title_by_id(&active_id)
    }

    /// Returns the display title of conversation thread `thread_id`, falling back to [`DEFAULT_THREAD_TITLE`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `String` - Resolved thread title string.
    #[must_use]
    pub fn thread_title_by_id(&self, thread_id: &str) -> String {
        self.get_threads()
            .get_untracked()
            .iter()
            .find(|t: &&AgentConversationThread| t.get_id().as_str() == thread_id)
            .map(|t: &AgentConversationThread| t.get_title().clone())
            .unwrap_or_else(|| DEFAULT_THREAD_TITLE.to_string())
    }

    /// Persists the current scheduled task list to disk and updates the reactive signal.
    ///
    /// # Arguments
    ///
    /// - `Vec<ScheduledAgentTask>` - Updated list of scheduled agent tasks.
    pub(crate) fn commit_scheduled_tasks(&self, tasks: Vec<ScheduledAgentTask>) {
        self.schedule_engine().sync_tasks(tasks.clone());
        let _: bool = self.get_scheduled_tasks().set(tasks);
        self.persist_unified_client_config();
    }

    /// Creates and persists a new recurring scheduled task that periodically invokes the agent with `prompt`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Short human-readable task name.
    /// - `&str` - Agent prompt or slash command executed on each trigger.
    /// - `u64` - Recurrence interval in seconds (clamped to at least `1`).
    ///
    /// # Returns
    ///
    /// - `Result<ScheduledAgentTask, String>` - Newly created armed task or validation error.
    pub fn add_scheduled_task(
        &self,
        name: &str,
        prompt: &str,
        interval_secs: u64,
    ) -> Result<ScheduledAgentTask, String> {
        let clean_name: String = name.trim().to_string();
        let clean_prompt: String = prompt.trim().to_string();
        if clean_name.is_empty() {
            return Err("Task name cannot be empty.".to_string());
        }
        if clean_prompt.is_empty() {
            return Err("Task prompt or command cannot be empty.".to_string());
        }
        let clamped_interval: u64 = interval_secs.max(1);
        let seq: u64 = self.get_next_schedule_seq().get();
        self.get_next_schedule_seq().set(seq.saturating_add(1));
        let now_epoch: u64 = current_epoch_secs();
        let mut task: ScheduledAgentTask = ScheduledAgentTask::new(
            format!("{SCHEDULE_ID_PREFIX}{seq}"),
            clean_name,
            clean_prompt,
            clamped_interval,
            true,
        );
        let _: &mut ScheduledAgentTask = task.set_last_run_at(SCHEDULE_LAST_RUN_NEVER.to_string());
        let _: &mut ScheduledAgentTask =
            task.set_next_run_epoch_secs(now_epoch.saturating_add(clamped_interval));
        let _: &mut ScheduledAgentTask = task.set_last_status(SCHEDULE_STATUS_ARMED.to_string());
        let mut tasks: Vec<ScheduledAgentTask> = self.get_scheduled_tasks().get_untracked();
        tasks.insert(0, task.clone());
        self.commit_scheduled_tasks(tasks);
        self.push_log(
            LogLevel::Info,
            LOG_SRC_SCHED,
            format!(
                "Scheduled task `{}` ({})",
                task.get_name(),
                format_schedule_interval(clamped_interval)
            ),
        );
        Ok(task)
    }

    /// Creates a new scheduled task directly from the Scheduled Tasks UI form signals and resets the inputs on success.
    ///
    /// # Returns
    ///
    /// - `Result<ScheduledAgentTask, String>` - Newly created task or validation error message.
    pub fn add_scheduled_task_from_form(&self) -> Result<ScheduledAgentTask, String> {
        let name: String = self.get_schedule_form_name().get_untracked();
        let prompt: String = self.get_schedule_form_prompt().get_untracked();
        let preset_idx: usize = self.get_schedule_form_interval_idx().get_untracked();
        let interval_secs: u64 = SCHEDULE_INTERVAL_PRESETS_SECS
            .get(preset_idx)
            .copied()
            .unwrap_or(300);
        let created: ScheduledAgentTask = self.add_scheduled_task(&name, &prompt, interval_secs)?;
        let _: bool = self.get_schedule_form_name().set(String::new());
        let _: bool = self.get_schedule_form_prompt().set(String::new());
        Ok(created)
    }

    /// Enables or pauses a scheduled agent task by identifier.
    ///
    /// # Arguments
    ///
    /// - `&str` - Scheduled task identifier.
    pub fn toggle_scheduled_task(&self, task_id: &str) {
        let now_epoch: u64 = current_epoch_secs();
        let mut tasks: Vec<ScheduledAgentTask> = self.get_scheduled_tasks().get_untracked();
        if let Some(task) = tasks
            .iter_mut()
            .find(|item: &&mut ScheduledAgentTask| item.get_id().as_str() == task_id)
        {
            let next_enabled: bool = !task.get_enabled();
            let _: &mut ScheduledAgentTask = task.set_enabled(next_enabled);
            if next_enabled {
                let interval: u64 = task.get_interval_secs().max(1);
                if task.get_next_run_epoch_secs() <= now_epoch {
                    let _: &mut ScheduledAgentTask =
                        task.set_next_run_epoch_secs(now_epoch.saturating_add(interval));
                }
                let _: &mut ScheduledAgentTask =
                    task.set_last_status(SCHEDULE_STATUS_ARMED.to_string());
            } else {
                let _: &mut ScheduledAgentTask =
                    task.set_last_status(SCHEDULE_STATUS_PAUSED.to_string());
            }
            self.commit_scheduled_tasks(tasks);
        }
    }

    /// Removes a scheduled agent task permanently by identifier.
    ///
    /// # Arguments
    ///
    /// - `&str` - Scheduled task identifier to delete.
    pub fn delete_scheduled_task(&self, task_id: &str) {
        let mut tasks: Vec<ScheduledAgentTask> = self.get_scheduled_tasks().get_untracked();
        let before: usize = tasks.len();
        tasks.retain(|item: &ScheduledAgentTask| item.get_id().as_str() != task_id);
        if tasks.len() != before {
            self.commit_scheduled_tasks(tasks);
            self.push_log(
                LogLevel::Info,
                LOG_SRC_SCHED,
                format!("Deleted scheduled task `{task_id}`"),
            );
        }
    }

    /// Immediately wakes the agent to execute a scheduled task's configured prompt and switches to the Chat view.
    ///
    /// # Arguments
    ///
    /// - `&str` - Scheduled task identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the task existed and dispatched its prompt to the agent.
    pub fn run_scheduled_task_now(&self, task_id: &str) -> bool {
        let mut tasks: Vec<ScheduledAgentTask> = self.get_scheduled_tasks().get_untracked();
        let Some(found) = tasks
            .iter()
            .find(|item: &&ScheduledAgentTask| item.get_id().as_str() == task_id)
            .cloned()
        else {
            return false;
        };
        let task_name: String = found.get_name().clone();
        let prompt_trimmed: String = found.get_prompt().trim().to_string();
        if prompt_trimmed.starts_with('/') {
            let now_epoch: u64 = current_epoch_secs();
            let ts: String = AgentRuntimeEngine::current_timestamp();
            if let Some(task) = tasks
                .iter_mut()
                .find(|item: &&mut ScheduledAgentTask| item.get_id().as_str() == task_id)
            {
                let interval: u64 = task.get_interval_secs().max(1);
                let run_num: u64 = task.get_run_count().saturating_add(1);
                let _: &mut ScheduledAgentTask = task
                    .set_last_run_at(ts.clone())
                    .set_next_run_epoch_secs(now_epoch.saturating_add(interval))
                    .set_run_count(run_num)
                    .set_last_status(SCHEDULE_STATUS_TRIGGERED.to_string());
                let rec: ScheduledTaskRunRecord = ScheduledTaskRunRecord::new(
                    format!("{}-run-{run_num}", task.get_id()),
                    task.get_id().clone(),
                    ts.clone(),
                    ts,
                    0,
                    ScheduledTaskRunState::Succeeded,
                )
                .with_details(0, prompt_trimmed.clone(), None);
                task.record_run(rec);
            }
            self.commit_scheduled_tasks(tasks);
            let mut usage_ev: SessionUsageEvent = SessionUsageEvent::default();
            let _: &mut SessionUsageEvent = usage_ev
                .set_timestamp_epoch_secs(now_epoch)
                .set_thread_id(format!("{ANALYTICS_SCHED_THREAD_ID}-{task_id}"))
                .set_thread_title(task_name.clone())
                .set_provider_name(LOG_SRC_SCHED.to_string())
                .set_model_id(ANALYTICS_FALLBACK_MODEL_ID.to_string())
                .set_success(true)
                .set_source(UsageEventSource::Scheduled);
            self.record_usage_event(usage_ev);
            let banner: String = format!("Triggered scheduled command `{task_name}`");
            let _: bool = self.get_status_banner().set_if_changed(banner.clone());
            self.push_log(LogLevel::Info, LOG_SRC_SCHED, banner);
            self.submit_user_input(&prompt_trimmed);
            return true;
        }
        self.schedule_engine().sync_tasks(tasks);
        match self
            .schedule_engine()
            .trigger_now(task_id, self.make_isolated_schedule_runner())
        {
            Ok(run_id) => {
                let updated: Vec<ScheduledAgentTask> = self.schedule_engine().tasks_snapshot();
                let _: bool = self.get_scheduled_tasks().set(updated);
                self.persist_unified_client_config();
                let banner: String =
                    format!("Started background scheduled run `{task_name}` ({run_id})");
                let _: bool = self.get_status_banner().set_if_changed(banner.clone());
                self.push_log(LogLevel::Info, LOG_SRC_SCHED, banner);
                true
            }
            Err(err) => {
                self.push_log(
                    LogLevel::Warn,
                    LOG_SRC_SCHED,
                    format!("Scheduled task `{task_name}` trigger skipped: {err}"),
                );
                false
            }
        }
    }

    /// Checks whether any enabled scheduled task is due at the current wall-clock time, spawns isolated long-running background executions, and drains completion events into `config.json` and `AnalyticsStore`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when due tasks were launched or completion/progress events updated UI state.
    pub fn poll_scheduled_tasks(&self) -> bool {
        let now_epoch: u64 = current_epoch_secs();
        let (any_enabled, has_slash_due, has_non_slash_due): (bool, bool, bool) = self
            .get_scheduled_tasks()
            .try_with_ref_untracked(|tasks: &Vec<ScheduledAgentTask>| {
                let mut enabled: bool = false;
                let mut slash_due: bool = false;
                let mut bg_due: bool = false;
                for task in tasks.iter() {
                    if !task.get_enabled() {
                        continue;
                    }
                    enabled = true;
                    if task.get_next_run_epoch_secs() <= now_epoch {
                        if task.get_prompt().trim().starts_with('/') {
                            slash_due = true;
                        } else {
                            bg_due = true;
                        }
                    }
                }
                (enabled, slash_due, bg_due)
            })
            .unwrap_or_default();
        let has_running: bool = self.schedule_engine().running_count() > 0;
        let has_events: bool = self.schedule_engine().has_pending_events();
        if !any_enabled && !has_running && !has_events {
            return false;
        }
        if has_slash_due {
            let mut signal_tasks: Vec<ScheduledAgentTask> =
                self.get_scheduled_tasks().get_untracked();
            let mut slash_due: Option<(String, String, String)> = None;
            for task in signal_tasks.iter_mut() {
                if !task.get_enabled() {
                    continue;
                }
                if task.get_next_run_epoch_secs() <= now_epoch
                    && task.get_prompt().trim().starts_with('/')
                {
                    let interval: u64 = task.get_interval_secs().max(1);
                    let ts: String = AgentRuntimeEngine::current_timestamp();
                    let run_num: u64 = task.get_run_count().saturating_add(1);
                    let _: &mut ScheduledAgentTask = task
                        .set_last_run_at(ts.clone())
                        .set_next_run_epoch_secs(now_epoch.saturating_add(interval))
                        .set_run_count(run_num)
                        .set_last_status(SCHEDULE_STATUS_EXECUTED.to_string());
                    let rec: ScheduledTaskRunRecord = ScheduledTaskRunRecord::new(
                        format!("{}-run-{run_num}", task.get_id()),
                        task.get_id().clone(),
                        ts.clone(),
                        ts,
                        0,
                        ScheduledTaskRunState::Succeeded,
                    )
                    .with_details(0, task.get_prompt().clone(), None);
                    task.record_run(rec);
                    slash_due = Some((
                        task.get_id().clone(),
                        task.get_name().clone(),
                        task.get_prompt().clone(),
                    ));
                    break;
                }
            }
            if let Some((tid, task_name, prompt)) = slash_due {
                self.commit_scheduled_tasks(signal_tasks);
                let mut usage_ev: SessionUsageEvent = SessionUsageEvent::default();
                let _: &mut SessionUsageEvent = usage_ev
                    .set_timestamp_epoch_secs(now_epoch)
                    .set_thread_id(format!("{ANALYTICS_SCHED_THREAD_ID}-{tid}"))
                    .set_thread_title(task_name.clone())
                    .set_provider_name(LOG_SRC_SCHED.to_string())
                    .set_model_id(ANALYTICS_FALLBACK_MODEL_ID.to_string())
                    .set_success(true)
                    .set_source(UsageEventSource::Scheduled);
                self.record_usage_event(usage_ev);
                let banner: String = format!("Scheduled task `{task_name}` triggered");
                let _: bool = self.get_status_banner().set_if_changed(banner.clone());
                self.push_log(LogLevel::Info, LOG_SRC_SCHED, banner);
                self.submit_user_input(&prompt);
                return true;
            }
        }
        if has_non_slash_due && !has_running && !self.schedule_engine().has_due_task(now_epoch) {
            self.schedule_engine()
                .sync_tasks(self.get_scheduled_tasks().get_untracked());
        }
        let engine_due: bool = has_non_slash_due || self.schedule_engine().has_due_task(now_epoch);
        if !engine_due && !has_events {
            return false;
        }
        let started_ids: Vec<String> = if engine_due {
            self.schedule_engine()
                .poll_due_tasks(now_epoch, self.make_isolated_schedule_runner())
        } else {
            Vec::new()
        };
        let events: Vec<ScheduleEngineEvent> = if self.schedule_engine().has_pending_events() {
            self.schedule_engine().drain_events()
        } else {
            Vec::new()
        };
        if started_ids.is_empty() && events.is_empty() {
            return false;
        }
        let mut persist_needed: bool = !started_ids.is_empty();
        for ev in events.into_iter() {
            match ev {
                ScheduleEngineEvent::Started {
                    task_id,
                    run_id,
                    task_name,
                } => {
                    self.push_log(
                        LogLevel::Info,
                        LOG_SRC_SCHED,
                        format!("Scheduled task `{task_name}` ({task_id}) started run {run_id}"),
                    );
                    persist_needed = true;
                }
                ScheduleEngineEvent::Progress {
                    task_id,
                    run_id,
                    message,
                } => {
                    self.push_log(
                        LogLevel::Info,
                        LOG_SRC_SCHED,
                        format!("Scheduled run {task_id}/{run_id}: {message}"),
                    );
                }
                ScheduleEngineEvent::RetryScheduled {
                    task_id,
                    attempt,
                    retry_at_epoch_secs,
                    reason,
                } => {
                    self.push_log(
                        LogLevel::Warn,
                        LOG_SRC_SCHED,
                        format!(
                            "Scheduled task `{task_id}` retry #{attempt} at epoch {retry_at_epoch_secs}: {reason}"
                        ),
                    );
                    persist_needed = true;
                }
                ScheduleEngineEvent::Completed {
                    task_id, record, ..
                } => {
                    let succeeded: bool = record.get_state() == ScheduledTaskRunState::Succeeded;
                    let est_tokens: u64 =
                        Self::estimate_text_tokens(record.get_output_preview().as_str());
                    let active_model: String = self
                        .get_model_store()
                        .get_untracked()
                        .active_profile()
                        .map(|p: &ModelProviderProfile| p.get_model_id().clone())
                        .unwrap_or_else(|| ANALYTICS_FALLBACK_MODEL_ID.to_string());
                    let mut usage_ev: SessionUsageEvent = SessionUsageEvent::default();
                    let _: &mut SessionUsageEvent = usage_ev
                        .set_timestamp_epoch_secs(current_epoch_secs())
                        .set_thread_id(format!("{ANALYTICS_SCHED_THREAD_ID}-{task_id}"))
                        .set_thread_title(task_id.clone())
                        .set_provider_name(LOG_SRC_SCHED.to_string())
                        .set_model_id(active_model)
                        .set_completion_tokens(est_tokens)
                        .set_total_tokens(est_tokens)
                        .set_elapsed_ms(record.get_duration_ms())
                        .set_success(succeeded)
                        .set_source(UsageEventSource::Scheduled);
                    self.record_usage_event(usage_ev);
                    let lvl: LogLevel = if succeeded {
                        LogLevel::Info
                    } else {
                        LogLevel::Warn
                    };
                    self.push_log(
                        lvl,
                        LOG_SRC_SCHED,
                        format!(
                            "Scheduled task `{task_id}` finished [{}] in {}ms",
                            record.get_state().display_label(),
                            record.get_duration_ms()
                        ),
                    );
                    persist_needed = true;
                }
            }
        }
        if persist_needed {
            let synced: Vec<ScheduledAgentTask> = self.schedule_engine().tasks_snapshot();
            let _: bool = self.get_scheduled_tasks().set(synced);
            self.persist_unified_client_config();
        }
        true
    }

    /// Computes the delay in milliseconds until the earliest enabled scheduled task is due to wake the event loop (`None` when idle for 0% CPU).
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Milliseconds until the next due schedule or active run poll, or `None` when completely idle.
    #[must_use]
    pub fn next_scheduled_task_delay_ms(&self) -> Option<u64> {
        if self.schedule_engine().running_count() > 0 {
            return Some(SCHEDULE_ACTIVE_POLL_INTERVAL_MS);
        }
        self.schedule_engine()
            .next_wakeup_delay_ms(current_epoch_secs())
    }

    /// Acquires a shared read guard on the microkernel `tokio::sync::RwLock<PluginRegistry>`.
    ///
    /// # Returns
    ///
    /// - `RwLockReadGuard<'_, PluginRegistry>` - Shared read guard over the plugin registry.
    fn read_plugin_registry(&self) -> RwLockReadGuard<'_, PluginRegistry> {
        let Self {
            plugin_registry, ..
        } = self;
        AgentSafeSync::rwlock_read(plugin_registry)
    }

    /// Acquires an exclusive write guard on the microkernel `tokio::sync::RwLock<PluginRegistry>`.
    ///
    /// # Returns
    ///
    /// - `RwLockWriteGuard<'_, PluginRegistry>` - Exclusive write guard over the plugin registry.
    fn write_plugin_registry(&self) -> RwLockWriteGuard<'_, PluginRegistry> {
        let Self {
            plugin_registry, ..
        } = self;
        AgentSafeSync::rwlock_write(plugin_registry)
    }

    /// Synchronizes reactive `plugin_snapshots` and progressive skill packs from the live [`PluginRegistry`].
    pub fn refresh_plugin_snapshots(&self) {
        let next_snaps: Vec<PluginStatusSnapshot> = {
            let guard: RwLockReadGuard<'_, PluginRegistry> = self.read_plugin_registry();
            let _: usize = self.get_engine().sync_registry_skill_packs(&guard);
            guard.snapshots()
        };
        let _: bool = self.get_plugin_snapshots().set(next_snaps);
        if let AgentRpcResponse::ProgressiveState(prog) =
            self.dispatch_target_rpc(AgentRpcRequest::ScanProgressiveRules {
                workspace_root: None,
            })
        {
            let _: bool = self.get_progressive_state().set(prog);
        }
    }

    /// Returns `true` when `plugin_id` is currently registered and enabled in the microkernel.
    ///
    /// # Arguments
    ///
    /// - `&str` - Plugin identifier to check.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the plugin is enabled.
    #[must_use]
    pub fn is_plugin_enabled(&self, plugin_id: &str) -> bool {
        self.read_plugin_registry().is_enabled(plugin_id)
    }

    /// Activates the center stage plugin view `view_id` and synchronizes legacy center view state.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target view identifier (e.g. `"core.chat"`, `"core.plugins"`, `"view.memory"`).
    pub fn select_plugin_view(&self, view_id: &str) {
        let target: String = if view_id.trim().is_empty() {
            VIEW_ID_CORE_CHAT.to_string()
        } else {
            view_id.trim().to_string()
        };
        if target != VIEW_ID_CORE_CHAT {
            let _: bool = self.get_voice_notice().set_if_changed(String::new());
        }
        let _: bool = self
            .get_active_plugin_view_id()
            .set_if_changed(target.clone());
        if let Some(legacy_view) = center_view_for_view_id(&target) {
            let _: bool = self.get_center_view().set_if_changed(legacy_view);
        }
        let next_mobile: MobileWorkspacePane = if target == VIEW_ID_CORE_CHAT {
            MobileWorkspacePane::Chat
        } else {
            MobileWorkspacePane::Tools
        };
        let _: bool = self.get_mobile_pane().set_if_changed(next_mobile);
        self.close_overlay(OverlayLayer::TabletHistoryDrawer);
        self.hydrate_plugin_view_if_empty(&target);
    }

    /// Silently hydrates initial `DynamicUiBlock` output when opening Memory or Replay views for the first time so persisted data renders immediately without spamming Chat.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical view identifier being opened.
    fn hydrate_plugin_view_if_empty(&self, view_id: &str) {
        let (plugin_id, trigger): (&str, &str) = match view_id {
            VIEW_ID_MEMORY => (PLUGIN_ID_BUILTIN_MEMORY, CMD_HYDRATE_MEMORY),
            VIEW_ID_REPLAY => (PLUGIN_ID_BUILTIN_REPLAY, CMD_HYDRATE_REPLAY),
            _ => return,
        };
        let already_hydrated: bool = self
            .get_plugin_view_outputs()
            .get_untracked()
            .get(plugin_id)
            .is_some_and(|blocks: &Vec<DynamicUiBlock>| !blocks.is_empty());
        if already_hydrated {
            return;
        }
        let req: PluginCommandRequest =
            PluginCommandRequest::new(trigger.to_string(), String::new(), trigger.to_string());
        if let Some(res) = self.write_plugin_registry().dispatch_command(&req)
            && !res.get_blocks().is_empty()
        {
            let mut map: BTreeMap<String, Vec<DynamicUiBlock>> =
                self.get_plugin_view_outputs().get_untracked();
            let _: Option<Vec<DynamicUiBlock>> =
                map.insert(plugin_id.to_string(), res.get_blocks().clone());
            let _: bool = self.get_plugin_view_outputs().set(map);
        }
    }

    /// Forces a live re-hydration of the built-in Memory plugin sidebar view after any conversation or tool mutation.
    fn refresh_memory_plugin_view(&self) {
        let req: PluginCommandRequest = PluginCommandRequest::new(
            CMD_HYDRATE_MEMORY.to_string(),
            String::new(),
            CMD_HYDRATE_MEMORY.to_string(),
        );
        if let Some(res) = self.write_plugin_registry().dispatch_command(&req)
            && !res.get_blocks().is_empty()
        {
            let mut map: BTreeMap<String, Vec<DynamicUiBlock>> =
                self.get_plugin_view_outputs().get_untracked();
            let _: Option<Vec<DynamicUiBlock>> = map.insert(
                PLUGIN_ID_BUILTIN_MEMORY.to_string(),
                res.get_blocks().clone(),
            );
            let _: bool = self.get_plugin_view_outputs().set(map);
        }
    }

    /// Executes a built-in long-term memory tool (`memory_remember`, `memory_recall`, `memory_forget`), auto-enabling `builtin.memory` if needed and refreshing the live Memory view.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical memory tool name.
    /// - `String` - JSON arguments payload.
    /// - `bool` - Whether this operation mutates the memory store and should refresh the live view.
    ///
    /// # Returns
    ///
    /// - `Result<Value, String>` - Parsed JSON payload from the memory plugin or diagnostic error.
    fn execute_memory_plugin_tool(
        &self,
        tool_name: &str,
        args_json: String,
        mutates: bool,
    ) -> Result<Value, String> {
        if !self.is_plugin_enabled(PLUGIN_ID_BUILTIN_MEMORY) {
            let _: Result<(), PluginActionError> =
                self.toggle_plugin(PLUGIN_ID_BUILTIN_MEMORY, true);
        }
        let req: PluginToolCallRequest =
            PluginToolCallRequest::new(tool_name.to_string(), args_json);
        let outcome: PluginToolCallResult =
            self.write_plugin_registry()
                .dispatch_tool_call(&req)
                .ok_or_else(|| format!("Long-term memory tool `{tool_name}` is unavailable."))?;
        if !outcome.get_ok() {
            return Err(outcome.get_output().clone());
        }
        if mutates {
            self.refresh_memory_plugin_view();
        }
        let parsed: Value = from_str::<Value>(outcome.get_output().as_str())
            .unwrap_or_else(|_| Value::String(outcome.get_output().clone()));
        Ok(parsed)
    }

    /// Toggles an optional plugin ON or OFF at runtime, enforcing the mandatory core plugin lock and safe view fallback.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target plugin identifier.
    /// - `bool` - Desired enabled state.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginActionError>` - `Ok(())` on success or [`PluginActionError::CorePluginLocked`] / [`PluginActionError::NotFound`].
    pub fn toggle_plugin(&self, plugin_id: &str, enabled: bool) -> Result<(), PluginActionError> {
        let res: Result<(), PluginActionError> = self
            .write_plugin_registry()
            .set_plugin_enabled(plugin_id, enabled);
        match res {
            Ok(()) => {
                if !enabled {
                    let cur_view: String = self.get_active_plugin_view_id().get_untracked();
                    let cur_still_enabled: bool = self
                        .read_plugin_registry()
                        .find_enabled_view(&cur_view)
                        .is_some();
                    if !cur_still_enabled {
                        self.select_plugin_view(VIEW_ID_CORE_CHAT);
                    }
                    if plugin_id == PLUGIN_ID_BUILTIN_COMMAND_PALETTE {
                        self.close_overlay(OverlayLayer::CommandPalette);
                    }
                    if plugin_id == PLUGIN_ID_BUILTIN_EXPLORER {
                        self.close_overlay(OverlayLayer::CodeViewer);
                        self.close_overlay(OverlayLayer::MobileFilesDrawer);
                    }
                }
                self.refresh_plugin_snapshots();
                self.persist_unified_client_config();
                let verb: &str = if enabled {
                    PLUGIN_VERB_ENABLED
                } else {
                    PLUGIN_VERB_DISABLED
                };
                let notice: String = format!("{verb} plugin '{plugin_id}'.");
                let _: bool = self.get_plugin_status_notice().set(notice.clone());
                self.push_log(LogLevel::Info, LOG_SRC_PLUGIN, notice);
                Ok(())
            }
            Err(err) => {
                let summary: String = err.summary();
                let _: bool = self.get_plugin_status_notice().set(summary.clone());
                self.push_log(LogLevel::Warn, LOG_SRC_PLUGIN, summary);
                Err(err)
            }
        }
    }

    /// Hot-imports an external dynamic plugin from raw `plugin.json` text and updates UI signals live.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw `plugin.json` manifest string.
    /// - `bool` - When `true` on native platforms, saves into `~/.euv-agent/plugins/<id>/plugin.json`.
    ///
    /// # Returns
    ///
    /// - `Result<DynamicImportOutcome, PluginActionError>` - Import outcome or validation/conflict error.
    pub fn import_plugin_from_json(
        &self,
        raw_json: &str,
        persist_to_dir: bool,
    ) -> Result<DynamicImportOutcome, PluginActionError> {
        let res: Result<DynamicImportOutcome, PluginActionError> = self
            .write_plugin_registry()
            .import_from_json(raw_json, persist_to_dir);
        match res {
            Ok(outcome) => {
                self.refresh_plugin_snapshots();
                self.persist_unified_client_config();
                let notice: String = format!(
                    "{MSG_PLUGIN_IMPORT_OK}: {} ({})",
                    outcome.get_manifest().get_name(),
                    outcome.get_manifest().get_id()
                );
                let _: bool = self.get_plugin_status_notice().set(notice.clone());
                self.push_log(LogLevel::Info, LOG_SRC_PLUGIN, notice);
                Ok(outcome)
            }
            Err(err) => {
                let summary: String = err.summary();
                let _: bool = self.get_plugin_status_notice().set(summary.clone());
                self.push_log(LogLevel::Error, LOG_SRC_PLUGIN, summary);
                Err(err)
            }
        }
    }

    /// Hot-imports an external dynamic plugin from a local directory or `plugin.json` file path.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Local directory containing `plugin.json` or direct `plugin.json` path.
    ///
    /// # Returns
    ///
    /// - `Result<DynamicImportOutcome, PluginActionError>` - Import outcome or I/O / validation error.
    pub fn import_plugin_from_directory(
        &self,
        path: &Path,
    ) -> Result<DynamicImportOutcome, PluginActionError> {
        let res: Result<DynamicImportOutcome, PluginActionError> =
            self.write_plugin_registry().import_from_directory(path);
        match res {
            Ok(outcome) => {
                self.refresh_plugin_snapshots();
                self.persist_unified_client_config();
                let notice: String = format!(
                    "{MSG_PLUGIN_IMPORT_OK}: {} ({})",
                    outcome.get_manifest().get_name(),
                    outcome.get_manifest().get_id()
                );
                let _: bool = self.get_plugin_status_notice().set(notice.clone());
                self.push_log(LogLevel::Info, LOG_SRC_PLUGIN, notice);
                Ok(outcome)
            }
            Err(err) => {
                let summary: String = err.summary();
                let _: bool = self.get_plugin_status_notice().set(summary.clone());
                self.push_log(LogLevel::Error, LOG_SRC_PLUGIN, summary);
                Err(err)
            }
        }
    }

    /// Generates and hot-imports a 1-click sample dynamic plugin archetype (`Command`, `CliTool`, or `SkillPack`).
    ///
    /// # Arguments
    ///
    /// - `SamplePluginKind` - Sample plugin archetype to generate and import.
    /// - `bool` - When `true` on native platforms, saves into `~/.euv-agent/plugins/<id>/plugin.json`.
    ///
    /// # Returns
    ///
    /// - `Result<DynamicImportOutcome, PluginActionError>` - Import outcome or error.
    pub fn import_sample_plugin(
        &self,
        kind: SamplePluginKind,
        persist_to_dir: bool,
    ) -> Result<DynamicImportOutcome, PluginActionError> {
        let raw_json: String = ExternalDynamicPlugin::generate_sample_manifest(kind);
        let _: bool = self.get_plugin_import_json_input().set(raw_json.clone());
        self.import_plugin_from_json(&raw_json, persist_to_dir)
    }

    /// Hot-reloads an external dynamic plugin from disk or inline JSON and refreshes reactive snapshots.
    ///
    /// # Arguments
    ///
    /// - `&str` - External dynamic plugin identifier to reload.
    ///
    /// # Returns
    ///
    /// - `Result<PluginManifest, PluginActionError>` - Reloaded plugin manifest or error.
    pub fn reload_plugin(&self, plugin_id: &str) -> Result<PluginManifest, PluginActionError> {
        let res: Result<PluginManifest, PluginActionError> =
            self.write_plugin_registry().reload_plugin(plugin_id);
        self.refresh_plugin_snapshots();
        match res {
            Ok(manifest) => {
                let notice: String = format!(
                    "{MSG_PLUGIN_RELOAD_OK}: {} v{}",
                    manifest.get_name(),
                    manifest.get_version()
                );
                let _: bool = self.get_plugin_status_notice().set(notice.clone());
                self.push_log(LogLevel::Info, LOG_SRC_PLUGIN, notice);
                Ok(manifest)
            }
            Err(err) => {
                let summary: String = err.summary();
                let _: bool = self.get_plugin_status_notice().set(summary.clone());
                self.push_log(LogLevel::Error, LOG_SRC_PLUGIN, summary);
                Err(err)
            }
        }
    }

    /// Uninstalls an external dynamic plugin (strictly forbidding mandatory core or built-in plugins).
    ///
    /// # Arguments
    ///
    /// - `&str` - External dynamic plugin identifier to remove.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginActionError>` - `Ok(())` on removal or lock/builtin/not-found error.
    pub fn uninstall_plugin(&self, plugin_id: &str) -> Result<(), PluginActionError> {
        let res: Result<(), PluginActionError> =
            self.write_plugin_registry().uninstall_plugin(plugin_id);
        match res {
            Ok(()) => {
                let cur_view: String = self.get_active_plugin_view_id().get_untracked();
                let cur_exists: bool = self
                    .read_plugin_registry()
                    .find_enabled_view(&cur_view)
                    .is_some();
                if !cur_exists {
                    self.select_plugin_view(VIEW_ID_CORE_CHAT);
                }
                self.refresh_plugin_snapshots();
                self.persist_unified_client_config();
                let notice: String = format!("{MSG_PLUGIN_UNINSTALL_OK}: '{plugin_id}'.");
                let _: bool = self.get_plugin_status_notice().set(notice.clone());
                self.push_log(LogLevel::Info, LOG_SRC_PLUGIN, notice);
                Ok(())
            }
            Err(err) => {
                let summary: String = err.summary();
                let _: bool = self.get_plugin_status_notice().set(summary.clone());
                self.push_log(LogLevel::Warn, LOG_SRC_PLUGIN, summary);
                Err(err)
            }
        }
    }

    /// Applies and atomically persists updated [`UserPreferences`] (`~/.euv-agent/preferences.json`).
    ///
    /// # Arguments
    ///
    /// - `UserPreferences` - Candidate updated customization preferences.
    pub fn update_preferences(&self, next: UserPreferences) {
        let clean: UserPreferences = next.sanitized();
        let next_scheme: DesignScheme = resolve_design_scheme_by_name(clean.get_design_scheme());
        let next_pref: ThemeModePreference = if clean.is_dark_mode() {
            ThemeModePreference::Dark
        } else if clean.is_light_mode() {
            ThemeModePreference::Light
        } else {
            ThemeModePreference::System
        };
        let sys_dark: bool = if Context::has() {
            Context::current().get_system_prefers_dark().get_untracked()
        } else {
            false
        };
        self.get_theme().select_scheme(next_scheme);
        self.get_theme().set_mode_preference(next_pref, sys_dark);
        let _: bool = self
            .get_reduced_motion()
            .set_if_changed(clean.get_reduced_motion());
        let next_locale: AppLocale = resolve_effective_locale(clean.get_ui_locale());
        set_current_ui_locale(next_locale);
        let _: bool = self.get_active_locale().set_if_changed(next_locale);
        let auto_hide_enabled: bool = clean.get_auto_hide_chrome_on_scroll();
        let _: bool = self.get_user_preferences().set_if_changed(clean);
        if !auto_hide_enabled {
            self.reveal_chrome();
        }
        self.refresh_composer_telemetry();
        self.persist_unified_client_config();
        Context::notify_frame_needed();
    }

    /// Returns the reactively tracked resolved UI [`AppLocale`] (subscribes the active reactive observer).
    ///
    /// # Returns
    ///
    /// - `AppLocale` - Concrete resolved UI locale active for rendering.
    #[must_use]
    pub fn active_locale(&self) -> AppLocale {
        self.get_active_locale().get()
    }

    /// Returns the resolved UI [`AppLocale`] without creating a reactive subscription.
    ///
    /// # Returns
    ///
    /// - `AppLocale` - Concrete resolved UI locale active for rendering.
    #[must_use]
    pub fn active_locale_untracked(&self) -> AppLocale {
        self.get_active_locale().get_untracked()
    }

    /// Switches the user's preferred UI language (`Auto` or any concrete locale) live with zero restart and persists it atomically.
    ///
    /// # Arguments
    ///
    /// - `AppLocale` - Target locale preference (`AppLocale::Auto` tracks host OS system language).
    pub fn set_ui_locale(&self, locale: AppLocale) {
        let mut next: UserPreferences = self.get_user_preferences().get_untracked();
        if next.get_ui_locale() == locale {
            let resolved: AppLocale = resolve_effective_locale(locale);
            let _: bool = self.get_active_locale().set_if_changed(resolved);
            return;
        }
        let _: &mut UserPreferences = next.set_ui_locale(locale);
        self.update_preferences(next);
        let effective: AppLocale = resolve_effective_locale(locale);
        let notice: &str = t(effective, I18N_KEY_STATUS_LOCALE_UPDATED);
        let native: &str = locale_native_label(effective);
        self.push_log(LogLevel::Info, LOG_SRC_PREFS, format!("{notice}: {native}"));
    }

    /// Resets [`UserPreferences`] to clean defaults and persists them atomically.
    pub fn reset_preferences(&self) {
        self.update_preferences(UserPreferences::default());
        self.push_log(
            LogLevel::Info,
            LOG_SRC_PREFS,
            MSG_PREFS_RESET_DONE.to_string(),
        );
    }

    /// Updates the persisted Chat timeline [`ChatOutputLevel`] and immediately refreshes reactive Chat views.
    ///
    /// # Arguments
    ///
    /// - `ChatOutputLevel` - Target output display verbosity level.
    pub fn set_chat_output_level(&self, level: ChatOutputLevel) {
        let mut next: UserPreferences = self.get_user_preferences().get_untracked();
        if next.get_output_level() == level {
            return;
        }
        let _: &mut UserPreferences = next.set_output_level(level);
        self.update_preferences(next);
    }

    /// Cycles the persisted Chat timeline [`ChatOutputLevel`] (`FullProcess -> ToolCalls -> AiOnly -> FullProcess`) and returns the newly active level.
    ///
    /// # Returns
    ///
    /// - `ChatOutputLevel` - Newly active output display verbosity level.
    #[must_use]
    pub fn cycle_chat_output_level(&self) -> ChatOutputLevel {
        let current: ChatOutputLevel = self
            .get_user_preferences()
            .get_untracked()
            .get_output_level();
        let next_level: ChatOutputLevel = current.next();
        self.set_chat_output_level(next_level);
        next_level
    }

    /// Polls ONLY enabled background-tick plugins inside [`PluginRegistry`], returning `true` if any plugin updated state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one ticking plugin reported an update.
    pub fn poll_plugin_background_ticks(&self) -> bool {
        let now_ms: u64 = current_epoch_ms();
        if self.read_plugin_registry().next_tick_delay_ms(now_ms) != Some(0) {
            return false;
        }
        self.write_plugin_registry().poll_background_ticks(now_ms)
    }

    /// Returns the shortest millisecond wakeup delay across all enabled ticking plugins, or `None` for zero-wakeup idle sleep.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Next required plugin wakeup delay in milliseconds or `None` when idle.
    #[must_use]
    pub fn next_plugin_tick_delay_ms(&self) -> Option<u64> {
        let now_ms: u64 = current_epoch_ms();
        self.read_plugin_registry().next_tick_delay_ms(now_ms)
    }

    /// Registers the live LLM + tool-calling [`SubAgentWorkExecutor`] on the shared [`AsyncSubAgentScheduler`] so `subagent_spawn_async` and Swarm dispatches run real coordinated model turns instead of 0ms echo stubs.
    fn register_live_subagent_work_executor(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let bg_engine: AgentRuntimeEngine = self.get_engine().clone();
            let bg_blackboard: CoordinationBlackboard = self.coordination_blackboard();
            let bg_scheduler: AsyncSubAgentScheduler = self.subagent_scheduler();
            let Self {
                shared_config_export,
                ..
            } = self;
            let cfg_export_arc: Arc<RwLock<FullConfigTransferEnvelope>> =
                Arc::clone(shared_config_export);
            let sched_for_lookup: AsyncSubAgentScheduler = bg_scheduler.clone();
            bg_scheduler.set_work_executor(
                move |dispatch_req: SubAgentDispatchRequest,
                      cancel_flag: Arc<AtomicBool>|
                      -> Result<String, String> {
                    let envelope: FullConfigTransferEnvelope = cfg_export_arc
                        .try_read()
                        .map(|g: RwLockReadGuard<'_, FullConfigTransferEnvelope>| g.clone())
                        .unwrap_or_default();
                    let mut resolved_models: ModelConfigStore =
                        envelope.get_client_config().get_models().clone();
                    let vault: &SecretVaultStore = envelope.get_secrets();
                    for item in resolved_models.get_mut_profiles().iter_mut() {
                        let raw_key: String = item.get_api_key().clone();
                        let resolved: String = if let Some(secret_name) =
                            SecretVaultStore::parse_secret_ref(&raw_key)
                        {
                            vault
                                .get_secret(secret_name)
                                .unwrap_or_default()
                                .to_string()
                        } else {
                            raw_key
                        };
                        let _: &mut ModelProviderProfile = item.set_api_key(resolved);
                    }
                    let profile: SubAgentProfile = sched_for_lookup
                        .find_profile(dispatch_req.get_agent_name())
                        .unwrap_or_else(|| {
                            let mut fallback: SubAgentProfile = SubAgentProfile::new(
                                dispatch_req.get_agent_name().clone(),
                                dispatch_req.get_agent_name().clone(),
                                dispatch_req.get_role().clone(),
                                dispatch_req.get_workspace_mode(),
                                dispatch_req.get_read_only(),
                            );
                            let _: &mut SubAgentProfile = fallback
                                .set_model_profile_id(dispatch_req.get_model_profile_id().clone())
                                .set_system_prompt(dispatch_req.get_system_prompt().clone());
                            fallback.sanitized()
                        });
                    let charter: TaskCharter = TaskCharter::new(dispatch_req.get_brief().clone());
                    let contract: WorkContract =
                        CoordinationBlackboard::build_subagent_work_contract(
                            &profile,
                            &charter,
                            &bg_blackboard,
                            dispatch_req.get_agent_name(),
                            dispatch_req.get_brief(),
                            Vec::new(),
                        );
                    AsyncSubAgentScheduler::execute_work_contract(
                        &bg_engine,
                        &resolved_models,
                        &profile,
                        &contract,
                        &bg_blackboard,
                        &cancel_flag,
                    )
                    .map(|report: HandoverReport| report.render_compact_markdown())
                },
            );
        }
    }

    /// Opens an external OS URI or system settings deep-link (such as macOS Accessibility settings) using the native platform launcher.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target URI (`https://...`, `x-apple.systempreferences:...`, etc.).
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when launched or diagnostic error.
    pub fn open_external_url(&self, url: &str) -> Result<(), String> {
        let trimmed: &str = url.trim();
        if trimmed.is_empty() {
            return Err("URL must not be empty".to_string());
        }
        #[cfg(target_os = "macos")]
        {
            let _: Child = Command::new("open")
                .arg(trimmed)
                .spawn()
                .map_err(|err: io::Error| err.to_string())?;
            Ok(())
        }
        #[cfg(target_os = "linux")]
        {
            let _: Child = Command::new("xdg-open")
                .arg(trimmed)
                .spawn()
                .map_err(|err: io::Error| err.to_string())?;
            Ok(())
        }
        #[cfg(target_os = "windows")]
        {
            let _: Child = Command::new("cmd")
                .args(["/C", "start", "", trimmed])
                .spawn()
                .map_err(|err: io::Error| err.to_string())?;
            Ok(())
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
        {
            let _: &str = trimmed;
            Ok(())
        }
    }

    /// Executes a plugin slash command from Chat composer (emitting results into the active Chat conversation AND the plugin workbench).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw slash command string.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the command matched a registered plugin command.
    pub fn dispatch_plugin_command(&self, raw_input: &str) -> bool {
        self.dispatch_plugin_command_scoped(raw_input, true)
    }

    /// Executes a plugin slash command from a non-Chat workbench surface (Computer Use, Memory, DeepSearch, Replay, Evals, Plugins) updating ONLY the workbench output panel and runtime log — NEVER polluting Chat.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw plugin slash command string.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the command matched a registered plugin command.
    pub fn dispatch_plugin_command_in_workbench(&self, raw_input: &str) -> bool {
        self.dispatch_plugin_command_scoped(raw_input, false)
    }

    /// Routes a scoped plugin command status or error either to Chat (when `emit_to_chat`) or strictly to the owning workbench panel, status banner, and log.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional owning plugin identifier whose workbench output panel should display `blocks`.
    /// - `String` - Human-readable status or error message.
    /// - `Vec<DynamicUiBlock>` - Optional structured dynamic UI blocks accompanying `message`.
    /// - `bool` - Whether to append a turn into the active Chat timeline.
    fn emit_scoped_command_notice(
        &self,
        plugin_id: Option<&str>,
        message: String,
        blocks: Vec<DynamicUiBlock>,
        emit_to_chat: bool,
    ) {
        if emit_to_chat {
            self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, message, blocks);
            return;
        }
        if let Some(pid) = plugin_id {
            let wb_blocks: Vec<DynamicUiBlock> = if !blocks.is_empty() {
                blocks
            } else {
                vec![DynamicUiBlock::Callout {
                    title: pid.to_string(),
                    description: message.clone(),
                    tone: DynamicTone::Warning,
                }]
            };
            let mut map: BTreeMap<String, Vec<DynamicUiBlock>> =
                self.get_plugin_view_outputs().get_untracked();
            let _: Option<Vec<DynamicUiBlock>> = map.insert(pid.to_string(), wb_blocks);
            let _: bool = self.get_plugin_view_outputs().set(map);
        }
        let _: bool = self.get_status_banner().set_if_changed(message.clone());
        self.push_log(LogLevel::Info, LOG_SRC_EXEC, message);
    }

    /// Applies a completed [`PluginCommandResult`] to the owning plugin workbench and optionally appends it to Chat.
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning plugin identifier.
    /// - `PluginCommandResult` - Completed command result payload.
    /// - `bool` - Whether to append the output into the active Chat timeline.
    fn apply_plugin_command_outcome(
        &self,
        plugin_id: &str,
        res: PluginCommandResult,
        emit_to_chat: bool,
    ) {
        let md: String = if res.get_markdown().trim().is_empty() {
            MSG_PLUGIN_CMD_EMPTY.to_string()
        } else {
            res.get_markdown().clone()
        };
        let blocks: Vec<DynamicUiBlock> = res.get_blocks().clone();
        let wb_blocks: Vec<DynamicUiBlock> = if !blocks.is_empty() {
            blocks.clone()
        } else {
            vec![DynamicUiBlock::Callout {
                title: plugin_id.to_string(),
                description: md.clone(),
                tone: DynamicTone::Primary,
            }]
        };
        let mut map: BTreeMap<String, Vec<DynamicUiBlock>> =
            self.get_plugin_view_outputs().get_untracked();
        let _: Option<Vec<DynamicUiBlock>> = map.insert(plugin_id.to_string(), wb_blocks);
        let _: bool = self.get_plugin_view_outputs().set(map);
        if emit_to_chat {
            self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, md, blocks);
            if let Some(focus_id) = res.focus_view_id_ref() {
                self.select_plugin_view(focus_id);
            }
        } else {
            self.push_log(LogLevel::Info, LOG_SRC_EXEC, md);
        }
    }

    /// Non-blockingly drains completed off-thread computer-use accessibility command executions.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a completed computer-use command result was applied.
    pub fn poll_pending_computer_use(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let completed: Option<PendingComputerUseOutcome> = {
                let Self {
                    pending_computer_use_rx,
                    ..
                } = self;
                let mut slot: RefMut<'_, Option<Receiver<PendingComputerUseOutcome>>> =
                    pending_computer_use_rx.borrow_mut();
                match slot.as_ref() {
                    Some(rx) => match rx.try_recv() {
                        Ok(outcome) => {
                            *slot = None;
                            Some(outcome)
                        }
                        Err(TryRecvError::Empty) => None,
                        Err(TryRecvError::Disconnected) => {
                            *slot = None;
                            None
                        }
                    },
                    None => None,
                }
            };
            let Some((emit_to_chat, outcome)) = completed else {
                return false;
            };
            if let Some(res) = outcome {
                self.apply_plugin_command_outcome(
                    PLUGIN_ID_BUILTIN_COMPUTER_USE,
                    res,
                    emit_to_chat,
                );
                Context::notify_frame_needed();
                true
            } else {
                false
            }
        }
    }

    /// Internal scoped plugin command dispatcher controlling whether output is emitted into Chat (`emit_to_chat = true`) or strictly isolated to the owning plugin workbench (`emit_to_chat = false`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw slash command string.
    /// - `bool` - Whether to append an assistant message into the active Chat timeline.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when handled.
    fn dispatch_plugin_command_scoped(&self, raw_input: &str, emit_to_chat: bool) -> bool {
        let trimmed: &str = raw_input.trim();
        let mut parts: SplitWhitespace<'_> = trimmed.split_whitespace();
        let Some(raw_trigger) = parts.next() else {
            return false;
        };
        let trigger: String = PluginManifest::normalize_slash_trigger(raw_trigger);
        let args_text: String = trimmed
            .strip_prefix(raw_trigger)
            .unwrap_or("")
            .trim()
            .to_string();
        if trigger == CMD_PLUGINS_TRIGGER || trigger == CMD_PLUGIN_TRIGGER {
            let mut arg_iter: SplitWhitespace<'_> = args_text.split_whitespace();
            let subcmd: Option<&str> = arg_iter.next();
            let target_id: Option<&str> = arg_iter.next();
            match (subcmd, target_id) {
                (Some(sub), Some(pid)) if sub.eq_ignore_ascii_case(CMD_PLUGIN_ENABLE_SUBCMD) => {
                    let msg: String = match self.toggle_plugin(pid, true) {
                        Ok(()) => format!("Enabled plugin **{pid}**."),
                        Err(err) => err.summary(),
                    };
                    self.emit_scoped_command_notice(Some(pid), msg, Vec::new(), emit_to_chat);
                    return true;
                }
                (Some(sub), Some(pid)) if sub.eq_ignore_ascii_case(CMD_PLUGIN_DISABLE_SUBCMD) => {
                    let msg: String = match self.toggle_plugin(pid, false) {
                        Ok(()) => format!("Disabled plugin **{pid}**."),
                        Err(err) => err.summary(),
                    };
                    self.emit_scoped_command_notice(Some(pid), msg, Vec::new(), emit_to_chat);
                    return true;
                }
                _ => {
                    self.select_plugin_view(VIEW_ID_CORE_PLUGINS);
                    return true;
                }
            }
        }
        if trigger == CMD_PALETTE_TRIGGER {
            if self.is_plugin_enabled(PLUGIN_ID_BUILTIN_COMMAND_PALETTE) {
                self.push_overlay(OverlayLayer::CommandPalette);
            } else {
                let enable_cmd: String =
                    format!("{CMD_PLUGIN_ENABLE_PREFIX}{PLUGIN_ID_BUILTIN_COMMAND_PALETTE}");
                let block: DynamicUiBlock = DynamicUiBlock::ActionPanel {
                    title: MSG_PLUGIN_DISABLED_TITLE.to_string(),
                    subtitle: format!(
                        "Plugin '{PLUGIN_ID_BUILTIN_COMMAND_PALETTE}' is currently disabled."
                    ),
                    actions: vec![DynamicActionItem::new(
                        BTN_ENABLE_PLUGIN_NOW.to_string(),
                        enable_cmd,
                        DynamicButtonVariant::Primary,
                    )],
                };
                self.emit_scoped_command_notice(
                    Some(PLUGIN_ID_BUILTIN_COMMAND_PALETTE),
                    MSG_PALETTE_DISABLED.to_string(),
                    vec![block],
                    emit_to_chat,
                );
            }
            return true;
        }
        let lookup: CommandLookupOutcome = self.read_plugin_registry().lookup_command(&trigger);
        match lookup {
            CommandLookupOutcome::Disabled {
                plugin_id,
                plugin_name,
            } => {
                let enable_cmd: String = format!("{CMD_PLUGIN_ENABLE_PREFIX}{plugin_id}");
                let block: DynamicUiBlock = DynamicUiBlock::ActionPanel {
                    title: MSG_PLUGIN_DISABLED_TITLE.to_string(),
                    subtitle: format!(
                        "'{plugin_name}' ({plugin_id}) is disabled. Enable it to run `{trigger}`."
                    ),
                    actions: vec![DynamicActionItem::new(
                        BTN_ENABLE_PLUGIN_NOW.to_string(),
                        enable_cmd,
                        DynamicButtonVariant::Primary,
                    )],
                };
                self.emit_scoped_command_notice(
                    Some(&plugin_id),
                    format!("Plugin **{plugin_name}** (`{plugin_id}`) is currently disabled."),
                    vec![block],
                    emit_to_chat,
                );
                true
            }
            CommandLookupOutcome::Enabled { plugin_id } => {
                let is_direct_plugin: bool = plugin_id == PLUGIN_ID_BUILTIN_MEMORY
                    || plugin_id == PLUGIN_ID_BUILTIN_DEEPSEARCH
                    || plugin_id == PLUGIN_ID_BUILTIN_REPLAY
                    || plugin_id == PLUGIN_ID_BUILTIN_VOICE
                    || plugin_id == PLUGIN_ID_BUILTIN_COMPUTER_USE
                    || self.get_plugin_snapshots().get_untracked().iter().any(
                        |snap: &PluginStatusSnapshot| {
                            snap.get_manifest().get_id() == &plugin_id
                                && snap.get_manifest().is_external()
                        },
                    );
                if !is_direct_plugin {
                    return false;
                }
                let req: PluginCommandRequest =
                    PluginCommandRequest::new(trigger, args_text, trimmed.to_string());
                #[cfg(not(target_arch = "wasm32"))]
                if plugin_id == PLUGIN_ID_BUILTIN_COMPUTER_USE {
                    let perm_mode: PermissionMode =
                        self.get_permission_policy().get_untracked().get_mode();
                    let (tx, rx): (
                        Sender<PendingComputerUseOutcome>,
                        Receiver<PendingComputerUseOutcome>,
                    ) = channel();
                    {
                        let Self {
                            pending_computer_use_rx,
                            ..
                        } = self;
                        *pending_computer_use_rx.borrow_mut() = Some(rx);
                    }
                    let _: JoinHandle<()> = spawn(move || {
                        let outcome: Option<PluginCommandResult> =
                            ComputerUsePlugin::execute_command(&req, perm_mode);
                        let _: Result<(), SendError<PendingComputerUseOutcome>> =
                            tx.send((emit_to_chat, outcome));
                    });
                    return true;
                }
                let outcome: Option<PluginCommandResult> =
                    self.write_plugin_registry().dispatch_command(&req);
                if let Some(res) = outcome {
                    self.apply_plugin_command_outcome(&plugin_id, res, emit_to_chat);
                    true
                } else {
                    false
                }
            }
            CommandLookupOutcome::NotFound => false,
        }
    }

    /// Returns a cloned handle to the shared built-in [`VoiceEngineHandle`].
    ///
    /// # Returns
    ///
    /// - `VoiceEngineHandle` - Thread-safe voice runtime handle.
    #[must_use]
    pub fn voice_engine(&self) -> VoiceEngineHandle {
        let Self { voice_engine, .. } = self;
        voice_engine.clone()
    }

    /// Returns `(worker_count, submitted_count, completed_count)` telemetry from EUV's global [`ResourceIsolationPool`].
    ///
    /// # Returns
    ///
    /// - `(usize, u64, u64)` - Active worker count, submitted job count, and completed job count.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn voice_resource_pool_metrics(&self) -> (usize, u64, u64) {
        let pool: &ResourceIsolationPool = ResourceIsolationPool::global();
        let workers: usize = pool.worker_count();
        let submitted: u64 = pool.submitted_count();
        let completed: u64 = pool.completed_count();
        (workers, submitted, completed)
    }

    /// Returns `(0, 0, 0)` resource-pool telemetry on WebAssembly targets where execution is single-threaded.
    ///
    /// # Returns
    ///
    /// - `(usize, u64, u64)` - Zeroed pool telemetry tuple on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn voice_resource_pool_metrics(&self) -> (usize, u64, u64) {
        (0, 0, 0)
    }

    /// Mirrors a voice status, progress, or error notice into BOTH `voice_notice` (Chat toolbar) and `voice_studio_notice` (Voice Studio & Settings) so errors are never silently swallowed.
    ///
    /// # Arguments
    ///
    /// - `String` - Human-readable voice status or error message.
    pub fn set_voice_notice_unified(&self, msg: String) {
        let _: bool = self.get_voice_notice().set_if_changed(msg.clone());
        let _: bool = self.get_voice_studio_notice().set_if_changed(msg);
    }

    /// Resolves the active LLM provider's base URL and secret-resolved API key as fallback credentials for OpenAI-compatible voice synthesis and transcription.
    ///
    /// # Returns
    ///
    /// - `(String, String)` - `(base_url, resolved_api_key)` pair (empty strings when no active LLM profile exists).
    #[must_use]
    fn resolve_active_llm_voice_fallback(&self) -> (String, String) {
        let store: ModelConfigStore = self.get_model_store().get_untracked();
        let Some(profile) = store.active_profile() else {
            return (String::new(), String::new());
        };
        let base_url: String = profile.get_base_url().trim().to_string();
        let api_key: String = self.resolve_runtime_secret(profile.get_api_key());
        (base_url, api_key)
    }

    /// Returns a runtime copy of the active [`VoiceConfig`] with `{secret:...}` / `{env:...}` references resolved from the local secrets vault.
    ///
    /// # Returns
    ///
    /// - `VoiceConfig` - Runtime voice configuration ready for direct API synthesis/transcription.
    #[must_use]
    fn resolved_runtime_voice_config(&self) -> VoiceConfig {
        let mut cfg: VoiceConfig = self.get_voice_config().get_untracked().sanitized();
        let raw_key: String = cfg.get_api_key().clone();
        if !raw_key.trim().is_empty() {
            let resolved_key: String = self.resolve_runtime_secret(&raw_key);
            if !resolved_key.trim().is_empty() {
                let _: &mut VoiceConfig = cfg.set_api_key(resolved_key);
            }
        }
        cfg
    }

    /// Pushes the active LLM provider's base URL and resolved API key into [`VoiceEngineHandle`] as fallback credentials.
    fn sync_voice_engine_fallback_credentials(&self) {
        let (fallback_url, fallback_key): (String, String) =
            self.resolve_active_llm_voice_fallback();
        self.voice_engine()
            .set_fallback_llm_credentials(&fallback_url, &fallback_key);
    }

    /// Synchronizes the secret-resolved [`VoiceConfig`] and active LLM fallback credentials into [`VoiceEngineHandle`].
    fn sync_voice_engine_config_and_credentials(&self) {
        let resolved_cfg: VoiceConfig = self.resolved_runtime_voice_config();
        self.voice_engine().update_config(resolved_cfg);
        self.sync_voice_engine_fallback_credentials();
    }

    /// Sanitizes, persists, and activates an updated [`VoiceConfig`] live across the voice engine and UI signals.
    ///
    /// # Arguments
    ///
    /// - `VoiceConfig` - Updated voice engine configuration.
    pub fn update_voice_config(&self, cfg: VoiceConfig) {
        let clean: VoiceConfig = cfg.sanitized();
        let _: bool = self.get_voice_config().set_if_changed(clean);
        self.sync_voice_engine_config_and_credentials();
        self.persist_unified_client_config();
        self.refresh_voice_status();
    }

    /// Updates the custom OpenAI-compatible audio API base URL on [`VoiceConfig`] and persists through `config.json`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Audio API base URL (blank inherits active LLM provider).
    pub fn set_voice_api_base_url(&self, value: &str) {
        let mut cfg: VoiceConfig = self.get_voice_config().get_untracked();
        let _: &mut VoiceConfig = cfg.set_api_base_url(value.trim().to_string());
        self.update_voice_config(cfg);
    }

    /// Updates the custom OpenAI-compatible audio API key (or `{secret:...}` / `{env:...}` reference) on [`VoiceConfig`] and persists through `config.json` + `secrets.json`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Audio API key or secret reference (blank inherits active LLM provider).
    pub fn set_voice_api_key(&self, value: &str) {
        let mut cfg: VoiceConfig = self.get_voice_config().get_untracked();
        let _: &mut VoiceConfig = cfg.set_api_key(value.trim().to_string());
        self.update_voice_config(cfg);
    }

    /// Updates the OpenAI-compatible `/v1/audio/speech` model identifier on [`VoiceConfig`] and persists through `config.json`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Remote TTS model identifier (e.g. `tts-1`, `gpt-4o-mini-tts`).
    pub fn set_voice_api_tts_model(&self, value: &str) {
        let mut cfg: VoiceConfig = self.get_voice_config().get_untracked();
        let _: &mut VoiceConfig = cfg.set_api_tts_model(value.trim().to_string());
        self.update_voice_config(cfg);
    }

    /// Updates the OpenAI-compatible `/v1/audio/transcriptions` model identifier on [`VoiceConfig`] and persists through `config.json`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Remote STT model identifier (e.g. `whisper-1`).
    pub fn set_voice_api_stt_model(&self, value: &str) {
        let mut cfg: VoiceConfig = self.get_voice_config().get_untracked();
        let _: &mut VoiceConfig = cfg.set_api_stt_model(value.trim().to_string());
        self.update_voice_config(cfg);
    }

    /// Updates the preferred TTS speaker or voice name on [`VoiceConfig`] and persists through `config.json`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Preferred speaker/voice identifier (e.g. `alloy`, `nova`, or blank for default).
    pub fn set_voice_tts_voice_name(&self, value: &str) {
        let mut cfg: VoiceConfig = self.get_voice_config().get_untracked();
        let _: &mut VoiceConfig = cfg.set_tts_voice_name(value.trim().to_string());
        self.update_voice_config(cfg);
    }

    /// Updates the TTS speech playback rate multiplier (`0.5..=2.0`) on [`VoiceConfig`] and persists through `config.json`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Speech rate multiplier.
    pub fn set_voice_tts_rate(&self, rate: f32) {
        let safe_rate: f32 = if rate.is_finite() {
            AgentSafeSync::clamp_f32(rate, 0.5, 2.0)
        } else {
            1.0
        };
        let mut cfg: VoiceConfig = self.get_voice_config().get_untracked();
        let _: &mut VoiceConfig = cfg.set_tts_rate(safe_rate);
        self.update_voice_config(cfg);
    }

    /// Updates whether completed assistant replies are automatically read aloud and persists through `config.json`.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to enable auto-speak replies.
    pub fn set_voice_auto_speak_replies(&self, enabled: bool) {
        let mut cfg: VoiceConfig = self.get_voice_config().get_untracked();
        let _: &mut VoiceConfig = cfg.set_auto_speak_replies(enabled);
        self.update_voice_config(cfg);
    }

    /// Updates the preferred STT recognition BCP-47 language tag (`zh-CN`, `en-US`, or `auto`) and persists through `config.json`.
    ///
    /// # Arguments
    ///
    /// - `&str` - BCP-47 language tag.
    pub fn set_voice_stt_language(&self, language: &str) {
        let mut cfg: VoiceConfig = self.get_voice_config().get_untracked();
        let _: &mut VoiceConfig = cfg.set_stt_language(language.trim().to_string());
        self.update_voice_config(cfg);
    }

    /// Selects the active Text-to-Speech model by catalog identifier and persists the change.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target TTS model identifier from `VoiceEngineHandle::builtin_model_catalog()`.
    pub fn select_tts_model(&self, model_id: &str) {
        let trimmed: &str = model_id.trim();
        if trimmed.is_empty() {
            return;
        }
        let mut cfg: VoiceConfig = self.get_voice_config().get_untracked();
        let _: &mut VoiceConfig = cfg.set_active_tts_model_id(trimmed.to_string());
        self.update_voice_config(cfg);
        self.set_voice_notice_unified(format!("Active TTS model set to {trimmed}."));
    }

    /// Selects the active Speech-to-Text model by catalog identifier and persists the change.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target STT model identifier from `VoiceEngineHandle::builtin_model_catalog()`.
    pub fn select_stt_model(&self, model_id: &str) {
        let trimmed: &str = model_id.trim();
        if trimmed.is_empty() {
            return;
        }
        let mut cfg: VoiceConfig = self.get_voice_config().get_untracked();
        let _: &mut VoiceConfig = cfg.set_active_stt_model_id(trimmed.to_string());
        self.update_voice_config(cfg);
        self.set_voice_notice_unified(format!("Active STT model set to {trimmed}."));
    }

    /// Refreshes reactive voice status, runner availability, speaking flag, recording flag, and Voice Call readiness from the live voice engine.
    pub fn refresh_voice_status(&self) {
        self.voice_engine().refresh_runners();
        let snap: VoiceEngineStatus = self.voice_engine().status();
        let speaking_now: bool = {
            #[cfg(target_arch = "wasm32")]
            {
                web_tts_is_speaking()
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                snap.get_is_speaking()
            }
        };
        let _: bool = self.get_voice_is_speaking().set_if_changed(speaking_now);
        if !speaking_now {
            let _: bool = self.get_speaking_message_id().set_if_changed(None);
        }
        let _: bool = self
            .get_voice_is_recording()
            .set_if_changed(snap.get_is_recording());
        let _: bool = self.get_voice_status().set_if_changed(snap);
        self.sync_voice_call_snapshot();
    }

    /// Immediately stops any in-progress TTS playback (alias for `stop_voice_speaking`) and clears the active read-aloud message indicator.
    pub fn stop_speaking(&self) {
        self.stop_voice_speaking();
    }

    /// Immediately stops any in-progress TTS playback and refreshes live status signals.
    pub fn stop_voice_speaking(&self) {
        {
            let Self {
                voice_tts_generation,
                ..
            } = self;
            let next_gen: u64 = voice_tts_generation.get().wrapping_add(1);
            voice_tts_generation.set(next_gen);
        }
        #[cfg(target_arch = "wasm32")]
        {
            web_tts_stop();
        }
        self.voice_engine().stop_speaking();
        let _: bool = self.get_voice_busy().set_if_changed(false);
        let _: bool = self.get_voice_is_speaking().set_if_changed(false);
        let _: bool = self.get_speaking_message_id().set_if_changed(None);
        self.set_voice_notice_unified(MSG_VOICE_STOPPED.to_string());
        self.refresh_voice_status();
    }

    /// Resolves the live displayed assistant response prose ready for speech playback (preferring active streaming output, then latest model reply over client command notices).
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Sanitized spoken prose matching the currently displayed assistant response.
    #[must_use]
    pub fn latest_speakable_assistant_text(&self) -> Option<String> {
        let live_stream: String = self.get_streaming_msg_content().get_untracked();
        if !live_stream.trim().is_empty() {
            let cleaned_stream: String =
                VoiceEngineHandle::prepare_spoken_response_text(&live_stream);
            if !cleaned_stream.is_empty() {
                return Some(cleaned_stream);
            }
        }
        let messages: Vec<ChatMessageData> = self.get_chat_messages().get_untracked();
        for msg in messages.iter().rev() {
            if msg.get_role() != ChatRole::Assistant
                || msg.get_author().as_str() == CHAT_AUTHOR_CLIENT
            {
                continue;
            }
            let cleaned: String =
                VoiceEngineHandle::prepare_spoken_response_text(msg.get_content());
            if !cleaned.is_empty() {
                return Some(cleaned);
            }
        }
        for msg in messages.iter().rev() {
            if msg.get_role() != ChatRole::Assistant {
                continue;
            }
            let cleaned: String =
                VoiceEngineHandle::prepare_spoken_response_text(msg.get_content());
            if !cleaned.is_empty() {
                return Some(cleaned);
            }
        }
        None
    }

    /// Speaks the live latest displayed assistant response aloud, or surfaces a concise notice when no speakable response exists yet.
    pub fn speak_latest_assistant_reply(&self) {
        if let Some(spoken_text) = self.latest_speakable_assistant_text() {
            self.speak_text_now(&spoken_text);
        } else {
            self.set_voice_notice_unified(MSG_VOICE_NO_REPLY_TO_SPEAK.to_string());
        }
    }

    /// Speaks a specific chat message aloud and tracks its `message_id` in `speaking_message_id` for per-message Read Aloud UI state.
    ///
    /// # Arguments
    ///
    /// - `&str` - Chat message identifier being read aloud.
    /// - `&str` - UTF-8 message content to synthesize and play aloud.
    pub fn speak_message_now(&self, message_id: &str, text: &str) {
        let tracked_id: Option<String> = if message_id.trim().is_empty() {
            None
        } else {
            Some(message_id.to_string())
        };
        self.speak_text_internal(text, tracked_id);
    }

    /// Toggles per-message Read Aloud: stops speech if `message_id` is currently being spoken, otherwise begins reading `text` aloud.
    ///
    /// # Arguments
    ///
    /// - `&str` - Chat message identifier to toggle.
    /// - `&str` - UTF-8 message content to read aloud when starting.
    pub fn toggle_speak_message(&self, message_id: &str, text: &str) {
        let same_active: bool = self.get_voice_is_speaking().get_untracked()
            && self.get_speaking_message_id().get_untracked().as_deref() == Some(message_id);
        if same_active {
            self.stop_speaking();
        } else {
            self.speak_message_now(message_id, text);
        }
    }

    /// Speaks `text` asynchronously across Native and WebAssembly without blocking the UI frame loop, mirroring progress and errors to both Chat and Voice Studio notices.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text to synthesize and play aloud.
    pub fn speak_text_now(&self, text: &str) {
        self.speak_text_internal(text, None);
    }

    /// Internal cross-platform TTS dispatcher tracking an optional originating `message_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text to synthesize and play aloud.
    /// - `Option<String>` - Optional originating assistant message identifier.
    #[cfg(not(target_arch = "wasm32"))]
    fn speak_text_internal(&self, text: &str, message_id: Option<String>) {
        let spoken: String = VoiceEngineHandle::prepare_spoken_response_text(text);
        if spoken.is_empty() {
            let _: bool = self.get_speaking_message_id().set_if_changed(None);
            self.set_voice_notice_unified(MSG_VOICE_NO_REPLY_TO_SPEAK.to_string());
            return;
        }
        self.sync_voice_engine_config_and_credentials();
        let (fallback_base_url, fallback_api_key): (String, String) =
            self.resolve_active_llm_voice_fallback();
        let engine: VoiceEngineHandle = self.voice_engine();
        engine.stop_speaking();
        let tts_gen: u64 = {
            let Self {
                voice_tts_generation,
                ..
            } = self;
            let next_gen: u64 = voice_tts_generation.get().wrapping_add(1);
            voice_tts_generation.set(next_gen);
            next_gen
        };
        let active_tts_id: String = engine.config().get_active_tts_model_id().clone();
        #[cfg(any(target_os = "android", target_os = "ios"))]
        let needs_auto_setup: bool = false;
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let needs_auto_setup: bool = {
            let is_non_builtin: bool = active_tts_id.as_str() != VOICE_MODEL_ID_API_TTS
                && active_tts_id.as_str() != VOICE_MODEL_ID_SYSTEM_NATIVE;
            is_non_builtin && !engine.is_active_tts_ready()
        };
        let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
        {
            let Self {
                pending_voice_rxs, ..
            } = self;
            pending_voice_rxs.borrow_mut().push(rx);
        }
        let _: bool = self.get_voice_busy().set_if_changed(true);
        let _: bool = self.get_voice_is_speaking().set_if_changed(true);
        let _: bool = self.get_speaking_message_id().set_if_changed(message_id);
        let initial_notice: &str = if needs_auto_setup {
            MSG_VOICE_AUTO_SETUP
        } else {
            MSG_VOICE_SPEAKING_STARTING
        };
        if needs_auto_setup {
            {
                let Self {
                    active_voice_downloads,
                    ..
                } = self;
                let _: bool = active_voice_downloads
                    .borrow_mut()
                    .insert(active_tts_id.clone());
            }
            let _: bool = self
                .get_voice_downloading_model_id()
                .set_if_changed(Some(active_tts_id.clone()));
            let _: bool = self
                .get_voice_download_progress()
                .set_if_changed(MSG_VOICE_AUTO_SETUP.to_string());
        }
        self.set_voice_notice_unified(initial_notice.to_string());
        let expected_engine_gen: u64 = engine.playback_generation();
        ResourceIsolationPool::global().submit(ResourcePriority::Media, move || {
            let mut setup_warn: Option<String> = None;
            if needs_auto_setup {
                let model_for_cb: String = active_tts_id.clone();
                let tx_prog: Sender<VoiceAsyncEvent> = tx.clone();
                let mut last_emit: Option<Instant> = None;
                let mut last_stage: String = String::new();
                let setup_res: Result<PathBuf, String> = engine.download_model_with_progress(
                    &active_tts_id,
                    true,
                    &mut |done: u64, total: Option<u64>, stage: &str| {
                        if !should_emit_voice_download_progress(
                            Instant::now(),
                            &mut last_emit,
                            &mut last_stage,
                            done,
                            total,
                            stage,
                        ) {
                            return;
                        }
                        let caption: String = format_download_progress_label(done, total, stage);
                        let _: Result<(), SendError<VoiceAsyncEvent>> =
                            tx_prog.send(VoiceAsyncEvent::DownloadProgress {
                                model_id: model_for_cb.clone(),
                                message: caption,
                            });
                    },
                );
                if let Err(setup_err) = setup_res {
                    setup_warn = Some(format!("auto-setup {active_tts_id} failed: {setup_err}"));
                }
            }
            if engine.playback_generation() != expected_engine_gen {
                let _: Result<(), SendError<VoiceAsyncEvent>> =
                    tx.send(VoiceAsyncEvent::SynthesisFinished {
                        generation: tts_gen,
                        outcome: Ok(VoiceSynthesisResult::new(
                            active_tts_id,
                            String::new(),
                            String::new(),
                            0,
                            String::new(),
                            false,
                        )),
                    });
                return;
            }
            let use_remote_fallback: bool = active_tts_id.as_str() == VOICE_MODEL_ID_API_TTS;
            let fallback_url_opt: Option<&str> =
                if !use_remote_fallback || fallback_base_url.trim().is_empty() {
                    None
                } else {
                    Some(fallback_base_url.as_str())
                };
            let fallback_key_opt: Option<&str> =
                if !use_remote_fallback || fallback_api_key.trim().is_empty() {
                    None
                } else {
                    Some(fallback_api_key.as_str())
                };
            let outcome: Result<VoiceSynthesisResult, String> = engine
                .speak_text_with_fallback(&spoken, fallback_url_opt, fallback_key_opt)
                .map_err(|speak_err: String| {
                    if let Some(warn) = setup_warn {
                        format!("{speak_err} ({warn})")
                    } else {
                        speak_err
                    }
                });
            let _: Result<(), SendError<VoiceAsyncEvent>> =
                tx.send(VoiceAsyncEvent::SynthesisFinished {
                    generation: tts_gen,
                    outcome,
                });
        });
    }

    /// Internal WebAssembly TTS dispatcher using browser `speechSynthesis` or OpenAI-compatible `/v1/audio/speech` + Web Audio unlock.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text to synthesize and play aloud.
    /// - `Option<String>` - Optional originating assistant message identifier.
    #[cfg(target_arch = "wasm32")]
    fn speak_text_internal(&self, text: &str, message_id: Option<String>) {
        let spoken: String = VoiceEngineHandle::prepare_spoken_response_text(text);
        if spoken.is_empty() {
            let _: bool = self.get_speaking_message_id().set_if_changed(None);
            self.set_voice_notice_unified(MSG_VOICE_NO_REPLY_TO_SPEAK.to_string());
            return;
        }
        web_tts_unlock_audio();
        let resolved_cfg: VoiceConfig = self.resolved_runtime_voice_config();
        let (fallback_base_url, fallback_api_key): (String, String) =
            self.resolve_active_llm_voice_fallback();
        let _: bool = self.get_voice_busy().set_if_changed(true);
        let _: bool = self.get_voice_is_speaking().set_if_changed(true);
        let _: bool = self.get_speaking_message_id().set_if_changed(message_id);
        self.set_voice_notice_unified(MSG_VOICE_SPEAKING_STARTING.to_string());
        let st_cb: Self = self.clone();
        web_tts_speak(
            &spoken,
            &resolved_cfg,
            &fallback_base_url,
            &fallback_api_key,
            move |is_speaking: bool, notice: Option<String>| {
                let _: bool = st_cb.get_voice_busy().set_if_changed(false);
                let _: bool = st_cb.get_voice_is_speaking().set_if_changed(is_speaking);
                if !is_speaking {
                    let _: bool = st_cb.get_speaking_message_id().set_if_changed(None);
                }
                if let Some(msg) = notice {
                    st_cb.set_voice_notice_unified(msg);
                }
                Context::notify_frame_needed();
            },
        );
    }

    /// Starts live 16 kHz microphone dictation idempotently when currently idle (used by Push-to-Talk pointer hold), automatically stopping any active TTS playback for clean barge-in.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn start_voice_recording(&self) {
        if self.get_voice_is_speaking().get_untracked() || self.voice_engine().is_speaking() {
            self.stop_voice_speaking();
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            if self.get_voice_is_recording().get_untracked() {
                return;
            }
            let stamp: u64 = current_epoch_ms();
            let wav_dir: PathBuf = self
                .active_persistent_home_dir()
                .unwrap_or_else(|| self.get_engine().workspace_root())
                .join("voice-tmp");
            let _: Result<(), io::Error> = fs::create_dir_all(&wav_dir);
            let wav_path: PathBuf = wav_dir.join(format!("ptt-{stamp}.wav"));
            let wav_str: String = wav_path.display().to_string();
            if SystemCapabilities::dispatch_native_action(
                NATIVE_ACTION_MIC_RECORD_START,
                &wav_str,
                "",
            ) {
                let Self {
                    mobile_mic_wav_path,
                    ..
                } = self;
                *mobile_mic_wav_path.borrow_mut() = Some(wav_path);
                let _: bool = self.get_voice_is_recording().set_if_changed(true);
                let loc: AppLocale = self.active_locale_untracked();
                let _: bool = self
                    .get_voice_notice()
                    .set(t(loc, I18N_KEY_VOICE_RECORDING_HOLD).to_string());
                return;
            }
        }
        let engine: VoiceEngineHandle = self.voice_engine();
        if engine.is_recording() || self.get_voice_is_recording().get_untracked() {
            return;
        }
        match engine.start_mic_recording() {
            Ok(_) => {
                let _: bool = self.get_voice_is_recording().set_if_changed(true);
                let loc: AppLocale = self.active_locale_untracked();
                let _: bool = self
                    .get_voice_notice()
                    .set(t(loc, I18N_KEY_VOICE_RECORDING_HOLD).to_string());
                self.refresh_voice_status();
            }
            Err(err) => {
                let msg: String = format!("Microphone error: {err}");
                let _: bool = self.get_voice_is_recording().set_if_changed(false);
                let _: bool = self.get_voice_notice().set(msg);
                self.push_log(LogLevel::Error, LOG_SRC_VOICE, err);
                self.refresh_voice_status();
            }
        }
    }

    /// WebAssembly stub for `start_voice_recording`.
    #[cfg(target_arch = "wasm32")]
    pub fn start_voice_recording(&self) {
        let _: bool = self
            .get_voice_notice()
            .set(MSG_VOICE_WASM_UNAVAILABLE.to_string());
    }

    /// Stops active microphone dictation idempotently and launches asynchronous STT transcription into `composer_draft` (used by Push-to-Talk pointer release or cancel).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn stop_voice_recording(&self) {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let mobile_wav_opt: Option<PathBuf> = {
                let Self {
                    mobile_mic_wav_path,
                    ..
                } = self;
                mobile_mic_wav_path.borrow_mut().take()
            };
            if let Some(wav_path) = mobile_wav_opt {
                let _: bool = SystemCapabilities::dispatch_native_action(
                    NATIVE_ACTION_MIC_RECORD_STOP,
                    "",
                    "",
                );
                self.sync_voice_engine_config_and_credentials();
                let stt_gen: u64 = {
                    let Self {
                        voice_stt_generation,
                        ..
                    } = self;
                    let next_gen: u64 = voice_stt_generation.get().wrapping_add(1);
                    voice_stt_generation.set(next_gen);
                    next_gen
                };
                let engine: VoiceEngineHandle = self.voice_engine();
                let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
                {
                    let Self {
                        pending_voice_rxs, ..
                    } = self;
                    pending_voice_rxs.borrow_mut().push(rx);
                }
                let _: bool = self.get_voice_is_recording().set_if_changed(false);
                let _: bool = self.get_voice_busy().set_if_changed(true);
                let _: bool = self
                    .get_voice_notice()
                    .set(MSG_VOICE_TRANSCRIBING.to_string());
                ResourceIsolationPool::global().submit(ResourcePriority::Media, move || {
                    let mut prev_len: u64 = 0;
                    for _ in 0..16 {
                        let cur_len: u64 = fs::metadata(&wav_path)
                            .map(|meta: Metadata| meta.len())
                            .unwrap_or(0);
                        if cur_len > 44 && cur_len == prev_len {
                            break;
                        }
                        prev_len = cur_len;
                        sleep(Duration::from_millis(25));
                    }
                    let outcome: Result<VoiceTranscriptionResult, String> =
                        engine.transcribe_audio_file(&wav_path);
                    let _: Result<(), io::Error> = fs::remove_file(&wav_path);
                    let _: Result<(), SendError<VoiceAsyncEvent>> =
                        tx.send(VoiceAsyncEvent::TranscriptionFinished {
                            generation: stt_gen,
                            outcome,
                            apply_to_composer: true,
                        });
                });
                return;
            }
        }
        let engine: VoiceEngineHandle = self.voice_engine();
        if !engine.is_recording() && !self.get_voice_is_recording().get_untracked() {
            return;
        }
        self.sync_voice_engine_config_and_credentials();
        let stt_gen: u64 = {
            let Self {
                voice_stt_generation,
                ..
            } = self;
            let next_gen: u64 = voice_stt_generation.get().wrapping_add(1);
            voice_stt_generation.set(next_gen);
            next_gen
        };
        let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
        {
            let Self {
                pending_voice_rxs, ..
            } = self;
            pending_voice_rxs.borrow_mut().push(rx);
        }
        let _: bool = self.get_voice_is_recording().set_if_changed(false);
        let _: bool = self.get_voice_busy().set_if_changed(true);
        let _: bool = self
            .get_voice_notice()
            .set(MSG_VOICE_TRANSCRIBING.to_string());
        ResourceIsolationPool::global().submit(ResourcePriority::Media, move || {
            let outcome: Result<VoiceTranscriptionResult, String> =
                engine.stop_mic_recording_and_transcribe();
            let _: Result<(), SendError<VoiceAsyncEvent>> =
                tx.send(VoiceAsyncEvent::TranscriptionFinished {
                    generation: stt_gen,
                    outcome,
                    apply_to_composer: true,
                });
        });
    }

    /// WebAssembly stub for `stop_voice_recording`.
    #[cfg(target_arch = "wasm32")]
    pub fn stop_voice_recording(&self) {}

    /// Toggles live microphone dictation: starts 16 kHz capture when idle, or stops and transcribes asynchronously into `composer_draft`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn toggle_voice_recording(&self) {
        let engine: VoiceEngineHandle = self.voice_engine();
        if engine.is_recording() || self.get_voice_is_recording().get_untracked() {
            self.stop_voice_recording();
        } else {
            self.start_voice_recording();
        }
    }

    /// WebAssembly stub for `toggle_voice_recording`.
    #[cfg(target_arch = "wasm32")]
    pub fn toggle_voice_recording(&self) {
        self.start_voice_recording();
    }

    /// Transcribes a local audio file asynchronously on a background worker thread and places the transcript into `composer_draft`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Local audio file path (`.wav`, `.mp3`, `.m4a`).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn transcribe_voice_file_async(&self, audio_path: &str) {
        let trimmed: String = audio_path.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        self.sync_voice_engine_config_and_credentials();
        let stt_gen: u64 = {
            let Self {
                voice_stt_generation,
                ..
            } = self;
            let next_gen: u64 = voice_stt_generation.get().wrapping_add(1);
            voice_stt_generation.set(next_gen);
            next_gen
        };
        let engine: VoiceEngineHandle = self.voice_engine();
        let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
        {
            let Self {
                pending_voice_rxs, ..
            } = self;
            pending_voice_rxs.borrow_mut().push(rx);
        }
        let _: bool = self.get_voice_busy().set_if_changed(true);
        let msg: String = format!("Transcribing {trimmed}…");
        let _: bool = self.get_voice_studio_notice().set(msg);
        ResourceIsolationPool::global().submit(ResourcePriority::Media, move || {
            let outcome: Result<VoiceTranscriptionResult, String> =
                engine.transcribe_audio_file(Path::new(&trimmed));
            let _: Result<(), _> = tx.send(VoiceAsyncEvent::TranscriptionFinished {
                generation: stt_gen,
                outcome,
                apply_to_composer: true,
            });
        });
    }

    /// WebAssembly stub for `transcribe_voice_file_async`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored audio path on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    pub fn transcribe_voice_file_async(&self, audio_path: &str) {
        let _: &str = audio_path;
        let _: bool = self
            .get_voice_studio_notice()
            .set(MSG_VOICE_WASM_UNAVAILABLE.to_string());
    }

    /// Installs the portable cross-platform `sherpa-onnx` voice runtime asynchronously without freezing the UI thread.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn install_voice_runtime_async(&self) {
        let inserted: bool = {
            let Self {
                active_voice_downloads,
                ..
            } = self;
            active_voice_downloads
                .borrow_mut()
                .insert(VOICE_RUNTIME_DOWNLOAD_KEY.to_string())
        };
        if !inserted {
            let _: bool = self
                .get_voice_studio_notice()
                .set(MSG_VOICE_ALREADY_DOWNLOADING.to_string());
            return;
        }
        let engine: VoiceEngineHandle = self.voice_engine();
        let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
        {
            let Self {
                pending_voice_rxs, ..
            } = self;
            pending_voice_rxs.borrow_mut().push(rx);
        }
        let _: bool = self.get_voice_busy().set_if_changed(true);
        let _: bool = self
            .get_voice_downloading_model_id()
            .set_if_changed(Some(VOICE_RUNTIME_DOWNLOAD_KEY.to_string()));
        let _: bool = self
            .get_voice_download_progress()
            .set_if_changed(MSG_VOICE_AUTO_SETUP.to_string());
        let _: bool = self
            .get_voice_studio_notice()
            .set(MSG_VOICE_DOWNLOADING_RUNTIME.to_string());
        self.sync_voice_call_snapshot();
        ResourceIsolationPool::global().submit(ResourcePriority::Background, move || {
            let tx_prog: Sender<VoiceAsyncEvent> = tx.clone();
            let mut last_emit: Option<Instant> = None;
            let mut last_stage: String = String::new();
            let outcome: Result<PathBuf, String> = engine.ensure_runner_installed_with_progress(
                &mut |done: u64, total: Option<u64>, stage: &str| {
                    if !should_emit_voice_download_progress(
                        Instant::now(),
                        &mut last_emit,
                        &mut last_stage,
                        done,
                        total,
                        stage,
                    ) {
                        return;
                    }
                    let caption: String = format_download_progress_label(done, total, stage);
                    let _: Result<(), _> = tx_prog.send(VoiceAsyncEvent::DownloadProgress {
                        model_id: VOICE_RUNTIME_DOWNLOAD_KEY.to_string(),
                        message: caption,
                    });
                },
            );
            let _: Result<(), _> = tx.send(VoiceAsyncEvent::RuntimeInstallFinished(outcome));
        });
    }

    /// WebAssembly stub for `install_voice_runtime_async`.
    #[cfg(target_arch = "wasm32")]
    pub fn install_voice_runtime_async(&self) {
        let _: bool = self
            .get_voice_studio_notice()
            .set(MSG_VOICE_WASM_UNAVAILABLE.to_string());
    }

    /// Downloads a local neural voice model (plus the portable `sherpa-onnx` runner if missing) asynchronously with live progress updates and zero UI freeze.
    ///
    /// # Arguments
    ///
    /// - `&str` - Catalog voice model identifier (e.g. `piper-zh-huayan`, `kokoro-v1.0-multi`, `sensevoice-small-onnx`).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn download_voice_model_async(&self, model_id: &str) {
        let owned_id: String = model_id.trim().to_string();
        if owned_id.is_empty() {
            return;
        }
        let inserted: bool = {
            let Self {
                active_voice_downloads,
                ..
            } = self;
            active_voice_downloads.borrow_mut().insert(owned_id.clone())
        };
        if !inserted {
            let _: bool = self
                .get_voice_studio_notice()
                .set(MSG_VOICE_ALREADY_DOWNLOADING.to_string());
            return;
        }
        let engine: VoiceEngineHandle = self.voice_engine();
        let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
        {
            let Self {
                pending_voice_rxs, ..
            } = self;
            pending_voice_rxs.borrow_mut().push(rx);
        }
        let _: bool = self.get_voice_busy().set_if_changed(true);
        let _: bool = self
            .get_voice_downloading_model_id()
            .set_if_changed(Some(owned_id.clone()));
        let start_msg: String = format!("Downloading {owned_id}…");
        let _: bool = self
            .get_voice_download_progress()
            .set_if_changed(start_msg.clone());
        let _: bool = self.get_voice_studio_notice().set(start_msg);
        self.sync_voice_call_snapshot();
        let worker: VoiceDownloadWorker = VoiceDownloadWorker::new(voice_model_download_begin());
        ResourceIsolationPool::global().submit(ResourcePriority::Background, move || {
            let model_for_cb: String = owned_id.clone();
            let tx_prog: Sender<VoiceAsyncEvent> = tx.clone();
            let mut last_emit: Option<Instant> = None;
            let mut last_stage: String = String::new();
            let outcome: Result<PathBuf, String> = engine.download_model_with_progress(
                &owned_id,
                true,
                &mut |done: u64, total: Option<u64>, stage: &str| {
                    if !should_emit_voice_download_progress(
                        Instant::now(),
                        &mut last_emit,
                        &mut last_stage,
                        done,
                        total,
                        stage,
                    ) {
                        return;
                    }
                    let caption: String = format_download_progress_label(done, total, stage);
                    let _: Result<(), _> = tx_prog.send(VoiceAsyncEvent::DownloadProgress {
                        model_id: model_for_cb.clone(),
                        message: caption,
                    });
                },
            );
            drop(worker);
            let _: Result<(), _> = tx.send(VoiceAsyncEvent::ModelDownloadFinished {
                model_id: owned_id,
                outcome,
            });
        });
    }

    /// WebAssembly stub for `download_voice_model_async`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored model ID on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    pub fn download_voice_model_async(&self, model_id: &str) {
        let _: &str = model_id;
        let _: bool = self
            .get_voice_studio_notice()
            .set(MSG_VOICE_WASM_UNAVAILABLE.to_string());
    }

    /// Non-blockingly drains all queued background voice, download-progress, and model-probe events and refreshes live playback/recording flags.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when any voice or model state changed during this poll tick.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn poll_voice_events(&self) -> bool {
        let mut drained: Vec<VoiceAsyncEvent> = Vec::new();
        let remaining_channels: usize = {
            let Self {
                pending_voice_rxs, ..
            } = self;
            let mut list: RefMut<'_, Vec<Receiver<VoiceAsyncEvent>>> =
                pending_voice_rxs.borrow_mut();
            let mut keep: Vec<Receiver<VoiceAsyncEvent>> = Vec::with_capacity(list.len());
            for rx in list.drain(..) {
                let mut channel_open: bool = true;
                loop {
                    match rx.try_recv() {
                        Ok(ev) => drained.push(ev),
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            channel_open = false;
                            break;
                        }
                    }
                }
                if channel_open {
                    keep.push(rx);
                }
            }
            *list = keep;
            list.len()
        };
        let pinned_id: Option<String> = self.get_voice_downloading_model_id().get_untracked();
        let mut structural_changed: bool = false;
        let mut pinned_progress: Option<String> = None;
        let mut latest_progress: Option<(String, String)> = None;
        for ev in drained.into_iter() {
            if !matches!(&ev, VoiceAsyncEvent::DownloadProgress { .. }) {
                structural_changed = true;
            }
            match ev {
                VoiceAsyncEvent::DownloadProgress { model_id, message } => {
                    if pinned_id.as_deref() == Some(model_id.as_str()) {
                        pinned_progress = Some(message.clone());
                    }
                    latest_progress = Some((model_id, message));
                }
                VoiceAsyncEvent::RuntimeInstallFinished(Ok(bin_path)) => {
                    let remaining_dl: Option<String> = {
                        let Self {
                            active_voice_downloads,
                            ..
                        } = self;
                        let mut set: RefMut<'_, BTreeSet<String>> =
                            active_voice_downloads.borrow_mut();
                        let _: bool = set.remove(VOICE_RUNTIME_DOWNLOAD_KEY);
                        set.iter().next().cloned()
                    };
                    let _: bool = self
                        .get_voice_downloading_model_id()
                        .set_if_changed(remaining_dl.clone());
                    if remaining_dl.is_none() {
                        let _: bool = self
                            .get_voice_download_progress()
                            .set_if_changed(String::new());
                    }
                    let msg: String = format!(
                        "Installed portable voice runtime at {}.",
                        bin_path.display()
                    );
                    self.set_voice_notice_unified(msg.clone());
                    self.push_log(LogLevel::Info, LOG_SRC_VOICE, msg);
                }
                VoiceAsyncEvent::RuntimeInstallFinished(Err(err)) => {
                    let remaining_dl: Option<String> = {
                        let Self {
                            active_voice_downloads,
                            ..
                        } = self;
                        let mut set: RefMut<'_, BTreeSet<String>> =
                            active_voice_downloads.borrow_mut();
                        let _: bool = set.remove(VOICE_RUNTIME_DOWNLOAD_KEY);
                        set.iter().next().cloned()
                    };
                    let _: bool = self
                        .get_voice_downloading_model_id()
                        .set_if_changed(remaining_dl.clone());
                    if remaining_dl.is_none() {
                        let _: bool = self
                            .get_voice_download_progress()
                            .set_if_changed(String::new());
                    }
                    let msg: String = format!("Voice runtime install failed: {err}");
                    self.set_voice_notice_unified(msg);
                    self.push_log(LogLevel::Error, LOG_SRC_VOICE, err);
                }
                VoiceAsyncEvent::SynthesisFinished {
                    generation,
                    outcome: Ok(res),
                } => {
                    let remaining_dl: Option<String> = {
                        let Self {
                            active_voice_downloads,
                            ..
                        } = self;
                        let mut set: RefMut<'_, BTreeSet<String>> =
                            active_voice_downloads.borrow_mut();
                        let _: bool = set.remove(res.get_model_id().as_str());
                        set.iter().next().cloned()
                    };
                    let _: bool = self
                        .get_voice_downloading_model_id()
                        .set_if_changed(remaining_dl.clone());
                    if remaining_dl.is_none() {
                        let _: bool = self
                            .get_voice_download_progress()
                            .set_if_changed(String::new());
                    }
                    let cur_gen: u64 = {
                        let Self {
                            voice_tts_generation,
                            ..
                        } = self;
                        voice_tts_generation.get()
                    };
                    if generation != cur_gen || !res.get_playing() {
                        continue;
                    }
                    let msg: String = format!(
                        "Speaking with {} ({}).",
                        res.get_model_id(),
                        res.get_backend_label()
                    );
                    self.set_voice_notice_unified(msg);
                    self.push_log(
                        LogLevel::Info,
                        LOG_SRC_VOICE,
                        format!(
                            "TTS started ({}, {}ms)",
                            res.get_backend_label(),
                            res.get_duration_ms()
                        ),
                    );
                }
                VoiceAsyncEvent::SynthesisFinished {
                    generation,
                    outcome: Err(err),
                } => {
                    let cur_gen: u64 = {
                        let Self {
                            voice_tts_generation,
                            ..
                        } = self;
                        voice_tts_generation.get()
                    };
                    if generation != cur_gen {
                        continue;
                    }
                    let remaining_dl: Option<String> = {
                        let Self {
                            active_voice_downloads,
                            ..
                        } = self;
                        active_voice_downloads.borrow().iter().next().cloned()
                    };
                    let _: bool = self
                        .get_voice_downloading_model_id()
                        .set_if_changed(remaining_dl.clone());
                    if remaining_dl.is_none() {
                        let _: bool = self
                            .get_voice_download_progress()
                            .set_if_changed(String::new());
                    }
                    let _: bool = self.get_voice_is_speaking().set_if_changed(false);
                    let _: bool = self.get_speaking_message_id().set_if_changed(None);
                    let msg: String = format!("TTS failed: {err}");
                    self.set_voice_notice_unified(msg);
                    self.push_log(LogLevel::Error, LOG_SRC_VOICE, err);
                }
                VoiceAsyncEvent::TranscriptionFinished {
                    generation,
                    outcome: Ok(res),
                    apply_to_composer,
                } => {
                    let cur_stt_gen: u64 = {
                        let Self {
                            voice_stt_generation,
                            ..
                        } = self;
                        voice_stt_generation.get()
                    };
                    if generation != cur_stt_gen {
                        continue;
                    }
                    let transcript: String = res.get_text().trim().to_string();
                    let msg: String =
                        format!("Transcribed ({}ms): {}", res.get_duration_ms(), transcript);
                    self.set_voice_notice_unified(msg);
                    self.push_log(
                        LogLevel::Info,
                        LOG_SRC_VOICE,
                        format!(
                            "STT completed via {} in {}ms",
                            res.get_backend_label(),
                            res.get_duration_ms()
                        ),
                    );
                    if apply_to_composer && !transcript.is_empty() {
                        let existing: String = self.get_composer_draft().get_untracked();
                        let next_draft: String = if existing.trim().is_empty() {
                            transcript
                        } else {
                            format!("{} {}", existing.trim_end(), transcript)
                        };
                        let _: bool = self.get_composer_draft().set(next_draft.clone());
                        if self
                            .get_voice_config()
                            .get_untracked()
                            .get_auto_submit_dictation()
                        {
                            self.submit_user_input(&next_draft);
                        }
                    }
                }
                VoiceAsyncEvent::TranscriptionFinished {
                    generation,
                    outcome: Err(err),
                    ..
                } => {
                    let cur_stt_gen: u64 = {
                        let Self {
                            voice_stt_generation,
                            ..
                        } = self;
                        voice_stt_generation.get()
                    };
                    if generation != cur_stt_gen {
                        continue;
                    }
                    let msg: String = format!("STT failed: {err}");
                    self.set_voice_notice_unified(msg);
                    self.push_log(LogLevel::Error, LOG_SRC_VOICE, err);
                }
                VoiceAsyncEvent::ModelDownloadFinished {
                    model_id,
                    outcome: Ok(path),
                } => {
                    let remaining_dl: Option<String> = {
                        let Self {
                            active_voice_downloads,
                            ..
                        } = self;
                        let mut set: RefMut<'_, BTreeSet<String>> =
                            active_voice_downloads.borrow_mut();
                        let _: bool = set.remove(model_id.as_str());
                        set.iter().next().cloned()
                    };
                    let _: bool = self
                        .get_voice_downloading_model_id()
                        .set_if_changed(remaining_dl.clone());
                    if remaining_dl.is_none() {
                        let _: bool = self
                            .get_voice_download_progress()
                            .set_if_changed(String::new());
                    }
                    let msg: String = format!(
                        "Ready: installed voice model {model_id} at {}.",
                        path.display()
                    );
                    self.set_voice_notice_unified(msg);
                    self.push_log(
                        LogLevel::Info,
                        LOG_SRC_VOICE,
                        format!("Downloaded {model_id} -> {}", path.display()),
                    );
                }
                VoiceAsyncEvent::ModelDownloadFinished {
                    model_id,
                    outcome: Err(err),
                } => {
                    let remaining_dl: Option<String> = {
                        let Self {
                            active_voice_downloads,
                            ..
                        } = self;
                        let mut set: RefMut<'_, BTreeSet<String>> =
                            active_voice_downloads.borrow_mut();
                        let _: bool = set.remove(model_id.as_str());
                        set.iter().next().cloned()
                    };
                    let _: bool = self
                        .get_voice_downloading_model_id()
                        .set_if_changed(remaining_dl.clone());
                    if remaining_dl.is_none() {
                        let _: bool = self
                            .get_voice_download_progress()
                            .set_if_changed(String::new());
                    }
                    let msg: String = format!("Download {model_id} failed: {err}");
                    self.set_voice_notice_unified(msg);
                    self.push_log(LogLevel::Error, LOG_SRC_VOICE, err);
                }
                VoiceAsyncEvent::ModelDiscoveryFinished { base_url, outcome } => match outcome {
                    Ok(models) => {
                        let count: usize = models.len();
                        let _: bool = self.get_model_discovered_list().set(models);
                        let msg: String = format!(
                            "Fetched {count} model(s) from {base_url}. Click any model chip below to select it."
                        );
                        let _: bool = self.get_model_status_notice().set_if_changed(msg.clone());
                        self.push_log(LogLevel::Info, LOG_SRC_MODEL, msg);
                    }
                    Err(err_msg) => {
                        let _: bool = self
                            .get_model_status_notice()
                            .set_if_changed(err_msg.clone());
                        self.push_log(LogLevel::Error, LOG_SRC_MODEL, err_msg);
                    }
                },
                VoiceAsyncEvent::ModelConnectionTested(probe) => {
                    let msg: String = probe.get_message().clone();
                    let _: bool = self.get_model_status_notice().set_if_changed(msg.clone());
                    let level: LogLevel = if probe.get_ok() {
                        LogLevel::Info
                    } else {
                        LogLevel::Error
                    };
                    self.push_log(level, LOG_SRC_MODEL, msg);
                }
                VoiceAsyncEvent::WorkspacePicked(outcome) => match outcome {
                    Ok(Some(chosen_path)) => {
                        if let Err(err_msg) = self.switch_workspace_root(&chosen_path) {
                            let _: bool = self.get_status_banner().set_if_changed(err_msg.clone());
                            self.push_log(LogLevel::Error, LOG_SRC_EXEC, err_msg);
                        }
                    }
                    Ok(None) => {
                        let _: bool = self
                            .get_status_banner()
                            .set_if_changed(STATUS_READY.to_string());
                    }
                    Err(err_msg) => {
                        let _: bool = self.get_status_banner().set_if_changed(err_msg.clone());
                        self.push_log(LogLevel::Warn, LOG_SRC_EXEC, err_msg);
                    }
                },
                VoiceAsyncEvent::AttachmentPicked(outcome) => match outcome {
                    Ok(Some(chosen_path)) => match self.attach_file_from_path(&chosen_path) {
                        Ok(att) => {
                            let msg: String = format!(
                                "Attached `{}` ({}).",
                                att.get_filename(),
                                att.get_mime_type()
                            );
                            let _: bool = self.get_status_banner().set_if_changed(msg.clone());
                            self.push_log(LogLevel::Info, LOG_SRC_DYNAMIC_UI, msg);
                        }
                        Err(err_msg) => {
                            let _: bool = self.get_status_banner().set_if_changed(err_msg.clone());
                            self.push_log(LogLevel::Error, LOG_SRC_DYNAMIC_UI, err_msg);
                        }
                    },
                    Ok(None) => {
                        let _: bool = self
                            .get_status_banner()
                            .set_if_changed(STATUS_READY.to_string());
                    }
                    Err(err_msg) => {
                        let _: bool = self.get_status_banner().set_if_changed(err_msg.clone());
                        self.push_log(LogLevel::Warn, LOG_SRC_DYNAMIC_UI, err_msg);
                        self.open_attach_file_sheet();
                    }
                },
                VoiceAsyncEvent::A2aDiscovered {
                    url,
                    save_name,
                    bearer_token,
                    outcome,
                } => match outcome {
                    Ok(card) => {
                        let reg: A2aPeerRegistry = self.a2a_registry();
                        let mut peer_name: String = save_name
                            .unwrap_or_else(|| card.get_name().clone())
                            .trim()
                            .to_string();
                        if peer_name.is_empty() {
                            peer_name = url.clone();
                        }
                        let mut profile: A2aPeerProfile = A2aPeerProfile::create(
                            A2aServerHandle::slugify_peer_id(&peer_name),
                            peer_name.clone(),
                            url.clone(),
                            bearer_token,
                        );
                        let _: &mut A2aPeerProfile = profile
                            .set_card(Some(card.clone()))
                            .set_last_discovered_at(A2aServerHandle::current_timestamp());
                        let _: Result<A2aPeerProfile, String> = reg.upsert_peer(profile);
                        self.refresh_a2a_peers();
                        let skill_count: usize = card.get_skills().len();
                        let notice: String = format!(
                            "Discovered A2A agent `{}` v{} ({skill_count} skill(s)) at {}",
                            card.get_name(),
                            card.get_version(),
                            card.get_url()
                        );
                        let _: bool = self.get_a2a_status_notice().set_if_changed(notice.clone());
                        let _: bool = self.get_status_banner().set_if_changed(notice.clone());
                        self.push_log(LogLevel::Info, LOG_SRC_A2A, notice.clone());
                        self.push_chat_turn(
                            ChatRole::Assistant,
                            CHAT_AUTHOR_CLIENT,
                            notice,
                            Vec::new(),
                        );
                    }
                    Err(err_msg) => {
                        let notice: String = format!("A2A discover `{url}` failed: {err_msg}");
                        let _: bool = self.get_a2a_status_notice().set_if_changed(notice.clone());
                        let _: bool = self.get_status_banner().set_if_changed(notice.clone());
                        self.push_log(LogLevel::Error, LOG_SRC_A2A, notice.clone());
                        self.push_chat_turn(
                            ChatRole::Assistant,
                            CHAT_AUTHOR_CLIENT,
                            notice,
                            Vec::new(),
                        );
                    }
                },
                VoiceAsyncEvent::A2aTaskFinished {
                    peer_label,
                    message,
                    outcome,
                } => match outcome {
                    Ok((task, events_count)) => {
                        let out_text: String = task.primary_output_text();
                        let state_str: &str = task.get_status().get_state().as_str();
                        let summary: String = format!(
                            "A2A `{peer_label}` [{state_str}] (task {}, {events_count} SSE event(s)):\n{out_text}",
                            task.get_id()
                        );
                        let notice: String = format!(
                            "A2A `{peer_label}` [{state_str}] task {} completed",
                            task.get_id()
                        );
                        let _: bool = self.get_a2a_status_notice().set_if_changed(notice.clone());
                        let _: bool = self.get_status_banner().set_if_changed(notice);
                        self.push_log(
                            LogLevel::Info,
                            LOG_SRC_A2A,
                            format!("A2A send `{message}` -> {peer_label} [{state_str}]"),
                        );
                        self.push_chat_turn(
                            ChatRole::Assistant,
                            CHAT_AUTHOR_CLIENT,
                            summary,
                            Vec::new(),
                        );
                    }
                    Err(err_msg) => {
                        let notice: String =
                            format!("A2A send to `{peer_label}` failed: {err_msg}");
                        let _: bool = self.get_a2a_status_notice().set_if_changed(notice.clone());
                        let _: bool = self.get_status_banner().set_if_changed(notice.clone());
                        self.push_log(LogLevel::Error, LOG_SRC_A2A, notice.clone());
                        self.push_chat_turn(
                            ChatRole::Assistant,
                            CHAT_AUTHOR_CLIENT,
                            notice,
                            Vec::new(),
                        );
                    }
                },
                VoiceAsyncEvent::PairPcClaimed(outcome) => match outcome {
                    Ok(profile) => {
                        let _: PairedPcProfile = self.apply_paired_pc_profile(profile);
                    }
                    Err(err_msg) => {
                        let notice: String = format!("PC pairing failed: {err_msg}");
                        let _: bool = self.get_status_banner().set_if_changed(notice.clone());
                        self.push_log(LogLevel::Error, LOG_SRC_PEER, notice);
                    }
                },
                VoiceAsyncEvent::ConfigSyncFetched(outcome) => match outcome {
                    Ok(envelope) => {
                        if let Err(err_msg) = self.apply_full_config_overwrite(*envelope) {
                            let _: bool = self.get_status_banner().set_if_changed(err_msg.clone());
                            self.push_log(LogLevel::Error, LOG_SRC_PEER, err_msg);
                        }
                    }
                    Err(err_msg) => {
                        let loc: AppLocale = self.active_locale_untracked();
                        let prefix: &str = t(loc, I18N_KEY_QR_ERR_PARSE_PREFIX);
                        let notice: String = format!("{prefix}: {err_msg}");
                        let _: bool = self.get_status_banner().set_if_changed(notice.clone());
                        self.push_log(LogLevel::Error, LOG_SRC_PEER, notice);
                    }
                },
                VoiceAsyncEvent::ApprovalResolved {
                    owner_thread_id,
                    approval_id,
                    approve,
                    switch_to_yolo,
                    is_remote_owner,
                    pending_llm_match,
                    response,
                } => {
                    self.finalize_resolved_approval(
                        (&owner_thread_id, &approval_id),
                        (approve, switch_to_yolo, is_remote_owner, true),
                        pending_llm_match,
                        response,
                    );
                }
            }
        }
        let mut progress_changed: bool = false;
        if let Some((model_id, message)) = latest_progress {
            let cur_id: Option<String> = self.get_voice_downloading_model_id().get_untracked();
            let (still_active, cur_pinned_still_active): (bool, bool) = {
                let Self {
                    active_voice_downloads,
                    ..
                } = self;
                let set: Ref<'_, BTreeSet<String>> = active_voice_downloads.borrow();
                let pinned_alive: bool = cur_id.as_deref().is_some_and(|id: &str| set.contains(id));
                (set.contains(model_id.as_str()), pinned_alive)
            };
            if cur_pinned_still_active && cur_id == pinned_id {
                if let Some(pinned_msg) = pinned_progress
                    && self
                        .get_voice_download_progress()
                        .set_if_changed(pinned_msg)
                {
                    progress_changed = true;
                }
            } else if still_active {
                if self
                    .get_voice_downloading_model_id()
                    .set_if_changed(Some(model_id))
                {
                    progress_changed = true;
                }
                if self.get_voice_download_progress().set_if_changed(message) {
                    progress_changed = true;
                }
            }
        }
        if self.poll_dynamic_fetches() {
            structural_changed = true;
        }
        let next_busy: bool = remaining_channels > 0;
        if self.get_voice_busy().set_if_changed(next_busy) {
            structural_changed = true;
        }
        let mut changed: bool = structural_changed || progress_changed;
        if structural_changed {
            let prev_speaking: bool = self.get_voice_is_speaking().get_untracked();
            let prev_speaking_id: Option<String> = self.get_speaking_message_id().get_untracked();
            let prev_recording: bool = self.get_voice_is_recording().get_untracked();
            self.refresh_voice_status();
            if remaining_channels > 0 && prev_speaking {
                let _: bool = self.get_voice_is_speaking().set_if_changed(true);
                let _: bool = self
                    .get_speaking_message_id()
                    .set_if_changed(prev_speaking_id);
            }
            if self.get_voice_is_speaking().get_untracked() != prev_speaking
                || self.get_voice_is_recording().get_untracked() != prev_recording
            {
                changed = true;
            }
        } else {
            let idle_speaking_check: bool =
                remaining_channels == 0 && self.get_voice_is_speaking().get_untracked();
            let rec_check: bool = self.get_voice_is_recording().get_untracked();
            if idle_speaking_check || rec_check {
                let now_ms: u64 = current_epoch_ms();
                let should_probe: bool = {
                    let Self {
                        voice_status_last_poll_ms,
                        ..
                    } = self;
                    let prev_ms: u64 = voice_status_last_poll_ms.get();
                    if now_ms.saturating_sub(prev_ms) >= VOICE_STATUS_POLL_INTERVAL_MS {
                        voice_status_last_poll_ms.set(now_ms);
                        true
                    } else {
                        false
                    }
                };
                if should_probe {
                    let engine: VoiceEngineHandle = self.voice_engine();
                    if idle_speaking_check
                        && let Some(speaking_now) = engine.try_is_speaking()
                        && !speaking_now
                    {
                        let _: bool = self.get_voice_is_speaking().set_if_changed(false);
                        let _: bool = self.get_speaking_message_id().set_if_changed(None);
                        changed = true;
                    }
                    if rec_check
                        && let Some(rec_now) = engine.try_is_recording()
                        && !rec_now
                    {
                        let _: bool = self.get_voice_is_recording().set_if_changed(false);
                        changed = true;
                    }
                }
            }
        }
        changed
    }

    /// Synchronizes browser TTS speaking state on WebAssembly without blocking the frame loop.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when browser TTS speaking state changed.
    #[cfg(target_arch = "wasm32")]
    pub fn poll_voice_events(&self) -> bool {
        let speaking_now: bool = web_tts_is_speaking();
        let changed: bool = self.get_voice_is_speaking().set_if_changed(speaking_now);
        if !speaking_now {
            let _: bool = self.get_speaking_message_id().set_if_changed(None);
        }
        changed
    }

    /// Returns the active unified portable client configuration path (`~/.euv-agent/config.json`).
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Active `config.json` path (updates live on persistent home relocation).
    #[must_use]
    pub fn active_client_config_path(&self) -> PathBuf {
        let Self {
            persistent_paths, ..
        } = self;
        persistent_paths.borrow().client_config_path.clone()
    }

    /// Returns the active separate local secrets vault path (`~/.euv-agent/secrets.json`).
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Active `secrets.json` path.
    #[must_use]
    pub fn active_secrets_vault_path(&self) -> PathBuf {
        let Self {
            persistent_paths, ..
        } = self;
        persistent_paths.borrow().secrets_vault_path.clone()
    }

    /// Returns the active custom model configuration path (`~/.euv-agent/models.json`).
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Active `models.json` path.
    #[must_use]
    pub fn active_model_config_path(&self) -> PathBuf {
        let Self {
            persistent_paths, ..
        } = self;
        persistent_paths.borrow().model_config_path.clone()
    }

    /// Updates the active custom model configuration path across all cloned handles.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - New `models.json` persistence path.
    pub fn set_model_config_path(&self, path: PathBuf) {
        let Self {
            persistent_paths, ..
        } = self;
        let mut paths_guard: RefMut<'_, PersistentStoragePaths> = persistent_paths.borrow_mut();
        paths_guard.model_config_path = path;
        paths_guard.custom_model_config_path_override = true;
    }

    /// Returns the active persisted conversation threads path (`~/.euv-agent/threads.json`).
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Active `threads.json` path.
    #[must_use]
    pub fn active_threads_store_path(&self) -> PathBuf {
        let Self {
            persistent_paths, ..
        } = self;
        persistent_paths.borrow().threads_store_path.clone()
    }

    /// Returns the active persistent `cold_start_recovery.json` checkpoint file path.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Active cold-start recovery file path.
    #[must_use]
    pub fn active_cold_start_recovery_path(&self) -> PathBuf {
        let Self {
            persistent_paths, ..
        } = self;
        persistent_paths
            .try_borrow()
            .map(|p: Ref<'_, PersistentStoragePaths>| p.cold_start_recovery_path.clone())
            .unwrap_or_else(|_| ColdStartRecoveryBundle::default_path())
    }

    /// Atomically persists the current [`ColdStartRecoveryBundle`] to disk (native) or `localStorage` (`wasm32`).
    pub fn persist_cold_start_recovery(&self) {
        let isolated: bool = {
            let Self {
                persistent_paths, ..
            } = self;
            persistent_paths
                .try_borrow()
                .map(|p: Ref<'_, PersistentStoragePaths>| p.headless_isolated)
                .unwrap_or(true)
        };
        if isolated {
            return;
        }
        let bundle: ColdStartRecoveryBundle = self.get_cold_start_recovery_bundle().get_untracked();
        #[cfg(target_arch = "wasm32")]
        {
            let _: Result<(), String> = web_save_cold_start_recovery(&bundle);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path: PathBuf = self.active_cold_start_recovery_path();
            let _: Result<(), String> = ColdStartRecoveryBundle::save(&path, &bundle);
        }
    }

    /// Records or updates a running [`InFlightTaskCheckpoint`] and persists the recovery bundle atomically.
    ///
    /// # Arguments
    ///
    /// - `&str` - Unique task checkpoint identifier.
    /// - `&str` - Owning conversation thread identifier.
    /// - `&str` - Original user prompt (preserves existing prompt if empty).
    /// - `&str` - Accumulated partial assistant text.
    /// - `usize` - Count of completed tool/model steps.
    pub fn checkpoint_in_flight_task(
        &self,
        task_id: &str,
        thread_id: &str,
        prompt: &str,
        partial_text: &str,
        completed_steps: usize,
    ) {
        if task_id.trim().is_empty() {
            return;
        }
        let now_ms: u64 = current_epoch_ms();
        let mut bundle: ColdStartRecoveryBundle =
            self.get_cold_start_recovery_bundle().get_untracked();
        let existing_opt: Option<&InFlightTaskCheckpoint> = bundle
            .get_tasks()
            .iter()
            .find(|t: &&InFlightTaskCheckpoint| t.get_task_id().as_str() == task_id);
        let preserved_prompt: String = if !prompt.trim().is_empty() {
            prompt.to_string()
        } else {
            existing_opt
                .map(|t: &InFlightTaskCheckpoint| t.get_prompt().clone())
                .unwrap_or_default()
        };
        let started_ms: u64 = existing_opt
            .map(|t: &InFlightTaskCheckpoint| t.get_started_at_ms())
            .filter(|ms: &u64| *ms > 0)
            .unwrap_or(now_ms);
        let active_profile_id: String = self
            .get_model_store()
            .get_untracked()
            .get_active_profile_id()
            .clone();
        let mut cp: InFlightTaskCheckpoint = InFlightTaskCheckpoint::default();
        let _: &mut InFlightTaskCheckpoint = cp
            .set_task_id(task_id.to_string())
            .set_thread_id(thread_id.to_string())
            .set_prompt(preserved_prompt)
            .set_partial_assistant_text(partial_text.to_string())
            .set_completed_steps(completed_steps)
            .set_working_dir(self.get_workspace_path().get_untracked())
            .set_model_profile_id(active_profile_id)
            .set_started_at_ms(started_ms)
            .set_updated_at_ms(now_ms)
            .set_status(TaskCheckpointStatus::Running);
        bundle.upsert_task(cp);
        let interrupted: Vec<InFlightTaskCheckpoint> = bundle.interrupted_tasks();
        let _: bool = self.get_cold_start_recovery_bundle().set(bundle);
        let _: bool = self
            .get_recovered_interrupted_tasks()
            .set_if_changed(interrupted);
        self.persist_cold_start_recovery();
    }

    /// Removes a completed or cancelled in-flight task checkpoint and persists the updated bundle.
    ///
    /// # Arguments
    ///
    /// - `&str` - Task checkpoint identifier to clear.
    pub fn complete_in_flight_task_checkpoint(&self, task_id: &str) {
        let mut bundle: ColdStartRecoveryBundle =
            self.get_cold_start_recovery_bundle().get_untracked();
        if bundle.complete_task(task_id) {
            let interrupted: Vec<InFlightTaskCheckpoint> = bundle.interrupted_tasks();
            let _: bool = self.get_cold_start_recovery_bundle().set(bundle);
            let _: bool = self
                .get_recovered_interrupted_tasks()
                .set_if_changed(interrupted);
            self.persist_cold_start_recovery();
        }
    }

    /// Checkpoints the start of an interactive terminal command so an unexpected crash marks `was_running_at_exit = true`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Command string about to execute.
    /// - `&str` - Active working directory.
    pub fn checkpoint_terminal_command_start(&self, command: &str, working_dir: &str) {
        let now_ms: u64 = current_epoch_ms();
        let mut bundle: ColdStartRecoveryBundle =
            self.get_cold_start_recovery_bundle().get_untracked();
        let mut session: TerminalSessionCheckpoint = bundle
            .get_terminal_sessions()
            .iter()
            .find(|s: &&TerminalSessionCheckpoint| {
                s.get_session_id().as_str() == DEFAULT_TERMINAL_SESSION_ID
            })
            .cloned()
            .unwrap_or_else(|| {
                let mut fresh: TerminalSessionCheckpoint = TerminalSessionCheckpoint::default();
                let _: &mut TerminalSessionCheckpoint = fresh
                    .set_session_id(DEFAULT_TERMINAL_SESSION_ID.to_string())
                    .set_title(DEFAULT_TERMINAL_SESSION_TITLE.to_string());
                fresh
            });
        let _: &mut TerminalSessionCheckpoint = session
            .set_working_dir(working_dir.to_string())
            .set_last_running_command(Some(command.to_string()))
            .set_was_running_at_exit(true)
            .set_updated_at_ms(now_ms);
        session.get_mut_command_history().push(command.to_string());
        bundle.upsert_terminal_session(session);
        let _: bool = self.get_cold_start_recovery_bundle().set(bundle);
        self.persist_cold_start_recovery();
    }

    /// Checkpoints completion of a terminal command, clearing `was_running_at_exit` and saving output tail lines.
    ///
    /// # Arguments
    ///
    /// - `&str` - Command string that finished.
    /// - `&str` - Working directory reported by command execution.
    /// - `Vec<String>` - Output tail lines to preserve for cold-start context.
    /// - `Option<i32>` - Exit code when known.
    pub fn checkpoint_terminal_command_finish(
        &self,
        command: &str,
        working_dir: &str,
        output_lines: Vec<String>,
        exit_code: Option<i32>,
    ) {
        let now_ms: u64 = current_epoch_ms();
        let mut bundle: ColdStartRecoveryBundle =
            self.get_cold_start_recovery_bundle().get_untracked();
        let mut session: TerminalSessionCheckpoint = bundle
            .get_terminal_sessions()
            .iter()
            .find(|s: &&TerminalSessionCheckpoint| {
                s.get_session_id().as_str() == DEFAULT_TERMINAL_SESSION_ID
            })
            .cloned()
            .unwrap_or_else(|| {
                let mut fresh: TerminalSessionCheckpoint = TerminalSessionCheckpoint::default();
                let _: &mut TerminalSessionCheckpoint = fresh
                    .set_session_id(DEFAULT_TERMINAL_SESSION_ID.to_string())
                    .set_title(DEFAULT_TERMINAL_SESSION_TITLE.to_string());
                fresh
            });
        let _: &mut TerminalSessionCheckpoint = session
            .set_working_dir(working_dir.to_string())
            .set_last_running_command(Some(command.to_string()))
            .set_was_running_at_exit(false)
            .set_last_exit_code(exit_code)
            .set_updated_at_ms(now_ms);
        session.get_mut_output_tail().extend(output_lines);
        bundle.upsert_terminal_session(session);
        let _: bool = self.get_cold_start_recovery_bundle().set(bundle);
        self.persist_cold_start_recovery();
    }

    /// Resumes an interrupted cold-start task checkpoint by marking it `Resumed`, switching to its thread, and dispatching its prompt.
    ///
    /// # Arguments
    ///
    /// - `&str` - Interrupted task checkpoint identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching interrupted task was found and resumed.
    pub fn resume_interrupted_task(&self, task_id: &str) -> bool {
        let mut bundle: ColdStartRecoveryBundle =
            self.get_cold_start_recovery_bundle().get_untracked();
        let Some(found) = bundle
            .interrupted_tasks()
            .into_iter()
            .find(|t: &InFlightTaskCheckpoint| t.get_task_id().as_str() == task_id)
        else {
            return false;
        };
        let now_ms: u64 = current_epoch_ms();
        let _: bool = bundle.mark_task_resumed(task_id, now_ms);
        let remaining: Vec<InFlightTaskCheckpoint> = bundle.interrupted_tasks();
        let _: bool = self.get_cold_start_recovery_bundle().set(bundle);
        let _: bool = self
            .get_recovered_interrupted_tasks()
            .set_if_changed(remaining);
        self.persist_cold_start_recovery();
        if !found.get_thread_id().trim().is_empty()
            && self
                .get_threads()
                .get_untracked()
                .iter()
                .any(|t: &AgentConversationThread| t.get_id() == found.get_thread_id())
        {
            self.select_thread(found.get_thread_id());
        }
        let resume_prompt: String = if found.get_partial_assistant_text().trim().is_empty() {
            found.get_prompt().clone()
        } else {
            format!(
                "{}\n\n[Resuming interrupted task after {} completed steps]",
                found.get_prompt(),
                found.get_completed_steps()
            )
        };
        if !resume_prompt.trim().is_empty() {
            self.submit_user_input(&resume_prompt);
        }
        true
    }

    /// Dismisses an interrupted cold-start task checkpoint so its Chat recovery banner disappears durably.
    ///
    /// # Arguments
    ///
    /// - `&str` - Interrupted task checkpoint identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching task was marked `Dismissed`.
    pub fn dismiss_interrupted_task(&self, task_id: &str) -> bool {
        let mut bundle: ColdStartRecoveryBundle =
            self.get_cold_start_recovery_bundle().get_untracked();
        let now_ms: u64 = current_epoch_ms();
        if !bundle.dismiss_task(task_id, now_ms) {
            return false;
        }
        let remaining: Vec<InFlightTaskCheckpoint> = bundle.interrupted_tasks();
        let _: bool = self.get_cold_start_recovery_bundle().set(bundle);
        let _: bool = self
            .get_recovered_interrupted_tasks()
            .set_if_changed(remaining);
        self.persist_cold_start_recovery();
        true
    }

    /// Re-runs the last command from a restored terminal session checkpoint and clears its recovery banner.
    ///
    /// # Arguments
    ///
    /// - `&str` - Terminal session checkpoint identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a command was found and executed.
    pub fn rerun_recovered_terminal_command(&self, session_id: &str) -> bool {
        let sessions: Vec<TerminalSessionCheckpoint> =
            self.get_recovered_terminal_sessions().get_untracked();
        let Some(target) = sessions
            .iter()
            .find(|s: &&TerminalSessionCheckpoint| s.get_session_id().as_str() == session_id)
            .cloned()
        else {
            return false;
        };
        let cmd_opt: Option<String> = target
            .last_running_command()
            .map(|c: &str| c.trim().to_string())
            .filter(|c: &String| !c.is_empty())
            .or_else(|| target.get_command_history().last().cloned());
        let _: bool = self.dismiss_recovered_terminal_session(session_id);
        let Some(cmd) = cmd_opt else {
            return false;
        };
        let _: bool = self.get_terminal_cmd_input().set_if_changed(cmd.clone());
        self.run_command(&cmd);
        true
    }

    /// Dismisses a restored terminal session banner and clears `was_running_at_exit` in persistent storage.
    ///
    /// # Arguments
    ///
    /// - `&str` - Terminal session checkpoint identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching recovered terminal banner was dismissed.
    pub fn dismiss_recovered_terminal_session(&self, session_id: &str) -> bool {
        let mut recovered: Vec<TerminalSessionCheckpoint> =
            self.get_recovered_terminal_sessions().get_untracked();
        let prev_len: usize = recovered.len();
        recovered.retain(|s: &TerminalSessionCheckpoint| s.get_session_id().as_str() != session_id);
        if recovered.len() == prev_len {
            return false;
        }
        let _: bool = self.get_recovered_terminal_sessions().set(recovered);
        let mut bundle: ColdStartRecoveryBundle =
            self.get_cold_start_recovery_bundle().get_untracked();
        let now_ms: u64 = current_epoch_ms();
        let _: bool = bundle.clear_terminal_running_flag(session_id, None, now_ms);
        let _: bool = self.get_cold_start_recovery_bundle().set(bundle);
        self.persist_cold_start_recovery();
        true
    }

    /// Returns the active paired PCs store path (`~/.euv-agent/paired_pcs.json`).
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Active `paired_pcs.json` path.
    #[must_use]
    pub fn active_paired_pcs_path(&self) -> PathBuf {
        let Self {
            persistent_paths, ..
        } = self;
        persistent_paths.borrow().paired_pcs_path.clone()
    }

    /// Returns the active scheduled tasks configuration path (`~/.euv-agent/schedules.json`).
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Active `schedules.json` path.
    #[must_use]
    pub fn active_schedule_config_path(&self) -> PathBuf {
        let Self {
            persistent_paths, ..
        } = self;
        persistent_paths.borrow().schedule_config_path.clone()
    }

    /// Returns the active user preferences path (`~/.euv-agent/preferences.json`).
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Active `preferences.json` path.
    #[must_use]
    pub fn active_preferences_path(&self) -> PathBuf {
        let Self {
            persistent_paths, ..
        } = self;
        persistent_paths.borrow().preferences_path.clone()
    }

    /// Returns the active voice configuration path (`~/.euv-agent/voice.json`).
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Active `voice.json` path.
    #[must_use]
    pub fn active_voice_config_path(&self) -> PathBuf {
        let Self {
            persistent_paths, ..
        } = self;
        persistent_paths.borrow().voice_config_path.clone()
    }

    /// Returns the active persistent user home root directory, or `None` when running in isolated headless mode.
    ///
    /// # Returns
    ///
    /// - `Option<PathBuf>` - Active persistent user home root directory.
    #[must_use]
    pub fn active_persistent_home_dir(&self) -> Option<PathBuf> {
        let Self {
            persistent_paths, ..
        } = self;
        persistent_paths.borrow().user_home.clone()
    }

    /// Returns the active persistent `.euv-agent` data directory path.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Active `.euv-agent` directory containing `config.json` and downloaded data.
    #[must_use]
    pub fn active_persistent_data_dir(&self) -> PathBuf {
        let cfg_path: PathBuf = self.active_client_config_path();
        cfg_path
            .parent()
            .filter(|p: &&Path| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or(cfg_path)
    }

    /// Returns whether this client instance is currently running in headless isolated test mode.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when thread and paired-PC writes are suppressed for headless isolation.
    #[must_use]
    pub fn is_headless_isolated(&self) -> bool {
        let Self {
            persistent_paths, ..
        } = self;
        persistent_paths.borrow().headless_isolated
    }

    /// Returns whether automatic `config.json` writes are currently suppressed because an existing config failed to parse on load.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while automatic config overwrite protection is active.
    #[must_use]
    pub fn is_config_persist_blocked(&self) -> bool {
        let Self {
            persistent_paths, ..
        } = self;
        persistent_paths.borrow().config_persist_blocked
    }

    /// Returns whether automatic `threads.json` writes are currently suppressed because an existing threads file failed to parse on load.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while automatic threads overwrite protection is active.
    #[must_use]
    pub fn is_threads_persist_blocked(&self) -> bool {
        let Self {
            persistent_paths, ..
        } = self;
        persistent_paths.borrow().threads_persist_blocked
    }

    /// Clears automatic `config.json` overwrite protection after explicit user confirmation or repair.
    pub fn clear_config_persist_blocked(&self) {
        let Self {
            persistent_paths, ..
        } = self;
        persistent_paths.borrow_mut().config_persist_blocked = false;
    }

    /// Clears automatic `threads.json` overwrite protection after explicit user confirmation or repair.
    pub fn clear_threads_persist_blocked(&self) {
        let Self {
            persistent_paths, ..
        } = self;
        persistent_paths.borrow_mut().threads_persist_blocked = false;
    }

    /// Returns the active host [`DevicePlatform`] recorded for this client state.
    ///
    /// # Returns
    ///
    /// - `DevicePlatform` - Host platform classification (`Desktop` or `Mobile`).
    #[must_use]
    pub fn active_device_platform(&self) -> DevicePlatform {
        let Self {
            persistent_paths, ..
        } = self;
        persistent_paths.borrow().platform
    }

    /// Registers an optional host-provided native persistent storage permission launcher callback (such as Android `ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION`).
    ///
    /// # Arguments
    ///
    /// - `GrantFn` - Zero-argument callback that opens the platform's persistent storage permission UI.
    pub fn register_android_grant_persistent_storage_callback<GrantFn>(&self, callback: GrantFn)
    where
        GrantFn: Fn() + Send + Sync + 'static,
    {
        let Self {
            android_grant_storage_cb,
            ..
        } = self;
        *android_grant_storage_cb.borrow_mut() = Some(Arc::new(callback));
    }

    /// Invokes the host OS persistent storage access flow (Android All Files Access settings) so user data can relocate out of the app sandbox into uninstall-proof storage.
    pub fn request_persistent_storage_access_native(&self) {
        let registered_cb: Option<AndroidGrantStorageCallback> = {
            let Self {
                android_grant_storage_cb,
                ..
            } = self;
            android_grant_storage_cb.borrow().clone()
        };
        if let Some(cb) = registered_cb {
            let _: bool = self
                .get_status_banner()
                .set_if_changed(MSG_PERSISTENT_STORAGE_SETTINGS_OPEN.to_string());
            cb();
            return;
        }
        #[cfg(target_os = "android")]
        {
            if SystemCapabilities::dispatch_native_action(
                NATIVE_ACTION_GRANT_PERSISTENT_STORAGE,
                "",
                "",
            ) {
                let _: bool = self
                    .get_status_banner()
                    .set_if_changed(MSG_PERSISTENT_STORAGE_SETTINGS_OPEN.to_string());
                return;
            }
        }
        let msg: String = ERR_PERSISTENT_STORAGE_ACTION_UNAVAILABLE.to_string();
        let _: bool = self.get_status_banner().set_if_changed(msg.clone());
        self.push_log(LogLevel::Info, LOG_SRC_STORAGE, msg);
    }

    /// Non-destructively migrates data from the current home into `new_home`, rebinds every storage path across all clones, and immediately hot-reloads models, secrets, preferences, threads, paired PCs, schedules, voice config & models, plugins, skills, A2A peers, and analytics into live reactive UI signals.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Target uninstall-proof persistent home root (e.g. `/storage/emulated/0/Documents/EuvAgent`).
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Active `.euv-agent` persistent data directory string on success, or an I/O diagnostic error.
    pub fn relocate_persistent_home(&self, new_home: &Path) -> Result<String, String> {
        let raw_str: String = new_home.to_string_lossy().trim().to_string();
        if raw_str.is_empty() {
            return Err(ERR_PERSISTENT_HOME_EMPTY.to_string());
        }
        let target_home: PathBuf = PathBuf::from(&raw_str);
        let target_data_dir: PathBuf = target_home.join(AGENT_CONFIG_DIR_NAME);
        let target_agents_dir: PathBuf = target_home.join(DOT_AGENTS_DIR_NAME);
        #[cfg(not(target_arch = "wasm32"))]
        {
            fs::create_dir_all(&target_data_dir).map_err(|err: io::Error| {
                format!(
                    "failed to initialize persistent data dir '{}': {err}",
                    target_data_dir.display()
                )
            })?;
        }
        let (old_home, old_data_dir, platform): (Option<PathBuf>, PathBuf, DevicePlatform) = {
            let Self {
                persistent_paths, ..
            } = self;
            let guard: Ref<'_, PersistentStoragePaths> = persistent_paths.borrow();
            let data_dir: PathBuf = guard
                .client_config_path
                .parent()
                .filter(|p: &&Path| !p.as_os_str().is_empty())
                .map(Path::to_path_buf)
                .unwrap_or_else(|| guard.client_config_path.clone());
            (guard.user_home.clone(), data_dir, guard.platform)
        };
        if old_data_dir != target_data_dir {
            let _: usize =
                AgentConfigStore::copy_dir_non_destructive(&old_data_dir, &target_data_dir)?;
        }
        if let Some(prev_home) = old_home.as_ref()
            && prev_home != &target_home
        {
            let prev_agents: PathBuf = prev_home.join(DOT_AGENTS_DIR_NAME);
            let _: usize =
                AgentConfigStore::copy_dir_non_destructive(&prev_agents, &target_agents_dir)?;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Ok(raw_sandbox) = env::var(ENV_VAR_EUV_AGENT_APP_FILES_DIR)
            && !raw_sandbox.trim().is_empty()
        {
            let sandbox_home: PathBuf = PathBuf::from(raw_sandbox.trim());
            if sandbox_home != target_home {
                let sandbox_data: PathBuf = sandbox_home.join(AGENT_CONFIG_DIR_NAME);
                if sandbox_data != old_data_dir && sandbox_data != target_data_dir {
                    let _: usize = AgentConfigStore::copy_dir_non_destructive(
                        &sandbox_data,
                        &target_data_dir,
                    )?;
                }
                let sandbox_agents: PathBuf = sandbox_home.join(DOT_AGENTS_DIR_NAME);
                if sandbox_agents != target_agents_dir {
                    let _: usize = AgentConfigStore::copy_dir_non_destructive(
                        &sandbox_agents,
                        &target_agents_dir,
                    )?;
                }
            }
        }
        let new_client_config_path: PathBuf = target_data_dir.join(CLIENT_CONFIG_FILE_NAME);
        let new_preferences_path: PathBuf = target_data_dir.join(PREFERENCES_FILE_NAME);
        let new_plugins_config_path: PathBuf = target_data_dir.join(PLUGINS_CONFIG_FILE_NAME);
        let new_plugins_dir: PathBuf = target_data_dir.join(PLUGINS_DIR_NAME);
        let new_voice_config_path: PathBuf = target_data_dir.join(VOICE_CONFIG_FILE_NAME);
        let new_voice_models_dir: PathBuf = target_data_dir
            .join(VOICE_MODELS_PARENT_DIR)
            .join(VOICE_MODELS_SUBDIR_NAME);
        let new_model_config_path: PathBuf = target_data_dir.join(MODEL_CONFIG_FILE_NAME);
        let new_schedule_config_path: PathBuf = target_data_dir.join(SCHEDULE_FILE_NAME);
        let new_threads_store_path: PathBuf = resolve_threads_store_path(&new_client_config_path);
        let new_paired_pcs_path: PathBuf = resolve_paired_pcs_store_path(&new_client_config_path);
        let new_cold_start_recovery_path: PathBuf =
            resolve_cold_start_recovery_path(&new_client_config_path);
        let new_analytics_path: PathBuf = target_data_dir.join(ANALYTICS_FILE_NAME);
        let new_a2a_path: PathBuf = target_data_dir.join(A2A_PEERS_FILE_NAME);
        let (reloaded_bundle, _reloaded_vault, target_cfg_blocked): (
            ClientConfigBundle,
            SecretVaultStore,
            bool,
        ) = {
            #[cfg(not(target_arch = "wasm32"))]
            {
                match AgentConfigStore::try_load_bundle_strict(&new_client_config_path) {
                    Err(_) => (
                        ClientConfigBundle::default(),
                        SecretVaultStore::default(),
                        true,
                    ),
                    _ => {
                        let (b, v): (ClientConfigBundle, SecretVaultStore) =
                            AgentConfigStore::load_bundle(&new_client_config_path);
                        (b, v, false)
                    }
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                let (b, v): (ClientConfigBundle, SecretVaultStore) =
                    AgentConfigStore::load_bundle(&new_client_config_path);
                (b, v, false)
            }
        };
        let new_secrets_vault_path: PathBuf =
            AgentConfigStore::resolve_secrets_vault_path(&new_client_config_path, &reloaded_bundle);
        let (reloaded_threads_bundle, target_threads_blocked): (
            Option<PersistedThreadsBundle>,
            bool,
        ) = match try_load_threads_bundle(&new_threads_store_path) {
            Ok(bundle_opt) => (bundle_opt, false),
            Err(_) => (None, true),
        };
        {
            let Self {
                persistent_paths, ..
            } = self;
            let mut guard: RefMut<'_, PersistentStoragePaths> = persistent_paths.borrow_mut();
            guard.user_home = Some(target_home.clone());
            guard.client_config_path = new_client_config_path.clone();
            guard.secrets_vault_path = new_secrets_vault_path.clone();
            guard.model_config_path = new_model_config_path;
            guard.threads_store_path = new_threads_store_path.clone();
            guard.paired_pcs_path = new_paired_pcs_path.clone();
            guard.schedule_config_path = new_schedule_config_path;
            guard.preferences_path = new_preferences_path;
            guard.voice_config_path = new_voice_config_path;
            guard.cold_start_recovery_path = new_cold_start_recovery_path;
            guard.headless_isolated = false;
            guard.config_persist_blocked = target_cfg_blocked;
            guard.threads_persist_blocked = target_threads_blocked;
        }
        let reloaded_prefs: UserPreferences = reloaded_bundle.get_preferences().sanitized();
        let next_scheme: DesignScheme =
            resolve_design_scheme_by_name(reloaded_prefs.get_design_scheme());
        let next_pref: ThemeModePreference = if reloaded_prefs.is_dark_mode() {
            ThemeModePreference::Dark
        } else if reloaded_prefs.is_light_mode() {
            ThemeModePreference::Light
        } else {
            ThemeModePreference::System
        };
        let sys_dark: bool = if Context::has() {
            Context::current().get_system_prefers_dark().get_untracked()
        } else {
            false
        };
        let next_mode: ThemeMode = match next_pref {
            ThemeModePreference::Dark => ThemeMode::Dark,
            ThemeModePreference::Light => ThemeMode::Light,
            ThemeModePreference::System => {
                if sys_dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                }
            }
        };
        self.get_theme().select_scheme(next_scheme);
        let _: bool = self
            .get_theme()
            .get_mode_preference()
            .set_if_changed(next_pref);
        let _: bool = self.get_theme().get_mode().set_if_changed(next_mode);
        let _: bool = self
            .get_reduced_motion()
            .set_if_changed(reloaded_prefs.get_reduced_motion());
        let _: bool = self
            .get_left_pane_open()
            .set_if_changed(reloaded_prefs.get_default_left_pane_open());
        let _: bool = self
            .get_right_pane_open()
            .set_if_changed(reloaded_prefs.get_default_right_pane_open());
        let reloaded_locale: AppLocale = resolve_effective_locale(reloaded_prefs.get_ui_locale());
        set_current_ui_locale(reloaded_locale);
        let _: bool = self.get_active_locale().set_if_changed(reloaded_locale);
        let _: bool = self.get_user_preferences().set(reloaded_prefs);
        let reloaded_models: ModelConfigStore = reloaded_bundle.get_models().clone();
        let next_model_label: String = reloaded_models
            .active_profile()
            .map(|p: &ModelProviderProfile| p.get_model_id().clone())
            .unwrap_or_else(|| MODEL_UNCONFIGURED_LABEL.to_string());
        let active_model_idx: usize = reloaded_models
            .get_profiles()
            .iter()
            .position(|p: &ModelProviderProfile| {
                p.get_id().as_str() == reloaded_models.get_active_profile_id().as_str()
            })
            .unwrap_or(0);
        if let Some(active_prof) = reloaded_models.active_profile().cloned() {
            self.load_profile_into_form(&active_prof);
        }
        let _: bool = self.get_active_model().set_if_changed(next_model_label);
        let _: bool = self
            .get_selected_model_idx()
            .set_if_changed(active_model_idx);
        let _: bool = self.get_model_store().set(reloaded_models);
        let peer_cfg: &PeerClientConfig = reloaded_bundle.get_peer();
        let _: bool = self
            .get_host_bind_input()
            .set_if_changed(peer_cfg.get_host_bind_addr().clone());
        let _: bool = self
            .get_peer_endpoint_input()
            .set_if_changed(peer_cfg.get_remote_endpoint().clone());
        let next_peer_token: String = if peer_cfg.get_pairing_token_ref().trim().is_empty() {
            DEFAULT_PAIRING_TOKEN.to_string()
        } else {
            peer_cfg.get_pairing_token_ref().clone()
        };
        let _: bool = self.get_peer_token_input().set_if_changed(next_peer_token);
        let reloaded_paired_pcs: Vec<PairedPcProfile> =
            QrCodeMatrix::load_paired_pcs(&new_paired_pcs_path)
                .get_peers()
                .clone();
        let _: bool = self.get_paired_pcs().set(reloaded_paired_pcs);
        if let Some(threads_bundle) = reloaded_threads_bundle {
            let threads_list: Vec<AgentConversationThread> = threads_bundle.get_threads().clone();
            if !threads_list.is_empty() {
                let active_id: String = if threads_list.iter().any(|t: &AgentConversationThread| {
                    t.get_id() == threads_bundle.get_active_thread_id()
                }) {
                    threads_bundle.get_active_thread_id().clone()
                } else {
                    threads_list[0].get_id().clone()
                };
                let mut max_thread_num: u64 = threads_list.len() as u64;
                let mut max_msg_num: u64 = 0;
                let mut run_map: BTreeMap<String, ThreadSidebarRuntime> = BTreeMap::new();
                for item in threads_list.iter() {
                    if let Some(suffix) = item.get_id().strip_prefix(DEFAULT_THREAD_ID_PREFIX)
                        && let Ok(parsed_num) = suffix.parse::<u64>()
                    {
                        max_thread_num = max_thread_num.max(parsed_num);
                    }
                    for msg in item.get_messages().iter() {
                        if let Some(suffix) = msg.get_id().strip_prefix(TURN_MSG_ID_PREFIX)
                            && let Ok(parsed_msg) = suffix.parse::<u64>()
                        {
                            max_msg_num = max_msg_num.max(parsed_msg);
                        }
                    }
                    let _: Option<ThreadSidebarRuntime> = run_map.insert(
                        item.get_id().clone(),
                        ThreadSidebarRuntime::new(
                            item.get_last_run_status(),
                            item.get_last_run_duration_secs(),
                            0,
                            String::new(),
                        ),
                    );
                }
                if let Some(entry) = threads_list
                    .iter()
                    .find(|t: &&AgentConversationThread| t.get_id().as_str() == active_id.as_str())
                {
                    let _: bool = self.get_chat_messages().set(entry.get_messages().clone());
                    let _: bool = self
                        .get_dynamic_blocks()
                        .set(entry.get_dynamic_blocks().clone());
                    let _: bool = self
                        .get_message_blocks()
                        .set(entry.get_message_blocks().clone());
                    let _: bool = self
                        .get_message_reasonings()
                        .set(entry.get_message_reasonings().clone());
                    let _: bool = self
                        .get_message_timelines()
                        .set(entry.get_message_timelines().clone());
                    let _: bool = self
                        .get_thread_call_records()
                        .set(entry.get_call_records().clone());
                    let _: bool = self
                        .get_task_charter()
                        .set(entry.get_task_charter().clone());
                    let _: bool = self
                        .get_coordination_metrics()
                        .set(entry.get_coordination_metrics().clone());
                    let _: bool = self
                        .get_queued_user_prompts()
                        .set(entry.get_queued_prompts().clone());
                    let _: bool = self
                        .get_active_thread_target()
                        .set(entry.get_execution_target().clone());
                }
                self.get_next_thread_seq()
                    .set(max_thread_num.saturating_add(1));
                self.get_next_msg_seq().set(max_msg_num.saturating_add(1));
                let _: bool = self.get_thread_run_states().set(run_map);
                let restored_title: String = threads_list
                    .iter()
                    .find(|t: &&AgentConversationThread| t.get_id().as_str() == active_id.as_str())
                    .map(|t: &AgentConversationThread| t.get_title().clone())
                    .unwrap_or_else(|| DEFAULT_THREAD_TITLE.to_string());
                let _: bool = self.get_threads().set(threads_list);
                let _: bool = self.get_active_thread_id().set(active_id);
                self.sync_active_thread_title(&restored_title);
            }
        }
        let reloaded_schedules: Vec<ScheduledAgentTask> = reloaded_bundle.get_schedules().clone();
        self.get_next_schedule_seq()
            .set((reloaded_schedules.len() as u64).saturating_add(1));
        self.schedule_engine()
            .sync_tasks(reloaded_schedules.clone());
        let _: bool = self.get_scheduled_tasks().set(reloaded_schedules);
        self.subagent_scheduler()
            .replace_config_store(reloaded_bundle.get_subagents().sanitized());
        let reloaded_voice: VoiceConfig = reloaded_bundle.get_voice().sanitized();
        let _: bool = self.get_voice_config().set(reloaded_voice.clone());
        self.voice_engine()
            .relocate_storage(new_voice_models_dir, self.resolved_runtime_voice_config());
        self.sync_voice_engine_fallback_credentials();
        let _: bool = self.get_voice_status().set(self.voice_engine().status());
        let _: usize = self.analytics_store().rebind_and_reload(new_analytics_path);
        let gran: AnalyticsGranularity = self.get_analytics_granularity().get_untracked();
        let model_filter: Option<String> = self.get_analytics_model_filter().get_untracked();
        let next_analytics_snap: AnalyticsDashboardSnapshot =
            self.analytics_store()
                .aggregate(gran, current_epoch_secs(), model_filter.as_deref());
        let next_analytics_models: Vec<String> = next_analytics_snap
            .get_models()
            .iter()
            .map(|row: &AnalyticsModelBreakdown| row.get_model_id().clone())
            .collect();
        let _: bool = self
            .get_analytics_available_models()
            .set(next_analytics_models);
        let _: bool = self.get_analytics_snapshot().set(next_analytics_snap);
        let reloaded_a2a: A2aPeerStore = self.a2a_registry().rebind_and_reload(new_a2a_path);
        let _: bool = self.get_a2a_peers().set(reloaded_a2a.get_peers().clone());
        let a2a_srv: &A2aServerConfig = reloaded_a2a.get_server();
        let a2a_bind: String = if a2a_srv.get_bind_addr().trim().is_empty() {
            A2A_DEFAULT_BIND_ADDR.to_string()
        } else {
            a2a_srv.get_bind_addr().clone()
        };
        let _: bool = self.get_a2a_bind_input().set_if_changed(a2a_bind);
        let _: bool = self
            .get_a2a_token_input()
            .set_if_changed(a2a_srv.get_auth_token().clone());
        let engine_ref: &AgentRuntimeEngine = self.get_engine();
        let refreshed_prog: ProgressiveContextState =
            engine_ref.set_user_home(Some(target_home.clone()));
        let ws_root: PathBuf = engine_ref.workspace_root();
        let perm_mode: PermissionMode = reloaded_bundle.get_permission_mode();
        let mut next_policy: PermissionPolicy = self.get_permission_policy().get_untracked();
        let _: &mut PermissionPolicy = next_policy.set_mode(perm_mode);
        let _: bool = self.get_permission_policy().set_if_changed(next_policy);
        let tool_executor: SharedToolExecutor =
            RuntimeExternalToolExecutor::create_shared(engine_ref.clone());
        let mut rebuilt_reg: PluginRegistry = PluginRegistry::create(
            ws_root.clone(),
            perm_mode,
            new_plugins_config_path,
            new_plugins_dir,
            tool_executor,
        );
        FirstPartyPlugins::register_all_with_voice(
            &mut rebuilt_reg,
            self.subagent_scheduler().clone(),
            self.analytics_store().clone(),
            self.voice_engine().clone(),
        );
        rebuilt_reg.apply_persisted_config(reloaded_bundle.get_plugins());
        let _: usize = engine_ref.sync_registry_skill_packs(&rebuilt_reg);
        let next_plugin_snaps: Vec<PluginStatusSnapshot> = rebuilt_reg.snapshots();
        {
            let mut reg_guard: RwLockWriteGuard<'_, PluginRegistry> = self.write_plugin_registry();
            *reg_guard = rebuilt_reg;
        }
        let synced_prog: ProgressiveContextState =
            match engine_ref.dispatch_rpc(AgentRpcRequest::ScanProgressiveRules {
                workspace_root: None,
            }) {
                AgentRpcResponse::ProgressiveState(prog) => prog,
                _ => refreshed_prog,
            };
        let _: bool = self.get_progressive_state().set(synced_prog);
        let _: bool = self.get_plugin_snapshots().set(next_plugin_snaps);
        let ws_str: String = ws_root.to_string_lossy().into_owned();
        let reloaded_recent: Vec<String> = load_recent_workspaces(&new_client_config_path, &ws_str);
        let _: bool = self.get_recent_workspaces().set(reloaded_recent);
        let data_dir_str: String = target_data_dir.to_string_lossy().into_owned();
        let survives: bool =
            is_persistent_home_uninstall_proof(Some(target_home.as_path()), platform);
        let status_note: String = if survives {
            PERSISTENT_STORAGE_NOTE_SURVIVES.to_string()
        } else {
            PERSISTENT_STORAGE_NOTE_SANDBOX.to_string()
        };
        let _: bool = self
            .get_persistent_home_path()
            .set_if_changed(data_dir_str.clone());
        let _: bool = self
            .get_client_config_display_path()
            .set_if_changed(new_client_config_path.to_string_lossy().into_owned());
        let _: bool = self
            .get_secrets_vault_display_path()
            .set_if_changed(new_secrets_vault_path.to_string_lossy().into_owned());
        let _: bool = self
            .get_persistent_storage_survives_uninstall()
            .set_if_changed(survives);
        let _: bool = self
            .get_persistent_storage_status_note()
            .set_if_changed(status_note);
        self.refresh_live_config_fingerprints();
        self.sync_pc_bridge_active_model();
        self.refresh_composer_telemetry();
        let notice: String = format!("{MSG_PERSISTENT_STORAGE_RELOCATED_PREFIX}{data_dir_str}");
        let _: bool = self.get_status_banner().set_if_changed(notice.clone());
        self.push_log(LogLevel::Info, LOG_SRC_STORAGE, notice);
        Ok(data_dir_str)
    }

    /// Returns the display path string of the single portable client configuration file (`~/.euv-agent/config.json`).
    ///
    /// # Returns
    ///
    /// - `String` - Human-readable path to `config.json`.
    #[must_use]
    pub fn client_config_path_display(&self) -> String {
        self.active_client_config_path()
            .to_string_lossy()
            .into_owned()
    }

    /// Returns the display path string of the separate local secrets vault (`~/.euv-agent/secrets.json`).
    ///
    /// # Returns
    ///
    /// - `String` - Human-readable path to `secrets.json`.
    #[must_use]
    pub fn secrets_vault_path_display(&self) -> String {
        self.active_secrets_vault_path()
            .to_string_lossy()
            .into_owned()
    }

    /// Resolves a secret reference (`{secret:...}`, `{env:...}`, or raw literal) against this client's local secrets vault.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw secret field string.
    ///
    /// # Returns
    ///
    /// - `String` - Resolved secret string, or empty string when absent.
    #[must_use]
    pub fn resolve_runtime_secret(&self, raw: &str) -> String {
        #[cfg(target_arch = "wasm32")]
        {
            let vault: SecretVaultStore = web_load_secret_vault();
            AgentConfigStore::resolve_secret_value(raw, &vault)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let vault_path: PathBuf = self.active_secrets_vault_path();
            AgentConfigStore::resolve_secret_value_from_path(raw, &vault_path)
        }
    }

    /// Snapshots all live client settings into ONE portable `config.json`, redacting any plaintext API keys or tokens into `secrets.json` (`0600`).
    pub fn persist_unified_client_config(&self) {
        if self.is_config_persist_blocked() {
            self.push_log(
                LogLevel::Warn,
                LOG_SRC_STORAGE,
                MSG_CONFIG_PERSIST_BLOCKED.to_string(),
            );
            return;
        }
        let current_schedules: Vec<ScheduledAgentTask> = self.get_scheduled_tasks().get_untracked();
        self.schedule_engine().sync_tasks(current_schedules.clone());
        let plugin_cfg: PluginRegistryConfig = self.read_plugin_registry().export_config();
        let peer_cfg: PeerClientConfig = PeerClientConfig::new(
            self.get_host_bind_input().get_untracked(),
            self.get_peer_endpoint_input().get_untracked(),
            self.get_peer_token_input().get_untracked(),
        );
        let mut bundle: ClientConfigBundle = ClientConfigBundle::default();
        let _: &mut ClientConfigBundle = bundle
            .set_preferences(self.get_user_preferences().get_untracked())
            .set_models(self.get_model_store().get_untracked())
            .set_plugins(plugin_cfg)
            .set_voice(self.get_voice_config().get_untracked())
            .set_schedules(current_schedules)
            .set_peer(peer_cfg)
            .set_subagents(self.subagent_scheduler().config_store_snapshot())
            .set_permission_mode(self.get_permission_policy().get_untracked().get_mode());
        let cfg_path: PathBuf = self.active_client_config_path();
        let save_outcome: Result<(ClientConfigBundle, SecretVaultStore), String> = {
            #[cfg(target_arch = "wasm32")]
            {
                let _: &Path = cfg_path.as_path();
                if self.is_headless_isolated() {
                    AgentConfigStore::save_bundle(&cfg_path, &bundle)
                } else {
                    web_save_client_config_bundle(&bundle)
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                AgentConfigStore::save_bundle(&cfg_path, &bundle)
            }
        };
        match save_outcome {
            Ok((redacted_bundle, _vault)) => {
                let redacted_models: ModelConfigStore = redacted_bundle.get_models().clone();
                if self.get_model_store().get_untracked() != redacted_models {
                    let _: bool = self.get_model_store().set(redacted_models);
                }
                let redacted_voice: VoiceConfig = redacted_bundle.get_voice().clone();
                if self.get_voice_config().get_untracked() != redacted_voice {
                    let _: bool = self.get_voice_config().set(redacted_voice);
                }
                self.sync_voice_engine_config_and_credentials();
                let redacted_peer_tok: String =
                    redacted_bundle.get_peer().get_pairing_token_ref().clone();
                if !redacted_peer_tok.is_empty() {
                    let _: bool = self
                        .get_peer_token_input()
                        .set_if_changed(redacted_peer_tok);
                }
            }
            Err(err) => {
                self.push_log(
                    LogLevel::Warn,
                    LOG_SRC_PREFS,
                    format!("Unified config persist failed: {err}"),
                );
            }
        }
        self.sync_shared_config_export();
        self.refresh_live_config_fingerprints();
    }

    /// Executes `/compact` and its threshold/auto/keep/window/status subcommands directly from Chat.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional subcommand arguments after `/compact`.
    fn handle_compact_command(&self, raw_arg: Option<&str>) {
        let trimmed: &str = raw_arg.unwrap_or("").trim();
        let mut tokens: SplitWhitespace<'_> = trimmed.split_whitespace();
        let subcmd: &str = tokens.next().unwrap_or("");
        let value_arg: Option<&str> = tokens.next();
        if subcmd.eq_ignore_ascii_case(COMPACT_SUBCMD_THRESHOLD) {
            let Some(parsed) = value_arg.and_then(|v: &str| v.parse::<u8>().ok()) else {
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    COMPACT_ERR_THRESHOLD.to_string(),
                    Vec::new(),
                );
                return;
            };
            let mut prefs: UserPreferences = self.get_user_preferences().get_untracked();
            let _: &mut UserPreferences = prefs.set_auto_compact_threshold_pct(parsed);
            self.update_preferences(prefs);
            let effective: u8 = self
                .get_user_preferences()
                .get_untracked()
                .get_auto_compact_threshold_pct();
            self.push_chat_turn(
                ChatRole::Assistant,
                CHAT_AUTHOR_CLIENT,
                format!(
                    "Auto-compact threshold updated to **{effective}%** (saved to `config.json`)."
                ),
                Vec::new(),
            );
            return;
        }
        if subcmd.eq_ignore_ascii_case(COMPACT_SUBCMD_AUTO) {
            let parsed_flag: Option<bool> = value_arg.and_then(|v: &str| {
                let lower: String = v.to_ascii_lowercase();
                match lower.as_str() {
                    BOOL_WORD_ON | BOOL_WORD_TRUE | BOOL_WORD_ENABLE => Some(true),
                    BOOL_WORD_OFF | BOOL_WORD_FALSE | BOOL_WORD_DISABLE => Some(false),
                    _ => None,
                }
            });
            let Some(enabled) = parsed_flag else {
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    COMPACT_ERR_AUTO.to_string(),
                    Vec::new(),
                );
                return;
            };
            let mut prefs: UserPreferences = self.get_user_preferences().get_untracked();
            let _: &mut UserPreferences = prefs.set_auto_compact_enabled(enabled);
            self.update_preferences(prefs);
            let state_label: &str = if enabled {
                PLUGIN_VERB_ENABLED
            } else {
                PLUGIN_VERB_DISABLED
            };
            self.push_chat_turn(
                ChatRole::Assistant,
                CHAT_AUTHOR_CLIENT,
                format!("Automatic context compaction **{state_label}** (saved to `config.json`)."),
                Vec::new(),
            );
            return;
        }
        if subcmd.eq_ignore_ascii_case(COMPACT_SUBCMD_KEEP) {
            let Some(parsed) = value_arg.and_then(|v: &str| v.parse::<usize>().ok()) else {
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    COMPACT_ERR_KEEP.to_string(),
                    Vec::new(),
                );
                return;
            };
            let mut prefs: UserPreferences = self.get_user_preferences().get_untracked();
            let _: &mut UserPreferences = prefs.set_auto_compact_keep_recent_turns(parsed);
            self.update_preferences(prefs);
            let effective: usize = self
                .get_user_preferences()
                .get_untracked()
                .get_auto_compact_keep_recent_turns();
            self.push_chat_turn(
                ChatRole::Assistant,
                CHAT_AUTHOR_CLIENT,
                format!(
                    "Compaction recent-turn retention set to **{effective}** turn(s) (saved to `config.json`)."
                ),
                Vec::new(),
            );
            return;
        }
        if subcmd.eq_ignore_ascii_case(COMPACT_SUBCMD_WINDOW) {
            let Some(parsed) = value_arg
                .and_then(|v: &str| v.parse::<u32>().ok())
                .filter(|v: &u32| *v > 0)
            else {
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    COMPACT_ERR_WINDOW.to_string(),
                    Vec::new(),
                );
                return;
            };
            let clamped: u32 = parsed.clamp(MIN_MODEL_CONTEXT_WINDOW, MAX_MODEL_CONTEXT_WINDOW);
            let mut store: ModelConfigStore = self.get_model_store().get_untracked();
            let active_id: String = store
                .active_profile()
                .map(|p: &ModelProviderProfile| p.get_id().clone())
                .unwrap_or_default();
            let Some(profile) =
                store
                    .get_mut_profiles()
                    .iter_mut()
                    .find(|entry: &&mut ModelProviderProfile| {
                        entry.get_id().as_str() == active_id.as_str()
                    })
            else {
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    COMPACT_ERR_WINDOW_NO_MODEL.to_string(),
                    Vec::new(),
                );
                return;
            };
            let _: &mut ModelProviderProfile = profile.set_context_window(clamped);
            let model_name: String = profile.get_name().clone();
            let _: bool = self
                .get_model_form_context_window()
                .set_if_changed(clamped.to_string());
            self.commit_model_store(store);
            let effective: u64 = self.active_context_window_tokens();
            self.push_chat_turn(
                ChatRole::Assistant,
                CHAT_AUTHOR_CLIENT,
                format!(
                    "Model **{model_name}** context window set to **{} tok** (saved to `config.json`).",
                    Self::format_compact_tokens(effective)
                ),
                Vec::new(),
            );
            return;
        }
        if subcmd.eq_ignore_ascii_case(COMPACT_SUBCMD_STATUS) {
            let prefs: UserPreferences = self.get_user_preferences().get_untracked().sanitized();
            let occ: u8 = self.context_occupancy_pct();
            let win: u64 = self.active_context_window_tokens();
            let auto_label: &str = if prefs.get_auto_compact_enabled() {
                PLUGIN_VERB_ENABLED
            } else {
                PLUGIN_VERB_DISABLED
            };
            self.push_chat_turn(
                ChatRole::Assistant,
                CHAT_AUTHOR_CLIENT,
                format!(
                    "Context occupancy: **{occ}%** of `{}` tok · Auto-compact: **{auto_label}** at **{}%** · Keep recent: **{}** turns.",
                    Self::format_compact_tokens(win),
                    prefs.get_auto_compact_threshold_pct(),
                    prefs.get_auto_compact_keep_recent_turns()
                ),
                Vec::new(),
            );
            return;
        }
        let trigger: &str = if trimmed.is_empty() {
            COMPACT_TRIGGER_MANUAL
        } else {
            trimmed
        };
        if self.compact_active_conversation(trigger) {
            let occ: u8 = self.context_occupancy_pct();
            let _: bool = self
                .get_status_banner()
                .set_if_changed(format!("{MSG_COMPACT_DONE} (ctx {occ}%)"));
        } else {
            let keep: usize = self
                .get_user_preferences()
                .get_untracked()
                .sanitized()
                .get_auto_compact_keep_recent_turns();
            self.push_chat_turn(
                ChatRole::Assistant,
                CHAT_AUTHOR_CLIENT,
                format!("No older turns to compact (current thread has <= {keep} retained turns)."),
                Vec::new(),
            );
        }
    }

    /// Returns a cloned handle to the shared asynchronous sub-agent scheduler.
    ///
    /// # Returns
    ///
    /// - `AsyncSubAgentScheduler` - Thread-safe asynchronous sub-agent scheduler handle.
    #[must_use]
    pub fn subagent_scheduler(&self) -> AsyncSubAgentScheduler {
        let Self {
            subagent_scheduler, ..
        } = self;
        subagent_scheduler.clone()
    }

    /// Returns a cloned snapshot of the current unified [`SubAgentConfigStore`] persisted inside `config.json`.
    ///
    /// # Returns
    ///
    /// - `SubAgentConfigStore` - Active sub-agent configuration store snapshot.
    #[must_use]
    pub fn subagent_config_store_snapshot(&self) -> SubAgentConfigStore {
        self.subagent_scheduler().config_store_snapshot()
    }

    /// Replaces the active sub-agent configuration store and persists it uniformly through [`ClientConfigBundle`] (`config.json` / Web `localStorage`).
    ///
    /// # Arguments
    ///
    /// - `SubAgentConfigStore` - Updated sub-agent configuration store.
    pub fn save_subagent_config_store(&self, store: SubAgentConfigStore) {
        self.subagent_scheduler()
            .replace_config_store(store.sanitized());
        self.persist_unified_client_config();
    }

    /// Updates the maximum concurrent sub-agent count across both [`UserPreferences`] and the live [`SubAgentConfigStore`].
    ///
    /// # Arguments
    ///
    /// - `usize` - Desired maximum concurrent sub-agents (`1..=16`).
    pub fn set_max_subagents(&self, count: usize) {
        let clamped: usize = count.clamp(MIN_MAX_SUBAGENTS, MAX_MAX_SUBAGENTS);
        let mut prefs: UserPreferences = self.get_user_preferences().get_untracked();
        let _: &mut UserPreferences = prefs.set_max_subagents(clamped);
        let clean_prefs: UserPreferences = prefs.sanitized();
        let _: bool = self.get_user_preferences().set_if_changed(clean_prefs);
        let mut store: SubAgentConfigStore = self.subagent_config_store_snapshot();
        let _: &mut SubAgentConfigStore = store.set_max_concurrent_agents(clamped);
        self.subagent_scheduler()
            .replace_config_store(store.sanitized());
        self.persist_unified_client_config();
    }

    /// Updates and persists the desktop workspace panel widths (`sidebar`, `right_explorer`, `code_viewer`) after interactive split-gutter resizing.
    ///
    /// # Arguments
    ///
    /// - `Option<f32>` - Optional updated left sidebar width in logical pixels.
    /// - `Option<f32>` - Optional updated right Code Explorer width in logical pixels.
    /// - `Option<f32>` - Optional updated docked Code Viewer width in logical pixels.
    pub fn set_workspace_panel_widths(
        &self,
        sidebar_px: Option<f32>,
        right_explorer_px: Option<f32>,
        code_viewer_px: Option<f32>,
    ) {
        let mut prefs: UserPreferences = self.get_user_preferences().get_untracked();
        if let Some(w) = sidebar_px {
            let _: &mut UserPreferences = prefs.set_sidebar_width_px(w);
        }
        if let Some(w) = right_explorer_px {
            let _: &mut UserPreferences = prefs.set_right_explorer_width_px(w);
        }
        if let Some(w) = code_viewer_px {
            let _: &mut UserPreferences = prefs.set_code_viewer_width_px(w);
        }
        let clean: UserPreferences = prefs.sanitized();
        let _: bool = self.get_user_preferences().set_if_changed(clean);
        self.persist_unified_client_config();
    }

    /// Returns a cloned thread-safe handle to the shared [`CoordinationBlackboard`].
    ///
    /// # Returns
    ///
    /// - `CoordinationBlackboard` - Cloned shared blackboard handle (zero `std::sync::Mutex`).
    #[must_use]
    pub fn coordination_blackboard(&self) -> CoordinationBlackboard {
        let Self {
            coordination_blackboard,
            ..
        } = self;
        coordination_blackboard.clone()
    }

    /// Refreshes the reactive `blackboard_snapshot` signal from the live shared [`CoordinationBlackboard`].
    pub fn refresh_blackboard_snapshot(&self) {
        let snap: CoordinationBlackboardSnapshot = self.coordination_blackboard().snapshot();
        let _: bool = self.get_blackboard_snapshot().set(snap);
    }

    /// Formats a crisp Markdown status report summarizing the active [`TaskCharter`], blackboard, and [`CoordinationMetrics`].
    ///
    /// # Returns
    ///
    /// - `String` - Markdown summary suitable for `/charter status` output.
    #[must_use]
    pub fn render_charter_status_markdown(&self) -> String {
        let charter: TaskCharter = self.get_task_charter().get_untracked();
        let metrics: CoordinationMetrics = self.get_coordination_metrics().get_untracked();
        let bb: CoordinationBlackboardSnapshot = self.coordination_blackboard().snapshot();
        let (done, total): (usize, usize) = charter.milestone_progress();
        let mut lines: Vec<String> = vec![
            format!(
                "**Mission Charter** (rev {} · compactions survived: {} · milestones {done}/{total})",
                charter.get_revision(),
                charter.get_compaction_count()
            ),
            format!(
                "- **Tokens Saved**: ~{} tok (schema {}, folded {}, compact {}) · **Tool Success**: {}% ({}/{}) · **Repaired**: {} · **Loops Prevented**: {}",
                Self::format_compact_tokens(metrics.total_tokens_saved()),
                metrics.get_schema_tokens_saved(),
                metrics.get_folded_tokens_saved(),
                metrics.get_compaction_tokens_saved(),
                metrics.tool_success_rate_pct(),
                metrics.get_tool_calls_succeeded(),
                metrics.get_tool_calls_attempted(),
                metrics.get_tool_calls_repaired(),
                metrics.get_doom_loops_prevented(),
            ),
            format!(
                "- **Active Tools**: {}/{} · **Budget Tier**: {} · **Blackboard**: {} lease(s), {} fact(s)",
                metrics.get_active_tool_count(),
                metrics.get_total_tool_count(),
                metrics.get_budget_tier().display_label(),
                bb.get_leases().len(),
                bb.get_facts().len(),
            ),
        ];
        let section: String = charter.render_compaction_section();
        if !section.is_empty() {
            lines.push(section);
        }
        lines.join("\n")
    }

    /// Handles `/charter` and `/coord` slash commands (`status`, `goal`, `pin constraint`, `add milestone`, `done`, `focus`, `decide`, `reset`).
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional trimmed argument string following `/charter` or `/coord`.
    fn handle_charter_command(&self, raw_arg: Option<&str>) {
        let trimmed: &str = raw_arg.unwrap_or("").trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case(CHARTER_SUBCMD_STATUS) {
            let report: String = self.render_charter_status_markdown();
            self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, report, Vec::new());
            return;
        }
        let mut parts: SplitWhitespace<'_> = trimmed.split_whitespace();
        let verb_raw: &str = parts.next().unwrap_or("");
        let verb: String = verb_raw.to_ascii_lowercase();
        let tail: &str = trimmed.get(verb_raw.len()..).unwrap_or("").trim();
        if verb == CHARTER_SUBCMD_RESET {
            let _: bool = self.get_task_charter().set(TaskCharter::default());
            let _: bool = self
                .get_coordination_metrics()
                .set(CoordinationMetrics::default());
            self.coordination_blackboard().clear();
            self.refresh_blackboard_snapshot();
            self.sync_active_thread_snapshot();
            self.push_log(
                LogLevel::Info,
                LOG_SRC_COORD,
                MSG_CHARTER_RESET_DONE.to_string(),
            );
            self.push_chat_turn(
                ChatRole::Assistant,
                CHAT_AUTHOR_CLIENT,
                MSG_CHARTER_RESET_DONE.to_string(),
                Vec::new(),
            );
            return;
        }
        let mut charter: TaskCharter = self.get_task_charter().get_untracked();
        let reply: String = match verb.as_str() {
            CHARTER_SUBCMD_PIN => {
                let mut rest_words: SplitWhitespace<'_> = tail.split_whitespace();
                let maybe_word: &str = rest_words.next().unwrap_or("");
                let constraint_text: &str =
                    if maybe_word.eq_ignore_ascii_case(CHARTER_WORD_CONSTRAINT) {
                        tail.get(maybe_word.len()..).unwrap_or("").trim()
                    } else {
                        tail
                    };
                if constraint_text.is_empty() {
                    MSG_CHARTER_USAGE.to_string()
                } else {
                    let _: bool = charter.pin_constraint(constraint_text);
                    format!("Pinned hard constraint: `{constraint_text}`")
                }
            }
            CHARTER_SUBCMD_ADD => {
                let mut rest_words: SplitWhitespace<'_> = tail.split_whitespace();
                let maybe_word: &str = rest_words.next().unwrap_or("");
                let title_text: &str = if maybe_word.eq_ignore_ascii_case(CHARTER_WORD_MILESTONE) {
                    tail.get(maybe_word.len()..).unwrap_or("").trim()
                } else {
                    tail
                };
                if title_text.is_empty() {
                    MSG_CHARTER_USAGE.to_string()
                } else {
                    let _: bool = charter.upsert_milestone(
                        "",
                        title_text,
                        MilestoneStatus::Pending,
                        DEFAULT_MAIN_AGENT_ROLE,
                        "",
                    );
                    let (done, total): (usize, usize) = charter.milestone_progress();
                    format!("Added milestone: `{title_text}` ({done}/{total})")
                }
            }
            CHARTER_SUBCMD_DONE => {
                if tail.is_empty() {
                    MSG_CHARTER_USAGE.to_string()
                } else if charter.complete_milestone(tail, "") {
                    let (done, total): (usize, usize) = charter.milestone_progress();
                    format!("Marked milestone `{tail}` done ({done}/{total}).")
                } else {
                    format!("No milestone matched `{tail}`.")
                }
            }
            CHARTER_SUBCMD_FOCUS => {
                if tail.is_empty() {
                    MSG_CHARTER_USAGE.to_string()
                } else {
                    let _: bool = charter.update_focus(tail);
                    format!("Updated active recency focus: `{tail}`")
                }
            }
            CHARTER_SUBCMD_DECIDE => {
                if tail.is_empty() {
                    MSG_CHARTER_USAGE.to_string()
                } else {
                    let _: bool = charter.record_decision(tail);
                    format!("Recorded settled decision: `{tail}`")
                }
            }
            CHARTER_SUBCMD_GOAL => {
                if tail.is_empty() {
                    MSG_CHARTER_USAGE.to_string()
                } else {
                    let _: bool = charter.update_goal(tail);
                    format!("Updated Mission Charter goal: `{tail}`")
                }
            }
            _ => MSG_CHARTER_USAGE.to_string(),
        };
        let _: bool = self.get_task_charter().set(charter);
        self.sync_active_thread_snapshot();
        self.push_log(LogLevel::Info, LOG_SRC_COORD, reply.clone());
        self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, reply, Vec::new());
    }

    /// Spawns one dynamically directed sub-agent asynchronously using the active model when configured, or falls back cleanly to a board task offline.
    ///
    /// # Arguments
    ///
    /// - `&AiSubAgentDirective` - Validated `Spawn` directive containing agent metadata and brief.
    ///
    /// # Returns
    ///
    /// - `AsyncSubAgentTaskRecord` - Scheduled task descriptor with assigned `task_id`.
    fn spawn_directive_subagent(&self, directive: &AiSubAgentDirective) -> AsyncSubAgentTaskRecord {
        let scheduler: AsyncSubAgentScheduler = self.subagent_scheduler();
        let mut profile: SubAgentProfile = scheduler
            .find_profile(directive.get_name())
            .unwrap_or_else(|| {
                let created: SubAgentProfile = directive.to_subagent_profile();
                scheduler.define_dynamic_profile(created.clone());
                created
            });
        if !directive.get_role().trim().is_empty() {
            let _: &mut SubAgentProfile = profile.set_role(directive.get_role().trim().to_string());
        }
        let brief: String = directive.get_brief().trim().to_string();
        let req: SubAgentDispatchRequest = SubAgentDispatchRequest::from_profile(
            &profile,
            brief,
            SUBAGENT_DIRECTIVE_SENDER.to_string(),
        );
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut resolved_models: ModelConfigStore = self.get_model_store().get_untracked();
            for item in resolved_models.get_mut_profiles().iter_mut() {
                let raw_key: String = item.get_api_key().clone();
                let resolved_key: String = self.resolve_runtime_secret(&raw_key);
                let _: &mut ModelProviderProfile = item.set_api_key(resolved_key);
            }
            if resolved_models.active_profile().is_some() {
                let bg_engine: AgentRuntimeEngine = self.get_engine().clone();
                let bg_profile: SubAgentProfile = profile.clone();
                let bg_charter: TaskCharter = self.get_task_charter().get_untracked();
                let bg_blackboard: CoordinationBlackboard = self.coordination_blackboard();
                return scheduler.spawn_async(
                    req,
                    move |dispatch_req: SubAgentDispatchRequest,
                          cancel_flag: Arc<AtomicBool>|
                          -> Result<String, String> {
                        let contract: WorkContract =
                            CoordinationBlackboard::build_subagent_work_contract(
                                &bg_profile,
                                &bg_charter,
                                &bg_blackboard,
                                dispatch_req.get_agent_name(),
                                dispatch_req.get_brief(),
                                Vec::new(),
                            );
                        AsyncSubAgentScheduler::execute_work_contract(
                            &bg_engine,
                            &resolved_models,
                            &bg_profile,
                            &contract,
                            &bg_blackboard,
                            &cancel_flag,
                        )
                        .map(|report: HandoverReport| report.render_compact_markdown())
                    },
                );
            }
        }
        scheduler.spawn_board_task(req)
    }

    /// Parses fenced `subagent` / `agent-spawn` directives from AI Markdown output, dynamically defining or dispatching sub-agents asynchronously.
    ///
    /// # Arguments
    ///
    /// - `&str` - Completed assistant Markdown output to scan for sub-agent directives.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of dynamic sub-agent directives processed (`Define`, `Spawn`, or `DispatchBatch` children).
    pub fn dispatch_ai_subagent_directives(&self, markdown: &str) -> usize {
        let active_id: String = self.get_active_thread_id().get_untracked();
        self.dispatch_ai_subagent_directives_for_thread(&active_id, markdown)
    }

    /// Parses fenced `subagent` / `agent-spawn` directives for `thread_id`, binding every spawned task strictly to `thread_id` so completions never leak into another session.
    ///
    /// # Arguments
    ///
    /// - `&str` - Originating conversation thread identifier.
    /// - `&str` - Completed assistant Markdown output to scan for sub-agent directives.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of dynamic sub-agent directives processed (`Define`, `Spawn`, or `DispatchBatch` children).
    pub fn dispatch_ai_subagent_directives_for_thread(
        &self,
        thread_id: &str,
        markdown: &str,
    ) -> usize {
        let directives: Vec<AiSubAgentDirective> =
            AsyncSubAgentScheduler::parse_ai_directives(markdown);
        if directives.is_empty() {
            return 0;
        }
        let scheduler: AsyncSubAgentScheduler = self.subagent_scheduler();
        let mut defined_count: usize = 0;
        let mut spawned_ids: Vec<String> = Vec::new();
        for directive in directives.iter() {
            match directive.get_action() {
                AiSubAgentDirectiveAction::Define => {
                    let profile: SubAgentProfile = directive.to_subagent_profile();
                    scheduler.define_dynamic_profile(profile);
                    defined_count = defined_count.saturating_add(1);
                }
                AiSubAgentDirectiveAction::Spawn => {
                    let rec: AsyncSubAgentTaskRecord = self.spawn_directive_subagent(directive);
                    {
                        let Self {
                            subagent_task_threads,
                            ..
                        } = self;
                        let _: Option<String> = subagent_task_threads
                            .borrow_mut()
                            .insert(rec.get_task_id().clone(), thread_id.to_string());
                    }
                    spawned_ids.push(format!("{} ({})", rec.get_agent_name(), rec.get_task_id()));
                }
                AiSubAgentDirectiveAction::DispatchBatch => {
                    for child in directive.get_agents().iter() {
                        let rec: AsyncSubAgentTaskRecord = self.spawn_directive_subagent(child);
                        {
                            let Self {
                                subagent_task_threads,
                                ..
                            } = self;
                            let _: Option<String> = subagent_task_threads
                                .borrow_mut()
                                .insert(rec.get_task_id().clone(), thread_id.to_string());
                        }
                        spawned_ids.push(format!(
                            "{} ({})",
                            rec.get_agent_name(),
                            rec.get_task_id()
                        ));
                    }
                }
                AiSubAgentDirectiveAction::Wait => {}
            }
        }
        let total: usize = defined_count.saturating_add(spawned_ids.len());
        if defined_count > 0 || !spawned_ids.is_empty() {
            self.persist_unified_client_config();
            let notice: String = if spawned_ids.is_empty() {
                format!("Defined {defined_count} dynamic sub-agent profile(s) from AI output.")
            } else {
                format!("Dispatched async sub-agent(s): {}", spawned_ids.join(", "))
            };
            let _: bool = self.get_status_banner().set_if_changed(notice.clone());
            self.push_log(LogLevel::Info, LOG_SRC_SWARM, notice);
        }
        total
    }

    /// Non-blockingly drains completed asynchronous sub-agent tasks from the shared scheduler inbox into chat and logs.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one completed sub-agent result was delivered.
    pub fn poll_async_subagents(&self) -> bool {
        let completed: Vec<AsyncSubAgentTaskRecord> =
            self.subagent_scheduler().drain_completed_inbox();
        if completed.is_empty() {
            return false;
        }
        for rec in completed.into_iter() {
            let body: String = if rec.get_state() == AsyncSubAgentTaskState::Completed {
                format!(
                    "**Sub-agent `@{}`** ({} · `{}` · {}ms)\n\n{}",
                    rec.get_agent_name(),
                    rec.get_role(),
                    rec.get_task_id(),
                    rec.get_duration_ms(),
                    rec.get_output()
                )
            } else {
                format!(
                    "**Sub-agent `@{}`** ({} · `{}` · {})\n\n{}",
                    rec.get_agent_name(),
                    rec.get_role(),
                    rec.get_task_id(),
                    rec.get_state().display_label(),
                    rec.get_error()
                )
            };
            let level: LogLevel = if rec.get_state() == AsyncSubAgentTaskState::Completed {
                LogLevel::Info
            } else {
                LogLevel::Warn
            };
            self.push_log(
                level,
                LOG_SRC_SWARM,
                format!(
                    "Sub-agent @{} ({}) finished [{}] in {}ms",
                    rec.get_agent_name(),
                    rec.get_task_id(),
                    rec.get_state().display_label(),
                    rec.get_duration_ms()
                ),
            );
            let origin_thread_id: String = {
                let Self {
                    subagent_task_threads,
                    ..
                } = self;
                subagent_task_threads
                    .borrow_mut()
                    .remove(rec.get_task_id().as_str())
                    .unwrap_or_else(|| self.get_active_thread_id().get_untracked())
            };
            let succeeded: bool = rec.get_state() == AsyncSubAgentTaskState::Completed;
            let est_tokens: u64 = Self::estimate_text_tokens(rec.get_output().as_str());
            let mut sub_ev: SessionUsageEvent = SessionUsageEvent::default();
            let _: &mut SessionUsageEvent = sub_ev
                .set_timestamp_epoch_secs(current_epoch_secs())
                .set_thread_id(origin_thread_id.clone())
                .set_thread_title(format!("@{}", rec.get_agent_name()))
                .set_provider_name(LOG_SRC_SWARM.to_string())
                .set_model_id(self.get_active_model().get_untracked())
                .set_completion_tokens(est_tokens)
                .set_total_tokens(est_tokens)
                .set_elapsed_ms(rec.get_duration_ms())
                .set_success(succeeded)
                .set_source(UsageEventSource::SubAgent);
            self.record_usage_event(sub_ev);
            let _: String = self.append_message_to_thread_returning_id(
                &origin_thread_id,
                ChatRole::Assistant,
                &format!("@{}", rec.get_agent_name()),
                (body, String::new()),
                Vec::new(),
                None,
            );
        }
        true
    }

    /// Returns a cloned thread-safe handle to the local [`AnalyticsStore`].
    ///
    /// # Returns
    ///
    /// - `AnalyticsStore` - Shared local usage analytics store handle.
    #[must_use]
    pub fn analytics_store(&self) -> AnalyticsStore {
        let Self {
            analytics_store, ..
        } = self;
        analytics_store.clone()
    }

    /// Re-aggregates the active [`AnalyticsDashboardSnapshot`] and available model list from [`AnalyticsStore`].
    pub fn refresh_analytics_snapshot(&self) {
        let gran: AnalyticsGranularity = self.get_analytics_granularity().get_untracked();
        let filter: Option<String> = self.get_analytics_model_filter().get_untracked();
        let now_epoch: u64 = current_epoch_secs();
        let unfiltered: AnalyticsDashboardSnapshot =
            self.analytics_store().aggregate(gran, now_epoch, None);
        let models: Vec<String> = unfiltered
            .get_models()
            .iter()
            .map(|row: &AnalyticsModelBreakdown| row.get_model_id().clone())
            .collect();
        let snap: AnalyticsDashboardSnapshot = if filter.is_some() {
            self.analytics_store()
                .aggregate(gran, now_epoch, filter.as_deref())
        } else {
            unfiltered
        };
        let _: bool = self.get_analytics_available_models().set(models);
        let _: bool = self.get_analytics_snapshot().set(snap);
    }

    /// Updates the active Session Analytics time granularity (`Minute` .. `Year`) and recomputes charts immediately.
    ///
    /// # Arguments
    ///
    /// - `AnalyticsGranularity` - Selected chart time bucket granularity.
    pub fn select_analytics_granularity(&self, granularity: AnalyticsGranularity) {
        let _: bool = self.get_analytics_granularity().set_if_changed(granularity);
        self.refresh_analytics_snapshot();
    }

    /// Updates the active Session Analytics model filter (`None` = All Models) and recomputes charts immediately.
    ///
    /// # Arguments
    ///
    /// - `Option<String>` - Optional target model identifier filter.
    pub fn select_analytics_model_filter(&self, model_filter: Option<String>) {
        let _: bool = self
            .get_analytics_model_filter()
            .set_if_changed(model_filter);
        self.refresh_analytics_snapshot();
    }

    /// Appends a single [`SessionUsageEvent`] to persistent local analytics and immediately refreshes dashboard signals.
    ///
    /// # Arguments
    ///
    /// - `SessionUsageEvent` - Recorded chat, scheduled, or sub-agent usage telemetry record.
    pub fn record_session_usage_event(&self, event: SessionUsageEvent) {
        self.record_usage_event(event);
    }

    /// Appends a single [`SessionUsageEvent`] to persistent local analytics and refreshes dashboard signals.
    ///
    /// # Arguments
    ///
    /// - `SessionUsageEvent` - Recorded chat, scheduled, or sub-agent usage telemetry record.
    fn record_usage_event(&self, event: SessionUsageEvent) {
        let _: Result<(), String> = self.analytics_store().record_event(event);
        self.refresh_live_config_fingerprints();
        self.refresh_analytics_snapshot();
        Context::notify_frame_needed();
    }

    /// Returns a cloned handle to the long-running agent-internal [`LongRunningScheduleEngine`].
    ///
    /// # Returns
    ///
    /// - `LongRunningScheduleEngine` - Shared long-running background scheduler handle.
    #[must_use]
    pub fn schedule_engine(&self) -> LongRunningScheduleEngine {
        let Self {
            schedule_engine, ..
        } = self;
        schedule_engine.clone()
    }

    /// Cooperatively cancels an actively running long-running scheduled task by identifier.
    ///
    /// # Arguments
    ///
    /// - `&str` - Scheduled task identifier to cancel.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an in-flight run existed and was signalled to cancel.
    pub fn cancel_scheduled_task_run(&self, task_id: &str) -> bool {
        self.schedule_engine().cancel_task_run(task_id)
    }

    /// Returns whether a scheduled task currently has an active isolated background run in flight.
    ///
    /// # Arguments
    ///
    /// - `&str` - Scheduled task identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the task is actively running.
    #[must_use]
    pub fn is_scheduled_task_running(&self, task_id: &str) -> bool {
        self.schedule_engine().is_task_running(task_id)
    }

    /// Builds an isolated background execution closure for [`LongRunningScheduleEngine`] that never clobbers foreground chat state.
    ///
    /// # Returns
    ///
    /// - `impl Fn(ScheduleRunContext) -> Result<ScheduleRunOutput, String>` - Closure executing one [`ScheduleRunContext`] against the active model profile and plugin registry.
    fn make_isolated_schedule_runner(
        &self,
    ) -> impl Fn(ScheduleRunContext) -> Result<ScheduleRunOutput, String> + Send + Sync + 'static
    {
        let bg_engine: AgentRuntimeEngine = self.get_engine().clone();
        let store: ModelConfigStore = self.get_model_store().get_untracked();
        let mut active_profile: Option<ModelProviderProfile> = store.active_profile().cloned();
        if let Some(ref mut profile) = active_profile {
            let resolved_key: String = self.resolve_runtime_secret(profile.get_api_key());
            profile.set_api_key(resolved_key);
        }
        let Self {
            plugin_registry, ..
        } = self;
        let bg_registry: SharedPluginRegistry = Arc::clone(plugin_registry);
        let active_plugin_tools: Vec<PluginToolSpec> = self
            .read_plugin_registry()
            .active_tools()
            .into_iter()
            .map(|(_, spec): (String, PluginToolSpec)| spec)
            .collect();
        let persona_trimmed: String = self
            .get_user_preferences()
            .get_untracked()
            .get_custom_system_persona()
            .trim()
            .to_string();
        let custom_persona: Option<String> = if persona_trimmed.is_empty() {
            None
        } else {
            Some(persona_trimmed)
        };
        move |ctx: ScheduleRunContext| -> Result<ScheduleRunOutput, String> {
            let prompt_text: String = ctx.effective_prompt();
            let Some(profile) = active_profile.as_ref() else {
                return Ok(ScheduleRunOutput::from_text(format!(
                    "{MSG_SCHED_NO_MODEL} ({prompt_text})"
                )));
            };
            #[cfg(not(target_arch = "wasm32"))]
            {
                let history: Vec<LlmChatMessage> =
                    vec![LlmChatMessage::new(LlmMessageRole::User, prompt_text)];
                let cancel_tok: Arc<AtomicBool> = ctx.cancel_token();
                let run_registry: SharedPluginRegistry = Arc::clone(&bg_registry);
                let turn: LlmAgentTurnResult =
                    ProviderStepResponse::run_agent_turn_streaming_with_plugins(
                        &bg_engine,
                        profile,
                        &history,
                        (&active_plugin_tools, custom_persona.as_deref()),
                        &cancel_tok,
                        |_: LlmStreamEvent| {},
                        move |req: &PluginToolCallRequest| -> Option<PluginToolCallResult> {
                            let mut guard: RwLockWriteGuard<'_, PluginRegistry> =
                                run_registry.blocking_write();
                            guard.dispatch_tool_call(req)
                        },
                    )?;
                let md: String = turn.get_assistant_markdown().clone();
                let ckpt: String = md.chars().take(240).collect();
                Ok(ScheduleRunOutput::with_checkpoint(md, ckpt))
            }
            #[cfg(target_arch = "wasm32")]
            {
                let _: (
                    &AgentRuntimeEngine,
                    &ModelProviderProfile,
                    &SharedPluginRegistry,
                    &[PluginToolSpec],
                    &Option<String>,
                ) = (
                    &bg_engine,
                    profile,
                    &bg_registry,
                    &active_plugin_tools,
                    &custom_persona,
                );
                Ok(ScheduleRunOutput::from_text(format!(
                    "{MSG_WEB_SCHEDULE_DIRECT_HINT} ({prompt_text})"
                )))
            }
        }
    }

    /// Non-blockingly drains pending [`ClientControlAction`] requests emitted by ALL running background LLM tool calls and executes them live on the UI thread.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one live client-control action was processed.
    pub fn poll_client_control_requests(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut batch: Vec<ScopedClientControlRequest> = Vec::new();
            {
                let Self {
                    active_thread_runs, ..
                } = self;
                let mut runs_map: RefMut<'_, BTreeMap<String, ActiveThreadRun>> =
                    active_thread_runs.borrow_mut();
                for (tid, run) in runs_map.iter_mut() {
                    let mut per_thread: Vec<PendingClientControlRequest> = Vec::new();
                    run.drain_client_control_requests(&mut per_thread);
                    for (action, resp_tx) in per_thread.into_iter() {
                        batch.push((tid.clone(), action, resp_tx));
                    }
                }
            }
            if batch.is_empty() {
                return false;
            }
            for (tid, action, resp_tx) in batch.into_iter() {
                let res: Result<Value, String> =
                    self.execute_client_control_action_for_thread(&tid, action);
                let _: Result<(), SendError<Result<Value, String>>> = resp_tx.send(res);
            }
            true
        }
    }

    /// Executes a typed [`ClientControlAction`] directly on the live UI state and returns structured JSON for the calling AI tool.
    ///
    /// # Arguments
    ///
    /// - `ClientControlAction` - Validated client capability command emitted by the LLM.
    ///
    /// # Returns
    ///
    /// - `Result<Value, String>` - Structured JSON execution result or human-readable error.
    pub fn execute_client_control_action(
        &self,
        action: ClientControlAction,
    ) -> Result<Value, String> {
        match action {
            ClientControlAction::ListThreads => {
                self.sync_active_thread_snapshot();
                let active_id: String = self.get_active_thread_id().get_untracked();
                let items: Vec<Value> = self
                    .get_threads()
                    .get_untracked()
                    .iter()
                    .map(|t: &AgentConversationThread| {
                        json!({
                            "id": t.get_id(),
                            TKEY_TITLE: t.get_title(),
                            "updated_at": t.get_updated_at(),
                            "message_count": t.get_messages().len(),
                            TKEY_ACTIVE: t.get_id().as_str() == active_id.as_str(),
                        })
                    })
                    .collect();
                Ok(json!({ "ok": true, TKEY_ACTIVE_THREAD_ID: active_id, "threads": items }))
            }
            ClientControlAction::ReadThread { thread_id, last_n } => {
                self.sync_active_thread_snapshot();
                let threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
                let Some(target) = threads
                    .iter()
                    .find(|t: &&AgentConversationThread| t.get_id().as_str() == thread_id.as_str())
                else {
                    return Err(format!("Thread `{thread_id}` not found."));
                };
                let all_msgs: &[ChatMessageData] = target.get_messages().as_slice();
                let take_count: usize = last_n.unwrap_or(all_msgs.len()).min(all_msgs.len());
                let start_idx: usize = all_msgs.len().saturating_sub(take_count);
                let slice_json: Vec<Value> = all_msgs[start_idx..]
                    .iter()
                    .map(|m: &ChatMessageData| {
                        json!({
                            "id": m.get_id(),
                            "role": format!("{:?}", m.get_role()),
                            "author": m.get_author(),
                            "content": m.get_content(),
                        })
                    })
                    .collect();
                Ok(json!({
                    "ok": true,
                    TKEY_THREAD_ID: target.get_id(),
                    TKEY_TITLE: target.get_title(),
                    "messages": slice_json,
                }))
            }
            ClientControlAction::TakeoverThread {
                thread_id,
                handoff_message,
                switch_view,
            } => {
                let exists: bool = self
                    .get_threads()
                    .get_untracked()
                    .iter()
                    .any(|t: &AgentConversationThread| t.get_id().as_str() == thread_id.as_str());
                if !exists {
                    return Err(format!("Thread `{thread_id}` not found."));
                }
                self.select_thread(&thread_id);
                if switch_view {
                    self.switch_center_view(WorkspaceCenterView::Chat);
                }
                if let Some(note) = handoff_message
                    && !note.trim().is_empty()
                {
                    self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, note, Vec::new());
                }
                Ok(json!({ "ok": true, TKEY_ACTIVE_THREAD_ID: thread_id, "switched": switch_view }))
            }
            ClientControlAction::CreateThread {
                title,
                initial_message,
            } => {
                let new_id: String = self.create_new_thread();
                if let Some(custom_title) = title
                    && !custom_title.trim().is_empty()
                {
                    let mut threads: Vec<AgentConversationThread> =
                        self.get_threads().get_untracked();
                    let clean_custom: String = custom_title.trim().to_string();
                    if let Some(entry) =
                        threads.iter_mut().find(|t: &&mut AgentConversationThread| {
                            t.get_id().as_str() == new_id.as_str()
                        })
                    {
                        let _: &mut AgentConversationThread = entry.set_title(clean_custom.clone());
                    }
                    let _: bool = self.get_threads().set(threads);
                    if self.get_active_thread_id().get_untracked().as_str() == new_id.as_str() {
                        self.sync_active_thread_title(&clean_custom);
                    }
                }
                if let Some(msg) = initial_message
                    && !msg.trim().is_empty()
                {
                    self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, msg, Vec::new());
                }
                Ok(json!({ "ok": true, TKEY_THREAD_ID: new_id }))
            }
            ClientControlAction::ScheduleList => {
                let tasks: Vec<ScheduledAgentTask> = self.get_scheduled_tasks().get_untracked();
                Ok(json!({ "ok": true, "count": tasks.len(), "tasks": tasks }))
            }
            ClientControlAction::ScheduleCreate {
                name,
                prompt,
                interval_secs,
                enabled,
            } => {
                let mut created: ScheduledAgentTask =
                    self.add_scheduled_task(&name, &prompt, interval_secs)?;
                if !enabled {
                    self.toggle_scheduled_task(created.get_id());
                    let _: &mut ScheduledAgentTask = created.set_enabled(false);
                }
                Ok(json!({ "ok": true, TKEY_TASK: created }))
            }
            ClientControlAction::ScheduleUpdate {
                task_id,
                name,
                prompt,
                interval_secs,
                enabled,
            } => {
                let mut tasks: Vec<ScheduledAgentTask> = self.get_scheduled_tasks().get_untracked();
                let Some(task) = tasks
                    .iter_mut()
                    .find(|t: &&mut ScheduledAgentTask| t.get_id().as_str() == task_id.as_str())
                else {
                    return Err(format!("Scheduled task `{task_id}` not found."));
                };
                if let Some(new_name) = name
                    && !new_name.trim().is_empty()
                {
                    let _: &mut ScheduledAgentTask = task.set_name(new_name.trim().to_string());
                }
                if let Some(new_prompt) = prompt
                    && !new_prompt.trim().is_empty()
                {
                    let _: &mut ScheduledAgentTask = task.set_prompt(new_prompt.trim().to_string());
                }
                if let Some(new_interval) = interval_secs {
                    let clamped: u64 = new_interval.max(1);
                    let _: &mut ScheduledAgentTask = task.set_interval_secs(clamped);
                    let _: &mut ScheduledAgentTask =
                        task.set_next_run_epoch_secs(current_epoch_secs().saturating_add(clamped));
                }
                if let Some(next_en) = enabled {
                    let _: &mut ScheduledAgentTask = task.set_enabled(next_en);
                }
                let updated: ScheduledAgentTask = task.clone();
                self.commit_scheduled_tasks(tasks);
                Ok(json!({ "ok": true, TKEY_TASK: updated }))
            }
            ClientControlAction::ScheduleDelete { task_id } => {
                let before: usize = self.get_scheduled_tasks().get_untracked().len();
                self.delete_scheduled_task(&task_id);
                let after: usize = self.get_scheduled_tasks().get_untracked().len();
                Ok(json!({ "ok": true, "deleted": after < before, TKEY_TASK_ID: task_id }))
            }
            ClientControlAction::ScheduleRunNow { task_id } => {
                let triggered: bool = self.run_scheduled_task_now(&task_id);
                if triggered {
                    Ok(json!({ "ok": true, "triggered": true, TKEY_TASK_ID: task_id }))
                } else {
                    Err(format!("Scheduled task `{task_id}` could not be started."))
                }
            }
            ClientControlAction::SetTheme { scheme, mode } => {
                if let Some(ref scheme_raw) = scheme {
                    let resolved: DesignScheme = resolve_design_scheme_by_name(scheme_raw);
                    self.select_design_scheme(resolved);
                }
                if let Some(ref mode_raw) = mode {
                    let lower: String = mode_raw.trim().to_ascii_lowercase();
                    let sys_dark: bool = Context::has()
                        && Context::current().get_system_prefers_dark().get_untracked();
                    if lower == THEME_MODE_SYSTEM {
                        self.set_theme_mode_preference(ThemeModePreference::System, sys_dark);
                    } else if lower == THEME_MODE_DARK {
                        self.set_theme_mode_preference(ThemeModePreference::Dark, sys_dark);
                    } else if lower == THEME_MODE_LIGHT {
                        self.set_theme_mode_preference(ThemeModePreference::Light, sys_dark);
                    } else {
                        self.toggle_theme_mode();
                    }
                }
                let prefs: UserPreferences = self.get_user_preferences().get_untracked();
                Ok(json!({
                    "ok": true,
                    "design_scheme": prefs.get_design_scheme(),
                    "theme_mode": prefs.get_theme_mode(),
                }))
            }
            ClientControlAction::UpdatePreferences(patch) => {
                let cur: UserPreferences = self.get_user_preferences().get_untracked();
                let next: UserPreferences = patch.apply_to_preferences(&cur);
                self.update_preferences(next.clone());
                Ok(json!({ "ok": true, "preferences": next }))
            }
            ClientControlAction::SwitchView { view_id } => {
                self.select_plugin_view(&view_id);
                Ok(json!({
                    "ok": true,
                    "active_view_id": self.get_active_plugin_view_id().get_untracked(),
                }))
            }
            ClientControlAction::OpenFile { path, mode } => {
                self.open_file_preview(&path);
                let stage_mode: CodeStageMode = match mode {
                    ClientFileOpenMode::Preview => CodeStageMode::Preview,
                    ClientFileOpenMode::Diff => {
                        self.refresh_active_file_git_diff();
                        CodeStageMode::Diff
                    }
                };
                let _: bool = self.get_code_stage_mode().set_if_changed(stage_mode);
                Ok(json!({ "ok": true, "path": path, "mode": format!("{mode:?}") }))
            }
            ClientControlAction::TogglePane { pane, open } => {
                match pane {
                    ClientPaneTarget::Left => {
                        let _: bool = self.get_left_pane_open().set_if_changed(open);
                    }
                    ClientPaneTarget::Right => {
                        let _: bool = self.get_right_pane_open().set_if_changed(open);
                    }
                }
                Ok(json!({ "ok": true, "pane": format!("{pane:?}"), "open": open }))
            }
            ClientControlAction::ListPlugins => {
                let snaps: Vec<Value> = self
                    .get_plugin_snapshots()
                    .get_untracked()
                    .iter()
                    .map(|snap: &PluginStatusSnapshot| {
                        json!({
                            "id": snap.get_manifest().get_id(),
                            TKEY_NAME: snap.get_manifest().get_name(),
                            TKEY_ENABLED: snap.get_enabled(),
                            "locked": snap.get_locked(),
                        })
                    })
                    .collect();
                Ok(json!({ "ok": true, "plugins": snaps }))
            }
            ClientControlAction::TogglePlugin { plugin_id, enabled } => {
                match self.toggle_plugin(&plugin_id, enabled) {
                    Ok(()) => {
                        Ok(json!({ "ok": true, TKEY_PLUGIN_ID: plugin_id, TKEY_ENABLED: enabled }))
                    }
                    Err(err) => Err(err.summary()),
                }
            }
            ClientControlAction::ImportPluginJson { manifest_json } => {
                match self.import_plugin_from_json(&manifest_json, true) {
                    Ok(outcome) => Ok(json!({
                        "ok": true,
                        TKEY_PLUGIN_ID: outcome.get_manifest().get_id(),
                        "reloaded": outcome.get_replaced_existing(),
                    })),
                    Err(err) => Err(err.summary()),
                }
            }
            ClientControlAction::ListModels => {
                let store: ModelConfigStore = self.get_model_store().get_untracked();
                let list: Vec<Value> = store
                    .get_profiles()
                    .iter()
                    .map(|p: &ModelProviderProfile| {
                        json!({
                            "id": p.get_id(),
                            TKEY_NAME: p.get_name(),
                            "model_id": p.get_model_id(),
                            TKEY_ACTIVE: p.get_id().as_str() == store.get_active_profile_id().as_str(),
                        })
                    })
                    .collect();
                Ok(json!({
                    "ok": true,
                    "active_profile_id": store.get_active_profile_id(),
                    "profiles": list,
                }))
            }
            ClientControlAction::SelectModel { profile_id } => {
                if self.select_model_profile(&profile_id) {
                    Ok(
                        json!({ "ok": true, "active_model": self.get_active_model().get_untracked() }),
                    )
                } else {
                    Err(format!("Model profile `{profile_id}` not found."))
                }
            }
            ClientControlAction::SetPermissionMode { mode } => {
                self.set_permission_mode(mode);
                Ok(json!({ "ok": true, "mode": mode.display_label() }))
            }
            ClientControlAction::CompactContext { keep_recent_turns } => {
                let arg_str: Option<String> = keep_recent_turns.map(|n: usize| format!("{n}"));
                if let Some(ref n_str) = arg_str {
                    self.handle_compact_command(Some(&format!("{COMPACT_SUBCMD_KEEP} {n_str}")));
                }
                self.handle_compact_command(None);
                Ok(json!({ "ok": true }))
            }
            ClientControlAction::VoiceSpeak { text } => {
                self.speak_text_now(&text);
                Ok(json!({ "ok": true }))
            }
            ClientControlAction::VoiceStop => {
                self.stop_voice_speaking();
                Ok(json!({ "ok": true }))
            }
            ClientControlAction::VoiceConfig(patch) => {
                let cur: VoiceConfig = self.get_voice_config().get_untracked();
                let next: VoiceConfig = patch.apply_to_voice_config(&cur);
                self.update_voice_config(next.clone());
                Ok(json!({ "ok": true, "voice": next }))
            }
            ClientControlAction::SetLocale { locale } => {
                self.set_ui_locale(locale);
                let effective: AppLocale = self.active_locale_untracked();
                Ok(json!({
                    "ok": true,
                    "requested_locale": locale.tag(),
                    "effective_locale": effective.tag(),
                    "rtl": effective.is_rtl(),
                }))
            }
            ClientControlAction::ExportThread { format } => {
                let export_fmt: ExportFormat = match format {
                    ClientExportFormat::Markdown => ExportFormat::Markdown,
                    ClientExportFormat::Json => ExportFormat::Json,
                };
                let (dest, stats): (PathBuf, RedactionStats) =
                    self.export_active_thread_with_notice(export_fmt)?;
                let fmt_label: &str = match format {
                    ClientExportFormat::Markdown => CLIENT_EXPORT_FORMAT_MD,
                    ClientExportFormat::Json => CLIENT_EXPORT_FORMAT_JSON,
                };
                Ok(json!({
                    "ok": true,
                    "format": fmt_label,
                    "path": dest.display().to_string(),
                    "redacted_count": stats.total(),
                    "summary": stats.summary_text(),
                }))
            }
            ClientControlAction::GetClientSnapshot => {
                let model_store: ModelConfigStore = self.get_model_store().get_untracked();
                let models_summary: Vec<Value> = model_store
                    .get_profiles()
                    .iter()
                    .map(|p: &ModelProviderProfile| {
                        Self::cc_json_obj([
                            (CC_SNAP_KEY_ID, json!(p.get_id())),
                            (CC_SNAP_KEY_NAME, json!(p.get_name())),
                            (CC_SNAP_KEY_WIRE_API, json!(p.get_wire_api().as_str())),
                            (CC_SNAP_KEY_BASE_URL, json!(p.get_base_url())),
                            (CC_SNAP_KEY_MODEL_ID, json!(p.get_model_id())),
                            (
                                CC_SNAP_KEY_HAS_API_KEY,
                                json!(!p.get_api_key().trim().is_empty()),
                            ),
                            (CC_SNAP_KEY_CONTEXT_WINDOW, json!(p.get_context_window())),
                            (CC_SNAP_KEY_MAX_TOKENS, json!(p.get_max_tokens())),
                            (CC_SNAP_KEY_TEMPERATURE, json!(p.get_temperature())),
                            (
                                CC_SNAP_KEY_ACTIVE,
                                json!(
                                    p.get_id().as_str()
                                        == model_store.get_active_profile_id().as_str()
                                ),
                            ),
                        ])
                    })
                    .collect();
                let plugins_summary: Vec<Value> = self
                    .get_plugin_snapshots()
                    .get_untracked()
                    .iter()
                    .map(|snap: &PluginStatusSnapshot| {
                        Self::cc_json_obj([
                            (CC_SNAP_KEY_ID, json!(snap.get_manifest().get_id())),
                            (CC_SNAP_KEY_NAME, json!(snap.get_manifest().get_name())),
                            (CC_SNAP_KEY_ENABLED, json!(snap.get_enabled())),
                            (
                                CC_SNAP_KEY_LOCKED,
                                json!(
                                    snap.get_manifest().get_lock_policy()
                                        != PluginLockPolicy::Optional
                                ),
                            ),
                        ])
                    })
                    .collect();
                let prog: ProgressiveContextState = self.get_progressive_state().get_untracked();
                let mcp_list: Vec<Value> = prog
                    .get_mcp_servers()
                    .iter()
                    .map(|srv: &DiscoveredMcpServer| {
                        Self::cc_json_obj([
                            (CC_SNAP_KEY_NAME, json!(srv.get_name())),
                            (CC_SNAP_KEY_TRANSPORT, json!(srv.get_transport())),
                            (CC_SNAP_KEY_TARGET, json!(srv.get_command_or_url())),
                            (CC_SNAP_KEY_ARGS, json!(srv.get_args())),
                        ])
                    })
                    .collect();
                let skills_list: Vec<String> = prog.get_active_skills().keys().cloned().collect();
                let active_tid: String = self.get_active_thread_id().get_untracked();
                let threads_list: Vec<Value> = self
                    .get_threads()
                    .get_untracked()
                    .iter()
                    .map(|t: &AgentConversationThread| {
                        Self::cc_json_obj([
                            (CC_SNAP_KEY_ID, json!(t.get_id())),
                            (CC_SNAP_KEY_TITLE, json!(t.get_title())),
                            (CC_SNAP_KEY_MESSAGE_COUNT, json!(t.get_messages().len())),
                            (
                                CC_SNAP_KEY_ACTIVE,
                                json!(t.get_id().as_str() == active_tid.as_str()),
                            ),
                            (
                                CC_SNAP_KEY_PERMISSION_MODE,
                                json!(
                                    t.get_permission_mode()
                                        .map(|m: PermissionMode| m.display_label())
                                ),
                            ),
                        ])
                    })
                    .collect();
                let paired_list: Vec<Value> = self
                    .get_paired_pcs()
                    .get_untracked()
                    .iter()
                    .map(|pc: &PairedPcProfile| {
                        Self::cc_json_obj([
                            (CC_SNAP_KEY_ID, json!(pc.get_id())),
                            (CC_SNAP_KEY_NAME, json!(pc.get_name())),
                            (CC_SNAP_KEY_ENDPOINT_URL, json!(pc.get_endpoint_url())),
                            (CC_SNAP_KEY_ONLINE, json!(pc.get_online())),
                            (CC_SNAP_KEY_WORKSPACE_NAME, json!(pc.get_workspace_name())),
                            (CC_SNAP_KEY_ACTIVE_MODEL, json!(pc.get_model_label())),
                        ])
                    })
                    .collect();
                let memories: Value = self
                    .execute_memory_plugin_tool(
                        TOOL_ALIAS_MEMORY_RECALL,
                        CC_MEM_WILDCARD_ARGS.to_string(),
                        false,
                    )
                    .unwrap_or_else(|_| Value::Array(Vec::new()));
                let recent_logs: Vec<Value> = self
                    .get_log_entries()
                    .get_untracked()
                    .iter()
                    .rev()
                    .take(40)
                    .map(|entry: &LogEntry| {
                        Self::cc_json_obj([
                            (CC_SNAP_KEY_TIMESTAMP, json!(entry.get_timestamp())),
                            (CC_SNAP_KEY_SOURCE, json!(entry.get_source())),
                            (CC_SNAP_KEY_MESSAGE, json!(entry.get_message())),
                        ])
                    })
                    .collect();
                let theme_tok: ThemeTokens = self.get_theme().get_tokens().get();
                let voice_cfg: VoiceConfig = self.get_voice_config().get_untracked();
                let voice_status: VoiceEngineStatus = self.voice_engine().status();
                let prefs: UserPreferences = self.get_user_preferences().get_untracked();
                let schedules: Vec<ScheduledAgentTask> = self.get_scheduled_tasks().get_untracked();
                let analytics_snap: AnalyticsDashboardSnapshot =
                    self.get_analytics_snapshot().get_untracked();
                let swarm_snap: SwarmBoardSnapshot =
                    self.get_swarm_board_snapshot().get_untracked();
                let charter: TaskCharter = self.get_task_charter().get_untracked();
                let theme_obj: Value = Self::cc_json_obj([
                    (
                        CC_SNAP_KEY_SCHEME,
                        json!(format!("{:?}", theme_tok.get_scheme())),
                    ),
                    (
                        CC_SNAP_KEY_MODE,
                        json!(format!("{:?}", theme_tok.get_mode())),
                    ),
                    (
                        CC_SNAP_KEY_PREFERENCE,
                        json!(format!("{:?}", prefs.get_theme_mode())),
                    ),
                ]);
                let models_obj: Value = Self::cc_json_obj([
                    (
                        CC_SNAP_KEY_ACTIVE_PROFILE_ID,
                        json!(model_store.get_active_profile_id()),
                    ),
                    (CC_SNAP_KEY_PROFILES, json!(models_summary)),
                ]);
                let analytics_obj: Value = Self::cc_json_obj([
                    (
                        CC_SNAP_KEY_TOTAL_TOKENS,
                        json!(analytics_snap.get_total_tokens()),
                    ),
                    (
                        CC_SNAP_KEY_TOTAL_TURNS,
                        json!(analytics_snap.get_total_turns()),
                    ),
                    (
                        CC_SNAP_KEY_CACHE_HIT_RATE_PCT,
                        json!(analytics_snap.get_cache_hit_rate_pct()),
                    ),
                    (
                        CC_SNAP_KEY_AVG_LATENCY_MS,
                        json!(analytics_snap.get_avg_latency_ms()),
                    ),
                ]);
                let swarm_obj: Value = Self::cc_json_obj([
                    (CC_SNAP_KEY_TITLE, json!(swarm_snap.get_title())),
                    (
                        CC_SNAP_KEY_WORKER_COUNT,
                        json!(swarm_snap.get_workers().len()),
                    ),
                    (
                        CC_SNAP_KEY_MESSAGE_COUNT,
                        json!(swarm_snap.get_messages().len()),
                    ),
                ]);
                Ok(Self::cc_json_obj([
                    (CC_SNAP_KEY_OK, json!(true)),
                    (
                        CC_SNAP_KEY_ACTIVE_VIEW_ID,
                        json!(self.get_active_plugin_view_id().get_untracked()),
                    ),
                    (CC_SNAP_KEY_ACTIVE_THREAD_ID, json!(active_tid)),
                    (
                        CC_SNAP_KEY_ACTIVE_LOCALE,
                        json!(self.active_locale_untracked().tag()),
                    ),
                    (
                        CC_SNAP_KEY_WORKSPACE_PATH,
                        json!(self.get_workspace_path().get_untracked()),
                    ),
                    (
                        CC_SNAP_KEY_RECENT_WORKSPACES,
                        json!(self.get_recent_workspaces().get_untracked()),
                    ),
                    (CC_SNAP_KEY_THEME, theme_obj),
                    (
                        CC_SNAP_KEY_PERMISSION_MODE,
                        json!(
                            self.get_permission_policy()
                                .get_untracked()
                                .get_mode()
                                .display_label()
                        ),
                    ),
                    (
                        CC_SNAP_KEY_CHAT_EXECUTION_MODE,
                        json!(format!(
                            "{:?}",
                            self.get_chat_execution_mode().get_untracked()
                        )),
                    ),
                    (CC_SNAP_KEY_PREFERENCES, json!(prefs)),
                    (CC_SNAP_KEY_VOICE_CONFIG, json!(voice_cfg)),
                    (
                        CC_SNAP_KEY_INSTALLED_VOICE_MODELS,
                        json!(voice_status.get_installed_model_ids()),
                    ),
                    (CC_SNAP_KEY_MODELS, models_obj),
                    (CC_SNAP_KEY_PLUGINS, json!(plugins_summary)),
                    (CC_SNAP_KEY_MCP_SERVERS, json!(mcp_list)),
                    (CC_SNAP_KEY_SKILLS, json!(skills_list)),
                    (CC_SNAP_KEY_SCHEDULES, json!(schedules)),
                    (CC_SNAP_KEY_PAIRED_PCS, json!(paired_list)),
                    (CC_SNAP_KEY_THREADS, json!(threads_list)),
                    (CC_SNAP_KEY_LONG_TERM_MEMORY, memories),
                    (CC_SNAP_KEY_ANALYTICS, analytics_obj),
                    (CC_SNAP_KEY_SWARM, swarm_obj),
                    (CC_SNAP_KEY_TASK_CHARTER, json!(charter)),
                    (CC_SNAP_KEY_RECENT_LOGS, json!(recent_logs)),
                ]))
            }
            ClientControlAction::MemoryRemember { content, category } => {
                let cat: String = category.unwrap_or_else(|| CC_MEM_DEFAULT_CATEGORY.to_string());
                let args: String = Self::cc_json_obj([
                    (CC_MEM_KEY_CONTENT, json!(content)),
                    (CC_MEM_KEY_CATEGORY, json!(cat)),
                ])
                .to_string();
                let entry_val: Value =
                    self.execute_memory_plugin_tool(TOOL_ALIAS_MEMORY_REMEMBER, args, true)?;
                self.push_log(
                    LogLevel::Info,
                    LOG_SRC_PLUGIN,
                    format!("Persisted long-term memory ({cat}) via AI tool."),
                );
                Ok(Self::cc_json_obj([
                    (CC_SNAP_KEY_OK, json!(true)),
                    (CC_SNAP_KEY_ENTRY, entry_val),
                ]))
            }
            ClientControlAction::MemoryRecall { query } => {
                let raw_q: String = query.unwrap_or_default();
                let effective_q: &str = if raw_q.trim().is_empty() {
                    CC_MEM_WILDCARD_QUERY
                } else {
                    raw_q.trim()
                };
                let args: String =
                    Self::cc_json_obj([(CC_MEM_KEY_QUERY, json!(effective_q))]).to_string();
                let entries: Value =
                    self.execute_memory_plugin_tool(TOOL_ALIAS_MEMORY_RECALL, args, false)?;
                Ok(Self::cc_json_obj([
                    (CC_SNAP_KEY_OK, json!(true)),
                    (CC_SNAP_KEY_ENTRIES, entries),
                ]))
            }
            ClientControlAction::MemoryForget { id } => {
                let args: String = Self::cc_json_obj([(CC_SNAP_KEY_ID, json!(id))]).to_string();
                let outcome: Value =
                    self.execute_memory_plugin_tool(TOOL_ALIAS_MEMORY_FORGET, args, true)?;
                Ok(Self::cc_json_obj([
                    (CC_SNAP_KEY_OK, json!(true)),
                    (CC_SNAP_KEY_RESULT, outcome),
                ]))
            }
            ClientControlAction::UpsertModel {
                profile_id,
                name,
                wire_api,
                base_url,
                model_id,
                api_key,
                context_window,
                max_tokens,
                temperature,
                set_active,
            } => {
                let mut store: ModelConfigStore = self.get_model_store().get_untracked();
                let existing: Option<ModelProviderProfile> = store
                    .get_profiles()
                    .iter()
                    .find(|p: &&ModelProviderProfile| p.get_id().as_str() == profile_id.as_str())
                    .cloned();
                let resolved_wire: ProviderWireApi = match wire_api {
                    Some(raw) => ProviderWireApi::from_str_loose(&raw),
                    None => existing
                        .as_ref()
                        .map(ModelProviderProfile::get_wire_api)
                        .unwrap_or(ProviderWireApi::OpenAiChat),
                };
                let resolved_key: String = api_key
                    .or_else(|| {
                        existing
                            .as_ref()
                            .map(|p: &ModelProviderProfile| p.get_api_key().clone())
                    })
                    .unwrap_or_default();
                let mut profile: ModelProviderProfile = ModelProviderProfile::new(
                    profile_id.clone(),
                    name,
                    resolved_wire,
                    base_url,
                    resolved_key,
                    model_id,
                );
                let _: &mut ModelProviderProfile = profile
                    .set_context_window(
                        context_window
                            .or_else(|| {
                                existing
                                    .as_ref()
                                    .map(ModelProviderProfile::get_context_window)
                            })
                            .unwrap_or(DEFAULT_MODEL_CONTEXT_WINDOW),
                    )
                    .set_max_tokens(
                        max_tokens
                            .or_else(|| existing.as_ref().map(ModelProviderProfile::get_max_tokens))
                            .unwrap_or(8192),
                    )
                    .set_temperature(
                        temperature
                            .or_else(|| {
                                existing.as_ref().map(ModelProviderProfile::get_temperature)
                            })
                            .unwrap_or(0.2)
                            .clamp(0.0, 2.0),
                    );
                store.upsert_profile(profile.clone(), set_active)?;
                if set_active {
                    self.load_profile_into_form(&profile);
                }
                self.commit_model_store(store);
                Ok(Self::cc_json_obj([
                    (CC_SNAP_KEY_OK, json!(true)),
                    (CC_SNAP_KEY_PROFILE_ID, json!(profile_id)),
                    (CC_SNAP_KEY_ACTIVE, json!(set_active)),
                    (CC_SNAP_KEY_MODEL_ID, json!(profile.get_model_id())),
                ]))
            }
            ClientControlAction::DeleteModel { profile_id } => {
                let existed: bool = self
                    .get_model_store()
                    .get_untracked()
                    .get_profiles()
                    .iter()
                    .any(|p: &ModelProviderProfile| p.get_id().as_str() == profile_id.as_str());
                if !existed {
                    return Err(format!("Model profile `{profile_id}` not found."));
                }
                self.delete_model_profile(&profile_id);
                Ok(Self::cc_json_obj([
                    (CC_SNAP_KEY_OK, json!(true)),
                    (CC_SNAP_KEY_DELETED_PROFILE_ID, json!(profile_id)),
                ]))
            }
            ClientControlAction::RenameThread { thread_id, title } => {
                if self.rename_thread(&thread_id, &title) {
                    Ok(Self::cc_json_obj([
                        (CC_SNAP_KEY_OK, json!(true)),
                        (CC_SNAP_KEY_THREAD_ID, json!(thread_id)),
                        (CC_SNAP_KEY_TITLE, json!(title)),
                    ]))
                } else {
                    Err(format!("Conversation thread `{thread_id}` not found."))
                }
            }
            ClientControlAction::DeleteThread { thread_id } => {
                if self.delete_thread(&thread_id) {
                    Ok(Self::cc_json_obj([
                        (CC_SNAP_KEY_OK, json!(true)),
                        (CC_SNAP_KEY_DELETED_THREAD_ID, json!(thread_id)),
                    ]))
                } else {
                    Err(format!("Conversation thread `{thread_id}` not found."))
                }
            }
            ClientControlAction::SetWorkspace { path } => {
                let resolved: String = self.switch_workspace_root(&path)?;
                Ok(Self::cc_json_obj([
                    (CC_SNAP_KEY_OK, json!(true)),
                    (CC_SNAP_KEY_WORKSPACE_PATH, json!(resolved)),
                ]))
            }
            ClientControlAction::SetChatMode { mode, objective } => {
                let active_tid: String = self.get_active_thread_id().get_untracked();
                let obj_text: String = objective.unwrap_or_default();
                let next_mode: ChatExecutionMode = match mode.trim().to_ascii_lowercase().as_str() {
                    CC_CHAT_MODE_STANDARD | CC_CHAT_MODE_NORMAL | CC_CHAT_MODE_CHAT => {
                        ChatExecutionMode::Standard
                    }
                    CC_CHAT_MODE_SWARM => ChatExecutionMode::Swarm {
                        title: if obj_text.is_empty() {
                            CC_CHAT_SWARM_DEFAULT_TITLE.to_string()
                        } else {
                            obj_text
                        },
                        board_open: false,
                    },
                    CC_CHAT_MODE_GOAL => ChatExecutionMode::Goal {
                        objective: obj_text,
                        iteration: 1,
                        max_iterations: 20,
                        verified: false,
                    },
                    CC_CHAT_MODE_LOOP => ChatExecutionMode::Loop {
                        prompt: obj_text,
                        interval_secs: 60,
                        max_iterations: 0,
                        completed_runs: 0,
                        next_tick_epoch_secs: 0,
                    },
                    CC_CHAT_MODE_PLAN => ChatExecutionMode::Plan {
                        objective: obj_text,
                    },
                    other => {
                        return Err(format!(
                            "Invalid chat mode `{other}`; expected standard, swarm, goal, loop, or plan."
                        ));
                    }
                };
                self.set_chat_mode_for_thread(&active_tid, next_mode.clone());
                Ok(Self::cc_json_obj([
                    (CC_SNAP_KEY_OK, json!(true)),
                    (CC_SNAP_KEY_THREAD_ID, json!(active_tid)),
                    (CC_SNAP_KEY_CHAT_MODE, json!(format!("{next_mode:?}"))),
                ]))
            }
            ClientControlAction::UpdateCharter {
                goal,
                constraints,
                acceptance_criteria,
            } => {
                let mut charter: TaskCharter = self.get_task_charter().get_untracked();
                if let Some(g) = goal {
                    let _: &mut TaskCharter = charter.set_goal(g);
                }
                if let Some(c) = constraints {
                    let _: &mut TaskCharter = charter.set_hard_constraints(c);
                }
                if let Some(ac) = acceptance_criteria {
                    let _: &mut TaskCharter = charter.set_decisions_made(ac);
                }
                let _: bool = self.get_task_charter().set(charter.clone());
                self.refresh_blackboard_snapshot();
                self.sync_active_thread_snapshot();
                Ok(Self::cc_json_obj([
                    (CC_SNAP_KEY_OK, json!(true)),
                    (CC_SNAP_KEY_TASK_CHARTER, json!(charter)),
                ]))
            }
        }
    }

    /// Constructs a JSON object [`Value`] from an iterator of static-key `(key, value)` pairs without inline string key repetition.
    ///
    /// # Arguments
    ///
    /// - `Entries` - Key/value entries to insert.
    ///
    /// # Returns
    ///
    /// - `Value` - Constructed JSON object value.
    #[must_use]
    fn cc_json_obj<Entries>(entries: Entries) -> Value
    where
        Entries: IntoIterator<Item = (&'static str, Value)>,
    {
        Value::Object(
            entries
                .into_iter()
                .map(|(key, value): (&'static str, Value)| (key.to_string(), value))
                .collect(),
        )
    }

    /// Returns `true` when active interactive states require the top navigation bar and bottom composer dock to stay visible.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when streaming, recording, vision capture, approvals, non-chat views, or user preference disable auto-hide.
    #[must_use]
    pub fn is_chrome_force_visible(&self) -> bool {
        if !self.active_device_platform().is_mobile() {
            return true;
        }
        let prefs_enabled: bool = self
            .get_user_preferences()
            .get_untracked()
            .get_auto_hide_chrome_on_scroll();
        if !prefs_enabled {
            return true;
        }
        let has_pending_approval: bool = self
            .get_dynamic_blocks()
            .get_untracked()
            .iter()
            .any(|blk: &DynamicUiBlock| matches!(blk, DynamicUiBlock::ApprovalGate { .. }));
        self.get_composer_streaming().get_untracked()
            || self.get_voice_is_recording().get_untracked()
            || self.get_vision_capture_busy().get_untracked()
            || self.get_camera_active().get_untracked()
            || self.get_screen_share_active().get_untracked()
            || has_pending_approval
            || self.get_active_plugin_view_id().get_untracked().as_str() != VIEW_ID_CORE_CHAT
    }

    /// Immediately reveals the top navigation bar and bottom composer dock while suppressing residual downward scroll inertia.
    pub fn reveal_chrome(&self) {
        let Self {
            chrome_scroll_tracker,
            ..
        } = self;
        let mut tracker: ChromeScrollAutoHideTracker = chrome_scroll_tracker.get();
        tracker.reset_with_suppression(CHROME_AUTO_HIDE_SUPPRESS_TICKS);
        chrome_scroll_tracker.set(tracker);
        let _: bool = self.get_chrome_hidden().set_if_changed(false);
    }

    /// Processes a chat timeline scroll event and updates [`AgentClientState::chrome_hidden`] with hysteresis and safety guards.
    ///
    /// # Arguments
    ///
    /// - `f32` - Latest vertical scroll offset of the chat stream container in logical pixels.
    /// - `f32` - Signed vertical scroll event delta in logical pixels (positive = scrolling down).
    /// - `bool` - Whether the OS virtual keyboard is currently visible.
    /// - `bool` - Whether the bottom composer input currently holds keyboard focus.
    pub fn handle_chat_scroll(
        &self,
        scroll_y: f32,
        event_dy: f32,
        keyboard_visible: bool,
        composer_focused: bool,
    ) {
        let enabled: bool = self.active_device_platform().is_mobile()
            && self
                .get_user_preferences()
                .get_untracked()
                .get_auto_hide_chrome_on_scroll();
        let force_visible: bool = [
            keyboard_visible,
            composer_focused,
            self.is_chrome_force_visible(),
        ]
        .into_iter()
        .any(|flag: bool| flag);
        let currently_hidden: bool = self.get_chrome_hidden().get_untracked();
        let Self {
            chrome_scroll_tracker,
            ..
        } = self;
        let mut tracker: ChromeScrollAutoHideTracker = chrome_scroll_tracker.get();
        let next_opt: Option<bool> =
            tracker.on_scroll(scroll_y, event_dy, currently_hidden, enabled, force_visible);
        chrome_scroll_tracker.set(tracker);
        if let Some(next_hidden) = next_opt {
            let _: bool = self.get_chrome_hidden().set_if_changed(next_hidden);
        }
    }

    /// Returns a cloned handle to the real-time [`VoiceCallController`].
    ///
    /// # Returns
    ///
    /// Requests focusing the active chat composer input (e.g. mobile swipe-up gesture to summon the soft keyboard).
    pub fn request_composer_focus(&self) {
        let next: u64 = self
            .get_composer_focus_nonce()
            .get_untracked()
            .wrapping_add(1)
            .max(1);
        let _: bool = self.get_composer_focus_nonce().set(next);
    }

    /// Returns whether `thread_id` currently owns an active concurrent Voice Call session.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether this thread has an active call.
    #[must_use]
    pub fn has_voice_call_for_thread(&self, thread_id: &str) -> bool {
        let Self { voice_calls, .. } = self;
        voice_calls.borrow().contains_key(thread_id)
    }

    /// Returns whether any conversation thread currently has an active Voice Call session.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether at least one call is active.
    #[must_use]
    pub fn has_any_voice_call(&self) -> bool {
        let Self { voice_calls, .. } = self;
        !voice_calls.borrow().is_empty()
    }

    /// Returns the dedicated [`VoiceCallController`] bound to `thread_id`, if a call is active on that thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `Option<VoiceCallController>` - Controller handle when the session is active.
    #[must_use]
    pub fn voice_call_controller_for_thread(&self, thread_id: &str) -> Option<VoiceCallController> {
        let Self { voice_calls, .. } = self;
        voice_calls
            .borrow()
            .get(thread_id)
            .map(|s: &ThreadVoiceCallSession| s.controller.clone())
    }

    /// Resolves the thread ID currently targeted by voice-call overlay actions (expanded thread, or active thread if calling, or first active call).
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Target thread, or `None` when all calls are idle.
    #[must_use]
    pub fn active_voice_call_thread_id(&self) -> Option<String> {
        if let Some(exp) = self.get_expanded_voice_call_thread_id().get_untracked()
            && self.has_voice_call_for_thread(&exp)
        {
            return Some(exp);
        }
        let active_id: String = self.get_active_thread_id().get_untracked();
        if self.has_voice_call_for_thread(&active_id) {
            return Some(active_id);
        }
        let Self { voice_calls, .. } = self;
        voice_calls.borrow().keys().next().cloned()
    }

    /// Resolves a concise human-readable conversation title badge for `thread_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `String` - Toolbar label for the session.
    #[must_use]
    pub fn resolve_voice_call_thread_title(&self, thread_id: &str) -> String {
        let threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        if let Some(found) = threads
            .iter()
            .find(|item: &&AgentConversationThread| item.get_id().as_str() == thread_id)
        {
            let trimmed: &str = found.get_title().trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
        let short: String = thread_id.chars().take(8).collect();
        if short.is_empty() {
            "Session".to_string()
        } else {
            format!("#{short}")
        }
    }

    /// Rebuilds the reactive `voice_call_sessions` summary list and keeps `voice_call_minimized` synchronized.
    pub fn refresh_voice_call_sessions_signal(&self) {
        let expanded_tid: Option<String> = self.get_expanded_voice_call_thread_id().get_untracked();
        let Self { voice_calls, .. } = self;
        let summaries: Vec<VoiceCallSessionSummary> = voice_calls
            .borrow()
            .iter()
            .map(|(tid, sess): (&String, &ThreadVoiceCallSession)| {
                let snap: VoiceCallSnapshot = sess.controller.snapshot();
                VoiceCallSessionSummary {
                    thread_id: tid.clone(),
                    thread_title: sess.thread_title.clone(),
                    elapsed_secs: snap.get_elapsed_secs(),
                    muted: snap.get_muted(),
                    state: snap.get_state(),
                    is_expanded: expanded_tid.as_deref() == Some(tid.as_str()),
                }
            })
            .collect();
        let has_minimized: bool = summaries
            .iter()
            .any(|s: &VoiceCallSessionSummary| !s.is_expanded);
        let _: bool = self
            .get_voice_call_minimized()
            .set_if_changed(has_minimized && expanded_tid.is_none());
        let _: bool = self.get_voice_call_sessions().set_if_changed(summaries);
    }

    /// Selects the controller for the current voice overlay.
    ///
    /// # Returns
    ///
    /// - `VoiceCallController` - Active controller or the default when idle.
    #[must_use]
    pub fn voice_call_controller(&self) -> VoiceCallController {
        if let Some(tid) = self.active_voice_call_thread_id()
            && let Some(ctrl) = self.voice_call_controller_for_thread(&tid)
        {
            return ctrl;
        }
        let Self {
            voice_call_controller,
            ..
        } = self;
        voice_call_controller.clone()
    }

    /// Synchronizes the reactive [`VoiceCallSnapshot`] signal from the underlying [`VoiceCallController`].
    pub fn sync_voice_call_snapshot(&self) {
        let mut snap: VoiceCallSnapshot = self.voice_call_controller().snapshot();
        let active_dl: Option<String> = self.get_voice_downloading_model_id().get_untracked();
        let dl_progress: String = self.get_voice_download_progress().get_untracked();
        if active_dl.is_some() && !dl_progress.trim().is_empty() {
            let _: &mut VoiceCallSnapshot = snap.set_status_hint(dl_progress);
        }
        let elapsed: u64 = snap.get_elapsed_secs();
        let _: bool = self.get_voice_call_elapsed_secs().set_if_changed(elapsed);
        let _: bool = self.get_voice_call_snapshot().set_if_changed(snap);
        self.sync_voice_call_audio_route();
    }

    /// Synchronizes the reactive [`AudioOutputRoute`] and speaker flag with the live hardware audio route reported by [`VoiceCallController`].
    pub fn sync_voice_call_audio_route(&self) {
        let route: AudioOutputRoute = self.voice_call_controller().active_audio_output_route();
        let spk_enabled: bool = self.voice_call_controller().is_speaker_enabled()
            && route != AudioOutputRoute::Earpiece;
        let _: bool = self.get_voice_call_audio_route().set_if_changed(route);
        let _: bool = self
            .get_voice_call_speaker_enabled()
            .set_if_changed(spk_enabled);
    }

    /// Starts or restores a concurrent per-thread Voice Call for the currently active conversation thread.
    pub fn start_voice_call(&self) {
        let mut tid: String = self.get_active_thread_id().get_untracked();
        if tid.trim().is_empty() {
            tid = self
                .get_threads()
                .get_untracked()
                .first()
                .map(|t: &AgentConversationThread| t.get_id().clone())
                .unwrap_or_else(|| "default".to_string());
        }
        if self.has_voice_call_for_thread(&tid) {
            self.restore_voice_call_for_thread(&tid);
            return;
        }
        self.sync_voice_engine_config_and_credentials();
        #[cfg(target_arch = "wasm32")]
        {
            web_tts_unlock_audio();
        }
        let controller: VoiceCallController = VoiceCallController::new(self.voice_engine());
        let snap: VoiceCallSnapshot = controller.start_call();
        let _: bool = controller.set_speaker_enabled(true);
        let active_route: AudioOutputRoute = controller.active_audio_output_route();
        let spk_enabled: bool = controller.is_speaker_enabled();
        let thread_title: String = self.resolve_voice_call_thread_title(&tid);
        {
            let Self { voice_calls, .. } = self;
            let _: Option<ThreadVoiceCallSession> = voice_calls.borrow_mut().insert(
                tid.clone(),
                ThreadVoiceCallSession {
                    thread_title,
                    controller: controller.clone(),
                    #[cfg(not(target_arch = "wasm32"))]
                    capture_stop: None,
                    #[cfg(not(target_arch = "wasm32"))]
                    utterance_rx: None,
                    elapsed_secs: 0,
                    snapshot: snap.clone(),
                },
            );
        }
        let _: bool = self
            .get_expanded_voice_call_thread_id()
            .set_if_changed(Some(tid.clone()));
        let _: bool = self.get_voice_call_minimized().set_if_changed(false);
        let _: bool = self.get_voice_call_elapsed_secs().set_if_changed(0);
        let _: bool = self
            .get_voice_call_audio_route()
            .set_if_changed(active_route);
        let _: bool = self
            .get_voice_call_speaker_enabled()
            .set_if_changed(spk_enabled);
        let _: bool = self.get_voice_call_snapshot().set(snap);
        self.push_overlay(OverlayLayer::VoiceCallOverlay);
        self.refresh_voice_call_sessions_signal();
        #[cfg(not(target_arch = "wasm32"))]
        self.start_voice_call_capture_thread_for(&tid, controller.clone());
        #[cfg(target_arch = "wasm32")]
        self.start_voice_call_capture_thread_for(&tid, controller.clone());
        let has_model_or_remote: bool = self
            .get_model_store()
            .get_untracked()
            .active_profile()
            .is_some()
            || matches!(
                self.thread_execution_target(&tid),
                ThreadExecutionTarget::RemotePc { .. }
            );
        if has_model_or_remote && !self.get_composer_streaming().get_untracked() {
            let loc: AppLocale = self.active_locale_untracked();
            let greeting: String = t(loc, I18N_KEY_VOICE_CALL_AUTO_GREETING).to_string();
            if !greeting.trim().is_empty() {
                controller.set_thinking(&greeting);
                self.sync_voice_call_snapshot();
                self.dispatch_user_prompt_for_thread(&tid, &greeting, Vec::new());
            }
        }
    }

    /// Minimizes the full-screen Voice Call overlay into a floating session-badged pill so other conversations render and operate without interference.
    pub fn minimize_voice_call(&self) {
        if !self.has_any_voice_call() && !self.get_voice_call_open().get_untracked() {
            return;
        }
        let _: bool = self
            .get_expanded_voice_call_thread_id()
            .set_if_changed(None);
        let mut stack: Vec<OverlayLayer> = self.get_overlay_stack().get_untracked();
        let before: usize = stack.len();
        stack.retain(|entry: &OverlayLayer| *entry != OverlayLayer::VoiceCallOverlay);
        if stack.len() != before {
            let _: bool = self.get_overlay_stack().set(stack);
        }
        self.refresh_voice_call_sessions_signal();
    }

    /// Restores the active or first minimized Voice Call back to its full-screen overlay.
    pub fn restore_voice_call(&self) {
        if let Some(tid) = self.active_voice_call_thread_id() {
            self.restore_voice_call_for_thread(&tid);
        }
    }

    /// Switches to `thread_id` and restores its active Voice Call back to the full-screen overlay.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    pub fn restore_voice_call_for_thread(&self, thread_id: &str) {
        if !self.has_voice_call_for_thread(thread_id) {
            return;
        }
        if self.get_active_thread_id().get_untracked().as_str() != thread_id {
            self.select_thread(thread_id);
        }
        let _: bool = self
            .get_expanded_voice_call_thread_id()
            .set_if_changed(Some(thread_id.to_string()));
        let _: bool = self.get_voice_call_minimized().set_if_changed(false);
        self.sync_voice_call_snapshot();
        self.push_overlay(OverlayLayer::VoiceCallOverlay);
        self.refresh_voice_call_sessions_signal();
    }

    /// Cycles the active hardware audio output route during a Voice Call and synchronizes both reactive signals.
    ///
    /// # Returns
    ///
    /// - `AudioOutputRoute` - Newly applied active hardware audio output route.
    pub fn cycle_voice_call_audio_route(&self) -> AudioOutputRoute {
        let current_route: AudioOutputRoute =
            self.voice_call_controller().active_audio_output_route();
        let next_route: AudioOutputRoute = match current_route {
            AudioOutputRoute::Earpiece => {
                let _: bool = self.voice_call_controller().set_speaker_enabled(true);
                self.voice_call_controller().active_audio_output_route()
            }
            AudioOutputRoute::Speaker => {
                let detected: AudioOutputRoute =
                    VoiceEngineHandle::detect_active_audio_output_route();
                if detected.is_external_headset() {
                    self.voice_call_controller()
                        .set_audio_output_route(detected)
                } else {
                    let _: bool = self.voice_call_controller().set_speaker_enabled(false);
                    AudioOutputRoute::Earpiece
                }
            }
            AudioOutputRoute::Headphones | AudioOutputRoute::Bluetooth => {
                self.voice_call_controller().cycle_audio_output_route()
            }
        };
        let spk_enabled: bool = self.voice_call_controller().is_speaker_enabled()
            && next_route != AudioOutputRoute::Earpiece;
        let _: bool = self.get_voice_call_audio_route().set_if_changed(next_route);
        let _: bool = self
            .get_voice_call_speaker_enabled()
            .set_if_changed(spk_enabled);
        next_route
    }

    /// Explicitly selects `route` as the active hardware audio output route during a Voice Call.
    ///
    /// # Arguments
    ///
    /// - `AudioOutputRoute` - Desired hardware audio output route.
    ///
    /// # Returns
    ///
    /// - `AudioOutputRoute` - Resulting applied audio output route confirmed by the host platform.
    pub fn set_voice_call_audio_route(&self, route: AudioOutputRoute) -> AudioOutputRoute {
        let applied: AudioOutputRoute = if route == AudioOutputRoute::Earpiece {
            let _: bool = self.voice_call_controller().set_speaker_enabled(false);
            AudioOutputRoute::Earpiece
        } else {
            self.voice_call_controller().set_audio_output_route(route)
        };
        let spk_enabled: bool = self.voice_call_controller().is_speaker_enabled()
            && applied != AudioOutputRoute::Earpiece;
        let _: bool = self.get_voice_call_audio_route().set_if_changed(applied);
        let _: bool = self
            .get_voice_call_speaker_enabled()
            .set_if_changed(spk_enabled);
        applied
    }

    /// Toggles live speaker audio output routing during an active Voice Call by cycling the real hardware [`AudioOutputRoute`].
    pub fn toggle_voice_call_speaker(&self) {
        let _: AudioOutputRoute = self.cycle_voice_call_audio_route();
    }

    /// Terminates the currently expanded (or active) voice call session without disrupting other concurrent sessions.
    pub fn end_voice_call(&self) {
        if let Some(tid) = self.active_voice_call_thread_id() {
            self.end_voice_call_for_thread(&tid);
            return;
        }
        let _: bool = self.get_voice_call_minimized().set_if_changed(false);
        let _: bool = self.get_voice_call_elapsed_secs().set_if_changed(0);
        let snap: VoiceCallSnapshot = self.voice_call_controller().end_call();
        let _: bool = self.get_voice_call_snapshot().set(snap);
        self.reset_orb_audio_telemetry();
        #[cfg(target_arch = "wasm32")]
        {
            web_tts_stop();
            web_audio_stop_mic_meter();
            web_speech_stop_continuous_stt();
        }
        self.close_overlay(OverlayLayer::VoiceCallOverlay);
        self.refresh_voice_call_sessions_signal();
    }

    /// Terminates strictly the Voice Call session belonging to `thread_id`, leaving any other concurrent calls active.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    pub fn end_voice_call_for_thread(&self, thread_id: &str) {
        let removed: Option<ThreadVoiceCallSession> = {
            let Self { voice_calls, .. } = self;
            voice_calls.borrow_mut().remove(thread_id)
        };
        let was_expanded: bool = self
            .get_expanded_voice_call_thread_id()
            .get_untracked()
            .as_deref()
            == Some(thread_id);
        if let Some(sess) = removed {
            let snap: VoiceCallSnapshot = sess.controller.end_call();
            #[cfg(not(target_arch = "wasm32"))]
            {
                let mut sess: ThreadVoiceCallSession = sess;
                if let Some(flag) = sess.capture_stop.take() {
                    flag.store(true, Ordering::Release);
                }
                sess.utterance_rx = None;
            }
            if was_expanded {
                let _: bool = self.get_voice_call_elapsed_secs().set_if_changed(0);
                let _: bool = self.get_voice_call_snapshot().set(snap);
            }
        }
        if was_expanded {
            let _: bool = self
                .get_expanded_voice_call_thread_id()
                .set_if_changed(None);
            if self.has_any_voice_call() {
                let mut stack: Vec<OverlayLayer> = self.get_overlay_stack().get_untracked();
                let before: usize = stack.len();
                stack.retain(|entry: &OverlayLayer| *entry != OverlayLayer::VoiceCallOverlay);
                if stack.len() != before {
                    let _: bool = self.get_overlay_stack().set(stack);
                }
            } else {
                self.close_overlay(OverlayLayer::VoiceCallOverlay);
            }
        } else if !self.has_any_voice_call() {
            self.close_overlay(OverlayLayer::VoiceCallOverlay);
        }
        if !self.has_any_voice_call() {
            self.reset_orb_audio_telemetry();
            #[cfg(target_arch = "wasm32")]
            {
                web_tts_stop();
                web_audio_stop_mic_meter();
                web_speech_stop_continuous_stt();
            }
        }
        self.refresh_voice_call_sessions_signal();
    }

    /// Toggles microphone mute state on the currently expanded or active voice call.
    pub fn toggle_voice_call_mute(&self) {
        if let Some(tid) = self.active_voice_call_thread_id() {
            self.toggle_voice_call_mute_for_thread(&tid);
            return;
        }
        let snap: VoiceCallSnapshot = self.voice_call_controller().toggle_mute();
        let _: bool = self.get_voice_call_snapshot().set(snap);
    }

    /// Toggles microphone mute state strictly for `thread_id`'s voice call session.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    pub fn toggle_voice_call_mute_for_thread(&self, thread_id: &str) {
        if let Some(ctrl) = self.voice_call_controller_for_thread(thread_id) {
            let snap: VoiceCallSnapshot = ctrl.toggle_mute();
            if self.active_voice_call_thread_id().as_deref() == Some(thread_id) {
                let _: bool = self.get_voice_call_snapshot().set(snap);
            }
            self.refresh_voice_call_sessions_signal();
        }
    }

    /// Immediately flushes any pending voice-call dictation or composer draft, or displays actionable status feedback when no speech buffer is ready yet.
    pub fn flush_voice_call_utterance(&self) {
        let draft: String = self.get_composer_draft().get_untracked();
        let trimmed_draft: &str = draft.trim();
        if !trimmed_draft.is_empty() {
            let prompt: String = trimmed_draft.to_string();
            let _: bool = self.get_composer_draft().set_if_changed(String::new());
            self.voice_call_controller().set_thinking(&prompt);
            self.sync_voice_call_snapshot();
            self.submit_user_input(&prompt);
            return;
        }
        let mut snap: VoiceCallSnapshot = self.voice_call_controller().snapshot();
        let interim: String = snap.get_user_transcript().trim().to_string();
        if !interim.is_empty()
            && !matches!(
                snap.get_state(),
                VoiceCallState::Thinking | VoiceCallState::Speaking
            )
        {
            self.voice_call_controller().set_thinking(&interim);
            self.sync_voice_call_snapshot();
            self.submit_user_input(&interim);
            return;
        }
        let hint: &str = if !snap.get_models_ready() {
            MSG_VOICE_CALL_FLUSH_NO_MODELS
        } else if snap.get_muted() {
            MSG_VOICE_CALL_FLUSH_MUTED
        } else {
            MSG_VOICE_CALL_FLUSH_EMPTY
        };
        let _: &mut VoiceCallSnapshot = snap.set_status_hint(hint.to_string());
        let _: bool = self.get_voice_call_snapshot().set(snap);
    }

    /// Immediately interrupts active AI speech output and cancels any active streaming LLM turn (barge-in) during a voice call.
    pub fn interrupt_voice_call_speech(&self) {
        if self.get_composer_streaming().get_untracked() {
            self.cancel_active_llm_turn();
        }
        #[cfg(target_arch = "wasm32")]
        {
            web_tts_stop();
        }
        let snap: VoiceCallSnapshot = self.voice_call_controller().interrupt_ai_speech();
        let _: bool = self.get_voice_call_snapshot().set(snap);
    }

    /// Updates the active Voice Call VAD endpointing profile (`Turbo` `280ms` | `Balanced` `420ms` | `Relaxed` `700ms`).
    ///
    /// # Arguments
    ///
    /// - `VoiceEndpointingMode` - Target silence endpointing profile.
    pub fn set_voice_call_endpointing_mode(&self, mode: VoiceEndpointingMode) {
        let snap: VoiceCallSnapshot = self.voice_call_controller().set_endpointing_mode(mode);
        let _: bool = self.get_voice_call_snapshot().set(snap);
    }

    /// Toggles automatic full-duplex voice barge-in during an active voice call.
    pub fn toggle_voice_call_auto_barge_in(&self) {
        let snap: VoiceCallSnapshot = self.voice_call_controller().toggle_auto_barge_in();
        let _: bool = self.get_voice_call_snapshot().set(snap);
    }

    /// Toggles pure-Rust instant acoustic earcon chimes during an active voice call.
    pub fn toggle_voice_call_earcon(&self) {
        let snap: VoiceCallSnapshot = self.voice_call_controller().toggle_earcon();
        let _: bool = self.get_voice_call_snapshot().set(snap);
    }

    /// Triggers background downloads for any missing active open-source local STT or TTS models via `http-request`, immediately reusing already installed models on disk.
    pub fn download_default_voice_call_models(&self) {
        let cfg: VoiceConfig = self.get_voice_config().get_untracked();
        let status: VoiceEngineStatus = self.voice_engine().status();
        let installed: &Vec<String> = status.get_installed_model_ids();
        let stt_id: &str = cfg.get_active_stt_model_id().as_str();
        let tts_id: &str = cfg.get_active_tts_model_id().as_str();
        let stt_missing: bool =
            !stt_id.trim().is_empty() && !installed.iter().any(|id: &String| id.as_str() == stt_id);
        let tts_missing: bool = !tts_id.trim().is_empty()
            && tts_id != stt_id
            && !installed.iter().any(|id: &String| id.as_str() == tts_id);
        if !stt_missing && !tts_missing {
            let _: bool = self.get_voice_status().set(status);
            let _: bool = self
                .get_voice_download_progress()
                .set_if_changed(String::new());
            self.set_voice_notice_unified(MSG_VOICE_CALL_MODELS_REUSED.to_string());
            self.sync_voice_call_snapshot();
            return;
        }
        let _: bool = self
            .get_voice_download_progress()
            .set_if_changed(MSG_VOICE_CALL_DOWNLOADING_MODELS.to_string());
        self.set_voice_notice_unified(MSG_VOICE_CALL_DOWNLOADING_MODELS.to_string());
        let mut snap: VoiceCallSnapshot = self.voice_call_controller().snapshot();
        let _: &mut VoiceCallSnapshot =
            snap.set_status_hint(MSG_VOICE_CALL_DOWNLOADING_MODELS.to_string());
        let _: bool = self.get_voice_call_snapshot().set(snap);
        if stt_missing {
            self.download_voice_model_async(stt_id);
        }
        if tts_missing {
            self.download_voice_model_async(tts_id);
        }
    }

    /// Non-blockingly polls real-time Voice Call barge-in signals, transcripts, and live 60Hz orb/waveform/telemetry snapshots (`false` immediately when call overlay is closed for 0% idle CPU).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when any active voice call session state changed, barge-in cancelled LLM, or a recognized utterance was dispatched.
    pub fn poll_voice_call(&self) -> bool {
        if !self.has_any_voice_call() {
            return false;
        }
        let mut changed: bool = false;
        let mut barge_in_tids: Vec<String> = Vec::new();
        #[cfg(not(target_arch = "wasm32"))]
        let mut pending_utterances: Vec<(
            String,
            VoiceCallController,
            Result<String, String>,
        )> = Vec::new();
        #[cfg(target_arch = "wasm32")]
        let pending_utterances: Vec<(String, VoiceCallController, Result<String, String>)> =
            Vec::new();
        let expanded_tid: Option<String> = self.get_expanded_voice_call_thread_id().get_untracked();
        let mut expanded_snap: Option<VoiceCallSnapshot> = None;
        let mut summaries_dirty: bool = false;
        let mut summaries: Option<Vec<VoiceCallSessionSummary>> = None;
        {
            let Self { voice_calls, .. } = self;
            let mut map_guard: RefMut<'_, BTreeMap<String, ThreadVoiceCallSession>> =
                voice_calls.borrow_mut();
            for (tid, sess) in map_guard.iter_mut() {
                if sess.controller.take_barge_in_signal() {
                    barge_in_tids.push(tid.clone());
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let mut disconnected: bool = false;
                    if let Some(rx) = sess.utterance_rx.as_ref() {
                        loop {
                            match rx.try_recv() {
                                Ok(item) => pending_utterances.push((
                                    tid.clone(),
                                    sess.controller.clone(),
                                    item,
                                )),
                                Err(TryRecvError::Empty) => break,
                                Err(TryRecvError::Disconnected) => {
                                    disconnected = true;
                                    break;
                                }
                            }
                        }
                    }
                    if disconnected {
                        sess.utterance_rx = None;
                    }
                }
                let Some(next_snap) = sess.controller.try_snapshot() else {
                    continue;
                };
                let next_elapsed: u64 = next_snap.get_elapsed_secs();
                let mut sess_changed: bool = false;
                if sess.elapsed_secs != next_elapsed || sess.snapshot != next_snap {
                    let summary_field_changed: bool = sess.elapsed_secs != next_elapsed
                        || sess.snapshot.get_muted() != next_snap.get_muted()
                        || sess.snapshot.get_state() != next_snap.get_state();
                    sess.elapsed_secs = next_elapsed;
                    sess.snapshot = next_snap.clone();
                    changed = true;
                    sess_changed = true;
                    if summary_field_changed {
                        summaries_dirty = true;
                    }
                }
                let is_exp: bool = expanded_tid.as_deref() == Some(tid.as_str());
                if is_exp && sess_changed {
                    expanded_snap = Some(next_snap);
                }
            }
            if !summaries_dirty {
                let sessions_sig: Signal<Vec<VoiceCallSessionSummary>> =
                    self.get_voice_call_sessions();
                summaries_dirty = sessions_sig
                    .try_with_ref_untracked(|cur: &Vec<VoiceCallSessionSummary>| {
                        if cur.len() != map_guard.len() {
                            return true;
                        }
                        cur.iter().zip(map_guard.iter()).any(
                            |(item, (tid, sess)): (
                                &VoiceCallSessionSummary,
                                (&String, &ThreadVoiceCallSession),
                            )| {
                                let is_exp: bool = expanded_tid.as_deref() == Some(tid.as_str());
                                let id_or_exp: bool = item.get_thread_id().as_str() != tid.as_str()
                                    || item.get_is_expanded() != is_exp;
                                let time_or_mute: bool = item.get_elapsed_secs()
                                    != sess.elapsed_secs
                                    || item.get_muted() != sess.snapshot.get_muted();
                                let state_diff: bool =
                                    time_or_mute || *item.get_state() != sess.snapshot.get_state();
                                id_or_exp || state_diff
                            },
                        )
                    })
                    .unwrap_or(false);
            }
            if summaries_dirty {
                let mut rebuilt: Vec<VoiceCallSessionSummary> = Vec::with_capacity(map_guard.len());
                for (tid, sess) in map_guard.iter() {
                    let is_exp: bool = expanded_tid.as_deref() == Some(tid.as_str());
                    if is_exp && expanded_snap.is_none() {
                        expanded_snap = Some(sess.snapshot.clone());
                    }
                    rebuilt.push(VoiceCallSessionSummary {
                        thread_id: tid.clone(),
                        thread_title: sess.thread_title.clone(),
                        elapsed_secs: sess.elapsed_secs,
                        muted: sess.snapshot.get_muted(),
                        state: sess.snapshot.get_state(),
                        is_expanded: is_exp,
                    });
                }
                summaries = Some(rebuilt);
            }
        }
        for tid in barge_in_tids.into_iter() {
            changed = true;
            let _: bool = self.cancel_llm_turn_for_thread(&tid);
        }
        for (tid, ctrl, item) in pending_utterances.into_iter() {
            changed = true;
            match item {
                Ok(transcript) => {
                    let clean: String = transcript.trim().to_string();
                    if !clean.is_empty() {
                        ctrl.set_thinking(&clean);
                        self.dispatch_user_prompt_for_thread(&tid, &clean, Vec::new());
                    }
                }
                Err(err_msg) => {
                    ctrl.set_error(&err_msg);
                    self.set_voice_notice_unified(err_msg.clone());
                    self.push_log(LogLevel::Warn, LOG_SRC_VOICE, err_msg);
                }
            }
        }
        if let Some(next_snap) = expanded_snap {
            let next_elapsed: u64 = next_snap.get_elapsed_secs();
            if self
                .get_voice_call_elapsed_secs()
                .set_if_changed(next_elapsed)
            {
                changed = true;
            }
            if self.get_voice_call_snapshot().set_if_changed(next_snap) {
                changed = true;
            }
        }
        if let Some(rebuilt_summaries) = summaries
            && self
                .get_voice_call_sessions()
                .set_if_changed(rebuilt_summaries)
        {
            changed = true;
        }
        changed
    }

    /// Maps a protocol-level [`VoiceAudioMeterSource`] into the UI [`OrbAudioSource`] telemetry enum.
    ///
    /// # Arguments
    ///
    /// - `VoiceAudioMeterSource` - Raw audio meter source from runtime or browser Web Audio.
    ///
    /// # Returns
    ///
    /// - `OrbAudioSource` - Mapped UI orb telemetry source.
    #[must_use]
    fn map_voice_audio_source(source: VoiceAudioMeterSource) -> OrbAudioSource {
        match source {
            VoiceAudioMeterSource::Silent => OrbAudioSource::Silent,
            VoiceAudioMeterSource::Mic => OrbAudioSource::Mic,
            VoiceAudioMeterSource::Tts => OrbAudioSource::Tts,
        }
    }

    /// Resets live Voice Call orb telemetry signals to silent zero energy.
    fn reset_orb_audio_telemetry(&self) {
        let _: bool = self.get_orb_audio_rms().set_if_changed(0.0);
        let _: bool = self.get_orb_audio_bands().set_if_changed([0.0; 8]);
        let _: bool = self
            .get_orb_audio_source()
            .set_if_changed(OrbAudioSource::Silent);
    }

    /// Returns the latest clamped frame delta in seconds recorded by `tick_voice_call_audio_frame`.
    ///
    /// # Returns
    ///
    /// - `f32` - Clamped frame delta in seconds (`0.001..=0.100`).
    #[must_use]
    pub fn orb_last_dt_secs(&self) -> f32 {
        let Self {
            orb_last_dt_secs, ..
        } = self;
        orb_last_dt_secs.get()
    }

    /// Advances 60Hz live audio telemetry for the Voice Call orb (polling Web Audio `AnalyserNode` on Web and lock-free `VoiceEngineHandle` mic+TTS atomics on Native) with zero CPU cost when no call is open.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta duration in seconds since the previous tick.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an active Voice Call orb frame ticked and requires a redraw.
    pub fn tick_voice_call_audio_frame(&self, dt_secs: f32) -> bool {
        let clamped_dt: f32 = if dt_secs.is_finite() && dt_secs > 0.0 {
            AgentSafeSync::clamp_f32(dt_secs, ORB_FRAME_DT_MIN_SECS, ORB_FRAME_DT_MAX_SECS)
        } else {
            ORB_FRAME_DT_DEFAULT_SECS
        };
        {
            let Self {
                orb_last_dt_secs, ..
            } = self;
            orb_last_dt_secs.set(clamped_dt);
        }
        let call_open: bool = self.get_voice_call_open().get_untracked();
        if !call_open && !self.has_any_voice_call() {
            self.reset_orb_audio_telemetry();
            return false;
        }
        let sample: VoiceAudioMeterSample = {
            #[cfg(target_arch = "wasm32")]
            {
                let web_speaking: bool = web_tts_is_speaking();
                let _: bool = self.get_voice_is_speaking().set_if_changed(web_speaking);
                if !web_speaking {
                    let _: bool = self.get_speaking_message_id().set_if_changed(None);
                }
                web_audio_poll_meter()
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let ctrl_sample: VoiceAudioMeterSample =
                    self.voice_call_controller().audio_meter_snapshot();
                if ctrl_sample.get_source() != VoiceAudioMeterSource::Silent {
                    ctrl_sample
                } else {
                    self.voice_engine().audio_meter_snapshot()
                }
            }
        };
        let raw_rms: f32 = sample.get_rms();
        let rms: f32 = if raw_rms.is_finite() {
            AgentSafeSync::clamp_f32(raw_rms, 0.0, 1.0)
        } else {
            0.0
        };
        let mut bands: [f32; 8] = sample.get_bands();
        for band in bands.iter_mut() {
            *band = if band.is_finite() {
                AgentSafeSync::clamp_f32(*band, 0.0, 1.0)
            } else {
                0.0
            };
        }
        let source: OrbAudioSource = if rms < ORB_AUDIO_ACTIVE_RMS_THRESHOLD
            && sample.get_source() == VoiceAudioMeterSource::Silent
        {
            OrbAudioSource::Silent
        } else {
            Self::map_voice_audio_source(sample.get_source())
        };
        let rms_changed: bool = self.get_orb_audio_rms().set_if_changed(rms);
        let bands_changed: bool = self.get_orb_audio_bands().set_if_changed(bands);
        let src_changed: bool = self.get_orb_audio_source().set_if_changed(source);
        if self.get_reduced_motion().get_untracked()
            && !rms_changed
            && !bands_changed
            && !src_changed
        {
            return false;
        }
        let next_tick: u64 = self.get_orb_frame_tick().get_untracked().wrapping_add(1);
        let _: bool = self.get_orb_frame_tick().set(next_tick);
        true
    }

    /// Starts browser microphone `getUserMedia` + `AnalyserNode` live metering on WebAssembly for the active Voice Call thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    /// - `VoiceCallController` - Controller receiving mic status errors on permission denial.
    #[cfg(target_arch = "wasm32")]
    fn start_voice_call_capture_thread_for(
        &self,
        thread_id: &str,
        controller: VoiceCallController,
    ) {
        let tid_owned: String = thread_id.to_string();
        let st_cb: Self = self.clone();
        let st_stt: Self = self.clone();
        let ctrl_err: VoiceCallController = controller.clone();
        let ctrl_interim: VoiceCallController = controller.clone();
        let ctrl_final: VoiceCallController = controller;
        let lang_hint: String = self.voice_engine().config().get_stt_language().clone();
        web_audio_start_mic_meter(move |res: Result<(), String>| {
            if let Err(err) = res {
                let diag: String = format!("{MSG_VOICE_CALL_MIC_ERROR_PREFIX}{err}");
                ctrl_err.set_error(&diag);
                st_cb.set_voice_notice_unified(diag.clone());
                st_cb.sync_voice_call_snapshot();
                st_cb.push_log(LogLevel::Warn, LOG_SRC_VOICE, diag);
                Context::notify_frame_needed();
            }
        });
        web_speech_start_continuous_stt(
            &lang_hint,
            move |preview: String| {
                let snap: VoiceCallSnapshot = ctrl_interim.snapshot();
                if !snap.get_muted() && snap.get_state() != VoiceCallState::Speaking {
                    ctrl_interim.set_interim_transcript(&preview);
                    Context::notify_frame_needed();
                }
            },
            move |final_text: String| {
                let snap: VoiceCallSnapshot = ctrl_final.snapshot();
                let clean: String = final_text.trim().to_string();
                if !clean.is_empty() && !snap.get_muted() {
                    ctrl_final.set_thinking(&clean);
                    st_stt.dispatch_user_prompt_for_thread(&tid_owned, &clean, Vec::new());
                    st_stt.sync_voice_call_snapshot();
                    Context::notify_frame_needed();
                }
            },
        );
    }

    /// Spawns a zero-buffering cross-platform open-source `ffmpeg` 16 kHz mono PCM capture thread bound strictly to `thread_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    /// - `VoiceCallController` - Controller that receives captured audio.
    #[cfg(not(target_arch = "wasm32"))]
    fn start_voice_call_capture_thread_for(
        &self,
        thread_id: &str,
        controller: VoiceCallController,
    ) {
        let stop_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let (tx, rx): VoiceCallUtteranceChannel = channel();
        {
            let Self { voice_calls, .. } = self;
            if let Some(sess) = voice_calls.borrow_mut().get_mut(thread_id) {
                if let Some(prev) = sess.capture_stop.replace(Arc::clone(&stop_flag)) {
                    prev.store(true, Ordering::Release);
                }
                sess.utterance_rx = Some(rx);
            }
        }
        let spec_engine: VoiceEngineHandle = self.voice_engine();
        let _: JoinHandle<()> = spawn(move || {
            let mut child: Child = match VoiceEngineHandle::spawn_low_latency_pcm_stream() {
                Ok(proc_child) => proc_child,
                Err(err) => {
                    if spec_engine.has_native_stt_hook() {
                        while !stop_flag.load(Ordering::Acquire) {
                            let snap: VoiceCallSnapshot = controller.snapshot();
                            if snap.get_muted() || snap.get_state() == VoiceCallState::Speaking {
                                sleep(Duration::from_millis(120));
                                continue;
                            }
                            match spec_engine.listen_native_stt_turn() {
                                Ok(text) => {
                                    let clean: String = text.trim().to_string();
                                    if !clean.is_empty() {
                                        let _: Result<(), SendError<Result<String, String>>> =
                                            tx.send(Ok(clean));
                                    } else {
                                        sleep(Duration::from_millis(120));
                                    }
                                }
                                Err(_) => {
                                    sleep(Duration::from_millis(350));
                                }
                            }
                        }
                        return;
                    }
                    let _: Result<(), SendError<Result<String, String>>> =
                        tx.send(Err(format!("{MSG_VOICE_CALL_MIC_ERROR_PREFIX}{err}")));
                    return;
                }
            };
            let Some(stdout): Option<ChildStdout> = child.stdout.take() else {
                let _: Result<(), io::Error> = child.kill();
                return;
            };
            let mut reader: BufReader<ChildStdout> = BufReader::new(stdout);
            let mut utterance_pcm: Vec<i16> = Vec::new();
            let mut utter_seq: u64 = 0;
            let mut last_spec_samples: usize = 0;
            let spec_in_flight: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
            while !stop_flag.load(Ordering::Acquire) {
                let Ok(frame) = VoiceEngineHandle::read_pcm_frame_from_stdout_cancellable(
                    &mut reader,
                    VOICE_CALL_PCM_FRAME_SAMPLES,
                    &stop_flag,
                ) else {
                    break;
                };
                if frame.is_empty() {
                    break;
                }
                let vad: VadFrameOutcome = controller.push_audio_frame(&frame);
                if vad.get_barge_in_triggered() {
                    utterance_pcm.clear();
                    last_spec_samples = 0;
                    utterance_pcm.extend_from_slice(&frame);
                    continue;
                }
                if vad.get_speech_onset() && utterance_pcm.is_empty() {
                    let pre_roll: Vec<i16> = controller.take_vad_pre_roll();
                    utterance_pcm.extend_from_slice(&pre_roll);
                }
                if vad.get_is_speech() || !utterance_pcm.is_empty() {
                    utterance_pcm.extend_from_slice(&frame);
                }
                let ready_for_spec: bool = vad.get_is_speech()
                    && !vad.get_utterance_ended()
                    && utterance_pcm.len() >= VOICE_CALL_SPECULATIVE_MIN_SAMPLES
                    && utterance_pcm.len().saturating_sub(last_spec_samples)
                        >= VOICE_CALL_SPECULATIVE_STEP_SAMPLES;
                if ready_for_spec
                    && spec_in_flight
                        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                        .is_ok()
                {
                    last_spec_samples = utterance_pcm.len();
                    let pcm_snap: Vec<i16> = utterance_pcm.clone();
                    let bg_ctrl: VoiceCallController = controller.clone();
                    let bg_eng: VoiceEngineHandle = spec_engine.clone();
                    let bg_flag: Arc<AtomicBool> = Arc::clone(&spec_in_flight);
                    let spec_id: u64 = utter_seq.saturating_add(1);
                    let _: JoinHandle<()> = spawn(move || {
                        let spec_wav: PathBuf =
                            env::temp_dir().join(format!("euv-voice-spec-{spec_id}.wav"));
                        if write_pcm16_mono_16k_wav(&spec_wav, &pcm_snap).is_ok() {
                            if let Ok(partial) = bg_eng.transcribe_audio_file(&spec_wav) {
                                let preview: &str = partial.get_text().trim();
                                if !preview.is_empty() {
                                    bg_ctrl.set_interim_transcript(preview);
                                }
                            }
                            let _: Result<(), io::Error> = fs::remove_file(&spec_wav);
                        }
                        bg_flag.store(false, Ordering::Release);
                    });
                }
                if vad.get_utterance_ended()
                    && utterance_pcm.len() >= VOICE_CALL_MIN_UTTERANCE_SAMPLES
                {
                    utter_seq = utter_seq.saturating_add(1);
                    last_spec_samples = 0;
                    let wav_path: PathBuf =
                        env::temp_dir().join(format!("euv-voice-call-{utter_seq}.wav"));
                    let write_ok: bool =
                        write_pcm16_mono_16k_wav(&wav_path, &utterance_pcm).is_ok();
                    utterance_pcm.clear();
                    if write_ok {
                        match controller.submit_utterance_wav(&wav_path) {
                            Ok(res) => {
                                let _: Result<(), SendError<Result<String, String>>> =
                                    tx.send(Ok(res.get_text().clone()));
                            }
                            Err(err) => {
                                let _: Result<(), SendError<Result<String, String>>> =
                                    tx.send(Err(err));
                            }
                        }
                        let _: Result<(), io::Error> = fs::remove_file(&wav_path);
                    }
                }
            }
            let _: Result<(), io::Error> = child.kill();
            let _: Result<ExitStatus, io::Error> = child.wait();
        });
    }

    /// Non-blockingly polls all background client runtimes (LLM streaming, schedules, plugins, voice, subagents, control bridge) for mobile frame pumps.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when any background runtime produced reactive state updates requiring a redraw.
    pub fn poll_mobile_runtime(&self) -> bool {
        self.run_deferred_post_frame1_init();
        let deferred_changed: bool = self.poll_deferred_post_frame1_init();
        self.flush_debounced_threads_store();
        #[cfg(target_arch = "wasm32")]
        let control_changed: bool = self.poll_client_control_requests();
        #[cfg(not(target_arch = "wasm32"))]
        let control_changed: bool = false;
        let llm_changed: bool = self.poll_pending_llm_turn();
        let schedule_changed: bool = self.poll_scheduled_tasks();
        let plugin_changed: bool = self.poll_plugin_background_ticks();
        let cu_changed: bool = self.poll_pending_computer_use();
        let voice_changed: bool = self.poll_voice_events();
        let call_changed: bool = self.poll_voice_call();
        let subagent_changed: bool = self.poll_async_subagents();
        let vision_changed: bool = self.poll_live_vision_capture();
        deferred_changed
            || control_changed
            || llm_changed
            || schedule_changed
            || plugin_changed
            || cu_changed
            || voice_changed
            || call_changed
            || subagent_changed
            || vision_changed
    }

    /// Returns whether any asynchronous mobile runtime task requires continued frame polling before entering zero-CPU idle sleep.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while an LLM turn, voice session, or async subagent task is actively running.
    #[must_use]
    pub fn has_pending_mobile_runtime_work(&self) -> bool {
        let llm_busy: bool = self.has_any_running_thread();
        let voice_call_active: bool = self.get_voice_call_open().get_untracked();
        let voice_active: bool = self.get_voice_busy().get_untracked()
            || self.get_voice_is_recording().get_untracked()
            || self.get_voice_is_speaking().get_untracked();
        let loop_active: bool = self.next_chat_loop_delay_ms() == Some(0);
        let sched_active: bool = self.schedule_engine().running_count() > 0;
        let subagent_active: bool = self.subagent_scheduler().active_task_count() > 0;
        let vision_active: bool = self.get_camera_active().get_untracked()
            || self.get_screen_share_active().get_untracked();
        llm_busy
            || voice_call_active
            || voice_active
            || loop_active
            || sched_active
            || subagent_active
            || vision_active
    }

    /// Returns a cloned handle to the persistent [`A2aPeerRegistry`].
    ///
    /// # Returns
    ///
    /// - `A2aPeerRegistry` - Shared A2A peer and server configuration registry.
    #[must_use]
    pub fn a2a_registry(&self) -> A2aPeerRegistry {
        let Self { a2a_registry, .. } = self;
        a2a_registry.clone()
    }

    /// Refreshes the reactive `a2a_peers` signal from the persistent [`A2aPeerRegistry`].
    pub fn refresh_a2a_peers(&self) {
        let peers: Vec<A2aPeerProfile> = self.a2a_registry().list_peers();
        let _: bool = self.get_a2a_peers().set(peers);
    }

    /// Starts the local HTTP + JSON-RPC 2.0 + SSE A2A server bound to `bind_addr` with live workspace skills.
    ///
    /// # Arguments
    ///
    /// - `&str` - Socket bind address (for example `"127.0.0.1:9420"` or `"9420"`).
    /// - `Option<String>` - Optional Bearer authentication token.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Advertised Agent Card discovery URL or bind error.
    pub fn start_local_a2a_server(
        &self,
        bind_addr: &str,
        auth_token: Option<String>,
    ) -> Result<String, String> {
        self.stop_local_a2a_server();
        let trimmed: &str = bind_addr.trim();
        let resolved_addr: String = if trimmed.is_empty() {
            A2A_DEFAULT_BIND_ADDR.to_string()
        } else if trimmed.chars().all(|ch: char| ch.is_ascii_digit()) {
            format!("{A2A_LOCALHOST_PREFIX}{trimmed}")
        } else {
            trimmed.to_string()
        };
        let clean_token: Option<String> = auth_token
            .map(|t: String| t.trim().to_string())
            .filter(|t: &String| !t.is_empty());
        let reg: A2aPeerRegistry = self.a2a_registry();
        let mut srv_cfg: A2aServerConfig = reg.server_config();
        let _: &mut A2aServerConfig = srv_cfg
            .set_enabled(true)
            .set_bind_addr(resolved_addr.clone())
            .set_auth_token(clean_token.clone().unwrap_or_default());
        let card: A2aAgentCard = A2aServerHandle::build_local_agent_card(
            self.get_engine(),
            "",
            Some(srv_cfg.get_agent_name()),
            Some(srv_cfg.get_agent_description()),
        );
        let executor: A2aTaskExecutor =
            A2aServerHandle::build_default_executor(self.get_engine().clone());
        let handle: A2aServerHandle =
            A2aServerHandle::start_server(&resolved_addr, card, clean_token, executor)?;
        let card_url: String = handle.agent_card_url();
        let Self {
            a2a_server_host, ..
        } = self;
        *a2a_server_host.borrow_mut() = Some(handle);
        let _: Result<(), String> = reg.set_server_config(srv_cfg);
        let _: bool = self.get_a2a_server_running().set_if_changed(true);
        let _: bool = self.get_a2a_server_url().set_if_changed(card_url.clone());
        let notice: String = format!("Local A2A server running: {card_url}");
        let _: bool = self.get_a2a_status_notice().set_if_changed(notice.clone());
        let _: bool = self.get_status_banner().set_if_changed(notice.clone());
        self.push_log(LogLevel::Info, LOG_SRC_A2A, notice);
        Ok(card_url)
    }

    /// Stops the local A2A server cleanly if currently running.
    pub fn stop_local_a2a_server(&self) {
        let Self {
            a2a_server_host, ..
        } = self;
        let maybe_handle: Option<A2aServerHandle> = a2a_server_host.borrow_mut().take();
        if let Some(mut handle) = maybe_handle {
            handle.stop();
        }
        let _: bool = self.get_a2a_server_running().set_if_changed(false);
        let _: bool = self
            .get_a2a_server_url()
            .set_if_changed(STATUS_BRIDGE_STOPPED.to_string());
    }

    /// Toggles the local A2A server between running and stopped using the configured bind address and token signals.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Active Agent Card URL when started, or `"Stopped"` when stopped.
    pub fn toggle_a2a_server(&self) -> Result<String, String> {
        if self.get_a2a_server_running().get_untracked() {
            self.stop_local_a2a_server();
            let notice: String = STATUS_BRIDGE_STOPPED.to_string();
            let _: bool = self.get_a2a_status_notice().set_if_changed(notice.clone());
            return Ok(notice);
        }
        let bind_addr: String = self.get_a2a_bind_input().get_untracked();
        let token: String = self.get_a2a_token_input().get_untracked();
        let tok_opt: Option<String> = if token.trim().is_empty() {
            None
        } else {
            Some(token)
        };
        self.start_local_a2a_server(&bind_addr, tok_opt)
    }

    /// Saves or updates a remote A2A peer in `~/.euv-agent/a2a_peers.json` and refreshes reactive UI state.
    ///
    /// # Arguments
    ///
    /// - `&str` - Friendly peer name.
    /// - `&str` - Remote A2A base URL or JSON-RPC endpoint URL.
    /// - `&str` - Optional Bearer authentication token.
    ///
    /// # Returns
    ///
    /// - `Result<A2aPeerProfile, String>` - Persisted peer profile or validation error.
    pub fn add_or_update_a2a_peer(
        &self,
        name: &str,
        url: &str,
        bearer_token: &str,
    ) -> Result<A2aPeerProfile, String> {
        let clean_name: String = if name.trim().is_empty() {
            url.trim().to_string()
        } else {
            name.trim().to_string()
        };
        let profile: A2aPeerProfile = A2aPeerProfile::create(
            A2aServerHandle::slugify_peer_id(&clean_name),
            clean_name,
            url.trim().to_string(),
            bearer_token.trim().to_string(),
        );
        let saved: A2aPeerProfile = self.a2a_registry().upsert_peer(profile)?;
        self.refresh_a2a_peers();
        let notice: String = format!(
            "Saved A2A peer `{}` ({})",
            saved.get_name(),
            saved.get_url()
        );
        let _: bool = self.get_a2a_status_notice().set_if_changed(notice.clone());
        self.push_log(LogLevel::Info, LOG_SRC_A2A, notice);
        Ok(saved)
    }

    /// Removes a remote A2A peer by ID, name, or URL and refreshes reactive UI state.
    ///
    /// # Arguments
    ///
    /// - `&str` - Peer ID, display name, or URL to remove.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching peer was removed.
    pub fn remove_a2a_peer(&self, id_or_name: &str) -> bool {
        let removed: bool = self.a2a_registry().remove_peer(id_or_name).unwrap_or(false);
        if removed {
            self.refresh_a2a_peers();
            let notice: String = format!("Removed A2A peer `{id_or_name}`");
            let _: bool = self.get_a2a_status_notice().set_if_changed(notice.clone());
            self.push_log(LogLevel::Info, LOG_SRC_A2A, notice);
        }
        removed
    }

    /// Returns tasks currently tracked by the running local A2A server (empty when stopped).
    ///
    /// # Returns
    ///
    /// - `Vec<A2aTask>` - Ordered list of local A2A tasks.
    #[must_use]
    pub fn list_local_a2a_tasks(&self) -> Vec<A2aTask> {
        let Self {
            a2a_server_host, ..
        } = self;
        match a2a_server_host.borrow().as_ref() {
            Some(handle) => handle.task_store().list_tasks(),
            None => Vec::new(),
        }
    }

    /// Discovers a remote A2A Agent Card asynchronously without blocking the UI thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Remote A2A base URL or RPC URL.
    /// - `Option<String>` - Optional Bearer authentication token.
    /// - `Option<String>` - Optional friendly peer name under which to persist the discovered agent.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn discover_a2a_peer_async(
        &self,
        url: &str,
        bearer_token: Option<String>,
        save_name: Option<String>,
    ) {
        let clean_url: String = url.trim().to_string();
        if clean_url.is_empty() {
            let _: bool = self
                .get_a2a_status_notice()
                .set_if_changed(MSG_A2A_USAGE.to_string());
            return;
        }
        let clean_tok: String = bearer_token.unwrap_or_default().trim().to_string();
        let _: bool = self
            .get_a2a_status_notice()
            .set_if_changed(MSG_A2A_DISCOVERING.to_string());
        let _: bool = self.get_voice_busy().set_if_changed(true);
        let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
        let Self {
            pending_voice_rxs, ..
        } = self;
        pending_voice_rxs.borrow_mut().push(rx);
        let _: JoinHandle<()> = spawn(move || {
            let tok_opt: Option<&str> = if clean_tok.is_empty() {
                None
            } else {
                Some(clean_tok.as_str())
            };
            let outcome: Result<A2aAgentCard, String> =
                A2aServerHandle::discover_agent_card(&clean_url, tok_opt);
            let _: Result<(), SendError<VoiceAsyncEvent>> =
                tx.send(VoiceAsyncEvent::A2aDiscovered {
                    url: clean_url,
                    save_name,
                    bearer_token: clean_tok,
                    outcome,
                });
        });
    }

    /// WebAssembly stub for `discover_a2a_peer_async`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored URL on WebAssembly.
    /// - `Option<String>` - Ignored Bearer token on WebAssembly.
    /// - `Option<String>` - Ignored save name on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    pub fn discover_a2a_peer_async(
        &self,
        url: &str,
        bearer_token: Option<String>,
        save_name: Option<String>,
    ) {
        let _: (&str, Option<String>, Option<String>) = (url, bearer_token, save_name);
        let _: bool = self
            .get_a2a_status_notice()
            .set_if_changed(ERR_A2A_UI_WASM_UNSUPPORTED.to_string());
    }

    /// Sends a streaming A2A task message to `peer_ref` asynchronously without blocking the UI thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Registered peer name/ID or direct remote `http(s)://` URL.
    /// - `&str` - Task prompt text to delegate.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn send_a2a_task_async(&self, peer_ref: &str, message: &str) {
        let clean_peer: String = peer_ref.trim().to_string();
        let clean_msg: String = if message.trim().is_empty() {
            A2A_DEFAULT_PING_MESSAGE.to_string()
        } else {
            message.trim().to_string()
        };
        let resolved_peer: Result<A2aPeerProfile, String> =
            if let Some(found) = self.a2a_registry().find_peer(&clean_peer) {
                Ok(found)
            } else {
                A2aServerHandle::normalize_url(&clean_peer).map(|norm: String| {
                    A2aPeerProfile::create(
                        A2aServerHandle::slugify_peer_id(&norm),
                        norm.clone(),
                        norm,
                        String::new(),
                    )
                })
            };
        let peer_profile: A2aPeerProfile = match resolved_peer {
            Ok(p) => p,
            Err(err_msg) => {
                let _: bool = self.get_a2a_status_notice().set_if_changed(err_msg.clone());
                self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, err_msg, Vec::new());
                return;
            }
        };
        let peer_label: String = peer_profile.get_name().clone();
        let _: bool = self
            .get_a2a_status_notice()
            .set_if_changed(MSG_A2A_SENDING.to_string());
        let _: bool = self.get_voice_busy().set_if_changed(true);
        let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
        let Self {
            pending_voice_rxs, ..
        } = self;
        pending_voice_rxs.borrow_mut().push(rx);
        let _: JoinHandle<()> = spawn(move || {
            let mut events_count: usize = 0;
            let outcome: Result<(A2aTask, usize), String> = A2aServerHandle::stream_message(
                &peer_profile,
                &clean_msg,
                None,
                None,
                |_ev: &A2aStreamEvent| {
                    events_count = events_count.saturating_add(1);
                },
            )
            .map(|task: A2aTask| (task, events_count));
            let _: Result<(), SendError<VoiceAsyncEvent>> =
                tx.send(VoiceAsyncEvent::A2aTaskFinished {
                    peer_label,
                    message: clean_msg,
                    outcome,
                });
        });
    }

    /// WebAssembly stub for `send_a2a_task_async`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored peer target on WebAssembly.
    /// - `&str` - Ignored task message on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    pub fn send_a2a_task_async(&self, peer_ref: &str, message: &str) {
        let _: (&str, &str) = (peer_ref, message);
        let _: bool = self
            .get_a2a_status_notice()
            .set_if_changed(ERR_A2A_UI_WASM_UNSUPPORTED.to_string());
    }

    /// Executes `/a2a [status|start|stop|discover|add|send|tasks]` slash commands from chat or command palette.
    ///
    /// # Arguments
    ///
    /// - `&str` - Original raw user slash command line.
    /// - `&str` - Argument slice following `/a2a`.
    pub fn handle_a2a_command(&self, raw_cmd: &str, rest: &str) {
        self.push_chat_turn(
            ChatRole::User,
            CHAT_AUTHOR_USER,
            raw_cmd.to_string(),
            Vec::new(),
        );
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        let sub: &str = tokens.first().copied().unwrap_or(A2A_SUBCMD_STATUS);
        if sub.eq_ignore_ascii_case(A2A_SUBCMD_STATUS) {
            let running: bool = self.get_a2a_server_running().get_untracked();
            let srv_url: String = self.get_a2a_server_url().get_untracked();
            let peers: Vec<A2aPeerProfile> = self.a2a_registry().list_peers();
            let mut lines: Vec<String> = vec![format!(
                "A2A Server: {} ({srv_url}) | Registered peers: {}",
                if running {
                    LABEL_A2A_RUNNING
                } else {
                    LABEL_A2A_STOPPED
                },
                peers.len()
            )];
            for peer in peers.iter() {
                let skills_n: usize = peer
                    .try_get_card()
                    .map(|c: &A2aAgentCard| c.get_skills().len())
                    .unwrap_or(0);
                lines.push(format!(
                    "- {} (`{}`) — {} ({skills_n} skill(s))",
                    peer.get_name(),
                    peer.get_id(),
                    peer.get_url()
                ));
            }
            self.push_chat_turn(
                ChatRole::Assistant,
                CHAT_AUTHOR_CLIENT,
                lines.join("\n"),
                Vec::new(),
            );
            return;
        }
        if sub.eq_ignore_ascii_case(A2A_SUBCMD_START) {
            let bind_arg: String = tokens
                .get(1)
                .copied()
                .map(str::to_string)
                .unwrap_or_else(|| self.get_a2a_bind_input().get_untracked());
            let tok_raw: String = self.get_a2a_token_input().get_untracked();
            let tok_opt: Option<String> = if tok_raw.trim().is_empty() {
                None
            } else {
                Some(tok_raw)
            };
            let reply: String = match self.start_local_a2a_server(&bind_arg, tok_opt) {
                Ok(card_url) => format!("Local A2A server started. Agent Card: {card_url}"),
                Err(err_msg) => format!("Failed to start local A2A server: {err_msg}"),
            };
            self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, reply, Vec::new());
            return;
        }
        if sub.eq_ignore_ascii_case(A2A_SUBCMD_STOP) {
            self.stop_local_a2a_server();
            self.push_chat_turn(
                ChatRole::Assistant,
                CHAT_AUTHOR_CLIENT,
                MSG_A2A_SERVER_STOPPED.to_string(),
                Vec::new(),
            );
            return;
        }
        if sub.eq_ignore_ascii_case(A2A_SUBCMD_DISCOVER) {
            let Some(url) = tokens.get(1).copied() else {
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    MSG_A2A_USAGE.to_string(),
                    Vec::new(),
                );
                return;
            };
            self.discover_a2a_peer_async(url, None, None);
            return;
        }
        if sub.eq_ignore_ascii_case(A2A_SUBCMD_ADD) {
            let (Some(name), Some(url)) = (tokens.get(1).copied(), tokens.get(2).copied()) else {
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    MSG_A2A_USAGE.to_string(),
                    Vec::new(),
                );
                return;
            };
            match self.add_or_update_a2a_peer(name, url, "") {
                Ok(saved) => {
                    self.push_chat_turn(
                        ChatRole::Assistant,
                        CHAT_AUTHOR_CLIENT,
                        format!(
                            "Added A2A peer `{}` ({}) — discovering Agent Card…",
                            saved.get_name(),
                            saved.get_url()
                        ),
                        Vec::new(),
                    );
                    self.discover_a2a_peer_async(
                        saved.get_url(),
                        None,
                        Some(saved.get_name().clone()),
                    );
                }
                Err(err_msg) => {
                    self.push_chat_turn(
                        ChatRole::Assistant,
                        CHAT_AUTHOR_CLIENT,
                        err_msg,
                        Vec::new(),
                    );
                }
            }
            return;
        }
        if sub.eq_ignore_ascii_case(A2A_SUBCMD_SEND) {
            let Some(peer) = tokens.get(1).copied() else {
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    MSG_A2A_USAGE.to_string(),
                    Vec::new(),
                );
                return;
            };
            let msg_text: String = if tokens.len() > 2 {
                tokens[2..].join(" ")
            } else {
                A2A_DEFAULT_PING_MESSAGE.to_string()
            };
            self.send_a2a_task_async(peer, &msg_text);
            return;
        }
        if sub.eq_ignore_ascii_case(A2A_SUBCMD_TASKS) {
            let tasks: Vec<A2aTask> = self.list_local_a2a_tasks();
            let reply: String = if tasks.is_empty() {
                MSG_A2A_NO_TASKS.to_string()
            } else {
                let mut lines: Vec<String> = vec![format!("Local A2A tasks ({}):", tasks.len())];
                for task in tasks.iter() {
                    lines.push(format!(
                        "- {} [{}] ({})",
                        task.get_id(),
                        task.get_status().get_state().as_str(),
                        task.get_status().get_timestamp()
                    ));
                }
                lines.join("\n")
            };
            self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, reply, Vec::new());
            return;
        }
        self.push_chat_turn(
            ChatRole::Assistant,
            CHAT_AUTHOR_CLIENT,
            MSG_A2A_USAGE.to_string(),
            Vec::new(),
        );
    }

    /// Opens or navigates the shared native `EuvWebViewSheet` overlay to `url` with display heading `title`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Validated `http://` or `https://` target URL.
    /// - `&str` - Display title for the WebView sheet header.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `url` is valid and the WebView sheet was opened or updated.
    pub fn open_dynamic_webview(&self, url: &str, title: &str) -> bool {
        let trimmed_url: &str = url.trim();
        if !DynamicUiBlock::is_valid_webview_url(trimmed_url) {
            return false;
        }
        let clean_title: String = if title.trim().is_empty() {
            DEFAULT_SHELL_WEBVIEW_TITLE.to_string()
        } else {
            title.trim().to_string()
        };
        let _: bool = self
            .get_dynamic_webview_title()
            .set_if_changed(clean_title.clone());
        let _: bool = self.get_dynamic_webview_url().set(trimmed_url.to_string());
        let _: bool = self.get_dynamic_webview_open().set_if_changed(true);
        self.push_log(
            LogLevel::Info,
            LOG_SRC_DYNAMIC_UI,
            format!("Opened dynamic WebView `{clean_title}` -> {trimmed_url}"),
        );
        true
    }

    /// Closes the shared native `EuvWebViewSheet` overlay.
    pub fn close_dynamic_webview(&self) {
        let _: bool = self.get_dynamic_webview_open().set_if_changed(false);
    }

    /// Registers a non-blocking background `LiveEuvApp` HTTP fetch receiver paired with a UI-thread completion callback.
    ///
    /// # Arguments
    ///
    /// - `Receiver<Result<String, String>>` - Channel receiver delivering the fetched response text or error.
    /// - `DynamicFetchCallback` - UI-thread closure updating the calling app's reactive state signal.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn register_dynamic_fetch(
        &self,
        rx: Receiver<Result<String, String>>,
        on_done: DynamicFetchCallback,
    ) {
        let Self {
            pending_dynamic_fetches,
            ..
        } = self;
        pending_dynamic_fetches.borrow_mut().push((rx, on_done));
    }

    /// Drains any completed non-blocking background `LiveEuvApp` HTTP fetch requests and invokes their UI-thread reactive callbacks.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one dynamic fetch resolved during this poll cycle.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn poll_dynamic_fetches(&self) -> bool {
        let mut completed: Vec<(Result<String, String>, DynamicFetchCallback)> = Vec::new();
        {
            let Self {
                pending_dynamic_fetches,
                ..
            } = self;
            let mut slots: RefMut<'_, Vec<DynamicFetchEntry>> =
                pending_dynamic_fetches.borrow_mut();
            let mut keep: Vec<DynamicFetchEntry> = Vec::with_capacity(slots.len());
            for (rx, cb) in slots.drain(..) {
                match rx.try_recv() {
                    Ok(result) => completed.push((result, cb)),
                    Err(TryRecvError::Empty) => keep.push((rx, cb)),
                    Err(TryRecvError::Disconnected) => {}
                }
            }
            *slots = keep;
        }
        let changed: bool = !completed.is_empty();
        for (result, cb) in completed.into_iter() {
            cb(result);
        }
        changed
    }

    /// Stages a local image or text file from `raw_path` onto `pending_attachments` for the next user prompt.
    ///
    /// # Arguments
    ///
    /// - `&str` - Absolute or workspace-relative filesystem path.
    ///
    /// # Returns
    ///
    /// - `Result<LlmMediaAttachment, String>` - Staged multimodal attachment or diagnostic error.
    pub fn attach_file_from_path(&self, raw_path: &str) -> Result<LlmMediaAttachment, String> {
        let trimmed: &str = raw_path.trim().trim_matches('"').trim_matches('\'');
        if trimmed.is_empty() {
            return Err(ERR_ATTACHMENT_NOT_FOUND.to_string());
        }
        let candidate: PathBuf = PathBuf::from(trimmed);
        let resolved: PathBuf = if candidate.is_absolute() {
            candidate
        } else {
            self.get_engine().workspace_root().join(candidate)
        };
        let attachment: LlmMediaAttachment = read_attachment_from_path(&resolved)?;
        let mut current: Vec<LlmMediaAttachment> = self.get_pending_attachments().get_untracked();
        current.push(attachment.clone());
        let _: bool = self.get_pending_attachments().set(current);
        Ok(attachment)
    }

    /// Removes a staged attachment at zero-based `index` from `pending_attachments`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based index to remove.
    pub fn remove_pending_attachment(&self, index: usize) {
        let mut current: Vec<LlmMediaAttachment> = self.get_pending_attachments().get_untracked();
        if index < current.len() {
            let _: LlmMediaAttachment = current.remove(index);
            let _: bool = self.get_pending_attachments().set(current);
        }
    }

    /// Clears all staged pending attachments.
    pub fn clear_pending_attachments(&self) {
        let _: bool = self.get_pending_attachments().set(Vec::new());
    }

    /// Atomically takes and clears all staged `pending_attachments` when dispatching a user turn.
    ///
    /// # Returns
    ///
    /// - `Vec<LlmMediaAttachment>` - Previously staged attachments.
    #[must_use]
    pub fn take_pending_attachments(&self) -> Vec<LlmMediaAttachment> {
        let current: Vec<LlmMediaAttachment> = self.get_pending_attachments().get_untracked();
        if !current.is_empty() {
            let _: bool = self.get_pending_attachments().set(Vec::new());
        }
        current
    }

    /// Opens the interactive cross-platform Attach File sheet listing workspace files and offering direct native OS file picking.
    pub fn open_attach_file_sheet(&self) {
        self.push_overlay(OverlayLayer::AttachModal);
    }

    /// Launches a non-blocking native OS file picker dialog (Android `ACTION_OPEN_DOCUMENT`, iOS `UIDocumentPicker`, or Desktop file dialog) and falls back cleanly to the in-app workspace file picker sheet when unavailable.
    pub fn pick_attachment_file_native(&self) {
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            if SystemCapabilities::dispatch_native_action(NATIVE_ACTION_PICK_ATTACHMENT, "", "") {
                let _: bool = self
                    .get_status_banner()
                    .set_if_changed(MSG_ATTACHMENT_PICKER_OPEN.to_string());
                return;
            }
            self.open_attach_file_sheet();
        }
        #[cfg(all(
            not(target_arch = "wasm32"),
            not(target_os = "android"),
            not(target_os = "ios")
        ))]
        {
            let initial_dir: PathBuf = self.get_engine().workspace_root();
            let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
            {
                let Self {
                    pending_voice_rxs, ..
                } = self;
                pending_voice_rxs.borrow_mut().push(rx);
            }
            let _: bool = self.get_voice_busy().set_if_changed(true);
            let _: bool = self
                .get_status_banner()
                .set_if_changed(MSG_ATTACHMENT_PICKER_OPEN.to_string());
            let _: JoinHandle<()> = spawn(move || {
                let outcome: Result<Option<String>, String> =
                    pick_native_attachment_file_dialog(&initial_dir);
                let _: Result<(), _> = tx.send(VoiceAsyncEvent::AttachmentPicked(outcome));
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: bool = self
                .get_status_banner()
                .set_if_changed(MSG_ATTACHMENT_PICKER_OPEN.to_string());
            web_pick_attachment_file(self.clone());
        }
    }

    /// Applies a native mobile attachment picker path result onto `pending_attachments`, closing any open attach modal.
    ///
    /// # Arguments
    ///
    /// - `&str` - Absolute file path returned by Android `ACTION_OPEN_DOCUMENT` or iOS `UIDocumentPicker`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the file was staged cleanly onto `pending_attachments`.
    #[must_use]
    pub fn on_mobile_attachment_picked(&self, raw_path: &str) -> bool {
        let trimmed: &str = raw_path.trim();
        if trimmed.is_empty() {
            return false;
        }
        match self.attach_file_from_path(trimmed) {
            Ok(_) => {
                self.close_overlay(OverlayLayer::AttachModal);
                true
            }
            Err(err_msg) => {
                let notice: String = format!("Failed to attach file: {err_msg}");
                let _: bool = self.get_status_banner().set_if_changed(notice.clone());
                self.push_log(LogLevel::Warn, LOG_SRC_ATTACH, notice);
                false
            }
        }
    }

    /// Collects up to 120 attachable files from the active workspace root for the universal in-app Attach File Picker sheet.
    ///
    /// # Returns
    ///
    /// - `Vec<(String, PathBuf)>` - Sorted `(workspace_relative_display_path, absolute_path)` entries.
    #[must_use]
    pub fn list_workspace_attachable_files(&self) -> Vec<(String, PathBuf)> {
        let ws_root: PathBuf = self.get_engine().workspace_root();
        let mut results: Vec<(String, PathBuf)> = Vec::new();
        let mut stack: Vec<(PathBuf, usize)> = vec![(ws_root.clone(), 0)];
        while let Some((dir, depth)) = stack.pop() {
            if depth > 4 || results.len() >= 120 {
                continue;
            }
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry_res in entries {
                if results.len() >= 120 {
                    break;
                }
                let Ok(entry) = entry_res else {
                    continue;
                };
                let path: PathBuf = entry.path();
                let name_str: String = entry.file_name().to_string_lossy().into_owned();
                if name_str.starts_with('.')
                    || name_str == "target"
                    || name_str == "node_modules"
                    || name_str == "dist"
                {
                    continue;
                }
                if path.is_dir() {
                    stack.push((path, depth + 1));
                } else if path.is_file() {
                    let rel: String = path
                        .strip_prefix(&ws_root)
                        .map(|p: &Path| p.display().to_string())
                        .unwrap_or_else(|_| name_str);
                    results.push((rel, path));
                }
            }
        }
        results.sort_by(|a: &(String, PathBuf), b: &(String, PathBuf)| a.0.cmp(&b.0));
        results
    }

    /// Builds a two-pass privacy-redacted [`SanitizedExportPayload`] snapshot of the active conversation thread without writing to disk.
    ///
    /// # Arguments
    ///
    /// - `ExportFormat` - Target serialized format (`Markdown` or `Json`).
    ///
    /// # Returns
    ///
    /// - `Result<SanitizedExportPayload, String>` - Verified privacy-redacted export payload or diagnostic error.
    pub fn build_sanitized_export_payload(
        &self,
        format: ExportFormat,
    ) -> Result<SanitizedExportPayload, String> {
        let active_id: String = self.get_active_thread_id().get_untracked();
        let title: String = self.thread_title_by_id(&active_id);
        let messages: Vec<ChatMessageData> = self.get_chat_messages().get_untracked();
        let timelines: BTreeMap<String, Vec<ChatTimelineSegment>> =
            self.get_message_timelines().get_untracked();
        let reasonings: BTreeMap<String, String> = self.get_message_reasonings().get_untracked();
        let blocks: BTreeMap<String, Vec<DynamicUiBlock>> =
            self.get_message_blocks().get_untracked();
        let call_records: Vec<AgentCallRecord> = self.get_thread_call_records().get_untracked();
        let charter: TaskCharter = self.get_task_charter().get_untracked();
        let metrics: CoordinationMetrics = self.get_coordination_metrics().get_untracked();
        let known_secrets: Vec<String> = self.collect_live_known_secrets();
        let ws_root: PathBuf = self.get_engine().workspace_root();
        let ws_label: String = ws_root.display().to_string();
        let export_msgs: Vec<ExportMessageRecord> =
            build_export_messages(&messages, &timelines, &reasonings, &blocks);
        let exported_at: String = Local::now().format(EXPORT_TIMESTAMP_FMT).to_string();
        let mut input: ConversationExportInput =
            ConversationExportInput::new(active_id, title, exported_at, ws_label, export_msgs);
        let _: &mut ConversationExportInput = input
            .set_call_records(call_records)
            .set_task_charter(Some(charter))
            .set_coordination_metrics(Some(metrics))
            .set_known_secrets(known_secrets);
        SanitizedExportPayload::export_transcript(&input, format)
    }

    /// Shares the sanitized conversation transcript via native OS share sheet (`ACTION_SEND` / `UIActivityViewController`) when supported, or copies it to clipboard as fallback.
    ///
    /// # Arguments
    ///
    /// - `ExportFormat` - Target serialized format (`Markdown` or `Json`).
    ///
    /// # Returns
    ///
    /// - `Result<bool, String>` - `Ok(true)` when dispatched to native OS share sheet, `Ok(false)` when copied to clipboard fallback, or diagnostic error.
    pub fn share_active_thread_sanitized(&self, format: ExportFormat) -> Result<bool, String> {
        let payload: SanitizedExportPayload = self.build_sanitized_export_payload(format)?;
        let active_id: String = self.get_active_thread_id().get_untracked();
        let title: String = self.thread_title_by_id(&active_id);
        let loc: AppLocale = self.active_locale_untracked();
        if SystemCapabilities::dispatch_native_action(
            NATIVE_ACTION_SHARE_TEXT,
            &title,
            payload.as_str(),
        ) {
            let notice: String = format!(
                "{} ({})",
                t(loc, I18N_KEY_EXPORT_SHARED_NOTICE),
                payload.stats().summary_text()
            );
            let _: bool = self.get_export_notice().set(notice.clone());
            let _: bool = self.get_status_banner().set_if_changed(notice.clone());
            self.push_log(LogLevel::Info, LOG_SRC_EXPORT, notice);
            return Ok(true);
        }
        let _: bool = Context::current().copy_to_clipboard(payload.as_str());
        #[cfg(target_arch = "wasm32")]
        web_copy_text_to_clipboard(payload.as_str());
        let notice: String = format!(
            "{} ({})",
            t(loc, I18N_KEY_EXPORT_COPIED_NOTICE),
            payload.stats().summary_text()
        );
        let _: bool = self.get_export_notice().set(notice.clone());
        let _: bool = self.get_status_banner().set_if_changed(notice.clone());
        self.push_log(LogLevel::Info, LOG_SRC_EXPORT, notice);
        Ok(false)
    }

    /// Collects all live runtime secret values across `secrets.json`, model profiles, voice config, peer connection, paired PCs, and A2A peers for guaranteed redaction.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - All raw runtime secret strings fed into [`PrivacyRedactor`].
    #[must_use]
    pub fn collect_live_known_secrets(&self) -> Vec<String> {
        let mut secrets: Vec<String> = Vec::new();
        let vault: SecretVaultStore = {
            #[cfg(target_arch = "wasm32")]
            {
                web_load_secret_vault()
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let vault_path: PathBuf = self.active_secrets_vault_path();
                AgentConfigStore::load_secret_vault(&vault_path)
            }
        };
        for val in vault.get_secrets().values() {
            if !val.trim().is_empty() {
                secrets.push(val.clone());
            }
        }
        let store: ModelConfigStore = self.get_model_store().get_untracked();
        for profile in store.get_profiles().iter() {
            let raw_key: &str = profile.get_api_key().as_str();
            if !raw_key.trim().is_empty() {
                secrets.push(raw_key.to_string());
                let resolved: String = AgentConfigStore::resolve_secret_value(raw_key, &vault);
                if !resolved.trim().is_empty() {
                    secrets.push(resolved);
                }
            }
        }
        let voice_cfg: VoiceConfig = self.get_voice_config().get_untracked();
        let raw_voice_key: &str = voice_cfg.get_api_key().as_str();
        if !raw_voice_key.trim().is_empty() {
            secrets.push(raw_voice_key.to_string());
            let resolved: String = AgentConfigStore::resolve_secret_value(raw_voice_key, &vault);
            if !resolved.trim().is_empty() {
                secrets.push(resolved);
            }
        }
        let peer_cfg: PeerConnectionConfig = self.get_peer_connection().get_untracked();
        let raw_peer_tok: &str = peer_cfg.get_auth_token().as_str();
        if !raw_peer_tok.trim().is_empty() {
            secrets.push(raw_peer_tok.to_string());
            let resolved: String = AgentConfigStore::resolve_secret_value(raw_peer_tok, &vault);
            if !resolved.trim().is_empty() {
                secrets.push(resolved);
            }
        }
        let paired_pcs: Vec<PairedPcProfile> = self.get_paired_pcs().get_untracked();
        for pc in paired_pcs.iter() {
            if !pc.get_token().trim().is_empty() {
                secrets.push(pc.get_token().clone());
            }
        }
        let a2a_peers: Vec<A2aPeerProfile> = self.get_a2a_peers().get_untracked();
        for peer in a2a_peers.iter() {
            if !peer.get_bearer_token().trim().is_empty() {
                secrets.push(peer.get_bearer_token().clone());
            }
        }
        let local_a2a_tok: String = self.get_a2a_token_input().get_untracked();
        if !local_a2a_tok.trim().is_empty() {
            secrets.push(local_a2a_tok);
        }
        let peer_a2a_tok: String = self.get_a2a_peer_token_input().get_untracked();
        if !peer_a2a_tok.trim().is_empty() {
            secrets.push(peer_a2a_tok);
        }
        secrets
    }

    /// Exports the complete active conversation thread (messages, chronological timelines, reasoning traces, tool call records, dynamic blocks, Mission Charter, and coordination metrics) through the two-pass [`SanitizedExportPayload`] guarantee into `<workspace>/exports/`.
    ///
    /// # Arguments
    ///
    /// - `ExportFormat` - Target serialized format (`Markdown` or `Json`).
    ///
    /// # Returns
    ///
    /// - `Result<(PathBuf, RedactionStats), String>` - Written artifact path and exact per-category redaction counts, or diagnostic error.
    pub fn export_active_thread_sanitized(
        &self,
        format: ExportFormat,
    ) -> Result<(PathBuf, RedactionStats), String> {
        let active_id: String = self.get_active_thread_id().get_untracked();
        let payload: SanitizedExportPayload = self.build_sanitized_export_payload(format)?;
        let stamp: u64 = current_epoch_secs();
        #[cfg(target_arch = "wasm32")]
        {
            let filename: String = build_web_export_filename(&active_id, stamp, format);
            let mime: &str = web_export_mime_type(format);
            web_trigger_blob_download(&filename, mime, payload.as_str())?;
            Ok((PathBuf::from(filename), payload.stats().clone()))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let ws_root: PathBuf = self.get_engine().workspace_root();
            let stem: String = format!("{EXPORT_FILE_PREFIX}{active_id}-{stamp}");
            let exports_dir: PathBuf = ws_root.join(PRIVACY_EXPORT_DIR_NAME);
            let dest: PathBuf =
                match SanitizedExportPayload::write_to_dir(&exports_dir, &stem, &payload) {
                    Ok(written) => written,
                    Err(primary_err) => {
                        if let Some(home_dir) = self.active_persistent_home_dir() {
                            let fallback_dir: PathBuf = home_dir.join(PRIVACY_EXPORT_DIR_NAME);
                            SanitizedExportPayload::write_to_dir(&fallback_dir, &stem, &payload)
                                .map_err(|fb_err: String| {
                                    format!("{primary_err}; fallback: {fb_err}")
                                })?
                        } else {
                            return Err(primary_err);
                        }
                    }
                };
            Ok((dest, payload.stats().clone()))
        }
    }

    /// Exports the active conversation thread with guaranteed privacy redaction and updates the reactive confirmation banner with exact path and redaction count.
    ///
    /// # Arguments
    ///
    /// - `ExportFormat` - Target serialized format (`Markdown` or `Json`).
    ///
    /// # Returns
    ///
    /// - `Result<(PathBuf, RedactionStats), String>` - Written artifact path and exact per-category redaction counts, or diagnostic error.
    pub fn export_active_thread_with_notice(
        &self,
        format: ExportFormat,
    ) -> Result<(PathBuf, RedactionStats), String> {
        match self.export_active_thread_sanitized(format) {
            Ok((dest, stats)) => {
                let summary: String = stats.summary_text();
                let notice: String = format!(
                    "Exported sanitized transcript to {} ({summary})",
                    dest.display()
                );
                let _: bool = self.get_export_notice().set(notice.clone());
                let _: bool = self.get_status_banner().set_if_changed(notice.clone());
                self.push_log(LogLevel::Info, LOG_SRC_EXPORT, notice);
                Ok((dest, stats))
            }
            Err(err_msg) => {
                let notice: String = format!("Conversation export failed: {err_msg}");
                let _: bool = self.get_export_notice().set(notice.clone());
                let _: bool = self.get_status_banner().set_if_changed(notice.clone());
                self.push_log(LogLevel::Warn, LOG_SRC_EXPORT, notice);
                Err(err_msg)
            }
        }
    }

    /// Dismisses the active sanitized transcript export confirmation banner.
    pub fn dismiss_export_notice(&self) {
        let _: bool = self.get_export_notice().set_if_changed(String::new());
    }

    /// Exports the active conversation thread to a privacy-redacted timestamped Markdown (`.md`) or JSON (`.json`) file inside `<workspace>/exports/`.
    ///
    /// # Arguments
    ///
    /// - `bool` - Exports JSON when `true`, Markdown when `false`.
    ///
    /// # Returns
    ///
    /// - `Result<PathBuf, String>` - Written sanitized artifact path or diagnostic error.
    pub fn export_active_thread(&self, as_json: bool) -> Result<PathBuf, String> {
        let format: ExportFormat = if as_json {
            ExportFormat::Json
        } else {
            ExportFormat::Markdown
        };
        let (dest, _): (PathBuf, RedactionStats) = self.export_active_thread_sanitized(format)?;
        Ok(dest)
    }

    /// Handles the `/attach <path>` slash command, staging a local image or text file for the next prompt.
    ///
    /// # Arguments
    ///
    /// - `&str` - Full trimmed raw slash command string.
    /// - `&str` - File path argument following `/attach`.
    fn handle_attach_command(&self, trimmed: &str, path_arg: &str) {
        self.push_chat_turn(
            ChatRole::User,
            CHAT_AUTHOR_USER,
            trimmed.to_string(),
            Vec::new(),
        );
        if path_arg.is_empty() {
            self.pick_attachment_file_native();
            return;
        }
        let reply: String = match self.attach_file_from_path(path_arg) {
            Ok(att) => format!(
                "Attached `{}` (`{}`) to your next prompt.",
                att.get_filename(),
                att.get_mime_type()
            ),
            Err(err_msg) => format!("Failed to attach `{path_arg}`: {err_msg}"),
        };
        self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, reply, Vec::new());
    }

    /// Handles the `/export [md|json]` slash command, writing the active thread transcript to disk.
    ///
    /// # Arguments
    ///
    /// - `&str` - Full trimmed raw slash command string.
    /// - `&str` - Optional format argument (`md` or `json`).
    fn handle_export_command(&self, trimmed: &str, fmt_arg: &str) {
        self.push_chat_turn(
            ChatRole::User,
            CHAT_AUTHOR_USER,
            trimmed.to_string(),
            Vec::new(),
        );
        let format: ExportFormat = if fmt_arg.trim().eq_ignore_ascii_case(EXPORT_FMT_JSON) {
            ExportFormat::Json
        } else {
            ExportFormat::Markdown
        };
        let reply: String = match self.export_active_thread_with_notice(format) {
            Ok((out_path, stats)) => format!(
                "Exported privacy-redacted conversation to `{}` ({}).",
                out_path.display(),
                stats.summary_text()
            ),
            Err(err_msg) => format!("Conversation export failed: {err_msg}"),
        };
        self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, reply, Vec::new());
    }

    /// Returns a borrowed reference to the thread-safe inline Swarm shared message board engine.
    ///
    /// # Returns
    ///
    /// - `&SwarmBoardEngine` - Inline Swarm board engine reference.
    #[must_use]
    pub fn swarm_board_engine(&self) -> &SwarmBoardEngine {
        let Self {
            swarm_board_engine, ..
        } = self;
        swarm_board_engine
    }

    /// Refreshes the reactive [`SwarmBoardSnapshot`] signal from the backing [`SwarmBoardEngine`].
    pub fn refresh_swarm_board_snapshot(&self) {
        let snap: SwarmBoardSnapshot = self.swarm_board_engine().snapshot();
        let _: bool = self.get_swarm_board_snapshot().set(snap);
    }

    /// Toggles the collapsible inline Live Swarm Board visibility inside Chat.
    pub fn toggle_swarm_board(&self) {
        self.refresh_swarm_board_snapshot();
        let current: ChatExecutionMode = self.get_chat_execution_mode().get_untracked();
        let next: ChatExecutionMode = match current {
            ChatExecutionMode::Swarm { title, board_open } => ChatExecutionMode::Swarm {
                title,
                board_open: !board_open,
            },
            _ => {
                let snap: SwarmBoardSnapshot = self.swarm_board_engine().snapshot();
                let title: String = if snap.get_title().trim().is_empty() {
                    DEFAULT_INLINE_SWARM_TITLE.to_string()
                } else {
                    snap.get_title().clone()
                };
                ChatExecutionMode::Swarm {
                    title,
                    board_open: true,
                }
            }
        };
        let opening_board: bool = next.is_swarm_board_open();
        let _: bool = self.get_chat_execution_mode().set(next);
        if opening_board {
            let _: bool = self.get_chat_inspector_tab().set(None);
        }
    }

    /// Stops any active inline Swarm, Goal, or Loop execution mode and returns Chat to `Standard` mode.
    pub fn stop_active_chat_mode(&self) {
        let current: ChatExecutionMode = self.get_chat_execution_mode().get_untracked();
        let notice: &str = match current {
            ChatExecutionMode::Swarm { .. } => {
                self.swarm_board_engine().stop_swarm();
                self.refresh_swarm_board_snapshot();
                MSG_CHAT_MODE_SWARM_STOPPED
            }
            ChatExecutionMode::Goal { .. } => MSG_CHAT_MODE_GOAL_STOPPED,
            ChatExecutionMode::Loop { .. } => MSG_CHAT_MODE_LOOP_STOPPED,
            ChatExecutionMode::Plan { .. } => {
                self.exit_plan_mode();
                return;
            }
            ChatExecutionMode::Standard => return,
        };
        let active_id: String = self.get_active_thread_id().get_untracked();
        if self.is_thread_running(&active_id) {
            let _: u64 = self.bump_llm_generation_and_cancel_thread(&active_id);
            let _: bool = self.get_composer_streaming().set_if_changed(false);
        }
        let _: bool = self
            .get_chat_execution_mode()
            .set(ChatExecutionMode::Standard);
        let _: bool = self.get_status_banner().set_if_changed(notice.to_string());
    }

    /// Exits read-only Plan mode and restores `PermissionMode::AutoSafe` when currently in `PlanReadOnly`.
    pub fn exit_plan_mode(&self) {
        if matches!(
            self.get_chat_execution_mode().get_untracked(),
            ChatExecutionMode::Plan { .. }
        ) {
            let _: bool = self
                .get_chat_execution_mode()
                .set(ChatExecutionMode::Standard);
        }
        if self.get_permission_policy().get_untracked().get_mode() == PermissionMode::PlanReadOnly {
            self.set_permission_mode(PermissionMode::AutoSafe);
        }
        let _: bool = self
            .get_status_banner()
            .set_if_changed(MSG_CHAT_MODE_PLAN_EXITED.to_string());
    }

    /// Polls active `/loop` execution timing and dispatches the next bounded tick when due.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a due loop tick was dispatched on this poll cycle.
    pub fn poll_chat_loop_mode(&self) -> bool {
        let mode: ChatExecutionMode = self.get_chat_execution_mode().get_untracked();
        let ChatExecutionMode::Loop {
            prompt,
            interval_secs,
            max_iterations,
            completed_runs,
            next_tick_epoch_secs,
        } = mode
        else {
            return false;
        };
        if next_tick_epoch_secs == 0 || self.has_any_running_thread() {
            return false;
        }
        if max_iterations > 0 && completed_runs >= max_iterations {
            let _: bool = self
                .get_chat_execution_mode()
                .set(ChatExecutionMode::Standard);
            return true;
        }
        if current_epoch_secs() < next_tick_epoch_secs {
            return false;
        }
        let _: bool = self.get_chat_execution_mode().set(ChatExecutionMode::Loop {
            prompt: prompt.clone(),
            interval_secs,
            max_iterations,
            completed_runs,
            next_tick_epoch_secs: 0,
        });
        let run_idx: u32 = completed_runs.saturating_add(1);
        let tick_prompt: String =
            GoalLoopEvaluator::build_loop_tick_prompt(&prompt, run_idx, max_iterations);
        self.dispatch_chat_mode_prompt(&tick_prompt);
        true
    }

    /// Dispatches an internal mode-generated prompt onto the active thread if a model profile is configured.
    ///
    /// # Arguments
    ///
    /// - `&str` - Prompt directive to dispatch to the active LLM profile.
    fn dispatch_chat_mode_prompt(&self, prompt: &str) {
        let store: ModelConfigStore = self.get_model_store().get_untracked();
        if store.active_profile().is_none() {
            return;
        }
        let active_id: String = self.get_active_thread_id().get_untracked();
        self.clear_pending_tool_resume_for_thread(&active_id);
        self.spawn_llm_turn_for_thread(&active_id, prompt, Vec::new());
    }

    /// Advances active `/goal` auto-audit continuation or `/loop` next-tick scheduling after a foreground turn completes.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active thread identifier whose turn just completed.
    /// - `&str` - Final assistant Markdown output from the completed turn.
    fn advance_chat_mode_after_turn(&self, thread_id: &str, assistant_output: &str) {
        let current: ChatExecutionMode = self.effective_chat_mode_for_thread(thread_id);
        match current {
            ChatExecutionMode::Goal {
                objective,
                iteration,
                max_iterations,
                verified: false,
            } => {
                let decision: GoalTurnDecision = GoalLoopEvaluator::evaluate_goal_turn_output(
                    assistant_output,
                    iteration,
                    max_iterations,
                );
                match decision {
                    GoalTurnDecision::Complete => {
                        self.set_chat_mode_for_thread(
                            thread_id,
                            ChatExecutionMode::Goal {
                                objective,
                                iteration,
                                max_iterations,
                                verified: true,
                            },
                        );
                        let _: bool = self
                            .get_status_banner()
                            .set_if_changed(MSG_CHAT_MODE_GOAL_VERIFIED.to_string());
                    }
                    GoalTurnDecision::Cancelled => {
                        self.set_chat_mode_for_thread(thread_id, ChatExecutionMode::Standard);
                        let _: bool = self
                            .get_status_banner()
                            .set_if_changed(MSG_CHAT_MODE_GOAL_STOPPED.to_string());
                    }
                    GoalTurnDecision::ReachedLimit => {
                        self.set_chat_mode_for_thread(thread_id, ChatExecutionMode::Standard);
                        let _: bool = self
                            .get_status_banner()
                            .set_if_changed(MSG_CHAT_MODE_GOAL_LIMIT.to_string());
                    }
                    GoalTurnDecision::ContinueWithAudit(audit_prompt) => {
                        let next_iter: u32 = iteration.saturating_add(1);
                        self.set_chat_mode_for_thread(
                            thread_id,
                            ChatExecutionMode::Goal {
                                objective,
                                iteration: next_iter,
                                max_iterations,
                                verified: false,
                            },
                        );
                        self.dispatch_user_prompt_for_thread(thread_id, &audit_prompt, Vec::new());
                    }
                }
            }
            ChatExecutionMode::Loop {
                prompt,
                interval_secs,
                max_iterations,
                completed_runs,
                ..
            } => {
                let next_runs: u32 = completed_runs.saturating_add(1);
                if max_iterations > 0 && next_runs >= max_iterations {
                    self.set_chat_mode_for_thread(thread_id, ChatExecutionMode::Standard);
                    let _: bool = self
                        .get_status_banner()
                        .set_if_changed(MSG_CHAT_MODE_LOOP_FINISHED.to_string());
                } else {
                    let next_due: u64 = current_epoch_secs().saturating_add(interval_secs.max(1));
                    self.set_chat_mode_for_thread(
                        thread_id,
                        ChatExecutionMode::Loop {
                            prompt,
                            interval_secs,
                            max_iterations,
                            completed_runs: next_runs,
                            next_tick_epoch_secs: next_due,
                        },
                    );
                }
            }
            ChatExecutionMode::Swarm { .. } => {
                if !self.swarm_board_engine().is_active() {
                    return;
                }
                let snap: SwarmBoardSnapshot = self.swarm_board_engine().snapshot();
                let active_subagents: usize = self
                    .list_subagent_tasks()
                    .iter()
                    .filter(|task: &&AsyncSubAgentTaskRecord| {
                        matches!(
                            task.get_state(),
                            AsyncSubAgentTaskState::Queued
                                | AsyncSubAgentTaskState::Running
                                | AsyncSubAgentTaskState::Waiting
                        )
                    })
                    .count();
                let decision: GoalTurnDecision = SwarmBoardEngine::evaluate_swarm_turn_output(
                    assistant_output,
                    &snap,
                    active_subagents,
                );
                match decision {
                    GoalTurnDecision::Complete => {
                        self.swarm_board_engine().stop_swarm();
                        self.refresh_swarm_board_snapshot();
                        self.set_chat_mode_for_thread(thread_id, ChatExecutionMode::Standard);
                        let _: bool = self
                            .get_status_banner()
                            .set_if_changed("Swarm completed and verified.".to_string());
                    }
                    GoalTurnDecision::Cancelled | GoalTurnDecision::ReachedLimit => {
                        self.swarm_board_engine().stop_swarm();
                        self.refresh_swarm_board_snapshot();
                        self.set_chat_mode_for_thread(thread_id, ChatExecutionMode::Standard);
                        let _: bool = self
                            .get_status_banner()
                            .set_if_changed("Swarm stopped.".to_string());
                    }
                    GoalTurnDecision::ContinueWithAudit(next_prompt) => {
                        self.dispatch_user_prompt_for_thread(thread_id, &next_prompt, Vec::new());
                    }
                }
            }
            _ => {}
        }
    }

    /// Executes a parsed inline Chat mode slash command (`/swarm`, `/goal`, `/loop`, or `/plan`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Original trimmed slash command typed by the user.
    /// - `ParsedChatModeCommand` - Parsed mode action variant.
    fn handle_chat_mode_command(&self, trimmed: &str, cmd: ParsedChatModeCommand) {
        self.push_chat_turn(
            ChatRole::User,
            CHAT_AUTHOR_USER,
            trimmed.to_string(),
            Vec::new(),
        );
        match cmd {
            ParsedChatModeCommand::SwarmStart(task) => {
                let derived_title: String = if task.trim().is_empty() {
                    DEFAULT_INLINE_SWARM_TITLE.to_string()
                } else {
                    task.trim()
                        .chars()
                        .take(INLINE_SWARM_TITLE_MAX_CHARS)
                        .collect()
                };
                let snap: SwarmBoardSnapshot =
                    self.swarm_board_engine().start_swarm(&derived_title, &task);
                let _: bool = self.get_swarm_board_snapshot().set(snap);
                let _: bool = self
                    .get_chat_execution_mode()
                    .set(ChatExecutionMode::Swarm {
                        title: derived_title.clone(),
                        board_open: false,
                    });
                let directive: String = self
                    .swarm_board_engine()
                    .format_coordinator_directive(&task);
                let has_model: bool = self
                    .get_model_store()
                    .get_untracked()
                    .active_profile()
                    .is_some();
                if has_model {
                    self.dispatch_chat_mode_prompt(&directive);
                } else {
                    self.push_chat_turn(
                        ChatRole::Assistant,
                        CHAT_AUTHOR_CLIENT,
                        format!(
                            "Inline Swarm **{derived_title}** started inside Chat (`{task}`). Run `/swarm board` to inspect the live board."
                        ),
                        Vec::new(),
                    );
                }
            }
            ParsedChatModeCommand::SwarmBoardToggle => {
                self.toggle_swarm_board();
                let open: bool = self
                    .get_chat_execution_mode()
                    .get_untracked()
                    .is_swarm_board_open();
                let snap: SwarmBoardSnapshot = self.get_swarm_board_snapshot().get_untracked();
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!(
                        "Inline Swarm Board **{}** ({} worker(s), head #{}).",
                        if open { "opened" } else { "collapsed" },
                        snap.get_workers().len(),
                        snap.get_head_seq()
                    ),
                    Vec::new(),
                );
            }
            ParsedChatModeCommand::SwarmStatus => {
                self.refresh_swarm_board_snapshot();
                let snap: SwarmBoardSnapshot = self.get_swarm_board_snapshot().get_untracked();
                let reply: String = if self.swarm_board_engine().is_active() {
                    format!(
                        "Swarm **{}** active — {} worker(s), {} board post(s) (head #{}).",
                        snap.get_title(),
                        snap.get_workers().len(),
                        snap.get_messages().len(),
                        snap.get_head_seq()
                    )
                } else {
                    MSG_SWARM_IDLE_STATUS.to_string()
                };
                self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, reply, Vec::new());
            }
            ParsedChatModeCommand::SwarmTitle(title) => {
                let clean: String = self.swarm_board_engine().set_title(&title);
                self.refresh_swarm_board_snapshot();
                if let ChatExecutionMode::Swarm { board_open, .. } =
                    self.get_chat_execution_mode().get_untracked()
                {
                    let _: bool = self
                        .get_chat_execution_mode()
                        .set(ChatExecutionMode::Swarm {
                            title: clean.clone(),
                            board_open,
                        });
                }
                if !self.dispatch_plugin_command(trimmed) {
                    self.push_chat_turn(
                        ChatRole::Assistant,
                        CHAT_AUTHOR_CLIENT,
                        format!("Swarm title updated to **{clean}**."),
                        Vec::new(),
                    );
                }
            }
            ParsedChatModeCommand::SwarmStop => {
                self.stop_active_chat_mode();
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    MSG_CHAT_MODE_SWARM_STOPPED.to_string(),
                    Vec::new(),
                );
            }
            ParsedChatModeCommand::GoalStart {
                objective,
                max_iterations,
            } => {
                let _: bool = self.get_chat_execution_mode().set(ChatExecutionMode::Goal {
                    objective: objective.clone(),
                    iteration: 1,
                    max_iterations,
                    verified: false,
                });
                let directive: String =
                    GoalLoopEvaluator::build_goal_system_directive(&objective, 1, max_iterations);
                let has_model: bool = self
                    .get_model_store()
                    .get_untracked()
                    .active_profile()
                    .is_some();
                if has_model {
                    self.dispatch_chat_mode_prompt(&directive);
                } else {
                    self.push_chat_turn(
                        ChatRole::Assistant,
                        CHAT_AUTHOR_CLIENT,
                        format!(
                            "Goal mode active (1/{max_iterations}): `{objective}`. Configure a model to execute autonomously."
                        ),
                        Vec::new(),
                    );
                }
            }
            ParsedChatModeCommand::GoalStatus => {
                let reply: String = match self.get_chat_execution_mode().get_untracked() {
                    ChatExecutionMode::Goal {
                        objective,
                        iteration,
                        max_iterations,
                        verified,
                    } => format!(
                        "Goal ({iteration}/{max_iterations}, verified={verified}): `{objective}`"
                    ),
                    _ => MSG_GOAL_IDLE_STATUS.to_string(),
                };
                self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, reply, Vec::new());
            }
            ParsedChatModeCommand::GoalCancel => {
                self.stop_active_chat_mode();
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    MSG_CHAT_MODE_GOAL_STOPPED.to_string(),
                    Vec::new(),
                );
            }
            ParsedChatModeCommand::LoopStart {
                prompt,
                interval_secs,
                max_iterations,
            } => {
                let _: bool = self.get_chat_execution_mode().set(ChatExecutionMode::Loop {
                    prompt: prompt.clone(),
                    interval_secs,
                    max_iterations,
                    completed_runs: 0,
                    next_tick_epoch_secs: 0,
                });
                let tick_prompt: String =
                    GoalLoopEvaluator::build_loop_tick_prompt(&prompt, 1, max_iterations);
                let has_model: bool = self
                    .get_model_store()
                    .get_untracked()
                    .active_profile()
                    .is_some();
                if has_model {
                    self.dispatch_chat_mode_prompt(&tick_prompt);
                } else {
                    let next_due: u64 = current_epoch_secs().saturating_add(interval_secs.max(1));
                    let _: bool = self.get_chat_execution_mode().set(ChatExecutionMode::Loop {
                        prompt: prompt.clone(),
                        interval_secs,
                        max_iterations,
                        completed_runs: 0,
                        next_tick_epoch_secs: next_due,
                    });
                    self.push_chat_turn(
                        ChatRole::Assistant,
                        CHAT_AUTHOR_CLIENT,
                        format!(
                            "Loop mode armed ({interval_secs}s interval, max={max_iterations}): `{prompt}`."
                        ),
                        Vec::new(),
                    );
                }
            }
            ParsedChatModeCommand::LoopStatus => {
                let reply: String = match self.get_chat_execution_mode().get_untracked() {
                    ChatExecutionMode::Loop {
                        prompt,
                        interval_secs,
                        max_iterations,
                        completed_runs,
                        ..
                    } => format!(
                        "Loop active (completed={completed_runs}, max={max_iterations}, every {interval_secs}s): `{prompt}`"
                    ),
                    _ => MSG_LOOP_IDLE_STATUS.to_string(),
                };
                self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, reply, Vec::new());
            }
            ParsedChatModeCommand::LoopStop => {
                self.stop_active_chat_mode();
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    MSG_CHAT_MODE_LOOP_STOPPED.to_string(),
                    Vec::new(),
                );
            }
            ParsedChatModeCommand::PlanStart(objective) => {
                self.set_permission_mode(PermissionMode::PlanReadOnly);
                let _: bool = self.get_chat_execution_mode().set(ChatExecutionMode::Plan {
                    objective: objective.clone(),
                });
                if objective.is_empty() {
                    self.push_chat_turn(
                        ChatRole::Assistant,
                        CHAT_AUTHOR_CLIENT,
                        MSG_PLAN_MODE_ENTERED.to_string(),
                        Vec::new(),
                    );
                } else {
                    let has_model: bool = self
                        .get_model_store()
                        .get_untracked()
                        .active_profile()
                        .is_some();
                    if has_model {
                        self.dispatch_chat_mode_prompt(&objective);
                    } else {
                        self.push_chat_turn(
                            ChatRole::Assistant,
                            CHAT_AUTHOR_CLIENT,
                            format!("Plan mode active (`PlanReadOnly`): `{objective}`."),
                            Vec::new(),
                        );
                    }
                }
            }
            ParsedChatModeCommand::PlanExit => {
                self.exit_plan_mode();
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    MSG_CHAT_MODE_PLAN_EXITED.to_string(),
                    Vec::new(),
                );
            }
        }
    }

    /// Registers an optional host-provided native mobile live vision capture callback (Android `Camera2` and `MediaProjection`).
    ///
    /// # Arguments
    ///
    /// - `CaptureFn` - Callback invoked with `(source, facing)` whenever the UI requests a live mobile frame.
    pub fn register_android_vision_capture_callback<CaptureFn>(&self, callback: CaptureFn)
    where
        CaptureFn: Fn(VisionCaptureSource, CameraFacing) + Send + Sync + 'static,
    {
        let Self {
            android_vision_capture_cb,
            ..
        } = self;
        *android_vision_capture_cb.borrow_mut() = Some(Arc::new(callback));
    }

    /// Toggles live Camera sharing on or off, synchronizing runtime consent and immediately stopping/clearing frames when disabled.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when Camera sharing is now enabled, `false` when stopped.
    pub fn toggle_camera(&self) -> bool {
        let next: bool = !self.get_camera_active().get_untracked();
        let _: bool = self.get_camera_active().set(next);
        self.get_engine().set_camera_enabled(next);
        if next {
            let _: bool = self
                .get_status_banner()
                .set_if_changed(MSG_VISION_CAMERA_ENABLED.to_string());
            self.push_log(
                LogLevel::Info,
                LOG_SRC_VISION,
                MSG_VISION_CAMERA_ENABLED.to_string(),
            );
            self.capture_live_vision_frame_async_internal(VisionCaptureSource::Camera, true);
        } else {
            #[cfg(target_arch = "wasm32")]
            web_stop_live_vision_stream(VisionCaptureSource::Camera);
            let _: bool = self.get_live_camera_frame().set(None);
            self.get_engine()
                .clear_live_vision_frame(VisionCaptureSource::Camera);
            if !self.get_screen_share_active().get_untracked() {
                let _: bool = self.get_vision_capture_busy().set_if_changed(false);
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let Self {
                        pending_vision_captures,
                        last_vision_refresh,
                        ..
                    } = self;
                    pending_vision_captures.borrow_mut().clear();
                    last_vision_refresh.set(None);
                }
            }
            let _: bool = self
                .get_status_banner()
                .set_if_changed(MSG_VISION_CAMERA_STOPPED.to_string());
            self.push_log(
                LogLevel::Info,
                LOG_SRC_VISION,
                MSG_VISION_CAMERA_STOPPED.to_string(),
            );
        }
        next
    }

    /// Returns `true` when an external mobile vision capture callback is registered.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when mobile vision capture delegates to a registered callback.
    #[must_use]
    fn has_mobile_vision_callback(&self) -> bool {
        let Self {
            android_vision_capture_cb,
            ..
        } = self;
        android_vision_capture_cb.borrow().is_some()
    }

    /// Advances and returns the monotonic camera-facing generation counter.
    ///
    /// # Returns
    ///
    /// - `u64` - Newly incremented camera facing generation.
    fn bump_camera_facing_generation(&self) -> u64 {
        let Self {
            camera_facing_generation,
            ..
        } = self;
        let next: u64 = camera_facing_generation.get().wrapping_add(1);
        camera_facing_generation.set(next);
        next
    }

    /// Flips the active camera orientation (`Front` <-> `Back`), synchronizing runtime permissions and capturing a fresh frame when Camera is active.
    ///
    /// # Returns
    ///
    /// - `CameraFacing` - Newly active camera facing orientation.
    pub fn flip_camera(&self) -> CameraFacing {
        let current: CameraFacing = self.get_camera_facing().get_untracked();
        let next: CameraFacing = current.flip();
        let _: u64 = self.bump_camera_facing_generation();
        let _: bool = self.get_camera_facing().set(next);
        let _: CameraFacing = self.get_engine().set_camera_facing(next);
        let notice: &str = match next {
            CameraFacing::Front => MSG_VISION_FLIPPED_FRONT,
            CameraFacing::Back => MSG_VISION_FLIPPED_BACK,
        };
        let _: bool = self.get_status_banner().set_if_changed(notice.to_string());
        self.push_log(LogLevel::Info, LOG_SRC_VISION, notice.to_string());
        if self.get_camera_active().get_untracked() {
            self.capture_live_vision_frame_async_internal(VisionCaptureSource::Camera, true);
        }
        next
    }

    /// Toggles live Screen Share on or off, synchronizing runtime consent and immediately stopping/clearing frames when disabled.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when Screen Share is now enabled, `false` when stopped.
    pub fn toggle_screen_share(&self) -> bool {
        let next: bool = !self.get_screen_share_active().get_untracked();
        let _: bool = self.get_screen_share_active().set(next);
        self.get_engine().set_screen_share_enabled(next);
        if next {
            let _: bool = self
                .get_status_banner()
                .set_if_changed(MSG_VISION_SCREEN_ENABLED.to_string());
            self.push_log(
                LogLevel::Info,
                LOG_SRC_VISION,
                MSG_VISION_SCREEN_ENABLED.to_string(),
            );
            self.capture_live_vision_frame_async_internal(VisionCaptureSource::Screen, true);
        } else {
            #[cfg(target_arch = "wasm32")]
            web_stop_live_vision_stream(VisionCaptureSource::Screen);
            let _: bool = self.get_live_screen_frame().set(None);
            self.get_engine()
                .clear_live_vision_frame(VisionCaptureSource::Screen);
            if !self.get_camera_active().get_untracked() {
                let _: bool = self.get_vision_capture_busy().set_if_changed(false);
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let Self {
                        pending_vision_captures,
                        last_vision_refresh,
                        ..
                    } = self;
                    pending_vision_captures.borrow_mut().clear();
                    last_vision_refresh.set(None);
                }
            }
            let _: bool = self
                .get_status_banner()
                .set_if_changed(MSG_VISION_SCREEN_STOPPED.to_string());
            self.push_log(
                LogLevel::Info,
                LOG_SRC_VISION,
                MSG_VISION_SCREEN_STOPPED.to_string(),
            );
        }
        next
    }

    /// Triggers a non-blocking live camera or screen frame capture on the active desktop or mobile host.
    ///
    /// # Arguments
    ///
    /// - `VisionCaptureSource` - Visual capture source to refresh (`Camera` or `Screen`).
    pub fn capture_live_vision_frame_async(&self, source: VisionCaptureSource) {
        self.capture_live_vision_frame_async_internal(source, false);
    }

    /// Triggers a non-blocking live camera or screen frame capture, allowing priority user actions (such as `flip_camera`) to bypass the background refresh throttle.
    ///
    /// # Arguments
    ///
    /// - `VisionCaptureSource` - Visual capture source to refresh (`Camera` or `Screen`).
    /// - `bool` - When `true`, bypasses the periodic background capture queue cap so explicit flips and initial captures never drop.
    fn capture_live_vision_frame_async_internal(
        &self,
        source: VisionCaptureSource,
        force_priority: bool,
    ) {
        let facing: CameraFacing = self.get_camera_facing().get_untracked();
        let mobile_cb: Option<AndroidVisionCaptureCallback> = {
            let Self {
                android_vision_capture_cb,
                ..
            } = self;
            android_vision_capture_cb.borrow().clone()
        };
        if let Some(cb) = mobile_cb {
            let _: bool = self.get_vision_capture_busy().set_if_changed(true);
            #[cfg(not(target_arch = "wasm32"))]
            {
                let Self {
                    last_vision_refresh,
                    ..
                } = self;
                last_vision_refresh.set(Some(Instant::now()));
            }
            cb(source, facing);
            return;
        }
        #[cfg(target_os = "android")]
        {
            let dispatched: bool = match source {
                VisionCaptureSource::Camera => SystemCapabilities::dispatch_native_action(
                    NATIVE_ACTION_CAPTURE_CAMERA,
                    facing.as_str(),
                    "",
                ),
                VisionCaptureSource::Screen => {
                    SystemCapabilities::dispatch_native_action(NATIVE_ACTION_CAPTURE_SCREEN, "", "")
                }
            };
            if dispatched {
                let _: bool = self.get_vision_capture_busy().set_if_changed(true);
                let Self {
                    last_vision_refresh,
                    ..
                } = self;
                last_vision_refresh.set(Some(Instant::now()));
                return;
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let capture_gen: u64 = {
                let Self {
                    camera_facing_generation,
                    ..
                } = self;
                camera_facing_generation.get()
            };
            let Self {
                pending_vision_captures,
                last_vision_refresh,
                ..
            } = self;
            if !force_priority && pending_vision_captures.borrow().len() >= 2 {
                return;
            }
            let (tx, rx): (
                Sender<VisionCaptureAsyncOutcome>,
                Receiver<VisionCaptureAsyncOutcome>,
            ) = channel();
            {
                let mut list: RefMut<'_, Vec<Receiver<VisionCaptureAsyncOutcome>>> =
                    pending_vision_captures.borrow_mut();
                if force_priority && list.len() >= 4 {
                    let _: Receiver<VisionCaptureAsyncOutcome> = list.remove(0);
                }
                list.push(rx);
            }
            last_vision_refresh.set(Some(Instant::now()));
            let _: bool = self.get_vision_capture_busy().set_if_changed(true);
            let _: JoinHandle<()> = spawn(move || {
                let outcome: Result<LiveVisionFrame, String> = match source {
                    VisionCaptureSource::Camera => LiveVisionFrame::capture_camera_frame(facing),
                    VisionCaptureSource::Screen => LiveVisionFrame::capture_screen_frame(),
                };
                let _: Result<(), SendError<VisionCaptureAsyncOutcome>> =
                    tx.send((source, capture_gen, outcome));
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            let capture_gen: u64 = {
                let Self {
                    camera_facing_generation,
                    ..
                } = self;
                camera_facing_generation.get()
            };
            web_capture_live_vision_frame(
                self.clone(),
                source,
                facing,
                capture_gen,
                force_priority,
            );
        }
    }

    /// Snaps the current live frame for `source` directly into `pending_attachments` (triggering a fresh capture if none is cached yet).
    ///
    /// # Arguments
    ///
    /// - `VisionCaptureSource` - Visual capture source to stage as an attachment.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a frame was staged into `pending_attachments`.
    pub fn snap_live_vision_frame_to_attachments(&self, source: VisionCaptureSource) -> bool {
        let maybe_frame: Option<LiveVisionFrame> = match source {
            VisionCaptureSource::Camera => self.get_live_camera_frame().get_untracked(),
            VisionCaptureSource::Screen => self.get_live_screen_frame().get_untracked(),
        };
        let Some(frame) = maybe_frame else {
            self.capture_live_vision_frame_async(source);
            return false;
        };
        let att: LlmMediaAttachment = frame.to_llm_media_attachment();
        let mut current: Vec<LlmMediaAttachment> = self.get_pending_attachments().get_untracked();
        current.push(att);
        let _: bool = self.get_pending_attachments().set(current);
        let _: bool = self
            .get_status_banner()
            .set_if_changed(MSG_VISION_FRAME_SNAPPED.to_string());
        true
    }

    /// Decodes and ingests a live JPEG/PNG frame captured by a native mobile host (Android `Camera2` / `MediaProjection`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Source identifier (`"camera"` or `"screen"`).
    /// - `&str` - Optional camera facing (`"front"` or `"back"`).
    /// - `&str` - Base64-encoded JPEG/PNG payload or inline data URI.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the frame was decoded and applied to live UI preview and runtime engine state.
    pub fn on_mobile_vision_frame_captured(
        &self,
        source_raw: &str,
        facing_raw: &str,
        base64_jpeg: &str,
    ) -> bool {
        let source: VisionCaptureSource =
            VisionCaptureSource::parse_loose(source_raw).unwrap_or(VisionCaptureSource::Camera);
        let facing: Option<CameraFacing> = match source {
            VisionCaptureSource::Camera => Some(
                CameraFacing::parse_loose(facing_raw)
                    .unwrap_or_else(|| self.get_camera_facing().get_untracked()),
            ),
            VisionCaptureSource::Screen => None,
        };
        let Ok(raw_bytes) = LiveVisionFrame::decode_base64_standard(base64_jpeg) else {
            let _: bool = self.get_vision_capture_busy().set_if_changed(false);
            return false;
        };
        let decoded_preview: Option<(u32, u32, Vec<u8>)> =
            DecodedRgbaImage::decode_jpeg_rgba(&raw_bytes)
                .or_else(|_| DecodedRgbaImage::decode_png_rgba(&raw_bytes))
                .ok()
                .map(|img: DecodedRgbaImage| {
                    (img.get_width(), img.get_height(), img.get_pixels().clone())
                });
        let Ok(frame) = LiveVisionFrame::build_from_encoded(
            source,
            facing,
            VISION_MIME_JPEG,
            raw_bytes,
            decoded_preview,
            LiveVisionFrame::current_epoch_secs(),
        ) else {
            let _: bool = self.get_vision_capture_busy().set_if_changed(false);
            return false;
        };
        let applied: bool = self.apply_captured_vision_frame_with_gen(frame, None);
        let _: bool = self.get_vision_capture_busy().set_if_changed(false);
        applied
    }

    /// Applies a validated [`LiveVisionFrame`] onto reactive preview signals and [`AgentRuntimeEngine`] cache while rejecting stale frames from superseded camera facings.
    ///
    /// # Arguments
    ///
    /// - `LiveVisionFrame` - Freshly captured live vision frame.
    /// - `Option<u64>` - Optional camera facing generation recorded when the async capture started.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the frame was accepted and applied, or `false` when dropped as inactive or stale.
    fn apply_captured_vision_frame_with_gen(
        &self,
        frame: LiveVisionFrame,
        frame_gen: Option<u64>,
    ) -> bool {
        let source: VisionCaptureSource = frame.get_source();
        let active: bool = match source {
            VisionCaptureSource::Camera => self.get_camera_active().get_untracked(),
            VisionCaptureSource::Screen => self.get_screen_share_active().get_untracked(),
        };
        if !active {
            return false;
        }
        if source == VisionCaptureSource::Camera {
            let current_gen: u64 = {
                let Self {
                    camera_facing_generation,
                    ..
                } = self;
                camera_facing_generation.get()
            };
            if frame_gen.is_some_and(|gen_val: u64| gen_val < current_gen) {
                return false;
            }
            let current_facing: CameraFacing = self.get_camera_facing().get_untracked();
            if frame
                .try_get_facing()
                .is_some_and(|frame_facing: CameraFacing| frame_facing != current_facing)
            {
                return false;
            }
        }
        self.get_engine().store_live_vision_frame(frame.clone());
        match source {
            VisionCaptureSource::Camera => {
                let _: bool = self.get_live_camera_frame().set(Some(frame));
            }
            VisionCaptureSource::Screen => {
                let _: bool = self.get_live_screen_frame().set(Some(frame));
            }
        }
        true
    }

    /// Resolves a fresh cached live vision frame for `source`, performing a synchronous desktop capture fallback when missing or stale.
    ///
    /// # Arguments
    ///
    /// - `VisionCaptureSource` - Target live vision source (`Camera` or `Screen`).
    /// - `bool` - When `true`, allows a synchronous desktop capture if no fresh frame is cached.
    /// - `u64` - Current Unix epoch seconds for staleness checks.
    ///
    /// # Returns
    ///
    /// - `Option<LiveVisionFrame>` - Resolved fresh or fallback live vision frame.
    fn resolve_or_capture_live_vision_frame(
        &self,
        source: VisionCaptureSource,
        allow_sync_desktop_capture: bool,
        now_secs: u64,
    ) -> Option<LiveVisionFrame> {
        let cached_opt: Option<LiveVisionFrame> = match source {
            VisionCaptureSource::Camera => self.get_live_camera_frame().get_untracked(),
            VisionCaptureSource::Screen => self.get_live_screen_frame().get_untracked(),
        }
        .or_else(|| self.get_engine().latest_vision_frame(source));
        let is_fresh: bool = cached_opt.as_ref().is_some_and(|frame: &LiveVisionFrame| {
            let ts: u64 = frame.get_captured_at_epoch_secs();
            source == VisionCaptureSource::Camera
                || ts == 0
                || now_secs.saturating_sub(ts) <= VISION_FRAME_FRESH_MAX_AGE_SECS
        });
        if is_fresh || !allow_sync_desktop_capture {
            return cached_opt;
        }
        let captured: Result<LiveVisionFrame, String> = match source {
            VisionCaptureSource::Camera => {
                LiveVisionFrame::capture_camera_frame(self.get_camera_facing().get_untracked())
            }
            VisionCaptureSource::Screen => LiveVisionFrame::capture_screen_frame(),
        };
        match captured {
            Ok(fresh) => {
                let _: bool = self.apply_captured_vision_frame_with_gen(fresh.clone(), None);
                Some(fresh)
            }
            Err(_) => cached_opt,
        }
    }

    /// Collects automatic live camera and/or screen multimodal attachments for an outgoing user chat turn when enabled.
    ///
    /// # Arguments
    ///
    /// - `&[LlmMediaAttachment]` - Already-staged attachments checked to avoid duplicating identical filenames.
    ///
    /// # Returns
    ///
    /// - `Vec<LlmMediaAttachment>` - Freshly encoded live vision image attachments to append onto the outgoing message.
    #[must_use]
    pub fn collect_active_live_vision_attachments(
        &self,
        existing: &[LlmMediaAttachment],
    ) -> Vec<LlmMediaAttachment> {
        let cam_on: bool = self.get_camera_active().get_untracked();
        let scr_on: bool = self.get_screen_share_active().get_untracked();
        if cam_on || scr_on {
            let _: bool = self.poll_live_vision_capture();
        }
        let allow_sync_desktop_capture: bool = !self.has_mobile_vision_callback();
        let now_secs: u64 = LiveVisionFrame::current_epoch_secs();
        let mut out: Vec<LlmMediaAttachment> = Vec::new();
        for (active, source) in [
            (cam_on, VisionCaptureSource::Camera),
            (scr_on, VisionCaptureSource::Screen),
        ] {
            if !active {
                continue;
            }
            if let Some(frame) = self.resolve_or_capture_live_vision_frame(
                source,
                allow_sync_desktop_capture,
                now_secs,
            ) {
                let att: LlmMediaAttachment = frame.to_llm_media_attachment();
                let dup: bool = existing
                    .iter()
                    .any(|item: &LlmMediaAttachment| item.get_filename() == att.get_filename());
                if !dup {
                    out.push(att);
                }
            }
        }
        out
    }

    /// Non-blockingly drains completed live vision capture channels, syncs AI-tool camera flips/captures from the runtime engine, and schedules periodic preview refreshes while active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when any live vision preview or facing signal changed.
    pub fn poll_live_vision_capture(&self) -> bool {
        let mut changed: bool = false;
        let engine_perms: VisionSessionPermissions = self.get_engine().vision_permissions();
        if self.get_camera_facing().get_untracked() != engine_perms.get_camera_facing() {
            let _: u64 = self.bump_camera_facing_generation();
            let _: bool = self
                .get_camera_facing()
                .set(engine_perms.get_camera_facing());
            changed = true;
            if self.get_camera_active().get_untracked() {
                self.capture_live_vision_frame_async_internal(VisionCaptureSource::Camera, true);
            }
        }
        if self.get_camera_active().get_untracked()
            && let Some(eng_cam) = self
                .get_engine()
                .latest_vision_frame(VisionCaptureSource::Camera)
        {
            let active_facing: CameraFacing = self.get_camera_facing().get_untracked();
            let cur_ts: u64 = self
                .get_live_camera_frame()
                .try_with_ref_untracked(|frame_opt: &Option<LiveVisionFrame>| {
                    frame_opt
                        .as_ref()
                        .map(|f: &LiveVisionFrame| f.get_captured_at_epoch_secs())
                        .unwrap_or(0)
                })
                .unwrap_or(0);
            if eng_cam.try_get_facing() == Some(active_facing)
                && eng_cam.get_captured_at_epoch_secs() > cur_ts
            {
                let _: bool = self.get_live_camera_frame().set(Some(eng_cam));
                changed = true;
            }
        }
        if self.get_screen_share_active().get_untracked()
            && let Some(eng_scr) = self
                .get_engine()
                .latest_vision_frame(VisionCaptureSource::Screen)
        {
            let cur_ts: u64 = self
                .get_live_screen_frame()
                .try_with_ref_untracked(|frame_opt: &Option<LiveVisionFrame>| {
                    frame_opt
                        .as_ref()
                        .map(|f: &LiveVisionFrame| f.get_captured_at_epoch_secs())
                        .unwrap_or(0)
                })
                .unwrap_or(0);
            if eng_scr.get_captured_at_epoch_secs() > cur_ts {
                let _: bool = self.get_live_screen_frame().set(Some(eng_scr));
                changed = true;
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let completed: Vec<VisionCaptureAsyncOutcome> = {
                let Self {
                    pending_vision_captures,
                    ..
                } = self;
                let mut list: RefMut<'_, Vec<Receiver<VisionCaptureAsyncOutcome>>> =
                    pending_vision_captures.borrow_mut();
                let mut done: Vec<VisionCaptureAsyncOutcome> = Vec::new();
                let mut keep: Vec<Receiver<VisionCaptureAsyncOutcome>> =
                    Vec::with_capacity(list.len());
                for rx in list.drain(..) {
                    match rx.try_recv() {
                        Ok(item) => done.push(item),
                        Err(TryRecvError::Empty) => keep.push(rx),
                        Err(TryRecvError::Disconnected) => {}
                    }
                }
                *list = keep;
                done
            };
            for (_src, frame_gen, res) in completed.into_iter() {
                match res {
                    Ok(frame) => {
                        if self.apply_captured_vision_frame_with_gen(frame, Some(frame_gen)) {
                            changed = true;
                        }
                    }
                    Err(err_msg) => {
                        self.push_log(LogLevel::Warn, LOG_SRC_VISION, err_msg);
                        let _: bool = self
                            .get_status_banner()
                            .set_if_changed(MSG_VISION_CAPTURE_UNAVAILABLE.to_string());
                    }
                }
            }
            let still_busy: bool = {
                let Self {
                    pending_vision_captures,
                    ..
                } = self;
                !pending_vision_captures.borrow().is_empty()
            };
            let _: bool = self.get_vision_capture_busy().set_if_changed(still_busy);
            let cam_on: bool = self.get_camera_active().get_untracked();
            let scr_on: bool = self.get_screen_share_active().get_untracked();
            if (cam_on || scr_on) && !still_busy {
                let due: bool = {
                    let Self {
                        last_vision_refresh,
                        ..
                    } = self;
                    match last_vision_refresh.get() {
                        Some(prev) => {
                            prev.elapsed()
                                >= Duration::from_millis(VISION_PREVIEW_REFRESH_INTERVAL_MS)
                        }
                        None => true,
                    }
                };
                if due {
                    if cam_on {
                        self.capture_live_vision_frame_async(VisionCaptureSource::Camera);
                    }
                    if scr_on {
                        self.capture_live_vision_frame_async(VisionCaptureSource::Screen);
                    }
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if web_poll_live_vision_refresh(self) {
                changed = true;
            }
        }
        changed
    }

    /// Executes a [`ClientControlAction`] scoped to `thread_id`, strictly blocking local configuration mutations from remote-controlled PC threads.
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning conversation thread identifier.
    /// - `ClientControlAction` - Validated client capability command emitted by the LLM.
    ///
    /// # Returns
    ///
    /// - `Result<Value, String>` - Structured JSON execution outcome or isolation error.
    pub fn execute_client_control_action_for_thread(
        &self,
        thread_id: &str,
        action: ClientControlAction,
    ) -> Result<Value, String> {
        if self.thread_execution_target(thread_id).is_remote() {
            let mutates_local: bool = matches!(
                action,
                ClientControlAction::SetTheme { .. }
                    | ClientControlAction::UpdatePreferences(_)
                    | ClientControlAction::SetLocale { .. }
                    | ClientControlAction::SetPermissionMode { .. }
                    | ClientControlAction::TogglePlugin { .. }
                    | ClientControlAction::ImportPluginJson { .. }
                    | ClientControlAction::SelectModel { .. }
                    | ClientControlAction::ScheduleCreate { .. }
                    | ClientControlAction::ScheduleUpdate { .. }
                    | ClientControlAction::ScheduleDelete { .. }
                    | ClientControlAction::VoiceConfig(_)
                    | ClientControlAction::MemoryRemember { .. }
                    | ClientControlAction::MemoryForget { .. }
                    | ClientControlAction::UpsertModel { .. }
                    | ClientControlAction::DeleteModel { .. }
                    | ClientControlAction::SetWorkspace { .. }
            );
            if mutates_local {
                return Err(ERR_REMOTE_LOCAL_CONFIG_BLOCKED.to_string());
            }
        }
        self.execute_client_control_action(action)
    }

    /// Switches immediately from a controlled remote PC thread back to the most recent local workspace thread (or creates a fresh local thread).
    pub fn return_to_local_thread(&self) {
        let threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        if let Some(local_thread) = threads
            .iter()
            .find(|item: &&AgentConversationThread| !item.get_execution_target().is_remote())
        {
            let tid: String = local_thread.get_id().clone();
            self.select_thread(&tid);
        } else {
            let _: String = self.create_new_thread_with_target(ThreadExecutionTarget::Local);
        }
        self.select_plugin_view(VIEW_ID_CORE_CHAT);
        let _: bool = self
            .get_mobile_pane()
            .set_if_changed(MobileWorkspacePane::Chat);
        Context::notify_frame_needed();
    }

    /// Builds a complete live [`FullConfigTransferEnvelope`] bundling all local settings, secrets, schedules, paired PCs, permissions, A2A peers, and MCP servers.
    ///
    /// # Returns
    ///
    /// - `FullConfigTransferEnvelope` - Sanitized full configuration transfer envelope ready for QR sync export.
    #[must_use]
    pub fn export_full_config_transfer_envelope(&self) -> FullConfigTransferEnvelope {
        let schedules: Vec<ScheduledAgentTask> = self.get_scheduled_tasks().get_untracked();
        let plugin_cfg: PluginRegistryConfig = self.read_plugin_registry().export_config();
        let peer_cfg: PeerClientConfig = PeerClientConfig::new(
            self.get_host_bind_input().get_untracked(),
            self.get_peer_endpoint_input().get_untracked(),
            self.get_peer_token_input().get_untracked(),
        );
        let mut bundle: ClientConfigBundle = ClientConfigBundle::default();
        let _: &mut ClientConfigBundle = bundle
            .set_preferences(self.get_user_preferences().get_untracked())
            .set_models(self.get_model_store().get_untracked())
            .set_plugins(plugin_cfg)
            .set_voice(self.get_voice_config().get_untracked())
            .set_schedules(schedules.clone())
            .set_peer(peer_cfg)
            .set_subagents(self.subagent_scheduler().config_store_snapshot());
        let vault: SecretVaultStore = {
            #[cfg(target_arch = "wasm32")]
            {
                web_load_secret_vault()
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                AgentConfigStore::load_secret_vault(&self.active_secrets_vault_path())
            }
        };
        let mut envelope: FullConfigTransferEnvelope = FullConfigTransferEnvelope::default();
        let _: &mut FullConfigTransferEnvelope = envelope
            .set_schema_version(CLIENT_CONFIG_SCHEMA_VERSION)
            .set_exported_at(current_epoch_secs())
            .set_source_device(QrCodeMatrix::detect_local_device_name())
            .set_client_config(bundle)
            .set_secrets(vault)
            .set_schedules(schedules)
            .set_paired_pcs(self.get_paired_pcs().get_untracked())
            .set_permission_mode(self.get_permission_policy().get_untracked().get_mode())
            .set_a2a_peers(self.get_a2a_peers().get_untracked());
        envelope.sanitized()
    }

    /// Synchronizes the live [`FullConfigTransferEnvelope`] into the thread-safe shared export slot served by `GET /api/v1/config/export`.
    fn sync_shared_config_export(&self) {
        let envelope: FullConfigTransferEnvelope = self.export_full_config_transfer_envelope();
        let Self {
            shared_config_export,
            ..
        } = self;
        if let Ok(mut guard) = shared_config_export.try_write() {
            *guard = envelope;
        }
    }

    /// Builds the active QR protocol URI and optional rendered [`QrCodeMatrix`] for the selected `qr_generator_mode` (`0` = Cross-Device Control, `1` = Full Config Overwrite).
    ///
    /// # Returns
    ///
    /// - `Result<(String, Option<QrCodeMatrix>, bool), String>` - Tuple `(uri, optional_qr_matrix, uses_lan_server)` or diagnostic error.
    pub fn build_active_qr_payload_uri(
        &self,
    ) -> Result<(String, Option<QrCodeMatrix>, bool), String> {
        let mode: usize = self.get_qr_generator_mode().get_untracked();
        let pair_uri: String = self.get_local_pair_qr_uri().get_untracked();
        if mode == QR_GEN_MODE_CONTROL {
            if pair_uri.trim().is_empty() {
                return Ok((String::new(), None, false));
            }
            if let Ok(parsed_pair) = PeerPairingPayload::from_pairing_uri(&pair_uri) {
                let unified_uri: String = parsed_pair.to_unified_pair_uri();
                let matrix: Option<QrCodeMatrix> = QrCodeMatrix::encode(&unified_uri).ok();
                return Ok((unified_uri, matrix, true));
            }
            let matrix: Option<QrCodeMatrix> = self.get_local_pair_qr_matrix().get_untracked();
            return Ok((pair_uri, matrix, true));
        }
        if !pair_uri.trim().is_empty()
            && let Ok(parsed_pair) = PeerPairingPayload::from_pairing_uri(&pair_uri)
        {
            self.sync_shared_config_export();
            let sync_payload: ConfigSyncQrPayload = ConfigSyncQrPayload::new(
                PAIR_PAYLOAD_VERSION,
                parsed_pair.get_device_id().clone(),
                parsed_pair.get_device_name().clone(),
                parsed_pair.get_endpoint_url().clone(),
                parsed_pair.get_token().clone(),
            );
            let sync_uri: String = sync_payload.to_config_sync_uri();
            let matrix: Option<QrCodeMatrix> = QrCodeMatrix::encode(&sync_uri).ok();
            return Ok((sync_uri, matrix, true));
        }
        let envelope: FullConfigTransferEnvelope = self.export_full_config_transfer_envelope();
        let inline_uri: String = PeerPairingPayload::encode_config_inline_qr_uri(&envelope)?;
        let matrix: Option<QrCodeMatrix> = if inline_uri.len() <= MAX_INLINE_QR_URI_BYTES {
            QrCodeMatrix::encode(&inline_uri).ok()
        } else {
            None
        };
        Ok((inline_uri, matrix, false))
    }

    /// Atomically overwrites ALL local configs (models, secrets, preferences, theme/scheme, locale, output level, permissions, plugins, voice, schedules, paired PCs, and A2A peers) and updates all live reactive UI signals with zero restart.
    ///
    /// # Arguments
    ///
    /// - `FullConfigTransferEnvelope` - Validated full configuration transfer envelope to apply.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on complete live overwrite and persistence or error diagnostic.
    pub fn apply_full_config_overwrite(
        &self,
        envelope: FullConfigTransferEnvelope,
    ) -> Result<(), String> {
        let clean_env: FullConfigTransferEnvelope = envelope.sanitized();
        let bundle: &ClientConfigBundle = clean_env.get_client_config();
        let vault: &SecretVaultStore = clean_env.get_secrets();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let vault_path: PathBuf = self.active_secrets_vault_path();
            AgentConfigStore::save_secret_vault(&vault_path, vault)?;
        }
        #[cfg(target_arch = "wasm32")]
        {
            if !self.is_headless_isolated() {
                web_save_secret_vault(vault)?;
            }
        }
        self.apply_reloaded_client_config_bundle(bundle);
        let perm_mode: PermissionMode = clean_env.get_permission_mode();
        if let AgentRpcResponse::PermissionState(policy) = self
            .get_engine()
            .dispatch_rpc(AgentRpcRequest::SetPermissionMode { mode: perm_mode })
        {
            let _: bool = self.get_permission_policy().set(policy);
        }
        let next_peers: Vec<PairedPcProfile> = clean_env.get_paired_pcs().clone();
        let _: bool = self.get_paired_pcs().set(next_peers);
        self.persist_paired_pcs_store();
        let next_a2a: Vec<A2aPeerProfile> = clean_env.get_a2a_peers().clone();
        if !next_a2a.is_empty() {
            let _: bool = self.get_a2a_peers().set(next_a2a);
        }
        let cfg_path: PathBuf = self.active_client_config_path();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _: (ClientConfigBundle, SecretVaultStore) =
                AgentConfigStore::save_bundle_with_vault(&cfg_path, bundle, vault)?;
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: &Path = cfg_path.as_path();
            if !self.is_headless_isolated() {
                let _: (ClientConfigBundle, SecretVaultStore) =
                    web_save_client_config_bundle(bundle)?;
            }
        }
        self.sync_pc_bridge_active_model();
        self.sync_shared_config_export();
        self.refresh_live_config_fingerprints();
        self.refresh_composer_telemetry();
        let loc: AppLocale = self.active_locale_untracked();
        let status_msg: String = t(loc, I18N_KEY_QR_STATUS_CONFIG_APPLIED).to_string();
        let _: bool = self.get_status_banner().set_if_changed(status_msg.clone());
        self.push_log(LogLevel::Info, LOG_SRC_PEER, status_msg);
        Context::notify_frame_needed();
        Ok(())
    }

    /// Parses a scanned or pasted QR payload through the unified `euv-agent://` protocol and dispatches either Remote Control Pairing or Full Config Overwrite non-blockingly.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw scanned QR URI or legacy JSON pairing payload.
    ///
    /// # Returns
    ///
    /// - `Result<QrScanDispatchOutcome, String>` - Typed dispatch outcome or crisp localized parse error without mutating local state.
    pub fn handle_scanned_qr_payload(&self, raw_qr: &str) -> Result<QrScanDispatchOutcome, String> {
        let parsed: EuvAgentQrProtocol = match PeerPairingPayload::parse_qr_protocol(raw_qr) {
            Ok(proto) => proto,
            Err(err_msg) => {
                let loc: AppLocale = self.active_locale_untracked();
                let prefix: &str = t(loc, I18N_KEY_QR_ERR_PARSE_PREFIX);
                let banner: String = format!("{prefix}: {err_msg}");
                let _: bool = self.get_status_banner().set_if_changed(banner.clone());
                self.push_log(LogLevel::Error, LOG_SRC_PEER, banner);
                return Err(err_msg);
            }
        };
        match parsed {
            EuvAgentQrProtocol::RemoteControlPair(payload) => {
                self.pair_pc_from_payload_async(payload);
                Ok(QrScanDispatchOutcome::RemotePairStarted)
            }
            EuvAgentQrProtocol::FullConfigSyncLan(payload) => {
                self.fetch_config_sync_async(payload);
                Ok(QrScanDispatchOutcome::FullConfigSyncStarted)
            }
            EuvAgentQrProtocol::FullConfigSyncInline(envelope) => {
                self.apply_full_config_overwrite(*envelope)?;
                Ok(QrScanDispatchOutcome::FullConfigOverwritten)
            }
        }
    }

    /// Synchronous native helper executing the full unified QR protocol handshake (pairing claim or LAN config export fetch) inline.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw scanned QR URI payload.
    ///
    /// # Returns
    ///
    /// - `Result<QrScanDispatchOutcome, String>` - Completed dispatch outcome or error diagnostic.
    pub fn handle_scanned_qr_payload_sync(
        &self,
        raw_qr: &str,
    ) -> Result<QrScanDispatchOutcome, String> {
        let parsed: EuvAgentQrProtocol = PeerPairingPayload::parse_qr_protocol(raw_qr)?;
        match parsed {
            EuvAgentQrProtocol::RemoteControlPair(payload) => {
                let client: PeerBridgeClient = PeerBridgeClient::new(
                    payload.get_endpoint_url().clone(),
                    payload.get_token().clone(),
                );
                let claim: RemotePairClaimResponse = client.claim_pairing()?;
                let profile: PairedPcProfile = build_paired_pc_profile_from_claim(&payload, &claim);
                let _: PairedPcProfile = self.apply_paired_pc_profile(profile);
                Ok(QrScanDispatchOutcome::RemotePairCompleted)
            }
            EuvAgentQrProtocol::FullConfigSyncLan(payload) => {
                let client: PeerBridgeClient = PeerBridgeClient::new(
                    payload.get_endpoint_url().clone(),
                    payload.get_token().clone(),
                );
                let envelope: FullConfigTransferEnvelope = client.fetch_config_export()?;
                self.apply_full_config_overwrite(envelope)?;
                Ok(QrScanDispatchOutcome::FullConfigOverwritten)
            }
            EuvAgentQrProtocol::FullConfigSyncInline(envelope) => {
                self.apply_full_config_overwrite(*envelope)?;
                Ok(QrScanDispatchOutcome::FullConfigOverwritten)
            }
        }
    }

    /// Launches a non-blocking pairing claim handshake from an already-validated [`PeerPairingPayload`].
    ///
    /// # Arguments
    ///
    /// - `PeerPairingPayload` - Parsed remote control pairing payload.
    fn pair_pc_from_payload_async(&self, payload: PeerPairingPayload) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
            {
                let Self {
                    pending_voice_rxs, ..
                } = self;
                pending_voice_rxs.borrow_mut().push(rx);
            }
            let _: bool = self.get_voice_busy().set_if_changed(true);
            let _: bool = self
                .get_status_banner()
                .set_if_changed(MSG_PAIRING_IN_PROGRESS.to_string());
            let _: JoinHandle<()> = spawn(move || {
                let client: PeerBridgeClient = PeerBridgeClient::new(
                    payload.get_endpoint_url().clone(),
                    payload.get_token().clone(),
                );
                let outcome: Result<PairedPcProfile, String> =
                    client
                        .claim_pairing()
                        .map(|claim: RemotePairClaimResponse| {
                            build_paired_pc_profile_from_claim(&payload, &claim)
                        });
                let _: Result<(), SendError<VoiceAsyncEvent>> =
                    tx.send(VoiceAsyncEvent::PairPcClaimed(outcome));
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            web_pair_pc_from_uri_async(self.clone(), payload);
        }
    }

    /// Launches a non-blocking LAN pull from `GET /api/v1/config/export` for an `euv-agent://config-sync` QR payload.
    ///
    /// # Arguments
    ///
    /// - `ConfigSyncQrPayload` - Parsed LAN configuration sync payload.
    fn fetch_config_sync_async(&self, payload: ConfigSyncQrPayload) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
            {
                let Self {
                    pending_voice_rxs, ..
                } = self;
                pending_voice_rxs.borrow_mut().push(rx);
            }
            let loc: AppLocale = self.active_locale_untracked();
            let _: bool = self.get_voice_busy().set_if_changed(true);
            let _: bool = self
                .get_status_banner()
                .set_if_changed(t(loc, I18N_KEY_QR_STATUS_CONFIG_FETCHING).to_string());
            let _: JoinHandle<()> = spawn(move || {
                let client: PeerBridgeClient = PeerBridgeClient::new(
                    payload.get_endpoint_url().clone(),
                    payload.get_token().clone(),
                );
                let outcome: Result<Box<FullConfigTransferEnvelope>, String> =
                    client.fetch_config_export().map(Box::new);
                let _: Result<(), SendError<VoiceAsyncEvent>> =
                    tx.send(VoiceAsyncEvent::ConfigSyncFetched(outcome));
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            web_fetch_config_sync_async(self.clone(), payload);
        }
    }

    /// Applies a reloaded [`ClientConfigBundle`] to ALL live reactive UI signals without writing back to disk (preventing echo loops).
    ///
    /// # Arguments
    ///
    /// - `&ClientConfigBundle` - Freshly loaded or transferred unified client configuration bundle.
    fn apply_reloaded_client_config_bundle(&self, bundle: &ClientConfigBundle) {
        let clean_bundle: ClientConfigBundle = bundle.sanitized();
        let prefs: UserPreferences = clean_bundle.get_preferences().sanitized();
        let next_scheme: DesignScheme = resolve_design_scheme_by_name(prefs.get_design_scheme());
        let next_mode: ThemeMode = if prefs.is_dark_mode() {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        self.get_theme().select_scheme(next_scheme);
        let _: bool = self.get_theme().get_mode().set_if_changed(next_mode);
        let _: bool = self
            .get_reduced_motion()
            .set_if_changed(prefs.get_reduced_motion());
        let next_locale: AppLocale = resolve_effective_locale(prefs.get_ui_locale());
        set_current_ui_locale(next_locale);
        let _: bool = self.get_active_locale().set_if_changed(next_locale);
        let auto_hide_enabled: bool = prefs.get_auto_hide_chrome_on_scroll();
        let _: bool = self.get_user_preferences().set_if_changed(prefs);
        if !auto_hide_enabled {
            self.reveal_chrome();
        }
        let next_models: ModelConfigStore = clean_bundle.get_models().clone();
        let active_model_label: String = next_models
            .active_profile()
            .map(|p: &ModelProviderProfile| p.get_model_id().clone())
            .unwrap_or_default();
        if self.get_model_store().get_untracked() != next_models {
            let _: bool = self.get_model_store().set(next_models);
        }
        if !active_model_label.is_empty() {
            let _: bool = self.get_active_model().set_if_changed(active_model_label);
        }
        let next_voice: VoiceConfig = clean_bundle.get_voice().sanitized();
        if self.get_voice_config().get_untracked() != next_voice {
            let _: bool = self.get_voice_config().set(next_voice);
        }
        self.sync_voice_engine_config_and_credentials();
        self.subagent_scheduler()
            .replace_config_store(clean_bundle.get_subagents().sanitized());
        let next_perm_mode: PermissionMode = clean_bundle.get_permission_mode();
        if !self.get_active_thread_target().get_untracked().is_remote()
            && next_perm_mode != self.get_permission_policy().get_untracked().get_mode()
            && let AgentRpcResponse::PermissionState(restored_policy) =
                self.dispatch_target_rpc(AgentRpcRequest::SetPermissionMode {
                    mode: next_perm_mode,
                })
        {
            let _: bool = self.get_permission_policy().set(restored_policy);
        }
        let next_schedules: Vec<ScheduledAgentTask> = clean_bundle.get_schedules().clone();
        if self.get_scheduled_tasks().get_untracked() != next_schedules {
            self.schedule_engine().sync_tasks(next_schedules.clone());
            let _: bool = self.get_scheduled_tasks().set(next_schedules);
        }
        let peer_cfg: &PeerClientConfig = clean_bundle.get_peer();
        let _: bool = self
            .get_host_bind_input()
            .set_if_changed(peer_cfg.get_host_bind_addr().clone());
        let _: bool = self
            .get_peer_endpoint_input()
            .set_if_changed(peer_cfg.get_remote_endpoint().clone());
        let _: bool = self
            .get_peer_token_input()
            .set_if_changed(peer_cfg.get_pairing_token_ref().clone());
        {
            let mut reg_guard: RwLockWriteGuard<'_, PluginRegistry> = self.write_plugin_registry();
            reg_guard.apply_persisted_config(clean_bundle.get_plugins());
        }
        let next_plugin_snaps: Vec<PluginStatusSnapshot> = self.read_plugin_registry().snapshots();
        let _: bool = self.get_plugin_snapshots().set(next_plugin_snaps);
        let _: usize = self
            .get_engine()
            .sync_registry_skill_packs(&self.read_plugin_registry());
        self.sync_pc_bridge_active_model();
        self.refresh_composer_telemetry();
    }

    /// Reads lightweight `(mtime_nanos, byte_size)` metadata for a single filesystem path.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Candidate configuration or telemetry file path.
    ///
    /// # Returns
    ///
    /// - `Option<(u128, u64)>` - `(modified_epoch_nanos, len_bytes)` when the file exists.
    #[cfg(not(target_arch = "wasm32"))]
    fn stat_file_fingerprint(path: &Path) -> Option<(u128, u64)> {
        let meta: fs::Metadata = fs::metadata(path).ok()?;
        let mtime_nanos: u128 = meta
            .modified()
            .ok()
            .and_then(|ts: SystemTime| ts.duration_since(UNIX_EPOCH).ok())
            .map(|dur: Duration| dur.as_nanos())
            .unwrap_or(0);
        Some((mtime_nanos, meta.len()))
    }

    /// Captures current `(mtime, size)` fingerprints for all watched local configuration and telemetry files.
    ///
    /// # Returns
    ///
    /// - `LiveConfigFingerprintMap` - Map from watched path to current `(mtime_nanos, len_bytes)`.
    #[cfg(not(target_arch = "wasm32"))]
    fn snapshot_watched_config_fingerprints(&self) -> LiveConfigFingerprintMap {
        let cfg_path: PathBuf = self.active_client_config_path();
        let secrets_path: PathBuf = self.active_secrets_vault_path();
        let paired_path: PathBuf = self.active_paired_pcs_path();
        let analytics_path: PathBuf = self.analytics_store().path();
        let a2a_path: PathBuf = self.a2a_registry().path();
        let mut paths: Vec<PathBuf> = vec![
            cfg_path.clone(),
            secrets_path,
            paired_path,
            analytics_path,
            a2a_path,
        ];
        if let Some(data_dir) = cfg_path.parent() {
            paths.push(data_dir.join(WATCH_MCP_FILE_NAME));
        }
        let ws_root: PathBuf = self.get_engine().workspace_root();
        paths.push(
            ws_root
                .join(WATCH_WORKSPACE_DOT_DIR)
                .join(WATCH_MCP_FILE_NAME),
        );
        let mut map: LiveConfigFingerprintMap = BTreeMap::new();
        for path in paths.into_iter() {
            if let Some(fp) = Self::stat_file_fingerprint(&path) {
                let _: Option<(u128, u64)> = map.insert(path, fp);
            }
        }
        map
    }

    /// Refreshes recorded filesystem fingerprints immediately after local client writes to prevent hot-reload echo loops.
    fn refresh_live_config_fingerprints(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let next_map: LiveConfigFingerprintMap = self.snapshot_watched_config_fingerprints();
            let Self {
                live_config_fingerprints,
                ..
            } = self;
            *live_config_fingerprints.borrow_mut() = next_map;
        }
    }

    /// Throttled ~500ms filesystem hot-reload check invoked on each native UI event loop tick.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one external config or analytics change was hot-reloaded live.
    pub fn poll_live_config_hot_reload_if_due(&self) -> bool {
        self.run_deferred_post_frame1_init();
        let deferred_applied: bool = self.poll_deferred_post_frame1_init();
        self.flush_debounced_threads_store();
        #[cfg(target_arch = "wasm32")]
        {
            deferred_applied
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let due: bool = {
                let Self {
                    last_config_hot_reload,
                    ..
                } = self;
                match last_config_hot_reload.get() {
                    Some(prev) => {
                        prev.elapsed() >= Duration::from_millis(LIVE_CONFIG_HOT_RELOAD_INTERVAL_MS)
                    }
                    None => true,
                }
            };
            if !due {
                return deferred_applied;
            }
            {
                let Self {
                    last_config_hot_reload,
                    ..
                } = self;
                last_config_hot_reload.set(Some(Instant::now()));
            }
            self.poll_live_config_hot_reload() || deferred_applied
        }
    }

    /// Immediately inspects watched configuration and analytics files on disk, hot-reloading any external or AI-authored mutations into live reactive UI signals with zero restart and zero page switch.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one watched file changed and updated live client state.
    pub fn poll_live_config_hot_reload(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let current_fps: LiveConfigFingerprintMap = self.snapshot_watched_config_fingerprints();
            let prev_fps: LiveConfigFingerprintMap = {
                let Self {
                    live_config_fingerprints,
                    ..
                } = self;
                if *live_config_fingerprints.borrow() == current_fps {
                    return false;
                }
                let mut guard: RefMut<'_, LiveConfigFingerprintMap> =
                    live_config_fingerprints.borrow_mut();
                let previous: LiveConfigFingerprintMap = guard.clone();
                *guard = current_fps.clone();
                previous
            };
            let cfg_path: PathBuf = self.active_client_config_path();
            let secrets_path: PathBuf = self.active_secrets_vault_path();
            let paired_path: PathBuf = self.active_paired_pcs_path();
            let analytics_path: PathBuf = self.analytics_store().path();
            let a2a_path: PathBuf = self.a2a_registry().path();
            let mut reloaded_any: bool = false;
            let cfg_cur_fp: Option<&(u128, u64)> = current_fps.get(&cfg_path);
            let cfg_prev_fp: Option<&(u128, u64)> = prev_fps.get(&cfg_path);
            let cfg_disappeared_or_empty: bool =
                cfg_prev_fp.is_some() && cfg_cur_fp.is_none_or(|(_, len): &(u128, u64)| *len == 0);
            if !cfg_disappeared_or_empty
                && (cfg_cur_fp != cfg_prev_fp
                    || current_fps.get(&secrets_path) != prev_fps.get(&secrets_path))
                && let Ok(Some((reloaded_bundle, _))) =
                    AgentConfigStore::try_load_bundle_strict(&cfg_path)
            {
                {
                    let Self {
                        persistent_paths, ..
                    } = self;
                    persistent_paths.borrow_mut().config_persist_blocked = false;
                }
                self.apply_reloaded_client_config_bundle(&reloaded_bundle);
                reloaded_any = true;
            }
            if let Some(data_dir) = cfg_path.parent() {
                let mcp_data_path: PathBuf = data_dir.join(WATCH_MCP_FILE_NAME);
                let ws_mcp_path: PathBuf = self
                    .get_engine()
                    .workspace_root()
                    .join(WATCH_WORKSPACE_DOT_DIR)
                    .join(WATCH_MCP_FILE_NAME);
                if current_fps.get(&mcp_data_path) != prev_fps.get(&mcp_data_path)
                    || current_fps.get(&ws_mcp_path) != prev_fps.get(&ws_mcp_path)
                {
                    if let AgentRpcResponse::ProgressiveState(prog) = self
                        .get_engine()
                        .dispatch_rpc(AgentRpcRequest::ScanProgressiveRules {
                            workspace_root: None,
                        })
                    {
                        let _: bool = self.get_progressive_state().set(prog);
                    }
                    reloaded_any = true;
                }
            }
            if current_fps.get(&paired_path) != prev_fps.get(&paired_path) {
                let reloaded_store: PairedPcStore = QrCodeMatrix::load_paired_pcs(&paired_path);
                let _: bool = self
                    .get_paired_pcs()
                    .set(reloaded_store.get_peers().clone());
                reloaded_any = true;
            }
            if current_fps.get(&analytics_path) != prev_fps.get(&analytics_path) {
                let _: usize = self.analytics_store().rebind_and_reload(analytics_path);
                self.refresh_analytics_snapshot();
                reloaded_any = true;
            }
            if current_fps.get(&a2a_path) != prev_fps.get(&a2a_path) {
                let reloaded_a2a: A2aPeerStore = self.a2a_registry().rebind_and_reload(a2a_path);
                let _: bool = self.get_a2a_peers().set(reloaded_a2a.get_peers().clone());
                reloaded_any = true;
            }
            if reloaded_any {
                self.sync_shared_config_export();
                Context::notify_frame_needed();
            }
            reloaded_any
        }
    }

    /// Registers a mounted `LiveEuvApp` dynamic component with the runtime engine so agents can query its state and invoke handlers.
    ///
    /// # Arguments
    ///
    /// - `&str` - Dynamic app identifier.
    /// - `&str` - Display title of the dynamic app.
    /// - `&BTreeMap<String, Value>` - Initial reactive state map.
    /// - `&BTreeMap<String, Vec<DynamicLogicOp>>` - Named sandboxed logic handlers.
    pub fn register_dynamic_app(
        &self,
        app_id: &str,
        title: &str,
        initial_state: &BTreeMap<String, Value>,
        handlers: &BTreeMap<String, Vec<DynamicLogicOp>>,
    ) {
        self.get_engine()
            .register_dynamic_app(app_id, title, initial_state, handlers);
    }

    /// Syncs the latest reactive state snapshot of a mounted `LiveEuvApp` into the runtime engine.
    ///
    /// # Arguments
    ///
    /// - `&str` - Dynamic app identifier.
    /// - `&str` - Display title.
    /// - `BTreeMap<String, Value>` - Latest reactive state map.
    pub fn sync_dynamic_app_state(
        &self,
        app_id: &str,
        title: &str,
        state: BTreeMap<String, Value>,
    ) {
        self.get_engine()
            .upsert_dynamic_app_state(app_id, title, state);
    }

    /// Updates live scroll viewport metrics for a dynamic `Scroll` container or list inside the runtime engine.
    ///
    /// # Arguments
    ///
    /// - `&str` - Dynamic app identifier.
    /// - `&str` - Display title.
    /// - `&str` - Scroll container `id` or `scroll_state_key`.
    /// - `DynamicScrollMetrics` - Latest scroll position, deltas, viewport/content dimensions, and progress.
    pub fn update_dynamic_scroll_metrics(
        &self,
        app_id: &str,
        title: &str,
        target_id: &str,
        metrics: DynamicScrollMetrics,
    ) {
        self.get_engine()
            .update_dynamic_scroll_metrics(app_id, title, target_id, metrics);
    }

    /// Records a structured dynamic UI interaction or emitted runtime event into the runtime engine.
    ///
    /// # Arguments
    ///
    /// - `&str` - Dynamic app identifier.
    /// - `&str` - Display title.
    /// - `&str` - Event type (`click`, `scroll`, `input`, `toggle`, `slider`, `select`, `tab`, `custom`, `logic_run`).
    /// - `&str` - Target element identifier or bound `state_key`.
    /// - `&str` - Human-readable label or text content of the interacted element.
    /// - `Value` - Structured JSON event payload.
    ///
    /// # Returns
    ///
    /// - `DynamicUiEventRecord` - Recorded event with monotonic sequence number.
    pub fn record_dynamic_ui_event(
        &self,
        app_id: &str,
        title: &str,
        event_type: &str,
        target_id: &str,
        target_label: &str,
        payload: Value,
    ) -> DynamicUiEventRecord {
        self.get_engine().record_dynamic_ui_event(
            app_id,
            title,
            event_type,
            target_id,
            target_label,
            payload,
        )
    }
}

/// Static associated API wrappers on `AgentClientState`.
impl AgentClientState {
    /// Builds an initialized `euv` [`App`] and [`AgentClientState`] with explicit viewport dimensions, DPR scale, and workspace root.
    ///
    /// # Arguments
    ///
    /// - `bool` - When `true`, uses deterministic `HeadlessPlatform`; otherwise uses the active native OS backend.
    /// - `RenderMode` - Initial rendering pipeline mode.
    /// - `u32` - Initial logical viewport width in pixels.
    /// - `u32` - Initial logical viewport height in pixels.
    /// - `f32` - Initial device pixel ratio (`>= 0.5`).
    /// - `PathBuf` - Active workspace root directory.
    /// - `PermissionMode` - Initial execution permission mode (`AskAlways` .. `Yolo`).
    ///
    /// # Returns
    ///
    /// - `Result<(App, AgentClientState), PlatformError>` - Mounted native app and reactive state.
    pub fn create_app_with_viewport(
        headless: bool,
        mode: RenderMode,
        logical_width: u32,
        logical_height: u32,
        initial_scale: f32,
        workspace_root: PathBuf,
        permission_mode: PermissionMode,
    ) -> Result<(App, AgentClientState), PlatformError> {
        create_agent_app_with_viewport(
            headless,
            mode,
            logical_width,
            logical_height,
            initial_scale,
            workspace_root,
            permission_mode,
        )
    }

    /// Builds an `euv` [`App`] and [`AgentClientState`] emulating an explicit Desktop or Mobile [`PlatformKind`] from `spec`.
    ///
    /// # Arguments
    ///
    /// - `AgentBootSpec` - Platform, viewport, scale, safe-area, workspace, and permission boot configuration.
    ///
    /// # Returns
    ///
    /// - `Result<(App, AgentClientState), PlatformError>` - Mounted platform-emulated app and state.
    pub fn create_app_for_platform(
        spec: AgentBootSpec,
    ) -> Result<(App, AgentClientState), PlatformError> {
        create_agent_app_for_platform(spec)
    }

    /// Builds an `euv` [`App`] and [`AgentClientState`] emulating an explicit Desktop or Mobile [`PlatformKind`] with an explicit optional `user_home` persistence directory.
    ///
    /// # Arguments
    ///
    /// - `AgentBootSpec` - Platform, viewport, scale, safe-area, workspace, and permission boot configuration.
    /// - `Option<PathBuf>` - Optional persistent user home directory (`None` isolates headless tests inside the workspace session folder).
    ///
    /// # Returns
    ///
    /// - `Result<(App, AgentClientState), PlatformError>` - Mounted platform-emulated app and state.
    pub fn create_app_for_platform_with_home(
        spec: AgentBootSpec,
        user_home: Option<PathBuf>,
    ) -> Result<(App, AgentClientState), PlatformError> {
        create_agent_app_for_platform_with_home(spec, user_home)
    }

    /// Builds an `euv` [`App`] and [`AgentClientState`] configured for a native mobile host (Android, Wear OS, iOS, or HarmonyOS).
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Active native mobile host platform identity.
    /// - `RenderMode` - Initial rendering pipeline mode (`Auto`, `Hardware`, `Hybrid`, or `Software`).
    ///
    /// # Returns
    ///
    /// - `Result<(App, AgentClientState), PlatformError>` - Mounted mobile host app and reactive state.
    pub fn create_app_for_mobile_host(
        platform: PlatformKind,
        mode: RenderMode,
    ) -> Result<(App, AgentClientState), PlatformError> {
        create_agent_app_for_mobile_host(platform, mode)
    }

    /// Drains all pending asynchronous runtime events and refreshes reactive UI state when a mobile host returns to the foreground.
    ///
    /// # Arguments
    ///
    /// - `&AgentClientState` - Shared reactive client state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when foreground resume produced reactive UI updates requiring an immediate redraw.
    #[must_use]
    pub fn on_mobile_foreground_resume(state: &AgentClientState) -> bool {
        on_mobile_foreground_resume(state)
    }

    /// Returns whether any asynchronous mobile background work (LLM streaming, voice downloads or sessions, schedules, or subagents) is currently active.
    ///
    /// # Arguments
    ///
    /// - `&AgentClientState` - Shared reactive client state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while background tasks must remain alive across background transitions.
    #[must_use]
    pub fn has_mobile_background_work(state: &AgentClientState) -> bool {
        has_mobile_background_work(state)
    }

    /// Applies a native mobile directory-picker selection onto `state`, switching the active workspace root and refreshing the Explorer tree.
    ///
    /// # Arguments
    ///
    /// - `&AgentClientState` - Shared reactive client state.
    /// - `&str` - Resolved filesystem directory path returned by the native mobile folder chooser, or empty when cancelled.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the workspace root switched cleanly.
    #[must_use]
    pub fn on_mobile_workspace_directory_picked(state: &AgentClientState, path: &str) -> bool {
        on_mobile_workspace_directory_picked(state, path)
    }

    /// Delivers a scanned QR code payload from the native mobile camera scanner onto `state`, initiating non-blocking PC pairing.
    ///
    /// # Arguments
    ///
    /// - `&AgentClientState` - Shared reactive client state.
    /// - `&str` - Raw scanned `euv-pair://v1?...` URI or JSON payload, or empty when cancelled.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a non-empty payload was accepted for pairing.
    #[must_use]
    pub fn on_mobile_qr_code_scanned(state: &AgentClientState, raw: &str) -> bool {
        on_mobile_qr_code_scanned(state, raw)
    }

    /// Relocates and hot-reloads `state` when the mobile host grants uninstall-proof shared storage access (`Documents/EuvAgent`).
    ///
    /// # Arguments
    ///
    /// - `&AgentClientState` - Shared reactive client state.
    /// - `&str` - Newly granted persistent home root path (e.g. `/storage/emulated/0/Documents/EuvAgent`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when persistent storage was relocated and hot-reloaded cleanly.
    #[must_use]
    pub fn on_mobile_persistent_storage_ready(state: &AgentClientState, path: &str) -> bool {
        on_mobile_persistent_storage_ready(state, path)
    }

    /// Runs a deterministic single-frame headless render smoke check of the agent client.
    /// The synthetic blank thread uses a fixed display timestamp so repeated boots of the same workspace produce identical frame input.
    ///
    /// # Arguments
    ///
    /// - `RenderMode` - Rendering pipeline mode to verify.
    /// - `PathBuf` - Workspace root directory.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Measured frame statistics and deterministic hash.
    pub fn run_headless_smoke(
        mode: RenderMode,
        workspace_root: PathBuf,
    ) -> Result<FrameStats, PlatformError> {
        run_headless_agent_smoke(mode, workspace_root)
    }
}
