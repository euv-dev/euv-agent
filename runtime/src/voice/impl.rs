use super::*;

/// Inherent implementation of [`VoiceEngineInner`].
impl VoiceEngineInner {
    /// Polls any active playback child process and cleans up finished temporary audio files.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while audio playback is still running.
    #[cfg(not(target_arch = "wasm32"))]
    fn refresh_playback_state(&mut self) -> bool {
        let Self {
            playback_child,
            playback_temp_file,
            ..
        } = self;
        let finished: bool = match playback_child.as_mut() {
            Some(child) => match child.try_wait() {
                Ok(Some(_)) | Err(_) => true,
                Ok(None) => false,
            },
            None => false,
        };
        if finished {
            *playback_child = None;
            if let Some(tmp) = playback_temp_file.take() {
                let _: Result<(), io::Error> = fs::remove_file(tmp);
            }
        }
        playback_child.is_some()
    }

    /// WebAssembly playback state probe (always inactive).
    ///
    /// # Returns
    ///
    /// - `bool` - Always `false` on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    fn refresh_playback_state(&mut self) -> bool {
        false
    }

    /// Polls any active microphone recording child process and clears exited handles.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while microphone capture is still running.
    #[cfg(not(target_arch = "wasm32"))]
    fn refresh_recording_state(&mut self) -> bool {
        let Self {
            record_child,
            record_started_at,
            ..
        } = self;
        let finished: bool = match record_child.as_mut() {
            Some(child) => match child.try_wait() {
                Ok(Some(_)) | Err(_) => true,
                Ok(None) => false,
            },
            None => false,
        };
        if finished {
            *record_child = None;
            *record_started_at = None;
        }
        record_child.is_some()
    }

    /// WebAssembly recording state probe (always inactive).
    ///
    /// # Returns
    ///
    /// - `bool` - Always `false` on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    fn refresh_recording_state(&mut self) -> bool {
        false
    }

    /// Terminates any tracked playback child immediately and removes transient audio files.
    #[cfg(not(target_arch = "wasm32"))]
    fn stop_playback_locked(&mut self) {
        let Self {
            playback_child,
            playback_temp_file,
            ..
        } = self;
        if let Some(mut child) = playback_child.take() {
            let _: Result<(), io::Error> = child.kill();
            let _: Result<ExitStatus, io::Error> = child.wait();
        }
        if let Some(tmp) = playback_temp_file.take() {
            let _: Result<(), io::Error> = fs::remove_file(tmp);
        }
    }

    /// WebAssembly playback stop no-op.
    #[cfg(target_arch = "wasm32")]
    fn stop_playback_locked(&mut self) {}
}

/// Inherent implementation of [`VoiceEngineHandle`].
impl VoiceEngineHandle {
    /// Creates a new thread-safe open-source voice engine handle backed by `config` and `models_dir`.
    ///
    /// # Arguments
    ///
    /// - `VoiceConfig` - Initial voice engine configuration (automatically sanitized).
    /// - `PathBuf` - Directory storing downloaded open-source voice model weights.
    ///
    /// # Returns
    ///
    /// - `Self` - Thread-safe handle ready for UI and background worker calls.
    #[must_use]
    pub fn new(config: VoiceConfig, models_dir: PathBuf) -> Self {
        let inner: VoiceEngineInner = VoiceEngineInner {
            config: config.sanitized(),
            models_dir,
            last_error: None,
            cached_runners: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            runners_loaded: false,
            #[cfg(not(target_arch = "wasm32"))]
            playback_child: None,
            #[cfg(not(target_arch = "wasm32"))]
            playback_temp_file: None,
            #[cfg(not(target_arch = "wasm32"))]
            record_child: None,
            #[cfg(not(target_arch = "wasm32"))]
            record_audio_path: None,
            #[cfg(not(target_arch = "wasm32"))]
            record_started_at: None,
        };
        Self {
            inner: Arc::new(RwLock::new(inner)),
        }
    }

    /// Creates a handle initialized from `~/.euv-agent/voice.json` and `~/.euv-agent/models/voice/`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default local open-source voice engine handle.
    #[must_use]
    pub fn default_local() -> Self {
        let config_path: PathBuf = default_voice_config_path();
        let models_dir: PathBuf = default_voice_models_dir();
        let config: VoiceConfig = load_voice_config(&config_path);
        Self::new(config, models_dir)
    }

    /// Returns a cloned snapshot of the active sanitized `VoiceConfig`.
    ///
    /// # Returns
    ///
    /// - `VoiceConfig` - Active configuration.
    #[must_use]
    pub fn config(&self) -> VoiceConfig {
        let guard: RwLockReadGuard<'_, VoiceEngineInner> = self.read_inner();
        guard.config.clone()
    }

    /// Replaces the active `VoiceConfig` with a sanitized copy.
    ///
    /// # Arguments
    ///
    /// - `VoiceConfig` - Updated configuration.
    pub fn update_config(&self, config: VoiceConfig) {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        guard.config = config.sanitized();
    }

    /// Returns the local directory used for downloaded open-source voice model weights.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Local models directory path.
    #[must_use]
    pub fn models_dir(&self) -> PathBuf {
        let guard: RwLockReadGuard<'_, VoiceEngineInner> = self.read_inner();
        guard.models_dir.clone()
    }

    /// Returns `true` when asynchronous TTS playback is currently active.
    ///
    /// # Returns
    ///
    /// - `bool` - Live playback status.
    #[must_use]
    pub fn is_speaking(&self) -> bool {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        guard.refresh_playback_state()
    }

    /// Returns `true` when microphone recording is currently active.
    ///
    /// # Returns
    ///
    /// - `bool` - Live recording status.
    #[must_use]
    pub fn is_recording(&self) -> bool {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        guard.refresh_recording_state()
    }

