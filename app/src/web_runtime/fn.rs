use super::*;

/// Builds a sanitized browser download filename for an exported conversation thread.
///
/// # Arguments
///
/// - `&str` - Active conversation thread identifier.
/// - `u64` - Export Unix epoch timestamp in seconds.
/// - `ExportFormat` - Target export format (`Markdown` or `Json`).
///
/// # Returns
///
/// - `String` - Safe browser download filename (`euv-agent-<slug>-<ts>.md` or `.json`).
#[must_use]
pub fn build_web_export_filename(thread_id: &str, epoch_secs: u64, format: ExportFormat) -> String {
    let sanitized: String = thread_id
        .trim()
        .chars()
        .map(|ch: char| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let slug: &str = if sanitized.is_empty() {
        WEB_EXPORT_FALLBACK_SLUG
    } else {
        sanitized.as_str()
    };
    let ext: &str = match format {
        ExportFormat::Markdown => WEB_EXPORT_EXT_MD,
        ExportFormat::Json => WEB_EXPORT_EXT_JSON,
    };
    format!("{WEB_EXPORT_PREFIX}{slug}-{epoch_secs}.{ext}")
}

/// Returns the browser Blob MIME type matching `format`.
///
/// # Arguments
///
/// - `ExportFormat` - Target export format (`Markdown` or `Json`).
///
/// # Returns
///
/// - `&'static str` - UTF-8 MIME content type string for browser `Blob` downloads.
#[must_use]
pub fn web_export_mime_type(format: ExportFormat) -> &'static str {
    match format {
        ExportFormat::Markdown => WEB_EXPORT_MIME_MD,
        ExportFormat::Json => WEB_EXPORT_MIME_JSON,
    }
}

/// Infers a clean MIME type for a browser-selected file using browser metadata and filename extension fallback.
///
/// # Arguments
///
/// - `&str` - Filename reported by the browser file picker.
/// - `&str` - Raw MIME type string reported by `File::type_()`.
///
/// # Returns
///
/// - `String` - Normalized lowercase MIME type string.
#[must_use]
fn infer_web_attachment_mime(filename: &str, raw_mime: &str) -> String {
    let trimmed: &str = raw_mime.trim();
    if !trimmed.is_empty() {
        return trimmed.to_ascii_lowercase();
    }
    let ext: String = Path::new(filename)
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "png" => WEB_MIME_IMAGE_PNG.to_string(),
        "jpg" | WEB_IMAGE_EXT_JPEG => WEB_MIME_IMAGE_JPEG.to_string(),
        WEB_IMAGE_EXT_WEBP => WEB_MIME_IMAGE_WEBP.to_string(),
        "gif" => WEB_MIME_IMAGE_GIF.to_string(),
        _ => WEB_ATTACHMENT_MIME_TEXT_PLAIN.to_string(),
    }
}

/// Converts raw bytes read from a browser `<input type="file">` selection into a validated [`LlmMediaAttachment`].
///
/// # Arguments
///
/// - `&str` - Original filename selected by the user.
/// - `&str` - Raw browser MIME type string (empty triggers extension and UTF-8 detection).
/// - `&[u8]` - Raw file payload bytes.
///
/// # Returns
///
/// - `Result<LlmMediaAttachment, String>` - Staged multimodal image or text attachment or validation error.
pub fn build_web_attachment_from_bytes(
    filename: &str,
    mime_type: &str,
    bytes: &[u8],
) -> Result<LlmMediaAttachment, String> {
    if bytes.is_empty() {
        return Err(ERR_WEB_ATTACHMENT_EMPTY.to_string());
    }
    if bytes.len() > WEB_MAX_ATTACHMENT_BYTES {
        return Err(ERR_WEB_ATTACHMENT_TOO_LARGE.to_string());
    }
    let clean_name: String = filename.trim().to_string();
    let effective_name: String = if clean_name.is_empty() {
        WEB_EXPORT_FALLBACK_SLUG.to_string()
    } else {
        clean_name
    };
    let resolved_mime: String = infer_web_attachment_mime(&effective_name, mime_type);
    if resolved_mime.starts_with(WEB_MIME_PREFIX_IMAGE) {
        let encoded: String = encode_base64_bytes(bytes);
        return Ok(LlmMediaAttachment::new(
            resolved_mime,
            effective_name,
            encoded,
            String::new(),
        ));
    }
    if let Ok(utf8_text) = from_utf8(bytes) {
        let excerpt: String = utf8_text
            .chars()
            .take(WEB_MAX_TEXT_ATTACHMENT_CHARS)
            .collect();
        let text_mime: String = if resolved_mime == WEB_MIME_OCTET_STREAM {
            WEB_ATTACHMENT_MIME_TEXT_PLAIN.to_string()
        } else {
            resolved_mime
        };
        return Ok(LlmMediaAttachment::new(
            text_mime,
            effective_name,
            String::new(),
            excerpt,
        ));
    }
    let encoded: String = encode_base64_bytes(bytes);
    Ok(LlmMediaAttachment::new(
        WEB_MIME_OCTET_STREAM.to_string(),
        effective_name,
        encoded,
        String::new(),
    ))
}

/// Joins a paired PC base URL with an API endpoint path without duplicate slashes.
///
/// # Arguments
///
/// - `&str` - Base URL of the paired `euv-agent` PC bridge.
/// - `&str` - Endpoint path (with or without leading `/`).
///
/// # Returns
///
/// - `String` - Normalized full HTTP(S) target URL.
#[must_use]
pub fn build_web_remote_endpoint_url(base_url: &str, path: &str) -> String {
    let trimmed_base: &str = base_url.trim().trim_end_matches('/');
    let trimmed_path: &str = path.trim().trim_start_matches('/');
    format!("{trimmed_base}/{trimmed_path}")
}

/// Formats a consistent connection-test success banner shared by WebAssembly model probes.
///
/// # Arguments
///
/// - `&str` - Human-readable provider profile name.
/// - `u64` - Measured round-trip latency in milliseconds.
/// - `usize` - Number of discovered model identifiers.
///
/// # Returns
///
/// - `String` - Concise human-readable probe status notice.
#[must_use]
pub fn format_web_connection_test_summary(
    profile_name: &str,
    latency_ms: u64,
    model_count: usize,
) -> String {
    format!("Connected to {profile_name} ({latency_ms}ms · {model_count} models discovered)")
}

/// Computes aspect-ratio-preserving capture dimensions bounded by `max_edge` for browser `<canvas>` snapshots.
///
/// # Arguments
///
/// - `u32` - Source `<video>` natural width in pixels.
/// - `u32` - Source `<video>` natural height in pixels.
/// - `u32` - Maximum allowed longest edge in pixels (for example `1280`).
///
/// # Returns
///
/// - `(u32, u32)` - Bounded `(width, height)` guaranteed to be at least `(1, 1)`.
#[must_use]
pub fn compute_web_capture_scaled_dims(src_w: u32, src_h: u32, max_edge: u32) -> (u32, u32) {
    if src_w == 0 || src_h == 0 {
        return (1, 1);
    }
    let limit: u32 = max_edge.max(1);
    let longest: u32 = src_w.max(src_h);
    if longest <= limit {
        return (src_w, src_h);
    }
    let scale: f64 = f64::from(limit) / f64::from(longest);
    let out_w: u32 = ((f64::from(src_w) * scale).round() as u32).max(1);
    let out_h: u32 = ((f64::from(src_h) * scale).round() as u32).max(1);
    (out_w, out_h)
}

/// Extracts a readable diagnostic string from a JavaScript `JsValue` error or exception.
///
/// # Arguments
///
/// - `&JsValue` - Raw JavaScript exception value returned by a rejected Promise or Web API call.
///
/// # Returns
///
/// - `String` - Human-readable error message.
#[cfg(target_arch = "wasm32")]
#[must_use]
fn js_error_to_string(err: &JsValue) -> String {
    if let Some(text) = err.as_string() {
        return text;
    }
    let name_str: String = Reflect::get(err, &JsValue::from_str(WEB_PROP_NAME))
        .ok()
        .and_then(|v: JsValue| v.as_string())
        .unwrap_or_default();
    let msg_str: String = Reflect::get(err, &JsValue::from_str(WEB_PROP_MESSAGE))
        .ok()
        .and_then(|v: JsValue| v.as_string())
        .unwrap_or_default();
    match (name_str.is_empty(), msg_str.is_empty()) {
        (false, false) => format!("{name_str}: {msg_str}"),
        (true, false) => msg_str,
        (false, true) => name_str,
        (true, true) => format!("{err:?}"),
    }
}

/// Opens the browser `window.localStorage` handle when available.
///
/// # Returns
///
/// - `Result<Storage, String>` - Browser `Storage` handle or diagnostic error.
#[cfg(target_arch = "wasm32")]
fn web_local_storage() -> Result<Storage, String> {
    let win: Window = window().ok_or_else(|| ERR_WEB_NO_WINDOW.to_string())?;
    win.local_storage()
        .map_err(|err: JsValue| js_error_to_string(&err))?
        .ok_or_else(|| ERR_WEB_NO_LOCAL_STORAGE.to_string())
}

/// Reads a UTF-8 string value from browser `localStorage` under `key`.
///
/// # Arguments
///
/// - `&str` - `localStorage` key name.
///
/// # Returns
///
/// - `Option<String>` - Stored string payload when present and readable.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn web_storage_get(key: &str) -> Option<String> {
    let storage: Storage = web_local_storage().ok()?;
    storage.get_item(key).ok().flatten()
}

/// Writes a UTF-8 string value into browser `localStorage` under `key`.
///
/// # Arguments
///
/// - `&str` - `localStorage` key name.
/// - `&str` - Serialized payload string to persist.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on write or browser quota/storage error.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_storage_set(key: &str, value: &str) -> Result<(), String> {
    let storage: Storage = web_local_storage()?;
    storage
        .set_item(key, value)
        .map_err(|err: JsValue| js_error_to_string(&err))
}

