use super::*;

/// Returns the default persistent JSON path (`~/.euv-agent/a2a_peers.json`) for A2A configuration.
///
/// # Returns
///
/// - `PathBuf` - Resolved local JSON path for A2A peer and server configuration.
#[must_use]
pub(crate) fn default_a2a_peers_path() -> PathBuf {
    if let Some(home) = default_skill_user_home() {
        return home.join(AGENT_CONFIG_DIR_NAME).join(A2A_PEERS_FILE_NAME);
    }
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(A2A_PEERS_FILE_NAME)
}

/// Resolves the scoped [`A2aPeerRegistry`] for `engine` (user home `~/.euv-agent/a2a_peers.json` when available, otherwise isolated workspace session storage).
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active workspace runtime engine.
///
/// # Returns
///
/// - `A2aPeerRegistry` - Loaded peer registry scoped to the engine's persistence posture.
#[must_use]
pub(crate) fn a2a_registry_for_engine(engine: &AgentRuntimeEngine) -> A2aPeerRegistry {
    let path: PathBuf = match engine.user_home() {
        Some(home) => home.join(AGENT_CONFIG_DIR_NAME).join(A2A_PEERS_FILE_NAME),
        None => engine
            .workspace_root()
            .join(A2A_SESSION_CONFIG_DIR)
            .join(A2A_PEERS_FILE_NAME),
    };
    A2aPeerRegistry::open(path)
}

/// Loads [`A2aPeerStore`] from `path`, returning a clean default when missing or invalid.
///
/// # Arguments
///
/// - `&Path` - Source JSON file path.
///
/// # Returns
///
/// - `A2aPeerStore` - Loaded or default peer store.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_a2a_peer_store(path: &Path) -> A2aPeerStore {
    let Ok(raw) = fs::read_to_string(path) else {
        return A2aPeerStore::default();
    };
    from_str::<A2aPeerStore>(&raw).unwrap_or_default()
}

/// WebAssembly stub returning an empty default [`A2aPeerStore`].
///
/// # Arguments
///
/// - `&Path` - Ignored path on WebAssembly.
///
/// # Returns
///
/// - `A2aPeerStore` - Empty default peer store.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn load_a2a_peer_store(path: &Path) -> A2aPeerStore {
    let _: &Path = path;
    A2aPeerStore::default()
}

/// Atomically persists `store` to `path` via sibling `.tmp` write and rename.
///
/// # Arguments
///
/// - `&Path` - Destination JSON path.
/// - `&A2aPeerStore` - Store payload to write.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on success or serialization/filesystem error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save_a2a_peer_store(path: &Path, store: &A2aPeerStore) -> Result<(), String> {
    let json_text: String = to_string_pretty(store)
        .map_err(|err: Error| format!("serialize A2A peer store failed: {err}"))?;
    #[cfg(unix)]
    let mode_opt: Option<u32> = Some(SECRETS_UNIX_FILE_MODE);
    #[cfg(not(unix))]
    let mode_opt: Option<u32> = None;
    write_file_atomically(path, json_text.as_bytes(), mode_opt, true)
}

/// WebAssembly no-op stub for `save_a2a_peer_store`.
///
/// # Arguments
///
/// - `&Path` - Ignored path on WebAssembly.
/// - `&A2aPeerStore` - Ignored store on WebAssembly.
///
/// # Returns
///
/// - `Result<(), String>` - Always `Ok(())` on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) fn save_a2a_peer_store(path: &Path, store: &A2aPeerStore) -> Result<(), String> {
    let _: (&Path, &A2aPeerStore) = (path, store);
    Ok(())
}

/// Validates and normalizes an A2A base or endpoint URL (`http://` or `https://`, trimming trailing `/`).
///
/// # Arguments
///
/// - `&str` - Raw URL string supplied by user or tool arguments.
///
/// # Returns
///
/// - `Result<String, String>` - Normalized URL string or validation error.
pub(crate) fn normalize_a2a_url(raw: &str) -> Result<String, String> {
    let trimmed: &str = raw.trim().trim_end_matches('/');
    let valid_scheme: bool =
        trimmed.starts_with(A2A_HTTP_SCHEME) || trimmed.starts_with(A2A_HTTPS_SCHEME);
    if !valid_scheme {
        return Err(ERR_A2A_INVALID_URL.to_string());
    }
    let rest: &str = trimmed
        .strip_prefix(A2A_HTTP_SCHEME)
        .or_else(|| trimmed.strip_prefix(A2A_HTTPS_SCHEME))
        .unwrap_or("");
    if rest.is_empty() || rest.starts_with('/') {
        return Err(ERR_A2A_INVALID_URL.to_string());
    }
    Ok(trimmed.to_string())
}

/// Produces a clean lowercase slug identifier from a peer display name or URL.
///
/// # Arguments
///
/// - `&str` - Raw peer name or URL.
///
/// # Returns
///
/// - `String` - Deterministic lowercase slug.
#[must_use]
pub(crate) fn slugify_a2a_peer_id(raw: &str) -> String {
    let mut out: String = String::with_capacity(raw.len());
    let mut prev_dash: bool = false;
    for ch in raw.trim().chars() {
        let lower: char = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            out.push(lower);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed: String = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        CALL_SOURCE_A2A.to_string()
    } else {
        trimmed
    }
}

/// Returns the current formatted ISO-8601 UTC/local timestamp string for A2A status payloads.
///
/// # Returns
///
/// - `String` - Formatted timestamp string.
#[must_use]
pub(crate) fn current_a2a_timestamp() -> String {
    format_runtime_local_timestamp(A2A_TIMESTAMP_FMT)
}

/// Generates a unique monotonic identifier prefixed with `prefix` (for tasks, contexts, or messages).
///
/// # Arguments
///
/// - `&str` - Identifier prefix (for example `"task"`, `"ctx"`, `"msg"`).
///
/// # Returns
///
/// - `String` - Unique monotonic identifier string.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn next_a2a_id(prefix: &str) -> String {
    #[cfg(not(target_arch = "wasm32"))]
    {
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let seq: u64 = SEQ.fetch_add(1, Ordering::Relaxed);
        let millis: u128 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d: Duration| d.as_millis())
            .unwrap_or(0);
        format!("{prefix}-{millis}-{seq}")
    }
    #[cfg(target_arch = "wasm32")]
    {
        format!("{prefix}-wasm-1")
    }
}

/// Dynamically builds an [`A2aAgentCard`] for the local `euv-agent` workspace including all live discovered `.agents` skills.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active workspace runtime engine.
/// - `&str` - Advertised JSON-RPC endpoint URL (for example `"http://127.0.0.1:9420/a2a"`).
/// - `Option<&str>` - Optional custom agent display name override.
/// - `Option<&str>` - Optional custom agent description override.
///
/// # Returns
///
/// - `A2aAgentCard` - Populated standards-compliant A2A v0.3 Agent Card.
#[must_use]
pub(crate) fn build_local_a2a_agent_card(
    engine: &AgentRuntimeEngine,
    endpoint_url: &str,
    custom_name: Option<&str>,
    custom_desc: Option<&str>,
) -> A2aAgentCard {
    let ws_root: PathBuf = engine.workspace_root();
    let managed_skills: Vec<ManagedSkillItem> = list_managed_skills(&ws_root);
    let mut skills: Vec<A2aAgentSkill> = Vec::with_capacity(managed_skills.len() + 1);
    for item in managed_skills.into_iter() {
        let mut skill: A2aAgentSkill = A2aAgentSkill::new(
            item.get_name().clone(),
            item.get_name().clone(),
            item.get_description().clone(),
        );
        let _: &mut A2aAgentSkill = skill
            .set_input_modes(vec![A2A_MIME_TEXT_PLAIN.to_string()])
            .set_output_modes(vec![A2A_MIME_TEXT_PLAIN.to_string()]);
        skills.push(skill);
    }
    if skills.is_empty() {
        let mut core_skill: A2aAgentSkill = A2aAgentSkill::new(
            A2A_CORE_SKILL_ID.to_string(),
            A2A_CORE_SKILL_NAME.to_string(),
            A2A_CORE_SKILL_DESC.to_string(),
        );
        let _: &mut A2aAgentSkill = core_skill
            .set_input_modes(vec![A2A_MIME_TEXT_PLAIN.to_string()])
            .set_output_modes(vec![A2A_MIME_TEXT_PLAIN.to_string()]);
        skills.push(core_skill);
    }
    let name: String = custom_name
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty())
        .unwrap_or(A2A_DEFAULT_AGENT_NAME)
        .to_string();
    let description: String = custom_desc
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty())
        .unwrap_or(A2A_DEFAULT_AGENT_DESCRIPTION)
        .to_string();
    A2aAgentCard::build(name, description, endpoint_url.to_string(), skills)
}

/// Builds a default local [`A2aTaskExecutor`] bound to `engine` returning workspace-aware status and echo responses.
///
/// # Arguments
///
/// - `AgentRuntimeEngine` - Active runtime engine owning the workspace context.
///
/// # Returns
///
/// - `A2aTaskExecutor` - Shared thread-safe task execution handler.
#[must_use]
pub(crate) fn build_default_a2a_executor(engine: AgentRuntimeEngine) -> A2aTaskExecutor {
    Arc::new(move |task_id: &str, _context_id: &str, prompt: &str| {
        let ws_path: PathBuf = engine.workspace_root();
        let ws_name: String = ws_path
            .file_name()
            .and_then(|n: &OsStr| n.to_str())
            .unwrap_or(A2A_DEFAULT_AGENT_NAME)
            .to_string();
        let clean_prompt: &str = prompt.trim();
        Ok(format!(
            "A2A task `{task_id}` processed by `{ws_name}`: {clean_prompt}"
        ))
    })
}

