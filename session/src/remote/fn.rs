use super::*;

/// Dispatches a plugin tool call without holding the shared [`PluginRegistry`] lock across blocking external or OS accessibility I/O.
///
/// # Arguments
///
/// - `&Arc<RwLock<PluginRegistry>>` - Shared microkernel plugin registry.
/// - `&PluginToolCallRequest` - Tool invocation name and JSON arguments.
///
/// # Returns
///
/// - `Option<PluginToolCallResult>` - Execution result when matched by an enabled plugin.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn dispatch_shared_plugin_tool(
    registry: &Arc<RwLock<PluginRegistry>>,
    req: &PluginToolCallRequest,
) -> Option<PluginToolCallResult> {
    if ComputerUsePlugin::is_computer_use_tool(req.get_tool_name()) {
        let perm_mode: PermissionMode = {
            let mut guard: RwLockWriteGuard<'_, PluginRegistry> =
                AgentSafeSync::rwlock_write(registry);
            match guard.prepare_lock_free_plugin_tool(req, PLUGIN_ID_BUILTIN_COMPUTER_USE) {
                Ok(Some(mode)) => mode,
                Ok(None) => return None,
                Err(denied) => return Some(denied),
            }
        };
        let outcome: PluginToolCallResult =
            ComputerUsePlugin::execute_tool_lock_free(req, perm_mode)?;
        {
            let mut guard: RwLockWriteGuard<'_, PluginRegistry> =
                AgentSafeSync::rwlock_write(registry);
            guard.finish_parallel_external_tool(PLUGIN_ID_BUILTIN_COMPUTER_USE, req, &outcome);
        }
        return Some(outcome);
    }
    let prepared_opt: Option<PreparedExternalToolCall> = {
        let mut guard: RwLockWriteGuard<'_, PluginRegistry> = AgentSafeSync::rwlock_write(registry);
        match guard.prepare_parallel_external_tool(req) {
            Ok(Some(prepared)) => Some(prepared),
            Ok(None) => return guard.dispatch_tool_call(req),
            Err(denied) => return Some(denied),
        }
    };
    let prepared: PreparedExternalToolCall = prepared_opt?;
    let outcome: PluginToolCallResult = prepared.execute(req.get_arguments_json());
    {
        let mut guard: RwLockWriteGuard<'_, PluginRegistry> = AgentSafeSync::rwlock_write(registry);
        guard.finish_parallel_external_tool(prepared.get_plugin_id(), req, &outcome);
    }
    Some(outcome)
}

/// Derives a unique 96-bit ChaCha20 nonce from domain separation, monotonic sequence, current epoch time, peer ID, thread ID, and lease ID.
///
/// # Arguments
///
/// - `u64` - Monotonic lease sequence number.
/// - `u64` - Current Unix epoch timestamp in milliseconds.
/// - `&str` - Paired peer device identifier.
/// - `&str` - Owning conversation thread identifier.
/// - `&str` - Ephemeral lease identifier.
///
/// # Returns
///
/// - `[u8; 12]` - Unique 96-bit AEAD nonce.
pub(crate) fn derive_ephemeral_nonce(
    seq: u64,
    epoch_ms: u64,
    peer_id: &str,
    thread_id: &str,
    lease_id: &str,
) -> [u8; 12] {
    let seed: String =
        format!("{EPHEMERAL_NONCE_DOMAIN}:{seq}:{epoch_ms}:{peer_id}:{thread_id}:{lease_id}");
    let digest: [u8; 32] = EphemeralCrypto::sha256(seed.as_bytes());
    let mut nonce: [u8; 12] = [0_u8; 12];
    nonce.copy_from_slice(&digest[..12]);
    nonce
}

/// Resolves all non-ephemeral host profiles against `secrets_vault` for in-memory peer host execution.
///
/// # Arguments
///
/// - `&ModelConfigStore` - Host configured model store.
/// - `&SecretVaultStore` - Host local secrets vault.
///
/// # Returns
///
/// - `Vec<ModelProviderProfile>` - Resolved runtime profiles excluding synthetic ephemeral IDs.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn resolve_host_profiles(
    model_store: &ModelConfigStore,
    secrets_vault: &SecretVaultStore,
) -> Vec<ModelProviderProfile> {
    model_store
        .get_profiles()
        .iter()
        .filter(|p: &&ModelProviderProfile| !p.get_id().starts_with(EPHEMERAL_PROFILE_ID_PREFIX))
        .map(|p: &ModelProviderProfile| {
            SessionConfigResolver::resolve_profile_secrets_for_runtime(p, secrets_vault)
        })
        .collect()
}

