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
pub(crate) fn build_web_export_filename(
    thread_id: &str,
    epoch_secs: u64,
    format: ExportFormat,
) -> String {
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
pub(crate) fn web_export_mime_type(format: ExportFormat) -> &'static str {
    match format {
        ExportFormat::Markdown => WEB_EXPORT_MIME_MD,
        ExportFormat::Json => WEB_EXPORT_MIME_JSON,
    }
}

/// Converts raw bytes read from a browser `<input type="file">`, clipboard paste, or drag-and-drop selection into a validated [`LlmMediaAttachment`] using `locale` for validation diagnostics.
///
/// # Arguments
///
/// - `AppLocale` - Active UI locale for validation error messages.
/// - `&str` - Original filename selected by the user.
/// - `&str` - Raw browser MIME type string (empty triggers extension and UTF-8 detection).
/// - `&[u8]` - Raw file payload bytes.
///
/// # Returns
///
/// - `Result<LlmMediaAttachment, String>` - Staged multimodal image, video, audio, PDF, text, or binary attachment or localized validation error.
pub(crate) fn build_web_attachment_from_bytes_localized(
    locale: AppLocale,
    filename: &str,
    mime_type: &str,
    bytes: &[u8],
) -> Result<LlmMediaAttachment, String> {
    if bytes.is_empty() {
        return Err(t(locale, I18N_KEY_WEB_ERR_ATTACH_EMPTY).to_string());
    }
    if bytes.len() > WEB_MAX_ATTACHMENT_BYTES {
        return Err(t(locale, I18N_KEY_WEB_ERR_ATTACH_TOO_LARGE).to_string());
    }
    let clean_name: String = filename.trim().to_string();
    let effective_name: String = if clean_name.is_empty() {
        WEB_EXPORT_FALLBACK_SLUG.to_string()
    } else {
        clean_name
    };
    let (resolved_mime, resolved_kind): (String, AttachmentMediaKind) =
        infer_attachment_mime_and_kind(&effective_name, mime_type);
    if resolved_kind == AttachmentMediaKind::Image {
        let encoded: String = encode_base64_bytes(bytes);
        return Ok(LlmMediaAttachment::new(
            resolved_mime,
            effective_name,
            encoded,
            String::new(),
        ));
    }
    if matches!(
        resolved_kind,
        AttachmentMediaKind::Video | AttachmentMediaKind::Audio | AttachmentMediaKind::Pdf
    ) {
        let encoded: String = encode_base64_bytes(bytes);
        let metadata_summary: String = format_binary_attachment_metadata(
            resolved_kind,
            &effective_name,
            &resolved_mime,
            bytes.len() as u64,
            None,
        );
        return Ok(LlmMediaAttachment::new(
            resolved_mime,
            effective_name,
            encoded,
            metadata_summary,
        ));
    }
    if !bytes.contains(&0u8)
        && let Ok(utf8_text) = from_utf8(bytes)
    {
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
    let binary_mime: String = if resolved_kind == AttachmentMediaKind::Binary {
        resolved_mime
    } else {
        WEB_MIME_OCTET_STREAM.to_string()
    };
    let metadata_summary: String = format_binary_attachment_metadata(
        AttachmentMediaKind::Binary,
        &effective_name,
        &binary_mime,
        bytes.len() as u64,
        None,
    );
    Ok(LlmMediaAttachment::new(
        binary_mime,
        effective_name,
        encoded,
        metadata_summary,
    ))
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
#[cfg(test)]
pub(crate) fn build_web_attachment_from_bytes(
    filename: &str,
    mime_type: &str,
    bytes: &[u8],
) -> Result<LlmMediaAttachment, String> {
    build_web_attachment_from_bytes_localized(AppLocale::En, filename, mime_type, bytes)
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
pub(crate) fn build_web_remote_endpoint_url(base_url: &str, path: &str) -> String {
    let trimmed_base: &str = base_url.trim().trim_end_matches('/');
    let trimmed_path: &str = path.trim().trim_start_matches('/');
    format!("{trimmed_base}/{trimmed_path}")
}

/// Formats a localized connection-test success banner shared by WebAssembly model probes.
///
/// # Arguments
///
/// - `AppLocale` - Active UI locale.
/// - `&str` - Human-readable provider profile name.
/// - `u64` - Measured round-trip latency in milliseconds.
/// - `usize` - Number of discovered model identifiers.
///
/// # Returns
///
/// - `String` - Localized human-readable probe status notice.
#[must_use]
pub(crate) fn format_web_connection_test_summary_localized(
    locale: AppLocale,
    profile_name: &str,
    latency_ms: u64,
    model_count: usize,
) -> String {
    let ms_str: String = latency_ms.to_string();
    let count_str: String = model_count.to_string();
    t_replace(
        locale,
        I18N_KEY_WEB_MSG_CONNECTED_PROVIDER,
        &[
            (I18N_PH_NAME, profile_name),
            (I18N_PH_MS, ms_str.as_str()),
            (I18N_PH_COUNT, count_str.as_str()),
        ],
    )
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
#[cfg(test)]
#[must_use]
pub(crate) fn format_web_connection_test_summary(
    profile_name: &str,
    latency_ms: u64,
    model_count: usize,
) -> String {
    format_web_connection_test_summary_localized(
        AppLocale::En,
        profile_name,
        latency_ms,
        model_count,
    )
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
pub(crate) fn compute_web_capture_scaled_dims(src_w: u32, src_h: u32, max_edge: u32) -> (u32, u32) {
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_local_storage() -> Result<Storage, String> {
    let loc: AppLocale = current_ui_locale();
    let win: Window = window().ok_or_else(|| t(loc, I18N_KEY_WEB_ERR_NO_WINDOW).to_string())?;
    win.local_storage()
        .map_err(|err: JsValue| js_error_to_string(&err))?
        .ok_or_else(|| t(loc, I18N_KEY_WEB_ERR_NO_LOCAL_STORAGE).to_string())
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
pub(crate) fn web_load_cold_start_recovery() -> ColdStartRecoveryBundle {
    let mut bundle: ColdStartRecoveryBundle = web_storage_get(WEB_STORAGE_KEY_COLD_START_RECOVERY)
        .and_then(|raw: String| from_str::<ColdStartRecoveryBundle>(&raw).ok())
        .map(|b: ColdStartRecoveryBundle| b.sanitized())
        .unwrap_or_default();
    if bundle.mark_running_as_interrupted() > 0 {
        let _: Result<(), String> = web_save_cold_start_recovery(&bundle);
    }
    bundle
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_save_cold_start_recovery(bundle: &ColdStartRecoveryBundle) -> Result<(), String> {
    let clean: ColdStartRecoveryBundle = bundle.clone().sanitized();
    let json_text: String = to_string_pretty(&clean)
        .map_err(|err: Error| format!("serialize web cold-start recovery failed: {err}"))?;
    web_storage_set(WEB_STORAGE_KEY_COLD_START_RECOVERY, &json_text)
}

/// Hydrates the unified [`ClientConfigBundle`] and [`SecretVaultStore`] from browser `localStorage`.
///
/// # Returns
///
/// - `(ClientConfigBundle, SecretVaultStore)` - Restored config bundle and local secrets vault, or clean defaults.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_save_client_config_bundle(
    bundle: &ClientConfigBundle,
) -> Result<(ClientConfigBundle, SecretVaultStore), String> {
    let existing_vault: SecretVaultStore = web_load_secret_vault();
    let mut clean: ClientConfigBundle = bundle.sanitized();
    let mut next_vault: SecretVaultStore = existing_vault;
    let _: bool = AgentConfigStore::redact_bundle_secrets(&mut clean, &mut next_vault);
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_save_threads_bundle(bundle: &PersistedThreadsBundle) -> Result<(), String> {
    let json_text: String = serialize_threads_bundle_json(bundle)?;
    web_storage_set(WEB_STORAGE_KEY_THREADS, &json_text)
}

/// Loads persisted paired PC profiles from browser `localStorage`.
///
/// # Returns
///
/// - `PairedPcStore` - Restored paired PC store or clean default.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_trigger_blob_download(
    filename: &str,
    mime: &str,
    content: &str,
) -> Result<(), String> {
    let loc: AppLocale = current_ui_locale();
    let win: Window = window().ok_or_else(|| t(loc, I18N_KEY_WEB_ERR_NO_WINDOW).to_string())?;
    let doc: Document = win
        .document()
        .ok_or_else(|| t(loc, I18N_KEY_WEB_ERR_NO_DOCUMENT).to_string())?;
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

/// Copies `text` using a temporary offscreen `<textarea>` and `document.execCommand("copy")` for HTTP LAN contexts and older browsers lacking `navigator.clipboard`.
///
/// # Arguments
///
/// - `&Window` - Browser window owning the active DOM document.
/// - `&str` - Sanitized UTF-8 text payload to copy.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_copy_text_exec_command_fallback(win: &Window, text: &str) {
    let Some(doc) = win.document() else {
        return;
    };
    let Ok(el) = doc.create_element(WEB_TAG_TEXTAREA) else {
        return;
    };
    let _: Result<(), JsValue> = el.set_attribute(WEB_ATTR_READONLY, "");
    let _: Result<(), JsValue> = el.set_attribute(WEB_ATTR_STYLE, WEB_STYLE_OFFSCREEN_COPY);
    let _: Result<bool, JsValue> = Reflect::set(
        el.as_ref(),
        &JsValue::from_str(WEB_PROP_VALUE_CHUNK),
        &JsValue::from_str(text),
    );
    let Some(body) = doc.body() else {
        return;
    };
    if body.append_child(&el).is_err() {
        return;
    }
    if let Ok(select_val) = Reflect::get(el.as_ref(), &JsValue::from_str(WEB_METHOD_SELECT))
        && let Ok(select_fn) = select_val.dyn_into::<Function>()
    {
        let _: Result<JsValue, JsValue> = select_fn.call0(el.as_ref());
    }
    if let Ok(exec_val) = Reflect::get(doc.as_ref(), &JsValue::from_str(WEB_METHOD_EXEC_COMMAND))
        && let Ok(exec_fn) = exec_val.dyn_into::<Function>()
    {
        let _: Result<JsValue, JsValue> =
            exec_fn.call1(doc.as_ref(), &JsValue::from_str(WEB_CMD_COPY));
    }
    let _: Result<Node, JsValue> = body.remove_child(&el);
}

/// Writes `text` asynchronously to the browser clipboard via `navigator.clipboard.writeText(...)`, falling back to `document.execCommand("copy")` in non-secure contexts or older browsers.
///
/// # Arguments
///
/// - `&str` - Sanitized UTF-8 text payload to copy.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_copy_text_to_clipboard(text: &str) {
    let Some(win) = window() else {
        return;
    };
    let nav: Navigator = win.navigator();
    let clip_val: JsValue =
        Reflect::get(nav.as_ref(), &JsValue::from_str(WEB_PROP_CLIPBOARD)).unwrap_or(JsValue::NULL);
    if !clip_val.is_null()
        && !clip_val.is_undefined()
        && let Ok(write_val) = Reflect::get(&clip_val, &JsValue::from_str(WEB_METHOD_WRITE_TEXT))
        && let Ok(write_fn) = write_val.dyn_into::<Function>()
        && let Ok(ret_val) = write_fn.call1(&clip_val, &JsValue::from_str(text))
        && let Ok(promise) = ret_val.dyn_into::<Promise>()
    {
        let fallback_text: String = text.to_string();
        spawn_local(async move {
            if JsFuture::from(promise).await.is_err()
                && let Some(active_win) = window()
            {
                web_copy_text_exec_command_fallback(&active_win, &fallback_text);
            }
        });
        return;
    }
    web_copy_text_exec_command_fallback(&win, text);
}

/// Opens a hidden browser `<input type="file">` picker, reads the chosen file via `FileReader`, and stages it onto `pending_attachments`.
///
/// # Arguments
///
/// - `AgentClientState` - Shared reactive client state receiving the staged attachment.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
                            let loc: AppLocale = st_done.active_locale_untracked();
                            match build_web_attachment_from_bytes_localized(
                                loc, &file_name, &file_mime, &bytes,
                            ) {
                                Ok(att) => {
                                    let label: String = att.get_filename().clone();
                                    let mut staged: Vec<LlmMediaAttachment> =
                                        st_done.get_pending_attachments().get_untracked();
                                    staged.push(att);
                                    let _: bool = st_done.get_pending_attachments().set(staged);
                                    st_done.close_overlay(OverlayLayer::AttachModal);
                                    let notice: String = t_replace(
                                        loc,
                                        I18N_KEY_WEB_MSG_ATTACHED_FILE,
                                        &[(I18N_PH_LABEL, label.as_str())],
                                    );
                                    let _: bool =
                                        st_done.get_status_banner().set_if_changed(notice);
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
async fn web_fetch_response(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    abort_ctrl: Option<&AbortController>,
) -> Result<Response, String> {
    let win: Window =
        window().ok_or_else(|| t(current_ui_locale(), I18N_KEY_WEB_ERR_NO_WINDOW).to_string())?;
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
    let req: Request = Request::new_with_str_and_init(url, &init).map_err(|err: JsValue| {
        ProviderStepResponse::format_web_fetch_error(url, &js_error_to_string(&err))
    })?;
    let resp_val: JsValue =
        JsFuture::from(win.fetch_with_request(&req))
            .await
            .map_err(|err: JsValue| {
                ProviderStepResponse::format_web_fetch_error(url, &js_error_to_string(&err))
            })?;
    resp_val.dyn_into::<Response>().map_err(|err: JsValue| {
        ProviderStepResponse::format_web_fetch_error(url, &js_error_to_string(&err))
    })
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
                        HttpRetryPolicy::parse_retry_after_secs(
                            &val,
                            policy.get_retry_after_cap_secs(),
                        )
                    });
                let err_body: String = web_response_text(&resp).await.unwrap_or_default();
                let err_msg: String = HttpRetryPolicy::format_status_error(url, status, &err_body);
                if attempt >= policy.get_max_retries()
                    || HttpRetryPolicy::classify_failure(Some(status), &err_msg)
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
                    || HttpRetryPolicy::classify_failure(None, &err_msg)
                        == HttpRetryDisposition::NonRetryable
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_fetch_models_async(state: AgentClientState, profile: ModelProviderProfile) {
    let init_loc: AppLocale = state.active_locale_untracked();
    state.update_model_status_notice(
        t(init_loc, I18N_KEY_STATE_MSG_MODEL_FETCHING).to_string(),
        false,
    );
    spawn_local(async move {
        let url: String = match ProviderStepResponse::build_provider_models_url(&profile) {
            Ok(u) => u,
            Err(err_msg) => {
                state.update_model_status_notice(err_msg, true);
                return;
            }
        };
        let key: String = ProviderStepResponse::resolve_profile_api_key(&profile);
        let headers: Vec<(String, String)> =
            ProviderStepResponse::build_provider_request_headers(&profile, &key, false);
        let resp: Response =
            match web_fetch_response_with_retry(WEB_HTTP_GET, &url, &headers, None, None, None)
                .await
            {
                Ok(r) => r,
                Err(err_msg) => {
                    state.update_model_status_notice(err_msg, true);
                    return;
                }
            };
        let body_text: String = web_response_text(&resp).await.unwrap_or_default();
        match ProviderStepResponse::parse_provider_models_response(&url, &body_text) {
            Ok(models) => {
                let count: usize = models.len();
                let _: bool = state.get_model_discovered_list().set(models);
                let count_str: String = count.to_string();
                let base_url_str: String = profile.normalized_base_url();
                let msg: String = t_replace(
                    state.active_locale_untracked(),
                    I18N_KEY_WEB_MSG_FETCHED_MODELS,
                    &[
                        (I18N_PH_COUNT, count_str.as_str()),
                        (I18N_PH_NAME, base_url_str.as_str()),
                    ],
                );
                state.update_model_status_notice(msg, false);
            }
            Err(err_msg) => {
                state.update_model_status_notice(err_msg, true);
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_test_connection_async(state: AgentClientState, profile: ModelProviderProfile) {
    let init_loc: AppLocale = state.active_locale_untracked();
    state.update_model_status_notice(
        t(init_loc, I18N_KEY_STATE_MSG_MODEL_TESTING).to_string(),
        false,
    );
    spawn_local(async move {
        let started_ms: u64 = current_epoch_ms();
        let url: String = match ProviderStepResponse::build_provider_models_url(&profile) {
            Ok(u) => u,
            Err(err_msg) => {
                state.update_model_status_notice(err_msg, true);
                return;
            }
        };
        let key: String = ProviderStepResponse::resolve_profile_api_key(&profile);
        let headers: Vec<(String, String)> =
            ProviderStepResponse::build_provider_request_headers(&profile, &key, false);
        let resp: Response =
            match web_fetch_response_with_retry(WEB_HTTP_GET, &url, &headers, None, None, None)
                .await
            {
                Ok(r) => r,
                Err(err_msg) => {
                    state.update_model_status_notice(err_msg, true);
                    return;
                }
            };
        let body_text: String = web_response_text(&resp).await.unwrap_or_default();
        let latency_ms: u64 = current_epoch_ms().saturating_sub(started_ms);
        match ProviderStepResponse::parse_provider_models_response(&url, &body_text) {
            Ok(models) => {
                let count: usize = models.len();
                let _: bool = state.get_model_discovered_list().set(models);
                let summary: String = format_web_connection_test_summary_localized(
                    state.active_locale_untracked(),
                    profile.get_name(),
                    latency_ms,
                    count,
                );
                state.update_model_status_notice(summary, false);
            }
            Err(err_msg) => {
                state.update_model_status_notice(err_msg, true);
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
/// - `WebStreamControl<'_>` - Tuple of `(cancel_flag, abort_ctrl, epoch_meta)`.
/// - `&mut ChunkFn` - Live delta callback invoked with `(is_reasoning, text)`.
///
/// # Returns
///
/// - `Result<ProviderStepResponse, String>` - Completed step response or diagnostic error.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
async fn web_call_provider_step_streaming<ChunkFn>(
    profile: &ModelProviderProfile,
    resolved_key: &str,
    messages: &[LlmChatMessage],
    tools: &[Value],
    stream_ctrl: WebStreamControl<'_>,
    on_chunk: &mut ChunkFn,
) -> Result<ProviderStepResponse, String>
where
    ChunkFn: FnMut(bool, &str),
{
    let (cancel_flag, abort_ctrl, epoch_meta): (
        &Rc<Cell<bool>>,
        &AbortController,
        Option<PromptEpochCacheKeyMeta>,
    ) = stream_ctrl;
    if cancel_flag.get() {
        return Err(t(current_ui_locale(), I18N_KEY_WEB_ERR_STREAM_ABORTED).to_string());
    }
    let (url, mut payload): (String, Value) =
        ProviderStepResponse::build_provider_request_payload_with_epoch(
            profile, messages, tools, true, epoch_meta,
        );
    ProviderStepResponse::apply_cached_provider_param_compat(profile, &mut payload);
    let headers: Vec<(String, String)> =
        ProviderStepResponse::build_provider_request_headers(profile, resolved_key, true);
    let mut compat_attempt: usize = 0;
    let resp: Response = loop {
        let body_str: String = to_string(&payload)
            .map_err(|err: Error| format!("encode LLM payload failed: {err}"))?;
        match web_fetch_response_with_retry(
            WEB_HTTP_POST,
            &url,
            &headers,
            Some(&body_str),
            Some(abort_ctrl),
            Some(cancel_flag),
        )
        .await
        {
            Ok(ok_resp) => break ok_resp,
            Err(err_msg)
                if compat_attempt < LLM_COMPAT_MAX_MUTATIONS
                    && !cancel_flag.get()
                    && ProviderStepResponse::try_mutate_payload_for_param_error(
                        profile,
                        &mut payload,
                        &err_msg,
                    ) =>
            {
                compat_attempt = compat_attempt.saturating_add(1);
            }
            Err(err_msg) => return Err(err_msg),
        }
    };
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
            let next_val: JsValue =
                JsFuture::from(reader.read())
                    .await
                    .map_err(|err: JsValue| {
                        ProviderStepResponse::format_web_fetch_error(
                            &url,
                            &js_error_to_string(&err),
                        )
                    })?;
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
        return Ok(ProviderStepResponse::parse_sse_chunk_for_protocol(
            profile.get_wire_api(),
            &text_body,
            on_chunk,
        ));
    }
    let parsed: Value = from_str::<Value>(&text_body)
        .map_err(|err: Error| format!("invalid JSON response from `{url}`: {err}"))?;
    let step_resp: ProviderStepResponse =
        ProviderStepResponse::parse_provider_response_detailed(profile.get_wire_api(), &parsed);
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
        let resolved_key: String = ProviderStepResponse::resolve_profile_api_key(&profile);
        let perm_mode: PermissionMode = state.get_permission_policy().get_untracked().get_mode();
        let role: AgentCoordinationRole =
            AgentCoordinationRole::from_role_and_permission(DEFAULT_MAIN_AGENT_ROLE, perm_mode);
        let ctx_win: u64 = state.active_context_window_tokens().max(1);
        let active_plugin_tools: Vec<PluginToolSpec> = state.active_plugin_tools_snapshot();
        let (mut active_snapshot, mut snapshot_committed): (FrozenPromptSnapshot, bool) =
            match state.thread_prompt_snapshot(&thread_id) {
                Some(snap) if !snap.get_is_pending_freeze() => (snap, true),
                other => {
                    let target_epoch: u64 = other.map_or(1, |snap: FrozenPromptSnapshot| {
                        snap.get_prompt_epoch().max(1)
                    });
                    let candidate: FrozenPromptSnapshot =
                        ProviderStepResponse::build_frozen_prompt_snapshot(
                            state.get_engine(),
                            &active_plugin_tools,
                            custom_persona.as_deref(),
                            role,
                            (ctx_win, target_epoch, true, started_ms),
                        );
                    (candidate, false)
                }
            };
        let tools: Vec<Value> = active_snapshot.get_frozen_tool_schemas().clone();
        let mut convo: Vec<LlmChatMessage> =
            ProviderStepResponse::compose_system_context_from_snapshot(&active_snapshot);
        convo.extend(llm_history);
        let mut total_prompt_tokens: u32 = 0;
        let mut total_completion_tokens: u32 = 0;
        let mut last_step_prompt_tokens: u32 = 0;
        let mut last_step_completion_tokens: u32 = 0;
        let mut total_cache_read_tokens: u64 = 0;
        let mut total_cache_creation_tokens: u64 = 0;
        let mut model_request_count: u64 = 0;
        let mut tool_calls_executed: usize = 0;
        let mut dynamic_blocks: Vec<DynamicUiBlock> = Vec::new();
        let mut call_records: Vec<AgentCallRecord> = Vec::new();
        let mut accumulated_reasoning: String = String::new();
        let mut final_markdown: String = String::new();
        let mut step_error: Option<String> = None;
        let web_max_steps: usize = state
            .get_user_preferences()
            .get_untracked()
            .sanitized()
            .get_max_tool_calls()
            .clamp(MIN_MAX_TOOL_CALLS, MAX_MAX_TOOL_CALLS);
        for step_idx in 0..web_max_steps {
            if cancel_flag.get() {
                return;
            }
            let st_chunk: AgentClientState = state.clone();
            let tid_chunk: String = thread_id.clone();
            let epoch_meta: Option<PromptEpochCacheKeyMeta> = Some((
                active_snapshot.get_prompt_epoch(),
                active_snapshot.get_prefix_fingerprint(),
            ));
            let step_res: Result<ProviderStepResponse, String> = web_call_provider_step_streaming(
                &profile,
                &resolved_key,
                &convo,
                &tools,
                (&cancel_flag, &abort_ctrl, epoch_meta),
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
                Ok(ok_step) => {
                    if !snapshot_committed {
                        let _: &mut FrozenPromptSnapshot =
                            active_snapshot.set_is_pending_freeze(false);
                        snapshot_committed = true;
                        state.apply_web_stream_event(
                            &thread_id,
                            generation,
                            LlmStreamEvent::PromptEpochRefreshed(Box::new(active_snapshot.clone())),
                        );
                    }
                    ok_step
                }
                Err(err_msg) => {
                    step_error = Some(err_msg);
                    break;
                }
            };
            model_request_count = model_request_count.saturating_add(1);
            total_prompt_tokens = total_prompt_tokens.saturating_add(step.get_prompt_tokens());
            total_completion_tokens =
                total_completion_tokens.saturating_add(step.get_completion_tokens());
            if step.get_prompt_tokens() > 0 {
                last_step_prompt_tokens = step.get_prompt_tokens();
                last_step_completion_tokens = step.get_completion_tokens();
            }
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
                    ProviderStepResponse::repair_tool_call_arguments(
                        call.get_name(),
                        call.get_arguments_json(),
                    );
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
                    match ProviderStepResponse::execute_render_euv_ui_tool(&parsed_args) {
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
                            ProviderStepResponse::format_tool_error_json(
                                WEB_ERR_CODE_TOOL_UNSUPPORTED,
                                &err_msg,
                            ),
                            false,
                        ),
                    }
                } else if call.get_name() == TOOL_GET_DYNAMIC_UI_STATE {
                    (
                        ProviderStepResponse::execute_get_dynamic_ui_state_tool(
                            state.get_engine(),
                            &parsed_args,
                        ),
                        true,
                    )
                } else if call.get_name() == TOOL_GET_DYNAMIC_UI_EVENTS {
                    (
                        ProviderStepResponse::execute_get_dynamic_ui_events_tool(
                            state.get_engine(),
                            &parsed_args,
                        ),
                        true,
                    )
                } else if call.get_name() == TOOL_RUN_DYNAMIC_LOGIC {
                    let out: String = ProviderStepResponse::execute_run_dynamic_logic_tool(
                        state.get_engine(),
                        &parsed_args,
                    );
                    let ok: bool = !out.contains("\"ok\":false");
                    (out, ok)
                } else if ClientControlAction::is_client_control_tool(call.get_name()) {
                    match ClientControlAction::from_tool_call(call.get_name(), &norm_args) {
                        Ok(action) => {
                            match state.execute_client_control_action_for_thread(&thread_id, action)
                            {
                                Ok(val) => (val.to_string(), true),
                                Err(err_msg) => (
                                    ProviderStepResponse::format_tool_error_json(
                                        WEB_ERR_CODE_TOOL_UNSUPPORTED,
                                        &err_msg,
                                    ),
                                    false,
                                ),
                            }
                        }
                        Err(err_msg) => (
                            ProviderStepResponse::format_tool_error_json(
                                WEB_ERR_CODE_TOOL_UNSUPPORTED,
                                &err_msg,
                            ),
                            false,
                        ),
                    }
                } else {
                    let tool_err_msg: &str = t(
                        state.active_locale_untracked(),
                        I18N_KEY_WEB_ERR_TOOL_UNSUPPORTED,
                    );
                    (
                        ProviderStepResponse::format_tool_error_json(
                            WEB_ERR_CODE_TOOL_UNSUPPORTED,
                            tool_err_msg,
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
            if step_idx + 1 == web_max_steps {
                final_markdown = step.get_text().clone();
            }
        }
        if cancel_flag.get() {
            return;
        }
        let elapsed_ms: u64 = current_epoch_ms().saturating_sub(started_ms);
        if step_error.is_none() && total_prompt_tokens == 0 && total_completion_tokens == 0 {
            let prompt_chars: usize = convo
                .iter()
                .map(|m: &LlmChatMessage| m.get_content().chars().count())
                .sum();
            let comp_chars: usize = final_markdown
                .chars()
                .count()
                .saturating_add(accumulated_reasoning.chars().count());
            let est_prompt: u32 = ((prompt_chars.saturating_add(3)) / 4).max(1) as u32;
            let est_comp: u32 = ((comp_chars.saturating_add(3)) / 4).max(1) as u32;
            total_prompt_tokens = est_prompt;
            total_completion_tokens = est_comp;
            last_step_prompt_tokens = est_prompt;
            last_step_completion_tokens = est_comp;
        }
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
                    .set_cache_creation_tokens(total_cache_creation_tokens)
                    .set_total_prompt_tokens(u64::from(total_prompt_tokens));
                let _: &mut LlmAgentTurnResult = res
                    .set_last_step_prompt_tokens(last_step_prompt_tokens)
                    .set_last_step_completion_tokens(last_step_completion_tokens)
                    .set_cache_read_tokens(total_cache_read_tokens)
                    .set_cache_creation_tokens(total_cache_creation_tokens)
                    .set_model_request_count(
                        u32::try_from(model_request_count.max(1)).unwrap_or(u32::MAX),
                    )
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_pair_pc_from_uri_async(state: AgentClientState, payload: PeerPairingPayload) {
    let init_loc: AppLocale = state.active_locale_untracked();
    let _: bool = state
        .get_status_banner()
        .set_if_changed(t(init_loc, I18N_KEY_STATE_MSG_PAIRING_IN_PROGRESS).to_string());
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
                let notice: String = t_replace(
                    state.active_locale_untracked(),
                    I18N_KEY_WEB_ERR_PAIRING_FAILED,
                    &[(I18N_PH_ERR, err_msg.as_str())],
                );
                let _: bool = state.get_status_banner().set_if_changed(notice.clone());
                state.push_log(LogLevel::Error, LOG_SRC_PEER, notice);
                return;
            }
        };
        let body_text: String = web_response_text(&resp).await.unwrap_or_default();
        match from_str::<RemotePairClaimResponse>(&body_text) {
            Ok(claim) => {
                let profile: PairedPcProfile = build_paired_pc_profile_from_claim(&payload, &claim);
                let saved: PairedPcProfile = state.apply_paired_pc_profile_from_web(profile);
                state.seed_remote_models_from_claim(saved.get_id().as_str(), &claim);
            }
            Err(err) => {
                let err_detail: String = format!("{url}: {err}");
                let notice: String = t_replace(
                    state.active_locale_untracked(),
                    I18N_KEY_WEB_ERR_PAIRING_FAILED,
                    &[(I18N_PH_ERR, err_detail.as_str())],
                );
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
                    let notice: String = t_replace(
                        state.active_locale_untracked(),
                        I18N_KEY_WEB_ERR_CONFIG_SYNC_FAILED,
                        &[(I18N_PH_ERR, err_msg.as_str())],
                    );
                    let _: bool = state.get_status_banner().set_if_changed(notice.clone());
                    state.push_log(LogLevel::Error, LOG_SRC_PEER, notice);
                    return;
                }
            };
        let status: u16 = resp.status();
        let body_text: String = web_response_text(&resp).await.unwrap_or_default();
        if !(200..300).contains(&status) {
            let snippet: String = body_text.chars().take(240).collect();
            let err_detail: String = format!("HTTP {status} ({url}): {snippet}");
            let notice: String = t_replace(
                state.active_locale_untracked(),
                I18N_KEY_WEB_ERR_CONFIG_SYNC_FAILED,
                &[(I18N_PH_ERR, err_detail.as_str())],
            );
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
                let err_detail: String = format!("{url}: {err}");
                let notice: String = t_replace(
                    state.active_locale_untracked(),
                    I18N_KEY_WEB_ERR_CONFIG_SYNC_FAILED,
                    &[(I18N_PH_ERR, err_detail.as_str())],
                );
                let _: bool = state.get_status_banner().set_if_changed(notice.clone());
                state.push_log(LogLevel::Error, LOG_SRC_PEER, notice);
            }
        }
    });
}

/// Resolves a pending remote PC tool or write approval asynchronously over browser `fetch()` via `POST /api/v1/approvals/resolve` and commits the decoded [`AgentRpcResponse`] back onto [`AgentClientState`].
///
/// # Arguments
///
/// - `AgentClientState` - Shared reactive client state.
/// - `String` - Owning conversation thread identifier.
/// - `PairedPcProfile` - Target paired remote PC profile.
/// - `RemoteApprovalResolveRequest` - Serialized approval decision payload.
/// - `Option<LlmPendingApproval>` - Matching suspended LLM approval metadata when present.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_resolve_remote_approval_async(
    state: AgentClientState,
    owner_thread_id: String,
    peer: PairedPcProfile,
    req: RemoteApprovalResolveRequest,
    pending_llm_match: Option<LlmPendingApproval>,
) {
    spawn_local(async move {
        let approval_id: String = req.get_approval_id().clone();
        let approve: bool = req.get_approve();
        let switch_to_yolo: bool = req.get_switch_to_yolo();
        let url: String = build_web_remote_endpoint_url(
            peer.get_endpoint_url(),
            PAIR_APPROVALS_RESOLVE_HTTP_PATH,
        );
        let body_str: String = match to_string(&req) {
            Ok(encoded) => encoded,
            Err(err) => {
                let err_resp: AgentRpcResponse = AgentRpcResponse::Error {
                    code: RPC_ERR_EXECUTION_FAILED.to_string(),
                    message: format!("encode remote approval request failed: {err}"),
                };
                state.finalize_resolved_approval_from_web(
                    (&owner_thread_id, &approval_id),
                    (approve, switch_to_yolo, true),
                    pending_llm_match,
                    err_resp,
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
                HEADER_BRIDGE_AUTHORIZATION.to_string(),
                format!("{BRIDGE_BEARER_PREFIX}{}", peer.get_token()),
            ),
        ];
        let resp: AgentRpcResponse = match web_fetch_response_with_retry(
            WEB_HTTP_POST,
            &url,
            &headers,
            Some(&body_str),
            None,
            None,
        )
        .await
        {
            Ok(http_resp) => {
                let status: u16 = http_resp.status();
                let body_text: String = web_response_text(&http_resp).await.unwrap_or_default();
                if !(200..300).contains(&status) {
                    let snippet: String = body_text.chars().take(240).collect();
                    AgentRpcResponse::Error {
                        code: RPC_ERR_EXECUTION_FAILED.to_string(),
                        message: format!("HTTP {status} ({url}): {snippet}"),
                    }
                } else {
                    match from_str::<AgentRpcResponse>(&body_text) {
                        Ok(decoded) => decoded,
                        Err(err) => AgentRpcResponse::Error {
                            code: RPC_ERR_EXECUTION_FAILED.to_string(),
                            message: format!("{url}: {err}"),
                        },
                    }
                }
            }
            Err(message) => AgentRpcResponse::Error {
                code: RPC_ERR_EXECUTION_FAILED.to_string(),
                message,
            },
        };
        state.finalize_resolved_approval_from_web(
            (&owner_thread_id, &approval_id),
            (approve, switch_to_yolo, true),
            pending_llm_match,
            resp,
        );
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
                let code_str: String = status.to_string();
                let err_text: String = t_replace(
                    state.active_locale_untracked(),
                    I18N_KEY_WEB_ERR_REMOTE_HTTP,
                    &[
                        (I18N_PH_CODE, code_str.as_str()),
                        (I18N_PH_DETAIL, snippet.as_str()),
                    ],
                );
                state.complete_web_llm_turn(&thread_id, generation, Err(err_text));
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
                                Err(ProviderStepResponse::format_web_fetch_error(
                                    &url,
                                    &js_error_to_string(&err),
                                )),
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
                    while let Some(rel_nl) =
                        pending_bytes[start..].iter().position(|&b: &u8| b == b'\n')
                    {
                        let end: usize = start + rel_nl + 1;
                        let line_str: Cow<'_, str> =
                            String::from_utf8_lossy(&pending_bytes[start..end]);
                        start = end;
                        match PeerBridgeClient::consume_remote_sse_line(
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
                    if start > 0 {
                        let remaining: usize = pending_bytes.len().saturating_sub(start);
                        pending_bytes.copy_within(start.., 0);
                        pending_bytes.truncate(remaining);
                    }
                    if terminal_outcome.is_some() {
                        break;
                    }
                }
            }
        }
        if terminal_outcome.is_none() && !pending_bytes.is_empty() {
            let tail_str: Cow<'_, str> = String::from_utf8_lossy(&pending_bytes);
            if let Ok(Some(done_outcome)) = PeerBridgeClient::consume_remote_sse_line(
                tail_str.as_ref(),
                &mut |ev: LlmStreamEvent| {
                    state.apply_web_stream_event(&thread_id, generation, ev);
                },
            ) {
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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

/// Fetches the sanitized remote model catalog (`GET /api/v1/models`) from a paired PC over browser `fetch()` with conditional `304 Not Modified` support.
///
/// # Arguments
///
/// - `AgentClientState` - Shared reactive client state updated on completion.
/// - `PairedPcProfile` - Target paired PC profile.
/// - `Option<u64>` - Optional cached catalog version sent via `since_version` and `If-None-Match`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_fetch_remote_models(
    state: AgentClientState,
    peer: PairedPcProfile,
    since_version: Option<u64>,
) {
    spawn_local(async move {
        let base_url: String =
            build_web_remote_endpoint_url(peer.get_endpoint_url(), PAIR_MODELS_HTTP_PATH);
        let url: String = match since_version {
            Some(ver) if ver > 0 => {
                format!("{base_url}?{PAIR_MODELS_SINCE_VERSION_QUERY_KEY}={ver}")
            }
            _ => base_url,
        };
        let mut headers: Vec<(String, String)> = vec![(
            HEADER_BRIDGE_AUTHORIZATION.to_string(),
            format!("{BRIDGE_BEARER_PREFIX}{}", peer.get_token()),
        )];
        if let Some(ver) = since_version
            && ver > 0
        {
            headers.push((WEB_HEADER_IF_NONE_MATCH.to_string(), format!("\"{ver}\"")));
        }
        let resp: Response =
            match web_fetch_response(WEB_HTTP_GET, &url, &headers, None, None).await {
                Ok(r) => r,
                Err(err_msg) => {
                    state.apply_remote_models_fetch_outcome(peer.get_id().as_str(), Err(err_msg));
                    return;
                }
            };
        let status: u16 = resp.status();
        if status == WEB_HTTP_STATUS_NOT_MODIFIED {
            state.apply_remote_models_fetch_outcome(peer.get_id().as_str(), Ok(None));
            return;
        }
        let body_text: String = web_response_text(&resp).await.unwrap_or_default();
        if !(200..300).contains(&status) {
            let snippet: String = body_text.chars().take(240).collect();
            let err_msg: String = format!("HTTP {status} ({url}): {snippet}");
            state.apply_remote_models_fetch_outcome(peer.get_id().as_str(), Err(err_msg));
            return;
        }
        match from_str::<RemoteModelCatalogResponse>(&body_text) {
            Ok(catalog) => {
                state.apply_remote_models_fetch_outcome(peer.get_id().as_str(), Ok(Some(catalog)));
            }
            Err(err) => {
                state.apply_remote_models_fetch_outcome(
                    peer.get_id().as_str(),
                    Err(format!("{url}: {err}")),
                );
            }
        }
    });
}

/// Dispatches an asynchronous `POST /api/v1/ephemeral-models/revoke` request from WebAssembly to wipe an ephemeral forwarded model lease from remote host RAM.
///
/// # Arguments
///
/// - `PairedPcProfile` - Target paired PC profile holding the active lease.
/// - `String` - Unique ephemeral lease identifier to revoke immediately.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_dispatch_ephemeral_revoke(peer: PairedPcProfile, lease_id: String) {
    spawn_local(async move {
        let url: String =
            build_web_remote_endpoint_url(peer.get_endpoint_url(), PAIR_EPHEMERAL_REVOKE_HTTP_PATH);
        let Ok(body_str) = to_string(&RemoteEphemeralRevokeRequest::new(lease_id)) else {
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_stop_live_vision_stream(source: VisionCaptureSource) {
    match source {
        VisionCaptureSource::Camera => {
            WEB_CAMERA_STOP_PENDING.with(|flag: &Cell<bool>| flag.set(true));
            WEB_CAMERA_HANDLE.with(|slot: &RefCell<Option<WebLiveMediaHandle>>| {
                if let Ok(mut guard) = slot.try_borrow_mut() {
                    if let Some(handle) = guard.take() {
                        stop_browser_media_stream(&handle.stream);
                        handle.video.remove();
                    }
                    WEB_CAMERA_STOP_PENDING.with(|flag: &Cell<bool>| flag.set(false));
                }
            });
        }
        VisionCaptureSource::Screen => {
            WEB_SCREEN_STOP_PENDING.with(|flag: &Cell<bool>| flag.set(true));
            WEB_SCREEN_HANDLE.with(|slot: &RefCell<Option<WebLiveMediaHandle>>| {
                if let Ok(mut guard) = slot.try_borrow_mut() {
                    if let Some(handle) = guard.take() {
                        stop_browser_media_stream(&handle.stream);
                        handle.video.remove();
                    }
                    WEB_SCREEN_STOP_PENDING.with(|flag: &Cell<bool>| flag.set(false));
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn snapshot_video_to_live_vision_frame(
    video: &HtmlVideoElement,
    source: VisionCaptureSource,
    facing: Option<CameraFacing>,
) -> Result<LiveVisionFrame, String> {
    let loc: AppLocale = current_ui_locale();
    let src_w: u32 = video.video_width();
    let src_h: u32 = video.video_height();
    if src_w == 0 || src_h == 0 {
        return Err(t(loc, I18N_KEY_WEB_ERR_MEDIA_DEVICES).to_string());
    }
    let (dst_w, dst_h): (u32, u32) =
        compute_web_capture_scaled_dims(src_w, src_h, WEB_VISION_MAX_CAPTURE_EDGE_PX);
    let win: Window = window().ok_or_else(|| t(loc, I18N_KEY_WEB_ERR_NO_WINDOW).to_string())?;
    let doc: Document = win
        .document()
        .ok_or_else(|| t(loc, I18N_KEY_WEB_ERR_NO_DOCUMENT).to_string())?;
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
        .ok_or_else(|| t(loc, I18N_KEY_WEB_ERR_MEDIA_DEVICES).to_string())?;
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
    let jpeg_bytes: Vec<u8> = LiveVisionFrame::decode_base64_standard(b64_slice)?;
    LiveVisionFrame::build_from_encoded(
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
        match source {
            VisionCaptureSource::Camera => {
                WEB_CAMERA_STOP_PENDING.with(|flag: &Cell<bool>| flag.set(false));
            }
            VisionCaptureSource::Screen => {
                WEB_SCREEN_STOP_PENDING.with(|flag: &Cell<bool>| flag.set(false));
            }
        }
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
            let _: bool = state.get_status_banner().set_if_changed(
                t(
                    state.active_locale_untracked(),
                    I18N_KEY_WEB_ERR_MEDIA_DEVICES,
                )
                .to_string(),
            );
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
                    Err(t(
                        state.active_locale_untracked(),
                        I18N_KEY_WEB_ERR_MEDIA_DEVICES,
                    )
                    .to_string())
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
        let stopped_while_opening: bool = match source {
            VisionCaptureSource::Camera => WEB_CAMERA_STOP_PENDING.with(Cell::get),
            VisionCaptureSource::Screen => WEB_SCREEN_STOP_PENDING.with(Cell::get),
        };
        if stopped_while_opening {
            stop_browser_media_stream(&handle.stream);
            handle.video.remove();
            let _: bool = state.get_vision_capture_busy().set_if_changed(false);
            return;
        }
        match source {
            VisionCaptureSource::Camera => {
                WEB_CAMERA_HANDLE.with(|slot: &RefCell<Option<WebLiveMediaHandle>>| {
                    if let Ok(mut borrow) = slot.try_borrow_mut() {
                        *borrow = Some(handle);
                    } else {
                        stop_browser_media_stream(&handle.stream);
                        handle.video.remove();
                    }
                });
            }
            VisionCaptureSource::Screen => {
                WEB_SCREEN_HANDLE.with(|slot: &RefCell<Option<WebLiveMediaHandle>>| {
                    if let Ok(mut borrow) = slot.try_borrow_mut() {
                        *borrow = Some(handle);
                    } else {
                        stop_browser_media_stream(&handle.stream);
                        handle.video.remove();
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
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_poll_live_vision_refresh(state: &AgentClientState) -> bool {
    if WEB_CAMERA_STOP_PENDING.with(Cell::get) {
        web_stop_live_vision_stream(VisionCaptureSource::Camera);
    }
    if WEB_SCREEN_STOP_PENDING.with(Cell::get) {
        web_stop_live_vision_stream(VisionCaptureSource::Screen);
    }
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

/// Computes a smooth organic multi-formant speech cadence [`WebAudioMeterSample`] for browser `window.speechSynthesis` playback where raw PCM samples are not exposed by the Web Speech API.
///
/// # Arguments
///
/// - `f64` - Elapsed milliseconds since the active utterance started.
/// - `u64` - Deterministic utterance seed derived from the spoken text.
///
/// # Returns
///
/// - `WebAudioMeterSample` - Clamped RMS and 8-band speech cadence envelope tagged as `VoiceAudioMeterSource::Tts`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
pub(crate) fn compute_synthetic_tts_cadence_sample(
    elapsed_ms: f64,
    seed: u64,
) -> WebAudioMeterSample {
    let safe_ms: f64 = if elapsed_ms.is_finite() && elapsed_ms >= 0.0 {
        elapsed_ms
    } else {
        0.0
    };
    let t: f32 = (safe_ms * 0.001) as f32;
    let seed_phase: f32 = ((seed % 1_024) as f32) * 0.013;
    let syllable: f32 = 0.5 + 0.5 * (t * TAU * 3.8 + seed_phase).sin();
    let cadence: f32 = 0.5 + 0.5 * (t * TAU * 1.45 + seed_phase * 0.7).sin();
    let phrase: f32 = 0.35 + 0.65 * (0.5 + 0.5 * (t * TAU * 0.42 + seed_phase * 0.3).sin());
    let attack: f32 = AgentSafeSync::clamp_f32(t * 5.0, 0.0, 1.0);
    let rms: f32 = AgentSafeSync::clamp_f32(
        attack * phrase * (0.20 + 0.36 * syllable + 0.22 * cadence),
        0.0,
        1.0,
    );
    let mut bands: [f32; VOICE_AUDIO_METER_BANDS] = [0.0; VOICE_AUDIO_METER_BANDS];
    for (idx, &weight) in WEB_TTS_CADENCE_BAND_WEIGHTS.iter().enumerate() {
        let idx_f: f32 = idx as f32;
        let harmonic: f32 =
            0.55 + 0.45 * (t * TAU * (2.6 + idx_f * 0.85) + seed_phase + idx_f * 1.13).sin();
        let val: f32 = rms * weight * (0.62 + 0.68 * harmonic);
        bands[idx] = AgentSafeSync::clamp_f32(val, 0.0, 1.0);
    }
    WebAudioMeterSample::new(rms, bands, VoiceAudioMeterSource::Tts)
}

/// Computes a deterministic lightweight hash seed from spoken text for natural synthetic TTS cadence modulation.
///
/// # Arguments
///
/// - `&str` - Spoken text string.
///
/// # Returns
///
/// - `u64` - Deterministic 64-bit cadence seed.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
fn hash_web_tts_cadence_seed(text: &str) -> u64 {
    let mut acc: u64 = 1_469_598_103_934_665_603;
    for byte in text.as_bytes() {
        acc ^= u64::from(*byte);
        acc = acc.wrapping_mul(1_099_511_628_211);
    }
    acc
}

/// Returns current browser monotonic timestamp in milliseconds via `window.performance.now()`.
///
/// # Returns
///
/// - `f64` - High-resolution browser timestamp in milliseconds.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
fn web_perf_now_ms() -> f64 {
    window()
        .and_then(|win: Window| win.performance())
        .map(|perf: Performance| perf.now())
        .unwrap_or(0.0)
}

/// Constructs a new browser `AudioContext`, falling back to `window.webkitAudioContext` on older Safari builds.
///
/// # Returns
///
/// - `Result<AudioContext, JsValue>` - Newly instantiated audio context or JavaScript construction error.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_create_audio_context_compat() -> Result<AudioContext, JsValue> {
    if let Ok(created) = AudioContext::new() {
        return Ok(created);
    }
    let win: Window = window().ok_or_else(|| JsValue::from_str(ERR_WEB_NO_WINDOW))?;
    let webkit_val: JsValue = Reflect::get(
        win.as_ref(),
        &JsValue::from_str(WEB_PROP_WEBKIT_AUDIO_CONTEXT),
    )?;
    let webkit_ctor: Function = webkit_val.dyn_into::<Function>()?;
    let constructed: JsValue = Reflect::construct(&webkit_ctor, &Array::new())?;
    constructed.dyn_into::<AudioContext>()
}

/// Decodes an encoded audio `ArrayBuffer` using callback + promise-compatible `AudioContext.decodeAudioData` so Safari 14 and modern browsers both succeed.
///
/// # Arguments
///
/// - `&AudioContext` - Active browser audio context.
/// - `&ArrayBuffer` - Encoded audio byte buffer (MP3/WAV/AAC/Opus).
///
/// # Returns
///
/// - `Result<AudioBuffer, String>` - Decoded PCM audio buffer or error string.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
async fn web_decode_audio_data_compat(
    ctx: &AudioContext,
    array_buf: &ArrayBuffer,
) -> Result<AudioBuffer, String> {
    let promise: Promise = Promise::new(&mut |resolve: Function, reject: Function| {
        let args: Array = Array::of3(array_buf.as_ref(), resolve.as_ref(), reject.as_ref());
        let method_val: JsValue = Reflect::get(
            ctx.as_ref(),
            &JsValue::from_str(WEB_METHOD_DECODE_AUDIO_DATA),
        )
        .unwrap_or(JsValue::UNDEFINED);
        let Ok(method_fn) = method_val.dyn_into::<Function>() else {
            let _: Result<JsValue, JsValue> = reject.call1(
                &JsValue::NULL,
                &JsValue::from_str(WEB_ERR_DECODE_AUDIO_UNSUPPORTED),
            );
            return;
        };
        match Reflect::apply(&method_fn, ctx.as_ref(), &args) {
            Ok(ret) => {
                if !ret.is_null()
                    && !ret.is_undefined()
                    && let Ok(then_val) = Reflect::get(&ret, &JsValue::from_str(WEB_METHOD_THEN))
                    && let Ok(then_fn) = then_val.dyn_into::<Function>()
                {
                    let _: Result<JsValue, JsValue> =
                        then_fn.call2(&ret, resolve.as_ref(), reject.as_ref());
                }
            }
            Err(err) => {
                let _: Result<JsValue, JsValue> = reject.call1(&JsValue::NULL, &err);
            }
        }
    });
    let val: JsValue = JsFuture::from(promise)
        .await
        .map_err(|err: JsValue| js_error_to_string(&err))?;
    val.dyn_into::<AudioBuffer>()
        .map_err(|err: JsValue| js_error_to_string(&err))
}

/// Creates or resumes the shared browser Web Audio `AudioContext` so audio decoding and microphone analysis run cleanly after a user gesture.
///
/// # Returns
///
/// - `Result<AudioContext, String>` - Active browser `AudioContext` handle or error diagnostic.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_ensure_audio_context() -> Result<AudioContext, String> {
    let existing: Option<AudioContext> =
        WEB_AUDIO_CONTEXT.with(|slot: &RefCell<Option<AudioContext>>| {
            slot.try_borrow()
                .ok()
                .and_then(|guard: Ref<'_, Option<AudioContext>>| guard.clone())
        });
    let ctx: AudioContext = if let Some(ctx) = existing {
        ctx
    } else {
        let created: AudioContext = web_create_audio_context_compat().map_err(|err: JsValue| {
            format!(
                "{} ({})",
                t(current_ui_locale(), I18N_KEY_WEB_ERR_AUDIO_CTX_UNAVAILABLE),
                js_error_to_string(&err)
            )
        })?;
        WEB_AUDIO_CONTEXT.with(|slot: &RefCell<Option<AudioContext>>| {
            if let Ok(mut guard) = slot.try_borrow_mut() {
                *guard = Some(created.clone());
            }
        });
        created
    };
    if ctx.state() != AudioContextState::Running {
        let _: Result<Promise, JsValue> = ctx.resume();
    }
    Ok(ctx)
}

/// Plays a 1-sample silent `AudioBuffer` through `ctx.destination()` synchronously inside a user gesture to unlock iOS Safari and mobile Chrome audio hardware.
///
/// # Arguments
///
/// - `&AudioContext` - Browser Web Audio context to prime.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_prime_audio_context_silent_buffer(ctx: &AudioContext) {
    if let Ok(buffer) = ctx.create_buffer(1, 1, WEB_AUDIO_UNLOCK_SAMPLE_RATE)
        && let Ok(source) = ctx.create_buffer_source()
    {
        source.set_buffer(Some(&buffer));
        let dest: AudioDestinationNode = ctx.destination();
        let dest_node: &AudioNode = dest.as_ref();
        if source.connect_with_audio_node(dest_node).is_ok() {
            let _: Result<(), JsValue> = source.start();
        }
    }
}

/// Primes browser `window.speechSynthesis` inside a user gesture with a zero-volume silent utterance when idle so asynchronous replies (`auto_speak_replies` and Voice Call) speak on the very first attempt.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_prime_speech_synthesis_gesture() {
    let Some(win) = window() else {
        return;
    };
    let Ok(synth) = win.speech_synthesis() else {
        return;
    };
    let _: Array = synth.get_voices();
    if synth.paused() {
        synth.resume();
    }
    if !synth.speaking()
        && !synth.pending()
        && let Ok(utterance) = SpeechSynthesisUtterance::new_with_text("")
    {
        utterance.set_volume(0.0);
        synth.speak(&utterance);
    }
}

/// Configures a fresh browser Web Audio `AnalyserNode` (`fftSize = 256`, `smoothingTimeConstant = 0.72`).
///
/// # Arguments
///
/// - `&AudioContext` - Shared browser `AudioContext`.
///
/// # Returns
///
/// - `Result<AnalyserNode, String>` - Configured analyser node or browser creation error.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_create_analyser_node(ctx: &AudioContext) -> Result<AnalyserNode, String> {
    let analyser: AnalyserNode = ctx
        .create_analyser()
        .map_err(|err: JsValue| js_error_to_string(&err))?;
    analyser.set_fft_size(WEB_AUDIO_ANALYSER_FFT_SIZE);
    analyser.set_smoothing_time_constant(WEB_AUDIO_ANALYSER_SMOOTHING);
    Ok(analyser)
}

/// Samples real-time RMS energy and 8 log-spaced frequency bands from a browser Web Audio `AnalyserNode`.
///
/// # Arguments
///
/// - `&AnalyserNode` - Live browser analyser node attached to a mic or TTS playback graph.
/// - `WebAudioMeterSource` - Audio source tag (`Mic` or `Tts`).
///
/// # Returns
///
/// - `WebAudioMeterSample` - Normalized RMS and 8-band spectrum sample.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
fn web_read_analyser_sample(
    analyser: &AnalyserNode,
    source: WebAudioMeterSource,
) -> WebAudioMeterSample {
    let mut time_buf: [u8; 256] = [128; 256];
    analyser.get_byte_time_domain_data(&mut time_buf);
    let mut sq_sum: f64 = 0.0;
    for &byte in time_buf.iter() {
        let centered: f64 = (f64::from(byte) - 128.0) / 128.0;
        sq_sum += centered * centered;
    }
    let rms_raw: f32 = (sq_sum / (time_buf.len() as f64)).sqrt() as f32;
    let rms: f32 = AgentSafeSync::clamp_f32(rms_raw * 2.25, 0.0, 1.0);
    let mut freq_buf: [u8; 128] = [0; 128];
    analyser.get_byte_frequency_data(&mut freq_buf);
    let mut bands: [f32; VOICE_AUDIO_METER_BANDS] = [0.0; VOICE_AUDIO_METER_BANDS];
    for (idx, &(start, end)) in WEB_AUDIO_BAND_RANGES.iter().enumerate() {
        let hi: usize = end.min(freq_buf.len());
        let lo: usize = start.min(hi);
        let span: usize = hi.saturating_sub(lo).max(1);
        let mut sum: u32 = 0;
        for &bin in &freq_buf[lo..hi] {
            sum = sum.saturating_add(u32::from(bin));
        }
        let avg: f32 = (sum as f32) / ((span as f32) * 255.0);
        bands[idx] = AgentSafeSync::clamp_f32((avg * 1.35).sqrt(), 0.0, 1.0);
    }
    WebAudioMeterSample::new(rms, bands, source)
}

/// Selects the best matching browser `SpeechSynthesisVoice` for `text` and optional user-configured `preferred_voice`.
///
/// # Arguments
///
/// - `&SpeechSynthesis` - Browser `window.speechSynthesis` controller.
/// - `&str` - Spoken text inspected for CJK vs Latin locale selection.
/// - `&str` - Optional user-configured voice name from `VoiceConfig`.
///
/// # Returns
///
/// - `Option<SpeechSynthesisVoice>` - Best available browser voice when populated.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
fn web_select_speech_voice(
    synth: &SpeechSynthesis,
    text: &str,
    preferred_voice: &str,
) -> Option<SpeechSynthesisVoice> {
    let voices_arr: Array = synth.get_voices();
    let count: u32 = voices_arr.length();
    if count == 0 {
        return None;
    }
    let want_cjk: bool = VoiceEngineHandle::text_contains_cjk(text);
    let target_prefix: &str = if want_cjk {
        WEB_TTS_PREFIX_ZH
    } else {
        WEB_TTS_PREFIX_EN
    };
    let pref_trimmed: &str = preferred_voice.trim();
    let use_pref: bool = !pref_trimmed.is_empty()
        && pref_trimmed != VOICE_DEFAULT_TW_VOICE
        && !pref_trimmed.starts_with("zf_")
        && !pref_trimmed.starts_with("af_");
    let pref_lower: String = pref_trimmed.to_ascii_lowercase();
    let mut best_voice: Option<SpeechSynthesisVoice> = None;
    let mut best_score: i32 = -1;
    for idx in 0..count {
        let Ok(voice) = voices_arr.get(idx).dyn_into::<SpeechSynthesisVoice>() else {
            continue;
        };
        let name_lower: String = voice.name().to_ascii_lowercase();
        let lang_lower: String = voice.lang().to_ascii_lowercase();
        let mut score: i32 = 0;
        if use_pref && name_lower == pref_lower {
            score += 100;
        } else if use_pref && name_lower.contains(&pref_lower) {
            score += 70;
        }
        if lang_lower.starts_with(target_prefix) {
            score += 40;
            if want_cjk && lang_lower.contains("cn") {
                score += 6;
            }
        }
        if voice.local_service() {
            score += 4;
        }
        if voice.default() {
            score += 2;
        }
        if score > best_score {
            best_score = score;
            best_voice = Some(voice);
        }
    }
    if best_score > 0 { best_voice } else { None }
}

/// Unlocks and primes only the shared browser Web Audio `AudioContext` (`resume()` + 1-sample silent buffer) with an O(1) fast-path once running.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_unlock_audio_context_only() {
    let already_audio_primed: bool =
        WEB_AUDIO_UNLOCK_STATE.with(|slot: &RefCell<WebAudioGestureUnlockState>| {
            slot.try_borrow()
                .map(|guard: Ref<'_, WebAudioGestureUnlockState>| guard.audio_primed)
                .unwrap_or(false)
        });
    let ctx_running: bool = WEB_AUDIO_CONTEXT.with(|slot: &RefCell<Option<AudioContext>>| {
        slot.try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<AudioContext>>| {
                guard
                    .as_ref()
                    .map(|ctx: &AudioContext| ctx.state() == AudioContextState::Running)
            })
            .unwrap_or(false)
    });
    if already_audio_primed && ctx_running {
        return;
    }
    if let Ok(ctx) = web_ensure_audio_context() {
        if !already_audio_primed || ctx.state() != AudioContextState::Running {
            web_prime_audio_context_silent_buffer(&ctx);
        }
        WEB_AUDIO_UNLOCK_STATE.with(|slot: &RefCell<WebAudioGestureUnlockState>| {
            if let Ok(mut guard) = slot.try_borrow_mut() {
                guard.audio_primed = true;
            }
        });
    }
}

/// Unlocks browser Web Audio (`AudioContext.resume()` + silent buffer prime, handling both `"suspended"` and iOS Safari `"interrupted"` states) and primes `window.speechSynthesis` synchronously inside a user gesture handler with an O(1) fast-path once running.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_tts_unlock_audio() {
    web_unlock_audio_context_only();
    let already_speech_primed: bool =
        WEB_AUDIO_UNLOCK_STATE.with(|slot: &RefCell<WebAudioGestureUnlockState>| {
            slot.try_borrow()
                .map(|guard: Ref<'_, WebAudioGestureUnlockState>| guard.speech_primed)
                .unwrap_or(false)
        });
    if !already_speech_primed {
        web_prime_speech_synthesis_gesture();
        WEB_AUDIO_UNLOCK_STATE.with(|slot: &RefCell<WebAudioGestureUnlockState>| {
            if let Ok(mut guard) = slot.try_borrow_mut() {
                guard.speech_primed = true;
            }
        });
    } else if let Some(win) = window()
        && let Ok(synth) = win.speech_synthesis()
        && synth.paused()
    {
        synth.resume();
    }
}

/// Installs idempotent global browser `pointerdown`, `touchstart`, and `keydown` listeners that unlock Web Audio (`AudioContext`) and Web Speech (`speechSynthesis`) automatically on the user's first interaction.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_audio_install_gesture_unlock() {
    let already_installed: bool =
        WEB_AUDIO_UNLOCK_STATE.with(|slot: &RefCell<WebAudioGestureUnlockState>| {
            slot.try_borrow()
                .map(|guard: Ref<'_, WebAudioGestureUnlockState>| guard.listeners_installed)
                .unwrap_or(false)
        });
    if already_installed {
        return;
    }
    let Some(win) = window() else {
        return;
    };
    let cb: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_tts_unlock_audio();
    }) as Box<dyn FnMut(JsValue)>);
    let target: &EventTarget = win.as_ref();
    let mut attached: bool = false;
    for evt_name in WEB_AUDIO_UNLOCK_EVENTS {
        if target
            .add_event_listener_with_callback(evt_name, cb.as_ref().unchecked_ref())
            .is_ok()
        {
            attached = true;
        }
    }
    if attached {
        WEB_AUDIO_UNLOCK_STATE.with(|slot: &RefCell<WebAudioGestureUnlockState>| {
            if let Ok(mut guard) = slot.try_borrow_mut() {
                guard.listeners_installed = true;
                guard.gesture_cb = Some(cb);
            }
        });
    }
}

/// Immediately stops any active browser TTS playback (`speechSynthesis.cancel()`, in-flight OpenAI `fetch()` abort, and active Web Audio `AudioBufferSourceNode`).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_tts_stop() {
    if let Some(win) = window()
        && let Ok(synth) = win.speech_synthesis()
        && (synth.speaking() || synth.pending() || synth.paused())
    {
        synth.cancel();
    }
    WEB_TTS_STATE.with(|slot: &RefCell<WebTtsRuntimeState>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            guard.generation = guard.generation.saturating_add(1);
            guard.speaking = false;
            guard.synth_mode_active = false;
            guard.synth_started_ms = 0.0;
            if let Some(ctrl) = guard.abort_controller.take() {
                ctrl.abort();
            }
            if let Some(src) = guard.active_source.take() {
                let sched: &AudioScheduledSourceNode = src.as_ref();
                sched.set_onended(None);
                let _: Result<(), JsValue> = sched.stop();
                let _: Result<(), JsValue> = src.disconnect();
            }
            if let Some(analyser) = guard.tts_analyser.take() {
                let _: Result<(), JsValue> = analyser.disconnect();
            }
            guard.on_start_cb = None;
            guard.on_end_cb = None;
            guard.on_error_cb = None;
            guard.audio_end_cb = None;
        }
    });
}

/// Returns `true` while browser TTS (`window.speechSynthesis` or Web Audio cloud speech) is actively speaking.
///
/// # Returns
///
/// - `bool` - Live browser TTS speaking flag.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
pub(crate) fn web_tts_is_speaking() -> bool {
    WEB_TTS_STATE.with(|slot: &RefCell<WebTtsRuntimeState>| {
        slot.try_borrow()
            .map(|guard: Ref<'_, WebTtsRuntimeState>| guard.speaking)
            .unwrap_or(false)
    })
}

/// Speaks `spoken` immediately through browser `window.speechSynthesis` with locale-aware voice selection, speech rate, leak-free callbacks, and synthetic orb cadence activation.
///
/// # Arguments
///
/// - `&str` - Sanitized non-empty spoken text.
/// - `&VoiceConfig` - Active voice configuration providing speech rate and preferred voice name.
/// - `u64` - Active monotonic TTS generation token guarding against stale callbacks.
/// - `Rc<F>` - Shared state callback invoked with `(is_speaking, optional_notice)`.
/// - `Option<String>` - Optional override notice shown when starting speech.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_speak_via_speech_synthesis<F>(
    spoken: &str,
    config: &VoiceConfig,
    gen_id: u64,
    on_state: Rc<F>,
    start_notice: Option<String>,
) where
    F: Fn(bool, Option<String>) + 'static,
{
    let loc: AppLocale = current_ui_locale();
    let Some(win) = window() else {
        on_state(false, Some(t(loc, I18N_KEY_WEB_ERR_NO_WINDOW).to_string()));
        return;
    };
    let Ok(synth) = win.speech_synthesis() else {
        on_state(
            false,
            Some(t(loc, I18N_KEY_WEB_ERR_TTS_SYNTH_UNAVAILABLE).to_string()),
        );
        return;
    };
    if synth.speaking() || synth.pending() {
        synth.cancel();
    }
    if synth.paused() {
        synth.resume();
    }
    let Ok(utterance) = SpeechSynthesisUtterance::new_with_text(spoken) else {
        on_state(
            false,
            Some(t(loc, I18N_KEY_WEB_ERR_TTS_SYNTH_UNAVAILABLE).to_string()),
        );
        return;
    };
    let lang: &str = if VoiceEngineHandle::text_contains_cjk(spoken) {
        WEB_TTS_LANG_ZH_CN
    } else {
        WEB_TTS_LANG_EN_US
    };
    utterance.set_lang(lang);
    let safe_rate: f32 = AgentSafeSync::clamp_f32(
        config.get_tts_rate(),
        VOICE_TTS_RATE_MIN,
        VOICE_TTS_RATE_MAX,
    );
    utterance.set_rate(safe_rate);
    if let Some(voice) =
        web_select_speech_voice(&synth, spoken, config.get_tts_voice_name().as_str())
    {
        utterance.set_voice(Some(&voice));
    }
    let cb_start: Rc<F> = Rc::clone(&on_state);
    let on_start: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        let is_current: bool = WEB_TTS_STATE.with(|slot: &RefCell<WebTtsRuntimeState>| {
            if let Ok(mut guard) = slot.try_borrow_mut()
                && guard.generation == gen_id
            {
                guard.speaking = true;
                guard.synth_mode_active = true;
                guard.synth_started_ms = web_perf_now_ms();
                return true;
            }
            false
        });
        if is_current {
            cb_start(true, None);
        }
    }) as Box<dyn FnMut(JsValue)>);
    let cb_end: Rc<F> = Rc::clone(&on_state);
    let on_end: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        let is_current: bool = WEB_TTS_STATE.with(|slot: &RefCell<WebTtsRuntimeState>| {
            if let Ok(mut guard) = slot.try_borrow_mut()
                && guard.generation == gen_id
            {
                guard.speaking = false;
                guard.synth_mode_active = false;
                return true;
            }
            false
        });
        if is_current {
            cb_end(false, None);
        }
    }) as Box<dyn FnMut(JsValue)>);
    let cb_err: Rc<F> = Rc::clone(&on_state);
    let on_err: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |evt: JsValue| {
        let is_current: bool = WEB_TTS_STATE.with(|slot: &RefCell<WebTtsRuntimeState>| {
            if let Ok(mut guard) = slot.try_borrow_mut()
                && guard.generation == gen_id
            {
                guard.speaking = false;
                guard.synth_mode_active = false;
                return true;
            }
            false
        });
        if is_current {
            let err_label: String = Reflect::get(&evt, &JsValue::from_str(WEB_PROP_ERROR))
                .ok()
                .and_then(|v: JsValue| v.as_string())
                .unwrap_or_else(|| js_error_to_string(&evt));
            if err_label == WEB_TTS_ERR_CANCELED || err_label == WEB_TTS_ERR_INTERRUPTED {
                cb_err(false, None);
            } else {
                let err_msg: String = t_replace(
                    current_ui_locale(),
                    I18N_KEY_WEB_ERR_BROWSER_SPEECH,
                    &[(I18N_PH_ERR, err_label.as_str())],
                );
                cb_err(false, Some(err_msg));
            }
        }
    }) as Box<dyn FnMut(JsValue)>);
    utterance.set_onstart(Some(on_start.as_ref().unchecked_ref()));
    utterance.set_onend(Some(on_end.as_ref().unchecked_ref()));
    utterance.set_onerror(Some(on_err.as_ref().unchecked_ref()));
    let seed: u64 = hash_web_tts_cadence_seed(spoken);
    let now_ms: f64 = web_perf_now_ms();
    WEB_TTS_STATE.with(|slot: &RefCell<WebTtsRuntimeState>| {
        if let Ok(mut guard) = slot.try_borrow_mut()
            && guard.generation == gen_id
        {
            guard.speaking = true;
            guard.synth_mode_active = true;
            guard.synth_started_ms = now_ms;
            guard.synth_cadence_seed = seed;
            guard.on_start_cb = Some(on_start);
            guard.on_end_cb = Some(on_end);
            guard.on_error_cb = Some(on_err);
        }
    });
    synth.speak(&utterance);
    let notice: String = start_notice.unwrap_or_else(|| {
        t(current_ui_locale(), I18N_KEY_WEB_MSG_TTS_BROWSER_SPEAKING).to_string()
    });
    on_state(true, Some(notice));
}

/// Clears active Web cloud-TTS state for `gen_id` and notifies the UI callback with a remote error message.
///
/// # Arguments
///
/// - `u64` - Monotonic Web TTS playback generation identifier.
/// - `&Rc<F>` - Shared UI state callback.
/// - `String` - Actionable remote TTS failure diagnostic.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_finish_cloud_tts_error<F>(gen_id: u64, cb: &Rc<F>, err_msg: String)
where
    F: Fn(bool, Option<String>) + 'static,
{
    WEB_TTS_STATE.with(|slot: &RefCell<WebTtsRuntimeState>| {
        if let Ok(mut guard) = slot.try_borrow_mut()
            && guard.generation == gen_id
        {
            guard.speaking = false;
            guard.abort_controller = None;
        }
    });
    cb(false, Some(err_msg));
}

/// Speaks `text` in the browser using either Cloud OpenAI-compatible `/audio/speech` + Web Audio `AnalyserNode` playback (when `api-openai-tts` is selected with a resolved API key) or instant browser `window.speechSynthesis` with organic orb cadence metering.
///
/// # Arguments
///
/// - `&str` - UTF-8 text to speak aloud.
/// - `&VoiceConfig` - Active voice configuration selecting backend, voice, rate, and API settings.
/// - `&str` - Optional fallback OpenAI-compatible API base URL from the active LLM profile.
/// - `&str` - Optional fallback OpenAI-compatible API key from the active LLM profile.
/// - `F` - State callback invoked with `(is_speaking, optional_notice_or_error)`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_tts_speak<F>(
    text: &str,
    config: &VoiceConfig,
    fallback_api_base_url: &str,
    fallback_api_key: &str,
    on_state: F,
) where
    F: Fn(bool, Option<String>) + 'static,
{
    let spoken: String = VoiceEngineHandle::prepare_spoken_response_text(text);
    if spoken.is_empty() {
        on_state(
            false,
            Some(t(current_ui_locale(), I18N_KEY_WEB_ERR_TTS_EMPTY).to_string()),
        );
        return;
    }
    web_tts_stop();
    let gen_id: u64 = WEB_TTS_STATE.with(|slot: &RefCell<WebTtsRuntimeState>| {
        slot.try_borrow()
            .map(|guard: Ref<'_, WebTtsRuntimeState>| guard.generation)
            .unwrap_or(0)
    });
    let cb: Rc<F> = Rc::new(on_state);
    let clean: VoiceConfig = config.sanitized();
    let want_cloud: bool = clean.get_active_tts_model_id().as_str() == VOICE_MODEL_ID_API_TTS;
    let fb_url_opt: Option<&str> = if fallback_api_base_url.trim().is_empty() {
        None
    } else {
        Some(fallback_api_base_url)
    };
    let fb_key_opt: Option<&str> = if fallback_api_key.trim().is_empty() {
        None
    } else {
        Some(fallback_api_key)
    };
    let api_key: String = VoiceEngineHandle::resolve_api_key_with_fallback(&clean, fb_key_opt);
    if !want_cloud {
        web_unlock_audio_context_only();
        WEB_AUDIO_UNLOCK_STATE.with(|slot: &RefCell<WebAudioGestureUnlockState>| {
            if let Ok(mut guard) = slot.try_borrow_mut() {
                guard.speech_primed = true;
            }
        });
        web_speak_via_speech_synthesis(&spoken, &clean, gen_id, cb, None);
        return;
    }
    if api_key.is_empty() {
        cb(
            false,
            Some(t(current_ui_locale(), I18N_KEY_WEB_MSG_TTS_NO_KEY_FALLBACK).to_string()),
        );
        return;
    }
    web_tts_unlock_audio();
    let base_url: String = VoiceEngineHandle::resolve_api_base_url(&clean, fb_url_opt);
    let endpoint: String = format!("{base_url}{WEB_TTS_SPEECH_PATH}");
    let payload: Value = VoiceEngineHandle::build_openai_tts_payload(&clean, &spoken, false);
    let body_json: String = match to_string(&payload) {
        Ok(json_str) => json_str,
        Err(err) => {
            let err_str: String = err.to_string();
            let err_msg: String = t_replace(
                current_ui_locale(),
                I18N_KEY_WEB_ERR_REMOTE_TTS,
                &[(I18N_PH_ERR, err_str.as_str())],
            );
            cb(false, Some(err_msg));
            return;
        }
    };
    let abort_ctrl: Option<AbortController> = AbortController::new().ok();
    WEB_TTS_STATE.with(|slot: &RefCell<WebTtsRuntimeState>| {
        if let Ok(mut guard) = slot.try_borrow_mut()
            && guard.generation == gen_id
        {
            guard.speaking = true;
            guard.synth_mode_active = false;
            guard.abort_controller = abort_ctrl.clone();
        }
    });
    cb(
        true,
        Some(t(current_ui_locale(), I18N_KEY_WEB_MSG_TTS_CLOUD_LOADING).to_string()),
    );
    spawn_local(async move {
        let headers: Vec<(String, String)> = vec![
            (
                WEB_HEADER_CONTENT_TYPE.to_string(),
                WEB_CONTENT_TYPE_JSON.to_string(),
            ),
            (
                WEB_HEADER_AUTHORIZATION.to_string(),
                format!("Bearer {api_key}"),
            ),
        ];
        let fetch_res: Result<Response, String> = web_fetch_response_with_retry(
            WEB_HTTP_POST,
            &endpoint,
            &headers,
            Some(&body_json),
            abort_ctrl.as_ref(),
            None,
        )
        .await;
        let still_current: bool = WEB_TTS_STATE.with(|slot: &RefCell<WebTtsRuntimeState>| {
            slot.try_borrow()
                .map(|guard: Ref<'_, WebTtsRuntimeState>| guard.generation == gen_id)
                .unwrap_or(false)
        });
        if !still_current {
            return;
        }
        let resp: Response = match fetch_res {
            Ok(r) => r,
            Err(err) => {
                let err_msg: String = t_replace(
                    current_ui_locale(),
                    I18N_KEY_WEB_ERR_REMOTE_TTS,
                    &[(I18N_PH_ERR, err.as_str())],
                );
                web_finish_cloud_tts_error(gen_id, &cb, err_msg);
                return;
            }
        };
        let ab_res: Result<ArrayBuffer, String> = async {
            let promise: Promise = resp
                .array_buffer()
                .map_err(|err: JsValue| js_error_to_string(&err))?;
            let val: JsValue = JsFuture::from(promise)
                .await
                .map_err(|err: JsValue| js_error_to_string(&err))?;
            val.dyn_into::<ArrayBuffer>()
                .map_err(|err: JsValue| js_error_to_string(&err))
        }
        .await;
        let array_buf: ArrayBuffer = match ab_res {
            Ok(ab) => ab,
            Err(err) => {
                let err_msg: String = t_replace(
                    current_ui_locale(),
                    I18N_KEY_WEB_ERR_REMOTE_TTS,
                    &[(I18N_PH_ERR, err.as_str())],
                );
                web_finish_cloud_tts_error(gen_id, &cb, err_msg);
                return;
            }
        };
        let ctx: AudioContext = match web_ensure_audio_context() {
            Ok(c) => c,
            Err(err) => {
                let err_msg: String = t_replace(
                    current_ui_locale(),
                    I18N_KEY_WEB_ERR_REMOTE_TTS,
                    &[(I18N_PH_ERR, err.as_str())],
                );
                web_finish_cloud_tts_error(gen_id, &cb, err_msg);
                return;
            }
        };
        if ctx.state() != AudioContextState::Running
            && let Ok(resume_promise) = ctx.resume()
        {
            let _: Result<JsValue, JsValue> = JsFuture::from(resume_promise).await;
        }
        let decode_res: Result<AudioBuffer, String> =
            web_decode_audio_data_compat(&ctx, &array_buf).await;
        let still_current_after_decode: bool =
            WEB_TTS_STATE.with(|slot: &RefCell<WebTtsRuntimeState>| {
                slot.try_borrow()
                    .map(|guard: Ref<'_, WebTtsRuntimeState>| guard.generation == gen_id)
                    .unwrap_or(false)
            });
        if !still_current_after_decode {
            return;
        }
        let audio_buf: AudioBuffer = match decode_res {
            Ok(b) => b,
            Err(err) => {
                let err_msg: String = t_replace(
                    current_ui_locale(),
                    I18N_KEY_WEB_ERR_REMOTE_TTS,
                    &[(I18N_PH_ERR, err.as_str())],
                );
                web_finish_cloud_tts_error(gen_id, &cb, err_msg);
                return;
            }
        };
        let play_setup: Result<(AudioBufferSourceNode, AnalyserNode), String> = (|| {
            let source: AudioBufferSourceNode = ctx
                .create_buffer_source()
                .map_err(|err: JsValue| js_error_to_string(&err))?;
            source.set_buffer(Some(&audio_buf));
            let analyser: AnalyserNode = web_create_analyser_node(&ctx)?;
            let analyser_node: &AudioNode = analyser.as_ref();
            let _: AudioNode = source
                .connect_with_audio_node(analyser_node)
                .map_err(|err: JsValue| js_error_to_string(&err))?;
            let dest: AudioDestinationNode = ctx.destination();
            let dest_node: &AudioNode = dest.as_ref();
            let _: AudioNode = analyser
                .connect_with_audio_node(dest_node)
                .map_err(|err: JsValue| js_error_to_string(&err))?;
            Ok((source, analyser))
        })();
        let (source, analyser): (AudioBufferSourceNode, AnalyserNode) = match play_setup {
            Ok(pair) => pair,
            Err(err) => {
                let fallback_msg: String = t_replace(
                    current_ui_locale(),
                    I18N_KEY_WEB_ERR_REMOTE_TTS,
                    &[(I18N_PH_ERR, err.as_str())],
                );
                web_speak_via_speech_synthesis(&spoken, &clean, gen_id, cb, Some(fallback_msg));
                return;
            }
        };
        let cb_done: Rc<F> = Rc::clone(&cb);
        let on_ended: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
            let is_current: bool = WEB_TTS_STATE.with(|slot: &RefCell<WebTtsRuntimeState>| {
                if let Ok(mut guard) = slot.try_borrow_mut()
                    && guard.generation == gen_id
                {
                    guard.speaking = false;
                    guard.active_source = None;
                    guard.tts_analyser = None;
                    return true;
                }
                false
            });
            if is_current {
                cb_done(false, None);
            }
        })
            as Box<dyn FnMut(JsValue)>);
        let sched: &AudioScheduledSourceNode = source.as_ref();
        sched.set_onended(Some(on_ended.as_ref().unchecked_ref()));
        if let Err(err) = source.start() {
            sched.set_onended(None);
            let err_str: String = js_error_to_string(&err);
            let fallback_msg: String = t_replace(
                current_ui_locale(),
                I18N_KEY_WEB_ERR_REMOTE_TTS,
                &[(I18N_PH_ERR, err_str.as_str())],
            );
            web_speak_via_speech_synthesis(&spoken, &clean, gen_id, cb, Some(fallback_msg));
            return;
        }
        WEB_TTS_STATE.with(|slot: &RefCell<WebTtsRuntimeState>| {
            if let Ok(mut guard) = slot.try_borrow_mut()
                && guard.generation == gen_id
            {
                guard.speaking = true;
                guard.synth_mode_active = false;
                guard.abort_controller = None;
                guard.active_source = Some(source);
                guard.tts_analyser = Some(analyser);
                guard.audio_end_cb = Some(on_ended);
            }
        });
        cb(
            true,
            Some(t(current_ui_locale(), I18N_KEY_WEB_MSG_TTS_CLOUD_SPEAKING).to_string()),
        );
    });
}

/// Starts live browser microphone metering via `navigator.mediaDevices.getUserMedia({ audio: true })` connected to a dedicated `AnalyserNode` (without routing to speakers).
///
/// # Arguments
///
/// - `F` - Completion callback invoked with `Ok(())` when live mic metering is active or `Err(String)` on permission/device failure.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_audio_start_mic_meter<F>(on_ready: F)
where
    F: Fn(Result<(), String>) + 'static,
{
    web_audio_stop_mic_meter();
    web_tts_unlock_audio();
    let gen_id: u64 = WEB_MIC_METER_STATE.with(|slot: &RefCell<WebMicMeterState>| {
        slot.try_borrow()
            .map(|guard: Ref<'_, WebMicMeterState>| guard.generation)
            .unwrap_or(0)
    });
    spawn_local(async move {
        let loc: AppLocale = current_ui_locale();
        let Some(win) = window() else {
            on_ready(Err(t(loc, I18N_KEY_WEB_ERR_NO_WINDOW).to_string()));
            return;
        };
        let nav: Navigator = win.navigator();
        let Ok(devices): Result<MediaDevices, JsValue> = nav.media_devices() else {
            on_ready(Err(t(loc, I18N_KEY_WEB_ERR_MIC_UNAVAILABLE).to_string()));
            return;
        };
        let constraints: MediaStreamConstraints = MediaStreamConstraints::new();
        let audio_opts: Object = Object::new();
        let _: Result<bool, JsValue> = Reflect::set(
            audio_opts.as_ref(),
            &JsValue::from_str(WEB_AUDIO_CONSTRAINT_AEC),
            &JsValue::TRUE,
        );
        let _: Result<bool, JsValue> = Reflect::set(
            audio_opts.as_ref(),
            &JsValue::from_str(WEB_AUDIO_CONSTRAINT_NS),
            &JsValue::TRUE,
        );
        let _: Result<bool, JsValue> = Reflect::set(
            audio_opts.as_ref(),
            &JsValue::from_str(WEB_AUDIO_CONSTRAINT_AGC),
            &JsValue::TRUE,
        );
        constraints.set_audio(audio_opts.as_ref());
        constraints.set_video(&JsValue::FALSE);
        let promise: Promise = match devices.get_user_media_with_constraints(&constraints) {
            Ok(p) => p,
            Err(err) => {
                on_ready(Err(format!(
                    "{} ({})",
                    t(loc, I18N_KEY_WEB_ERR_MIC_UNAVAILABLE),
                    js_error_to_string(&err)
                )));
                return;
            }
        };
        let stream_val: JsValue = match JsFuture::from(promise).await {
            Ok(v) => v,
            Err(err) => {
                on_ready(Err(format!(
                    "{} ({})",
                    t(loc, I18N_KEY_WEB_ERR_MIC_UNAVAILABLE),
                    js_error_to_string(&err)
                )));
                return;
            }
        };
        let Ok(stream): Result<MediaStream, JsValue> = stream_val.dyn_into::<MediaStream>() else {
            on_ready(Err(t(loc, I18N_KEY_WEB_ERR_MIC_UNAVAILABLE).to_string()));
            return;
        };
        let still_current: bool = WEB_MIC_METER_STATE.with(|slot: &RefCell<WebMicMeterState>| {
            slot.try_borrow()
                .map(|guard: Ref<'_, WebMicMeterState>| guard.generation == gen_id)
                .unwrap_or(false)
        });
        if !still_current {
            stop_browser_media_stream(&stream);
            return;
        }
        let ctx: AudioContext = match web_ensure_audio_context() {
            Ok(c) => c,
            Err(err) => {
                stop_browser_media_stream(&stream);
                on_ready(Err(err));
                return;
            }
        };
        let graph_res: Result<(MediaStreamAudioSourceNode, AnalyserNode), String> = (|| {
            let source: MediaStreamAudioSourceNode = ctx
                .create_media_stream_source(&stream)
                .map_err(|err: JsValue| js_error_to_string(&err))?;
            let analyser: AnalyserNode = web_create_analyser_node(&ctx)?;
            let analyser_node: &AudioNode = analyser.as_ref();
            let _: AudioNode = source
                .connect_with_audio_node(analyser_node)
                .map_err(|err: JsValue| js_error_to_string(&err))?;
            Ok((source, analyser))
        })();
        match graph_res {
            Ok((source, analyser)) => {
                WEB_MIC_METER_STATE.with(|slot: &RefCell<WebMicMeterState>| {
                    if let Ok(mut guard) = slot.try_borrow_mut()
                        && guard.generation == gen_id
                    {
                        guard.stream = Some(stream);
                        guard.source = Some(source);
                        guard.analyser = Some(analyser);
                    }
                });
                on_ready(Ok(()));
            }
            Err(err) => {
                stop_browser_media_stream(&stream);
                on_ready(Err(err));
            }
        }
    });
}

/// Stops the active browser microphone metering stream and disconnects its Web Audio nodes immediately.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_audio_stop_mic_meter() {
    WEB_MIC_METER_STATE.with(|slot: &RefCell<WebMicMeterState>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            guard.generation = guard.generation.saturating_add(1);
            if let Some(src) = guard.source.take() {
                let _: Result<(), JsValue> = src.disconnect();
            }
            if let Some(analyser) = guard.analyser.take() {
                let _: Result<(), JsValue> = analyser.disconnect();
            }
            if let Some(stream) = guard.stream.take() {
                stop_browser_media_stream(&stream);
            }
        }
    });
}

/// Polls the live 60fps browser audio meter (`rms`, 8 bands, and active source), prioritizing active TTS output (Web Audio `AnalyserNode` or `speechSynthesis` cadence) over microphone input so mic silence never overwrites TTS metering.
///
/// # Returns
///
/// - `WebAudioMeterSample` - Live RMS energy, 8-band spectrum, and source tag (`Tts`, `Mic`, or `Silent`).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
pub(crate) fn web_audio_poll_meter() -> WebAudioMeterSample {
    let tts_sample: Option<WebAudioMeterSample> =
        WEB_TTS_STATE.with(|slot: &RefCell<WebTtsRuntimeState>| {
            let Ok(mut guard) = slot.try_borrow_mut() else {
                return None;
            };
            if !guard.speaking {
                return None;
            }
            if let Some(analyser) = guard.tts_analyser.as_ref() {
                return Some(web_read_analyser_sample(
                    analyser,
                    VoiceAudioMeterSource::Tts,
                ));
            }
            if guard.synth_mode_active {
                let elapsed_ms: f64 = (web_perf_now_ms() - guard.synth_started_ms).max(0.0);
                if elapsed_ms > WEB_TTS_SYNTH_GRACE_MS
                    && let Some(win) = window()
                    && let Ok(synth) = win.speech_synthesis()
                    && !synth.speaking()
                    && !synth.pending()
                {
                    guard.speaking = false;
                    guard.synth_mode_active = false;
                    return None;
                }
                return Some(compute_synthetic_tts_cadence_sample(
                    elapsed_ms,
                    guard.synth_cadence_seed,
                ));
            }
            None
        });
    if let Some(sample) = tts_sample {
        return sample;
    }
    WEB_MIC_METER_STATE.with(|slot: &RefCell<WebMicMeterState>| {
        let Ok(guard) = slot.try_borrow() else {
            return WebAudioMeterSample::default();
        };
        if let Some(analyser) = guard.analyser.as_ref() {
            web_read_analyser_sample(analyser, VoiceAudioMeterSource::Mic)
        } else {
            WebAudioMeterSample::default()
        }
    })
}

/// Starts continuous browser Web Speech `SpeechRecognition` (`webkitSpeechRecognition` fallback) with explicit error diagnostics and instant TTS barge-in.
///
/// # Arguments
///
/// - `&str` - Preferred BCP-47 language tag (e.g. `"zh-CN"`, `"en-US"`, or empty/auto for browser default).
/// - `FInterim` - Callback invoked with live interim transcript previews.
/// - `FFinal` - Callback invoked with committed final utterance transcripts.
/// - `FError` - Callback invoked with actionable error diagnostics when speech recognition is unsupported or fails.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_speech_start_continuous_stt_with_error<FInterim, FFinal, FError>(
    language_hint: &str,
    on_interim: FInterim,
    on_final: FFinal,
    on_error: FError,
) where
    FInterim: Fn(String) + 'static,
    FFinal: Fn(String) + 'static,
    FError: Fn(String) + 'static,
{
    web_speech_stop_continuous_stt();
    let loc: AppLocale = current_ui_locale();
    let Some(win) = window() else {
        on_error(t(loc, I18N_KEY_WEB_ERR_NO_WINDOW).to_string());
        return;
    };
    let ctor_val: JsValue = Reflect::get(win.as_ref(), &JsValue::from_str("SpeechRecognition"))
        .ok()
        .filter(|v: &JsValue| v.is_function())
        .or_else(|| {
            Reflect::get(win.as_ref(), &JsValue::from_str("webkitSpeechRecognition"))
                .ok()
                .filter(|v: &JsValue| v.is_function())
        })
        .unwrap_or(JsValue::UNDEFINED);
    let Ok(ctor_fn): Result<Function, JsValue> = ctor_val.dyn_into::<Function>() else {
        on_error(t(loc, I18N_KEY_WEB_ERR_MIC_UNAVAILABLE).to_string());
        return;
    };
    let Ok(rec): Result<JsValue, JsValue> = Reflect::construct(&ctor_fn, &Array::new()) else {
        on_error(t(loc, I18N_KEY_WEB_ERR_MIC_UNAVAILABLE).to_string());
        return;
    };
    let _: Result<bool, JsValue> =
        Reflect::set(&rec, &JsValue::from_str("continuous"), &JsValue::TRUE);
    let _: Result<bool, JsValue> =
        Reflect::set(&rec, &JsValue::from_str("interimResults"), &JsValue::TRUE);
    let clean_lang: &str = language_hint.trim();
    if !clean_lang.is_empty() && !clean_lang.eq_ignore_ascii_case("auto") {
        let bcp47: &str = if clean_lang.eq_ignore_ascii_case(WEB_TTS_PREFIX_ZH) {
            WEB_TTS_LANG_ZH_CN
        } else if clean_lang.eq_ignore_ascii_case(WEB_TTS_PREFIX_EN) {
            WEB_TTS_LANG_EN_US
        } else {
            clean_lang
        };
        let _: Result<bool, JsValue> =
            Reflect::set(&rec, &JsValue::from_str("lang"), &JsValue::from_str(bcp47));
    }
    let gen_id: u64 = WEB_STT_STATE.with(|slot: &RefCell<WebSttRuntimeState>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            guard.generation = guard.generation.saturating_add(1);
            guard.active = true;
            guard.consecutive_errors = 0;
            guard.generation
        } else {
            0
        }
    });
    let on_error_rc: Rc<FError> = Rc::new(on_error);
    let on_error_cb_ref: Rc<FError> = Rc::clone(&on_error_rc);
    let on_error_end_ref: Rc<FError> = Rc::clone(&on_error_rc);
    let on_result_cb: Closure<dyn FnMut(JsValue)> = Closure::new(move |ev: JsValue| {
        WEB_STT_STATE.with(|slot: &RefCell<WebSttRuntimeState>| {
            if let Ok(mut guard) = slot.try_borrow_mut()
                && guard.generation == gen_id
            {
                guard.consecutive_errors = 0;
            }
        });
        let Ok(results): Result<JsValue, JsValue> =
            Reflect::get(&ev, &JsValue::from_str("results"))
        else {
            return;
        };
        let start_idx: u32 = Reflect::get(&ev, &JsValue::from_str("resultIndex"))
            .ok()
            .and_then(|v: JsValue| v.as_f64())
            .map(|n: f64| n.max(0.0) as u32)
            .unwrap_or(0);
        let len: u32 = Reflect::get(&results, &JsValue::from_str("length"))
            .ok()
            .and_then(|v: JsValue| v.as_f64())
            .map(|n: f64| n.max(0.0) as u32)
            .unwrap_or(0);
        let mut interim_buf: String = String::new();
        let mut final_buf: String = String::new();
        for idx in start_idx..len {
            let Ok(item): Result<JsValue, JsValue> = Reflect::get(&results, &JsValue::from(idx))
            else {
                continue;
            };
            let is_final: bool = Reflect::get(&item, &JsValue::from_str("isFinal"))
                .ok()
                .and_then(|v: JsValue| v.as_bool())
                .unwrap_or(false);
            let Ok(alt0): Result<JsValue, JsValue> = Reflect::get(&item, &JsValue::from(0_u32))
            else {
                continue;
            };
            let chunk: String = Reflect::get(&alt0, &JsValue::from_str("transcript"))
                .ok()
                .and_then(|v: JsValue| v.as_string())
                .unwrap_or_default();
            let trimmed: &str = chunk.trim();
            if trimmed.is_empty() {
                continue;
            }
            if is_final {
                if !final_buf.is_empty() {
                    final_buf.push(' ');
                }
                final_buf.push_str(trimmed);
            } else {
                if !interim_buf.is_empty() {
                    interim_buf.push(' ');
                }
                interim_buf.push_str(trimmed);
            }
        }
        if !interim_buf.is_empty() {
            on_interim(interim_buf);
        }
        if !final_buf.is_empty() {
            on_final(final_buf);
        }
    });
    let on_error_cb: Closure<dyn FnMut(JsValue)> = Closure::new(move |ev: JsValue| {
        let code: String = Reflect::get(&ev, &JsValue::from_str(WEB_PROP_ERROR))
            .ok()
            .and_then(|v: JsValue| v.as_string())
            .unwrap_or_default();
        let trimmed: &str = code.trim();
        if trimmed.is_empty()
            || trimmed == WEB_TTS_ERR_CANCELED
            || trimmed == WEB_TTS_ERR_INTERRUPTED
            || trimmed.starts_with("no-")
            || trimmed.starts_with("abo")
        {
            return;
        }
        let is_fatal: bool = trimmed.starts_with("not")
            || trimmed.starts_with("ser")
            || trimmed.starts_with("aud")
            || trimmed == WEB_SR_ERR_LANG_UNSUPPORTED;
        WEB_STT_STATE.with(|slot: &RefCell<WebSttRuntimeState>| {
            if let Ok(mut guard) = slot.try_borrow_mut()
                && guard.generation == gen_id
            {
                guard.consecutive_errors = guard.consecutive_errors.saturating_add(1);
                if is_fatal || guard.consecutive_errors >= WEB_STT_MAX_CONSECUTIVE_ERRORS {
                    guard.active = false;
                }
            }
        });
        let diag: String = format!(
            "{} ({trimmed})",
            t(current_ui_locale(), I18N_KEY_WEB_ERR_MIC_UNAVAILABLE)
        );
        (on_error_cb_ref)(diag);
    });
    let rec_restart: JsValue = rec.clone();
    let on_end_cb: Closure<dyn FnMut(JsValue)> = Closure::new(move |_ev: JsValue| {
        let should_restart: bool = WEB_STT_STATE.with(|slot: &RefCell<WebSttRuntimeState>| {
            slot.try_borrow()
                .map(|guard: Ref<'_, WebSttRuntimeState>| {
                    guard.active
                        && guard.generation == gen_id
                        && guard.consecutive_errors < WEB_STT_MAX_CONSECUTIVE_ERRORS
                })
                .unwrap_or(false)
        });
        if should_restart
            && let Ok(start_val) =
                Reflect::get(&rec_restart, &JsValue::from_str(WEB_SR_METHOD_START))
            && let Ok(start_fn) = start_val.dyn_into::<Function>()
            && let Err(err) = start_fn.call0(&rec_restart)
        {
            WEB_STT_STATE.with(|slot: &RefCell<WebSttRuntimeState>| {
                if let Ok(mut guard) = slot.try_borrow_mut()
                    && guard.generation == gen_id
                {
                    guard.consecutive_errors = guard.consecutive_errors.saturating_add(1);
                    if guard.consecutive_errors >= WEB_STT_MAX_CONSECUTIVE_ERRORS {
                        guard.active = false;
                    }
                }
            });
            let diag: String = format!(
                "{} ({})",
                t(current_ui_locale(), I18N_KEY_WEB_ERR_MIC_UNAVAILABLE),
                js_error_to_string(&err)
            );
            (on_error_end_ref)(diag);
        }
    });
    let _: Result<bool, JsValue> = Reflect::set(
        &rec,
        &JsValue::from_str("onresult"),
        on_result_cb.as_ref().unchecked_ref(),
    );
    let _: Result<bool, JsValue> = Reflect::set(
        &rec,
        &JsValue::from_str("onerror"),
        on_error_cb.as_ref().unchecked_ref(),
    );
    let _: Result<bool, JsValue> = Reflect::set(
        &rec,
        &JsValue::from_str("onend"),
        on_end_cb.as_ref().unchecked_ref(),
    );
    if let Ok(start_val) = Reflect::get(&rec, &JsValue::from_str(WEB_SR_METHOD_START))
        && let Ok(start_fn) = start_val.dyn_into::<Function>()
        && let Err(err) = start_fn.call0(&rec)
    {
        WEB_STT_STATE.with(|slot: &RefCell<WebSttRuntimeState>| {
            if let Ok(mut guard) = slot.try_borrow_mut()
                && guard.generation == gen_id
            {
                guard.active = false;
            }
        });
        let diag: String = format!(
            "{} ({})",
            t(current_ui_locale(), I18N_KEY_WEB_ERR_MIC_UNAVAILABLE),
            js_error_to_string(&err)
        );
        (on_error_rc)(diag);
        return;
    }
    WEB_STT_STATE.with(|slot: &RefCell<WebSttRuntimeState>| {
        if let Ok(mut guard) = slot.try_borrow_mut()
            && guard.generation == gen_id
        {
            guard.recognition = Some(rec);
            guard.on_result_cb = Some(on_result_cb);
            guard.on_error_cb = Some(on_error_cb);
            guard.on_end_cb = Some(on_end_cb);
        }
    });
}

/// Allocates the next non-zero monotonic request sequence number for dynamic UI `http_fetch` deduplication.
///
/// # Arguments
///
/// - `&AtomicU64` - Monotonic sequence counter.
///
/// # Returns
///
/// - `u64` - Strictly non-zero sequence number assigned to the new request.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
#[must_use]
pub(crate) fn web_dynamic_fetch_next_seq(counter: &AtomicU64) -> u64 {
    let raw: u64 = counter.fetch_add(1, Ordering::AcqRel).wrapping_add(1);
    if raw == 0 {
        counter.fetch_add(1, Ordering::AcqRel).wrapping_add(1)
    } else {
        raw
    }
}

/// Registers an active dynamic UI `http_fetch` request slot under `key`, returning any superseded `(prev_seq, prev_handle)` so the caller can abort the stale request.
///
/// # Arguments
///
/// - `&mut BTreeMap<String, (u64, T)>` - Active request map keyed by deduplication key.
/// - `String` - Deduplication key scoping overlapping fetches.
/// - `u64` - Monotonic sequence number assigned to the new request.
/// - `T` - Request cancellation handle (for example `Option<AbortController>`).
///
/// # Returns
///
/// - `Option<(u64, T)>` - Previously active `(seq, handle)` superseded by this request, if any.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
#[must_use]
pub(crate) fn web_dynamic_fetch_register_slot<T>(
    active: &mut BTreeMap<String, (u64, T)>,
    key: String,
    seq: u64,
    handle: T,
) -> Option<(u64, T)> {
    active.insert(key, (seq, handle))
}

/// Returns `true` while `seq` remains the latest registered request sequence for `key`.
///
/// # Arguments
///
/// - `&BTreeMap<String, (u64, T)>` - Active request map keyed by deduplication key.
/// - `&str` - Deduplication key identifying the request lane.
/// - `u64` - Candidate request sequence number.
///
/// # Returns
///
/// - `bool` - `true` when `seq` still matches the active slot for `key`.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
#[must_use]
pub(crate) fn web_dynamic_fetch_is_current<T>(
    active: &BTreeMap<String, (u64, T)>,
    key: &str,
    seq: u64,
) -> bool {
    active
        .get(key)
        .is_some_and(|(cur_seq, _): &(u64, T)| *cur_seq == seq)
}

/// Atomically claims completion for `seq` on `key`, removing the active slot and returning `true` only when no newer request has superseded it.
///
/// # Arguments
///
/// - `&mut BTreeMap<String, (u64, T)>` - Active request map keyed by deduplication key.
/// - `&str` - Deduplication key identifying the request lane.
/// - `u64` - Candidate request sequence number.
///
/// # Returns
///
/// - `bool` - `true` when `seq` was still current and removed; `false` when stale.
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
#[must_use]
pub(crate) fn web_dynamic_fetch_take_if_current<T>(
    active: &mut BTreeMap<String, (u64, T)>,
    key: &str,
    seq: u64,
) -> bool {
    if web_dynamic_fetch_is_current(active, key, seq) {
        let _: Option<(u64, T)> = active.remove(key);
        true
    } else {
        false
    }
}

/// Executes an asynchronous browser HTTP GET request for dynamic UI `http_fetch` effects, aborting any superseded in-flight request for the same key and dropping stale responses on the UI loop.
///
/// # Arguments
///
/// - `String` - Deduplication key scoping overlapping requests (falls back to `url` when empty).
/// - `String` - Validated `http://` or `https://` endpoint URL.
/// - `F` - Completion callback receiving `Ok(body_text)` or `Err(diagnostic)`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_fetch_dynamic_ui_http_get<F>(dedup_key: String, url: String, on_done: F)
where
    F: FnOnce(Result<String, String>) + 'static,
{
    let effective_key: String = if dedup_key.trim().is_empty() {
        url.clone()
    } else {
        dedup_key
    };
    let req_seq: u64 = web_dynamic_fetch_next_seq(&WEB_DYNAMIC_FETCH_SEQ);
    let abort_ctrl: Option<AbortController> = AbortController::new().ok();
    let superseded_ctrl: Option<AbortController> =
        WEB_DYNAMIC_FETCH_STATE.with(|slot: &RefCell<WebDynamicFetchState>| {
            slot.try_borrow_mut()
                .ok()
                .and_then(|mut guard: RefMut<'_, WebDynamicFetchState>| {
                    web_dynamic_fetch_register_slot(
                        &mut guard.active,
                        effective_key.clone(),
                        req_seq,
                        abort_ctrl.clone(),
                    )
                })
                .and_then(|(_, prev): (u64, Option<AbortController>)| prev)
        });
    if let Some(prev_ctrl) = superseded_ctrl {
        prev_ctrl.abort();
    }
    spawn_local(async move {
        let resp: Response = match web_fetch_response(
            WEB_DYNAMIC_FETCH_METHOD_GET,
            &url,
            &[],
            None,
            abort_ctrl.as_ref(),
        )
        .await
        {
            Ok(r) => r,
            Err(err) => {
                let still_current: bool =
                    WEB_DYNAMIC_FETCH_STATE.with(|slot: &RefCell<WebDynamicFetchState>| {
                        slot.try_borrow_mut()
                            .map(|mut guard: RefMut<'_, WebDynamicFetchState>| {
                                web_dynamic_fetch_take_if_current(
                                    &mut guard.active,
                                    &effective_key,
                                    req_seq,
                                )
                            })
                            .unwrap_or(false)
                    });
                if still_current {
                    on_done(Err(err));
                    Context::notify_frame_needed();
                }
                return;
            }
        };
        let still_active_before_body: bool =
            WEB_DYNAMIC_FETCH_STATE.with(|slot: &RefCell<WebDynamicFetchState>| {
                slot.try_borrow()
                    .map(|guard: Ref<'_, WebDynamicFetchState>| {
                        web_dynamic_fetch_is_current(&guard.active, &effective_key, req_seq)
                    })
                    .unwrap_or(false)
            });
        if !still_active_before_body {
            return;
        }
        let status: u16 = resp.status();
        let body: String = match web_response_text(&resp).await {
            Ok(text) => text,
            Err(err) => {
                let still_current: bool =
                    WEB_DYNAMIC_FETCH_STATE.with(|slot: &RefCell<WebDynamicFetchState>| {
                        slot.try_borrow_mut()
                            .map(|mut guard: RefMut<'_, WebDynamicFetchState>| {
                                web_dynamic_fetch_take_if_current(
                                    &mut guard.active,
                                    &effective_key,
                                    req_seq,
                                )
                            })
                            .unwrap_or(false)
                    });
                if still_current {
                    on_done(Err(err));
                    Context::notify_frame_needed();
                }
                return;
            }
        };
        let still_current: bool =
            WEB_DYNAMIC_FETCH_STATE.with(|slot: &RefCell<WebDynamicFetchState>| {
                slot.try_borrow_mut()
                    .map(|mut guard: RefMut<'_, WebDynamicFetchState>| {
                        web_dynamic_fetch_take_if_current(
                            &mut guard.active,
                            &effective_key,
                            req_seq,
                        )
                    })
                    .unwrap_or(false)
            });
        if !still_current {
            return;
        }
        if !(200..300).contains(&status) {
            let preview: String = body.chars().take(160).collect();
            on_done(Err(format!("HTTP {status}: {preview}")));
            Context::notify_frame_needed();
            return;
        }
        let bounded: String = if body.len() > WEB_DYNAMIC_FETCH_MAX_BYTES {
            let mut cut: usize = WEB_DYNAMIC_FETCH_MAX_BYTES;
            while cut > 0 && !body.is_char_boundary(cut) {
                cut -= 1;
            }
            body[..cut].to_string()
        } else {
            body
        };
        on_done(Ok(bounded));
        Context::notify_frame_needed();
    });
}

/// Stops any active browser Web Speech `SpeechRecognition` session immediately.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_speech_stop_continuous_stt() {
    WEB_STT_STATE.with(|slot: &RefCell<WebSttRuntimeState>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            guard.generation = guard.generation.saturating_add(1);
            guard.active = false;
            if let Some(rec) = guard.recognition.take()
                && let Ok(stop_val) = Reflect::get(&rec, &JsValue::from_str("stop"))
                && let Ok(stop_fn) = stop_val.dyn_into::<Function>()
            {
                let _: Result<JsValue, JsValue> = stop_fn.call0(&rec);
            }
            guard.on_result_cb = None;
            guard.on_error_cb = None;
            guard.on_end_cb = None;
        }
    });
}

