use super::*;

/// Returns the cross-platform open-source local and OpenAI-compatible TTS and STT model catalog (zero OS speech dependencies).
///
/// # Returns
///
/// - `Vec<BuiltInVoiceModelSpec>` - Ordered catalog of 6 TTS models and 5 STT models.
#[must_use]
pub(crate) fn builtin_voice_model_catalog() -> Vec<BuiltInVoiceModelSpec> {
    let mut breeze2: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_BREEZE2_TW.to_string(),
        VOICE_NAME_BREEZE2_TW.to_string(),
        VoiceModelKind::Tts,
        VoiceBackendKind::Tts(TtsBackendKind::LocalNeuralModel),
        vec![VOICE_LANG_ZH_TW.to_string(), VOICE_LANG_ZH_CN.to_string()],
        VOICE_SIZE_BREEZE2_TW.to_string(),
        VOICE_DESC_BREEZE2_TW.to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = breeze2
        .set_download_url(VOICE_URL_BREEZE2_MODEL.to_string())
        .set_filename(VOICE_FILE_BREEZE2_MODEL.to_string());
    let mut kokoro: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_KOKORO_V1.to_string(),
        VOICE_NAME_KOKORO_V1.to_string(),
        VoiceModelKind::Tts,
        VoiceBackendKind::Tts(TtsBackendKind::LocalNeuralModel),
        vec![
            VOICE_LANG_ZH_CN.to_string(),
            VOICE_LANG_EN_US.to_string(),
            VOICE_LANG_JA_JP.to_string(),
        ],
        VOICE_SIZE_KOKORO_V1.to_string(),
        VOICE_DESC_KOKORO_V1.to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = kokoro
        .set_download_url(VOICE_URL_KOKORO_V1.to_string())
        .set_filename(VOICE_FILE_KOKORO_V1.to_string());
    let mut piper_zh: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_PIPER_ZH.to_string(),
        VOICE_NAME_PIPER_ZH.to_string(),
        VoiceModelKind::Tts,
        VoiceBackendKind::Tts(TtsBackendKind::LocalNeuralModel),
        vec![VOICE_LANG_ZH_CN.to_string()],
        VOICE_SIZE_PIPER_ZH.to_string(),
        VOICE_DESC_PIPER_ZH.to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = piper_zh
        .set_download_url(VOICE_URL_PIPER_ZH.to_string())
        .set_filename(VOICE_FILE_PIPER_ZH.to_string());
    let mut piper_en: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_PIPER_EN.to_string(),
        VOICE_NAME_PIPER_EN.to_string(),
        VoiceModelKind::Tts,
        VoiceBackendKind::Tts(TtsBackendKind::LocalNeuralModel),
        vec![VOICE_LANG_EN_US.to_string()],
        VOICE_SIZE_PIPER_EN.to_string(),
        VOICE_DESC_PIPER_EN.to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = piper_en
        .set_download_url(VOICE_URL_PIPER_EN.to_string())
        .set_filename(VOICE_FILE_PIPER_EN.to_string());
    let mut matcha: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_MATCHA_ZH_EN.to_string(),
        VOICE_NAME_MATCHA_ZH_EN.to_string(),
        VoiceModelKind::Tts,
        VoiceBackendKind::Tts(TtsBackendKind::LocalNeuralModel),
        vec![VOICE_LANG_ZH_CN.to_string(), VOICE_LANG_EN_US.to_string()],
        VOICE_SIZE_MATCHA_ZH_EN.to_string(),
        VOICE_DESC_MATCHA_ZH_EN.to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = matcha
        .set_download_url(VOICE_URL_MATCHA_ZH_EN.to_string())
        .set_filename(VOICE_FILE_MATCHA_ZH_EN.to_string());
    let api_tts: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_API_TTS.to_string(),
        VOICE_NAME_API_TTS.to_string(),
        VoiceModelKind::Tts,
        VoiceBackendKind::Tts(TtsBackendKind::OpenAiCompatible),
        vec![
            VOICE_LANG_AUTO.to_string(),
            VOICE_LANG_ZH_CN.to_string(),
            VOICE_LANG_EN_US.to_string(),
        ],
        VOICE_SIZE_CLOUD_API.to_string(),
        VOICE_DESC_API_TTS.to_string(),
    );
    let mut system_native_tts: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_SYSTEM_NATIVE.to_string(),
        VOICE_NAME_SYSTEM_NATIVE.to_string(),
        VoiceModelKind::Tts,
        VoiceBackendKind::Tts(TtsBackendKind::BuiltInOs),
        vec![
            VOICE_LANG_AUTO.to_string(),
            VOICE_LANG_ZH_CN.to_string(),
            VOICE_LANG_ZH_TW.to_string(),
            VOICE_LANG_EN_US.to_string(),
        ],
        VOICE_SIZE_SYSTEM_NATIVE.to_string(),
        VOICE_DESC_SYSTEM_NATIVE.to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = system_native_tts.set_is_os_builtin(true);
    let mut sensevoice: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_SENSEVOICE_SMALL.to_string(),
        VOICE_NAME_SENSEVOICE_SMALL.to_string(),
        VoiceModelKind::Stt,
        VoiceBackendKind::Stt(SttBackendKind::LocalOnnxModel),
        vec![
            VOICE_LANG_ZH_CN.to_string(),
            VOICE_LANG_EN_US.to_string(),
            VOICE_LANG_JA_JP.to_string(),
            VOICE_LANG_YUE.to_string(),
        ],
        VOICE_SIZE_SENSEVOICE_SMALL.to_string(),
        VOICE_DESC_SENSEVOICE_SMALL.to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = sensevoice
        .set_download_url(VOICE_URL_SENSEVOICE_SMALL.to_string())
        .set_filename(VOICE_FILE_SENSEVOICE_SMALL.to_string());
    let mut whisper_tiny: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_WHISPER_TINY.to_string(),
        VOICE_NAME_WHISPER_TINY.to_string(),
        VoiceModelKind::Stt,
        VoiceBackendKind::Stt(SttBackendKind::LocalWhisperModel),
        vec![
            VOICE_LANG_AUTO.to_string(),
            VOICE_LANG_ZH_CN.to_string(),
            VOICE_LANG_EN_US.to_string(),
        ],
        VOICE_SIZE_WHISPER_TINY.to_string(),
        VOICE_DESC_WHISPER_TINY.to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = whisper_tiny
        .set_download_url(VOICE_URL_WHISPER_TINY.to_string())
        .set_filename(VOICE_FILE_WHISPER_TINY.to_string());
    let mut whisper_base: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_WHISPER_BASE.to_string(),
        VOICE_NAME_WHISPER_BASE.to_string(),
        VoiceModelKind::Stt,
        VoiceBackendKind::Stt(SttBackendKind::LocalWhisperModel),
        vec![
            VOICE_LANG_AUTO.to_string(),
            VOICE_LANG_ZH_CN.to_string(),
            VOICE_LANG_EN_US.to_string(),
        ],
        VOICE_SIZE_WHISPER_BASE.to_string(),
        VOICE_DESC_WHISPER_BASE.to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = whisper_base
        .set_download_url(VOICE_URL_WHISPER_BASE.to_string())
        .set_filename(VOICE_FILE_WHISPER_BASE.to_string());
    let mut whisper_small: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_WHISPER_SMALL.to_string(),
        VOICE_NAME_WHISPER_SMALL.to_string(),
        VoiceModelKind::Stt,
        VoiceBackendKind::Stt(SttBackendKind::LocalWhisperModel),
        vec![
            VOICE_LANG_AUTO.to_string(),
            VOICE_LANG_ZH_CN.to_string(),
            VOICE_LANG_EN_US.to_string(),
        ],
        VOICE_SIZE_WHISPER_SMALL.to_string(),
        VOICE_DESC_WHISPER_SMALL.to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = whisper_small
        .set_download_url(VOICE_URL_WHISPER_SMALL.to_string())
        .set_filename(VOICE_FILE_WHISPER_SMALL.to_string());
    let api_stt: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_API_STT.to_string(),
        VOICE_NAME_API_STT.to_string(),
        VoiceModelKind::Stt,
        VoiceBackendKind::Stt(SttBackendKind::OpenAiCompatible),
        vec![
            VOICE_LANG_AUTO.to_string(),
            VOICE_LANG_ZH_CN.to_string(),
            VOICE_LANG_EN_US.to_string(),
        ],
        VOICE_SIZE_CLOUD_API.to_string(),
        VOICE_DESC_API_STT.to_string(),
    );
    vec![
        breeze2,
        kokoro,
        piper_zh,
        piper_en,
        matcha,
        api_tts,
        system_native_tts,
        sensevoice,
        whisper_tiny,
        whisper_base,
        whisper_small,
        api_stt,
    ]
}

/// Looks up a voice model descriptor by identifier from the open-source catalog.
///
/// # Arguments
///
/// - `&str` - Target voice model identifier.
///
/// # Returns
///
/// - `Option<BuiltInVoiceModelSpec>` - Matching catalog entry when found.
#[must_use]
pub(crate) fn find_voice_model_spec(model_id: &str) -> Option<BuiltInVoiceModelSpec> {
    let needle: &str = model_id.trim();
    builtin_voice_model_catalog()
        .into_iter()
        .find(|spec: &BuiltInVoiceModelSpec| spec.get_id().as_str() == needle)
}

/// Returns the portable open-source voice runner archive download URL matching the active host OS and CPU architecture.
///
/// # Returns
///
/// - `&'static str` - HTTPS download URL for the cross-platform `sherpa-onnx` portable runtime.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn open_source_runtime_download_url() -> &'static str {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        VOICE_RUNTIME_URL_MACOS_ARM64
    }
    #[cfg(all(target_os = "macos", not(target_arch = "aarch64")))]
    {
        VOICE_RUNTIME_URL_MACOS_X64
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        VOICE_RUNTIME_URL_LINUX_ARM64
    }
    #[cfg(all(target_os = "linux", not(target_arch = "aarch64")))]
    {
        VOICE_RUNTIME_URL_LINUX_X64
    }
    #[cfg(target_os = "windows")]
    {
        VOICE_RUNTIME_URL_WINDOWS_X64
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        VOICE_RUNTIME_URL_LINUX_X64
    }
}

/// Resolves the user's home directory across Unix (`HOME`) and Windows (`USERPROFILE`).
///
/// # Returns
///
/// - `Option<PathBuf>` - Resolved home directory path if present in environment.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn resolve_voice_home_dir() -> Option<PathBuf> {
    resolve_persistent_home_dir()
}

/// Returns the default persistent path (`~/.euv-agent/voice.json`) for storing voice configuration.
///
/// # Returns
///
/// - `PathBuf` - Resolved local JSON configuration file path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn default_voice_config_path() -> PathBuf {
    resolve_voice_home_dir()
        .map(|h: PathBuf| h.join(AGENT_CONFIG_DIR_NAME).join(VOICE_CONFIG_FILE_NAME))
        .unwrap_or_else(|| PathBuf::from(AGENT_CONFIG_DIR_NAME).join(VOICE_CONFIG_FILE_NAME))
}

/// Returns the relative fallback voice configuration path on WebAssembly targets.
///
/// # Returns
///
/// - `PathBuf` - Relative `voice.json` path.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn default_voice_config_path() -> PathBuf {
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(VOICE_CONFIG_FILE_NAME)
}

/// Returns the default local weights directory (`~/.euv-agent/models/voice/`).
///
/// # Returns
///
/// - `PathBuf` - Resolved local directory for downloaded open-source ONNX and GGML weights.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn default_voice_models_dir() -> PathBuf {
    resolve_voice_home_dir()
        .map(|h: PathBuf| {
            h.join(AGENT_CONFIG_DIR_NAME)
                .join(VOICE_MODELS_PARENT_DIR)
                .join(VOICE_MODELS_SUBDIR_NAME)
        })
        .unwrap_or_else(|| {
            PathBuf::from(AGENT_CONFIG_DIR_NAME)
                .join(VOICE_MODELS_PARENT_DIR)
                .join(VOICE_MODELS_SUBDIR_NAME)
        })
}

/// Returns the relative fallback voice models directory on WebAssembly targets.
///
/// # Returns
///
/// - `PathBuf` - Relative models directory path.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn default_voice_models_dir() -> PathBuf {
    PathBuf::from(AGENT_CONFIG_DIR_NAME)
        .join(VOICE_MODELS_PARENT_DIR)
        .join(VOICE_MODELS_SUBDIR_NAME)
}

/// Returns the default local portable runners directory (`~/.euv-agent/bin/voice/`).
///
/// # Returns
///
/// - `PathBuf` - Resolved local directory for portable open-source voice runner binaries.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn default_voice_bin_dir() -> PathBuf {
    resolve_voice_home_dir()
        .map(|h: PathBuf| {
            h.join(AGENT_CONFIG_DIR_NAME)
                .join(VOICE_BIN_PARENT_DIR)
                .join(VOICE_MODELS_SUBDIR_NAME)
        })
        .unwrap_or_else(|| {
            PathBuf::from(AGENT_CONFIG_DIR_NAME)
                .join(VOICE_BIN_PARENT_DIR)
                .join(VOICE_MODELS_SUBDIR_NAME)
        })
}

/// Returns the relative fallback voice bin directory on WebAssembly targets.
///
/// # Returns
///
/// - `PathBuf` - Relative bin directory path.
#[cfg(not(target_arch = "wasm32"))]
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn default_voice_bin_dir() -> PathBuf {
    PathBuf::from(AGENT_CONFIG_DIR_NAME)
        .join(VOICE_BIN_PARENT_DIR)
        .join(VOICE_MODELS_SUBDIR_NAME)
}

/// Loads persisted voice configuration from `path`, always returning a sanitized open-source copy.
///
/// # Arguments
///
/// - `&Path` - Path to `voice.json`.
///
/// # Returns
///
/// - `VoiceConfig` - Loaded and sanitized configuration or sanitized defaults when absent or invalid.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_voice_config(path: &Path) -> VoiceConfig {
    let Ok(raw) = fs::read_to_string(path) else {
        return VoiceConfig::default().sanitized();
    };
    from_str::<VoiceConfig>(&raw)
        .unwrap_or_default()
        .sanitized()
}

/// Returns sanitized default voice configuration on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored configuration path on WebAssembly.
///
/// # Returns
///
/// - `VoiceConfig` - Sanitized default voice configuration.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn load_voice_config(path: &Path) -> VoiceConfig {
    let _: &Path = path;
    VoiceConfig::default().sanitized()
}

/// Atomically persists sanitized voice configuration to `path` via temp-file write and rename.
///
/// # Arguments
///
/// - `&Path` - Destination `voice.json` path.
/// - `&VoiceConfig` - Voice configuration to sanitize and persist.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on durable atomic write or error diagnostic.
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn save_voice_config(path: &Path, config: &VoiceConfig) -> Result<(), String> {
    let clean: VoiceConfig = config.sanitized();
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create voice config dir failed: {err}"))?;
    }
    let json_text: String = to_string_pretty(&clean)
        .map_err(|err: Error| format!("serialize voice config failed: {err}"))?;
    let tmp_path: PathBuf = path.with_extension(VOICE_TMP_EXT);
    fs::write(&tmp_path, json_text.as_bytes())
        .map_err(|err: io::Error| format!("write temp voice config failed: {err}"))?;
    fs::rename(&tmp_path, path)
        .map_err(|err: io::Error| format!("commit voice config failed: {err}"))
}

/// No-op voice configuration persistence stub on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored destination path on WebAssembly.
/// - `&VoiceConfig` - Ignored voice configuration on WebAssembly.
///
/// # Returns
///
/// - `Result<(), String>` - Always returns `Ok(())` on WebAssembly.
#[cfg(all(test, target_arch = "wasm32"))]
pub(crate) fn save_voice_config(path: &Path, config: &VoiceConfig) -> Result<(), String> {
    let _: (&Path, &VoiceConfig) = (path, config);
    Ok(())
}

/// Parses the total byte size from an HTTP `Content-Range` header (e.g. `"bytes 0-1023/349886476"` -> `Some(349_886_476)`).
///
/// # Arguments
///
/// - `&str` - Raw `Content-Range` response header value.
///
/// # Returns
///
/// - `Option<u64>` - Parsed total byte size when known and numeric.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn parse_content_range_total(header_val: &str) -> Option<u64> {
    let (_, total_part): (&str, &str) = header_val.trim().rsplit_once('/')?;
    let trimmed: &str = total_part.trim();
    if trimmed == "*" || trimmed.is_empty() {
        return None;
    }
    trimmed.parse::<u64>().ok().filter(|n: &u64| *n > 0)
}

/// Extracts clean UTF-8 transcription text from `sherpa-onnx-offline` stdout and stderr output (supporting both JSON `{"text": "..."}` log lines and plain stdout).
///
/// # Arguments
///
/// - `&str` - Captured process stdout string.
/// - `&str` - Captured process stderr string.
///
/// # Returns
///
/// - `String` - Clean extracted transcript text, or empty string when absent.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn parse_sherpa_stt_output(stdout: &str, stderr: &str) -> String {
    for stream in [stdout, stderr] {
        for line in stream.lines().rev() {
            let trimmed: &str = line.trim();
            if let Some(brace_idx) = trimmed.find('{')
                && let Ok(parsed) = from_str::<Value>(&trimmed[brace_idx..])
                && let Some(text) = parsed
                    .get(VOICE_JSON_FIELD_TEXT)
                    .and_then(|v: &Value| v.as_str())
            {
                let clean: &str = text.trim();
                if !clean.is_empty() {
                    return clean.to_string();
                }
            }
        }
    }
    stdout.trim().to_string()
}

/// Recursively locates an extracted voice model weight file inside `dir` up to `max_depth` levels deep.
///
/// # Arguments
///
/// - `&Path` - Model directory root (`<models_dir>/<model_id>`).
/// - `&str` - Preferred canonical filename from the catalog.
/// - `usize` - Remaining recursive search depth.
///
/// # Returns
///
/// - `Option<PathBuf>` - First matching non-empty `.onnx` or `.bin` model weight path on disk.
#[must_use]
fn find_model_weight_in_dir(dir: &Path, filename: &str, max_depth: usize) -> Option<PathBuf> {
    let exact: PathBuf = dir.join(filename);
    if let Ok(meta) = fs::metadata(&exact)
        && meta.is_file()
        && meta.len() > 0
    {
        return Some(exact);
    }
    let mut subdirs: Vec<PathBuf> = Vec::new();
    let mut fallback_onnx: Option<PathBuf> = None;
    let mut fallback_bin: Option<PathBuf> = None;
    let Ok(entries) = fs::read_dir(dir) else {
        return None;
    };
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        if path.is_dir() {
            subdirs.push(path);
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if !meta.is_file() || meta.len() == 0 {
            continue;
        }
        let Some(name_str) = path.file_name().and_then(|n: &OsStr| n.to_str()) else {
            continue;
        };
        if name_str == filename
            || name_str == VOICE_ASSET_MODEL_INT8_ONNX
            || name_str == VOICE_ASSET_MODEL_ONNX
        {
            return Some(path);
        }
        let ext: &str = path
            .extension()
            .and_then(|e: &OsStr| e.to_str())
            .unwrap_or_default();
        if ext.eq_ignore_ascii_case(VOICE_ASSET_EXT_ONNX)
            && !name_str
                .to_ascii_lowercase()
                .starts_with(VOICE_ASSET_VOCODER_PREFIX)
            && fallback_onnx.is_none()
        {
            fallback_onnx = Some(path);
        } else if ext.eq_ignore_ascii_case(VOICE_ASSET_EXT_BIN)
            && filename.ends_with(VOICE_ASSET_EXT_BIN)
            && fallback_bin.is_none()
        {
            fallback_bin = Some(path);
        }
    }
    if let Some(found) = fallback_onnx.or(fallback_bin) {
        return Some(found);
    }
    if max_depth == 0 {
        return None;
    }
    subdirs.sort();
    for subdir in subdirs.iter() {
        if let Some(found) = find_model_weight_in_dir(subdir, filename, max_depth - 1) {
            return Some(found);
        }
    }
    None
}

/// Resolves the on-disk weight file path for `spec` inside `models_dir`, checking `<models_dir>/<id>/<filename>`, flat `<models_dir>/<filename>`, and extracted archive subdirectories.
///
/// # Arguments
///
/// - `&Path` - Root local voice models directory (`~/.euv-agent/models/voice/`).
/// - `&BuiltInVoiceModelSpec` - Catalog model descriptor.
///
/// # Returns
///
/// - `PathBuf` - Resolved existing path or canonical per-model destination path.
#[must_use]
pub(crate) fn resolve_voice_model_path(models_dir: &Path, spec: &BuiltInVoiceModelSpec) -> PathBuf {
    let filename: &str = spec.get_filename().as_str();
    let model_dir: PathBuf = models_dir.join(spec.get_id().as_str());
    let nested: PathBuf = model_dir.join(filename);
    if nested.is_file() {
        return nested;
    }
    let flat: PathBuf = models_dir.join(filename);
    if flat.is_file() {
        return flat;
    }
    if model_dir.is_dir()
        && let Some(extracted) = find_model_weight_in_dir(&model_dir, filename, 2)
    {
        return extracted;
    }
    nested
}

/// Lists catalog model identifiers whose open-source weight files are installed locally on disk.
///
/// # Arguments
///
/// - `&Path` - Local directory containing downloaded voice model weights.
///
/// # Returns
///
/// - `Vec<String>` - Installed local catalog model identifiers.
#[must_use]
pub(crate) fn list_installed_voice_models(models_dir: &Path) -> Vec<String> {
    let mut installed: Vec<String> = Vec::new();
    for spec in builtin_voice_model_catalog() {
        let filename: &str = spec.get_filename().as_str();
        if filename.is_empty() {
            continue;
        }
        let candidate: PathBuf = resolve_voice_model_path(models_dir, &spec);
        if let Ok(meta) = fs::metadata(&candidate)
            && meta.is_file()
            && meta.len() > 0
        {
            installed.push(spec.get_id().clone());
        }
    }
    installed
}

/// Returns `true` when `url` points to a compressed archive (`.tar.bz2`, `.tar.gz`, `.tgz`, or `.zip`).
///
/// # Arguments
///
/// - `&str` - Download URL or archive filename.
///
/// # Returns
///
/// - `bool` - `true` when archive extraction is required after download.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn is_archive_url(url: &str) -> bool {
    let clean: &str = url.split('?').next().unwrap_or(url);
    let lower: String = clean.to_ascii_lowercase();
    lower.ends_with(VOICE_ARCHIVE_EXT_TAR_BZ2)
        || lower.ends_with(VOICE_ARCHIVE_EXT_TAR_GZ)
        || lower.ends_with(VOICE_ARCHIVE_EXT_TGZ)
        || lower.ends_with(VOICE_ARCHIVE_EXT_ZIP)
}

/// Derives a clean local filename from the final URL path segment.
///
/// # Arguments
///
/// - `&str` - Source HTTPS URL.
///
/// # Returns
///
/// - `String` - Filename component or default archive filename.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn filename_from_url(url: &str) -> String {
    let clean: &str = url.split('?').next().unwrap_or(url);
    clean
        .rsplit('/')
        .next()
        .filter(|s: &&str| !s.is_empty())
        .unwrap_or(VOICE_ARCHIVE_DEFAULT_NAME)
        .to_string()
}

/// Builds a configured binary-safe `http-request` client with redirect following and automatic retries for voice asset downloads.
///
/// # Arguments
///
/// - `u64` - Overall request timeout in seconds.
///
/// # Returns
///
/// - `HttpClient` - Configured binary download HTTP client.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn build_voice_download_http_client(timeout_secs: u64) -> HttpClient {
    let timeout_ms: u64 = timeout_secs.saturating_mul(1_000);
    let connect_ms: u64 = VOICE_CONNECT_TIMEOUT_SECS
        .saturating_mul(1_000)
        .min(timeout_ms);
    HttpClient::builder()
        .timeout(timeout_ms)
        .connect_timeout(connect_ms)
        .keep_alive(true)
        .decode(false)
        .redirect(VOICE_MAX_REDIRECTS)
        .retry(2)
        .default_header(VOICE_HEADER_USER_AGENT, VOICE_USER_AGENT)
        .build()
}

/// Sends a single HTTP `Range: bytes=<start>-<end>` GET request with bounded retries and full 3xx redirect following.
///
/// # Arguments
///
/// - `&HttpClient` - Configured binary download HTTP client.
/// - `&str` - Source HTTPS URL.
/// - `u64` - Inclusive start byte offset.
/// - `u64` - Inclusive end byte offset.
///
/// # Returns
///
/// - `Result<HttpResponse, String>` - HTTP response or formatted error after retries are exhausted.
#[cfg(not(target_arch = "wasm32"))]
fn fetch_http_range_with_retries(
    client: &HttpClient,
    url: &str,
    start: u64,
    end: u64,
) -> Result<HttpResponse, String> {
    let range_header: String = format!("bytes={start}-{end}");
    let policy: HttpRetryPolicy = HttpRetryPolicy::default_download();
    let cancel: AtomicBool = AtomicBool::new(false);
    send_http_with_retry(&policy, &cancel, url, || {
        let mut req: RequestBuilder = client.get(url);
        let _: &mut RequestBuilder = req.header(VOICE_HEADER_RANGE, &range_header);
        req.send()
    })
}

/// Persists a `VoiceDownloadResumeManifest` checkpoint next to the `.part` file so interrupted downloads resume cleanly.
///
/// # Arguments
///
/// - `&Path` - Destination checkpoint JSON path (`<file>.part.json`).
/// - `&str` - Canonical download URL.
/// - `u64` - Total expected byte length.
/// - `u64` - Chunk stride in bytes.
/// - `&BTreeSet<usize>` - Completed zero-based chunk indices.
#[cfg(not(target_arch = "wasm32"))]
fn persist_download_resume_manifest(
    manifest_path: &Path,
    url: &str,
    total_bytes: u64,
    chunk_size: u64,
    completed: &BTreeSet<usize>,
) {
    let manifest: VoiceDownloadResumeManifest = VoiceDownloadResumeManifest::new(
        url.to_string(),
        total_bytes,
        chunk_size,
        completed.iter().copied().collect(),
    );
    if let Ok(json_str) = to_string(&manifest) {
        let _: Result<(), io::Error> = fs::write(manifest_path, json_str);
    }
}

/// Loads an existing resumable chunk checkpoint if it matches `(url, total_bytes, chunk_size)` and the `.part` file has the expected pre-allocated length.
///
/// # Arguments
///
/// - `&Path` - Partial download data file path (`<file>.part`).
/// - `&Path` - Checkpoint metadata JSON path (`<file>.part.json`).
/// - `&str` - Canonical download URL.
/// - `u64` - Authoritative total byte length reported by the server.
/// - `u64` - Fixed chunk stride in bytes.
/// - `usize` - Total chunk count for this file.
///
/// # Returns
///
/// - `BTreeSet<usize>` - Validated set of already-persisted chunk indices (empty when starting fresh).
#[cfg(not(target_arch = "wasm32"))]
fn load_resumable_download_chunks(
    part_path: &Path,
    manifest_path: &Path,
    url: &str,
    total_bytes: u64,
    chunk_size: u64,
    total_chunks: usize,
) -> BTreeSet<usize> {
    let part_ok: bool = fs::metadata(part_path)
        .map(|meta: Metadata| meta.len() == total_bytes)
        .unwrap_or(false);
    if !part_ok {
        return BTreeSet::new();
    }
    let raw: String = match fs::read_to_string(manifest_path) {
        Ok(text) => text,
        Err(_) => return BTreeSet::new(),
    };
    let manifest: VoiceDownloadResumeManifest = match from_str(&raw) {
        Ok(parsed) => parsed,
        Err(_) => return BTreeSet::new(),
    };
    if manifest.get_url().as_str() != url
        || manifest.get_total_bytes() != total_bytes
        || manifest.get_chunk_size() != chunk_size
    {
        return BTreeSet::new();
    }
    manifest
        .get_completed_chunks()
        .iter()
        .copied()
        .filter(|idx: &usize| *idx < total_chunks)
        .collect()
}

/// Computes the inclusive `(start, end)` byte range and byte length for chunk `chunk_idx`.
///
/// # Arguments
///
/// - `usize` - Zero-based chunk index.
/// - `u64` - Fixed chunk stride in bytes.
/// - `u64` - Total file size in bytes.
///
/// # Returns
///
/// - `(u64, u64, u64)` - `(start_byte, inclusive_end_byte, expected_len)`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn compute_download_chunk_bounds(chunk_idx: usize, chunk_size: u64, total: u64) -> (u64, u64, u64) {
    let start: u64 = (chunk_idx as u64).saturating_mul(chunk_size);
    let end: u64 = start
        .saturating_add(chunk_size)
        .saturating_sub(1)
        .min(total.saturating_sub(1));
    let expected_len: u64 = end.saturating_sub(start).saturating_add(1);
    (start, end, expected_len)
}

/// Streams a remote file at `url` to `dest_path` using parallel HTTP `Range` workers, automatic per-chunk retries, persistent `.part`/`.part.json` resume checkpoints, and live progress reporting.
///
/// # Arguments
///
/// - `&str` - Source HTTP or HTTPS URL.
/// - `&Path` - Final destination file path on disk.
/// - `&mut F` - Progress callback invoked with `(downloaded_bytes, total_bytes_opt, status_label)`.
///
/// # Returns
///
/// - `Result<u64, String>` - Total bytes written on success or descriptive error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn download_url_to_file_with_progress<F>(
    url: &str,
    dest_path: &Path,
    on_progress: &mut F,
) -> Result<u64, String>
where
    F: FnMut(u64, Option<u64>, &str),
{
    download_url_to_file_parallel_with_options(
        url,
        dest_path,
        VOICE_RANGE_CHUNK_BYTES,
        VOICE_DOWNLOAD_PARALLEL_WORKERS,
        on_progress,
    )
}