/// Loads [`ColdStartRecoveryBundle`] from browser `localStorage`, transitions any `Running` tasks to `InterruptedOnColdStart`, and saves the marked state back cleanly.
///
/// # Returns
///
/// - `ColdStartRecoveryBundle` - Hydrated recovery bundle with interrupted tasks marked.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn web_load_cold_start_recovery() -> ColdStartRecoveryBundle {
    let mut bundle: ColdStartRecoveryBundle = web_storage_get(WEB_STORAGE_KEY_COLD_START_RECOVERY)
        .and_then(|raw: String| from_str::<ColdStartRecoveryBundle>(&raw).ok())
        .map(|b: ColdStartRecoveryBundle| b.sanitized())
        .unwrap_or_default();
    if bundle.mark_running_as_interrupted() > 0 {
        let _: Result<(), String> = web_save_cold_start_recovery(&bundle);
    }
    bundle
}

/// Native fallback stub for browser `localStorage` cold-start recovery loading (native uses `load_cold_start_recovery_and_mark_interrupted`).
///
/// # Returns
///
/// - `ColdStartRecoveryBundle` - Empty default bundle on non-WebAssembly targets.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn web_load_cold_start_recovery() -> ColdStartRecoveryBundle {
    ColdStartRecoveryBundle::default()
}

/// Persists `bundle` into browser `localStorage` under the `euv_agent_cold_start_recovery_v1` key.
///
/// # Arguments
///
/// - `&ColdStartRecoveryBundle` - Cold-start recovery bundle to sanitize and persist.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on write success or storage error diagnostic.
#[cfg(target_arch = "wasm32")]
pub fn web_save_cold_start_recovery(bundle: &ColdStartRecoveryBundle) -> Result<(), String> {
    let clean: ColdStartRecoveryBundle = bundle.clone().sanitized();
    let json_text: String = to_string_pretty(&clean)
        .map_err(|err: Error| format!("serialize web cold-start recovery failed: {err}"))?;
    web_storage_set(WEB_STORAGE_KEY_COLD_START_RECOVERY, &json_text)
}

/// Native fallback stub for browser `localStorage` cold-start recovery saving (native uses `save_cold_start_recovery`).
///
/// # Arguments
///
/// - `&ColdStartRecoveryBundle` - Ignored recovery bundle on non-WebAssembly targets.
///
/// # Returns
///
/// - `Result<(), String>` - Always returns `Ok(())`.
#[cfg(not(target_arch = "wasm32"))]
pub fn web_save_cold_start_recovery(bundle: &ColdStartRecoveryBundle) -> Result<(), String> {
    let _: &ColdStartRecoveryBundle = bundle;
    Ok(())
}

/// Hydrates the unified [`ClientConfigBundle`] and [`SecretVaultStore`] from browser `localStorage`.
///
/// # Returns
///
/// - `(ClientConfigBundle, SecretVaultStore)` - Restored config bundle and local secrets vault, or clean defaults.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn web_load_client_config_bundle() -> (ClientConfigBundle, SecretVaultStore) {
    let vault: SecretVaultStore = web_load_secret_vault();
    let bundle: ClientConfigBundle = web_storage_get(WEB_STORAGE_KEY_CONFIG)
        .and_then(|raw: String| from_str::<ClientConfigBundle>(&raw).ok())
        .map(|cfg: ClientConfigBundle| cfg.sanitized())
        .unwrap_or_default();
    (bundle, vault)
}

/// Loads the persisted browser [`SecretVaultStore`] from `localStorage`.
///
/// # Returns
///
/// - `SecretVaultStore` - Restored secret vault or empty default vault.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn web_load_secret_vault() -> SecretVaultStore {
    web_storage_get(WEB_STORAGE_KEY_SECRETS)
        .and_then(|raw: String| from_str::<SecretVaultStore>(&raw).ok())
        .unwrap_or_default()
}

/// Persists `bundle` into browser `localStorage`, redacting plaintext API keys into `WEB_STORAGE_KEY_SECRETS`.
///
/// # Arguments
///
/// - `&ClientConfigBundle` - Client configuration bundle to sanitize, redact, and persist.
///
/// # Returns
///
/// - `Result<(ClientConfigBundle, SecretVaultStore), String>` - Redacted bundle and updated vault on success.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_save_client_config_bundle(
    bundle: &ClientConfigBundle,
) -> Result<(ClientConfigBundle, SecretVaultStore), String> {
    let existing_vault: SecretVaultStore = web_load_secret_vault();
    let mut clean: ClientConfigBundle = bundle.sanitized();
    let mut next_vault: SecretVaultStore = existing_vault;
    let _: bool = redact_bundle_secrets(&mut clean, &mut next_vault);
    let vault_json: String = to_string_pretty(&next_vault)
        .map_err(|err: Error| format!("serialize web secrets failed: {err}"))?;
    web_storage_set(WEB_STORAGE_KEY_SECRETS, &vault_json)?;
    let cfg_json: String = to_string_pretty(&clean)
        .map_err(|err: Error| format!("serialize web config failed: {err}"))?;
    web_storage_set(WEB_STORAGE_KEY_CONFIG, &cfg_json)?;
    Ok((clean, next_vault))
}

/// Atomically replaces the browser `localStorage` [`SecretVaultStore`] during a full configuration overwrite transfer.
///
/// # Arguments
///
/// - `&SecretVaultStore` - Replacement secrets vault payload.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on write success or storage error diagnostic.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_save_secret_vault(vault: &SecretVaultStore) -> Result<(), String> {
    let vault_json: String = to_string_pretty(vault)
        .map_err(|err: Error| format!("serialize web secrets failed: {err}"))?;
    web_storage_set(WEB_STORAGE_KEY_SECRETS, &vault_json)
}

/// Loads persisted conversation threads from browser `localStorage`.
///
/// # Returns
///
/// - `Option<PersistedThreadsBundle>` - Restored thread bundle containing at least one thread, or `None`.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn web_load_threads_bundle() -> Option<PersistedThreadsBundle> {
    let raw: String = web_storage_get(WEB_STORAGE_KEY_THREADS)?;
    let bundle: PersistedThreadsBundle = deserialize_threads_bundle_json(&raw).ok()?;
    if bundle.get_threads().is_empty() {
        None
    } else {
        Some(bundle)
    }
}

/// Persists `bundle` into browser `localStorage`.
///
/// # Arguments
///
/// - `&PersistedThreadsBundle` - Conversation threads bundle to persist.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on save or serialization/storage error.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_save_threads_bundle(bundle: &PersistedThreadsBundle) -> Result<(), String> {
    let json_text: String = serialize_threads_bundle_json(bundle)?;
    web_storage_set(WEB_STORAGE_KEY_THREADS, &json_text)
}

/// Loads persisted paired PC profiles from browser `localStorage`.
///
/// # Returns
///
/// - `PairedPcStore` - Restored paired PC store or clean default.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn web_load_paired_pcs() -> PairedPcStore {
    let mut store: PairedPcStore = web_storage_get(WEB_STORAGE_KEY_PAIRED_PCS)
        .and_then(|raw: String| from_str::<PairedPcStore>(&raw).ok())
        .unwrap_or_default();
    if store.get_version() == 0 {
        let _: &mut PairedPcStore = store.set_version(PAIRED_PC_STORE_VERSION);
    }
    store
}

/// Persists `store` into browser `localStorage`.
///
/// # Arguments
///
/// - `&PairedPcStore` - Paired PC store to persist.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on save or serialization/storage error.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_save_paired_pcs(store: &PairedPcStore) -> Result<(), String> {
    let json_text: String = to_string_pretty(store)
        .map_err(|err: Error| format!("serialize web paired PCs failed: {err}"))?;
    web_storage_set(WEB_STORAGE_KEY_PAIRED_PCS, &json_text)
}

/// Triggers a real browser file download using a `Blob`, object URL, and temporary `<a download>` element.
///
/// # Arguments
///
/// - `&str` - Download filename shown in the browser save bar.
/// - `&str` - MIME type string for the Blob payload.
/// - `&str` - UTF-8 text content to download.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` when download was triggered or browser DOM error.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_trigger_blob_download(
    filename: &str,
    mime: &str,
    content: &str,
) -> Result<(), String> {
    let win: Window = window().ok_or_else(|| ERR_WEB_NO_WINDOW.to_string())?;
    let doc: Document = win
        .document()
        .ok_or_else(|| ERR_WEB_NO_DOCUMENT.to_string())?;
    let parts: Array = Array::new();
    let _: u32 = parts.push(&JsValue::from_str(content));
    let bag: BlobPropertyBag = BlobPropertyBag::new();
    bag.set_type(mime);
    let blob: Blob = Blob::new_with_str_sequence_and_options(&parts, &bag)
        .map_err(|err: JsValue| js_error_to_string(&err))?;
    let object_url: String =
        Url::create_object_url_with_blob(&blob).map_err(|err: JsValue| js_error_to_string(&err))?;
    let anchor_el: Element = doc
        .create_element(WEB_TAG_ANCHOR)
        .map_err(|err: JsValue| js_error_to_string(&err))?;
    let anchor: HtmlAnchorElement = anchor_el
        .dyn_into::<HtmlAnchorElement>()
        .map_err(|err: Element| format!("anchor cast failed: {err:?}"))?;
    anchor.set_href(&object_url);
    anchor.set_download(filename);
    let _: Result<(), JsValue> = anchor.set_attribute(WEB_ATTR_STYLE, WEB_STYLE_HIDDEN);
    if let Some(body) = doc.body() {
        let _: Result<Node, JsValue> = body.append_child(&anchor);
        anchor.click();
        let _: Result<Node, JsValue> = body.remove_child(&anchor);
    } else {
        anchor.click();
    }
    let _: Result<(), JsValue> = Url::revoke_object_url(&object_url);
    Ok(())
}

