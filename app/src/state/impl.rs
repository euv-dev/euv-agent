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
        let theme: UiThemeState = use_theme(DesignScheme::Shadcn, ThemeMode::Light);
        let engine: AgentRuntimeEngine =
            AgentRuntimeEngine::create(workspace_root, user_home, platform, mode);
        let initial_tree: FileTreeNode = match engine.dispatch_rpc(AgentRpcRequest::ListDirectory {
            path: String::new(),
            max_depth: DEFAULT_TREE_MAX_DEPTH,
        }) {
            AgentRpcResponse::DirectoryTree(tree) => tree,
            _ => FileTreeNode::default(),
        };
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
        let first_thread_id: String = format!("{DEFAULT_THREAD_ID_PREFIX}1");
        let first_thread: AgentConversationThread = AgentConversationThread::new(
            first_thread_id.clone(),
            DEFAULT_THREAD_TITLE.to_string(),
            current_runtime_timestamp(),
            Vec::new(),
            Vec::new(),
        );
        let client: Self = Self {
            theme,
            cmd_palette_open: Signal::new(false),
            cmd_palette_query: Signal::new(String::new()),
            settings_modal_open: Signal::new(false),
            left_pane_open: Signal::new(true),
            right_pane_open: Signal::new(true),
            tablet_history_drawer_open: Signal::new(false),
            center_view: Signal::new(WorkspaceCenterView::Chat),
            code_stage_mode: Signal::new(CodeStageMode::Preview),
            mobile_pane: Signal::new(MobileWorkspacePane::Chat),
            mobile_nav_key: Signal::new(MOBILE_TAB_CHAT.to_string()),
            threads: Signal::new(vec![first_thread]),
            active_thread_id: Signal::new(first_thread_id),
            next_thread_seq: Rc::new(Cell::new(2)),
            reduced_motion: Signal::new(false),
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
            active_model: Signal::new(DEFAULT_SWARM_MODEL.to_string()),
            chat_messages: Signal::new(Vec::new()),
            dynamic_blocks: Signal::new(Vec::new()),
            composer_draft: Signal::new(String::new()),
            composer_streaming: Signal::new(false),
            selected_model_idx: Signal::new(0),
            status_banner: Signal::new(STATUS_READY.to_string()),
            workspace_tree: Signal::new(initial_tree),
            selected_file_path: Signal::new(None),
            file_preview: Signal::new(None),
            editor_draft: Signal::new(String::new()),
            latest_diff: Signal::new(None),
            clone_modal_open: Signal::new(false),
            clone_url_input: Signal::new(String::new()),
            clone_dir_input: Signal::new(String::new()),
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
        }
        let _: bool = self.get_threads().set(threads);
    }

    /// Creates a clean new conversation thread (strictly 0 built-in skills/prompts) and activates it.
    ///
    /// # Returns
    ///
    /// - `String` - Newly allocated thread identifier.
    pub fn create_new_thread(&self) -> String {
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
        let _: bool = self
            .get_center_view()
            .set_if_changed(WorkspaceCenterView::Chat);
        let _: bool = self
            .get_mobile_pane()
            .set_if_changed(MobileWorkspacePane::Chat);
        let _: bool = self
            .get_mobile_nav_key()
            .set_if_changed(MOBILE_TAB_CHAT.to_string());
        let _: bool = self.get_tablet_history_drawer_open().set_if_changed(false);
        next_id
    }

    /// Switches the workspace to an existing conversation thread from the left history list.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    pub fn select_thread(&self, thread_id: &str) {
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
                .get_center_view()
                .set_if_changed(WorkspaceCenterView::Chat);
            let _: bool = self
                .get_mobile_pane()
                .set_if_changed(MobileWorkspacePane::Chat);
            let _: bool = self
                .get_mobile_nav_key()
                .set_if_changed(MOBILE_TAB_CHAT.to_string());
            let _: bool = self.get_tablet_history_drawer_open().set_if_changed(false);
        }
    }

    /// Switches the active center workbench view and keeps mobile navigation synchronized.
    ///
    /// # Arguments
    ///
    /// - `WorkspaceCenterView` - Target center workbench view.
    pub fn switch_center_view(&self, view: WorkspaceCenterView) {
        let _: bool = self.get_center_view().set_if_changed(view);
        let (pane, key): (MobileWorkspacePane, &str) = match view {
            WorkspaceCenterView::Chat => (MobileWorkspacePane::Chat, MOBILE_TAB_CHAT),
            WorkspaceCenterView::Code => (MobileWorkspacePane::Code, MOBILE_TAB_CODE),
            WorkspaceCenterView::Terminal
            | WorkspaceCenterView::Swarm
            | WorkspaceCenterView::Skills => (MobileWorkspacePane::Tools, MOBILE_TAB_TOOLS),
        };
        let _: bool = self.get_mobile_pane().set_if_changed(pane);
        let _: bool = self.get_mobile_nav_key().set_if_changed(key.to_string());
    }

    /// Switches the active mobile bottom pane and synchronizes center workbench state.
    ///
    /// # Arguments
    ///
    /// - `&str` - Mobile tab key (`history`, `chat`, `files`, `code`, or `tools`).
    pub fn select_mobile_tab(&self, tab_key: &str) {
        let pane: MobileWorkspacePane = match tab_key {
            MOBILE_TAB_HISTORY => MobileWorkspacePane::History,
            MOBILE_TAB_FILES => MobileWorkspacePane::Files,
            MOBILE_TAB_CODE => {
                let _: bool = self
                    .get_center_view()
                    .set_if_changed(WorkspaceCenterView::Code);
                MobileWorkspacePane::Code
            }
            MOBILE_TAB_TOOLS => {
                let cur: WorkspaceCenterView = self.get_center_view().get_untracked();
                if matches!(cur, WorkspaceCenterView::Chat | WorkspaceCenterView::Code) {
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

    /// Toggles Light and Dark theme modes cleanly in place.
    pub fn toggle_theme_mode(&self) {
        self.get_theme().toggle_mode();
    }

    /// Selects one of the 17 built-in `euv-ui` design schemes live.
    ///
    /// # Arguments
    ///
    /// - `DesignScheme` - Target design scheme variant.
    pub fn select_design_scheme(&self, scheme: DesignScheme) {
        self.get_theme().select_scheme(scheme);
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
        let seq: u64 = self.get_next_msg_seq().get();
        self.get_next_msg_seq().set(seq.saturating_add(1));
        let parsed: ParsedAiResponse = parse_ai_response_segments(&content);
        let mut blocks: Vec<DynamicUiBlock> = self.get_dynamic_blocks().get_untracked();
        for seg in parsed.get_segments().iter() {
            if let ParsedResponseSegment::UiBlock(block) = seg {
                blocks.push(block.clone());
            }
        }
        for block in extra_blocks.into_iter() {
            if validate_dynamic_ui_block(&block).is_ok() {
                blocks.push(block);
            }
        }
        if blocks.len() > 24 {
            let overflow: usize = blocks.len() - 24;
            let _: Vec<DynamicUiBlock> = blocks.drain(0..overflow).collect();
        }
        let _: bool = self.get_dynamic_blocks().set(blocks);
        let mut messages: Vec<ChatMessageData> = self.get_chat_messages().get_untracked();
        messages.push(ChatMessageData::new(
            format!("turn-{seq}"),
            role,
            author.to_string(),
            current_runtime_timestamp(),
            content,
        ));
        let _: bool = self.get_chat_messages().set(messages);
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

    /// Resolves a pending gated approval request and refreshes workspace/policy state.
    ///
    /// # Arguments
    ///
    /// - `&str` - Pending approval identifier.
    /// - `bool` - `true` to approve and execute, `false` to deny.
    /// - `bool` - When `true`, also switches the active target into YOLO mode.
    pub fn resolve_approval(&self, approval_id: &str, approve: bool, switch_to_yolo: bool) {
        let resp: AgentRpcResponse = self.dispatch_target_rpc(AgentRpcRequest::ResolveApproval {
            approval_id: approval_id.to_string(),
            approve,
            switch_to_yolo,
        });
        match resp {
            AgentRpcResponse::CommandResult(outcome) => {
                self.record_command_outcome(&outcome);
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
            }
            AgentRpcResponse::Error { message, .. } => {
                self.push_log(LogLevel::Warn, LOG_SRC_POLICY, message);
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
                let _: bool = self
                    .get_editor_draft()
                    .set_if_changed(preview.get_content().clone());
                let _: bool = self.get_file_preview().set(Some(preview.clone()));
                let _: bool = self
                    .get_code_stage_mode()
                    .set_if_changed(CodeStageMode::Preview);
                self.switch_center_view(WorkspaceCenterView::Code);
                let _: bool = self.get_status_banner().set_if_changed(format!(
                    "Previewing {} ({}, {} lines)",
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

    /// Computes a live diff preview for the current editor draft without writing to disk.
    pub fn preview_editor_diff(&self) {
        let Some(rel_path) = self.get_selected_file_path().get_untracked() else {
            return;
        };
        let draft: String = self.get_editor_draft().get_untracked();
        let resp: AgentRpcResponse = self.dispatch_target_rpc(AgentRpcRequest::DiffFile {
            path: rel_path,
            proposed_content: draft,
        });
        if let AgentRpcResponse::DiffResult(diff) = resp {
            let _: bool = self.get_latest_diff().set(Some(diff));
        }
    }

    /// Saves the current editor buffer atomically to the active Local or Remote Peer target.
    pub fn save_active_file(&self) {
        let Some(rel_path) = self.get_selected_file_path().get_untracked() else {
            return;
        };
        let content: String = self.get_editor_draft().get_untracked();
        self.write_file_content(&rel_path, content);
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
        self.push_chat_turn(
            ChatRole::User,
            CHAT_AUTHOR_USER,
            trimmed.to_string(),
            Vec::new(),
        );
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
                if let Some(model_name) = maybe_model {
                    let _: bool = self.get_active_model().set_if_changed(model_name);
                }
                let active: String = self.get_active_model().get_untracked();
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    format!("Active model: `{active}`."),
                    Vec::new(),
                );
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
                let _: bool = self.get_chat_messages().set(Vec::new());
                let _: bool = self.get_dynamic_blocks().set(Vec::new());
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
                self.preview_editor_diff();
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
                let parsed: ParsedAiResponse = parse_ai_response_segments(&prompt_text);
                let mut ui_blocks: Vec<DynamicUiBlock> = Vec::new();
                for seg in parsed.get_segments().iter() {
                    if let ParsedResponseSegment::UiBlock(block) = seg {
                        ui_blocks.push(block.clone());
                    }
                }
                let prog: ProgressiveContextState = self.get_progressive_state().get_untracked();
                let loaded_count: usize = prog.get_active_skills().len();
                let harness: AgentHarnessKind = self.get_active_harness().get_untracked();
                let mode: PermissionMode = self.get_permission_policy().get_untracked().get_mode();
                let response_md: String = format!(
                    "Dispatched prompt cleanly with **0 built-in prompts**, **{loaded_count}** progressive Tier 1/2 skill(s), harness **{}**, mode **{}**.",
                    harness.display_label(),
                    mode.display_label()
                );
                self.push_chat_turn(
                    ChatRole::Assistant,
                    CHAT_AUTHOR_CLIENT,
                    response_md,
                    ui_blocks,
                );
            }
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
}
