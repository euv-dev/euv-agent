use super::*;

/// Default construction for [`PersistentRawPcmPlayer`].
impl Default for PersistentRawPcmPlayer {
    /// Creates an idle persistent raw-PCM audio sink handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Unstarted persistent raw-PCM sink.
    fn default() -> Self {
        Self::new()
    }
}

/// Inherent implementation of [`PersistentRawPcmPlayer`].
impl PersistentRawPcmPlayer {
    /// Creates a new persistent raw-PCM audio player handle backed by `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready persistent raw-PCM audio sink handle.
    #[must_use]
    pub fn new() -> Self {
        let inner: PersistentRawPcmSinkInner = PersistentRawPcmSinkInner {
            #[cfg(not(target_arch = "wasm32"))]
            child: None,
            #[cfg(not(target_arch = "wasm32"))]
            stdin: None,
            sample_rate_hz: VOICE_DEFAULT_RAW_PCM_RATE,
            #[cfg(not(target_arch = "wasm32"))]
            generation: 0,
            #[cfg(not(target_arch = "wasm32"))]
            playing_until: None,
            #[cfg(not(target_arch = "wasm32"))]
            bound_output_route: detect_active_audio_output_route().to_u8(),
        };
        Self {
            inner: Arc::new(RwLock::new(inner)),
        }
    }