/// Writes `text` asynchronously to the browser clipboard via `navigator.clipboard.writeText(...)`.
///
/// # Arguments
///
/// - `&str` - Sanitized UTF-8 text payload to copy.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_copy_text_to_clipboard(text: &str) {
    let Some(win) = window() else {
        return;
    };
    let nav: Navigator = win.navigator();
    let clipboard: Clipboard = nav.clipboard();
    let promise: Promise = clipboard.write_text(text);
    spawn_local(async move {
        let _: Result<JsValue, JsValue> = JsFuture::from(promise).await;
    });
}

/// Opens a hidden browser `<input type="file">` picker, reads the chosen file via `FileReader`, and stages it onto `pending_attachments`.
///
/// # Arguments
///
/// - `AgentClientState` - Shared reactive client state receiving the staged attachment.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_pick_attachment_file(state: AgentClientState) {
    let Some(win) = window() else {
        return;
    };
    let Some(doc) = win.document() else {
        return;
    };
    let Ok(el) = doc.create_element(WEB_TAG_INPUT) else {
        return;
    };
    let Ok(input) = el.dyn_into::<HtmlInputElement>() else {
        return;
    };
    input.set_type(WEB_INPUT_TYPE_FILE);
    let _: Result<(), JsValue> = input.set_attribute(WEB_ATTR_STYLE, WEB_STYLE_HIDDEN);
    if let Some(body) = doc.body() {
        let _: Result<Node, JsValue> = body.append_child(&input);
    }
    let input_for_cb: HtmlInputElement = input.clone();
    let state_for_cb: AgentClientState = state.clone();
    let on_change: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        let files_opt: Option<FileList> = input_for_cb.files();
        if let Some(files) = files_opt
            && let Some(file) = files.get(0)
        {
            let file_name: String = file.name();
            let file_mime: String = file.type_();
            if let Ok(reader) = FileReader::new() {
                let reader_done: FileReader = reader.clone();
                let st_done: AgentClientState = state_for_cb.clone();
                let on_load: Closure<dyn FnMut(JsValue)> =
                    Closure::wrap(Box::new(move |_: JsValue| {
                        if let Ok(res_val) = reader_done.result()
                            && let Ok(buf) = res_val.dyn_into::<ArrayBuffer>()
                        {
                            let arr: Uint8Array = Uint8Array::new(&buf);
                            let mut bytes: Vec<u8> = vec![0; arr.length() as usize];
                            arr.copy_to(&mut bytes);
                            match build_web_attachment_from_bytes(&file_name, &file_mime, &bytes) {
                                Ok(att) => {
                                    let label: String = att.get_filename().clone();
                                    let mut staged: Vec<LlmMediaAttachment> =
                                        st_done.get_pending_attachments().get_untracked();
                                    staged.push(att);
                                    let _: bool = st_done.get_pending_attachments().set(staged);
                                    st_done.close_overlay(OverlayLayer::AttachModal);
                                    let _: bool = st_done
                                        .get_status_banner()
                                        .set_if_changed(format!("Attached `{label}`."));
                                }
                                Err(err_msg) => {
                                    let _: bool =
                                        st_done.get_status_banner().set_if_changed(err_msg);
                                }
                            }
                        }
                    }) as Box<dyn FnMut(JsValue)>);
                let _: Result<(), JsValue> = reader.add_event_listener_with_callback(
                    WEB_EVENT_LOADEND,
                    on_load.as_ref().unchecked_ref(),
                );
                on_load.forget();
                let _: Result<(), JsValue> = reader.read_as_array_buffer(&file);
            }
        }
        input_for_cb.remove();
    }) as Box<dyn FnMut(JsValue)>);
    let _: Result<(), JsValue> = input.add_event_listener_with_callback(
        WEB_EVENT_INPUT_CHANGE,
        on_change.as_ref().unchecked_ref(),
    );
    on_change.forget();
    input.click();
}

/// Executes one browser `fetch()` request with CORS mode, explicit headers, optional JSON body, and optional `AbortController`.
///
/// # Arguments
///
/// - `&str` - HTTP method (`"GET"` or `"POST"`).
/// - `&str` - Target HTTP(S) endpoint URL.
/// - `&[(String, String)]` - Request headers to attach.
/// - `Option<&str>` - Optional UTF-8 request body string.
/// - `Option<&AbortController>` - Optional abort controller wired to request cancellation.
///
/// # Returns
///
/// - `Result<Response, String>` - Browser `Response` object or CORS-annotated error string.
#[cfg(target_arch = "wasm32")]
async fn web_fetch_response(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    abort_ctrl: Option<&AbortController>,
) -> Result<Response, String> {
    let win: Window = window().ok_or_else(|| ERR_WEB_NO_WINDOW.to_string())?;
    let init: RequestInit = RequestInit::new();
    init.set_method(method);
    init.set_mode(RequestMode::Cors);
    if let Some(body_str) = body {
        init.set_body(&JsValue::from_str(body_str));
    }
    if let Some(ctrl) = abort_ctrl {
        init.set_signal(Some(&ctrl.signal()));
    }
    let js_headers: Headers = Headers::new().map_err(|err: JsValue| js_error_to_string(&err))?;
    for (hk, hv) in headers.iter() {
        js_headers
            .set(hk, hv)
            .map_err(|err: JsValue| js_error_to_string(&err))?;
    }
    init.set_headers(&js_headers);
    let req: Request = Request::new_with_str_and_init(url, &init)
        .map_err(|err: JsValue| format_web_fetch_error(url, &js_error_to_string(&err)))?;
    let resp_val: JsValue = JsFuture::from(win.fetch_with_request(&req))
        .await
        .map_err(|err: JsValue| format_web_fetch_error(url, &js_error_to_string(&err)))?;
    resp_val
        .dyn_into::<Response>()
        .map_err(|err: JsValue| format_web_fetch_error(url, &js_error_to_string(&err)))
}

/// Awaits `total_ms` milliseconds in browser timers while polling `cancel_flag` every `poll_ms` milliseconds for immediate cooperative cancellation.
///
/// # Arguments
///
/// - `u64` - Total backoff duration in milliseconds.
/// - `u64` - Polling slice interval in milliseconds.
/// - `Option<&Rc<Cell<bool>>>` - Optional cooperative cancellation flag.
///
/// # Returns
///
/// - `bool` - `true` when aborted by cancellation, `false` when full sleep completed.
#[cfg(target_arch = "wasm32")]
async fn web_sleep_with_cancel(
    total_ms: u64,
    poll_ms: u64,
    cancel_flag: Option<&Rc<Cell<bool>>>,
) -> bool {
    let step: u64 = poll_ms.max(1);
    let mut remaining: u64 = total_ms;
    while remaining > 0 {
        if cancel_flag.is_some_and(|flag: &Rc<Cell<bool>>| flag.get()) {
            return true;
        }
        let slice_ms: i32 = i32::try_from(remaining.min(step)).unwrap_or(50);
        let promise: Promise = Promise::new(&mut |resolve: Function, _reject: Function| {
            if let Some(win) = window() {
                let _: Result<i32, JsValue> =
                    win.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, slice_ms);
            } else {
                let _: Result<JsValue, JsValue> = resolve.call0(&JsValue::NULL);
            }
        });
        let _: Result<JsValue, JsValue> = JsFuture::from(promise).await;
        remaining = remaining.saturating_sub(step.min(remaining));
    }
    cancel_flag.is_some_and(|flag: &Rc<Cell<bool>>| flag.get())
}

/// Executes a browser `fetch()` request with unified exponential backoff retries on transient transport errors and HTTP `408`/`429`/`5xx`, honoring `Retry-After` and fast-failing non-retryable `4xx` codes.
///
/// # Arguments
///
/// - `&str` - HTTP method (`"GET"` or `"POST"`).
/// - `&str` - Target HTTP(S) endpoint URL.
/// - `&[(String, String)]` - Request headers to attach.
/// - `Option<&str>` - Optional UTF-8 request body string.
/// - `Option<&AbortController>` - Optional browser abort controller.
/// - `Option<&Rc<Cell<bool>>>` - Optional cooperative cancellation flag polled every 50ms during retry backoff.
///
/// # Returns
///
/// - `Result<Response, String>` - Successful 2xx browser `Response` object or structured diagnostic error.
#[cfg(target_arch = "wasm32")]
async fn web_fetch_response_with_retry(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    abort_ctrl: Option<&AbortController>,
    cancel_flag: Option<&Rc<Cell<bool>>>,
) -> Result<Response, String> {
    let policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    let mut attempt: usize = 0;
    loop {
        if cancel_flag.is_some_and(|flag: &Rc<Cell<bool>>| flag.get()) {
            return Err(HTTP_ERR_CANCELLED.to_string());
        }
        match web_fetch_response(method, url, headers, body, abort_ctrl).await {
            Ok(resp) => {
                let status: u16 = resp.status();
                if (200..300).contains(&status) {
                    return Ok(resp);
                }
                let retry_after: Option<u64> = resp
                    .headers()
                    .get(HTTP_HEADER_RETRY_AFTER)
                    .ok()
                    .flatten()
                    .and_then(|val: String| {
                        parse_retry_after_secs(&val, policy.get_retry_after_cap_secs())
                    });
                let err_body: String = web_response_text(&resp).await.unwrap_or_default();
                let err_msg: String = format_http_status_error(url, status, &err_body);
                if attempt >= policy.get_max_retries()
                    || classify_http_failure(Some(status), &err_msg)
                        == HttpRetryDisposition::NonRetryable
                {
                    return Err(err_msg);
                }
                let delay_ms: u64 = policy.compute_backoff_ms(attempt, retry_after);
                attempt = attempt.saturating_add(1);
                if web_sleep_with_cancel(delay_ms, policy.get_cancel_poll_ms(), cancel_flag).await {
                    return Err(HTTP_ERR_CANCELLED.to_string());
                }
            }
            Err(err_msg) => {
                if attempt >= policy.get_max_retries()
                    || classify_http_failure(None, &err_msg) == HttpRetryDisposition::NonRetryable
                {
                    return Err(err_msg);
                }
                let delay_ms: u64 = policy.compute_backoff_ms(attempt, None);
                attempt = attempt.saturating_add(1);
                if web_sleep_with_cancel(delay_ms, policy.get_cancel_poll_ms(), cancel_flag).await {
                    return Err(HTTP_ERR_CANCELLED.to_string());
                }
            }
        }
    }
}