/// Opens the browser `CacheStorage` bucket for offline Cohere Transcribe 2.0 Nano checkpoints when available.
///
/// # Returns
///
/// - `Option<JsValue>` - Open `Cache` instance or `None` when CacheStorage is unavailable.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
async fn web_cohere_open_cache() -> Option<JsValue> {
    let win: Window = window()?;
    let caches: JsValue = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_COHERE_PROP_CACHES))
        .ok()
        .filter(|v: &JsValue| !v.is_undefined() && !v.is_null())?;
    let open_fn: Function = Reflect::get(&caches, &JsValue::from_str(WEB_COHERE_PROP_OPEN))
        .ok()?
        .dyn_into::<Function>()
        .ok()?;
    let promise: Promise = open_fn
        .call1(&caches, &JsValue::from_str(WEB_COHERE_CACHE_NAME))
        .ok()?
        .dyn_into::<Promise>()
        .ok()?;
    JsFuture::from(promise)
        .await
        .ok()
        .filter(|v: &JsValue| !v.is_undefined() && !v.is_null())
}

/// Reads an HTTP `Response` body completely into bytes while reporting streaming byte progress.
///
/// # Arguments
///
/// - `&Response` - Successful browser HTTP response.
/// - `&F` - Progress callback receiving `(downloaded_bytes, optional_total_bytes)`.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Complete response bytes or streaming error.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
async fn web_cohere_read_response_bytes<F>(
    resp: &Response,
    on_progress: &F,
) -> Result<Vec<u8>, String>
where
    F: Fn(u64, Option<u64>),
{
    let total_opt: Option<u64> = resp
        .headers()
        .get(WEB_COHERE_HEADER_CONTENT_LENGTH)
        .ok()
        .flatten()
        .and_then(|s: String| s.trim().parse::<u64>().ok())
        .filter(|n: &u64| *n > 0);
    if let Some(body_stream) = resp.body()
        && let Ok(reader) = body_stream
            .get_reader()
            .dyn_into::<ReadableStreamDefaultReader>()
    {
        let mut out: Vec<u8> = match total_opt {
            Some(total) if total <= 700_000_000 => Vec::with_capacity(total as usize),
            _ => Vec::new(),
        };
        let mut last_reported: u64 = 0;
        loop {
            let next_val: JsValue = JsFuture::from(reader.read())
                .await
                .map_err(|err: JsValue| js_error_to_string(&err))?;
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
                let chunk_len: usize = arr.length() as usize;
                let prev_len: usize = out.len();
                out.resize(prev_len + chunk_len, 0);
                arr.copy_to(&mut out[prev_len..]);
                let cur: u64 = out.len() as u64;
                if cur.saturating_sub(last_reported) >= 262_144 {
                    last_reported = cur;
                    on_progress(cur, total_opt);
                }
            }
        }
        on_progress(out.len() as u64, total_opt);
        return Ok(out);
    }
    let ab_promise: Promise = resp
        .array_buffer()
        .map_err(|err: JsValue| js_error_to_string(&err))?;
    let ab_val: JsValue = JsFuture::from(ab_promise)
        .await
        .map_err(|err: JsValue| js_error_to_string(&err))?;
    let ab: ArrayBuffer = ab_val
        .dyn_into::<ArrayBuffer>()
        .map_err(|err: JsValue| js_error_to_string(&err))?;
    let arr: Uint8Array = Uint8Array::new(&ab);
    let mut out: Vec<u8> = vec![0; arr.length() as usize];
    arr.copy_to(&mut out);
    on_progress(out.len() as u64, total_opt);
    Ok(out)
}

