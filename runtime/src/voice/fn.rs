use super::*;

/// Returns the built-in catalog of offline OS, downloadable local neural, and OpenAI-compatible TTS and STT models.
///
/// # Returns
///
/// - `Vec<BuiltInVoiceModelSpec>` - Ordered voice model catalog covering both TTS and STT.
#[must_use]
pub fn builtin_voice_model_catalog() -> Vec<BuiltInVoiceModelSpec> {
    let mut os_zh: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_OS_TTS_ZH.to_string(),
        VOICE_NAME_OS_TTS_ZH.to_string(),
        VoiceModelKind::Tts,
        VoiceBackendKind::Tts(TtsBackendKind::BuiltInOs),
        vec![
            VOICE_LANG_ZH_CN.to_string(),
            VOICE_LANG_ZH_TW.to_string(),
            VOICE_LANG_ZH_HK.to_string(),
        ],
        VOICE_SIZE_BUILTIN.to_string(),
        VOICE_DESC_OS_TTS_ZH.to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = os_zh.set_is_os_builtin(true);
    let mut os_en: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_OS_TTS_EN.to_string(),
        VOICE_NAME_OS_TTS_EN.to_string(),
        VoiceModelKind::Tts,
        VoiceBackendKind::Tts(TtsBackendKind::BuiltInOs),
        vec![VOICE_LANG_EN_US.to_string(), VOICE_LANG_EN_GB.to_string()],
        VOICE_SIZE_BUILTIN.to_string(),
        VOICE_DESC_OS_TTS_EN.to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = os_en.set_is_os_builtin(true);
    let mut kokoro: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_KOKORO_82M.to_string(),
        VOICE_NAME_KOKORO_82M.to_string(),
        VoiceModelKind::Tts,
        VoiceBackendKind::Tts(TtsBackendKind::LocalNeuralModel),
        vec![
            VOICE_LANG_EN_US.to_string(),
            VOICE_LANG_ZH_CN.to_string(),
            VOICE_LANG_JA_JP.to_string(),
        ],
        VOICE_SIZE_KOKORO_82M.to_string(),
        VOICE_DESC_KOKORO_82M.to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = kokoro
        .set_download_url(VOICE_URL_KOKORO_82M.to_string())
        .set_filename(VOICE_FILE_KOKORO_82M.to_string());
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
    let mut apple_stt: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        VOICE_MODEL_ID_APPLE_STT.to_string(),
        VOICE_NAME_APPLE_STT.to_string(),
        VoiceModelKind::Stt,
        VoiceBackendKind::Stt(SttBackendKind::BuiltInAppleSpeech),
        vec![
            VOICE_LANG_ZH_CN.to_string(),
            VOICE_LANG_EN_US.to_string(),
            VOICE_LANG_JA_JP.to_string(),
        ],
        VOICE_SIZE_BUILTIN.to_string(),
        VOICE_DESC_APPLE_STT.to_string(),
    );
    let _: &mut BuiltInVoiceModelSpec = apple_stt.set_is_os_builtin(true);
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
        os_zh,
        os_en,
        kokoro,
        api_tts,
        apple_stt,
        whisper_tiny,
        whisper_base,
        whisper_small,
        api_stt,
    ]
}

/// Looks up a voice model descriptor by identifier from the built-in catalog.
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

/// Returns the default persistent path (`~/.euv-agent/voice.json`) for storing voice configuration.
///
/// # Returns
///
/// - `PathBuf` - Resolved local JSON configuration file path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn default_voice_config_path() -> PathBuf {
    if let Ok(home) = env::var(ENV_VAR_HOME)
        && !home.trim().is_empty()
    {
        return PathBuf::from(home)
            .join(AGENT_CONFIG_DIR_NAME)
            .join(VOICE_CONFIG_FILE_NAME);
    }
    if let Ok(profile) = env::var(ENV_VAR_USERPROFILE)
        && !profile.trim().is_empty()
    {
        return PathBuf::from(profile)
            .join(AGENT_CONFIG_DIR_NAME)
            .join(VOICE_CONFIG_FILE_NAME);
    }
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(VOICE_CONFIG_FILE_NAME)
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
/// - `PathBuf` - Resolved local directory for downloaded neural TTS and Whisper weights.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn default_voice_models_dir() -> PathBuf {
    if let Ok(home) = env::var(ENV_VAR_HOME)
        && !home.trim().is_empty()
    {
        return PathBuf::from(home)
            .join(AGENT_CONFIG_DIR_NAME)
            .join(VOICE_MODELS_PARENT_DIR)
            .join(VOICE_MODELS_SUBDIR_NAME);
    }
    if let Ok(profile) = env::var(ENV_VAR_USERPROFILE)
        && !profile.trim().is_empty()
    {
        return PathBuf::from(profile)
            .join(AGENT_CONFIG_DIR_NAME)
            .join(VOICE_MODELS_PARENT_DIR)
            .join(VOICE_MODELS_SUBDIR_NAME);
    }
    PathBuf::from(AGENT_CONFIG_DIR_NAME)
        .join(VOICE_MODELS_PARENT_DIR)
        .join(VOICE_MODELS_SUBDIR_NAME)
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

