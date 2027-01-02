use super::*;

/// Internal helpers for [`RuntimeInner`].
impl RuntimeInner {
    /// Returns the optional configured user home directory path.
    ///
    /// # Returns
    ///
    /// - `Option<&Path>` - User home directory reference when configured.
    #[must_use]
    pub(crate) fn user_home_path(&self) -> Option<&Path> {
        let Self { user_home, .. } = self;
        user_home.as_deref()
    }

    /// Installs a lock-free thread-safe [`SharedPluginDispatcher`] on this runtime engine for parallel worker-thread MCP and external plugin tool execution.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable runtime inner state.
    /// - `Option<SharedPluginDispatcher>` - Optional thread-safe plugin/MCP dispatcher.
    pub(crate) fn set_parallel_plugin_dispatcher(
        &mut self,
        dispatcher: Option<SharedPluginDispatcher>,
    ) {
        let Self {
            parallel_plugin_dispatcher,
            ..
        } = self;
        *parallel_plugin_dispatcher = ParallelPluginDispatcherHandle::from_option(dispatcher);
    }

    /// Clones the currently installed [`SharedPluginDispatcher`] when configured.
    ///
    /// # Returns
    ///
    /// - `Option<SharedPluginDispatcher>` - Active thread-safe dispatcher if configured.
    #[must_use]
    pub(crate) fn parallel_plugin_dispatcher(&self) -> Option<SharedPluginDispatcher> {
        let Self {
            parallel_plugin_dispatcher,
            ..
        } = self;
        parallel_plugin_dispatcher.clone_dispatcher()
    }

    /// Appends a monotonic [`PeerSyncEvent`] to the bounded synchronization ring buffer.
    ///
    /// # Arguments
    ///
    /// - `&str` - Originating device identifier.
    /// - `PeerSyncEventKind` - Event category.
    /// - `String` - Short human-readable summary.
    /// - `String` - Optional JSON details payload.
    pub(crate) fn push_event(
        &mut self,
        origin_device: &str,
        kind: PeerSyncEventKind,
        summary: String,
        payload_json: String,
    ) {
        let seq: u64 = self.get_next_event_seq();
        self.set_next_event_seq(seq.saturating_add(1));
        let event: PeerSyncEvent = PeerSyncEvent::new(
            seq,
            current_runtime_timestamp(),
            origin_device.to_string(),
            kind,
            summary,
            payload_json,
        );
        let list: &mut VecDeque<PeerSyncEvent> = self.get_mut_events();
        while list.len() >= MAX_SYNC_EVENTS {
            let _: Option<PeerSyncEvent> = list.pop_front();
        }
        list.push_back(event);
    }
}

/// Public API and unified RPC dispatcher for [`AgentRuntimeEngine`].
impl AgentRuntimeEngine {
    /// Returns the current Unix epoch timestamp in whole seconds across native and WebAssembly targets.
    ///
    /// # Returns
    ///
    /// - `u64` - Whole seconds elapsed since `UNIX_EPOCH` (`0` on guest WebAssembly without a host clock).
    #[must_use]
    pub fn current_epoch_secs() -> u64 {
        current_runtime_epoch_secs()
    }

    /// Creates a runtime engine rooted at `workspace_root` with strictly zero built-in prompts or skills.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Workspace root directory.
    /// - `Option<PathBuf>` - Optional user home directory for Tier 0 global rule discovery.
    /// - `DevicePlatform` - Host platform classification.
    /// - `PermissionMode` - Initial execution permission posture.
    ///
    /// # Returns
    ///
    /// - `Self` - Thread-safe runtime engine initialized with Tier 0 metadata discovery.
    #[must_use]
    pub fn create(
        workspace_root: PathBuf,
        user_home: Option<PathBuf>,
        platform: DevicePlatform,
        mode: PermissionMode,
    ) -> Self {
        let ws_text: String = workspace_root.to_string_lossy().to_string();
        let device: PeerDeviceInfo = PeerDeviceInfo::new(
            format!(
                "{DEFAULT_LOCAL_DEVICE_ID}-{}",
                platform.display_label().to_ascii_lowercase()
            ),
            format!(
                "{DEFAULT_LOCAL_DISPLAY_NAME} ({})",
                platform.display_label()
            ),
            platform,
            ws_text,
            String::new(),
            mode,
            mode.is_yolo(),
        );
        let progressive: ProgressiveContextState =
            scan_tier0_metadata(&workspace_root, user_home.as_deref());
        let permission: PermissionPolicy = PermissionPolicy::with_mode(mode);
        let swarm: SwarmSession = SwarmSession::new_idle(DEFAULT_SWARM_MODEL.to_string());
        let base_sandbox_policy: SandboxPolicy =
            SandboxPolicy::workspace_write(workspace_root.clone());
        let (sandbox, pre_yolo_sandbox_policy): (SandboxEngine, Option<SandboxPolicy>) =
            if mode.is_yolo() {
                (
                    SandboxEngine::new(SandboxPolicy::disabled_with_override(
                        workspace_root.clone(),
                    )),
                    Some(base_sandbox_policy),
                )
            } else {
                (SandboxEngine::new(base_sandbox_policy), None)
            };
        let mut inner: RuntimeInner = RuntimeInner::new(
            device,
            workspace_root,
            permission,
            progressive,
            swarm,
            sandbox,
        );
        inner.set_pre_yolo_sandbox_policy(pre_yolo_sandbox_policy);
        inner.set_user_home(user_home);
        inner.set_next_event_seq(1);
        inner.set_next_dynamic_event_seq(1);
        Self {
            inner: Arc::new(RwLock::new(inner)),
        }
    }

    /// Registers a lock-free thread-safe [`SharedPluginDispatcher`] enabling parallel worker-thread MCP and external plugin tool execution.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Runtime engine handle.
    /// - `Option<SharedPluginDispatcher>` - Optional thread-safe plugin/MCP dispatcher.
    pub fn set_parallel_plugin_dispatcher(&self, dispatcher: Option<SharedPluginDispatcher>) {
        let Self { inner } = self;
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = safe_rwlock_write(inner);
        guard.set_parallel_plugin_dispatcher(dispatcher);
    }

    /// Returns the currently registered thread-safe [`SharedPluginDispatcher`], if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Runtime engine handle.
    ///
    /// # Returns
    ///
    /// - `Option<SharedPluginDispatcher>` - Cloned thread-safe plugin/MCP dispatcher when configured.
    #[must_use]
    pub fn parallel_plugin_dispatcher(&self) -> Option<SharedPluginDispatcher> {
        let Self { inner } = self;
        let guard: RwLockReadGuard<'_, RuntimeInner> = safe_rwlock_read(inner);
        guard.parallel_plugin_dispatcher()
    }

