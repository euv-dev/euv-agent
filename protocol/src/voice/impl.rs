use super::*;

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

impl SttBackendKind {
    /// Returns the canonical backend label for this STT strategy.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Stable backend identifier string.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BuiltInAppleSpeech => VOICE_BACKEND_LABEL_APPLE_SPEECH,
            Self::LocalWhisperModel => VOICE_BACKEND_LABEL_LOCAL_WHISPER,
            Self::OpenAiCompatible => VOICE_BACKEND_LABEL_OPENAI_COMPAT,
        }
    }
}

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

impl Default for VoiceConfig {
    /// Returns the default local macOS TTS and STT configuration with zero API key required.
    ///
    /// # Returns
    ///
    /// - `Self` - Default voice configuration.
    fn default() -> Self {
        Self {
            active_tts_model_id: VOICE_MODEL_ID_OS_TTS_ZH.to_string(),
            active_stt_model_id: VOICE_MODEL_ID_APPLE_STT.to_string(),
            tts_voice_name: String::new(),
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

impl VoiceConfig {
    /// Returns a sanitized copy with finite clamped `tts_rate` (`0.5..=2.0`) and safe defaults for blank identifiers.
    ///
    /// # Returns
    ///
    /// - `Self` - Validated voice configuration ready for persistence and runtime execution.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        let active_tts: String = self.get_active_tts_model_id().trim().to_string();
        let active_stt: String = self.get_active_stt_model_id().trim().to_string();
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
            active_tts_model_id: if active_tts.is_empty() {
                VOICE_MODEL_ID_OS_TTS_ZH.to_string()
            } else {
                active_tts
            },
            active_stt_model_id: if active_stt.is_empty() {
                VOICE_MODEL_ID_APPLE_STT.to_string()
            } else {
                active_stt
            },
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
