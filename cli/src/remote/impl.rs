use super::*;

/// CLI command handlers for `models`, `peers`, and `host` backed by [`AgentSessionController`].
impl CliRemoteFlow {
    /// Executes all `euv-agent-cli models <subcommand>` operations against `controller` without leaking secrets.
    ///
    /// # Arguments
    ///
    /// - `&mut AgentSessionController` - Active headless session controller.
    /// - `&ModelsSubcommand` - Parsed models subcommand variant.
    /// - `&TerminalRenderer` - Active terminal renderer.
    /// - `&mut W` - Primary output stream.
    /// - `&mut E` - Secondary diagnostic stream.
    ///
    /// # Returns
    ///
    /// - `i32` - Deterministic CLI exit code (`EXIT_OK` or `EXIT_RUNTIME_ERROR`).
    pub fn handle_models<W, E>(
        controller: &mut AgentSessionController,
        sub: &ModelsSubcommand,
        renderer: &TerminalRenderer,
        out: &mut W,
        err: &mut E,
    ) -> i32
    where
        W: Write,
        E: Write,
    {
        match sub {
            ModelsSubcommand::List => {
                let catalog: CategorizedModelCatalog = controller.categorized_model_catalog();
                let table: String = renderer.render_categorized_models(&catalog);
                match emit_serializable_or_human(renderer, out, &catalog, &table) {
                    Ok(()) => EXIT_OK,
                    Err(msg) => emit_remote_error(renderer, out, err, &msg),
                }
            }
            ModelsSubcommand::Use { profile_id } => {
                let events: Vec<SessionEvent> = match controller.select_local_model(profile_id) {
                    Ok(ev) => ev,
                    Err(msg) => return emit_remote_error(renderer, out, err, &msg),
                };
                let selected_pid: String = events
                    .iter()
                    .find_map(|ev: &SessionEvent| match ev {
                        SessionEvent::ModelChanged { profile_id: p, .. } => Some(p.clone()),
                        _ => None,
                    })
                    .unwrap_or_else(|| profile_id.clone());
                let _: bool = controller
                    .config_bundle_mut()
                    .get_mut_models()
                    .select_profile(&selected_pid);
                if let Err(msg) = controller.persist_config() {
                    return emit_remote_error(renderer, out, err, &msg);
                }
                let payload: ModelSelectedPayload = ModelSelectedPayload {
                    ok: true,
                    profile_id: selected_pid.clone(),
                    source: MODEL_SOURCE_LOCAL.to_string(),
                    peer_id: None,
                };
                let human: String = format!("Selected local model profile `{selected_pid}`.");
                match emit_serializable_or_human(renderer, out, &payload, &human) {
                    Ok(()) => EXIT_OK,
                    Err(msg) => emit_remote_error(renderer, out, err, &msg),
                }
            }
            ModelsSubcommand::UseRemote {
                peer_id,
                profile_id,
            } => {
                if controller
                    .remote_coordinator()
                    .cached_models(peer_id)
                    .is_empty()
                {
                    let _: Result<RemoteCatalogFetchOutcome, String> = controller
                        .remote_coordinator_mut()
                        .refresh_remote_models_for_peer(peer_id);
                }
                let events: Vec<SessionEvent> =
                    match controller.select_remote_model(peer_id, profile_id) {
                        Ok(ev) => ev,
                        Err(msg) => return emit_remote_error(renderer, out, err, &msg),
                    };
                let selected_pid: String = events
                    .iter()
                    .find_map(|ev: &SessionEvent| match ev {
                        SessionEvent::ModelChanged { profile_id: p, .. } => Some(p.clone()),
                        _ => None,
                    })
                    .unwrap_or_else(|| profile_id.clone());
                let payload: ModelSelectedPayload = ModelSelectedPayload {
                    ok: true,
                    profile_id: selected_pid.clone(),
                    source: MODEL_SOURCE_REMOTE.to_string(),
                    peer_id: Some(peer_id.clone()),
                };
                let human: String =
                    format!("Selected remote model `{selected_pid}` on peer `{peer_id}`.");
                match emit_serializable_or_human(renderer, out, &payload, &human) {
                    Ok(()) => EXIT_OK,
                    Err(msg) => emit_remote_error(renderer, out, err, &msg),
                }
            }
            ModelsSubcommand::Add {
                base_url,
                model_id,
                api_key,
                wire_api,
            } => {
                let wire: ProviderWireApi = wire_api
                    .as_deref()
                    .map(ProviderWireApi::from_str_loose)
                    .unwrap_or(ProviderWireApi::OpenAiChat);
                let events: Vec<SessionEvent> =
                    match controller.configure_model_direct(base_url, model_id, api_key, wire) {
                        Ok(ev) => ev,
                        Err(msg) => return emit_remote_error(renderer, out, err, &msg),
                    };
                let created_pid: String = events
                    .iter()
                    .find_map(|ev: &SessionEvent| match ev {
                        SessionEvent::ModelChanged { profile_id: p, .. } => Some(p.clone()),
                        _ => None,
                    })
                    .unwrap_or_default();
                let payload: ModelAddedPayload = ModelAddedPayload {
                    ok: true,
                    profile_id: created_pid.clone(),
                    model_id: model_id.clone(),
                    wire_api: wire.as_str().to_string(),
                    has_api_key: !api_key.trim().is_empty(),
                };
                let human: String = format!(
                    "Configured local model `{created_pid}` ({model_id}, wire={}).",
                    wire.as_str()
                );
                match emit_serializable_or_human(renderer, out, &payload, &human) {
                    Ok(()) => EXIT_OK,
                    Err(msg) => emit_remote_error(renderer, out, err, &msg),
                }
            }
            ModelsSubcommand::Remove { profile_id } => {
                let removed: bool = controller
                    .config_bundle_mut()
                    .get_mut_models()
                    .remove_profile(profile_id);
                if !removed {
                    return emit_remote_error(
                        renderer,
                        out,
                        err,
                        &format!("{ERR_MODEL_PROFILE_NOT_FOUND}: `{profile_id}`"),
                    );
                }
                let next_active: String = controller
                    .config_bundle()
                    .get_models()
                    .get_active_profile_id()
                    .clone();
                controller.remote_coordinator().sync_local_host_catalog(
                    controller.config_bundle().get_models(),
                    controller.secrets_vault(),
                    &next_active,
                );
                if let Err(msg) = controller.persist_config() {
                    return emit_remote_error(renderer, out, err, &msg);
                }
                let payload: ModelRemovedPayload = ModelRemovedPayload {
                    ok: true,
                    removed_profile_id: profile_id.clone(),
                    active_profile_id: next_active,
                };
                let human: String = format!("Removed local model profile `{profile_id}`.");
                match emit_serializable_or_human(renderer, out, &payload, &human) {
                    Ok(()) => EXIT_OK,
                    Err(msg) => emit_remote_error(renderer, out, err, &msg),
                }
            }
            ModelsSubcommand::RefreshRemote => {
                let target_ids: Vec<String> =
                    if let Some(active) = controller.remote_coordinator().active_peer_id() {
                        vec![active.to_string()]
                    } else {
                        controller
                            .remote_coordinator()
                            .peers()
                            .iter()
                            .map(|p: &PairedPcProfile| p.get_id().clone())
                            .collect()
                    };
                if target_ids.is_empty() {
                    return emit_remote_error(renderer, out, err, ERR_NO_PAIRED_PEERS);
                }
                let mut results: Vec<RemoteRefreshItem> = Vec::with_capacity(target_ids.len());
                let mut lines: Vec<String> = Vec::with_capacity(target_ids.len());
                for pid in target_ids.iter() {
                    match controller
                        .remote_coordinator_mut()
                        .refresh_remote_models_for_peer(pid)
                    {
                        Ok(RemoteCatalogFetchOutcome::NotModified) => {
                            let count: usize =
                                controller.remote_coordinator().cached_models(pid).len();
                            results.push(RemoteRefreshItem {
                                peer_id: pid.clone(),
                                status: LABEL_CATALOG_NOT_MODIFIED.to_string(),
                                catalog_version: None,
                                model_count: count,
                            });
                            lines.push(format!(
                                "{pid}: {LABEL_CATALOG_NOT_MODIFIED} ({count} cached model(s))"
                            ));
                        }
                        Ok(RemoteCatalogFetchOutcome::Updated(resp)) => {
                            let count: usize = resp.get_models().len();
                            let ver: u64 = resp.get_catalog_version();
                            results.push(RemoteRefreshItem {
                                peer_id: pid.clone(),
                                status: LABEL_CATALOG_UPDATED.to_string(),
                                catalog_version: Some(ver),
                                model_count: count,
                            });
                            lines.push(format!(
                                "{pid}: {LABEL_CATALOG_UPDATED} v{ver} ({count} model(s))"
                            ));
                        }
                        Err(msg) => return emit_remote_error(renderer, out, err, &msg),
                    }
                }
                let payload: RemoteRefreshPayload = RemoteRefreshPayload {
                    ok: true,
                    refreshed: results,
                };
                match emit_serializable_or_human(renderer, out, &payload, &lines.join("\n")) {
                    Ok(()) => EXIT_OK,
                    Err(msg) => emit_remote_error(renderer, out, err, &msg),
                }
            }
        }
    }

