use super::*;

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

impl VoiceEngineHandle {
    /// Creates a new thread-safe voice engine handle backed by `config` and `models_dir`.
    ///
    /// # Arguments
    ///
    /// - `VoiceConfig` - Initial voice engine configuration (automatically sanitized).
    /// - `PathBuf` - Directory storing downloaded local voice model weights.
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
            cached_os_voices: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            os_voices_loaded: false,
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
    /// - `Self` - Default local voice engine handle.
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

    /// Returns the local directory used for downloaded voice model weights.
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
    /// - `VoiceEngineStatus` - Current speaking/recording state, active models, voices, and installed models.
    #[must_use]
    pub fn status(&self) -> VoiceEngineStatus {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        let is_speaking: bool = guard.refresh_playback_state();
        let is_recording: bool = guard.refresh_recording_state();
        let installed: Vec<String> = list_installed_voice_models(&guard.models_dir);
        VoiceEngineStatus::new(
            is_speaking,
            is_recording,
            guard.config.get_active_tts_model_id().clone(),
            guard.config.get_active_stt_model_id().clone(),
            guard.cached_os_voices.clone(),
            installed,
            guard.last_error.clone(),
        )
    }

    /// Immediately stops any in-progress TTS playback child and cleans up temporary playback audio.
    pub fn stop_speaking(&self) {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        guard.stop_playback_locked();
    }

