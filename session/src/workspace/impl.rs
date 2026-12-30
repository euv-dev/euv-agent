use super::*;

/// Safe optional accessors for [`CategorizedModelEntry`].
impl CategorizedModelEntry {
    /// Returns the owning paired PC device identifier when this entry represents a remote model.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Paired PC identifier slice or `None` for local models.
    #[must_use]
    pub fn try_get_peer_id(&self) -> Option<&str> {
        let Self { peer_id, .. } = self;
        peer_id.as_deref()
    }
}

/// Safe optional accessors for [`CategorizedModelCatalog`].
impl CategorizedModelCatalog {
    /// Returns the active paired PC device identifier when connected.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Active paired PC identifier slice.
    #[must_use]
    pub fn try_get_active_peer_id(&self) -> Option<&str> {
        let Self { active_peer_id, .. } = self;
        active_peer_id.as_deref()
    }

    /// Returns the active paired PC display name when connected.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Active paired PC display name slice.
    #[must_use]
    pub fn try_get_active_peer_name(&self) -> Option<&str> {
        let Self {
            active_peer_name, ..
        } = self;
        active_peer_name.as_deref()
    }
}

/// Deterministic 3-tier session configuration, secret resolution, and categorized catalog builders on [`SessionConfigResolver`].
impl SessionConfigResolver {
    /// Resolves effective configuration for `thread` using strict 3-tier precedence (`Tier 3 Per-Session > Tier 2 New-Session Defaults > Tier 1 Boot/Global`).
    ///
    /// # Arguments
    ///
    /// - `Option<&ConversationThread>` - Optional conversation thread supplying Tier 3 per-session overrides.
    /// - `&UserPreferences` - Persisted user preferences supplying Tier 2 `NewSessionDefaults`.
    /// - `&ModelConfigStore` - Local model store supplying Tier 1 global active model profile.
    /// - `&Path` - Tier 1 boot workspace root directory.
    /// - `PermissionMode` - Tier 1 global boot permission fallback.
    ///
    /// # Returns
    ///
    /// - `ResolvedSessionConfig` - Deterministic effective workspace, permission mode, model profile ID, output level, and execution target.
    #[must_use]
    pub fn resolve_effective_config(
        thread: Option<&ConversationThread>,
        prefs: &UserPreferences,
        models: &ModelConfigStore,
        boot_workspace: &Path,
        boot_permission: PermissionMode,
    ) -> ResolvedSessionConfig {
        let sanitized_prefs: UserPreferences = prefs.sanitized();
        let nsd: &NewSessionDefaults = sanitized_prefs.get_new_session_defaults();
        let tier3_ws: Option<String> = thread
            .and_then(|t: &ConversationThread| t.try_get_workspace_path().clone())
            .filter(|s: &String| !s.trim().is_empty());
        let tier2_ws: Option<String> = {
            let raw: &str = nsd.get_default_workspace_path().trim();
            if raw.is_empty() {
                None
            } else {
                Some(raw.to_string())
            }
        };
        let tier1_ws: String = boot_workspace.to_string_lossy().into_owned();
        let workspace_path: String = tier3_ws.or(tier2_ws).unwrap_or(tier1_ws);
        let tier2_perm: PermissionMode = nsd.get_default_permission_mode();
        let permission_mode: PermissionMode = thread
            .and_then(|t: &ConversationThread| t.try_get_permission_mode())
            .unwrap_or(if tier2_perm != PermissionMode::AskAlways {
                tier2_perm
            } else {
                boot_permission
            });
        let model_profile_id: String =
            Self::resolve_model_profile(thread, &sanitized_prefs, models)
                .map(|p: ModelProviderProfile| p.get_id().clone())
                .unwrap_or_default();
        let output_level: ChatOutputLevel = thread
            .and_then(|t: &ConversationThread| t.try_get_output_level())
            .unwrap_or_else(|| {
                let tier2_out: ChatOutputLevel = nsd.get_default_output_level();
                if tier2_out != ChatOutputLevel::AiOnly {
                    tier2_out
                } else {
                    sanitized_prefs.get_output_level()
                }
            });
        let execution_target: ThreadExecutionTarget = thread
            .map(|t: &ConversationThread| t.get_execution_target().clone())
            .unwrap_or_else(|| nsd.get_default_execution_target().clone());
        ResolvedSessionConfig::new(
            workspace_path,
            permission_mode,
            model_profile_id,
            output_level,
            execution_target,
        )
    }

