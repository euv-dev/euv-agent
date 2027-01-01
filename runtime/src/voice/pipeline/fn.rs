use super::*;

/// Sleeps for `dur`, awaiting `tokio::time::sleep` via `block_in_place` inside a multi-threaded Tokio runtime and falling back to blocking `sleep` otherwise.
///
/// # Arguments
///
/// - `Duration` - Duration to sleep.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn voice_sleep(dur: Duration) {
    if let Ok(handle) = Handle::try_current()
        && handle.runtime_flavor() == RuntimeFlavor::MultiThread
    {
        block_in_place(|| handle.block_on(time::sleep(dur)));
        return;
    }
    sleep(dur);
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
    let eff_sr: f32 = (sr_f / (step as f32)).max(4_000.0);
    let nyquist: f32 = eff_sr * 0.48;
    let mut coeffs: [f32; VOICE_AUDIO_METER_BANDS] = [0.0; VOICE_AUDIO_METER_BANDS];
    for (band_idx, &center_hz) in VOICE_METER_BAND_CENTERS_HZ.iter().enumerate() {
        let freq: f32 = center_hz.min(nyquist);
        let omega: f32 = 2.0 * PI * freq / eff_sr;
        coeffs[band_idx] = 2.0 * omega.cos();
    }
    let mut sq_sum: f64 = 0.0;
    let mut used: usize = 0;
    let mut s_prev: [f32; VOICE_AUDIO_METER_BANDS] = [0.0; VOICE_AUDIO_METER_BANDS];
    let mut s_prev2: [f32; VOICE_AUDIO_METER_BANDS] = [0.0; VOICE_AUDIO_METER_BANDS];
    for &sample in pcm_i16.iter().step_by(step) {
        let norm: f64 = f64::from(sample) * f64::from(inv_max);
        sq_sum += norm * norm;
        used += 1;
        let x: f32 = f32::from(sample) * inv_max;
        for band_idx in 0..VOICE_AUDIO_METER_BANDS {
            let s_cur: f32 = x + coeffs[band_idx] * s_prev[band_idx] - s_prev2[band_idx];
            s_prev2[band_idx] = s_prev[band_idx];
            s_prev[band_idx] = s_cur;
        }
    }
    let rms_raw: f32 = (sq_sum / (used.max(1) as f64)).sqrt() as f32;
    let rms: f32 = safe_clamp_f32(rms_raw * 1.85, 0.0, 1.0);
    let mut bands: [f32; VOICE_AUDIO_METER_BANDS] = [0.0; VOICE_AUDIO_METER_BANDS];
    let n_f: f32 = used.max(1) as f32;
    for band_idx in 0..VOICE_AUDIO_METER_BANDS {
        let sp: f32 = s_prev[band_idx];
        let sp2: f32 = s_prev2[band_idx];
        let power: f32 = (sp2 * sp2 + sp * sp - coeffs[band_idx] * sp * sp2).max(0.0);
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
        if query_hook.is_none() && set_hook.is_none() {
            guard.query_hook = None;
            guard.set_hook = None;
        } else {
            if query_hook.is_some() {
                guard.query_hook = query_hook;
            }
            if set_hook.is_some() {
                guard.set_hook = set_hook;
            }
        }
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
            #[cfg(target_os = "windows")]
            {
                if let Some(ps_bin) = resolve_voice_runner_binary(&[VOICE_CMD_POWERSHELL])
                    && let Ok(output) = Command::new(&ps_bin)
                        .arg(VOICE_PS_ARG_NO_PROFILE)
                        .arg(VOICE_PS_ARG_COMMAND)
                        .arg(VOICE_PS_DEFAULT_AUDIO_PROBE)
                        .stdin(Stdio::null())
                        .stderr(Stdio::null())
                        .output()
                    && output.status.success()
                {
                    let text: Cow<'_, str> = String::from_utf8_lossy(&output.stdout);
                    let mut best: AudioOutputRoute = AudioOutputRoute::Speaker;
                    for line in text.lines() {
                        let candidate: AudioOutputRoute = classify_audio_output_device_name(line);
                        if candidate == AudioOutputRoute::Bluetooth {
                            best = AudioOutputRoute::Bluetooth;
                            break;
                        }
                        if candidate == AudioOutputRoute::Headphones {
                            best = AudioOutputRoute::Headphones;
                        }
                    }
                    AUDIO_ROUTE_CACHED.store(best.to_u8(), Ordering::Release);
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