/// Extracts the base origin URL for `/.well-known/` Agent Card discovery by trimming a trailing `/a2a` RPC path suffix.
///
/// # Arguments
///
/// - `&str` - Normalized peer URL.
///
/// # Returns
///
/// - `String` - Base origin URL ready to append `/.well-known/agent.json`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn well_known_origin_url(normalized_url: &str) -> String {
    normalized_url
        .strip_suffix(A2A_DEFAULT_RPC_PATH)
        .unwrap_or(normalized_url)
        .trim_end_matches('/')
        .to_string()
}

/// Builds a configured native `http-request` client for A2A discovery and RPC calls.
///
/// # Returns
///
/// - `HttpClient` - Configured synchronous HTTP client.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn build_a2a_http_client() -> HttpClient {
    let timeout_ms: u64 = A2A_HTTP_TIMEOUT_SECS.saturating_mul(1000);
    HttpClient::builder()
        .timeout(timeout_ms)
        .redirect(A2A_MAX_REDIRECTS)
        .build()
}

/// Applies optional Bearer authentication and `Accept` headers onto an outgoing `http-request` [`RequestBuilder`].
///
/// # Arguments
///
/// - `&mut RequestBuilder` - Outgoing HTTP request builder.
/// - `Option<&str>` - Optional Bearer token.
/// - `&str` - Desired HTTP `Accept` header value.
/// - `bool` - Whether to attach `Content-Type: application/json`.
#[cfg(not(target_arch = "wasm32"))]
fn apply_a2a_headers(
    req: &mut RequestBuilder,
    bearer_token: Option<&str>,
    accept_header: &str,
    with_json_content: bool,
) {
    let _: &mut RequestBuilder = req.header(A2A_HEADER_ACCEPT, accept_header);
    if with_json_content {
        let _: &mut RequestBuilder = req.header(A2A_HEADER_CONTENT_TYPE, A2A_MIME_JSON);
    }
    if let Some(tok) = bearer_token {
        let clean: &str = tok.trim();
        if !clean.is_empty() {
            let auth_val: String = format!("{A2A_BEARER_PREFIX}{clean}");
            let _: &mut RequestBuilder = req.header(A2A_HEADER_AUTHORIZATION, auth_val);
        }
    }
}

/// Discovers a remote A2A agent's [`A2aAgentCard`] from `/.well-known/agent.json` with automatic fallback to `/.well-known/agent-card.json`.
///
/// # Arguments
///
/// - `&str` - Remote A2A agent base URL or RPC URL.
/// - `Option<&str>` - Optional Bearer token attached via `Authorization: Bearer <token>`.
///
/// # Returns
///
/// - `Result<A2aAgentCard, String>` - Decoded [`A2aAgentCard`] or descriptive network/decode error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn discover_a2a_agent_card(
    base_url: &str,
    bearer_token: Option<&str>,
) -> Result<A2aAgentCard, String> {
    let normalized: String = normalize_a2a_url(base_url)?;
    let origin: String = well_known_origin_url(&normalized);
    let client: HttpClient = build_a2a_http_client();
    let candidates: [String; 2] = [
        format!("{origin}{A2A_WELL_KNOWN_AGENT_PATH}"),
        format!("{origin}{A2A_WELL_KNOWN_AGENT_CARD_PATH}"),
    ];
    let policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    let cancel: AtomicBool = AtomicBool::new(false);
    let mut last_err: String = String::new();
    for url in candidates.iter() {
        match send_http_with_retry(&policy, &cancel, url, || {
            let mut req: RequestBuilder = client.get(url);
            apply_a2a_headers(&mut req, bearer_token, A2A_ACCEPT_JSON, false);
            req.send()
        }) {
            Ok(resp) => {
                let body: String = resp.text();
                match from_str::<A2aAgentCard>(&body) {
                    Ok(mut card) => {
                        if card.get_url().trim().is_empty() {
                            let _: &mut A2aAgentCard = card.set_url(normalized.clone());
                        }
                        return Ok(card);
                    }
                    Err(err) => {
                        last_err = format!("decode Agent Card from `{url}` failed: {err}");
                    }
                }
            }
            Err(err) => {
                last_err = err;
            }
        }
    }
    Err(last_err)
}

/// WebAssembly stub for `discover_a2a_agent_card`.
///
/// # Arguments
///
/// - `&str` - Ignored base URL on WebAssembly.
/// - `Option<&str>` - Ignored Bearer token on WebAssembly.
///
/// # Returns
///
/// - `Result<A2aAgentCard, String>` - Always returns `ERR_A2A_WASM_UNSUPPORTED`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn discover_a2a_agent_card(
    base_url: &str,
    bearer_token: Option<&str>,
) -> Result<A2aAgentCard, String> {
    let _: (&str, Option<&str>) = (base_url, bearer_token);
    Err(ERR_A2A_WASM_UNSUPPORTED.to_string())
}

/// Builds a JSON object helper for A2A payloads and tool schemas.
///
/// # Arguments
///
/// - `Vec<(&str, Value)>` - Ordered key-value pairs.
///
/// # Returns
///
/// - `Value` - Constructed JSON object value.
fn a2a_json_obj(entries: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::with_capacity(entries.len());
    for (k, v) in entries.into_iter() {
        let _: Option<Value> = map.insert(k.to_string(), v);
    }
    Value::Object(map)
}

/// Builds the standard A2A `message/send` or `message/stream` JSON-RPC parameter object.
///
/// # Arguments
///
/// - `&str` - User text payload.
/// - `Option<&str>` - Optional existing task ID.
/// - `Option<&str>` - Optional conversation context ID.
///
/// # Returns
///
/// - `Value` - Structured JSON-RPC `params` value.
#[cfg(not(target_arch = "wasm32"))]
fn build_message_send_params(text: &str, task_id: Option<&str>, context_id: Option<&str>) -> Value {
    let mut msg: A2aMessage = A2aMessage::text_message(
        next_a2a_id(A2A_KEY_MESSAGE),
        A2aRole::User,
        text.to_string(),
    );
    if let Some(tid) = task_id.filter(|s: &&str| !s.trim().is_empty()) {
        let _: &mut A2aMessage = msg.set_task_id(Some(tid.trim().to_string()));
    }
    if let Some(cid) = context_id.filter(|s: &&str| !s.trim().is_empty()) {
        let _: &mut A2aMessage = msg.set_context_id(Some(cid.trim().to_string()));
    }
    let msg_val: Value = to_value(&msg).unwrap_or(Value::Null);
    let mut entries: Vec<(&str, Value)> = vec![(A2A_KEY_MESSAGE, msg_val)];
    if let Some(tid) = task_id.filter(|s: &&str| !s.trim().is_empty()) {
        entries.push((A2A_KEY_ID, Value::String(tid.trim().to_string())));
    }
    if let Some(cid) = context_id.filter(|s: &&str| !s.trim().is_empty()) {
        entries.push((A2A_KEY_CONTEXT_ID, Value::String(cid.trim().to_string())));
    }
    a2a_json_obj(entries)
}

/// Decodes a JSON-RPC `result` value into an [`A2aTask`], automatically wrapping direct [`A2aMessage`] replies.
///
/// # Arguments
///
/// - `&Value` - JSON-RPC `result` payload.
///
/// # Returns
///
/// - `Result<A2aTask, String>` - Decoded [`A2aTask`] or decode diagnostic.
#[cfg(not(target_arch = "wasm32"))]
fn decode_a2a_task_from_result(result: &Value) -> Result<A2aTask, String> {
    if let Ok(task) = from_value::<A2aTask>(result.clone())
        && !task.get_id().trim().is_empty()
    {
        return Ok(task);
    }
    if let Ok(msg) = from_value::<A2aMessage>(result.clone())
        && !msg.get_parts().is_empty()
    {
        let tid: String = msg
            .try_get_task_id()
            .map(str::to_string)
            .unwrap_or_else(|| next_a2a_id(A2A_KEY_TASK));
        let cid: String = msg
            .try_get_context_id()
            .map(str::to_string)
            .unwrap_or_else(|| next_a2a_id(A2A_KEY_CONTEXT_ID));
        let status: A2aTaskStatus = A2aTaskStatus::create(
            A2aTaskState::Completed,
            Some(msg.clone()),
            current_a2a_timestamp(),
        );
        return Ok(A2aTask::create(tid, cid, status, Vec::new(), vec![msg]));
    }
    Err(format!("unexpected A2A result payload: {result}"))
}