    /// Captures a live `VoiceEngineStatus` snapshot without blocking the UI thread.
    ///
    /// # Returns
    ///
    /// - `VoiceEngineStatus` - Current speaking/recording state, active models, runners, and installed models.
    #[must_use]
    pub fn status(&self) -> VoiceEngineStatus {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        let is_speaking: bool = guard.refresh_playback_state();
        let is_recording: bool = guard.refresh_recording_state();
        #[cfg(not(target_arch = "wasm32"))]
        if !guard.runners_loaded {
            guard.cached_runners = list_open_source_voice_runners();
            guard.runners_loaded = true;
        }
        let installed: Vec<String> = list_installed_voice_models(&guard.models_dir);
        VoiceEngineStatus::new(
            is_speaking,
            is_recording,
            guard.config.get_active_tts_model_id().clone(),
            guard.config.get_active_stt_model_id().clone(),
            guard.cached_runners.clone(),
            installed,
            guard.last_error.clone(),
        )
    }

    /// Returns `true` when both the active STT and TTS models have local weights (or API keys for OpenAI-compatible endpoints) ready.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when active voice call models are ready offline or via configured API.
    #[must_use]
    pub fn are_active_models_ready(&self) -> bool {
        let (cfg, models_dir): (VoiceConfig, PathBuf) = {
            let guard: RwLockReadGuard<'_, VoiceEngineInner> = self.read_inner();
            (guard.config.clone(), guard.models_dir.clone())
        };
        let installed: Vec<String> = list_installed_voice_models(&models_dir);
        let tts_ready: bool = cfg.get_active_tts_model_id().as_str() == VOICE_MODEL_ID_API_TTS
            || installed
                .iter()
                .any(|id: &String| id.as_str() == cfg.get_active_tts_model_id().as_str());
        let stt_ready: bool = cfg.get_active_stt_model_id().as_str() == VOICE_MODEL_ID_API_STT
            || installed
                .iter()
                .any(|id: &String| id.as_str() == cfg.get_active_stt_model_id().as_str());
        tts_ready && stt_ready
    }

    /// Immediately stops any in-progress TTS playback child and cleans up temporary playback audio.
    pub fn stop_speaking(&self) {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        guard.stop_playback_locked();
    }