    /// Speaks `text` asynchronously using the active TTS backend (stopping any prior playback first).
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text to speak aloud.
    ///
    /// # Returns
    ///
    /// - `Result<VoiceSynthesisResult, String>` - Active playback metadata or error diagnostic.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn speak_text(&self, text: &str) -> Result<VoiceSynthesisResult, String> {
        let trimmed: &str = text.trim();
        if trimmed.is_empty() {
            return Err(ERR_VOICE_EMPTY_TEXT.to_string());
        }
        let started: Instant = Instant::now();
        let (config, voices): (VoiceConfig, Vec<String>) = {
            let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
            guard.stop_playback_locked();
            guard.last_error = None;
            if !guard.os_voices_loaded {
                guard.cached_os_voices = list_os_voices();
                guard.os_voices_loaded = true;
            }
            (guard.config.clone(), guard.cached_os_voices.clone())
        };
        let spec: Option<BuiltInVoiceModelSpec> =
            find_voice_model_spec(config.get_active_tts_model_id().as_str());
        let backend: TtsBackendKind = match spec
            .as_ref()
            .map(|s: &BuiltInVoiceModelSpec| s.get_backend())
        {
            Some(VoiceBackendKind::Tts(kind)) => kind,
            _ => TtsBackendKind::BuiltInOs,
        };
        let outcome: Result<(VoiceSynthesisResult, Child, Option<PathBuf>), String> = match backend
        {
            TtsBackendKind::BuiltInOs => self.spawn_os_say(trimmed, &config, &voices, started),
            TtsBackendKind::LocalNeuralModel => {
                let tmp_wav: PathBuf = make_voice_temp_path(VOICE_STEM_NEURAL_TTS, VOICE_WAV_EXT);
                match synthesize_to_wav(trimmed, &config, &tmp_wav) {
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
            TtsBackendKind::OpenAiCompatible => {
                let tmp_mp3: PathBuf = make_voice_temp_path(VOICE_STEM_API_TTS, VOICE_MP3_EXT);
                match synthesize_openai_to_file(trimmed, &config, &tmp_mp3, false, started) {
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

    /// Starts non-blocking 16 kHz mono WAV microphone recording on macOS.
    ///
    /// # Returns
    ///
    /// - `Result<PathBuf, String>` - Temporary `.wav` path currently being recorded.
    #[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
    pub fn start_mic_recording(&self) -> Result<PathBuf, String> {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        if guard.refresh_recording_state() {
            return Err(ERR_VOICE_ALREADY_RECORDING.to_string());
        }
        guard.stop_playback_locked();
        let out_wav: PathBuf = make_voice_temp_path(VOICE_STEM_MIC, VOICE_WAV_EXT);
        let script_path: PathBuf =
            ensure_macos_swift_script(VOICE_SWIFT_RECORD_SCRIPT_NAME, VOICE_SWIFT_RECORD_SCRIPT)?;
        let mut child: Child = Command::new(VOICE_CMD_SWIFT)
            .arg(&script_path)
            .arg(&out_wav)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|err: io::Error| format!("launch macOS microphone recorder failed: {err}"))?;
        if let Some(stdout_pipe) = child.stdout.take() {
            let mut reader: BufReader<ChildStdout> = BufReader::new(stdout_pipe);
            let mut first_line: String = String::new();
            let _: Result<usize, io::Error> = reader.read_line(&mut first_line);
            if first_line.trim().is_empty()
                && let Ok(Some(_)) = child.try_wait()
            {
                let mut err_buf: String = String::new();
                if let Some(mut stderr_pipe) = child.stderr.take() {
                    let _: Result<usize, io::Error> = stderr_pipe.read_to_string(&mut err_buf);
                }
                let msg: String = format!("microphone capture failed to start: {}", err_buf.trim());
                guard.last_error = Some(msg.clone());
                return Err(msg);
            }
        }
        guard.record_child = Some(child);
        guard.record_audio_path = Some(out_wav.clone());
        guard.record_started_at = Some(Instant::now());
        guard.last_error = None;
        Ok(out_wav)
    }

    /// Stub for `start_mic_recording` on non-macOS or WebAssembly targets.
    ///
    /// # Returns
    ///
    /// - `Result<PathBuf, String>` - Platform unsupported diagnostic.
    #[cfg(any(target_arch = "wasm32", not(target_os = "macos")))]
    pub fn start_mic_recording(&self) -> Result<PathBuf, String> {
        #[cfg(target_arch = "wasm32")]
        {
            Err(ERR_VOICE_WASM_UNSUPPORTED.to_string())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Err(ERR_VOICE_UNSUPPORTED_OS_STT.to_string())
        }
    }

    /// Cleanly stops active microphone recording, flushes the WAV header, and transcribes it using the active STT backend.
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
        drop(child.stdin.take());
        let output: Output = child
            .wait_with_output()
            .map_err(|err: io::Error| format!("wait microphone recorder stop failed: {err}"))?;
        if !output.status.success() {
            let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let _: Result<(), io::Error> = fs::remove_file(&audio_path);
            let msg: String = format!("microphone recorder exited with error: {stderr}");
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
            let _ = &mut *guard;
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

    /// Spawns non-blocking macOS `say` playback for `text`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Non-empty input text.
    /// - `&VoiceConfig` - Active voice configuration.
    /// - `&[String]` - Cached OS voice names.
    /// - `Instant` - Start timestamp for latency telemetry.
    ///
    /// # Returns
    ///
    /// - `Result<(VoiceSynthesisResult, Child, Option<PathBuf>), String>` - Result metadata and tracked playback handle.
    #[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
    fn spawn_os_say(
        &self,
        text: &str,
        config: &VoiceConfig,
        voices: &[String],
        started: Instant,
    ) -> Result<(VoiceSynthesisResult, Child, Option<PathBuf>), String> {
        let voice_name: String = resolve_macos_voice_name(config, text, voices);
        let wpm: u32 = tts_rate_to_macos_wpm(config.get_tts_rate());
        let mut cmd: Command = Command::new(VOICE_CMD_SAY);
        if !voice_name.is_empty() {
            let _: &mut Command = cmd.arg("-v").arg(&voice_name);
        }
        let child: Child = cmd
            .arg("-r")
            .arg(wpm.to_string())
            .arg(text)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|err: io::Error| format!("spawn macOS say playback failed: {err}"))?;
        let res: VoiceSynthesisResult = VoiceSynthesisResult::new(
            config.get_active_tts_model_id().clone(),
            voice_name,
            String::new(),
            started.elapsed().as_millis() as u64,
            VOICE_BACKEND_MACOS_SAY.to_string(),
            true,
        );
        Ok((res, child, None))
    }

    /// Non-macOS fallback rejecting built-in offline `say` playback.
    ///
    /// # Arguments
    ///
    /// - `&str` - Unused text.
    /// - `&VoiceConfig` - Unused configuration.
    /// - `&[String]` - Unused OS voices.
    /// - `Instant` - Unused start timestamp.
    ///
    /// # Returns
    ///
    /// - `Result<(VoiceSynthesisResult, Child, Option<PathBuf>), String>` - Platform unsupported diagnostic.
    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "macos")))]
    fn spawn_os_say(
        &self,
        text: &str,
        config: &VoiceConfig,
        voices: &[String],
        started: Instant,
    ) -> Result<(VoiceSynthesisResult, Child, Option<PathBuf>), String> {
        let _: (&str, &VoiceConfig, &[String], Instant) = (text, config, voices, started);
        Err(ERR_VOICE_UNSUPPORTED_OS_TTS.to_string())
    }
}