/// Reads the full UTF-8 text body of a browser `Response`.
///
/// # Arguments
///
/// - `&Response` - Completed browser HTTP response.
///
/// # Returns
///
/// - `Result<String, String>` - UTF-8 text payload or browser read error.
#[cfg(target_arch = "wasm32")]
async fn web_response_text(resp: &Response) -> Result<String, String> {
    let promise: Promise = resp
        .text()
        .map_err(|err: JsValue| js_error_to_string(&err))?;
    let val: JsValue = JsFuture::from(promise)
        .await
        .map_err(|err: JsValue| js_error_to_string(&err))?;
    Ok(val.as_string().unwrap_or_default())
}

/// Queries the provider `/models` endpoint asynchronously via browser `fetch()` and populates `model_discovered_list` and `model_status_notice`.
///
/// # Arguments
///
/// - `AgentClientState` - Shared reactive client state.
/// - `ModelProviderProfile` - Target custom model profile with resolved API key.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_fetch_models_async(state: AgentClientState, profile: ModelProviderProfile) {
    let _: bool = state
        .get_model_status_notice()
        .set_if_changed(MSG_MODEL_FETCHING.to_string());
    spawn_local(async move {
        let url: String = match build_provider_models_url(&profile) {
            Ok(u) => u,
            Err(err_msg) => {
                let _: bool = state.get_model_status_notice().set_if_changed(err_msg);
                return;
            }
        };
        let key: String = resolve_profile_api_key(&profile);
        let headers: Vec<(String, String)> = build_provider_request_headers(&profile, &key, false);
        let resp: Response =
            match web_fetch_response_with_retry(WEB_HTTP_GET, &url, &headers, None, None, None)
                .await
            {
                Ok(r) => r,
                Err(err_msg) => {
                    let _: bool = state.get_model_status_notice().set_if_changed(err_msg);
                    return;
                }
            };
        let body_text: String = web_response_text(&resp).await.unwrap_or_default();
        match parse_provider_models_response(&url, &body_text) {
            Ok(models) => {
                let count: usize = models.len();
                let _: bool = state.get_model_discovered_list().set(models);
                let msg: String = format!(
                    "Fetched {count} model(s) from {}.",
                    profile.normalized_base_url()
                );
                let _: bool = state.get_model_status_notice().set_if_changed(msg);
            }
            Err(err_msg) => {
                let _: bool = state.get_model_status_notice().set_if_changed(err_msg);
            }
        }
    });
}

/// Tests provider connectivity and authentication asynchronously via browser `fetch()`, updating `model_status_notice` and discovered models.
///
/// # Arguments
///
/// - `AgentClientState` - Shared reactive client state.
/// - `ModelProviderProfile` - Target custom model profile with resolved API key.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_test_connection_async(state: AgentClientState, profile: ModelProviderProfile) {
    let _: bool = state
        .get_model_status_notice()
        .set_if_changed(MSG_MODEL_TESTING.to_string());
    spawn_local(async move {
        let started_ms: u64 = current_epoch_ms();
        let url: String = match build_provider_models_url(&profile) {
            Ok(u) => u,
            Err(err_msg) => {
                let _: bool = state.get_model_status_notice().set_if_changed(err_msg);
                return;
            }
        };
        let key: String = resolve_profile_api_key(&profile);
        let headers: Vec<(String, String)> = build_provider_request_headers(&profile, &key, false);
        let resp: Response =
            match web_fetch_response_with_retry(WEB_HTTP_GET, &url, &headers, None, None, None)
                .await
            {
                Ok(r) => r,
                Err(err_msg) => {
                    let _: bool = state.get_model_status_notice().set_if_changed(err_msg);
                    return;
                }
            };
        let body_text: String = web_response_text(&resp).await.unwrap_or_default();
        let latency_ms: u64 = current_epoch_ms().saturating_sub(started_ms);
        match parse_provider_models_response(&url, &body_text) {
            Ok(models) => {
                let count: usize = models.len();
                let _: bool = state.get_model_discovered_list().set(models);
                let summary: String =
                    format_web_connection_test_summary(profile.get_name(), latency_ms, count);
                let _: bool = state.get_model_status_notice().set_if_changed(summary);
            }
            Err(err_msg) => {
                let _: bool = state.get_model_status_notice().set_if_changed(err_msg);
            }
        }
    });
}

/// Streams one upstream LLM step over browser `fetch()` + `ReadableStreamDefaultReader` (with JSON fallback), invoking `on_chunk(is_reasoning, text)` live.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Target custom model profile.
/// - `&str` - Resolved API key string.
/// - `&[LlmChatMessage]` - Conversation history messages.
/// - `&[Value]` - Client-safe tool schema declarations.
/// - `&Rc<Cell<bool>>` - Cooperative cancellation flag.
/// - `&AbortController` - Browser abort controller cancelling in-flight fetches.
/// - `&mut ChunkFn` - Live delta callback invoked with `(is_reasoning, text)`.
///
/// # Returns
///
/// - `Result<ProviderStepResponse, String>` - Completed step response or diagnostic error.
#[cfg(target_arch = "wasm32")]
async fn web_call_provider_step_streaming<ChunkFn>(
    profile: &ModelProviderProfile,
    resolved_key: &str,
    messages: &[LlmChatMessage],
    tools: &[Value],
    cancel_flag: &Rc<Cell<bool>>,
    abort_ctrl: &AbortController,
    on_chunk: &mut ChunkFn,
) -> Result<ProviderStepResponse, String>
where
    ChunkFn: FnMut(bool, &str),
{
    if cancel_flag.get() {
        return Err(ERR_WEB_STREAM_ABORTED.to_string());
    }
    let (url, payload): (String, Value) =
        build_provider_request_payload(profile, messages, tools, true);
    let body_str: String =
        to_string(&payload).map_err(|err: Error| format!("encode LLM payload failed: {err}"))?;
    let headers: Vec<(String, String)> =
        build_provider_request_headers(profile, resolved_key, true);
    let resp: Response = web_fetch_response_with_retry(
        WEB_HTTP_POST,
        &url,
        &headers,
        Some(&body_str),
        Some(abort_ctrl),
        Some(cancel_flag),
    )
    .await?;
    let content_type: String = resp
        .headers()
        .get(WEB_HEADER_CONTENT_TYPE_LOWER)
        .ok()
        .flatten()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let is_sse_header: bool = content_type.contains(WEB_MIME_EVENT_STREAM_LOWER);
    if is_sse_header
        && let Some(body_stream) = resp.body()
        && let Ok(reader) = body_stream
            .get_reader()
            .dyn_into::<ReadableStreamDefaultReader>()
    {
        let mut parser: ProviderSseStreamParser =
            ProviderSseStreamParser::new(profile.get_wire_api());
        loop {
            if cancel_flag.get() {
                let _: Promise = reader.cancel();
                break;
            }
            let next_val: JsValue = JsFuture::from(reader.read())
                .await
                .map_err(|err: JsValue| format_web_fetch_error(&url, &js_error_to_string(&err)))?;
            let done: bool = Reflect::get(&next_val, &JsValue::from_str(WEB_PROP_DONE))
                .ok()
                .and_then(|v: JsValue| v.as_bool())
                .unwrap_or(true);
            if done {
                break;
            }
            if let Ok(chunk_val) = Reflect::get(&next_val, &JsValue::from_str(WEB_PROP_VALUE_CHUNK))
                && !chunk_val.is_undefined()
                && !chunk_val.is_null()
            {
                let arr: Uint8Array = Uint8Array::new(&chunk_val);
                let mut bytes: Vec<u8> = vec![0; arr.length() as usize];
                arr.copy_to(&mut bytes);
                parser.push_bytes(&bytes, on_chunk);
            }
        }
        return Ok(parser.finish(on_chunk));
    }
    let text_body: String = web_response_text(&resp).await?;
    let trimmed_body: &str = text_body.trim_start();
    if trimmed_body.is_empty() {
        return Err(format!("{HTTP_ERR_EMPTY_BODY} from `{url}`"));
    }
    if trimmed_body.starts_with(SSE_DATA_PREFIX) || trimmed_body.starts_with(SSE_EVENT_PREFIX) {
        return Ok(parse_sse_chunk_for_protocol(
            profile.get_wire_api(),
            &text_body,
            on_chunk,
        ));
    }
    let parsed: Value = from_str::<Value>(&text_body)
        .map_err(|err: Error| format!("invalid JSON response from `{url}`: {err}"))?;
    let step_resp: ProviderStepResponse =
        parse_provider_response_detailed(profile.get_wire_api(), &parsed);
    if !step_resp.get_reasoning_text().is_empty() {
        on_chunk(true, step_resp.get_reasoning_text().as_str());
    }
    if !step_resp.get_text().is_empty() {
        on_chunk(false, step_resp.get_text().as_str());
    }
    Ok(step_resp)
}