    /// Executes all `euv-agent-cli peers <subcommand>` operations against `controller` without leaking pairing tokens.
    ///
    /// # Arguments
    ///
    /// - `&mut AgentSessionController` - Active headless session controller.
    /// - `&PeersSubcommand` - Parsed peers subcommand variant.
    /// - `&TerminalRenderer` - Active terminal renderer.
    /// - `&mut W` - Primary output stream.
    /// - `&mut E` - Secondary diagnostic stream.
    ///
    /// # Returns
    ///
    /// - `i32` - Deterministic CLI exit code (`EXIT_OK` or `EXIT_RUNTIME_ERROR`).
    pub fn handle_peers<W, E>(
        controller: &mut AgentSessionController,
        sub: &PeersSubcommand,
        renderer: &TerminalRenderer,
        out: &mut W,
        err: &mut E,
    ) -> i32
    where
        W: Write,
        E: Write,
    {
        match sub {
            PeersSubcommand::List => {
                let active_id: Option<String> = controller
                    .remote_coordinator()
                    .active_peer_id()
                    .map(str::to_string);
                let views: Vec<SanitizedPeerView> = controller
                    .remote_coordinator()
                    .peers()
                    .iter()
                    .map(|peer: &PairedPcProfile| {
                        let cached: usize = controller
                            .remote_coordinator()
                            .cached_models(peer.get_id())
                            .len();
                        sanitize_peer_view(peer, active_id.as_deref(), cached)
                    })
                    .collect();
                let human: String = if views.is_empty() {
                    MSG_NO_PAIRED_PEERS.to_string()
                } else {
                    views
                        .iter()
                        .map(|v: &SanitizedPeerView| {
                            let mark: &str = if v.get_is_active() { "*" } else { " " };
                            format!(
                                "{mark} {} ({}) — {} [online={}, models={}]",
                                v.get_id(),
                                v.get_name(),
                                v.get_endpoint_url(),
                                v.get_online(),
                                v.get_cached_models_count()
                            )
                        })
                        .collect::<Vec<String>>()
                        .join("\n")
                };
                let payload: PeersListPayload = PeersListPayload {
                    active_peer_id: active_id,
                    peers: views,
                };
                match emit_serializable_or_human(renderer, out, &payload, &human) {
                    Ok(()) => EXIT_OK,
                    Err(msg) => emit_remote_error(renderer, out, err, &msg),
                }
            }
            PeersSubcommand::Pair { uri } => {
                let peer: PairedPcProfile =
                    match controller.remote_coordinator_mut().pair_from_uri(uri) {
                        Ok(p) => p,
                        Err(msg) => return emit_remote_error(renderer, out, err, &msg),
                    };
                if let Err(msg) = controller.persist_paired_pcs() {
                    return emit_remote_error(renderer, out, err, &msg);
                }
                let cached: usize = controller
                    .remote_coordinator()
                    .cached_models(peer.get_id())
                    .len();
                let view: SanitizedPeerView =
                    sanitize_peer_view(&peer, Some(peer.get_id().as_str()), cached);
                let payload: PeerPairedPayload = PeerPairedPayload {
                    ok: true,
                    peer: view,
                };
                let human: String = format!(
                    "Paired with `{}` ({}) at {} — {cached} remote model(s) cached.",
                    peer.get_name(),
                    peer.get_id(),
                    peer.get_endpoint_url()
                );
                match emit_serializable_or_human(renderer, out, &payload, &human) {
                    Ok(()) => EXIT_OK,
                    Err(msg) => emit_remote_error(renderer, out, err, &msg),
                }
            }
            PeersSubcommand::Connect { peer_id } => {
                if peer_id.starts_with(PREFIX_PAIR_URI_UNIFIED)
                    || peer_id.starts_with(PREFIX_PAIR_URI_LEGACY)
                {
                    let pair_sub: PeersSubcommand = PeersSubcommand::Pair {
                        uri: peer_id.clone(),
                    };
                    return Self::handle_peers(controller, &pair_sub, renderer, out, err);
                }
                if let Err(msg) = controller
                    .remote_coordinator_mut()
                    .set_active_peer(Some(peer_id.clone()))
                {
                    return emit_remote_error(renderer, out, err, &msg);
                }
                let _: Result<RemoteCatalogFetchOutcome, String> = controller
                    .remote_coordinator_mut()
                    .refresh_remote_models_for_peer(peer_id);
                let cached: usize = controller.remote_coordinator().cached_models(peer_id).len();
                let payload: PeerConnectedPayload = PeerConnectedPayload {
                    ok: true,
                    active_peer_id: peer_id.clone(),
                    cached_models_count: cached,
                };
                let human: String =
                    format!("Activated paired peer `{peer_id}` ({cached} remote model(s) cached).");
                match emit_serializable_or_human(renderer, out, &payload, &human) {
                    Ok(()) => EXIT_OK,
                    Err(msg) => emit_remote_error(renderer, out, err, &msg),
                }
            }
            PeersSubcommand::Disconnect => {
                let prev: Option<String> =
                    controller.remote_coordinator_mut().disconnect_active_peer();
                let human: String = match prev.as_deref() {
                    Some(pid) => format!("Disconnected from remote peer `{pid}`."),
                    None => MSG_NO_ACTIVE_PEER.to_string(),
                };
                let payload: PeerDisconnectedPayload = PeerDisconnectedPayload {
                    ok: true,
                    disconnected_peer_id: prev,
                };
                match emit_serializable_or_human(renderer, out, &payload, &human) {
                    Ok(()) => EXIT_OK,
                    Err(msg) => emit_remote_error(renderer, out, err, &msg),
                }
            }
            PeersSubcommand::Models { peer_id } => {
                let target_id: String = match peer_id
                    .as_deref()
                    .map(str::to_string)
                    .or_else(|| {
                        controller
                            .remote_coordinator()
                            .active_peer_id()
                            .map(str::to_string)
                    })
                    .or_else(|| {
                        controller
                            .remote_coordinator()
                            .peers()
                            .first()
                            .map(|p: &PairedPcProfile| p.get_id().clone())
                    }) {
                    Some(pid) => pid,
                    None => return emit_remote_error(renderer, out, err, ERR_NO_TARGET_PEER),
                };
                if controller
                    .remote_coordinator()
                    .cached_models(&target_id)
                    .is_empty()
                {
                    let _: Result<RemoteCatalogFetchOutcome, String> = controller
                        .remote_coordinator_mut()
                        .refresh_remote_models_for_peer(&target_id);
                }
                let models: Vec<RemoteModelCatalogEntry> = controller
                    .remote_coordinator()
                    .cached_models(&target_id)
                    .to_vec();
                let human: String = if models.is_empty() {
                    MSG_NO_REMOTE_MODELS.to_string()
                } else {
                    models
                        .iter()
                        .map(|m: &RemoteModelCatalogEntry| {
                            format!(
                                "  remote:{} -> {} [{}] ctx={}",
                                m.get_profile_id(),
                                m.get_model_id(),
                                m.get_wire_api().as_str(),
                                m.get_context_window()
                            )
                        })
                        .collect::<Vec<String>>()
                        .join("\n")
                };
                let payload: PeerModelsPayload = PeerModelsPayload {
                    peer_id: target_id,
                    models,
                };
                match emit_serializable_or_human(renderer, out, &payload, &human) {
                    Ok(()) => EXIT_OK,
                    Err(msg) => emit_remote_error(renderer, out, err, &msg),
                }
            }
            PeersSubcommand::RevokeLease => {
                let active_tid: String = controller.active_thread_id().to_string();
                let lease_id: String = controller
                    .remote_coordinator()
                    .active_lease_for_thread(&active_tid)
                    .map(|l: &ActiveEphemeralLease| l.get_lease_id().clone())
                    .unwrap_or_default();
                let revoked: bool = match controller
                    .remote_coordinator_mut()
                    .revoke_ephemeral_lease_for_thread(&active_tid)
                {
                    Ok(flag) => flag,
                    Err(msg) => return emit_remote_error(renderer, out, err, &msg),
                };
                let human: String =
                    format!("Ephemeral lease revocation for `{active_tid}`: revoked={revoked}.");
                let payload: LeaseRevokedPayload = LeaseRevokedPayload {
                    ok: true,
                    thread_id: active_tid,
                    lease_id,
                    revoked,
                };
                match emit_serializable_or_human(renderer, out, &payload, &human) {
                    Ok(()) => EXIT_OK,
                    Err(msg) => emit_remote_error(renderer, out, err, &msg),
                }
            }
        }
    }