    /// Speaks `text` asynchronously using the active open-source local neural or OpenAI-compatible TTS backend (NEVER OS `say`).
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text to speak aloud.
    ///
    /// # Returns
    ///
    /// - `Result<VoiceSynthesisResult, String>` - Active playback metadata or actionable open-source model error diagnostic.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn speak_text(&self, text: &str) -> Result<VoiceSynthesisResult, String> {
        let spoken: String = prepare_spoken_response_text(text);
        if spoken.is_empty() {
            return Err(ERR_VOICE_EMPTY_TEXT.to_string());
        }
        let started: Instant = Instant::now();
        let (config, models_dir): (VoiceConfig, PathBuf) = {
            let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
            guard.stop_playback_locked();
            guard.last_error = None;
            (guard.config.clone(), guard.models_dir.clone())
        };
        let spec: Option<BuiltInVoiceModelSpec> =
            find_voice_model_spec(config.get_active_tts_model_id().as_str());
        let backend: TtsBackendKind = match spec
            .as_ref()
            .map(|s: &BuiltInVoiceModelSpec| s.get_backend())
        {
            Some(VoiceBackendKind::Tts(kind)) => kind,
            _ => TtsBackendKind::LocalNeuralModel,
        };
        let outcome: Result<(VoiceSynthesisResult, Child, Option<PathBuf>), String> = match backend
        {
            TtsBackendKind::OpenAiCompatible => {
                let tmp_mp3: PathBuf = make_voice_temp_path(VOICE_STEM_API_TTS, VOICE_MP3_EXT);
                match synthesize_openai_to_file(&spoken, &config, &tmp_mp3, false, started) {
                    Ok(mut res) => match spawn_audio_file_playback(&tmp_mp3) {
                        Ok(child) => {
                            let _: &mut VoiceSynthesisResult = res.set_playing(true);
                            Ok((res, child, Some(tmp_mp3)))
                        }
                        Err(err) => {
                            let _: Result<(), io::Error> = fs::remove_file(&tmp_mp3);
                            Err(err)
                        }
                    },
                    Err(err) => Err(err),
                }
            }
            TtsBackendKind::LocalNeuralModel | TtsBackendKind::BuiltInOs => {
                let tmp_wav: PathBuf = make_voice_temp_path(VOICE_STEM_NEURAL_TTS, VOICE_WAV_EXT);
                match synthesize_to_wav_in_dir(&spoken, &config, &models_dir, &tmp_wav) {
                    Ok(mut res) => match spawn_audio_file_playback(&tmp_wav) {
                        Ok(child) => {
                            let _: &mut VoiceSynthesisResult = res.set_playing(true);
                            Ok((res, child, Some(tmp_wav)))
                        }
                        Err(err) => {
                            let _: Result<(), io::Error> = fs::remove_file(&tmp_wav);
                            Err(err)
                        }
                    },
                    Err(err) => Err(err),
                }
            }
        };
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        match outcome {
            Ok((res, child, tmp_file)) => {
                guard.playback_child = Some(child);
                guard.playback_temp_file = tmp_file;
                guard.last_error = None;
                Ok(res)
            }
            Err(err) => {
                guard.last_error = Some(err.clone());
                Err(err)
            }
        }
    }

    /// WebAssembly stub for `speak_text`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored text on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<VoiceSynthesisResult, String>` - Unsupported error diagnostic on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    pub fn speak_text(&self, text: &str) -> Result<VoiceSynthesisResult, String> {
        let _: &str = text;
        Err(ERR_VOICE_WASM_UNSUPPORTED.to_string())
    }

    /// Starts cross-platform 16 kHz mono PCM WAV microphone recording via open-source `ffmpeg`.
    ///
    /// # Returns
    ///
    /// - `Result<PathBuf, String>` - Temporary `.wav` path currently being recorded.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn start_mic_recording(&self) -> Result<PathBuf, String> {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        if guard.refresh_recording_state() {
            return Err(ERR_VOICE_ALREADY_RECORDING.to_string());
        }
        guard.stop_playback_locked();
        let out_wav: PathBuf = make_voice_temp_path(VOICE_STEM_MIC, VOICE_WAV_EXT);
        let child: Child = match spawn_ffmpeg_mic_recorder(&out_wav) {
            Ok(proc_handle) => proc_handle,
            Err(err) => {
                guard.last_error = Some(err.clone());
                return Err(err);
            }
        };
        guard.record_child = Some(child);
        guard.record_audio_path = Some(out_wav.clone());
        guard.record_started_at = Some(Instant::now());
        guard.last_error = None;
        Ok(out_wav)
    }

    /// WebAssembly stub for `start_mic_recording`.
    ///
    /// # Returns
    ///
    /// - `Result<PathBuf, String>` - Unsupported error diagnostic on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    pub fn start_mic_recording(&self) -> Result<PathBuf, String> {
        Err(ERR_VOICE_WASM_UNSUPPORTED.to_string())
    }

    /// Gracefully stops active `ffmpeg` microphone recording (`q` on stdin to finalize WAV header) and transcribes it using the active open-source STT model.
    ///
    /// # Returns
    ///
    /// - `Result<VoiceTranscriptionResult, String>` - Transcribed speech result or error diagnostic.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn stop_mic_recording_and_transcribe(&self) -> Result<VoiceTranscriptionResult, String> {
        let (mut child, audio_path, config, models_dir): (Child, PathBuf, VoiceConfig, PathBuf) = {
            let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
            let Some(rec_child) = guard.record_child.take() else {
                return Err(ERR_VOICE_NOT_RECORDING.to_string());
            };
            let Some(wav_path) = guard.record_audio_path.take() else {
                return Err(ERR_VOICE_AUDIO_MISSING.to_string());
            };
            guard.record_started_at = None;
            (
                rec_child,
                wav_path,
                guard.config.clone(),
                guard.models_dir.clone(),
            )
        };
        if let Some(mut stdin_pipe) = child.stdin.take() {
            let _: Result<(), io::Error> = stdin_pipe.write_all(b"q\n");
            let _: Result<(), io::Error> = stdin_pipe.flush();
        }
        let output: Output = child
            .wait_with_output()
            .map_err(|err: io::Error| format!("wait microphone recorder stop failed: {err}"))?;
        if !audio_path.is_file() {
            let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let msg: String = format!("microphone recorder produced no audio: {stderr}");
            self.set_last_error(Some(msg.clone()));
            return Err(msg);
        }
        let result: Result<VoiceTranscriptionResult, String> =
            transcribe_audio_file(&audio_path, &config, &models_dir);
        let _: Result<(), io::Error> = fs::remove_file(&audio_path);
        match result {
            Ok(ok) => {
                self.set_last_error(None);
                Ok(ok)
            }
            Err(err) => {
                self.set_last_error(Some(err.clone()));
                Err(err)
            }
        }
    }

    /// WebAssembly stub for `stop_mic_recording_and_transcribe`.
    ///
    /// # Returns
    ///
    /// - `Result<VoiceTranscriptionResult, String>` - Unsupported error diagnostic on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    pub fn stop_mic_recording_and_transcribe(&self) -> Result<VoiceTranscriptionResult, String> {
        Err(ERR_VOICE_WASM_UNSUPPORTED.to_string())
    }

    /// Aborts any active microphone recording immediately and deletes its temporary `.wav` file.
    pub fn cancel_mic_recording(&self) {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(mut child) = guard.record_child.take() {
                let _: Result<(), io::Error> = child.kill();
                let _: Result<ExitStatus, io::Error> = child.wait();
            }
            if let Some(path) = guard.record_audio_path.take() {
                let _: Result<(), io::Error> = fs::remove_file(path);
            }
            guard.record_started_at = None;
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: &mut VoiceEngineInner = &mut *guard;
        }
    }

    /// Transcribes an existing local audio file using this handle's active configuration and models directory.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Local audio file path to transcribe.
    ///
    /// # Returns
    ///
    /// - `Result<VoiceTranscriptionResult, String>` - Transcription outcome or error diagnostic.
    pub fn transcribe_audio_file(
        &self,
        audio_path: &Path,
    ) -> Result<VoiceTranscriptionResult, String> {
        let (config, models_dir): (VoiceConfig, PathBuf) = {
            let guard: RwLockReadGuard<'_, VoiceEngineInner> = self.read_inner();
            (guard.config.clone(), guard.models_dir.clone())
        };
        let outcome: Result<VoiceTranscriptionResult, String> =
            transcribe_audio_file(audio_path, &config, &models_dir);
        match outcome {
            Ok(ok) => {
                self.set_last_error(None);
                Ok(ok)
            }
            Err(err) => {
                self.set_last_error(Some(err.clone()));
                Err(err)
            }
        }
    }

    /// Downloads a catalog model by `model_id` into this handle's `models_dir`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Catalog voice model identifier.
    ///
    /// # Returns
    ///
    /// - `Result<PathBuf, String>` - Installed local weight path or error diagnostic.
    pub fn download_model(&self, model_id: &str) -> Result<PathBuf, String> {
        let Some(spec) = find_voice_model_spec(model_id) else {
            return Err(ERR_VOICE_MODEL_NOT_FOUND.to_string());
        };
        let models_dir: PathBuf = self.models_dir();
        let outcome: Result<PathBuf, String> = download_voice_model(&spec, &models_dir);
        match outcome {
            Ok(path) => {
                self.set_last_error(None);
                Ok(path)
            }
            Err(err) => {
                self.set_last_error(Some(err.clone()));
                Err(err)
            }
        }
    }

    /// Acquires a shared read guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockReadGuard<'_, VoiceEngineInner>` - Shared read guard over internal voice state.
    fn read_inner(&self) -> RwLockReadGuard<'_, VoiceEngineInner> {
        let Self { inner } = self;
        if let Ok(guard) = inner.try_read() {
            return guard;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if Handle::try_current().is_ok() {
                block_in_place(|| inner.blocking_read())
            } else {
                inner.blocking_read()
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner.try_read().expect(ERR_RUNTIME_LOCK_POISONED)
        }
    }

    /// Acquires an exclusive write guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockWriteGuard<'_, VoiceEngineInner>` - Exclusive write guard over internal voice state.
    fn write_inner(&self) -> RwLockWriteGuard<'_, VoiceEngineInner> {
        let Self { inner } = self;
        if let Ok(guard) = inner.try_write() {
            return guard;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if Handle::try_current().is_ok() {
                block_in_place(|| inner.blocking_write())
            } else {
                inner.blocking_write()
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner.try_write().expect(ERR_RUNTIME_LOCK_POISONED)
        }
    }

    /// Records or clears the most recent runtime voice error message.
    ///
    /// # Arguments
    ///
    /// - `Option<String>` - Error message to store, or `None` to clear.
    fn set_last_error(&self, err: Option<String>) {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        guard.last_error = err;
    }
}

