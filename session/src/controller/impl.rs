use super::*;

/// Constructors and safe optional readers for [`SessionBootOptions`].
impl SessionBootOptions {
    /// Creates native boot options using platform-default `~/.euv-agent/` persistent storage paths.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Default local workspace root directory.
    ///
    /// # Returns
    ///
    /// - `Self` - Native persistent boot options.
    #[must_use]
    pub fn default_native(workspace_root: PathBuf) -> Self {
        let storage_paths: PersistentStoragePaths = PersistentStoragePaths::default_platform();
        let memory_only: bool = storage_paths.get_memory_only();
        let mut opts: Self = Self::new(storage_paths, workspace_root);
        let _: &mut Self = opts
            .set_user_home(AgentConfigStore::resolve_persistent_home_dir())
            .set_platform(detect_host_platform())
            .set_isolated_memory(memory_only);
        opts
    }

    /// Creates isolated in-memory boot options suitable for WebAssembly, `guest-wasm`, and deterministic tests without touching `~/.euv-agent/`.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Local workspace root directory.
    ///
    /// # Returns
    ///
    /// - `Self` - Memory-only boot options.
    #[must_use]
    pub fn isolated_memory(workspace_root: PathBuf) -> Self {
        let mut opts: Self = Self::new(PersistentStoragePaths::isolated_memory(), workspace_root);
        let _: &mut Self = opts
            .set_platform(detect_host_platform())
            .set_isolated_memory(true);
        opts
    }

    /// Returns the optional user home directory path slice.
    ///
    /// # Returns
    ///
    /// - `Option<&Path>` - Configured user home directory when present.
    #[must_use]
    pub fn try_get_user_home(&self) -> Option<&Path> {
        let Self { user_home, .. } = self;
        user_home.as_deref()
    }

    /// Returns the optional explicit model profile override identifier slice.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Configured model profile ID override when present.
    #[must_use]
    pub fn try_get_model_profile_override(&self) -> Option<&str> {
        let Self {
            model_profile_override,
            ..
        } = self;
        model_profile_override.as_deref()
    }
}

/// Safe optional readers for [`SessionStatusSnapshot`].
impl SessionStatusSnapshot {
    /// Returns the active paired remote PC identifier when connected.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Active peer identifier slice.
    #[must_use]
    pub fn try_get_active_peer_id(&self) -> Option<&str> {
        let Self { active_peer_id, .. } = self;
        active_peer_id.as_deref()
    }

    /// Returns the bound local peer bridge host endpoint URL when hosting.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Bound HTTP endpoint URL slice.
    #[must_use]
    pub fn try_get_local_host_endpoint(&self) -> Option<&str> {
        let Self {
            local_host_endpoint,
            ..
        } = self;
        local_host_endpoint.as_deref()
    }
}

/// Core lifecycle, thread management, turn dispatch, approval coordination, persistence, and subsystem accessors on [`AgentSessionController`].
impl AgentSessionController {
    /// Boots a complete headless [`AgentSessionController`] using default storage hooks derived from `options`.
    ///
    /// # Arguments
    ///
    /// - `SessionBootOptions` - Storage layout, workspace root, and optional overrides.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Ready headless session controller or bootstrap error.
    pub fn boot(options: SessionBootOptions) -> Result<Self, String> {
        let use_memory: bool =
            options.get_isolated_memory() || options.get_storage_paths().get_memory_only();
        let hooks: Arc<dyn SessionStorageHooks> = {
            #[cfg(not(target_arch = "wasm32"))]
            {
                if use_memory {
                    Arc::new(InMemoryStorageHooks::create())
                } else {
                    Arc::new(NativeFsStorageHooks::new(
                        options.get_storage_paths().get_threads_path().clone(),
                        options.get_storage_paths().get_paired_pcs_path().clone(),
                    ))
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                let _: bool = use_memory;
                Arc::new(InMemoryStorageHooks::create())
            }
        };
        Self::boot_with_hooks(options, hooks)
    }

    /// Boots a complete headless [`AgentSessionController`] backed by explicit custom [`SessionStorageHooks`].
    ///
    /// # Arguments
    ///
    /// - `SessionBootOptions` - Storage layout, workspace root, and optional overrides.
    /// - `Arc<dyn SessionStorageHooks>` - Persistence backend for `threads.json` and `paired_pcs.json`.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Ready headless session controller or bootstrap error.
    pub fn boot_with_hooks(
        options: SessionBootOptions,
        storage_hooks: Arc<dyn SessionStorageHooks>,
    ) -> Result<Self, String> {
        let storage_paths: PersistentStoragePaths = options.get_storage_paths().clone();
        let memory_only: bool = options.get_isolated_memory() || storage_paths.get_memory_only();
        let (mut config_bundle, secrets_vault): (ClientConfigBundle, SecretVaultStore) =
            if memory_only {
                (ClientConfigBundle::default(), SecretVaultStore::default())
            } else {
                AgentConfigStore::load_bundle(storage_paths.get_config_path())
            };
        if let Some(perm_override) = options.try_get_permission_mode_override() {
            let _: &mut ClientConfigBundle = config_bundle.set_permission_mode(perm_override);
        }
        let boot_workspace: PathBuf = options.get_workspace_root().clone();
        let boot_perm: PermissionMode = config_bundle.get_permission_mode();
        let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
            boot_workspace.clone(),
            options.try_get_user_home().map(Path::to_path_buf),
            options.get_platform(),
            boot_perm,
        );
        let base_sb: SandboxPolicy = engine.sandbox_engine().policy();
        let eff_sb: SandboxPolicy = SessionWorkspaceServices::effective_sandbox_policy(
            &boot_workspace,
            boot_perm,
            config_bundle.get_preferences(),
            &base_sb,
        );
        engine.set_sandbox_policy(eff_sb);
        let subagent_scheduler: AsyncSubAgentScheduler =
            AsyncSubAgentScheduler::with_store(config_bundle.get_subagents().clone());
        let analytics_store: AnalyticsStore = if memory_only {
            AnalyticsStore::from_events(
                storage_paths.get_data_dir().join(FILE_ANALYTICS_JSON),
                Vec::new(),
            )
        } else {
            AnalyticsStore::open(storage_paths.get_data_dir().join(FILE_ANALYTICS_JSON))
        };
        let voice_engine: VoiceEngineHandle = VoiceEngineHandle::new(
            config_bundle.get_voice().clone(),
            storage_paths.get_data_dir().join(DIR_VOICE_MODELS),
        );
        let registry: PluginRegistry = SessionWorkspaceServices::init_plugin_registry(
            &engine,
            (&boot_workspace, boot_perm, storage_paths.get_data_dir()),
            config_bundle.get_plugins(),
            subagent_scheduler.clone(),
            analytics_store.clone(),
            voice_engine.clone(),
        );
        let plugin_registry: Arc<RwLock<PluginRegistry>> = Arc::new(RwLock::new(registry));
        let now_ts: String = AgentRuntimeEngine::current_timestamp();
        let loaded_bundle: Option<PersistedConversationBundle> =
            ThreadStorePersistence::load_bundle(storage_hooks.as_ref(), &now_ts).unwrap_or(None);
        let (mut threads, mut active_thread_id): (Vec<ConversationThread>, String) =
            match loaded_bundle {
                Some(bundle) if !bundle.get_threads().is_empty() => (
                    bundle.get_threads().clone(),
                    bundle.get_active_thread_id().clone(),
                ),
                _ => {
                    let mut initial: ConversationThread = ConversationThread::new(
                        format!("{SESSION_THREAD_ID_PREFIX}1"),
                        CONVERSATION_DEFAULT_THREAD_TITLE.to_string(),
                        now_ts.clone(),
                        Vec::new(),
                        Vec::new(),
                    );
                    let _: &mut ConversationThread = initial
                        .set_created_at(now_ts)
                        .set_permission_mode(options.try_get_permission_mode_override())
                        .set_model_profile_id(
                            options.try_get_model_profile_override().map(str::to_string),
                        );
                    let tid: String = initial.get_id().clone();
                    (vec![initial], tid)
                }
            };
        if !threads
            .iter()
            .any(|t: &ConversationThread| t.get_id().as_str() == active_thread_id.as_str())
        {
            active_thread_id = threads
                .first()
                .map(|t: &ConversationThread| t.get_id().clone())
                .unwrap_or_else(|| format!("{SESSION_THREAD_ID_PREFIX}1"));
        }
        if let Some(perm_override) = options.try_get_permission_mode_override()
            && let Some(active) = threads.iter_mut().find(|t: &&mut ConversationThread| {
                t.get_id().as_str() == active_thread_id.as_str()
            })
        {
            let _: &mut ConversationThread = active.set_permission_mode(Some(perm_override));
        }
        if let Some(model_override) = options.try_get_model_profile_override()
            && let Some(active) = threads.iter_mut().find(|t: &&mut ConversationThread| {
                t.get_id().as_str() == active_thread_id.as_str()
            })
        {
            let _: &mut ConversationThread =
                active.set_model_profile_id(Some(model_override.to_string()));
        }
        let (next_thread_seq, next_msg_seq): (u64, u64) = compute_next_id_sequences(&threads);
        let paired_store: PairedPcStore =
            ThreadStorePersistence::load_paired_pcs(storage_hooks.as_ref()).unwrap_or_default();
        let remote_coordinator: RemotePeerCoordinator =
            RemotePeerCoordinator::from_store(paired_store);
        let mut controller: Self = Self {
            storage_paths,
            storage_hooks,
            boot_workspace,
            config_bundle,
            secrets_vault,
            engine,
            plugin_registry,
            blackboard: CoordinationBlackboard::default(),
            subagent_scheduler,
            analytics_store,
            voice_engine,
            threads,
            active_thread_id,
            next_thread_seq,
            next_msg_seq,
            remote_coordinator,
            approval_coordinator: ApprovalCoordinator::new(),
            subagent_coordinator: SubagentTreeCoordinator::new(),
            turn_orchestrator: TurnOrchestrator::new(),
        };
        controller.sync_engine_to_active_thread();
        Ok(controller)
    }