/// Spawns a real browser-native streaming LLM turn using `fetch()` + `ReadableStreamDefaultReader` + `ProviderSseStreamParser`, supporting `render_euv_ui` dynamic blocks and live cancellation.
///
/// # Arguments
///
/// - `AgentClientState` - Shared reactive client state.
/// - `String` - Owning conversation thread identifier.
/// - `u64` - Monotonic generation token guarding against cancelled/superseded turns.
/// - `ModelProviderProfile` - Active custom provider profile with resolved API key.
/// - `Vec<LlmChatMessage>` - Outgoing protocol conversation history including multimodal attachments.
/// - `Option<String>` - Optional custom system persona text.
/// - `(Rc<Cell<bool>>, AbortController)` - Cooperative cancellation flag and browser abort controller bound to the Stop button.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_spawn_direct_llm_turn(
    state: AgentClientState,
    thread_id: String,
    generation: u64,
    profile: ModelProviderProfile,
    llm_history: Vec<LlmChatMessage>,
    custom_persona: Option<String>,
    cancel_ctrl: (Rc<Cell<bool>>, AbortController),
) {
    let (cancel_flag, abort_ctrl): (Rc<Cell<bool>>, AbortController) = cancel_ctrl;
    spawn_local(async move {
        let started_ms: u64 = current_epoch_ms();
        let resolved_key: String = resolve_profile_api_key(&profile);
        let tools: Vec<Value> = build_web_client_safe_tool_schemas();
        let mut convo: Vec<LlmChatMessage> =
            compose_system_context_messages(state.get_engine(), custom_persona.as_deref());
        convo.extend(llm_history);
        let mut total_prompt_tokens: u32 = 0;
        let mut total_completion_tokens: u32 = 0;
        let mut total_cache_read_tokens: u64 = 0;
        let mut total_cache_creation_tokens: u64 = 0;
        let mut tool_calls_executed: usize = 0;
        let mut dynamic_blocks: Vec<DynamicUiBlock> = Vec::new();
        let mut call_records: Vec<AgentCallRecord> = Vec::new();
        let mut accumulated_reasoning: String = String::new();
        let mut final_markdown: String = String::new();
        let mut step_error: Option<String> = None;
        for step_idx in 0..WEB_MAX_DIRECT_TOOL_STEPS {
            if cancel_flag.get() {
                return;
            }
            let st_chunk: AgentClientState = state.clone();
            let tid_chunk: String = thread_id.clone();
            let step_res: Result<ProviderStepResponse, String> = web_call_provider_step_streaming(
                &profile,
                &resolved_key,
                &convo,
                &tools,
                &cancel_flag,
                &abort_ctrl,
                &mut |is_reasoning: bool, slice: &str| {
                    if !slice.is_empty() {
                        st_chunk.apply_web_stream_chunk(
                            &tid_chunk,
                            generation,
                            is_reasoning,
                            slice,
                        );
                    }
                },
            )
            .await;
            if cancel_flag.get() {
                return;
            }
            let step: ProviderStepResponse = match step_res {
                Ok(ok_step) => ok_step,
                Err(err_msg) => {
                    step_error = Some(err_msg);
                    break;
                }
            };
            total_prompt_tokens = total_prompt_tokens.saturating_add(step.get_prompt_tokens());
            total_completion_tokens =
                total_completion_tokens.saturating_add(step.get_completion_tokens());
            total_cache_read_tokens =
                total_cache_read_tokens.saturating_add(step.get_cache_read_tokens());
            total_cache_creation_tokens =
                total_cache_creation_tokens.saturating_add(step.get_cache_creation_tokens());
            if !step.get_reasoning_text().is_empty() {
                if !accumulated_reasoning.is_empty() {
                    accumulated_reasoning.push('\n');
                }
                accumulated_reasoning.push_str(step.get_reasoning_text());
            }
            if step.get_tool_calls().is_empty() {
                final_markdown = step.get_text().clone();
                break;
            }
            let mut assistant_msg: LlmChatMessage =
                LlmChatMessage::new(LlmMessageRole::Assistant, step.get_text().clone());
            let _: &mut LlmChatMessage = assistant_msg
                .set_tool_calls(step.get_tool_calls().clone())
                .set_thinking_blocks(step.get_thinking_blocks().clone());
            convo.push(assistant_msg);
            for (tc_idx, call) in step.get_tool_calls().iter().enumerate() {
                let call_id: String = if call.get_call_id().trim().is_empty() {
                    format!("web-call-{step_idx}-{tc_idx}")
                } else {
                    call.get_call_id().clone()
                };
                let (parsed_args, norm_args): (Value, String) =
                    repair_tool_call_arguments(call.get_name(), call.get_arguments_json());
                let started_rec: AgentCallRecord = AgentCallRecord::new(
                    call_id.clone(),
                    AgentCallCategory::ClientControl,
                    call.get_name().clone(),
                    WEB_CALL_SOURCE_CLIENT.to_string(),
                    norm_args.clone(),
                    AgentCallStatus::Running,
                );
                state.apply_web_stream_event(
                    &thread_id,
                    generation,
                    LlmStreamEvent::CallStarted(started_rec.clone()),
                );
                let (tool_json, succeeded): (String, bool) = if call.get_name()
                    == TOOL_RENDER_EUV_UI
                {
                    match execute_render_euv_ui_tool(&parsed_args) {
                        Ok((blk, summary_json)) => {
                            if let DynamicUiBlock::LiveEuvApp {
                                app_id,
                                title,
                                initial_state,
                                handlers,
                                ..
                            } = &blk
                            {
                                state.register_dynamic_app(app_id, title, initial_state, handlers);
                            }
                            dynamic_blocks.push(blk.clone());
                            state.apply_web_stream_event(
                                &thread_id,
                                generation,
                                LlmStreamEvent::DynamicUiMounted(blk),
                            );
                            (summary_json, true)
                        }
                        Err(err_msg) => (
                            format_tool_error_json(WEB_ERR_CODE_TOOL_UNSUPPORTED, &err_msg),
                            false,
                        ),
                    }
                } else if call.get_name() == TOOL_GET_DYNAMIC_UI_STATE {
                    (
                        execute_get_dynamic_ui_state_tool(state.get_engine(), &parsed_args),
                        true,
                    )
                } else if call.get_name() == TOOL_GET_DYNAMIC_UI_EVENTS {
                    (
                        execute_get_dynamic_ui_events_tool(state.get_engine(), &parsed_args),
                        true,
                    )
                } else if call.get_name() == TOOL_RUN_DYNAMIC_LOGIC {
                    let out: String =
                        execute_run_dynamic_logic_tool(state.get_engine(), &parsed_args);
                    let ok: bool = !out.contains("\"ok\":false");
                    (out, ok)
                } else if ClientControlAction::is_client_control_tool(call.get_name()) {
                    match ClientControlAction::from_tool_call(call.get_name(), &norm_args) {
                        Ok(action) => {
                            match state.execute_client_control_action_for_thread(&thread_id, action)
                            {
                                Ok(val) => (val.to_string(), true),
                                Err(err_msg) => (
                                    format_tool_error_json(WEB_ERR_CODE_TOOL_UNSUPPORTED, &err_msg),
                                    false,
                                ),
                            }
                        }
                        Err(err_msg) => (
                            format_tool_error_json(WEB_ERR_CODE_TOOL_UNSUPPORTED, &err_msg),
                            false,
                        ),
                    }
                } else {
                    (
                        format_tool_error_json(
                            WEB_ERR_CODE_TOOL_UNSUPPORTED,
                            WEB_ERR_MSG_TOOL_UNSUPPORTED,
                        ),
                        false,
                    )
                };
                tool_calls_executed = tool_calls_executed.saturating_add(1);
                let mut done_rec: AgentCallRecord = started_rec;
                let _: &mut AgentCallRecord = done_rec
                    .set_status(if succeeded {
                        AgentCallStatus::Succeeded
                    } else {
                        AgentCallStatus::Failed
                    })
                    .set_output_text(tool_json.clone());
                call_records.push(done_rec.clone());
                state.apply_web_stream_event(
                    &thread_id,
                    generation,
                    LlmStreamEvent::CallFinished(done_rec),
                );
                let mut tool_msg: LlmChatMessage =
                    LlmChatMessage::new(LlmMessageRole::Tool, tool_json);
                let _: &mut LlmChatMessage = tool_msg
                    .set_tool_call_id(call_id)
                    .set_tool_name(call.get_name().clone());
                convo.push(tool_msg);
            }
            if step_idx + 1 == WEB_MAX_DIRECT_TOOL_STEPS {
                final_markdown = step.get_text().clone();
            }
        }
        if cancel_flag.get() {
            return;
        }
        let elapsed_ms: u64 = current_epoch_ms().saturating_sub(started_ms);
        let outcome: LlmTurnOutcome = match step_error {
            Some(err_msg) => Err(err_msg),
            None => {
                let mut res: LlmAgentTurnResult = LlmAgentTurnResult::new(
                    final_markdown,
                    profile.get_model_id().clone(),
                    tool_calls_executed,
                    elapsed_ms,
                    total_prompt_tokens,
                    total_completion_tokens,
                );
                let mut coord_metrics: CoordinationMetrics = CoordinationMetrics::default();
                let _: &mut CoordinationMetrics = coord_metrics
                    .set_cache_read_tokens(total_cache_read_tokens)
                    .set_cache_creation_tokens(total_cache_creation_tokens);
                let _: &mut LlmAgentTurnResult = res
                    .set_cache_read_tokens(total_cache_read_tokens)
                    .set_cache_creation_tokens(total_cache_creation_tokens)
                    .set_coordination_metrics(coord_metrics)
                    .set_dynamic_blocks(dynamic_blocks)
                    .set_reasoning_content(accumulated_reasoning)
                    .set_call_records(call_records);
                Ok(res)
            }
        };
        state.complete_web_llm_turn(&thread_id, generation, outcome);
    });
}

