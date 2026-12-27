use super::*;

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
    #[cfg(target_os = "android")]
    let is_selinux_err: bool = local_err == ERR_VOICE_ANDROID_SELINUX_WX;
    #[cfg(not(target_os = "android"))]
    let is_selinux_err: bool = false;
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
                last_err = if is_selinux_err {
                    format!("native STT fallback failed: {native_err}")
                } else {
                    format!("{last_err}; native STT fallback failed: {native_err}")
                };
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
            if is_selinux_err {
                format!("remote STT fallback failed: {remote_err}")
            } else {
                format!("{last_err}; remote STT fallback failed: {remote_err}")
            }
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
        _ => SttBackendKind::LocalCohereTranscribe,
    };
    match backend {
        SttBackendKind::LocalCohereTranscribe => {
            match transcribe_local_cohere(audio_path, &clean, spec.as_ref(), models_dir, started) {
                Ok(res) => Ok(res),
                Err(cohere_err) => fallback_stt_after_local_error(
                    audio_path,
                    &clean,
                    started,
                    fallback_base_url,
                    fallback_api_key,
                    cohere_err,
                ),
            }
        }
        SttBackendKind::BuiltInAppleSpeech | SttBackendKind::LocalOnnxModel => {
            match transcribe_local_onnx(
                audio_path,
                &clean,
                spec.as_ref(),
                models_dir,
                started,
                fallback_base_url,
                fallback_api_key,
            ) {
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
            match transcribe_local_whisper(
                audio_path,
                &clean,
                spec.as_ref(),
                models_dir,
                started,
                fallback_base_url,
                fallback_api_key,
            ) {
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

/// Parses `ffmpeg -f avfoundation -list_devices true -i ""` stderr into `(saw_audio_section, ranked_selectors)` where `ranked_selectors` contains deduplicated `":N"` audio indices ordered with physical microphones ahead of virtual/continuity sinks.
///
/// # Arguments
///
/// - `&str` - Raw stderr output produced by `ffmpeg -list_devices true`.
///
/// # Returns
///
/// - `(bool, Vec<String>)` - Whether the `AVFoundation audio devices:` section appeared, plus ranked `":N"` selectors.
#[cfg(any(test, target_os = "macos"))]
#[must_use]
pub(crate) fn parse_avfoundation_audio_device_candidates(listing: &str) -> (bool, Vec<String>) {
    let mut saw_audio_section: bool = false;
    let mut in_audio_section: bool = false;
    let mut scored: Vec<(i32, usize, String)> = Vec::new();
    for line in listing.lines() {
        let lower: String = line.to_ascii_lowercase();
        if lower.contains(VOICE_AVFOUNDATION_AUDIO_HDR) {
            saw_audio_section = true;
            in_audio_section = true;
            continue;
        }
        if lower.contains(VOICE_AVFOUNDATION_VIDEO_HDR)
            || (in_audio_section
                && ((lower.contains(VOICE_AVFOUNDATION_SECTION_PREFIX)
                    && lower.contains(VOICE_AVFOUNDATION_DEVICES_WORD))
                    || lower.contains(VOICE_AVFOUNDATION_ERR_OPEN)))
        {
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
            let selector: String = format!(":{digits}");
            if scored
                .iter()
                .any(|(_, _, existing): &(i32, usize, String)| existing == &selector)
            {
                continue;
            }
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
            let order: usize = scored.len();
            scored.push((score, order, selector));
        }
    }
    scored.sort_by(|a: &(i32, usize, String), b: &(i32, usize, String)| {
        b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1))
    });
    let selectors: Vec<String> = scored
        .into_iter()
        .map(|(_, _, selector): (i32, usize, String)| selector)
        .collect();
    (saw_audio_section, selectors)
}

/// Builds an ordered, deduplicated list of live macOS AVFoundation audio selectors (`preferred` if still live, then `":default"`, then ranked physical mics, then remaining valid indices).
///
/// # Arguments
///
/// - `Option<&str>` - Optional user-selected audio device index or selector (for example `"1"` or `":1"`).
/// - `&[String]` - Ranked live `":N"` audio selectors parsed from `ffmpeg -list_devices`.
///
/// # Returns
///
/// - `Vec<String>` - Ordered candidate selectors, or an empty vector when `discovered` is empty.
#[cfg(any(test, target_os = "macos"))]
#[must_use]
pub(crate) fn build_macos_avfoundation_candidates(
    preferred: Option<&str>,
    discovered: &[String],
) -> Vec<String> {
    if discovered.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<String> = Vec::with_capacity(discovered.len().saturating_add(1));
    if let Some(raw_pref) = preferred.map(str::trim).filter(|s: &&str| !s.is_empty()) {
        let normalized: Option<String> = if raw_pref.chars().all(|c: char| c.is_ascii_digit()) {
            Some(format!(":{raw_pref}"))
        } else if let Some(rest) = raw_pref.strip_prefix(':')
            && !rest.is_empty()
            && rest.chars().all(|c: char| c.is_ascii_digit())
        {
            Some(format!(":{rest}"))
        } else {
            None
        };
        if let Some(sel) = normalized
            && discovered.iter().any(|item: &String| item == &sel)
        {
            out.push(sel);
        }
    }
    if !out
        .iter()
        .any(|item: &String| item.as_str() == VOICE_FFMPEG_INPUT_MACOS_DEFAULT)
    {
        out.push(VOICE_FFMPEG_INPUT_MACOS_DEFAULT.to_string());
    }
    for sel in discovered.iter() {
        if !out.iter().any(|item: &String| item == sel) {
            out.push(sel.clone());
        }
    }
    out
}

/// Returns `true` when `stderr` from a macOS AVFoundation `ffmpeg` spawn indicates an input selector error worth retrying on the next live candidate.
///
/// # Arguments
///
/// - `&str` - Captured stderr or startup error string from `ffmpeg`.
///
/// # Returns
///
/// - `bool` - `true` when another AVFoundation input candidate should be tried.
#[cfg(any(test, target_os = "macos"))]
#[must_use]
pub(crate) fn is_avfoundation_retryable_input_error(stderr: &str) -> bool {
    let lower: String = stderr.to_ascii_lowercase();
    VOICE_AVFOUNDATION_RETRYABLE_PATTERNS
        .iter()
        .any(|pat: &&str| lower.contains(pat))
}

/// Formats an actionable macOS microphone diagnostic explaining how to connect a microphone and grant TCC permission alongside `detail`.
///
/// # Arguments
///
/// - `&str` - Underlying probe or `ffmpeg` stderr failure detail.
///
/// # Returns
///
/// - `String` - Human-readable diagnostic starting with [`ERR_VOICE_MACOS_NO_MIC`].
#[cfg(any(test, target_os = "macos"))]
#[must_use]
pub(crate) fn format_macos_avfoundation_failure(detail: &str) -> String {
    let trimmed: &str = detail.trim();
    if trimmed.is_empty() || trimmed.starts_with(ERR_VOICE_MACOS_NO_MIC) {
        return ERR_VOICE_MACOS_NO_MIC.to_string();
    }
    format!("{ERR_VOICE_MACOS_NO_MIC} ({trimmed})")
}

/// Probes macOS AVFoundation audio inputs via `ffmpeg -list_devices true` with a bounded timeout, accepting non-zero exit codes since `ffmpeg` exits `1` after printing devices to `stderr`.
///
/// # Arguments
///
/// - `&Path` - Resolved `ffmpeg` binary path.
///
/// # Returns
///
/// - `Result<Vec<String>, String>` - Ranked live `":N"` selectors (empty when `AVFoundation audio devices:` contains zero inputs), or an error when probing failed or timed out.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
fn probe_macos_avfoundation_audio_inputs(ffmpeg_bin: &Path) -> Result<Vec<String>, String> {
    let mut child: Child = Command::new(ffmpeg_bin)
        .arg(VOICE_FFMPEG_ARG_HIDE_BANNER)
        .arg("-f")
        .arg(VOICE_FFMPEG_FMT_MACOS)
        .arg(VOICE_FFMPEG_ARG_LIST_DEVICES)
        .arg(VOICE_FFMPEG_VAL_TRUE)
        .arg("-i")
        .arg("")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err: io::Error| format_runner_spawn_error(VOICE_CMD_FFMPEG, &err))?;
    let mut stderr_pipe: Option<ChildStderr> = child.stderr.take();
    let deadline: Instant = Instant::now() + Duration::from_millis(VOICE_FFMPEG_LIST_TIMEOUT_MS);
    let mut exited: bool = false;
    while Instant::now() < deadline {
        match child.try_wait() {
            Ok(Some(_)) => {
                exited = true;
                break;
            }
            Ok(None) => voice_sleep(Duration::from_millis(VOICE_FFMPEG_LIST_POLL_MS)),
            Err(err) => {
                let _: Result<(), io::Error> = child.kill();
                let _: Result<ExitStatus, io::Error> = child.wait();
                return Err(format!("try_wait failed: {err}"));
            }
        }
    }
    if !exited {
        let _: Result<(), io::Error> = child.kill();
        let _: Result<ExitStatus, io::Error> = child.wait();
        return Err(ERR_VOICE_MACOS_PROBE_TIMEOUT.to_string());
    }
    let mut stderr_buf: Vec<u8> = Vec::new();
    if let Some(ref mut pipe) = stderr_pipe {
        let _: Result<usize, io::Error> = pipe.read_to_end(&mut stderr_buf);
    }
    let stderr_text: String = String::from_utf8_lossy(&stderr_buf).into_owned();
    let (saw_audio_section, candidates): (bool, Vec<String>) =
        parse_avfoundation_audio_device_candidates(&stderr_text);
    if saw_audio_section || !candidates.is_empty() {
        Ok(candidates)
    } else {
        Err(stderr_text.trim().to_string())
    }
}

/// Spawns `ffmpeg` using macOS AVFoundation by probing live audio inputs and trying ranked candidates before failing with an actionable macOS microphone diagnostic.
///
/// # Arguments
///
/// - `&Path` - Resolved `ffmpeg` binary path.
/// - `Option<&str>` - Optional preferred device selector or index.
/// - `Option<&Path>` - Optional destination WAV file path (`None` streams 16 kHz mono `s16le` PCM to `pipe:1`).
///
/// # Returns
///
/// - `Result<Child, String>` - Verified running `ffmpeg` child process, or an actionable error diagnostic.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) fn spawn_macos_avfoundation_ffmpeg(
    ffmpeg_bin: &Path,
    preferred: Option<&str>,
    out_wav: Option<&Path>,
) -> Result<Child, String> {
    let discovered: Vec<String> = match probe_macos_avfoundation_audio_inputs(ffmpeg_bin) {
        Ok(list) => list,
        Err(probe_err) => return Err(format_macos_avfoundation_failure(&probe_err)),
    };
    let candidates: Vec<String> = build_macos_avfoundation_candidates(preferred, &discovered);
    if candidates.is_empty() {
        return Err(ERR_VOICE_MACOS_NO_MIC.to_string());
    }
    let overwrite_output: bool = out_wav.is_some();
    let prefix_args: Vec<&'static str> = build_ffmpeg_capture_prefix_args(overwrite_output, false);
    let mut last_err: String = String::new();
    for candidate in candidates.iter() {
        let mut cmd: Command = Command::new(ffmpeg_bin);
        let _: &mut Command = cmd
            .args(&prefix_args)
            .arg("-f")
            .arg(VOICE_FFMPEG_FMT_MACOS)
            .arg("-i")
            .arg(candidate)
            .arg("-ac")
            .arg("1")
            .arg("-ar")
            .arg(VOICE_FFMPEG_RATE_16K);
        if let Some(wav_path) = out_wav {
            let _: &mut Command = cmd
                .arg("-acodec")
                .arg(VOICE_FFMPEG_CODEC_PCM16)
                .arg(wav_path)
                .stdin(Stdio::piped())
                .stdout(Stdio::null());
        } else {
            let _: &mut Command = cmd
                .arg("-f")
                .arg(VOICE_FFMPEG_VAL_S16LE)
                .arg(VOICE_FFMPEG_VAL_PIPE1)
                .stdin(Stdio::null())
                .stdout(Stdio::piped());
        }
        match cmd.stderr(Stdio::piped()).spawn() {
            Ok(mut child) => match verify_recorder_child_started(&mut child) {
                Ok(()) => return Ok(child),
                Err(err) => {
                    last_err = format!("ffmpeg ({VOICE_FFMPEG_FMT_MACOS} {candidate}): {err}");
                    if is_avfoundation_retryable_input_error(&err) {
                        continue;
                    }
                    break;
                }
            },
            Err(err) => {
                return Err(format_runner_spawn_error(VOICE_CMD_FFMPEG, &err));
            }
        }
    }
    Err(format_macos_avfoundation_failure(&last_err))
}