    /// Starts the local PC remote-peer bridge host, prints endpoint, pairing URI, active model, and optional ASCII QR code without blocking on signals.
    ///
    /// # Arguments
    ///
    /// - `&mut AgentSessionController` - Active headless session controller.
    /// - `Option<&str>` - Optional TCP bind address override.
    /// - `Option<&str>` - Optional explicit pairing bearer token override.
    /// - `bool` - When `true`, renders a scannable Unicode half-block ASCII QR code.
    /// - `&TerminalRenderer` - Active terminal renderer.
    /// - `&mut W` - Primary output stream receiving pairing metadata and QR art.
    /// - `&mut E` - Secondary diagnostic stream.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Bound HTTP endpoint URL on success or startup/encoding error.
    pub fn start_host_session<W, E>(
        controller: &mut AgentSessionController,
        bind_addr: Option<&str>,
        token: Option<&str>,
        show_qr: bool,
        renderer: &TerminalRenderer,
        out: &mut W,
        err: &mut E,
    ) -> Result<String, String>
    where
        W: Write,
        E: Write,
    {
        let _: &mut E = err;
        let (resolved_bind, resolved_token): (String, String) =
            resolve_host_bind_and_token(controller, bind_addr, token);
        let active_tid: String = controller.active_thread_id().to_string();
        let cfg: ResolvedSessionConfig = controller.resolve_effective_config(&active_tid);
        let snap: SessionStatusSnapshot = controller.status_snapshot();
        let engine: AgentRuntimeEngine = controller.engine().clone();
        let registry: Arc<RwLock<PluginRegistry>> = Arc::clone(controller.plugin_registry());
        let blackboard: CoordinationBlackboard = controller.blackboard().clone();
        let models: ModelConfigStore = controller.config_bundle().get_models().clone();
        let vault: SecretVaultStore = controller.secrets_vault().clone();
        let host_cfg: LocalHostStartConfig = LocalHostStartConfig::new(
            resolved_bind,
            resolved_token,
            cfg.get_model_profile_id().clone(),
            cfg.get_permission_mode(),
        );
        let endpoint: String = controller
            .remote_coordinator_mut()
            .start_local_host(engine, registry, blackboard, &models, &vault, host_cfg)?;
        let pairing_uri: String = controller
            .remote_coordinator()
            .local_host_pairing_uri()
            .unwrap_or_default();
        let qr_ascii: Option<String> = if show_qr {
            let matrix_opt: Option<QrCodeMatrix> =
                controller.remote_coordinator().local_host_qr_matrix()?;
            matrix_opt.map(|m: QrCodeMatrix| TerminalRenderer::render_ascii_qr(&m))
        } else {
            None
        };
        let active_model_label: &str = if snap.get_active_model_id().trim().is_empty() {
            snap.get_active_model_profile_id().as_str()
        } else {
            snap.get_active_model_id().as_str()
        };
        let mut lines: Vec<String> = vec![
            format!("Peer bridge host listening on {endpoint}"),
            format!("Active model: {active_model_label}"),
            format!("Pairing URI: {pairing_uri}"),
        ];
        if let Some(ref qr_text) = qr_ascii {
            lines.push(qr_text.clone());
        }
        let payload: HostStartedPayload = HostStartedPayload {
            ok: true,
            endpoint: endpoint.clone(),
            pairing_uri,
            active_model: active_model_label.to_string(),
            qr_ascii,
        };
        emit_serializable_or_human(renderer, out, &payload, &lines.join("\n"))?;
        Ok(endpoint)
    }