    /// Resolves the validated local [`ModelProviderProfile`] for `thread` (`Tier 3 > Tier 2 > Tier 1 Active > First Profile`).
    ///
    /// # Arguments
    ///
    /// - `Option<&ConversationThread>` - Optional conversation thread supplying Tier 3 model override.
    /// - `&UserPreferences` - Persisted preferences supplying Tier 2 default model profile ID.
    /// - `&ModelConfigStore` - Local model profile store.
    ///
    /// # Returns
    ///
    /// - `Option<ModelProviderProfile>` - Validated local profile or `None` when store has no usable profiles.
    #[must_use]
    pub fn resolve_model_profile(
        thread: Option<&ConversationThread>,
        prefs: &UserPreferences,
        models: &ModelConfigStore,
    ) -> Option<ModelProviderProfile> {
        let profiles: &[ModelProviderProfile] = models.get_profiles().as_slice();
        if profiles.is_empty() {
            return None;
        }
        let tier3_id: Option<String> = thread
            .and_then(|t: &ConversationThread| t.try_get_model_profile_id().clone())
            .filter(|s: &String| !s.trim().is_empty());
        if let Some(pid) = tier3_id
            && let Some(found) = profiles.iter().find(|p: &&ModelProviderProfile| {
                !p.get_id().starts_with(EPHEMERAL_PROFILE_ID_PREFIX)
                    && p.get_id().eq_ignore_ascii_case(pid.trim())
            })
        {
            return Some(found.clone());
        }
        let tier2_id: &str = prefs
            .get_new_session_defaults()
            .get_default_model_profile_id()
            .trim();
        if !tier2_id.is_empty()
            && let Some(found) = profiles.iter().find(|p: &&ModelProviderProfile| {
                !p.get_id().starts_with(EPHEMERAL_PROFILE_ID_PREFIX)
                    && p.get_id().eq_ignore_ascii_case(tier2_id)
            })
        {
            return Some(found.clone());
        }
        models
            .active_profile()
            .filter(|p: &&ModelProviderProfile| {
                !p.get_id().starts_with(EPHEMERAL_PROFILE_ID_PREFIX)
            })
            .cloned()
            .or_else(|| {
                profiles
                    .iter()
                    .find(|p: &&ModelProviderProfile| {
                        !p.get_id().starts_with(EPHEMERAL_PROFILE_ID_PREFIX)
                    })
                    .cloned()
            })
    }

    /// Resolves `{secret:...}` and `{env:...}` references inside `profile` against `vault` for in-memory runtime execution without mutating persisted config.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Persisted or redacted model profile.
    /// - `&SecretVaultStore` - Local secrets vault store.
    ///
    /// # Returns
    ///
    /// - `ModelProviderProfile` - Runtime-ready profile with resolved API key and custom headers.
    #[must_use]
    pub fn resolve_profile_secrets_for_runtime(
        profile: &ModelProviderProfile,
        vault: &SecretVaultStore,
    ) -> ModelProviderProfile {
        let mut resolved: ModelProviderProfile = profile.clone();
        let resolved_key: String =
            AgentConfigStore::resolve_secret_value(profile.get_api_key(), vault);
        let _: &mut ModelProviderProfile = resolved.set_api_key(resolved_key);
        let mut next_headers: BTreeMap<String, String> = BTreeMap::new();
        for (hk, hv) in profile.get_custom_headers().iter() {
            let resolved_val: String = if EphemeralCrypto::is_sensitive_header_key(hk)
                || SecretVaultStore::is_secret_ref(hv)
                || SecretVaultStore::is_env_ref(hv)
            {
                AgentConfigStore::resolve_secret_value(hv, vault)
            } else {
                hv.clone()
            };
            let _: Option<String> = next_headers.insert(hk.clone(), resolved_val);
        }
        let _: &mut ModelProviderProfile = resolved.set_custom_headers(next_headers);
        resolved
    }