/// Parses `ffmpeg -hide_banner -list_devices true -f dshow -i dummy` stderr output into deduplicated Windows DirectShow `"audio=<DeviceName>"` selectors.
///
/// # Arguments
///
/// - `&str` - Captured stderr output from `ffmpeg -f dshow -list_devices true -i dummy`.
///
/// # Returns
///
/// - `Vec<String>` - Ordered deduplicated DirectShow `"audio=..."` input selectors.
#[cfg(any(test, target_os = "windows"))]
#[must_use]
pub(crate) fn parse_dshow_audio_device_candidates(listing: &str) -> Vec<String> {
    let mut in_audio_section: bool = false;
    let mut out: Vec<String> = Vec::new();
    for line in listing.lines() {
        let lower: String = line.to_ascii_lowercase();
        if lower.contains(VOICE_DSHOW_AUDIO_HDR) {
            in_audio_section = true;
            continue;
        }
        if lower.contains(VOICE_DSHOW_VIDEO_HDR) {
            in_audio_section = false;
            continue;
        }
        let tagged_audio: bool = lower.contains(VOICE_DSHOW_AUDIO_TAG);
        if !in_audio_section && !tagged_audio {
            continue;
        }
        let Some(first_quote) = line.find('"') else {
            continue;
        };
        let rest: &str = &line[first_quote + 1..];
        let Some(second_quote) = rest.find('"') else {
            continue;
        };
        let dev_name: &str = rest[..second_quote].trim();
        if dev_name.is_empty() || dev_name.starts_with('@') {
            continue;
        }
        let selector: String = format!("{VOICE_DSHOW_INPUT_PREFIX}{dev_name}");
        if !out.iter().any(|existing: &String| existing == &selector) {
            out.push(selector);
        }
    }
    out
}