/// Executes a unary JSON-RPC 2.0 POST call against `peer` using `http-request`.
///
/// # Arguments
///
/// - `&A2aPeerProfile` - Target remote A2A peer.
/// - `&str` - JSON-RPC method name.
/// - `Value` - Structured JSON-RPC `params` value.
///
/// # Returns
///
/// - `Result<Value, String>` - Successful JSON-RPC `result` value or error message.
#[cfg(not(target_arch = "wasm32"))]
fn call_a2a_jsonrpc(peer: &A2aPeerProfile, method: &str, params: Value) -> Result<Value, String> {
    let rpc_url: String = normalize_a2a_url(peer.effective_rpc_url())?;
    let rpc_req: A2aJsonRpcRequest = A2aJsonRpcRequest::create(
        Value::String(next_a2a_id(CALL_SOURCE_A2A)),
        method.to_string(),
        params,
    );
    let req_bytes: Vec<u8> =
        to_vec(&rpc_req).map_err(|err: Error| format!("encode A2A request failed: {err}"))?;
    let client: HttpClient = build_a2a_http_client();
    let tok_opt: Option<&str> = if peer.get_bearer_token().trim().is_empty() {
        None
    } else {
        Some(peer.get_bearer_token().as_str())
    };
    let policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    let cancel: AtomicBool = AtomicBool::new(false);
    let resp: HttpResponse = send_http_with_retry(&policy, &cancel, &rpc_url, || {
        let mut req: RequestBuilder = client.post(&rpc_url);
        apply_a2a_headers(&mut req, tok_opt, A2A_ACCEPT_JSON, true);
        let _: &mut RequestBuilder = req.body(req_bytes.clone());
        req.send()
    })
    .map_err(|err: String| format!("A2A POST `{rpc_url}` failed: {err}"))?;
    let text_body: String = resp.text();
    let rpc_resp: A2aJsonRpcResponse = from_str::<A2aJsonRpcResponse>(&text_body)
        .map_err(|err: Error| format!("decode A2A JSON-RPC response failed: {err}"))?;
    if let Some(rpc_err) = rpc_resp.try_get_error() {
        return Err(format!(
            "A2A RPC error {}: {}",
            rpc_err.get_code(),
            rpc_err.get_message()
        ));
    }
    rpc_resp
        .try_get_result()
        .cloned()
        .ok_or_else(|| format!("A2A JSON-RPC `{method}` response omitted `result`"))
}

/// Sends a synchronous A2A `message/send` JSON-RPC request to `peer` and returns the resulting [`A2aTask`].
///
/// # Arguments
///
/// - `&A2aPeerProfile` - Target remote A2A peer.
/// - `&str` - User message text to delegate.
/// - `Option<&str>` - Optional existing task identifier.
/// - `Option<&str>` - Optional conversation context identifier.
///
/// # Returns
///
/// - `Result<A2aTask, String>` - Completed or active [`A2aTask`] snapshot.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn send_a2a_message(
    peer: &A2aPeerProfile,
    text: &str,
    task_id: Option<&str>,
    context_id: Option<&str>,
) -> Result<A2aTask, String> {
    let params: Value = build_message_send_params(text, task_id, context_id);
    let result: Value = call_a2a_jsonrpc(peer, A2A_METHOD_MESSAGE_SEND, params)?;
    decode_a2a_task_from_result(&result)
}

/// WebAssembly stub for `send_a2a_message`.
///
/// # Arguments
///
/// - `&A2aPeerProfile` - Ignored peer profile on WebAssembly.
/// - `&str` - Ignored text on WebAssembly.
/// - `Option<&str>` - Ignored task ID on WebAssembly.
/// - `Option<&str>` - Ignored context ID on WebAssembly.
///
/// # Returns
///
/// - `Result<A2aTask, String>` - Always returns `ERR_A2A_WASM_UNSUPPORTED`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn send_a2a_message(
    peer: &A2aPeerProfile,
    text: &str,
    task_id: Option<&str>,
    context_id: Option<&str>,
) -> Result<A2aTask, String> {
    let _: (&A2aPeerProfile, &str, Option<&str>, Option<&str>) = (peer, text, task_id, context_id);
    Err(ERR_A2A_WASM_UNSUPPORTED.to_string())
}

/// Parses a single SSE JSON payload into an [`A2aStreamEvent`], supporting both JSON-RPC envelope and direct event frames.
///
/// # Arguments
///
/// - `&str` - Raw JSON payload extracted from an SSE `data:` frame.
///
/// # Returns
///
/// - `Option<A2aStreamEvent>` - Decoded stream event when valid.
#[cfg(not(target_arch = "wasm32"))]
fn parse_a2a_sse_frame(data_json: &str) -> Option<A2aStreamEvent> {
    let trimmed: &str = data_json.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(rpc_resp) = from_str::<A2aJsonRpcResponse>(trimmed)
        && let Some(res_val) = rpc_resp.try_get_result()
        && let Ok(ev) = from_value::<A2aStreamEvent>(res_val.clone())
    {
        return Some(ev);
    }
    from_str::<A2aStreamEvent>(trimmed).ok()
}

/// Applies an incoming [`A2aStreamEvent`] onto an accumulating [`A2aTask`] snapshot.
///
/// # Arguments
///
/// - `&mut A2aTask` - Accumulating task snapshot.
/// - `&A2aStreamEvent` - Received SSE status or artifact update event.
#[cfg(not(target_arch = "wasm32"))]
fn apply_stream_event_to_task(task: &mut A2aTask, event: &A2aStreamEvent) {
    match event {
        A2aStreamEvent::StatusUpdate {
            task_id,
            context_id,
            status,
            ..
        } => {
            if !task_id.trim().is_empty() {
                let _: &mut A2aTask = task.set_id(task_id.clone());
            }
            if !context_id.trim().is_empty() {
                let _: &mut A2aTask = task.set_context_id(context_id.clone());
            }
            let _: &mut A2aTask = task.set_status(status.clone());
        }
        A2aStreamEvent::ArtifactUpdate {
            task_id,
            context_id,
            artifact,
            append,
            ..
        } => {
            if !task_id.trim().is_empty() {
                let _: &mut A2aTask = task.set_id(task_id.clone());
            }
            if !context_id.trim().is_empty() {
                let _: &mut A2aTask = task.set_context_id(context_id.clone());
            }
            if *append
                && let Some(existing) =
                    task.get_mut_artifacts()
                        .iter_mut()
                        .find(|item: &&mut A2aArtifact| {
                            item.get_artifact_id() == artifact.get_artifact_id()
                        })
            {
                existing
                    .get_mut_parts()
                    .extend(artifact.get_parts().iter().cloned());
            } else {
                task.get_mut_artifacts().push(artifact.clone());
            }
        }
    }
}