/// Streams a remote file at `url` to `dest_path` with explicit chunk stride and parallel worker concurrency, preserving `.part` checkpoints on transient failure for seamless resume.
///
/// # Arguments
///
/// - `&str` - Source HTTP or HTTPS URL.
/// - `&Path` - Final destination file path on disk.
/// - `u64` - Fixed HTTP `Range` chunk stride in bytes.
/// - `usize` - Maximum parallel worker threads.
/// - `&mut F` - Progress callback invoked with `(downloaded_bytes, total_bytes_opt, status_label)`.
///
/// # Returns
///
/// - `Result<u64, String>` - Total bytes written on success or descriptive error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn download_url_to_file_parallel_with_options<F>(
    url: &str,
    dest_path: &Path,
    chunk_size: u64,
    worker_count: usize,
    on_progress: &mut F,
) -> Result<u64, String>
where
    F: FnMut(u64, Option<u64>, &str),
{
    if let Some(parent) = dest_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create download dir failed: {err}"))?;
    }
    let base_name: &str = dest_path
        .file_name()
        .and_then(|n: &OsStr| n.to_str())
        .unwrap_or(VOICE_ARCHIVE_DEFAULT_NAME);
    let parent_dir: &Path = dest_path.parent().unwrap_or_else(|| Path::new("."));
    let part_path: PathBuf = parent_dir.join(format!("{base_name}.{VOICE_PART_EXT}"));
    let manifest_path: PathBuf = parent_dir.join(format!("{base_name}.{VOICE_PART_MANIFEST_EXT}"));
    let asset_kind: BinaryAssetKind = infer_binary_asset_kind_from_path(dest_path);
    let stride: u64 = chunk_size.max(1);
    let client: HttpClient = build_voice_download_http_client(VOICE_DOWNLOAD_TIMEOUT_SECS);
    let probe_len: u64 = VOICE_DOWNLOAD_PROBE_BYTES.min(stride);
    let probe_end: u64 = probe_len.saturating_sub(1);
    let probe_res: Result<HttpResponse, String> =
        fetch_http_range_with_retries(&client, url, 0, probe_end);
    match probe_res {
        Ok(first_resp) => {
            let status: usize = first_resp.get_status_code();
            let first_bytes: &[u8] = first_resp.bytes();
            let expected_full_len: Option<u64> = if status == 200 {
                first_resp
                    .get_header(HTTP_HEADER_CONTENT_LENGTH)
                    .and_then(|v: &str| v.trim().parse::<u64>().ok())
            } else {
                None
            };
            validate_binary_download_payload(first_bytes, expected_full_len, asset_kind)?;
            let total_opt: Option<u64> = if status == 206 {
                first_resp
                    .get_header(VOICE_HEADER_CONTENT_RANGE)
                    .and_then(parse_content_range_total)
            } else {
                None
            };
            if status != 206 || total_opt.is_none() {
                let mut file: File = File::create(&part_path)
                    .map_err(|err: io::Error| format!("create temp download file failed: {err}"))?;
                file.write_all(first_bytes)
                    .map_err(|err: io::Error| format!("write download chunk failed: {err}"))?;
                file.flush()
                    .map_err(|err: io::Error| format!("flush temp download file failed: {err}"))?;
                drop(file);
                let _: Result<(), io::Error> = fs::remove_file(&manifest_path);
                let written: u64 = first_bytes.len() as u64;
                fs::rename(&part_path, dest_path)
                    .map_err(|err: io::Error| format!("commit downloaded file failed: {err}"))?;
                on_progress(written, Some(written), "");
                return Ok(written);
            }
            let total: u64 = total_opt.unwrap_or(0);
            if total == 0 {
                let _: Result<(), io::Error> = fs::remove_file(&part_path);
                let _: Result<(), io::Error> = fs::remove_file(&manifest_path);
                return Err(format!("downloaded empty file from {url}"));
            }
            let first_len: u64 = first_bytes.len() as u64;
            let stride: u64 = if first_len > 0 && first_len < probe_len && first_len < total {
                stride.min(first_len)
            } else {
                stride
            };
            let total_chunks: usize = total.div_ceil(stride) as usize;
            let mut completed: BTreeSet<usize> = load_resumable_download_chunks(
                &part_path,
                &manifest_path,
                url,
                total,
                stride,
                total_chunks,
            );
            let mut part_file: File = if completed.is_empty() {
                let fresh: File = OpenOptions::new()
                    .create(true)
                    .truncate(true)
                    .read(true)
                    .write(true)
                    .open(&part_path)
                    .map_err(|err: io::Error| format!("create temp download file failed: {err}"))?;
                fresh
                    .set_len(total)
                    .map_err(|err: io::Error| format!("preallocate temp file failed: {err}"))?;
                fresh
            } else {
                OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(&part_path)
                    .map_err(|err: io::Error| format!("reopen temp download file failed: {err}"))?
            };
            let (_, _, chunk0_len): (u64, u64, u64) =
                compute_download_chunk_bounds(0, stride, total);
            if !completed.contains(&0) && (first_bytes.len() as u64) == chunk0_len {
                let _: u64 = part_file
                    .seek(SeekFrom::Start(0))
                    .map_err(|err: io::Error| format!("seek temp download file failed: {err}"))?;
                part_file
                    .write_all(first_bytes)
                    .map_err(|err: io::Error| format!("write download chunk failed: {err}"))?;
                let _: bool = completed.insert(0);
                persist_download_resume_manifest(&manifest_path, url, total, stride, &completed);
            }
            let mut downloaded_bytes: u64 = completed
                .iter()
                .map(|idx: &usize| compute_download_chunk_bounds(*idx, stride, total).2)
                .sum();
            on_progress(downloaded_bytes, Some(total), "");
            let pending_chunks: Vec<usize> = (0..total_chunks)
                .filter(|idx: &usize| !completed.contains(idx))
                .collect();
            if !pending_chunks.is_empty() {
                let pending_arc: Arc<Vec<usize>> = Arc::new(pending_chunks);
                let cursor: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
                let abort_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
                let effective_workers: usize = worker_count
                    .clamp(1, VOICE_DOWNLOAD_PARALLEL_WORKERS.min(2))
                    .min(pending_arc.len());
                let (tx, rx): (
                    SyncSender<VoiceDownloadChunkResult>,
                    Receiver<VoiceDownloadChunkResult>,
                ) = sync_channel(effective_workers);
                let mut workers: Vec<JoinHandle<()>> = Vec::with_capacity(effective_workers);
                for _ in 0..effective_workers {
                    let tx_w: SyncSender<VoiceDownloadChunkResult> = tx.clone();
                    let pending_w: Arc<Vec<usize>> = Arc::clone(&pending_arc);
                    let cursor_w: Arc<AtomicUsize> = Arc::clone(&cursor);
                    let abort_w: Arc<AtomicBool> = Arc::clone(&abort_flag);
                    let url_w: String = url.to_string();
                    let handle: JoinHandle<()> = spawn(move || {
                        let worker_client: HttpClient =
                            build_voice_download_http_client(VOICE_DOWNLOAD_TIMEOUT_SECS);
                        loop {
                            if abort_w.load(Ordering::Acquire) {
                                break;
                            }
                            let pos: usize = cursor_w.fetch_add(1, Ordering::AcqRel);
                            let Some(&chunk_idx) = pending_w.get(pos) else {
                                break;
                            };
                            let (c_start, c_end, expected_len): (u64, u64, u64) =
                                compute_download_chunk_bounds(chunk_idx, stride, total);
                            match fetch_http_range_with_retries(
                                &worker_client,
                                &url_w,
                                c_start,
                                c_end,
                            ) {
                                Ok(resp) => {
                                    let bytes: Vec<u8> = resp.bytes().to_vec();
                                    if bytes.len() as u64 != expected_len {
                                        abort_w.store(true, Ordering::Release);
                                        let _: bool = tx_w
                                            .send(Err(format!(
                                                "{HTTP_ERR_CONTENT_LENGTH_MISMATCH}: chunk {chunk_idx} expected {expected_len} bytes, got {}",
                                                bytes.len()
                                            )))
                                            .is_ok();
                                        break;
                                    }
                                    if tx_w.send(Ok((chunk_idx, c_start, bytes))).is_err() {
                                        break;
                                    }
                                }
                                Err(err) => {
                                    abort_w.store(true, Ordering::Release);
                                    let _: bool = tx_w.send(Err(err)).is_ok();
                                    break;
                                }
                            }
                        }
                    });
                    workers.push(handle);
                }
                drop(tx);
                let mut first_error: Option<String> = None;
                let mut last_manifest_flush: Instant = Instant::now();
                let mut last_progress_emit: Instant = Instant::now();
                for msg in rx {
                    match msg {
                        Ok((chunk_idx, c_start, bytes)) => {
                            if let Err(err) = part_file
                                .seek(SeekFrom::Start(c_start))
                                .and_then(|_| part_file.write_all(&bytes))
                            {
                                abort_flag.store(true, Ordering::Release);
                                if first_error.is_none() {
                                    first_error =
                                        Some(format!("write download chunk failed: {err}"));
                                }
                                continue;
                            }
                            let _: bool = completed.insert(chunk_idx);
                            downloaded_bytes = downloaded_bytes.saturating_add(bytes.len() as u64);
                            let now_tick: Instant = Instant::now();
                            if now_tick.duration_since(last_manifest_flush)
                                >= Duration::from_millis(1_000)
                                || downloaded_bytes >= total
                            {
                                persist_download_resume_manifest(
                                    &manifest_path,
                                    url,
                                    total,
                                    stride,
                                    &completed,
                                );
                                last_manifest_flush = now_tick;
                            }
                            if now_tick.duration_since(last_progress_emit)
                                >= Duration::from_millis(250)
                                || downloaded_bytes >= total
                            {
                                on_progress(downloaded_bytes, Some(total), "");
                                last_progress_emit = now_tick;
                            }
                        }
                        Err(err) => {
                            abort_flag.store(true, Ordering::Release);
                            if first_error.is_none() {
                                first_error = Some(err);
                            }
                        }
                    }
                }
                for worker in workers {
                    let _: bool = worker.join().is_ok();
                }
                if let Some(err) = first_error {
                    let _: Result<(), io::Error> = part_file.flush();
                    persist_download_resume_manifest(
                        &manifest_path,
                        url,
                        total,
                        stride,
                        &completed,
                    );
                    return Err(err);
                }
            }
            if completed.len() != total_chunks || downloaded_bytes != total {
                let _: Result<(), io::Error> = part_file.flush();
                persist_download_resume_manifest(&manifest_path, url, total, stride, &completed);
                return Err(format!(
                    "{HTTP_ERR_CONTENT_LENGTH_MISMATCH}: expected {total} bytes, got {downloaded_bytes}"
                ));
            }
            part_file
                .flush()
                .map_err(|err: io::Error| format!("flush temp download file failed: {err}"))?;
            drop(part_file);
            let _: Result<(), io::Error> = fs::remove_file(&manifest_path);
            fs::rename(&part_path, dest_path)
                .map_err(|err: io::Error| format!("commit downloaded file failed: {err}"))?;
            on_progress(total, Some(total), "");
            Ok(total)
        }
        Err(http_err) => {
            if let Some(curl_bin) = resolve_voice_runner_binary(&[VOICE_CMD_CURL]) {
                let output: Output = Command::new(&curl_bin)
                    .arg("-fL")
                    .arg("-C")
                    .arg("-")
                    .arg("--retry")
                    .arg("4")
                    .arg("--retry-delay")
                    .arg("2")
                    .arg("--connect-timeout")
                    .arg("30")
                    .arg("-o")
                    .arg(&part_path)
                    .arg(url)
                    .output()
                    .map_err(|err: io::Error| {
                        format!("download failed ({http_err}); curl launch failed: {err}")
                    })?;
                if !output.status.success() {
                    let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
                    return Err(format!(
                        "download failed ({http_err}); curl error: {stderr}"
                    ));
                }
                let size: u64 = fs::metadata(&part_path)
                    .map(|m: Metadata| m.len())
                    .unwrap_or(0);
                if size == 0 {
                    let _: Result<(), io::Error> = fs::remove_file(&part_path);
                    return Err(format!("downloaded empty file from {url}"));
                }
                let mut head_buf: [u8; 512] = [0; 512];
                let head_len: usize = File::open(&part_path)
                    .and_then(|mut f: File| f.read(&mut head_buf))
                    .unwrap_or(0);
                if let Err(val_err) =
                    validate_binary_download_payload(&head_buf[..head_len], None, asset_kind)
                {
                    let _: Result<(), io::Error> = fs::remove_file(&part_path);
                    let _: Result<(), io::Error> = fs::remove_file(&manifest_path);
                    return Err(val_err);
                }
                let _: Result<(), io::Error> = fs::remove_file(&manifest_path);
                fs::rename(&part_path, dest_path)
                    .map_err(|err: io::Error| format!("commit downloaded file failed: {err}"))?;
                on_progress(size, Some(size), "");
                return Ok(size);
            }
            Err(http_err)
        }
    }
}

/// Returns `true` when `filename` represents a Unix shared library (`.dylib`, `.so`, or versioned `.so.*`).
///
/// # Arguments
///
/// - `&str` - File basename to inspect.
///
/// # Returns
///
/// - `bool` - `true` when the filename is a dynamic shared library.
#[cfg(all(not(target_arch = "wasm32"), unix))]
#[must_use]
fn is_shared_library_filename(filename: &str) -> bool {
    let lower: String = filename.to_ascii_lowercase();
    lower.ends_with(VOICE_EXT_DYLIB)
        || lower.ends_with(VOICE_EXT_SO)
        || lower.contains(VOICE_MARKER_SO_VER)
}

/// Recursively applies Unix `0o755` executable permissions to all files inside `bin/` subdirectories and `.dylib`/`.so` shared libraries inside `lib/` subdirectories under `root`.
///
/// # Arguments
///
/// - `&Path` - Extracted archive root directory.
/// - `usize` - Remaining directory recursion depth.
#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) fn chmod_extracted_binaries(root: &Path, max_depth: usize) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    let dir_name: Option<&str> = root.file_name().and_then(|n: &OsStr| n.to_str());
    let in_bin_dir: bool = dir_name.is_some_and(|name: &str| name == VOICE_SUBDIR_BIN);
    let in_lib_dir: bool = dir_name.is_some_and(|name: &str| name == VOICE_SUBDIR_LIB);
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() && max_depth > 0 {
            chmod_extracted_binaries(&path, max_depth - 1);
        } else if file_type.is_file() {
            let is_lib_file: bool = in_lib_dir
                && path
                    .file_name()
                    .and_then(|n: &OsStr| n.to_str())
                    .is_some_and(is_shared_library_filename);
            if in_bin_dir || is_lib_file {
                let _: Result<(), io::Error> =
                    fs::set_permissions(&path, Permissions::from_mode(0o755));
            }
        }
    }
}

/// Best-effort clears macOS Gatekeeper `com.apple.quarantine` extended attributes recursively on `dir` so downloaded binaries and dynamic libraries execute without permission blocks.
///
/// # Arguments
///
/// - `&Path` - Extracted directory or runner file path.
/// - `bool` - Whether to pass `-dr` recursively (`true`) or `-d` on a single path (`false`).
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
fn clear_macos_quarantine(target: &Path, recursive: bool) {
    let target_str: String = target.to_string_lossy().into_owned();
    if VOICE_MACOS_SYSTEM_BIN_PREFIXES
        .iter()
        .any(|prefix: &&str| target_str.starts_with(prefix))
    {
        return;
    }
    let flag: &str = if recursive { "-dr" } else { "-d" };
    let _: Result<ExitStatus, io::Error> = Command::new(VOICE_CMD_XATTR)
        .arg(flag)
        .arg(VOICE_MACOS_QUARANTINE_ATTR)
        .arg(target)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Prepares a downloaded runner executable and its sibling `lib/` dynamic libraries right before spawning (`chmod 0o755` on Unix, best-effort quarantine removal on macOS, and mirroring into `EUV_AGENT_EXEC_DIR` when configured).
///
/// # Arguments
///
/// - `&Path` - Resolved runner executable path about to be spawned.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn prepare_runner_binary_for_exec(runner_bin: &Path) {
    let effective_bin: PathBuf = mirror_runner_binary_for_exec(runner_bin);
    let target_bin: &Path = effective_bin.as_path();
    #[cfg(unix)]
    {
        if let Ok(meta) = fs::metadata(target_bin)
            && meta.is_file()
            && (meta.permissions().mode() & 0o111) != 0o111
        {
            let _: Result<(), io::Error> =
                fs::set_permissions(target_bin, Permissions::from_mode(VOICE_EXEC_UNIX_MODE));
        }
        if let Some(bin_parent) = target_bin.parent()
            && let Some(root_dir) = bin_parent.parent()
        {
            let sibling_lib: PathBuf = root_dir.join(VOICE_SUBDIR_LIB);
            if sibling_lib.is_dir() {
                chmod_extracted_binaries(&sibling_lib, 2);
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        clear_macos_quarantine(target_bin, false);
        if let Some(bin_parent) = target_bin.parent()
            && let Some(root_dir) = bin_parent.parent()
        {
            let sibling_lib: PathBuf = root_dir.join(VOICE_SUBDIR_LIB);
            if sibling_lib.is_dir() {
                clear_macos_quarantine(&sibling_lib, true);
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _: &Path = target_bin;
    }
}

/// Formats a process spawn failure for `runner_name`, translating Android SELinux W^X and Unix permission errors into clean actionable diagnostics.
///
/// # Arguments
///
/// - `&str` - Human-readable runner binary name.
/// - `&io::Error` - Underlying OS process spawn error.
///
/// # Returns
///
/// - `String` - User-safe actionable error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn format_runner_spawn_error(runner_name: &str, err: &io::Error) -> String {
    #[cfg(target_os = "android")]
    {
        if err.kind() == io::ErrorKind::PermissionDenied || err.raw_os_error() == Some(13) {
            let _: &str = runner_name;
            return ERR_VOICE_ANDROID_SELINUX_WX.to_string();
        }
    }
    if err.kind() == io::ErrorKind::PermissionDenied {
        return format!(
            "{runner_name} cannot be executed due to file permissions or Gatekeeper quarantine; reinstall the voice runtime in Voice Studio"
        );
    }
    format!("launch {runner_name} failed: {err}")
}

/// Extracts a downloaded `.tar.bz2`, `.tar.gz`, `.tgz`, or `.zip` archive cleanly into `dest_dir` and ensures extracted Unix binaries and shared libraries are executable and unquarantined.
///
/// # Arguments
///
/// - `&Path` - Local archive file path.
/// - `&Path` - Target extraction directory.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` when extraction succeeds or actionable error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn extract_archive_into_dir(archive_path: &Path, dest_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dest_dir)
        .map_err(|err: io::Error| format!("create extraction dir failed: {err}"))?;
    let name_lower: String = archive_path
        .file_name()
        .and_then(|n: &OsStr| n.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let output: Output = if name_lower.ends_with(VOICE_ARCHIVE_EXT_ZIP) {
        if let Some(unzip_bin) = resolve_voice_runner_binary(&[VOICE_CMD_UNZIP]) {
            Command::new(&unzip_bin)
                .arg("-oq")
                .arg(archive_path)
                .arg("-d")
                .arg(dest_dir)
                .output()
                .map_err(|err: io::Error| format!("launch unzip failed: {err}"))?
        } else {
            Command::new(VOICE_CMD_TAR)
                .arg("-xf")
                .arg(archive_path)
                .arg("-C")
                .arg(dest_dir)
                .output()
                .map_err(|err: io::Error| format!("launch tar for zip failed: {err}"))?
        }
    } else if name_lower.ends_with(VOICE_ARCHIVE_EXT_TAR_BZ2) {
        Command::new(VOICE_CMD_TAR)
            .arg("-xjf")
            .arg(archive_path)
            .arg("-C")
            .arg(dest_dir)
            .output()
            .map_err(|err: io::Error| format!("launch tar -xjf failed: {err}"))?
    } else {
        Command::new(VOICE_CMD_TAR)
            .arg("-xzf")
            .arg(archive_path)
            .arg("-C")
            .arg(dest_dir)
            .output()
            .map_err(|err: io::Error| format!("launch tar -xzf failed: {err}"))?
    };
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!(
            "extract archive {} failed: {stderr}",
            archive_path.display()
        ));
    }
    #[cfg(unix)]
    chmod_extracted_binaries(dest_dir, 4);
    #[cfg(target_os = "macos")]
    clear_macos_quarantine(dest_dir, true);
    Ok(())
}

/// Downloads an open-source voice model weight or archive into `<models_dir>/<model_id>/` with live progress callbacks, extracting `.tar.bz2`/`.tar.gz`/`.zip` bundles automatically.
///
/// # Arguments
///
/// - `&BuiltInVoiceModelSpec` - Catalog specification describing the weight URL and filename.
/// - `&Path` - Target root directory (`~/.euv-agent/models/voice/`).
/// - `&mut F` - Progress callback invoked with `(downloaded_bytes, total_bytes_opt, stage_label)`.
///
/// # Returns
///
/// - `Result<PathBuf, String>` - Final local weight path on success or descriptive error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn download_voice_model_with_progress<F>(
    spec: &BuiltInVoiceModelSpec,
    models_dir: &Path,
    on_progress: &mut F,
) -> Result<PathBuf, String>
where
    F: FnMut(u64, Option<u64>, &str),
{
    let url: &str = spec.get_download_url().trim();
    let filename: &str = spec.get_filename().trim();
    if url.is_empty() || filename.is_empty() {
        return Err(ERR_VOICE_NO_DOWNLOAD_URL.to_string());
    }
    let model_subdir: PathBuf = models_dir.join(spec.get_id().as_str());
    fs::create_dir_all(&model_subdir)
        .map_err(|err: io::Error| format!("create voice model dir failed: {err}"))?;
    let existing_weight: PathBuf = resolve_voice_model_path(models_dir, spec);
    let existing_bytes: u64 = fs::metadata(&existing_weight)
        .ok()
        .filter(|m: &Metadata| m.is_file() && m.len() > 0)
        .map(|m: Metadata| m.len())
        .unwrap_or(0);
    if is_archive_url(url) {
        if existing_bytes == 0 {
            let archive_name: String = filename_from_url(url);
            let archive_path: PathBuf = model_subdir.join(&archive_name);
            let _: u64 = download_url_to_file_with_progress(url, &archive_path, on_progress)?;
            on_progress(0, None, VOICE_STAGE_EXTRACTING);
            extract_archive_into_dir(&archive_path, &model_subdir)?;
            let _: Result<(), io::Error> = fs::remove_file(&archive_path);
        }
        if spec.get_id().as_str() == VOICE_MODEL_ID_MATCHA_ZH_EN {
            let vocoder_dest: PathBuf = model_subdir.join(VOICE_FILE_MATCHA_VOCODER);
            let vocoder_ready: bool = fs::metadata(&vocoder_dest)
                .map(|m: Metadata| m.is_file() && m.len() > 0)
                .unwrap_or(false);
            if !vocoder_ready {
                on_progress(0, None, VOICE_STAGE_VOCODER);
                let _: u64 = download_url_to_file_with_progress(
                    VOICE_URL_MATCHA_VOCODER,
                    &vocoder_dest,
                    on_progress,
                )?;
            }
        }
        let resolved: PathBuf = resolve_voice_model_path(models_dir, spec);
        if resolved.is_file() {
            if existing_bytes > 0 {
                on_progress(
                    existing_bytes,
                    Some(existing_bytes),
                    VOICE_STAGE_REUSED_LOCAL,
                );
            }
            Ok(resolved)
        } else {
            Err(format!(
                "extracted archive for `{}` in {}, but no model weight file was found",
                spec.get_id(),
                model_subdir.display()
            ))
        }
    } else {
        let dest_path: PathBuf = if existing_bytes > 0 {
            existing_weight
        } else {
            let target_file: PathBuf = model_subdir.join(filename);
            let _: u64 = download_url_to_file_with_progress(url, &target_file, on_progress)?;
            target_file
        };
        if spec.get_id().as_str() == VOICE_MODEL_ID_BREEZE2_TW {
            let lexicon_dest: PathBuf = model_subdir.join(VOICE_ASSET_LEXICON_TXT);
            let lexicon_ready: bool = fs::metadata(&lexicon_dest)
                .map(|m: Metadata| m.is_file() && m.len() > 0)
                .unwrap_or(false);
            if !lexicon_ready {
                on_progress(0, None, VOICE_STAGE_BREEZE2_LEXICON);
                let _: u64 = download_url_to_file_with_progress(
                    VOICE_URL_BREEZE2_LEXICON,
                    &lexicon_dest,
                    on_progress,
                )?;
            }
            let tokens_dest: PathBuf = model_subdir.join(VOICE_SHERPA_ARG_TOKENS_FILE);
            let tokens_ready: bool = fs::metadata(&tokens_dest)
                .map(|m: Metadata| m.is_file() && m.len() > 0)
                .unwrap_or(false);
            if !tokens_ready {
                on_progress(0, None, VOICE_STAGE_BREEZE2_TOKENS);
                let _: u64 = download_url_to_file_with_progress(
                    VOICE_URL_BREEZE2_TOKENS,
                    &tokens_dest,
                    on_progress,
                )?;
            }
            let dict_dir: PathBuf = model_subdir.join(VOICE_ASSET_DICT_DIR);
            fs::create_dir_all(&dict_dir)
                .map_err(|err: io::Error| format!("create voice dict dir failed: {err}"))?;
            for dict_name in VOICE_CPPJIEBA_DICT_FILES.iter() {
                let dict_file: PathBuf = dict_dir.join(dict_name);
                let file_ready: bool = fs::metadata(&dict_file)
                    .map(|m: Metadata| m.is_file() && m.len() > 0)
                    .unwrap_or(false);
                if !file_ready {
                    on_progress(0, None, VOICE_STAGE_BREEZE2_DICT);
                    let dict_url: String = format!("{VOICE_URL_CPPJIEBA_BASE}{dict_name}");
                    let _: u64 =
                        download_url_to_file_with_progress(&dict_url, &dict_file, on_progress)?;
                }
            }
        }
        if existing_bytes > 0 {
            on_progress(
                existing_bytes,
                Some(existing_bytes),
                VOICE_STAGE_REUSED_LOCAL,
            );
        }
        Ok(dest_path)
    }
}

/// Downloads an open-source voice model weight file or archive into `<models_dir>/<model_id>/` via atomic temp-file rename and automatic extraction.
///
/// # Arguments
///
/// - `&BuiltInVoiceModelSpec` - Catalog specification describing the weight URL and filename.
/// - `&Path` - Target root directory (`~/.euv-agent/models/voice/`).
///
/// # Returns
///
/// - `Result<PathBuf, String>` - Final local weight path on success or descriptive error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn download_voice_model(
    spec: &BuiltInVoiceModelSpec,
    models_dir: &Path,
) -> Result<PathBuf, String> {
    download_voice_model_with_progress(spec, models_dir, &mut |_: u64, _: Option<u64>, _: &str| {})
}

/// WebAssembly stub rejecting local filesystem model downloads cleanly.
///
/// # Arguments
///
/// - `&BuiltInVoiceModelSpec` - Ignored specification on WebAssembly.
/// - `&Path` - Ignored destination directory on WebAssembly.
///
/// # Returns
///
/// - `Result<PathBuf, String>` - Unsupported error diagnostic on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) fn download_voice_model(
    spec: &BuiltInVoiceModelSpec,
    models_dir: &Path,
) -> Result<PathBuf, String> {
    let _: (&BuiltInVoiceModelSpec, &Path) = (spec, models_dir);
    Err(ERR_VOICE_WASM_UNSUPPORTED.to_string())
}

/// Downloads and extracts the portable cross-platform `sherpa-onnx` voice runner binary (`sherpa-onnx-offline-tts` & `sherpa-onnx-offline`) into `bin_dir` if not already installed.
///
/// # Arguments
///
/// - `&Path` - Target local runner directory (`~/.euv-agent/bin/voice/`).
/// - `&mut F` - Progress callback invoked with `(downloaded_bytes, total_bytes_opt, stage_label)`.
///
/// # Returns
///
/// - `Result<PathBuf, String>` - Path to the ready `sherpa-onnx-offline-tts` executable or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn ensure_voice_runner_installed_with_progress<F>(
    bin_dir: &Path,
    on_progress: &mut F,
) -> Result<PathBuf, String>
where
    F: FnMut(u64, Option<u64>, &str),
{
    if let Some(existing) = resolve_voice_runner_binary_in_dir(bin_dir, &[VOICE_CMD_SHERPA_TTS]) {
        return Ok(existing);
    }
    let runtime_url: &str = open_source_runtime_download_url();
    fs::create_dir_all(bin_dir)
        .map_err(|err: io::Error| format!("create voice bin dir failed: {err}"))?;
    let archive_name: String = filename_from_url(runtime_url);
    let archive_path: PathBuf = bin_dir.join(&archive_name);
    on_progress(0, None, VOICE_STAGE_INSTALLING_RUNNER);
    let _: u64 = download_url_to_file_with_progress(runtime_url, &archive_path, on_progress)?;
    on_progress(0, None, VOICE_STAGE_EXTRACTING);
    extract_archive_into_dir(&archive_path, bin_dir)?;
    let _: Result<(), io::Error> = fs::remove_file(&archive_path);
    resolve_voice_runner_binary_in_dir(bin_dir, &[VOICE_CMD_SHERPA_TTS]).ok_or_else(|| {
        format!(
            "extracted portable voice runtime in {}, but `{VOICE_CMD_SHERPA_TTS}` binary was not found",
            bin_dir.display()
        )
    })
}

/// Appends `dir` into `out` when not already visited in `seen`.
///
/// # Arguments
///
/// - `PathBuf` - Candidate search directory path.
/// - `&mut HashSet<PathBuf>` - Visited directory deduplication set.
/// - `&mut Vec<PathBuf>` - Ordered output search directory list.
#[cfg(not(target_arch = "wasm32"))]
fn push_unique_search_dir(dir: PathBuf, seen: &mut HashSet<PathBuf>, out: &mut Vec<PathBuf>) {
    if seen.insert(dir.clone()) {
        out.push(dir);
    }
}

/// Recursively collects candidate executable search directories rooted at `base` up to `max_depth` levels deep, prioritizing `bin/` subdirectories at every level.
///
/// # Arguments
///
/// - `&Path` - Root directory to inspect.
/// - `usize` - Maximum remaining directory recursion depth.
/// - `&mut HashSet<PathBuf>` - Visited directory deduplication set.
/// - `&mut Vec<PathBuf>` - Ordered output search directory list.
#[cfg(not(target_arch = "wasm32"))]
fn push_runner_search_subdirs(
    base: &Path,
    max_depth: usize,
    seen: &mut HashSet<PathBuf>,
    out: &mut Vec<PathBuf>,
) {
    if !base.is_dir() {
        return;
    }
    let direct_bin: PathBuf = base.join(VOICE_SUBDIR_BIN);
    if direct_bin.is_dir() {
        push_unique_search_dir(direct_bin, seen, out);
    }
    push_unique_search_dir(base.to_path_buf(), seen, out);
    if max_depth == 0 {
        return;
    }
    let Ok(entries) = fs::read_dir(base) else {
        return;
    };
    let mut children: Vec<PathBuf> = entries
        .flatten()
        .map(|e: DirEntry| e.path())
        .filter(|p: &PathBuf| p.is_dir())
        .collect();
    children.sort();
    for child in children.into_iter() {
        push_runner_search_subdirs(&child, max_depth - 1, seen, out);
    }
}

/// Searches `search_dirs` for the first matching executable stem in `names`, automatically appending `.exe` on Windows.
///
/// # Arguments
///
/// - `&[PathBuf]` - Ordered list of directories to scan.
/// - `&[&str]` - Ordered candidate executable stems.
///
/// # Returns
///
/// - `Option<PathBuf>` - First matching executable file path on disk.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_binary_in_search_dirs(
    search_dirs: &[PathBuf],
    names: &[&str],
) -> Option<PathBuf> {
    for name in names.iter() {
        #[cfg(target_os = "windows")]
        let bin_name: String = if name.ends_with(".exe") {
            (*name).to_string()
        } else {
            format!("{name}.exe")
        };
        #[cfg(not(target_os = "windows"))]
        let bin_name: String = (*name).to_string();
        for dir in search_dirs.iter() {
            let candidate: PathBuf = dir.join(&bin_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Resolves a cross-platform open-source voice runner binary inside `bin_dir` (recursively 3 levels deep), `~/.hermes/tools` (recursively 3 levels deep), `PATH`, and standard Unix system bin directories (`/opt/homebrew/bin`, `/usr/local/bin`, `/usr/bin`, `/bin`).
///
/// # Arguments
///
/// - `&Path` - Explicit portable voice runner root directory.
/// - `&[&str]` - Ordered candidate executable stems.
///
/// # Returns
///
/// - `Option<PathBuf>` - First existing executable path on disk.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_voice_runner_binary_in_dir(
    bin_dir: &Path,
    names: &[&str],
) -> Option<PathBuf> {
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut search_dirs: Vec<PathBuf> = Vec::new();
    push_runner_search_subdirs(
        bin_dir,
        VOICE_RUNNER_SEARCH_MAX_DEPTH,
        &mut seen,
        &mut search_dirs,
    );
    if let Some(home) = resolve_voice_home_dir() {
        let hermes_tools: PathBuf = home.join(VOICE_HERMES_DIR).join(VOICE_HERMES_TOOLS_DIR);
        push_runner_search_subdirs(
            &hermes_tools,
            VOICE_RUNNER_SEARCH_MAX_DEPTH,
            &mut seen,
            &mut search_dirs,
        );
    }
    if let Ok(path_var) = env::var(VOICE_ENV_PATH) {
        for dir in env::split_paths(&path_var) {
            push_unique_search_dir(dir, &mut seen, &mut search_dirs);
        }
    }
    #[cfg(unix)]
    for std_dir in VOICE_UNIX_STANDARD_BIN_DIRS.iter() {
        push_unique_search_dir(PathBuf::from(*std_dir), &mut seen, &mut search_dirs);
    }
    resolve_binary_in_search_dirs(&search_dirs, names)
        .map(|bin_path: PathBuf| mirror_runner_binary_for_exec(&bin_path))
}

/// Returns whether a filename represents a dynamic shared library (`.so`, `.so.*`, `.dylib`, or `.dll`).
///
/// # Arguments
///
/// - `&str` - Lowercased or raw file basename to classify.
///
/// # Returns
///
/// - `bool` - `true` when the filename matches a dynamic shared library pattern.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn is_voice_shared_library_name(name: &str) -> bool {
    let lower: String = name.to_ascii_lowercase();
    lower.ends_with(VOICE_SHARED_LIB_EXT_SO)
        || lower.contains(VOICE_SHARED_LIB_MARKER_SO)
        || lower.ends_with(VOICE_SHARED_LIB_EXT_DYLIB)
        || lower.ends_with(VOICE_SHARED_LIB_EXT_DLL)
}

/// Copies a single file from `src` to `dst` when `dst` is missing or differs in size or modification time, then marks `dst` executable (`0o755`) on Unix.
///
/// # Arguments
///
/// - `&Path` - Source binary or shared library path.
/// - `&Path` - Destination mirror path inside an executable filesystem directory.
/// - `bool` - Whether to apply executable permissions (`0o755`) on Unix targets.
///
/// # Returns
///
/// - `bool` - `true` when `dst` exists and is ready after syncing.
#[cfg(not(target_arch = "wasm32"))]
fn sync_exec_mirror_file(src: &Path, dst: &Path, make_exec: bool) -> bool {
    let Ok(src_meta) = fs::metadata(src) else {
        return false;
    };
    let mut needs_copy: bool = true;
    if let Ok(dst_meta) = fs::metadata(dst)
        && dst_meta.len() == src_meta.len()
    {
        let src_mtime: Option<SystemTime> = src_meta.modified().ok();
        let dst_mtime: Option<SystemTime> = dst_meta.modified().ok();
        if let (Some(st), Some(dt)) = (src_mtime, dst_mtime)
            && dt >= st
        {
            needs_copy = false;
        }
    }
    if needs_copy {
        if let Some(parent) = dst.parent()
            && fs::create_dir_all(parent).is_err()
        {
            return false;
        }
        if fs::copy(src, dst).is_err() {
            return false;
        }
    }
    #[cfg(unix)]
    if make_exec {
        let perms: Permissions = Permissions::from_mode(VOICE_EXEC_UNIX_MODE);
        let _: Result<(), io::Error> = fs::set_permissions(dst, perms);
    }
    #[cfg(not(unix))]
    {
        let _: bool = make_exec;
    }
    dst.is_file()
}

/// Recursively mirrors a directory of runner binaries or shared libraries into `dst_dir` with `0o755` permissions on Unix.
///
/// # Arguments
///
/// - `&Path` - Source directory inside persistent storage.
/// - `&Path` - Destination directory inside the executable mirror root.
/// - `bool` - Whether all files inside this directory should receive `0o755` permissions.
#[cfg(not(target_arch = "wasm32"))]
fn mirror_exec_dir_contents(src_dir: &Path, dst_dir: &Path, mark_all_exec: bool) {
    let Ok(entries) = fs::read_dir(src_dir) else {
        return;
    };
    for entry_res in entries {
        let Ok(entry) = entry_res else {
            continue;
        };
        let src_path: PathBuf = entry.path();
        let file_name: OsString = entry.file_name();
        let dst_path: PathBuf = dst_dir.join(&file_name);
        if src_path.is_dir() {
            mirror_exec_dir_contents(&src_path, &dst_path, mark_all_exec);
        } else if src_path.is_file() {
            let name_str: String = file_name.to_string_lossy().into_owned();
            let should_exec: bool = mark_all_exec || is_voice_shared_library_name(&name_str);
            let _: bool = sync_exec_mirror_file(&src_path, &dst_path, should_exec);
        }
    }
}

/// Mirrors a portable voice runner executable and its sibling shared libraries into `exec_root` with `0o755` permissions so binaries persisted on `noexec` storage (such as Android `/storage/emulated/0`) remain executable.
///
/// # Arguments
///
/// - `&Path` - Candidate runner executable path (possibly located on `noexec` shared storage).
/// - `&Path` - Executable mirror root directory (such as Android `getFilesDir()/exec-bin`).
///
/// # Returns
///
/// - `PathBuf` - Mirrored executable path inside `exec_root`, or `runner_bin` unchanged when already executable/system-managed.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn mirror_runner_binary_for_exec_in_dir(runner_bin: &Path, exec_root: &Path) -> PathBuf {
    if !runner_bin.is_file() || exec_root.as_os_str().is_empty() {
        return runner_bin.to_path_buf();
    }
    if runner_bin.starts_with(exec_root) {
        return runner_bin.to_path_buf();
    }
    let raw_str: String = runner_bin.to_string_lossy().into_owned();
    for sys_prefix in VOICE_EXEC_MIRROR_SYSTEM_PREFIXES.iter() {
        if raw_str.starts_with(sys_prefix) {
            return runner_bin.to_path_buf();
        }
    }
    let Some(file_name) = runner_bin.file_name() else {
        return runner_bin.to_path_buf();
    };
    let Some(parent_dir) = runner_bin.parent() else {
        return runner_bin.to_path_buf();
    };
    let parent_name: &str = parent_dir
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or(VOICE_EXEC_FALLBACK_PKG);
    if parent_name == VOICE_SUBDIR_BIN
        && let Some(pkg_root) = parent_dir.parent()
    {
        let pkg_name: &str = pkg_root
            .file_name()
            .and_then(OsStr::to_str)
            .unwrap_or(VOICE_EXEC_FALLBACK_PKG);
        let dst_pkg: PathBuf = exec_root.join(pkg_name);
        let dst_bin_dir: PathBuf = dst_pkg.join(VOICE_SUBDIR_BIN);
        let dst_bin: PathBuf = dst_bin_dir.join(file_name);
        let src_lib_dir: PathBuf = pkg_root.join(VOICE_SUBDIR_LIB);
        if src_lib_dir.is_dir() {
            let dst_lib_dir: PathBuf = dst_pkg.join(VOICE_SUBDIR_LIB);
            mirror_exec_dir_contents(&src_lib_dir, &dst_lib_dir, true);
        }
        if let Ok(entries) = fs::read_dir(parent_dir) {
            for entry_res in entries {
                let Ok(entry) = entry_res else {
                    continue;
                };
                let p: PathBuf = entry.path();
                if p.is_file() {
                    let ename: String = entry.file_name().to_string_lossy().into_owned();
                    if is_voice_shared_library_name(&ename) {
                        let _: bool =
                            sync_exec_mirror_file(&p, &dst_bin_dir.join(entry.file_name()), true);
                    }
                }
            }
        }
        if sync_exec_mirror_file(runner_bin, &dst_bin, true) {
            return dst_bin;
        }
        return runner_bin.to_path_buf();
    }
    let dst_dir: PathBuf = exec_root.join(parent_name);
    let dst_bin: PathBuf = dst_dir.join(file_name);
    if let Ok(entries) = fs::read_dir(parent_dir) {
        for entry_res in entries {
            let Ok(entry) = entry_res else {
                continue;
            };
            let p: PathBuf = entry.path();
            if p.is_file() {
                let ename: String = entry.file_name().to_string_lossy().into_owned();
                if is_voice_shared_library_name(&ename) {
                    let _: bool = sync_exec_mirror_file(&p, &dst_dir.join(entry.file_name()), true);
                }
            }
        }
    }
    if sync_exec_mirror_file(runner_bin, &dst_bin, true) {
        return dst_bin;
    }
    runner_bin.to_path_buf()
}

/// Transparently mirrors `runner_bin` into `EUV_AGENT_EXEC_DIR` (when set in the environment) with `0o755` permissions for `noexec` mobile storage compatibility.
///
/// # Arguments
///
/// - `&Path` - Candidate runner executable path.
///
/// # Returns
///
/// - `PathBuf` - Executable path inside `EUV_AGENT_EXEC_DIR`, or `runner_bin` unchanged when `EUV_AGENT_EXEC_DIR` is unset.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn mirror_runner_binary_for_exec(runner_bin: &Path) -> PathBuf {
    let Ok(raw_exec_dir) = env::var(ENV_VAR_EUV_AGENT_EXEC_DIR) else {
        return runner_bin.to_path_buf();
    };
    let trimmed: &str = raw_exec_dir.trim();
    if trimmed.is_empty() {
        return runner_bin.to_path_buf();
    }
    mirror_runner_binary_for_exec_in_dir(runner_bin, Path::new(trimmed))
}

