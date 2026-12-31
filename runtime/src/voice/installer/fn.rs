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
    let mut cohere_nano: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO.to_string(),
        VOICE_NAME_COHERE_NANO_Q4.to_string(),
        VoiceModelKind::Stt,
        VoiceBackendKind::Stt(SttBackendKind::LocalCohereTranscribe),
        vec![
            VOICE_LANG_AUTO.to_string(),
            VOICE_LANG_ZH_CN.to_string(),
            VOICE_LANG_EN_US.to_string(),
            VOICE_LANG_JA_JP.to_string(),
            VOICE_LANG_KO_KR.to_string(),
            VOICE_LANG_FR_FR.to_string(),
            VOICE_LANG_DE_DE.to_string(),
            VOICE_LANG_ES_ES.to_string(),
        ],
        VOICE_SIZE_COHERE_NANO_Q4.to_string(),
        VOICE_DESC_COHERE_NANO_Q4.to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = cohere_nano
        .set_download_url(VOICE_URL_COHERE_NANO_Q4.to_string())
        .set_filename(VOICE_FILE_COHERE_NANO_Q4.to_string());
    let mut cohere_nano_q8: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO_Q8.to_string(),
        VOICE_NAME_COHERE_NANO_Q8.to_string(),
        VoiceModelKind::Stt,
        VoiceBackendKind::Stt(SttBackendKind::LocalCohereTranscribe),
        vec![
            VOICE_LANG_AUTO.to_string(),
            VOICE_LANG_ZH_CN.to_string(),
            VOICE_LANG_EN_US.to_string(),
            VOICE_LANG_JA_JP.to_string(),
            VOICE_LANG_KO_KR.to_string(),
            VOICE_LANG_FR_FR.to_string(),
            VOICE_LANG_DE_DE.to_string(),
            VOICE_LANG_ES_ES.to_string(),
        ],
        VOICE_SIZE_COHERE_NANO_Q8.to_string(),
        VOICE_DESC_COHERE_NANO_Q8.to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = cohere_nano_q8
        .set_download_url(VOICE_URL_COHERE_NANO_Q8.to_string())
        .set_filename(VOICE_FILE_COHERE_NANO_Q8.to_string());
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
        cohere_nano,
        cohere_nano_q8,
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
pub(crate) fn resolve_voice_home_dir() -> Option<PathBuf> {
    resolve_persistent_home_dir()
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
    let mut fallback_gguf: Option<PathBuf> = None;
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
        if ext.eq_ignore_ascii_case(VOICE_ASSET_EXT_GGUF)
            && filename.ends_with(VOICE_ASSET_EXT_GGUF)
            && fallback_gguf.is_none()
        {
            fallback_gguf = Some(path);
        } else if ext.eq_ignore_ascii_case(VOICE_ASSET_EXT_ONNX)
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
    if let Some(found) = fallback_gguf.or(fallback_onnx).or(fallback_bin) {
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

/// Returns bundled application resource directories where installer-packaged voice models may reside across Desktop and Mobile bundles.
///
/// # Returns
///
/// - `Vec<PathBuf>` - Candidate bundled `models/voice` directories adjacent to the running executable.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn bundled_voice_model_search_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        dirs.push(
            exe_dir
                .join(VOICE_MODELS_PARENT_DIR)
                .join(VOICE_MODELS_SUBDIR_NAME),
        );
        if let Some(parent) = exe_dir.parent() {
            dirs.push(
                parent
                    .join(VOICE_BUNDLE_DIR_RESOURCES)
                    .join(VOICE_MODELS_PARENT_DIR)
                    .join(VOICE_MODELS_SUBDIR_NAME),
            );
            dirs.push(
                parent
                    .join(VOICE_BUNDLE_DIR_SHARE)
                    .join(VOICE_BUNDLE_APP_NAME)
                    .join(VOICE_MODELS_PARENT_DIR)
                    .join(VOICE_MODELS_SUBDIR_NAME),
            );
        }
    }
    dirs
}