/// Fetches (or loads from browser `CacheStorage` / bundled `./models/voice/` asset) a Cohere Transcribe 2.0 Nano GGUF checkpoint and loads it into the in-process WebAssembly engine.
///
/// # Arguments
///
/// - `String` - Catalog model identifier (`cohere-transcribe-2.0-nano` or `cohere-transcribe-2.0-nano-q8`).
/// - `String` - Catalog subdirectory (`cohere-transcribe-2.0-nano`).
/// - `String` - Checkpoint filename (`cohere-transcribe-2.0-nano-Q4_K_M.gguf`).
/// - `String` - Remote HTTPS download URL fallback.
/// - `FProg` - Live progress callback receiving formatted progress captions.
/// - `FDone` - Completion callback receiving `Ok(language_count)` or `Err(diagnostic)`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_cohere_download_and_load_model<FProg, FDone>(
    model_id: String,
    subdir: String,
    filename: String,
    download_url: String,
    on_progress: FProg,
    on_done: FDone,
) where
    FProg: Fn(String) + 'static,
    FDone: FnOnce(Result<usize, String>) + 'static,
{
    spawn_local(async move {
        let bundled_url: String = format!("{WEB_COHERE_BUNDLED_PREFIX}{subdir}/{filename}");
        let cache_opt: Option<JsValue> = web_cohere_open_cache().await;
        let mut cached_bytes: Option<Vec<u8>> = None;
        if let Some(cache) = cache_opt.as_ref()
            && let Ok(match_val) = Reflect::get(cache, &JsValue::from_str(WEB_COHERE_PROP_MATCH))
            && let Ok(match_fn) = match_val.dyn_into::<Function>()
            && let Ok(prom_val) = match_fn.call1(cache, &JsValue::from_str(&download_url))
            && let Ok(prom) = prom_val.dyn_into::<Promise>()
            && let Ok(hit_val) = JsFuture::from(prom).await
            && let Ok(hit_resp) = hit_val.dyn_into::<Response>()
            && let Ok(bytes) =
                web_cohere_read_response_bytes(&hit_resp, &|_: u64, _: Option<u64>| {}).await
            && bytes.starts_with(&WEB_COHERE_GGUF_MAGIC)
        {
            cached_bytes = Some(bytes);
        }
        let weights_bytes: Vec<u8> = if let Some(bytes) = cached_bytes {
            bytes
        } else {
            let bundled_resp: Option<Response> =
                match web_fetch_response(WEB_HTTP_GET, &bundled_url, &[], None, None).await {
                    Ok(resp) if resp.ok() => Some(resp),
                    _ => None,
                };
            let chosen_resp: Response = if let Some(resp) = bundled_resp {
                resp
            } else {
                match web_fetch_response(WEB_HTTP_GET, &download_url, &[], None, None).await {
                    Ok(resp) if resp.ok() => resp,
                    Ok(resp) => {
                        on_done(Err(format!(
                            "HTTP {} fetching {download_url}",
                            resp.status()
                        )));
                        Context::notify_frame_needed();
                        return;
                    }
                    Err(err) => {
                        on_done(Err(err));
                        Context::notify_frame_needed();
                        return;
                    }
                }
            };
            let bytes: Vec<u8> = match web_cohere_read_response_bytes(
                &chosen_resp,
                &|done: u64, total: Option<u64>| {
                    let done_mb: f64 = (done as f64) / 1_048_576.0;
                    let caption: String = match total {
                        Some(tot) if tot > 0 => {
                            let tot_mb: f64 = (tot as f64) / 1_048_576.0;
                            let pct: f64 = ((done as f64) * 100.0 / (tot as f64)).min(100.0);
                            format!("{done_mb:.1} / {tot_mb:.1} MB ({pct:.0}%)")
                        }
                        _ => format!("{done_mb:.1} MB"),
                    };
                    on_progress(caption);
                    Context::notify_frame_needed();
                },
            )
            .await
            {
                Ok(b) => b,
                Err(err) => {
                    on_done(Err(err));
                    Context::notify_frame_needed();
                    return;
                }
            };
            if !bytes.starts_with(&WEB_COHERE_GGUF_MAGIC) {
                on_done(Err(WEB_COHERE_ERR_INVALID_GGUF.to_string()));
                Context::notify_frame_needed();
                return;
            }
            if let Some(cache) = cache_opt.as_ref()
                && let Some(win) = window()
                && let Ok(resp_ctor_val) =
                    Reflect::get(win.as_ref(), &JsValue::from_str(WEB_COHERE_PROP_RESPONSE))
                && let Ok(resp_ctor) = resp_ctor_val.dyn_into::<Function>()
            {
                let u8_arr: Uint8Array = Uint8Array::from(bytes.as_slice());
                let ctor_args: Array = Array::of1(u8_arr.as_ref());
                if let Ok(resp_obj) = Reflect::construct(&resp_ctor, &ctor_args)
                    && let Ok(put_val) =
                        Reflect::get(cache, &JsValue::from_str(WEB_COHERE_PROP_PUT))
                    && let Ok(put_fn) = put_val.dyn_into::<Function>()
                    && let Ok(put_prom_val) =
                        put_fn.call2(cache, &JsValue::from_str(&download_url), &resp_obj)
                    && let Ok(put_prom) = put_prom_val.dyn_into::<Promise>()
                {
                    let _: Result<JsValue, JsValue> = JsFuture::from(put_prom).await;
                }
            }
            bytes
        };
        on_progress(WEB_COHERE_PROGRESS_LOADING.to_string());
        Context::notify_frame_needed();
        let outcome: Result<usize, String> =
            LocalSttModel::load_cached_bytes(&model_id, &weights_bytes)
                .map(|model: Arc<LocalSttModel>| model.supported_languages().len());
        on_done(outcome);
        Context::notify_frame_needed();
    });
}