/// Claims a paired local `euv-agent` PC asynchronously from WebAssembly over `POST /api/v1/pair/claim`.
///
/// # Arguments
///
/// - `AgentClientState` - Shared reactive client state.
/// - `PeerPairingPayload` - Parsed pairing URI payload containing endpoint URL and bearer token.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_pair_pc_from_uri_async(state: AgentClientState, payload: PeerPairingPayload) {
    let _: bool = state
        .get_status_banner()
        .set_if_changed(MSG_PAIRING_IN_PROGRESS.to_string());
    spawn_local(async move {
        let url: String =
            build_web_remote_endpoint_url(payload.get_endpoint_url(), PAIR_CLAIM_HTTP_PATH);
        let headers: Vec<(String, String)> = vec![
            (
                HEADER_BRIDGE_CONTENT_TYPE.to_string(),
                BRIDGE_MIME_JSON.to_string(),
            ),
            (
                HEADER_BRIDGE_AUTHORIZATION.to_string(),
                format!("{BRIDGE_BEARER_PREFIX}{}", payload.get_token()),
            ),
        ];
        let resp: Response = match web_fetch_response_with_retry(
            WEB_HTTP_POST,
            &url,
            &headers,
            Some(EMPTY_JSON_OBJECT),
            None,
            None,
        )
        .await
        {
            Ok(r) => r,
            Err(err_msg) => {
                let notice: String = format!("Pairing failed: {err_msg}");
                let _: bool = state.get_status_banner().set_if_changed(notice.clone());
                state.push_log(LogLevel::Error, LOG_SRC_PEER, notice);
                return;
            }
        };
        let body_text: String = web_response_text(&resp).await.unwrap_or_default();
        match from_str::<RemotePairClaimResponse>(&body_text) {
            Ok(claim) => {
                let profile: PairedPcProfile = build_paired_pc_profile_from_claim(&payload, &claim);
                let _: PairedPcProfile = state.apply_paired_pc_profile_from_web(profile);
            }
            Err(err) => {
                let notice: String = format!("Invalid pair claim JSON from `{url}`: {err}");
                let _: bool = state.get_status_banner().set_if_changed(notice.clone());
                state.push_log(LogLevel::Error, LOG_SRC_PEER, notice);
            }
        }
    });
}

/// Fetches a host's full configuration overwrite envelope from `GET /api/v1/config/export` over browser `fetch()` and applies it live.
///
/// # Arguments
///
/// - `AgentClientState` - Shared reactive client state.
/// - `ConfigSyncQrPayload` - Parsed LAN configuration sync payload carrying endpoint URL and bearer token.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_fetch_config_sync_async(state: AgentClientState, payload: ConfigSyncQrPayload) {
    let loc: AppLocale = state.active_locale_untracked();
    let _: bool = state
        .get_status_banner()
        .set_if_changed(t(loc, I18N_KEY_QR_STATUS_CONFIG_FETCHING).to_string());
    spawn_local(async move {
        let url: String =
            build_web_remote_endpoint_url(payload.get_endpoint_url(), PAIR_CONFIG_EXPORT_HTTP_PATH);
        let headers: Vec<(String, String)> = vec![(
            HEADER_BRIDGE_AUTHORIZATION.to_string(),
            format!("{BRIDGE_BEARER_PREFIX}{}", payload.get_token()),
        )];
        let resp: Response =
            match web_fetch_response(WEB_HTTP_GET, &url, &headers, None, None).await {
                Ok(r) => r,
                Err(err_msg) => {
                    let notice: String = format!("Config sync failed: {err_msg}");
                    let _: bool = state.get_status_banner().set_if_changed(notice.clone());
                    state.push_log(LogLevel::Error, LOG_SRC_PEER, notice);
                    return;
                }
            };
        let status: u16 = resp.status();
        let body_text: String = web_response_text(&resp).await.unwrap_or_default();
        if !(200..300).contains(&status) {
            let snippet: String = body_text.chars().take(240).collect();
            let notice: String = format!("Config sync HTTP {status} from `{url}`: {snippet}");
            let _: bool = state.get_status_banner().set_if_changed(notice.clone());
            state.push_log(LogLevel::Error, LOG_SRC_PEER, notice);
            return;
        }
        match from_str::<FullConfigTransferEnvelope>(&body_text) {
            Ok(envelope) => {
                if let Err(err_msg) = state.apply_full_config_overwrite(envelope) {
                    let _: bool = state.get_status_banner().set_if_changed(err_msg.clone());
                    state.push_log(LogLevel::Error, LOG_SRC_PEER, err_msg);
                }
            }
            Err(err) => {
                let notice: String = format!("Invalid config export JSON from `{url}`: {err}");
                let _: bool = state.get_status_banner().set_if_changed(notice.clone());
                state.push_log(LogLevel::Error, LOG_SRC_PEER, notice);
            }
        }
    });
}

/// Streams a remote-PC chat turn from WebAssembly via `POST /api/v1/chat/stream`, feeding SSE [`LlmStreamEvent`] frames live into `AgentClientState`.
///
/// # Arguments
///
/// - `AgentClientState` - Shared reactive client state.
/// - `String` - Owning conversation thread identifier.
/// - `u64` - Monotonic generation token guarding against stale callbacks.
/// - `PairedPcProfile` - Target paired PC profile.
/// - `RemoteChatStreamRequest` - Serialized remote chat stream request payload.
/// - `Rc<Cell<bool>>` - Cooperative cancellation flag.
/// - `AbortController` - Browser abort controller bound to the Stop button.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_spawn_remote_pc_llm_turn(
    state: AgentClientState,
    thread_id: String,
    generation: u64,
    peer: PairedPcProfile,
    stream_req: RemoteChatStreamRequest,
    cancel_flag: Rc<Cell<bool>>,
    abort_ctrl: AbortController,
) {
    spawn_local(async move {
        let url: String =
            build_web_remote_endpoint_url(peer.get_endpoint_url(), PAIR_CHAT_STREAM_HTTP_PATH);
        let body_str: String = match to_string(&stream_req) {
            Ok(s) => s,
            Err(err) => {
                state.complete_web_llm_turn(
                    &thread_id,
                    generation,
                    Err(format!("encode remote chat request failed: {err}")),
                );
                return;
            }
        };
        let headers: Vec<(String, String)> = vec![
            (
                HEADER_BRIDGE_CONTENT_TYPE.to_string(),
                BRIDGE_MIME_JSON.to_string(),
            ),
            (
                HEADER_BRIDGE_ACCEPT.to_string(),
                BRIDGE_MIME_EVENT_STREAM.to_string(),
            ),
            (
                HEADER_BRIDGE_AUTHORIZATION.to_string(),
                format!("{BRIDGE_BEARER_PREFIX}{}", peer.get_token()),
            ),
        ];
        let resp: Response = match web_fetch_response(
            WEB_HTTP_POST,
            &url,
            &headers,
            Some(&body_str),
            Some(&abort_ctrl),
        )
        .await
        {
            Ok(r) => r,
            Err(err_msg) => {
                if !cancel_flag.get() {
                    state.complete_web_llm_turn(&thread_id, generation, Err(err_msg));
                }
                return;
            }
        };
        let status: u16 = resp.status();
        if !(200..300).contains(&status) {
            let err_body: String = web_response_text(&resp).await.unwrap_or_default();
            let snippet: String = err_body.chars().take(360).collect();
            if !cancel_flag.get() {
                state.complete_web_llm_turn(
                    &thread_id,
                    generation,
                    Err(format!("Remote PC HTTP {status} from `{url}`: {snippet}")),
                );
            }
            return;
        }
        let mut terminal_outcome: Option<LlmTurnOutcome> = None;
        let mut pending_bytes: Vec<u8> = Vec::new();
        if let Some(body_stream) = resp.body()
            && let Ok(reader) = body_stream
                .get_reader()
                .dyn_into::<ReadableStreamDefaultReader>()
        {
            loop {
                if cancel_flag.get() {
                    let _: Promise = reader.cancel();
                    return;
                }
                let next_val: JsValue = match JsFuture::from(reader.read()).await {
                    Ok(v) => v,
                    Err(err) => {
                        if !cancel_flag.get() {
                            state.complete_web_llm_turn(
                                &thread_id,
                                generation,
                                Err(format_web_fetch_error(&url, &js_error_to_string(&err))),
                            );
                        }
                        return;
                    }
                };
                let done: bool = Reflect::get(&next_val, &JsValue::from_str(WEB_PROP_DONE))
                    .ok()
                    .and_then(|v: JsValue| v.as_bool())
                    .unwrap_or(true);
                if done {
                    break;
                }
                if let Ok(chunk_val) =
                    Reflect::get(&next_val, &JsValue::from_str(WEB_PROP_VALUE_CHUNK))
                    && !chunk_val.is_undefined()
                    && !chunk_val.is_null()
                {
                    let arr: Uint8Array = Uint8Array::new(&chunk_val);
                    let mut bytes: Vec<u8> = vec![0; arr.length() as usize];
                    arr.copy_to(&mut bytes);
                    pending_bytes.extend_from_slice(&bytes);
                    let mut start: usize = 0;
                    let mut lines: Vec<Vec<u8>> = Vec::new();
                    for (idx, &b) in pending_bytes.iter().enumerate() {
                        if b == b'\n' {
                            lines.push(pending_bytes[start..=idx].to_vec());
                            start = idx + 1;
                        }
                    }
                    if start > 0 {
                        let _: Vec<u8> = pending_bytes.drain(..start).collect();
                    }
                    for line_bytes in lines.into_iter() {
                        let line_str: Cow<'_, str> = String::from_utf8_lossy(&line_bytes);
                        match consume_remote_sse_line(
                            line_str.as_ref(),
                            &mut |ev: LlmStreamEvent| {
                                state.apply_web_stream_event(&thread_id, generation, ev);
                            },
                        ) {
                            Ok(Some(done_outcome)) => {
                                terminal_outcome = Some(done_outcome);
                                break;
                            }
                            Ok(None) => {}
                            Err(parse_err) => {
                                terminal_outcome = Some(Err(parse_err));
                                break;
                            }
                        }
                    }
                    if terminal_outcome.is_some() {
                        break;
                    }
                }
            }
        }
        if terminal_outcome.is_none() && !pending_bytes.is_empty() {
            let tail_str: Cow<'_, str> = String::from_utf8_lossy(&pending_bytes);
            if let Ok(Some(done_outcome)) =
                consume_remote_sse_line(tail_str.as_ref(), &mut |ev: LlmStreamEvent| {
                    state.apply_web_stream_event(&thread_id, generation, ev);
                })
            {
                terminal_outcome = Some(done_outcome);
            }
        }
        if cancel_flag.get() {
            return;
        }
        let final_res: LlmTurnOutcome =
            terminal_outcome.unwrap_or_else(|| Err(ERR_REMOTE_STREAM_INCOMPLETE.to_string()));
        state.complete_web_llm_turn(&thread_id, generation, final_res);
    });
}