/// WebAssembly pass-through stub for runner executable mirroring.
///
/// # Arguments
///
/// - `&Path` - Input runner path.
///
/// # Returns
///
/// - `PathBuf` - Unchanged path on WebAssembly.
#[cfg(not(target_arch = "wasm32"))]
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn mirror_runner_binary_for_exec(runner_bin: &Path) -> PathBuf {
    runner_bin.to_path_buf()
}

/// Resolves the best available WAV playback binary inside `search_dirs`, prioritizing built-in OS WAV players (`afplay` on macOS, `paplay`/`aplay` on Linux, `powershell` on Windows) so TTS WAV playback never requires `ffmpeg` or `ffplay`.
///
/// # Arguments
///
/// - `&[PathBuf]` - Candidate directories to search for a WAV player binary.
///
/// # Returns
///
/// - `Option<PathBuf>` - First matching native WAV player or `ffplay` binary path.
#[cfg(all(test, not(target_arch = "wasm32")))]
#[must_use]
pub(crate) fn resolve_wav_player_in_dirs(search_dirs: &[PathBuf]) -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        resolve_binary_in_search_dirs(search_dirs, &[VOICE_CMD_AFPLAY, VOICE_CMD_FFPLAY])
    }
    #[cfg(target_os = "linux")]
    {
        resolve_binary_in_search_dirs(
            search_dirs,
            &[VOICE_CMD_PAPLAY, VOICE_CMD_APLAY, VOICE_CMD_FFPLAY],
        )
    }
    #[cfg(target_os = "windows")]
    {
        resolve_binary_in_search_dirs(search_dirs, &[VOICE_CMD_POWERSHELL, VOICE_CMD_FFPLAY])
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        resolve_binary_in_search_dirs(search_dirs, &[VOICE_CMD_FFPLAY])
    }
}

/// Resolves a cross-platform open-source voice runner binary across `~/.euv-agent/bin/voice/`, `~/.hermes/tools/`, and `PATH`, appending `.exe` automatically on Windows.
///
/// # Arguments
///
/// - `&[&str]` - Ordered candidate executable stems (e.g. `&["sherpa-onnx-offline-tts", "kokoro-tts"]`).
///
/// # Returns
///
/// - `Option<PathBuf>` - First existing executable path on disk.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_voice_runner_binary(names: &[&str]) -> Option<PathBuf> {
    let bin_dir: PathBuf = default_voice_bin_dir();
    resolve_voice_runner_binary_in_dir(&bin_dir, names)
}

/// Applies sibling `lib/` dynamic library search path (`DYLD_LIBRARY_PATH` / `LD_LIBRARY_PATH` / `PATH`) so portable shared `sherpa-onnx` runners resolve `libonnxruntime` and `libsherpa-onnx-*` cleanly without OS configuration.
///
/// # Arguments
///
/// - `&mut Command` - Runner command builder to configure.
/// - `&Path` - Resolved runner executable path.
#[cfg(not(target_arch = "wasm32"))]
fn apply_runner_library_env(cmd: &mut Command, runner_bin: &Path) {
    let Some(bin_parent) = runner_bin.parent() else {
        return;
    };
    let mut lib_candidates: Vec<PathBuf> = Vec::new();
    if let Some(root_dir) = bin_parent.parent() {
        let sibling_lib: PathBuf = root_dir.join(VOICE_SUBDIR_LIB);
        if sibling_lib.is_dir() {
            lib_candidates.push(sibling_lib);
        }
    }
    lib_candidates.push(bin_parent.to_path_buf());
    #[cfg(target_os = "macos")]
    {
        let existing: String = env::var(VOICE_ENV_DYLD_LIBRARY_PATH).unwrap_or_default();
        let mut parts: Vec<String> = lib_candidates
            .iter()
            .map(|p: &PathBuf| p.to_string_lossy().into_owned())
            .collect();
        if !existing.is_empty() {
            parts.push(existing);
        }
        let _: &mut Command = cmd.env(VOICE_ENV_DYLD_LIBRARY_PATH, parts.join(":"));
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        let existing: String = env::var(VOICE_ENV_LD_LIBRARY_PATH).unwrap_or_default();
        let mut parts: Vec<String> = lib_candidates
            .iter()
            .map(|p: &PathBuf| p.to_string_lossy().into_owned())
            .collect();
        if !existing.is_empty() {
            parts.push(existing);
        }
        let _: &mut Command = cmd.env(VOICE_ENV_LD_LIBRARY_PATH, parts.join(":"));
    }
    #[cfg(target_os = "windows")]
    {
        let existing: String = env::var(VOICE_ENV_PATH).unwrap_or_default();
        let mut parts: Vec<String> = lib_candidates
            .iter()
            .map(|p: &PathBuf| p.to_string_lossy().into_owned())
            .collect();
        if !existing.is_empty() {
            parts.push(existing);
        }
        let _: &mut Command = cmd.env(VOICE_ENV_PATH, parts.join(";"));
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "linux",
        target_os = "android",
        target_os = "windows"
    )))]
    {
        let _: (&mut Command, Vec<PathBuf>) = (cmd, lib_candidates);
    }
}

/// Locates a named asset file (`tokens.txt`, `voices.bin`, `lexicon.txt`, `vocos-*.onnx`) in `base_dir` or one sibling/parent directory up.
///
/// # Arguments
///
/// - `&Path` - Primary model directory containing the `.onnx` weight.
/// - `&Path` - Outer model root directory (`<models_dir>/<model_id>`).
/// - `&str` - Target asset filename.
///
/// # Returns
///
/// - `Option<PathBuf>` - First existing asset file path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn find_model_asset_file(base_dir: &Path, outer_dir: &Path, filename: &str) -> Option<PathBuf> {
    let direct: PathBuf = base_dir.join(filename);
    if direct.is_file() {
        return Some(direct);
    }
    let outer: PathBuf = outer_dir.join(filename);
    if outer.is_file() {
        return Some(outer);
    }
    None
}

/// Locates a named asset subdirectory (`espeak-ng-data`, `dict`) in `base_dir` or `outer_dir`.
///
/// # Arguments
///
/// - `&Path` - Primary model directory containing the `.onnx` weight.
/// - `&Path` - Outer model root directory (`<models_dir>/<model_id>`).
/// - `&str` - Target subdirectory name.
///
/// # Returns
///
/// - `Option<PathBuf>` - First existing subdirectory path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn find_model_asset_dir(base_dir: &Path, outer_dir: &Path, dirname: &str) -> Option<PathBuf> {
    let direct: PathBuf = base_dir.join(dirname);
    if direct.is_dir() {
        return Some(direct);
    }
    let outer: PathBuf = outer_dir.join(dirname);
    if outer.is_dir() {
        return Some(outer);
    }
    None
}

/// Locates a Chinese `cppjieba` segmentation `dict/` directory inside the target model directory or any sibling installed voice model under `models_dir`.
///
/// # Arguments
///
/// - `&Path` - Primary model directory containing the `.onnx` weight.
/// - `&Path` - Outer model root directory (`<models_dir>/<model_id>`).
/// - `&Path` - Root voice models directory (`~/.euv-agent/models/voice/`).
///
/// # Returns
///
/// - `Option<PathBuf>` - Resolved `dict/` directory path containing `jieba.dict.utf8`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn find_model_dict_dir(base_dir: &Path, outer_dir: &Path, models_dir: &Path) -> Option<PathBuf> {
    if let Some(local_dict) = find_model_asset_dir(base_dir, outer_dir, VOICE_ASSET_DICT_DIR) {
        return Some(local_dict);
    }
    let primary_file: &str = VOICE_CPPJIEBA_DICT_FILES[0];
    let entries: ReadDir = fs::read_dir(models_dir).ok()?;
    for entry_res in entries {
        let Ok(entry) = entry_res else {
            continue;
        };
        let sub_path: PathBuf = entry.path();
        if !sub_path.is_dir() {
            continue;
        }
        let direct_dict: PathBuf = sub_path.join(VOICE_ASSET_DICT_DIR);
        if direct_dict.join(primary_file).is_file() {
            return Some(direct_dict);
        }
        if let Ok(nested_entries) = fs::read_dir(&sub_path) {
            for nested_res in nested_entries {
                let Ok(nested) = nested_res else {
                    continue;
                };
                let nested_dict: PathBuf = nested.path().join(VOICE_ASSET_DICT_DIR);
                if nested_dict.join(primary_file).is_file() {
                    return Some(nested_dict);
                }
            }
        }
    }
    None
}

/// Lists all discovered open-source local voice runner binaries present on this machine.
///
/// # Returns
///
/// - `Vec<String>` - Discovered runner binary names (`sherpa-onnx-offline-tts`, `whisper-cli`, `piper`, `ffmpeg`, etc.).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn list_open_source_voice_runners() -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for name in VOICE_ALL_OPEN_RUNNERS.iter() {
        if resolve_voice_runner_binary(&[*name]).is_some() {
            found.push((*name).to_string());
        }
    }
    found
}

/// WebAssembly stub returning an empty open-source runner list.
///
/// # Returns
///
/// - `Vec<String>` - Always empty on WebAssembly.
#[cfg(not(target_arch = "wasm32"))]
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn list_open_source_voice_runners() -> Vec<String> {
    Vec::new()
}

/// Returns `true` when `text` contains at least one CJK ideograph for bilingual speech routing.
///
/// # Arguments
///
/// - `&str` - Input text to inspect.
///
/// # Returns
///
/// - `bool` - `true` when any CJK Unified Ideograph or CJK punctuation character is present.
#[must_use]
pub(crate) fn text_contains_cjk(text: &str) -> bool {
    text.chars().any(|ch: char| {
        let code: u32 = ch as u32;
        (0x3400..=0x4DBF).contains(&code)
            || (0x4E00..=0x9FFF).contains(&code)
            || (0xF900..=0xFAFF).contains(&code)
            || (0x3000..=0x303F).contains(&code)
    })
}

/// Converts a normalized `tts_rate` multiplier (`0.5..=2.0`) into integer words-per-minute (`90..=360`).
///
/// # Arguments
///
/// - `f32` - Normalized speech rate multiplier.
///
/// # Returns
///
/// - `u32` - Clamped words-per-minute rate.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn tts_rate_to_macos_wpm(tts_rate: f32) -> u32 {
    let safe_rate: f32 = if tts_rate.is_finite() {
        safe_clamp_f32(tts_rate, VOICE_TTS_RATE_MIN, VOICE_TTS_RATE_MAX)
    } else {
        VOICE_TTS_RATE_DEFAULT
    };
    let raw_wpm: u32 = (VOICE_MACOS_BASE_WPM * safe_rate).round() as u32;
    raw_wpm.clamp(VOICE_MACOS_MIN_WPM, VOICE_MACOS_MAX_WPM)
}

/// Removes `<think>...</think>` reasoning blocks from raw assistant output unless doing so leaves empty text.
///
/// # Arguments
///
/// - `&str` - Raw assistant Markdown response.
///
/// # Returns
///
/// - `String` - Response text with hidden reasoning traces stripped when answer prose exists.
fn strip_thinking_blocks_for_speech(raw: &str) -> String {
    let mut out: String = String::with_capacity(raw.len());
    let mut cursor: usize = 0;
    while cursor < raw.len() {
        let rest: &str = &raw[cursor..];
        let Some(open_rel) = rest.find(VOICE_TAG_THINK_OPEN) else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..open_rel]);
        let after_open: usize = cursor + open_rel + VOICE_TAG_THINK_OPEN.len();
        if let Some(close_rel) = raw[after_open..].find(VOICE_TAG_THINK_CLOSE) {
            cursor = after_open + close_rel + VOICE_TAG_THINK_CLOSE.len();
        } else {
            break;
        }
    }
    out
}

/// Returns `true` when `trimmed` is a Markdown thematic break (`---`, `***`, `___`).
///
/// # Arguments
///
/// - `&str` - Trimmed single Markdown line.
///
/// # Returns
///
/// - `bool` - `true` when the line is purely a horizontal rule.
fn is_markdown_horizontal_rule(trimmed: &str) -> bool {
    if trimmed.len() < 3 {
        return false;
    }
    let mut marker: Option<char> = None;
    let mut count: usize = 0;
    for ch in trimmed.chars() {
        if ch.is_whitespace() {
            continue;
        }
        if matches!(ch, '-' | '*' | '_') {
            if let Some(prev) = marker
                && prev != ch
            {
                return false;
            }
            marker = Some(ch);
            count += 1;
        } else {
            return false;
        }
    }
    count >= 3
}

/// Returns `true` when `trimmed` is a Markdown table divider row (`| --- | :---: |`).
///
/// # Arguments
///
/// - `&str` - Trimmed single Markdown line.
///
/// # Returns
///
/// - `bool` - `true` when the line contains only table separator glyphs.
fn is_markdown_table_separator(trimmed: &str) -> bool {
    trimmed.contains('-')
        && trimmed
            .chars()
            .all(|ch: char| matches!(ch, '|' | '-' | ':' | ' ' | '\t'))
}

/// Strips leading Markdown block markers (`#`, `>`, `- `, `* `, `+ `, `1. `) from one display line.
///
/// # Arguments
///
/// - `&str` - Trimmed single Markdown line.
///
/// # Returns
///
/// - `&str` - Clean prose slice without block syntax prefixes.
fn strip_block_markdown_prefix(trimmed: &str) -> &str {
    let mut line: &str = trimmed;
    loop {
        if let Some(after_quote) = line.strip_prefix('>') {
            line = after_quote.trim_start();
            continue;
        }
        let hashes: usize = line.bytes().take_while(|b: &u8| *b == b'#').count();
        if hashes > 0 && hashes <= 6 {
            let after_hash: &str = &line[hashes..];
            if after_hash.is_empty() || after_hash.starts_with(' ') || after_hash.starts_with('\t')
            {
                line = after_hash.trim_start();
                continue;
            }
        }
        if let Some(after_bullet) = line
            .strip_prefix("- ")
            .or_else(|| line.strip_prefix("* "))
            .or_else(|| line.strip_prefix("+ "))
        {
            line = after_bullet.trim_start();
            continue;
        }
        let digit_len: usize = line.bytes().take_while(|b: &u8| b.is_ascii_digit()).count();
        if digit_len > 0 {
            let after_digits: &str = &line[digit_len..];
            if let Some(after_dot) = after_digits
                .strip_prefix(". ")
                .or_else(|| after_digits.strip_prefix(") "))
            {
                line = after_dot.trim_start();
                continue;
            }
        }
        break;
    }
    line
}

/// Strips inline Markdown formatting (`[label](url)`, `**bold**`, `*em*`, `` `code` ``, `~~strike~~`) while preserving exact displayed prose.
///
/// # Arguments
///
/// - `&str` - Single block-stripped Markdown line.
///
/// # Returns
///
/// - `String` - Clean spoken text preserving all displayed prose.
fn strip_inline_markdown_for_speech(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out: String = String::with_capacity(line.len());
    let mut idx: usize = 0;
    while idx < chars.len() {
        let ch: char = chars[idx];
        if ch == '!' && idx + 1 < chars.len() && chars[idx + 1] == '[' {
            idx += 1;
            continue;
        }
        if ch == '['
            && let Some(close_rel) = chars[idx + 1..].iter().position(|c: &char| *c == ']')
        {
            let close_idx: usize = idx + 1 + close_rel;
            if close_idx + 1 < chars.len()
                && chars[close_idx + 1] == '('
                && let Some(paren_rel) =
                    chars[close_idx + 2..].iter().position(|c: &char| *c == ')')
            {
                let label: String = chars[idx + 1..close_idx].iter().collect();
                out.push_str(&strip_inline_markdown_for_speech(&label));
                idx = close_idx + 2 + paren_rel + 1;
                continue;
            }
        }
        if matches!(ch, '`' | '*' | '~') {
            idx += 1;
            continue;
        }
        if ch == '_' {
            let prev_alnum: bool = idx > 0 && chars[idx - 1].is_alphanumeric();
            let next_alnum: bool = idx + 1 < chars.len() && chars[idx + 1].is_alphanumeric();
            if prev_alnum && next_alnum {
                out.push(ch);
            }
            idx += 1;
            continue;
        }
        out.push(ch);
        idx += 1;
    }
    out.split_whitespace()
        .filter(|tok: &&str| {
            let trimmed: &str =
                tok.trim_matches(|c: char| matches!(c, '(' | ')' | '<' | '>' | '"'));
            !trimmed.starts_with(VOICE_URL_PREFIX_HTTPS)
                && !trimmed.starts_with(VOICE_URL_PREFIX_HTTP)
        })
        .collect::<Vec<&str>>()
        .join(" ")
}

/// Returns the auto-tuned CPU thread count (`1..=4`) for local ONNX and Whisper voice runners, reserving cores for the UI render pipeline.
///
/// # Returns
///
/// - `usize` - Clamped background worker thread count derived from `available_parallelism`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn optimal_voice_cpu_threads() -> usize {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let cpus: usize = available_parallelism()
            .map(|n: NonZeroUsize| n.get())
            .unwrap_or(4);
        (cpus / 2).clamp(1, VOICE_UI_SAFE_MAX_CPU_THREADS)
    }
    #[cfg(target_arch = "wasm32")]
    {
        VOICE_MIN_CPU_THREADS
    }
}

/// Converts a speech rate multiplier (`0.5..=2.0`) into a quantized 5%-step cache bucket key.
///
/// # Arguments
///
/// - `f32` - Normalized TTS playback rate multiplier.
///
/// # Returns
///
/// - `u16` - Quantized integer rate bucket (`10..=40`).
#[must_use]
pub(crate) fn tts_rate_to_speed_bucket(tts_rate: f32) -> u16 {
    let clamped: f32 = if tts_rate.is_finite() {
        safe_clamp_f32(tts_rate, VOICE_TTS_RATE_MIN, VOICE_TTS_RATE_MAX)
    } else {
        VOICE_TTS_RATE_DEFAULT
    };
    (clamped * 20.0).round() as u16
}

/// Normalizes short spoken phrase text for case-insensitive whitespace-collapsed RAM LRU cache lookups.
///
/// # Arguments
///
/// - `&str` - Spoken phrase candidate.
///
/// # Returns
///
/// - `String` - Normalized lowercase collapsed phrase string.
#[must_use]
pub(crate) fn normalize_phrase_cache_text(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ")
        .trim()
        .to_lowercase()
}

/// Generates a pure-Rust 55ms soft sine-fade acoustic feedback earcon chime (`s16le` mono PCM samples, zero external audio assets).
///
/// # Arguments
///
/// - `VoiceEarconKind` - Semantic earcon cue (`CallConnected`, `SpeechEnded`, or `BargeIn`).
/// - `u32` - Target PCM sample rate in Hz (e.g. `22_050` or `16_000`).
///
/// # Returns
///
/// - `Vec<i16>` - Smoothly enveloped signed 16-bit mono PCM samples (`55ms` duration).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn generate_earcon_pcm_i16(kind: VoiceEarconKind, sample_rate_hz: u32) -> Vec<i16> {
    let sr: u32 = sample_rate_hz.max(8_000);
    let total_samples: usize = ((u64::from(sr).saturating_mul(u64::from(VOICE_EARCON_DURATION_MS)))
        / 1_000)
        .max(64) as usize;
    let (freq_start, freq_end): (f32, f32) = match kind {
        VoiceEarconKind::CallConnected => (880.0, 1_174.66),
        VoiceEarconKind::SpeechEnded => (783.99, 783.99),
        VoiceEarconKind::BargeIn => (740.0, 587.33),
    };
    let mut out: Vec<i16> = Vec::with_capacity(total_samples);
    let denom: f32 = (total_samples.saturating_sub(1)).max(1) as f32;
    let sr_f: f32 = sr as f32;
    let mut phase: f32 = 0.0;
    for idx in 0..total_samples {
        let progress: f32 = (idx as f32) / denom;
        let freq: f32 = freq_start + (freq_end - freq_start) * progress;
        phase += 2.0 * PI * freq / sr_f;
        let hann: f32 = 0.5 * (1.0 - (2.0 * PI * progress).cos());
        let sample_f: f32 = phase.sin() * hann * VOICE_EARCON_AMPLITUDE * 32_767.0;
        let sample_i16: i16 = safe_clamp_f32(sample_f.round(), -32_767.0, 32_767.0) as i16;
        out.push(sample_i16);
    }
    out
}

/// Maps a configured Kokoro speaker name or numeric ID to its 0-based `sherpa-onnx` `--sid` speaker index (`zf_xiaobei=45`, `zf_xiaoni=46`, `zf_xiaoxiao=47`, `zf_xiaoyi=48`, defaulting to `47` for CJK text and `0` for English).
///
/// # Arguments
///
/// - `&str` - Configured `tts_voice_name` string (may be empty, a named speaker, or an integer ID).
/// - `&str` - Spoken text used to select Chinese (`47`) vs English (`0`) default when `voice_name` is empty.
///
/// # Returns
///
/// - `i32` - Resolved non-negative Kokoro speaker ID.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_kokoro_speaker_id(voice_name: &str, text: &str) -> i32 {
    let trimmed: &str = voice_name.trim();
    if trimmed.is_empty() {
        return if text_contains_cjk(text) {
            VOICE_KOKORO_SID_XIAOXIAO
        } else {
            0
        };
    }
    let lower: String = trimmed.to_ascii_lowercase();
    if lower == VOICE_KOKORO_VOICE_XIAOBEI {
        return VOICE_KOKORO_SID_XIAOBEI;
    }
    if lower == VOICE_KOKORO_VOICE_XIAONI {
        return VOICE_KOKORO_SID_XIAONI;
    }
    if lower == VOICE_KOKORO_VOICE_XIAOXIAO {
        return VOICE_KOKORO_SID_XIAOXIAO;
    }
    if lower == VOICE_KOKORO_VOICE_XIAOYI {
        return VOICE_KOKORO_SID_XIAOYI;
    }
    if let Ok(parsed) = lower.parse::<i32>()
        && parsed >= 0
    {
        return parsed;
    }
    if text_contains_cjk(text) {
        VOICE_KOKORO_SID_XIAOXIAO
    } else {
        0
    }
}

/// Normalizes punctuation, digits, and whitespace so Taiwanese Breeze2 VITS (`zh-TW` Bopomofo `tokens.txt`) produces natural pauses without dropping characters.
///
/// # Arguments
///
/// - `&str` - Spoken UTF-8 text (Traditional Chinese, Simplified Chinese, or mixed punctuation/digits).
///
/// # Returns
///
/// - `String` - Normalized text using only Breeze2-supported punctuation (`，`, `。`, `！`, `？`, `—`, `…`) and spoken Chinese digits.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn normalize_breeze2_tw_text(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let len: usize = chars.len();
    let mut out: String = String::with_capacity(text.len().saturating_add(16));
    let mut idx: usize = 0;
    let mut last_punct: Option<char> = None;
    while idx < len {
        let ch: char = chars[idx];
        if ch == '.' && idx + 2 < len && chars[idx + 1] == '.' && chars[idx + 2] == '.' {
            if last_punct != Some('…') {
                out.push('…');
                last_punct = Some('…');
            }
            idx += 3;
            continue;
        }
        if ch == '…' && idx + 1 < len && chars[idx + 1] == '…' {
            if last_punct != Some('…') {
                out.push('…');
                last_punct = Some('…');
            }
            idx += 2;
            continue;
        }
        if (ch == '-' && idx + 1 < len && chars[idx + 1] == '-')
            || (ch == '—' && idx + 1 < len && chars[idx + 1] == '—')
        {
            if last_punct != Some('—') {
                out.push('—');
                last_punct = Some('—');
            }
            idx += 2;
            continue;
        }
        if ch.is_ascii_digit() {
            let digit_idx: usize = (ch as u8 - b'0') as usize;
            out.push(VOICE_TW_DIGITS[digit_idx]);
            last_punct = None;
            idx += 1;
            continue;
        }
        if ch == '.'
            && idx > 0
            && idx + 1 < len
            && chars[idx - 1].is_ascii_digit()
            && chars[idx + 1].is_ascii_digit()
        {
            out.push(VOICE_TW_DECIMAL_CHAR);
            last_punct = None;
            idx += 1;
            continue;
        }
        let mapped_punct: Option<char> = match ch {
            ',' | ';' | ':' | '；' | '：' | '、' | '，' | '\n' | '\r' | '\t' => Some('，'),
            '.' | '。' => Some('。'),
            '!' | '！' => Some('！'),
            '?' | '？' => Some('？'),
            '—' => Some('—'),
            '…' => Some('…'),
            _ => None,
        };
        if let Some(punct) = mapped_punct {
            if !out.is_empty() && last_punct.is_none() {
                out.push(punct);
                last_punct = Some(punct);
            }
            idx += 1;
            continue;
        }
        if matches!(
            ch,
            '"' | '\''
                | '「'
                | '」'
                | '『'
                | '』'
                | '“'
                | '”'
                | '‘'
                | '’'
                | '('
                | ')'
                | '（'
                | '）'
                | '['
                | ']'
                | '【'
                | '】'
                | '《'
                | '》'
                | '〈'
                | '〉'
                | '*'
                | '_'
                | '#'
                | '~'
        ) {
            idx += 1;
            continue;
        }
        if ch.is_whitespace() {
            if !out.is_empty() && !out.ends_with(' ') && last_punct.is_none() {
                out.push(' ');
            }
            idx += 1;
            continue;
        }
        out.push(ch);
        last_punct = None;
        idx += 1;
    }
    out.trim().to_string()
}

/// Converts normalized floating-point audio samples (`-1.0..=1.0`) to packed little-endian `s16le` PCM bytes with safe peak loudness normalization for quiet VITS models.
///
/// # Arguments
///
/// - `&[f32]` - Mono floating-point audio samples returned by ONNX TTS inference.
///
/// # Returns
///
/// - `Vec<u8>` - Packed little-endian signed 16-bit mono PCM bytes (`samples.len() * 2` bytes).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn float_samples_to_pcm_le_bytes(samples: &[f32]) -> Vec<u8> {
    let mut max_abs: f32 = 0.0;
    for &sample in samples.iter() {
        if sample.is_finite() {
            let abs_val: f32 = sample.abs();
            if abs_val > max_abs {
                max_abs = abs_val;
            }
        }
    }
    let gain: f32 = if max_abs > VOICE_PCM_NORM_MIN_PEAK && max_abs < VOICE_PCM_NORM_TRIGGER_PEAK {
        (VOICE_PCM_NORM_TARGET_PEAK / max_abs).min(VOICE_PCM_NORM_MAX_GAIN)
    } else {
        1.0
    };
    let total_len: usize = samples.len();
    let apply_clip_smoothing: bool = total_len >= 256;
    let fade_len: usize = if apply_clip_smoothing {
        (total_len / 20).clamp(1, VOICE_TTS_EDGE_FADE_SAMPLES)
    } else {
        0
    };
    let pad_samples: usize = if apply_clip_smoothing {
        VOICE_TTS_TRAILING_PAD_SAMPLES
    } else {
        0
    };
    let mut bytes: Vec<u8> =
        Vec::with_capacity(total_len.saturating_add(pad_samples).saturating_mul(2));
    for (idx, &sample) in samples.iter().enumerate() {
        let mut env: f32 = 1.0;
        if apply_clip_smoothing && total_len > fade_len.saturating_mul(2) {
            if idx < fade_len {
                let t: f32 = (idx as f32) / (fade_len as f32);
                env = 0.5 - 0.5 * (t * PI).cos();
            } else if idx + fade_len >= total_len {
                let rem: usize = total_len.saturating_sub(1).saturating_sub(idx);
                let t: f32 = (rem as f32) / (fade_len as f32);
                env = 0.5 - 0.5 * (t * PI).cos();
            }
        }
        let clean: f32 = if sample.is_finite() {
            safe_clamp_f32(sample * gain * env, -1.0, 1.0)
        } else {
            0.0
        };
        let quant: i16 = safe_clamp_f32((clean * 32_767.0).round(), -32_767.0, 32_767.0) as i16;
        bytes.extend_from_slice(&quant.to_le_bytes());
    }
    if pad_samples > 0 {
        bytes.resize(bytes.len().saturating_add(pad_samples.saturating_mul(2)), 0);
    }
    bytes
}

/// Encodes signed 16-bit mono PCM samples into packed little-endian `s16le` bytes.
///
/// # Arguments
///
/// - `&[i16]` - Signed 16-bit PCM samples.
///
/// # Returns
///
/// - `Vec<u8>` - Packed little-endian raw PCM byte buffer (`samples.len() * 2` bytes).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn pcm_i16_to_le_bytes(samples: &[i16]) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::with_capacity(samples.len().saturating_mul(2));
    for &sample in samples.iter() {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    bytes
}

/// Parses a standard RIFF/WAVE file byte slice to extract `(sample_rate_hz, raw_s16le_pcm_bytes)` in RAM without touching disk.
///
/// # Arguments
///
/// - `&[u8]` - Complete RIFF/WAVE binary payload.
///
/// # Returns
///
/// - `Option<(u32, Vec<u8>)>` - Extracted PCM sample rate in Hz and raw `data` chunk bytes when valid.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn parse_wav_pcm_bytes(wav_bytes: &[u8]) -> Option<(u32, Vec<u8>)> {
    if wav_bytes.len() < 44 {
        return None;
    }
    if &wav_bytes[0..4] != VOICE_WAV_RIFF_MAGIC || &wav_bytes[8..12] != VOICE_WAV_WAVE_MAGIC {
        return None;
    }
    let mut cursor: usize = 12;
    let mut sample_rate_hz: u32 = VOICE_DEFAULT_RAW_PCM_RATE;
    let mut pcm_data: Option<Vec<u8>> = None;
    while cursor.saturating_add(8) <= wav_bytes.len() {
        let chunk_id: &[u8] = &wav_bytes[cursor..cursor + 4];
        let size_bytes: [u8; 4] = [
            wav_bytes[cursor + 4],
            wav_bytes[cursor + 5],
            wav_bytes[cursor + 6],
            wav_bytes[cursor + 7],
        ];
        let chunk_size: usize = u32::from_le_bytes(size_bytes) as usize;
        let data_start: usize = cursor + 8;
        let data_end: usize = data_start.saturating_add(chunk_size).min(wav_bytes.len());
        if chunk_id == VOICE_WAV_FMT_MAGIC && data_end.saturating_sub(data_start) >= 16 {
            let sr_bytes: [u8; 4] = [
                wav_bytes[data_start + 4],
                wav_bytes[data_start + 5],
                wav_bytes[data_start + 6],
                wav_bytes[data_start + 7],
            ];
            let parsed_sr: u32 = u32::from_le_bytes(sr_bytes);
            if parsed_sr >= 8_000 {
                sample_rate_hz = parsed_sr;
            }
        } else if chunk_id == VOICE_WAV_DATA_MAGIC {
            pcm_data = Some(wav_bytes[data_start..data_end].to_vec());
            break;
        }
        let padded: usize = chunk_size.saturating_add(chunk_size % 2);
        let next_cursor: usize = data_start.saturating_add(padded);
        if next_cursor <= cursor {
            break;
        }
        cursor = next_cursor;
    }
    pcm_data.map(|bytes: Vec<u8>| (sample_rate_hz, bytes))
}

/// Wraps raw mono 16-bit little-endian PCM bytes into an in-memory RIFF/WAVE container.
///
/// # Arguments
///
/// - `u32` - Mono PCM sample rate in Hz.
/// - `&[u8]` - Raw little-endian signed 16-bit PCM byte buffer.
///
/// # Returns
///
/// - `Vec<u8>` - Complete RIFF/WAVE binary payload.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn encode_pcm_le_to_wav_bytes(sample_rate_hz: u32, pcm_le_bytes: &[u8]) -> Vec<u8> {
    let sr: u32 = sample_rate_hz.max(8_000);
    let data_len: u32 = pcm_le_bytes.len().min(u32::MAX as usize) as u32;
    let riff_size: u32 = 36u32.saturating_add(data_len);
    let byte_rate: u32 = sr.saturating_mul(2);
    let mut out: Vec<u8> = Vec::with_capacity(44usize.saturating_add(pcm_le_bytes.len()));
    out.extend_from_slice(VOICE_WAV_RIFF_MAGIC);
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(VOICE_WAV_WAVE_MAGIC);
    out.extend_from_slice(VOICE_WAV_FMT_MAGIC);
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&sr.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(VOICE_WAV_DATA_MAGIC);
    out.extend_from_slice(&data_len.to_le_bytes());
    out.extend_from_slice(pcm_le_bytes);
    out
}

/// Wraps signed 16-bit mono PCM samples into an in-memory RIFF/WAVE container without invoking `ffmpeg`.
///
/// # Arguments
///
/// - `u32` - Mono PCM sample rate in Hz.
/// - `&[i16]` - Signed 16-bit mono PCM samples.
///
/// # Returns
///
/// - `Vec<u8>` - Complete RIFF/WAVE binary payload.
#[cfg(test)]
#[must_use]
pub(crate) fn encode_pcm_i16_to_wav_bytes(sample_rate_hz: u32, samples: &[i16]) -> Vec<u8> {
    let raw_le: Vec<u8> = pcm_i16_to_le_bytes(samples);
    encode_pcm_le_to_wav_bytes(sample_rate_hz, &raw_le)
}

