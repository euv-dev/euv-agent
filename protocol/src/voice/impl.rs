use super::*;

/// Inherent implementation of [`VoiceModelKind`].
impl VoiceModelKind {
    /// Returns the canonical lowercase string label for this model direction.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"tts"` or `"stt"`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tts => VOICE_KIND_LABEL_TTS,
            Self::Stt => VOICE_KIND_LABEL_STT,
        }
    }
}

/// Inherent implementation of [`TtsBackendKind`].
impl TtsBackendKind {
    /// Returns the canonical backend label for this TTS strategy.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Stable backend identifier string.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BuiltInOs => VOICE_BACKEND_LABEL_BUILTIN_OS,
            Self::LocalNeuralModel => VOICE_BACKEND_LABEL_LOCAL_NEURAL,
            Self::OpenAiCompatible => VOICE_BACKEND_LABEL_OPENAI_COMPAT,
        }
    }
}

/// Inherent implementation of [`SttBackendKind`].
impl SttBackendKind {
    /// Returns the canonical backend label for this STT strategy.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Stable backend identifier string.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LocalCohereTranscribe => VOICE_BACKEND_LABEL_LOCAL_COHERE,
            Self::BuiltInAppleSpeech => VOICE_BACKEND_LABEL_APPLE_SPEECH,
            Self::LocalOnnxModel => VOICE_BACKEND_LABEL_LOCAL_ONNX,
            Self::LocalWhisperModel => VOICE_BACKEND_LABEL_LOCAL_WHISPER,
            Self::OpenAiCompatible => VOICE_BACKEND_LABEL_OPENAI_COMPAT,
        }
    }
}

/// Inherent implementation of [`VoiceBackendKind`].
impl VoiceBackendKind {
    /// Returns the canonical backend label for this unified backend tag.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Stable backend identifier string.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tts(kind) => kind.as_str(),
            Self::Stt(kind) => kind.as_str(),
        }
    }
}

/// Inherent implementation of [`VoiceCallState`].
impl VoiceCallState {
    /// Returns the canonical lowercase wire identifier for this voice call state.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Snake-case state identifier.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Inactive => VOICE_CALL_STATE_INACTIVE,
            Self::Connecting => VOICE_CALL_STATE_CONNECTING,
            Self::Listening => VOICE_CALL_STATE_LISTENING,
            Self::Transcribing => VOICE_CALL_STATE_TRANSCRIBING,
            Self::Thinking => VOICE_CALL_STATE_THINKING,
            Self::Speaking => VOICE_CALL_STATE_SPEAKING,
            Self::Muted => VOICE_CALL_STATE_MUTED,
            Self::Error => VOICE_CALL_STATE_ERROR,
        }
    }

    /// Returns the human-readable badge title displayed in the Voice Call UI header.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Concise status badge text.
    #[must_use]
    pub fn display_label(self) -> &'static str {
        match self {
            Self::Inactive => VOICE_CALL_DISPLAY_INACTIVE,
            Self::Connecting => VOICE_CALL_DISPLAY_CONNECTING,
            Self::Listening => VOICE_CALL_DISPLAY_LISTENING,
            Self::Transcribing => VOICE_CALL_DISPLAY_TRANSCRIBING,
            Self::Thinking => VOICE_CALL_DISPLAY_THINKING,
            Self::Speaking => VOICE_CALL_DISPLAY_SPEAKING,
            Self::Muted => VOICE_CALL_DISPLAY_MUTED,
            Self::Error => VOICE_CALL_DISPLAY_ERROR,
        }
    }

    /// Returns `true` while a voice call overlay/session is live (anything except `Inactive`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the call is active.
    #[must_use]
    pub fn is_active(self) -> bool {
        !matches!(self, Self::Inactive)
    }
}

impl VoiceEndpointingMode {
    /// Returns the trailing silence timeout in milliseconds for this endpointing profile.
    ///
    /// # Returns
    ///
    /// - `u64` - Silence duration in milliseconds (`280`, `420`, or `700`).
    #[must_use]
    pub fn silence_timeout_ms(self) -> u64 {
        match self {
            Self::Turbo => VOICE_ENDPOINTING_TURBO_MS,
            Self::Balanced => VOICE_ENDPOINTING_BALANCED_MS,
            Self::Relaxed => VOICE_ENDPOINTING_RELAXED_MS,
        }
    }