/// Loads persisted voice configuration from `path`, always returning a sanitized copy.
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

/// Lists catalog model identifiers that are immediately ready offline (OS built-ins plus present local weight files).
///
/// # Arguments
///
/// - `&Path` - Local directory containing downloaded voice model weights.
///
/// # Returns
///
/// - `Vec<String>` - Installed and OS built-in catalog model identifiers.
#[must_use]
pub fn list_installed_voice_models(models_dir: &Path) -> Vec<String> {
    let mut installed: Vec<String> = Vec::new();
    for spec in builtin_voice_model_catalog() {
        if spec.get_is_os_builtin() {
            installed.push(spec.get_id().clone());
            continue;
        }
        let filename: &str = spec.get_filename().as_str();
        if !filename.is_empty() {
            let candidate: PathBuf = models_dir.join(filename);
            if let Ok(meta) = fs::metadata(&candidate)
                && meta.is_file()
                && meta.len() > 0
            {
                installed.push(spec.get_id().clone());
            }
        }
    }
    installed
}

/// Downloads a local neural voice model weight file into `models_dir` using streaming temp-file write and atomic rename.
///
/// # Arguments
///
/// - `&BuiltInVoiceModelSpec` - Catalog specification describing the weight URL and filename.
/// - `&Path` - Target directory (`~/.euv-agent/models/voice/`).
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
    fs::create_dir_all(models_dir)
        .map_err(|err: io::Error| format!("create voice models dir failed: {err}"))?;
    let dest_path: PathBuf = models_dir.join(filename);
    let tmp_path: PathBuf = models_dir.join(format!("{filename}.{VOICE_PART_EXT}"));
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

/// Returns `true` when `text` contains at least one CJK ideograph for automatic Chinese/English TTS voice selection.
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
        matches!(
            ch as u32,
            0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x3000..=0x303F
        )
    })
}

/// Converts a normalized `tts_rate` multiplier (`0.5..=2.0`) into macOS `say` words-per-minute (`90..=360`).
///
/// # Arguments
///
/// - `f32` - Normalized speech rate multiplier.
///
/// # Returns
///
/// - `u32` - Clamped integer words-per-minute rate suitable for `say -r`.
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

/// Resolves the best macOS voice name based on explicit configuration, active model ID, text script, and installed voices.
///
/// # Arguments
///
/// - `&VoiceConfig` - Active voice configuration.
/// - `&str` - Input text to synthesize.
/// - `&[String]` - Available OS voice names.
///
/// # Returns
///
/// - `String` - Selected voice name (or empty string to defer to system default).
#[must_use]
pub fn resolve_macos_voice_name(
    config: &VoiceConfig,
    text: &str,
    available_voices: &[String],
) -> String {
    let explicit: &str = config.get_tts_voice_name().trim();
    if !explicit.is_empty() {
        return explicit.to_string();
    }
    let prefer_zh: bool = if config.get_active_tts_model_id().as_str() == VOICE_MODEL_ID_OS_TTS_EN {
        text_contains_cjk(text)
    } else if config.get_active_tts_model_id().as_str() == VOICE_MODEL_ID_OS_TTS_ZH {
        true
    } else {
        text_contains_cjk(text)
    };
    let preferred: &str = if prefer_zh {
        VOICE_DEFAULT_ZH_VOICE
    } else {
        VOICE_DEFAULT_EN_VOICE
    };
    if available_voices.is_empty()
        || available_voices
            .iter()
            .any(|voice: &String| voice.as_str() == preferred)
    {
        return preferred.to_string();
    }
    available_voices.first().cloned().unwrap_or_default()
}