    /// Pre-warms or ensures the persistent `ffplay` raw-PCM sink is running at `sample_rate_hz`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Mono PCM sample rate in Hz.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when the persistent audio sink is hot and ready.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn ensure_warm(&self, sample_rate_hz: u32) -> Result<(), String> {
        let target_sr: u32 = sample_rate_hz.max(8_000);
        let active_route: u8 = detect_active_audio_output_route().to_u8();
        let mut guard: RwLockWriteGuard<'_, PersistentRawPcmSinkInner> = self.write_inner();
        let alive_same_rate: bool = guard.sample_rate_hz == target_sr
            && guard.bound_output_route == active_route
            && guard.stdin.is_some()
            && guard
                .child
                .as_mut()
                .is_some_and(|c: &mut Child| matches!(c.try_wait(), Ok(None)));
        if alive_same_rate {
            return Ok(());
        }
        Self::kill_locked(&mut guard);
        let mut child: Child = spawn_persistent_ffplay_raw_pcm_sink(target_sr)?;
        let stdin_pipe: Option<ChildStdin> = child.stdin.take();
        guard.child = Some(child);
        guard.stdin = stdin_pipe;
        guard.sample_rate_hz = target_sr;
        guard.bound_output_route = active_route;
        Ok(())
    }

    /// WebAssembly stub rejecting native raw-PCM audio sink pre-warming.
    ///
    /// # Arguments
    ///
    /// - `u32` - Ignored sample rate on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Unsupported error diagnostic on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    pub fn ensure_warm(&self, sample_rate_hz: u32) -> Result<(), String> {
        let _: u32 = sample_rate_hz;
        Err(ERR_VOICE_WASM_UNSUPPORTED.to_string())
    }

    /// Streams raw `s16le` mono PCM bytes straight into the persistent `ffplay` stdin pipe with 0ms inter-chunk silence and automatic broken-pipe respawn.
    ///
    /// # Arguments
    ///
    /// - `u32` - Mono PCM sample rate in Hz.
    /// - `&[u8]` - Raw little-endian signed 16-bit PCM byte slice.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` once written and flushed into the audio sink pipe.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn write_pcm(&self, sample_rate_hz: u32, pcm_le_bytes: &[u8]) -> Result<(), String> {
        if pcm_le_bytes.is_empty() {
            return Ok(());
        }
        let target_sr: u32 = sample_rate_hz.max(8_000);
        let active_route: u8 = detect_active_audio_output_route().to_u8();
        let (mut stdin_pipe, gen_id): (ChildStdin, u64) = {
            let mut guard: RwLockWriteGuard<'_, PersistentRawPcmSinkInner> = self.write_inner();
            let alive_same_rate: bool = guard.sample_rate_hz == target_sr
                && guard.bound_output_route == active_route
                && guard.stdin.is_some()
                && guard
                    .child
                    .as_mut()
                    .is_some_and(|c: &mut Child| matches!(c.try_wait(), Ok(None)));
            if !alive_same_rate {
                Self::kill_locked(&mut guard);
                let mut child: Child = spawn_persistent_ffplay_raw_pcm_sink(target_sr)?;
                let pipe: Option<ChildStdin> = child.stdin.take();
                guard.child = Some(child);
                guard.stdin = pipe;
                guard.sample_rate_hz = target_sr;
                guard.bound_output_route = active_route;
            }
            let Some(pipe) = guard.stdin.take() else {
                return Err(ERR_VOICE_NO_PLAYER.to_string());
            };
            (pipe, guard.generation)
        };
        let write_ok: bool =
            stdin_pipe.write_all(pcm_le_bytes).is_ok() && stdin_pipe.flush().is_ok();
        let mut active_pipe: Option<ChildStdin> = Some(stdin_pipe);
        let mut active_gen: u64 = gen_id;
        if !write_ok {
            let _: Option<ChildStdin> = active_pipe.take();
            let (respawn_pipe, next_gen): (Option<ChildStdin>, u64) = {
                let mut guard: RwLockWriteGuard<'_, PersistentRawPcmSinkInner> = self.write_inner();
                if guard.generation != gen_id {
                    return Ok(());
                }
                Self::kill_locked(&mut guard);
                let mut child: Child = spawn_persistent_ffplay_raw_pcm_sink(target_sr)?;
                let pipe: Option<ChildStdin> = child.stdin.take();
                guard.child = Some(child);
                guard.sample_rate_hz = target_sr;
                guard.bound_output_route = active_route;
                (pipe, guard.generation)
            };
            if let Some(mut pipe) = respawn_pipe {
                pipe.write_all(pcm_le_bytes)
                    .map_err(|err: io::Error| format!("write raw pcm sink failed: {err}"))?;
                pipe.flush()
                    .map_err(|err: io::Error| format!("flush raw pcm sink failed: {err}"))?;
                active_pipe = Some(pipe);
                active_gen = next_gen;
            }
        }
        let sample_count: u64 = (pcm_le_bytes.len() / 2) as u64;
        let dur_ms: u64 = sample_count
            .saturating_mul(1_000)
            .checked_div(u64::from(target_sr))
            .unwrap_or(0);
        let mut guard: RwLockWriteGuard<'_, PersistentRawPcmSinkInner> = self.write_inner();
        if guard.generation == active_gen {
            guard.stdin = active_pipe;
            let now: Instant = Instant::now();
            let base: Instant = guard
                .playing_until
                .filter(|t: &Instant| *t > now)
                .unwrap_or(now);
            guard.playing_until = base.checked_add(Duration::from_millis(dur_ms));
        }
        Ok(())
    }

    /// WebAssembly stub rejecting raw-PCM sink writes.
    ///
    /// # Arguments
    ///
    /// - `u32` - Ignored sample rate on WebAssembly.
    /// - `&[u8]` - Ignored PCM byte slice on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Unsupported error diagnostic on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    pub fn write_pcm(&self, sample_rate_hz: u32, pcm_le_bytes: &[u8]) -> Result<(), String> {
        let _: (u32, &[u8]) = (sample_rate_hz, pcm_le_bytes);
        Err(ERR_VOICE_WASM_UNSUPPORTED.to_string())
    }

    /// Returns `true` while previously streamed PCM audio is still estimated to be playing through the hardware buffer.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the persistent sink is actively outputting audio.
    #[must_use]
    pub fn is_playing(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let guard: RwLockReadGuard<'_, PersistentRawPcmSinkInner> = self.read_inner();
            guard
                .playing_until
                .is_some_and(|until: Instant| Instant::now() < until)
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }

    /// Immediately kills the persistent `ffplay` sink (`<15ms` hardware cut on barge-in) and clears playback timing.
    pub fn kill_and_reset(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut guard: RwLockWriteGuard<'_, PersistentRawPcmSinkInner> = self.write_inner();
            Self::kill_locked(&mut guard);
        }
    }

    /// Plays a 55ms pure-Rust acoustic feedback earcon asynchronously through the persistent audio sink without blocking the caller.
    ///
    /// # Arguments
    ///
    /// - `VoiceEarconKind` - Semantic chime kind (`CallConnected`, `SpeechEnded`, or `BargeIn`).
    pub fn play_earcon_nonblocking(&self, kind: VoiceEarconKind) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let sink: Self = self.clone();
            let _: JoinHandle<()> = spawn(move || {
                let _: Result<(), Box<dyn Any + Send>> =
                    catch_unwind(AssertUnwindSafe(move || {
                        let rate: u32 = {
                            let guard: RwLockReadGuard<'_, PersistentRawPcmSinkInner> =
                                sink.read_inner();
                            guard.sample_rate_hz.max(8_000)
                        };
                        let samples: Vec<i16> = generate_earcon_pcm_i16(kind, rate);
                        let bytes: Vec<u8> = pcm_i16_to_le_bytes(&samples);
                        let _: Result<(), String> = sink.write_pcm(rate, &bytes);
                    }));
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: VoiceEarconKind = kind;
        }
    }

    /// Internal locked kill helper terminating the child process immediately.
    ///
    /// # Arguments
    ///
    /// - `&mut PersistentRawPcmSinkInner` - Locked inner sink state.
    #[cfg(not(target_arch = "wasm32"))]
    fn kill_locked(guard: &mut PersistentRawPcmSinkInner) {
        guard.generation = guard.generation.saturating_add(1);
        let _: Option<ChildStdin> = guard.stdin.take();
        if let Some(mut child) = guard.child.take() {
            let _: Result<(), io::Error> = child.kill();
            let _: Result<ExitStatus, io::Error> = child.wait();
        }
        guard.playing_until = None;
    }

    /// Returns the currently configured mono PCM sample rate in Hz for this audio sink.
    ///
    /// # Returns
    ///
    /// - `u32` - Active PCM sample rate in Hz.
    #[must_use]
    pub fn sample_rate_hz(&self) -> u32 {
        let guard: RwLockReadGuard<'_, PersistentRawPcmSinkInner> = self.read_inner();
        guard.sample_rate_hz
    }

    /// Acquires a shared read guard over the raw-PCM sink state.
    ///
    /// # Returns
    ///
    /// - `RwLockReadGuard<'_, PersistentRawPcmSinkInner>` - Shared read guard.
    fn read_inner(&self) -> RwLockReadGuard<'_, PersistentRawPcmSinkInner> {
        let Self { inner } = self;
        safe_rwlock_read(inner)
    }

    /// Acquires an exclusive write guard over the raw-PCM sink state.
    ///
    /// # Returns
    ///
    /// - `RwLockWriteGuard<'_, PersistentRawPcmSinkInner>` - Exclusive write guard.
    #[cfg(not(target_arch = "wasm32"))]
    fn write_inner(&self) -> RwLockWriteGuard<'_, PersistentRawPcmSinkInner> {
        let Self { inner } = self;
        safe_rwlock_write(inner)
    }
}