/// Default construction for [`VoiceActivityDetector`].
impl Default for VoiceActivityDetector {
    /// Creates a 16 kHz mono VAD with default energy threshold (`0.025`) and `750ms` silence timeout.
    ///
    /// # Returns
    ///
    /// - `Self` - Default 16 kHz voice activity detector.
    fn default() -> Self {
        Self::new(
            VOICE_VAD_DEFAULT_SAMPLE_RATE,
            VOICE_VAD_DEFAULT_THRESHOLD,
            VOICE_VAD_DEFAULT_SILENCE_MS,
        )
    }
}

/// Inherent implementation of [`VoiceActivityDetector`].
impl VoiceActivityDetector {
    /// Creates a configurable pure-Rust RMS energy voice activity detector.
    ///
    /// # Arguments
    ///
    /// - `u32` - PCM sample rate in Hz (e.g. `16_000`).
    /// - `f32` - Normalized RMS speech onset threshold in `0.0..=1.0`.
    /// - `u64` - Trailing silence duration in milliseconds concluding an utterance.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured detector instance.
    #[must_use]
    pub fn new(sample_rate_hz: u32, energy_threshold: f32, silence_timeout_ms: u64) -> Self {
        let safe_sr: u32 = sample_rate_hz.max(8_000);
        let safe_thresh: f32 = if energy_threshold.is_finite() {
            energy_threshold.clamp(0.002, 0.9)
        } else {
            VOICE_VAD_DEFAULT_THRESHOLD
        };
        Self {
            sample_rate_hz: safe_sr,
            energy_threshold: safe_thresh,
            silence_timeout_ms: silence_timeout_ms.max(100),
            in_speech: false,
            speech_ms: 0,
            silence_ms: 0,
        }
    }

    /// Resets internal speech/silence tracking counters between utterances.
    pub fn reset(&mut self) {
        let Self {
            in_speech,
            speech_ms,
            silence_ms,
            ..
        } = self;
        *in_speech = false;
        *speech_ms = 0;
        *silence_ms = 0;
    }

    /// Processes one signed 16-bit PCM frame, returning scalar RMS energy, 24-bar normalized spectrum, speech state, and end-of-utterance signal.
    ///
    /// # Arguments
    ///
    /// - `&[i16]` - Mono 16-bit PCM sample slice.
    ///
    /// # Returns
    ///
    /// - `VadFrameOutcome` - Real-time energy, 24-bar waveform, speech state, and silence-timeout trigger.
    pub fn process_pcm_i16(&mut self, samples: &[i16]) -> VadFrameOutcome {
        let Self {
            sample_rate_hz,
            energy_threshold,
            silence_timeout_ms,
            in_speech,
            speech_ms,
            silence_ms,
        } = self;
        if samples.is_empty() {
            return VadFrameOutcome {
                energy_level: 0.0,
                waveform_bars: vec![0.0; VOICE_CALL_WAVEFORM_BARS],
                is_speech: *in_speech,
                utterance_ended: false,
            };
        }
        let inv_max: f64 = 1.0 / 32_768.0;
        let mut sq_sum: f64 = 0.0;
        for sample in samples.iter() {
            let norm: f64 = f64::from(*sample) * inv_max;
            sq_sum += norm * norm;
        }
        let rms: f32 = ((sq_sum / (samples.len() as f64)).sqrt() as f32).clamp(0.0, 1.0);
        let mut bars: Vec<f32> = Vec::with_capacity(VOICE_CALL_WAVEFORM_BARS);
        let total_samples: usize = samples.len();
        for bar_idx in 0..VOICE_CALL_WAVEFORM_BARS {
            let start: usize = bar_idx.saturating_mul(total_samples) / VOICE_CALL_WAVEFORM_BARS;
            let end: usize = ((bar_idx + 1).saturating_mul(total_samples)
                / VOICE_CALL_WAVEFORM_BARS)
                .max(start + 1)
                .min(total_samples);
            let mut bin_sq: f64 = 0.0;
            let bin_len: usize = end.saturating_sub(start).max(1);
            for sample in &samples[start..end] {
                let norm: f64 = f64::from(*sample) * inv_max;
                bin_sq += norm * norm;
            }
            let bin_rms: f32 = ((bin_sq / (bin_len as f64)).sqrt() as f32).clamp(0.0, 1.0);
            let visual_gain: f32 = (bin_rms * 2.4).clamp(0.0, 1.0);
            bars.push(visual_gain);
        }
        let frame_ms: u64 = ((samples.len() as u64).saturating_mul(1_000))
            .checked_div(u64::from(*sample_rate_hz))
            .unwrap_or(20)
            .max(1);
        let mut utterance_ended: bool = false;
        if rms >= *energy_threshold {
            *in_speech = true;
            *speech_ms = speech_ms.saturating_add(frame_ms);
            *silence_ms = 0;
        } else if *in_speech {
            *silence_ms = silence_ms.saturating_add(frame_ms);
            if *silence_ms >= *silence_timeout_ms {
                utterance_ended = true;
                *in_speech = false;
                *speech_ms = 0;
                *silence_ms = 0;
            }
        }
        VadFrameOutcome {
            energy_level: rms,
            waveform_bars: bars,
            is_speech: *in_speech,
            utterance_ended,
        }
    }
}