/// Sequentially touches up to `max_bytes` of a local model file to warm the OS filesystem page cache asynchronously.
///
/// # Arguments
///
/// - `&Path` - Local model weight path on disk.
/// - `usize` - Maximum number of leading bytes to read into the OS page cache.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn warm_file_os_page_cache(path: &Path, max_bytes: usize) {
    let Ok(mut file) = File::open(path) else {
        return;
    };
    let mut buf: Vec<u8> = vec![0u8; VOICE_PREWARM_CHUNK_BYTES];
    let mut total: usize = 0;
    while total < max_bytes {
        let to_read: usize = (max_bytes - total).min(buf.len());
        match file.read(&mut buf[..to_read]) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                total = total.saturating_add(n);
            }
        }
    }
}

/// Converts a raw displayed assistant Markdown message into clean natural spoken prose matching on-screen text while stripping hidden `euv-ui`/`subagent` JSON fences and Markdown markers.
///
/// # Arguments
///
/// - `&str` - Raw displayed assistant response text.
///
/// # Returns
///
/// - `String` - Sanitized natural spoken text ready for local open-source TTS.
#[must_use]
pub(crate) fn prepare_spoken_response_text(raw: &str) -> String {
    let without_think: String = strip_thinking_blocks_for_speech(raw);
    let mut lines_out: Vec<String> = Vec::new();
    let mut active_fence: Option<&'static str> = None;
    let mut has_visible_code_block: bool = false;
    let mut code_has_cjk: bool = false;
    for raw_line in without_think.lines() {
        let trimmed: &str = raw_line.trim();
        if let Some(fence_tok) = active_fence {
            if trimmed.starts_with(fence_tok) {
                active_fence = None;
            } else if has_visible_code_block && !code_has_cjk && text_contains_cjk(trimmed) {
                code_has_cjk = true;
            }
            continue;
        }
        let opened_fence: Option<(&'static str, &str)> =
            if let Some(rest) = trimmed.strip_prefix(VOICE_FENCE_BACKTICK) {
                Some((VOICE_FENCE_BACKTICK, rest))
            } else {
                trimmed
                    .strip_prefix(VOICE_FENCE_TILDE)
                    .map(|rest: &str| (VOICE_FENCE_TILDE, rest))
            };
        if let Some((fence_tok, info)) = opened_fence {
            let lang: String = info
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_ascii_lowercase();
            let is_hidden: bool = VOICE_HIDDEN_FENCE_LANGS.contains(&lang.as_str());
            if !is_hidden {
                has_visible_code_block = true;
            }
            active_fence = Some(fence_tok);
            continue;
        }
        if trimmed.is_empty()
            || is_markdown_horizontal_rule(trimmed)
            || is_markdown_table_separator(trimmed)
        {
            continue;
        }
        let block_clean: &str = strip_block_markdown_prefix(trimmed);
        let inline_clean: String = strip_inline_markdown_for_speech(block_clean);
        if !inline_clean.is_empty() {
            lines_out.push(inline_clean);
        }
    }
    let joined: String = lines_out.join("\n");
    if !joined.is_empty() {
        return joined;
    }
    if has_visible_code_block {
        if code_has_cjk || text_contains_cjk(raw) {
            VOICE_CODE_ONLY_FALLBACK_ZH.to_string()
        } else {
            VOICE_CODE_ONLY_FALLBACK_EN.to_string()
        }
    } else {
        String::new()
    }
}

/// Builds the JSON request body for an OpenAI-compatible `POST /v1/audio/speech` synthesis request.
///
/// # Arguments
///
/// - `&VoiceConfig` - Active voice configuration providing API model, voice name, and speed.
/// - `&str` - Non-empty input text to synthesize.
/// - `bool` - Whether to request `wav` (`true`) or `mp3` (`false`) output format.
///
/// # Returns
///
/// - `Value` - Structured JSON payload ready for serialization.
#[must_use]
pub(crate) fn build_openai_tts_payload(
    config: &VoiceConfig,
    text: &str,
    prefer_wav: bool,
) -> Value {
    let clean: VoiceConfig = config.sanitized();
    let voice: &str = if clean.get_tts_voice_name().is_empty() {
        VOICE_OPENAI_DEFAULT_VOICE
    } else {
        clean.get_tts_voice_name().as_str()
    };
    let format: &str = if prefer_wav {
        VOICE_OPENAI_FORMAT_WAV
    } else {
        VOICE_OPENAI_FORMAT_MP3
    };
    let mut map: Map<String, Value> = Map::new();
    let _: Option<Value> = map.insert(
        VOICE_JSON_FIELD_MODEL.to_string(),
        Value::String(clean.get_api_tts_model().clone()),
    );
    let _: Option<Value> = map.insert(
        VOICE_JSON_FIELD_INPUT.to_string(),
        Value::String(text.to_string()),
    );
    let _: Option<Value> = map.insert(
        VOICE_JSON_FIELD_VOICE.to_string(),
        Value::String(voice.to_string()),
    );
    let _: Option<Value> = map.insert(
        VOICE_JSON_FIELD_RESPONSE_FORMAT.to_string(),
        Value::String(format.to_string()),
    );
    let _: Option<Value> = map.insert(
        VOICE_JSON_FIELD_SPEED.to_string(),
        Value::from(f64::from(clean.get_tts_rate())),
    );
    Value::Object(map)
}

/// Builds an RFC 7578 `multipart/form-data` body for an OpenAI-compatible `POST /v1/audio/transcriptions` request.
///
/// # Arguments
///
/// - `&str` - Multipart boundary token without leading `--`.
/// - `&[u8]` - Raw audio file bytes.
/// - `&str` - Uploaded audio filename (e.g. `"recording.wav"`).
/// - `&str` - Upstream transcription model identifier (e.g. `"whisper-1"`).
/// - `&str` - BCP-47 language tag or `"auto"` to omit the language hint.
///
/// # Returns
///
/// - `Vec<u8>` - Complete multipart HTTP request body bytes.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_openai_stt_multipart_body(
    boundary: &str,
    audio_bytes: &[u8],
    filename: &str,
    model_id: &str,
    language: &str,
) -> Vec<u8> {
    let mut body: Vec<u8> = Vec::with_capacity(audio_bytes.len() + 512);
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"model\"\r\n\r\n{model_id}\r\n"
        )
        .as_bytes(),
    );
    let lang_trimmed: &str = language.trim();
    if !lang_trimmed.is_empty() && !lang_trimmed.eq_ignore_ascii_case(VOICE_LANG_AUTO) {
        let iso_lang: &str = lang_trimmed
            .split(['-', '_'])
            .next()
            .unwrap_or(lang_trimmed);
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"language\"\r\n\r\n{iso_lang}\r\n"
            )
            .as_bytes(),
        );
    }
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(audio_bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    body
}

/// Synthesizes `text` into `output_path` resolving open-source local TTS weights from `models_dir`.
///
/// # Arguments
///
/// - `&str` - Non-empty text to synthesize.
/// - `&VoiceConfig` - Active voice configuration selecting TTS model and rate.
/// - `&Path` - Root voice models directory containing downloaded weights.
/// - `&Path` - Destination `.wav` file path.
///
/// # Returns
///
/// - `Result<VoiceSynthesisResult, String>` - Synthesis metadata or actionable error diagnostic.
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn synthesize_to_wav_in_dir(
    text: &str,
    config: &VoiceConfig,
    models_dir: &Path,
    output_path: &Path,
) -> Result<VoiceSynthesisResult, String> {
    synthesize_to_wav_in_dir_with_fallback(text, config, models_dir, output_path, None, None)
}

/// Synthesizes `text` into `output_path` resolving local TTS weights from `models_dir`, inheriting active LLM credentials when `VoiceConfig` API fields are blank and falling back to OS-native speech synthesis when local ONNX weights or runners are unavailable.
///
/// # Arguments
///
/// - `&str` - Non-empty text to synthesize.
/// - `&VoiceConfig` - Active voice configuration selecting TTS model and rate.
/// - `&Path` - Root voice models directory containing downloaded weights.
/// - `&Path` - Destination `.wav` file path.
/// - `Option<&str>` - Optional fallback OpenAI-compatible API base URL from the active LLM profile.
/// - `Option<&str>` - Optional fallback OpenAI-compatible API key from the active LLM profile.
///
/// # Returns
///
/// - `Result<VoiceSynthesisResult, String>` - Synthesis metadata or actionable error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn synthesize_to_wav_in_dir_with_fallback(
    text: &str,
    config: &VoiceConfig,
    models_dir: &Path,
    output_path: &Path,
    fallback_base_url: Option<&str>,
    fallback_api_key: Option<&str>,
) -> Result<VoiceSynthesisResult, String> {
    let spoken: String = prepare_spoken_response_text(text);
    if spoken.is_empty() {
        return Err(ERR_VOICE_EMPTY_TEXT.to_string());
    }
    let clean: VoiceConfig = config.sanitized();
    let started: Instant = Instant::now();
    if let Some(parent) = output_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create output wav dir failed: {err}"))?;
    }
    let spec: Option<BuiltInVoiceModelSpec> =
        find_voice_model_spec(clean.get_active_tts_model_id().as_str());
    let backend: TtsBackendKind = match spec
        .as_ref()
        .map(|s: &BuiltInVoiceModelSpec| s.get_backend())
    {
        Some(VoiceBackendKind::Tts(kind)) => kind,
        _ => TtsBackendKind::LocalNeuralModel,
    };
    match backend {
        TtsBackendKind::OpenAiCompatible => synthesize_openai_to_file_with_fallback(
            &spoken,
            &clean,
            output_path,
            true,
            started,
            fallback_base_url,
            fallback_api_key,
        ),
        TtsBackendKind::BuiltInOs => {
            synthesize_os_native_to_wav(&spoken, &clean, output_path, false, started)
        }
        TtsBackendKind::LocalNeuralModel => synthesize_local_neural_to_wav(
            &spoken,
            &clean,
            spec.as_ref(),
            models_dir,
            output_path,
            started,
        ),
    }
}

/// Transcribes a local 16 kHz audio file at `audio_path` using cross-platform open-source local ONNX/GGML STT or OpenAI-compatible API.
///
/// # Arguments
///
/// - `&Path` - Source audio file path (`.wav`, `.m4a`, `.mp3`).
/// - `&VoiceConfig` - Active voice configuration selecting STT model and language.
/// - `&Path` - Local voice models directory containing downloaded ONNX/GGML weights.
///
/// # Returns
///
/// - `Result<VoiceTranscriptionResult, String>` - Transcribed UTF-8 text and timing telemetry.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn transcribe_audio_file(
    audio_path: &Path,
    config: &VoiceConfig,
    models_dir: &Path,
) -> Result<VoiceTranscriptionResult, String> {
    transcribe_audio_file_with_fallback(audio_path, config, models_dir, None, None)
}

/// Runs the shared native-bridge and OpenAI-compatible STT fallback chain after a primary local STT engine fails.
///
/// # Arguments
///
/// - `&Path` - Source audio file path.
/// - `&VoiceConfig` - Sanitized voice configuration.
/// - `Instant` - Start timestamp for latency reporting.
/// - `Option<&str>` - Optional active LLM provider base URL fallback.
/// - `Option<&str>` - Optional active LLM provider API key fallback.
/// - `String` - Primary local STT diagnostic message preserved if all fallbacks fail.
///
/// # Returns
///
/// - `Result<VoiceTranscriptionResult, String>` - Fallback transcription result or combined error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
fn fallback_stt_after_local_error(
    audio_path: &Path,
    config: &VoiceConfig,
    started: Instant,
    fallback_base_url: Option<&str>,
    fallback_api_key: Option<&str>,
    local_err: String,
) -> Result<VoiceTranscriptionResult, String> {
    let mut last_err: String = local_err;
    if let Some(native_res) =
        invoke_native_stt_transcribe_hook(audio_path, config.get_stt_language().as_str())
    {
        match native_res {
            Ok(text) => {
                return Ok(VoiceTranscriptionResult::new(
                    config.get_active_stt_model_id().clone(),
                    config.get_stt_language().clone(),
                    text,
                    started.elapsed().as_millis() as u64,
                    VOICE_BACKEND_MOBILE_BRIDGE_STT.to_string(),
                ));
            }
            Err(native_err) => {
                last_err = format!("{last_err}; native STT fallback failed: {native_err}");
            }
        }
    }
    let api_key: String = resolve_voice_api_key_with_fallback(config, fallback_api_key);
    if !api_key.is_empty() {
        return transcribe_openai_audio_with_fallback(
            audio_path,
            config,
            started,
            fallback_base_url,
            fallback_api_key,
        )
        .map_err(|remote_err: String| {
            format!("{last_err}; remote STT fallback failed: {remote_err}")
        });
    }
    Err(last_err)
}

/// Transcribes a local 16 kHz audio file at `audio_path` with optional fallback OpenAI-compatible credentials inherited from the active LLM profile.
///
/// # Arguments
///
/// - `&Path` - Source audio file path (`.wav`, `.m4a`, `.mp3`).
/// - `&VoiceConfig` - Active voice configuration selecting STT model and language.
/// - `&Path` - Local voice models directory containing downloaded ONNX/GGML weights.
/// - `Option<&str>` - Optional fallback OpenAI-compatible API base URL.
/// - `Option<&str>` - Optional fallback OpenAI-compatible API key.
///
/// # Returns
///
/// - `Result<VoiceTranscriptionResult, String>` - Transcribed UTF-8 text and timing telemetry.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn transcribe_audio_file_with_fallback(
    audio_path: &Path,
    config: &VoiceConfig,
    models_dir: &Path,
    fallback_base_url: Option<&str>,
    fallback_api_key: Option<&str>,
) -> Result<VoiceTranscriptionResult, String> {
    if !audio_path.is_file() {
        return Err(ERR_VOICE_AUDIO_MISSING.to_string());
    }
    let clean: VoiceConfig = config.sanitized();
    let started: Instant = Instant::now();
    let spec: Option<BuiltInVoiceModelSpec> =
        find_voice_model_spec(clean.get_active_stt_model_id().as_str());
    let backend: SttBackendKind = match spec
        .as_ref()
        .map(|s: &BuiltInVoiceModelSpec| s.get_backend())
    {
        Some(VoiceBackendKind::Stt(kind)) => kind,
        _ => SttBackendKind::LocalOnnxModel,
    };
    match backend {
        SttBackendKind::BuiltInAppleSpeech | SttBackendKind::LocalOnnxModel => {
            match transcribe_local_onnx(audio_path, &clean, spec.as_ref(), models_dir, started) {
                Ok(res) => Ok(res),
                Err(onnx_err) => fallback_stt_after_local_error(
                    audio_path,
                    &clean,
                    started,
                    fallback_base_url,
                    fallback_api_key,
                    onnx_err,
                ),
            }
        }
        SttBackendKind::LocalWhisperModel => {
            match transcribe_local_whisper(audio_path, &clean, spec.as_ref(), models_dir, started) {
                Ok(res) => Ok(res),
                Err(whisper_err) => fallback_stt_after_local_error(
                    audio_path,
                    &clean,
                    started,
                    fallback_base_url,
                    fallback_api_key,
                    whisper_err,
                ),
            }
        }
        SttBackendKind::OpenAiCompatible => transcribe_openai_audio_with_fallback(
            audio_path,
            &clean,
            started,
            fallback_base_url,
            fallback_api_key,
        ),
    }
}

/// WebAssembly stub rejecting local audio file transcription cleanly.
///
/// # Arguments
///
/// - `&Path` - Ignored audio path on WebAssembly.
/// - `&VoiceConfig` - Ignored configuration on WebAssembly.
/// - `&Path` - Ignored models directory on WebAssembly.
///
/// # Returns
///
/// - `Result<VoiceTranscriptionResult, String>` - Unsupported error diagnostic on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) fn transcribe_audio_file(
    audio_path: &Path,
    config: &VoiceConfig,
    models_dir: &Path,
) -> Result<VoiceTranscriptionResult, String> {
    let _: (&Path, &VoiceConfig, &Path) = (audio_path, config, models_dir);
    Err(ERR_VOICE_WASM_UNSUPPORTED.to_string())
}

/// Builds a configured `http-request` client with bounded redirect following, connect/request timeouts, and keep-alive pooling.
///
/// # Arguments
///
/// - `u64` - Timeout duration in seconds.
///
/// # Returns
///
/// - `HttpClient` - Reusable synchronous HTTP client.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn build_voice_http_client(timeout_secs: u64) -> HttpClient {
    let timeout_ms: u64 = timeout_secs.saturating_mul(1_000);
    let connect_ms: u64 = VOICE_CONNECT_TIMEOUT_SECS
        .saturating_mul(1_000)
        .min(timeout_ms);
    HttpClient::builder()
        .timeout(timeout_ms)
        .connect_timeout(connect_ms)
        .keep_alive(true)
        .redirect(VOICE_MAX_REDIRECTS)
        .retry(2)
        .default_header(VOICE_HEADER_USER_AGENT, VOICE_USER_AGENT)
        .build()
}

/// Resolves the API key string for `config`, falling back to `fallback_api_key` (e.g. from the active LLM `ModelProviderProfile`) when `VoiceConfig::api_key` is blank, and expanding `{secret:<key_id>}`, `{env:VAR}`, or `$VAR` references safely.
///
/// # Arguments
///
/// - `&VoiceConfig` - Active voice configuration.
/// - `Option<&str>` - Optional fallback API key or secret reference from the active LLM profile.
///
/// # Returns
///
/// - `String` - Resolved bearer token or empty string when unset.
#[must_use]
pub(crate) fn resolve_voice_api_key_with_fallback(
    config: &VoiceConfig,
    fallback_api_key: Option<&str>,
) -> String {
    let direct: String = resolve_secret_value_default(config.get_api_key());
    if !direct.is_empty() {
        return direct;
    }
    fallback_api_key
        .map(resolve_secret_value_default)
        .unwrap_or_default()
}

/// Resolves the OpenAI-compatible audio API base URL for `config`, inheriting `fallback_base_url` from the active LLM `ModelProviderProfile` whenever `VoiceConfig` leaves its own credentials blank or uses the default placeholder URL without a dedicated voice API key.
///
/// # Arguments
///
/// - `&VoiceConfig` - Active voice configuration.
/// - `Option<&str>` - Optional fallback API base URL from the active LLM profile.
///
/// # Returns
///
/// - `String` - Effective trimmed base URL without trailing slash.
#[must_use]
pub(crate) fn resolve_voice_api_base_url(
    config: &VoiceConfig,
    fallback_base_url: Option<&str>,
) -> String {
    let direct_url: &str = config.get_api_base_url().trim().trim_end_matches('/');
    let direct_key: &str = config.get_api_key().trim();
    let fallback_trimmed: &str = fallback_base_url
        .map(|u: &str| u.trim().trim_end_matches('/'))
        .unwrap_or("");
    let should_inherit: bool = !fallback_trimmed.is_empty()
        && (direct_url.is_empty()
            || (direct_key.is_empty() && direct_url == VOICE_DEFAULT_API_BASE_URL));
    if should_inherit {
        return fallback_trimmed.to_string();
    }
    if !direct_url.is_empty() {
        return direct_url.to_string();
    }
    VOICE_DEFAULT_API_BASE_URL.to_string()
}

/// Generates a unique temporary file path inside the system temp directory for transient voice audio.
///
/// # Arguments
///
/// - `&str` - Descriptive filename stem.
/// - `&str` - Target file extension without leading dot.
///
/// # Returns
///
/// - `PathBuf` - Unique temporary file path.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn make_voice_temp_path(stem: &str, ext: &str) -> PathBuf {
    let seq: u64 = VOICE_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d: Duration| d.as_nanos())
        .unwrap_or(0);
    env::temp_dir().join(format!(
        "{VOICE_TEMP_FILE_PREFIX}-{stem}-{nanos}-{seq}.{ext}"
    ))
}

/// Builds exact `--flag=value` CLI arguments for `sherpa-onnx-offline-tts` matching Kaldi `ParseOptions` syntax across Breeze2 (`zh-TW` VITS), Kokoro (with `--sid`), Piper (VITS), and Matcha models.
///
/// # Arguments
///
/// - `&str` - Active catalog TTS model identifier.
/// - `&Path` - Resolved `.onnx` acoustic/TTS model weight path.
/// - `&Path` - Outer model directory (`<models_dir>/<model_id>`).
/// - `f32` - Requested speech playback rate multiplier.
/// - `usize` - CPU worker thread count passed via `--num-threads`.
/// - `&Path` - Destination `.wav` output file path.
/// - `&str` - Sanitized non-empty text to synthesize.
///
/// # Returns
///
/// - `Option<Vec<String>>` - Exact `--flag=value` argument vector, or `None` when a required sidecar file (such as `tokens.txt` for VITS/Piper/Breeze2) is absent.
#[cfg(all(test, not(target_arch = "wasm32")))]
#[must_use]
pub(crate) fn build_sherpa_tts_cli_args(
    model_id: &str,
    weight_file: &Path,
    outer_model_dir: &Path,
    tts_rate: f32,
    num_threads: usize,
    output_path: &Path,
    text: &str,
) -> Option<Vec<String>> {
    let mut cfg: VoiceConfig = VoiceConfig::default();
    let _: &mut VoiceConfig = cfg
        .set_active_tts_model_id(model_id.to_string())
        .set_tts_voice_name(String::new())
        .set_tts_rate(tts_rate);
    build_sherpa_tts_cli_args_for_config(
        &cfg,
        weight_file,
        outer_model_dir,
        num_threads,
        output_path,
        text,
    )
}

/// Builds exact `--flag=value` CLI arguments for `sherpa-onnx-offline-tts` using `config` for model selection, speaker `--sid` mapping, speech rate, and Breeze2 punctuation normalization.
///
/// # Arguments
///
/// - `&VoiceConfig` - Active voice configuration specifying model ID, voice/speaker name, and speech rate.
/// - `&Path` - Resolved `.onnx` acoustic/TTS model weight path.
/// - `&Path` - Outer model directory (`<models_dir>/<model_id>`).
/// - `usize` - CPU worker thread count passed via `--num-threads`.
/// - `&Path` - Destination `.wav` output file path.
/// - `&str` - Sanitized non-empty text to synthesize.
///
/// # Returns
///
/// - `Option<Vec<String>>` - Exact `--flag=value` argument vector, or `None` when a required sidecar file is absent.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_sherpa_tts_cli_args_for_config(
    config: &VoiceConfig,
    weight_file: &Path,
    outer_model_dir: &Path,
    num_threads: usize,
    output_path: &Path,
    text: &str,
) -> Option<Vec<String>> {
    let model_id: &str = config.get_active_tts_model_id().as_str();
    let voice_name: &str = config.get_tts_voice_name().as_str();
    let safe_rate: f32 = safe_clamp_f32(
        config.get_tts_rate(),
        VOICE_TTS_RATE_MIN,
        VOICE_TTS_RATE_MAX,
    );
    let length_scale: String = format!("{:.3}", 1.0 / safe_rate);
    let weight_dir: &Path = weight_file.parent().unwrap_or(outer_model_dir);
    let models_root: &Path = outer_model_dir.parent().unwrap_or(outer_model_dir);
    let is_breeze2_model: bool = model_id == VOICE_MODEL_ID_BREEZE2_TW;
    let is_vits_model: bool = is_breeze2_model
        || model_id == VOICE_MODEL_ID_PIPER_ZH
        || model_id == VOICE_MODEL_ID_PIPER_EN;
    let effective_text: String = if is_breeze2_model {
        normalize_breeze2_tw_text(text)
    } else {
        text.to_string()
    };
    let mut args: Vec<String> = Vec::with_capacity(14);
    if is_vits_model {
        let tokens_path: PathBuf =
            find_model_asset_file(weight_dir, outer_model_dir, VOICE_SHERPA_ARG_TOKENS_FILE)?;
        args.push(format!(
            "{VOICE_SHERPA_ARG_VITS_MODEL}={}",
            weight_file.display()
        ));
        args.push(format!(
            "{VOICE_SHERPA_ARG_VITS_TOKENS}={}",
            tokens_path.display()
        ));
        args.push(format!(
            "{VOICE_SHERPA_ARG_VITS_LENGTH_SCALE}={length_scale}"
        ));
        if let Some(data_dir) =
            find_model_asset_dir(weight_dir, outer_model_dir, VOICE_ASSET_ESPEAK_DATA)
        {
            args.push(format!(
                "{VOICE_SHERPA_ARG_VITS_DATA_DIR}={}",
                data_dir.display()
            ));
        }
        if let Some(lexicon_path) =
            find_model_asset_file(weight_dir, outer_model_dir, VOICE_ASSET_LEXICON_TXT)
        {
            args.push(format!(
                "{VOICE_SHERPA_ARG_VITS_LEXICON}={}",
                lexicon_path.display()
            ));
        } else if is_breeze2_model {
            return None;
        }
        if let Some(dict_dir) = find_model_dict_dir(weight_dir, outer_model_dir, models_root) {
            args.push(format!(
                "{VOICE_SHERPA_ARG_VITS_DICT_DIR}={}",
                dict_dir.display()
            ));
        } else if is_breeze2_model {
            return None;
        }
    } else if model_id == VOICE_MODEL_ID_MATCHA_ZH_EN {
        args.push(format!(
            "{VOICE_SHERPA_ARG_MATCHA_MODEL}={}",
            weight_file.display()
        ));
        args.push(format!(
            "{VOICE_SHERPA_ARG_MATCHA_LENGTH_SCALE}={length_scale}"
        ));
        if let Some(vocoder_path) =
            find_model_asset_file(weight_dir, outer_model_dir, VOICE_FILE_MATCHA_VOCODER)
        {
            args.push(format!(
                "{VOICE_SHERPA_ARG_MATCHA_VOCODER}={}",
                vocoder_path.display()
            ));
        }
        if let Some(tokens_path) =
            find_model_asset_file(weight_dir, outer_model_dir, VOICE_SHERPA_ARG_TOKENS_FILE)
        {
            args.push(format!(
                "{VOICE_SHERPA_ARG_MATCHA_TOKENS}={}",
                tokens_path.display()
            ));
        }
        if let Some(lexicon_path) =
            find_model_asset_file(weight_dir, outer_model_dir, VOICE_ASSET_LEXICON_TXT)
        {
            args.push(format!(
                "{VOICE_SHERPA_ARG_MATCHA_LEXICON}={}",
                lexicon_path.display()
            ));
        }
        if let Some(data_dir) =
            find_model_asset_dir(weight_dir, outer_model_dir, VOICE_ASSET_ESPEAK_DATA)
        {
            args.push(format!(
                "{VOICE_SHERPA_ARG_MATCHA_DATA_DIR}={}",
                data_dir.display()
            ));
        }
        if let Some(dict_dir) = find_model_dict_dir(weight_dir, outer_model_dir, models_root) {
            args.push(format!(
                "{VOICE_SHERPA_ARG_MATCHA_DICT_DIR}={}",
                dict_dir.display()
            ));
        }
    } else {
        args.push(format!(
            "{VOICE_SHERPA_ARG_KOKORO_MODEL}={}",
            weight_file.display()
        ));
        args.push(format!(
            "{VOICE_SHERPA_ARG_KOKORO_LENGTH_SCALE}={length_scale}"
        ));
        if let Some(voices_path) =
            find_model_asset_file(weight_dir, outer_model_dir, VOICE_ASSET_VOICES_BIN)
        {
            args.push(format!(
                "{VOICE_SHERPA_ARG_KOKORO_VOICES}={}",
                voices_path.display()
            ));
        }
        if let Some(tokens_path) =
            find_model_asset_file(weight_dir, outer_model_dir, VOICE_SHERPA_ARG_TOKENS_FILE)
        {
            args.push(format!(
                "{VOICE_SHERPA_ARG_KOKORO_TOKENS}={}",
                tokens_path.display()
            ));
        }
        if let Some(data_dir) =
            find_model_asset_dir(weight_dir, outer_model_dir, VOICE_ASSET_ESPEAK_DATA)
        {
            args.push(format!(
                "{VOICE_SHERPA_ARG_KOKORO_DATA_DIR}={}",
                data_dir.display()
            ));
        }
        let mut lexicons: Vec<String> = Vec::new();
        for lex_name in [VOICE_ASSET_LEXICON_US_EN, VOICE_ASSET_LEXICON_ZH] {
            if let Some(lex_path) = find_model_asset_file(weight_dir, outer_model_dir, lex_name) {
                lexicons.push(lex_path.to_string_lossy().into_owned());
            }
        }
        if !lexicons.is_empty() {
            args.push(format!(
                "{VOICE_SHERPA_ARG_KOKORO_LEXICON}={}",
                lexicons.join(",")
            ));
        }
        if let Some(dict_dir) = find_model_dict_dir(weight_dir, outer_model_dir, models_root) {
            args.push(format!(
                "{VOICE_SHERPA_ARG_KOKORO_DICT_DIR}={}",
                dict_dir.display()
            ));
        }
        let sid: i32 = resolve_kokoro_speaker_id(voice_name, &effective_text);
        args.push(format!("{VOICE_SHERPA_ARG_SID}={sid}"));
    }
    let safe_threads: usize = num_threads.max(1);
    args.push(format!("{VOICE_SHERPA_ARG_NUM_THREADS}={safe_threads}"));
    args.push(format!(
        "{VOICE_SHERPA_ARG_OUTPUT_FILENAME}={}",
        output_path.display()
    ));
    args.push(effective_text);
    Some(args)
}

/// Normalizes a user-configured STT language tag (e.g. `"zh-CN"`, `"EN_US"`) to a valid SenseVoice language code (`auto`, `zh`, `en`, `ja`, `ko`, `yue`).
///
/// # Arguments
///
/// - `&str` - Raw configured STT language identifier.
///
/// # Returns
///
/// - `Option<&'static str>` - Validated lowercase SenseVoice language code, or `None` when empty/`auto`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn normalize_sensevoice_language(raw: &str) -> Option<&'static str> {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case(VOICE_LANG_AUTO) {
        return None;
    }
    let base: String = trimmed
        .split(['-', '_'])
        .next()
        .unwrap_or(trimmed)
        .to_ascii_lowercase();
    match base.as_str() {
        "zh" | "cmn" => Some("zh"),
        "en" => Some("en"),
        "ja" | "jp" => Some("ja"),
        "ko" | "kr" => Some("ko"),
        "yue" | "cantonese" => Some("yue"),
        _ => Some("auto"),
    }
}

/// Detects the dominant ISO-639-1 spoken language tag (`zh`, `ja`, `ko`, `ru`, `ar`, or `en`) from Unicode script ratios in `text`.
///
/// # Arguments
///
/// - `&str` - Spoken text to classify.
///
/// # Returns
///
/// - `&'static str` - Normalized ISO-639-1 language tag.
#[must_use]
pub(crate) fn detect_spoken_language_tag(text: &str) -> &'static str {
    let mut kana_count: usize = 0;
    let mut hangul_count: usize = 0;
    let mut cjk_count: usize = 0;
    let mut cyrillic_count: usize = 0;
    let mut arabic_count: usize = 0;
    for ch in text.chars() {
        let code: u32 = ch as u32;
        if (0x3040..=0x30FF).contains(&code) || (0x31F0..=0x31FF).contains(&code) {
            kana_count = kana_count.saturating_add(1);
        } else if (0xAC00..=0xD7AF).contains(&code) || (0x1100..=0x11FF).contains(&code) {
            hangul_count = hangul_count.saturating_add(1);
        } else if (0x4E00..=0x9FFF).contains(&code) || (0x3400..=0x4DBF).contains(&code) {
            cjk_count = cjk_count.saturating_add(1);
        } else if (0x0400..=0x04FF).contains(&code) {
            cyrillic_count = cyrillic_count.saturating_add(1);
        } else if (0x0600..=0x06FF).contains(&code) {
            arabic_count = arabic_count.saturating_add(1);
        }
    }
    if kana_count > 0 {
        VOICE_LANG_TAG_JA
    } else if hangul_count > 0 {
        VOICE_LANG_TAG_KO
    } else if cjk_count > 0 {
        VOICE_LANG_TAG_ZH
    } else if cyrillic_count > 0 {
        VOICE_LANG_TAG_RU
    } else if arabic_count > 0 {
        VOICE_LANG_TAG_AR
    } else {
        VOICE_LANG_TAG_EN
    }
}

/// Resolves the preferred macOS `say` voice name matching the detected spoken language of `text`.
///
/// # Arguments
///
/// - `&str` - Spoken text to synthesize.
///
/// # Returns
///
/// - `&'static str` - Canonical macOS system voice name for the detected language.
#[cfg(any(test, target_os = "macos"))]
#[must_use]
pub(crate) fn resolve_macos_multilingual_voice(text: &str) -> &'static str {
    match detect_spoken_language_tag(text) {
        VOICE_LANG_TAG_ZH => VOICE_DEFAULT_ZH_VOICE,
        VOICE_LANG_TAG_JA => VOICE_DEFAULT_JA_VOICE,
        VOICE_LANG_TAG_KO => VOICE_DEFAULT_KO_VOICE,
        VOICE_LANG_TAG_RU => VOICE_DEFAULT_RU_VOICE,
        VOICE_LANG_TAG_AR => VOICE_DEFAULT_AR_VOICE,
        _ => VOICE_DEFAULT_EN_VOICE,
    }
}

/// Extracts the best macOS AVFoundation audio input index (`":N"`) from `ffmpeg -f avfoundation -list_devices true -i ""` stderr output, prioritizing physical microphones over virtual loopback sinks.
///
/// # Arguments
///
/// - `&str` - Raw stderr output produced by `ffmpeg -list_devices true`.
///
/// # Returns
///
/// - `Option<String>` - Preferred AVFoundation audio selector such as `":0"` or `":1"`, or `None` when no audio inputs exist.
#[cfg(any(test, target_os = "macos"))]
#[must_use]
pub(crate) fn parse_avfoundation_audio_device_index(listing: &str) -> Option<String> {
    let mut in_audio_section: bool = false;
    let mut best_match: Option<(i32, String)> = None;
    for line in listing.lines() {
        let lower: String = line.to_ascii_lowercase();
        if lower.contains("avfoundation audio devices") {
            in_audio_section = true;
            continue;
        }
        if lower.contains("avfoundation video devices") {
            in_audio_section = false;
            continue;
        }
        if !in_audio_section {
            continue;
        }
        let mut search_from: usize = 0;
        let mut found_idx: Option<(String, usize)> = None;
        while let Some(open_rel) = line[search_from..].find('[') {
            let open_idx: usize = search_from + open_rel;
            if let Some(close_rel) = line[open_idx + 1..].find(']') {
                let inside: &str = line[open_idx + 1..open_idx + 1 + close_rel].trim();
                let after_close: usize = open_idx + 1 + close_rel + 1;
                if !inside.is_empty() && inside.chars().all(|c: char| c.is_ascii_digit()) {
                    found_idx = Some((inside.to_string(), after_close));
                    break;
                }
                search_from = after_close;
            } else {
                break;
            }
        }
        if let Some((digits, after_close)) = found_idx {
            let device_name_lc: String = line[after_close..].trim().to_ascii_lowercase();
            let is_virtual: bool = VOICE_MIC_VIRTUAL_KEYWORDS
                .iter()
                .any(|kw: &&str| device_name_lc.contains(kw));
            let is_preferred: bool = VOICE_MIC_PREFERRED_KEYWORDS
                .iter()
                .any(|kw: &&str| device_name_lc.contains(kw));
            let score: i32 = if is_virtual {
                0
            } else if is_preferred {
                20
            } else {
                10
            };
            let replace: bool = best_match
                .as_ref()
                .is_none_or(|(best_score, _): &(i32, String)| score > *best_score);
            if replace {
                best_match = Some((score, format!(":{digits}")));
            }
        }
    }
    best_match.map(|(_, selector): (i32, String)| selector)
}