/// Default construction for [`PersistentPiperDaemon`].
impl Default for PersistentPiperDaemon {
    /// Creates an unstarted persistent Piper streaming daemon handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Idle persistent Piper daemon handle.
    fn default() -> Self {
        Self::new()
    }
}

/// Inherent implementation of [`PersistentPiperDaemon`].
impl PersistentPiperDaemon {
    /// Creates a new persistent streaming Piper daemon handle backed by `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready persistent Piper daemon handle.
    #[must_use]
    pub fn new() -> Self {
        let inner: PersistentPiperDaemonInner = PersistentPiperDaemonInner {
            #[cfg(not(target_arch = "wasm32"))]
            child: None,
            #[cfg(not(target_arch = "wasm32"))]
            stdin: None,
            #[cfg(not(target_arch = "wasm32"))]
            model_path: None,
            #[cfg(not(target_arch = "wasm32"))]
            rate_bucket: tts_rate_to_speed_bucket(VOICE_TTS_RATE_DEFAULT),
            sample_rate_hz: VOICE_DEFAULT_RAW_PCM_RATE,
            #[cfg(not(target_arch = "wasm32"))]
            generation: 0,
            #[cfg(not(target_arch = "wasm32"))]
            pump_stop: None,
        };
        Self {
            inner: Arc::new(RwLock::new(inner)),
        }
    }

