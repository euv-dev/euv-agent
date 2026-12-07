use super::*;

/// Returns the cross-platform open-source local and OpenAI-compatible TTS and STT model catalog (zero OS speech dependencies).
///
/// # Returns
///
/// - `Vec<BuiltInVoiceModelSpec>` - Ordered catalog of 5 TTS models and 5 STT models.
#[must_use]
pub fn builtin_voice_model_catalog() -> Vec<BuiltInVoiceModelSpec> {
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
        kokoro,
        piper_zh,
        piper_en,
        matcha,
        api_tts,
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
pub fn find_voice_model_spec(model_id: &str) -> Option<BuiltInVoiceModelSpec> {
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
#[must_use]
pub fn open_source_runtime_download_url() -> &'static str {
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
    if let Ok(home) = env::var(ENV_VAR_HOME)
        && !home.trim().is_empty()
    {
        return Some(PathBuf::from(home));
    }
    if let Ok(profile) = env::var(ENV_VAR_USERPROFILE)
        && !profile.trim().is_empty()
    {
        return Some(PathBuf::from(profile));
    }
    None
}

/// Returns the default persistent path (`~/.euv-agent/voice.json`) for storing voice configuration.
///
/// # Returns
///
/// - `PathBuf` - Resolved local JSON configuration file path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn default_voice_config_path() -> PathBuf {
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
pub fn default_voice_config_path() -> PathBuf {
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(VOICE_CONFIG_FILE_NAME)
}

/// Returns the default local weights directory (`~/.euv-agent/models/voice/`).
///
/// # Returns
///
/// - `PathBuf` - Resolved local directory for downloaded open-source ONNX and GGML weights.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn default_voice_models_dir() -> PathBuf {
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
pub fn default_voice_models_dir() -> PathBuf {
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
pub fn default_voice_bin_dir() -> PathBuf {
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
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn default_voice_bin_dir() -> PathBuf {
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
pub fn load_voice_config(path: &Path) -> VoiceConfig {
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
pub fn load_voice_config(path: &Path) -> VoiceConfig {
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
#[cfg(not(target_arch = "wasm32"))]
pub fn save_voice_config(path: &Path, config: &VoiceConfig) -> Result<(), String> {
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
#[cfg(target_arch = "wasm32")]
pub fn save_voice_config(path: &Path, config: &VoiceConfig) -> Result<(), String> {
    let _: (&Path, &VoiceConfig) = (path, config);
    Ok(())
}

/// Resolves the on-disk weight file path for `spec` inside `models_dir`, checking `<models_dir>/<id>/<filename>` first and flat `<models_dir>/<filename>` second.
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
pub fn resolve_voice_model_path(models_dir: &Path, spec: &BuiltInVoiceModelSpec) -> PathBuf {
    let filename: &str = spec.get_filename().as_str();
    let nested: PathBuf = models_dir.join(spec.get_id().as_str()).join(filename);
    if nested.is_file() {
        return nested;
    }
    let flat: PathBuf = models_dir.join(filename);
    if flat.is_file() {
        return flat;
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
pub fn list_installed_voice_models(models_dir: &Path) -> Vec<String> {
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

/// Downloads an open-source voice model weight file into `<models_dir>/<model_id>/<filename>` via atomic temp-file rename.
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
pub fn download_voice_model(
    spec: &BuiltInVoiceModelSpec,
    models_dir: &Path,
) -> Result<PathBuf, String> {
    let url: &str = spec.get_download_url().trim();
    let filename: &str = spec.get_filename().trim();
    if url.is_empty() || filename.is_empty() {
        return Err(ERR_VOICE_NO_DOWNLOAD_URL.to_string());
    }
    let model_subdir: PathBuf = models_dir.join(spec.get_id().as_str());
    fs::create_dir_all(&model_subdir)
        .map_err(|err: io::Error| format!("create voice model dir failed: {err}"))?;
    let dest_path: PathBuf = model_subdir.join(filename);
    let tmp_path: PathBuf = model_subdir.join(format!("{filename}.{VOICE_PART_EXT}"));
    let client: HttpClient = build_voice_http_client(VOICE_DOWNLOAD_TIMEOUT_SECS);
    let mut req: RequestBuilder = client.get(url);
    let response: HttpResponse = req
        .send()
        .map_err(|err: RequestError| format!("download voice model failed: {err}"))?;
    if !response.is_success() {
        return Err(format!(
            "download voice model HTTP {} from {url}",
            response.get_status_code()
        ));
    }
    let body_bytes: &[u8] = response.bytes();
    if body_bytes.is_empty() {
        return Err(format!("downloaded empty model file from {url}"));
    }
    fs::write(&tmp_path, body_bytes)
        .map_err(|err: io::Error| format!("write temp voice model failed: {err}"))?;
    fs::rename(&tmp_path, &dest_path)
        .map_err(|err: io::Error| format!("commit voice model failed: {err}"))?;
    Ok(dest_path)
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
pub fn download_voice_model(
    spec: &BuiltInVoiceModelSpec,
    models_dir: &Path,
) -> Result<PathBuf, String> {
    let _: (&BuiltInVoiceModelSpec, &Path) = (spec, models_dir);
    Err(ERR_VOICE_WASM_UNSUPPORTED.to_string())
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
pub fn resolve_voice_runner_binary(names: &[&str]) -> Option<PathBuf> {
    let mut search_dirs: Vec<PathBuf> = vec![default_voice_bin_dir()];
    if let Some(home) = resolve_voice_home_dir() {
        search_dirs.push(home.join(VOICE_HERMES_DIR).join(VOICE_HERMES_TOOLS_DIR));
    }
    if let Ok(path_var) = env::var(VOICE_ENV_PATH) {
        for dir in env::split_paths(&path_var) {
            search_dirs.push(dir);
        }
    }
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

/// Lists all discovered open-source local voice runner binaries present on this machine.
///
/// # Returns
///
/// - `Vec<String>` - Discovered runner binary names (`sherpa-onnx-offline-tts`, `whisper-cli`, `piper`, `ffmpeg`, etc.).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn list_open_source_voice_runners() -> Vec<String> {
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
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn list_open_source_voice_runners() -> Vec<String> {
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
pub fn text_contains_cjk(text: &str) -> bool {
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
#[must_use]
pub fn tts_rate_to_macos_wpm(tts_rate: f32) -> u32 {
    let safe_rate: f32 = if tts_rate.is_finite() {
        tts_rate.clamp(VOICE_TTS_RATE_MIN, VOICE_TTS_RATE_MAX)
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
    out.split_whitespace().collect::<Vec<&str>>().join(" ")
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
pub fn prepare_spoken_response_text(raw: &str) -> String {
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
pub fn build_openai_tts_payload(config: &VoiceConfig, text: &str, prefer_wav: bool) -> Value {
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
#[must_use]
pub fn build_openai_stt_multipart_body(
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

/// Synthesizes `text` into a local `.wav` file using the active open-source local neural or OpenAI-compatible TTS backend.
///
/// # Arguments
///
/// - `&str` - Non-empty text to synthesize.
/// - `&VoiceConfig` - Active voice configuration selecting TTS model and rate.
/// - `&Path` - Destination `.wav` file path.
///
/// # Returns
///
/// - `Result<VoiceSynthesisResult, String>` - Synthesis metadata or actionable open-source model error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub fn synthesize_to_wav(
    text: &str,
    config: &VoiceConfig,
    output_path: &Path,
) -> Result<VoiceSynthesisResult, String> {
    let models_dir: PathBuf = default_voice_models_dir();
    synthesize_to_wav_in_dir(text, config, &models_dir, output_path)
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
#[cfg(not(target_arch = "wasm32"))]
pub fn synthesize_to_wav_in_dir(
    text: &str,
    config: &VoiceConfig,
    models_dir: &Path,
    output_path: &Path,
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
        TtsBackendKind::OpenAiCompatible => {
            synthesize_openai_to_file(&spoken, &clean, output_path, true, started)
        }
        TtsBackendKind::LocalNeuralModel | TtsBackendKind::BuiltInOs => {
            synthesize_local_neural_to_wav(
                &spoken,
                &clean,
                spec.as_ref(),
                models_dir,
                output_path,
                started,
            )
        }
    }
}

/// WebAssembly stub rejecting local WAV synthesis cleanly.
///
/// # Arguments
///
/// - `&str` - Ignored text on WebAssembly.
/// - `&VoiceConfig` - Ignored configuration on WebAssembly.
/// - `&Path` - Ignored output path on WebAssembly.
///
/// # Returns
///
/// - `Result<VoiceSynthesisResult, String>` - Unsupported error diagnostic on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub fn synthesize_to_wav(
    text: &str,
    config: &VoiceConfig,
    output_path: &Path,
) -> Result<VoiceSynthesisResult, String> {
    let _: (&str, &VoiceConfig, &Path) = (text, config, output_path);
    Err(ERR_VOICE_WASM_UNSUPPORTED.to_string())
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
pub fn transcribe_audio_file(
    audio_path: &Path,
    config: &VoiceConfig,
    models_dir: &Path,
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
        SttBackendKind::LocalOnnxModel | SttBackendKind::BuiltInAppleSpeech => {
            transcribe_local_onnx(audio_path, &clean, spec.as_ref(), models_dir, started)
        }
        SttBackendKind::LocalWhisperModel => {
            transcribe_local_whisper(audio_path, &clean, spec.as_ref(), models_dir, started)
        }
        SttBackendKind::OpenAiCompatible => transcribe_openai_audio(audio_path, &clean, started),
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
pub fn transcribe_audio_file(
    audio_path: &Path,
    config: &VoiceConfig,
    models_dir: &Path,
) -> Result<VoiceTranscriptionResult, String> {
    let _: (&Path, &VoiceConfig, &Path) = (audio_path, config, models_dir);
    Err(ERR_VOICE_WASM_UNSUPPORTED.to_string())
}

/// Builds a configured `http-request` client with matching connect and request timeouts.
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
    HttpClient::builder()
        .timeout(timeout_ms)
        .connect_timeout(timeout_ms)
        .build()
}

/// Resolves the API key string for `config`, expanding `{secret:<key_id>}`, `{env:VAR}`, or `$VAR` references safely.
///
/// # Arguments
///
/// - `&VoiceConfig` - Active voice configuration.
///
/// # Returns
///
/// - `String` - Resolved bearer token or empty string when unset.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn resolve_voice_api_key(config: &VoiceConfig) -> String {
    resolve_secret_value_default(config.get_api_key())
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

/// Synthesizes `text` using cross-platform open-source local ONNX TTS runners (`sherpa-onnx-offline-tts`, `kokoro-tts`, or `piper`), NEVER falling back to OS speech APIs.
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
                .join(VOICE_MODEL_ID_KOKORO_V1)
                .join(VOICE_FILE_KOKORO_V1)
        });
    if !weight_file.is_file() {
        let dl_hint: &str = spec
            .map(|s: &BuiltInVoiceModelSpec| s.get_download_url().as_str())
            .unwrap_or(VOICE_URL_KOKORO_V1);
        return Err(format!(
            "open-source TTS model `{model_id}` weights not installed at {}; click Download in Voice Studio (source: {dl_hint})",
            weight_file.display()
        ));
    }
    let is_piper_model: bool =
        model_id == VOICE_MODEL_ID_PIPER_ZH || model_id == VOICE_MODEL_ID_PIPER_EN;
    if !is_piper_model
        && let Some(sherpa_bin) = resolve_voice_runner_binary(&[VOICE_CMD_SHERPA_TTS])
    {
        let model_flag: &str = if model_id == VOICE_MODEL_ID_MATCHA_ZH_EN {
            VOICE_SHERPA_ARG_MATCHA_MODEL
        } else {
            VOICE_SHERPA_ARG_KOKORO_MODEL
        };
        let output: Output = Command::new(&sherpa_bin)
            .arg(model_flag)
            .arg(&weight_file)
            .arg(VOICE_SHERPA_ARG_OUTPUT_FILENAME)
            .arg(output_path)
            .arg(text)
            .output()
            .map_err(|err: io::Error| format!("launch sherpa-onnx-offline-tts failed: {err}"))?;
        if !output.status.success() {
            let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(format!("sherpa-onnx-offline-tts failed: {stderr}"));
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
        let output: Output = Command::new(&kokoro_bin)
            .arg(VOICE_ARG_MODEL)
            .arg(&weight_file)
            .arg(VOICE_ARG_OUTPUT)
            .arg(output_path)
            .arg(text)
            .output()
            .map_err(|err: io::Error| format!("launch kokoro-tts failed: {err}"))?;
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
        let mut child: Child = Command::new(&piper_bin)
            .arg(VOICE_ARG_MODEL)
            .arg(&weight_file)
            .arg(VOICE_ARG_OUTPUT_FILE)
            .arg(output_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|err: io::Error| format!("launch piper failed: {err}"))?;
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
    let runtime_url: &str = open_source_runtime_download_url();
    Err(format!(
        "open-source TTS weights `{model_id}` found, but local runner (`sherpa-onnx-offline-tts` / `piper` / `kokoro-tts`) is missing from ~/.euv-agent/bin/voice/ and PATH (portable runtime: {runtime_url})"
    ))
}

/// Calls an OpenAI-compatible `POST /v1/audio/speech` endpoint via `http-request` and writes returned audio bytes to `output_path`.
///
/// # Arguments
///
/// - `&str` - Non-empty input text.
/// - `&VoiceConfig` - Sanitized voice configuration.
/// - `&Path` - Destination audio file path.
/// - `bool` - Whether to request `wav` (`true`) or `mp3` (`false`).
/// - `Instant` - Start timestamp for latency reporting.
///
/// # Returns
///
/// - `Result<VoiceSynthesisResult, String>` - Synthesis outcome or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn synthesize_openai_to_file(
    text: &str,
    config: &VoiceConfig,
    output_path: &Path,
    prefer_wav: bool,
    started: Instant,
) -> Result<VoiceSynthesisResult, String> {
    let api_key: String = resolve_voice_api_key(config);
    if api_key.is_empty() {
        return Err(ERR_VOICE_API_KEY_MISSING.to_string());
    }
    let endpoint: String = format!(
        "{}{VOICE_OPENAI_SPEECH_PATH}",
        config.get_api_base_url().trim_end_matches('/')
    );
    let payload: Value = build_openai_tts_payload(config, text, prefer_wav);
    let body_bytes: Vec<u8> =
        to_vec(&payload).map_err(|err: Error| format!("encode TTS JSON payload failed: {err}"))?;
    let client: HttpClient = build_voice_http_client(VOICE_HTTP_TIMEOUT_SECS);
    let mut req: RequestBuilder = client.post(&endpoint);
    let _: &mut RequestBuilder = req
        .header(VOICE_HEADER_CONTENT_TYPE, VOICE_CONTENT_TYPE_JSON)
        .header(VOICE_HEADER_AUTHORIZATION, format!("Bearer {api_key}"))
        .body(body_bytes);
    let response: HttpResponse = req
        .send()
        .map_err(|err: RequestError| format!("OpenAI TTS request failed: {err}"))?;
    if !response.is_success() {
        return Err(format!(
            "OpenAI TTS HTTP {}: {}",
            response.get_status_code(),
            response.text()
        ));
    }
    let audio_bytes: &[u8] = response.bytes();
    if audio_bytes.is_empty() {
        return Err(format!("OpenAI TTS returned empty audio from {endpoint}"));
    }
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

/// Transcribes `audio_path` locally using open-source SenseVoice-Small ONNX via `sherpa-onnx-offline`, NEVER falling back to OS speech APIs.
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
        let dl_hint: &str = spec
            .map(|s: &BuiltInVoiceModelSpec| s.get_download_url().as_str())
            .unwrap_or(VOICE_URL_SENSEVOICE_SMALL);
        return Err(format!(
            "open-source STT model `{model_id}` weights not installed at {}; click Download in Voice Studio (source: {dl_hint})",
            model_path.display()
        ));
    }
    let Some(sherpa_bin) = resolve_voice_runner_binary(&[VOICE_CMD_SHERPA_STT]) else {
        let runtime_url: &str = open_source_runtime_download_url();
        return Err(format!(
            "open-source STT weights `{model_id}` found, but `sherpa-onnx-offline` runner is missing from ~/.euv-agent/bin/voice/ and PATH (portable runtime: {runtime_url})"
        ));
    };
    let tokens_path: PathBuf = model_path
        .parent()
        .unwrap_or(models_dir)
        .join(VOICE_SHERPA_ARG_TOKENS_FILE);
    let mut cmd: Command = Command::new(&sherpa_bin);
    let _: &mut Command = cmd.arg(VOICE_SHERPA_ARG_SENSEVOICE_MODEL).arg(&model_path);
    if tokens_path.is_file() {
        let _: &mut Command = cmd.arg(VOICE_SHERPA_ARG_TOKENS).arg(&tokens_path);
    }
    let output: Output = cmd
        .arg(audio_path)
        .output()
        .map_err(|err: io::Error| format!("launch sherpa-onnx-offline failed: {err}"))?;
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!(
            "sherpa-onnx-offline transcription failed: {stderr}"
        ));
    }
    let transcript: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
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
        return Err(format!(
            "open-source Whisper weights `{model_id}` found, but neither `whisper-cli` nor `whisper-cpp` was found in ~/.euv-agent/bin/voice/ or PATH"
        ));
    };
    let lang: String = config.get_stt_language().clone();
    let iso_lang: &str = lang.split(['-', '_']).next().unwrap_or(VOICE_LANG_AUTO);
    let output: Output = Command::new(&cli_bin)
        .arg("-m")
        .arg(&model_path)
        .arg("-f")
        .arg(audio_path)
        .arg("-l")
        .arg(iso_lang)
        .arg("-nt")
        .output()
        .map_err(|err: io::Error| format!("launch {} failed: {err}", cli_bin.display()))?;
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

/// Calls an OpenAI-compatible `POST /v1/audio/transcriptions` multipart endpoint via `http-request`.
///
/// # Arguments
///
/// - `&Path` - Source audio file path.
/// - `&VoiceConfig` - Sanitized voice configuration.
/// - `Instant` - Start timestamp for latency reporting.
///
/// # Returns
///
/// - `Result<VoiceTranscriptionResult, String>` - Transcribed UTF-8 text or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
fn transcribe_openai_audio(
    audio_path: &Path,
    config: &VoiceConfig,
    started: Instant,
) -> Result<VoiceTranscriptionResult, String> {
    let api_key: String = resolve_voice_api_key(config);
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
    let seq: u64 = VOICE_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let boundary: String = format!("{VOICE_MULTIPART_BOUNDARY_PREFIX}{seq}");
    let body: Vec<u8> = build_openai_stt_multipart_body(
        &boundary,
        &audio_bytes,
        &filename,
        config.get_api_stt_model().as_str(),
        config.get_stt_language().as_str(),
    );
    let endpoint: String = format!(
        "{}{VOICE_OPENAI_TRANSCRIPTIONS_PATH}",
        config.get_api_base_url().trim_end_matches('/')
    );
    let content_type: String = format!("multipart/form-data; boundary={boundary}");
    let client: HttpClient = build_voice_http_client(VOICE_HTTP_TIMEOUT_SECS);
    let mut req: RequestBuilder = client.post(&endpoint);
    let _: &mut RequestBuilder = req
        .header(VOICE_HEADER_CONTENT_TYPE, content_type)
        .header(VOICE_HEADER_AUTHORIZATION, format!("Bearer {api_key}"))
        .body(body);
    let response: HttpResponse = req
        .send()
        .map_err(|err: RequestError| format!("OpenAI STT request failed: {err}"))?;
    if !response.is_success() {
        return Err(format!(
            "OpenAI STT HTTP {}: {}",
            response.get_status_code(),
            response.text()
        ));
    }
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

/// Spawns cross-platform open-source `ffmpeg` 16 kHz mono PCM WAV microphone capture across macOS, Linux, and Windows.
///
/// # Arguments
///
/// - `&Path` - Destination `.wav` file path written by `ffmpeg`.
///
/// # Returns
///
/// - `Result<Child, String>` - Tracked `ffmpeg` capture child process or actionable error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn spawn_ffmpeg_mic_recorder(out_wav: &Path) -> Result<Child, String> {
    let Some(ffmpeg_bin) = resolve_voice_runner_binary(&[VOICE_CMD_FFMPEG]) else {
        return Err(ERR_VOICE_FFMPEG_MISSING.to_string());
    };
    #[cfg(target_os = "macos")]
    let (fmt, input): (&str, &str) = (VOICE_FFMPEG_FMT_MACOS, VOICE_FFMPEG_INPUT_MACOS);
    #[cfg(target_os = "linux")]
    let (fmt, input): (&str, &str) = (VOICE_FFMPEG_FMT_LINUX, VOICE_FFMPEG_INPUT_LINUX);
    #[cfg(target_os = "windows")]
    let (fmt, input): (&str, &str) = (VOICE_FFMPEG_FMT_WIN, VOICE_FFMPEG_INPUT_WIN);
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    let (fmt, input): (&str, &str) = ("pulse", "default");
    Command::new(&ffmpeg_bin)
        .arg("-y")
        .arg(VOICE_FFMPEG_ARG_LOGLEVEL)
        .arg(VOICE_FFMPEG_ARG_QUIET)
        .arg("-f")
        .arg(fmt)
        .arg("-i")
        .arg(input)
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
        .spawn()
        .map_err(|err: io::Error| format!("spawn cross-platform ffmpeg recorder failed: {err}"))
}

/// Reads one mono 16-bit little-endian PCM frame (`frame_samples` samples) from a live `ffmpeg` stdout pipe for real-time VAD analysis.
///
/// # Arguments
///
/// - `&mut BufReader<ChildStdout>` - Buffered stdout reader attached to a live `ffmpeg` PCM capture stream.
/// - `usize` - Number of 16-bit PCM samples to read (e.g. `320` for a 20 ms frame at 16 kHz).
///
/// # Returns
///
/// - `io::Result<Vec<i16>>` - Decoded signed 16-bit PCM samples (`empty` on clean EOF).
#[cfg(not(target_arch = "wasm32"))]
pub fn read_pcm_frame_from_stdout(
    reader: &mut BufReader<ChildStdout>,
    frame_samples: usize,
) -> io::Result<Vec<i16>> {
    let byte_len: usize = frame_samples.saturating_mul(2);
    if byte_len == 0 {
        return Ok(Vec::new());
    }
    let mut raw: Vec<u8> = vec![0u8; byte_len];
    let mut filled: usize = 0;
    while filled < byte_len {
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

/// Spawns cross-platform non-blocking audio playback of `audio_path`, preferring open-source `ffplay` across all platforms with native WAV player fallback.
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
    if let Some(ffplay_bin) = resolve_voice_runner_binary(&[VOICE_CMD_FFPLAY]) {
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
            .map_err(|err: io::Error| format!("spawn ffplay audio playback failed: {err}"));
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
                .map_err(|err: io::Error| format!("spawn afplay playback failed: {err}"));
        }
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
                .map_err(|err: io::Error| format!("spawn Linux audio playback failed: {err}"));
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(ps_bin) = resolve_voice_runner_binary(&[VOICE_CMD_POWERSHELL]) {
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
                .map_err(|err: io::Error| format!("spawn Windows audio playback failed: {err}"));
        }
    }
    Err(ERR_VOICE_NO_PLAYER.to_string())
}