    /// Acquires a shared read guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockReadGuard<'_, RuntimeInner>` - Shared read guard over internal runtime state.
    fn read_inner(&self) -> RwLockReadGuard<'_, RuntimeInner> {
        let Self { inner } = self;
        safe_rwlock_read(inner)
    }

    /// Acquires an exclusive write guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockWriteGuard<'_, RuntimeInner>` - Exclusive write guard over internal runtime state.
    fn write_inner(&self) -> RwLockWriteGuard<'_, RuntimeInner> {
        let Self { inner } = self;
        safe_rwlock_write(inner)
    }

    /// Updates the advertised local peer bridge URL stored on device metadata.
    ///
    /// # Arguments
    ///
    /// - `String` - Reachable HTTP bridge URL.
    pub fn set_bridge_url(&self, bridge_url: String) {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        guard.get_mut_device().set_bridge_url(bridge_url);
    }

    /// Returns a cloned snapshot of this node's device identity and active permission posture.
    ///
    /// # Returns
    ///
    /// - `PeerDeviceInfo` - Current device metadata snapshot.
    #[must_use]
    pub fn device_info(&self) -> PeerDeviceInfo {
        let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
        guard.get_device().clone()
    }

    /// Returns a cloned snapshot of this node's active [`PermissionPolicy`] including pending approval records.
    ///
    /// # Returns
    ///
    /// - `PermissionPolicy` - Active host execution permission policy snapshot.
    #[must_use]
    pub fn permission_policy_snapshot(&self) -> PermissionPolicy {
        let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
        guard.get_permission().clone()
    }

    /// Returns a cloned handle to the shared cross-platform [`SandboxEngine`] enforcing all tool and RPC operations.
    ///
    /// # Returns
    ///
    /// - `SandboxEngine` - Thread-safe sandbox engine handle.
    #[must_use]
    pub fn sandbox_engine(&self) -> SandboxEngine {
        let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
        guard.get_sandbox().clone()
    }

    /// Replaces the attached [`SandboxEngine`] handle (for sharing an application-level or parent-agent sandbox instance).
    ///
    /// # Arguments
    ///
    /// - `SandboxEngine` - Sandbox engine handle to attach.
    pub fn set_sandbox_engine(&self, sandbox: SandboxEngine) {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        guard.set_sandbox(sandbox);
    }

    /// Updates the active [`SandboxPolicy`] on this engine's attached [`SandboxEngine`].
    ///
    /// # Arguments
    ///
    /// - `SandboxPolicy` - Replacement sandbox policy.
    pub fn set_sandbox_policy(&self, policy: SandboxPolicy) {
        let sandbox: SandboxEngine = self.sandbox_engine();
        sandbox.set_policy(policy);
    }

    /// Updates only the attached sandbox's `workspace_root` while preserving all other confinement rules.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Replacement workspace root directory.
    pub fn sync_sandbox_workspace_root(&self, next_root: &Path) {
        let sandbox: SandboxEngine = self.sandbox_engine();
        sandbox.sync_workspace_root(next_root);
    }

    /// Evaluates `raw_path` relative to `root` against `sandbox`, returning the canonical path or the blocking [`SandboxDecision`].
    ///
    /// # Arguments
    ///
    /// - `&SandboxEngine` - Enforcing sandbox engine.
    /// - `&Path` - Active workspace root.
    /// - `&str` - Relative or absolute path string.
    /// - `SandboxAccessKind` - Requested filesystem access category.
    ///
    /// # Returns
    ///
    /// - `Result<PathBuf, SandboxDecision>` - Canonicalized resolved path or structured sandbox denial.
    fn check_sandboxed_path_decision(
        sandbox: &SandboxEngine,
        root: &Path,
        raw_path: &str,
        access: SandboxAccessKind,
    ) -> Result<PathBuf, SandboxDecision> {
        let backend: SandboxBackend = sandbox.capabilities().get_backend();
        if raw_path.contains('\0') {
            return Err(SandboxDecision::deny(
                backend,
                SB_RULE_NULL_BYTE,
                SB_ERR_NUL_BYTE.to_string(),
            ));
        }
        let canon_root: PathBuf = canonicalize_with_leaf(root, Path::new(""))
            .map_err(|err: String| SandboxDecision::deny(backend, SB_RULE_INVALID_PATH, err))?;
        let trimmed: &str = raw_path.trim();
        let canon_target: PathBuf = if trimmed.is_empty() || trimmed == "." {
            canon_root
        } else {
            canonicalize_with_leaf(&canon_root, Path::new(trimmed))
                .map_err(|err: String| SandboxDecision::deny(backend, SB_RULE_INVALID_PATH, err))?
        };
        if sandbox.policy().is_unrestricted() {
            return Ok(canon_target);
        }
        let decision: SandboxDecision = sandbox.check_path(&canon_target, access);
        if !decision.is_allowed() {
            return Err(decision);
        }
        Ok(canon_target)
    }

    /// Switches the attached sandbox engine into unrestricted disabled-override mode while preserving the prior sandbox policy for clean restoration when leaving YOLO.
    ///
    /// # Arguments
    ///
    /// - `&mut RuntimeInner` - Locked mutable runtime state.
    fn activate_yolo_sandbox(guard: &mut RuntimeInner) {
        if guard.get_mut_pre_yolo_sandbox_policy().is_none() {
            let previous: SandboxPolicy = guard.get_sandbox().policy();
            guard.set_pre_yolo_sandbox_policy(Some(previous));
        }
        let ws: PathBuf = guard.get_workspace_root().clone();
        guard
            .get_sandbox()
            .set_policy(SandboxPolicy::disabled_with_override(ws));
    }

    /// Restores the preserved pre-YOLO sandbox policy (updated with the current `workspace_root`) when leaving YOLO mode.
    ///
    /// # Arguments
    ///
    /// - `&mut RuntimeInner` - Locked mutable runtime state.
    fn restore_pre_yolo_sandbox(guard: &mut RuntimeInner) {
        let ws: PathBuf = guard.get_workspace_root().clone();
        if let Some(mut restored) = guard.get_mut_pre_yolo_sandbox_policy().take() {
            let _: &mut SandboxPolicy = restored.set_workspace_root(ws);
            guard.get_sandbox().set_policy(restored);
        }
    }

    /// Queues a new pending approval entry with its corresponding [`DeferredOperation`] for sandbox escalation or gated tool confirmation.
    ///
    /// # Arguments
    ///
    /// - `OperationCategory` - Functional operation category recorded on the approval and audit log.
    /// - `&str` - Command, path, or target summary displayed in the approval prompt.
    /// - `String` - Human-readable explanation of why approval is required.
    /// - `&str` - Originating device identifier.
    /// - `DeferredOperation` - Deferred execution payload invoked upon user approval.
    ///
    /// # Returns
    ///
    /// - `String` - Newly minted `apr-<seq>` approval identifier.
    pub(crate) fn queue_deferred_approval(
        &self,
        category: OperationCategory,
        target: &str,
        reason: String,
        origin_device: &str,
        deferred: DeferredOperation,
    ) -> String {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let ts: String = current_runtime_timestamp();
        let mode: PermissionMode = guard.get_permission().get_mode();
        let perm: &mut PermissionPolicy = guard.get_mut_permission();
        let seq: u64 = perm.get_next_seq();
        perm.set_next_seq(seq.saturating_add(1));
        let id_str: String = format!("apr-{seq}");
        let mut audit_entry: PermissionAuditEntry = PermissionAuditEntry::new(
            seq,
            ts.clone(),
            mode,
            category,
            target.to_string(),
            reason.clone(),
            PermissionVerdict::RequireApproval,
        );
        audit_entry.set_origin_device(origin_device.to_string());
        let audit_log: &mut Vec<PermissionAuditEntry> = perm.get_mut_audit_log();
        audit_log.push(audit_entry);
        if audit_log.len() > MAX_PERMISSION_AUDIT_LOG {
            let overflow: usize = audit_log.len() - MAX_PERMISSION_AUDIT_LOG;
            let _: Vec<PermissionAuditEntry> = audit_log.drain(0..overflow).collect();
        }
        perm.get_mut_pending().push(PendingApproval::new(
            id_str.clone(),
            category,
            target.to_string(),
            reason,
            origin_device.to_string(),
            ts,
        ));
        let _: Option<DeferredOperation> = guard
            .get_mut_deferred_ops()
            .insert(id_str.clone(), deferred);
        id_str
    }

    /// Evaluates the active [`PermissionPolicy`] for an omni tool action without attaching a deferred operation yet.
    ///
    /// # Arguments
    ///
    /// - `OperationCategory` - Functional operation category.
    /// - `&str` - Target file path, command, or URL summary.
    /// - `&str` - Originating device identifier.
    ///
    /// # Returns
    ///
    /// - `(PermissionVerdict, Option<String>)` - Policy verdict and optional pending approval identifier.
    pub(crate) fn evaluate_permission_for_tool(
        &self,
        category: OperationCategory,
        target: &str,
        origin_device: &str,
    ) -> (PermissionVerdict, Option<String>) {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let ts: String = current_runtime_timestamp();
        guard
            .get_mut_permission()
            .evaluate(category, target, origin_device, &ts)
    }

    /// Registers a [`DeferredOperation`] for an existing pending `approval_id`, optionally overriding its displayed rationale.
    ///
    /// # Arguments
    ///
    /// - `&str` - Existing pending approval identifier.
    /// - `Option<String>` - Optional replacement rationale describing sandbox escalation context.
    /// - `DeferredOperation` - Deferred operation payload executed upon approval.
    pub(crate) fn attach_deferred_operation(
        &self,
        approval_id: &str,
        reason_override: Option<String>,
        deferred: DeferredOperation,
    ) {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        if let Some(next_reason) = reason_override
            && let Some(item) = guard
                .get_mut_permission()
                .get_mut_pending()
                .iter_mut()
                .find(|entry: &&mut PendingApproval| entry.get_id() == approval_id)
        {
            item.set_reason(next_reason);
        }
        let _: Option<DeferredOperation> = guard
            .get_mut_deferred_ops()
            .insert(approval_id.to_string(), deferred);
    }

    /// Discards a newly created pending approval entry when pre-validation rejects an invalid request before queueing.
    ///
    /// # Arguments
    ///
    /// - `&str` - Pending approval identifier to remove.
    fn discard_pending_approval(&self, approval_id: &str) {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let _: Option<PendingApproval> = guard
            .get_mut_permission()
            .resolve_pending(approval_id, false);
        let _: Option<DeferredOperation> = guard.get_mut_deferred_ops().remove(approval_id);
    }

    /// Returns a one-shot disabled-override sandbox when `bypass` is `true`, otherwise clones `base_sandbox`.
    ///
    /// # Arguments
    ///
    /// - `&SandboxEngine` - Currently active sandbox engine.
    /// - `&Path` - Active workspace root directory.
    /// - `bool` - Whether one-shot sandbox bypass is enabled.
    ///
    /// # Returns
    ///
    /// - `SandboxEngine` - Effective sandbox engine for executing an approved operation.
    #[must_use]
    fn effective_sandbox_for(
        base_sandbox: &SandboxEngine,
        root: &Path,
        bypass: bool,
    ) -> SandboxEngine {
        if bypass {
            SandboxEngine::new(SandboxPolicy::disabled_with_override(root.to_path_buf()))
        } else {
            base_sandbox.clone()
        }
    }

    /// Returns the currently active workspace root directory path.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Configured workspace root directory.
    #[must_use]
    pub fn workspace_root(&self) -> PathBuf {
        let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
        guard.get_workspace_root().clone()
    }

    /// Returns the optional user home directory configured for this runtime engine (`None` in isolated headless sessions).
    ///
    /// # Returns
    ///
    /// - `Option<PathBuf>` - Configured user home directory when enabled.
    #[must_use]
    pub fn user_home(&self) -> Option<PathBuf> {
        let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
        guard.user_home_path().map(Path::to_path_buf)
    }

    /// Returns a read-only clone of the currently cached [`ProgressiveContextState`] without triggering a filesystem rescan or mutating active skills.
    ///
    /// # Returns
    ///
    /// - `ProgressiveContextState` - Cached progressive disclosure snapshot.
    #[must_use]
    pub fn progressive_snapshot(&self) -> ProgressiveContextState {
        let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
        guard.get_progressive().clone()
    }

    /// Reads a single discovered or active external skill into a compact JSON payload (`{ ok, skill_id, name, body_markdown, resource_paths }`) without dumping the full [`ProgressiveContextState`] or mutating shared cross-thread `active_skills`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Discovered or active external skill identifier.
    ///
    /// # Returns
    ///
    /// - `Result<Value, (String, String)>` - Compact single-skill JSON payload or `(error_code, message)` pair.
    pub fn read_single_skill_for_tool(&self, skill_id: &str) -> Result<Value, (String, String)> {
        let trimmed: &str = skill_id.trim();
        let (cached_hit, meta_hit): (Option<LoadedSkill>, Option<SkillMetadata>) = {
            let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
            let prog: &ProgressiveContextState = guard.get_progressive();
            let active: Option<LoadedSkill> = prog.get_active_skills().get(trimmed).cloned();
            let meta: Option<SkillMetadata> = prog
                .get_discovered()
                .iter()
                .find(|item: &&SkillMetadata| item.get_id() == trimmed)
                .cloned();
            (active, meta)
        };
        let (meta, body_markdown): (SkillMetadata, String) = if let Some(loaded) = cached_hit {
            (
                loaded.get_metadata().clone(),
                loaded.get_body_markdown().clone(),
            )
        } else if let Some(meta) = meta_hit {
            let raw: String =
                fs::read_to_string(meta.get_entry_path()).map_err(|_: io::Error| {
                    (
                        ERR_CODE_TOOL_UNAVAILABLE_PENDING_COMPACT.to_string(),
                        ERR_READ_SKILL_FAILED.to_string(),
                    )
                })?;
            let parsed: ParsedFrontmatter = ParsedFrontmatter::parse(&raw);
            let body: String = if parsed.get_body().trim().is_empty() {
                raw
            } else {
                parsed.get_body().clone()
            };
            (meta, body)
        } else {
            return Err((
                ERR_CODE_TOOL_UNAVAILABLE_PENDING_COMPACT.to_string(),
                ERR_SKILL_NOT_DISCOVERED.to_string(),
            ));
        };
        let mut resources_sorted: Vec<String> = meta.get_resource_paths().clone();
        resources_sorted.sort();
        let resource_vals: Vec<Value> = resources_sorted.into_iter().map(Value::String).collect();
        let mut obj: Map<String, Value> = Map::new();
        let _: Option<Value> = obj.insert(JKEY_OK.to_string(), Value::Bool(true));
        let _: Option<Value> = obj.insert(
            JKEY_SKILL_ID.to_string(),
            Value::String(meta.get_id().clone()),
        );
        let _: Option<Value> = obj.insert(
            JKEY_NAME.to_string(),
            Value::String(meta.get_name().clone()),
        );
        let _: Option<Value> =
            obj.insert(JKEY_BODY_MARKDOWN.to_string(), Value::String(body_markdown));
        let _: Option<Value> =
            obj.insert(JKEY_RESOURCE_PATHS.to_string(), Value::Array(resource_vals));
        Ok(Value::Object(obj))
    }

    /// Updates the configured user home directory for this runtime engine and immediately rescans Tier 0 progressive rules and skills.
    ///
    /// # Arguments
    ///
    /// - `Option<PathBuf>` - New persistent user home directory.
    ///
    /// # Returns
    ///
    /// - `ProgressiveContextState` - Refreshed Tier 0 progressive disclosure state.
    #[must_use]
    pub fn set_user_home(&self, user_home: Option<PathBuf>) -> ProgressiveContextState {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let ws: PathBuf = guard.get_workspace_root().clone();
        guard.set_user_home(user_home);
        let rescanned: ProgressiveContextState = scan_tier0_metadata(&ws, guard.user_home_path());
        guard.set_progressive(rescanned.clone());
        rescanned
    }

    /// Updates the workspace root directory and immediately rescans Tier 0 progressive metadata.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - New workspace root path.
    pub fn set_workspace_root(&self, next_root: PathBuf) {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let ws_text: String = next_root.to_string_lossy().to_string();
        guard.set_workspace_root(next_root.clone());
        guard.get_mut_device().set_workspace_root(ws_text);
        guard.get_sandbox().sync_workspace_root(&next_root);
        if let Some(ref mut saved_pol) = *guard.get_mut_pre_yolo_sandbox_policy() {
            let _: &mut SandboxPolicy = saved_pol.set_workspace_root(next_root.clone());
        }
        let scanned: ProgressiveContextState =
            scan_tier0_metadata(&next_root, guard.user_home_path());
        guard.set_progressive(scanned);
    }

    /// Returns the shared chat messages recorded on this node.
    ///
    /// # Returns
    ///
    /// - `Vec<AgentMessageRecord>` - Cloned shared chat turns.
    #[must_use]
    pub fn shared_chat_snapshot(&self) -> Vec<AgentMessageRecord> {
        let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
        guard.get_shared_chat().clone()
    }

    /// Registers Tier 0/1/2 skill packs from an enabled plugin directly into this engine's progressive discovery state.
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning enabled plugin identifier.
    /// - `&Path` - Local root directory of the plugin.
    /// - `&[PluginSkillPackSpec]` - Skill pack specifications from the plugin manifest.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of valid filesystem-backed plugin skills indexed into Tier 0 metadata.
    pub fn register_plugin_skill_packs(
        &self,
        plugin_id: &str,
        plugin_root: &Path,
        packs: &[PluginSkillPackSpec],
    ) -> usize {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        register_plugin_skill_packs(guard.get_mut_progressive(), plugin_id, plugin_root, packs)
    }

    /// Synchronizes Tier 0/1/2 skill packs from all currently enabled plugins in `registry` into this engine's progressive state.
    ///
    /// # Arguments
    ///
    /// - `&PluginRegistry` - Active microkernel plugin registry.
    ///
    /// # Returns
    ///
    /// - `usize` - Total count of enabled plugin skills indexed into Tier 0 metadata.
    pub fn sync_registry_skill_packs(&self, registry: &PluginRegistry) -> usize {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        register_enabled_registry_skill_packs(guard.get_mut_progressive(), registry)
    }

    /// Dispatches any [`AgentRpcRequest`] against this runtime engine (used identically for local and remote PC/Mobile calls).
    ///
    /// # Arguments
    ///
    /// - `AgentRpcRequest` - Typed RPC request payload.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Typed RPC response payload.
    pub fn dispatch_rpc(&self, request: AgentRpcRequest) -> AgentRpcResponse {
        match request {
            AgentRpcRequest::Ping => AgentRpcResponse::Pong {
                timestamp: current_runtime_timestamp(),
            },
            AgentRpcRequest::GetDeviceInfo => AgentRpcResponse::DeviceInfo(self.device_info()),
            AgentRpcRequest::ListDirectory { path, max_depth } => {
                self.handle_list_directory(&path, max_depth)
            }
            AgentRpcRequest::ReadFile { path, max_bytes } => {
                self.handle_read_file(&path, max_bytes)
            }
            AgentRpcRequest::DiffFile {
                path,
                proposed_content,
            } => {
                let root: PathBuf = self.workspace_root();
                let sandbox: SandboxEngine = self.sandbox_engine();
                let resolved: PathBuf = match resolve_sandboxed_path(
                    &sandbox,
                    &root,
                    &path,
                    SandboxAccessKind::Read,
                    false,
                ) {
                    Ok(p) => p,
                    Err(message) => {
                        return AgentRpcResponse::Error {
                            code: RPC_ERR_PERMISSION_DENIED.to_string(),
                            message,
                        };
                    }
                };
                let old_text: String =
                    read_resolved_file(&resolved, &path, DEFAULT_MAX_PREVIEW_BYTES)
                        .map(|item: FilePreviewPayload| item.get_content().clone())
                        .unwrap_or_default();
                AgentRpcResponse::DiffResult(compute_line_diff(&path, &old_text, &proposed_content))
            }
            AgentRpcRequest::WriteFile {
                path,
                content,
                origin_device,
            } => self.handle_write_file(&path, &content, &origin_device),
            AgentRpcRequest::GitClone {
                url,
                target_dir,
                origin_device,
            } => self.handle_git_clone(&url, target_dir.as_deref(), &origin_device),
            AgentRpcRequest::ExecuteCommand {
                command,
                cwd,
                harness,
                origin_device,
            } => self.handle_execute_command(&command, cwd.as_deref(), harness, &origin_device),
            AgentRpcRequest::SetPermissionMode { mode } => self.handle_set_permission_mode(mode),
            AgentRpcRequest::ResolveApproval {
                approval_id,
                approve,
                switch_to_yolo,
            } => self.handle_resolve_approval(&approval_id, approve, switch_to_yolo),
            AgentRpcRequest::ScanProgressiveRules { workspace_root } => {
                self.handle_scan_progressive(workspace_root)
            }
            AgentRpcRequest::LoadProgressiveSkill { skill_id } => {
                self.handle_load_progressive_skill(&skill_id)
            }
            AgentRpcRequest::LoadProgressiveResource { skill_id, rel_path } => {
                self.handle_load_progressive_resource(&skill_id, &rel_path)
            }
            AgentRpcRequest::UnloadProgressiveSkill { skill_id } => {
                self.handle_unload_progressive_skill(&skill_id)
            }
            AgentRpcRequest::SwarmStatus => self.handle_swarm_status(),
            AgentRpcRequest::SwarmDispatch { command, actor } => {
                self.handle_swarm_dispatch(command, &actor)
            }
            AgentRpcRequest::PushChatMessage { sender, content } => {
                self.handle_push_chat(sender, content)
            }
            AgentRpcRequest::PollEvents { after_seq } => self.handle_poll_events(after_seq),
        }
    }

    /// Lists a workspace or sandbox-authorized directory tree, escalating sandbox boundary denials to interactive approval when not in `PlanReadOnly`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Relative or absolute directory path.
    /// - `usize` - Maximum recursion depth.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Directory tree, pending approval escalation, or error.
    fn handle_list_directory(&self, path: &str, max_depth: usize) -> AgentRpcResponse {
        let (root, mode, dev_id): (PathBuf, PermissionMode, String) = {
            let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
            (
                guard.get_workspace_root().clone(),
                guard.get_permission().get_mode(),
                guard.get_device().get_device_id().clone(),
            )
        };
        let sandbox: SandboxEngine = self.sandbox_engine();
        let resolved: PathBuf = match Self::check_sandboxed_path_decision(
            &sandbox,
            &root,
            path,
            SandboxAccessKind::Read,
        ) {
            Ok(p) => p,
            Err(dec) => {
                if mode != PermissionMode::PlanReadOnly
                    && is_escalatable_sandbox_rule(dec.get_rule())
                {
                    let reason: String = format!(
                        "Sandbox boundary ({}): listing `{path}` ({})",
                        dec.get_rule(),
                        dec.get_reason()
                    );
                    let apr_id: String = self.queue_deferred_approval(
                        OperationCategory::ListDirectory,
                        path,
                        reason.clone(),
                        &dev_id,
                        DeferredOperation::ListDirectory {
                            path: path.to_string(),
                            bypass_sandbox: true,
                        },
                    );
                    let mut gated: CommandExecutionOutcome = CommandExecutionOutcome::new(
                        path.to_string(),
                        root.to_string_lossy().to_string(),
                        -1,
                        String::new(),
                        reason,
                        0,
                        PermissionVerdict::RequireApproval,
                    );
                    gated.set_approval_id(Some(apr_id));
                    return AgentRpcResponse::CommandResult(gated);
                }
                return AgentRpcResponse::Error {
                    code: RPC_ERR_PERMISSION_DENIED.to_string(),
                    message: format!("sandbox denied ({}): {}", dec.get_rule(), dec.get_reason()),
                };
            }
        };
        match list_resolved_directory_tree(&root, &resolved, max_depth) {
            Ok(tree) => AgentRpcResponse::DirectoryTree(tree),
            Err(message) => AgentRpcResponse::Error {
                code: RPC_ERR_EXECUTION_FAILED.to_string(),
                message,
            },
        }
    }

    /// Reads a workspace or sandbox-authorized file preview, escalating sandbox boundary denials to interactive approval when not in `PlanReadOnly`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Relative or absolute file path.
    /// - `usize` - Maximum preview byte length.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - File preview payload, pending approval escalation, or error.
    fn handle_read_file(&self, path: &str, max_bytes: usize) -> AgentRpcResponse {
        let (root, mode, dev_id): (PathBuf, PermissionMode, String) = {
            let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
            (
                guard.get_workspace_root().clone(),
                guard.get_permission().get_mode(),
                guard.get_device().get_device_id().clone(),
            )
        };
        let sandbox: SandboxEngine = self.sandbox_engine();
        let resolved: PathBuf = match Self::check_sandboxed_path_decision(
            &sandbox,
            &root,
            path,
            SandboxAccessKind::Read,
        ) {
            Ok(p) => p,
            Err(dec) => {
                if mode != PermissionMode::PlanReadOnly
                    && is_escalatable_sandbox_rule(dec.get_rule())
                {
                    let reason: String = format!(
                        "Sandbox boundary ({}): reading `{path}` ({})",
                        dec.get_rule(),
                        dec.get_reason()
                    );
                    let apr_id: String = self.queue_deferred_approval(
                        OperationCategory::ReadWorkspace,
                        path,
                        reason.clone(),
                        &dev_id,
                        DeferredOperation::ReadFile {
                            path: path.to_string(),
                            bypass_sandbox: true,
                        },
                    );
                    let mut gated: CommandExecutionOutcome = CommandExecutionOutcome::new(
                        path.to_string(),
                        root.to_string_lossy().to_string(),
                        -1,
                        String::new(),
                        reason,
                        0,
                        PermissionVerdict::RequireApproval,
                    );
                    gated.set_approval_id(Some(apr_id));
                    return AgentRpcResponse::CommandResult(gated);
                }
                return AgentRpcResponse::Error {
                    code: RPC_ERR_PERMISSION_DENIED.to_string(),
                    message: format!("sandbox denied ({}): {}", dec.get_rule(), dec.get_reason()),
                };
            }
        };
        match read_resolved_file(&resolved, path, max_bytes) {
            Ok(preview) => AgentRpcResponse::FilePreview(preview),
            Err(message) => AgentRpcResponse::Error {
                code: RPC_ERR_EXECUTION_FAILED.to_string(),
                message,
            },
        }
    }

    /// Evaluates permissions and atomically writes a file or queues an interactive approval (including sandbox boundary escalations).
    ///
    /// # Arguments
    ///
    /// - `&str` - Relative or absolute file path.
    /// - `&str` - Replacement file content.
    /// - `&str` - Originating device identifier.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Write result, gated outcome, or error.
    fn handle_write_file(
        &self,
        path: &str,
        content: &str,
        origin_device: &str,
    ) -> AgentRpcResponse {
        let (root, mode, verdict, approval_id): (
            PathBuf,
            PermissionMode,
            PermissionVerdict,
            Option<String>,
        ) = {
            let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
            let ts: String = current_runtime_timestamp();
            let active_mode: PermissionMode = guard.get_permission().get_mode();
            let (verdict, approval_id): (PermissionVerdict, Option<String>) = guard
                .get_mut_permission()
                .evaluate(OperationCategory::EditFile, path, origin_device, &ts);
            (
                guard.get_workspace_root().clone(),
                active_mode,
                verdict,
                approval_id,
            )
        };
        let sandbox: SandboxEngine = self.sandbox_engine();
        let write_check: Result<PathBuf, SandboxDecision> =
            Self::check_sandboxed_path_decision(&sandbox, &root, path, SandboxAccessKind::Write);
        if verdict != PermissionVerdict::Allow {
            if let Some(ref apr_id) = approval_id {
                let (bypass_sandbox, reason_override): (bool, Option<String>) = match &write_check {
                    Err(dec) if is_escalatable_sandbox_rule(dec.get_rule()) => (
                        true,
                        Some(format!(
                            "Sandbox boundary ({}): writing `{path}` ({})",
                            dec.get_rule(),
                            dec.get_reason()
                        )),
                    ),
                    _ => (false, None),
                };
                self.attach_deferred_operation(
                    apr_id,
                    reason_override,
                    DeferredOperation::WriteFile {
                        path: path.to_string(),
                        content: content.to_string(),
                        origin_device: origin_device.to_string(),
                        bypass_sandbox,
                    },
                );
            }
            let old_text: String = match Self::check_sandboxed_path_decision(
                &sandbox,
                &root,
                path,
                SandboxAccessKind::Read,
            ) {
                Ok(resolved_r) => read_resolved_file(&resolved_r, path, DEFAULT_MAX_PREVIEW_BYTES)
                    .map(|item: FilePreviewPayload| item.get_content().clone())
                    .unwrap_or_default(),
                Err(_) => String::new(),
            };
            let diff: FileDiffPayload = compute_line_diff(path, &old_text, content);
            let outcome: FileWriteOutcome =
                FileWriteOutcome::new(path.to_string(), 0, diff, verdict, approval_id);
            return AgentRpcResponse::FileWriteResult(outcome);
        }
        let resolved: PathBuf = match write_check {
            Ok(p) => p,
            Err(dec) => {
                if mode != PermissionMode::PlanReadOnly
                    && is_escalatable_sandbox_rule(dec.get_rule())
                {
                    let reason: String = format!(
                        "Sandbox boundary ({}): writing `{path}` ({})",
                        dec.get_rule(),
                        dec.get_reason()
                    );
                    let apr_id: String = self.queue_deferred_approval(
                        OperationCategory::EditFile,
                        path,
                        reason,
                        origin_device,
                        DeferredOperation::WriteFile {
                            path: path.to_string(),
                            content: content.to_string(),
                            origin_device: origin_device.to_string(),
                            bypass_sandbox: true,
                        },
                    );
                    let diff: FileDiffPayload = compute_line_diff(path, "", content);
                    let outcome: FileWriteOutcome = FileWriteOutcome::new(
                        path.to_string(),
                        0,
                        diff,
                        PermissionVerdict::RequireApproval,
                        Some(apr_id),
                    );
                    return AgentRpcResponse::FileWriteResult(outcome);
                }
                return AgentRpcResponse::Error {
                    code: RPC_ERR_PERMISSION_DENIED.to_string(),
                    message: format!("sandbox denied ({}): {}", dec.get_rule(), dec.get_reason()),
                };
            }
        };
        match write_resolved_file_atomic(&resolved, path, content) {
            Ok((bytes_written, diff)) => {
                let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
                guard.push_event(
                    origin_device,
                    PeerSyncEventKind::FileModified,
                    format!("Saved {path} ({bytes_written} B)"),
                    String::new(),
                );
                AgentRpcResponse::FileWriteResult(FileWriteOutcome::new(
                    path.to_string(),
                    bytes_written,
                    diff,
                    PermissionVerdict::Allow,
                    None,
                ))
            }
            Err(message) => AgentRpcResponse::Error {
                code: RPC_ERR_EXECUTION_FAILED.to_string(),
                message,
            },
        }
    }

    /// Evaluates permissions and performs a real `git clone` into the workspace or queues approval (including sandbox boundary escalations).
    ///
    /// # Arguments
    ///
    /// - `&str` - Repository URL or local bare path.
    /// - `Option<&str>` - Optional destination directory name.
    /// - `&str` - Originating device identifier.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Command outcome or error.
    fn handle_git_clone(
        &self,
        url: &str,
        target_dir: Option<&str>,
        origin_device: &str,
    ) -> AgentRpcResponse {
        let (root, mode, verdict, approval_id): (
            PathBuf,
            PermissionMode,
            PermissionVerdict,
            Option<String>,
        ) = {
            let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
            let ts: String = current_runtime_timestamp();
            let active_mode: PermissionMode = guard.get_permission().get_mode();
            let (verdict, approval_id): (PermissionVerdict, Option<String>) = guard
                .get_mut_permission()
                .evaluate(OperationCategory::GitClone, url, origin_device, &ts);
            (
                guard.get_workspace_root().clone(),
                active_mode,
                verdict,
                approval_id,
            )
        };
        let sandbox: SandboxEngine = self.sandbox_engine();
        let sb_check: Result<(), SandboxDecision> =
            check_git_clone_sandbox_decision(&sandbox, &root, url, target_dir);
        if verdict != PermissionVerdict::Allow {
            let mut stderr_msg: String = if verdict == PermissionVerdict::Deny {
                MSG_DENIED_BY_POLICY.to_string()
            } else {
                MSG_AWAITING_APPROVAL.to_string()
            };
            if let Some(ref apr_id) = approval_id {
                let (bypass_sandbox, reason_override): (bool, Option<String>) = match &sb_check {
                    Err(dec) if is_escalatable_sandbox_rule(dec.get_rule()) => {
                        let msg: String = format!(
                            "Sandbox boundary ({}): git clone `{url}` ({})",
                            dec.get_rule(),
                            dec.get_reason()
                        );
                        stderr_msg = msg.clone();
                        (true, Some(msg))
                    }
                    _ => (false, None),
                };
                self.attach_deferred_operation(
                    apr_id,
                    reason_override,
                    DeferredOperation::GitClone {
                        url: url.to_string(),
                        target_dir: target_dir.map(|val: &str| val.to_string()),
                        origin_device: origin_device.to_string(),
                        bypass_sandbox,
                    },
                );
            }
            let mut gated: CommandExecutionOutcome = CommandExecutionOutcome::new(
                format!("{GIT_BIN} {GIT_SUBCMD_CLONE} {url}"),
                root.to_string_lossy().to_string(),
                -1,
                String::new(),
                stderr_msg,
                0,
                verdict,
            );
            gated.set_approval_id(approval_id);
            return AgentRpcResponse::CommandResult(gated);
        }
        if let Err(dec) = sb_check {
            if mode != PermissionMode::PlanReadOnly && is_escalatable_sandbox_rule(dec.get_rule()) {
                let reason: String = format!(
                    "Sandbox boundary ({}): git clone `{url}` ({})",
                    dec.get_rule(),
                    dec.get_reason()
                );
                let apr_id: String = self.queue_deferred_approval(
                    OperationCategory::GitClone,
                    url,
                    reason.clone(),
                    origin_device,
                    DeferredOperation::GitClone {
                        url: url.to_string(),
                        target_dir: target_dir.map(|val: &str| val.to_string()),
                        origin_device: origin_device.to_string(),
                        bypass_sandbox: true,
                    },
                );
                let mut gated: CommandExecutionOutcome = CommandExecutionOutcome::new(
                    format!("{GIT_BIN} {GIT_SUBCMD_CLONE} {url}"),
                    root.to_string_lossy().to_string(),
                    -1,
                    String::new(),
                    reason,
                    0,
                    PermissionVerdict::RequireApproval,
                );
                gated.set_approval_id(Some(apr_id));
                return AgentRpcResponse::CommandResult(gated);
            }
            return AgentRpcResponse::Error {
                code: RPC_ERR_EXECUTION_FAILED.to_string(),
                message: format!("sandbox denied ({}): {}", dec.get_rule(), dec.get_reason()),
            };
        }
        match execute_git_clone_with_sandbox(&sandbox, &root, url, target_dir) {
            Ok(outcome) => {
                let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
                guard.push_event(
                    origin_device,
                    PeerSyncEventKind::RepoCloned,
                    format!("Cloned {url} (exit {})", outcome.get_exit_code()),
                    String::new(),
                );
                AgentRpcResponse::CommandResult(outcome)
            }
            Err(message) => AgentRpcResponse::Error {
                code: RPC_ERR_EXECUTION_FAILED.to_string(),
                message,
            },
        }
    }

    /// Evaluates permissions and executes a shell or mainstream agent CLI harness command, escalating sandbox denials to interactive approval when not in `PlanReadOnly`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Command string or prompt text.
    /// - `Option<&str>` - Optional workspace-relative or absolute working directory.
    /// - `AgentHarnessKind` - Target CLI harness.
    /// - `&str` - Originating device identifier.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Execution outcome, gated response, or error.
    fn handle_execute_command(
        &self,
        command: &str,
        cwd: Option<&str>,
        harness: AgentHarnessKind,
        origin_device: &str,
    ) -> AgentRpcResponse {
        let category: OperationCategory = if harness == AgentHarnessKind::Native {
            classify_shell_operation(command)
        } else {
            OperationCategory::ShellMutating
        };
        let (root, mode, verdict, approval_id): (
            PathBuf,
            PermissionMode,
            PermissionVerdict,
            Option<String>,
        ) = {
            let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
            let ts: String = current_runtime_timestamp();
            let active_mode: PermissionMode = guard.get_permission().get_mode();
            let (verdict, approval_id): (PermissionVerdict, Option<String>) = guard
                .get_mut_permission()
                .evaluate(category, command, origin_device, &ts);
            (
                guard.get_workspace_root().clone(),
                active_mode,
                verdict,
                approval_id,
            )
        };
        let sandbox: SandboxEngine = self.sandbox_engine();
        let (resolved_cwd_res, cwd_display): (Result<PathBuf, SandboxDecision>, String) = match cwd
        {
            Some(rel) if !rel.trim().is_empty() => (
                Self::check_sandboxed_path_decision(&sandbox, &root, rel, SandboxAccessKind::Read),
                rel.trim().to_string(),
            ),
            _ => (Ok(root.clone()), root.to_string_lossy().to_string()),
        };
        let sandbox_deny: Option<SandboxDecision> = match &resolved_cwd_res {
            Err(dec) => Some(dec.clone()),
            Ok(valid_cwd) => {
                let trimmed_cmd: &str = command.trim();
                if trimmed_cmd.is_empty() {
                    None
                } else {
                    let mut probe_req: SandboxCommandRequest = {
                        #[cfg(not(target_arch = "wasm32"))]
                        {
                            if harness == AgentHarnessKind::Native {
                                SandboxCommandRequest::shell(trimmed_cmd.to_string())
                            } else {
                                let (prog, args): (String, Vec<String>) =
                                    build_harness_invocation(harness, mode, trimmed_cmd);
                                SandboxCommandRequest::program(prog, args)
                            }
                        }
                        #[cfg(target_arch = "wasm32")]
                        {
                            SandboxCommandRequest::shell(trimmed_cmd.to_string())
                        }
                    };
                    let _: &mut SandboxCommandRequest = probe_req.set_cwd(Some(valid_cwd.clone()));
                    let dec: SandboxDecision = sandbox.evaluate_command(&probe_req);
                    if dec.is_allowed() { None } else { Some(dec) }
                }
            }
        };
        if verdict != PermissionVerdict::Allow {
            if let Err(ref dec) = resolved_cwd_res
                && !is_escalatable_sandbox_rule(dec.get_rule())
            {
                if let Some(ref apr_id) = approval_id {
                    self.discard_pending_approval(apr_id);
                }
                return AgentRpcResponse::Error {
                    code: RPC_ERR_EXECUTION_FAILED.to_string(),
                    message: format!("sandbox denied ({}): {}", dec.get_rule(), dec.get_reason()),
                };
            }
            let mut stderr_msg: String = if verdict == PermissionVerdict::Deny {
                MSG_DENIED_BY_POLICY.to_string()
            } else {
                MSG_AWAITING_APPROVAL.to_string()
            };
            if let Some(ref apr_id) = approval_id {
                let (bypass_sandbox, reason_override): (bool, Option<String>) = match &sandbox_deny
                {
                    Some(dec) if is_escalatable_sandbox_rule(dec.get_rule()) => {
                        let msg: String = format!(
                            "Sandbox boundary ({}): `{command}` ({})",
                            dec.get_rule(),
                            dec.get_reason()
                        );
                        stderr_msg = msg.clone();
                        (true, Some(msg))
                    }
                    _ => (false, None),
                };
                self.attach_deferred_operation(
                    apr_id,
                    reason_override,
                    DeferredOperation::ExecuteCommand {
                        command: command.to_string(),
                        cwd: cwd.map(|val: &str| val.to_string()),
                        harness,
                        origin_device: origin_device.to_string(),
                        bypass_sandbox,
                    },
                );
            }
            let effective_display: String = match &resolved_cwd_res {
                Ok(p) => p.to_string_lossy().to_string(),
                Err(_) => cwd_display,
            };
            let mut gated: CommandExecutionOutcome = CommandExecutionOutcome::new(
                command.to_string(),
                effective_display,
                -1,
                String::new(),
                stderr_msg,
                0,
                verdict,
            );
            gated.set_approval_id(approval_id);
            return AgentRpcResponse::CommandResult(gated);
        }
        if let Some(dec) = sandbox_deny {
            if mode != PermissionMode::PlanReadOnly && is_escalatable_sandbox_rule(dec.get_rule()) {
                let reason: String = format!(
                    "Sandbox boundary ({}): `{command}` ({})",
                    dec.get_rule(),
                    dec.get_reason()
                );
                let apr_id: String = self.queue_deferred_approval(
                    category,
                    command,
                    reason.clone(),
                    origin_device,
                    DeferredOperation::ExecuteCommand {
                        command: command.to_string(),
                        cwd: cwd.map(|val: &str| val.to_string()),
                        harness,
                        origin_device: origin_device.to_string(),
                        bypass_sandbox: true,
                    },
                );
                let mut gated: CommandExecutionOutcome = CommandExecutionOutcome::new(
                    command.to_string(),
                    cwd_display,
                    -1,
                    String::new(),
                    reason,
                    0,
                    PermissionVerdict::RequireApproval,
                );
                gated.set_approval_id(Some(apr_id));
                return AgentRpcResponse::CommandResult(gated);
            }
            return AgentRpcResponse::Error {
                code: RPC_ERR_EXECUTION_FAILED.to_string(),
                message: format!("sandbox denied ({}): {}", dec.get_rule(), dec.get_reason()),
            };
        }
        let resolved_cwd: PathBuf = match resolved_cwd_res {
            Ok(path) => path,
            Err(dec) => {
                return AgentRpcResponse::Error {
                    code: RPC_ERR_EXECUTION_FAILED.to_string(),
                    message: format!("sandbox denied ({}): {}", dec.get_rule(), dec.get_reason()),
                };
            }
        };
        match execute_shell_command_sandboxed(&sandbox, &resolved_cwd, command, harness, mode) {
            Ok(outcome) => {
                let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
                guard.push_event(
                    origin_device,
                    PeerSyncEventKind::CommandFinished,
                    format!("Executed `{command}` (exit {})", outcome.get_exit_code()),
                    String::new(),
                );
                AgentRpcResponse::CommandResult(outcome)
            }
            Err(message) => AgentRpcResponse::Error {
                code: RPC_ERR_EXECUTION_FAILED.to_string(),
                message,
            },
        }
    }

    /// Updates the active permission mode (including YOLO), synchronizes sandbox unrestricted posture, and emits a peer sync event.
    ///
    /// # Arguments
    ///
    /// - `PermissionMode` - Next permission posture.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Updated `PermissionState` or error.
    fn handle_set_permission_mode(&self, mode: PermissionMode) -> AgentRpcResponse {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let prev_mode: PermissionMode = guard.get_permission().get_mode();
        guard.get_mut_permission().switch_mode(mode);
        guard.get_mut_device().set_permission_mode(mode);
        guard.get_mut_device().set_yolo_enabled(mode.is_yolo());
        if mode.is_yolo() {
            Self::activate_yolo_sandbox(&mut guard);
        } else if prev_mode.is_yolo() {
            Self::restore_pre_yolo_sandbox(&mut guard);
        }
        let dev_id: String = guard.get_device().get_device_id().clone();
        guard.push_event(
            &dev_id,
            PeerSyncEventKind::PermissionChanged,
            format!("Permission switched to {}", mode.display_label()),
            String::new(),
        );
        AgentRpcResponse::PermissionState(guard.get_permission().clone())
    }

    /// Resolves a pending gated operation, executing it immediately with one-shot escalated sandbox bypass when approved and optionally enabling YOLO mode.
    ///
    /// # Arguments
    ///
    /// - `&str` - Pending approval identifier.
    /// - `bool` - `true` to approve and run, `false` to reject.
    /// - `bool` - When `true`, also switches the node into YOLO mode.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Resulting write/read/directory/command outcome, updated policy, or error.
    fn handle_resolve_approval(
        &self,
        approval_id: &str,
        approve: bool,
        switch_to_yolo: bool,
    ) -> AgentRpcResponse {
        let (root, mode, deferred): (PathBuf, PermissionMode, Option<DeferredOperation>) = {
            let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
            let resolved: Option<PendingApproval> = guard
                .get_mut_permission()
                .resolve_pending(approval_id, approve && switch_to_yolo);
            if resolved.is_none() {
                return AgentRpcResponse::Error {
                    code: RPC_ERR_BAD_REQUEST.to_string(),
                    message: ERR_APPROVAL_NOT_FOUND.to_string(),
                };
            }
            if approve && switch_to_yolo {
                guard
                    .get_mut_device()
                    .set_permission_mode(PermissionMode::Yolo);
                guard.get_mut_device().set_yolo_enabled(true);
                Self::activate_yolo_sandbox(&mut guard);
            }
            let op: Option<DeferredOperation> = guard.get_mut_deferred_ops().remove(approval_id);
            (
                guard.get_workspace_root().clone(),
                guard.get_permission().get_mode(),
                op,
            )
        };
        if !approve {
            return AgentRpcResponse::Error {
                code: RPC_ERR_PERMISSION_DENIED.to_string(),
                message: MSG_APPROVAL_REJECTED.to_string(),
            };
        }
        let Some(op) = deferred else {
            return AgentRpcResponse::Error {
                code: RPC_ERR_BAD_REQUEST.to_string(),
                message: ERR_APPROVAL_NOT_FOUND.to_string(),
            };
        };
        let base_sandbox: SandboxEngine = self.sandbox_engine();
        match op {
            DeferredOperation::WriteFile {
                path,
                content,
                origin_device,
                bypass_sandbox,
            } => {
                let effective_bypass: bool = bypass_sandbox || mode.is_yolo();
                let eff_sandbox: SandboxEngine =
                    Self::effective_sandbox_for(&base_sandbox, &root, effective_bypass);
                let resolved: PathBuf = match resolve_sandboxed_path(
                    &eff_sandbox,
                    &root,
                    &path,
                    SandboxAccessKind::Write,
                    effective_bypass,
                ) {
                    Ok(p) => p,
                    Err(message) => {
                        return AgentRpcResponse::Error {
                            code: RPC_ERR_PERMISSION_DENIED.to_string(),
                            message,
                        };
                    }
                };
                match write_resolved_file_atomic(&resolved, &path, &content) {
                    Ok((bytes_written, diff)) => {
                        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
                        guard.push_event(
                            &origin_device,
                            PeerSyncEventKind::FileModified,
                            format!("Approved write {path} ({bytes_written} B)"),
                            String::new(),
                        );
                        AgentRpcResponse::FileWriteResult(FileWriteOutcome::new(
                            path,
                            bytes_written,
                            diff,
                            PermissionVerdict::Allow,
                            None,
                        ))
                    }
                    Err(message) => AgentRpcResponse::Error {
                        code: RPC_ERR_EXECUTION_FAILED.to_string(),
                        message,
                    },
                }
            }
            DeferredOperation::GitClone {
                url,
                target_dir,
                origin_device,
                bypass_sandbox,
            } => {
                let eff_sandbox: SandboxEngine = Self::effective_sandbox_for(
                    &base_sandbox,
                    &root,
                    bypass_sandbox || mode.is_yolo(),
                );
                match execute_git_clone_with_sandbox(
                    &eff_sandbox,
                    &root,
                    &url,
                    target_dir.as_deref(),
                ) {
                    Ok(outcome) => {
                        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
                        guard.push_event(
                            &origin_device,
                            PeerSyncEventKind::RepoCloned,
                            format!("Approved clone {url} (exit {})", outcome.get_exit_code()),
                            String::new(),
                        );
                        AgentRpcResponse::CommandResult(outcome)
                    }
                    Err(message) => AgentRpcResponse::Error {
                        code: RPC_ERR_EXECUTION_FAILED.to_string(),
                        message,
                    },
                }
            }
            DeferredOperation::ExecuteCommand {
                command,
                cwd,
                harness,
                origin_device,
                bypass_sandbox,
            } => {
                let effective_bypass: bool = bypass_sandbox || mode.is_yolo();
                let eff_sandbox: SandboxEngine =
                    Self::effective_sandbox_for(&base_sandbox, &root, effective_bypass);
                let effective_cwd: PathBuf = match cwd.as_deref() {
                    Some(rel) if !rel.trim().is_empty() => {
                        let resolved_res: Result<PathBuf, String> = if effective_bypass {
                            resolve_sandboxed_path(
                                &eff_sandbox,
                                &root,
                                rel,
                                SandboxAccessKind::Read,
                                true,
                            )
                        } else {
                            resolve_workspace_path(&root, rel)
                        };
                        match resolved_res {
                            Ok(path) => path,
                            Err(message) => {
                                return AgentRpcResponse::Error {
                                    code: RPC_ERR_PERMISSION_DENIED.to_string(),
                                    message,
                                };
                            }
                        }
                    }
                    _ => root,
                };
                match execute_shell_command_sandboxed(
                    &eff_sandbox,
                    &effective_cwd,
                    &command,
                    harness,
                    mode,
                ) {
                    Ok(outcome) => {
                        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
                        guard.push_event(
                            &origin_device,
                            PeerSyncEventKind::CommandFinished,
                            format!("Approved `{command}` (exit {})", outcome.get_exit_code()),
                            String::new(),
                        );
                        AgentRpcResponse::CommandResult(outcome)
                    }
                    Err(message) => AgentRpcResponse::Error {
                        code: RPC_ERR_EXECUTION_FAILED.to_string(),
                        message,
                    },
                }
            }
            DeferredOperation::ReadFile {
                path,
                bypass_sandbox,
            } => {
                let effective_bypass: bool = bypass_sandbox || mode.is_yolo();
                let eff_sandbox: SandboxEngine =
                    Self::effective_sandbox_for(&base_sandbox, &root, effective_bypass);
                let resolved: PathBuf = match resolve_sandboxed_path(
                    &eff_sandbox,
                    &root,
                    &path,
                    SandboxAccessKind::Read,
                    effective_bypass,
                ) {
                    Ok(p) => p,
                    Err(message) => {
                        return AgentRpcResponse::Error {
                            code: RPC_ERR_PERMISSION_DENIED.to_string(),
                            message,
                        };
                    }
                };
                match read_resolved_file(&resolved, &path, DEFAULT_MAX_PREVIEW_BYTES) {
                    Ok(preview) => AgentRpcResponse::FilePreview(preview),
                    Err(message) => AgentRpcResponse::Error {
                        code: RPC_ERR_EXECUTION_FAILED.to_string(),
                        message,
                    },
                }
            }
            DeferredOperation::ListDirectory {
                path,
                bypass_sandbox,
            } => {
                let effective_bypass: bool = bypass_sandbox || mode.is_yolo();
                let eff_sandbox: SandboxEngine =
                    Self::effective_sandbox_for(&base_sandbox, &root, effective_bypass);
                let resolved: PathBuf = match resolve_sandboxed_path(
                    &eff_sandbox,
                    &root,
                    &path,
                    SandboxAccessKind::Read,
                    effective_bypass,
                ) {
                    Ok(p) => p,
                    Err(message) => {
                        return AgentRpcResponse::Error {
                            code: RPC_ERR_PERMISSION_DENIED.to_string(),
                            message,
                        };
                    }
                };
                match list_resolved_directory_tree(&root, &resolved, 3) {
                    Ok(tree) => AgentRpcResponse::DirectoryTree(tree),
                    Err(message) => AgentRpcResponse::Error {
                        code: RPC_ERR_EXECUTION_FAILED.to_string(),
                        message,
                    },
                }
            }
            DeferredOperation::OmniTool {
                tool_name,
                args_json,
                bypass_sandbox,
            } => {
                let parsed_args: Value =
                    from_str::<Value>(&args_json).unwrap_or_else(|_| Value::Object(Map::new()));
                let mem_store: OmniMemoryStore = omni_memory_store_for_engine(self);
                let effective_bypass: bool = bypass_sandbox || mode.is_yolo();
                match execute_omni_tool_internal(
                    self,
                    &mem_store,
                    &tool_name,
                    &parsed_args,
                    true,
                    effective_bypass,
                ) {
                    Some((out_json, _mutated, _)) => {
                        let ok_flag: bool = from_str::<Value>(&out_json)
                            .ok()
                            .and_then(|v: Value| {
                                v.get(OMNI_KEY_OK).and_then(|b: &Value| b.as_bool())
                            })
                            .unwrap_or(true);
                        let exit_code: i32 = if ok_flag { 0 } else { 1 };
                        AgentRpcResponse::CommandResult(CommandExecutionOutcome::new(
                            tool_name,
                            root.to_string_lossy().to_string(),
                            exit_code,
                            out_json,
                            String::new(),
                            0,
                            PermissionVerdict::Allow,
                        ))
                    }
                    None => AgentRpcResponse::Error {
                        code: RPC_ERR_BAD_REQUEST.to_string(),
                        message: format!("unknown deferred omni tool `{tool_name}`"),
                    },
                }
            }
        }
    }

    /// Runs a Tier 0 progressive scan across the active or overridden workspace root.
    ///
    /// # Arguments
    ///
    /// - `Option<String>` - Optional workspace directory override.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Fresh Tier 0 `ProgressiveState`.
    fn handle_scan_progressive(&self, workspace_override: Option<String>) -> AgentRpcResponse {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        if let Some(next_ws) = workspace_override
            && !next_ws.trim().is_empty()
        {
            let next_path: PathBuf = PathBuf::from(next_ws.trim());
            guard.set_workspace_root(next_path.clone());
            guard.get_sandbox().sync_workspace_root(&next_path);
            if let Some(ref mut saved_pol) = *guard.get_mut_pre_yolo_sandbox_policy() {
                let _: &mut SandboxPolicy = saved_pol.set_workspace_root(next_path);
            }
            guard
                .get_mut_device()
                .set_workspace_root(next_ws.trim().to_string());
        }
        let ws: PathBuf = guard.get_workspace_root().clone();
        let preserved_plugin_skills: Vec<SkillMetadata> = guard
            .get_progressive()
            .get_discovered()
            .iter()
            .filter(|meta: &&SkillMetadata| meta.get_id().starts_with(PLUGIN_SKILL_ID_PREFIX))
            .cloned()
            .collect();
        let prev_active_plugin_ids: BTreeSet<String> = guard
            .get_progressive()
            .get_active_skills()
            .keys()
            .filter(|id: &&String| id.starts_with(PLUGIN_SKILL_ID_PREFIX))
            .cloned()
            .collect();
        let prev_resources: HashMap<String, HashMap<String, String>> = guard
            .get_progressive()
            .get_active_skills()
            .iter()
            .map(|(id, skill): (&String, &LoadedSkill)| {
                (
                    id.clone(),
                    skill
                        .get_loaded_resources()
                        .iter()
                        .map(|(k, v): (&String, &String)| (k.clone(), v.clone()))
                        .collect(),
                )
            })
            .collect();
        let mut scanned: ProgressiveContextState = scan_tier0_metadata(&ws, guard.user_home_path());
        let mut discovered_ids: Vec<String> = scanned
            .get_discovered()
            .iter()
            .map(|meta: &SkillMetadata| meta.get_id().clone())
            .collect();
        discovered_ids.sort();
        for skill_id in discovered_ids.iter() {
            let _: Result<(), String> = load_tier1_skill(&mut scanned, skill_id);
            if let Some(res_map) = prev_resources.get(skill_id) {
                for (rel_path, content) in res_map.iter() {
                    let _: Result<(), String> =
                        scanned.attach_tier2_resource(skill_id, rel_path.clone(), content.clone());
                }
            }
        }
        for plugin_meta in preserved_plugin_skills.into_iter() {
            let plugin_skill_id: String = plugin_meta.get_id().clone();
            scanned.register_discovered(plugin_meta);
            if prev_active_plugin_ids.contains(&plugin_skill_id) {
                let _: Result<(), String> = load_tier1_skill(&mut scanned, &plugin_skill_id);
                if let Some(res_map) = prev_resources.get(&plugin_skill_id) {
                    for (rel_path, content) in res_map.iter() {
                        let _: Result<(), String> = scanned.attach_tier2_resource(
                            &plugin_skill_id,
                            rel_path.clone(),
                            content.clone(),
                        );
                    }
                }
            }
        }
        let count: usize = scanned.get_discovered().len();
        let active_count: usize = scanned.get_active_skills().len();
        guard.set_progressive(scanned.clone());
        let dev_id: String = guard.get_device().get_device_id().clone();
        guard.push_event(
            &dev_id,
            PeerSyncEventKind::RuleLoaded,
            format!("Scanned {count} skills and auto-loaded {active_count} active skills"),
            String::new(),
        );
        AgentRpcResponse::ProgressiveState(scanned)
    }

    /// Loads a discovered Tier 0 skill into Tier 1 on demand.
    ///
    /// # Arguments
    ///
    /// - `&str` - Discovered skill identifier.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Updated `ProgressiveState` or error.
    fn handle_load_progressive_skill(&self, skill_id: &str) -> AgentRpcResponse {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        if let Err(message) = load_tier1_skill(guard.get_mut_progressive(), skill_id) {
            return AgentRpcResponse::Error {
                code: RPC_ERR_EXECUTION_FAILED.to_string(),
                message,
            };
        }
        let dev_id: String = guard.get_device().get_device_id().clone();
        guard.push_event(
            &dev_id,
            PeerSyncEventKind::RuleLoaded,
            format!("Loaded Tier 1 skill `{skill_id}`"),
            String::new(),
        );
        AgentRpcResponse::ProgressiveState(guard.get_progressive().clone())
    }

    /// Lazily loads a Tier 2 auxiliary resource into an active Tier 1 skill.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active skill identifier.
    /// - `&str` - Safe relative path under the skill root.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Updated `ProgressiveState` or error.
    fn handle_load_progressive_resource(&self, skill_id: &str, rel_path: &str) -> AgentRpcResponse {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        if let Err(message) = load_tier2_resource(guard.get_mut_progressive(), skill_id, rel_path) {
            return AgentRpcResponse::Error {
                code: RPC_ERR_EXECUTION_FAILED.to_string(),
                message,
            };
        }
        let dev_id: String = guard.get_device().get_device_id().clone();
        guard.push_event(
            &dev_id,
            PeerSyncEventKind::RuleLoaded,
            format!("Loaded Tier 2 resource `{skill_id}/{rel_path}`"),
            String::new(),
        );
        AgentRpcResponse::ProgressiveState(guard.get_progressive().clone())
    }

    /// Unloads an active Tier 1 skill and its Tier 2 resources while keeping Tier 0 metadata.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active skill identifier.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Updated `ProgressiveState`.
    fn handle_unload_progressive_skill(&self, skill_id: &str) -> AgentRpcResponse {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let _: bool = guard.get_mut_progressive().unload_skill(skill_id);
        let dev_id: String = guard.get_device().get_device_id().clone();
        guard.push_event(
            &dev_id,
            PeerSyncEventKind::RuleLoaded,
            format!("Unloaded skill `{skill_id}` back to Tier 0"),
            String::new(),
        );
        AgentRpcResponse::ProgressiveState(guard.get_progressive().clone())
    }

    /// Returns the current Antigravity Swarm session snapshot.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Current `SwarmState` or lock error.
    fn handle_swarm_status(&self) -> AgentRpcResponse {
        let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
        AgentRpcResponse::SwarmState(guard.get_swarm().clone())
    }

    /// Dispatches an Antigravity Swarm command, managing physical `Share`/`Branch` workspaces and board synchronization.
    ///
    /// # Arguments
    ///
    /// - `SwarmCommand` - Structured swarm action.
    /// - `&str` - Roster actor name (`coordinator` or worker).
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Updated `SwarmState` or error.
    fn handle_swarm_dispatch(&self, command: SwarmCommand, actor: &str) -> AgentRpcResponse {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let ts: String = current_runtime_timestamp();
        let base_root: PathBuf = guard.get_workspace_root().clone();
        let base_str: String = base_root.to_string_lossy().to_string();
        let dev_id: String = guard.get_device().get_device_id().clone();
        let sandbox: SandboxEngine = guard.get_sandbox().clone();
        match command {
            SwarmCommand::Status | SwarmCommand::Models => {
                AgentRpcResponse::SwarmState(guard.get_swarm().clone())
            }
            SwarmCommand::Title(title) => {
                if let Err(message) = guard.get_mut_swarm().rename_swarm(actor, title.clone()) {
                    return AgentRpcResponse::Error {
                        code: RPC_ERR_PERMISSION_DENIED.to_string(),
                        message,
                    };
                }
                guard.push_event(
                    &dev_id,
                    PeerSyncEventKind::SwarmUpdated,
                    format!("Swarm titled `{title}`"),
                    String::new(),
                );
                AgentRpcResponse::SwarmState(guard.get_swarm().clone())
            }
            SwarmCommand::Add {
                name,
                workspace,
                brief,
                count,
                tasks,
                fork,
            } => {
                let mut spec: SwarmSpawnSpec =
                    SwarmSpawnSpec::new(name.clone(), brief, workspace, actor.to_string());
                spec.set_count(count.max(1));
                spec.set_tasks(tasks);
                spec.set_fork(fork);
                let spawned: Vec<SwarmMember> =
                    match guard.get_mut_swarm().spawn_workers(spec, &base_str, &ts) {
                        Ok(list) => list,
                        Err(message) => {
                            return AgentRpcResponse::Error {
                                code: RPC_ERR_BAD_REQUEST.to_string(),
                                message,
                            };
                        }
                    };
                for member in spawned.iter() {
                    if let Ok(actual_ws) =
                        prepare_swarm_workspace_with_sandbox(&sandbox, &base_root, member)
                        && let Some(slot) =
                            guard.get_mut_swarm().get_mut_members().iter_mut().find(
                                |item: &&mut SwarmMember| item.get_name() == member.get_name(),
                            )
                    {
                        slot.set_workspace_path(actual_ws);
                    }
                }
                guard.push_event(
                    &dev_id,
                    PeerSyncEventKind::SwarmUpdated,
                    format!("Spawned {} swarm worker(s) from `{name}`", spawned.len()),
                    String::new(),
                );
                AgentRpcResponse::SwarmState(guard.get_swarm().clone())
            }
            SwarmCommand::Post { sender, message } => {
                let effective_sender: &str = if sender.trim().is_empty() {
                    actor
                } else {
                    sender.as_str()
                };
                if let Err(err_msg) =
                    guard
                        .get_mut_swarm()
                        .post_message(effective_sender, message.clone(), &ts)
                {
                    return AgentRpcResponse::Error {
                        code: RPC_ERR_BAD_REQUEST.to_string(),
                        message: err_msg,
                    };
                }
                guard.push_event(
                    &dev_id,
                    PeerSyncEventKind::SwarmUpdated,
                    format!("Swarm post by @{effective_sender}"),
                    String::new(),
                );
                AgentRpcResponse::SwarmState(guard.get_swarm().clone())
            }
            SwarmCommand::Kill(target) => {
                let killed: SwarmMember =
                    match guard.get_mut_swarm().kill_worker(actor, &target, &ts) {
                        Ok(member) => member,
                        Err(message) => {
                            return AgentRpcResponse::Error {
                                code: RPC_ERR_PERMISSION_DENIED.to_string(),
                                message,
                            };
                        }
                    };
                cleanup_swarm_workspace_with_sandbox(&sandbox, &base_root, &killed);
                guard.push_event(
                    &dev_id,
                    PeerSyncEventKind::SwarmUpdated,
                    format!("Killed swarm worker `{target}`"),
                    String::new(),
                );
                AgentRpcResponse::SwarmState(guard.get_swarm().clone())
            }
        }
    }

    /// Appends a synchronized chat message across connected PC and Mobile clients.
    ///
    /// # Arguments
    ///
    /// - `String` - Sender display label.
    /// - `String` - Markdown payload (may contain dynamic `euv-ui` blocks).
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Incremental `Events` acknowledgment.
    fn handle_push_chat(&self, sender: String, content: String) -> AgentRpcResponse {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let parsed: ParsedAiResponse = DynamicUiBlock::parse_ai_response_segments(&content);
        let mut blocks: Vec<DynamicUiBlock> = Vec::new();
        for seg in parsed.get_segments().iter() {
            if let ParsedResponseSegment::UiBlock(block) = seg {
                blocks.push(block.clone());
            }
        }
        let msg_idx: usize = guard.get_shared_chat().len() + 1;
        let dev_id: String = guard.get_device().get_device_id().clone();
        let record: AgentMessageRecord = AgentMessageRecord::new(
            format!("sync-msg-{msg_idx}"),
            sender.clone(),
            sender.clone(),
            current_runtime_timestamp(),
            content,
            blocks,
            dev_id.clone(),
        );
        guard.get_mut_shared_chat().push(record.clone());
        let payload_json: String = to_string(&record).unwrap_or_default();
        guard.push_event(
            &dev_id,
            PeerSyncEventKind::ChatUpdated,
            format!("Chat synced from {sender}"),
            payload_json,
        );
        let latest: Vec<PeerSyncEvent> = guard.get_events().back().cloned().into_iter().collect();
        AgentRpcResponse::Events { items: latest }
    }

    /// Returns all peer synchronization events with sequence numbers strictly greater than `after_seq`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Last seen event sequence number.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Ordered slice of newer `PeerSyncEvent` entries.
    fn handle_poll_events(&self, after_seq: u64) -> AgentRpcResponse {
        let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
        let events: Vec<PeerSyncEvent> = guard
            .get_events()
            .iter()
            .filter(|ev: &&PeerSyncEvent| ev.get_seq() > after_seq)
            .cloned()
            .collect();
        AgentRpcResponse::Events { items: events }
    }

    /// Returns a snapshot of the active live vision consent and camera facing permissions.
    ///
    /// # Returns
    ///
    /// - `VisionSessionPermissions` - Active live camera and screen share permissions.
    #[must_use]
    pub fn vision_permissions(&self) -> VisionSessionPermissions {
        let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
        guard.get_vision_permissions()
    }

    /// Replaces the active live vision permissions snapshot.
    ///
    /// # Arguments
    ///
    /// - `VisionSessionPermissions` - Updated session vision permissions.
    pub fn set_vision_permissions(&self, permissions: VisionSessionPermissions) {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let _: &mut RuntimeInner = guard.set_vision_permissions(permissions);
    }

    /// Updates whether the user has explicitly enabled live camera sharing for this session.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to grant live camera capture consent, `false` to revoke it immediately.
    pub fn set_camera_enabled(&self, enabled: bool) {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let mut perms: VisionSessionPermissions = guard.get_vision_permissions();
        let _: &mut VisionSessionPermissions = perms.set_camera_enabled(enabled);
        let _: &mut RuntimeInner = guard.set_vision_permissions(perms);
        if !enabled {
            let _: &mut RuntimeInner = guard.set_latest_camera_frame(None);
        }
    }

    /// Updates whether the user has explicitly enabled live screen sharing for this session.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to grant live screen capture consent, `false` to revoke it immediately.
    pub fn set_screen_share_enabled(&self, enabled: bool) {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let mut perms: VisionSessionPermissions = guard.get_vision_permissions();
        let _: &mut VisionSessionPermissions = perms.set_screen_share_enabled(enabled);
        let _: &mut RuntimeInner = guard.set_vision_permissions(perms);
        if !enabled {
            let _: &mut RuntimeInner = guard.set_latest_screen_frame(None);
        }
    }

    /// Updates the active camera lens facing orientation and returns it.
    ///
    /// # Arguments
    ///
    /// - `CameraFacing` - Target front or back lens facing.
    ///
    /// # Returns
    ///
    /// - `CameraFacing` - Active camera facing after update.
    pub fn set_camera_facing(&self, facing: CameraFacing) -> CameraFacing {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let mut perms: VisionSessionPermissions = guard.get_vision_permissions();
        let next: CameraFacing = perms.select_facing(facing);
        let _: &mut RuntimeInner = guard.set_vision_permissions(perms);
        next
    }

    /// Flips the active camera lens orientation (`Front` <-> `Back`) and returns the newly active facing.
    ///
    /// # Returns
    ///
    /// - `CameraFacing` - Newly active camera facing orientation.
    pub fn flip_camera_facing(&self) -> CameraFacing {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let mut perms: VisionSessionPermissions = guard.get_vision_permissions();
        let next: CameraFacing = perms.flip_camera();
        let _: &mut RuntimeInner = guard.set_vision_permissions(perms);
        next
    }

    /// Stores a newly captured live camera or screen frame inside the runtime engine cache.
    ///
    /// # Arguments
    ///
    /// - `LiveVisionFrame` - Freshly captured live frame.
    pub fn store_live_vision_frame(&self, frame: LiveVisionFrame) {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        match frame.get_source() {
            VisionCaptureSource::Camera => {
                let _: &mut RuntimeInner = guard.set_latest_camera_frame(Some(frame));
            }
            VisionCaptureSource::Screen => {
                let _: &mut RuntimeInner = guard.set_latest_screen_frame(Some(frame));
            }
        }
    }

    /// Clears the cached live frame for `source`.
    ///
    /// # Arguments
    ///
    /// - `VisionCaptureSource` - Capture source to clear.
    pub fn clear_live_vision_frame(&self, source: VisionCaptureSource) {
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        match source {
            VisionCaptureSource::Camera => {
                let _: &mut RuntimeInner = guard.set_latest_camera_frame(None);
            }
            VisionCaptureSource::Screen => {
                let _: &mut RuntimeInner = guard.set_latest_screen_frame(None);
            }
        }
    }

    /// Returns a cloned copy of the latest cached live vision frame for `source`, if any.
    ///
    /// # Arguments
    ///
    /// - `VisionCaptureSource` - Target vision capture source.
    ///
    /// # Returns
    ///
    /// - `Option<LiveVisionFrame>` - Most recent cached frame when present.
    #[must_use]
    pub fn latest_vision_frame(&self, source: VisionCaptureSource) -> Option<LiveVisionFrame> {
        let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
        match source {
            VisionCaptureSource::Camera => guard.try_get_latest_camera_frame().clone(),
            VisionCaptureSource::Screen => guard.try_get_latest_screen_frame().clone(),
        }
    }

    /// Executes a live vision AI tool (`capture_camera_frame`, `flip_camera`, or `capture_screen_frame`) synchronized with engine consent and frame cache.
    ///
    /// # Arguments
    ///
    /// - `&str` - Vision tool identifier.
    /// - `&Value` - Parsed JSON tool arguments object.
    ///
    /// # Returns
    ///
    /// - `VisionToolExecutionOutcome` - Structured JSON output, optional multimodal attachment, and optional updated frame/facing.
    #[must_use]
    pub fn execute_vision_tool(&self, tool_name: &str, args: &Value) -> VisionToolExecutionOutcome {
        let (mut perms, cached_cam, cached_scr): (
            VisionSessionPermissions,
            Option<LiveVisionFrame>,
            Option<LiveVisionFrame>,
        ) = {
            let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
            (
                guard.get_vision_permissions(),
                guard.try_get_latest_camera_frame().clone(),
                guard.try_get_latest_screen_frame().clone(),
            )
        };
        let outcome: VisionToolExecutionOutcome = execute_vision_tool_with_permissions(
            tool_name,
            args,
            &mut perms,
            cached_cam.as_ref(),
            cached_scr.as_ref(),
        );
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let _: &mut RuntimeInner = guard.set_vision_permissions(perms);
        if let Some(frame) = outcome.try_get_captured_frame().clone() {
            match frame.get_source() {
                VisionCaptureSource::Camera => {
                    let _: &mut RuntimeInner = guard.set_latest_camera_frame(Some(frame));
                }
                VisionCaptureSource::Screen => {
                    let _: &mut RuntimeInner = guard.set_latest_screen_frame(Some(frame));
                }
            }
        }
        outcome
    }

    /// Registers or refreshes a mounted `LiveEuvApp` including its initial state and named logic handlers.
    ///
    /// # Arguments
    ///
    /// - `&str` - Stable dynamic app identifier.
    /// - `&str` - Display title of the dynamic app.
    /// - `&BTreeMap<String, Value>` - Initial reactive key-value state map.
    /// - `&BTreeMap<String, Vec<DynamicLogicOp>>` - Named sandboxed logic handlers.
    pub fn register_dynamic_app(
        &self,
        app_id: &str,
        title: &str,
        initial_state: &BTreeMap<String, Value>,
        handlers: &BTreeMap<String, Vec<DynamicLogicOp>>,
    ) {
        let clean_id: String = if app_id.trim().is_empty() {
            DEFAULT_LIVE_APP_ID.to_string()
        } else {
            app_id.trim().to_string()
        };
        let now_ms: u64 = current_runtime_epoch_ms();
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let _: Option<BTreeMap<String, Vec<DynamicLogicOp>>> = guard
            .get_mut_dynamic_app_handlers()
            .insert(clean_id.clone(), handlers.clone());
        let _: Option<BTreeMap<String, Value>> = guard
            .get_mut_dynamic_app_initial_states()
            .insert(clean_id.clone(), initial_state.clone());
        let entry: &mut DynamicAppRuntimeSnapshot = guard
            .get_mut_dynamic_apps()
            .entry(clean_id.clone())
            .or_insert_with(|| {
                DynamicAppRuntimeSnapshot::new(
                    clean_id,
                    title.to_string(),
                    initial_state.clone(),
                    BTreeMap::new(),
                    None,
                    Vec::new(),
                    now_ms,
                )
            });
        if !title.trim().is_empty() {
            entry.set_title(title.to_string());
        }
        if entry.get_state().is_empty() && !initial_state.is_empty() {
            entry.set_state(initial_state.clone());
        }
        entry.set_updated_at_ms(now_ms);
    }

    /// Updates the live reactive state map of a mounted dynamic app in the runtime registry.
    ///
    /// # Arguments
    ///
    /// - `&str` - Dynamic app identifier.
    /// - `&str` - Display title (optional when already registered).
    /// - `BTreeMap<String, Value>` - Latest reactive state map.
    pub fn upsert_dynamic_app_state(
        &self,
        app_id: &str,
        title: &str,
        state: BTreeMap<String, Value>,
    ) {
        let clean_id: String = if app_id.trim().is_empty() {
            DEFAULT_LIVE_APP_ID.to_string()
        } else {
            app_id.trim().to_string()
        };
        let now_ms: u64 = current_runtime_epoch_ms();
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let entry: &mut DynamicAppRuntimeSnapshot = guard
            .get_mut_dynamic_apps()
            .entry(clean_id.clone())
            .or_insert_with(|| {
                DynamicAppRuntimeSnapshot::new(
                    clean_id,
                    title.to_string(),
                    BTreeMap::new(),
                    BTreeMap::new(),
                    None,
                    Vec::new(),
                    now_ms,
                )
            });
        if !title.trim().is_empty() {
            entry.set_title(title.to_string());
        }
        entry.set_state(state);
        entry.set_updated_at_ms(now_ms);
    }

    /// Updates the latest scroll viewport metrics for a dynamic `Scroll` container or list.
    ///
    /// # Arguments
    ///
    /// - `&str` - Dynamic app identifier.
    /// - `&str` - App title.
    /// - `&str` - Scroll container `id` or `scroll_state_key`.
    /// - `DynamicScrollMetrics` - Latest scroll offsets, deltas, dimensions, and progress.
    pub fn update_dynamic_scroll_metrics(
        &self,
        app_id: &str,
        title: &str,
        target_id: &str,
        metrics: DynamicScrollMetrics,
    ) {
        let clean_id: String = if app_id.trim().is_empty() {
            DEFAULT_LIVE_APP_ID.to_string()
        } else {
            app_id.trim().to_string()
        };
        let scroll_key: String = if target_id.trim().is_empty() {
            "scroll".to_string()
        } else {
            target_id.trim().to_string()
        };
        let now_ms: u64 = current_runtime_epoch_ms();
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let entry: &mut DynamicAppRuntimeSnapshot = guard
            .get_mut_dynamic_apps()
            .entry(clean_id.clone())
            .or_insert_with(|| {
                DynamicAppRuntimeSnapshot::new(
                    clean_id,
                    title.to_string(),
                    BTreeMap::new(),
                    BTreeMap::new(),
                    None,
                    Vec::new(),
                    now_ms,
                )
            });
        if !title.trim().is_empty() {
            entry.set_title(title.to_string());
        }
        let _: Option<DynamicScrollMetrics> =
            entry.get_mut_scroll_positions().insert(scroll_key, metrics);
        entry.set_updated_at_ms(now_ms);
    }

    /// Records a structured dynamic UI interaction or emitted runtime event into both app and global ring buffers.
    ///
    /// # Arguments
    ///
    /// - `&str` - Dynamic app identifier.
    /// - `&str` - App title.
    /// - `&str` - Event type (`click`, `scroll`, `input`, `toggle`, `slider`, `select`, `tab`, `custom`, `logic_run`).
    /// - `&str` - Target element identifier or bound `state_key`.
    /// - `&str` - Human-readable label or text content of the interacted element.
    /// - `Value` - Structured JSON event payload.
    ///
    /// # Returns
    ///
    /// - `DynamicUiEventRecord` - Recorded event assigned a monotonic sequence number.
    pub fn record_dynamic_ui_event(
        &self,
        app_id: &str,
        title: &str,
        event_type: &str,
        target_id: &str,
        target_label: &str,
        payload: Value,
    ) -> DynamicUiEventRecord {
        let clean_id: String = if app_id.trim().is_empty() {
            DEFAULT_LIVE_APP_ID.to_string()
        } else {
            app_id.trim().to_string()
        };
        let now_ms: u64 = current_runtime_epoch_ms();
        let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
        let seq: u64 = guard.get_next_dynamic_event_seq();
        guard.set_next_dynamic_event_seq(seq.saturating_add(1));
        let record: DynamicUiEventRecord = DynamicUiEventRecord::new(
            seq,
            clean_id.clone(),
            event_type.trim().to_string(),
            target_id.trim().to_string(),
            target_label.to_string(),
            payload,
            now_ms,
        );
        let entry: &mut DynamicAppRuntimeSnapshot = guard
            .get_mut_dynamic_apps()
            .entry(clean_id)
            .or_insert_with(|| {
                DynamicAppRuntimeSnapshot::new(
                    record.get_app_id().clone(),
                    title.to_string(),
                    BTreeMap::new(),
                    BTreeMap::new(),
                    None,
                    Vec::new(),
                    now_ms,
                )
            });
        if !title.trim().is_empty() {
            entry.set_title(title.to_string());
        }
        entry.set_last_event(Some(record.clone()));
        let app_events: &mut Vec<DynamicUiEventRecord> = entry.get_mut_recent_events();
        app_events.push(record.clone());
        if app_events.len() > MAX_DYNAMIC_EVENTS_PER_APP {
            let overflow: usize = app_events.len() - MAX_DYNAMIC_EVENTS_PER_APP;
            let _: Vec<DynamicUiEventRecord> = app_events.drain(0..overflow).collect();
        }
        entry.set_updated_at_ms(now_ms);
        let global_events: &mut VecDeque<DynamicUiEventRecord> = guard.get_mut_dynamic_ui_events();
        while global_events.len() >= MAX_DYNAMIC_GLOBAL_EVENTS {
            let _: Option<DynamicUiEventRecord> = global_events.pop_front();
        }
        global_events.push_back(record.clone());
        record
    }

    /// Returns the live runtime snapshot of a specific dynamic app by `app_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Dynamic app identifier.
    ///
    /// # Returns
    ///
    /// - `Option<DynamicAppRuntimeSnapshot>` - Cloned snapshot when registered.
    #[must_use]
    pub fn get_dynamic_app_snapshot(&self, app_id: &str) -> Option<DynamicAppRuntimeSnapshot> {
        let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
        guard.get_dynamic_apps().get(app_id.trim()).cloned()
    }

    /// Lists all registered dynamic app runtime snapshots ordered by `app_id`.
    ///
    /// # Returns
    ///
    /// - `Vec<DynamicAppRuntimeSnapshot>` - All active dynamic app snapshots.
    #[must_use]
    pub fn list_dynamic_apps(&self) -> Vec<DynamicAppRuntimeSnapshot> {
        let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
        guard.get_dynamic_apps().values().cloned().collect()
    }

    /// Queries recent dynamic UI interaction events filtered optionally by `app_id` and `event_type`.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional dynamic app identifier filter.
    /// - `Option<&str>` - Optional event type filter (`click`, `scroll`, `input`, etc.).
    /// - `usize` - Maximum number of most recent matching events to return.
    ///
    /// # Returns
    ///
    /// - `Vec<DynamicUiEventRecord>` - Ordered matching events (oldest to newest within the tail window).
    #[must_use]
    pub fn query_dynamic_ui_events(
        &self,
        app_id: Option<&str>,
        event_type: Option<&str>,
        limit: usize,
    ) -> Vec<DynamicUiEventRecord> {
        let clean_app: Option<&str> = app_id.map(str::trim).filter(|s: &&str| !s.is_empty());
        let clean_type: Option<&str> = event_type.map(str::trim).filter(|s: &&str| !s.is_empty());
        let cap: usize = limit.clamp(1, MAX_DYNAMIC_GLOBAL_EVENTS);
        let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
        let filtered: Vec<DynamicUiEventRecord> = guard
            .get_dynamic_ui_events()
            .iter()
            .filter(|ev: &&DynamicUiEventRecord| {
                clean_app.is_none_or(|id: &str| ev.get_app_id() == id)
                    && clean_type
                        .is_none_or(|et: &str| ev.get_event_type().eq_ignore_ascii_case(et))
            })
            .cloned()
            .collect();
        if filtered.len() > cap {
            filtered[filtered.len() - cap..].to_vec()
        } else {
            filtered
        }
    }

    /// Executes a sandboxed [`DynamicLogicOp`] pipeline (and/or named handler) against a mounted dynamic app or ad-hoc state.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional target mounted `app_id`.
    /// - `Option<&str>` - Optional registered handler name on `app_id` to execute before `ops`.
    /// - `&[DynamicLogicOp]` - Inline logic operations to execute.
    /// - `Option<&BTreeMap<String, Value>>` - Optional state overlay merged before execution.
    /// - `&BTreeMap<String, Value>` - Optional scoped locals (`event`, `$event`, parameters).
    /// - `bool` - When `true` and `app_id` is provided, persists resulting state and emitted events to the registry.
    ///
    /// # Returns
    ///
    /// - `DynamicLogicExecutionReport` - Resulting state, emitted events, toasts, steps executed, return value, and optional error.
    #[must_use]
    pub fn run_dynamic_app_logic(
        &self,
        app_id: Option<&str>,
        handler_id: Option<&str>,
        ops: &[DynamicLogicOp],
        extra_state: Option<&BTreeMap<String, Value>>,
        locals: &BTreeMap<String, Value>,
        persist: bool,
    ) -> DynamicLogicExecutionReport {
        let clean_app: String = app_id
            .map(str::trim)
            .filter(|s: &&str| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_default();
        let (mut start_state, handlers, initial_state, app_title) = {
            let guard: RwLockReadGuard<'_, RuntimeInner> = self.read_inner();
            let snap: Option<&DynamicAppRuntimeSnapshot> = if clean_app.is_empty() {
                None
            } else {
                guard.get_dynamic_apps().get(&clean_app)
            };
            let st: BTreeMap<String, Value> = snap
                .map(|s: &DynamicAppRuntimeSnapshot| s.get_state().clone())
                .unwrap_or_default();
            let h: BTreeMap<String, Vec<DynamicLogicOp>> = if clean_app.is_empty() {
                BTreeMap::new()
            } else {
                guard
                    .get_dynamic_app_handlers()
                    .get(&clean_app)
                    .cloned()
                    .unwrap_or_default()
            };
            let init_st: BTreeMap<String, Value> = if clean_app.is_empty() {
                BTreeMap::new()
            } else {
                guard
                    .get_dynamic_app_initial_states()
                    .get(&clean_app)
                    .cloned()
                    .unwrap_or_default()
            };
            let title: String = snap
                .map(|s: &DynamicAppRuntimeSnapshot| s.get_title().clone())
                .unwrap_or_default();
            (st, h, init_st, title)
        };
        if let Some(overlay) = extra_state {
            for (k, v) in overlay.iter() {
                let _: Option<Value> = start_state.insert(k.clone(), v.clone());
            }
        }
        let mut combined_ops: Vec<DynamicLogicOp> = Vec::new();
        if let Some(hid) = handler_id.map(str::trim).filter(|s: &&str| !s.is_empty())
            && let Some(handler_ops) = handlers.get(hid)
        {
            combined_ops.extend(handler_ops.iter().cloned());
        }
        combined_ops.extend(ops.iter().cloned());
        let report: DynamicLogicExecutionReport = DynamicUiBlock::execute_logic_pipeline(
            &combined_ops,
            &start_state,
            &handlers,
            &initial_state,
            locals,
            &clean_app,
        );
        if persist && !clean_app.is_empty() && report.try_get_error().is_none() {
            self.upsert_dynamic_app_state(&clean_app, &app_title, report.get_state().clone());
            for ev in report.get_emitted_events().iter() {
                let _: DynamicUiEventRecord = self.record_dynamic_ui_event(
                    &clean_app,
                    &app_title,
                    ev.get_event_type(),
                    ev.get_target_id(),
                    ev.get_target_label(),
                    ev.get_payload().clone(),
                );
            }
        }
        report
    }
}

/// Static associated API wrappers on `AgentRuntimeEngine`.
impl AgentRuntimeEngine {
    /// Formats the current wall-clock time as `HH:MM:SS` for deterministic audit and event logs.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted timestamp string.
    #[must_use]
    pub fn current_timestamp() -> String {
        current_runtime_timestamp()
    }

    /// Detects the current host [`DevicePlatform`] at compile time.
    ///
    /// # Returns
    ///
    /// - `DevicePlatform` - Active OS platform classification.
    #[must_use]
    pub fn detect_host_platform() -> DevicePlatform {
        detect_host_platform()
    }
}