/// Inherent implementation of [`SentenceStreamSplitter`].
impl SentenceStreamSplitter {
    /// Creates an empty incremental LLM-delta sentence splitter.
    ///
    /// # Returns
    ///
    /// - `Self` - Fresh sentence splitter.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears all buffered partial text and fence/think tracking state.
    pub fn clear(&mut self) {
        let Self {
            raw_buffer,
            in_think_block,
            in_code_fence,
        } = self;
        raw_buffer.clear();
        *in_think_block = false;
        *in_code_fence = false;
    }

    /// Ingests one streaming LLM text delta and extracts any completed natural Chinese/English sentences sanitized for TTS.
    ///
    /// # Arguments
    ///
    /// - `&str` - Incremental UTF-8 text chunk from `LlmStreamEvent::Delta`.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Zero or more complete spoken sentences ready for immediate TTS synthesis.
    pub fn push_delta(&mut self, delta: &str) -> Vec<String> {
        if delta.is_empty() {
            return Vec::new();
        }
        let Self { raw_buffer, .. } = self;
        raw_buffer.push_str(delta);
        self.extract_ready_sentences()
    }

    /// Flushes any remaining buffered prose once the LLM stream concludes.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Final sanitized spoken sentence when non-empty.
    pub fn flush(&mut self) -> Option<String> {
        let tail: String = {
            let Self { raw_buffer, .. } = self;
            if raw_buffer.trim().is_empty() {
                String::new()
            } else {
                raw_buffer.clone()
            }
        };
        self.clear();
        if tail.is_empty() {
            return None;
        }
        let cleaned: String = prepare_spoken_response_text(&tail);
        if cleaned.is_empty() {
            None
        } else {
            Some(cleaned)
        }
    }

    /// Scans `raw_buffer` for safe sentence boundaries outside `<think>` and fenced code blocks.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Sanitized ready sentences removed from the front of `raw_buffer`.
    fn extract_ready_sentences(&mut self) -> Vec<String> {
        let Self {
            raw_buffer,
            in_think_block,
            in_code_fence,
        } = self;
        let mut emitted: Vec<String> = Vec::new();
        loop {
            if *in_think_block {
                if let Some(close_idx) = raw_buffer.find(VOICE_TAG_THINK_CLOSE) {
                    let drop_end: usize = close_idx + VOICE_TAG_THINK_CLOSE.len();
                    let _: String = raw_buffer.drain(..drop_end).collect();
                    *in_think_block = false;
                    continue;
                }
                break;
            }
            if let Some(open_idx) = raw_buffer.find(VOICE_TAG_THINK_OPEN) {
                if open_idx > 0 {
                    let before: String = raw_buffer.drain(..open_idx).collect();
                    let clean_before: String = prepare_spoken_response_text(&before);
                    if !clean_before.is_empty() {
                        emitted.push(clean_before);
                    }
                }
                let _: String = raw_buffer.drain(..VOICE_TAG_THINK_OPEN.len()).collect();
                *in_think_block = true;
                continue;
            }
            if *in_code_fence {
                if let Some(close_idx) = raw_buffer.find(VOICE_FENCE_BACKTICK) {
                    let after: usize = close_idx + VOICE_FENCE_BACKTICK.len();
                    let end_line: usize = raw_buffer[after..]
                        .find('\n')
                        .map(|rel: usize| after + rel + 1)
                        .unwrap_or(after);
                    let _: String = raw_buffer.drain(..end_line).collect();
                    *in_code_fence = false;
                    continue;
                }
                break;
            }
            if let Some(fence_idx) = raw_buffer.find(VOICE_FENCE_BACKTICK) {
                if fence_idx > 0 {
                    let before: String = raw_buffer.drain(..fence_idx).collect();
                    let clean_before: String = prepare_spoken_response_text(&before);
                    if !clean_before.is_empty() {
                        emitted.push(clean_before);
                    }
                }
                if let Some(nl_rel) = raw_buffer[VOICE_FENCE_BACKTICK.len()..].find('\n') {
                    let drop_end: usize = VOICE_FENCE_BACKTICK.len() + nl_rel + 1;
                    let _: String = raw_buffer.drain(..drop_end).collect();
                    *in_code_fence = true;
                    continue;
                }
                break;
            }
            let Some(split_byte_end) = Self::find_sentence_split_byte(raw_buffer) else {
                break;
            };
            let chunk: String = raw_buffer.drain(..split_byte_end).collect();
            let cleaned: String = prepare_spoken_response_text(&chunk);
            if !cleaned.is_empty() {
                emitted.push(cleaned);
            }
        }
        emitted
    }