    /// Runs the headless PC remote-peer bridge host daemon until Ctrl-C shutdown on native targets.
    ///
    /// # Arguments
    ///
    /// - `&mut AgentSessionController` - Active headless session controller.
    /// - `Option<&str>` - Optional TCP bind address override.
    /// - `Option<&str>` - Optional explicit pairing bearer token override.
    /// - `bool` - When `true`, prints an ASCII QR code alongside the pairing URI.
    /// - `&TerminalRenderer` - Active terminal renderer.
    /// - `&mut W` - Primary output stream.
    /// - `&mut E` - Diagnostic output stream.
    ///
    /// # Returns
    ///
    /// - `i32` - Deterministic CLI exit code (`EXIT_OK` after clean shutdown or `EXIT_RUNTIME_ERROR`).
    pub fn handle_host<W, E>(
        controller: &mut AgentSessionController,
        bind_addr: Option<&str>,
        token: Option<&str>,
        show_qr: bool,
        renderer: &TerminalRenderer,
        out: &mut W,
        err: &mut E,
    ) -> i32
    where
        W: Write,
        E: Write,
    {
        if let Err(msg) =
            Self::start_host_session(controller, bind_addr, token, show_qr, renderer, out, err)
        {
            return emit_remote_error(renderer, out, err, &msg);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if renderer.get_format() == CliOutputFormat::Human && !renderer.get_quiet() {
                let _: Result<(), String> = write_line_flushed(err, MSG_HOST_AWAIT_CTRL_C);
            }
            let rt_res: Result<Runtime, io::Error> =
                Builder::new_current_thread().enable_all().build();
            match rt_res {
                Ok(rt) => {
                    let _: Result<(), io::Error> = rt.block_on(ctrl_c());
                }
                Err(rt_err) => {
                    let _: bool = controller.remote_coordinator_mut().stop_local_host();
                    return emit_remote_error(
                        renderer,
                        out,
                        err,
                        &format!("{ERR_HOST_SIGNAL_RUNTIME}: {rt_err}"),
                    );
                }
            }
            let _: bool = controller.remote_coordinator_mut().stop_local_host();
            if renderer.get_format() == CliOutputFormat::Human && !renderer.get_quiet() {
                let _: Result<(), String> = write_line_flushed(err, MSG_HOST_STOPPED);
            }
            EXIT_OK
        }
        #[cfg(target_arch = "wasm32")]
        {
            EXIT_RUNTIME_ERROR
        }
    }
}