/// Starts browser `MediaRecorder` microphone capture for offline in-browser Cohere Transcribe 2.0 Nano dictation.
///
/// # Arguments
///
/// - `FReady` - Callback invoked with `Ok(())` when recording starts or `Err(diagnostic)` on failure.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_cohere_start_mic_dictation<FReady>(on_ready: FReady)
where
    FReady: FnOnce(Result<(), String>) + 'static,
{
    web_cohere_cancel_mic_dictation();
    let gen_id: u64 = WEB_COHERE_MIC_STATE.with(|slot: &RefCell<WebCohereMicState>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            guard.generation = guard.generation.saturating_add(1);
            guard.active = true;
            guard.chunks.borrow_mut().clear();
            guard.generation
        } else {
            0
        }
    });
    spawn_local(async move {
        let loc: AppLocale = current_ui_locale();
        let Some(win) = window() else {
            on_ready(Err(t(loc, I18N_KEY_WEB_ERR_NO_WINDOW).to_string()));
            return;
        };
        let Ok(rec_ctor_val): Result<JsValue, JsValue> = Reflect::get(
            win.as_ref(),
            &JsValue::from_str(WEB_COHERE_PROP_MEDIA_RECORDER),
        ) else {
            on_ready(Err(WEB_COHERE_ERR_NO_RECORDER.to_string()));
            return;
        };
        let Ok(rec_ctor): Result<Function, JsValue> = rec_ctor_val.dyn_into::<Function>() else {
            on_ready(Err(WEB_COHERE_ERR_NO_RECORDER.to_string()));
            return;
        };
        let nav: Navigator = win.navigator();
        let Ok(devices): Result<MediaDevices, JsValue> = nav.media_devices() else {
            on_ready(Err(t(loc, I18N_KEY_WEB_ERR_MIC_UNAVAILABLE).to_string()));
            return;
        };
        let constraints: MediaStreamConstraints = MediaStreamConstraints::new();
        constraints.set_audio(&JsValue::TRUE);
        constraints.set_video(&JsValue::FALSE);
        let promise: Promise = match devices.get_user_media_with_constraints(&constraints) {
            Ok(p) => p,
            Err(err) => {
                on_ready(Err(js_error_to_string(&err)));
                return;
            }
        };
        let stream_val: JsValue = match JsFuture::from(promise).await {
            Ok(v) => v,
            Err(err) => {
                on_ready(Err(js_error_to_string(&err)));
                return;
            }
        };
        let Ok(stream): Result<MediaStream, JsValue> = stream_val.dyn_into::<MediaStream>() else {
            on_ready(Err(t(loc, I18N_KEY_WEB_ERR_MIC_UNAVAILABLE).to_string()));
            return;
        };
        let still_current: bool = WEB_COHERE_MIC_STATE.with(|slot: &RefCell<WebCohereMicState>| {
            slot.try_borrow()
                .map(|guard: Ref<'_, WebCohereMicState>| guard.active && guard.generation == gen_id)
                .unwrap_or(false)
        });
        if !still_current {
            stop_browser_media_stream(&stream);
            return;
        }
        let args: Array = Array::of1(stream.as_ref());
        let Ok(recorder): Result<JsValue, JsValue> = Reflect::construct(&rec_ctor, &args) else {
            stop_browser_media_stream(&stream);
            on_ready(Err(WEB_COHERE_ERR_NO_RECORDER.to_string()));
            return;
        };
        let chunks_rc: Rc<RefCell<Vec<Blob>>> =
            WEB_COHERE_MIC_STATE.with(|slot: &RefCell<WebCohereMicState>| {
                slot.try_borrow()
                    .map(|guard: Ref<'_, WebCohereMicState>| Rc::clone(&guard.chunks))
                    .unwrap_or_else(|_| Rc::new(RefCell::new(Vec::new())))
            });
        let chunks_for_cb: Rc<RefCell<Vec<Blob>>> = Rc::clone(&chunks_rc);
        let on_data_cb: Closure<dyn FnMut(JsValue)> = Closure::new(move |ev: JsValue| {
            if let Ok(data_val) = Reflect::get(&ev, &JsValue::from_str(WEB_COHERE_PROP_DATA))
                && let Ok(blob) = data_val.dyn_into::<Blob>()
                && blob.size() > 0.0
            {
                chunks_for_cb.borrow_mut().push(blob);
            }
        });
        let _: Result<bool, JsValue> = Reflect::set(
            &recorder,
            &JsValue::from_str(WEB_COHERE_PROP_ONDATA),
            on_data_cb.as_ref(),
        );
        let start_res: Result<JsValue, JsValue> =
            Reflect::get(&recorder, &JsValue::from_str(WEB_COHERE_PROP_START))
                .and_then(|v: JsValue| v.dyn_into::<Function>())
                .and_then(|start_fn: Function| start_fn.call0(&recorder));
        if let Err(err) = start_res {
            stop_browser_media_stream(&stream);
            on_ready(Err(js_error_to_string(&err)));
            return;
        }
        WEB_COHERE_MIC_STATE.with(|slot: &RefCell<WebCohereMicState>| {
            if let Ok(mut guard) = slot.try_borrow_mut()
                && guard.generation == gen_id
            {
                guard.stream = Some(stream);
                guard.recorder = Some(recorder);
                guard.on_data_cb = Some(on_data_cb);
            }
        });
        on_ready(Ok(()));
        Context::notify_frame_needed();
    });
}

/// Cancels any active browser `MediaRecorder` dictation session without running inference.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_cohere_cancel_mic_dictation() {
    WEB_COHERE_MIC_STATE.with(|slot: &RefCell<WebCohereMicState>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            guard.generation = guard.generation.saturating_add(1);
            guard.active = false;
            if let Some(rec) = guard.recorder.take()
                && let Ok(stop_val) = Reflect::get(&rec, &JsValue::from_str(WEB_COHERE_PROP_STOP))
                && let Ok(stop_fn) = stop_val.dyn_into::<Function>()
            {
                let _: Result<JsValue, JsValue> = stop_fn.call0(&rec);
            }
            if let Some(stream) = guard.stream.take() {
                stop_browser_media_stream(&stream);
            }
            guard.chunks.borrow_mut().clear();
            guard.on_data_cb = None;
            guard.on_stop_cb = None;
        }
    });
}