/// Builds the PC-side [`RemoteChatExecutor`] callback honoring per-request `req.get_permission_mode()` and optional ephemeral/profile model overrides.
///
/// # Arguments
///
/// - `AgentRuntimeEngine` - Host runtime engine executing tools.
/// - `Arc<RwLock<PluginRegistry>>` - Shared microkernel plugin registry.
/// - `CoordinationBlackboard` - Shared coordination blackboard.
/// - `Arc<RwLock<Option<ModelProviderProfile>>>` - Fallback active host model profile slot.
///
/// # Returns
///
/// - `RemoteChatExecutor` - Thread-safe remote chat stream executor callback.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn build_pc_remote_chat_executor(
    bg_engine: AgentRuntimeEngine,
    bg_registry: Arc<RwLock<PluginRegistry>>,
    bg_blackboard: CoordinationBlackboard,
    bg_model_slot: Arc<RwLock<Option<ModelProviderProfile>>>,
) -> RemoteChatExecutor {
    Arc::new(
        move |req: RemoteChatStreamRequest,
              resolved_model: Option<ResolvedRemoteChatModel>,
              cancel_flag: Arc<AtomicBool>,
              mut emit_cb: Box<dyn FnMut(RemoteStreamEvent) -> bool + Send>| {
            let fallback_profile: Option<ModelProviderProfile> = if resolved_model.is_some() {
                None
            } else {
                match AgentSafeSync::rwlock_read(&bg_model_slot).clone() {
                    Some(prof) => Some(prof),
                    None => {
                        let _: bool = emit_cb(RemoteStreamEvent::Completed(Box::new(Err(
                            ERR_REMOTE_HOST_NO_MODEL.to_string(),
                        ))));
                        return;
                    }
                }
            };
            let Some(profile) = resolved_model
                .as_ref()
                .map(ResolvedRemoteChatModel::get_profile)
                .or(fallback_profile.as_ref())
            else {
                return;
            };
            let active_plugin_tools: Vec<PluginToolSpec> = AgentSafeSync::rwlock_read(&bg_registry)
                .active_tools()
                .into_iter()
                .map(|(_, spec): (String, PluginToolSpec)| spec)
                .collect();
            let prev_perm: PermissionMode = bg_engine.device_info().get_permission_mode();
            let effective_perm: PermissionMode = req.get_permission_mode();
            if prev_perm != effective_perm {
                let _: AgentRpcResponse =
                    bg_engine.dispatch_rpc(AgentRpcRequest::SetPermissionMode {
                        mode: effective_perm,
                    });
            }
            let role: AgentCoordinationRole = AgentCoordinationRole::from_role_and_permission(
                REMOTE_HOST_MAIN_ROLE,
                effective_perm,
            );
            let mut charter: TaskCharter = req.get_charter().clone();
            let tool_registry: Arc<RwLock<PluginRegistry>> = Arc::clone(&bg_registry);
            let persona_opt: Option<&str> = req.try_get_custom_system_persona().as_deref();
            let outcome: Result<LlmAgentTurnResult, String> =
                ProviderStepResponse::run_agent_turn_streaming_coordinated(
                    &bg_engine,
                    profile,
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
                        cancel_flag.as_ref(),
                        |ev: LlmStreamEvent| {
                            let _: bool = emit_cb(RemoteStreamEvent::from_llm_event(ev));
                        },
                        move |tool_req: &PluginToolCallRequest| -> Option<PluginToolCallResult> {
                            dispatch_shared_plugin_tool(&tool_registry, tool_req)
                        },
                    ),
                );
            if prev_perm != effective_perm
                && bg_engine.device_info().get_permission_mode() == effective_perm
            {
                let _: AgentRpcResponse =
                    bg_engine.dispatch_rpc(AgentRpcRequest::SetPermissionMode { mode: prev_perm });
            }
            let _: bool = emit_cb(RemoteStreamEvent::Completed(Box::new(outcome)));
        },
    )
}