/// Dispatches a best-effort asynchronous `POST /api/v1/chat/cancel` request from WebAssembly to a paired remote PC.
///
/// # Arguments
///
/// - `PairedPcProfile` - Target paired PC profile.
/// - `String` - Thread identifier to cancel on the remote PC.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_dispatch_remote_chat_cancel(peer: PairedPcProfile, thread_id: String) {
    spawn_local(async move {
        let url: String =
            build_web_remote_endpoint_url(peer.get_endpoint_url(), PAIR_CHAT_CANCEL_HTTP_PATH);
        let Ok(body_str) = to_string(&RemoteChatCancelRequest::new(thread_id)) else {
            return;
        };
        let headers: Vec<(String, String)> = vec![
            (
                HEADER_BRIDGE_CONTENT_TYPE.to_string(),
                BRIDGE_MIME_JSON.to_string(),
            ),
            (
                HEADER_BRIDGE_AUTHORIZATION.to_string(),
                format!("{BRIDGE_BEARER_PREFIX}{}", peer.get_token()),
            ),
        ];
        let _: Result<Response, String> =
            web_fetch_response(WEB_HTTP_POST, &url, &headers, Some(&body_str), None).await;
    });
}

/// Stops all active tracks on a browser `MediaStream` so the hardware camera or screen-share indicator turns off immediately.
///
/// # Arguments
///
/// - `&MediaStream` - Active browser media stream to stop.
#[cfg(target_arch = "wasm32")]
fn stop_browser_media_stream(stream: &MediaStream) {
    let tracks: Array = stream.get_tracks();
    for idx in 0..tracks.length() {
        let item: JsValue = tracks.get(idx);
        if let Ok(track) = item.dyn_into::<MediaStreamTrack>() {
            track.stop();
        }
    }
}

/// Stops and releases the active browser camera or screen-share stream handle for `source`.
///
/// # Arguments
///
/// - `VisionCaptureSource` - Target live capture source (`Camera` or `Screen`).
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_stop_live_vision_stream(source: VisionCaptureSource) {
    match source {
        VisionCaptureSource::Camera => {
            WEB_CAMERA_HANDLE.with(|slot: &RefCell<Option<WebLiveMediaHandle>>| {
                if let Ok(mut guard) = slot.try_borrow_mut()
                    && let Some(handle) = guard.take()
                {
                    stop_browser_media_stream(&handle.stream);
                    handle.video.remove();
                }
            });
        }
        VisionCaptureSource::Screen => {
            WEB_SCREEN_HANDLE.with(|slot: &RefCell<Option<WebLiveMediaHandle>>| {
                if let Ok(mut guard) = slot.try_borrow_mut()
                    && let Some(handle) = guard.take()
                {
                    stop_browser_media_stream(&handle.stream);
                    handle.video.remove();
                }
            });
        }
    }
}

/// Captures one scaled (`<= 1280px`) JPEG + RGBA preview [`LiveVisionFrame`] from an active hidden `<video>` element onto an offscreen `<canvas>`.
///
/// # Arguments
///
/// - `&HtmlVideoElement` - Playing browser video element attached to a `MediaStream`.
/// - `VisionCaptureSource` - Logical source (`Camera` or `Screen`).
/// - `Option<CameraFacing>` - Active camera facing when `source == Camera`.
///
/// # Returns
///
/// - `Result<LiveVisionFrame, String>` - Encoded JPEG frame with RGBA preview pixels or canvas error.
#[cfg(target_arch = "wasm32")]
fn snapshot_video_to_live_vision_frame(
    video: &HtmlVideoElement,
    source: VisionCaptureSource,
    facing: Option<CameraFacing>,
) -> Result<LiveVisionFrame, String> {
    let src_w: u32 = video.video_width();
    let src_h: u32 = video.video_height();
    if src_w == 0 || src_h == 0 {
        return Err(ERR_WEB_MEDIA_DEVICES_UNAVAILABLE.to_string());
    }
    let (dst_w, dst_h): (u32, u32) =
        compute_web_capture_scaled_dims(src_w, src_h, WEB_VISION_MAX_CAPTURE_EDGE_PX);
    let win: Window = window().ok_or_else(|| ERR_WEB_NO_WINDOW.to_string())?;
    let doc: Document = win
        .document()
        .ok_or_else(|| ERR_WEB_NO_DOCUMENT.to_string())?;
    let canvas_el: Element = doc
        .create_element(WEB_TAG_CANVAS)
        .map_err(|err: JsValue| js_error_to_string(&err))?;
    let canvas: HtmlCanvasElement = canvas_el
        .dyn_into::<HtmlCanvasElement>()
        .map_err(|err: Element| format!("canvas cast failed: {err:?}"))?;
    canvas.set_width(dst_w);
    canvas.set_height(dst_h);
    let ctx_obj: Object = canvas
        .get_context(WEB_CANVAS_CTX_2D)
        .map_err(|err: JsValue| js_error_to_string(&err))?
        .ok_or_else(|| ERR_WEB_MEDIA_DEVICES_UNAVAILABLE.to_string())?;
    let ctx: CanvasRenderingContext2d = ctx_obj
        .dyn_into::<CanvasRenderingContext2d>()
        .map_err(|err: Object| format!("2d context cast failed: {err:?}"))?;
    ctx.draw_image_with_html_video_element_and_dw_and_dh(
        video,
        0.0,
        0.0,
        f64::from(dst_w),
        f64::from(dst_h),
    )
    .map_err(|err: JsValue| js_error_to_string(&err))?;
    let preview_rgba: Option<(u32, u32, Vec<u8>)> = ctx
        .get_image_data(0.0, 0.0, f64::from(dst_w), f64::from(dst_h))
        .ok()
        .map(|img: ImageData| (dst_w, dst_h, img.data().0));
    let data_url: String = canvas
        .to_data_url_with_type_and_encoder_options(
            WEB_MIME_IMAGE_JPEG,
            &JsValue::from_f64(WEB_VISION_JPEG_QUALITY),
        )
        .map_err(|err: JsValue| js_error_to_string(&err))?;
    let b64_slice: &str = data_url
        .split_once(WEB_DATA_URI_BASE64_MARKER)
        .map(|(_, payload): (&str, &str)| payload)
        .unwrap_or("");
    let jpeg_bytes: Vec<u8> = decode_base64_standard(b64_slice)?;
    build_live_vision_frame_from_encoded(
        source,
        facing,
        WEB_MIME_IMAGE_JPEG,
        jpeg_bytes,
        preview_rgba,
        current_epoch_secs(),
    )
}

/// Waits for a browser `<video>` element to load stream metadata and start playback so `video_width()` and `video_height()` are non-zero.
///
/// # Arguments
///
/// - `&HtmlVideoElement` - Offscreen `<video>` bound to an active `MediaStream`.
#[cfg(target_arch = "wasm32")]
async fn wait_for_video_ready(video: &HtmlVideoElement) {
    if let Ok(play_promise) = video.play() {
        let _: Result<JsValue, JsValue> = JsFuture::from(play_promise).await;
    }
    if video.video_width() > 0 && video.video_height() > 0 {
        return;
    }
    let video_clone: HtmlVideoElement = video.clone();
    let ready_promise: Promise = Promise::new(&mut |resolve: Function, _reject: Function| {
        let on_meta: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
            let _: Result<JsValue, JsValue> = resolve.call0(&JsValue::NULL);
        })
            as Box<dyn FnMut(JsValue)>);
        let _: Result<(), JsValue> = video_clone.add_event_listener_with_callback(
            WEB_EVENT_LOADEDMETADATA,
            on_meta.as_ref().unchecked_ref(),
        );
        on_meta.forget();
    });
    let _: Result<JsValue, JsValue> = JsFuture::from(ready_promise).await;
}