/// Stops active browser microphone dictation, decodes PCM via Web Audio `AudioContext`, resamples to 16 kHz, and transcribes offline using built-in Cohere Transcribe 2.0 Nano.
///
/// # Arguments
///
/// - `String` - Preferred language hint (`"auto"`, `"zh"`, `"en"`, etc.).
/// - `FDone` - Completion callback receiving `Ok(transcript)` or `Err(diagnostic)`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_cohere_stop_mic_dictation_and_transcribe<FDone>(
    language_hint: String,
    on_done: FDone,
) where
    FDone: FnOnce(Result<String, String>) + 'static,
{
    let maybe_rec: Option<WebCohereStoppedMic> =
        WEB_COHERE_MIC_STATE.with(|slot: &RefCell<WebCohereMicState>| {
            let Ok(mut guard) = slot.try_borrow_mut() else {
                return None;
            };
            guard.active = false;
            let recorder: JsValue = guard.recorder.take()?;
            let stream: Option<MediaStream> = guard.stream.take();
            let chunks: Rc<RefCell<Vec<Blob>>> = Rc::clone(&guard.chunks);
            Some(WebCohereStoppedMic {
                recorder,
                stream,
                chunks,
            })
        });
    let Some(stopped) = maybe_rec else {
        on_done(Err(WEB_COHERE_ERR_EMPTY_AUDIO.to_string()));
        return;
    };
    let WebCohereStoppedMic {
        recorder,
        stream: stream_opt,
        chunks: chunks_rc,
    } = stopped;
    let on_done_slot: Rc<RefCell<Option<FDone>>> = Rc::new(RefCell::new(Some(on_done)));
    let on_stop_cb: Closure<dyn FnMut(JsValue)> = Closure::new(move |_: JsValue| {
        if let Some(stream) = stream_opt.as_ref() {
            stop_browser_media_stream(stream);
        }
        let collected: Vec<Blob> = chunks_rc.borrow_mut().drain(..).collect();
        let lang_clone: String = language_hint.clone();
        let done_slot: Rc<RefCell<Option<FDone>>> = Rc::clone(&on_done_slot);
        spawn_local(async move {
            let res: Result<String, String> = async {
                if collected.is_empty() {
                    return Err(WEB_COHERE_ERR_EMPTY_AUDIO.to_string());
                }
                let parts: Array = Array::new();
                for blob in collected.iter() {
                    let _: u32 = parts.push(blob.as_ref());
                }
                let merged: Blob = Blob::new_with_blob_sequence(parts.as_ref())
                    .map_err(|err: JsValue| js_error_to_string(&err))?;
                let ab_fn: Function = Reflect::get(
                    merged.as_ref(),
                    &JsValue::from_str(WEB_COHERE_PROP_ARRAY_BUFFER),
                )
                .map_err(|err: JsValue| js_error_to_string(&err))?
                .dyn_into::<Function>()
                .map_err(|err: JsValue| js_error_to_string(&err))?;
                let ab_prom: Promise = ab_fn
                    .call0(merged.as_ref())
                    .map_err(|err: JsValue| js_error_to_string(&err))?
                    .dyn_into::<Promise>()
                    .map_err(|err: JsValue| js_error_to_string(&err))?;
                let ab_val: JsValue = JsFuture::from(ab_prom)
                    .await
                    .map_err(|err: JsValue| js_error_to_string(&err))?;
                let array_buf: ArrayBuffer = ab_val
                    .dyn_into::<ArrayBuffer>()
                    .map_err(|err: JsValue| js_error_to_string(&err))?;
                let ctx: AudioContext = web_ensure_audio_context()?;
                let decode_prom: Promise = ctx
                    .decode_audio_data(&array_buf)
                    .map_err(|err: JsValue| js_error_to_string(&err))?;
                let decoded_val: JsValue = JsFuture::from(decode_prom)
                    .await
                    .map_err(|err: JsValue| js_error_to_string(&err))?;
                let audio_buf: AudioBuffer = decoded_val
                    .dyn_into::<AudioBuffer>()
                    .map_err(|err: JsValue| js_error_to_string(&err))?;
                let mono: Vec<f32> = audio_buf
                    .get_channel_data(0)
                    .map_err(|err: JsValue| js_error_to_string(&err))?;
                let src_rate: u32 = audio_buf.sample_rate().round().max(1.0) as u32;
                let pcm16k: Vec<f32> =
                    LocalSttModel::resample_mono_linear(&mono, src_rate, WEB_COHERE_SAMPLE_RATE_HZ);
                let stt_opts: LocalSttOptions =
                    LocalSttOptions::new(lang_clone, SttTranscriptStyle::Clean);
                LocalSttModel::transcribe_cached_pcm(&pcm16k, &stt_opts)
            }
            .await;
            if let Some(cb) = done_slot.borrow_mut().take() {
                cb(res);
            }
            Context::notify_frame_needed();
        });
    });
    let _: Result<bool, JsValue> = Reflect::set(
        &recorder,
        &JsValue::from_str(WEB_COHERE_PROP_ONSTOP),
        on_stop_cb.as_ref(),
    );
    WEB_COHERE_MIC_STATE.with(|slot: &RefCell<WebCohereMicState>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            guard.on_stop_cb = Some(on_stop_cb);
        }
    });
    if let Ok(stop_val) = Reflect::get(&recorder, &JsValue::from_str(WEB_COHERE_PROP_STOP))
        && let Ok(stop_fn) = stop_val.dyn_into::<Function>()
    {
        let _: Result<JsValue, JsValue> = stop_fn.call0(&recorder);
    }
}