    /// Finds the earliest natural Chinese or English sentence boundary byte offset in `text`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Buffered streaming text.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Exclusive byte offset immediately after the sentence terminator.
    fn find_sentence_split_byte(text: &str) -> Option<usize> {
        let mut char_count: usize = 0;
        let bytes: &[u8] = text.as_bytes();
        for (byte_idx, ch) in text.char_indices() {
            char_count += 1;
            let next_byte: usize = byte_idx + ch.len_utf8();
            let is_cjk_end: bool = matches!(ch, '。' | '！' | '？');
            if is_cjk_end && char_count >= VOICE_VAD_MIN_CJK_SENTENCE_CHARS {
                return Some(next_byte);
            }
            if ch == '\n' && char_count >= VOICE_STREAM_MIN_SENTENCE_CHARS {
                return Some(next_byte);
            }
            let is_ascii_end: bool = matches!(ch, '.' | '!' | '?');
            if is_ascii_end && char_count >= VOICE_STREAM_MIN_SENTENCE_CHARS {
                let followed_by_space_or_end: bool = next_byte >= bytes.len()
                    || bytes[next_byte].is_ascii_whitespace()
                    || !bytes[next_byte].is_ascii_alphanumeric();
                if followed_by_space_or_end {
                    return Some(next_byte);
                }
            }
        }
        None
    }
}