/// Queries locally installed macOS speech synthesis voices via `say -v '?'`.
///
/// # Returns
///
/// - `Vec<String>` - Sorted unique list of installed OS voice names (empty on non-macOS or WebAssembly).
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
#[must_use]
pub fn list_os_voices() -> Vec<String> {
    let Ok(output) = Command::new(VOICE_CMD_SAY).arg("-v").arg("?").output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let mut voices: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for line in stdout.lines() {
        let Some(hash_idx) = line.find('#') else {
            continue;
        };
        let left: &str = line[..hash_idx].trim();
        let Some(locale_pos) = left.rfind(char::is_whitespace) else {
            continue;
        };
        let voice_name: &str = left[..locale_pos].trim();
        if !voice_name.is_empty() && seen.insert(voice_name.to_string()) {
            voices.push(voice_name.to_string());
        }
    }
    voices
}

/// Returns an empty OS voice list on non-macOS or WebAssembly targets.
///
/// # Returns
///
/// - `Vec<String>` - Always empty outside macOS.
#[cfg(any(target_arch = "wasm32", not(target_os = "macos")))]
#[must_use]
pub fn list_os_voices() -> Vec<String> {
    Vec::new()
}

/// Builds the OpenAI-compatible JSON request body for `POST /v1/audio/speech`.
///
/// # Arguments
///
/// - `&VoiceConfig` - Active voice configuration providing model, voice, and speed.
/// - `&str` - UTF-8 input text to synthesize.
/// - `bool` - When `true`, requests uncompressed `wav` output; otherwise requests `mp3`.
///
/// # Returns
///
/// - `Value` - Structured JSON payload ready for serialization.
#[must_use]
pub fn build_openai_tts_payload(config: &VoiceConfig, text: &str, prefer_wav: bool) -> Value {
    let clean: VoiceConfig = config.sanitized();
    let voice: String = if clean.get_tts_voice_name().is_empty() {
        VOICE_OPENAI_DEFAULT_VOICE.to_string()
    } else {
        clean.get_tts_voice_name().clone()
    };
    let format_str: &str = if prefer_wav {
        VOICE_OPENAI_FORMAT_WAV
    } else {
        VOICE_OPENAI_FORMAT_MP3
    };
    let mut obj: Map<String, Value> = Map::new();
    let _: Option<Value> = obj.insert(
        VOICE_JSON_FIELD_MODEL.to_string(),
        Value::String(clean.get_api_tts_model().clone()),
    );
    let _: Option<Value> = obj.insert(
        VOICE_JSON_FIELD_INPUT.to_string(),
        Value::String(text.to_string()),
    );
    let _: Option<Value> = obj.insert(VOICE_JSON_FIELD_VOICE.to_string(), Value::String(voice));
    let _: Option<Value> = obj.insert(
        VOICE_JSON_FIELD_SPEED.to_string(),
        Value::from(f64::from(clean.get_tts_rate())),
    );
    let _: Option<Value> = obj.insert(
        VOICE_JSON_FIELD_RESPONSE_FORMAT.to_string(),
        Value::String(format_str.to_string()),
    );
    Value::Object(obj)
}

/// Builds a standards-compliant RFC 7578 `multipart/form-data` payload for `POST /v1/audio/transcriptions`.
///
/// # Arguments
///
/// - `&str` - Multipart boundary token without leading `--`.
/// - `&[u8]` - Raw audio file bytes (`.wav`, `.mp3`, `.m4a`, etc.).
/// - `&str` - Audio filename included in the `file` form part.
/// - `&str` - Remote STT model identifier (e.g. `whisper-1`).
/// - `&str` - Optional BCP-47 or ISO-639-1 language hint (`""` or `"auto"` omits the field).
///
/// # Returns
///
/// - `Vec<u8>` - Complete multipart HTTP request body bytes.
#[must_use]
pub fn build_openai_stt_multipart_body(
    boundary: &str,
    audio_bytes: &[u8],
    filename: &str,
    model: &str,
    language: &str,
) -> Vec<u8> {
    let mut body: Vec<u8> = Vec::with_capacity(audio_bytes.len() + 512);
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"model\"\r\n\r\n{model}\r\n"
        )
        .as_bytes(),
    );
    let trimmed_lang: &str = language.trim();
    if !trimmed_lang.is_empty() && !trimmed_lang.eq_ignore_ascii_case(VOICE_LANG_AUTO) {
        let iso_lang: &str = trimmed_lang
            .split(['-', '_'])
            .next()
            .unwrap_or(trimmed_lang);
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"language\"\r\n\r\n{iso_lang}\r\n"
            )
            .as_bytes(),
        );
    }
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: audio/wav\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(audio_bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    body
}