/// Sends a streaming A2A `message/stream` JSON-RPC request over `text/event-stream` SSE, invoking `on_event` for every live status and artifact event.
///
/// # Arguments
///
/// - `&A2aPeerProfile` - Target remote A2A peer.
/// - `&str` - User message text to delegate.
/// - `Option<&str>` - Optional existing task identifier.
/// - `Option<&str>` - Optional conversation context identifier.
/// - `EventFn` - Callback invoked for each streamed [`A2aStreamEvent`].
///
/// # Returns
///
/// - `Result<A2aTask, String>` - Final accumulated [`A2aTask`] snapshot.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn stream_a2a_message<EventFn>(
    peer: &A2aPeerProfile,
    text: &str,
    task_id: Option<&str>,
    context_id: Option<&str>,
    mut on_event: EventFn,
) -> Result<A2aTask, String>
where
    EventFn: FnMut(&A2aStreamEvent),
{
    let rpc_url: String = normalize_a2a_url(peer.effective_rpc_url())?;
    let params: Value = build_message_send_params(text, task_id, context_id);
    let rpc_req: A2aJsonRpcRequest = A2aJsonRpcRequest::create(
        Value::String(next_a2a_id(CALL_SOURCE_A2A)),
        A2A_METHOD_MESSAGE_STREAM.to_string(),
        params,
    );
    let req_bytes: Vec<u8> = to_vec(&rpc_req)
        .map_err(|err: Error| format!("encode A2A stream request failed: {err}"))?;
    let client: HttpClient = build_a2a_http_client();
    let mut req: RequestBuilder = client.post(&rpc_url);
    let tok_opt: Option<&str> = if peer.get_bearer_token().trim().is_empty() {
        None
    } else {
        Some(peer.get_bearer_token().as_str())
    };
    apply_a2a_headers(&mut req, tok_opt, A2A_ACCEPT_STREAM, true);
    let _: &mut RequestBuilder = req.body(req_bytes);
    let resp: HttpResponse = req
        .send()
        .map_err(|err: RequestError| format!("A2A stream POST `{rpc_url}` failed: {err}"))?;
    let status: usize = resp.get_status_code();
    let content_type: String = resp.content_type().unwrap_or("").to_ascii_lowercase();
    let body_text: String = resp.text();
    if !(200..300).contains(&status) {
        let snippet: String = body_text.chars().take(320).collect();
        return Err(format!(
            "A2A stream HTTP {status} from `{rpc_url}`: {snippet}"
        ));
    }
    let is_sse: bool = content_type.contains(A2A_MIME_EVENT_STREAM)
        || body_text.trim_start().starts_with(A2A_SSE_DATA_PREFIX);
    if !is_sse {
        let rpc_resp: A2aJsonRpcResponse = from_str::<A2aJsonRpcResponse>(&body_text)
            .map_err(|err: Error| format!("decode A2A stream fallback JSON failed: {err}"))?;
        if let Some(rpc_err) = rpc_resp.try_get_error() {
            return Err(format!(
                "A2A RPC error {}: {}",
                rpc_err.get_code(),
                rpc_err.get_message()
            ));
        }
        let result: Value = rpc_resp
            .try_get_result()
            .cloned()
            .ok_or_else(|| ERR_A2A_STREAM_NO_RESULT.to_string())?;
        return decode_a2a_task_from_result(&result);
    }
    let mut task: A2aTask = A2aTask::create(
        task_id
            .map(str::to_string)
            .unwrap_or_else(|| next_a2a_id(A2A_KEY_TASK)),
        context_id
            .map(str::to_string)
            .unwrap_or_else(|| next_a2a_id(A2A_KEY_CONTEXT_ID)),
        A2aTaskStatus::create(A2aTaskState::Submitted, None, current_a2a_timestamp()),
        Vec::new(),
        Vec::new(),
    );
    let mut data_buf: String = String::new();
    let mut parsed_events: usize = 0;
    for raw_line in body_text.lines() {
        let line: &str = raw_line.trim_end_matches('\r');
        if line.is_empty() {
            if !data_buf.is_empty() {
                if let Some(ev) = parse_a2a_sse_frame(&data_buf) {
                    on_event(&ev);
                    apply_stream_event_to_task(&mut task, &ev);
                    parsed_events = parsed_events.saturating_add(1);
                }
                data_buf.clear();
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix(A2A_SSE_DATA_PREFIX) {
            if !data_buf.is_empty() {
                data_buf.push('\n');
            }
            data_buf.push_str(rest.trim_start());
        }
    }
    if !data_buf.is_empty()
        && let Some(ev) = parse_a2a_sse_frame(&data_buf)
    {
        on_event(&ev);
        apply_stream_event_to_task(&mut task, &ev);
        parsed_events = parsed_events.saturating_add(1);
    }
    if parsed_events == 0 {
        return Err(ERR_A2A_STREAM_EMPTY.to_string());
    }
    Ok(task)
}

/// WebAssembly stub for `stream_a2a_message`.
///
/// # Arguments
///
/// - `&A2aPeerProfile` - Ignored peer profile on WebAssembly.
/// - `&str` - Ignored message text on WebAssembly.
/// - `Option<&str>` - Ignored task ID on WebAssembly.
/// - `Option<&str>` - Ignored context ID on WebAssembly.
/// - `EventFn` - Ignored stream callback on WebAssembly.
///
/// # Returns
///
/// - `Result<A2aTask, String>` - Always returns `ERR_A2A_WASM_UNSUPPORTED`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn stream_a2a_message<EventFn>(
    peer: &A2aPeerProfile,
    text: &str,
    task_id: Option<&str>,
    context_id: Option<&str>,
    on_event: EventFn,
) -> Result<A2aTask, String>
where
    EventFn: FnMut(&A2aStreamEvent),
{
    let _: (&A2aPeerProfile, &str, Option<&str>, Option<&str>, EventFn) =
        (peer, text, task_id, context_id, on_event);
    Err(ERR_A2A_WASM_UNSUPPORTED.to_string())
}

/// Fetches the latest status and artifacts of `task_id` from `peer` via JSON-RPC `tasks/get`.
///
/// # Arguments
///
/// - `&A2aPeerProfile` - Target remote A2A peer.
/// - `&str` - Remote task identifier.
///
/// # Returns
///
/// - `Result<A2aTask, String>` - Retrieved [`A2aTask`] snapshot.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn get_a2a_task(peer: &A2aPeerProfile, task_id: &str) -> Result<A2aTask, String> {
    let params: Value = a2a_json_obj(vec![(
        A2A_KEY_ID,
        Value::String(task_id.trim().to_string()),
    )]);
    let result: Value = call_a2a_jsonrpc(peer, A2A_METHOD_TASKS_GET, params)?;
    decode_a2a_task_from_result(&result)
}

/// WebAssembly stub for `get_a2a_task`.
///
/// # Arguments
///
/// - `&A2aPeerProfile` - Ignored peer profile on WebAssembly.
/// - `&str` - Ignored task ID on WebAssembly.
///
/// # Returns
///
/// - `Result<A2aTask, String>` - Always returns `ERR_A2A_WASM_UNSUPPORTED`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn get_a2a_task(peer: &A2aPeerProfile, task_id: &str) -> Result<A2aTask, String> {
    let _: (&A2aPeerProfile, &str) = (peer, task_id);
    Err(ERR_A2A_WASM_UNSUPPORTED.to_string())
}

/// Requests cancellation of `task_id` on `peer` via JSON-RPC `tasks/cancel`.
///
/// # Arguments
///
/// - `&A2aPeerProfile` - Target remote A2A peer.
/// - `&str` - Remote task identifier.
///
/// # Returns
///
/// - `Result<A2aTask, String>` - Updated canceled [`A2aTask`] snapshot.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn cancel_a2a_task(peer: &A2aPeerProfile, task_id: &str) -> Result<A2aTask, String> {
    let params: Value = a2a_json_obj(vec![(
        A2A_KEY_ID,
        Value::String(task_id.trim().to_string()),
    )]);
    let result: Value = call_a2a_jsonrpc(peer, A2A_METHOD_TASKS_CANCEL, params)?;
    decode_a2a_task_from_result(&result)
}

/// WebAssembly stub for `cancel_a2a_task`.
///
/// # Arguments
///
/// - `&A2aPeerProfile` - Ignored peer profile on WebAssembly.
/// - `&str` - Ignored task ID on WebAssembly.
///
/// # Returns
///
/// - `Result<A2aTask, String>` - Always returns `ERR_A2A_WASM_UNSUPPORTED`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn cancel_a2a_task(peer: &A2aPeerProfile, task_id: &str) -> Result<A2aTask, String> {
    let _: (&A2aPeerProfile, &str) = (peer, task_id);
    Err(ERR_A2A_WASM_UNSUPPORTED.to_string())
}

/// Writes an HTTP/1.1 JSON response with CORS headers onto `stream`.
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected client socket.
/// - `&str` - HTTP status line suffix (for example `"200 OK"`).
/// - `&[u8]` - UTF-8 JSON body bytes.
#[cfg(not(target_arch = "wasm32"))]
fn write_a2a_json_response(stream: &mut TcpStream, status: &str, body: &[u8]) {
    let header: String = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {A2A_MIME_JSON}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Headers: Content-Type, Authorization\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _: Result<(), io::Error> = stream.write_all(header.as_bytes());
    if !body.is_empty() {
        let _: Result<(), io::Error> = stream.write_all(body);
    }
    let _: Result<(), io::Error> = stream.flush();
}

/// Writes HTTP/1.1 SSE response headers onto `stream` for `message/stream`.
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected client socket.
#[cfg(not(target_arch = "wasm32"))]
fn write_a2a_sse_headers(stream: &mut TcpStream) {
    let header: String = format!(
        "HTTP/1.1 {A2A_HTTP_200}\r\nContent-Type: {A2A_MIME_EVENT_STREAM}\r\nCache-Control: no-cache\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Headers: Content-Type, Authorization\r\nConnection: close\r\n\r\n"
    );
    let _: Result<(), io::Error> = stream.write_all(header.as_bytes());
    let _: Result<(), io::Error> = stream.flush();
}

/// Writes a single JSON-RPC wrapped [`A2aStreamEvent`] frame onto an open SSE `stream`.
///
/// # Arguments
///
/// - `&mut TcpStream` - Connected client socket.
/// - `&Value` - Originating JSON-RPC request ID.
/// - `&A2aStreamEvent` - Stream event payload to serialize and flush.
#[cfg(not(target_arch = "wasm32"))]
fn write_a2a_sse_event(stream: &mut TcpStream, req_id: &Value, event: &A2aStreamEvent) {
    let result_val: Value = to_value(event).unwrap_or(Value::Null);
    let rpc_resp: A2aJsonRpcResponse = A2aJsonRpcResponse::ok(req_id.clone(), result_val);
    if let Ok(json_line) = to_string(&rpc_resp) {
        let frame: String = format!("{A2A_SSE_DATA_PREFIX} {json_line}\n\n");
        let _: Result<(), io::Error> = stream.write_all(frame.as_bytes());
        let _: Result<(), io::Error> = stream.flush();
    }
}

/// Extracts the Bearer token from a lowercase HTTP header map.
///
/// # Arguments
///
/// - `&BTreeMap<String, String>` - Lowercase HTTP request headers.
///
/// # Returns
///
/// - `&str` - Extracted Bearer token string or empty slice.
#[cfg(not(target_arch = "wasm32"))]
fn extract_bearer_token(headers: &BTreeMap<String, String>) -> &str {
    let Some(raw) = headers.get(A2A_HEADER_AUTHORIZATION_LOWER) else {
        return "";
    };
    let trimmed: &str = raw.trim();
    let prefix_len: usize = A2A_BEARER_PREFIX_LOWER.len();
    if trimmed
        .as_bytes()
        .get(..prefix_len)
        .is_some_and(|prefix: &[u8]| {
            prefix.eq_ignore_ascii_case(A2A_BEARER_PREFIX_LOWER.as_bytes())
        })
    {
        return trimmed[prefix_len..].trim();
    }
    ""
}