/// Loads persisted distributed signaling network memberships from browser `localStorage`.
///
/// # Returns
///
/// - `SignalNetworkStore` - Restored store or an empty default store when unavailable.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
pub(crate) fn web_load_signal_network_store() -> SignalNetworkStore {
    let Some(raw) = web_storage_get(WEB_STORAGE_KEY_SIGNAL_NETWORKS) else {
        return SignalNetworkStore::default();
    };
    from_str::<SignalNetworkStore>(&raw).unwrap_or_default()
}

/// Persists distributed signaling network memberships into browser `localStorage`.
///
/// # Arguments
///
/// - `&SignalNetworkStore` - Updated network store to serialize.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_save_signal_network_store(store: &SignalNetworkStore) {
    if let Ok(json_text) = to_string(store) {
        let _: Result<(), String> = web_storage_set(WEB_STORAGE_KEY_SIGNAL_NETWORKS, &json_text);
    }
}

/// Closes any active browser signaling `WebSocket` session cleanly and invalidates stale callbacks.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_signal_disconnect() {
    WEB_SIGNAL_WS_STATE.with(|slot: &RefCell<WebSignalWsState>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            guard.generation = guard.generation.wrapping_add(1);
            if let Some(ws) = guard.socket.take() {
                ws.set_onopen(None);
                ws.set_onmessage(None);
                ws.set_onerror(None);
                ws.set_onclose(None);
                let _: Result<(), JsValue> = ws.close();
            }
            guard.on_open_cb = None;
            guard.on_message_cb = None;
            guard.on_error_cb = None;
            guard.on_close_cb = None;
        }
    });
}