    /// Returns the canonical lowercase string label for this endpointing profile.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"turbo"`, `"balanced"`, or `"relaxed"`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Turbo => VOICE_ENDPOINTING_LABEL_TURBO,
            Self::Balanced => VOICE_ENDPOINTING_LABEL_BALANCED,
            Self::Relaxed => VOICE_ENDPOINTING_LABEL_RELAXED,
        }
    }

    /// Returns the human-readable segmented pill label shown in the Voice Call HUD.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"Turbo"`, `"Balanced"`, or `"Relaxed"`.
    #[must_use]
    pub fn display_label(self) -> &'static str {
        match self {
            Self::Turbo => VOICE_ENDPOINTING_DISPLAY_TURBO,
            Self::Balanced => VOICE_ENDPOINTING_DISPLAY_BALANCED,
            Self::Relaxed => VOICE_ENDPOINTING_DISPLAY_RELAXED,
        }
    }

    /// Maps a segmented control index (`0..=2`) to its corresponding [`VoiceEndpointingMode`].
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based segmented control index.
    ///
    /// # Returns
    ///
    /// - `Self` - Matching endpointing profile (defaults to `Turbo` for unknown indices).
    #[must_use]
    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::Balanced,
            2 => Self::Relaxed,
            _ => Self::Turbo,
        }
    }

    /// Converts this endpointing profile to its zero-based segmented control index (`0..=2`).
    ///
    /// # Returns
    ///
    /// - `usize` - `0` for `Turbo`, `1` for `Balanced`, `2` for `Relaxed`.
    #[must_use]
    pub fn to_index(self) -> usize {
        match self {
            Self::Turbo => 0,
            Self::Balanced => 1,
            Self::Relaxed => 2,
        }
    }
}

/// Default construction for [`VoiceConfig`].
impl Default for VoiceConfig {
    /// Returns the default cross-platform open-source local Taiwanese female TTS (`breeze2-vits-zh-tw`) and built-in pure-Rust Cohere Transcribe 2.0 Nano STT (`cohere-transcribe-2.0-nano`) configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Default open-source voice configuration.
    fn default() -> Self {
        Self {
            active_tts_model_id: VOICE_MODEL_ID_BREEZE2_TW.to_string(),
            active_stt_model_id: VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO.to_string(),
            tts_voice_name: VOICE_DEFAULT_TW_VOICE.to_string(),
            tts_rate: VOICE_TTS_RATE_DEFAULT,
            stt_language: VOICE_DEFAULT_STT_LANGUAGE.to_string(),
            auto_speak_replies: false,
            auto_submit_dictation: false,
            api_base_url: VOICE_DEFAULT_API_BASE_URL.to_string(),
            api_key: String::new(),
            api_tts_model: VOICE_DEFAULT_API_TTS_MODEL.to_string(),
            api_stt_model: VOICE_DEFAULT_API_STT_MODEL.to_string(),
        }
    }
}