    /// Builds a strictly sanitized [`CategorizedModelCatalog`] separating local and remote models with zero secrets exposed.
    ///
    /// # Arguments
    ///
    /// - `&ModelConfigStore` - Local configured model profiles.
    /// - `Option<&PairedPcProfile>` - Currently active paired remote PC, if any.
    /// - `&[RemoteModelCatalogEntry]` - Sanitized remote model entries cached for `active_peer`.
    /// - `&ThreadModelSource` - Active thread model source (`Local` vs `Remote`).
    /// - `&str` - Active thread model profile identifier.
    ///
    /// # Returns
    ///
    /// - `CategorizedModelCatalog` - Secret-free categorized model catalog.
    #[must_use]
    pub fn build_categorized_catalog(
        models: &ModelConfigStore,
        active_peer: Option<&PairedPcProfile>,
        remote_entries: &[RemoteModelCatalogEntry],
        active_source: &ThreadModelSource,
        active_profile_id: &str,
    ) -> CategorizedModelCatalog {
        let mut local_models: Vec<CategorizedModelEntry> = Vec::new();
        for prof in models.get_profiles().iter() {
            let pid: &str = prof.get_id().trim();
            if pid.is_empty() || pid.starts_with(EPHEMERAL_PROFILE_ID_PREFIX) {
                continue;
            }
            let display_name: String = if prof.get_name().trim().is_empty() {
                prof.get_model_id().clone()
            } else {
                prof.get_name().clone()
            };
            let is_active: bool = matches!(active_source, ThreadModelSource::Local)
                && pid.eq_ignore_ascii_case(active_profile_id.trim());
            let has_api_key: bool = !prof.get_api_key().trim().is_empty();
            local_models.push(CategorizedModelEntry {
                profile_id: pid.to_string(),
                display_name,
                model_id: prof.get_model_id().clone(),
                wire_api: prof.get_wire_api(),
                context_window: prof.get_context_window(),
                is_remote: false,
                peer_id: None,
                is_active,
                has_api_key,
            });
        }
        let mut remote_models: Vec<CategorizedModelEntry> = Vec::new();
        if let Some(peer) = active_peer {
            let peer_id: &str = peer.get_id().as_str();
            for entry in remote_entries.iter() {
                let is_active: bool = matches!(
                    active_source,
                    ThreadModelSource::Remote { pc_id, profile_id }
                        if pc_id.as_str() == peer_id
                            && profile_id.eq_ignore_ascii_case(entry.get_profile_id())
                );
                let cat_entry: CategorizedModelEntry = CategorizedModelEntry {
                    profile_id: entry.get_profile_id().clone(),
                    display_name: entry.get_display_name().clone(),
                    model_id: entry.get_model_id().clone(),
                    wire_api: entry.get_wire_api(),
                    context_window: entry.get_context_window(),
                    is_remote: true,
                    peer_id: Some(peer_id.to_string()),
                    is_active,
                    has_api_key: entry.get_has_api_key(),
                };
                remote_models.push(cat_entry);
            }
        }
        CategorizedModelCatalog::new(
            local_models,
            remote_models,
            active_peer.map(|p: &PairedPcProfile| p.get_id().clone()),
            active_peer.map(|p: &PairedPcProfile| p.get_name().clone()),
            active_source.clone(),
            active_profile_id.to_string(),
        )
    }
}

/// Plugin bootstrap, sandbox policy resolution, privacy exports, and snapshot helpers on [`SessionWorkspaceServices`].
impl SessionWorkspaceServices {
    /// Initializes the microkernel [`PluginRegistry`] with all first-party plugins and synchronizes registered skill packs into `engine`.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Active runtime engine.
    /// - `(&Path, PermissionMode, &Path)` - Tuple `(workspace_root, permission_mode, data_dir)`.
    /// - `&PluginRegistryConfig` - Persisted plugin enablement overrides.
    /// - `AsyncSubAgentScheduler` - Shared sub-agent scheduler.
    /// - `AnalyticsStore` - Shared usage analytics store.
    /// - `VoiceEngineHandle` - Shared voice engine handle.
    ///
    /// # Returns
    ///
    /// - `PluginRegistry` - Ready microkernel plugin registry.
    #[must_use]
    pub fn init_plugin_registry(
        engine: &AgentRuntimeEngine,
        context: (&Path, PermissionMode, &Path),
        plugin_cfg: &PluginRegistryConfig,
        scheduler: AsyncSubAgentScheduler,
        analytics_store: AnalyticsStore,
        voice_engine: VoiceEngineHandle,
    ) -> PluginRegistry {
        let (workspace_root, permission_mode, data_dir): (&Path, PermissionMode, &Path) = context;
        let mut registry: PluginRegistry = PluginRegistry::create(
            workspace_root.to_path_buf(),
            permission_mode,
            data_dir.join(FILE_PLUGINS_JSON),
            data_dir.join(DIR_PLUGINS),
            RuntimeExternalToolExecutor::create_shared(engine.clone()),
        );
        FirstPartyPlugins::register_all_with_voice(
            &mut registry,
            scheduler,
            analytics_store,
            voice_engine,
        );
        registry.apply_persisted_config(plugin_cfg);
        let _: usize = engine.sync_registry_skill_packs(&registry);
        registry
    }