/// Synthesizes `text` into a local `.wav` file at `output_path` using the active TTS backend.
///
/// # Arguments
///
/// - `&str` - Input text to synthesize.
/// - `&VoiceConfig` - Active voice configuration selecting backend, voice, and speech rate.
/// - `&Path` - Destination `.wav` output path.
///
/// # Returns
///
/// - `Result<VoiceSynthesisResult, String>` - Synthesis metadata on success or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub fn synthesize_to_wav(
    text: &str,
    config: &VoiceConfig,
    output_path: &Path,
) -> Result<VoiceSynthesisResult, String> {
    let trimmed: &str = text.trim();
    if trimmed.is_empty() {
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
        _ => TtsBackendKind::BuiltInOs,
    };
    match backend {
        TtsBackendKind::BuiltInOs => synthesize_os_to_wav(trimmed, &clean, output_path, started),
        TtsBackendKind::LocalNeuralModel => {
            synthesize_local_neural_to_wav(trimmed, &clean, spec.as_ref(), output_path, started)
        }
        TtsBackendKind::OpenAiCompatible => {
            synthesize_openai_to_file(trimmed, &clean, output_path, true, started)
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

/// Transcribes a local audio file at `audio_path` using the configured STT backend (Apple Speech, local Whisper, or OpenAI-compatible API).
///
/// # Arguments
///
/// - `&Path` - Source audio file path (`.wav`, `.m4a`, `.mp3`).
/// - `&VoiceConfig` - Active voice configuration selecting STT model and language.
/// - `&Path` - Local voice models directory containing downloaded Whisper GGML weights.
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
        _ => SttBackendKind::BuiltInAppleSpeech,
    };
    match backend {
        SttBackendKind::BuiltInAppleSpeech => transcribe_apple_speech(audio_path, &clean, started),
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

/// Ensures a cached macOS Swift helper script exists on disk with up-to-date contents.
///
/// # Arguments
///
/// - `&str` - Script filename stem.
/// - `&str` - Exact Swift source code.
///
/// # Returns
///
/// - `Result<PathBuf, String>` - Path to the ready Swift helper file.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) fn ensure_macos_swift_script(name: &str, contents: &str) -> Result<PathBuf, String> {
    let script_path: PathBuf = env::temp_dir().join(format!("{name}.{VOICE_SWIFT_EXT}"));
    let needs_write: bool = match fs::read_to_string(&script_path) {
        Ok(existing) => existing != contents,
        Err(_) => true,
    };
    if needs_write {
        fs::write(&script_path, contents.as_bytes())
            .map_err(|err: io::Error| format!("write helper swift script failed: {err}"))?;
    }
    Ok(script_path)
}

/// Checks whether `binary_name` exists as a regular file on the current process `PATH`.
///
/// # Arguments
///
/// - `&str` - Executable name to search for.
///
/// # Returns
///
/// - `bool` - `true` when the executable is present on `PATH`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn command_exists_on_path(binary_name: &str) -> bool {
    let Ok(path_var) = env::var(VOICE_ENV_PATH) else {
        return false;
    };
    for dir in env::split_paths(&path_var) {
        let candidate: PathBuf = dir.join(binary_name);
        if candidate.is_file() {
            return true;
        }
    }
    false
}

/// Synthesizes `text` to a 16 kHz mono WAV file using macOS `say`.
///
/// # Arguments
///
/// - `&str` - Non-empty input text.
/// - `&VoiceConfig` - Sanitized voice configuration.
/// - `&Path` - Destination WAV file path.
/// - `Instant` - Start timestamp for latency reporting.
///
/// # Returns
///
/// - `Result<VoiceSynthesisResult, String>` - Synthesis outcome or error diagnostic.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
fn synthesize_os_to_wav(
    text: &str,
    config: &VoiceConfig,
    output_path: &Path,
    started: Instant,
) -> Result<VoiceSynthesisResult, String> {
    let voices: Vec<String> = list_os_voices();
    let voice_name: String = resolve_macos_voice_name(config, text, &voices);
    let wpm: u32 = tts_rate_to_macos_wpm(config.get_tts_rate());
    let mut cmd: Command = Command::new(VOICE_CMD_SAY);
    if !voice_name.is_empty() {
        let _: &mut Command = cmd.arg("-v").arg(&voice_name);
    }
    let output: Output = cmd
        .arg("-r")
        .arg(wpm.to_string())
        .arg("-o")
        .arg(output_path)
        .arg(VOICE_SAY_DATA_FORMAT_16K_WAV)
        .arg(text)
        .output()
        .map_err(|err: io::Error| format!("launch macOS say failed: {err}"))?;
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("macOS say synthesis failed: {stderr}"));
    }
    Ok(VoiceSynthesisResult::new(
        config.get_active_tts_model_id().clone(),
        voice_name,
        output_path.to_string_lossy().into_owned(),
        started.elapsed().as_millis() as u64,
        VOICE_BACKEND_MACOS_SAY.to_string(),
        false,
    ))
}