/// Resolves the on-disk weight file path for `spec` inside `models_dir`, checking `<models_dir>/<id>/<filename>`, flat `<models_dir>/<filename>`, extracted archive subdirectories, `EUV_AGENT_STT_MODEL_PATH`, and bundled app resource directories.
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
    #[cfg(not(target_arch = "wasm32"))]
    {
        if spec.get_backend() == VoiceBackendKind::Stt(SttBackendKind::LocalCohereTranscribe)
            && let Ok(override_raw) = env::var(VOICE_ENV_COHERE_MODEL_PATH)
        {
            let override_path: PathBuf = PathBuf::from(override_raw.trim());
            if override_path.is_file() {
                return override_path;
            }
        }
        for bundled_root in bundled_voice_model_search_dirs() {
            let bundled_nested: PathBuf = bundled_root.join(spec.get_id().as_str()).join(filename);
            if bundled_nested.is_file() {
                return bundled_nested;
            }
            let bundled_flat: PathBuf = bundled_root.join(filename);
            if bundled_flat.is_file() {
                return bundled_flat;
            }
        }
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
    #[cfg(target_arch = "wasm32")]
    if let Some(wasm_model_id) = LocalSttModel::cached_model_id()
        && !installed.iter().any(|id: &String| id == &wasm_model_id)
    {
        installed.push(wasm_model_id);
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

/// Opens a direct HTTP/1.1 streaming `GET` request with `Range: bytes=0-<probe_end>`, following redirects up to `VOICE_STREAM_MAX_REDIRECTS` hops without buffering the response body.
///
/// # Arguments
///
/// - `&str` - Source HTTP or HTTPS URL.
/// - `u64` - Inclusive end byte offset for the initial `Range` probe.
/// - `&'a AtomicBool` - Cooperative cancellation flag attached to the underlying read adapter.
///
/// # Returns
///
/// - `Result<VoiceHttpStreamHead<'a>, String>` - Parsed `2xx` status, lowercase headers, and buffered body reader.
#[cfg(not(target_arch = "wasm32"))]
fn open_voice_range_stream<'a>(
    url: &str,
    probe_end: u64,
    cancel_flag: &'a AtomicBool,
) -> Result<VoiceHttpStreamHead<'a>, String> {
    let mut current_url: String = url.trim().to_string();
    let connect_timeout: Duration = Duration::from_secs(VOICE_CONNECT_TIMEOUT_SECS);
    let idle_timeout: Duration = Duration::from_secs(VOICE_DOWNLOAD_TIMEOUT_SECS);
    for _ in 0..=VOICE_STREAM_MAX_REDIRECTS {
        let parsed: ParsedStreamUrl = parse_stream_http_url(&current_url)?;
        let mut stream: LiveHttpStream = connect_live_http_stream(&parsed, connect_timeout)?;
        let req_head: String = format!(
            "GET {} HTTP/1.1\r\nHost: {}\r\n{VOICE_HEADER_USER_AGENT}: {VOICE_USER_AGENT}\r\nAccept: */*\r\nAccept-Encoding: identity\r\n{VOICE_HEADER_RANGE}: bytes=0-{probe_end}\r\nConnection: close\r\n\r\n",
            parsed.path_and_query, parsed.host_header
        );
        write_all_with_cancel(
            &mut stream,
            req_head.as_bytes(),
            cancel_flag,
            connect_timeout,
        )
        .map_err(|err: io::Error| {
            if cancel_flag.load(Ordering::Acquire) {
                HTTP_ERR_CANCELLED.to_string()
            } else {
                format!("write HTTP range request failed: {err}")
            }
        })?;
        flush_with_cancel(&mut stream, cancel_flag, connect_timeout).map_err(
            |err: io::Error| {
                if cancel_flag.load(Ordering::Acquire) {
                    HTTP_ERR_CANCELLED.to_string()
                } else {
                    format!("flush HTTP range request failed: {err}")
                }
            },
        )?;
        let cancel_reader: CancelAwareStreamReader<'a, LiveHttpStream> = CancelAwareStreamReader {
            inner: stream,
            cancel_flag,
            idle_timeout,
        };
        let mut reader: VoiceHttpStreamReader<'a> = BufReader::new(cancel_reader);
        let (status, headers): (u16, HashMap<String, String>) =
            read_http_response_head(&mut reader)?;
        let is_redirect: bool =
            status == 301 || status == 302 || status == 303 || status == 307 || status == 308;
        if is_redirect {
            let Some(location) = headers.get(HTTP_HEADER_LOCATION) else {
                return Err(HTTP_ERR_MISSING_REDIRECT_LOCATION.to_string());
            };
            current_url = resolve_stream_redirect_url(&parsed, location);
            continue;
        }
        if !(200..300).contains(&status) {
            let mut err_buf: [u8; VOICE_STREAM_ERR_SNIPPET_BYTES] =
                [0u8; VOICE_STREAM_ERR_SNIPPET_BYTES];
            let read_n: usize = reader.read(&mut err_buf).unwrap_or(0);
            let err_text: String = String::from_utf8_lossy(&err_buf[..read_n]).into_owned();
            return Err(format_http_status_error(&current_url, status, &err_text));
        }
        return Ok((status, headers, reader));
    }
    Err(HTTP_ERR_TOO_MANY_REDIRECTS.to_string())
}