/// Sends one serialized `SignalClientMessage` JSON frame over the active browser signaling `WebSocket`.
///
/// # Arguments
///
/// - `&SignalClientMessage` - Outgoing protocol frame to serialize and transmit.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` when queued on an open browser socket or error diagnostic.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_signal_send_message(msg: &SignalClientMessage) -> Result<(), String> {
    let payload: String = to_string(msg).map_err(|err: Error| err.to_string())?;
    WEB_SIGNAL_WS_STATE.with(|slot: &RefCell<WebSignalWsState>| {
        let Ok(guard) = slot.try_borrow() else {
            return Err(WEB_SIGNAL_ERR_NOT_OPEN.to_string());
        };
        let Some(ws) = guard.socket.as_ref() else {
            return Err(WEB_SIGNAL_ERR_NOT_OPEN.to_string());
        };
        if ws.ready_state() != WebSocket::OPEN {
            return Err(WEB_SIGNAL_ERR_NOT_OPEN.to_string());
        }
        ws.send_with_str(&payload)
            .map_err(|err: JsValue| js_error_to_string(&err))
    })
}

/// Connects a browser `WebSocket` to `ws_url`, transmits `initial_msg` on open, and feeds incoming frames into `state`.
///
/// # Arguments
///
/// - `AgentClientState` - Reactive client state receiving decoded `SignalServerMessage` frames.
/// - `&str` - Resolved `ws://` or `wss://` signaling WebSocket endpoint URL.
/// - `SignalClientMessage` - Initial handshake message (`CreateNetwork`, `JoinNetwork`, or `Auth`).
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` once the browser WebSocket connection starts, or creation error.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_signal_connect_and_send(
    state: AgentClientState,
    ws_url: &str,
    initial_msg: SignalClientMessage,
) -> Result<(), String> {
    web_signal_disconnect();
    let initial_payload: String = to_string(&initial_msg).map_err(|err: Error| err.to_string())?;
    let ws: WebSocket = WebSocket::new(ws_url).map_err(|err: JsValue| {
        format!(
            "{WEB_SIGNAL_ERR_CONNECT_FAILED}: {}",
            js_error_to_string(&err)
        )
    })?;
    let ws_gen: u64 = WEB_SIGNAL_WS_STATE.with(|slot: &RefCell<WebSignalWsState>| {
        slot.try_borrow_mut()
            .map(|mut guard: RefMut<'_, WebSignalWsState>| {
                guard.generation = guard.generation.wrapping_add(1);
                guard.generation
            })
            .unwrap_or(0)
    });
    let ws_open: WebSocket = ws.clone();
    let st_open: AgentClientState = state.clone();
    let on_open_cb: Closure<dyn FnMut(JsValue)> = Closure::new(move |_: JsValue| {
        let is_current: bool = WEB_SIGNAL_WS_STATE.with(|slot: &RefCell<WebSignalWsState>| {
            slot.try_borrow()
                .map(|g: Ref<'_, WebSignalWsState>| g.generation == ws_gen)
                .unwrap_or(false)
        });
        if !is_current {
            return;
        }
        if let Err(err) = ws_open.send_with_str(&initial_payload) {
            st_open.on_signal_transport_error(js_error_to_string(&err));
        }
        Context::notify_frame_needed();
    });
    let st_msg: AgentClientState = state.clone();
    let on_message_cb: Closure<dyn FnMut(MessageEvent)> =
        Closure::new(move |event: MessageEvent| {
            let is_current: bool = WEB_SIGNAL_WS_STATE.with(|slot: &RefCell<WebSignalWsState>| {
                slot.try_borrow()
                    .map(|g: Ref<'_, WebSignalWsState>| g.generation == ws_gen)
                    .unwrap_or(false)
            });
            if !is_current {
                return;
            }
            if let Some(raw_text) = event.data().as_string()
                && let Ok(server_msg) = from_str::<SignalServerMessage>(&raw_text)
            {
                st_msg.apply_signal_server_message(server_msg);
                Context::notify_frame_needed();
            }
        });
    let st_err: AgentClientState = state.clone();
    let on_error_cb: Closure<dyn FnMut(ErrorEvent)> = Closure::new(move |_: ErrorEvent| {
        let is_current: bool = WEB_SIGNAL_WS_STATE.with(|slot: &RefCell<WebSignalWsState>| {
            slot.try_borrow()
                .map(|g: Ref<'_, WebSignalWsState>| g.generation == ws_gen)
                .unwrap_or(false)
        });
        if !is_current {
            return;
        }
        st_err.on_signal_transport_error(WEB_SIGNAL_ERR_SOCKET.to_string());
        Context::notify_frame_needed();
    });
    let st_close: AgentClientState = state;
    let on_close_cb: Closure<dyn FnMut(CloseEvent)> = Closure::new(move |_: CloseEvent| {
        let is_current: bool = WEB_SIGNAL_WS_STATE.with(|slot: &RefCell<WebSignalWsState>| {
            slot.try_borrow()
                .map(|g: Ref<'_, WebSignalWsState>| g.generation == ws_gen)
                .unwrap_or(false)
        });
        if !is_current {
            return;
        }
        st_close.on_signal_disconnected(WEB_SIGNAL_CLOSED_NOTICE.to_string());
        Context::notify_frame_needed();
    });
    ws.set_onopen(Some(on_open_cb.as_ref().unchecked_ref()));
    ws.set_onmessage(Some(on_message_cb.as_ref().unchecked_ref()));
    ws.set_onerror(Some(on_error_cb.as_ref().unchecked_ref()));
    ws.set_onclose(Some(on_close_cb.as_ref().unchecked_ref()));
    WEB_SIGNAL_WS_STATE.with(|slot: &RefCell<WebSignalWsState>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            guard.socket = Some(ws);
            guard.on_open_cb = Some(on_open_cb);
            guard.on_message_cb = Some(on_message_cb);
            guard.on_error_cb = Some(on_error_cb);
            guard.on_close_cb = Some(on_close_cb);
        }
    });
    Ok(())
}

/// Probes a distributed signaling server's `/api/signal/v1/health` endpoint asynchronously over browser `fetch()` without blocking the UI thread.
///
/// # Arguments
///
/// - `AgentClientState` - Reactive client state updated with the decoded health snapshot or diagnostic.
/// - `String` - Normalized signaling server base URL (`http://` or `https://`).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_signal_probe_health_async(state: AgentClientState, server_url: String) {
    spawn_local(async move {
        let url: String = format!(
            "{}{SIGNAL_HEALTH_HTTP_PATH}",
            server_url.trim_end_matches('/')
        );
        let outcome: Result<SignalHealthResponse, String> =
            match web_fetch_response(WEB_HTTP_GET, &url, &[], None, None).await {
                Ok(resp) => {
                    let status: u16 = resp.status();
                    let body: String = web_response_text(&resp).await.unwrap_or_default();
                    if !(200..300).contains(&status) {
                        Err(format!("HTTP {status} from `{url}`: {body}"))
                    } else {
                        from_str::<SignalHealthResponse>(&body).map_err(|err: Error| {
                            format!("invalid health JSON from `{url}`: {err}")
                        })
                    }
                }
                Err(err_msg) => Err(err_msg),
            };
        state.apply_signal_health_probe_result(&server_url, outcome);
    });
}
