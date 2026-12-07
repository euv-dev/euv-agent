use super::*;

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
        let (preferences_path, plugins_config_path, plugins_dir): (PathBuf, PathBuf, PathBuf) =
            if user_home.is_some() {
                (
                    default_preferences_path(),
                    default_plugins_config_path(),
                    default_plugins_dir_path(),
                )
            } else {
                let session_dir: PathBuf = workspace_root.join(HEADLESS_SESSION_CONFIG_DIR);
                (
                    session_dir.join(PREFERENCES_FILE_NAME),
                    session_dir.join(PLUGINS_CONFIG_FILE_NAME),
                    session_dir.join(PLUGINS_DIR_NAME),
                )
            };
        let initial_prefs: UserPreferences = load_user_preferences(&preferences_path);
        let initial_scheme: DesignScheme =
            resolve_design_scheme_by_name(initial_prefs.get_design_scheme());
        let initial_theme_mode: ThemeMode = if initial_prefs.is_dark_mode() {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        let theme: UiThemeState = use_theme(initial_scheme, initial_theme_mode);
        let initial_git_porcelain: String = read_workspace_git_porcelain(&workspace_root);
        let initial_git_statuses: BTreeMap<String, VscodeGitStatus> =
            parse_vscode_git_porcelain(&initial_git_porcelain);
        let engine: AgentRuntimeEngine =
            AgentRuntimeEngine::create(workspace_root.clone(), user_home, platform, mode);
        let tool_executor: SharedToolExecutor = create_shared_tool_executor(engine.clone());
        let mut registry: PluginRegistry = PluginRegistry::create(
            workspace_root,
            mode,
            plugins_config_path,
            plugins_dir,
            tool_executor,
        );
        register_all_first_party_plugins(&mut registry);
        registry.load_and_apply_persisted_config();
        let _: usize = engine.sync_registry_skill_packs(&registry);
        let initial_plugin_snapshots: Vec<PluginStatusSnapshot> = registry.snapshots();
        let plugin_registry: SharedPluginRegistry = Arc::new(Mutex::new(registry));
        let initial_tree: FileTreeNode = match engine.dispatch_rpc(AgentRpcRequest::ListDirectory {
            path: String::new(),
            max_depth: DEFAULT_TREE_MAX_DEPTH,
        }) {
            AgentRpcResponse::DirectoryTree(tree) => tree,
            _ => FileTreeNode::default(),
        };
        let initial_expanded: BTreeSet<String> = collect_default_expanded_dirs(&initial_tree);
        let initial_progressive: ProgressiveContextState =
            match engine.dispatch_rpc(AgentRpcRequest::ScanProgressiveRules {
                workspace_root: None,
            }) {
                AgentRpcResponse::ProgressiveState(state) => state,
                _ => ProgressiveContextState::new_clean(),
            };
        let initial_swarm: SwarmSession = match engine.dispatch_rpc(AgentRpcRequest::SwarmStatus) {
            AgentRpcResponse::SwarmState(session) => session,
            _ => SwarmSession::new_idle(DEFAULT_SWARM_MODEL.to_string()),
        };
        let initial_kanban: Vec<EuvKanbanColumn> = build_swarm_kanban_columns(&initial_swarm);
        let initial_policy: PermissionPolicy = PermissionPolicy::with_mode(mode);
        let initial_peer: PeerConnectionConfig = PeerConnectionConfig::new(
            DEFAULT_PEER_ENDPOINT.to_string(),
            DEFAULT_PAIRING_TOKEN.to_string(),
            false,
            None,
        );
        let model_config_path: PathBuf = default_model_config_path();
        let initial_model_store: ModelConfigStore = load_model_config_store(&model_config_path);
        let initial_active_model_label: String = initial_model_store
            .active_profile()
            .map(|p: &ModelProviderProfile| p.get_model_id().clone())
            .unwrap_or_else(|| MODEL_UNCONFIGURED_LABEL.to_string());
        let seed_profile: Option<ModelProviderProfile> =
            initial_model_store.active_profile().cloned();
        let init_form_id: String = seed_profile
            .as_ref()
            .map(|p: &ModelProviderProfile| p.get_id().clone())
            .unwrap_or_else(|| PRESET_ID_OPENAI.to_string());
        let init_form_name: String = seed_profile
            .as_ref()
            .map(|p: &ModelProviderProfile| p.get_name().clone())
            .unwrap_or_else(|| PRESET_NAME_OPENAI.to_string());
        let init_form_wire: usize = seed_profile
            .as_ref()
            .map(|p: &ModelProviderProfile| match p.get_wire_api() {
                ProviderWireApi::OpenAiChat => 0,
                ProviderWireApi::OpenAiResponses => 1,
                ProviderWireApi::AnthropicMessages => 2,
                ProviderWireApi::GeminiGenerateContent => 3,
            })
            .unwrap_or(0);
        let init_form_url: String = seed_profile
            .as_ref()
            .map(|p: &ModelProviderProfile| p.get_base_url().clone())
            .unwrap_or_else(|| PRESET_URL_OPENAI.to_string());
        let init_form_key: String = seed_profile
            .as_ref()
            .map(|p: &ModelProviderProfile| p.get_api_key().clone())
            .unwrap_or_else(|| PRESET_KEY_OPENAI.to_string());
        let init_form_model: String = seed_profile
            .as_ref()
            .map(|p: &ModelProviderProfile| p.get_model_id().clone())
            .unwrap_or_else(|| PRESET_MODEL_OPENAI.to_string());
        let init_form_max_tok: String = seed_profile
            .as_ref()
            .map(|p: &ModelProviderProfile| p.get_max_tokens().to_string())
            .unwrap_or_else(|| DEFAULT_MODEL_MAX_TOKENS.to_string());
        let init_form_temp: String = seed_profile
            .as_ref()
            .map(|p: &ModelProviderProfile| format!("{:.2}", p.get_temperature()))
            .unwrap_or_else(|| format!("{DEFAULT_MODEL_TEMPERATURE:.2}"));
        let init_form_effort: usize = seed_profile
            .as_ref()
            .map(|p: &ModelProviderProfile| match p.get_reasoning_effort() {
                ReasoningEffort::Default => 0,
                ReasoningEffort::Low => 1,
                ReasoningEffort::Medium => 2,
                ReasoningEffort::High => 3,
            })
            .unwrap_or(0);
        let init_discovered: Vec<String> = seed_profile
            .as_ref()
            .map(|p: &ModelProviderProfile| p.get_available_models().clone())
            .unwrap_or_default();
        let first_thread_id: String = format!("{DEFAULT_THREAD_ID_PREFIX}1");
        let first_thread: AgentConversationThread = AgentConversationThread::new(
            first_thread_id.clone(),
            DEFAULT_THREAD_TITLE.to_string(),
            current_runtime_timestamp(),
            Vec::new(),
            Vec::new(),
        );
        let schedule_config_path: PathBuf = default_schedule_config_path();
        let initial_schedules: Vec<ScheduledAgentTask> =
            load_scheduled_tasks(&schedule_config_path);
        let init_sched_seq: u64 = (initial_schedules.len() as u64).saturating_add(1);
        let client: Self = Self {
            theme,
            settings_modal_open: Signal::new(false),
            models_modal_open: Signal::new(false),
            model_config_path,
            model_store: Signal::new(initial_model_store),
            model_form_id: Signal::new(init_form_id),
            model_form_name: Signal::new(init_form_name),
            model_form_wire_idx: Signal::new(init_form_wire),
            model_form_base_url: Signal::new(init_form_url),
            model_form_api_key: Signal::new(init_form_key),
            model_form_model_id: Signal::new(init_form_model),
            model_form_max_tokens: Signal::new(init_form_max_tok),
            model_form_temperature: Signal::new(init_form_temp),
            model_form_effort_idx: Signal::new(init_form_effort),
            model_discovered_list: Signal::new(init_discovered),
            model_status_notice: Signal::new(String::new()),
            #[cfg(not(target_arch = "wasm32"))]
            pending_llm_rx: Rc::new(RefCell::new(None)),
            #[cfg(not(target_arch = "wasm32"))]
            llm_cancel_flag: Rc::new(RefCell::new(None)),
            #[cfg(not(target_arch = "wasm32"))]
            llm_turn_started_at: Rc::new(RefCell::new(None)),
            pending_tool_resume: Rc::new(RefCell::new(None)),
            left_pane_open: Signal::new(initial_prefs.get_default_left_pane_open()),
            right_pane_open: Signal::new(initial_prefs.get_default_right_pane_open()),
            tablet_history_drawer_open: Signal::new(false),
            mobile_files_drawer_open: Signal::new(false),
            code_modal_open: Signal::new(false),
            overlay_stack: Signal::new(Vec::new()),
            center_view: Signal::new(WorkspaceCenterView::Chat),
            code_stage_mode: Signal::new(CodeStageMode::Preview),
            mobile_pane: Signal::new(MobileWorkspacePane::Chat),
            mobile_nav_key: Signal::new(MOBILE_TAB_CHAT.to_string()),
            threads: Signal::new(vec![first_thread]),
            active_thread_id: Signal::new(first_thread_id),
            next_thread_seq: Rc::new(Cell::new(2)),
            reduced_motion: Signal::new(initial_prefs.get_reduced_motion()),
            engine,
            bridge_host: Rc::new(RefCell::new(None)),
            execution_target: Signal::new(ExecutionTarget::Local),
            host_bind_input: Signal::new(DEFAULT_BRIDGE_BIND_ADDR.to_string()),
            host_bridge_url: Signal::new(STATUS_BRIDGE_STOPPED.to_string()),
            peer_token_input: Signal::new(DEFAULT_PAIRING_TOKEN.to_string()),
            peer_endpoint_input: Signal::new(DEFAULT_PEER_ENDPOINT.to_string()),
            peer_connection: Signal::new(initial_peer),
            last_peer_event_seq: Signal::new(0),
            permission_policy: Signal::new(initial_policy),
            active_harness: Signal::new(AgentHarnessKind::Native),
            active_model: Signal::new(initial_active_model_label),
            chat_messages: Signal::new(Vec::new()),
            dynamic_blocks: Signal::new(Vec::new()),
            message_blocks: Signal::new(BTreeMap::new()),
            streaming_msg_content: Signal::new(String::new()),
            streaming_msg_author: Signal::new(CHAT_AUTHOR_CLIENT.to_string()),
            composer_draft: Signal::new(String::new()),
            composer_streaming: Signal::new(false),
            composer_telemetry: Signal::new(String::new()),
            session_total_tokens: Rc::new(Cell::new(0)),
            last_turn_elapsed_ms: Rc::new(Cell::new(0)),
            last_context_tokens: Rc::new(Cell::new(0)),
            selected_model_idx: Signal::new(0),
            status_banner: Signal::new(STATUS_READY.to_string()),
            workspace_tree: Signal::new(initial_tree),
            git_statuses: Signal::new(initial_git_statuses),
            tree_filter_query: Signal::new(String::new()),
            expanded_dirs: Signal::new(initial_expanded),
            selected_file_path: Signal::new(None),
            file_preview: Signal::new(None),
            latest_diff: Signal::new(None),
            terminal_cmd_input: Signal::new(String::new()),
            log_entries: Signal::new(Vec::new()),
            next_log_id: Rc::new(Cell::new(1)),
            progressive_state: Signal::new(initial_progressive),
            selected_skill_id: Signal::new(String::new()),
            swarm_session: Signal::new(initial_swarm),
            swarm_kanban_columns: Signal::new(initial_kanban),
            swarm_name_input: Signal::new(String::new()),
            swarm_brief_input: Signal::new(String::new()),
            swarm_tasks_input: Signal::new(String::new()),
            swarm_post_input: Signal::new(String::new()),
            swarm_ws_mode_idx: Signal::new(0),
            next_msg_seq: Rc::new(Cell::new(1)),
            schedule_config_path,
            scheduled_tasks: Signal::new(initial_schedules),
            schedule_form_name: Signal::new(String::new()),
            schedule_form_prompt: Signal::new(String::new()),
            schedule_form_interval_idx: Signal::new(1),
            next_schedule_seq: Rc::new(Cell::new(init_sched_seq)),
            plugin_registry,
            plugin_snapshots: Signal::new(initial_plugin_snapshots),
            active_plugin_view_id: Signal::new(VIEW_ID_CORE_CHAT.to_string()),
            preferences_path,
            user_preferences: Signal::new(initial_prefs),
            command_palette_open: Signal::new(false),
            command_palette_query: Signal::new(String::new()),
            plugin_filter_tab: Signal::new(0),
            plugin_search_query: Signal::new(String::new()),
            plugin_import_path_input: Signal::new(String::new()),
            plugin_import_json_input: Signal::new(String::new()),
            plugin_status_notice: Signal::new(String::new()),
            plugin_view_outputs: Signal::new(BTreeMap::new()),
        };
        client.push_log(LogLevel::Info, LOG_SRC_POLICY, STATUS_READY.to_string());
        client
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

    /// Persists the active chat messages and dynamic UI blocks back into the thread history list.
    pub fn sync_active_thread_snapshot(&self) {
        let active_id: String = self.get_active_thread_id().get_untracked();
        let messages: Vec<ChatMessageData> = self.get_chat_messages().get_untracked();
        let blocks: Vec<DynamicUiBlock> = self.get_dynamic_blocks().get_untracked();
        let msg_blocks: BTreeMap<String, Vec<DynamicUiBlock>> =
            self.get_message_blocks().get_untracked();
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
                    entry.set_title(compact);
                }
            }
            entry.set_updated_at(current_runtime_timestamp());
            entry.set_messages(messages);
            entry.set_dynamic_blocks(blocks);
            entry.set_message_blocks(msg_blocks);
        }
        let _: bool = self.get_threads().set(threads);
    }

    /// Creates a clean new conversation thread (strictly 0 built-in skills/prompts) and activates it.
    ///
    /// # Returns
    ///
    /// - `String` - Newly allocated thread identifier.
    pub fn create_new_thread(&self) -> String {
        self.clear_pending_tool_resume();
        self.sync_active_thread_snapshot();
        let seq: u64 = self.get_next_thread_seq().get();
        self.get_next_thread_seq().set(seq.saturating_add(1));
        let next_id: String = format!("{DEFAULT_THREAD_ID_PREFIX}{seq}");
        let new_thread: AgentConversationThread = AgentConversationThread::new(
            next_id.clone(),
            DEFAULT_THREAD_TITLE.to_string(),
            current_runtime_timestamp(),
            Vec::new(),
            Vec::new(),
        );
        let mut threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        threads.insert(0, new_thread);
        let _: bool = self.get_threads().set(threads);
        let _: bool = self.get_active_thread_id().set_if_changed(next_id.clone());
        let _: bool = self.get_chat_messages().set(Vec::new());
        let _: bool = self.get_dynamic_blocks().set(Vec::new());
        let _: bool = self.get_message_blocks().set(BTreeMap::new());
        let _: bool = self
            .get_streaming_msg_content()
            .set_if_changed(String::new());
        let _: bool = self
            .get_center_view()
            .set_if_changed(WorkspaceCenterView::Chat);
        let _: bool = self
            .get_mobile_pane()
            .set_if_changed(MobileWorkspacePane::Chat);
        let _: bool = self
            .get_mobile_nav_key()
            .set_if_changed(MOBILE_TAB_CHAT.to_string());
        self.close_overlay(OverlayLayer::TabletHistoryDrawer);
        next_id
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
            OverlayLayer::ModelsModal => self.get_models_modal_open(),
            OverlayLayer::CodeViewer => self.get_code_modal_open(),
            OverlayLayer::CommandPalette => self.get_command_palette_open(),
        }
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
        let stack: Vec<OverlayLayer> = self.get_overlay_stack().get();
        if stack.is_empty() {
            return true;
        }
        stack.last().copied() == Some(layer)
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
            let _: bool = self.overlay_signal(top).set_if_changed(false);
            return true;
        }
        for fallback in [
            OverlayLayer::CommandPalette,
            OverlayLayer::CodeViewer,
            OverlayLayer::ModelsModal,
            OverlayLayer::SettingsModal,
            OverlayLayer::MobileFilesDrawer,
            OverlayLayer::TabletHistoryDrawer,
        ]
        .into_iter()
        {
            if self.overlay_signal(fallback).get_untracked() {
                let _: bool = self.overlay_signal(fallback).set_if_changed(false);
                return true;
            }
        }
        false
    }

    /// Switches the workspace to an existing conversation thread from the left history list.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    pub fn select_thread(&self, thread_id: &str) {
        let current_thread_id: String = self.get_active_thread_id().get_untracked();
        if current_thread_id.as_str() != thread_id {
            self.clear_pending_tool_resume();
        }
        self.sync_active_thread_snapshot();
        let threads: Vec<AgentConversationThread> = self.get_threads().get_untracked();
        if let Some(target) = threads
            .iter()
            .find(|item: &&AgentConversationThread| item.get_id().as_str() == thread_id)
        {
            let _: bool = self
                .get_active_thread_id()
                .set_if_changed(target.get_id().clone());
            let _: bool = self.get_chat_messages().set(target.get_messages().clone());
            let _: bool = self
                .get_dynamic_blocks()
                .set(target.get_dynamic_blocks().clone());
            let _: bool = self
                .get_message_blocks()
                .set(target.get_message_blocks().clone());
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
        }
    }

    /// Switches the active center workbench view and keeps mobile navigation synchronized.
    ///
    /// # Arguments
    ///
    /// - `WorkspaceCenterView` - Target center workbench view.
    pub fn switch_center_view(&self, view: WorkspaceCenterView) {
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
        let _: bool = self
            .get_model_form_api_key()
            .set_if_changed(preset.get_api_key_template().clone());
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

    /// Loads an existing saved [`ModelProviderProfile`] into the Model Configuration editor form.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Saved profile to inspect or edit.
    pub fn load_profile_into_form(&self, profile: &ModelProviderProfile) {
        let wire_idx: usize = match profile.get_wire_api() {
            ProviderWireApi::OpenAiChat => 0,
            ProviderWireApi::OpenAiResponses => 1,
            ProviderWireApi::AnthropicMessages => 2,
            ProviderWireApi::GeminiGenerateContent => 3,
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
    }

    /// Synchronizes `active_model` and `selected_model_idx` signals from `store` and persists to disk.
    ///
    /// # Arguments
    ///
    /// - `ModelConfigStore` - Updated model configuration store.
    fn commit_model_store(&self, store: ModelConfigStore) {
        if let Err(err_msg) = save_model_config_store(self.get_model_config_path(), &store) {
            self.push_log(LogLevel::Error, LOG_SRC_MODEL, err_msg);
        }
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

    /// Deletes a saved custom model profile by ID and persists the updated configuration store.
    ///
    /// # Arguments
    ///
    /// - `&str` - Profile ID to remove.
    pub fn delete_model_profile(&self, profile_id: &str) {
        let mut store: ModelConfigStore = self.get_model_store().get_untracked();
        if store.remove_profile(profile_id) {
            self.commit_model_store(store);
            let _: bool = self
                .get_model_status_notice()
                .set_if_changed(format!("Deleted model profile `{profile_id}`."));
        }
    }

    /// Queries the upstream provider `/models` endpoint using current form inputs and populates selectable model chips.
    pub fn fetch_models_from_form(&self) {
        let profile: ModelProviderProfile = self.draft_profile_from_form();
        match fetch_provider_models(&profile) {
            Ok(models) => {
                let count: usize = models.len();
                let _: bool = self.get_model_discovered_list().set(models);
                let msg: String = format!(
                    "Fetched {count} model(s) from {}. Click any model chip below to select it.",
                    profile.normalized_base_url()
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
        }
    }

    /// Tests connectivity and authentication against the current form's custom provider endpoint.
    pub fn test_connection_from_form(&self) {
        let profile: ModelProviderProfile = self.draft_profile_from_form();
        let probe: ModelConnectionTestResult = test_provider_connection(&profile);
        let msg: String = probe.get_message().clone();
        let _: bool = self.get_model_status_notice().set_if_changed(msg.clone());
        let level: LogLevel = if probe.get_ok() {
            LogLevel::Info
        } else {
            LogLevel::Error
        };
        self.push_log(level, LOG_SRC_MODEL, msg);
    }

    /// Imports custom model providers discovered in local `~/.codex/config.toml`, `~/.config/opencode/opencode.json`, and `~/.cline/data/settings/providers.json`.
    pub fn import_local_agent_configs(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        let home_dir: Option<PathBuf> = env::var("HOME")
            .or_else(|_: env::VarError| env::var("USERPROFILE"))
            .ok()
            .map(PathBuf::from);
        #[cfg(target_arch = "wasm32")]
        let home_dir: Option<PathBuf> = None;
        let Some(home) = home_dir else {
            let _: bool = self.get_model_status_notice().set_if_changed(
                "Unable to locate user home directory for config import.".to_string(),
            );
            return;
        };
        let discovered: Vec<ModelProviderProfile> = import_external_agent_model_configs(&home);
        if discovered.is_empty() {
            let _: bool = self.get_model_status_notice().set_if_changed(
                "No custom providers found in ~/.codex, ~/.config/opencode, or ~/.cline."
                    .to_string(),
            );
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

    /// Signals cooperative cancellation to any active streaming LLM agent turn.
    pub fn cancel_active_llm_turn(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                llm_cancel_flag, ..
            } = self;
            if let Some(flag) = llm_cancel_flag.borrow().as_ref() {
                flag.store(true, Ordering::Release);
                let _: bool = self
                    .get_status_banner()
                    .set_if_changed("Stopping active stream…".to_string());
            }
        }
    }

    /// Returns live elapsed milliseconds for the currently streaming LLM turn (`0` when idle or on WebAssembly).
    ///
    /// # Returns
    ///
    /// - `u64` - Active stream elapsed milliseconds.
    #[must_use]
    fn active_stream_elapsed_ms(&self) -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                llm_turn_started_at,
                ..
            } = self;
            llm_turn_started_at
                .borrow()
                .map(|started: Instant| started.elapsed().as_millis() as u64)
                .unwrap_or(0)
        }
        #[cfg(target_arch = "wasm32")]
        {
            0
        }
    }

    /// Polls any in-flight background streaming LLM agent turn, incrementally appending SSE Markdown deltas and finalizing completed turns on the UI thread.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when streaming deltas or turn completion updated UI state.
    pub fn poll_pending_llm_turn(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                pending_llm_rx,
                llm_cancel_flag,
                llm_turn_started_at,
                ..
            } = self;
            let mut delta_buf: String = String::new();
            let mut tool_notice: Option<String> = None;
            let mut completed_outcome: Option<LlmTurnOutcome> = None;
            {
                let mut guard: RefMut<'_, Option<Receiver<LlmStreamEvent>>> =
                    pending_llm_rx.borrow_mut();
                if let Some(rx) = guard.as_ref() {
                    loop {
                        match rx.try_recv() {
                            Ok(LlmStreamEvent::Delta(chunk)) => {
                                delta_buf.push_str(&chunk);
                            }
                            Ok(LlmStreamEvent::ToolStarted(tool_name)) => {
                                tool_notice = Some(tool_name);
                            }
                            Ok(LlmStreamEvent::Completed(outcome)) => {
                                completed_outcome = Some(outcome);
                                break;
                            }
                            Err(TryRecvError::Empty) => break,
                            Err(TryRecvError::Disconnected) => {
                                completed_outcome = Some(Err(
                                    "LLM worker thread disconnected unexpectedly.".to_string(),
                                ));
                                break;
                            }
                        }
                    }
                }
                if completed_outcome.is_some() {
                    *guard = None;
                }
            }
            if let Some(tool_name) = tool_notice {
                let _: bool = self
                    .get_status_banner()
                    .set_if_changed(format!("Running tool `{tool_name}`…"));
            }
            let Some(turn_result) = completed_outcome else {
                if !delta_buf.is_empty() {
                    let mut current_buf: String = self.get_streaming_msg_content().get_untracked();
                    current_buf.push_str(&delta_buf);
                    let _: bool = self.get_streaming_msg_content().set(current_buf);
                    self.refresh_composer_telemetry();
                    return true;
                }
                if self.get_composer_streaming().get_untracked() {
                    self.refresh_composer_telemetry();
                }
                return false;
            };
            *llm_cancel_flag.borrow_mut() = None;
            *llm_turn_started_at.borrow_mut() = None;
            let _: bool = self
                .get_streaming_msg_content()
                .set_if_changed(String::new());
            let _: bool = self.get_composer_streaming().set_if_changed(false);
            match turn_result {
                Ok(turn) => {
                    if !turn.get_pending_approvals().is_empty() {
                        let active_thread_id: String = self.get_active_thread_id().get_untracked();
                        let resume_state: PendingToolResumeState = PendingToolResumeState::new(
                            active_thread_id,
                            turn.get_suspended_convo().clone(),
                            turn.get_pending_approvals().clone(),
                        );
                        let Self {
                            pending_tool_resume,
                            ..
                        } = self;
                        let _: Option<PendingToolResumeState> =
                            pending_tool_resume.replace(Some(resume_state));
                    } else {
                        self.clear_pending_tool_resume();
                    }
                    let mut extra_blocks: Vec<DynamicUiBlock> = Vec::new();
                    for pending in turn.get_pending_approvals().iter() {
                        extra_blocks.push(DynamicUiBlock::ApprovalGate {
                            approval_id: pending.get_approval_id().clone(),
                            title: GATE_TITLE_APPROVAL.to_string(),
                            command_or_path: pending.get_command_or_path().clone(),
                            risk_summary: pending.get_reason().clone(),
                            allow_yolo_shortcut: true,
                        });
                    }
                    let author: String = turn.get_model_id().clone();
                    let body: String = if turn.get_assistant_markdown().trim().is_empty() {
                        if let Some(first_pending) = turn.get_pending_approvals().first() {
                            if turn.get_pending_approvals().len() == 1 {
                                format!(
                                    "Awaiting permission approval to run `{}`.",
                                    first_pending.get_command_or_path()
                                )
                            } else {
                                format!(
                                    "Awaiting permission approval for {} pending operation(s).",
                                    turn.get_pending_approvals().len()
                                )
                            }
                        } else {
                            format!("Completed {} tool call(s).", turn.get_tool_calls_executed())
                        }
                    } else {
                        turn.get_assistant_markdown().clone()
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
                    self.get_last_turn_elapsed_ms().set(turn.get_elapsed_ms());
                    self.get_session_total_tokens().set(
                        self.get_session_total_tokens()
                            .get()
                            .saturating_add(turn_tokens),
                    );
                    self.get_last_context_tokens().set(turn_tokens);
                    self.push_chat_turn_with_usage(
                        ChatRole::Assistant,
                        &author,
                        body,
                        extra_blocks,
                        Some(usage_label),
                    );
                    self.push_log(
                        LogLevel::Info,
                        LOG_SRC_MODEL,
                        format!(
                            "Model {} responded in {}ms ({} tools, {} in / {} out tok)",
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
                }
                Err(err_msg) => {
                    let err_block: DynamicUiBlock = DynamicUiBlock::Callout {
                        title: MSG_LLM_ERROR_TITLE.to_string(),
                        description: err_msg.clone(),
                        tone: DynamicTone::Destructive,
                    };
                    self.push_chat_turn(
                        ChatRole::Assistant,
                        CHAT_AUTHOR_CLIENT,
                        format!("Model request error: {err_msg}"),
                        vec![err_block],
                    );
                    self.push_log(LogLevel::Error, LOG_SRC_MODEL, err_msg);
                }
            }
            true
        }
    }

    /// Toggles Light and Dark theme modes cleanly in place and persists to user preferences.
    pub fn toggle_theme_mode(&self) {
        self.get_theme().toggle_mode();
        let next_mode: ThemeMode = self.get_theme().get_mode().get_untracked();
        let mut prefs: UserPreferences = self.get_user_preferences().get_untracked();
        let mode_str: &str = if next_mode == ThemeMode::Dark {
            THEME_MODE_DARK
        } else {
            DEFAULT_THEME_MODE
        };
        let _: &mut UserPreferences = prefs.set_theme_mode(mode_str.to_string());
        let clean: UserPreferences = prefs.sanitized();
        let _: bool = self.get_user_preferences().set_if_changed(clean.clone());
        let _: Result<(), String> = save_user_preferences(self.get_preferences_path(), &clean);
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
        let _: bool = self.get_user_preferences().set_if_changed(clean.clone());
        let _: Result<(), String> = save_user_preferences(self.get_preferences_path(), &clean);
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
            current_runtime_timestamp(),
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

    /// Resolves the approximate context window token limit for the active model.
    ///
    /// # Returns
    ///
    /// - `u64` - Context window size in tokens.
    #[must_use]
    fn active_context_window_tokens(&self) -> u64 {
        let model_lower: String = self.get_active_model().get_untracked().to_ascii_lowercase();
        if model_lower.contains("gemini") {
            1_000_000
        } else if model_lower.contains("claude") {
            200_000
        } else {
            128_000
        }
    }

    /// Recomputes and updates `composer_telemetry` displayed directly to the left of the Send button.
    pub fn refresh_composer_telemetry(&self) {
        let messages: Vec<ChatMessageData> = self.get_chat_messages().get_untracked();
        let streaming: bool = self.get_composer_streaming().get_untracked();
        let stream_buf: String = self.get_streaming_msg_content().get_untracked();
        let stream_est: u64 = if streaming {
            Self::estimate_text_tokens(stream_buf.as_str())
        } else {
            0
        };
        let est_ctx: u64 = messages
            .iter()
            .map(|m: &ChatMessageData| Self::estimate_text_tokens(m.get_content().as_str()))
            .sum::<u64>()
            .saturating_add(stream_est);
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
        if !streaming && messages.is_empty() && total_tokens == 0 && elapsed_ms == 0 {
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
        let seq: u64 = self.get_next_msg_seq().get();
        self.get_next_msg_seq().set(seq.saturating_add(1));
        let msg_id: String = format!("turn-{seq}");
        let parsed: ParsedAiResponse = parse_ai_response_segments(&content);
        let mut turn_blocks: Vec<DynamicUiBlock> = Vec::new();
        for seg in parsed.get_segments().iter() {
            if let ParsedResponseSegment::UiBlock(block) = seg {
                turn_blocks.push(block.clone());
            }
        }
        for block in extra_blocks.into_iter() {
            if validate_dynamic_ui_block(&block).is_ok() {
                turn_blocks.push(block);
            }
        }
        if !turn_blocks.is_empty() {
            let mut blocks: Vec<DynamicUiBlock> = self.get_dynamic_blocks().get_untracked();
            blocks.extend(turn_blocks.iter().cloned());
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
        let usage_text: String = token_usage_override.unwrap_or_else(|| {
            let est: u64 = Self::estimate_text_tokens(content.as_str());
            if est > 0 {
                format!("~{} tok", Self::format_compact_tokens(est))
            } else {
                String::new()
            }
        });
        let mut msg: ChatMessageData = ChatMessageData::new(
            msg_id,
            role,
            author.to_string(),
            current_runtime_timestamp(),
            content,
        );
        let _: &mut ChatMessageData = msg.set_token_usage(usage_text);
        let mut messages: Vec<ChatMessageData> = self.get_chat_messages().get_untracked();
        messages.push(msg);
        let _: bool = self.get_chat_messages().set(messages);
        self.refresh_composer_telemetry();
        self.sync_active_thread_snapshot();
    }

    /// Switches permission mode (including YOLO) on the active Local or Remote Peer target.
    ///
    /// # Arguments
    ///
    /// - `PermissionMode` - Next permission posture.
    pub fn set_permission_mode(&self, mode: PermissionMode) {
        let resp: AgentRpcResponse =
            self.dispatch_target_rpc(AgentRpcRequest::SetPermissionMode { mode });
        match resp {
            AgentRpcResponse::PermissionState(policy) => {
                let _: bool = self.get_permission_policy().set(policy);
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

    /// Returns a cloned snapshot of any suspended LLM tool turn currently awaiting permission approval.
    ///
    /// # Returns
    ///
    /// - `Option<PendingToolResumeState>` - Active suspended tool turn, if any.
    #[must_use]
    pub fn pending_tool_resume_snapshot(&self) -> Option<PendingToolResumeState> {
        let Self {
            pending_tool_resume,
            ..
        } = self;
        pending_tool_resume.borrow().clone()
    }

    /// Clears any suspended LLM tool turn waiting on permission approvals.
    fn clear_pending_tool_resume(&self) {
        let Self {
            pending_tool_resume,
            ..
        } = self;
        let _: Option<PendingToolResumeState> = pending_tool_resume.replace(None);
    }

    /// Appends a resolved approval's structured tool result to the suspended LLM turn and returns the complete resumed history once all pending approvals from that step are resolved.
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
        let Self {
            pending_tool_resume,
            ..
        } = self;
        let mut state: PendingToolResumeState = pending_tool_resume.replace(None)?;
        let maybe_pos: Option<usize> = state
            .get_pending()
            .iter()
            .position(|item: &LlmPendingApproval| item.get_approval_id().as_str() == approval_id);
        let Some(pos) = maybe_pos else {
            let _: Option<PendingToolResumeState> = pending_tool_resume.replace(Some(state));
            return None;
        };
        let matched: LlmPendingApproval = state.get_mut_pending().remove(pos);
        let mut tool_msg: LlmChatMessage =
            LlmChatMessage::new(LlmMessageRole::Tool, tool_result_json);
        tool_msg.set_tool_call_id(matched.get_tool_call_id().clone());
        tool_msg.set_tool_name(matched.get_tool_name().clone());
        state.get_mut_convo().push(tool_msg);
        if state.get_pending().is_empty() {
            align_trailing_tool_results_to_assistant(state.get_mut_convo());
            return Some(state.get_convo().clone());
        }
        let _: Option<PendingToolResumeState> = pending_tool_resume.replace(Some(state));
        None
    }

    /// Resolves a pending gated approval request and refreshes workspace/policy state.
    ///
    /// # Arguments
    ///
    /// - `&str` - Pending approval identifier.
    /// - `bool` - `true` to approve and execute, `false` to deny.
    /// - `bool` - When `true`, also switches the active target into YOLO mode.
    pub fn resolve_approval(&self, approval_id: &str, approve: bool, switch_to_yolo: bool) {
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
        for list in per_msg.values_mut() {
            list.retain(|b: &DynamicUiBlock| match b {
                DynamicUiBlock::ApprovalGate {
                    approval_id: bid, ..
                } => bid.as_str() != approval_id,
                _ => true,
            });
        }
        per_msg.retain(|_: &String, list: &mut Vec<DynamicUiBlock>| !list.is_empty());
        let _: bool = self.get_message_blocks().set(per_msg);
        let resp: AgentRpcResponse = self.dispatch_target_rpc(AgentRpcRequest::ResolveApproval {
            approval_id: approval_id.to_string(),
            approve,
            switch_to_yolo,
        });
        let mut tool_result_json: Option<String> = None;
        match resp {
            AgentRpcResponse::CommandResult(outcome) => {
                self.record_command_outcome(&outcome);
                tool_result_json = Some(if approve {
                    format_command_outcome_tool_json(&outcome)
                } else {
                    format_approval_denied_tool_json()
                });
            }
            AgentRpcResponse::FileWriteResult(outcome) => {
                let _: bool = self.get_latest_diff().set(Some(outcome.get_diff().clone()));
                self.push_log(
                    LogLevel::Info,
                    LOG_SRC_EXEC,
                    format!(
                        "Approved write {} ({} bytes)",
                        outcome.get_rel_path(),
                        outcome.get_bytes_written()
                    ),
                );
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!(
                        "Approved write to `{}` ({} bytes).",
                        outcome.get_rel_path(),
                        outcome.get_bytes_written()
                    ),
                    Vec::new(),
                );
                tool_result_json = Some(if approve {
                    format_file_write_outcome_tool_json(&outcome)
                } else {
                    format_approval_denied_tool_json()
                });
            }
            AgentRpcResponse::Error { code, message } => {
                self.push_log(LogLevel::Warn, LOG_SRC_POLICY, message.clone());
                if !approve {
                    self.push_chat_turn(
                        ChatRole::Assistant,
                        CHAT_AUTHOR_CLIENT,
                        format!("Denied pending action `{approval_id}`."),
                        Vec::new(),
                    );
                    tool_result_json = Some(format_approval_denied_tool_json());
                } else {
                    tool_result_json = Some(format_tool_error_json(&code, &message));
                }
            }
            _ => {}
        }
        if approve && switch_to_yolo {
            self.set_permission_mode(PermissionMode::Yolo);
        } else {
            let cur_mode: PermissionMode = self.get_permission_policy().get_untracked().get_mode();
            let _: AgentRpcResponse =
                self.dispatch_target_rpc(AgentRpcRequest::SetPermissionMode { mode: cur_mode });
        }
        self.refresh_workspace_tree();
        self.sync_active_thread_snapshot();
        if let Some(json_payload) = tool_result_json
            && let Some(resumed_convo) =
                self.apply_resolved_approval_to_pending_turn(approval_id, json_payload)
        {
            self.spawn_llm_turn_with_exact_history(resumed_convo);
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
        let porcelain: String = read_workspace_git_porcelain(&ws_root);
        let statuses: BTreeMap<String, VscodeGitStatus> = parse_vscode_git_porcelain(&porcelain);
        let _: bool = self.get_git_statuses().set(statuses);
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
            "sh" | "bash" | "zsh" => "bash",
            "ts" | "tsx" => "typescript",
            "js" | "mjs" | "jsx" => "javascript",
            "json" | "jsonc" => "json",
            "toml" => "toml",
            "yaml" | "yml" => "yaml",
            "css" => "css",
            "html" | "htm" => "html",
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
        let diff: FileDiffPayload =
            compute_workspace_git_diff(Path::new(&ws_root_str), &rel_path, preview.get_content());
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
                self.record_command_outcome(&outcome);
            }
            AgentRpcResponse::Error { message, .. } => {
                self.push_log(LogLevel::Error, LOG_SRC_EXEC, message);
            }
            _ => {}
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
                let _: bool = self.get_progressive_state().set(state);
                let _: bool = self
                    .get_selected_skill_id()
                    .set_if_changed(skill_id.to_string());
                self.push_log(
                    LogLevel::Info,
                    LOG_SRC_PROGRESSIVE,
                    format!("Loaded Tier 1 skill `{skill_id}`"),
                );
            }
            AgentRpcResponse::Error { message, .. } => {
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
        let Self { bridge_host, .. } = self;
        let server: PeerBridgeServer =
            PeerBridgeServer::start(bind_addr, token, self.get_engine().clone())?;
        let endpoint: String = server.endpoint_url();
        *bridge_host.borrow_mut() = Some(server);
        let _: bool = self.get_host_bridge_url().set_if_changed(endpoint.clone());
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
        self.push_log(
            LogLevel::Info,
            LOG_SRC_PEER,
            STATUS_BRIDGE_STOPPED.to_string(),
        );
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
        let client: PeerBridgeClient = PeerBridgeClient::new(
            endpoint_url.trim().to_string(),
            auth_token.trim().to_string(),
        );
        let resp: AgentRpcResponse = client.call(&AgentRpcRequest::GetDeviceInfo)?;
        match resp {
            AgentRpcResponse::DeviceInfo(info) => {
                let conn: PeerConnectionConfig = PeerConnectionConfig::new(
                    endpoint_url.trim().to_string(),
                    auth_token.trim().to_string(),
                    true,
                    Some(info.clone()),
                );
                let _: bool = self.get_peer_connection().set(conn);
                let _: bool = self
                    .get_execution_target()
                    .set_if_changed(ExecutionTarget::RemotePeer);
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

    /// Polls incremental peer synchronization events when connected to a remote peer.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of newly received sync events.
    pub fn poll_remote_events(&self) -> usize {
        let conn: PeerConnectionConfig = self.get_peer_connection().get_untracked();
        if !conn.get_connected() {
            return 0;
        }
        let cursor: u64 = self.get_last_peer_event_seq().get_untracked();
        let client: PeerBridgeClient = PeerBridgeClient::new(
            conn.get_endpoint_url().clone(),
            conn.get_auth_token().clone(),
        );
        let Ok(AgentRpcResponse::Events { items }) =
            client.call(&AgentRpcRequest::PollEvents { after_seq: cursor })
        else {
            return 0;
        };
        let count: usize = items.len();
        for ev in items.into_iter() {
            let _: bool = self.get_last_peer_event_seq().set_if_changed(ev.get_seq());
            self.push_log(
                LogLevel::Info,
                LOG_SRC_PEER,
                format!("[{}] {}", ev.get_origin_device(), ev.get_summary()),
            );
        }
        count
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
        self.push_chat_turn(
            ChatRole::User,
            CHAT_AUTHOR_USER,
            trimmed.to_string(),
            Vec::new(),
        );
        if trimmed.starts_with('/') && self.dispatch_plugin_command(trimmed) {
            return;
        }
        match parse_agent_command(trimmed) {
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
                self.push_overlay(OverlayLayer::ModelsModal);
            }
            AgentCommand::Effort(maybe_effort) => {
                let label: String = maybe_effort.unwrap_or_else(|| DEFAULT_SWARM_MODEL.to_string());
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!("Reasoning effort configured: `{label}`."),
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
            AgentCommand::Compact => {
                let mut msgs: Vec<ChatMessageData> = self.get_chat_messages().get_untracked();
                if msgs.len() > 6 {
                    let drop_n: usize = msgs.len() - 6;
                    let _: Vec<ChatMessageData> = msgs.drain(0..drop_n).collect();
                    let _: bool = self.get_chat_messages().set(msgs);
                }
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    MSG_COMPACT_DONE.to_string(),
                    Vec::new(),
                );
            }
            AgentCommand::Clear => {
                self.clear_pending_tool_resume();
                let _: bool = self.get_chat_messages().set(Vec::new());
                let _: bool = self.get_dynamic_blocks().set(Vec::new());
                let _: bool = self.get_message_blocks().set(BTreeMap::new());
                let _: bool = self
                    .get_streaming_msg_content()
                    .set_if_changed(String::new());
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
                    search_workspace_text(&root, &query, 40).unwrap_or_default();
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
                self.push_overlay(OverlayLayer::SettingsModal);
            }
            AgentCommand::Theme(maybe_mode) => {
                let next_mode: ThemeMode = match maybe_mode.as_deref() {
                    Some(raw) if raw.eq_ignore_ascii_case(THEME_WORD_LIGHT) => ThemeMode::Light,
                    Some(raw) if raw.eq_ignore_ascii_case(THEME_WORD_DARK) => ThemeMode::Dark,
                    _ => match self.get_theme().get_mode().get_untracked() {
                        ThemeMode::Light => ThemeMode::Dark,
                        ThemeMode::Dark => ThemeMode::Light,
                    },
                };
                let _: bool = self.get_theme().get_mode().set_if_changed(next_mode);
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!("Switched UI theme to **{next_mode:?}**."),
                    Vec::new(),
                );
            }
            AgentCommand::Help => {
                let catalog: Vec<CommandCatalogItem> = default_command_catalog();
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
                let store: ModelConfigStore = self.get_model_store().get_untracked();
                if store.active_profile().is_none() {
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
                self.clear_pending_tool_resume();
                self.spawn_llm_turn_from_history(&prompt_text);
            }
        }
    }

    /// Dispatches an asynchronous LLM agent turn using the active model profile and current chat history.
    ///
    /// # Arguments
    ///
    /// - `&str` - Fallback user instruction appended when history is empty or ends with an assistant turn.
    fn spawn_llm_turn_from_history(&self, fallback_prompt: &str) {
        let mut llm_history: Vec<LlmChatMessage> = self
            .get_chat_messages()
            .get_untracked()
            .iter()
            .filter_map(|msg: &ChatMessageData| match msg.get_role() {
                ChatRole::User => Some(LlmChatMessage::new(
                    LlmMessageRole::User,
                    msg.get_content().clone(),
                )),
                ChatRole::Assistant => Some(LlmChatMessage::new(
                    LlmMessageRole::Assistant,
                    msg.get_content().clone(),
                )),
                ChatRole::System => None,
            })
            .collect();
        if llm_history.is_empty()
            || llm_history
                .last()
                .is_some_and(|m: &LlmChatMessage| m.get_role() != LlmMessageRole::User)
        {
            llm_history.push(LlmChatMessage::new(
                LlmMessageRole::User,
                fallback_prompt.to_string(),
            ));
        }
        self.spawn_llm_turn_with_exact_history(llm_history);
    }

    /// Dispatches an asynchronous LLM agent turn with an exact protocol-level message sequence (preserving `Assistant(tool_calls)` and `Tool` results).
    ///
    /// # Arguments
    ///
    /// - `Vec<LlmChatMessage>` - Exact protocol-level conversation messages to send to the active model provider.
    fn spawn_llm_turn_with_exact_history(&self, llm_history: Vec<LlmChatMessage>) {
        let store: ModelConfigStore = self.get_model_store().get_untracked();
        let Some(profile) = store.active_profile().cloned() else {
            return;
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (tx, rx): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
            let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
            let Self {
                pending_llm_rx,
                llm_cancel_flag,
                llm_turn_started_at,
                ..
            } = self;
            *pending_llm_rx.borrow_mut() = Some(rx);
            *llm_cancel_flag.borrow_mut() = Some(Arc::clone(&cancel_flag));
            *llm_turn_started_at.borrow_mut() = Some(Instant::now());
            let model_label: String = profile.get_model_id().clone();
            let _: bool = self
                .get_streaming_msg_author()
                .set_if_changed(model_label.clone());
            let _: bool = self
                .get_streaming_msg_content()
                .set_if_changed(String::new());
            let _: bool = self.get_composer_streaming().set_if_changed(true);
            self.refresh_composer_telemetry();
            let bg_engine: AgentRuntimeEngine = self.get_engine().clone();
            let Self {
                plugin_registry, ..
            } = self;
            let bg_registry: SharedPluginRegistry = Arc::clone(plugin_registry);
            let active_plugin_tools: Vec<PluginToolSpec> = match plugin_registry.lock() {
                Ok(guard) => guard
                    .active_tools()
                    .into_iter()
                    .map(|(_, spec): (String, PluginToolSpec)| spec)
                    .collect(),
                Err(_) => Vec::new(),
            };
            let prefs_snap: UserPreferences = self.get_user_preferences().get_untracked();
            let persona_trimmed: String = prefs_snap.get_custom_system_persona().trim().to_string();
            let custom_persona: Option<String> = if persona_trimmed.is_empty() {
                None
            } else {
                Some(persona_trimmed)
            };
            self.push_log(
                LogLevel::Info,
                LOG_SRC_MODEL,
                format!(
                    "Dispatching streaming agent turn to {} ({} · {})",
                    profile.get_name(),
                    model_label,
                    profile.get_wire_api().display_label()
                ),
            );
            let _: JoinHandle<()> = spawn(move || {
                let tx_stream: Sender<LlmStreamEvent> = tx.clone();
                let res: LlmTurnOutcome = run_agent_turn_streaming_with_plugins(
                    &bg_engine,
                    &profile,
                    &llm_history,
                    (&active_plugin_tools, custom_persona.as_deref()),
                    &cancel_flag,
                    move |ev: LlmStreamEvent| {
                        let _: Result<(), _> = tx_stream.send(ev);
                    },
                    move |req: &PluginToolCallRequest| -> Option<PluginToolCallResult> {
                        match bg_registry.lock() {
                            Ok(mut guard) => guard.dispatch_tool_call(req),
                            Err(_) => None,
                        }
                    },
                );
                let _: Result<(), _> = tx.send(LlmStreamEvent::Completed(res));
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: &ModelProviderProfile = &profile;
            let _: Vec<LlmChatMessage> = llm_history;
            self.push_chat_turn(
                ChatRole::Assistant,
                CHAT_AUTHOR_CLIENT,
                ERR_WASM_LLM_UNSUPPORTED.to_string(),
                Vec::new(),
            );
        }
    }

    /// Records a [`CommandExecutionOutcome`] into the log viewer, chat thread, and interactive ApprovalGate if gated.
    ///
    /// # Arguments
    ///
    /// - `&CommandExecutionOutcome` - Command outcome returned by local or remote execution.
    fn record_command_outcome(&self, outcome: &CommandExecutionOutcome) {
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
        let preview_text: String = if !outcome.get_stdout().trim().is_empty() {
            outcome.get_stdout().clone()
        } else {
            outcome.get_stderr().clone()
        };
        if !preview_text.trim().is_empty() {
            let block: DynamicUiBlock = DynamicUiBlock::CodePreview {
                title: format!(
                    "$ {} (exit {})",
                    outcome.get_command(),
                    outcome.get_exit_code()
                ),
                filename: outcome.get_cwd().clone(),
                language: LANG_BASH.to_string(),
                code: preview_text,
                highlight_lines: Vec::new(),
            };
            self.push_chat_turn(
                ChatRole::Assistant,
                CHAT_AUTHOR_CLIENT,
                format!(
                    "Command `{}` exited with `{}` in {}ms.",
                    outcome.get_command(),
                    outcome.get_exit_code(),
                    outcome.get_duration_ms()
                ),
                vec![block],
            );
        }
    }

    /// Emits a native interactive `DynamicUiBlock::ApprovalGate` into the chat stream so PC or Mobile users can approve or promote to YOLO in one click.
    ///
    /// # Arguments
    ///
    /// - `&str` - Pending approval identifier.
    /// - `&str` - Command string or target file path.
    /// - `&str` - Policy rationale caption.
    fn emit_approval_gate_block(&self, approval_id: &str, target: &str, reason: &str) {
        let gate: DynamicUiBlock = DynamicUiBlock::ApprovalGate {
            approval_id: approval_id.to_string(),
            title: GATE_TITLE_APPROVAL.to_string(),
            command_or_path: target.to_string(),
            risk_summary: reason.to_string(),
            allow_yolo_shortcut: true,
        };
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
        self.get_threads()
            .get_untracked()
            .iter()
            .find(|t: &&AgentConversationThread| t.get_id().as_str() == active_id.as_str())
            .map(|t: &AgentConversationThread| t.get_title().clone())
            .unwrap_or_else(|| DEFAULT_THREAD_TITLE.to_string())
    }

    /// Persists the current scheduled task list to disk and updates the reactive signal.
    ///
    /// # Arguments
    ///
    /// - `Vec<ScheduledAgentTask>` - Updated list of scheduled agent tasks.
    fn commit_scheduled_tasks(&self, tasks: Vec<ScheduledAgentTask>) {
        if let Err(err) = save_scheduled_tasks(self.get_schedule_config_path(), &tasks) {
            self.push_log(
                LogLevel::Warn,
                LOG_SRC_SCHED,
                format!("Failed to persist schedules: {err}"),
            );
        }
        let _: bool = self.get_scheduled_tasks().set(tasks);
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
        let now_epoch: u64 = current_epoch_secs();
        let mut tasks: Vec<ScheduledAgentTask> = self.get_scheduled_tasks().get_untracked();
        let mut trigger_payload: Option<(String, String)> = None;
        if let Some(task) = tasks
            .iter_mut()
            .find(|item: &&mut ScheduledAgentTask| item.get_id().as_str() == task_id)
        {
            let interval: u64 = task.get_interval_secs().max(1);
            let _: &mut ScheduledAgentTask = task.set_last_run_at(current_runtime_timestamp());
            let _: &mut ScheduledAgentTask =
                task.set_next_run_epoch_secs(now_epoch.saturating_add(interval));
            let _: &mut ScheduledAgentTask =
                task.set_run_count(task.get_run_count().saturating_add(1));
            let _: &mut ScheduledAgentTask =
                task.set_last_status(SCHEDULE_STATUS_TRIGGERED.to_string());
            trigger_payload = Some((task.get_name().clone(), task.get_prompt().clone()));
        }
        let Some((task_name, prompt)) = trigger_payload else {
            return false;
        };
        self.commit_scheduled_tasks(tasks);
        self.push_log(
            LogLevel::Info,
            LOG_SRC_SCHED,
            format!("Manual wake for scheduled task `{task_name}`"),
        );
        self.switch_center_view(WorkspaceCenterView::Chat);
        self.submit_user_input(&prompt);
        true
    }

    /// Checks whether any enabled scheduled task is due at the current wall-clock time and invokes the agent automatically.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a due scheduled task woke up and invoked the agent.
    pub fn poll_scheduled_tasks(&self) -> bool {
        if self.get_composer_streaming().get_untracked() {
            return false;
        }
        let now_epoch: u64 = current_epoch_secs();
        let mut tasks: Vec<ScheduledAgentTask> = self.get_scheduled_tasks().get_untracked();
        let mut due_payload: Option<(String, String)> = None;
        for task in tasks.iter_mut() {
            if !task.get_enabled() {
                continue;
            }
            if task.get_next_run_epoch_secs() <= now_epoch {
                let interval: u64 = task.get_interval_secs().max(1);
                let _: &mut ScheduledAgentTask = task.set_last_run_at(current_runtime_timestamp());
                let _: &mut ScheduledAgentTask =
                    task.set_next_run_epoch_secs(now_epoch.saturating_add(interval));
                let _: &mut ScheduledAgentTask =
                    task.set_run_count(task.get_run_count().saturating_add(1));
                let _: &mut ScheduledAgentTask =
                    task.set_last_status(SCHEDULE_STATUS_EXECUTED.to_string());
                due_payload = Some((task.get_name().clone(), task.get_prompt().clone()));
                break;
            }
        }
        let Some((task_name, prompt)) = due_payload else {
            return false;
        };
        self.commit_scheduled_tasks(tasks);
        let banner: String = format!("Scheduled task `{task_name}` triggered");
        let _: bool = self.get_status_banner().set_if_changed(banner.clone());
        self.push_log(LogLevel::Info, LOG_SRC_SCHED, banner);
        self.submit_user_input(&prompt);
        true
    }

    /// Computes the delay in milliseconds until the earliest enabled scheduled task is due to wake the event loop.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Milliseconds until the next due schedule, or `None` when no tasks are enabled.
    #[must_use]
    pub fn next_scheduled_task_delay_ms(&self) -> Option<u64> {
        let now_epoch: u64 = current_epoch_secs();
        let mut min_secs: Option<u64> = None;
        for task in self.get_scheduled_tasks().get_untracked().iter() {
            if !task.get_enabled() {
                continue;
            }
            let rem: u64 = task.get_next_run_epoch_secs().saturating_sub(now_epoch);
            min_secs = Some(match min_secs {
                Some(cur) => cur.min(rem),
                None => rem,
            });
        }
        min_secs.map(|rem_secs: u64| rem_secs.saturating_mul(1000).clamp(100, 30_000))
    }

    /// Synchronizes reactive `plugin_snapshots` and progressive skill packs from the live [`PluginRegistry`].
    pub fn refresh_plugin_snapshots(&self) {
        let Self {
            plugin_registry, ..
        } = self;
        let next_snaps: Vec<PluginStatusSnapshot> = match plugin_registry.lock() {
            Ok(guard) => {
                let _: usize = self.get_engine().sync_registry_skill_packs(&guard);
                guard.snapshots()
            }
            Err(_) => Vec::new(),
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
        let Self {
            plugin_registry, ..
        } = self;
        match plugin_registry.lock() {
            Ok(guard) => guard.is_enabled(plugin_id),
            Err(_) => false,
        }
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
        let res: Result<(), PluginActionError> = {
            let Self {
                plugin_registry, ..
            } = self;
            match plugin_registry.lock() {
                Ok(mut guard) => guard.set_plugin_enabled(plugin_id, enabled),
                Err(_) => Err(PluginActionError::ExecutionFailed {
                    detail: LOG_SRC_PLUGIN.to_string(),
                }),
            }
        };
        match res {
            Ok(()) => {
                if !enabled {
                    let cur_view: String = self.get_active_plugin_view_id().get_untracked();
                    let cur_still_enabled: bool = {
                        let Self {
                            plugin_registry, ..
                        } = self;
                        match plugin_registry.lock() {
                            Ok(guard) => guard.find_enabled_view(&cur_view).is_some(),
                            Err(_) => true,
                        }
                    };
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
        let res: Result<DynamicImportOutcome, PluginActionError> = {
            let Self {
                plugin_registry, ..
            } = self;
            match plugin_registry.lock() {
                Ok(mut guard) => guard.import_from_json(raw_json, persist_to_dir),
                Err(_) => Err(PluginActionError::ExecutionFailed {
                    detail: LOG_SRC_PLUGIN.to_string(),
                }),
            }
        };
        match res {
            Ok(outcome) => {
                self.refresh_plugin_snapshots();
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
        let res: Result<DynamicImportOutcome, PluginActionError> = {
            let Self {
                plugin_registry, ..
            } = self;
            match plugin_registry.lock() {
                Ok(mut guard) => guard.import_from_directory(path),
                Err(_) => Err(PluginActionError::ExecutionFailed {
                    detail: LOG_SRC_PLUGIN.to_string(),
                }),
            }
        };
        match res {
            Ok(outcome) => {
                self.refresh_plugin_snapshots();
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
        let raw_json: String = generate_sample_plugin_manifest(kind);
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
        let res: Result<PluginManifest, PluginActionError> = {
            let Self {
                plugin_registry, ..
            } = self;
            match plugin_registry.lock() {
                Ok(mut guard) => guard.reload_plugin(plugin_id),
                Err(_) => Err(PluginActionError::ExecutionFailed {
                    detail: LOG_SRC_PLUGIN.to_string(),
                }),
            }
        };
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
        let res: Result<(), PluginActionError> = {
            let Self {
                plugin_registry, ..
            } = self;
            match plugin_registry.lock() {
                Ok(mut guard) => guard.uninstall_plugin(plugin_id),
                Err(_) => Err(PluginActionError::ExecutionFailed {
                    detail: LOG_SRC_PLUGIN.to_string(),
                }),
            }
        };
        match res {
            Ok(()) => {
                let cur_view: String = self.get_active_plugin_view_id().get_untracked();
                let cur_exists: bool = {
                    let Self {
                        plugin_registry, ..
                    } = self;
                    match plugin_registry.lock() {
                        Ok(guard) => guard.find_enabled_view(&cur_view).is_some(),
                        Err(_) => true,
                    }
                };
                if !cur_exists {
                    self.select_plugin_view(VIEW_ID_CORE_CHAT);
                }
                self.refresh_plugin_snapshots();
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
        let next_mode: ThemeMode = if clean.is_dark_mode() {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        self.get_theme().select_scheme(next_scheme);
        let _: bool = self.get_theme().get_mode().set_if_changed(next_mode);
        let _: bool = self
            .get_reduced_motion()
            .set_if_changed(clean.get_reduced_motion());
        let _: bool = self.get_user_preferences().set_if_changed(clean.clone());
        if let Err(err) = save_user_preferences(self.get_preferences_path(), &clean) {
            self.push_log(LogLevel::Warn, LOG_SRC_PREFS, err);
        }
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

    /// Polls ONLY enabled background-tick plugins inside [`PluginRegistry`], returning `true` if any plugin updated state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one ticking plugin reported an update.
    pub fn poll_plugin_background_ticks(&self) -> bool {
        let now_ms: u64 = current_epoch_ms();
        let Self {
            plugin_registry, ..
        } = self;
        match plugin_registry.lock() {
            Ok(mut guard) => guard.poll_background_ticks(now_ms),
            Err(_) => false,
        }
    }

    /// Returns the shortest millisecond wakeup delay across all enabled ticking plugins, or `None` for zero-wakeup idle sleep.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Next required plugin wakeup delay in milliseconds or `None` when idle.
    #[must_use]
    pub fn next_plugin_tick_delay_ms(&self) -> Option<u64> {
        let now_ms: u64 = current_epoch_ms();
        let Self {
            plugin_registry, ..
        } = self;
        match plugin_registry.lock() {
            Ok(guard) => guard.next_tick_delay_ms(now_ms),
            Err(_) => None,
        }
    }

    /// Dispatches plugin-managed slash commands (`/plugins`, `/palette`, Memory, DeepSearch, Replay, and external dynamic plugin commands).
    ///
    /// # Arguments
    ///
    /// - `&str` - Trimmed user input line starting with `/`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when handled by the plugin microkernel; `false` to fall through to core command parsing.
    pub fn dispatch_plugin_command(&self, raw_input: &str) -> bool {
        let trimmed: &str = raw_input.trim();
        let mut parts: SplitWhitespace<'_> = trimmed.split_whitespace();
        let Some(raw_trigger) = parts.next() else {
            return false;
        };
        let trigger: String = normalize_slash_trigger(raw_trigger);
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
                    self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, msg, Vec::new());
                    return true;
                }
                (Some(sub), Some(pid)) if sub.eq_ignore_ascii_case(CMD_PLUGIN_DISABLE_SUBCMD) => {
                    let msg: String = match self.toggle_plugin(pid, false) {
                        Ok(()) => format!("Disabled plugin **{pid}**."),
                        Err(err) => err.summary(),
                    };
                    self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, msg, Vec::new());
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
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    MSG_PALETTE_DISABLED.to_string(),
                    vec![block],
                );
            }
            return true;
        }
        let lookup: CommandLookupOutcome = {
            let Self {
                plugin_registry, ..
            } = self;
            match plugin_registry.lock() {
                Ok(guard) => guard.lookup_command(&trigger),
                Err(_) => CommandLookupOutcome::NotFound,
            }
        };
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
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!("Plugin **{plugin_name}** (`{plugin_id}`) is currently disabled."),
                    vec![block],
                );
                true
            }
            CommandLookupOutcome::Enabled { plugin_id } => {
                let is_direct_plugin: bool = plugin_id == PLUGIN_ID_BUILTIN_MEMORY
                    || plugin_id == PLUGIN_ID_BUILTIN_DEEPSEARCH
                    || plugin_id == PLUGIN_ID_BUILTIN_REPLAY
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
                let outcome: Option<PluginCommandResult> = {
                    let Self {
                        plugin_registry, ..
                    } = self;
                    match plugin_registry.lock() {
                        Ok(mut guard) => guard.dispatch_command(&req),
                        Err(_) => None,
                    }
                };
                if let Some(res) = outcome {
                    let md: String = if res.get_markdown().trim().is_empty() {
                        MSG_PLUGIN_CMD_EMPTY.to_string()
                    } else {
                        res.get_markdown().clone()
                    };
                    let blocks: Vec<DynamicUiBlock> = res.get_blocks().clone();
                    if !blocks.is_empty() {
                        let mut map: BTreeMap<String, Vec<DynamicUiBlock>> =
                            self.get_plugin_view_outputs().get_untracked();
                        let _: Option<Vec<DynamicUiBlock>> =
                            map.insert(plugin_id.clone(), blocks.clone());
                        let _: bool = self.get_plugin_view_outputs().set(map);
                    }
                    self.push_chat_turn(ChatRole::Assistant, CHAT_AUTHOR_CLIENT, md, blocks);
                    if let Some(focus_id) = res.focus_view_id_ref() {
                        self.select_plugin_view(focus_id);
                    }
                    true
                } else {
                    false
                }
            }
            CommandLookupOutcome::NotFound => false,
        }
    }
}