/// Non-macOS fallback for built-in offline OS WAV synthesis.
///
/// # Arguments
///
/// - `&str` - Unused input text.
/// - `&VoiceConfig` - Unused configuration.
/// - `&Path` - Unused output path.
/// - `Instant` - Unused start timestamp.
///
/// # Returns
///
/// - `Result<VoiceSynthesisResult, String>` - Platform unsupported diagnostic.
#[cfg(all(not(target_arch = "wasm32"), not(target_os = "macos")))]
fn synthesize_os_to_wav(
    text: &str,
    config: &VoiceConfig,
    output_path: &Path,
    started: Instant,
) -> Result<VoiceSynthesisResult, String> {
    let _: (&str, &VoiceConfig, &Path, Instant) = (text, config, output_path, started);
    Err(ERR_VOICE_UNSUPPORTED_OS_TTS.to_string())
}

/// Synthesizes `text` to WAV using a locally installed neural TTS runner (`kokoro-tts` or `piper`).
///
/// # Arguments
///
/// - `&str` - Non-empty input text.
/// - `&VoiceConfig` - Sanitized voice configuration.
/// - `Option<&BuiltInVoiceModelSpec>` - Matched catalog entry when available.
/// - `&Path` - Destination WAV file path.
/// - `Instant` - Start timestamp for latency reporting.
///
/// # Returns
///
/// - `Result<VoiceSynthesisResult, String>` - Synthesis outcome or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
fn synthesize_local_neural_to_wav(
    text: &str,
    config: &VoiceConfig,
    spec: Option<&BuiltInVoiceModelSpec>,
    output_path: &Path,
    started: Instant,
) -> Result<VoiceSynthesisResult, String> {
    let models_dir: PathBuf = default_voice_models_dir();
    let weight_file: PathBuf = spec
        .map(|s: &BuiltInVoiceModelSpec| models_dir.join(s.get_filename()))
        .unwrap_or_else(|| models_dir.join(VOICE_FILE_KOKORO_82M));
    if !weight_file.is_file() {
        return Err(format!(
            "local neural TTS model weights not installed at {}; download it first or switch to macOS Built-in TTS",
            weight_file.display()
        ));
    }
    if command_exists_on_path(VOICE_CMD_KOKORO_TTS) {
        let output: Output = Command::new(VOICE_CMD_KOKORO_TTS)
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
            config.get_active_tts_model_id().clone(),
            config.get_tts_voice_name().clone(),
            output_path.to_string_lossy().into_owned(),
            started.elapsed().as_millis() as u64,
            VOICE_BACKEND_LOCAL_NEURAL_TTS.to_string(),
            false,
        ));
    }
    if command_exists_on_path(VOICE_CMD_PIPER) {
        let mut child: Child = Command::new(VOICE_CMD_PIPER)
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
            config.get_active_tts_model_id().clone(),
            config.get_tts_voice_name().clone(),
            output_path.to_string_lossy().into_owned(),
            started.elapsed().as_millis() as u64,
            VOICE_BACKEND_LOCAL_NEURAL_TTS.to_string(),
            false,
        ));
    }
    Err(ERR_VOICE_LOCAL_NEURAL_TTS_MISSING.to_string())
}

/// Calls an OpenAI-compatible `POST /v1/audio/speech` endpoint via `http-request` and writes the returned audio bytes to `output_path`.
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

/// Transcribes `audio_path` using macOS on-device `Speech.framework` (`SFSpeechRecognizer`).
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
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
fn transcribe_apple_speech(
    audio_path: &Path,
    config: &VoiceConfig,
    started: Instant,
) -> Result<VoiceTranscriptionResult, String> {
    let script_path: PathBuf =
        ensure_macos_swift_script(VOICE_SWIFT_STT_SCRIPT_NAME, VOICE_SWIFT_STT_SCRIPT)?;
    let lang: String = config.get_stt_language().clone();
    let output: Output = Command::new(VOICE_CMD_SWIFT)
        .arg(&script_path)
        .arg(audio_path)
        .arg(&lang)
        .output()
        .map_err(|err: io::Error| format!("launch macOS Apple Speech helper failed: {err}"))?;
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("macOS Apple Speech transcription failed: {stderr}"));
    }
    let transcript: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(VoiceTranscriptionResult::new(
        config.get_active_stt_model_id().clone(),
        lang,
        transcript,
        started.elapsed().as_millis() as u64,
        VOICE_BACKEND_APPLE_SPEECH.to_string(),
    ))
}