/// Extracts `(task_id, context_id, user_text, user_message)` from A2A `message/send` or `message/stream` JSON-RPC params (v0.3 + v0.2 compatible).
///
/// # Arguments
///
/// - `&Value` - JSON-RPC `params` payload.
///
/// # Returns
///
/// - `Result<(String, String, String, A2aMessage), String>` - Parsed incoming task context and user message.
#[cfg(not(target_arch = "wasm32"))]
fn parse_incoming_message_params(
    params: &Value,
) -> Result<(String, String, String, A2aMessage), String> {
    let Some(msg_val) = params.get(A2A_KEY_MESSAGE) else {
        return Err(ERR_A2A_MISSING_MESSAGE.to_string());
    };
    let mut parts: Vec<A2aPart> = Vec::new();
    if let Some(raw_parts) = msg_val
        .get(A2A_KEY_PARTS)
        .and_then(|v: &Value| v.as_array())
    {
        for raw_part in raw_parts.iter() {
            if let Some(parsed) = A2aPart::from_json_compat(raw_part) {
                parts.push(parsed);
            }
        }
    }
    let user_text: String = parts
        .iter()
        .filter_map(|p: &A2aPart| p.as_text())
        .collect::<Vec<&str>>()
        .join("\n");
    if user_text.trim().is_empty() && parts.is_empty() {
        return Err(ERR_A2A_MISSING_MESSAGE.to_string());
    }
    let task_id: String = params
        .get(A2A_KEY_ID)
        .or_else(|| params.get(A2A_KEY_TASK_ID))
        .or_else(|| msg_val.get(A2A_KEY_TASK_ID))
        .and_then(|v: &Value| v.as_str())
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| next_a2a_id(A2A_KEY_TASK));
    let context_id: String = params
        .get(A2A_KEY_CONTEXT_ID)
        .or_else(|| params.get(A2A_KEY_SESSION_ID))
        .or_else(|| msg_val.get(A2A_KEY_CONTEXT_ID))
        .and_then(|v: &Value| v.as_str())
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| next_a2a_id(A2A_KEY_CONTEXT_ID));
    let mut user_msg: A2aMessage = A2aMessage::text_message(
        next_a2a_id(A2A_KEY_MESSAGE),
        A2aRole::User,
        user_text.clone(),
    );
    let _: &mut A2aMessage = user_msg
        .set_parts(parts)
        .set_task_id(Some(task_id.clone()))
        .set_context_id(Some(context_id.clone()));
    Ok((task_id, context_id, user_text, user_msg))
}