/// Probes live Windows DirectShow audio capture devices via `ffmpeg -list_devices true -f dshow -i dummy`.
///
/// # Arguments
///
/// - `&Path` - Resolved `ffmpeg` binary path.
///
/// # Returns
///
/// - `Result<Vec<String>, String>` - Enumerated `"audio=..."` selectors or diagnostic error.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
fn probe_windows_dshow_audio_inputs(ffmpeg_bin: &Path) -> Result<Vec<String>, String> {
    let mut child: Child = Command::new(ffmpeg_bin)
        .arg(VOICE_FFMPEG_ARG_HIDE_BANNER)
        .arg(VOICE_FFMPEG_ARG_LIST_DEVICES)
        .arg(VOICE_FFMPEG_VAL_TRUE)
        .arg("-f")
        .arg(VOICE_FFMPEG_FMT_WIN)
        .arg("-i")
        .arg(VOICE_DSHOW_DUMMY_INPUT)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err: io::Error| format_runner_spawn_error(VOICE_CMD_FFMPEG, &err))?;
    let mut stderr_pipe: Option<ChildStderr> = child.stderr.take();
    let deadline: Instant = Instant::now() + Duration::from_millis(VOICE_FFMPEG_LIST_TIMEOUT_MS);
    let mut exited: bool = false;
    while Instant::now() < deadline {
        match child.try_wait() {
            Ok(Some(_)) => {
                exited = true;
                break;
            }
            Ok(None) => voice_sleep(Duration::from_millis(VOICE_FFMPEG_LIST_POLL_MS)),
            Err(err) => {
                let _: Result<(), io::Error> = child.kill();
                let _: Result<ExitStatus, io::Error> = child.wait();
                return Err(format!("try_wait failed: {err}"));
            }
        }
    }
    if !exited {
        let _: Result<(), io::Error> = child.kill();
        let _: Result<ExitStatus, io::Error> = child.wait();
        return Err(ERR_VOICE_WINDOWS_NO_MIC.to_string());
    }
    let mut stderr_buf: Vec<u8> = Vec::new();
    if let Some(ref mut pipe) = stderr_pipe {
        let _: Result<usize, io::Error> = pipe.read_to_end(&mut stderr_buf);
    }
    let stderr_text: String = String::from_utf8_lossy(&stderr_buf).into_owned();
    let candidates: Vec<String> = parse_dshow_audio_device_candidates(&stderr_text);
    if candidates.is_empty() {
        Err(ERR_VOICE_WINDOWS_NO_MIC.to_string())
    } else {
        Ok(candidates)
    }
}