/// Non-macOS fallback for built-in offline OS STT transcription.
///
/// # Arguments
///
/// - `&Path` - Unused audio path.
/// - `&VoiceConfig` - Unused configuration.
/// - `Instant` - Unused start timestamp.
///
/// # Returns
///
/// - `Result<VoiceTranscriptionResult, String>` - Platform unsupported diagnostic.
#[cfg(all(not(target_arch = "wasm32"), not(target_os = "macos")))]
fn transcribe_apple_speech(
    audio_path: &Path,
    config: &VoiceConfig,
    started: Instant,
) -> Result<VoiceTranscriptionResult, String> {
    let _: (&Path, &VoiceConfig, Instant) = (audio_path, config, started);
    Err(ERR_VOICE_UNSUPPORTED_OS_STT.to_string())
}

/// Transcribes `audio_path` using local Whisper GGML weights via `whisper-cli` or `whisper-cpp`.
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
/// - `Result<VoiceTranscriptionResult, String>` - Transcribed UTF-8 text or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
fn transcribe_local_whisper(
    audio_path: &Path,
    config: &VoiceConfig,
    spec: Option<&BuiltInVoiceModelSpec>,
    models_dir: &Path,
    started: Instant,
) -> Result<VoiceTranscriptionResult, String> {
    let filename: &str = spec
        .map(|s: &BuiltInVoiceModelSpec| s.get_filename().as_str())
        .filter(|name: &&str| !name.is_empty())
        .unwrap_or(VOICE_FILE_WHISPER_TINY);
    let model_path: PathBuf = models_dir.join(filename);
    if !model_path.is_file() {
        return Err(format!(
            "local Whisper model weights not installed at {}; download it first or switch to macOS On-Device Apple Speech",
            model_path.display()
        ));
    }
    let cli_bin: &str = if command_exists_on_path(VOICE_CMD_WHISPER_CLI) {
        VOICE_CMD_WHISPER_CLI
    } else if command_exists_on_path(VOICE_CMD_WHISPER_CPP) {
        VOICE_CMD_WHISPER_CPP
    } else {
        return Err(ERR_VOICE_LOCAL_WHISPER_CLI_MISSING.to_string());
    };
    let lang: String = config.get_stt_language().clone();
    let iso_lang: &str = lang.split(['-', '_']).next().unwrap_or(VOICE_LANG_AUTO);
    let output: Output = Command::new(cli_bin)
        .arg("-m")
        .arg(&model_path)
        .arg("-f")
        .arg(audio_path)
        .arg("-l")
        .arg(iso_lang)
        .arg("-nt")
        .output()
        .map_err(|err: io::Error| format!("launch {cli_bin} failed: {err}"))?;
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("{cli_bin} transcription failed: {stderr}"));
    }
    let transcript: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(VoiceTranscriptionResult::new(
        config.get_active_stt_model_id().clone(),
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

/// Spawns non-blocking macOS audio playback of `audio_path` via `afplay`.
///
/// # Arguments
///
/// - `&Path` - Local audio file path to play.
///
/// # Returns
///
/// - `Result<Child, String>` - Tracked playback child process handle.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) fn spawn_audio_file_playback(audio_path: &Path) -> Result<Child, String> {
    Command::new(VOICE_CMD_AFPLAY)
        .arg(audio_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|err: io::Error| format!("spawn macOS afplay failed: {err}"))
}

/// Non-macOS fallback rejecting native `afplay` playback.
///
/// # Arguments
///
/// - `&Path` - Unused audio file path.
///
/// # Returns
///
/// - `Result<Child, String>` - Platform unsupported diagnostic.
#[cfg(all(not(target_arch = "wasm32"), not(target_os = "macos")))]
pub(crate) fn spawn_audio_file_playback(audio_path: &Path) -> Result<Child, String> {
    let _: &Path = audio_path;
    Err(ERR_VOICE_UNSUPPORTED_OS_TTS.to_string())
}