/// Handles a single incoming A2A HTTP connection (Agent Card GET, CORS OPTIONS, JSON-RPC POST, and SSE streaming).
///
/// # Arguments
///
/// - `TcpStream` - Accepted client socket.
/// - `A2aAgentCard` - Local Agent Card served on discovery and extended-card routes.
/// - `String` - Optional expected Bearer token (empty disables authentication).
/// - `A2aTaskStore` - Shared thread-safe task store.
/// - `A2aTaskExecutor` - Pluggable task execution callback.
#[cfg(not(target_arch = "wasm32"))]
fn handle_a2a_connection(
    mut stream: TcpStream,
    card: A2aAgentCard,
    auth_token: String,
    task_store: A2aTaskStore,
    executor: A2aTaskExecutor,
) {
    let timeout_dur: Duration = Duration::from_secs(A2A_SERVER_IO_TIMEOUT_SECS);
    let _: Result<(), io::Error> = stream.set_read_timeout(Some(timeout_dur));
    let _: Result<(), io::Error> = stream.set_write_timeout(Some(timeout_dur));
    let Ok((method, raw_path, headers, body)) = read_http_request(&mut stream) else {
        write_a2a_json_response(&mut stream, A2A_HTTP_400, &[]);
        return;
    };
    let path: &str = raw_path.split('?').next().unwrap_or("");
    if method == HTTP_METHOD_OPTIONS {
        write_a2a_json_response(&mut stream, A2A_HTTP_204, &[]);
        return;
    }
    if method == HTTP_METHOD_GET
        && (path == A2A_WELL_KNOWN_AGENT_PATH || path == A2A_WELL_KNOWN_AGENT_CARD_PATH)
    {
        let payload: Vec<u8> = to_vec(&card).unwrap_or_default();
        write_a2a_json_response(&mut stream, A2A_HTTP_200, &payload);
        return;
    }
    if method != HTTP_METHOD_POST || (path != A2A_ROOT_PATH && path != A2A_DEFAULT_RPC_PATH) {
        write_a2a_json_response(&mut stream, A2A_HTTP_404, &[]);
        return;
    }
    if !auth_token.is_empty() {
        let supplied: &str = extract_bearer_token(&headers);
        if !constant_time_token_eq(&auth_token, supplied) {
            let err_resp: A2aJsonRpcResponse = A2aJsonRpcResponse::err(
                Value::Null,
                A2A_RPC_ERR_UNAUTHORIZED,
                ERR_A2A_UNAUTHORIZED.to_string(),
            );
            let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
            write_a2a_json_response(&mut stream, A2A_HTTP_401, &payload);
            return;
        }
    }
    let rpc_req: A2aJsonRpcRequest = match from_slice::<A2aJsonRpcRequest>(&body) {
        Ok(req) => req,
        Err(err) => {
            let err_resp: A2aJsonRpcResponse = A2aJsonRpcResponse::err(
                Value::Null,
                A2A_RPC_ERR_PARSE,
                format!("JSON parse error: {err}"),
            );
            let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
            write_a2a_json_response(&mut stream, A2A_HTTP_200, &payload);
            return;
        }
    };
    if rpc_req.get_jsonrpc() != A2A_JSONRPC_VERSION || rpc_req.get_method().trim().is_empty() {
        let err_resp: A2aJsonRpcResponse = A2aJsonRpcResponse::err(
            rpc_req.get_id().clone(),
            A2A_RPC_ERR_INVALID_REQUEST,
            ERR_A2A_INVALID_JSONRPC.to_string(),
        );
        let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
        write_a2a_json_response(&mut stream, A2A_HTTP_200, &payload);
        return;
    }
    let req_id: Value = rpc_req.get_id().clone();
    let method_name: &str = rpc_req.get_method().as_str();
    match method_name {
        A2A_METHOD_MESSAGE_SEND | A2A_METHOD_TASKS_SEND => {
            let (task_id, context_id, user_text, user_msg): (String, String, String, A2aMessage) =
                match parse_incoming_message_params(rpc_req.get_params()) {
                    Ok(parsed) => parsed,
                    Err(msg) => {
                        let err_resp: A2aJsonRpcResponse =
                            A2aJsonRpcResponse::err(req_id, A2A_RPC_ERR_INVALID_PARAMS, msg);
                        let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
                        write_a2a_json_response(&mut stream, A2A_HTTP_200, &payload);
                        return;
                    }
                };
            let working_task: A2aTask = A2aTask::create(
                task_id.clone(),
                context_id.clone(),
                A2aTaskStatus::create(A2aTaskState::Working, None, current_a2a_timestamp()),
                Vec::new(),
                vec![user_msg.clone()],
            );
            task_store.upsert_task(working_task);
            let final_task: A2aTask = match executor(&task_id, &context_id, &user_text) {
                Ok(output_text) => {
                    let mut reply_msg: A2aMessage = A2aMessage::text_message(
                        next_a2a_id(A2A_KEY_MESSAGE),
                        A2aRole::Agent,
                        output_text.clone(),
                    );
                    let _: &mut A2aMessage = reply_msg
                        .set_task_id(Some(task_id.clone()))
                        .set_context_id(Some(context_id.clone()));
                    let artifact: A2aArtifact = A2aArtifact::text_artifact(
                        next_a2a_id(A2A_DEFAULT_ARTIFACT_NAME),
                        A2A_DEFAULT_ARTIFACT_NAME.to_string(),
                        output_text,
                    );
                    let status: A2aTaskStatus = A2aTaskStatus::create(
                        A2aTaskState::Completed,
                        Some(reply_msg.clone()),
                        current_a2a_timestamp(),
                    );
                    A2aTask::create(
                        task_id,
                        context_id,
                        status,
                        vec![artifact],
                        vec![user_msg, reply_msg],
                    )
                }
                Err(err_text) => {
                    let mut fail_msg: A2aMessage = A2aMessage::text_message(
                        next_a2a_id(A2A_KEY_MESSAGE),
                        A2aRole::Agent,
                        err_text,
                    );
                    let _: &mut A2aMessage = fail_msg
                        .set_task_id(Some(task_id.clone()))
                        .set_context_id(Some(context_id.clone()));
                    let status: A2aTaskStatus = A2aTaskStatus::create(
                        A2aTaskState::Failed,
                        Some(fail_msg.clone()),
                        current_a2a_timestamp(),
                    );
                    A2aTask::create(
                        task_id,
                        context_id,
                        status,
                        Vec::new(),
                        vec![user_msg, fail_msg],
                    )
                }
            };
            task_store.upsert_task(final_task.clone());
            let result_val: Value = to_value(&final_task).unwrap_or(Value::Null);
            let ok_resp: A2aJsonRpcResponse = A2aJsonRpcResponse::ok(req_id, result_val);
            let payload: Vec<u8> = to_vec(&ok_resp).unwrap_or_default();
            write_a2a_json_response(&mut stream, A2A_HTTP_200, &payload);
        }
        A2A_METHOD_MESSAGE_STREAM | A2A_METHOD_TASKS_SEND_SUBSCRIBE => {
            let (task_id, context_id, user_text, user_msg): (String, String, String, A2aMessage) =
                match parse_incoming_message_params(rpc_req.get_params()) {
                    Ok(parsed) => parsed,
                    Err(msg) => {
                        let err_resp: A2aJsonRpcResponse =
                            A2aJsonRpcResponse::err(req_id, A2A_RPC_ERR_INVALID_PARAMS, msg);
                        let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
                        write_a2a_json_response(&mut stream, A2A_HTTP_200, &payload);
                        return;
                    }
                };
            let working_status: A2aTaskStatus =
                A2aTaskStatus::create(A2aTaskState::Working, None, current_a2a_timestamp());
            let working_task: A2aTask = A2aTask::create(
                task_id.clone(),
                context_id.clone(),
                working_status.clone(),
                Vec::new(),
                vec![user_msg.clone()],
            );
            task_store.upsert_task(working_task);
            write_a2a_sse_headers(&mut stream);
            let working_ev: A2aStreamEvent = A2aStreamEvent::StatusUpdate {
                task_id: task_id.clone(),
                context_id: context_id.clone(),
                status: working_status,
                is_final: false,
            };
            write_a2a_sse_event(&mut stream, &req_id, &working_ev);
            match executor(&task_id, &context_id, &user_text) {
                Ok(output_text) => {
                    let artifact: A2aArtifact = A2aArtifact::text_artifact(
                        next_a2a_id(A2A_DEFAULT_ARTIFACT_NAME),
                        A2A_DEFAULT_ARTIFACT_NAME.to_string(),
                        output_text.clone(),
                    );
                    let art_ev: A2aStreamEvent = A2aStreamEvent::ArtifactUpdate {
                        task_id: task_id.clone(),
                        context_id: context_id.clone(),
                        artifact: artifact.clone(),
                        append: false,
                        last_chunk: true,
                    };
                    write_a2a_sse_event(&mut stream, &req_id, &art_ev);
                    let mut reply_msg: A2aMessage = A2aMessage::text_message(
                        next_a2a_id(A2A_KEY_MESSAGE),
                        A2aRole::Agent,
                        output_text,
                    );
                    let _: &mut A2aMessage = reply_msg
                        .set_task_id(Some(task_id.clone()))
                        .set_context_id(Some(context_id.clone()));
                    let done_status: A2aTaskStatus = A2aTaskStatus::create(
                        A2aTaskState::Completed,
                        Some(reply_msg.clone()),
                        current_a2a_timestamp(),
                    );
                    let done_ev: A2aStreamEvent = A2aStreamEvent::StatusUpdate {
                        task_id: task_id.clone(),
                        context_id: context_id.clone(),
                        status: done_status.clone(),
                        is_final: true,
                    };
                    write_a2a_sse_event(&mut stream, &req_id, &done_ev);
                    let done_task: A2aTask = A2aTask::create(
                        task_id,
                        context_id,
                        done_status,
                        vec![artifact],
                        vec![user_msg, reply_msg],
                    );
                    task_store.upsert_task(done_task);
                }
                Err(err_text) => {
                    let mut fail_msg: A2aMessage = A2aMessage::text_message(
                        next_a2a_id(A2A_KEY_MESSAGE),
                        A2aRole::Agent,
                        err_text,
                    );
                    let _: &mut A2aMessage = fail_msg
                        .set_task_id(Some(task_id.clone()))
                        .set_context_id(Some(context_id.clone()));
                    let fail_status: A2aTaskStatus = A2aTaskStatus::create(
                        A2aTaskState::Failed,
                        Some(fail_msg.clone()),
                        current_a2a_timestamp(),
                    );
                    let fail_ev: A2aStreamEvent = A2aStreamEvent::StatusUpdate {
                        task_id: task_id.clone(),
                        context_id: context_id.clone(),
                        status: fail_status.clone(),
                        is_final: true,
                    };
                    write_a2a_sse_event(&mut stream, &req_id, &fail_ev);
                    let fail_task: A2aTask = A2aTask::create(
                        task_id,
                        context_id,
                        fail_status,
                        Vec::new(),
                        vec![user_msg, fail_msg],
                    );
                    task_store.upsert_task(fail_task);
                }
            }
        }
        A2A_METHOD_TASKS_GET => {
            let task_id: &str = rpc_req
                .get_params()
                .get(A2A_KEY_ID)
                .or_else(|| rpc_req.get_params().get(A2A_KEY_TASK_ID))
                .and_then(|v: &Value| v.as_str())
                .map(str::trim)
                .unwrap_or("");
            if task_id.is_empty() {
                let err_resp: A2aJsonRpcResponse = A2aJsonRpcResponse::err(
                    req_id,
                    A2A_RPC_ERR_INVALID_PARAMS,
                    ERR_A2A_MISSING_TASK_ID.to_string(),
                );
                let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
                write_a2a_json_response(&mut stream, A2A_HTTP_200, &payload);
                return;
            }
            let rpc_resp: A2aJsonRpcResponse = match task_store.get_task(task_id) {
                Some(task) => {
                    A2aJsonRpcResponse::ok(req_id, to_value(&task).unwrap_or(Value::Null))
                }
                None => A2aJsonRpcResponse::err(
                    req_id,
                    A2A_RPC_ERR_TASK_NOT_FOUND,
                    format!("task `{task_id}` not found"),
                ),
            };
            let payload: Vec<u8> = to_vec(&rpc_resp).unwrap_or_default();
            write_a2a_json_response(&mut stream, A2A_HTTP_200, &payload);
        }
        A2A_METHOD_TASKS_CANCEL => {
            let task_id: &str = rpc_req
                .get_params()
                .get(A2A_KEY_ID)
                .or_else(|| rpc_req.get_params().get(A2A_KEY_TASK_ID))
                .and_then(|v: &Value| v.as_str())
                .map(str::trim)
                .unwrap_or("");
            if task_id.is_empty() {
                let err_resp: A2aJsonRpcResponse = A2aJsonRpcResponse::err(
                    req_id,
                    A2A_RPC_ERR_INVALID_PARAMS,
                    ERR_A2A_MISSING_TASK_ID.to_string(),
                );
                let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
                write_a2a_json_response(&mut stream, A2A_HTTP_200, &payload);
                return;
            }
            let rpc_resp: A2aJsonRpcResponse =
                match task_store.cancel_task(task_id, current_a2a_timestamp()) {
                    Ok(canceled) => {
                        A2aJsonRpcResponse::ok(req_id, to_value(&canceled).unwrap_or(Value::Null))
                    }
                    Err((code, msg)) => {
                        let clean_msg: String = if msg.is_empty() {
                            ERR_A2A_TASK_TERMINAL.to_string()
                        } else {
                            msg
                        };
                        A2aJsonRpcResponse::err(req_id, code, clean_msg)
                    }
                };
            let payload: Vec<u8> = to_vec(&rpc_resp).unwrap_or_default();
            write_a2a_json_response(&mut stream, A2A_HTTP_200, &payload);
        }
        A2A_METHOD_EXTENDED_CARD => {
            let result_val: Value = to_value(&card).unwrap_or(Value::Null);
            let ok_resp: A2aJsonRpcResponse = A2aJsonRpcResponse::ok(req_id, result_val);
            let payload: Vec<u8> = to_vec(&ok_resp).unwrap_or_default();
            write_a2a_json_response(&mut stream, A2A_HTTP_200, &payload);
        }
        other => {
            let err_resp: A2aJsonRpcResponse = A2aJsonRpcResponse::err(
                req_id,
                A2A_RPC_ERR_METHOD_NOT_FOUND,
                format!("unknown A2A JSON-RPC method `{other}`"),
            );
            let payload: Vec<u8> = to_vec(&err_resp).unwrap_or_default();
            write_a2a_json_response(&mut stream, A2A_HTTP_200, &payload);
        }
    }
}

/// Starts a live native HTTP + JSON-RPC 2.0 + SSE A2A server bound to `bind_addr`.
///
/// # Arguments
///
/// - `&str` - Socket bind address (for example `"127.0.0.1:0"` or `"127.0.0.1:9420"`).
/// - `A2aAgentCard` - Local Agent Card served on well-known discovery routes.
/// - `Option<String>` - Optional shared Bearer authentication token protecting JSON-RPC calls.
/// - `A2aTaskExecutor` - Pluggable task execution callback invoked for incoming tasks.
///
/// # Returns
///
/// - `Result<A2aServerHandle, String>` - Active server handle or bind error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn start_a2a_server(
    bind_addr: &str,
    mut card: A2aAgentCard,
    auth_token: Option<String>,
    executor: A2aTaskExecutor,
) -> Result<A2aServerHandle, String> {
    let listener: TcpListener = TcpListener::bind(bind_addr)
        .map_err(|err: io::Error| format!("A2A server bind `{bind_addr}` failed: {err}"))?;
    let local_addr: SocketAddr = listener
        .local_addr()
        .map_err(|err: io::Error| format!("A2A server local_addr failed: {err}"))?;
    let concrete_rpc_url: String = format!("{A2A_HTTP_SCHEME}{local_addr}{A2A_DEFAULT_RPC_PATH}");
    if card.get_url().trim().is_empty() || card.get_url().contains(":0") {
        let _: &mut A2aAgentCard = card.set_url(concrete_rpc_url);
    }
    let token_clean: String = auth_token.unwrap_or_default().trim().to_string();
    let task_store: A2aTaskStore = A2aTaskStore::default();
    let loop_store: A2aTaskStore = task_store.clone();
    let shutdown: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let loop_flag: Arc<AtomicBool> = shutdown.clone();
    let thread_handle: JoinHandle<()> = spawn(move || {
        for incoming in listener.incoming() {
            if loop_flag.load(Ordering::Acquire) {
                break;
            }
            if let Ok(stream) = incoming {
                let _: Result<(), io::Error> = stream.set_nodelay(true);
                let conn_card: A2aAgentCard = card.clone();
                let conn_token: String = token_clean.clone();
                let conn_store: A2aTaskStore = loop_store.clone();
                let conn_exec: A2aTaskExecutor = executor.clone();
                let _: JoinHandle<()> = spawn(move || {
                    handle_a2a_connection(stream, conn_card, conn_token, conn_store, conn_exec);
                });
            }
        }
    });
    Ok(A2aServerHandle {
        local_addr,
        task_store,
        shutdown,
        thread_handle: Some(thread_handle),
    })
}