/// Reads at most `max_bytes` from a bounded HTTP `206` range probe stream into memory, verifying `expected_len` when present.
///
/// # Arguments
///
/// - `&mut R` - Stream reader positioned at the response body.
/// - `Option<u64>` - Optional exact `Content-Length` reported by the server.
/// - `u64` - Hard upper bound in bytes on buffered probe payload.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Buffered probe payload bytes or transport/length error.
#[cfg(not(target_arch = "wasm32"))]
fn read_bounded_stream_bytes<R>(
    reader: &mut R,
    expected_len: Option<u64>,
    max_bytes: u64,
) -> Result<Vec<u8>, String>
where
    R: Read,
{
    let cap_u64: u64 = match expected_len {
        Some(len) => len.min(max_bytes),
        None => max_bytes,
    };
    let initial_cap: usize = usize::try_from(cap_u64)
        .unwrap_or(VOICE_STREAM_CHUNK_BYTES)
        .min(VOICE_STREAM_CHUNK_BYTES);
    let mut out: Vec<u8> = Vec::with_capacity(initial_cap);
    let mut chunk: [u8; VOICE_STREAM_CHUNK_BYTES] = [0u8; VOICE_STREAM_CHUNK_BYTES];
    loop {
        let remaining: u64 = cap_u64.saturating_sub(out.len() as u64);
        if remaining == 0 {
            break;
        }
        let max_read: usize = usize::try_from(remaining)
            .unwrap_or(VOICE_STREAM_CHUNK_BYTES)
            .min(VOICE_STREAM_CHUNK_BYTES);
        let n: usize = reader
            .read(&mut chunk[..max_read])
            .map_err(|err: io::Error| format!("read streaming range probe failed: {err}"))?;
        if n == 0 {
            break;
        }
        out.extend_from_slice(&chunk[..n]);
    }
    if let Some(expected) = expected_len
        && (out.len() as u64) != expected
    {
        return Err(format!(
            "{HTTP_ERR_CONTENT_LENGTH_MISMATCH}: expected {expected} bytes, got {}",
            out.len()
        ));
    }
    Ok(out)
}