/// Spawns `ffmpeg` on Windows using live DirectShow audio device enumeration instead of the unsupported `audio=default` alias.
///
/// # Arguments
///
/// - `&Path` - Resolved `ffmpeg` binary path.
/// - `Option<&Path>` - Optional destination WAV file path (`None` streams 16 kHz mono `s16le` PCM to `pipe:1`).
///
/// # Returns
///
/// - `Result<Child, String>` - Verified running `ffmpeg` child process or actionable error diagnostic.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) fn spawn_windows_dshow_ffmpeg(
    ffmpeg_bin: &Path,
    out_wav: Option<&Path>,
) -> Result<Child, String> {
    let candidates: Vec<String> = probe_windows_dshow_audio_inputs(ffmpeg_bin)?;
    let overwrite_output: bool = out_wav.is_some();
    let prefix_args: Vec<&'static str> = build_ffmpeg_capture_prefix_args(overwrite_output, true);
    let mut last_err: String = String::new();
    for candidate in candidates.iter() {
        let mut cmd: Command = Command::new(ffmpeg_bin);
        let _: &mut Command = cmd
            .args(&prefix_args)
            .arg("-f")
            .arg(VOICE_FFMPEG_FMT_WIN)
            .arg("-i")
            .arg(candidate)
            .arg("-ac")
            .arg("1")
            .arg("-ar")
            .arg(VOICE_FFMPEG_RATE_16K);
        if let Some(wav_path) = out_wav {
            let _: &mut Command = cmd
                .arg("-acodec")
                .arg(VOICE_FFMPEG_CODEC_PCM16)
                .arg(wav_path)
                .stdin(Stdio::piped())
                .stdout(Stdio::null());
        } else {
            let _: &mut Command = cmd
                .arg("-f")
                .arg(VOICE_FFMPEG_VAL_S16LE)
                .arg(VOICE_FFMPEG_VAL_PIPE1)
                .stdin(Stdio::null())
                .stdout(Stdio::piped());
        }
        match cmd.stderr(Stdio::piped()).spawn() {
            Ok(mut child) => match verify_recorder_child_started(&mut child) {
                Ok(()) => return Ok(child),
                Err(err) => {
                    last_err = format!("ffmpeg ({VOICE_FFMPEG_FMT_WIN} {candidate}): {err}");
                }
            },
            Err(err) => {
                return Err(format_runner_spawn_error(VOICE_CMD_FFMPEG, &err));
            }
        }
    }
    if last_err.is_empty() {
        Err(ERR_VOICE_WINDOWS_NO_MIC.to_string())
    } else {
        Err(last_err)
    }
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
    voice_sleep(Duration::from_millis(VOICE_RECORDER_STARTUP_VERIFY_MS));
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
        Err(err) => {
            let _: Result<(), io::Error> = child.kill();
            let _: Result<ExitStatus, io::Error> = child.wait();
            Err(format!("try_wait failed: {err}"))
        }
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
        return Err(ERR_VOICE_OS_TTS_UNAVAILABLE.to_string());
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

/// Transcribes `audio_path` locally in-process using the built-in pure-Rust Cohere Transcribe 2.0 Nano engine (zero external binaries across macOS, iOS, Android, Windows, and Linux).
///
/// # Arguments
///
/// - `&Path` - Source WAV audio file path.
/// - `&VoiceConfig` - Sanitized voice configuration providing active model ID and language hint.
/// - `Option<&BuiltInVoiceModelSpec>` - Matched catalog specification when available.
/// - `&Path` - Root local voice models directory.
/// - `Instant` - Start timestamp for latency reporting.
///
/// # Returns
///
/// - `Result<VoiceTranscriptionResult, String>` - Decoded UTF-8 transcript and elapsed timing, or actionable diagnostic.
#[cfg(not(target_arch = "wasm32"))]
fn transcribe_local_cohere(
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
                .join(VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO)
                .join(VOICE_FILE_COHERE_NANO_Q4)
        });
    if !model_path.is_file() {
        let dl_hint: &str = spec
            .map(|s: &BuiltInVoiceModelSpec| s.get_download_url().as_str())
            .unwrap_or(VOICE_URL_COHERE_NANO_Q4);
        return Err(format!(
            "built-in Cohere Transcribe STT model `{model_id}` weights not installed at {}; click Download in Voice Studio (source: {dl_hint})",
            model_path.display()
        ));
    }
    let stt_opts: LocalSttOptions =
        LocalSttOptions::new(config.get_stt_language().clone(), SttTranscriptStyle::Clean);
    let transcript: String =
        LocalSttModel::transcribe_wav_file(&model_path, audio_path, &stt_opts)?;
    Ok(VoiceTranscriptionResult::new(
        model_id.to_string(),
        config.get_stt_language().clone(),
        transcript,
        started.elapsed().as_millis() as u64,
        VOICE_BACKEND_LOCAL_COHERE_STT.to_string(),
    ))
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
/// - `Option<&str>` - Optional fallback OpenAI-compatible API base URL.
/// - `Option<&str>` - Optional fallback OpenAI-compatible API key.
///
/// # Returns
///
/// - `Result<VoiceTranscriptionResult, String>` - Transcribed UTF-8 text or actionable diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn transcribe_local_onnx(
    audio_path: &Path,
    config: &VoiceConfig,
    spec: Option<&BuiltInVoiceModelSpec>,
    models_dir: &Path,
    started: Instant,
    fallback_base_url: Option<&str>,
    fallback_api_key: Option<&str>,
) -> Result<VoiceTranscriptionResult, String> {
    let _: (Option<&str>, Option<&str>) = (fallback_base_url, fallback_api_key);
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
        if !resolve_voice_api_key_with_fallback(config, fallback_api_key).is_empty() {
            return transcribe_openai_audio_with_fallback(
                audio_path,
                config,
                started,
                fallback_base_url,
                fallback_api_key,
            );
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
        if !resolve_voice_api_key_with_fallback(config, fallback_api_key).is_empty() {
            return transcribe_openai_audio_with_fallback(
                audio_path,
                config,
                started,
                fallback_base_url,
                fallback_api_key,
            );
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
                && !resolve_voice_api_key_with_fallback(config, fallback_api_key).is_empty()
            {
                return transcribe_openai_audio_with_fallback(
                    audio_path,
                    config,
                    started,
                    fallback_base_url,
                    fallback_api_key,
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
/// - `Option<&str>` - Optional fallback OpenAI-compatible API base URL.
/// - `Option<&str>` - Optional fallback OpenAI-compatible API key.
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
    fallback_base_url: Option<&str>,
    fallback_api_key: Option<&str>,
) -> Result<VoiceTranscriptionResult, String> {
    let _: (Option<&str>, Option<&str>) = (fallback_base_url, fallback_api_key);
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
        if !resolve_voice_api_key_with_fallback(config, fallback_api_key).is_empty() {
            return transcribe_openai_audio_with_fallback(
                audio_path,
                config,
                started,
                fallback_base_url,
                fallback_api_key,
            );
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
        if !resolve_voice_api_key_with_fallback(config, fallback_api_key).is_empty() {
            return transcribe_openai_audio_with_fallback(
                audio_path,
                config,
                started,
                fallback_base_url,
                fallback_api_key,
            );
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
                && !resolve_voice_api_key_with_fallback(config, fallback_api_key).is_empty()
            {
                return transcribe_openai_audio_with_fallback(
                    audio_path,
                    config,
                    started,
                    fallback_base_url,
                    fallback_api_key,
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
        match spawn_macos_avfoundation_ffmpeg(&ffmpeg_bin, None, Some(out_wav)) {
            Ok(child) => return Ok((child, VOICE_RECORDER_KIND_FFMPEG)),
            Err(err) => {
                last_failure = Some(err);
            }
        }
        #[cfg(target_os = "windows")]
        match spawn_windows_dshow_ffmpeg(&ffmpeg_bin, Some(out_wav)) {
            Ok(child) => return Ok((child, VOICE_RECORDER_KIND_FFMPEG)),
            Err(err) => {
                last_failure = Some(err);
            }
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            #[cfg(target_os = "linux")]
            let (fmt, input): (&str, String) =
                (VOICE_FFMPEG_FMT_LINUX, VOICE_FFMPEG_INPUT_LINUX.to_string());
            #[cfg(not(target_os = "linux"))]
            let (fmt, input): (&str, String) = (
                VOICE_FFMPEG_FMT_FALLBACK,
                VOICE_FFMPEG_INPUT_FALLBACK.to_string(),
            );
            let prefix_args: Vec<&'static str> = build_ffmpeg_capture_prefix_args(true, true);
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
        let is_sensevoice: bool = spec.as_ref().is_none_or(|s: &BuiltInVoiceModelSpec| {
            s.get_backend() == VoiceBackendKind::Stt(SttBackendKind::LocalOnnxModel)
        });
        let model_path: PathBuf = spec
            .as_ref()
            .map(|s: &BuiltInVoiceModelSpec| resolve_voice_model_path(models_dir, s))
            .unwrap_or_else(|| {
                models_dir
                    .join(VOICE_MODEL_ID_SENSEVOICE_SMALL)
                    .join(VOICE_FILE_SENSEVOICE_SMALL)
            });
        if is_sensevoice && model_path.is_file() {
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
        #[cfg(target_os = "macos")]
        if detail.starts_with(ERR_VOICE_MACOS_NO_MIC) {
            return Err(format!("microphone capture unavailable: {detail}"));
        }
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
        Err(ERR_VOICE_IOS_MIC_UNAVAILABLE.to_string())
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
        match spawn_macos_avfoundation_ffmpeg(&ffmpeg_bin, None, None) {
            Ok(child) => return Ok(child),
            Err(err) => {
                last_failure = Some(err);
            }
        }
        #[cfg(target_os = "windows")]
        match spawn_windows_dshow_ffmpeg(&ffmpeg_bin, None) {
            Ok(child) => return Ok(child),
            Err(err) => {
                last_failure = Some(err);
            }
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            #[cfg(target_os = "linux")]
            let (fmt, input): (&str, String) =
                (VOICE_FFMPEG_FMT_LINUX, VOICE_FFMPEG_INPUT_LINUX.to_string());
            #[cfg(not(target_os = "linux"))]
            let (fmt, input): (&str, String) = (
                VOICE_FFMPEG_FMT_FALLBACK,
                VOICE_FFMPEG_INPUT_FALLBACK.to_string(),
            );
            let prefix_args: Vec<&'static str> = build_ffmpeg_capture_prefix_args(false, true);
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
        Err(ERR_VOICE_IOS_MIC_UNAVAILABLE.to_string())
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
        Err(format!(
            "{ERR_VOICE_IOS_AUDIO_PLAYBACK} ({})",
            audio_path.display()
        ))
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

/// Registers pluggable native live 16 kHz mono PCM microphone capture hooks (`AVAudioEngine` on iOS / `AudioRecord` on Android).
///
/// # Arguments
///
/// - `Option<NativeMicPcmStartHook>` - Optional callback starting live PCM capture.
/// - `Option<NativeMicPcmReadHook>` - Optional callback reading up to `max_samples` live PCM samples.
/// - `Option<NativeMicPcmStopHook>` - Optional callback stopping live PCM capture.
pub(crate) fn register_native_mic_pcm_hooks(
    start_hook: Option<NativeMicPcmStartHook>,
    read_hook: Option<NativeMicPcmReadHook>,
    stop_hook: Option<NativeMicPcmStopHook>,
) {
    let lock: &RwLock<NativeVoiceBridgeHooks> =
        NATIVE_VOICE_BRIDGE_HOOKS.get_or_init(|| RwLock::new(NativeVoiceBridgeHooks::default()));
    if let Some(mut guard) = try_safe_rwlock_write(lock) {
        guard.mic_pcm_start_hook = start_hook;
        guard.mic_pcm_read_hook = read_hook;
        guard.mic_pcm_stop_hook = stop_hook;
    }
}

/// Returns `true` when complete native live PCM microphone capture hooks (`start` + `read`) are registered.
///
/// # Returns
///
/// - `bool` - `true` when native live PCM capture is available.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn has_native_mic_pcm_hook() -> bool {
    NATIVE_VOICE_BRIDGE_HOOKS
        .get()
        .and_then(|lock: &RwLock<NativeVoiceBridgeHooks>| lock.try_read().ok())
        .is_some_and(|guard: RwLockReadGuard<'_, NativeVoiceBridgeHooks>| {
            guard.mic_pcm_start_hook.is_some() && guard.mic_pcm_read_hook.is_some()
        })
}

/// Starts native live PCM microphone capture via the registered host hook.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` when capture started or diagnostic error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn invoke_native_mic_pcm_start_hook() -> Result<(), String> {
    let Some(hook) = NATIVE_VOICE_BRIDGE_HOOKS
        .get()
        .and_then(|lock: &RwLock<NativeVoiceBridgeHooks>| lock.try_read().ok())
        .and_then(|guard: RwLockReadGuard<'_, NativeVoiceBridgeHooks>| {
            guard.mic_pcm_start_hook.clone()
        })
    else {
        return Err(ERR_VOICE_NATIVE_PCM_HOOK_MISSING.to_string());
    };
    hook()
}

/// Reads one frame of up to `max_samples` live 16 kHz mono signed-16-bit PCM samples from the registered host hook.
///
/// # Arguments
///
/// - `usize` - Maximum number of 16-bit PCM samples requested.
///
/// # Returns
///
/// - `Result<Vec<i16>, String>` - Decoded PCM samples or diagnostic error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn invoke_native_mic_pcm_read_hook(max_samples: usize) -> Result<Vec<i16>, String> {
    let Some(hook) = NATIVE_VOICE_BRIDGE_HOOKS
        .get()
        .and_then(|lock: &RwLock<NativeVoiceBridgeHooks>| lock.try_read().ok())
        .and_then(|guard: RwLockReadGuard<'_, NativeVoiceBridgeHooks>| {
            guard.mic_pcm_read_hook.clone()
        })
    else {
        return Err(ERR_VOICE_NATIVE_PCM_HOOK_MISSING.to_string());
    };
    hook(max_samples)
}

/// Stops native live PCM microphone capture via the registered host hook if installed.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn invoke_native_mic_pcm_stop_hook() {
    let hook_opt: Option<NativeMicPcmStopHook> = NATIVE_VOICE_BRIDGE_HOOKS
        .get()
        .and_then(|lock: &RwLock<NativeVoiceBridgeHooks>| lock.try_read().ok())
        .and_then(|guard: RwLockReadGuard<'_, NativeVoiceBridgeHooks>| {
            guard.mic_pcm_stop_hook.clone()
        });
    if let Some(hook) = hook_opt {
        hook();
    }
}