/// Probes macOS AVFoundation audio devices via `ffmpeg` and returns the first valid audio input selector when available.
///
/// # Arguments
///
/// - `&Path` - Resolved `ffmpeg` binary path.
///
/// # Returns
///
/// - `Option<String>` - Discovered AVFoundation audio selector (e.g. `":0"`), or `None` if probing failed or no audio inputs are attached.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
fn discover_macos_avfoundation_audio_input(ffmpeg_bin: &Path) -> Option<String> {
    let output: Output = Command::new(ffmpeg_bin)
        .arg("-hide_banner")
        .arg("-f")
        .arg(VOICE_FFMPEG_FMT_MACOS)
        .arg("-list_devices")
        .arg("true")
        .arg("-i")
        .arg("")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .ok()?;
    let stderr_text: String = String::from_utf8_lossy(&output.stderr).into_owned();
    parse_avfoundation_audio_device_index(&stderr_text)
}

/// Verifies that a newly spawned microphone capture child remains alive past initial device/permission setup, returning collected stderr on immediate exit.
///
/// # Arguments
///
/// - `&mut Child` - Spawned recorder child process.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` when the recorder stayed running, or `Err(stderr)` when it failed immediately.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn verify_recorder_child_started(child: &mut Child) -> Result<(), String> {
    sleep(Duration::from_millis(VOICE_RECORDER_STARTUP_VERIFY_MS));
    match child.try_wait() {
        Ok(None) => Ok(()),
        Ok(Some(status)) => {
            let mut err_buf: String = String::new();
            if let Some(mut stderr_pipe) = child.stderr.take() {
                let _: Result<usize, io::Error> = stderr_pipe.read_to_string(&mut err_buf);
            }
            let detail: String = err_buf.trim().to_string();
            if detail.is_empty() {
                Err(format!("exited immediately with status {status}"))
            } else {
                Err(detail)
            }
        }
        Err(err) => Err(format!("try_wait failed: {err}")),
    }
}

/// Builds the exact `--flag=value` argument vector for `sherpa-onnx` SenseVoice offline or microphone STT.
///
/// # Arguments
///
/// - `&Path` - Local SenseVoice ONNX model weight path.
/// - `&Path` - Outer model directory for fallback `tokens.txt` lookup.
/// - `&str` - Configured STT language tag.
/// - `usize` - CPU inference thread count.
/// - `Option<&Path>` - Optional source `.wav` path for offline file transcription.
///
/// # Returns
///
/// - `Vec<String>` - Exact `--flag=value` argument vector ready for `sherpa-onnx`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_sherpa_stt_cli_args(
    model_path: &Path,
    outer_model_dir: &Path,
    stt_language: &str,
    num_threads: usize,
    audio_path: Option<&Path>,
) -> Vec<String> {
    let model_dir: &Path = model_path.parent().unwrap_or(outer_model_dir);
    let safe_threads: usize = num_threads.max(1);
    let mut args: Vec<String> = vec![
        format!(
            "{VOICE_SHERPA_ARG_SENSEVOICE_MODEL}={}",
            model_path.display()
        ),
        VOICE_SHERPA_ARG_SENSEVOICE_ITN.to_string(),
        format!("{VOICE_SHERPA_ARG_NUM_THREADS}={safe_threads}"),
    ];
    if let Some(iso_lang) = normalize_sensevoice_language(stt_language) {
        args.push(format!("{VOICE_SHERPA_ARG_SENSEVOICE_LANG}={iso_lang}"));
    }
    if let Some(tokens_path) =
        find_model_asset_file(model_dir, outer_model_dir, VOICE_SHERPA_ARG_TOKENS_FILE)
    {
        args.push(format!(
            "{VOICE_SHERPA_ARG_TOKENS}={}",
            tokens_path.display()
        ));
    }
    if let Some(wav) = audio_path {
        args.push(wav.to_string_lossy().into_owned());
    }
    args
}

#[cfg(all(not(target_arch = "wasm32"), unix))]
unsafe extern "C" {
    /// Opens a shared library on Unix platforms via the dynamic linker.
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - NUL-terminated library path.
    /// - `c_int` - Dynamic loader binding flags (`RTLD_NOW | RTLD_GLOBAL`).
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Opaque library handle or null on failure.
    fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    /// Resolves a C symbol pointer from an already-opened Unix shared library handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Non-null library handle returned by `dlopen`.
    /// - `*const c_char` - NUL-terminated ASCII C symbol name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Symbol address or null when not found.
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
#[link(name = "kernel32")]
unsafe extern "system" {
    /// Loads a Windows dynamic-link library (DLL) from a UTF-16 NUL-terminated path.
    ///
    /// # Arguments
    ///
    /// - `*const u16` - UTF-16 NUL-terminated DLL file path.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Opaque module handle or null on failure.
    fn LoadLibraryW(lp_lib_file_name: *const u16) -> *mut c_void;
    /// Resolves an exported procedure address from a loaded Windows DLL handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Non-null module handle returned by `LoadLibraryW`.
    /// - `*const c_char` - NUL-terminated ASCII export symbol name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Exported function address or null when not found.
    fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const c_char) -> *mut c_void;
}

/// Opens a dynamic shared library (`libsherpa-onnx-c-api` / `libonnxruntime`) via platform-native FFI without external crates.
///
/// # Arguments
///
/// - `&Path` - Absolute or relative filesystem path to the shared library file.
///
/// # Returns
///
/// - `Result<*mut c_void, String>` - Non-null OS library handle on success or descriptive error.
#[cfg(all(not(target_arch = "wasm32"), unix))]
fn open_dynamic_library(path: &Path) -> Result<*mut c_void, String> {
    let c_path: CString = CString::new(path.as_os_str().as_bytes())
        .map_err(|err: NulError| format!("invalid library path {}: {err}", path.display()))?;
    let handle: *mut c_void =
        unsafe { dlopen(c_path.as_ptr(), VOICE_UNIX_RTLD_NOW_GLOBAL as c_int) };
    if handle.is_null() {
        Err(format!("dlopen failed for {}", path.display()))
    } else {
        Ok(handle)
    }
}

/// Opens a dynamic shared library (`sherpa-onnx-c-api.dll` / `onnxruntime.dll`) via `LoadLibraryW` on Windows.
///
/// # Arguments
///
/// - `&Path` - Filesystem path to the DLL file.
///
/// # Returns
///
/// - `Result<*mut c_void, String>` - Non-null module handle on success or descriptive error.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
fn open_dynamic_library(path: &Path) -> Result<*mut c_void, String> {
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);
    let handle: *mut c_void = unsafe { LoadLibraryW(wide.as_ptr()) };
    if handle.is_null() {
        Err(format!("LoadLibraryW failed for {}", path.display()))
    } else {
        Ok(handle)
    }
}

/// Fallback dynamic library opener returning unavailable on exotic non-Unix non-Windows native targets.
///
/// # Arguments
///
/// - `&Path` - Ignored library path.
///
/// # Returns
///
/// - `Result<*mut c_void, String>` - Unavailable error.
#[cfg(all(not(target_arch = "wasm32"), not(unix), not(target_os = "windows")))]
fn open_dynamic_library(path: &Path) -> Result<*mut c_void, String> {
    let _: &Path = path;
    Err(ERR_VOICE_WARM_SHERPA_UNAVAILABLE.to_string())
}

/// Looks up a NUL-terminated C symbol inside an already-opened Unix shared library handle.
///
/// # Arguments
///
/// - `*mut c_void` - Non-null library handle returned by `open_dynamic_library`.
/// - `&[u8]` - NUL-terminated ASCII C symbol name bytes.
///
/// # Returns
///
/// - `Result<*mut c_void, String>` - Non-null symbol address on success or descriptive error.
#[cfg(all(not(target_arch = "wasm32"), unix))]
fn load_dynamic_symbol(handle: *mut c_void, sym_nul: &[u8]) -> Result<*mut c_void, String> {
    let sym_ptr: *mut c_void = unsafe { dlsym(handle, sym_nul.as_ptr() as *const c_char) };
    if sym_ptr.is_null() {
        let label: String = String::from_utf8_lossy(sym_nul)
            .trim_end_matches('\0')
            .to_string();
        Err(format!("dlsym missing symbol {label}"))
    } else {
        Ok(sym_ptr)
    }
}

/// Looks up a NUL-terminated C symbol inside an already-opened Windows DLL handle.
///
/// # Arguments
///
/// - `*mut c_void` - Non-null module handle returned by `LoadLibraryW`.
/// - `&[u8]` - NUL-terminated ASCII C symbol name bytes.
///
/// # Returns
///
/// - `Result<*mut c_void, String>` - Non-null procedure address on success or descriptive error.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
fn load_dynamic_symbol(handle: *mut c_void, sym_nul: &[u8]) -> Result<*mut c_void, String> {
    let sym_ptr: *mut c_void = unsafe { GetProcAddress(handle, sym_nul.as_ptr() as *const c_char) };
    if sym_ptr.is_null() {
        let label: String = String::from_utf8_lossy(sym_nul)
            .trim_end_matches('\0')
            .to_string();
        Err(format!("GetProcAddress missing symbol {label}"))
    } else {
        Ok(sym_ptr)
    }
}

/// Fallback symbol resolver on exotic non-Unix non-Windows native targets.
///
/// # Arguments
///
/// - `*mut c_void` - Ignored library handle.
/// - `&[u8]` - Ignored symbol name.
///
/// # Returns
///
/// - `Result<*mut c_void, String>` - Unavailable error.
#[cfg(all(not(target_arch = "wasm32"), not(unix), not(target_os = "windows")))]
fn load_dynamic_symbol(handle: *mut c_void, sym_nul: &[u8]) -> Result<*mut c_void, String> {
    let _: (*mut c_void, &[u8]) = (handle, sym_nul);
    Err(ERR_VOICE_WARM_SHERPA_UNAVAILABLE.to_string())
}

/// Recursively locates a file matching any name in `target_names` up to `max_depth` levels under `dir`.
///
/// # Arguments
///
/// - `&Path` - Root directory to search.
/// - `&[&str]` - Candidate exact filenames.
/// - `usize` - Remaining recursion depth.
///
/// # Returns
///
/// - `Option<PathBuf>` - First matching file path on disk.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn find_named_file_recursive(
    dir: &Path,
    target_names: &[&str],
    max_depth: usize,
) -> Option<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return None;
    };
    let mut subdirs: Vec<PathBuf> = Vec::new();
    for entry_res in entries {
        let Ok(entry) = entry_res else {
            continue;
        };
        let path: PathBuf = entry.path();
        if path.is_dir() {
            subdirs.push(path);
            continue;
        }
        if !path.is_file() {
            continue;
        }
        let fname: &str = path.file_name().and_then(OsStr::to_str).unwrap_or_default();
        if target_names
            .iter()
            .any(|candidate: &&str| fname.eq_ignore_ascii_case(candidate))
        {
            return Some(path);
        }
    }
    if max_depth == 0 {
        return None;
    }
    subdirs.sort();
    for subdir in subdirs.iter() {
        if let Some(found) = find_named_file_recursive(subdir, target_names, max_depth - 1) {
            return Some(found);
        }
    }
    None
}

