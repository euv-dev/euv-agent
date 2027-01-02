use super::*;

/// Projects a [`PairedPcProfile`] into a secret-free [`SanitizedPeerView`] omitting the pairing token.
///
/// # Arguments
///
/// - `&PairedPcProfile` - Source paired PC profile.
/// - `Option<&str>` - Currently active peer identifier, if any.
/// - `usize` - Number of cached remote model entries for this peer.
///
/// # Returns
///
/// - `SanitizedPeerView` - Secret-free peer descriptor safe for CLI stdout and JSON output.
pub(crate) fn sanitize_peer_view(
    peer: &PairedPcProfile,
    active_peer_id: Option<&str>,
    cached_models_count: usize,
) -> SanitizedPeerView {
    let is_active: bool = active_peer_id == Some(peer.get_id().as_str());
    SanitizedPeerView {
        id: peer.get_id().clone(),
        name: peer.get_name().clone(),
        endpoint_url: peer.get_endpoint_url().clone(),
        workspace_name: peer.get_workspace_name().clone(),
        model_label: peer.get_model_label().clone(),
        online: peer.get_online(),
        is_active,
        cached_models_count,
    }
}

/// Serializes `payload` and emits it in JSON modes, or writes `human_text` in human mode.
///
/// # Arguments
///
/// - `&TerminalRenderer` - Active terminal renderer.
/// - `&mut W` - Primary output stream.
/// - `&T` - Serializable structured JSON payload.
/// - `&str` - Human-readable fallback string.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on write success or serialization/I/O error.
pub(crate) fn emit_serializable_or_human<T, W>(
    renderer: &TerminalRenderer,
    out: &mut W,
    payload: &T,
    human_text: &str,
) -> Result<(), String>
where
    T: Serialize,
    W: Write,
{
    match renderer.get_format() {
        CliOutputFormat::Json | CliOutputFormat::StreamJson => {
            let val: Value = to_value(payload)
                .map_err(|ser: Error| format!("{ERR_REMOTE_JSON_ENCODE}: {ser}"))?;
            TerminalRenderer::render_json_value(out, &val)
        }
        CliOutputFormat::Human => write_line_flushed(out, human_text),
    }
}

/// Writes an error line to `err` (and structured error JSON to `out` in `--json` mode) and returns `EXIT_RUNTIME_ERROR`.
///
/// # Arguments
///
/// - `&TerminalRenderer` - Active terminal renderer.
/// - `&mut W` - Primary output stream.
/// - `&mut E` - Diagnostic error stream.
/// - `&str` - Human-readable error message.
///
/// # Returns
///
/// - `i32` - Always returns `EXIT_RUNTIME_ERROR` (`1`).
pub(crate) fn emit_remote_error<W, E>(
    renderer: &TerminalRenderer,
    out: &mut W,
    err: &mut E,
    message: &str,
) -> i32
where
    W: Write,
    E: Write,
{
    if renderer.get_format() == CliOutputFormat::Json {
        let payload: RemoteErrorPayload = RemoteErrorPayload {
            ok: false,
            error: message.to_string(),
        };
        if let Ok(val) = to_value(&payload) {
            let _: Result<(), String> = TerminalRenderer::render_json_value(out, &val);
        }
    }
    let _: Result<(), String> = write_line_flushed(err, &format!("error: {message}"));
    EXIT_RUNTIME_ERROR
}

/// Resolves the effective bind address and bearer pairing token for starting a local peer bridge host.
///
/// # Arguments
///
/// - `&AgentSessionController` - Active headless session controller.
/// - `Option<&str>` - Optional CLI `--bind` override.
/// - `Option<&str>` - Optional CLI `--token` override.
///
/// # Returns
///
/// - `(String, String)` - Resolved `(bind_addr, pairing_token)` pair.
pub(crate) fn resolve_host_bind_and_token(
    controller: &AgentSessionController,
    bind_addr: Option<&str>,
    token: Option<&str>,
) -> (String, String) {
    let resolved_bind: String = bind_addr
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            let cfg_bind: &str = controller
                .config_bundle()
                .get_peer()
                .get_host_bind_addr()
                .trim();
            if cfg_bind.is_empty() {
                DEFAULT_LOCAL_HOST_BIND_ADDR.to_string()
            } else {
                cfg_bind.to_string()
            }
        });
    let resolved_token: String = token
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            let from_vault: String = AgentConfigStore::resolve_secret_value(
                controller
                    .config_bundle()
                    .get_peer()
                    .get_pairing_token_ref(),
                controller.secrets_vault(),
            );
            if from_vault.trim().is_empty() {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    format!(
                        "{GENERATED_HOST_TOKEN_PREFIX}{}",
                        PeerBridgeServer::generate_secure_hex_token(32)
                    )
                }
                #[cfg(target_arch = "wasm32")]
                {
                    format!(
                        "{GENERATED_HOST_TOKEN_PREFIX}{}",
                        AgentRuntimeEngine::current_epoch_secs()
                    )
                }
            } else {
                from_vault
            }
        });
    (resolved_bind, resolved_token)
}