    /// Synchronizes [`AgentRuntimeEngine`] workspace root, permission mode, and effective sandbox policy with the active thread's resolved 3-tier configuration.
    pub(crate) fn sync_engine_to_active_thread(&mut self) {
        let active_id: String = self.active_thread_id().to_string();
        let cfg: ResolvedSessionConfig = self.resolve_effective_config(&active_id);
        let ws_path: PathBuf = PathBuf::from(cfg.get_workspace_path());
        let Self {
            engine,
            config_bundle,
            ..
        } = self;
        engine.set_workspace_root(ws_path.clone());
        let _: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::SetPermissionMode {
            mode: cfg.get_permission_mode(),
        });
        let base_sb: SandboxPolicy = engine.sandbox_engine().policy();
        let eff_sb: SandboxPolicy = SessionWorkspaceServices::effective_sandbox_policy(
            &ws_path,
            cfg.get_permission_mode(),
            config_bundle.get_preferences(),
            &base_sb,
        );
        engine.set_sandbox_policy(eff_sb);
    }

    /// Allocates the next unique thread identifier.
    ///
    /// # Returns
    ///
    /// - `String` - Unique thread identifier.
    pub(crate) fn next_thread_id(&mut self) -> String {
        let Self {
            next_thread_seq, ..
        } = self;
        let seq: u64 = *next_thread_seq;
        *next_thread_seq = seq.saturating_add(1);
        format!("{SESSION_THREAD_ID_PREFIX}{seq}")
    }

    /// Allocates the next unique message identifier.
    ///
    /// # Returns
    ///
    /// - `String` - Unique message identifier.
    pub fn next_message_id(&mut self) -> String {
        let Self { next_msg_seq, .. } = self;
        let seq: u64 = *next_msg_seq;
        *next_msg_seq = seq.saturating_add(1);
        format!("{SESSION_MSG_ID_PREFIX}{seq}")
    }

    /// Returns a serializable [`SessionStatusSnapshot`] capturing active thread, model, sandbox, peer, and plugin state.
    ///
    /// # Returns
    ///
    /// - `SessionStatusSnapshot` - Serializable status snapshot for CLI `--json` and GUI headers.
    #[must_use]
    pub fn status_snapshot(&self) -> SessionStatusSnapshot {
        let active_id: String = self.active_thread_id().to_string();
        let cfg: ResolvedSessionConfig = self.resolve_effective_config(&active_id);
        let active_ref: Option<&ConversationThread> = self.active_thread();
        let active_title: String = active_ref
            .map(|t: &ConversationThread| t.get_title().clone())
            .unwrap_or_else(|| CONVERSATION_DEFAULT_THREAD_TITLE.to_string());
        let chat_mode: ChatExecutionMode = active_ref
            .map(|t: &ConversationThread| t.get_chat_execution_mode().clone())
            .unwrap_or_default();
        let model_source: ThreadModelSource = active_ref
            .map(|t: &ConversationThread| t.get_model_source().clone())
            .unwrap_or_default();
        let (eff_profile_id, eff_model_id): (String, String) = match &model_source {
            ThreadModelSource::Local => {
                let prof_opt: Option<ModelProviderProfile> =
                    SessionConfigResolver::resolve_model_profile(
                        active_ref,
                        self.config_bundle().get_preferences(),
                        self.config_bundle().get_models(),
                    );
                match prof_opt {
                    Some(p) => (p.get_id().clone(), p.get_model_id().clone()),
                    None => (cfg.get_model_profile_id().clone(), String::new()),
                }
            }
            ThreadModelSource::Remote { pc_id, profile_id } => {
                let label: String = self
                    .remote_coordinator()
                    .cached_models(pc_id)
                    .iter()
                    .find(|m: &&RemoteModelCatalogEntry| {
                        m.get_profile_id().eq_ignore_ascii_case(profile_id)
                    })
                    .map(|m: &RemoteModelCatalogEntry| m.get_model_id().clone())
                    .unwrap_or_else(|| profile_id.clone());
                (profile_id.clone(), label)
            }
        };
        let sb_mode: String = self
            .engine()
            .sandbox_engine()
            .policy()
            .get_mode()
            .as_str()
            .to_string();
        let prog: ProgressiveContextState = self.engine().progressive_snapshot();
        let enabled_plugins: usize = AgentSafeSync::rwlock_read(self.plugin_registry())
            .snapshots()
            .iter()
            .filter(|s: &&PluginStatusSnapshot| s.get_enabled())
            .count();
        SessionStatusSnapshot {
            active_thread_id: active_id.clone(),
            active_thread_title: active_title,
            thread_count: self.threads().len(),
            workspace_path: cfg.get_workspace_path().clone(),
            permission_mode: cfg.get_permission_mode(),
            sandbox_mode: sb_mode,
            chat_execution_mode: chat_mode,
            active_model_profile_id: eff_profile_id,
            active_model_id: eff_model_id,
            active_model_source: model_source,
            execution_target: cfg.get_execution_target().clone(),
            active_peer_id: self
                .remote_coordinator()
                .active_peer_id()
                .map(str::to_string),
            paired_peer_count: self.remote_coordinator().peers().len(),
            local_host_running: self.remote_coordinator().is_local_host_running(),
            local_host_endpoint: self.remote_coordinator().local_host_endpoint(),
            is_running: self.turn_orchestrator().is_thread_running(&active_id),
            pending_approval_count: self.approval_coordinator().pending_approvals_all().len(),
            active_ephemeral_lease_count: self.remote_coordinator().active_ephemeral_lease_count(),
            discovered_rules_count: prog.get_discovered().len(),
            discovered_skills_count: prog.get_active_skills().len(),
            discovered_mcp_count: prog.get_mcp_servers().len(),
            enabled_plugins_count: enabled_plugins,
        }
    }

    /// Resolves deterministic 3-tier effective session configuration for `thread_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `ResolvedSessionConfig` - Effective workspace, permission posture, model profile ID, output level, and execution target.
    #[must_use]
    pub fn resolve_effective_config(&self, thread_id: &str) -> ResolvedSessionConfig {
        let Self {
            config_bundle,
            boot_workspace,
            ..
        } = self;
        SessionConfigResolver::resolve_effective_config(
            self.find_thread(thread_id),
            config_bundle.get_preferences(),
            config_bundle.get_models(),
            boot_workspace,
            config_bundle.get_permission_mode(),
        )
    }

    /// Builds the strictly sanitized [`CategorizedModelCatalog`] separating Local and Remote models with zero secrets.
    ///
    /// # Returns
    ///
    /// - `CategorizedModelCatalog` - Secret-free local and remote model catalog.
    #[must_use]
    pub fn categorized_model_catalog(&self) -> CategorizedModelCatalog {
        let active_id: String = self.active_thread_id().to_string();
        let cfg: ResolvedSessionConfig = self.resolve_effective_config(&active_id);
        let active_source: ThreadModelSource = self
            .active_thread()
            .map(|t: &ConversationThread| t.get_model_source().clone())
            .unwrap_or_default();
        let active_profile_id: String = match &active_source {
            ThreadModelSource::Local => cfg.get_model_profile_id().clone(),
            ThreadModelSource::Remote { profile_id, .. } => profile_id.clone(),
        };
        let active_peer: Option<&PairedPcProfile> = self.remote_coordinator().active_peer();
        let remote_entries: &[RemoteModelCatalogEntry] = active_peer
            .map(|p: &PairedPcProfile| self.remote_coordinator().cached_models(p.get_id()))
            .unwrap_or(&[]);
        SessionConfigResolver::build_categorized_catalog(
            self.config_bundle().get_models(),
            active_peer,
            remote_entries,
            &active_source,
            &active_profile_id,
        )
    }

    /// Returns the active conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `&str` - Active thread identifier slice.
    #[must_use]
    pub fn active_thread_id(&self) -> &str {
        let Self {
            active_thread_id, ..
        } = self;
        active_thread_id.as_str()
    }

    /// Returns an immutable reference to the active conversation thread.
    ///
    /// # Returns
    ///
    /// - `Option<&ConversationThread>` - Active thread reference when present.
    #[must_use]
    pub fn active_thread(&self) -> Option<&ConversationThread> {
        self.find_thread(self.active_thread_id())
    }

    /// Returns a mutable reference to the active conversation thread.
    ///
    /// # Returns
    ///
    /// - `Option<&mut ConversationThread>` - Active mutable thread reference when present.
    pub fn active_thread_mut(&mut self) -> Option<&mut ConversationThread> {
        let id: String = self.active_thread_id().to_string();
        self.find_thread_mut(&id)
    }

    /// Returns all loaded conversation threads.
    ///
    /// # Returns
    ///
    /// - `&[ConversationThread]` - Thread slice.
    #[must_use]
    pub fn threads(&self) -> &[ConversationThread] {
        let Self { threads, .. } = self;
        threads.as_slice()
    }

    /// Finds an immutable conversation thread by identifier.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&ConversationThread>` - Matching thread reference.
    #[must_use]
    pub fn find_thread(&self, thread_id: &str) -> Option<&ConversationThread> {
        let Self { threads, .. } = self;
        threads
            .iter()
            .find(|t: &&ConversationThread| t.get_id().as_str() == thread_id)
    }

    /// Finds a mutable conversation thread by identifier.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&mut ConversationThread>` - Matching mutable thread reference.
    pub fn find_thread_mut(&mut self, thread_id: &str) -> Option<&mut ConversationThread> {
        let Self { threads, .. } = self;
        threads
            .iter_mut()
            .find(|t: &&mut ConversationThread| t.get_id().as_str() == thread_id)
    }

    /// Creates a new conversation thread inheriting Tier-2 `NewSessionDefaults`, activates it, persists `threads.json`, and returns its ID.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional initial thread title.
    ///
    /// # Returns
    ///
    /// - `String` - Newly created conversation thread identifier.
    pub fn create_thread(&mut self, title: Option<&str>) -> String {
        let next_id: String = self.next_thread_id();
        let now_ts: String = AgentRuntimeEngine::current_timestamp();
        let nsd: NewSessionDefaults = self
            .config_bundle()
            .get_preferences()
            .get_new_session_defaults()
            .clone();
        let thread_title: String = title
            .map(str::trim)
            .filter(|s: &&str| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| CONVERSATION_DEFAULT_THREAD_TITLE.to_string());
        let mut thread: ConversationThread = ConversationThread::new(
            next_id.clone(),
            thread_title,
            now_ts.clone(),
            Vec::new(),
            Vec::new(),
        );
        let default_ws: Option<String> = {
            let trimmed: &str = nsd.get_default_workspace_path().trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        };
        let default_model: Option<String> = {
            let trimmed: &str = nsd.get_default_model_profile_id().trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        };
        let _: &mut ConversationThread = thread
            .set_created_at(now_ts)
            .set_workspace_path(default_ws)
            .set_model_profile_id(default_model)
            .set_execution_target(nsd.get_default_execution_target().clone());
        {
            let Self {
                threads,
                active_thread_id,
                ..
            } = self;
            threads.push(thread);
            *active_thread_id = next_id.clone();
        }
        self.sync_engine_to_active_thread();
        let _: Result<(), String> = self.persist_threads();
        next_id
    }

    /// Switches foreground focus to `thread_id`, synchronizes runtime workspace/sandbox/permission posture, and persists active selection.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on success or [`ERR_THREAD_NOT_FOUND`].
    pub fn switch_thread(&mut self, thread_id: &str) -> Result<(), String> {
        if self.find_thread(thread_id).is_none() {
            return Err(ERR_THREAD_NOT_FOUND.to_string());
        }
        {
            let Self {
                active_thread_id, ..
            } = self;
            *active_thread_id = thread_id.to_string();
        }
        self.sync_engine_to_active_thread();
        let _: Result<(), String> = self.persist_threads();
        Ok(())
    }

    /// Deletes `thread_id` (and any recursive sub-agent descendants), switching focus cleanly if active.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target conversation thread identifier to delete.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on deletion or error when missing or deleting the last thread.
    pub fn delete_thread(&mut self, thread_id: &str) -> Result<(), String> {
        if self.find_thread(thread_id).is_none() {
            return Err(ERR_THREAD_NOT_FOUND.to_string());
        }
        let subtree: Vec<String> =
            SubagentTreeCoordinator::collect_subtree_ids(self.threads(), thread_id);
        let remaining_count: usize = self
            .threads()
            .iter()
            .filter(|t: &&ConversationThread| !subtree.contains(t.get_id()))
            .count();
        if remaining_count == 0 {
            return Err(ERR_CANNOT_DELETE_LAST_THREAD.to_string());
        }
        for id in subtree.iter() {
            let _: Vec<SessionEvent> = self.cancel_turn_for_thread(id);
            let Self {
                approval_coordinator,
                ..
            } = self;
            approval_coordinator.clear_thread(id);
        }
        {
            let Self {
                threads,
                active_thread_id,
                ..
            } = self;
            threads.retain(|t: &ConversationThread| !subtree.contains(t.get_id()));
            if subtree.contains(active_thread_id)
                && let Some(first) = threads.first()
            {
                *active_thread_id = first.get_id().clone();
            }
        }
        self.sync_engine_to_active_thread();
        let _: Result<(), String> = self.persist_threads();
        Ok(())
    }

    /// Captures an automatic `AutoBeforeClear` snapshot (on native non-memory storage), clears messages/blocks/reasonings/timelines/calls on the active thread, and persists.
    ///
    /// # Returns
    ///
    /// - `Result<Option<SessionSnapshotSummary>, String>` - Optional safety snapshot summary created prior to clearing.
    pub fn clear_active_thread(&mut self) -> Result<Option<SessionSnapshotSummary>, String> {
        let active_id: String = self.active_thread_id().to_string();
        let _: Vec<SessionEvent> = self.cancel_turn_for_thread(&active_id);
        let safety_summary: Option<SessionSnapshotSummary> =
            if !self.storage_paths().get_memory_only()
                && let Some(thread) = self.active_thread()
                && !thread.get_messages().is_empty()
            {
                SessionWorkspaceServices::create_snapshot(
                    self.storage_paths().get_data_dir(),
                    thread,
                    SNAPSHOT_LABEL_BEFORE_CLEAR,
                    SessionSnapshotTrigger::AutoBeforeClear,
                    DEFAULT_SNAPSHOT_MAX_KEEP,
                )
                .ok()
                .map(|r: SessionSnapshotRecord| r.to_summary())
            } else {
                None
            };
        {
            let Self {
                approval_coordinator,
                turn_orchestrator,
                ..
            } = self;
            approval_coordinator.clear_thread(&active_id);
            let _: Option<FailedTurnResumeCheckpoint> =
                turn_orchestrator.take_failed_checkpoint(&active_id);
        }
        let now_ts: String = AgentRuntimeEngine::current_timestamp();
        if let Some(thread) = self.active_thread_mut() {
            let _: &mut ConversationThread = thread
                .set_updated_at(now_ts)
                .set_messages(Vec::new())
                .set_dynamic_blocks(Vec::new())
                .set_message_blocks(BTreeMap::new())
                .set_message_reasonings(BTreeMap::new())
                .set_message_timelines(BTreeMap::new())
                .set_message_wire_supplements(BTreeMap::new())
                .set_call_records(Vec::new())
                .set_queued_prompts(Vec::new())
                .set_prompt_snapshot(None)
                .set_last_run_status(ThreadRunStatus::Idle)
                .set_last_run_duration_secs(0);
        }
        let _: Result<(), String> = self.persist_threads();
        Ok(safety_summary)
    }

    /// Updates the active thread's permission posture, saving the pre-YOLO sandbox policy on YOLO entry and restoring the exact saved policy on YOLO exit.
    ///
    /// # Arguments
    ///
    /// - `PermissionMode` - Next permission posture for the active thread.
    ///
    /// # Returns
    ///
    /// - `Vec<SessionEvent>` - Emitted [`SessionEvent::PermissionChanged`] event.
    pub fn set_permission_mode(&mut self, mode: PermissionMode) -> Vec<SessionEvent> {
        let active_id: String = self.active_thread_id().to_string();
        let prev_cfg: ResolvedSessionConfig = self.resolve_effective_config(&active_id);
        let prev_mode: PermissionMode = prev_cfg.get_permission_mode();
        let ws_path: PathBuf = PathBuf::from(prev_cfg.get_workspace_path());
        if mode.is_yolo() && !prev_mode.is_yolo() {
            let current_sb: SandboxPolicy = self.engine().sandbox_engine().policy();
            let Self {
                approval_coordinator,
                ..
            } = self;
            approval_coordinator.save_pre_yolo_sandbox(&active_id, current_sb);
        }
        if let Some(thread) = self.active_thread_mut() {
            let _: &mut ConversationThread = thread.set_permission_mode(Some(mode));
        }
        let next_sandbox: SandboxPolicy = if mode.is_yolo() {
            SandboxPolicy::full_access_confirmed(ws_path)
        } else if prev_mode.is_yolo() {
            let restored: Option<SandboxPolicy> = {
                let Self {
                    approval_coordinator,
                    ..
                } = self;
                approval_coordinator.restore_pre_yolo_sandbox(&active_id)
            };
            match restored {
                Some(mut pol) => {
                    let _: &mut SandboxPolicy = pol.set_workspace_root(ws_path);
                    pol
                }
                None => {
                    let base: SandboxPolicy = self.engine().sandbox_engine().policy();
                    SessionWorkspaceServices::effective_sandbox_policy(
                        &ws_path,
                        mode,
                        self.config_bundle().get_preferences(),
                        &base,
                    )
                }
            }
        } else {
            let base: SandboxPolicy = self.engine().sandbox_engine().policy();
            SessionWorkspaceServices::effective_sandbox_policy(
                &ws_path,
                mode,
                self.config_bundle().get_preferences(),
                &base,
            )
        };
        let sb_label: String = next_sandbox.get_mode().as_str().to_string();
        {
            let Self { engine, .. } = self;
            let _: AgentRpcResponse =
                engine.dispatch_rpc(AgentRpcRequest::SetPermissionMode { mode });
            engine.set_sandbox_policy(next_sandbox);
        }
        let _: Result<(), String> = self.persist_threads();
        vec![SessionEvent::PermissionChanged {
            thread_id: active_id,
            mode,
            sandbox_mode: sb_label,
        }]
    }

    /// Toggles or explicitly sets YOLO mode on the active thread with full pre-YOLO sandbox save/restore semantics.
    ///
    /// # Arguments
    ///
    /// - `Option<bool>` - `Some(true)` to enable YOLO, `Some(false)` to disable YOLO, or `None` to toggle.
    ///
    /// # Returns
    ///
    /// - `Vec<SessionEvent>` - Emitted permission change events.
    pub fn toggle_yolo(&mut self, explicit: Option<bool>) -> Vec<SessionEvent> {
        let active_id: String = self.active_thread_id().to_string();
        let cur: PermissionMode = self
            .resolve_effective_config(&active_id)
            .get_permission_mode();
        let enable: bool = explicit.unwrap_or(!cur.is_yolo());
        let next: PermissionMode = if enable {
            PermissionMode::Yolo
        } else {
            PermissionMode::AutoSafe
        };
        self.set_permission_mode(next)
    }

    /// Updates persisted sandbox mode preferences and applies the new [`SandboxPolicy`] to the runtime engine.
    ///
    /// # Arguments
    ///
    /// - `SandboxMode` - Target sandbox confinement mode.
    /// - `bool` - Explicit user acknowledgement required for `FullAccess` or `Disabled`.
    ///
    /// # Returns
    ///
    /// - `Result<SandboxPolicy, String>` - Applied sandbox policy or confirmation error.
    pub fn set_sandbox_mode(
        &mut self,
        mode: SandboxMode,
        confirmed: bool,
    ) -> Result<SandboxPolicy, String> {
        if matches!(mode, SandboxMode::FullAccess | SandboxMode::Disabled) && !confirmed {
            return Err(ERR_SANDBOX_CONFIRM_REQUIRED.to_string());
        }
        {
            let Self { config_bundle, .. } = self;
            let _: &mut UserPreferences = config_bundle
                .get_mut_preferences()
                .set_sandbox_mode(mode.as_str().to_string());
        }
        let active_id: String = self.active_thread_id().to_string();
        let cfg: ResolvedSessionConfig = self.resolve_effective_config(&active_id);
        let ws: PathBuf = PathBuf::from(cfg.get_workspace_path());
        let base: SandboxPolicy = self.engine().sandbox_engine().policy();
        let next: SandboxPolicy = SessionWorkspaceServices::effective_sandbox_policy(
            &ws,
            cfg.get_permission_mode(),
            self.config_bundle().get_preferences(),
            &base,
        );
        self.engine().set_sandbox_policy(next.clone());
        let _: Result<(), String> = self.persist_config();
        Ok(next)
    }

    /// Updates the active thread's local workspace root directory and refreshes runtime progressive discovery and sandbox roots.
    ///
    /// # Arguments
    ///
    /// - `&Path` - New local workspace directory path.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Normalized workspace path string or validation error.
    pub fn set_workspace_path(&mut self, path: &Path) -> Result<String, String> {
        let next_str: String = path.to_string_lossy().trim().to_string();
        if next_str.is_empty() {
            return Err("Workspace path cannot be empty".to_string());
        }
        if let Some(thread) = self.active_thread_mut() {
            let _: &mut ConversationThread = thread.set_workspace_path(Some(next_str.clone()));
        }
        self.sync_engine_to_active_thread();
        let _: Result<(), String> = self.persist_threads();
        Ok(next_str)
    }

    /// Selects a local model profile by exact ID, case-insensitive ID, model ID, or display name for the active thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Profile identifier or model query string.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<SessionEvent>, String>` - Emitted [`SessionEvent::ModelChanged`] and [`SessionEvent::CatalogUpdated`] events or not-found error.
    pub fn select_local_model(&mut self, query: &str) -> Result<Vec<SessionEvent>, String> {
        let needle: &str = query.trim();
        let matched: ModelProviderProfile = self
            .config_bundle()
            .get_models()
            .get_profiles()
            .iter()
            .find(|p: &&ModelProviderProfile| {
                !p.get_id().starts_with(EPHEMERAL_PROFILE_ID_PREFIX)
                    && (p.get_id().eq_ignore_ascii_case(needle)
                        || p.get_model_id().eq_ignore_ascii_case(needle)
                        || p.get_name().eq_ignore_ascii_case(needle))
            })
            .cloned()
            .ok_or_else(|| format!("local model profile `{needle}` not found"))?;
        let active_id: String = self.active_thread_id().to_string();
        let pid: String = matched.get_id().clone();
        if let Some(thread) = self.active_thread_mut() {
            let _: &mut ConversationThread = thread
                .set_model_profile_id(Some(pid.clone()))
                .set_model_source(ThreadModelSource::Local);
        }
        let _: Result<(), String> = self.persist_threads();
        let catalog: CategorizedModelCatalog = self.categorized_model_catalog();
        Ok(vec![
            SessionEvent::ModelChanged {
                thread_id: active_id,
                profile_id: pid,
                source: ThreadModelSource::Local,
            },
            SessionEvent::CatalogUpdated { catalog },
        ])
    }

    /// Selects a sanitized remote host model profile residing on `peer_id` for the active thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired remote PC device identifier.
    /// - `&str` - Remote model profile identifier advertised by that peer.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<SessionEvent>, String>` - Emitted model and catalog events or validation error.
    pub fn select_remote_model(
        &mut self,
        peer_id: &str,
        profile_id: &str,
    ) -> Result<Vec<SessionEvent>, String> {
        let peer: PairedPcProfile = self
            .remote_coordinator()
            .find_peer(peer_id)
            .cloned()
            .ok_or_else(|| format!("paired peer `{peer_id}` not found"))?;
        let resolved_pid: String = self
            .remote_coordinator()
            .cached_models(peer_id)
            .iter()
            .find(|m: &&RemoteModelCatalogEntry| {
                m.get_profile_id().eq_ignore_ascii_case(profile_id.trim())
                    || m.get_model_id().eq_ignore_ascii_case(profile_id.trim())
            })
            .map(|m: &RemoteModelCatalogEntry| m.get_profile_id().clone())
            .ok_or_else(|| format!("remote model `{profile_id}` not found on peer `{peer_id}`"))?;
        let source: ThreadModelSource = ThreadModelSource::Remote {
            pc_id: peer_id.to_string(),
            profile_id: resolved_pid.clone(),
        };
        let active_id: String = self.active_thread_id().to_string();
        if let Some(thread) = self.active_thread_mut() {
            let _: &mut ConversationThread = thread
                .set_model_source(source.clone())
                .set_execution_target(ThreadExecutionTarget::RemotePc {
                    pc_id: peer.get_id().clone(),
                    pc_name: peer.get_name().clone(),
                });
        }
        let _: Result<(), String> = self.persist_threads();
        let catalog: CategorizedModelCatalog = self.categorized_model_catalog();
        Ok(vec![
            SessionEvent::ModelChanged {
                thread_id: active_id,
                profile_id: resolved_pid,
                source,
            },
            SessionEvent::CatalogUpdated { catalog },
        ])
    }

    /// Inserts or replaces a local [`ModelProviderProfile`] in the configuration store (automatically redacting plaintext secrets into the vault) and optionally activates it globally and on the active thread.
    ///
    /// # Arguments
    ///
    /// - `ModelProviderProfile` - Local model provider profile to store.
    /// - `bool` - When `true`, activates this profile globally and on the active thread.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on update or persistence error.
    pub fn upsert_local_model_profile(
        &mut self,
        profile: ModelProviderProfile,
        make_active: bool,
    ) -> Result<(), String> {
        let pid: String = profile.get_id().clone();
        {
            let Self {
                config_bundle,
                secrets_vault,
                ..
            } = self;
            config_bundle
                .get_mut_models()
                .upsert_profile(profile, make_active)?;
            let _: bool = AgentConfigStore::redact_bundle_secrets(config_bundle, secrets_vault);
        }
        if make_active && let Some(thread) = self.active_thread_mut() {
            let _: &mut ConversationThread = thread
                .set_model_profile_id(Some(pid.clone()))
                .set_model_source(ThreadModelSource::Local);
        }
        self.remote_coordinator().sync_local_host_catalog(
            self.config_bundle().get_models(),
            self.secrets_vault(),
            &pid,
        );
        self.persist_config()?;
        let _: Result<(), String> = self.persist_threads();
        Ok(())
    }

    /// Configures and activates a custom local model profile directly from `/model set <base_url> <model_id> [api_key] [wire_api]`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Upstream base URL.
    /// - `&str` - Upstream model identifier.
    /// - `&str` - Optional raw API key or `{env:...}` reference.
    /// - `ProviderWireApi` - Selected HTTP wire protocol dialect.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<SessionEvent>, String>` - Emitted model and catalog events or validation error.
    pub fn configure_model_direct(
        &mut self,
        base_url: &str,
        model_id: &str,
        api_key: &str,
        wire_api: ProviderWireApi,
    ) -> Result<Vec<SessionEvent>, String> {
        let pid: String = slug_profile_id(model_id);
        let profile: ModelProviderProfile = ModelProviderProfile::new(
            pid.clone(),
            model_id.trim().to_string(),
            wire_api,
            base_url.trim().to_string(),
            api_key.trim().to_string(),
            model_id.trim().to_string(),
        );
        profile.validate()?;
        self.upsert_local_model_profile(profile, true)?;
        let active_id: String = self.active_thread_id().to_string();
        let catalog: CategorizedModelCatalog = self.categorized_model_catalog();
        Ok(vec![
            SessionEvent::ModelChanged {
                thread_id: active_id,
                profile_id: pid,
                source: ThreadModelSource::Local,
            },
            SessionEvent::CatalogUpdated { catalog },
        ])
    }

    /// Routes raw user input through [`SlashCommandRouter::parse_and_execute`] and dispatches plain prompts immediately onto the active thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw slash command or plain prompt text.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<SessionEvent>, String>` - Emitted session events or command/dispatch error.
    pub fn submit_input(&mut self, raw_input: &str) -> Result<Vec<SessionEvent>, String> {
        match SlashCommandRouter::parse_and_execute(self, raw_input)? {
            SlashDispatchOutcome::Handled { events, .. } => Ok(events),
            SlashDispatchOutcome::DispatchPrompt { prompt } => {
                self.submit_prompt(&prompt, Vec::new())
            }
        }
    }

    /// Submits a plain user prompt (plus optional multimodal attachments) on the active thread, queuing it FIFO if a turn is already running or dispatching a local/remote streaming turn immediately.
    ///
    /// # Arguments
    ///
    /// - `&str` - User prompt text.
    /// - `Vec<LlmMediaAttachment>` - Optional multimodal attachments carried on the trailing user turn.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<SessionEvent>, String>` - Emitted `TurnStarted` or queue notice events, or dispatch error.
    pub fn submit_prompt(
        &mut self,
        prompt: &str,
        attachments: Vec<LlmMediaAttachment>,
    ) -> Result<Vec<SessionEvent>, String> {
        let active_id: String = self.active_thread_id().to_string();
        if self.turn_orchestrator().is_thread_running(&active_id) {
            if let Some(thread) = self.active_thread_mut() {
                thread.get_mut_queued_prompts().push(prompt.to_string());
            }
            let _: Result<(), String> = self.persist_threads();
            return Ok(vec![SessionEvent::Notice {
                thread_id: active_id,
                message: format!("Queued follow-up prompt ({} chars)", prompt.chars().count()),
            }]);
        }
        let clean_display: String = WireHistoryBuilder::sanitize_user_display(prompt);
        let msg_id: String = self.next_message_id();
        let now_ts: String = AgentRuntimeEngine::current_timestamp();
        let conv_attachments: Vec<ConversationAttachment> = attachments
            .iter()
            .map(|a: &LlmMediaAttachment| {
                ConversationAttachment::new(
                    a.get_filename().clone(),
                    a.get_mime_type().clone(),
                    String::new(),
                )
            })
            .collect();
        let mut user_msg: ConversationMessage = ConversationMessage::new(
            msg_id,
            ConversationRole::User,
            CHAT_AUTHOR_USER.to_string(),
            now_ts.clone(),
            if clean_display.is_empty() {
                prompt.trim().to_string()
            } else {
                clean_display
            },
        );
        let _: &mut ConversationMessage = user_msg.set_attachments(conv_attachments);
        if let Some(thread) = self.active_thread_mut() {
            if thread.get_messages().is_empty()
                && thread.get_title().as_str() == CONVERSATION_DEFAULT_THREAD_TITLE
            {
                let derived: String = WireHistoryBuilder::derive_thread_title(prompt);
                let _: &mut ConversationThread = thread.set_title(derived);
            }
            thread.get_mut_messages().push(user_msg);
            let _: &mut ConversationThread = thread
                .set_updated_at(now_ts)
                .set_last_run_status(ThreadRunStatus::Running);
        }
        let (messages_snap, supplements_snap): (
            Vec<ConversationMessage>,
            BTreeMap<String, Vec<String>>,
        ) = match self.find_thread(&active_id) {
            Some(t) => (
                t.get_messages().clone(),
                t.get_message_wire_supplements().clone(),
            ),
            None => (Vec::new(), BTreeMap::new()),
        };
        let wire_history: Vec<LlmChatMessage> = WireHistoryBuilder::build_llm_history_with_fallback(
            &messages_snap,
            &supplements_snap,
            &attachments,
            prompt,
        );
        let _: Result<(), String> = self.persist_threads();
        self.dispatch_exact_history_turn(&active_id, wire_history)
    }

    /// Dispatches a local or remote streaming agent turn for `thread_id` using an exact pre-built protocol `history` (used for initial prompts, approval resumptions, and `/retry` continuations).
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning conversation thread identifier.
    /// - `Vec<LlmChatMessage>` - Exact outbound protocol conversation history.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<SessionEvent>, String>` - Emitted [`SessionEvent::TurnStarted`] event or dispatch error.
    pub fn dispatch_exact_history_turn(
        &mut self,
        thread_id: &str,
        exact_history: Vec<LlmChatMessage>,
    ) -> Result<Vec<SessionEvent>, String> {
        let cfg: ResolvedSessionConfig = self.resolve_effective_config(thread_id);
        let (charter, prompt_snapshot, model_source): (
            TaskCharter,
            Option<FrozenPromptSnapshot>,
            ThreadModelSource,
        ) = match self.find_thread(thread_id) {
            Some(t) => (
                t.get_task_charter().clone(),
                t.try_get_prompt_snapshot().clone(),
                t.get_model_source().clone(),
            ),
            None => return Err(ERR_THREAD_NOT_FOUND.to_string()),
        };
        let persona_opt: Option<String> = {
            let raw: &str = self
                .config_bundle()
                .get_preferences()
                .get_custom_system_persona()
                .trim();
            if raw.is_empty() {
                None
            } else {
                Some(raw.to_string())
            }
        };
        let compact_threshold_pct: u8 = self
            .config_bundle()
            .get_preferences()
            .get_auto_compact_threshold_pct();
        let target: ThreadExecutionTarget = cfg.get_execution_target().clone();
        if let ThreadExecutionTarget::RemotePc { ref pc_id, .. } = target {
            let peer: PairedPcProfile = self
                .remote_coordinator()
                .find_peer(pc_id)
                .cloned()
                .ok_or_else(|| format!("paired peer `{pc_id}` not found"))?;
            let (selection, display_model_id, runtime_prof): (
                RemoteChatModelSelection,
                String,
                ModelProviderProfile,
            ) = match &model_source {
                ThreadModelSource::Remote { profile_id, .. } => {
                    let model_lbl: String = self
                        .remote_coordinator()
                        .cached_models(pc_id)
                        .iter()
                        .find(|m: &&RemoteModelCatalogEntry| {
                            m.get_profile_id().eq_ignore_ascii_case(profile_id)
                        })
                        .map(|m: &RemoteModelCatalogEntry| m.get_model_id().clone())
                        .unwrap_or_else(|| profile_id.clone());
                    let mut stub: ModelProviderProfile = ModelProviderProfile::default();
                    let _: &mut ModelProviderProfile = stub
                        .set_id(profile_id.clone())
                        .set_model_id(model_lbl.clone());
                    (
                        RemoteChatModelSelection::RemoteProfile {
                            profile_id: profile_id.clone(),
                        },
                        model_lbl,
                        stub,
                    )
                }
                ThreadModelSource::Local => {
                    let local_prof_opt: Option<ModelProviderProfile> =
                        SessionConfigResolver::resolve_model_profile(
                            self.find_thread(thread_id),
                            self.config_bundle().get_preferences(),
                            self.config_bundle().get_models(),
                        );
                    if let Some(raw_prof) = local_prof_opt {
                        let resolved: ModelProviderProfile =
                            SessionConfigResolver::resolve_profile_secrets_for_runtime(
                                &raw_prof,
                                self.secrets_vault(),
                            );
                        let raw_key: String = resolved.get_api_key().clone();
                        let (sel, _lease): (RemoteChatModelSelection, ActiveEphemeralLease) = self
                            .remote_coordinator_mut()
                            .prepare_ephemeral_local_model_selection(
                                thread_id,
                                &peer,
                                &resolved,
                                &raw_key,
                                DEFAULT_EPHEMERAL_LEASE_TTL_SECS,
                            )?;
                        let lbl: String = resolved.get_model_id().clone();
                        (sel, lbl, resolved)
                    } else {
                        let lbl: String = peer.get_model_label().clone();
                        let mut stub: ModelProviderProfile = ModelProviderProfile::default();
                        let _: &mut ModelProviderProfile = stub.set_model_id(lbl.clone());
                        (RemoteChatModelSelection::RemoteDefault, lbl, stub)
                    }
                }
            };
            let mut req: TurnDispatchRequest = TurnDispatchRequest::new(
                thread_id.to_string(),
                exact_history,
                runtime_prof,
                cfg.get_permission_mode(),
                PathBuf::from(cfg.get_workspace_path()),
            );
            let _: &mut TurnDispatchRequest = req
                .set_custom_system_persona(persona_opt)
                .set_charter(charter)
                .set_compact_threshold_pct(compact_threshold_pct)
                .set_prompt_snapshot(prompt_snapshot)
                .set_remote_peer(Some(peer))
                .set_remote_model_selection(selection);
            let _: u64 = self.turn_orchestrator_mut().spawn_remote_turn(req)?;
            if let Some(thread) = self.find_thread_mut(thread_id) {
                let _: &mut ConversationThread =
                    thread.set_last_run_status(ThreadRunStatus::Running);
            }
            return Ok(vec![SessionEvent::TurnStarted {
                thread_id: thread_id.to_string(),
                model_id: display_model_id,
                is_remote: true,
            }]);
        }
        let raw_profile: ModelProviderProfile = SessionConfigResolver::resolve_model_profile(
            self.find_thread(thread_id),
            self.config_bundle().get_preferences(),
            self.config_bundle().get_models(),
        )
        .ok_or_else(|| ERR_NO_ACTIVE_MODEL_PROFILE.to_string())?;
        let runtime_profile: ModelProviderProfile =
            SessionConfigResolver::resolve_profile_secrets_for_runtime(
                &raw_profile,
                self.secrets_vault(),
            );
        let model_id: String = runtime_profile.get_model_id().clone();
        let mut req: TurnDispatchRequest = TurnDispatchRequest::new(
            thread_id.to_string(),
            exact_history,
            runtime_profile,
            cfg.get_permission_mode(),
            PathBuf::from(cfg.get_workspace_path()),
        );
        let _: &mut TurnDispatchRequest = req
            .set_custom_system_persona(persona_opt)
            .set_charter(charter)
            .set_compact_threshold_pct(compact_threshold_pct)
            .set_prompt_snapshot(prompt_snapshot);
        let engine: AgentRuntimeEngine = self.engine().clone();
        let plugin_registry: Arc<RwLock<PluginRegistry>> = Arc::clone(self.plugin_registry());
        let blackboard: CoordinationBlackboard = self.blackboard().clone();
        let prefs: UserPreferences = self.config_bundle().get_preferences().clone();
        let _: u64 = self.turn_orchestrator_mut().spawn_local_turn(
            req,
            engine,
            plugin_registry,
            blackboard,
            &prefs,
        )?;
        if let Some(thread) = self.find_thread_mut(thread_id) {
            let _: &mut ConversationThread = thread.set_last_run_status(ThreadRunStatus::Running);
        }
        Ok(vec![SessionEvent::TurnStarted {
            thread_id: thread_id.to_string(),
            model_id,
            is_remote: false,
        }])
    }

    /// Polls all active streaming turns without blocking, updates threads, sub-agents, approvals, and analytics, persists changes on terminal events, and automatically dispatches any queued follow-up prompts.
    ///
    /// # Returns
    ///
    /// - `Vec<SessionEvent>` - Ordered list of live and terminal session events emitted during this poll cycle.
    pub fn poll_events(&mut self) -> Vec<SessionEvent> {
        let active_id: String = self.active_thread_id().to_string();
        let cfg: ResolvedSessionConfig = self.resolve_effective_config(&active_id);
        let default_ws: String = cfg.get_workspace_path().clone();
        let default_perm: PermissionMode = cfg.get_permission_mode();
        let default_out: ChatOutputLevel = cfg.get_output_level();
        let (mut events, queued_followups): (Vec<SessionEvent>, Vec<(String, String)>) = {
            let Self {
                threads,
                subagent_coordinator,
                approval_coordinator,
                remote_coordinator,
                analytics_store,
                subagent_scheduler,
                turn_orchestrator,
                next_msg_seq,
                ..
            } = self;
            let mut targets: TurnPollTargets<'_> = (
                threads,
                subagent_coordinator,
                approval_coordinator,
                remote_coordinator,
                analytics_store,
                subagent_scheduler,
            );
            turn_orchestrator.poll_runs(
                &mut targets,
                (&default_ws, default_perm, default_out),
                &mut || -> String {
                    let seq: u64 = *next_msg_seq;
                    *next_msg_seq = seq.saturating_add(1);
                    format!("{SESSION_MSG_ID_PREFIX}{seq}")
                },
            )
        };
        let has_terminal: bool = events.iter().any(|ev: &SessionEvent| {
            matches!(
                ev,
                SessionEvent::TurnCompleted { .. }
                    | SessionEvent::TurnFailed { .. }
                    | SessionEvent::TurnCancelled { .. }
                    | SessionEvent::SubagentFinished { .. }
            )
        });
        if has_terminal {
            let _: Result<(), String> = self.persist_threads();
        }
        for (tid, next_prompt) in queued_followups.into_iter() {
            if tid == self.active_thread_id() {
                match self.submit_prompt(&next_prompt, Vec::new()) {
                    Ok(follow_events) => events.extend(follow_events),
                    Err(err_msg) => events.push(SessionEvent::Error {
                        thread_id: tid,
                        message: err_msg,
                    }),
                }
            }
        }
        events
    }

    /// Resolves a pending permission approval on its owning thread, executes the tool (locally or remotely, with optional `switch_to_yolo` or one-shot `bypass_sandbox`), and automatically resumes the suspended LLM turn when ready.
    ///
    /// # Arguments
    ///
    /// - `&str` - Pending approval identifier (`apr-...`).
    /// - `bool` - `true` to approve and execute; `false` to deny.
    /// - `bool` - When `true` alongside `approved`, elevates the owning thread and engine to YOLO mode.
    /// - `bool` - When `true` alongside `approved`, performs a one-shot unrestricted sandbox escalation strictly for this tool call.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<SessionEvent>, String>` - Emitted resolution, permission, and automatic resume events, or error.
    pub fn resolve_approval(
        &mut self,
        approval_id: &str,
        approved: bool,
        switch_to_yolo: bool,
        bypass_sandbox: bool,
    ) -> Result<Vec<SessionEvent>, String> {
        let owner_tid_opt: Option<String> = self
            .approval_coordinator()
            .find_owner_thread(approval_id, self.threads());
        let remote_peer: Option<PairedPcProfile> = owner_tid_opt
            .as_deref()
            .and_then(|tid: &str| self.find_thread(tid))
            .and_then(|t: &ConversationThread| match t.get_execution_target() {
                ThreadExecutionTarget::RemotePc { pc_id, .. } => {
                    self.remote_coordinator().find_peer(pc_id).cloned()
                }
                ThreadExecutionTarget::Local => None,
            });
        if approved && switch_to_yolo && remote_peer.is_none() {
            let target_tid: String = owner_tid_opt
                .clone()
                .unwrap_or_else(|| self.active_thread_id().to_string());
            let prev_cfg: ResolvedSessionConfig = self.resolve_effective_config(&target_tid);
            if !prev_cfg.get_permission_mode().is_yolo() {
                let current_sb: SandboxPolicy = self.engine().sandbox_engine().policy();
                let Self {
                    approval_coordinator,
                    ..
                } = self;
                approval_coordinator.save_pre_yolo_sandbox(&target_tid, current_sb);
            }
        }
        let outcome: ApprovalResolutionOutcome = {
            let Self {
                approval_coordinator,
                engine,
                threads,
                ..
            } = self;
            approval_coordinator.resolve_approval(
                approval_id,
                (approved, switch_to_yolo, bypass_sandbox),
                engine,
                remote_peer.as_ref(),
                threads,
            )?
        };
        let mut events: Vec<SessionEvent> = Vec::new();
        if approved && switch_to_yolo && remote_peer.is_none() {
            events.extend(self.set_permission_mode(PermissionMode::Yolo));
        }
        match outcome {
            ApprovalResolutionOutcome::NotFound => {
                events.push(SessionEvent::Error {
                    thread_id: self.active_thread_id().to_string(),
                    message: format!("Pending approval `{approval_id}` not found"),
                });
            }
            ApprovalResolutionOutcome::Denied {
                thread_id,
                approval_id: denied_id,
                reason,
            } => {
                if let Some(thread) = self.find_thread_mut(&thread_id) {
                    let _: &mut ConversationThread =
                        thread.set_last_run_status(ThreadRunStatus::Idle);
                }
                events.push(SessionEvent::ApprovalResolved {
                    thread_id: thread_id.clone(),
                    approval_id: denied_id,
                    approved: false,
                    remaining: 0,
                });
                events.push(SessionEvent::Notice {
                    thread_id,
                    message: reason,
                });
            }
            ApprovalResolutionOutcome::StillWaiting {
                thread_id,
                remaining,
            } => {
                events.push(SessionEvent::ApprovalResolved {
                    thread_id,
                    approval_id: approval_id.to_string(),
                    approved: true,
                    remaining,
                });
            }
            ApprovalResolutionOutcome::ReadyToResume { thread_id, convo } => {
                events.push(SessionEvent::ApprovalResolved {
                    thread_id: thread_id.clone(),
                    approval_id: approval_id.to_string(),
                    approved: true,
                    remaining: 0,
                });
                let resumed_events: Vec<SessionEvent> =
                    self.dispatch_exact_history_turn(&thread_id, convo)?;
                events.extend(resumed_events);
            }
        }
        let _: Result<(), String> = self.persist_threads();
        Ok(events)
    }

    /// Cancels any active streaming turn on the currently active thread and revokes any active ephemeral lease.
    ///
    /// # Returns
    ///
    /// - `Vec<SessionEvent>` - Emitted cancellation and lease revocation events.
    pub fn cancel_active_turn(&mut self) -> Vec<SessionEvent> {
        let active_id: String = self.active_thread_id().to_string();
        self.cancel_turn_for_thread(&active_id)
    }

    /// Cancels any active streaming turn on `thread_id` and revokes any active ephemeral lease bound to that thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier to cancel.
    ///
    /// # Returns
    ///
    /// - `Vec<SessionEvent>` - Emitted cancellation and lease revocation events.
    pub fn cancel_turn_for_thread(&mut self, thread_id: &str) -> Vec<SessionEvent> {
        let remote_peer: Option<PairedPcProfile> =
            self.find_thread(thread_id)
                .and_then(|t: &ConversationThread| match t.get_execution_target() {
                    ThreadExecutionTarget::RemotePc { pc_id, .. } => {
                        self.remote_coordinator().find_peer(pc_id).cloned()
                    }
                    ThreadExecutionTarget::Local => None,
                });
        let cancelled: bool = self
            .turn_orchestrator_mut()
            .cancel_turn(thread_id, remote_peer.as_ref());
        let mut events: Vec<SessionEvent> = Vec::new();
        if let Some(lease) = self
            .remote_coordinator()
            .active_lease_for_thread(thread_id)
            .cloned()
        {
            let revoked: bool = self
                .remote_coordinator_mut()
                .revoke_ephemeral_lease_for_thread(thread_id)
                .unwrap_or(false);
            events.push(SessionEvent::EphemeralLeaseRevoked {
                thread_id: thread_id.to_string(),
                lease_id: lease.get_lease_id().clone(),
                revoked,
            });
        }
        if cancelled {
            if let Some(thread) = self.find_thread_mut(thread_id) {
                let _: &mut ConversationThread = thread.set_last_run_status(ThreadRunStatus::Idle);
            }
            let _: Result<(), String> = self.persist_threads();
            events.push(SessionEvent::TurnCancelled {
                thread_id: thread_id.to_string(),
            });
        }
        events
    }

    /// Retries the most recent failed or trailing user turn on the active thread using any captured [`FailedTurnResumeCheckpoint`].
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional explicit replacement prompt when no checkpoint exists.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<SessionEvent>, String>` - Emitted turn start events or error when nothing can be retried.
    pub fn retry_failed_turn(
        &mut self,
        explicit_prompt: Option<&str>,
    ) -> Result<Vec<SessionEvent>, String> {
        let active_id: String = self.active_thread_id().to_string();
        let checkpoint_opt: Option<FailedTurnResumeCheckpoint> = self
            .turn_orchestrator_mut()
            .take_failed_checkpoint(&active_id);
        if let Some(ref cp) = checkpoint_opt
            && let Some(thread) = self.find_thread_mut(&active_id)
        {
            let err_id: &str = cp.get_error_message_id().as_str();
            thread
                .get_mut_messages()
                .retain(|m: &ConversationMessage| m.get_id().as_str() != err_id);
        }
        let (messages_snap, supplements_snap): (
            Vec<ConversationMessage>,
            BTreeMap<String, Vec<String>>,
        ) = match self.find_thread(&active_id) {
            Some(t) => (
                t.get_messages().clone(),
                t.get_message_wire_supplements().clone(),
            ),
            None => return Err(ERR_THREAD_NOT_FOUND.to_string()),
        };
        let fallback_prompt: String = explicit_prompt
            .map(str::trim)
            .filter(|s: &&str| !s.is_empty())
            .map(str::to_string)
            .or_else(|| {
                messages_snap
                    .iter()
                    .rev()
                    .find(|m: &&ConversationMessage| m.get_role() == ConversationRole::User)
                    .map(|m: &ConversationMessage| m.get_content().clone())
            })
            .unwrap_or_default();
        if checkpoint_opt.is_none() && fallback_prompt.trim().is_empty() {
            return Err(ERR_NOTHING_TO_RETRY.to_string());
        }
        let resume_history: Vec<LlmChatMessage> = TurnOrchestrator::build_retry_resume_history(
            checkpoint_opt.as_ref(),
            &messages_snap,
            &supplements_snap,
            &fallback_prompt,
        );
        self.dispatch_exact_history_turn(&active_id, resume_history)
    }

    /// Compacts older conversation turns on the active thread into a structured deterministic handover summary after capturing an `AutoBeforeCompact` snapshot.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Concise compaction summary notice or error when history is too short.
    pub fn compact_active_thread(&mut self) -> Result<String, String> {
        let active_id: String = self.active_thread_id().to_string();
        let (msg_count, snapshot_ok): (usize, bool) = match self.find_thread(&active_id) {
            Some(t) => (
                t.get_messages().len(),
                !self.storage_paths().get_memory_only(),
            ),
            None => return Err(ERR_THREAD_NOT_FOUND.to_string()),
        };
        if msg_count <= 2 {
            return Err(ERR_NOTHING_TO_COMPACT.to_string());
        }
        if snapshot_ok && let Some(thread) = self.find_thread(&active_id) {
            let _: Result<SessionSnapshotRecord, String> =
                SessionWorkspaceServices::create_snapshot(
                    self.storage_paths().get_data_dir(),
                    thread,
                    SNAPSHOT_LABEL_BEFORE_COMPACT,
                    SessionSnapshotTrigger::AutoBeforeCompact,
                    DEFAULT_SNAPSHOT_MAX_KEEP,
                );
        }
        let keep_tail: usize = 2;
        let split_at: usize = msg_count.saturating_sub(keep_tail);
        let msg_id: String = self.next_message_id();
        let now_ts: String = AgentRuntimeEngine::current_timestamp();
        if let Some(thread) = self.find_thread_mut(&active_id) {
            let older: Vec<ConversationMessage> =
                thread.get_mut_messages().drain(..split_at).collect();
            let mut summary_lines: Vec<String> = vec![format!(
                "{COMPACT_SUMMARY_MARKER}: condensed {} earlier message(s).",
                older.len()
            )];
            for item in older.iter().take(6) {
                let preview: String = WireHistoryBuilder::derive_thread_title(item.get_content());
                summary_lines.push(format!("- [{}] {preview}", item.get_role().as_str()));
            }
            let handover: ConversationMessage = ConversationMessage::new(
                msg_id,
                ConversationRole::Assistant,
                CHAT_AUTHOR_CLIENT.to_string(),
                now_ts.clone(),
                summary_lines.join("\n"),
            );
            thread.get_mut_messages().insert(0, handover);
            thread.get_mut_task_charter().record_compaction();
            let _: &mut ConversationThread =
                thread.set_prompt_snapshot(None).set_updated_at(now_ts);
        }
        let _: Result<(), String> = self.persist_threads();
        Ok(format!(
            "Compacted {split_at} earlier message(s); retained latest {keep_tail} turn(s)."
        ))
    }

    /// Collects all live secret values from the local vault and paired peers for guaranteed privacy redaction on transcript export.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Non-empty secret strings to scrub.
    #[must_use]
    pub fn collect_known_secrets(&self) -> Vec<String> {
        let mut secrets: Vec<String> = Vec::new();
        for val in self.secrets_vault().get_secrets().values() {
            let trimmed: &str = val.trim();
            if !trimmed.is_empty() {
                secrets.push(trimmed.to_string());
            }
        }
        for peer in self.remote_coordinator().peers().iter() {
            let tok: &str = peer.get_token().trim();
            if !tok.is_empty() {
                secrets.push(tok.to_string());
            }
        }
        secrets
    }

    /// Atomically persists all conversation threads to `threads.json` through the configured [`SessionStorageHooks`].
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on commit or error diagnostic.
    pub fn persist_threads(&self) -> Result<(), String> {
        let Self {
            storage_hooks,
            threads,
            active_thread_id,
            ..
        } = self;
        let bundle: PersistedConversationBundle = PersistedConversationBundle::new(
            CONVERSATION_BUNDLE_VERSION,
            active_thread_id.clone(),
            threads.clone(),
        );
        ThreadStorePersistence::save_bundle(storage_hooks.as_ref(), &bundle)
    }

    /// Atomically persists all paired remote PCs to `paired_pcs.json` through the configured [`SessionStorageHooks`].
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on commit or error diagnostic.
    pub fn persist_paired_pcs(&self) -> Result<(), String> {
        let Self {
            storage_hooks,
            remote_coordinator,
            ..
        } = self;
        let store: PairedPcStore = remote_coordinator.to_store();
        ThreadStorePersistence::save_paired_pcs(storage_hooks.as_ref(), &store)
    }

    /// Persists the unified redacted `config.json` and owner-only `secrets.json` (no-op in memory-only mode).
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on commit or filesystem error.
    pub fn persist_config(&mut self) -> Result<(), String> {
        let Self {
            storage_paths,
            config_bundle,
            secrets_vault,
            ..
        } = self;
        if storage_paths.get_memory_only() {
            let _: bool = AgentConfigStore::redact_bundle_secrets(config_bundle, secrets_vault);
            return Ok(());
        }
        let (redacted_bundle, updated_vault): (ClientConfigBundle, SecretVaultStore) =
            AgentConfigStore::save_bundle_with_vault(
                storage_paths.get_config_path(),
                config_bundle,
                secrets_vault,
            )?;
        *config_bundle = redacted_bundle;
        *secrets_vault = updated_vault;
        Ok(())
    }

    /// Returns a reference to the underlying [`AgentRuntimeEngine`].
    ///
    /// # Returns
    ///
    /// - `&AgentRuntimeEngine` - Active runtime engine handle.
    #[must_use]
    pub fn engine(&self) -> &AgentRuntimeEngine {
        let Self { engine, .. } = self;
        engine
    }

    /// Returns a reference to the shared microkernel [`PluginRegistry`].
    ///
    /// # Returns
    ///
    /// - `&Arc<RwLock<PluginRegistry>>` - Shared plugin registry lock.
    #[must_use]
    pub fn plugin_registry(&self) -> &Arc<RwLock<PluginRegistry>> {
        let Self {
            plugin_registry, ..
        } = self;
        plugin_registry
    }

    /// Returns a reference to the shared [`CoordinationBlackboard`].
    ///
    /// # Returns
    ///
    /// - `&CoordinationBlackboard` - Shared blackboard handle.
    #[must_use]
    pub fn blackboard(&self) -> &CoordinationBlackboard {
        let Self { blackboard, .. } = self;
        blackboard
    }

    /// Returns a reference to the shared [`AsyncSubAgentScheduler`].
    ///
    /// # Returns
    ///
    /// - `&AsyncSubAgentScheduler` - Shared sub-agent scheduler handle.
    #[must_use]
    pub fn subagent_scheduler(&self) -> &AsyncSubAgentScheduler {
        let Self {
            subagent_scheduler, ..
        } = self;
        subagent_scheduler
    }

    /// Returns a reference to the shared [`AnalyticsStore`].
    ///
    /// # Returns
    ///
    /// - `&AnalyticsStore` - Shared session analytics store.
    #[must_use]
    pub fn analytics_store(&self) -> &AnalyticsStore {
        let Self {
            analytics_store, ..
        } = self;
        analytics_store
    }

    /// Returns a reference to the shared [`VoiceEngineHandle`].
    ///
    /// # Returns
    ///
    /// - `&VoiceEngineHandle` - Shared voice engine handle.
    #[must_use]
    pub fn voice_engine(&self) -> &VoiceEngineHandle {
        let Self { voice_engine, .. } = self;
        voice_engine
    }

    /// Returns an immutable reference to [`RemotePeerCoordinator`].
    ///
    /// # Returns
    ///
    /// - `&RemotePeerCoordinator` - Remote peer coordinator reference.
    #[must_use]
    pub fn remote_coordinator(&self) -> &RemotePeerCoordinator {
        let Self {
            remote_coordinator, ..
        } = self;
        remote_coordinator
    }

    /// Returns a mutable reference to [`RemotePeerCoordinator`].
    ///
    /// # Returns
    ///
    /// - `&mut RemotePeerCoordinator` - Mutable remote peer coordinator reference.
    pub fn remote_coordinator_mut(&mut self) -> &mut RemotePeerCoordinator {
        let Self {
            remote_coordinator, ..
        } = self;
        remote_coordinator
    }

    /// Returns an immutable reference to [`ApprovalCoordinator`].
    ///
    /// # Returns
    ///
    /// - `&ApprovalCoordinator` - Approval coordinator reference.
    #[must_use]
    pub fn approval_coordinator(&self) -> &ApprovalCoordinator {
        let Self {
            approval_coordinator,
            ..
        } = self;
        approval_coordinator
    }

    /// Returns a mutable reference to [`ApprovalCoordinator`].
    ///
    /// # Returns
    ///
    /// - `&mut ApprovalCoordinator` - Mutable approval coordinator reference.
    pub fn approval_coordinator_mut(&mut self) -> &mut ApprovalCoordinator {
        let Self {
            approval_coordinator,
            ..
        } = self;
        approval_coordinator
    }

    /// Returns an immutable reference to [`SubagentTreeCoordinator`].
    ///
    /// # Returns
    ///
    /// - `&SubagentTreeCoordinator` - Sub-agent tree coordinator reference.
    #[must_use]
    pub fn subagent_coordinator(&self) -> &SubagentTreeCoordinator {
        let Self {
            subagent_coordinator,
            ..
        } = self;
        subagent_coordinator
    }

    /// Returns an immutable reference to [`TurnOrchestrator`].
    ///
    /// # Returns
    ///
    /// - `&TurnOrchestrator` - Turn orchestrator reference.
    #[must_use]
    pub fn turn_orchestrator(&self) -> &TurnOrchestrator {
        let Self {
            turn_orchestrator, ..
        } = self;
        turn_orchestrator
    }

    /// Returns a mutable reference to [`TurnOrchestrator`].
    ///
    /// # Returns
    ///
    /// - `&mut TurnOrchestrator` - Mutable turn orchestrator reference.
    pub fn turn_orchestrator_mut(&mut self) -> &mut TurnOrchestrator {
        let Self {
            turn_orchestrator, ..
        } = self;
        turn_orchestrator
    }

    /// Returns an immutable reference to [`ClientConfigBundle`].
    ///
    /// # Returns
    ///
    /// - `&ClientConfigBundle` - Unified client configuration bundle.
    #[must_use]
    pub fn config_bundle(&self) -> &ClientConfigBundle {
        let Self { config_bundle, .. } = self;
        config_bundle
    }

    /// Returns a mutable reference to [`ClientConfigBundle`].
    ///
    /// # Returns
    ///
    /// - `&mut ClientConfigBundle` - Mutable client configuration bundle.
    pub fn config_bundle_mut(&mut self) -> &mut ClientConfigBundle {
        let Self { config_bundle, .. } = self;
        config_bundle
    }

    /// Returns an immutable reference to [`SecretVaultStore`].
    ///
    /// # Returns
    ///
    /// - `&SecretVaultStore` - Local secrets vault store.
    #[must_use]
    pub fn secrets_vault(&self) -> &SecretVaultStore {
        let Self { secrets_vault, .. } = self;
        secrets_vault
    }

    /// Returns an immutable reference to [`PersistentStoragePaths`].
    ///
    /// # Returns
    ///
    /// - `&PersistentStoragePaths` - Active persistent or memory-only storage paths.
    #[must_use]
    pub fn storage_paths(&self) -> &PersistentStoragePaths {
        let Self { storage_paths, .. } = self;
        storage_paths
    }
}