/// Inherent implementation of [`VoiceConfig`].
impl VoiceConfig {
    /// Returns a sanitized copy with finite clamped `tts_rate` (`0.5..=2.0`) and automatic migration of legacy OS model IDs to cross-platform open-source local models.
    ///
    /// # Returns
    ///
    /// - `Self` - Validated voice configuration ready for persistence and runtime execution.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        let raw_tts: &str = self.get_active_tts_model_id().trim();
        let active_tts: String = match raw_tts {
            "" | VOICE_MODEL_ID_OS_TTS_ZH | VOICE_MODEL_ID_OS_TTS_EN => {
                VOICE_MODEL_ID_BREEZE2_TW.to_string()
            }
            VOICE_MODEL_ID_KOKORO_82M => VOICE_MODEL_ID_KOKORO_V1.to_string(),
            other => other.to_string(),
        };
        let raw_stt: &str = self.get_active_stt_model_id().trim();
        let active_stt: String = match raw_stt {
            "" | VOICE_MODEL_ID_APPLE_STT | VOICE_MODEL_ID_SENSEVOICE_SMALL => {
                VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO.to_string()
            }
            VOICE_LEGACY_WHISPER_TINY => VOICE_MODEL_ID_WHISPER_TINY.to_string(),
            VOICE_LEGACY_WHISPER_BASE => VOICE_MODEL_ID_WHISPER_BASE.to_string(),
            VOICE_LEGACY_WHISPER_SMALL => VOICE_MODEL_ID_WHISPER_SMALL.to_string(),
            other => other.to_string(),
        };
        let voice_name: String = self.get_tts_voice_name().trim().to_string();
        let raw_rate: f32 = self.get_tts_rate();
        let clamped_rate: f32 = if raw_rate.is_finite() {
            raw_rate.clamp(VOICE_TTS_RATE_MIN, VOICE_TTS_RATE_MAX)
        } else {
            VOICE_TTS_RATE_DEFAULT
        };
        let lang: String = self.get_stt_language().trim().to_string();
        let base_url: String = self.get_api_base_url().trim().to_string();
        let api_key: String = self.get_api_key().trim().to_string();
        let api_tts: String = self.get_api_tts_model().trim().to_string();
        let api_stt: String = self.get_api_stt_model().trim().to_string();
        Self {
            active_tts_model_id: active_tts,
            active_stt_model_id: active_stt,
            tts_voice_name: voice_name,
            tts_rate: clamped_rate,
            stt_language: if lang.is_empty() {
                VOICE_DEFAULT_STT_LANGUAGE.to_string()
            } else {
                lang
            },
            auto_speak_replies: self.get_auto_speak_replies(),
            auto_submit_dictation: self.get_auto_submit_dictation(),
            api_base_url: if base_url.is_empty() {
                VOICE_DEFAULT_API_BASE_URL.to_string()
            } else {
                base_url
            },
            api_key,
            api_tts_model: if api_tts.is_empty() {
                VOICE_DEFAULT_API_TTS_MODEL.to_string()
            } else {
                api_tts
            },
            api_stt_model: if api_stt.is_empty() {
                VOICE_DEFAULT_API_STT_MODEL.to_string()
            } else {
                api_stt
            },
        }
    }
}

/// Inherent implementation of [`VoiceEngineStatus`].
impl VoiceEngineStatus {
    /// Returns the most recent runtime error message without panicking when absent.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Last recorded error diagnostic, if any.
    #[must_use]
    pub fn last_error_ref(&self) -> Option<&str> {
        let Self { last_error, .. } = self;
        last_error.as_deref()
    }
}

/// Default construction for [`VoiceCallSnapshot`].
impl Default for VoiceCallSnapshot {
    /// Creates an inactive call snapshot with 24 zeroed waveform bars and open-source default model labels.
    ///
    /// # Returns
    ///
    /// - `Self` - Default inactive call snapshot.
    fn default() -> Self {
        Self {
            state: VoiceCallState::Inactive,
            elapsed_secs: 0,
            muted: false,
            active_stt_model: VOICE_MODEL_ID_COHERE_TRANSCRIBE_NANO.to_string(),
            active_tts_model: VOICE_MODEL_ID_BREEZE2_TW.to_string(),
            user_transcript: String::new(),
            ai_transcript: String::new(),
            waveform_bars: vec![0.0; VOICE_CALL_WAVEFORM_BARS],
            energy_level: 0.0,
            queued_tts_sentences: 0,
            models_ready: false,
            status_hint: String::new(),
            last_stt_ms: 0,
            last_llm_ttft_ms: 0,
            last_tts_first_audio_ms: 0,
            last_turn_ttfa_ms: 0,
            cache_hits: 0,
            pipeline_mode_label: VOICE_PIPELINE_LABEL_PREFETCH.to_string(),
            endpointing_mode: VoiceEndpointingMode::Turbo,
            auto_barge_in: true,
            earcon_enabled: true,
            interim_transcript: String::new(),
        }
    }
}