/// WebAssembly stub for `start_a2a_server`.
///
/// # Arguments
///
/// - `&str` - Ignored bind address on WebAssembly.
/// - `A2aAgentCard` - Ignored Agent Card on WebAssembly.
/// - `Option<String>` - Ignored auth token on WebAssembly.
/// - `A2aTaskExecutor` - Ignored executor on WebAssembly.
///
/// # Returns
///
/// - `Result<A2aServerHandle, String>` - Always returns `ERR_A2A_WASM_UNSUPPORTED`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn start_a2a_server(
    bind_addr: &str,
    card: A2aAgentCard,
    auth_token: Option<String>,
    executor: A2aTaskExecutor,
) -> Result<A2aServerHandle, String> {
    let _: (&str, A2aAgentCard, Option<String>, A2aTaskExecutor) =
        (bind_addr, card, auth_token, executor);
    Err(ERR_A2A_WASM_UNSUPPORTED.to_string())
}

/// Returns `true` when `tool_name` is one of the built-in A2A protocol LLM tools.
///
/// # Arguments
///
/// - `&str` - Invoked tool function name.
///
/// # Returns
///
/// - `bool` - `true` for any `a2a_*` built-in tool.
#[must_use]
pub(crate) fn is_a2a_tool_name(tool_name: &str) -> bool {
    matches!(
        tool_name,
        TOOL_A2A_LIST_PEERS
            | TOOL_A2A_DISCOVER_AGENT
            | TOOL_A2A_SEND_TASK
            | TOOL_A2A_GET_TASK
            | TOOL_A2A_CANCEL_TASK
    )
}

/// Builds an OpenAI-compatible function tool schema for one A2A tool.
///
/// # Arguments
///
/// - `&str` - Tool identifier name.
/// - `&str` - Tool description.
/// - `Vec<(&str, &str, &str)>` - Parameter triples `(name, json_type, description)`.
/// - `&[&str]` - Required parameter names.
///
/// # Returns
///
/// - `Value` - Constructed JSON tool schema.
#[cfg(not(target_arch = "wasm32"))]
fn build_a2a_single_schema(
    name: &str,
    description: &str,
    properties: Vec<(&str, &str, &str)>,
    required: &[&str],
) -> Value {
    let mut prop_entries: Vec<(&str, Value)> = Vec::with_capacity(properties.len());
    for (p_name, p_type, p_desc) in properties.into_iter() {
        prop_entries.push((
            p_name,
            a2a_json_obj(vec![
                (JKEY_TYPE, Value::String(p_type.to_string())),
                (JKEY_DESCRIPTION, Value::String(p_desc.to_string())),
            ]),
        ));
    }
    let mut param_entries: Vec<(&str, Value)> = vec![
        (JKEY_TYPE, Value::String(JVAL_OBJECT.to_string())),
        (JKEY_PROPERTIES, a2a_json_obj(prop_entries)),
    ];
    if !required.is_empty() {
        let req_arr: Vec<Value> = required
            .iter()
            .map(|r: &&str| Value::String((*r).to_string()))
            .collect();
        param_entries.push((JKEY_REQUIRED, Value::Array(req_arr)));
    }
    a2a_json_obj(vec![
        (JKEY_TYPE, Value::String(JVAL_FUNCTION.to_string())),
        (
            JKEY_FUNCTION,
            a2a_json_obj(vec![
                (JKEY_NAME, Value::String(name.to_string())),
                (JKEY_DESCRIPTION, Value::String(description.to_string())),
                (JKEY_PARAMETERS, a2a_json_obj(param_entries)),
            ]),
        ),
    ])
}

/// Builds OpenAI-compatible tool schemas for all five A2A protocol tools (`a2a_list_peers`, `a2a_discover_agent`, `a2a_send_task`, `a2a_get_task`, `a2a_cancel_task`).
///
/// # Returns
///
/// - `Vec<Value>` - Ordered JSON tool schema array.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_a2a_tool_schemas() -> Vec<Value> {
    vec![
        build_a2a_single_schema(TOOL_A2A_LIST_PEERS, TOOL_DESC_A2A_LIST_PEERS, vec![], &[]),
        build_a2a_single_schema(
            TOOL_A2A_DISCOVER_AGENT,
            TOOL_DESC_A2A_DISCOVER_AGENT,
            vec![
                (A2A_KEY_URL, JVAL_STRING, PDESC_A2A_URL),
                (A2A_KEY_BEARER_TOKEN, JVAL_STRING, PDESC_A2A_TOKEN),
                (A2A_KEY_SAVE_NAME, JVAL_STRING, PDESC_A2A_SAVE_NAME),
            ],
            &[A2A_KEY_URL],
        ),
        build_a2a_single_schema(
            TOOL_A2A_SEND_TASK,
            TOOL_DESC_A2A_SEND_TASK,
            vec![
                (A2A_KEY_PEER, JVAL_STRING, PDESC_A2A_PEER),
                (A2A_KEY_MESSAGE, JVAL_STRING, PDESC_A2A_MESSAGE),
                (A2A_KEY_TASK_ID_SNAKE, JVAL_STRING, PDESC_A2A_TASK_ID),
                (A2A_KEY_CONTEXT_ID_SNAKE, JVAL_STRING, PDESC_A2A_CONTEXT_ID),
                (A2A_KEY_BEARER_TOKEN, JVAL_STRING, PDESC_A2A_TOKEN),
                (A2A_KEY_STREAM, JVAL_BOOLEAN, PDESC_A2A_STREAM),
            ],
            &[A2A_KEY_PEER, A2A_KEY_MESSAGE],
        ),
        build_a2a_single_schema(
            TOOL_A2A_GET_TASK,
            TOOL_DESC_A2A_GET_TASK,
            vec![
                (A2A_KEY_PEER, JVAL_STRING, PDESC_A2A_PEER),
                (A2A_KEY_TASK_ID_SNAKE, JVAL_STRING, PDESC_A2A_TASK_ID),
                (A2A_KEY_BEARER_TOKEN, JVAL_STRING, PDESC_A2A_TOKEN),
            ],
            &[A2A_KEY_PEER, A2A_KEY_TASK_ID_SNAKE],
        ),
        build_a2a_single_schema(
            TOOL_A2A_CANCEL_TASK,
            TOOL_DESC_A2A_CANCEL_TASK,
            vec![
                (A2A_KEY_PEER, JVAL_STRING, PDESC_A2A_PEER),
                (A2A_KEY_TASK_ID_SNAKE, JVAL_STRING, PDESC_A2A_TASK_ID),
                (A2A_KEY_BEARER_TOKEN, JVAL_STRING, PDESC_A2A_TOKEN),
            ],
            &[A2A_KEY_PEER, A2A_KEY_TASK_ID_SNAKE],
        ),
    ]
}

/// Resolves an [`A2aPeerProfile`] from either a registered peer name/id in `registry` or a direct `http(s)://` URL.
///
/// # Arguments
///
/// - `&A2aPeerRegistry` - Persistent A2A peer registry.
/// - `&str` - Registered peer name/id or direct URL.
/// - `Option<&str>` - Optional Bearer token override.
///
/// # Returns
///
/// - `Result<A2aPeerProfile, String>` - Resolved peer profile ready for RPC invocation.
fn resolve_a2a_peer_target(
    registry: &A2aPeerRegistry,
    peer_ref: &str,
    bearer_override: Option<&str>,
) -> Result<A2aPeerProfile, String> {
    let trimmed: &str = peer_ref.trim();
    if let Some(mut found) = registry.find_peer(trimmed) {
        if let Some(tok) = bearer_override.filter(|s: &&str| !s.trim().is_empty()) {
            let _: &mut A2aPeerProfile = found.set_bearer_token(tok.trim().to_string());
        }
        return Ok(found);
    }
    if trimmed.starts_with(A2A_HTTP_SCHEME) || trimmed.starts_with(A2A_HTTPS_SCHEME) {
        let clean_url: String = normalize_a2a_url(trimmed)?;
        let token: String = bearer_override.unwrap_or("").trim().to_string();
        return Ok(A2aPeerProfile::create(
            slugify_a2a_peer_id(&clean_url),
            clean_url.clone(),
            clean_url,
            token,
        ));
    }
    Err(format!(
        "A2A peer `{trimmed}` not found in registry and is not a valid http(s):// URL"
    ))
}