/// Inherent implementation of [`VoiceCallController`].
impl VoiceCallController {
    /// Creates a new real-time Voice Call controller backed by `tokio::sync::RwLock` and `tokio::sync::Notify` (zero `std::sync::Mutex`).
    ///
    /// # Arguments
    ///
    /// - `VoiceEngineHandle` - Shared cross-platform open-source voice engine handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready inactive call controller.
    #[must_use]
    pub fn new(engine: VoiceEngineHandle) -> Self {
        let inner: VoiceCallInner = VoiceCallInner {
            state: VoiceCallState::Inactive,
            #[cfg(not(target_arch = "wasm32"))]
            started_at: None,
            muted: false,
            user_transcript: String::new(),
            ai_transcript: String::new(),
            waveform_bars: vec![0.0; VOICE_CALL_WAVEFORM_BARS],
            energy_level: 0.0,
            status_hint: String::new(),
            vad: VoiceActivityDetector::default(),
            splitter: SentenceStreamSplitter::new(),
            tts_queue: VecDeque::new(),
            generation_id: 0,
        };
        Self {
            engine,
            inner: Arc::new(RwLock::new(inner)),
            tts_notify: Arc::new(Notify::new()),
            #[cfg(not(target_arch = "wasm32"))]
            worker_running: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Captures a live [`VoiceCallSnapshot`] for reactive GPU Voice Call UI rendering.
    ///
    /// # Returns
    ///
    /// - `VoiceCallSnapshot` - Current state, timer, models, transcripts, 24-bar spectrum, and queue depth.
    #[must_use]
    pub fn snapshot(&self) -> VoiceCallSnapshot {
        let Self { engine, .. } = self;
        let cfg: VoiceConfig = engine.config();
        let models_ready: bool = engine.are_active_models_ready();
        let guard: RwLockReadGuard<'_, VoiceCallInner> = self.read_call_inner();
        #[cfg(not(target_arch = "wasm32"))]
        let elapsed_secs: u64 = guard
            .started_at
            .map(|start: Instant| start.elapsed().as_secs())
            .unwrap_or(0);
        #[cfg(target_arch = "wasm32")]
        let elapsed_secs: u64 = 0;
        let mut snap: VoiceCallSnapshot = VoiceCallSnapshot::default();
        let _: &mut VoiceCallSnapshot = snap
            .set_state(guard.state)
            .set_elapsed_secs(elapsed_secs)
            .set_muted(guard.muted)
            .set_active_stt_model(cfg.get_active_stt_model_id().clone())
            .set_active_tts_model(cfg.get_active_tts_model_id().clone())
            .set_user_transcript(guard.user_transcript.clone())
            .set_ai_transcript(guard.ai_transcript.clone())
            .set_waveform_bars(guard.waveform_bars.clone())
            .set_energy_level(guard.energy_level)
            .set_queued_tts_sentences(guard.tts_queue.len())
            .set_models_ready(models_ready)
            .set_status_hint(guard.status_hint.clone());
        snap
    }

    /// Starts a live real-time voice call session, arming local open-source STT/TTS and spawning the pipelined TTS worker.
    ///
    /// # Returns
    ///
    /// - `VoiceCallSnapshot` - Updated `Listening` snapshot.
    pub fn start_call(&self) -> VoiceCallSnapshot {
        let Self { engine, .. } = self;
        let models_ready: bool = engine.are_active_models_ready();
        {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            guard.generation_id = guard.generation_id.saturating_add(1);
            guard.state = VoiceCallState::Listening;
            #[cfg(not(target_arch = "wasm32"))]
            {
                guard.started_at = Some(Instant::now());
            }
            guard.muted = false;
            guard.user_transcript.clear();
            guard.ai_transcript.clear();
            guard.waveform_bars = vec![0.0; VOICE_CALL_WAVEFORM_BARS];
            guard.energy_level = 0.0;
            guard.vad.reset();
            guard.splitter.clear();
            guard.tts_queue.clear();
            guard.status_hint = if models_ready {
                VOICE_CALL_HINT_READY.to_string()
            } else {
                VOICE_CALL_HINT_MISSING_MODELS.to_string()
            };
        }
        self.ensure_tts_worker_spawned();
        self.snapshot()
    }

    /// Terminates the active voice call immediately, cancelling speech synthesis, recording, and queued sentences.
    ///
    /// # Returns
    ///
    /// - `VoiceCallSnapshot` - Updated `Inactive` snapshot.
    pub fn end_call(&self) -> VoiceCallSnapshot {
        let Self {
            engine, tts_notify, ..
        } = self;
        {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            guard.generation_id = guard.generation_id.saturating_add(1);
            guard.state = VoiceCallState::Inactive;
            #[cfg(not(target_arch = "wasm32"))]
            {
                guard.started_at = None;
            }
            guard.muted = false;
            guard.waveform_bars = vec![0.0; VOICE_CALL_WAVEFORM_BARS];
            guard.energy_level = 0.0;
            guard.vad.reset();
            guard.splitter.clear();
            guard.tts_queue.clear();
            guard.status_hint.clear();
        }
        engine.stop_speaking();
        engine.cancel_mic_recording();
        tts_notify.notify_waiters();
        self.snapshot()
    }

    /// Toggles microphone mute state (`Listening <-> Muted`) while preserving the active call session.
    ///
    /// # Returns
    ///
    /// - `VoiceCallSnapshot` - Updated snapshot reflecting mute state.
    pub fn toggle_mute(&self) -> VoiceCallSnapshot {
        {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            if guard.state == VoiceCallState::Inactive {
                return self.snapshot();
            }
            guard.muted = !guard.muted;
            if guard.muted {
                guard.state = VoiceCallState::Muted;
                guard.energy_level = 0.0;
                guard.waveform_bars = vec![0.0; VOICE_CALL_WAVEFORM_BARS];
                guard.vad.reset();
                guard.status_hint = VOICE_CALL_HINT_MUTED.to_string();
            } else if guard.state == VoiceCallState::Muted {
                guard.state = VoiceCallState::Listening;
                guard.status_hint = VOICE_CALL_HINT_READY.to_string();
            }
        }
        self.snapshot()
    }

    /// Feeds one real-time 16 kHz PCM audio frame into the internal VAD and updates waveform energy bars.
    ///
    /// # Arguments
    ///
    /// - `&[i16]` - Mono 16-bit PCM sample frame.
    ///
    /// # Returns
    ///
    /// - `VadFrameOutcome` - Computed RMS energy, 24-bar spectrum, speech flag, and silence-timeout trigger.
    pub fn push_audio_frame(&self, pcm_i16: &[i16]) -> VadFrameOutcome {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
        if guard.muted || guard.state == VoiceCallState::Inactive {
            return VadFrameOutcome {
                energy_level: 0.0,
                waveform_bars: vec![0.0; VOICE_CALL_WAVEFORM_BARS],
                is_speech: false,
                utterance_ended: false,
            };
        }
        let outcome: VadFrameOutcome = guard.vad.process_pcm_i16(pcm_i16);
        guard.energy_level = outcome.get_energy_level();
        guard.waveform_bars = outcome.get_waveform_bars().clone();
        outcome
    }

    /// Transcribes a captured utterance `.wav` file locally using open-source STT and advances state `Transcribing -> Thinking`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Local 16 kHz mono `.wav` utterance path.
    ///
    /// # Returns
    ///
    /// - `Result<VoiceTranscriptionResult, String>` - Transcribed user speech ready to dispatch to the LLM.
    pub fn submit_utterance_wav(
        &self,
        wav_path: &Path,
    ) -> Result<VoiceTranscriptionResult, String> {
        let Self { engine, .. } = self;
        {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            guard.state = VoiceCallState::Transcribing;
            guard.status_hint = VOICE_CALL_HINT_TRANSCRIBING.to_string();
        }
        match engine.transcribe_audio_file(wav_path) {
            Ok(result) => {
                let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
                guard.user_transcript = result.get_text().clone();
                guard.ai_transcript.clear();
                guard.splitter.clear();
                guard.state = VoiceCallState::Thinking;
                guard.status_hint = VOICE_CALL_HINT_THINKING.to_string();
                Ok(result)
            }
            Err(err) => {
                let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
                guard.state = VoiceCallState::Error;
                guard.status_hint = err.clone();
                Err(err)
            }
        }
    }

    /// Transitions an active call into `Thinking` for a user prompt and resets streaming AI caption buffers.
    ///
    /// # Arguments
    ///
    /// - `&str` - Transcribed or typed user utterance sent to the LLM.
    pub fn set_thinking(&self, user_text: &str) {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
        if guard.state == VoiceCallState::Inactive {
            return;
        }
        guard.user_transcript = user_text.to_string();
        guard.ai_transcript.clear();
        guard.splitter.clear();
        guard.state = VoiceCallState::Thinking;
        guard.status_hint = VOICE_CALL_HINT_THINKING.to_string();
    }

    /// Ingests a live `LlmStreamEvent::Delta` chunk, updates live AI captions, splits completed sentences, and enqueues them for pipelined open-source TTS playback.
    ///
    /// # Arguments
    ///
    /// - `&str` - Incremental streaming LLM delta.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Sentences newly enqueued into the TTS playback pipeline.
    pub fn push_llm_delta(&self, delta: &str) -> Vec<String> {
        let Self { tts_notify, .. } = self;
        let sentences: Vec<String> = {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            if guard.state == VoiceCallState::Inactive {
                return Vec::new();
            }
            guard.ai_transcript.push_str(delta);
            let ready: Vec<String> = guard.splitter.push_delta(delta);
            if !ready.is_empty() {
                for sentence in ready.iter() {
                    guard.tts_queue.push_back(sentence.clone());
                }
                guard.state = VoiceCallState::Speaking;
                guard.status_hint = VOICE_CALL_HINT_SPEAKING.to_string();
            }
            ready
        };
        if !sentences.is_empty() {
            self.ensure_tts_worker_spawned();
            tts_notify.notify_one();
        }
        sentences
    }

    /// Flushes any trailing buffered LLM sentence into the pipelined TTS queue when streaming finishes.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Final sentence enqueued for TTS playback, if any.
    pub fn finish_llm_stream(&self) -> Option<String> {
        let Self {
            engine, tts_notify, ..
        } = self;
        let tail: Option<String> = {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            if guard.state == VoiceCallState::Inactive {
                return None;
            }
            let maybe_tail: Option<String> = guard.splitter.flush();
            if let Some(ref sentence) = maybe_tail {
                guard.tts_queue.push_back(sentence.clone());
                guard.state = VoiceCallState::Speaking;
                guard.status_hint = VOICE_CALL_HINT_SPEAKING.to_string();
            } else if guard.tts_queue.is_empty() && !engine.is_speaking() {
                guard.state = if guard.muted {
                    VoiceCallState::Muted
                } else {
                    VoiceCallState::Listening
                };
            }
            maybe_tail
        };
        if tail.is_some() {
            self.ensure_tts_worker_spawned();
            tts_notify.notify_one();
        }
        tail
    }

    /// Immediately barges in to interrupt AI speech, clearing queued TTS sentences and stopping audio playback without ending the call.
    ///
    /// # Returns
    ///
    /// - `VoiceCallSnapshot` - Updated `Listening` (or `Muted`) snapshot.
    pub fn interrupt_ai_speech(&self) -> VoiceCallSnapshot {
        let Self {
            engine, tts_notify, ..
        } = self;
        {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            if guard.state == VoiceCallState::Inactive {
                return self.snapshot();
            }
            guard.generation_id = guard.generation_id.saturating_add(1);
            guard.tts_queue.clear();
            guard.splitter.clear();
            guard.state = if guard.muted {
                VoiceCallState::Muted
            } else {
                VoiceCallState::Listening
            };
            guard.status_hint = VOICE_CALL_HINT_INTERRUPTED.to_string();
        }
        engine.stop_speaking();
        tts_notify.notify_waiters();
        self.snapshot()
    }

    /// Records a recoverable error message onto the active voice call snapshot.
    ///
    /// # Arguments
    ///
    /// - `&str` - Human-readable diagnostic message.
    pub fn set_error(&self, message: &str) {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
        guard.state = VoiceCallState::Error;
        guard.status_hint = message.to_string();
    }

    /// Spawns a single background pipelined TTS consumer thread draining queued sentences via `tokio::sync::Notify` while active.
    #[cfg(not(target_arch = "wasm32"))]
    fn ensure_tts_worker_spawned(&self) {
        let Self { worker_running, .. } = self;
        if worker_running
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return;
        }
        let controller: Self = self.clone();
        let _: JoinHandle<()> = spawn(move || {
            let rt_res: Result<Runtime, io::Error> =
                Builder::new_current_thread().enable_time().build();
            let Ok(rt) = rt_res else {
                controller.worker_running.store(false, Ordering::Release);
                return;
            };
            rt.block_on(async move {
                loop {
                    let next_item: Option<(String, u64, bool)> = {
                        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> =
                            controller.inner.write().await;
                        if guard.state == VoiceCallState::Inactive {
                            break;
                        }
                        let gen_id: u64 = guard.generation_id;
                        let is_muted: bool = guard.muted;
                        guard
                            .tts_queue
                            .pop_front()
                            .map(|sentence: String| (sentence, gen_id, is_muted))
                    };
                    if let Some((sentence, gen_id, _)) = next_item {
                        let synth_outcome: Result<VoiceSynthesisResult, String> =
                            controller.engine.speak_text(&sentence);
                        if let Err(err) = synth_outcome {
                            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> =
                                controller.inner.write().await;
                            if guard.generation_id == gen_id
                                && guard.state != VoiceCallState::Inactive
                            {
                                guard.status_hint = err;
                            }
                            continue;
                        }
                        while controller.engine.is_speaking() {
                            let still_same: bool = {
                                let guard: RwLockReadGuard<'_, VoiceCallInner> =
                                    controller.inner.read().await;
                                guard.generation_id == gen_id
                                    && guard.state != VoiceCallState::Inactive
                            };
                            if !still_same {
                                controller.engine.stop_speaking();
                                break;
                            }
                            sleep(Duration::from_millis(VOICE_CALL_WORKER_POLL_MS));
                        }
                        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> =
                            controller.inner.write().await;
                        if guard.generation_id == gen_id
                            && guard.state == VoiceCallState::Speaking
                            && guard.tts_queue.is_empty()
                        {
                            guard.state = if guard.muted {
                                VoiceCallState::Muted
                            } else {
                                VoiceCallState::Listening
                            };
                            guard.status_hint = VOICE_CALL_HINT_READY.to_string();
                        }
                        continue;
                    }
                    let _: Result<(), _> =
                        timeout(Duration::from_millis(250), controller.tts_notify.notified()).await;
                }
            });
            controller.worker_running.store(false, Ordering::Release);
        });
    }

    /// WebAssembly no-op worker launcher.
    #[cfg(target_arch = "wasm32")]
    fn ensure_tts_worker_spawned(&self) {}

    /// Acquires a shared read guard on `VoiceCallInner`.
    ///
    /// # Returns
    ///
    /// - `RwLockReadGuard<'_, VoiceCallInner>` - Shared read guard.
    fn read_call_inner(&self) -> RwLockReadGuard<'_, VoiceCallInner> {
        let Self { inner, .. } = self;
        if let Ok(guard) = inner.try_read() {
            return guard;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if Handle::try_current().is_ok() {
                block_in_place(|| inner.blocking_read())
            } else {
                inner.blocking_read()
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner.try_read().expect(ERR_RUNTIME_LOCK_POISONED)
        }
    }

    /// Acquires an exclusive write guard on `VoiceCallInner`.
    ///
    /// # Returns
    ///
    /// - `RwLockWriteGuard<'_, VoiceCallInner>` - Exclusive write guard.
    fn write_call_inner(&self) -> RwLockWriteGuard<'_, VoiceCallInner> {
        let Self { inner, .. } = self;
        if let Ok(guard) = inner.try_write() {
            return guard;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if Handle::try_current().is_ok() {
                block_in_place(|| inner.blocking_write())
            } else {
                inner.blocking_write()
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner.try_write().expect(ERR_RUNTIME_LOCK_POISONED)
        }
    }
}