/// Resolves the `libsherpa-onnx-c-api` shared library (`dylib` / `so` / `dll`) inside `bin_dir` or alongside the discovered `sherpa-onnx-offline-tts` runner.
///
/// # Arguments
///
/// - `&Path` - Local voice runner root directory (`~/.euv-agent/bin/voice/`).
///
/// # Returns
///
/// - `Option<PathBuf>` - Existing path to `libsherpa-onnx-c-api` when installed.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_sherpa_capi_library_in_dir(bin_dir: &Path) -> Option<PathBuf> {
    if let Some(runner_bin) = resolve_voice_runner_binary_in_dir(bin_dir, &[VOICE_CMD_SHERPA_TTS])
        && let Some(bin_parent) = runner_bin.parent()
    {
        if let Some(pkg_root) = bin_parent.parent() {
            let lib_dir: PathBuf = pkg_root.join(VOICE_SUBDIR_LIB);
            for lib_name in VOICE_SHERPA_CAPI_LIB_NAMES.iter() {
                let candidate: PathBuf = lib_dir.join(lib_name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        for lib_name in VOICE_SHERPA_CAPI_LIB_NAMES.iter() {
            let candidate: PathBuf = bin_parent.join(lib_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    if bin_dir.is_dir() {
        return find_named_file_recursive(
            bin_dir,
            &VOICE_SHERPA_CAPI_LIB_NAMES,
            VOICE_RUNNER_SEARCH_MAX_DEPTH + 1,
        );
    }
    None
}

/// Resolves the `libsherpa-onnx-c-api` shared library from the default `~/.euv-agent/bin/voice/` installation or alongside `sherpa-onnx-offline-tts`.
///
/// # Returns
///
/// - `Option<PathBuf>` - Existing path to `libsherpa-onnx-c-api` when available.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_sherpa_capi_library() -> Option<PathBuf> {
    if let Ok(native_dir) = env::var(VOICE_ENV_NATIVE_LIB_DIR) {
        let trimmed: &str = native_dir.trim();
        if !trimmed.is_empty() {
            let native_path: PathBuf = PathBuf::from(trimmed);
            for lib_name in VOICE_SHERPA_CAPI_LIB_NAMES.iter() {
                let candidate: PathBuf = native_path.join(lib_name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    let default_bin: PathBuf = default_voice_bin_dir();
    if let Some(found) = resolve_sherpa_capi_library_in_dir(&default_bin) {
        return Some(found);
    }
    if let Some(runner_bin) = resolve_voice_runner_binary(&[VOICE_CMD_SHERPA_TTS])
        && let Some(bin_parent) = runner_bin.parent()
    {
        if let Some(pkg_root) = bin_parent.parent() {
            let lib_dir: PathBuf = pkg_root.join(VOICE_SUBDIR_LIB);
            for lib_name in VOICE_SHERPA_CAPI_LIB_NAMES.iter() {
                let candidate: PathBuf = lib_dir.join(lib_name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        for lib_name in VOICE_SHERPA_CAPI_LIB_NAMES.iter() {
            let candidate: PathBuf = bin_parent.join(lib_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Pre-loads sibling `libonnxruntime` / `onnxruntime.dll` shared libraries with global symbol visibility before opening `libsherpa-onnx-c-api`.
///
/// # Arguments
///
/// - `&Path` - Resolved path to `libsherpa-onnx-c-api`.
///
/// # Returns
///
/// - `Vec<*mut c_void>` - Loaded dependency handles kept alive for the worker thread lifetime.
#[cfg(not(target_arch = "wasm32"))]
fn preload_sibling_onnxruntime(capi_lib_path: &Path) -> Vec<*mut c_void> {
    let mut handles: Vec<*mut c_void> = Vec::new();
    let Some(lib_dir) = capi_lib_path.parent() else {
        return handles;
    };
    let Ok(entries) = fs::read_dir(lib_dir) else {
        return handles;
    };
    let mut candidates: Vec<PathBuf> = Vec::new();
    for entry_res in entries {
        let Ok(entry) = entry_res else {
            continue;
        };
        let path: PathBuf = entry.path();
        if !path.is_file() {
            continue;
        }
        let name: &str = path.file_name().and_then(OsStr::to_str).unwrap_or_default();
        let lower: String = name.to_ascii_lowercase();
        if lower.starts_with(VOICE_ORT_LIB_PREFIX) && is_voice_shared_library_name(name) {
            candidates.push(path);
        }
    }
    candidates.sort();
    for cand in candidates.iter() {
        if let Ok(handle) = open_dynamic_library(cand) {
            handles.push(handle);
            break;
        }
    }
    handles
}

/// Dynamically loads `libsherpa-onnx-c-api` and resolves all four offline TTS C-ABI function pointers.
///
/// # Returns
///
/// - `Result<SherpaCapiLibrary, String>` - Loaded C-API function table or descriptive diagnostic.
#[cfg(not(target_arch = "wasm32"))]
fn load_sherpa_capi_library() -> Result<SherpaCapiLibrary, String> {
    let lib_path: PathBuf = resolve_sherpa_capi_library()
        .ok_or_else(|| ERR_VOICE_WARM_SHERPA_UNAVAILABLE.to_string())?;
    #[cfg(target_os = "macos")]
    if let Some(lib_dir) = lib_path.parent() {
        clear_macos_quarantine(lib_dir, true);
    }
    let mut handles: Vec<*mut c_void> = preload_sibling_onnxruntime(&lib_path);
    let main_handle: *mut c_void = open_dynamic_library(&lib_path)?;
    handles.push(main_handle);
    let create_sym: *mut c_void = load_dynamic_symbol(main_handle, VOICE_SYM_CREATE_OFFLINE_TTS)?;
    let destroy_sym: *mut c_void = load_dynamic_symbol(main_handle, VOICE_SYM_DESTROY_OFFLINE_TTS)?;
    let generate_sym: *mut c_void =
        load_dynamic_symbol(main_handle, VOICE_SYM_GENERATE_OFFLINE_TTS)?;
    let destroy_audio_sym: *mut c_void =
        load_dynamic_symbol(main_handle, VOICE_SYM_DESTROY_GENERATED_AUDIO)?;
    let create_tts: SherpaCreateOfflineTtsFn = unsafe { transmute(create_sym) };
    let destroy_tts: SherpaDestroyOfflineTtsFn = unsafe { transmute(destroy_sym) };
    let generate_tts: SherpaGenerateOfflineTtsFn = unsafe { transmute(generate_sym) };
    let destroy_audio: SherpaDestroyGeneratedAudioFn = unsafe { transmute(destroy_audio_sym) };
    Ok(SherpaCapiLibrary {
        _handles: handles,
        create_tts,
        destroy_tts,
        generate_tts,
        destroy_audio,
    })
}

/// Converts a filesystem path into a NUL-terminated UTF-8 `CString` for passing across the `sherpa-onnx` C-API boundary.
///
/// # Arguments
///
/// - `&Path` - Source path to convert.
///
/// # Returns
///
/// - `Result<CString, String>` - Valid NUL-terminated UTF-8 C string or descriptive error.
#[cfg(not(target_arch = "wasm32"))]
fn path_to_c_string(path: &Path) -> Result<CString, String> {
    CString::new(path.to_string_lossy().as_bytes())
        .map_err(|err: NulError| format!("path contains interior NUL byte: {err}"))
}

/// Returns a raw `*const c_char` pointing to `opt`'s NUL-terminated bytes, or null when absent.
///
/// # Arguments
///
/// - `&Option<CString>` - Optional owned C string kept alive on the caller's stack.
///
/// # Returns
///
/// - `*const c_char` - Raw C string pointer or `ptr::null()`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn opt_cstr_ptr(opt: &Option<CString>) -> *const c_char {
    opt.as_ref()
        .map(|s: &CString| s.as_ptr())
        .unwrap_or(ptr::null())
}

/// Creates a live in-process `SherpaOnnxOfflineTts` handle for `spec` supporting Breeze2 (`zh-TW` VITS), Piper VITS, Matcha, and Kokoro models.
///
/// # Arguments
///
/// - `&SherpaCapiLibrary` - Loaded dynamic `libsherpa-onnx-c-api` function table.
/// - `&WarmSherpaModelSpec` - Target model paths and thread count.
///
/// # Returns
///
/// - `Result<*const c_void, String>` - Non-null opaque `SherpaOnnxOfflineTts*` pointer or descriptive error.
#[cfg(not(target_arch = "wasm32"))]
fn create_sherpa_tts_instance(
    lib: &SherpaCapiLibrary,
    spec: &WarmSherpaModelSpec,
) -> Result<*const c_void, String> {
    let weight_dir: &Path = spec
        .weight_file
        .parent()
        .unwrap_or(spec.outer_model_dir.as_path());
    let model_id: &str = spec.model_id.as_str();
    let mut vits_model: Option<CString> = None;
    let mut vits_lexicon: Option<CString> = None;
    let mut vits_tokens: Option<CString> = None;
    let mut vits_data_dir: Option<CString> = None;
    let mut vits_dict_dir: Option<CString> = None;
    let mut matcha_acoustic: Option<CString> = None;
    let mut matcha_vocoder: Option<CString> = None;
    let mut matcha_lexicon: Option<CString> = None;
    let mut matcha_tokens: Option<CString> = None;
    let mut matcha_data_dir: Option<CString> = None;
    let mut matcha_dict_dir: Option<CString> = None;
    let mut kokoro_model: Option<CString> = None;
    let mut kokoro_voices: Option<CString> = None;
    let mut kokoro_tokens: Option<CString> = None;
    let mut kokoro_data_dir: Option<CString> = None;
    let mut kokoro_dict_dir: Option<CString> = None;
    let mut kokoro_lexicon: Option<CString> = None;
    let is_breeze2: bool = model_id == VOICE_MODEL_ID_BREEZE2_TW;
    let is_vits: bool =
        is_breeze2 || model_id == VOICE_MODEL_ID_PIPER_ZH || model_id == VOICE_MODEL_ID_PIPER_EN;
    if is_vits {
        let tokens_path: PathBuf = find_model_asset_file(
            weight_dir,
            &spec.outer_model_dir,
            VOICE_SHERPA_ARG_TOKENS_FILE,
        )
        .ok_or_else(|| format!("missing tokens.txt for VITS model `{model_id}`"))?;
        vits_model = Some(path_to_c_string(&spec.weight_file)?);
        vits_tokens = Some(path_to_c_string(&tokens_path)?);
        if let Some(lex_path) =
            find_model_asset_file(weight_dir, &spec.outer_model_dir, VOICE_ASSET_LEXICON_TXT)
        {
            vits_lexicon = Some(path_to_c_string(&lex_path)?);
        } else if is_breeze2 {
            return Err(format!(
                "missing lexicon.txt for Breeze2 model `{model_id}`"
            ));
        }
        if let Some(data_dir) =
            find_model_asset_dir(weight_dir, &spec.outer_model_dir, VOICE_ASSET_ESPEAK_DATA)
        {
            vits_data_dir = Some(path_to_c_string(&data_dir)?);
        }
        if let Some(dict_dir) =
            find_model_dict_dir(weight_dir, &spec.outer_model_dir, &spec.models_dir)
        {
            vits_dict_dir = Some(path_to_c_string(&dict_dir)?);
        } else if is_breeze2 {
            return Err(format!(
                "missing jieba dict dir for Breeze2 model `{model_id}`"
            ));
        }
    } else if model_id == VOICE_MODEL_ID_MATCHA_ZH_EN {
        let vocoder_path: PathBuf =
            find_model_asset_file(weight_dir, &spec.outer_model_dir, VOICE_FILE_MATCHA_VOCODER)
                .ok_or_else(|| format!("missing vocoder for Matcha model `{model_id}`"))?;
        let tokens_path: PathBuf = find_model_asset_file(
            weight_dir,
            &spec.outer_model_dir,
            VOICE_SHERPA_ARG_TOKENS_FILE,
        )
        .ok_or_else(|| format!("missing tokens.txt for Matcha model `{model_id}`"))?;
        matcha_acoustic = Some(path_to_c_string(&spec.weight_file)?);
        matcha_vocoder = Some(path_to_c_string(&vocoder_path)?);
        matcha_tokens = Some(path_to_c_string(&tokens_path)?);
        if let Some(lex_path) =
            find_model_asset_file(weight_dir, &spec.outer_model_dir, VOICE_ASSET_LEXICON_TXT)
        {
            matcha_lexicon = Some(path_to_c_string(&lex_path)?);
        }
        if let Some(data_dir) =
            find_model_asset_dir(weight_dir, &spec.outer_model_dir, VOICE_ASSET_ESPEAK_DATA)
        {
            matcha_data_dir = Some(path_to_c_string(&data_dir)?);
        }
        if let Some(dict_dir) =
            find_model_dict_dir(weight_dir, &spec.outer_model_dir, &spec.models_dir)
        {
            matcha_dict_dir = Some(path_to_c_string(&dict_dir)?);
        }
    } else {
        let voices_path: PathBuf =
            find_model_asset_file(weight_dir, &spec.outer_model_dir, VOICE_ASSET_VOICES_BIN)
                .ok_or_else(|| format!("missing voices.bin for Kokoro model `{model_id}`"))?;
        let tokens_path: PathBuf = find_model_asset_file(
            weight_dir,
            &spec.outer_model_dir,
            VOICE_SHERPA_ARG_TOKENS_FILE,
        )
        .ok_or_else(|| format!("missing tokens.txt for Kokoro model `{model_id}`"))?;
        kokoro_model = Some(path_to_c_string(&spec.weight_file)?);
        kokoro_voices = Some(path_to_c_string(&voices_path)?);
        kokoro_tokens = Some(path_to_c_string(&tokens_path)?);
        if let Some(data_dir) =
            find_model_asset_dir(weight_dir, &spec.outer_model_dir, VOICE_ASSET_ESPEAK_DATA)
        {
            kokoro_data_dir = Some(path_to_c_string(&data_dir)?);
        }
        if let Some(dict_dir) =
            find_model_dict_dir(weight_dir, &spec.outer_model_dir, &spec.models_dir)
        {
            kokoro_dict_dir = Some(path_to_c_string(&dict_dir)?);
        }
        let mut lexicons: Vec<String> = Vec::new();
        for lex_name in [VOICE_ASSET_LEXICON_US_EN, VOICE_ASSET_LEXICON_ZH] {
            if let Some(lex_path) =
                find_model_asset_file(weight_dir, &spec.outer_model_dir, lex_name)
            {
                lexicons.push(lex_path.to_string_lossy().into_owned());
            }
        }
        if !lexicons.is_empty() {
            let joined: String = lexicons.join(",");
            kokoro_lexicon = Some(
                CString::new(joined.as_bytes())
                    .map_err(|err: NulError| format!("invalid kokoro lexicon list: {err}"))?,
            );
        }
    }
    let config: SherpaOnnxOfflineTtsConfig = SherpaOnnxOfflineTtsConfig {
        model: SherpaOnnxOfflineTtsModelConfig {
            vits: SherpaOnnxOfflineTtsVitsModelConfig {
                model: opt_cstr_ptr(&vits_model),
                lexicon: opt_cstr_ptr(&vits_lexicon),
                tokens: opt_cstr_ptr(&vits_tokens),
                data_dir: opt_cstr_ptr(&vits_data_dir),
                noise_scale: VOICE_SHERPA_VITS_NOISE_SCALE,
                noise_scale_w: VOICE_SHERPA_VITS_NOISE_SCALE_W,
                length_scale: 1.0,
                dict_dir: opt_cstr_ptr(&vits_dict_dir),
            },
            num_threads: spec.num_threads.max(1) as i32,
            debug: 0,
            provider: VOICE_SHERPA_PROVIDER_CPU.as_ptr() as *const c_char,
            matcha: SherpaOnnxOfflineTtsMatchaModelConfig {
                acoustic_model: opt_cstr_ptr(&matcha_acoustic),
                vocoder: opt_cstr_ptr(&matcha_vocoder),
                lexicon: opt_cstr_ptr(&matcha_lexicon),
                tokens: opt_cstr_ptr(&matcha_tokens),
                data_dir: opt_cstr_ptr(&matcha_data_dir),
                noise_scale: VOICE_SHERPA_VITS_NOISE_SCALE,
                length_scale: 1.0,
                dict_dir: opt_cstr_ptr(&matcha_dict_dir),
            },
            kokoro: SherpaOnnxOfflineTtsKokoroModelConfig {
                model: opt_cstr_ptr(&kokoro_model),
                voices: opt_cstr_ptr(&kokoro_voices),
                tokens: opt_cstr_ptr(&kokoro_tokens),
                data_dir: opt_cstr_ptr(&kokoro_data_dir),
                length_scale: 1.0,
                dict_dir: opt_cstr_ptr(&kokoro_dict_dir),
                lexicon: opt_cstr_ptr(&kokoro_lexicon),
            },
        },
        rule_fsts: ptr::null(),
        max_num_sentences: 1,
        rule_fars: ptr::null(),
        silence_scale: VOICE_SHERPA_SILENCE_SCALE,
    };
    let tts_ptr: *const c_void = unsafe { (lib.create_tts)(&config) };
    if tts_ptr.is_null() {
        Err(format!(
            "SherpaOnnxCreateOfflineTts returned null for `{model_id}`"
        ))
    } else {
        Ok(tts_ptr)
    }
}

/// Ensures the thread-confined `WarmSherpaWorkerState` has the shared library and target ONNX model loaded in its bounded 2-slot LRU cache, returning `(tts_ptr, cache_hit)`.
///
/// # Arguments
///
/// - `&mut WarmSherpaWorkerState` - Dedicated worker thread state.
/// - `&WarmSherpaModelSpec` - Desired model weights and thread configuration.
///
/// # Returns
///
/// - `Result<(*const c_void, bool), String>` - Opaque `SherpaOnnxOfflineTts*` pointer and `true` on warm cache hit or `false` after loading a new model.
#[cfg(not(target_arch = "wasm32"))]
fn ensure_warm_sherpa_loaded(
    state: &mut WarmSherpaWorkerState,
    spec: &WarmSherpaModelSpec,
) -> Result<(*const c_void, bool), String> {
    if state.library.is_none() {
        state.library = Some(load_sherpa_capi_library()?);
    }
    let key: WarmSherpaCacheKey = WarmSherpaCacheKey {
        model_id: spec.model_id.clone(),
        weight_file: spec.weight_file.clone(),
        num_threads: spec.num_threads,
    };
    if let Some(pos) = state
        .cached_models
        .iter()
        .position(|(k, ptr): &(WarmSherpaCacheKey, *const c_void)| k == &key && !ptr.is_null())
    {
        let entry: (WarmSherpaCacheKey, *const c_void) = state.cached_models.remove(pos);
        let ptr_val: *const c_void = entry.1;
        state.cached_models.push(entry);
        return Ok((ptr_val, true));
    }
    let Some(lib) = state.library.as_ref() else {
        return Err(ERR_VOICE_WARM_SHERPA_UNAVAILABLE.to_string());
    };
    while state.cached_models.len() >= VOICE_WARM_SHERPA_MAX_CACHED_MODELS {
        let (_, old_ptr): (WarmSherpaCacheKey, *const c_void) = state.cached_models.remove(0);
        if !old_ptr.is_null() {
            unsafe {
                (lib.destroy_tts)(old_ptr);
            }
        }
    }
    let new_ptr: *const c_void = create_sherpa_tts_instance(lib, spec)?;
    state.cached_models.push((key, new_ptr));
    Ok((new_ptr, false))
}

/// Executes a single synthesis request inside the dedicated resident `WarmSherpaTtsWorker` OS thread with zero locks and zero process spawn.
///
/// # Arguments
///
/// - `&mut WarmSherpaWorkerState` - Thread-confined resident library and model handle.
/// - `&WarmSherpaSynthRequest` - Target model, UTF-8 text, speaker ID, and speech rate.
///
/// # Returns
///
/// - `Result<WarmSherpaPcmOutput, String>` - Raw mono `s16le` PCM output and timing telemetry.
#[cfg(not(target_arch = "wasm32"))]
fn execute_warm_sherpa_synth(
    state: &mut WarmSherpaWorkerState,
    req: &WarmSherpaSynthRequest,
) -> Result<WarmSherpaPcmOutput, String> {
    let started: Instant = Instant::now();
    let (tts_ptr, cache_hit): (*const c_void, bool) = ensure_warm_sherpa_loaded(state, &req.model)?;
    let Some(lib) = state.library.as_ref() else {
        return Err(ERR_VOICE_WARM_SHERPA_UNAVAILABLE.to_string());
    };
    let text_cstr: CString = CString::new(req.text.as_bytes())
        .map_err(|err: NulError| format!("speech text contains NUL byte: {err}"))?;
    let safe_speed: f32 = safe_clamp_f32(req.speed, VOICE_TTS_RATE_MIN, VOICE_TTS_RATE_MAX);
    let audio_ptr: *const SherpaOnnxGeneratedAudio =
        unsafe { (lib.generate_tts)(tts_ptr, text_cstr.as_ptr(), req.sid, safe_speed) };
    if audio_ptr.is_null() {
        return Err(ERR_VOICE_WARM_SHERPA_EMPTY_AUDIO.to_string());
    }
    let result: Result<(u32, Vec<u8>), String> = unsafe {
        let audio: &SherpaOnnxGeneratedAudio = &*audio_ptr;
        let out: Result<(u32, Vec<u8>), String> = if audio.samples.is_null()
            || audio.n <= 0
            || audio.n > VOICE_SHERPA_MAX_SAMPLES
            || audio.sample_rate < 8_000
        {
            Err(ERR_VOICE_WARM_SHERPA_EMPTY_AUDIO.to_string())
        } else {
            let sample_slice: &[f32] = slice::from_raw_parts(audio.samples, audio.n as usize);
            let pcm_le: Vec<u8> = float_samples_to_pcm_le_bytes(sample_slice);
            Ok((audio.sample_rate as u32, pcm_le))
        };
        (lib.destroy_audio)(audio_ptr);
        out
    };
    let (sample_rate_hz, pcm_le_bytes): (u32, Vec<u8>) = result?;
    Ok(WarmSherpaPcmOutput::new(
        sample_rate_hz,
        pcm_le_bytes,
        started.elapsed().as_millis() as u64,
        cache_hit,
    ))
}

/// Main event loop for the dedicated resident `WarmSherpaTtsWorker` background OS thread (zero `Mutex`).
///
/// # Arguments
///
/// - `UnboundedReceiver<WarmSherpaTtsCommand>` - Command channel receiving warmup and synthesis requests.
#[cfg(not(target_arch = "wasm32"))]
fn warm_sherpa_worker_loop(mut rx: UnboundedReceiver<WarmSherpaTtsCommand>) {
    let mut state: WarmSherpaWorkerState = WarmSherpaWorkerState {
        library: None,
        cached_models: Vec::with_capacity(VOICE_WARM_SHERPA_MAX_CACHED_MODELS),
    };
    while let Some(cmd) = rx.blocking_recv() {
        match cmd {
            WarmSherpaTtsCommand::Warmup { request, reply } => {
                let outcome: Result<(), String> = match catch_unwind(AssertUnwindSafe(|| {
                    ensure_warm_sherpa_loaded(&mut state, &request)
                        .map(|_: (*const c_void, bool)| ())
                })) {
                    Ok(res) => res,
                    Err(_) => Err(ERR_VOICE_SHERPA_PANIC.to_string()),
                };
                let _: Result<(), _> = reply.send(outcome);
            }
            WarmSherpaTtsCommand::Synthesize { request, reply } => {
                let outcome: Result<WarmSherpaPcmOutput, String> =
                    match catch_unwind(AssertUnwindSafe(|| {
                        execute_warm_sherpa_synth(&mut state, &request)
                    })) {
                        Ok(res) => res,
                        Err(_) => Err(ERR_VOICE_SHERPA_PANIC.to_string()),
                    };
                let _: Result<(), _> = reply.send(outcome);
            }
        }
    }
}

/// Returns the process-wide lock-free channel sender connected to the single dedicated resident `WarmSherpaTtsWorker` OS thread.
///
/// # Returns
///
/// - `&'static UnboundedSender<WarmSherpaTtsCommand>` - Sender for dispatching warmup and synthesis requests.
#[cfg(not(target_arch = "wasm32"))]
fn warm_sherpa_worker_tx() -> &'static UnboundedSender<WarmSherpaTtsCommand> {
    WARM_SHERPA_TTS_TX.get_or_init(|| {
        let (tx, rx): (
            UnboundedSender<WarmSherpaTtsCommand>,
            UnboundedReceiver<WarmSherpaTtsCommand>,
        ) = unbounded_channel();
        let _: JoinHandle<()> = spawn(move || {
            warm_sherpa_worker_loop(rx);
        });
        tx
    })
}

/// Resolves a `WarmSherpaModelSpec` when `config` selects a supported local Sherpa-ONNX TTS model whose real ONNX weight file (`>= 4 KiB`) is installed on disk.
///
/// # Arguments
///
/// - `&VoiceConfig` - Active voice configuration.
/// - `&Path` - Root local voice models directory.
///
/// # Returns
///
/// - `Option<WarmSherpaModelSpec>` - Model specification ready for in-process warm C-API loading.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_warm_sherpa_model_spec(
    config: &VoiceConfig,
    models_dir: &Path,
) -> Option<WarmSherpaModelSpec> {
    let model_id: &str = config.get_active_tts_model_id().as_str();
    let supported: bool = matches!(
        model_id,
        VOICE_MODEL_ID_BREEZE2_TW
            | VOICE_MODEL_ID_KOKORO_V1
            | VOICE_MODEL_ID_PIPER_ZH
            | VOICE_MODEL_ID_PIPER_EN
            | VOICE_MODEL_ID_MATCHA_ZH_EN
    );
    if !supported {
        return None;
    }
    let spec: BuiltInVoiceModelSpec = find_voice_model_spec(model_id)?;
    let weight_file: PathBuf = resolve_voice_model_path(models_dir, &spec);
    let file_len: u64 = fs::metadata(&weight_file)
        .map(|m: Metadata| if m.is_file() { m.len() } else { 0 })
        .unwrap_or(0);
    if file_len < VOICE_MIN_REAL_ONNX_BYTES {
        return None;
    }
    Some(WarmSherpaModelSpec {
        model_id: model_id.to_string(),
        weight_file,
        outer_model_dir: models_dir.join(model_id),
        models_dir: models_dir.to_path_buf(),
        num_threads: optimal_voice_cpu_threads(),
    })
}

/// Pre-loads the active local Sherpa-ONNX TTS model into the persistent in-process `WarmSherpaTtsWorker` so the first spoken clause incurs zero model-load latency.
///
/// # Arguments
///
/// - `&VoiceConfig` - Active voice configuration.
/// - `&Path` - Root local voice models directory.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` once resident weights are warm in RAM, or descriptive diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn warmup_warm_sherpa_tts(
    config: &VoiceConfig,
    models_dir: &Path,
) -> Result<(), String> {
    let clean: VoiceConfig = config.sanitized();
    let Some(model_spec) = build_warm_sherpa_model_spec(&clean, models_dir) else {
        return Err(ERR_VOICE_WARM_SHERPA_UNAVAILABLE.to_string());
    };
    let (reply_tx, reply_rx): WarmSherpaWarmupChannel = channel();
    let tx: &UnboundedSender<WarmSherpaTtsCommand> = warm_sherpa_worker_tx();
    tx.send(WarmSherpaTtsCommand::Warmup {
        request: model_spec,
        reply: reply_tx,
    })
    .map_err(|_: SendError<WarmSherpaTtsCommand>| {
        ERR_VOICE_WARM_SHERPA_CHANNEL_CLOSED.to_string()
    })?;
    match reply_rx.recv_timeout(Duration::from_secs(VOICE_SHERPA_WORKER_TIMEOUT_SECS)) {
        Ok(res) => res,
        Err(_) => Err(ERR_VOICE_SHERPA_TIMEOUT.to_string()),
    }
}

/// Synthesizes `text` directly into in-memory mono `s16le` PCM bytes via the persistent resident `libsherpa-onnx-c-api` engine (zero subprocess spawn and zero ONNX weight reload after warmup).
///
/// # Arguments
///
/// - `&str` - Spoken UTF-8 text to synthesize.
/// - `&VoiceConfig` - Active voice configuration selecting model, speaker voice, and speech rate.
/// - `&Path` - Root local voice models directory.
///
/// # Returns
///
/// - `Result<WarmSherpaPcmOutput, String>` - In-memory raw PCM output with sample rate, elapsed ms, and warm-cache hit indicator.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn synthesize_warm_sherpa_pcm(
    text: &str,
    config: &VoiceConfig,
    models_dir: &Path,
) -> Result<WarmSherpaPcmOutput, String> {
    let clean: VoiceConfig = config.sanitized();
    let spoken: String = prepare_spoken_response_text(text);
    if spoken.is_empty() {
        return Err(ERR_VOICE_EMPTY_TEXT.to_string());
    }
    let Some(model_spec) = build_warm_sherpa_model_spec(&clean, models_dir) else {
        return Err(ERR_VOICE_WARM_SHERPA_UNAVAILABLE.to_string());
    };
    let effective_text: String = if model_spec.model_id.as_str() == VOICE_MODEL_ID_BREEZE2_TW {
        normalize_breeze2_tw_text(&spoken)
    } else {
        spoken
    };
    if effective_text.is_empty() {
        return Err(ERR_VOICE_EMPTY_TEXT.to_string());
    }
    let sid: i32 = if model_spec.model_id.as_str() == VOICE_MODEL_ID_KOKORO_V1 {
        resolve_kokoro_speaker_id(clean.get_tts_voice_name().as_str(), &effective_text)
    } else {
        0
    };
    let (reply_tx, reply_rx): WarmSherpaSynthChannel = channel();
    let tx: &UnboundedSender<WarmSherpaTtsCommand> = warm_sherpa_worker_tx();
    tx.send(WarmSherpaTtsCommand::Synthesize {
        request: WarmSherpaSynthRequest {
            model: model_spec,
            text: effective_text,
            sid,
            speed: clean.get_tts_rate(),
        },
        reply: reply_tx,
    })
    .map_err(|_: SendError<WarmSherpaTtsCommand>| {
        ERR_VOICE_WARM_SHERPA_CHANNEL_CLOSED.to_string()
    })?;
    match reply_rx.recv_timeout(Duration::from_secs(VOICE_SHERPA_WORKER_TIMEOUT_SECS)) {
        Ok(res) => res,
        Err(_) => Err(ERR_VOICE_SHERPA_TIMEOUT.to_string()),
    }
}

/// Synthesizes `text` into a 16-bit PCM WAV file using safe OS-native speech synthesis (`macOS say`, Windows PowerShell SAPI, or Linux `espeak-ng`/`espeak`) so TTS works reliably out-of-the-box without requiring downloaded ONNX weights.
///
/// # Arguments
///
/// - `&str` - Non-empty sanitized spoken text.
/// - `&VoiceConfig` - Sanitized voice configuration providing rate and optional voice name.
/// - `&Path` - Destination `.wav` file path.
/// - `bool` - Whether this invocation is an automatic fallback after local neural TTS failed.
/// - `Instant` - Start timestamp for latency reporting.
///
/// # Returns
///
/// - `Result<VoiceSynthesisResult, String>` - Synthesis metadata or actionable error when OS speech is unavailable.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn synthesize_os_native_to_wav(
    text: &str,
    config: &VoiceConfig,
    output_path: &Path,
    is_fallback: bool,
    started: Instant,
) -> Result<VoiceSynthesisResult, String> {
    let backend_label: &str = if is_fallback {
        VOICE_BACKEND_OS_NATIVE_FALLBACK
    } else {
        VOICE_BACKEND_OS_NATIVE_TTS
    };
    let model_id: String = if is_fallback {
        VOICE_MODEL_ID_SYSTEM_NATIVE.to_string()
    } else {
        config.get_active_tts_model_id().clone()
    };
    let wpm: u32 = tts_rate_to_macos_wpm(config.get_tts_rate());
    let wpm_str: String = wpm.to_string();
    #[cfg(target_os = "macos")]
    {
        if let Some(say_bin) = resolve_voice_runner_binary(&[VOICE_CMD_SAY]) {
            let preferred_voice: &str = config.get_tts_voice_name().trim();
            let try_custom_voice: bool = !preferred_voice.is_empty()
                && preferred_voice != VOICE_DEFAULT_TW_VOICE
                && !preferred_voice.starts_with("zf_")
                && !preferred_voice.starts_with("af_");
            if try_custom_voice {
                let mut cmd: Command = Command::new(&say_bin);
                let _: &mut Command = cmd
                    .arg("-v")
                    .arg(preferred_voice)
                    .arg("-r")
                    .arg(&wpm_str)
                    .arg(VOICE_SAY_ARG_FILE_FORMAT)
                    .arg(VOICE_SAY_ARG_DATA_FORMAT)
                    .arg("-o")
                    .arg(output_path)
                    .arg(text)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::piped());
                if let Ok(out) = cmd.output()
                    && out.status.success()
                    && fs::metadata(output_path)
                        .map(|m: Metadata| m.is_file() && m.len() > 44)
                        .unwrap_or(false)
                {
                    return Ok(VoiceSynthesisResult::new(
                        model_id,
                        preferred_voice.to_string(),
                        output_path.to_string_lossy().into_owned(),
                        started.elapsed().as_millis() as u64,
                        backend_label.to_string(),
                        false,
                    ));
                }
            }
            let default_voice: &str = resolve_macos_multilingual_voice(text);
            let mut lang_cmd: Command = Command::new(&say_bin);
            let _: &mut Command = lang_cmd
                .arg("-v")
                .arg(default_voice)
                .arg("-r")
                .arg(&wpm_str)
                .arg(VOICE_SAY_ARG_FILE_FORMAT)
                .arg(VOICE_SAY_ARG_DATA_FORMAT)
                .arg("-o")
                .arg(output_path)
                .arg(text)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::piped());
            if let Ok(out) = lang_cmd.output()
                && out.status.success()
                && fs::metadata(output_path)
                    .map(|m: Metadata| m.is_file() && m.len() > 44)
                    .unwrap_or(false)
            {
                return Ok(VoiceSynthesisResult::new(
                    model_id,
                    default_voice.to_string(),
                    output_path.to_string_lossy().into_owned(),
                    started.elapsed().as_millis() as u64,
                    backend_label.to_string(),
                    false,
                ));
            }
            let mut default_cmd: Command = Command::new(&say_bin);
            let _: &mut Command = default_cmd
                .arg("-r")
                .arg(&wpm_str)
                .arg(VOICE_SAY_ARG_FILE_FORMAT)
                .arg(VOICE_SAY_ARG_DATA_FORMAT)
                .arg("-o")
                .arg(output_path)
                .arg(text)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::piped());
            let output: Output = default_cmd
                .output()
                .map_err(|err: io::Error| format_runner_spawn_error(VOICE_CMD_SAY, &err))?;
            if output.status.success()
                && fs::metadata(output_path)
                    .map(|m: Metadata| m.is_file() && m.len() > 44)
                    .unwrap_or(false)
            {
                return Ok(VoiceSynthesisResult::new(
                    model_id,
                    default_voice.to_string(),
                    output_path.to_string_lossy().into_owned(),
                    started.elapsed().as_millis() as u64,
                    backend_label.to_string(),
                    false,
                ));
            }
            let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(format!("macOS say synthesis failed: {stderr}"));
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(ps_bin) = resolve_voice_runner_binary(&[VOICE_CMD_POWERSHELL]) {
            let safe_rate: f32 = safe_clamp_f32(
                config.get_tts_rate(),
                VOICE_TTS_RATE_MIN,
                VOICE_TTS_RATE_MAX,
            );
            let sapi_rate: i32 = safe_clamp_f32((safe_rate - 1.0) * 6.0, -6.0, 6.0).round() as i32;
            let escaped_out: String = output_path.to_string_lossy().replace('\'', "''");
            let escaped_text: String = text.replace('\'', "''");
            let script: String = format!(
                "Add-Type -AssemblyName System.Speech; $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; $s.Rate = {sapi_rate}; $s.SetOutputToWaveFile('{escaped_out}'); $s.Speak('{escaped_text}'); $s.Dispose()"
            );
            let output: Output = Command::new(&ps_bin)
                .arg(VOICE_PS_ARG_NO_PROFILE)
                .arg(VOICE_PS_ARG_COMMAND)
                .arg(&script)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .output()
                .map_err(|err: io::Error| format_runner_spawn_error(VOICE_CMD_POWERSHELL, &err))?;
            if output.status.success()
                && fs::metadata(output_path)
                    .map(|m: Metadata| m.is_file() && m.len() > 44)
                    .unwrap_or(false)
            {
                return Ok(VoiceSynthesisResult::new(
                    model_id,
                    config.get_tts_voice_name().clone(),
                    output_path.to_string_lossy().into_owned(),
                    started.elapsed().as_millis() as u64,
                    backend_label.to_string(),
                    false,
                ));
            }
            let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(format!("Windows SAPI synthesis failed: {stderr}"));
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Some(espeak_bin) =
            resolve_voice_runner_binary(&[VOICE_CMD_ESPEAK_NG, VOICE_CMD_ESPEAK])
        {
            let voice_tag: &str = detect_spoken_language_tag(text);
            let output: Output = Command::new(&espeak_bin)
                .arg("-v")
                .arg(voice_tag)
                .arg("-s")
                .arg(&wpm_str)
                .arg("-w")
                .arg(output_path)
                .arg(text)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .output()
                .map_err(|err: io::Error| format_runner_spawn_error(VOICE_CMD_ESPEAK_NG, &err))?;
            if output.status.success()
                && fs::metadata(output_path)
                    .map(|m: Metadata| m.is_file() && m.len() > 44)
                    .unwrap_or(false)
            {
                return Ok(VoiceSynthesisResult::new(
                    model_id,
                    voice_tag.to_string(),
                    output_path.to_string_lossy().into_owned(),
                    started.elapsed().as_millis() as u64,
                    backend_label.to_string(),
                    false,
                ));
            }
            let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(format!("Linux espeak synthesis failed: {stderr}"));
        }
    }
    let _: (&str, &str, &str, &Path, &str, Instant) = (
        text,
        &model_id,
        &wpm_str,
        output_path,
        backend_label,
        started,
    );
    Err(ERR_VOICE_OS_TTS_UNAVAILABLE.to_string())
}

/// Spawns direct OS-native speech playback when WAV synthesis is unavailable (such as Linux `spd-say`), returning the tracked child handle.
///
/// # Arguments
///
/// - `&str` - Non-empty sanitized spoken text.
/// - `&VoiceConfig` - Sanitized voice configuration providing rate and optional voice name.
/// - `bool` - Whether this invocation is an automatic fallback after local neural TTS failed.
/// - `Instant` - Start timestamp for latency reporting.
///
/// # Returns
///
/// - `Result<(VoiceSynthesisResult, Child), String>` - Playback metadata and running child handle.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn spawn_os_native_direct_speech(
    text: &str,
    config: &VoiceConfig,
    is_fallback: bool,
    started: Instant,
) -> Result<(VoiceSynthesisResult, Child), String> {
    let backend_label: &str = if is_fallback {
        VOICE_BACKEND_OS_NATIVE_FALLBACK
    } else {
        VOICE_BACKEND_OS_NATIVE_TTS
    };
    #[cfg(target_os = "linux")]
    {
        if let Some(spd_bin) = resolve_voice_runner_binary(&[VOICE_CMD_SPD_SAY]) {
            let safe_rate: f32 = safe_clamp_f32(
                config.get_tts_rate(),
                VOICE_TTS_RATE_MIN,
                VOICE_TTS_RATE_MAX,
            );
            let pct_rate: i32 =
                safe_clamp_f32((safe_rate - 1.0) * 80.0, -50.0, 80.0).round() as i32;
            let rate_str: String = pct_rate.to_string();
            let child: Child = Command::new(&spd_bin)
                .arg("-r")
                .arg(&rate_str)
                .arg(text)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|err: io::Error| format_runner_spawn_error(VOICE_CMD_SPD_SAY, &err))?;
            let res: VoiceSynthesisResult = VoiceSynthesisResult::new(
                VOICE_MODEL_ID_SYSTEM_NATIVE.to_string(),
                config.get_tts_voice_name().clone(),
                String::new(),
                started.elapsed().as_millis() as u64,
                backend_label.to_string(),
                true,
            );
            return Ok((res, child));
        }
    }
    let _: (&str, &VoiceConfig, Instant, &str) = (text, config, started, backend_label);
    Err(ERR_VOICE_OS_TTS_UNAVAILABLE.to_string())
}

/// Synthesizes `text` using the persistent warm in-process `libsherpa-onnx-c-api` engine first, falling back to local ONNX CLI runners (`sherpa-onnx-offline-tts`, `kokoro-tts`, `piper`), and finally falling back to safe OS-native speech synthesis whenever local ONNX weights or runners are unavailable.
///
/// # Arguments
///
/// - `&str` - Non-empty sanitized spoken text.
/// - `&VoiceConfig` - Sanitized voice configuration.
/// - `Option<&BuiltInVoiceModelSpec>` - Matched catalog specification when available.
/// - `&Path` - Local voice models directory.
/// - `&Path` - Destination `.wav` file path.
/// - `Instant` - Start timestamp for latency reporting.
///
/// # Returns
///
/// - `Result<VoiceSynthesisResult, String>` - Synthesis outcome or actionable download/runner diagnostic.
#[cfg(not(target_arch = "wasm32"))]
fn synthesize_local_neural_to_wav(
    text: &str,
    config: &VoiceConfig,
    spec: Option<&BuiltInVoiceModelSpec>,
    models_dir: &Path,
    output_path: &Path,
    started: Instant,
) -> Result<VoiceSynthesisResult, String> {
    let model_id: &str = config.get_active_tts_model_id().as_str();
    let weight_file: PathBuf = spec
        .map(|s: &BuiltInVoiceModelSpec| resolve_voice_model_path(models_dir, s))
        .unwrap_or_else(|| {
            models_dir
                .join(VOICE_MODEL_ID_BREEZE2_TW)
                .join(VOICE_FILE_BREEZE2_MODEL)
        });
    if !weight_file.is_file() {
        if let Ok(os_res) = synthesize_os_native_to_wav(text, config, output_path, true, started) {
            return Ok(os_res);
        }
        let dl_hint: &str = spec
            .map(|s: &BuiltInVoiceModelSpec| s.get_download_url().as_str())
            .unwrap_or(VOICE_URL_BREEZE2_MODEL);
        return Err(format!(
            "open-source TTS model `{model_id}` weights not installed at {}; click Download in Voice Studio (source: {dl_hint})",
            weight_file.display()
        ));
    }
    if let Ok(warm_pcm) = synthesize_warm_sherpa_pcm(text, config, models_dir) {
        let wav_bytes: Vec<u8> = encode_pcm_le_to_wav_bytes(
            warm_pcm.get_sample_rate_hz(),
            warm_pcm.get_pcm_le_bytes().as_slice(),
        );
        fs::write(output_path, &wav_bytes)
            .map_err(|err: io::Error| format!("write synthesized wav failed: {err}"))?;
        return Ok(VoiceSynthesisResult::new(
            model_id.to_string(),
            config.get_tts_voice_name().clone(),
            output_path.to_string_lossy().into_owned(),
            started.elapsed().as_millis() as u64,
            VOICE_BACKEND_WARM_SHERPA_CAPI.to_string(),
            false,
        ));
    }
    let cpu_threads: usize = optimal_voice_cpu_threads();
    let threads_str: String = cpu_threads.to_string();
    let safe_rate: f32 = safe_clamp_f32(
        config.get_tts_rate(),
        VOICE_TTS_RATE_MIN,
        VOICE_TTS_RATE_MAX,
    );
    let length_scale: String = format!("{:.3}", 1.0 / safe_rate);
    let is_piper_model: bool = model_id == VOICE_MODEL_ID_BREEZE2_TW
        || model_id == VOICE_MODEL_ID_PIPER_ZH
        || model_id == VOICE_MODEL_ID_PIPER_EN;
    let outer_model_dir: PathBuf = models_dir.join(model_id);
    if let Some(sherpa_bin) = resolve_voice_runner_binary(&[VOICE_CMD_SHERPA_TTS])
        && let Some(cli_args) = build_sherpa_tts_cli_args_for_config(
            config,
            &weight_file,
            &outer_model_dir,
            cpu_threads,
            output_path,
            text,
        )
    {
        prepare_runner_binary_for_exec(&sherpa_bin);
        let mut cmd: Command = Command::new(&sherpa_bin);
        apply_runner_library_env(&mut cmd, &sherpa_bin);
        let _: &mut Command = cmd.args(&cli_args);
        let output: Output = match cmd.output() {
            Ok(out) => out,
            Err(err) => {
                return Err(format_runner_spawn_error(VOICE_CMD_SHERPA_TTS, &err));
            }
        };
        if !output.status.success() {
            let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(format!("sherpa-onnx-offline-tts failed: {stderr}"));
        }
        if !output_path.is_file()
            || fs::metadata(output_path)
                .map(|m: Metadata| m.len())
                .unwrap_or(0)
                == 0
        {
            return Err(format!(
                "sherpa-onnx-offline-tts completed without writing WAV output at {}",
                output_path.display()
            ));
        }
        return Ok(VoiceSynthesisResult::new(
            model_id.to_string(),
            config.get_tts_voice_name().clone(),
            output_path.to_string_lossy().into_owned(),
            started.elapsed().as_millis() as u64,
            VOICE_BACKEND_LOCAL_NEURAL_TTS.to_string(),
            false,
        ));
    }
    if !is_piper_model
        && let Some(kokoro_bin) = resolve_voice_runner_binary(&[VOICE_CMD_KOKORO_TTS])
    {
        prepare_runner_binary_for_exec(&kokoro_bin);
        let output: Output = match Command::new(&kokoro_bin)
            .arg(VOICE_ARG_MODEL)
            .arg(&weight_file)
            .arg(VOICE_ARG_OUTPUT)
            .arg(output_path)
            .arg(text)
            .env(VOICE_ENV_OMP_NUM_THREADS, &threads_str)
            .env(VOICE_ENV_ORT_NUM_THREADS, &threads_str)
            .output()
        {
            Ok(out) => out,
            Err(err) => {
                return Err(format_runner_spawn_error(VOICE_CMD_KOKORO_TTS, &err));
            }
        };
        if !output.status.success() {
            let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(format!("kokoro-tts synthesis failed: {stderr}"));
        }
        return Ok(VoiceSynthesisResult::new(
            model_id.to_string(),
            config.get_tts_voice_name().clone(),
            output_path.to_string_lossy().into_owned(),
            started.elapsed().as_millis() as u64,
            VOICE_BACKEND_LOCAL_NEURAL_TTS.to_string(),
            false,
        ));
    }
    if let Some(piper_bin) = resolve_voice_runner_binary(&[VOICE_CMD_PIPER]) {
        prepare_runner_binary_for_exec(&piper_bin);
        let mut child: Child = match Command::new(&piper_bin)
            .arg(VOICE_ARG_MODEL)
            .arg(&weight_file)
            .arg(VOICE_PIPER_ARG_LENGTH_SCALE)
            .arg(&length_scale)
            .arg(VOICE_ARG_OUTPUT_FILE)
            .arg(output_path)
            .env(VOICE_ENV_OMP_NUM_THREADS, &threads_str)
            .env(VOICE_ENV_ORT_NUM_THREADS, &threads_str)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(proc_handle) => proc_handle,
            Err(err) => {
                return Err(format_runner_spawn_error(VOICE_CMD_PIPER, &err));
            }
        };
        if let Some(mut stdin_pipe) = child.stdin.take() {
            let _: Result<(), io::Error> = stdin_pipe.write_all(text.as_bytes());
        }
        let output: Output = child
            .wait_with_output()
            .map_err(|err: io::Error| format!("wait piper failed: {err}"))?;
        if !output.status.success() {
            let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(format!("piper synthesis failed: {stderr}"));
        }
        return Ok(VoiceSynthesisResult::new(
            model_id.to_string(),
            config.get_tts_voice_name().clone(),
            output_path.to_string_lossy().into_owned(),
            started.elapsed().as_millis() as u64,
            VOICE_BACKEND_LOCAL_NEURAL_TTS.to_string(),
            false,
        ));
    }
    if let Ok(os_res) = synthesize_os_native_to_wav(text, config, output_path, true, started) {
        return Ok(os_res);
    }
    #[cfg(target_os = "android")]
    {
        return Err(ERR_VOICE_ANDROID_SELINUX_WX.to_string());
    }
    #[cfg(not(target_os = "android"))]
    {
        let runtime_url: &str = open_source_runtime_download_url();
        Err(format!(
            "open-source TTS weights `{model_id}` found, but local runner (`sherpa-onnx-offline-tts` / `piper` / `kokoro-tts`) is missing from ~/.euv-agent/bin/voice/ and PATH (portable runtime: {runtime_url})"
        ))
    }
}

/// Calls an OpenAI-compatible `POST /v1/audio/speech` endpoint via `http-request`, falling back to active LLM credentials when `VoiceConfig` leaves its own credentials blank.
///
/// # Arguments
///
/// - `&str` - Non-empty input text.
/// - `&VoiceConfig` - Sanitized voice configuration.
/// - `&Path` - Destination audio file path.
/// - `bool` - Whether to request `wav` (`true`) or `mp3` (`false`).
/// - `Instant` - Start timestamp for latency reporting.
/// - `Option<&str>` - Optional fallback API base URL from the active LLM profile.
/// - `Option<&str>` - Optional fallback API key from the active LLM profile.
///
/// # Returns
///
/// - `Result<VoiceSynthesisResult, String>` - Synthesis outcome or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn synthesize_openai_to_file_with_fallback(
    text: &str,
    config: &VoiceConfig,
    output_path: &Path,
    prefer_wav: bool,
    started: Instant,
    fallback_base_url: Option<&str>,
    fallback_api_key: Option<&str>,
) -> Result<VoiceSynthesisResult, String> {
    let api_key: String = resolve_voice_api_key_with_fallback(config, fallback_api_key);
    if api_key.is_empty() {
        return Err(ERR_VOICE_API_KEY_MISSING.to_string());
    }
    let base_url: String = resolve_voice_api_base_url(config, fallback_base_url);
    let endpoint: String = format!("{base_url}{VOICE_OPENAI_SPEECH_PATH}");
    let payload: Value = build_openai_tts_payload(config, text, prefer_wav);
    let body_bytes: Vec<u8> =
        to_vec(&payload).map_err(|err: Error| format!("encode TTS JSON payload failed: {err}"))?;
    let client: HttpClient = build_voice_http_client(VOICE_HTTP_TIMEOUT_SECS);
    let policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    let cancel: AtomicBool = AtomicBool::new(false);
    let auth_header: String = format!("Bearer {api_key}");
    let response: HttpResponse = send_http_with_retry(&policy, &cancel, &endpoint, || {
        let mut req: RequestBuilder = client.post(&endpoint);
        let _: &mut RequestBuilder = req
            .header(VOICE_HEADER_CONTENT_TYPE, VOICE_CONTENT_TYPE_JSON)
            .header(VOICE_HEADER_AUTHORIZATION, &auth_header)
            .body(body_bytes.clone());
        req.send()
    })?;
    let audio_bytes: &[u8] = response.bytes();
    let asset_kind: BinaryAssetKind = if prefer_wav {
        BinaryAssetKind::Wav
    } else {
        BinaryAssetKind::AnyBinary
    };
    validate_binary_download_payload(audio_bytes, None, asset_kind)?;
    fs::write(output_path, audio_bytes)
        .map_err(|err: io::Error| format!("write OpenAI TTS audio file failed: {err}"))?;
    let voice_name: String = if config.get_tts_voice_name().is_empty() {
        VOICE_OPENAI_DEFAULT_VOICE.to_string()
    } else {
        config.get_tts_voice_name().clone()
    };
    Ok(VoiceSynthesisResult::new(
        config.get_active_tts_model_id().clone(),
        voice_name,
        output_path.to_string_lossy().into_owned(),
        started.elapsed().as_millis() as u64,
        VOICE_BACKEND_OPENAI_TTS.to_string(),
        false,
    ))
}

/// Decodes a standard PCM16 RIFF/WAVE buffer into mono `f32` samples normalized to `[-1.0, 1.0]`.
///
/// # Arguments
///
/// - `&[u8]` - Raw WAV file bytes.
///
/// # Returns
///
/// - `Result<(i32, Vec<f32>), String>` - Tuple `(sample_rate_hz, mono_samples)` or validation error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn decode_wav_pcm16_mono_f32(wav_bytes: &[u8]) -> Result<(i32, Vec<f32>), String> {
    if wav_bytes.len() < 44
        || &wav_bytes[0..4] != VOICE_WAV_RIFF_MAGIC
        || &wav_bytes[8..12] != VOICE_WAV_WAVE_MAGIC
    {
        return Err(ERR_VOICE_WAV_INVALID.to_string());
    }
    let mut cursor: usize = 12;
    let mut channels: u16 = 1;
    let mut sample_rate: i32 = 16_000;
    let mut bits_per_sample: u16 = 16;
    let mut data_slice: Option<&[u8]> = None;
    while cursor + 8 <= wav_bytes.len() {
        let chunk_id: &[u8] = &wav_bytes[cursor..cursor + 4];
        let chunk_len: usize = u32::from_le_bytes([
            wav_bytes[cursor + 4],
            wav_bytes[cursor + 5],
            wav_bytes[cursor + 6],
            wav_bytes[cursor + 7],
        ]) as usize;
        let payload_start: usize = cursor + 8;
        let payload_end: usize = payload_start.saturating_add(chunk_len).min(wav_bytes.len());
        if chunk_id == VOICE_WAV_FMT_CHUNK && payload_end >= payload_start + 16 {
            channels =
                u16::from_le_bytes([wav_bytes[payload_start + 2], wav_bytes[payload_start + 3]])
                    .max(1);
            sample_rate = u32::from_le_bytes([
                wav_bytes[payload_start + 4],
                wav_bytes[payload_start + 5],
                wav_bytes[payload_start + 6],
                wav_bytes[payload_start + 7],
            ]) as i32;
            bits_per_sample =
                u16::from_le_bytes([wav_bytes[payload_start + 14], wav_bytes[payload_start + 15]]);
        } else if chunk_id == VOICE_WAV_DATA_CHUNK {
            data_slice = Some(&wav_bytes[payload_start..payload_end]);
            break;
        }
        let padded_len: usize = chunk_len.saturating_add(chunk_len % 2);
        cursor = payload_start.saturating_add(padded_len);
    }
    let Some(pcm_bytes) = data_slice else {
        return Err(ERR_VOICE_WAV_INVALID.to_string());
    };
    if bits_per_sample != 16 || sample_rate <= 0 || pcm_bytes.len() < 2 {
        return Err(ERR_VOICE_WAV_INVALID.to_string());
    }
    let ch_count: usize = usize::from(channels);
    let frame_bytes: usize = ch_count.saturating_mul(2);
    let frame_count: usize = pcm_bytes.len() / frame_bytes;
    let mut samples: Vec<f32> = Vec::with_capacity(frame_count);
    for frame_idx in 0..frame_count {
        let base: usize = frame_idx.saturating_mul(frame_bytes);
        let mut acc: f32 = 0.0;
        for ch_idx in 0..ch_count {
            let off: usize = base + ch_idx * 2;
            let raw: i16 = i16::from_le_bytes([pcm_bytes[off], pcm_bytes[off + 1]]);
            acc += (raw as f32) / 32_768.0;
        }
        samples.push((acc / (ch_count as f32)).clamp(-1.0, 1.0));
    }
    Ok((sample_rate, samples))
}

/// Assembles a [`SherpaCapiSttLibrary`] function table by resolving all 8 required C-API symbols through `resolve`.
///
/// # Arguments
///
/// - `Vec<*mut c_void>` - Owned dynamic library handles kept alive for the lifetime of the table.
/// - `F` - Symbol loader callback mapping each null-terminated C symbol name to its raw pointer.
///
/// # Returns
///
/// - `Result<SherpaCapiSttLibrary, String>` - Loaded STT C-API table or descriptive symbol error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn load_sherpa_capi_stt_with_resolver<F>(
    handles: Vec<*mut c_void>,
    mut resolve: F,
) -> Result<SherpaCapiSttLibrary, String>
where
    F: FnMut(&[u8]) -> Result<*mut c_void, String>,
{
    let create_rec_sym: *mut c_void = resolve(VOICE_SYM_CREATE_OFFLINE_RECOGNIZER)?;
    let destroy_rec_sym: *mut c_void = resolve(VOICE_SYM_DESTROY_OFFLINE_RECOGNIZER)?;
    let create_stream_sym: *mut c_void = resolve(VOICE_SYM_CREATE_OFFLINE_STREAM)?;
    let destroy_stream_sym: *mut c_void = resolve(VOICE_SYM_DESTROY_OFFLINE_STREAM)?;
    let accept_sym: *mut c_void = resolve(VOICE_SYM_ACCEPT_WAVEFORM_OFFLINE)?;
    let decode_sym: *mut c_void = resolve(VOICE_SYM_DECODE_OFFLINE_STREAM)?;
    let get_res_sym: *mut c_void = resolve(VOICE_SYM_GET_OFFLINE_STREAM_RESULT)?;
    let destroy_res_sym: *mut c_void = resolve(VOICE_SYM_DESTROY_OFFLINE_RESULT)?;
    let create_recognizer: SherpaCreateOfflineRecognizerFn = unsafe { transmute(create_rec_sym) };
    let destroy_recognizer: SherpaDestroyOfflineRecognizerFn =
        unsafe { transmute(destroy_rec_sym) };
    let create_stream: SherpaCreateOfflineStreamFn = unsafe { transmute(create_stream_sym) };
    let destroy_stream: SherpaDestroyOfflineStreamFn = unsafe { transmute(destroy_stream_sym) };
    let accept_waveform: SherpaAcceptWaveformOfflineFn = unsafe { transmute(accept_sym) };
    let decode_stream: SherpaDecodeOfflineStreamFn = unsafe { transmute(decode_sym) };
    let get_result: SherpaGetOfflineStreamResultFn = unsafe { transmute(get_res_sym) };
    let destroy_result: SherpaDestroyOfflineResultFn = unsafe { transmute(destroy_res_sym) };
    Ok(SherpaCapiSttLibrary {
        _handles: handles,
        create_recognizer,
        destroy_recognizer,
        create_stream,
        destroy_stream,
        accept_waveform,
        decode_stream,
        get_result,
        destroy_result,
    })
}

/// Loads the in-process `SherpaOnnxOfflineRecognizer` C-API function table from `libsherpa-onnx-c-api`.
///
/// # Returns
///
/// - `Result<SherpaCapiSttLibrary, String>` - Loaded STT C-API table or descriptive diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn load_sherpa_capi_stt_library() -> Result<SherpaCapiSttLibrary, String> {
    let lib_path: PathBuf = resolve_sherpa_capi_library()
        .ok_or_else(|| ERR_VOICE_WARM_SHERPA_UNAVAILABLE.to_string())?;
    #[cfg(target_os = "macos")]
    if let Some(lib_dir) = lib_path.parent() {
        clear_macos_quarantine(lib_dir, true);
    }
    let mut handles: Vec<*mut c_void> = preload_sibling_onnxruntime(&lib_path);
    let main_handle: *mut c_void = open_dynamic_library(&lib_path)?;
    handles.push(main_handle);
    load_sherpa_capi_stt_with_resolver(handles, |sym: &[u8]| load_dynamic_symbol(main_handle, sym))
}

/// Runs in-process `SenseVoice-Small` ONNX speech recognition via a loaded [`SherpaCapiSttLibrary`] table.
///
/// # Arguments
///
/// - `&SherpaCapiSttLibrary` - Loaded or mocked Sherpa C-API STT function table.
/// - `&Path` - Source WAV audio file path.
/// - `&Path` - Resolved SenseVoice `.onnx` model file path.
/// - `&Path` - Outer model directory containing `tokens.txt`.
/// - `&VoiceConfig` - Sanitized voice configuration.
/// - `Instant` - Start timestamp for latency reporting.
///
/// # Returns
///
/// - `Result<VoiceTranscriptionResult, String>` - Transcribed UTF-8 text or descriptive error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_sherpa_capi_stt_with_table(
    capi: &SherpaCapiSttLibrary,
    audio_path: &Path,
    model_path: &Path,
    outer_model_dir: &Path,
    config: &VoiceConfig,
    started: Instant,
) -> Result<VoiceTranscriptionResult, String> {
    let wav_bytes: Vec<u8> = fs::read(audio_path)
        .map_err(|err: io::Error| format!("read wav for in-process STT failed: {err}"))?;
    let (sample_rate, samples): (i32, Vec<f32>) = decode_wav_pcm16_mono_f32(&wav_bytes)?;
    let model_dir: &Path = model_path.parent().unwrap_or(outer_model_dir);
    let tokens_path: PathBuf =
        find_model_asset_file(model_dir, outer_model_dir, VOICE_SHERPA_ARG_TOKENS_FILE)
            .ok_or_else(|| ERR_VOICE_SHERPA_STT_NULL_HANDLE.to_string())?;
    let model_c: CString = path_to_c_string(model_path)?;
    let tokens_c: CString = path_to_c_string(&tokens_path)?;
    let lang_norm: &str =
        normalize_sensevoice_language(config.get_stt_language().as_str()).unwrap_or("");
    let lang_c: CString = CString::new(lang_norm)
        .map_err(|err: NulError| format!("invalid stt language string: {err}"))?;
    let empty_ptr: *const c_char = VOICE_SHERPA_EMPTY_CSTR.as_ptr() as *const c_char;
    let provider_ptr: *const c_char = VOICE_SHERPA_PROVIDER_CPU.as_ptr() as *const c_char;
    let decoding_ptr: *const c_char = VOICE_DECODING_GREEDY_SEARCH.as_ptr() as *const c_char;
    let rec_cfg: SherpaOnnxOfflineRecognizerConfig = SherpaOnnxOfflineRecognizerConfig {
        feat_config: SherpaOnnxFeatureConfig {
            sample_rate: 16_000,
            feature_dim: 80,
        },
        model_config: SherpaOnnxOfflineModelConfig {
            transducer: SherpaOnnxOfflineTransducerModelConfig {
                encoder: empty_ptr,
                decoder: empty_ptr,
                joiner: empty_ptr,
            },
            paraformer: SherpaOnnxOfflineParaformerModelConfig { model: empty_ptr },
            nemo_ctc: SherpaOnnxOfflineNemoEncDecCtcModelConfig { model: empty_ptr },
            whisper: SherpaOnnxOfflineWhisperModelConfig {
                encoder: empty_ptr,
                decoder: empty_ptr,
                language: empty_ptr,
                task: empty_ptr,
                tail_paddings: -1,
            },
            tdnn: SherpaOnnxOfflineTdnnModelConfig { model: empty_ptr },
            tokens: tokens_c.as_ptr(),
            num_threads: (optimal_voice_cpu_threads() as i32).max(1),
            debug: 0,
            provider: provider_ptr,
            model_type: empty_ptr,
            modeling_unit: empty_ptr,
            bpe_vocab: empty_ptr,
            telespeech_ctc: empty_ptr,
            sense_voice: SherpaOnnxOfflineSenseVoiceModelConfig {
                model: model_c.as_ptr(),
                language: lang_c.as_ptr(),
                use_itn: 1,
            },
            moonshine: SherpaOnnxOfflineMoonshineModelConfig {
                preprocessor: empty_ptr,
                encoder: empty_ptr,
                uncached_decoder: empty_ptr,
                cached_decoder: empty_ptr,
            },
            fire_red_asr: SherpaOnnxOfflineFireRedAsrModelConfig {
                encoder: empty_ptr,
                decoder: empty_ptr,
            },
            dolphin: SherpaOnnxOfflineDolphinModelConfig { model: empty_ptr },
        },
        lm_config: SherpaOnnxOfflineLMConfig {
            model: empty_ptr,
            scale: 1.0,
        },
        decoding_method: decoding_ptr,
        max_active_paths: 4,
        hotwords_file: empty_ptr,
        hotwords_score: 1.5,
        rule_fsts: empty_ptr,
        rule_fars: empty_ptr,
        blank_penalty: 0.0,
    };
    let recognizer: *const c_void = unsafe { (capi.create_recognizer)(&rec_cfg) };
    if recognizer.is_null() {
        return Err(ERR_VOICE_SHERPA_STT_NULL_HANDLE.to_string());
    }
    let stream: *const c_void = unsafe { (capi.create_stream)(recognizer) };
    if stream.is_null() {
        unsafe { (capi.destroy_recognizer)(recognizer) };
        return Err(ERR_VOICE_SHERPA_STT_NULL_HANDLE.to_string());
    }
    unsafe {
        (capi.accept_waveform)(stream, sample_rate, samples.as_ptr(), samples.len() as i32);
        (capi.decode_stream)(recognizer, stream);
    }
    let result_ptr: *const SherpaOnnxOfflineRecognizerResult = unsafe { (capi.get_result)(stream) };
    let transcript: String = if !result_ptr.is_null() {
        let text_ptr: *const c_char = unsafe { (*result_ptr).text };
        let extracted: String = if !text_ptr.is_null() {
            unsafe { CStr::from_ptr(text_ptr) }
                .to_string_lossy()
                .trim()
                .to_string()
        } else {
            String::new()
        };
        unsafe { (capi.destroy_result)(result_ptr) };
        extracted
    } else {
        String::new()
    };
    unsafe {
        (capi.destroy_stream)(stream);
        (capi.destroy_recognizer)(recognizer);
    }
    if transcript.is_empty() {
        return Err(ERR_VOICE_SHERPA_STT_EMPTY.to_string());
    }
    Ok(VoiceTranscriptionResult::new(
        config.get_active_stt_model_id().clone(),
        config.get_stt_language().clone(),
        transcript,
        started.elapsed().as_millis() as u64,
        VOICE_BACKEND_LOCAL_SHERPA_CAPI_STT.to_string(),
    ))
}