    /// Computes the effective [`SandboxPolicy`] for `workspace_root`: YOLO grants unrestricted confirmed `FullAccess`/`AllowAll` without OS isolation, while non-YOLO respects `UserPreferences` (and enforces `ReadOnly` in `PlanReadOnly`).
    ///
    /// # Arguments
    ///
    /// - `&Path` - Active workspace root directory.
    /// - `PermissionMode` - Active execution permission posture.
    /// - `&UserPreferences` - Persisted user sandbox preferences.
    /// - `&SandboxPolicy` - Baseline sandbox policy supplying command allow/deny lists and resource limits.
    ///
    /// # Returns
    ///
    /// - `SandboxPolicy` - Effective sandbox policy ready to apply to [`AgentRuntimeEngine`].
    #[must_use]
    pub fn effective_sandbox_policy(
        workspace_root: &Path,
        permission_mode: PermissionMode,
        prefs: &UserPreferences,
        base: &SandboxPolicy,
    ) -> SandboxPolicy {
        if permission_mode.is_yolo() {
            return SandboxPolicy::full_access_confirmed(workspace_root.to_path_buf());
        }
        let mut policy: SandboxPolicy = base.clone();
        let read_paths: Vec<PathBuf> = prefs
            .get_sandbox_allowed_read_paths()
            .iter()
            .map(PathBuf::from)
            .collect();
        let write_paths: Vec<PathBuf> = prefs
            .get_sandbox_allowed_write_paths()
            .iter()
            .map(PathBuf::from)
            .collect();
        let denied_paths: Vec<PathBuf> = prefs
            .get_sandbox_denied_paths()
            .iter()
            .map(PathBuf::from)
            .collect();
        let parsed_mode: SandboxMode =
            SandboxMode::parse(prefs.get_sandbox_mode()).unwrap_or(SandboxMode::WorkspaceWrite);
        let effective_mode: SandboxMode = if permission_mode == PermissionMode::PlanReadOnly {
            SandboxMode::ReadOnly
        } else {
            parsed_mode
        };
        let network: SandboxNetworkPolicy = if effective_mode == SandboxMode::ReadOnly {
            SandboxNetworkPolicy::DenyAll
        } else {
            parse_sandbox_network_pref(prefs.get_sandbox_network())
        };
        let (full_ok, dis_ok, eff_require_os): (bool, bool, bool) = match effective_mode {
            SandboxMode::FullAccess => (true, false, false),
            SandboxMode::Disabled => (false, true, false),
            _ => (false, false, prefs.get_sandbox_require_os_isolation()),
        };
        let _: &mut SandboxPolicy = policy
            .set_workspace_root(workspace_root.to_path_buf())
            .set_mode(effective_mode)
            .set_full_access_confirmed(full_ok)
            .set_disabled_override(dis_ok)
            .set_allowed_read_paths(read_paths)
            .set_allowed_write_paths(write_paths)
            .set_denied_paths(denied_paths)
            .set_network(network)
            .set_require_os_isolation(eff_require_os);
        policy
    }

    /// Exports `thread` as a privacy-sanitized Markdown transcript guaranteed free of `known_secrets`.
    ///
    /// # Arguments
    ///
    /// - `&ConversationThread` - Source conversation thread.
    /// - `&str` - Workspace display label.
    /// - `&[String]` - Known runtime secret strings to scrub and verify absent.
    ///
    /// # Returns
    ///
    /// - `Result<SanitizedExportPayload, String>` - Verified Markdown export payload or redaction/serialization error.
    pub fn export_thread_markdown(
        thread: &ConversationThread,
        workspace_label: &str,
        known_secrets: &[String],
    ) -> Result<SanitizedExportPayload, String> {
        let input: ConversationExportInput =
            build_export_input(thread, workspace_label, known_secrets);
        SanitizedExportPayload::export_transcript(&input, ExportFormat::Markdown)
    }