/// Copies a full HTTP response body from `reader` into `file` in bounded `16 KiB` chunks, validating magic bytes from the leading chunk, invoking `on_progress`, and checking `expected_len`.
///
/// # Arguments
///
/// - `&mut File` - Open destination `.part` file receiving streamed bytes.
/// - `&mut R` - Raw or chunk-decoded HTTP body reader.
/// - `Option<u64>` - Optional exact `Content-Length` limit (`None` reads until EOF).
/// - `BinaryAssetKind` - Expected binary format for leading magic-byte validation.
/// - `&mut F` - Progress callback invoked with `(downloaded_bytes, total_bytes_opt, status_label)`.
///
/// # Returns
///
/// - `Result<u64, String>` - Total bytes written and flushed on success, or validation/I/O error.
#[cfg(not(target_arch = "wasm32"))]
fn copy_voice_stream_to_file<R, F>(
    file: &mut File,
    reader: &mut R,
    expected_len: Option<u64>,
    asset_kind: BinaryAssetKind,
    on_progress: &mut F,
) -> Result<u64, String>
where
    R: Read,
    F: FnMut(u64, Option<u64>, &str),
{
    let mut chunk: [u8; VOICE_STREAM_CHUNK_BYTES] = [0u8; VOICE_STREAM_CHUNK_BYTES];
    let mut head_buf: Vec<u8> = Vec::with_capacity(VOICE_MAGIC_PROBE_BYTES);
    let mut head_validated: bool = false;
    let mut written: u64 = 0;
    loop {
        let max_read: usize = match expected_len {
            Some(limit) => usize::try_from(limit.saturating_sub(written))
                .unwrap_or(VOICE_STREAM_CHUNK_BYTES)
                .min(VOICE_STREAM_CHUNK_BYTES),
            None => VOICE_STREAM_CHUNK_BYTES,
        };
        if max_read == 0 {
            break;
        }
        let n: usize = reader
            .read(&mut chunk[..max_read])
            .map_err(|err: io::Error| format!("read streaming download failed: {err}"))?;
        if n == 0 {
            break;
        }
        let slice_bytes: &[u8] = &chunk[..n];
        if !head_validated {
            let need: usize = VOICE_MAGIC_PROBE_BYTES.saturating_sub(head_buf.len());
            let take_n: usize = need.min(n);
            head_buf.extend_from_slice(&slice_bytes[..take_n]);
            if head_buf.len() >= VOICE_MAGIC_PROBE_BYTES {
                validate_binary_download_payload(&head_buf, None, asset_kind)?;
                head_validated = true;
            }
        }
        file.write_all(slice_bytes)
            .map_err(|err: io::Error| format!("write download chunk failed: {err}"))?;
        written = written.saturating_add(n as u64);
        on_progress(written, expected_len, "");
    }
    if !head_validated {
        validate_binary_download_payload(&head_buf, None, asset_kind)?;
    }
    if let Some(limit) = expected_len
        && written != limit
    {
        return Err(format!(
            "{HTTP_ERR_CONTENT_LENGTH_MISMATCH}: expected {limit} bytes, got {written}"
        ));
    }
    file.flush()
        .map_err(|err: io::Error| format!("flush temp download file failed: {err}"))?;
    Ok(written)
}

/// Streams a direct HTTP response body (raw or `Transfer-Encoding: chunked`) into `part_path`, removing `part_path` on any read, write, or validation failure.
///
/// # Arguments
///
/// - `VoiceHttpStreamReader<'_>` - Buffered HTTP stream positioned immediately after response headers.
/// - `bool` - Whether the response uses `Transfer-Encoding: chunked`.
/// - `Option<u64>` - Optional exact `Content-Length` when not chunked.
/// - `BinaryAssetKind` - Expected binary format for magic-byte validation.
/// - `&Path` - Temporary `.part` file path on disk.
/// - `&mut F` - Progress callback invoked with `(downloaded_bytes, total_bytes_opt, status_label)`.
///
/// # Returns
///
/// - `Result<u64, String>` - Total bytes persisted to `part_path` on success, or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
fn stream_voice_response_body_to_part<F>(
    mut reader: VoiceHttpStreamReader<'_>,
    is_chunked: bool,
    expected_len: Option<u64>,
    asset_kind: BinaryAssetKind,
    part_path: &Path,
    on_progress: &mut F,
) -> Result<u64, String>
where
    F: FnMut(u64, Option<u64>, &str),
{
    let mut file: File = File::create(part_path)
        .map_err(|err: io::Error| format!("create temp download file failed: {err}"))?;
    let copy_res: Result<u64, String> = if is_chunked {
        let mut chunked: HttpChunkedReader<VoiceHttpStreamReader<'_>> =
            HttpChunkedReader::new(reader);
        copy_voice_stream_to_file(&mut file, &mut chunked, None, asset_kind, on_progress)
    } else {
        copy_voice_stream_to_file(
            &mut file,
            &mut reader,
            expected_len,
            asset_kind,
            on_progress,
        )
    };
    drop(file);
    match copy_res {
        Ok(written) => Ok(written),
        Err(err) => {
            let _: Result<(), io::Error> = fs::remove_file(part_path);
            Err(err)
        }
    }
}