/// Runs in-process `SenseVoice-Small` ONNX speech recognition via `libsherpa-onnx-c-api` without spawning any child executable.
///
/// # Arguments
///
/// - `&Path` - Source WAV audio file path.
/// - `&Path` - Resolved SenseVoice `.onnx` model file path.
/// - `&Path` - Outer model directory containing `tokens.txt`.
/// - `&VoiceConfig` - Sanitized voice configuration.
/// - `Instant` - Start timestamp for latency reporting.
///
/// # Returns
///
/// - `Result<VoiceTranscriptionResult, String>` - Transcribed UTF-8 text or descriptive error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn transcribe_sherpa_capi_sensevoice(
    audio_path: &Path,
    model_path: &Path,
    outer_model_dir: &Path,
    config: &VoiceConfig,
    started: Instant,
) -> Result<VoiceTranscriptionResult, String> {
    let capi: SherpaCapiSttLibrary = load_sherpa_capi_stt_library()?;
    run_sherpa_capi_stt_with_table(
        &capi,
        audio_path,
        model_path,
        outer_model_dir,
        config,
        started,
    )
}

/// Resolves the effective mobile native TTS voice tag carrying both the active model ID and any explicit non-auto voice override so mobile OS fallbacks switch distinct timbres per model.
///
/// # Arguments
///
/// - `&VoiceConfig` - Active voice configuration.
///
/// # Returns
///
/// - `String` - Effective voice/model selector passed to the Android/iOS native TTS bridge.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_effective_mobile_tts_voice(config: &VoiceConfig) -> String {
    let explicit: &str = config.get_tts_voice_name().trim();
    let model_id: &str = config.get_active_tts_model_id().trim();
    if explicit.is_empty() || explicit.eq_ignore_ascii_case(VOICE_AUTO_TAG_LOWER) {
        model_id.to_string()
    } else if model_id.is_empty() || explicit.eq_ignore_ascii_case(model_id) {
        explicit.to_string()
    } else {
        format!("{model_id}|{explicit}")
    }
}

/// Computes an origin-root `/v1` fallback base URL when `base_url` includes a coding/plan subpath prefix before `/v1`.
///
/// # Arguments
///
/// - `&str` - Resolved OpenAI-compatible base URL.
///
/// # Returns
///
/// - `Option<String>` - Origin-root `/v1` base URL when distinct from `base_url`, else `None`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_openai_audio_fallback_base_url(base_url: &str) -> Option<String> {
    let trimmed: &str = base_url.trim().trim_end_matches('/');
    let scheme_idx: usize = trimmed.find("://")?;
    let after_scheme: &str = &trimmed[scheme_idx + 3..];
    let slash_off: usize = after_scheme.find('/')?;
    let origin: &str = &trimmed[..scheme_idx + 3 + slash_off];
    let path_part: &str = &after_scheme[slash_off..];
    if path_part.eq_ignore_ascii_case(VOICE_CANONICAL_V1_SUFFIX) {
        return None;
    }
    Some(format!("{origin}{VOICE_CANONICAL_V1_SUFFIX}"))
}

/// Resolves an alternative ASR model identifier for providers whose `/v1/audio/transcriptions` endpoint expects a provider-specific model name when the default `whisper-1` is rejected.
///
/// # Arguments
///
/// - `&str` - Target audio API base URL.
/// - `&str` - Requested STT model identifier.
///
/// # Returns
///
/// - `Option<&'static str>` - Provider-specific ASR model fallback when applicable.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_provider_stt_model_fallback(
    base_url: &str,
    current_model: &str,
) -> Option<&'static str> {
    if base_url.to_ascii_lowercase().contains(VOICE_STEPFUN_HOST)
        && current_model.eq_ignore_ascii_case(VOICE_DEFAULT_API_STT_MODEL)
    {
        return Some(VOICE_STEPFUN_ASR_MODEL);
    }
    None
}

/// Transcribes `audio_path` locally using open-source SenseVoice-Small ONNX via in-process `libsherpa-onnx-c-api` first and `sherpa-onnx-offline` CLI fallback second.
///
/// # Arguments
///
/// - `&Path` - Source 16 kHz audio file path.
/// - `&VoiceConfig` - Sanitized voice configuration.
/// - `Option<&BuiltInVoiceModelSpec>` - Matched catalog descriptor.
/// - `&Path` - Root voice models directory.
/// - `Instant` - Start timestamp for latency reporting.
///
/// # Returns
///
/// - `Result<VoiceTranscriptionResult, String>` - Transcribed UTF-8 text or actionable diagnostic.
#[cfg(not(target_arch = "wasm32"))]
fn transcribe_local_onnx(
    audio_path: &Path,
    config: &VoiceConfig,
    spec: Option<&BuiltInVoiceModelSpec>,
    models_dir: &Path,
    started: Instant,
) -> Result<VoiceTranscriptionResult, String> {
    let model_id: &str = config.get_active_stt_model_id().as_str();
    let model_path: PathBuf = spec
        .map(|s: &BuiltInVoiceModelSpec| resolve_voice_model_path(models_dir, s))
        .unwrap_or_else(|| {
            models_dir
                .join(VOICE_MODEL_ID_SENSEVOICE_SMALL)
                .join(VOICE_FILE_SENSEVOICE_SMALL)
        });
    if !model_path.is_file() {
        #[cfg(target_os = "android")]
        if !resolve_voice_api_key_with_fallback(config, None).is_empty() {
            return transcribe_openai_audio_with_fallback(audio_path, config, started, None, None);
        }
        let dl_hint: &str = spec
            .map(|s: &BuiltInVoiceModelSpec| s.get_download_url().as_str())
            .unwrap_or(VOICE_URL_SENSEVOICE_SMALL);
        return Err(format!(
            "open-source STT model `{model_id}` weights not installed at {}; click Download in Voice Studio (source: {dl_hint})",
            model_path.display()
        ));
    }
    let outer_model_dir: PathBuf = models_dir.join(model_id);
    if let Ok(capi_res) = transcribe_sherpa_capi_sensevoice(
        audio_path,
        &model_path,
        &outer_model_dir,
        config,
        started,
    ) {
        return Ok(capi_res);
    }
    let Some(sherpa_bin) = resolve_voice_runner_binary(&[VOICE_CMD_SHERPA_STT]) else {
        #[cfg(target_os = "android")]
        if !resolve_voice_api_key_with_fallback(config, None).is_empty() {
            return transcribe_openai_audio_with_fallback(audio_path, config, started, None, None);
        }
        #[cfg(target_os = "android")]
        {
            return Err(ERR_VOICE_ANDROID_SELINUX_WX.to_string());
        }
        #[cfg(not(target_os = "android"))]
        {
            let runtime_url: &str = open_source_runtime_download_url();
            return Err(format!(
                "open-source STT weights `{model_id}` found, but `sherpa-onnx-offline` runner is missing from ~/.euv-agent/bin/voice/ and PATH (portable runtime: {runtime_url})"
            ));
        }
    };
    prepare_runner_binary_for_exec(&sherpa_bin);
    let outer_model_dir: PathBuf = models_dir.join(model_id);
    let cli_args: Vec<String> = build_sherpa_stt_cli_args(
        &model_path,
        &outer_model_dir,
        config.get_stt_language().as_str(),
        optimal_voice_cpu_threads(),
        Some(audio_path),
    );
    let mut cmd: Command = Command::new(&sherpa_bin);
    apply_runner_library_env(&mut cmd, &sherpa_bin);
    let _: &mut Command = cmd.args(&cli_args);
    let output: Output = match cmd.output() {
        Ok(out) => out,
        Err(err) => {
            #[cfg(target_os = "android")]
            if (err.kind() == io::ErrorKind::PermissionDenied || err.raw_os_error() == Some(13))
                && !resolve_voice_api_key_with_fallback(config, None).is_empty()
            {
                return transcribe_openai_audio_with_fallback(
                    audio_path, config, started, None, None,
                );
            }
            return Err(format_runner_spawn_error(VOICE_CMD_SHERPA_STT, &err));
        }
    };
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!(
            "sherpa-onnx-offline transcription failed: {stderr}"
        ));
    }
    let stdout_str: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr_str: String = String::from_utf8_lossy(&output.stderr).into_owned();
    let transcript: String = parse_sherpa_stt_output(&stdout_str, &stderr_str);
    Ok(VoiceTranscriptionResult::new(
        model_id.to_string(),
        config.get_stt_language().clone(),
        transcript,
        started.elapsed().as_millis() as u64,
        VOICE_BACKEND_LOCAL_ONNX_STT.to_string(),
    ))
}

/// Transcribes `audio_path` locally using open-source Whisper GGML weights via `whisper-cli` or `whisper-cpp`.
///
/// # Arguments
///
/// - `&Path` - Source audio file path.
/// - `&VoiceConfig` - Sanitized voice configuration.
/// - `Option<&BuiltInVoiceModelSpec>` - Matched catalog entry when available.
/// - `&Path` - Directory storing downloaded Whisper GGML weights.
/// - `Instant` - Start timestamp for latency reporting.
///
/// # Returns
///
/// - `Result<VoiceTranscriptionResult, String>` - Transcribed UTF-8 text or actionable diagnostic.
#[cfg(not(target_arch = "wasm32"))]
fn transcribe_local_whisper(
    audio_path: &Path,
    config: &VoiceConfig,
    spec: Option<&BuiltInVoiceModelSpec>,
    models_dir: &Path,
    started: Instant,
) -> Result<VoiceTranscriptionResult, String> {
    let model_id: &str = config.get_active_stt_model_id().as_str();
    let model_path: PathBuf = spec
        .map(|s: &BuiltInVoiceModelSpec| resolve_voice_model_path(models_dir, s))
        .unwrap_or_else(|| {
            models_dir
                .join(VOICE_MODEL_ID_WHISPER_TINY)
                .join(VOICE_FILE_WHISPER_TINY)
        });
    if !model_path.is_file() {
        #[cfg(target_os = "android")]
        if !resolve_voice_api_key_with_fallback(config, None).is_empty() {
            return transcribe_openai_audio_with_fallback(audio_path, config, started, None, None);
        }
        let dl_hint: &str = spec
            .map(|s: &BuiltInVoiceModelSpec| s.get_download_url().as_str())
            .unwrap_or(VOICE_URL_WHISPER_TINY);
        return Err(format!(
            "open-source Whisper model `{model_id}` weights not installed at {}; click Download in Voice Studio (source: {dl_hint})",
            model_path.display()
        ));
    }
    let Some(cli_bin) =
        resolve_voice_runner_binary(&[VOICE_CMD_WHISPER_CLI, VOICE_CMD_WHISPER_CPP])
    else {
        #[cfg(target_os = "android")]
        if !resolve_voice_api_key_with_fallback(config, None).is_empty() {
            return transcribe_openai_audio_with_fallback(audio_path, config, started, None, None);
        }
        #[cfg(target_os = "android")]
        {
            return Err(ERR_VOICE_ANDROID_SELINUX_WX.to_string());
        }
        #[cfg(not(target_os = "android"))]
        {
            return Err(format!(
                "open-source Whisper weights `{model_id}` found, but neither `whisper-cli` nor `whisper-cpp` was found in ~/.euv-agent/bin/voice/ or PATH"
            ));
        }
    };
    prepare_runner_binary_for_exec(&cli_bin);
    let lang: String = config.get_stt_language().clone();
    let iso_lang: &str = lang.split(['-', '_']).next().unwrap_or(VOICE_LANG_AUTO);
    let threads_str: String = optimal_voice_cpu_threads().to_string();
    let output: Output = match Command::new(&cli_bin)
        .arg("-m")
        .arg(&model_path)
        .arg("-f")
        .arg(audio_path)
        .arg("-l")
        .arg(iso_lang)
        .arg("-t")
        .arg(&threads_str)
        .arg(VOICE_WHISPER_ARG_BEAM_SIZE)
        .arg("1")
        .arg(VOICE_WHISPER_ARG_BEST_OF)
        .arg("1")
        .arg(VOICE_WHISPER_ARG_NO_TIMESTAMPS)
        .output()
    {
        Ok(out) => out,
        Err(err) => {
            #[cfg(target_os = "android")]
            if (err.kind() == io::ErrorKind::PermissionDenied || err.raw_os_error() == Some(13))
                && !resolve_voice_api_key_with_fallback(config, None).is_empty()
            {
                return transcribe_openai_audio_with_fallback(
                    audio_path, config, started, None, None,
                );
            }
            return Err(format_runner_spawn_error(VOICE_CMD_WHISPER_CLI, &err));
        }
    };
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!(
            "{} transcription failed: {stderr}",
            cli_bin.display()
        ));
    }
    let transcript: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(VoiceTranscriptionResult::new(
        model_id.to_string(),
        lang,
        transcript,
        started.elapsed().as_millis() as u64,
        VOICE_BACKEND_LOCAL_WHISPER.to_string(),
    ))
}

/// Calls an OpenAI-compatible `POST /v1/audio/transcriptions` multipart endpoint via `http-request`, falling back to active LLM credentials when `VoiceConfig` leaves its own credentials blank.
///
/// # Arguments
///
/// - `&Path` - Source audio file path.
/// - `&VoiceConfig` - Sanitized voice configuration.
/// - `Instant` - Start timestamp for latency reporting.
/// - `Option<&str>` - Optional fallback API base URL from the active LLM profile.
/// - `Option<&str>` - Optional fallback API key from the active LLM profile.
///
/// # Returns
///
/// - `Result<VoiceTranscriptionResult, String>` - Transcribed UTF-8 text or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
fn transcribe_openai_audio_with_fallback(
    audio_path: &Path,
    config: &VoiceConfig,
    started: Instant,
    fallback_base_url: Option<&str>,
    fallback_api_key: Option<&str>,
) -> Result<VoiceTranscriptionResult, String> {
    let api_key: String = resolve_voice_api_key_with_fallback(config, fallback_api_key);
    if api_key.is_empty() {
        return Err(ERR_VOICE_API_KEY_MISSING.to_string());
    }
    let audio_bytes: Vec<u8> = fs::read(audio_path)
        .map_err(|err: io::Error| format!("read audio file for transcription failed: {err}"))?;
    let filename: String = audio_path
        .file_name()
        .and_then(|n: &OsStr| n.to_str())
        .unwrap_or(VOICE_DEFAULT_AUDIO_FILENAME)
        .to_string();
    let base_url: String = resolve_voice_api_base_url(config, fallback_base_url);
    let mut candidate_bases: Vec<String> = vec![base_url.clone()];
    if let Some(alt_base) = resolve_openai_audio_fallback_base_url(&base_url) {
        candidate_bases.push(alt_base);
    }
    let client: HttpClient = build_voice_http_client(VOICE_HTTP_TIMEOUT_SECS);
    let policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    let cancel: AtomicBool = AtomicBool::new(false);
    let auth_header: String = format!("Bearer {api_key}");
    let primary_model: &str = config.get_api_stt_model().as_str();
    let mut last_err: String = String::new();
    let mut response_opt: Option<HttpResponse> = None;
    'attempt: for candidate_base in candidate_bases.iter() {
        let mut candidate_models: Vec<&str> = vec![primary_model];
        if let Some(alt_model) = resolve_provider_stt_model_fallback(candidate_base, primary_model)
        {
            candidate_models.push(alt_model);
        }
        let endpoint: String = format!("{candidate_base}{VOICE_OPENAI_TRANSCRIPTIONS_PATH}");
        for stt_model in candidate_models {
            let seq: u64 = VOICE_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
            let boundary: String = format!("{VOICE_MULTIPART_BOUNDARY_PREFIX}{seq}");
            let body: Vec<u8> = build_openai_stt_multipart_body(
                &boundary,
                &audio_bytes,
                &filename,
                stt_model,
                config.get_stt_language().as_str(),
            );
            let content_type: String = format!("multipart/form-data; boundary={boundary}");
            match send_http_with_retry(&policy, &cancel, &endpoint, || {
                let mut req: RequestBuilder = client.post(&endpoint);
                let _: &mut RequestBuilder = req
                    .header(VOICE_HEADER_CONTENT_TYPE, &content_type)
                    .header(VOICE_HEADER_AUTHORIZATION, &auth_header)
                    .body(body.clone());
                req.send()
            }) {
                Ok(resp) => {
                    response_opt = Some(resp);
                    break 'attempt;
                }
                Err(err) => {
                    let is_not_found: bool = err.contains(VOICE_HTTP_404_MARKER);
                    let is_bad_req: bool = err.contains(VOICE_HTTP_400_MARKER);
                    last_err = err;
                    if is_not_found {
                        continue 'attempt;
                    }
                    if !is_bad_req {
                        break 'attempt;
                    }
                }
            }
        }
    }
    let response: HttpResponse = match response_opt {
        Some(resp) => resp,
        None => return Err(last_err),
    };
    let parsed: Value = from_slice::<Value>(response.bytes())
        .map_err(|err: Error| format!("parse OpenAI STT JSON failed: {err}"))?;
    let text: String = parsed
        .get(VOICE_JSON_FIELD_TEXT)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or_default()
        .trim()
        .to_string();
    Ok(VoiceTranscriptionResult::new(
        config.get_active_stt_model_id().clone(),
        config.get_stt_language().clone(),
        text,
        started.elapsed().as_millis() as u64,
        VOICE_BACKEND_OPENAI_STT.to_string(),
    ))
}

/// Sends a graceful `SIGINT` on Unix (or kills on non-Unix) so `rec`/`sox`/`arecord`/`sherpa-onnx-microphone-offline` flush audio headers or transcript buffers before exiting.
///
/// # Arguments
///
/// - `&mut Child` - Running microphone capture child process.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn signal_recorder_interrupt(child: &mut Child) {
    #[cfg(unix)]
    {
        let pid_str: String = child.id().to_string();
        let sent_ok: bool = Command::new(VOICE_CMD_KILL)
            .arg(VOICE_ARG_SIGINT)
            .arg(&pid_str)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s: ExitStatus| s.success());
        if !sent_ok {
            let _: Result<(), io::Error> = child.kill();
        }
    }
    #[cfg(not(unix))]
    {
        let _: Result<(), io::Error> = child.kill();
    }
}

/// Builds shared leading `ffmpeg` arguments for microphone capture, skipping low-buffer flags on macOS AVFoundation.
///
/// # Arguments
///
/// - `bool` - When `true`, prepends `-y` for file-backed WAV capture.
/// - `bool` - When `true`, appends low-latency demuxer flags for non-macOS capture devices.
///
/// # Returns
///
/// - `Vec<&'static str>` - Ordered leading CLI arguments for `ffmpeg`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_ffmpeg_capture_prefix_args(
    overwrite_output: bool,
    low_latency_flags: bool,
) -> Vec<&'static str> {
    let mut args: Vec<&'static str> = Vec::with_capacity(11);
    if overwrite_output {
        args.push(VOICE_FFMPEG_ARG_OVERWRITE);
    }
    args.push(VOICE_FFMPEG_ARG_LOGLEVEL);
    args.push(VOICE_FFMPEG_ARG_ERROR);
    if low_latency_flags {
        args.push(VOICE_FFMPEG_ARG_FFLAGS);
        args.push(VOICE_FFMPEG_VAL_NOBUFFER);
        args.push(VOICE_FFMPEG_ARG_FLAGS);
        args.push(VOICE_FFMPEG_VAL_LOW_DELAY);
        args.push(VOICE_FFMPEG_ARG_PROBESIZE);
        args.push(VOICE_FFMPEG_VAL_PROBESIZE);
        args.push(VOICE_FFMPEG_ARG_ANALYZEDURATION);
        args.push(VOICE_FFMPEG_VAL_ZERO);
    }
    args
}

/// Spawns cross-platform open-source 16 kHz mono PCM WAV microphone capture via `ffmpeg`, automatically falling back to `rec`/`sox`, Linux `arecord`, or `sherpa-onnx-microphone-offline` when `ffmpeg` is absent.
///
/// # Arguments
///
/// - `&Path` - Destination `.wav` file path written by file-based recorders.
/// - `&VoiceConfig` - Active voice configuration used when falling back to direct `sherpa-onnx-microphone-offline`.
/// - `&Path` - Root voice models directory used when falling back to direct `sherpa-onnx-microphone-offline`.
///
/// # Returns
///
/// - `Result<(Child, u8), String>` - Tracked capture child process and its `VOICE_RECORDER_KIND_*` tag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn spawn_mic_recorder(
    out_wav: &Path,
    config: &VoiceConfig,
    models_dir: &Path,
) -> Result<(Child, u8), String> {
    let mut last_failure: Option<String> = None;
    if let Some(ffmpeg_bin) = resolve_voice_runner_binary(&[VOICE_CMD_FFMPEG]) {
        prepare_runner_binary_for_exec(&ffmpeg_bin);
        #[cfg(target_os = "macos")]
        let (fmt, input): (&str, String) = {
            let discovered: String = discover_macos_avfoundation_audio_input(&ffmpeg_bin)
                .unwrap_or_else(|| VOICE_FFMPEG_INPUT_MACOS.to_string());
            (VOICE_FFMPEG_FMT_MACOS, discovered)
        };
        #[cfg(target_os = "linux")]
        let (fmt, input): (&str, String) =
            (VOICE_FFMPEG_FMT_LINUX, VOICE_FFMPEG_INPUT_LINUX.to_string());
        #[cfg(target_os = "windows")]
        let (fmt, input): (&str, String) =
            (VOICE_FFMPEG_FMT_WIN, VOICE_FFMPEG_INPUT_WIN.to_string());
        #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
        let (fmt, input): (&str, String) = (
            VOICE_FFMPEG_FMT_FALLBACK,
            VOICE_FFMPEG_INPUT_FALLBACK.to_string(),
        );
        let prefix_args: Vec<&'static str> =
            build_ffmpeg_capture_prefix_args(true, !cfg!(target_os = "macos"));
        let mut ffmpeg_cmd: Command = Command::new(&ffmpeg_bin);
        let _: &mut Command = ffmpeg_cmd.args(&prefix_args);
        let spawned: Result<Child, io::Error> = ffmpeg_cmd
            .arg("-f")
            .arg(fmt)
            .arg("-i")
            .arg(&input)
            .arg("-ac")
            .arg("1")
            .arg("-ar")
            .arg(VOICE_FFMPEG_RATE_16K)
            .arg("-acodec")
            .arg(VOICE_FFMPEG_CODEC_PCM16)
            .arg(out_wav)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn();
        match spawned {
            Ok(mut child) => match verify_recorder_child_started(&mut child) {
                Ok(()) => return Ok((child, VOICE_RECORDER_KIND_FFMPEG)),
                Err(err) => {
                    last_failure = Some(format!("ffmpeg ({fmt} {input}): {err}"));
                }
            },
            Err(err) => {
                last_failure = Some(format_runner_spawn_error(VOICE_CMD_FFMPEG, &err));
            }
        }
    }
    if let Some(rec_bin) = resolve_voice_runner_binary(&[VOICE_CMD_REC]) {
        prepare_runner_binary_for_exec(&rec_bin);
        if let Ok(mut child) = Command::new(&rec_bin)
            .arg("-q")
            .arg("-r")
            .arg(VOICE_FFMPEG_RATE_16K)
            .arg("-c")
            .arg("1")
            .arg("-b")
            .arg("16")
            .arg("-e")
            .arg(VOICE_SOX_ARG_ENCODING)
            .arg(out_wav)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
        {
            match verify_recorder_child_started(&mut child) {
                Ok(()) => return Ok((child, VOICE_RECORDER_KIND_SIGINT_WAV)),
                Err(err) => {
                    last_failure = Some(format!("rec: {err}"));
                }
            }
        }
    }
    if let Some(sox_bin) = resolve_voice_runner_binary(&[VOICE_CMD_SOX]) {
        prepare_runner_binary_for_exec(&sox_bin);
        if let Ok(mut child) = Command::new(&sox_bin)
            .arg("-q")
            .arg("-d")
            .arg("-r")
            .arg(VOICE_FFMPEG_RATE_16K)
            .arg("-c")
            .arg("1")
            .arg("-b")
            .arg("16")
            .arg("-e")
            .arg(VOICE_SOX_ARG_ENCODING)
            .arg(out_wav)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
        {
            match verify_recorder_child_started(&mut child) {
                Ok(()) => return Ok((child, VOICE_RECORDER_KIND_SIGINT_WAV)),
                Err(err) => {
                    last_failure = Some(format!("sox: {err}"));
                }
            }
        }
    }
    #[cfg(target_os = "linux")]
    if let Some(arecord_bin) = resolve_voice_runner_binary(&[VOICE_CMD_ARECORD])
        && let Ok(mut child) = Command::new(&arecord_bin)
            .arg("-q")
            .arg("-f")
            .arg(VOICE_LINUX_RAW_FORMAT)
            .arg("-r")
            .arg(VOICE_FFMPEG_RATE_16K)
            .arg("-c")
            .arg("1")
            .arg("-t")
            .arg(VOICE_WAV_EXT)
            .arg(out_wav)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
    {
        match verify_recorder_child_started(&mut child) {
            Ok(()) => return Ok((child, VOICE_RECORDER_KIND_SIGINT_WAV)),
            Err(err) => {
                last_failure = Some(format!("arecord: {err}"));
            }
        }
    }
    if let Some(sherpa_mic_bin) = resolve_voice_runner_binary(&[VOICE_CMD_SHERPA_MIC_OFFLINE]) {
        let stt_id: &str = config.get_active_stt_model_id().as_str();
        let spec: Option<BuiltInVoiceModelSpec> = find_voice_model_spec(stt_id);
        let model_path: PathBuf = spec
            .as_ref()
            .map(|s: &BuiltInVoiceModelSpec| resolve_voice_model_path(models_dir, s))
            .unwrap_or_else(|| {
                models_dir
                    .join(VOICE_MODEL_ID_SENSEVOICE_SMALL)
                    .join(VOICE_FILE_SENSEVOICE_SMALL)
            });
        if model_path.is_file() {
            prepare_runner_binary_for_exec(&sherpa_mic_bin);
            let outer_dir: PathBuf = models_dir.join(stt_id);
            let cli_args: Vec<String> = build_sherpa_stt_cli_args(
                &model_path,
                &outer_dir,
                config.get_stt_language().as_str(),
                optimal_voice_cpu_threads(),
                None,
            );
            let mut cmd: Command = Command::new(&sherpa_mic_bin);
            apply_runner_library_env(&mut cmd, &sherpa_mic_bin);
            if let Ok(mut child) = cmd
                .args(&cli_args)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
            {
                match verify_recorder_child_started(&mut child) {
                    Ok(()) => return Ok((child, VOICE_RECORDER_KIND_SHERPA_MIC)),
                    Err(err) => {
                        last_failure = Some(format!("sherpa-onnx-microphone-offline: {err}"));
                    }
                }
            }
        }
    }
    if let Some(detail) = last_failure {
        return Err(format!(
            "microphone capture unavailable (check microphone connection and OS microphone permission): {detail}"
        ));
    }
    #[cfg(target_os = "android")]
    {
        return Err(ERR_VOICE_ANDROID_MIC_UNAVAILABLE.to_string());
    }
    #[cfg(target_os = "ios")]
    {
        return Err(ERR_VOICE_IOS_MIC_UNAVAILABLE.to_string());
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    Err(ERR_VOICE_FFMPEG_MISSING.to_string())
}

/// Spawns a zero-buffering cross-platform open-source live 16 kHz mono `s16le` PCM capture stream to `stdout` (`pipe:1`), preferring `ffmpeg` and falling back cleanly to `rec`/`sox` or Linux `parecord`/`arecord`.
///
/// # Returns
///
/// - `Result<Child, String>` - Live PCM capture child process with `stdout` piped.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn spawn_low_latency_ffmpeg_pcm_stream() -> Result<Child, String> {
    let mut last_failure: Option<String> = None;
    if let Some(ffmpeg_bin) = resolve_voice_runner_binary(&[VOICE_CMD_FFMPEG]) {
        prepare_runner_binary_for_exec(&ffmpeg_bin);
        #[cfg(target_os = "macos")]
        let (fmt, input): (&str, String) = {
            let discovered: String = discover_macos_avfoundation_audio_input(&ffmpeg_bin)
                .unwrap_or_else(|| VOICE_FFMPEG_INPUT_MACOS.to_string());
            (VOICE_FFMPEG_FMT_MACOS, discovered)
        };
        #[cfg(target_os = "linux")]
        let (fmt, input): (&str, String) =
            (VOICE_FFMPEG_FMT_LINUX, VOICE_FFMPEG_INPUT_LINUX.to_string());
        #[cfg(target_os = "windows")]
        let (fmt, input): (&str, String) =
            (VOICE_FFMPEG_FMT_WIN, VOICE_FFMPEG_INPUT_WIN.to_string());
        #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
        let (fmt, input): (&str, String) = (
            VOICE_FFMPEG_FMT_FALLBACK,
            VOICE_FFMPEG_INPUT_FALLBACK.to_string(),
        );
        let prefix_args: Vec<&'static str> =
            build_ffmpeg_capture_prefix_args(false, !cfg!(target_os = "macos"));
        let mut ffmpeg_pcm_cmd: Command = Command::new(&ffmpeg_bin);
        let _: &mut Command = ffmpeg_pcm_cmd.args(&prefix_args);
        let spawned: Result<Child, io::Error> = ffmpeg_pcm_cmd
            .arg("-f")
            .arg(fmt)
            .arg("-i")
            .arg(&input)
            .arg("-ac")
            .arg("1")
            .arg("-ar")
            .arg(VOICE_FFMPEG_RATE_16K)
            .arg("-f")
            .arg(VOICE_FFMPEG_VAL_S16LE)
            .arg(VOICE_FFMPEG_VAL_PIPE1)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        match spawned {
            Ok(mut child) => match verify_recorder_child_started(&mut child) {
                Ok(()) => return Ok(child),
                Err(err) => {
                    last_failure = Some(format!("ffmpeg ({fmt} {input}): {err}"));
                }
            },
            Err(err) => {
                last_failure = Some(format_runner_spawn_error(VOICE_CMD_FFMPEG, &err));
            }
        }
    }
    if let Some(rec_bin) = resolve_voice_runner_binary(&[VOICE_CMD_REC]) {
        prepare_runner_binary_for_exec(&rec_bin);
        let spawned: Result<Child, io::Error> = Command::new(&rec_bin)
            .arg("-q")
            .arg("-t")
            .arg("raw")
            .arg("-r")
            .arg(VOICE_FFMPEG_RATE_16K)
            .arg("-c")
            .arg("1")
            .arg("-b")
            .arg("16")
            .arg("-e")
            .arg(VOICE_SOX_ARG_ENCODING)
            .arg("-")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        match spawned {
            Ok(mut child) => match verify_recorder_child_started(&mut child) {
                Ok(()) => return Ok(child),
                Err(err) => {
                    last_failure = Some(format!("rec: {err}"));
                }
            },
            Err(err) => {
                last_failure = Some(format_runner_spawn_error(VOICE_CMD_REC, &err));
            }
        }
    }
    if let Some(sox_bin) = resolve_voice_runner_binary(&[VOICE_CMD_SOX]) {
        prepare_runner_binary_for_exec(&sox_bin);
        let spawned: Result<Child, io::Error> = Command::new(&sox_bin)
            .arg("-q")
            .arg("-d")
            .arg("-t")
            .arg("raw")
            .arg("-r")
            .arg(VOICE_FFMPEG_RATE_16K)
            .arg("-c")
            .arg("1")
            .arg("-b")
            .arg("16")
            .arg("-e")
            .arg(VOICE_SOX_ARG_ENCODING)
            .arg("-")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        match spawned {
            Ok(mut child) => match verify_recorder_child_started(&mut child) {
                Ok(()) => return Ok(child),
                Err(err) => {
                    last_failure = Some(format!("sox: {err}"));
                }
            },
            Err(err) => {
                last_failure = Some(format_runner_spawn_error(VOICE_CMD_SOX, &err));
            }
        }
    }
    #[cfg(target_os = "linux")]
    if let Some(parecord_bin) = resolve_voice_runner_binary(&[VOICE_CMD_PARECORD])
        && let Ok(mut child) = Command::new(&parecord_bin)
            .arg(VOICE_PARECORD_ARG_RAW)
            .arg(VOICE_PARECORD_ARG_RATE)
            .arg(VOICE_PARECORD_ARG_CHANNELS)
            .arg(VOICE_PARECORD_ARG_FORMAT)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        && verify_recorder_child_started(&mut child).is_ok()
    {
        return Ok(child);
    }
    #[cfg(target_os = "linux")]
    if let Some(arecord_bin) = resolve_voice_runner_binary(&[VOICE_CMD_ARECORD])
        && let Ok(mut child) = Command::new(&arecord_bin)
            .arg("-q")
            .arg("-f")
            .arg(VOICE_LINUX_RAW_FORMAT)
            .arg("-r")
            .arg(VOICE_FFMPEG_RATE_16K)
            .arg("-c")
            .arg("1")
            .arg("-t")
            .arg("raw")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        && verify_recorder_child_started(&mut child).is_ok()
    {
        return Ok(child);
    }
    if let Some(reason) = last_failure {
        return Err(reason);
    }
    #[cfg(target_os = "android")]
    {
        return Err(ERR_VOICE_ANDROID_MIC_UNAVAILABLE.to_string());
    }
    #[cfg(target_os = "ios")]
    {
        return Err(ERR_VOICE_IOS_MIC_UNAVAILABLE.to_string());
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    Err(ERR_VOICE_FFMPEG_MISSING.to_string())
}

/// Spawns a persistent low-latency `ffplay` raw `s16le` PCM sink accepting continuous audio chunks on `stdin` with 0ms inter-chunk silence.
///
/// # Arguments
///
/// - `u32` - Mono PCM sample rate in Hz (e.g. `22_050` or `24_000`).
///
/// # Returns
///
/// - `Result<Child, String>` - Long-lived `ffplay` child process with piped `stdin`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn spawn_persistent_ffplay_raw_pcm_sink(sample_rate_hz: u32) -> Result<Child, String> {
    let Some(ffplay_bin) = resolve_voice_runner_binary(&[VOICE_CMD_FFPLAY]) else {
        return Err(ERR_VOICE_NO_PLAYER.to_string());
    };
    prepare_runner_binary_for_exec(&ffplay_bin);
    let rate_str: String = sample_rate_hz.max(8_000).to_string();
    Command::new(&ffplay_bin)
        .arg("-f")
        .arg(VOICE_FFMPEG_VAL_S16LE)
        .arg("-ar")
        .arg(&rate_str)
        .arg("-ac")
        .arg("1")
        .arg(VOICE_FFMPEG_ARG_NODISP)
        .arg(VOICE_FFMPEG_ARG_AUTOEXIT)
        .arg(VOICE_FFMPEG_ARG_LOGLEVEL)
        .arg(VOICE_FFMPEG_ARG_QUIET)
        .arg(VOICE_FFMPEG_ARG_FFLAGS)
        .arg(VOICE_FFMPEG_VAL_NOBUFFER)
        .arg(VOICE_FFMPEG_ARG_FLAGS)
        .arg(VOICE_FFMPEG_VAL_LOW_DELAY)
        .arg(VOICE_FFMPEG_ARG_PROBESIZE)
        .arg(VOICE_FFMPEG_VAL_PROBESIZE)
        .arg(VOICE_FFMPEG_ARG_ANALYZEDURATION)
        .arg(VOICE_FFMPEG_VAL_ZERO)
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|err: io::Error| format_runner_spawn_error(VOICE_CMD_FFPLAY, &err))
}