/// Acquires or snaps a browser camera (`getUserMedia` with `facingMode`) or screen-share (`getDisplayMedia`) live vision frame asynchronously.
///
/// # Arguments
///
/// - `AgentClientState` - Shared reactive client state.
/// - `VisionCaptureSource` - Target live capture source (`Camera` or `Screen`).
/// - `CameraFacing` - Requested camera lens orientation (`Front` -> `"user"`, `Back` -> `"environment"`).
/// - `u64` - Camera facing generation counter preventing stale frames from overwriting a flip.
/// - `bool` - When `true`, re-opens the camera `MediaStream` if facing changed or no stream is open.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_capture_live_vision_frame(
    state: AgentClientState,
    source: VisionCaptureSource,
    facing: CameraFacing,
    capture_gen: u64,
    force_reopen: bool,
) {
    let existing_frame: Option<Result<LiveVisionFrame, String>> = match source {
        VisionCaptureSource::Camera => {
            WEB_CAMERA_HANDLE.with(|slot: &RefCell<Option<WebLiveMediaHandle>>| {
                let Ok(mut borrow): Result<RefMut<'_, Option<WebLiveMediaHandle>>, _> =
                    slot.try_borrow_mut()
                else {
                    return None;
                };
                if let Some(handle) = borrow.as_mut()
                    && !force_reopen
                    && handle.facing == Some(facing)
                {
                    handle.last_frame_ms = current_epoch_ms();
                    return Some(snapshot_video_to_live_vision_frame(
                        &handle.video,
                        VisionCaptureSource::Camera,
                        Some(facing),
                    ));
                }
                None
            })
        }
        VisionCaptureSource::Screen => {
            WEB_SCREEN_HANDLE.with(|slot: &RefCell<Option<WebLiveMediaHandle>>| {
                let Ok(mut borrow): Result<RefMut<'_, Option<WebLiveMediaHandle>>, _> =
                    slot.try_borrow_mut()
                else {
                    return None;
                };
                if let Some(handle) = borrow.as_mut()
                    && !force_reopen
                {
                    handle.last_frame_ms = current_epoch_ms();
                    return Some(snapshot_video_to_live_vision_frame(
                        &handle.video,
                        VisionCaptureSource::Screen,
                        None,
                    ));
                }
                None
            })
        }
    };
    if let Some(res) = existing_frame {
        if let Ok(frame) = res {
            let _: bool = state.apply_web_captured_vision_frame(frame, Some(capture_gen));
        }
        let _: bool = state.get_vision_capture_busy().set_if_changed(false);
        return;
    }
    let _: bool = state.get_vision_capture_busy().set_if_changed(true);
    spawn_local(async move {
        web_stop_live_vision_stream(source);
        let Some(win) = window() else {
            let _: bool = state.get_vision_capture_busy().set_if_changed(false);
            return;
        };
        let Some(doc) = win.document() else {
            let _: bool = state.get_vision_capture_busy().set_if_changed(false);
            return;
        };
        let Ok(media_devices) = win.navigator().media_devices() else {
            let _: bool = state.get_vision_capture_busy().set_if_changed(false);
            let _: bool = state
                .get_status_banner()
                .set_if_changed(ERR_WEB_MEDIA_DEVICES_UNAVAILABLE.to_string());
            return;
        };
        let stream_promise: Result<Promise, String> = match source {
            VisionCaptureSource::Camera => {
                let constraints: MediaStreamConstraints = MediaStreamConstraints::new();
                let video_opts: Object = Object::new();
                let facing_obj: Object = Object::new();
                let facing_mode: &str = match facing {
                    CameraFacing::Front => WEB_FACING_USER,
                    CameraFacing::Back => WEB_FACING_ENVIRONMENT,
                };
                let _: Result<bool, JsValue> = Reflect::set(
                    &facing_obj,
                    &JsValue::from_str(WEB_PROP_IDEAL),
                    &JsValue::from_str(facing_mode),
                );
                let _: Result<bool, JsValue> = Reflect::set(
                    &video_opts,
                    &JsValue::from_str(WEB_PROP_FACING_MODE),
                    &facing_obj,
                );
                constraints.set_video(&video_opts);
                constraints.set_audio(&JsValue::FALSE);
                media_devices
                    .get_user_media_with_constraints(&constraints)
                    .map_err(|err: JsValue| js_error_to_string(&err))
            }
            VisionCaptureSource::Screen => {
                let dm_fn_val: JsValue = Reflect::get(
                    media_devices.as_ref(),
                    &JsValue::from_str(WEB_METHOD_GET_DISPLAY_MEDIA),
                )
                .unwrap_or(JsValue::UNDEFINED);
                if let Ok(dm_fn) = dm_fn_val.dyn_into::<Function>() {
                    let opts: Object = Object::new();
                    let _: Result<bool, JsValue> =
                        Reflect::set(&opts, &JsValue::from_str(WEB_PROP_VIDEO), &JsValue::TRUE);
                    let _: Result<bool, JsValue> =
                        Reflect::set(&opts, &JsValue::from_str(WEB_PROP_AUDIO), &JsValue::FALSE);
                    dm_fn
                        .call1(media_devices.as_ref(), &opts)
                        .map_err(|err: JsValue| js_error_to_string(&err))
                        .and_then(|val: JsValue| {
                            val.dyn_into::<Promise>()
                                .map_err(|err: JsValue| js_error_to_string(&err))
                        })
                } else {
                    Err(ERR_WEB_MEDIA_DEVICES_UNAVAILABLE.to_string())
                }
            }
        };
        let promise: Promise = match stream_promise {
            Ok(p) => p,
            Err(err_msg) => {
                let _: bool = state.get_vision_capture_busy().set_if_changed(false);
                state.push_log(LogLevel::Warn, LOG_SRC_VISION, err_msg.clone());
                let _: bool = state.get_status_banner().set_if_changed(err_msg);
                return;
            }
        };
        let stream_val: JsValue = match JsFuture::from(promise).await {
            Ok(v) => v,
            Err(err) => {
                let err_msg: String = js_error_to_string(&err);
                let _: bool = state.get_vision_capture_busy().set_if_changed(false);
                state.push_log(LogLevel::Warn, LOG_SRC_VISION, err_msg.clone());
                let _: bool = state.get_status_banner().set_if_changed(err_msg);
                return;
            }
        };
        let Ok(stream) = stream_val.dyn_into::<MediaStream>() else {
            let _: bool = state.get_vision_capture_busy().set_if_changed(false);
            return;
        };
        let Ok(video_el) = doc.create_element(WEB_TAG_VIDEO) else {
            stop_browser_media_stream(&stream);
            let _: bool = state.get_vision_capture_busy().set_if_changed(false);
            return;
        };
        let Ok(video) = video_el.dyn_into::<HtmlVideoElement>() else {
            stop_browser_media_stream(&stream);
            let _: bool = state.get_vision_capture_busy().set_if_changed(false);
            return;
        };
        video.set_muted(true);
        let _: Result<bool, JsValue> = Reflect::set(
            video.as_ref(),
            &JsValue::from_str(WEB_PROP_PLAYS_INLINE),
            &JsValue::TRUE,
        );
        let _: Result<bool, JsValue> = Reflect::set(
            video.as_ref(),
            &JsValue::from_str(WEB_PROP_SRC_OBJECT),
            stream.as_ref(),
        );
        wait_for_video_ready(&video).await;
        let facing_opt: Option<CameraFacing> = match source {
            VisionCaptureSource::Camera => Some(facing),
            VisionCaptureSource::Screen => None,
        };
        let frame_res: Result<LiveVisionFrame, String> =
            snapshot_video_to_live_vision_frame(&video, source, facing_opt);
        let handle: WebLiveMediaHandle = WebLiveMediaHandle {
            stream,
            video,
            facing: facing_opt,
            last_frame_ms: current_epoch_ms(),
        };
        match source {
            VisionCaptureSource::Camera => {
                WEB_CAMERA_HANDLE.with(|slot: &RefCell<Option<WebLiveMediaHandle>>| {
                    if let Ok(mut borrow) = slot.try_borrow_mut() {
                        *borrow = Some(handle);
                    }
                });
            }
            VisionCaptureSource::Screen => {
                WEB_SCREEN_HANDLE.with(|slot: &RefCell<Option<WebLiveMediaHandle>>| {
                    if let Ok(mut borrow) = slot.try_borrow_mut() {
                        *borrow = Some(handle);
                    }
                });
            }
        }
        match frame_res {
            Ok(frame) => {
                let _: bool = state.apply_web_captured_vision_frame(frame, Some(capture_gen));
            }
            Err(err_msg) => {
                state.push_log(LogLevel::Warn, LOG_SRC_VISION, err_msg);
            }
        }
        let _: bool = state.get_vision_capture_busy().set_if_changed(false);
    });
}

/// Periodically snaps fresh preview frames from already-open browser camera or screen-share `<video>` streams without re-prompting for permissions.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
///
/// # Returns
///
/// - `bool` - `true` when at least one live vision frame preview was refreshed.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_poll_live_vision_refresh(state: &AgentClientState) -> bool {
    let now_ms: u64 = current_epoch_ms();
    let mut changed: bool = false;
    if state.get_camera_active().get_untracked() {
        let facing: CameraFacing = state.get_camera_facing().get_untracked();
        let snapped: Option<LiveVisionFrame> =
            WEB_CAMERA_HANDLE.with(|slot: &RefCell<Option<WebLiveMediaHandle>>| {
                let Ok(mut borrow): Result<RefMut<'_, Option<WebLiveMediaHandle>>, _> =
                    slot.try_borrow_mut()
                else {
                    return None;
                };
                if let Some(handle) = borrow.as_mut()
                    && handle.facing == Some(facing)
                    && now_ms.saturating_sub(handle.last_frame_ms)
                        >= VISION_PREVIEW_REFRESH_INTERVAL_MS
                {
                    handle.last_frame_ms = now_ms;
                    return snapshot_video_to_live_vision_frame(
                        &handle.video,
                        VisionCaptureSource::Camera,
                        Some(facing),
                    )
                    .ok();
                }
                None
            });
        if let Some(frame) = snapped
            && state.apply_web_captured_vision_frame(frame, None)
        {
            changed = true;
        }
    }
    if state.get_screen_share_active().get_untracked() {
        let snapped: Option<LiveVisionFrame> =
            WEB_SCREEN_HANDLE.with(|slot: &RefCell<Option<WebLiveMediaHandle>>| {
                let Ok(mut borrow): Result<RefMut<'_, Option<WebLiveMediaHandle>>, _> =
                    slot.try_borrow_mut()
                else {
                    return None;
                };
                if let Some(handle) = borrow.as_mut()
                    && now_ms.saturating_sub(handle.last_frame_ms)
                        >= VISION_PREVIEW_REFRESH_INTERVAL_MS
                {
                    handle.last_frame_ms = now_ms;
                    return snapshot_video_to_live_vision_frame(
                        &handle.video,
                        VisionCaptureSource::Screen,
                        None,
                    )
                    .ok();
                }
                None
            });
        if let Some(frame) = snapped
            && state.apply_web_captured_vision_frame(frame, None)
        {
            changed = true;
        }
    }
    changed
}