/// Validates a fully downloaded `.part` file's size and leading magic bytes, removes any stale resume manifest, commits it to `dest_path`, and reports final progress.
///
/// # Arguments
///
/// - `&str` - Source HTTP or HTTPS URL used in empty-file diagnostics.
/// - `&Path` - Completed temporary `.part` file path.
/// - `&Path` - Optional sibling `.part.json` resume manifest path to clear.
/// - `&Path` - Final destination file path on disk.
/// - `BinaryAssetKind` - Expected binary format for magic-byte validation.
/// - `&mut F` - Progress callback invoked with `(downloaded_bytes, total_bytes_opt, status_label)`.
///
/// # Returns
///
/// - `Result<u64, String>` - Final committed file size in bytes on success, or validation/I/O error.
#[cfg(not(target_arch = "wasm32"))]
fn finalize_downloaded_part_file<F>(
    url: &str,
    part_path: &Path,
    manifest_path: &Path,
    dest_path: &Path,
    asset_kind: BinaryAssetKind,
    on_progress: &mut F,
) -> Result<u64, String>
where
    F: FnMut(u64, Option<u64>, &str),
{
    let size: u64 = fs::metadata(part_path)
        .map(|m: Metadata| m.len())
        .unwrap_or(0);
    if size == 0 {
        let _: Result<(), io::Error> = fs::remove_file(part_path);
        let _: Result<(), io::Error> = fs::remove_file(manifest_path);
        return Err(format!("downloaded empty file from {url}"));
    }
    let mut head_buf: [u8; VOICE_MAGIC_PROBE_BYTES] = [0; VOICE_MAGIC_PROBE_BYTES];
    let head_len: usize = File::open(part_path)
        .and_then(|mut f: File| f.read(&mut head_buf))
        .unwrap_or(0);
    if let Err(val_err) = validate_binary_download_payload(&head_buf[..head_len], None, asset_kind)
    {
        let _: Result<(), io::Error> = fs::remove_file(part_path);
        let _: Result<(), io::Error> = fs::remove_file(manifest_path);
        return Err(val_err);
    }
    let _: Result<(), io::Error> = fs::remove_file(manifest_path);
    fs::rename(part_path, dest_path).map_err(|err: io::Error| {
        let _: Result<(), io::Error> = fs::remove_file(part_path);
        format!("commit downloaded file failed: {err}")
    })?;
    on_progress(size, Some(size), "");
    Ok(size)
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
    let probe_len: u64 = VOICE_DOWNLOAD_PROBE_BYTES.min(stride);
    let probe_end: u64 = probe_len.saturating_sub(1);
    let cancel_flag: AtomicBool = AtomicBool::new(false);
    let probe_res: Result<(u64, Vec<u8>), String> = if has_http_proxy_env() {
        match stream_http_get(url, Some(&part_path), &|_: u64, _: u64| {}, &cancel_flag) {
            Ok(_) => {
                return finalize_downloaded_part_file(
                    url,
                    &part_path,
                    &manifest_path,
                    dest_path,
                    asset_kind,
                    on_progress,
                );
            }
            Err(err) => Err(err),
        }
    } else {
        match open_voice_range_stream(url, probe_end, &cancel_flag) {
            Ok((status, headers, mut reader)) => {
                let is_chunked: bool =
                    headers
                        .get(HTTP_HEADER_TRANSFER_ENCODING)
                        .is_some_and(|v: &String| {
                            v.to_ascii_lowercase().contains(HTTP_ENCODING_CHUNKED)
                        });
                let expected_len: Option<u64> = if is_chunked {
                    None
                } else {
                    headers
                        .get(HTTP_HEADER_CONTENT_LENGTH)
                        .and_then(|v: &String| v.trim().parse::<u64>().ok())
                };
                let total_opt: Option<u64> = if status == 206 {
                    headers
                        .get(VOICE_HEADER_CONTENT_RANGE)
                        .and_then(|v: &String| parse_content_range_total(v.as_str()))
                } else {
                    None
                };
                let probe_overflows: bool = expected_len.is_some_and(|len: u64| len > probe_len);
                let should_stream_full: bool =
                    status != 206 || total_opt.is_none() || probe_overflows;
                if should_stream_full {
                    let written: u64 = match stream_voice_response_body_to_part(
                        reader,
                        is_chunked,
                        expected_len,
                        asset_kind,
                        &part_path,
                        on_progress,
                    ) {
                        Ok(bytes_written) => bytes_written,
                        Err(err) => {
                            let _: Result<(), io::Error> = fs::remove_file(&manifest_path);
                            return Err(err);
                        }
                    };
                    let _: Result<(), io::Error> = fs::remove_file(&manifest_path);
                    fs::rename(&part_path, dest_path).map_err(|err: io::Error| {
                        let _: Result<(), io::Error> = fs::remove_file(&part_path);
                        format!("commit downloaded file failed: {err}")
                    })?;
                    on_progress(written, Some(written), "");
                    return Ok(written);
                }
                let first_bytes: Vec<u8> = if is_chunked {
                    let mut chunked: HttpChunkedReader<VoiceHttpStreamReader<'_>> =
                        HttpChunkedReader::new(reader);
                    read_bounded_stream_bytes(&mut chunked, None, probe_len)?
                } else {
                    read_bounded_stream_bytes(&mut reader, expected_len, probe_len)?
                };
                validate_binary_download_payload(&first_bytes, None, asset_kind)?;
                Ok((total_opt.unwrap_or(0), first_bytes))
            }
            Err(err) => Err(err),
        }
    };
    match probe_res {
        Ok((total, first_bytes)) => {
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
                    .write_all(&first_bytes)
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
                if !output.status.success() || !part_path.is_file() {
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
pub(crate) fn clear_macos_quarantine(target: &Path, recursive: bool) {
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
pub(crate) fn format_runner_spawn_error(runner_name: &str, err: &io::Error) -> String {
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

/// Builds a [`Command`] for running an archive extractor (`tar` or `unzip`), wrapping it with `nice -n 10` on Unix when `nice` is available so background extraction yields CPU to the UI.
///
/// # Arguments
///
/// - `&OsStr` - Archive extractor executable name or resolved path.
///
/// # Returns
///
/// - `Command` - Configured command ready for extractor arguments.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn build_archive_extract_command(program: &OsStr) -> Command {
    #[cfg(unix)]
    if let Some(nice_bin) = resolve_voice_runner_binary(&[VOICE_CMD_NICE]) {
        let mut cmd: Command = Command::new(nice_bin);
        let _: &mut Command = cmd.arg(VOICE_NICE_ARG_N).arg(VOICE_NICE_LEVEL).arg(program);
        return cmd;
    }
    Command::new(program)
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
            build_archive_extract_command(unzip_bin.as_os_str())
                .arg("-oq")
                .arg(archive_path)
                .arg("-d")
                .arg(dest_dir)
                .output()
                .map_err(|err: io::Error| format!("launch unzip failed: {err}"))?
        } else {
            build_archive_extract_command(OsStr::new(VOICE_CMD_TAR))
                .arg("-xf")
                .arg(archive_path)
                .arg("-C")
                .arg(dest_dir)
                .output()
                .map_err(|err: io::Error| format!("launch tar for zip failed: {err}"))?
        }
    } else if name_lower.ends_with(VOICE_ARCHIVE_EXT_TAR_BZ2) {
        build_archive_extract_command(OsStr::new(VOICE_CMD_TAR))
            .arg("-xjf")
            .arg(archive_path)
            .arg("-C")
            .arg(dest_dir)
            .output()
            .map_err(|err: io::Error| format!("launch tar -xjf failed: {err}"))?
    } else {
        build_archive_extract_command(OsStr::new(VOICE_CMD_TAR))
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

/// Deletes locally downloaded weight files and extracted directories for catalog model `spec` under `models_dir`.
///
/// # Arguments
///
/// - `&BuiltInVoiceModelSpec` - Catalog specification identifying the model directory and filename.
/// - `&Path` - Root local voice models directory (`~/.euv-agent/models/voice/`).
///
/// # Returns
///
/// - `Result<bool, String>` - `Ok(true)` when at least one local file or directory was removed, `Ok(false)` when already absent, or an I/O error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn delete_voice_model(
    spec: &BuiltInVoiceModelSpec,
    models_dir: &Path,
) -> Result<bool, String> {
    let mut removed: bool = false;
    let model_dir: PathBuf = models_dir.join(spec.get_id().as_str());
    if model_dir.is_dir() {
        fs::remove_dir_all(&model_dir).map_err(|err: io::Error| {
            format!(
                "failed to remove voice model directory `{}`: {err}",
                model_dir.display()
            )
        })?;
        removed = true;
    } else if model_dir.exists() {
        fs::remove_file(&model_dir).map_err(|err: io::Error| {
            format!(
                "failed to remove voice model artifact `{}`: {err}",
                model_dir.display()
            )
        })?;
        removed = true;
    }
    let filename: &str = spec.get_filename().as_str();
    if !filename.is_empty() {
        let flat: PathBuf = models_dir.join(filename);
        if flat.is_file() {
            fs::remove_file(&flat).map_err(|err: io::Error| {
                format!(
                    "failed to remove voice model weight `{}`: {err}",
                    flat.display()
                )
            })?;
            removed = true;
        }
    }
    Ok(removed)
}

/// WebAssembly stub returning `Ok(false)` because local filesystem voice weights are not persisted on disk.
///
/// # Arguments
///
/// - `&BuiltInVoiceModelSpec` - Ignored specification on WebAssembly.
/// - `&Path` - Ignored destination directory on WebAssembly.
///
/// # Returns
///
/// - `Result<bool, String>` - Always `Ok(false)` on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) fn delete_voice_model(
    spec: &BuiltInVoiceModelSpec,
    models_dir: &Path,
) -> Result<bool, String> {
    let _: (&BuiltInVoiceModelSpec, &Path) = (spec, models_dir);
    Ok(false)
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
pub(crate) fn is_voice_shared_library_name(name: &str) -> bool {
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
pub(crate) fn apply_runner_library_env(cmd: &mut Command, runner_bin: &Path) {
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
pub(crate) fn find_model_asset_file(
    base_dir: &Path,
    outer_dir: &Path,
    filename: &str,
) -> Option<PathBuf> {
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
pub(crate) fn find_model_asset_dir(
    base_dir: &Path,
    outer_dir: &Path,
    dirname: &str,
) -> Option<PathBuf> {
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
pub(crate) fn find_model_dict_dir(
    base_dir: &Path,
    outer_dir: &Path,
    models_dir: &Path,
) -> Option<PathBuf> {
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