/// Synthesizes `text` into in-memory raw `s16le` PCM bytes with optional active-LLM fallback credentials and safe OS-native speech fallback.
///
/// # Arguments
///
/// - `&str` - Spoken text to synthesize.
/// - `&VoiceConfig` - Active voice configuration.
/// - `&Path` - Root local voice models directory.
/// - `Option<&str>` - Optional fallback OpenAI-compatible API base URL.
/// - `Option<&str>` - Optional fallback OpenAI-compatible API key.
///
/// # Returns
///
/// - `Result<(u32, Vec<u8>, u64), String>` - Sample rate, raw `s16le` PCM bytes, and elapsed synthesis ms.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn synthesize_to_pcm_in_dir_with_fallback(
    text: &str,
    config: &VoiceConfig,
    models_dir: &Path,
    fallback_base_url: Option<&str>,
    fallback_api_key: Option<&str>,
) -> Result<(u32, Vec<u8>, u64), String> {
    let active_id: &str = config.get_active_tts_model_id().as_str();
    if active_id != VOICE_MODEL_ID_API_TTS
        && active_id != VOICE_MODEL_ID_SYSTEM_NATIVE
        && let Ok(warm_pcm) = synthesize_warm_sherpa_pcm(text, config, models_dir)
    {
        return Ok((
            warm_pcm.get_sample_rate_hz(),
            warm_pcm.get_pcm_le_bytes().clone(),
            warm_pcm.get_synth_ms(),
        ));
    }
    let tmp_wav: PathBuf = make_voice_temp_path(VOICE_STEM_NEURAL_TTS, VOICE_WAV_EXT);
    let synth_res: VoiceSynthesisResult = synthesize_to_wav_in_dir_with_fallback(
        text,
        config,
        models_dir,
        &tmp_wav,
        fallback_base_url,
        fallback_api_key,
    )?;
    let wav_bytes: Vec<u8> = fs::read(&tmp_wav).map_err(|err: io::Error| {
        let _: Result<(), io::Error> = fs::remove_file(&tmp_wav);
        format!("read synthesized wav failed: {err}")
    })?;
    let _: Result<(), io::Error> = fs::remove_file(&tmp_wav);
    let (sample_rate_hz, pcm_bytes): (u32, Vec<u8>) =
        parse_wav_pcm_bytes(&wav_bytes).ok_or_else(|| ERR_VOICE_INVALID_WAV_HEADER.to_string())?;
    Ok((sample_rate_hz, pcm_bytes, synth_res.get_duration_ms()))
}

/// Reads one mono 16-bit little-endian PCM frame from a live `ffmpeg` stdout pipe while polling `stop_flag` between reads so capture cancels cleanly.
///
/// # Arguments
///
/// - `&mut BufReader<ChildStdout>` - Buffered stdout reader attached to a live PCM capture stream.
/// - `usize` - Number of 16-bit PCM samples to read.
/// - `&AtomicBool` - Cooperative cancellation flag checked before and between blocking reads.
///
/// # Returns
///
/// - `io::Result<Vec<i16>>` - Decoded signed 16-bit PCM samples (`empty` when cancelled or on EOF).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn read_pcm_frame_from_stdout_cancellable(
    reader: &mut BufReader<ChildStdout>,
    frame_samples: usize,
    stop_flag: &AtomicBool,
) -> io::Result<Vec<i16>> {
    if stop_flag.load(Ordering::Acquire) {
        return Ok(Vec::new());
    }
    let byte_len: usize = frame_samples.saturating_mul(2);
    if byte_len == 0 {
        return Ok(Vec::new());
    }
    let mut raw: Vec<u8> = vec![0u8; byte_len];
    let mut filled: usize = 0;
    while filled < byte_len {
        if stop_flag.load(Ordering::Acquire) {
            return Ok(Vec::new());
        }
        let n: usize = reader.read(&mut raw[filled..])?;
        if n == 0 {
            break;
        }
        filled += n;
    }
    let sample_count: usize = filled / 2;
    let mut out: Vec<i16> = Vec::with_capacity(sample_count);
    let (pairs, _): (&[[u8; 2]], &[u8]) = raw[..sample_count * 2].as_chunks::<2>();
    for pair in pairs.iter() {
        out.push(i16::from_le_bytes(*pair));
    }
    Ok(out)
}

/// Terminates and reaps an active microphone capture child process cleanly so blocked stdout readers unblock immediately.
///
/// # Arguments
///
/// - `&mut Child` - Running capture child process to terminate.
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn kill_voice_capture_child(child: &mut Child) {
    let _: Result<(), io::Error> = child.kill();
    let _: Result<ExitStatus, io::Error> = child.wait();
}

/// Plays a synthesized `.wav` (or `.mp3`) audio file non-blockingly using native OS WAV players first (`afplay` on macOS, `paplay`/`aplay` on Linux, PowerShell `SoundPlayer` on Windows) so TTS playback NEVER requires `ffmpeg` or `ffplay`.
///
/// # Arguments
///
/// - `&Path` - Local audio file path to play.
///
/// # Returns
///
/// - `Result<Child, String>` - Tracked playback child process handle.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn play_wav_file(audio_path: &Path) -> Result<Child, String> {
    spawn_audio_file_playback(audio_path)
}

/// Spawns cross-platform non-blocking audio playback of `audio_path`, prioritizing native zero-dependency WAV players (`afplay` on macOS, `paplay`/`aplay` on Linux, PowerShell `SoundPlayer` on Windows) with `ffplay` as optional fallback.
///
/// # Arguments
///
/// - `&Path` - Local audio file path to play.
///
/// # Returns
///
/// - `Result<Child, String>` - Tracked playback child process handle.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn spawn_audio_file_playback(audio_path: &Path) -> Result<Child, String> {
    let valid_file: bool = fs::metadata(audio_path)
        .map(|meta: Metadata| meta.is_file() && meta.len() > 0)
        .unwrap_or(false);
    if !valid_file {
        return Err(format!(
            "{ERR_VOICE_EMPTY_AUDIO_FILE}: {}",
            audio_path.display()
        ));
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(afplay_bin) = resolve_voice_runner_binary(&[VOICE_CMD_AFPLAY]) {
            return Command::new(&afplay_bin)
                .arg(audio_path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|err: io::Error| format_runner_spawn_error(VOICE_CMD_AFPLAY, &err));
        }
    }
    #[cfg(target_os = "linux")]
    {
        let is_wav: bool = audio_path
            .extension()
            .and_then(|e: &OsStr| e.to_str())
            .is_some_and(|ext: &str| ext.eq_ignore_ascii_case(VOICE_WAV_EXT));
        if is_wav
            && let Some(player_bin) =
                resolve_voice_runner_binary(&[VOICE_CMD_PAPLAY, VOICE_CMD_APLAY])
        {
            return Command::new(&player_bin)
                .arg(audio_path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|err: io::Error| format_runner_spawn_error(VOICE_CMD_PAPLAY, &err));
        }
    }
    #[cfg(target_os = "windows")]
    {
        let is_wav: bool = audio_path
            .extension()
            .and_then(|e: &OsStr| e.to_str())
            .is_some_and(|ext: &str| ext.eq_ignore_ascii_case(VOICE_WAV_EXT));
        if is_wav && let Some(ps_bin) = resolve_voice_runner_binary(&[VOICE_CMD_POWERSHELL]) {
            let escaped: String = audio_path.to_string_lossy().replace('\'', "''");
            let script: String = format!("(New-Object Media.SoundPlayer '{escaped}').PlaySync()");
            return Command::new(&ps_bin)
                .arg("-NoProfile")
                .arg("-Command")
                .arg(script)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|err: io::Error| format_runner_spawn_error(VOICE_CMD_POWERSHELL, &err));
        }
    }
    #[cfg(not(target_os = "android"))]
    if let Some(ffplay_bin) = resolve_voice_runner_binary(&[VOICE_CMD_FFPLAY]) {
        prepare_runner_binary_for_exec(&ffplay_bin);
        return Command::new(&ffplay_bin)
            .arg(VOICE_FFMPEG_ARG_NODISP)
            .arg(VOICE_FFMPEG_ARG_AUTOEXIT)
            .arg(VOICE_FFMPEG_ARG_LOGLEVEL)
            .arg(VOICE_FFMPEG_ARG_QUIET)
            .arg(audio_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|err: io::Error| format_runner_spawn_error(VOICE_CMD_FFPLAY, &err));
    }
    #[cfg(target_os = "linux")]
    {
        if let Some(player_bin) = resolve_voice_runner_binary(&[VOICE_CMD_PAPLAY, VOICE_CMD_APLAY])
        {
            return Command::new(&player_bin)
                .arg(audio_path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|err: io::Error| format_runner_spawn_error(VOICE_CMD_PAPLAY, &err));
        }
    }
    #[cfg(target_os = "android")]
    {
        return Err(format!(
            "{ERR_VOICE_ANDROID_AUDIO_PLAYBACK} ({})",
            audio_path.display()
        ));
    }
    #[cfg(target_os = "ios")]
    {
        return Err(format!(
            "{ERR_VOICE_IOS_AUDIO_PLAYBACK} ({})",
            audio_path.display()
        ));
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    Err(ERR_VOICE_NO_PLAYER.to_string())
}

/// Registers pluggable native audio playback and speech synthesis bridge hooks for mobile hosts (Android JNI `AudioTrack`/`TextToSpeech`, iOS `AVAudioPlayer`/`AVSpeechSynthesizer`).
///
/// # Arguments
///
/// - `Option<NativeAudioPlaybackHook>` - Optional callback playing a local audio file natively.
/// - `Option<NativeTtsSpeakHook>` - Optional callback speaking UTF-8 text natively.
/// - `Option<NativeTtsStopHook>` - Optional callback stopping native playback or speech immediately.
pub(crate) fn register_native_voice_bridge_hooks(
    playback_hook: Option<NativeAudioPlaybackHook>,
    speak_hook: Option<NativeTtsSpeakHook>,
    stop_hook: Option<NativeTtsStopHook>,
) {
    let lock: &RwLock<NativeVoiceBridgeHooks> =
        NATIVE_VOICE_BRIDGE_HOOKS.get_or_init(|| RwLock::new(NativeVoiceBridgeHooks::default()));
    if let Some(mut guard) = try_safe_rwlock_write(lock) {
        guard.playback_hook = playback_hook;
        guard.speak_hook = speak_hook;
        guard.stop_hook = stop_hook;
    }
}

/// Invokes a registered native mobile/host audio playback hook if installed.
///
/// # Arguments
///
/// - `&Path` - Local synthesized audio file path to play.
///
/// # Returns
///
/// - `Option<Result<(), String>>` - `Some(res)` when a bridge hook handled playback, `None` when unregistered.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn invoke_native_playback_hook(audio_path: &Path) -> Option<Result<(), String>> {
    let hook: NativeAudioPlaybackHook = NATIVE_VOICE_BRIDGE_HOOKS
        .get()
        .and_then(|lock: &RwLock<NativeVoiceBridgeHooks>| lock.try_read().ok())
        .and_then(|guard: RwLockReadGuard<'_, NativeVoiceBridgeHooks>| {
            guard.playback_hook.clone()
        })?;
    Some(hook(audio_path))
}

/// Invokes a registered native mobile/host direct speech synthesis hook if installed.
///
/// # Arguments
///
/// - `&str` - Spoken UTF-8 text.
/// - `&str` - Preferred speaker/voice identifier.
/// - `f32` - Clamped speech playback rate multiplier.
///
/// # Returns
///
/// - `Option<Result<(), String>>` - `Some(res)` when a bridge hook handled speech, `None` when unregistered.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn invoke_native_tts_speak_hook(
    text: &str,
    voice_name: &str,
    rate: f32,
) -> Option<Result<(), String>> {
    let hook: NativeTtsSpeakHook = NATIVE_VOICE_BRIDGE_HOOKS
        .get()
        .and_then(|lock: &RwLock<NativeVoiceBridgeHooks>| lock.try_read().ok())
        .and_then(|guard: RwLockReadGuard<'_, NativeVoiceBridgeHooks>| guard.speak_hook.clone())?;
    Some(hook(text, voice_name, rate))
}

/// Registers extended pluggable native mobile/host hooks for live speaking-state polling and on-device speech recognition (`SFSpeechRecognizer` / `SpeechRecognizer`).
///
/// # Arguments
///
/// - `Option<NativeTtsIsSpeakingHook>` - Optional callback returning `true` while native TTS or audio playback is actively playing.
/// - `Option<NativeSttTranscribeHook>` - Optional callback transcribing a local WAV/audio file with `(audio_path, language_hint)`.
pub(crate) fn register_native_voice_extended_hooks(
    is_speaking_hook: Option<NativeTtsIsSpeakingHook>,
    stt_transcribe_hook: Option<NativeSttTranscribeHook>,
) {
    let lock: &RwLock<NativeVoiceBridgeHooks> =
        NATIVE_VOICE_BRIDGE_HOOKS.get_or_init(|| RwLock::new(NativeVoiceBridgeHooks::default()));
    if let Some(mut guard) = try_safe_rwlock_write(lock) {
        guard.is_speaking_hook = is_speaking_hook;
        guard.stt_transcribe_hook = stt_transcribe_hook;
    }
}

/// Invokes a registered native mobile/host stop hook if installed.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn invoke_native_tts_stop_hook() {
    let hook_opt: Option<NativeTtsStopHook> = NATIVE_VOICE_BRIDGE_HOOKS
        .get()
        .and_then(|lock: &RwLock<NativeVoiceBridgeHooks>| lock.try_read().ok())
        .and_then(|guard: RwLockReadGuard<'_, NativeVoiceBridgeHooks>| guard.stop_hook.clone());
    if let Some(hook) = hook_opt {
        hook();
    }
}

/// Queries the registered native mobile/host speaking-state hook if installed.
///
/// # Returns
///
/// - `bool` - `true` when a registered native bridge reports active TTS or audio playback.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn invoke_native_tts_is_speaking_hook() -> bool {
    let hook_opt: Option<NativeTtsIsSpeakingHook> = NATIVE_VOICE_BRIDGE_HOOKS
        .get()
        .and_then(|lock: &RwLock<NativeVoiceBridgeHooks>| lock.try_read().ok())
        .and_then(|guard: RwLockReadGuard<'_, NativeVoiceBridgeHooks>| {
            guard.is_speaking_hook.clone()
        });
    hook_opt.is_some_and(|hook: NativeTtsIsSpeakingHook| hook())
}

/// Invokes a registered native mobile/host STT transcription hook if installed.
///
/// # Arguments
///
/// - `&Path` - Local audio file path to transcribe.
/// - `&str` - Preferred language hint (e.g. `"zh"`, `"en"`, `"auto"`).
///
/// # Returns
///
/// - `Option<Result<String, String>>` - `Some(res)` when a bridge hook handled transcription, `None` when unregistered.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn invoke_native_stt_transcribe_hook(
    audio_path: &Path,
    language: &str,
) -> Option<Result<String, String>> {
    let hook: NativeSttTranscribeHook = NATIVE_VOICE_BRIDGE_HOOKS
        .get()
        .and_then(|lock: &RwLock<NativeVoiceBridgeHooks>| lock.try_read().ok())
        .and_then(|guard: RwLockReadGuard<'_, NativeVoiceBridgeHooks>| {
            guard.stt_transcribe_hook.clone()
        })?;
    Some(hook(audio_path, language))
}

/// Returns `true` when a native mobile/host STT bridge hook is registered.
///
/// # Returns
///
/// - `bool` - `true` when a host-provided STT callback is installed.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn has_native_stt_transcribe_hook() -> bool {
    NATIVE_VOICE_BRIDGE_HOOKS
        .get()
        .and_then(|lock: &RwLock<NativeVoiceBridgeHooks>| lock.try_read().ok())
        .is_some_and(|guard: RwLockReadGuard<'_, NativeVoiceBridgeHooks>| {
            guard.stt_transcribe_hook.is_some()
        })
}

/// Computes a real-time normalized [`VoiceAudioMeterSample`] (`rms` + 8 log-spaced Goertzel voice formant bands) from 16 kHz mono signed 16-bit PCM samples.
///
/// # Arguments
///
/// - `&[i16]` - Mono 16-bit PCM sample slice.
/// - `VoiceAudioMeterSource` - Audio source tag (`Silent`, `Mic`, or `Tts`).
///
/// # Returns
///
/// - `VoiceAudioMeterSample` - Clamped real-time RMS and 8-band spectrum sample.
#[must_use]
pub(crate) fn compute_pcm_meter_sample(
    pcm_i16: &[i16],
    source: VoiceAudioMeterSource,
) -> VoiceAudioMeterSample {
    compute_pcm_meter_sample_at_rate(pcm_i16, VOICE_VAD_DEFAULT_SAMPLE_RATE, source)
}

/// Computes a real-time normalized [`VoiceAudioMeterSample`] (`rms` + 8 log-spaced Goertzel voice formant bands) from mono signed 16-bit PCM samples at `sample_rate_hz`.
///
/// # Arguments
///
/// - `&[i16]` - Mono 16-bit PCM sample slice.
/// - `u32` - Sample rate in Hz (e.g. `16_000` or `22_050`).
/// - `VoiceAudioMeterSource` - Audio source tag (`Silent`, `Mic`, or `Tts`).
///
/// # Returns
///
/// - `VoiceAudioMeterSample` - Clamped real-time RMS and 8-band spectrum sample.
#[must_use]
pub(crate) fn compute_pcm_meter_sample_at_rate(
    pcm_i16: &[i16],
    sample_rate_hz: u32,
    source: VoiceAudioMeterSource,
) -> VoiceAudioMeterSample {
    if pcm_i16.is_empty() || source == VoiceAudioMeterSource::Silent {
        return VoiceAudioMeterSample::default();
    }
    let inv_max: f32 = 1.0 / 32_768.0;
    let sr_f: f32 = sample_rate_hz.max(8_000) as f32;
    let sample_count: usize = pcm_i16.len().min(1_024);
    let step: usize = (pcm_i16.len() / sample_count).max(1);
    let mut sq_sum: f64 = 0.0;
    let mut used: usize = 0;
    for &sample in pcm_i16.iter().step_by(step) {
        let norm: f64 = f64::from(sample) * f64::from(inv_max);
        sq_sum += norm * norm;
        used += 1;
    }
    let rms_raw: f32 = (sq_sum / (used.max(1) as f64)).sqrt() as f32;
    let rms: f32 = safe_clamp_f32(rms_raw * 1.85, 0.0, 1.0);
    let eff_sr: f32 = (sr_f / (step as f32)).max(4_000.0);
    let nyquist: f32 = eff_sr * 0.48;
    let mut bands: [f32; VOICE_AUDIO_METER_BANDS] = [0.0; VOICE_AUDIO_METER_BANDS];
    let n_f: f32 = used.max(1) as f32;
    for (band_idx, &center_hz) in VOICE_METER_BAND_CENTERS_HZ.iter().enumerate() {
        let freq: f32 = center_hz.min(nyquist);
        let omega: f32 = 2.0 * PI * freq / eff_sr;
        let coeff: f32 = 2.0 * omega.cos();
        let mut s_prev: f32 = 0.0;
        let mut s_prev2: f32 = 0.0;
        for &sample in pcm_i16.iter().step_by(step) {
            let x: f32 = f32::from(sample) * inv_max;
            let s_cur: f32 = x + coeff * s_prev - s_prev2;
            s_prev2 = s_prev;
            s_prev = s_cur;
        }
        let power: f32 = (s_prev2 * s_prev2 + s_prev * s_prev - coeff * s_prev * s_prev2).max(0.0);
        let mag: f32 = (power.sqrt() / (n_f * 0.35)).max(0.0);
        let shaped: f32 = (mag * 1.65).sqrt();
        bands[band_idx] = safe_clamp_f32(shaped, 0.0, 1.0);
    }
    VoiceAudioMeterSample::new(rms, bands, source)
}

/// Classifies a human-readable OS audio output device name into a canonical [`AudioOutputRoute`].
///
/// # Arguments
///
/// - `&str` - OS audio output device or transport description string.
///
/// # Returns
///
/// - `AudioOutputRoute` - Classified output route (`Bluetooth`, `Headphones`, `Earpiece`, or `Speaker`).
#[must_use]
pub(crate) fn classify_audio_output_device_name(device_name: &str) -> AudioOutputRoute {
    let lower: String = device_name.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return AudioOutputRoute::Speaker;
    }
    if AUDIO_ROUTE_BLUETOOTH_KEYWORDS
        .iter()
        .any(|kw: &&str| lower.contains(*kw))
    {
        return AudioOutputRoute::Bluetooth;
    }
    if AUDIO_ROUTE_HEADPHONES_KEYWORDS
        .iter()
        .any(|kw: &&str| lower.contains(*kw))
    {
        return AudioOutputRoute::Headphones;
    }
    if AUDIO_ROUTE_EARPIECE_KEYWORDS
        .iter()
        .any(|kw: &&str| lower.contains(*kw))
    {
        return AudioOutputRoute::Earpiece;
    }
    AudioOutputRoute::Speaker
}

/// Registers optional platform-specific audio output route query and setter hooks (for example Android `AudioManager` or iOS `AVAudioSession` FFI bridges).
///
/// # Arguments
///
/// - `Option<AudioRouteQueryHook>` - Optional callback returning the live hardware [`AudioOutputRoute`].
/// - `Option<AudioRouteSetHook>` - Optional callback switching the OS output route and returning the resulting route.
pub(crate) fn register_platform_audio_output_route_hooks(
    query_hook: Option<AudioRouteQueryHook>,
    set_hook: Option<AudioRouteSetHook>,
) {
    let lock: &RwLock<AudioOutputRouteHooks> =
        AUDIO_ROUTE_HOOKS.get_or_init(|| RwLock::new(AudioOutputRouteHooks::default()));
    if let Some(mut guard) = try_safe_rwlock_write(lock) {
        guard.query_hook = query_hook;
        guard.set_hook = set_hook;
    }
}

/// Parses macOS `system_profiler SPAudioDataType` text to classify the default output audio route.
///
/// # Arguments
///
/// - `&str` - Standard output from `system_profiler SPAudioDataType`.
///
/// # Returns
///
/// - `Option<AudioOutputRoute>` - Detected default output device route when found.
#[cfg(target_os = "macos")]
#[must_use]
fn parse_macos_spaudio_default_output(raw: &str) -> Option<AudioOutputRoute> {
    let mut current_device: String = String::new();
    let mut current_is_default: bool = false;
    let mut current_is_bt: bool = false;
    for line in raw.lines() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower: String = trimmed.to_ascii_lowercase();
        if trimmed.ends_with(':') && !trimmed.contains(": ") && line.starts_with("        ") {
            if current_is_default {
                if current_is_bt {
                    return Some(AudioOutputRoute::Bluetooth);
                }
                return Some(classify_audio_output_device_name(&current_device));
            }
            current_device = trimmed.trim_end_matches(':').to_string();
            current_is_default = false;
            current_is_bt = false;
            continue;
        }
        if lower.contains(VOICE_MACOS_DEFAULT_OUTPUT_MARKER) {
            current_is_default = true;
        }
        if lower.contains(VOICE_MACOS_TRANSPORT_BLUETOOTH) {
            current_is_bt = true;
        }
    }
    if current_is_default {
        if current_is_bt {
            return Some(AudioOutputRoute::Bluetooth);
        }
        return Some(classify_audio_output_device_name(&current_device));
    }
    None
}

/// Probes the desktop operating system for the active default audio output route without blocking the caller.
#[cfg(not(target_arch = "wasm32"))]
fn trigger_nonblocking_desktop_route_probe() {
    let now_ms: u64 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d: Duration| d.as_millis() as u64)
        .unwrap_or(0);
    let last_ms: u64 = AUDIO_ROUTE_LAST_PROBE_MS.load(Ordering::Acquire);
    if now_ms.saturating_sub(last_ms) < AUDIO_ROUTE_PROBE_CACHE_TTL_MS {
        return;
    }
    if AUDIO_ROUTE_PROBE_IN_FLIGHT
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }
    AUDIO_ROUTE_LAST_PROBE_MS.store(now_ms, Ordering::Release);
    let _: JoinHandle<()> = spawn(move || {
        let _: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(|| {
            #[cfg(target_os = "macos")]
            {
                if let Ok(output) = Command::new(VOICE_CMD_SYSTEM_PROFILER)
                    .arg(VOICE_ARG_SPAUDIO_DATA_TYPE)
                    .stdin(Stdio::null())
                    .stderr(Stdio::null())
                    .output()
                    && output.status.success()
                {
                    let text: Cow<'_, str> = String::from_utf8_lossy(&output.stdout);
                    if let Some(route) = parse_macos_spaudio_default_output(&text) {
                        AUDIO_ROUTE_CACHED.store(route.to_u8(), Ordering::Release);
                    }
                }
            }
            #[cfg(target_os = "linux")]
            {
                if let Ok(output) = Command::new(VOICE_CMD_PACTL)
                    .arg(VOICE_ARG_GET_DEFAULT_SINK)
                    .stdin(Stdio::null())
                    .stderr(Stdio::null())
                    .output()
                    && output.status.success()
                {
                    let text: Cow<'_, str> = String::from_utf8_lossy(&output.stdout);
                    let route: AudioOutputRoute = classify_audio_output_device_name(&text);
                    AUDIO_ROUTE_CACHED.store(route.to_u8(), Ordering::Release);
                }
            }
        }));
        AUDIO_ROUTE_PROBE_IN_FLIGHT.store(false, Ordering::Release);
    });
}

/// Detects the currently active hardware [`AudioOutputRoute`] without ever blocking UI frames.
///
/// # Returns
///
/// - `AudioOutputRoute` - Active route reported by the platform hook or cached non-blocking OS audio probe.
#[must_use]
pub(crate) fn detect_active_audio_output_route() -> AudioOutputRoute {
    let hook_opt: Option<AudioRouteQueryHook> = AUDIO_ROUTE_HOOKS
        .get()
        .and_then(|lock: &RwLock<AudioOutputRouteHooks>| lock.try_read().ok())
        .and_then(|guard: RwLockReadGuard<'_, AudioOutputRouteHooks>| guard.query_hook.clone());
    if let Some(query_hook) = hook_opt
        && let Some(route) = query_hook()
    {
        AUDIO_ROUTE_CACHED.store(route.to_u8(), Ordering::Release);
        return route;
    }
    #[cfg(not(target_arch = "wasm32"))]
    trigger_nonblocking_desktop_route_probe();
    AudioOutputRoute::from_u8(AUDIO_ROUTE_CACHED.load(Ordering::Acquire))
}

/// Requests switching the active audio output route via any registered platform hook and updates the cached runtime route.
///
/// # Arguments
///
/// - `AudioOutputRoute` - Desired audio output route.
///
/// # Returns
///
/// - `AudioOutputRoute` - Resulting active audio output route confirmed by the host platform or runtime cache.
#[must_use]
pub(crate) fn set_audio_output_route(route: AudioOutputRoute) -> AudioOutputRoute {
    let hook_opt: Option<AudioRouteSetHook> = AUDIO_ROUTE_HOOKS
        .get()
        .and_then(|lock: &RwLock<AudioOutputRouteHooks>| lock.try_read().ok())
        .and_then(|guard: RwLockReadGuard<'_, AudioOutputRouteHooks>| guard.set_hook.clone());
    let applied: AudioOutputRoute = hook_opt
        .and_then(|set_hook: AudioRouteSetHook| set_hook(route))
        .unwrap_or(route);
    AUDIO_ROUTE_CACHED.store(applied.to_u8(), Ordering::Release);
    applied
}

/// Cycles from `current` to the next logical hardware [`AudioOutputRoute`], honoring any connected Bluetooth or wired headset before falling back to `Speaker <-> Earpiece`.
///
/// # Arguments
///
/// - `AudioOutputRoute` - Currently selected audio output route.
///
/// # Returns
///
/// - `AudioOutputRoute` - Newly applied active audio output route.
#[must_use]
pub(crate) fn cycle_audio_output_route(current: AudioOutputRoute) -> AudioOutputRoute {
    let detected: AudioOutputRoute = detect_active_audio_output_route();
    let target: AudioOutputRoute = match current {
        AudioOutputRoute::Speaker => {
            if detected.is_external_headset() {
                detected
            } else {
                AudioOutputRoute::Earpiece
            }
        }
        AudioOutputRoute::Earpiece | AudioOutputRoute::Headphones | AudioOutputRoute::Bluetooth => {
            AudioOutputRoute::Speaker
        }
    };
    set_audio_output_route(target)
}