    /// Exports `thread` as a privacy-sanitized JSON transcript guaranteed free of `known_secrets`.
    ///
    /// # Arguments
    ///
    /// - `&ConversationThread` - Source conversation thread.
    /// - `&str` - Workspace display label.
    /// - `&[String]` - Known runtime secret strings to scrub and verify absent.
    ///
    /// # Returns
    ///
    /// - `Result<SanitizedExportPayload, String>` - Verified JSON export payload or redaction/serialization error.
    pub fn export_thread_json(
        thread: &ConversationThread,
        workspace_label: &str,
        known_secrets: &[String],
    ) -> Result<SanitizedExportPayload, String> {
        let input: ConversationExportInput =
            build_export_input(thread, workspace_label, known_secrets);
        SanitizedExportPayload::export_transcript(&input, ExportFormat::Json)
    }

    /// Lists lightweight metadata summaries of all persisted snapshots for `thread_id`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Persistent agent data directory.
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `Vec<SessionSnapshotSummary>` - Ordered snapshot summaries (oldest first).
    #[must_use]
    pub fn list_snapshots(data_dir: &Path, thread_id: &str) -> Vec<SessionSnapshotSummary> {
        let bundle: SessionSnapshotBundle = SessionSnapshotStore::load_bundle(data_dir, thread_id);
        bundle
            .get_snapshots()
            .iter()
            .map(SessionSnapshotRecord::to_summary)
            .collect()
    }

    /// Captures and atomically appends a new point-in-time snapshot of `thread` inside `data_dir`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Persistent agent data directory.
    /// - `&ConversationThread` - Source conversation thread.
    /// - `&str` - Human-readable snapshot label (blank uses trigger default).
    /// - `SessionSnapshotTrigger` - Trigger reason classifying why the snapshot was taken.
    /// - `usize` - Maximum number of newest snapshots to retain.
    ///
    /// # Returns
    ///
    /// - `Result<SessionSnapshotRecord, String>` - Newly persisted snapshot record or I/O error.
    pub fn create_snapshot(
        data_dir: &Path,
        thread: &ConversationThread,
        label: &str,
        trigger: SessionSnapshotTrigger,
        max_keep: usize,
    ) -> Result<SessionSnapshotRecord, String> {
        let existing: SessionSnapshotBundle =
            SessionSnapshotStore::load_bundle(data_dir, thread.get_id());
        let seq_hint: usize = existing.get_snapshots().len().saturating_add(1);
        let record: SessionSnapshotRecord = build_snapshot_record(thread, label, trigger, seq_hint);
        let _: SessionSnapshotBundle =
            SessionSnapshotStore::append(data_dir, record.clone(), max_keep.max(1))?;
        Ok(record)
    }

    /// Rolls `thread` back to the snapshot matching `selector` after capturing an automatic `AutoBeforeRollback` safety snapshot.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Persistent agent data directory.
    /// - `&mut ConversationThread` - Active conversation thread restored in place.
    /// - `&str` - Snapshot selector (`"latest"`, exact ID, unique prefix, or 1-based newest-first index).
    /// - `usize` - Maximum number of newest snapshots to retain.
    ///
    /// # Returns
    ///
    /// - `Result<SessionSnapshotSummary, String>` - Summary of the restored snapshot or selector/I/O error.
    pub fn rollback_snapshot(
        data_dir: &Path,
        thread: &mut ConversationThread,
        selector: &str,
        max_keep: usize,
    ) -> Result<SessionSnapshotSummary, String> {
        let bundle: SessionSnapshotBundle =
            SessionSnapshotStore::load_bundle(data_dir, thread.get_id());
        let target_idx: usize =
            SessionSnapshotStore::resolve_index(bundle.get_snapshots(), selector)?;
        let target_record: SessionSnapshotRecord = bundle.get_snapshots()[target_idx].clone();
        let _: Result<SessionSnapshotRecord, String> = Self::create_snapshot(
            data_dir,
            thread,
            SNAPSHOT_LABEL_BEFORE_ROLLBACK,
            SessionSnapshotTrigger::AutoBeforeRollback,
            max_keep,
        );
        apply_snapshot_record_to_thread(thread, &target_record);
        Ok(target_record.to_summary())
    }
}