    /// Checks whether the active TTS configuration can be served by the long-lived `piper --output-raw` streaming daemon.
    ///
    /// # Arguments
    ///
    /// - `&VoiceConfig` - Active voice configuration.
    /// - `&Path` - Local voice models directory.
    ///
    /// # Returns
    ///
    /// - `Option<PathBuf>` - Resolved Piper `.onnx` weight path when both weights and `piper` binary are present.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn resolve_streamable_model(config: &VoiceConfig, models_dir: &Path) -> Option<PathBuf> {
        let model_id: &str = config.get_active_tts_model_id().as_str();
        let is_piper: bool =
            model_id == VOICE_MODEL_ID_PIPER_ZH || model_id == VOICE_MODEL_ID_PIPER_EN;
        if !is_piper {
            return None;
        }
        let spec: BuiltInVoiceModelSpec = find_voice_model_spec(model_id)?;
        let weight_file: PathBuf = resolve_voice_model_path(models_dir, &spec);
        if !weight_file.is_file() {
            return None;
        }
        let _: PathBuf = resolve_voice_runner_binary(&[VOICE_CMD_PIPER])?;
        let _: PathBuf = resolve_voice_runner_binary(&[VOICE_CMD_FFPLAY])?;
        Some(weight_file)
    }

    /// WebAssembly stub returning `None` for native Piper daemon resolution.
    ///
    /// # Arguments
    ///
    /// - `&VoiceConfig` - Ignored configuration on WebAssembly.
    /// - `&Path` - Ignored models directory on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Option<PathBuf>` - Always `None` on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn resolve_streamable_model(config: &VoiceConfig, models_dir: &Path) -> Option<PathBuf> {
        let _: (&VoiceConfig, &Path) = (config, models_dir);
        None
    }

    /// Ensures the persistent `piper --output-raw` daemon is running with hot weights and forwarding raw PCM directly into `sink`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Local Piper `.onnx` model path.
    /// - `f32` - Playback speech rate multiplier.
    /// - `PersistentRawPcmPlayer` - Target persistent raw-PCM sink receiving real-time audio blocks.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when the daemon is hot and ready for 0ms-reload text lines.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn ensure_warm(
        &self,
        model_path: &Path,
        tts_rate: f32,
        sink: PersistentRawPcmPlayer,
    ) -> Result<(), String> {
        let Some(piper_bin) = resolve_voice_runner_binary(&[VOICE_CMD_PIPER]) else {
            return Err(ERR_VOICE_PIPER_UNAVAILABLE.to_string());
        };
        prepare_runner_binary_for_exec(&piper_bin);
        let bucket: u16 = tts_rate_to_speed_bucket(tts_rate);
        let mut guard: RwLockWriteGuard<'_, PersistentPiperDaemonInner> = self.write_inner();
        let already_hot: bool = guard.rate_bucket == bucket
            && guard.model_path.as_deref() == Some(model_path)
            && guard.stdin.is_some()
            && !guard
                .pump_stop
                .as_ref()
                .is_some_and(|flag: &Arc<AtomicBool>| flag.load(Ordering::Acquire))
            && guard
                .child
                .as_mut()
                .is_some_and(|c: &mut Child| matches!(c.try_wait(), Ok(None)));
        if already_hot {
            return Ok(());
        }
        Self::kill_locked(&mut guard);
        let threads_str: String = optimal_voice_cpu_threads().to_string();
        let safe_rate: f32 = safe_clamp_f32(tts_rate, VOICE_TTS_RATE_MIN, VOICE_TTS_RATE_MAX);
        let length_scale: String = format!("{:.3}", 1.0 / safe_rate);
        let mut child: Child = Command::new(&piper_bin)
            .arg(VOICE_ARG_MODEL)
            .arg(model_path)
            .arg(VOICE_PIPER_ARG_OUTPUT_RAW)
            .arg(VOICE_PIPER_ARG_LENGTH_SCALE)
            .arg(&length_scale)
            .env(VOICE_ENV_OMP_NUM_THREADS, &threads_str)
            .env(VOICE_ENV_ORT_NUM_THREADS, &threads_str)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|err: io::Error| format!("spawn persistent piper daemon failed: {err}"))?;
        let stdin_pipe: Option<ChildStdin> = child.stdin.take();
        let stdout_pipe: Option<ChildStdout> = child.stdout.take();
        let stop_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let sr: u32 = guard.sample_rate_hz;
        if let Some(mut stdout_reader) = stdout_pipe {
            let pump_stop: Arc<AtomicBool> = Arc::clone(&stop_flag);
            let _: JoinHandle<()> = spawn(move || {
                let mut buf: Vec<u8> = vec![0u8; VOICE_PIPER_PUMP_BUF_BYTES];
                while !pump_stop.load(Ordering::Acquire) {
                    match stdout_reader.read(&mut buf) {
                        Ok(0) | Err(_) => {
                            pump_stop.store(true, Ordering::Release);
                            break;
                        }
                        Ok(n) => {
                            if pump_stop.load(Ordering::Acquire) {
                                break;
                            }
                            let _: Result<(), String> = sink.write_pcm(sr, &buf[..n]);
                        }
                    }
                }
            });
        }
        guard.child = Some(child);
        guard.stdin = stdin_pipe;
        guard.model_path = Some(model_path.to_path_buf());
        guard.rate_bucket = bucket;
        guard.pump_stop = Some(stop_flag);
        Ok(())
    }

    /// Streams one newline-terminated clause straight into the warm Piper daemon's `stdin` (0ms model reload).
    ///
    /// # Arguments
    ///
    /// - `&str` - Sanitized spoken clause to synthesize immediately.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` once flushed into Piper stdin.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn send_sentence(&self, text: &str) -> Result<(), String> {
        let single_line: String = text.split_whitespace().collect::<Vec<&str>>().join(" ");
        if single_line.is_empty() {
            return Ok(());
        }
        let (mut stdin_pipe, gen_id): (ChildStdin, u64) = {
            let mut guard: RwLockWriteGuard<'_, PersistentPiperDaemonInner> = self.write_inner();
            let Some(pipe) = guard.stdin.take() else {
                return Err(ERR_VOICE_PIPER_UNAVAILABLE.to_string());
            };
            (pipe, guard.generation)
        };
        let payload: String = format!("{single_line}\n");
        let write_ok: bool =
            stdin_pipe.write_all(payload.as_bytes()).is_ok() && stdin_pipe.flush().is_ok();
        let mut guard: RwLockWriteGuard<'_, PersistentPiperDaemonInner> = self.write_inner();
        if !write_ok {
            if guard.generation == gen_id {
                Self::kill_locked(&mut guard);
            }
            return Err(ERR_VOICE_PIPER_UNAVAILABLE.to_string());
        }
        if guard.generation == gen_id {
            guard.stdin = Some(stdin_pipe);
        }
        Ok(())
    }

    /// Terminates the persistent Piper daemon and its stdout forwarding pump immediately.
    pub fn kill_and_reset(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut guard: RwLockWriteGuard<'_, PersistentPiperDaemonInner> = self.write_inner();
            Self::kill_locked(&mut guard);
        }
    }

    /// Internal locked kill helper for the Piper daemon.
    ///
    /// # Arguments
    ///
    /// - `&mut PersistentPiperDaemonInner` - Locked daemon state.
    #[cfg(not(target_arch = "wasm32"))]
    fn kill_locked(guard: &mut PersistentPiperDaemonInner) {
        guard.generation = guard.generation.saturating_add(1);
        if let Some(flag) = guard.pump_stop.take() {
            flag.store(true, Ordering::Release);
        }
        let _: Option<ChildStdin> = guard.stdin.take();
        if let Some(mut child) = guard.child.take() {
            let _: Result<(), io::Error> = child.kill();
            let _: Result<ExitStatus, io::Error> = child.wait();
        }
        guard.model_path = None;
    }

    /// Returns the configured raw PCM output sample rate in Hz for the persistent Piper daemon.
    ///
    /// # Returns
    ///
    /// - `u32` - Mono PCM sample rate in Hz (`22_050` default).
    #[must_use]
    pub fn sample_rate_hz(&self) -> u32 {
        let guard: RwLockReadGuard<'_, PersistentPiperDaemonInner> = self.read_inner();
        guard.sample_rate_hz
    }

    /// Acquires a shared read guard over the Piper daemon state.
    ///
    /// # Returns
    ///
    /// - `RwLockReadGuard<'_, PersistentPiperDaemonInner>` - Shared read guard.
    fn read_inner(&self) -> RwLockReadGuard<'_, PersistentPiperDaemonInner> {
        let Self { inner } = self;
        safe_rwlock_read(inner)
    }

    /// Acquires an exclusive write guard over the Piper daemon state.
    ///
    /// # Returns
    ///
    /// - `RwLockWriteGuard<'_, PersistentPiperDaemonInner>` - Exclusive write guard.
    #[cfg(not(target_arch = "wasm32"))]
    fn write_inner(&self) -> RwLockWriteGuard<'_, PersistentPiperDaemonInner> {
        let Self { inner } = self;
        safe_rwlock_write(inner)
    }
}

/// Implements [`Drop`] for [`PersistentRawPcmSinkInner`].
impl Drop for PersistentRawPcmSinkInner {
    /// Terminates any lingering `ffplay` raw-PCM sink process when the voice engine drops.
    fn drop(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        PersistentRawPcmPlayer::kill_locked(self);
    }
}

/// Implements [`Drop`] for [`PersistentPiperDaemonInner`].
impl Drop for PersistentPiperDaemonInner {
    /// Terminates any lingering `piper --output-raw` streaming daemon when the voice engine drops.
    fn drop(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        PersistentPiperDaemon::kill_locked(self);
    }
}