/// Executes one built-in A2A LLM tool (`a2a_list_peers`, `a2a_discover_agent`, `a2a_send_task`, `a2a_get_task`, `a2a_cancel_task`) against `registry`.
///
/// # Arguments
///
/// - `&A2aPeerRegistry` - Active persistent A2A peer registry.
/// - `&str` - Invoked A2A tool name.
/// - `&Value` - Repaired JSON arguments object.
///
/// # Returns
///
/// - `String` - Compact structured JSON tool result payload for LLM consumption.
#[must_use]
pub(crate) fn execute_a2a_tool_call(
    registry: &A2aPeerRegistry,
    tool_name: &str,
    args: &Value,
) -> String {
    let bearer_opt: Option<&str> = args
        .get(A2A_KEY_BEARER_TOKEN)
        .and_then(|v: &Value| v.as_str())
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty());
    let payload: Value = match tool_name {
        TOOL_A2A_LIST_PEERS => {
            let peers: Vec<A2aPeerProfile> = registry.list_peers();
            let count: usize = peers.len();
            let items: Vec<Value> = peers
                .iter()
                .map(|p: &A2aPeerProfile| {
                    let skills: Vec<Value> = p
                        .try_get_card()
                        .map(|c: &A2aAgentCard| {
                            c.get_skills()
                                .iter()
                                .map(|s: &A2aAgentSkill| Value::String(s.get_name().clone()))
                                .collect()
                        })
                        .unwrap_or_default();
                    a2a_json_obj(vec![
                        (A2A_KEY_ID, Value::String(p.get_id().clone())),
                        (A2A_KEY_NAME, Value::String(p.get_name().clone())),
                        (A2A_KEY_URL, Value::String(p.get_url().clone())),
                        (A2A_KEY_SKILLS, Value::Array(skills)),
                    ])
                })
                .collect();
            a2a_json_obj(vec![
                (A2A_KEY_OK, Value::Bool(true)),
                (A2A_KEY_COUNT, Value::from(count as u64)),
                (A2A_KEY_PEERS, Value::Array(items)),
            ])
        }
        TOOL_A2A_DISCOVER_AGENT => {
            let url: &str = args
                .get(A2A_KEY_URL)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .trim();
            let save_name: Option<&str> = args
                .get(A2A_KEY_SAVE_NAME)
                .and_then(|v: &Value| v.as_str())
                .map(str::trim)
                .filter(|s: &&str| !s.is_empty());
            match discover_a2a_agent_card(url, bearer_opt) {
                Ok(card) => {
                    let mut saved: bool = false;
                    if let Some(name) = save_name {
                        let mut profile: A2aPeerProfile = A2aPeerProfile::create(
                            slugify_a2a_peer_id(name),
                            name.to_string(),
                            url.to_string(),
                            bearer_opt.unwrap_or("").to_string(),
                        );
                        let _: &mut A2aPeerProfile = profile
                            .set_card(Some(card.clone()))
                            .set_last_discovered_at(current_a2a_timestamp());
                        saved = registry.upsert_peer(profile).is_ok();
                    }
                    a2a_json_obj(vec![
                        (A2A_KEY_OK, Value::Bool(true)),
                        (A2A_KEY_SAVED, Value::Bool(saved)),
                        (A2A_KEY_CARD, to_value(&card).unwrap_or(Value::Null)),
                    ])
                }
                Err(err_msg) => a2a_json_obj(vec![
                    (A2A_KEY_OK, Value::Bool(false)),
                    (A2A_KEY_ERROR, Value::String(err_msg)),
                ]),
            }
        }
        TOOL_A2A_SEND_TASK => {
            let peer_ref: &str = args
                .get(A2A_KEY_PEER)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .trim();
            let message: &str = args
                .get(A2A_KEY_MESSAGE)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .trim();
            let task_id: Option<&str> = args
                .get(A2A_KEY_TASK_ID_SNAKE)
                .or_else(|| args.get(A2A_KEY_TASK_ID))
                .and_then(|v: &Value| v.as_str())
                .map(str::trim)
                .filter(|s: &&str| !s.is_empty());
            let context_id: Option<&str> = args
                .get(A2A_KEY_CONTEXT_ID_SNAKE)
                .or_else(|| args.get(A2A_KEY_CONTEXT_ID))
                .and_then(|v: &Value| v.as_str())
                .map(str::trim)
                .filter(|s: &&str| !s.is_empty());
            let use_stream: bool = args
                .get(A2A_KEY_STREAM)
                .and_then(|v: &Value| v.as_bool())
                .unwrap_or(false);
            match resolve_a2a_peer_target(registry, peer_ref, bearer_opt) {
                Ok(peer) => {
                    let mut events_count: usize = 0;
                    let res: Result<A2aTask, String> = if use_stream {
                        stream_a2a_message(
                            &peer,
                            message,
                            task_id,
                            context_id,
                            |_ev: &A2aStreamEvent| {
                                events_count = events_count.saturating_add(1);
                            },
                        )
                    } else {
                        send_a2a_message(&peer, message, task_id, context_id)
                    };
                    match res {
                        Ok(task) => a2a_json_obj(vec![
                            (A2A_KEY_OK, Value::Bool(true)),
                            (A2A_KEY_TASK_ID_SNAKE, Value::String(task.get_id().clone())),
                            (
                                A2A_KEY_CONTEXT_ID_SNAKE,
                                Value::String(task.get_context_id().clone()),
                            ),
                            (
                                A2A_KEY_STATE,
                                Value::String(task.get_status().get_state().as_str().to_string()),
                            ),
                            (A2A_KEY_OUTPUT, Value::String(task.primary_output_text())),
                            (A2A_KEY_EVENTS_COUNT, Value::from(events_count as u64)),
                            (A2A_KEY_TASK, to_value(&task).unwrap_or(Value::Null)),
                        ]),
                        Err(err_msg) => a2a_json_obj(vec![
                            (A2A_KEY_OK, Value::Bool(false)),
                            (A2A_KEY_ERROR, Value::String(err_msg)),
                        ]),
                    }
                }
                Err(err_msg) => a2a_json_obj(vec![
                    (A2A_KEY_OK, Value::Bool(false)),
                    (A2A_KEY_ERROR, Value::String(err_msg)),
                ]),
            }
        }
        TOOL_A2A_GET_TASK => {
            let peer_ref: &str = args
                .get(A2A_KEY_PEER)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .trim();
            let task_id: &str = args
                .get(A2A_KEY_TASK_ID_SNAKE)
                .or_else(|| args.get(A2A_KEY_TASK_ID))
                .or_else(|| args.get(A2A_KEY_ID))
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .trim();
            match resolve_a2a_peer_target(registry, peer_ref, bearer_opt)
                .and_then(|peer: A2aPeerProfile| get_a2a_task(&peer, task_id))
            {
                Ok(task) => a2a_json_obj(vec![
                    (A2A_KEY_OK, Value::Bool(true)),
                    (A2A_KEY_TASK_ID_SNAKE, Value::String(task.get_id().clone())),
                    (
                        A2A_KEY_STATE,
                        Value::String(task.get_status().get_state().as_str().to_string()),
                    ),
                    (A2A_KEY_OUTPUT, Value::String(task.primary_output_text())),
                    (A2A_KEY_TASK, to_value(&task).unwrap_or(Value::Null)),
                ]),
                Err(err_msg) => a2a_json_obj(vec![
                    (A2A_KEY_OK, Value::Bool(false)),
                    (A2A_KEY_ERROR, Value::String(err_msg)),
                ]),
            }
        }
        TOOL_A2A_CANCEL_TASK => {
            let peer_ref: &str = args
                .get(A2A_KEY_PEER)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .trim();
            let task_id: &str = args
                .get(A2A_KEY_TASK_ID_SNAKE)
                .or_else(|| args.get(A2A_KEY_TASK_ID))
                .or_else(|| args.get(A2A_KEY_ID))
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("")
                .trim();
            match resolve_a2a_peer_target(registry, peer_ref, bearer_opt)
                .and_then(|peer: A2aPeerProfile| cancel_a2a_task(&peer, task_id))
            {
                Ok(task) => a2a_json_obj(vec![
                    (A2A_KEY_OK, Value::Bool(true)),
                    (A2A_KEY_TASK_ID_SNAKE, Value::String(task.get_id().clone())),
                    (
                        A2A_KEY_STATE,
                        Value::String(task.get_status().get_state().as_str().to_string()),
                    ),
                    (A2A_KEY_TASK, to_value(&task).unwrap_or(Value::Null)),
                ]),
                Err(err_msg) => a2a_json_obj(vec![
                    (A2A_KEY_OK, Value::Bool(false)),
                    (A2A_KEY_ERROR, Value::String(err_msg)),
                ]),
            }
        }
        other => a2a_json_obj(vec![
            (A2A_KEY_OK, Value::Bool(false)),
            (
                A2A_KEY_ERROR,
                Value::String(format!("unknown A2A tool `{other}`")),
            ),
        ]),
    };
    to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
}
