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
        let list: &mut Vec<PeerSyncEvent> = self.get_mut_events();
        list.push(event);
        if list.len() > MAX_SYNC_EVENTS {
            let overflow: usize = list.len() - MAX_SYNC_EVENTS;
            let _: Vec<PeerSyncEvent> = list.drain(0..overflow).collect();
        }
    }
}

/// Public API and unified RPC dispatcher for [`AgentRuntimeEngine`].
impl AgentRuntimeEngine {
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
        let mut inner: RuntimeInner =
            RuntimeInner::new(device, workspace_root, permission, progressive, swarm);
        inner.set_user_home(user_home);
        inner.set_next_event_seq(1);
        Self {
            inner: Arc::new(RwLock::new(inner)),
        }
    }

    /// Acquires a shared read guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockReadGuard<'_, RuntimeInner>` - Shared read guard over internal runtime state.
    fn read_inner(&self) -> RwLockReadGuard<'_, RuntimeInner> {
        let Self { inner } = self;
        if let Ok(guard) = inner.try_read() {
            return guard;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if Handle::try_current().is_ok() {
                block_in_place(|| inner.blocking_read())
            } else {
                inner.blocking_read()
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner.try_read().expect(ERR_RUNTIME_LOCK_POISONED)
        }
    }

    /// Acquires an exclusive write guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockWriteGuard<'_, RuntimeInner>` - Exclusive write guard over internal runtime state.
    fn write_inner(&self) -> RwLockWriteGuard<'_, RuntimeInner> {
        let Self { inner } = self;
        if let Ok(guard) = inner.try_write() {
            return guard;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if Handle::try_current().is_ok() {
                block_in_place(|| inner.blocking_write())
            } else {
                inner.blocking_write()
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner.try_write().expect(ERR_RUNTIME_LOCK_POISONED)
        }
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
                let root: PathBuf = self.workspace_root();
                match list_directory_tree(&root, &path, max_depth) {
                    Ok(tree) => AgentRpcResponse::DirectoryTree(tree),
                    Err(message) => AgentRpcResponse::Error {
                        code: RPC_ERR_EXECUTION_FAILED.to_string(),
                        message,
                    },
                }
            }
            AgentRpcRequest::ReadFile { path, max_bytes } => {
                let root: PathBuf = self.workspace_root();
                match read_workspace_file(&root, &path, max_bytes) {
                    Ok(preview) => AgentRpcResponse::FilePreview(preview),
                    Err(message) => AgentRpcResponse::Error {
                        code: RPC_ERR_EXECUTION_FAILED.to_string(),
                        message,
                    },
                }
            }
            AgentRpcRequest::DiffFile {
                path,
                proposed_content,
            } => {
                let root: PathBuf = self.workspace_root();
                let old_text: String = read_workspace_file(&root, &path, DEFAULT_MAX_PREVIEW_BYTES)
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

    /// Evaluates permissions and atomically writes a workspace file or queues an interactive approval.
    ///
    /// # Arguments
    ///
    /// - `&str` - Workspace-relative file path.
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
        let (root, verdict, approval_id): (PathBuf, PermissionVerdict, Option<String>) = {
            let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
            let ts: String = current_runtime_timestamp();
            let (verdict, approval_id): (PermissionVerdict, Option<String>) = guard
                .get_mut_permission()
                .evaluate(OperationCategory::EditFile, path, origin_device, &ts);
            if let Some(ref apr_id) = approval_id {
                let _: Option<DeferredOperation> = guard.get_mut_deferred_ops().insert(
                    apr_id.clone(),
                    DeferredOperation::WriteFile {
                        path: path.to_string(),
                        content: content.to_string(),
                        origin_device: origin_device.to_string(),
                    },
                );
            }
            (guard.get_workspace_root().clone(), verdict, approval_id)
        };
        if verdict != PermissionVerdict::Allow {
            let old_text: String = read_workspace_file(&root, path, DEFAULT_MAX_PREVIEW_BYTES)
                .map(|item: FilePreviewPayload| item.get_content().clone())
                .unwrap_or_default();
            let diff: FileDiffPayload = compute_line_diff(path, &old_text, content);
            let outcome: FileWriteOutcome =
                FileWriteOutcome::new(path.to_string(), 0, diff, verdict, approval_id);
            return AgentRpcResponse::FileWriteResult(outcome);
        }
        match write_workspace_file_atomic(&root, path, content) {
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

    /// Evaluates permissions and performs a real `git clone` into the workspace or queues approval.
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
        let (root, verdict, approval_id): (PathBuf, PermissionVerdict, Option<String>) = {
            let mut guard: RwLockWriteGuard<'_, RuntimeInner> = self.write_inner();
            let ts: String = current_runtime_timestamp();
            let (verdict, approval_id): (PermissionVerdict, Option<String>) = guard
                .get_mut_permission()
                .evaluate(OperationCategory::GitClone, url, origin_device, &ts);
            if let Some(ref apr_id) = approval_id {
                let _: Option<DeferredOperation> = guard.get_mut_deferred_ops().insert(
                    apr_id.clone(),
                    DeferredOperation::GitClone {
                        url: url.to_string(),
                        target_dir: target_dir.map(|val: &str| val.to_string()),
                        origin_device: origin_device.to_string(),
                    },
                );
            }
            (guard.get_workspace_root().clone(), verdict, approval_id)
        };
        if verdict != PermissionVerdict::Allow {
            let stderr_msg: String = if verdict == PermissionVerdict::Deny {
                MSG_DENIED_BY_POLICY.to_string()
            } else {
                MSG_AWAITING_APPROVAL.to_string()
            };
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
        match execute_git_clone(&root, url, target_dir) {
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

    /// Evaluates permissions and executes a shell or mainstream agent CLI harness command.
    ///
    /// # Arguments
    ///
    /// - `&str` - Command string or prompt text.
    /// - `Option<&str>` - Optional workspace-relative working directory.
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
            if let Some(ref apr_id) = approval_id {
                let _: Option<DeferredOperation> = guard.get_mut_deferred_ops().insert(
                    apr_id.clone(),
                    DeferredOperation::ExecuteCommand {
                        command: command.to_string(),
                        cwd: cwd.map(|val: &str| val.to_string()),
                        harness,
                        origin_device: origin_device.to_string(),
                    },
                );
            }
            (
                guard.get_workspace_root().clone(),
                active_mode,
                verdict,
                approval_id,
            )
        };
        let resolved_cwd: PathBuf = match cwd {
            Some(rel) if !rel.trim().is_empty() => match resolve_workspace_path(&root, rel) {
                Ok(path) => path,
                Err(message) => {
                    return AgentRpcResponse::Error {
                        code: RPC_ERR_EXECUTION_FAILED.to_string(),
                        message,
                    };
                }
            },
            _ => root.clone(),
        };
        if verdict != PermissionVerdict::Allow {
            let stderr_msg: String = if verdict == PermissionVerdict::Deny {
                MSG_DENIED_BY_POLICY.to_string()
            } else {
                MSG_AWAITING_APPROVAL.to_string()
            };
            let mut gated: CommandExecutionOutcome = CommandExecutionOutcome::new(
                command.to_string(),
                resolved_cwd.to_string_lossy().to_string(),
                -1,
                String::new(),
                stderr_msg,
                0,
                verdict,
            );
            gated.set_approval_id(approval_id);
            return AgentRpcResponse::CommandResult(gated);
        }
        match execute_shell_command(&resolved_cwd, command, harness, mode) {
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

    /// Updates the active permission mode (including YOLO) and emits a peer sync event.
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
        guard.get_mut_permission().switch_mode(mode);
        guard.get_mut_device().set_permission_mode(mode);
        guard.get_mut_device().set_yolo_enabled(mode.is_yolo());
        let dev_id: String = guard.get_device().get_device_id().clone();
        guard.push_event(
            &dev_id,
            PeerSyncEventKind::PermissionChanged,
            format!("Permission switched to {}", mode.display_label()),
            String::new(),
        );
        AgentRpcResponse::PermissionState(guard.get_permission().clone())
    }

    /// Resolves a pending gated operation, executing it immediately when approved and optionally enabling YOLO mode.
    ///
    /// # Arguments
    ///
    /// - `&str` - Pending approval identifier.
    /// - `bool` - `true` to approve and run, `false` to reject.
    /// - `bool` - When `true`, also switches the node into YOLO mode.
    ///
    /// # Returns
    ///
    /// - `AgentRpcResponse` - Resulting write/command outcome, updated policy, or error.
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
        match op {
            DeferredOperation::WriteFile {
                path,
                content,
                origin_device,
            } => match write_workspace_file_atomic(&root, &path, &content) {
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
            },
            DeferredOperation::GitClone {
                url,
                target_dir,
                origin_device,
            } => match execute_git_clone(&root, &url, target_dir.as_deref()) {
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
            },
            DeferredOperation::ExecuteCommand {
                command,
                cwd,
                harness,
                origin_device,
            } => {
                let effective_cwd: PathBuf = cwd
                    .as_deref()
                    .and_then(|rel: &str| resolve_workspace_path(&root, rel).ok())
                    .unwrap_or(root);
                match execute_shell_command(&effective_cwd, &command, harness, mode) {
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
            guard.set_workspace_root(next_path);
            guard
                .get_mut_device()
                .set_workspace_root(next_ws.trim().to_string());
        }
        let ws: PathBuf = guard.get_workspace_root().clone();
        let scanned: ProgressiveContextState = scan_tier0_metadata(&ws, guard.user_home_path());
        let count: usize = scanned.get_discovered().len();
        guard.set_progressive(scanned.clone());
        let dev_id: String = guard.get_device().get_device_id().clone();
        guard.push_event(
            &dev_id,
            PeerSyncEventKind::RuleLoaded,
            format!("Scanned {count} Tier 0 rules/skills (0 built-ins)"),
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
                    if let Ok(actual_ws) = prepare_swarm_workspace(&base_root, member)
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
                cleanup_swarm_workspace(&base_root, &killed);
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
        let parsed: ParsedAiResponse = parse_ai_response_segments(&content);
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
        let latest: Vec<PeerSyncEvent> = guard.get_events().last().cloned().into_iter().collect();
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
}
