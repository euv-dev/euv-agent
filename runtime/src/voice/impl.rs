use super::*;

/// Inherent implementation of [`AudioOutputRoute`].
impl AudioOutputRoute {
    /// Returns `true` when this route targets an external headset (`Headphones` or `Bluetooth`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for wired/USB headphones or Bluetooth audio devices.
    #[must_use]
    pub fn is_external_headset(self) -> bool {
        matches!(self, Self::Headphones | Self::Bluetooth)
    }

    /// Returns `true` when this route targets the built-in loudspeaker.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `self == AudioOutputRoute::Speaker`.
    #[must_use]
    pub fn is_speaker(self) -> bool {
        matches!(self, Self::Speaker)
    }

    /// Serializes this route to its canonical lowercase wire identifier (`speaker`, `earpiece`, `headphones`, `bluetooth`).
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical wire identifier string.
    #[must_use]
    pub fn as_wire_str(self) -> &'static str {
        match self {
            Self::Speaker => AUDIO_ROUTE_WIRE_SPEAKER,
            Self::Earpiece => AUDIO_ROUTE_WIRE_EARPIECE,
            Self::Headphones => AUDIO_ROUTE_WIRE_HEADPHONES,
            Self::Bluetooth => AUDIO_ROUTE_WIRE_BLUETOOTH,
        }
    }

    /// Parses a platform bridge or wire route string into an [`AudioOutputRoute`], defaulting safely to [`AudioOutputRoute::Speaker`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Wire string from Android/iOS bridge or configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Parsed [`AudioOutputRoute`].
    #[must_use]
    pub fn from_wire_str(raw: &str) -> Self {
        let lower: String = raw.trim().to_ascii_lowercase();
        match lower.as_str() {
            AUDIO_ROUTE_WIRE_BLUETOOTH => Self::Bluetooth,
            AUDIO_ROUTE_WIRE_HEADPHONES => Self::Headphones,
            AUDIO_ROUTE_WIRE_EARPIECE => Self::Earpiece,
            AUDIO_ROUTE_WIRE_SPEAKER => Self::Speaker,
            _ => classify_audio_output_device_name(&lower),
        }
    }

    /// Encodes this route into a compact `u8` for lock-free atomic caching.
    ///
    /// # Returns
    ///
    /// - `u8` - Compact integer discriminant (`0..=3`).
    #[must_use]
    pub(crate) fn to_u8(self) -> u8 {
        match self {
            Self::Speaker => 0,
            Self::Earpiece => 1,
            Self::Headphones => 2,
            Self::Bluetooth => 3,
        }
    }

    /// Decodes a compact cached `u8` discriminant back into an [`AudioOutputRoute`].
    ///
    /// # Arguments
    ///
    /// - `u8` - Cached atomic discriminant.
    ///
    /// # Returns
    ///
    /// - `Self` - Decoded [`AudioOutputRoute`].
    #[must_use]
    pub(crate) fn from_u8(raw: u8) -> Self {
        match raw {
            1 => Self::Earpiece,
            2 => Self::Headphones,
            3 => Self::Bluetooth,
            _ => Self::Speaker,
        }
    }
}

/// Lock-free atomic audio meter operations for real-time 60fps Voice Call orb telemetry.
impl VoiceAudioMeterAtomic {
    /// Creates a silent lock-free audio meter initialized to zero energy.
    ///
    /// # Returns
    ///
    /// - `Self` - Silent atomic audio meter.
    #[must_use]
    pub(crate) fn new() -> Self {
        Self {
            rms_q: AtomicU8::new(0),
            bands_q: [
                AtomicU8::new(0),
                AtomicU8::new(0),
                AtomicU8::new(0),
                AtomicU8::new(0),
                AtomicU8::new(0),
                AtomicU8::new(0),
                AtomicU8::new(0),
                AtomicU8::new(0),
            ],
            source_tag: AtomicU8::new(VOICE_METER_SOURCE_SILENT),
        }
    }

    /// Encodes a unit float `0.0..=1.0` using sqrt companding into `0..=255` for fine quiet-range precision.
    ///
    /// # Arguments
    ///
    /// - `f32` - Normalized unit amplitude.
    ///
    /// # Returns
    ///
    /// - `u8` - Quantized byte value.
    #[must_use]
    fn encode_unit(value: f32) -> u8 {
        let clamped: f32 = safe_clamp_f32(value, 0.0, 1.0);
        let scaled: f32 = clamped.sqrt() * 255.0;
        safe_clamp_f32(scaled.round(), 0.0, 255.0) as u8
    }

    /// Decodes a sqrt-companded `0..=255` byte back into a unit float `0.0..=1.0`.
    ///
    /// # Arguments
    ///
    /// - `u8` - Quantized byte value.
    ///
    /// # Returns
    ///
    /// - `f32` - Reconstructed normalized unit amplitude.
    #[must_use]
    fn decode_unit(raw: u8) -> f32 {
        let norm: f32 = f32::from(raw) / 255.0;
        safe_clamp_f32(norm * norm, 0.0, 1.0)
    }

    /// Publishes a live [`VoiceAudioMeterSample`] atomically without acquiring any lock.
    ///
    /// # Arguments
    ///
    /// - `VoiceAudioMeterSample` - Real-time RMS, 8-band spectrum, and audio source sample.
    pub(crate) fn publish(&self, sample: VoiceAudioMeterSample) {
        let Self {
            rms_q,
            bands_q,
            source_tag,
        } = self;
        let tag: u8 = match sample.get_source() {
            VoiceAudioMeterSource::Silent => VOICE_METER_SOURCE_SILENT,
            VoiceAudioMeterSource::Mic => VOICE_METER_SOURCE_MIC,
            VoiceAudioMeterSource::Tts => VOICE_METER_SOURCE_TTS,
        };
        rms_q.store(Self::encode_unit(sample.get_rms()), Ordering::Release);
        let bands: [f32; VOICE_AUDIO_METER_BANDS] = sample.get_bands();
        for (slot, &val) in bands_q.iter().zip(bands.iter()) {
            slot.store(Self::encode_unit(val), Ordering::Release);
        }
        source_tag.store(tag, Ordering::Release);
    }

    /// Reads the latest published [`VoiceAudioMeterSample`] atomically without acquiring any lock.
    ///
    /// # Returns
    ///
    /// - `VoiceAudioMeterSample` - Current live RMS, 8-band spectrum, and source snapshot.
    #[must_use]
    pub(crate) fn snapshot(&self) -> VoiceAudioMeterSample {
        let Self {
            rms_q,
            bands_q,
            source_tag,
        } = self;
        let source: VoiceAudioMeterSource = match source_tag.load(Ordering::Acquire) {
            VOICE_METER_SOURCE_MIC => VoiceAudioMeterSource::Mic,
            VOICE_METER_SOURCE_TTS => VoiceAudioMeterSource::Tts,
            _ => VoiceAudioMeterSource::Silent,
        };
        if source == VoiceAudioMeterSource::Silent {
            return VoiceAudioMeterSample::default();
        }
        let rms: f32 = Self::decode_unit(rms_q.load(Ordering::Acquire));
        let mut bands: [f32; VOICE_AUDIO_METER_BANDS] = [0.0; VOICE_AUDIO_METER_BANDS];
        for (idx, slot) in bands_q.iter().enumerate() {
            bands[idx] = Self::decode_unit(slot.load(Ordering::Acquire));
        }
        VoiceAudioMeterSample::new(rms, bands, source)
    }

    /// Resets the atomic audio meter back to `Silent` with zero energy.
    pub(crate) fn reset(&self) {
        self.publish(VoiceAudioMeterSample::default());
    }

    /// Resets the atomic audio meter to `Silent` only when its currently published source matches `expected`.
    ///
    /// # Arguments
    ///
    /// - `VoiceAudioMeterSource` - Expected source tag to clear.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn reset_if_source(&self, expected: VoiceAudioMeterSource) {
        let Self { source_tag, .. } = self;
        let expected_tag: u8 = match expected {
            VoiceAudioMeterSource::Silent => VOICE_METER_SOURCE_SILENT,
            VoiceAudioMeterSource::Mic => VOICE_METER_SOURCE_MIC,
            VoiceAudioMeterSource::Tts => VOICE_METER_SOURCE_TTS,
        };
        if source_tag.load(Ordering::Acquire) == expected_tag {
            self.reset();
        }
    }
}

/// Default construction for [`VoicePhraseAudioCache`].
impl Default for VoicePhraseAudioCache {
    /// Creates an in-memory LRU phrase synthesis cache with the default 64-entry capacity.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty thread-safe phrase audio cache.
    fn default() -> Self {
        Self::new(VOICE_PHRASE_CACHE_CAPACITY)
    }
}

/// Inherent implementation of [`VoicePhraseAudioCache`].
impl VoicePhraseAudioCache {
    /// Creates a new thread-safe RAM LRU phrase audio cache bounded to `capacity` entries.
    ///
    /// # Arguments
    ///
    /// - `usize` - Maximum number of cached phrase entries (`>= 1`).
    ///
    /// # Returns
    ///
    /// - `Self` - Ready LRU phrase cache backed by `tokio::sync::RwLock`.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        let cap: usize = capacity.max(1);
        let inner: VoicePhraseCacheInner = VoicePhraseCacheInner {
            capacity: cap,
            entries: HashMap::with_capacity(cap),
            lru_order: VecDeque::with_capacity(cap),
            hits: 0,
            misses: 0,
        };
        Self {
            inner: Arc::new(RwLock::new(inner)),
            hits_atomic: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Looks up cached raw PCM audio for `(model_id, tts_rate, text)` with 0ms hit latency and updates LRU recency.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active TTS model identifier.
    /// - `f32` - Active TTS playback rate multiplier.
    /// - `&str` - Spoken phrase text.
    ///
    /// # Returns
    ///
    /// - `Option<CachedPcmAudio>` - Cloned shared PCM buffer on cache hit.
    #[must_use]
    pub fn get(&self, model_id: &str, tts_rate: f32, text: &str) -> Option<CachedPcmAudio> {
        let normalized: String = normalize_phrase_cache_text(text);
        if normalized.is_empty() || normalized.chars().count() > VOICE_PHRASE_CACHE_MAX_CHARS {
            return None;
        }
        let key: VoicePhraseCacheKey = VoicePhraseCacheKey {
            model_id: model_id.to_string(),
            speed_bucket: tts_rate_to_speed_bucket(tts_rate),
            normalized_text: normalized,
        };
        let mut guard: RwLockWriteGuard<'_, VoicePhraseCacheInner> = self.write_inner();
        if let Some(found) = guard.entries.get(&key).cloned() {
            if let Some(pos) = guard
                .lru_order
                .iter()
                .position(|k: &VoicePhraseCacheKey| k == &key)
            {
                let _: Option<VoicePhraseCacheKey> = guard.lru_order.remove(pos);
            }
            guard.lru_order.push_back(key);
            guard.hits = guard.hits.saturating_add(1);
            let Self { hits_atomic, .. } = self;
            let _: u64 = hits_atomic.fetch_add(1, Ordering::Relaxed);
            Some(found)
        } else {
            guard.misses = guard.misses.saturating_add(1);
            None
        }
    }

    /// Inserts synthesized raw PCM audio into the RAM LRU cache when the phrase length is within `VOICE_PHRASE_CACHE_MAX_CHARS` (`<= 24` chars), evicting the least-recently-used entry when full.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active TTS model identifier.
    /// - `f32` - Active TTS playback rate multiplier.
    /// - `&str` - Spoken phrase text.
    /// - `CachedPcmAudio` - Synthesized PCM sample rate and shared byte buffer.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when stored in the cache, `false` when skipped due to length bounds.
    pub fn insert(&self, model_id: &str, tts_rate: f32, text: &str, audio: CachedPcmAudio) -> bool {
        let normalized: String = normalize_phrase_cache_text(text);
        if normalized.is_empty() || normalized.chars().count() > VOICE_PHRASE_CACHE_MAX_CHARS {
            return false;
        }
        let key: VoicePhraseCacheKey = VoicePhraseCacheKey {
            model_id: model_id.to_string(),
            speed_bucket: tts_rate_to_speed_bucket(tts_rate),
            normalized_text: normalized,
        };
        let mut guard: RwLockWriteGuard<'_, VoicePhraseCacheInner> = self.write_inner();
        if guard.entries.contains_key(&key) {
            if let Some(pos) = guard
                .lru_order
                .iter()
                .position(|k: &VoicePhraseCacheKey| k == &key)
            {
                let _: Option<VoicePhraseCacheKey> = guard.lru_order.remove(pos);
            }
            let _: Option<CachedPcmAudio> = guard.entries.insert(key.clone(), audio);
            guard.lru_order.push_back(key);
            return true;
        }
        while guard.entries.len() >= guard.capacity {
            if let Some(oldest) = guard.lru_order.pop_front() {
                let _: Option<CachedPcmAudio> = guard.entries.remove(&oldest);
            } else {
                break;
            }
        }
        let _: Option<CachedPcmAudio> = guard.entries.insert(key.clone(), audio);
        guard.lru_order.push_back(key);
        true
    }

    /// Returns `(hits, misses, cached_entries)` telemetry counters for this phrase cache.
    ///
    /// # Returns
    ///
    /// - `(u64, u64, usize)` - Cumulative hits, cumulative misses, and current cached entry count.
    #[must_use]
    pub fn stats(&self) -> (u64, u64, usize) {
        let guard: RwLockReadGuard<'_, VoicePhraseCacheInner> = self.read_inner();
        (guard.hits, guard.misses, guard.entries.len())
    }

    /// Returns cumulative 0ms cache hit count for HUD telemetry.
    ///
    /// # Returns
    ///
    /// - `u64` - Total phrase cache hits.
    #[must_use]
    pub fn hits(&self) -> u64 {
        let Self { hits_atomic, .. } = self;
        hits_atomic.load(Ordering::Relaxed)
    }

    /// Clears all cached entries without resetting lifetime hit telemetry.
    pub fn clear(&self) {
        let mut guard: RwLockWriteGuard<'_, VoicePhraseCacheInner> = self.write_inner();
        guard.entries.clear();
        guard.lru_order.clear();
    }

    /// Acquires a shared read guard over the phrase cache.
    ///
    /// # Returns
    ///
    /// - `RwLockReadGuard<'_, VoicePhraseCacheInner>` - Shared read guard.
    fn read_inner(&self) -> RwLockReadGuard<'_, VoicePhraseCacheInner> {
        let Self { inner, .. } = self;
        safe_rwlock_read(inner)
    }

    /// Acquires an exclusive write guard over the phrase cache.
    ///
    /// # Returns
    ///
    /// - `RwLockWriteGuard<'_, VoicePhraseCacheInner>` - Exclusive write guard.
    fn write_inner(&self) -> RwLockWriteGuard<'_, VoicePhraseCacheInner> {
        let Self { inner, .. } = self;
        safe_rwlock_write(inner)
    }
}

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
        let mut guard: RwLockWriteGuard<'_, PersistentRawPcmSinkInner> = self.write_inner();
        let alive_same_rate: bool = guard.sample_rate_hz == target_sr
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
        let (mut stdin_pipe, gen_id): (ChildStdin, u64) = {
            let mut guard: RwLockWriteGuard<'_, PersistentRawPcmSinkInner> = self.write_inner();
            let alive_same_rate: bool = guard.sample_rate_hz == target_sr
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
                        Ok(0) | Err(_) => break,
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

/// Inherent implementation of [`OrderedPcmPlaybackQueue`].
impl OrderedPcmPlaybackQueue {
    /// Creates an empty ordered playback queue pinned to `generation_id`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Initial active turn generation counter.
    ///
    /// # Returns
    ///
    /// - `Self` - Fresh ordered playback buffer starting at sequence `0`.
    #[must_use]
    pub fn new(generation_id: u64) -> Self {
        Self {
            generation_id,
            next_play_seq: 0,
            ready: BTreeMap::new(),
        }
    }

    /// Resets the queue for a new barge-in generation, instantly discarding all buffered pre-interrupt audio chunks.
    ///
    /// # Arguments
    ///
    /// - `u64` - New active generation identifier.
    pub fn reset(&mut self, next_generation_id: u64) {
        let Self {
            generation_id,
            next_play_seq,
            ready,
        } = self;
        *generation_id = next_generation_id;
        *next_play_seq = 0;
        ready.clear();
    }

    /// Inserts a completed parallel prefetch chunk into the ordered map, silently rejecting stale generations or already-played sequences.
    ///
    /// # Arguments
    ///
    /// - `SynthesizedPcmChunk` - Synthesized PCM chunk produced by a parallel worker.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if accepted into the active generation playback buffer.
    pub fn push_synthesized(&mut self, chunk: SynthesizedPcmChunk) -> bool {
        let Self {
            generation_id,
            next_play_seq,
            ready,
        } = self;
        if chunk.get_generation_id() != *generation_id || chunk.get_seq() < *next_play_seq {
            return false;
        }
        let seq: u64 = chunk.get_seq();
        let _: Option<SynthesizedPcmChunk> = ready.insert(seq, chunk);
        true
    }

    /// Pops the next strictly in-order chunk (`seq == next_play_seq`) when ready, advancing the playback cursor.
    ///
    /// # Returns
    ///
    /// - `Option<SynthesizedPcmChunk>` - Next sequential PCM chunk ready for gapless hardware output.
    pub fn pop_next_ready(&mut self) -> Option<SynthesizedPcmChunk> {
        let Self {
            next_play_seq,
            ready,
            ..
        } = self;
        let next_chunk: SynthesizedPcmChunk = ready.remove(next_play_seq)?;
        *next_play_seq = next_play_seq.saturating_add(1);
        Some(next_chunk)
    }

    /// Returns the number of prefetched PCM chunks currently buffered awaiting playback.
    ///
    /// # Returns
    ///
    /// - `usize` - Buffered ready chunk count.
    #[must_use]
    pub fn pending_count(&self) -> usize {
        let Self { ready, .. } = self;
        ready.len()
    }
}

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
            pcm_player,
            speaking_async_active,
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
            || pcm_player.is_playing()
            || speaking_async_active.load(Ordering::Acquire)
            || invoke_native_tts_is_speaking_hook()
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

    /// Detaches any tracked playback child and temp file under the lock so blocking `kill`/`wait`/JNI/unlink execute outside `VoiceEngineInner`.
    ///
    /// # Returns
    ///
    /// - `VoicePlaybackCleanup` - Detached playback resources to clean up after dropping the lock.
    #[cfg(not(target_arch = "wasm32"))]
    fn take_playback_cleanup_locked(&mut self) -> VoicePlaybackCleanup {
        let Self {
            playback_child,
            playback_temp_file,
            pcm_player,
            piper_daemon,
            speaking_async_active,
            meter_cancel,
            ..
        } = self;
        speaking_async_active.store(false, Ordering::Release);
        meter_cancel.store(true, Ordering::Release);
        *meter_cancel = Arc::new(AtomicBool::new(false));
        VoicePlaybackCleanup {
            child: playback_child.take(),
            temp_file: playback_temp_file.take(),
            pcm_player: pcm_player.clone(),
            piper_daemon: piper_daemon.clone(),
        }
    }

    /// WebAssembly playback stop no-op.
    #[cfg(target_arch = "wasm32")]
    fn take_playback_cleanup_locked(&mut self) {}
}

/// Runs detached playback cleanup (`kill`, `wait`, temp unlink, JNI stop, persistent sink reset) outside [`VoiceEngineInner`].
#[cfg(not(target_arch = "wasm32"))]
impl VoicePlaybackCleanup {
    /// Executes all detached playback teardown steps without holding the engine lock.
    ///
    /// # Arguments
    ///
    /// - `Self` - Detached playback resources.
    pub(crate) fn run(self) {
        let Self {
            child,
            temp_file,
            pcm_player,
            piper_daemon,
        } = self;
        invoke_native_tts_stop_hook();
        if let Some(mut proc_child) = child {
            let _: Result<(), io::Error> = proc_child.kill();
            let _: Result<ExitStatus, io::Error> = proc_child.wait();
        }
        if let Some(tmp) = temp_file {
            let _: Result<(), io::Error> = fs::remove_file(tmp);
        }
        pcm_player.kill_and_reset();
        piper_daemon.kill_and_reset();
    }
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
        let sanitized_cfg: VoiceConfig = config.sanitized();
        let initial_ready: bool = Self::compute_active_models_ready(&sanitized_cfg, &[]);
        let phrase_cache: VoicePhraseAudioCache = VoicePhraseAudioCache::default();
        let phrase_cache_hits: Arc<AtomicU64> = Arc::clone(&phrase_cache.hits_atomic);
        let audio_meter: Arc<VoiceAudioMeterAtomic> = Arc::new(VoiceAudioMeterAtomic::new());
        let inner: VoiceEngineInner = VoiceEngineInner {
            config: sanitized_cfg,
            models_dir,
            fallback_api_base_url: String::new(),
            fallback_api_key: String::new(),
            last_error: None,
            cached_runners: Vec::new(),
            cached_installed_models: Vec::new(),
            installed_models_loaded: false,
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
            #[cfg(not(target_arch = "wasm32"))]
            record_kind: VOICE_RECORDER_KIND_FFMPEG,
            #[cfg(not(target_arch = "wasm32"))]
            speaking_async_active: Arc::new(AtomicBool::new(false)),
            #[cfg(not(target_arch = "wasm32"))]
            meter_cancel: Arc::new(AtomicBool::new(false)),
            phrase_cache,
            pcm_player: PersistentRawPcmPlayer::new(),
            piper_daemon: PersistentPiperDaemon::new(),
        };
        Self {
            inner: Arc::new(RwLock::new(inner)),
            audio_meter,
            playback_generation: Arc::new(AtomicU64::new(0)),
            cached_active_models_ready: Arc::new(AtomicBool::new(initial_ready)),
            phrase_cache_hits,
            #[cfg(not(target_arch = "wasm32"))]
            active_downloads: Arc::new(RwLock::new(BTreeSet::new())),
        }
    }

    /// Returns the current monotonic TTS playback generation counter.
    ///
    /// # Returns
    ///
    /// - `u64` - Current generation value; incremented on every new playback start or explicit stop.
    #[must_use]
    pub fn playback_generation(&self) -> u64 {
        let Self {
            playback_generation,
            ..
        } = self;
        playback_generation.load(Ordering::Acquire)
    }

    /// Atomically increments the TTS playback generation counter so any in-flight background synthesis worker aborts before starting playback.
    ///
    /// # Returns
    ///
    /// - `u64` - Newly allocated monotonic generation value.
    pub fn advance_playback_generation(&self) -> u64 {
        let Self {
            playback_generation,
            ..
        } = self;
        playback_generation
            .fetch_add(1, Ordering::AcqRel)
            .wrapping_add(1)
    }

    /// Stores active LLM `ModelProviderProfile` credentials as fallback for OpenAI-compatible voice synthesis and transcription whenever `VoiceConfig` leaves its own credentials blank.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active LLM provider OpenAI-compatible API base URL.
    /// - `&str` - Active LLM provider API key or `{secret:...}` / `{env:...}` reference.
    pub fn set_fallback_llm_credentials(&self, api_base_url: &str, api_key: &str) {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        guard.fallback_api_base_url = api_base_url.trim().to_string();
        guard.fallback_api_key = api_key.trim().to_string();
    }

    /// Reads the latest lock-free real-time audio meter sample (`rms`, 8 frequency bands, and active source) without acquiring any lock.
    ///
    /// # Returns
    ///
    /// - `VoiceAudioMeterSample` - Live mic or TTS audio envelope sample.
    #[must_use]
    pub fn audio_meter_snapshot(&self) -> VoiceAudioMeterSample {
        let Self { audio_meter, .. } = self;
        audio_meter.snapshot()
    }

    /// Computes and publishes a real-time 16 kHz PCM audio meter sample atomically for 60fps Voice Call orb rendering.
    ///
    /// # Arguments
    ///
    /// - `&[i16]` - Mono 16-bit PCM sample slice.
    /// - `VoiceAudioMeterSource` - Source tag (`Silent`, `Mic`, or `Tts`).
    pub fn publish_audio_meter_pcm(&self, pcm_i16: &[i16], source: VoiceAudioMeterSource) {
        let Self { audio_meter, .. } = self;
        let sample: VoiceAudioMeterSample = compute_pcm_meter_sample(pcm_i16, source);
        audio_meter.publish(sample);
    }

    /// Computes and publishes a real-time PCM audio meter sample at `sample_rate_hz` atomically.
    ///
    /// # Arguments
    ///
    /// - `&[i16]` - Mono 16-bit PCM sample slice.
    /// - `u32` - PCM sample rate in Hz.
    /// - `VoiceAudioMeterSource` - Source tag (`Silent`, `Mic`, or `Tts`).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn publish_audio_meter_pcm_at_rate(
        &self,
        pcm_i16: &[i16],
        sample_rate_hz: u32,
        source: VoiceAudioMeterSource,
    ) {
        let Self { audio_meter, .. } = self;
        let sample: VoiceAudioMeterSample =
            compute_pcm_meter_sample_at_rate(pcm_i16, sample_rate_hz, source);
        audio_meter.publish(sample);
    }

    /// Resets the lock-free audio meter back to `Silent` with zero energy.
    pub fn reset_audio_meter(&self) {
        let Self { audio_meter, .. } = self;
        audio_meter.reset();
    }

    /// Spawns a paced 20ms-slice audio meter publisher for a playing WAV file so TTS playback drives live orb animation cleanly and stops immediately when `cancel` flips.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Local WAV file being played.
    /// - `Arc<AtomicBool>` - Cooperative cancellation flag flipped on `stop_speaking`.
    #[cfg(not(target_arch = "wasm32"))]
    fn spawn_paced_wav_meter(&self, wav_path: &Path, cancel: Arc<AtomicBool>) {
        let Self { audio_meter, .. } = self;
        let Ok(wav_bytes) = fs::read(wav_path) else {
            return;
        };
        let Some((sample_rate_hz, pcm_bytes)) = parse_wav_pcm_bytes(&wav_bytes) else {
            return;
        };
        let meter: Arc<VoiceAudioMeterAtomic> = Arc::clone(audio_meter);
        let _: JoinHandle<()> = spawn(move || {
            let sr: u32 = sample_rate_hz.max(8_000);
            let samples_per_slice: usize =
                ((u64::from(sr).saturating_mul(VOICE_METER_SLICE_MS)) / 1_000).max(160) as usize;
            let bytes_per_slice: usize = samples_per_slice.saturating_mul(2);
            let mut offset: usize = 0;
            let mut slice_i16: Vec<i16> = Vec::with_capacity(samples_per_slice);
            while offset < pcm_bytes.len() && !cancel.load(Ordering::Acquire) {
                let end: usize = (offset.saturating_add(bytes_per_slice)).min(pcm_bytes.len());
                let chunk: &[u8] = &pcm_bytes[offset..end];
                slice_i16.clear();
                let (pairs, _): (&[[u8; 2]], &[u8]) = chunk.as_chunks::<2>();
                for pair in pairs.iter() {
                    slice_i16.push(i16::from_le_bytes(*pair));
                }
                let sample: VoiceAudioMeterSample =
                    compute_pcm_meter_sample_at_rate(&slice_i16, sr, VoiceAudioMeterSource::Tts);
                meter.publish(sample);
                offset = end;
                sleep(Duration::from_millis(VOICE_METER_SLICE_MS));
            }
            meter.reset_if_source(VoiceAudioMeterSource::Tts);
        });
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

    /// Returns a cloned handle to the RAM LRU phrase synthesis cache.
    ///
    /// # Returns
    ///
    /// - `VoicePhraseAudioCache` - Shared thread-safe phrase audio cache.
    #[must_use]
    pub fn phrase_cache(&self) -> VoicePhraseAudioCache {
        let guard: RwLockReadGuard<'_, VoiceEngineInner> = self.read_inner();
        guard.phrase_cache.clone()
    }

    /// Returns a cloned handle to the persistent gapless raw-PCM audio sink.
    ///
    /// # Returns
    ///
    /// - `PersistentRawPcmPlayer` - Shared thread-safe raw-PCM audio player.
    #[must_use]
    pub fn pcm_player(&self) -> PersistentRawPcmPlayer {
        let guard: RwLockReadGuard<'_, VoiceEngineInner> = self.read_inner();
        guard.pcm_player.clone()
    }

    /// Returns a cloned handle to the persistent streaming Piper TTS daemon.
    ///
    /// # Returns
    ///
    /// - `PersistentPiperDaemon` - Shared thread-safe Piper streaming daemon handle.
    #[must_use]
    pub fn piper_daemon(&self) -> PersistentPiperDaemon {
        let guard: RwLockReadGuard<'_, VoiceEngineInner> = self.read_inner();
        guard.piper_daemon.clone()
    }

    /// Returns the human-readable execution pipeline badge matching the active TTS backend (`"Persistent Stream"`, `"Parallel Prefetch"`, or `"Cloud API Stream"`).
    ///
    /// # Returns
    ///
    /// - `&'static str` - Active low-latency TTS pipeline mode label.
    #[must_use]
    pub fn active_pipeline_mode_label(&self) -> &'static str {
        let (cfg, models_dir): (VoiceConfig, PathBuf) = {
            let guard: RwLockReadGuard<'_, VoiceEngineInner> = self.read_inner();
            (guard.config.clone(), guard.models_dir.clone())
        };
        if cfg.get_active_tts_model_id().as_str() == VOICE_MODEL_ID_API_TTS {
            return VOICE_PIPELINE_LABEL_API;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if resolve_sherpa_capi_library().is_some()
            && build_warm_sherpa_model_spec(&cfg, &models_dir).is_some()
        {
            return VOICE_PIPELINE_LABEL_PERSISTENT;
        }
        if PersistentPiperDaemon::resolve_streamable_model(&cfg, &models_dir).is_some() {
            VOICE_PIPELINE_LABEL_PERSISTENT
        } else {
            VOICE_PIPELINE_LABEL_PREFETCH
        }
    }

    /// Asynchronously pre-warms the persistent resident `libsherpa-onnx-c-api` TTS engine in the background so the first utterance synthesizes immediately without cold model loading.
    pub fn warmup_tts_engine(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let engine: Self = self.clone();
            let _: JoinHandle<()> = spawn(move || {
                let (cfg, models_dir): (VoiceConfig, PathBuf) = {
                    let guard: RwLockReadGuard<'_, VoiceEngineInner> = engine.read_inner();
                    (guard.config.clone(), guard.models_dir.clone())
                };
                let _: Result<(), String> = warmup_warm_sherpa_tts(&cfg, &models_dir);
            });
        }
    }

    /// Asynchronously pre-warms the persistent raw-PCM audio sink, persistent warm `libsherpa-onnx-c-api` engine, persistent Piper streaming daemon (when selected), runner discovery cache, and OS page cache on active local STT/TTS model weight files during call start.
    pub fn prewarm_for_voice_call(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let engine: Self = self.clone();
            let _: JoinHandle<()> = spawn(move || {
                let _: Result<(), Box<dyn Any + Send>> =
                    catch_unwind(AssertUnwindSafe(move || {
                        let (cfg, models_dir, sink, piper): (
                            VoiceConfig,
                            PathBuf,
                            PersistentRawPcmPlayer,
                            PersistentPiperDaemon,
                        ) = {
                            let guard: RwLockReadGuard<'_, VoiceEngineInner> = engine.read_inner();
                            (
                                guard.config.clone(),
                                guard.models_dir.clone(),
                                guard.pcm_player.clone(),
                                guard.piper_daemon.clone(),
                            )
                        };
                        let runners: Vec<String> = list_open_source_voice_runners();
                        {
                            let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> =
                                engine.write_inner();
                            guard.cached_runners = runners;
                            guard.runners_loaded = true;
                        }
                        let _: Result<(), String> = sink.ensure_warm(VOICE_DEFAULT_RAW_PCM_RATE);
                        let _: Result<(), String> = warmup_warm_sherpa_tts(&cfg, &models_dir);
                        if let Some(piper_model) =
                            PersistentPiperDaemon::resolve_streamable_model(&cfg, &models_dir)
                        {
                            let _: Result<(), String> =
                                piper.ensure_warm(&piper_model, cfg.get_tts_rate(), sink.clone());
                        }
                        if let Some(stt_spec) =
                            find_voice_model_spec(cfg.get_active_stt_model_id().as_str())
                        {
                            let stt_path: PathBuf =
                                resolve_voice_model_path(&models_dir, &stt_spec);
                            if stt_path.is_file() {
                                warm_file_os_page_cache(&stt_path, VOICE_PREWARM_MAX_BYTES);
                            }
                        }
                        if let Some(tts_spec) =
                            find_voice_model_spec(cfg.get_active_tts_model_id().as_str())
                        {
                            let tts_path: PathBuf =
                                resolve_voice_model_path(&models_dir, &tts_spec);
                            if tts_path.is_file() {
                                warm_file_os_page_cache(&tts_path, VOICE_PREWARM_MAX_BYTES);
                            }
                        }
                    }));
            });
        }
    }

    /// Synthesizes `text` into shared raw `s16le` PCM bytes in RAM, returning a 0ms hit from the LRU phrase cache when available.
    ///
    /// # Arguments
    ///
    /// - `&str` - Spoken text clause to synthesize.
    ///
    /// # Returns
    ///
    /// - `Result<(CachedPcmAudio, u64, bool), String>` - `(cached_pcm, synth_ms, from_cache)` or error diagnostic.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn synthesize_pcm_cached(&self, text: &str) -> Result<(CachedPcmAudio, u64, bool), String> {
        let spoken: String = prepare_spoken_response_text(text);
        if spoken.is_empty() {
            return Err(ERR_VOICE_EMPTY_TEXT.to_string());
        }
        let (cfg, models_dir, cache, fb_url, fb_key): (
            VoiceConfig,
            PathBuf,
            VoicePhraseAudioCache,
            String,
            String,
        ) = {
            let guard: RwLockReadGuard<'_, VoiceEngineInner> = self.read_inner();
            (
                guard.config.clone(),
                guard.models_dir.clone(),
                guard.phrase_cache.clone(),
                guard.fallback_api_base_url.clone(),
                guard.fallback_api_key.clone(),
            )
        };
        let model_id: &str = cfg.get_active_tts_model_id().as_str();
        let rate: f32 = cfg.get_tts_rate();
        if let Some(cached) = cache.get(model_id, rate, &spoken) {
            return Ok((cached, 0, true));
        }
        let fb_url_opt: Option<&str> = if fb_url.is_empty() {
            None
        } else {
            Some(fb_url.as_str())
        };
        let fb_key_opt: Option<&str> = if fb_key.is_empty() {
            None
        } else {
            Some(fb_key.as_str())
        };
        let (sample_rate_hz, raw_pcm, synth_ms): (u32, Vec<u8>, u64) =
            synthesize_to_pcm_in_dir_with_fallback(
                &spoken,
                &cfg,
                &models_dir,
                fb_url_opt,
                fb_key_opt,
            )?;
        let audio: CachedPcmAudio = CachedPcmAudio::new(sample_rate_hz, Arc::new(raw_pcm));
        let _: bool = cache.insert(model_id, rate, &spoken, audio.clone());
        Ok((audio, synth_ms, false))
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
        let sanitized: VoiceConfig = config.sanitized();
        #[cfg(not(target_arch = "wasm32"))]
        let (model_changed, models_dir, ready_now): (bool, PathBuf, bool) = {
            let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
            let changed: bool =
                guard.config.get_active_tts_model_id() != sanitized.get_active_tts_model_id();
            let dir: PathBuf = guard.models_dir.clone();
            guard.config = sanitized.clone();
            let ready: bool =
                Self::compute_active_models_ready(&guard.config, &guard.cached_installed_models);
            (changed, dir, ready)
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                cached_active_models_ready,
                ..
            } = self;
            cached_active_models_ready.store(ready_now, Ordering::Release);
            if model_changed && build_warm_sherpa_model_spec(&sanitized, &models_dir).is_some() {
                self.warmup_tts_engine();
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
            guard.config = sanitized;
            let ready: bool =
                Self::compute_active_models_ready(&guard.config, &guard.cached_installed_models);
            drop(guard);
            let Self {
                cached_active_models_ready,
                ..
            } = self;
            cached_active_models_ready.store(ready, Ordering::Release);
        }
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

    /// Rebinds this voice engine handle to a relocated `models_dir` and reloads `config`, invalidating cached runner probes so installed weights and runners in the new persistent home appear immediately.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - New persistent voice model weights directory.
    /// - `VoiceConfig` - Reloaded voice configuration from the relocated home.
    pub fn relocate_storage(&self, models_dir: PathBuf, config: VoiceConfig) {
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        guard.models_dir = models_dir;
        guard.config = config.sanitized();
        guard.cached_runners.clear();
        guard.cached_installed_models.clear();
        guard.installed_models_loaded = false;
        #[cfg(not(target_arch = "wasm32"))]
        {
            guard.runners_loaded = false;
        }
        let ready: bool = Self::compute_active_models_ready(&guard.config, &[]);
        drop(guard);
        let Self {
            cached_active_models_ready,
            ..
        } = self;
        cached_active_models_ready.store(ready, Ordering::Release);
    }

    /// Checks active speaking state without blocking the UI thread if a background voice operation holds the write lock.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Live speaking state when immediately available without lock contention, or `None` when busy.
    #[must_use]
    pub fn try_is_speaking(&self) -> Option<bool> {
        let Self { inner, .. } = self;
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = inner.try_write().ok()?;
        Some(guard.refresh_playback_state())
    }

    /// Checks active recording state without blocking the UI thread if a background voice operation holds the write lock.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Live recording state when immediately available without lock contention, or `None` when busy.
    #[must_use]
    pub fn try_is_recording(&self) -> Option<bool> {
        let Self { inner, .. } = self;
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = inner.try_write().ok()?;
        Some(guard.refresh_recording_state())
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

    /// Evaluates whether both active STT and TTS model IDs are satisfied by API/system-native or `installed`.
    ///
    /// # Arguments
    ///
    /// - `&VoiceConfig` - Active voice configuration.
    /// - `&[String]` - Cached list of installed local model IDs.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when both active models are ready.
    #[must_use]
    pub(crate) fn compute_active_models_ready(cfg: &VoiceConfig, installed: &[String]) -> bool {
        let tts_id: &str = cfg.get_active_tts_model_id().as_str();
        let stt_id: &str = cfg.get_active_stt_model_id().as_str();
        let tts_installed: bool = installed.iter().any(|id: &String| id.as_str() == tts_id);
        let stt_installed: bool = installed.iter().any(|id: &String| id.as_str() == stt_id);
        let tts_ready: bool = tts_id == VOICE_MODEL_ID_API_TTS
            || tts_id == VOICE_MODEL_ID_SYSTEM_NATIVE
            || tts_installed;
        let stt_ready: bool = stt_id == VOICE_MODEL_ID_API_STT || stt_installed;
        tts_ready && stt_ready
    }

    /// Returns the lock-free cached readiness bit for active STT/TTS models (zero filesystem I/O and zero locks).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Voice engine handle.
    ///
    /// # Returns
    ///
    /// - `bool` - Latest cached active-model readiness state.
    #[must_use]
    pub(crate) fn are_active_models_ready_nonblocking(&self) -> bool {
        let Self {
            cached_active_models_ready,
            ..
        } = self;
        cached_active_models_ready.load(Ordering::Acquire)
    }

    /// Captures a live `VoiceEngineStatus` snapshot while keeping filesystem/runner scans outside the engine write lock.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Voice engine handle.
    ///
    /// # Returns
    ///
    /// - `VoiceEngineStatus` - Current speaking/recording state, active models, runners, and installed models.
    #[must_use]
    pub fn status(&self) -> VoiceEngineStatus {
        let (need_runners, need_models, models_dir): (bool, bool, PathBuf) = {
            let guard: RwLockReadGuard<'_, VoiceEngineInner> = self.read_inner();
            #[cfg(not(target_arch = "wasm32"))]
            let nr: bool = !guard.runners_loaded;
            #[cfg(target_arch = "wasm32")]
            let nr: bool = false;
            (nr, !guard.installed_models_loaded, guard.models_dir.clone())
        };
        #[cfg(not(target_arch = "wasm32"))]
        let scanned_runners: Option<Vec<String>> = if need_runners {
            Some(list_open_source_voice_runners())
        } else {
            None
        };
        let scanned_models: Option<Vec<String>> = if need_models {
            Some(list_installed_voice_models(&models_dir))
        } else {
            None
        };
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        let is_speaking: bool = guard.refresh_playback_state();
        let is_recording: bool = guard.refresh_recording_state();
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(runners) = scanned_runners {
            guard.cached_runners = runners;
            guard.runners_loaded = true;
        }
        #[cfg(target_arch = "wasm32")]
        let _: bool = need_runners;
        if let Some(models) = scanned_models {
            guard.cached_installed_models = models;
            guard.installed_models_loaded = true;
        }
        let ready: bool =
            Self::compute_active_models_ready(&guard.config, &guard.cached_installed_models);
        let status_out: VoiceEngineStatus = VoiceEngineStatus::new(
            is_speaking,
            is_recording,
            guard.config.get_active_tts_model_id().clone(),
            guard.config.get_active_stt_model_id().clone(),
            guard.cached_runners.clone(),
            guard.cached_installed_models.clone(),
            guard.last_error.clone(),
        );
        drop(guard);
        let Self {
            cached_active_models_ready,
            ..
        } = self;
        cached_active_models_ready.store(ready, Ordering::Release);
        status_out
    }

    /// Returns `true` when both active STT and TTS models have local weights (or API keys for OpenAI-compatible endpoints) ready, reusing the cached installed-model index to avoid repeated filesystem walks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Voice engine handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when active voice call models are ready offline or via configured API.
    #[must_use]
    pub fn are_active_models_ready(&self) -> bool {
        let models_dir: PathBuf = {
            let guard: RwLockReadGuard<'_, VoiceEngineInner> = self.read_inner();
            if guard.installed_models_loaded {
                let ready: bool = Self::compute_active_models_ready(
                    &guard.config,
                    &guard.cached_installed_models,
                );
                let Self {
                    cached_active_models_ready,
                    ..
                } = self;
                cached_active_models_ready.store(ready, Ordering::Release);
                return ready;
            }
            guard.models_dir.clone()
        };
        let installed: Vec<String> = list_installed_voice_models(&models_dir);
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        guard.cached_installed_models = installed;
        guard.installed_models_loaded = true;
        let ready: bool =
            Self::compute_active_models_ready(&guard.config, &guard.cached_installed_models);
        drop(guard);
        let Self {
            cached_active_models_ready,
            ..
        } = self;
        cached_active_models_ready.store(ready, Ordering::Release);
        ready
    }

    /// Immediately stops any in-progress TTS playback child, persistent raw-PCM sink, Piper daemon, and audio meter publisher without holding the engine lock across blocking teardown.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Voice engine handle.
    pub fn stop_speaking(&self) {
        let _: u64 = self.advance_playback_generation();
        self.reset_audio_meter();
        #[cfg(not(target_arch = "wasm32"))]
        let cleanup: VoicePlaybackCleanup = {
            let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
            guard.take_playback_cleanup_locked()
        };
        #[cfg(not(target_arch = "wasm32"))]
        cleanup.run();
        #[cfg(target_arch = "wasm32")]
        {
            let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
            guard.take_playback_cleanup_locked();
        }
    }

    /// Speaks `text` using the active TTS backend (local neural ONNX with automatic OS-native speech fallback, OpenAI-compatible API inheriting active LLM credentials when blank, or instant OS-native speech).
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text to speak aloud.
    ///
    /// # Returns
    ///
    /// - `Result<VoiceSynthesisResult, String>` - Active playback metadata or actionable error diagnostic.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn speak_text(&self, text: &str) -> Result<VoiceSynthesisResult, String> {
        self.speak_text_with_fallback(text, None, None)
    }

    /// Speaks `text` using explicit optional fallback LLM credentials (`api_base_url`, `api_key`) when `VoiceConfig` leaves its own credentials blank.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text to speak aloud.
    /// - `Option<&str>` - Optional fallback OpenAI-compatible API base URL.
    /// - `Option<&str>` - Optional fallback OpenAI-compatible API key.
    ///
    /// # Returns
    ///
    /// - `Result<VoiceSynthesisResult, String>` - Active playback metadata or actionable error diagnostic.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn speak_text_with_fallback(
        &self,
        text: &str,
        fallback_api_base_url: Option<&str>,
        fallback_api_key: Option<&str>,
    ) -> Result<VoiceSynthesisResult, String> {
        let spoken: String = prepare_spoken_response_text(text);
        if spoken.is_empty() {
            return Err(ERR_VOICE_EMPTY_TEXT.to_string());
        }
        let my_gen: u64 = self.advance_playback_generation();
        let started: Instant = Instant::now();
        let (cleanup, config, models_dir, stored_url, stored_key, meter_cancel): (
            VoicePlaybackCleanup,
            VoiceConfig,
            PathBuf,
            String,
            String,
            Arc<AtomicBool>,
        ) = {
            let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
            let detached: VoicePlaybackCleanup = guard.take_playback_cleanup_locked();
            guard.last_error = None;
            (
                detached,
                guard.config.clone(),
                guard.models_dir.clone(),
                guard.fallback_api_base_url.clone(),
                guard.fallback_api_key.clone(),
                Arc::clone(&guard.meter_cancel),
            )
        };
        cleanup.run();
        let stored_url_opt: Option<&str> = if stored_url.is_empty() {
            None
        } else {
            Some(stored_url.as_str())
        };
        let stored_key_opt: Option<&str> = if stored_key.is_empty() {
            None
        } else {
            Some(stored_key.as_str())
        };
        let eff_url: Option<&str> = fallback_api_base_url
            .filter(|s: &&str| !s.trim().is_empty())
            .or(stored_url_opt);
        let eff_key: Option<&str> = fallback_api_key
            .filter(|s: &&str| !s.trim().is_empty())
            .or(stored_key_opt);
        let spec: Option<BuiltInVoiceModelSpec> =
            find_voice_model_spec(config.get_active_tts_model_id().as_str());
        let backend: TtsBackendKind = match spec
            .as_ref()
            .map(|s: &BuiltInVoiceModelSpec| s.get_backend())
        {
            Some(VoiceBackendKind::Tts(kind)) => kind,
            _ => TtsBackendKind::LocalNeuralModel,
        };
        let outcome: Result<(VoiceSynthesisResult, Option<Child>, Option<PathBuf>), String> =
            match backend {
                TtsBackendKind::OpenAiCompatible => {
                    let prefer_wav: bool =
                        resolve_voice_runner_binary(&[VOICE_CMD_FFPLAY]).is_none();
                    let ext: &str = if prefer_wav {
                        VOICE_WAV_EXT
                    } else {
                        VOICE_MP3_EXT
                    };
                    let tmp_audio: PathBuf = make_voice_temp_path(VOICE_STEM_API_TTS, ext);
                    match synthesize_openai_to_file_with_fallback(
                        &spoken, &config, &tmp_audio, prefer_wav, started, eff_url, eff_key,
                    ) {
                        Ok(mut res) => {
                            if self.playback_generation() != my_gen {
                                let _: Result<(), io::Error> = fs::remove_file(&tmp_audio);
                                let _: &mut VoiceSynthesisResult = res.set_playing(false);
                                Ok((res, None, None))
                            } else if let Some(bridge_res) = invoke_native_playback_hook(&tmp_audio)
                            {
                                match bridge_res {
                                    Ok(()) => {
                                        let _: &mut VoiceSynthesisResult = res.set_playing(true);
                                        Ok((res, None, Some(tmp_audio)))
                                    }
                                    Err(err) => {
                                        let _: Result<(), io::Error> = fs::remove_file(&tmp_audio);
                                        Err(err)
                                    }
                                }
                            } else {
                                match play_wav_file(&tmp_audio) {
                                    Ok(child) => {
                                        if prefer_wav {
                                            self.spawn_paced_wav_meter(&tmp_audio, meter_cancel);
                                        }
                                        let _: &mut VoiceSynthesisResult = res.set_playing(true);
                                        Ok((res, Some(child), Some(tmp_audio)))
                                    }
                                    Err(err) => {
                                        let _: Result<(), io::Error> = fs::remove_file(&tmp_audio);
                                        Err(err)
                                    }
                                }
                            }
                        }
                        Err(err) => Err(err),
                    }
                }
                TtsBackendKind::BuiltInOs => {
                    let mobile_voice: String = resolve_effective_mobile_tts_voice(&config);
                    if let Some(bridge_res) = invoke_native_tts_speak_hook(
                        &spoken,
                        mobile_voice.as_str(),
                        config.get_tts_rate(),
                    ) {
                        bridge_res.map(|()| {
                            (
                                VoiceSynthesisResult::new(
                                    config.get_active_tts_model_id().clone(),
                                    config.get_tts_voice_name().clone(),
                                    String::new(),
                                    started.elapsed().as_millis() as u64,
                                    VOICE_BACKEND_MOBILE_BRIDGE_TTS.to_string(),
                                    true,
                                ),
                                None,
                                None,
                            )
                        })
                    } else {
                        let tmp_wav: PathBuf =
                            make_voice_temp_path(VOICE_STEM_OS_TTS, VOICE_WAV_EXT);
                        match synthesize_os_native_to_wav(
                            &spoken, &config, &tmp_wav, false, started,
                        ) {
                            Ok(mut res) => {
                                if let Some(bridge_res) = invoke_native_playback_hook(&tmp_wav) {
                                    match bridge_res {
                                        Ok(()) => {
                                            let _: &mut VoiceSynthesisResult =
                                                res.set_playing(true);
                                            Ok((res, None, Some(tmp_wav)))
                                        }
                                        Err(err) => {
                                            let _: Result<(), io::Error> =
                                                fs::remove_file(&tmp_wav);
                                            Err(err)
                                        }
                                    }
                                } else {
                                    match play_wav_file(&tmp_wav) {
                                        Ok(child) => {
                                            self.spawn_paced_wav_meter(&tmp_wav, meter_cancel);
                                            let _: &mut VoiceSynthesisResult =
                                                res.set_playing(true);
                                            Ok((res, Some(child), Some(tmp_wav)))
                                        }
                                        Err(err) => {
                                            let _: Result<(), io::Error> =
                                                fs::remove_file(&tmp_wav);
                                            Err(err)
                                        }
                                    }
                                }
                            }
                            Err(wav_err) => {
                                match spawn_os_native_direct_speech(
                                    &spoken, &config, false, started,
                                ) {
                                    Ok((res, child)) => Ok((res, Some(child), None)),
                                    Err(_) => Err(wav_err),
                                }
                            }
                        }
                    }
                }
                TtsBackendKind::LocalNeuralModel => {
                    let tmp_wav: PathBuf =
                        make_voice_temp_path(VOICE_STEM_NEURAL_TTS, VOICE_WAV_EXT);
                    match synthesize_to_wav_in_dir_with_fallback(
                        &spoken,
                        &config,
                        &models_dir,
                        &tmp_wav,
                        None,
                        None,
                    ) {
                        Ok(mut res) => {
                            if self.playback_generation() != my_gen {
                                let _: Result<(), io::Error> = fs::remove_file(&tmp_wav);
                                let _: &mut VoiceSynthesisResult = res.set_playing(false);
                                Ok((res, None, None))
                            } else if let Some(bridge_res) = invoke_native_playback_hook(&tmp_wav) {
                                match bridge_res {
                                    Ok(()) => {
                                        let _: &mut VoiceSynthesisResult = res.set_playing(true);
                                        Ok((res, None, Some(tmp_wav)))
                                    }
                                    Err(err) => {
                                        let _: Result<(), io::Error> = fs::remove_file(&tmp_wav);
                                        Err(err)
                                    }
                                }
                            } else {
                                match play_wav_file(&tmp_wav) {
                                    Ok(child) => {
                                        self.spawn_paced_wav_meter(&tmp_wav, meter_cancel);
                                        let _: &mut VoiceSynthesisResult = res.set_playing(true);
                                        Ok((res, Some(child), Some(tmp_wav)))
                                    }
                                    Err(err) => {
                                        let _: Result<(), io::Error> = fs::remove_file(&tmp_wav);
                                        Err(err)
                                    }
                                }
                            }
                        }
                        Err(err) => {
                            if self.playback_generation() != my_gen {
                                Ok((
                                    VoiceSynthesisResult::new(
                                        config.get_active_tts_model_id().clone(),
                                        config.get_tts_voice_name().clone(),
                                        String::new(),
                                        started.elapsed().as_millis() as u64,
                                        VOICE_BACKEND_MOBILE_BRIDGE_TTS.to_string(),
                                        false,
                                    ),
                                    None,
                                    None,
                                ))
                            } else if let Some(bridge_res) = invoke_native_tts_speak_hook(
                                &spoken,
                                resolve_effective_mobile_tts_voice(&config).as_str(),
                                config.get_tts_rate(),
                            ) {
                                bridge_res.map(|()| {
                                    (
                                        VoiceSynthesisResult::new(
                                            VOICE_MODEL_ID_SYSTEM_NATIVE.to_string(),
                                            config.get_tts_voice_name().clone(),
                                            String::new(),
                                            started.elapsed().as_millis() as u64,
                                            VOICE_BACKEND_MOBILE_BRIDGE_TTS.to_string(),
                                            true,
                                        ),
                                        None,
                                        None,
                                    )
                                })
                            } else if let Ok((res, child)) =
                                spawn_os_native_direct_speech(&spoken, &config, true, started)
                            {
                                Ok((res, Some(child), None))
                            } else {
                                Err(err)
                            }
                        }
                    }
                }
            };
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        match outcome {
            Ok((mut res, mut child, tmp_file)) => {
                if self.playback_generation() != my_gen {
                    if let Some(ref mut proc_child) = child {
                        let _: Result<(), io::Error> = proc_child.kill();
                        let _: Result<ExitStatus, io::Error> = proc_child.wait();
                    }
                    if let Some(tmp) = tmp_file {
                        let _: Result<(), io::Error> = fs::remove_file(tmp);
                    }
                    let _: &mut VoiceSynthesisResult = res.set_playing(false);
                    return Ok(res);
                }
                guard.playback_child = child;
                guard.playback_temp_file = tmp_file;
                guard.last_error = None;
                Ok(res)
            }
            Err(err) => {
                if self.playback_generation() == my_gen {
                    guard.last_error = Some(err.clone());
                }
                Err(err)
            }
        }
    }

    /// Dispatches Text-to-Speech synthesis and playback asynchronously on a background thread so slash commands (`/speak`, `/tts`) and UI callers NEVER block the UI thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text to speak aloud.
    ///
    /// # Returns
    ///
    /// - `Result<VoiceSynthesisResult, String>` - Immediate dispatch status (`playing = true`) or validation error when text is empty.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn speak_text_async(&self, text: &str) -> Result<VoiceSynthesisResult, String> {
        let spoken: String = prepare_spoken_response_text(text);
        if spoken.is_empty() {
            return Err(ERR_VOICE_EMPTY_TEXT.to_string());
        }
        let (cleanup, model_id, voice_name, async_flag): (
            VoicePlaybackCleanup,
            String,
            String,
            Arc<AtomicBool>,
        ) = {
            let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
            let detached: VoicePlaybackCleanup = guard.take_playback_cleanup_locked();
            guard.last_error = None;
            guard.speaking_async_active.store(true, Ordering::Release);
            (
                detached,
                guard.config.get_active_tts_model_id().clone(),
                guard.config.get_tts_voice_name().clone(),
                Arc::clone(&guard.speaking_async_active),
            )
        };
        let engine_bg: Self = self.clone();
        let spoken_bg: String = spoken;
        let _: JoinHandle<()> = spawn(move || {
            cleanup.run();
            let _: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(|| {
                let _: Result<VoiceSynthesisResult, String> = engine_bg.speak_text(&spoken_bg);
            }));
            async_flag.store(false, Ordering::Release);
        });
        Ok(VoiceSynthesisResult::new(
            model_id,
            voice_name,
            String::new(),
            0,
            VOICE_BACKEND_ASYNC_DISPATCH.to_string(),
            true,
        ))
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

    /// WebAssembly stub for `speak_text_with_fallback`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored text on WebAssembly.
    /// - `Option<&str>` - Ignored fallback API base URL on WebAssembly.
    /// - `Option<&str>` - Ignored fallback API key on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<VoiceSynthesisResult, String>` - Unsupported error diagnostic on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    pub fn speak_text_with_fallback(
        &self,
        text: &str,
        fallback_api_base_url: Option<&str>,
        fallback_api_key: Option<&str>,
    ) -> Result<VoiceSynthesisResult, String> {
        let _: (&str, Option<&str>, Option<&str>) = (text, fallback_api_base_url, fallback_api_key);
        Err(ERR_VOICE_WASM_UNSUPPORTED.to_string())
    }

    /// WebAssembly stub for `speak_text_async`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored text on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<VoiceSynthesisResult, String>` - Unsupported error diagnostic on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    pub fn speak_text_async(&self, text: &str) -> Result<VoiceSynthesisResult, String> {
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
        let (cleanup, out_wav, cfg_clone, models_dir_clone): (
            VoicePlaybackCleanup,
            PathBuf,
            VoiceConfig,
            PathBuf,
        ) = {
            let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
            if guard.refresh_recording_state() {
                return Err(ERR_VOICE_ALREADY_RECORDING.to_string());
            }
            let detached: VoicePlaybackCleanup = guard.take_playback_cleanup_locked();
            let wav: PathBuf = make_voice_temp_path(VOICE_STEM_MIC, VOICE_WAV_EXT);
            (
                detached,
                wav,
                guard.config.clone(),
                guard.models_dir.clone(),
            )
        };
        cleanup.run();
        let (child, rec_kind): (Child, u8) =
            match spawn_mic_recorder(&out_wav, &cfg_clone, &models_dir_clone) {
                Ok(proc_pair) => proc_pair,
                Err(err) => {
                    let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
                    guard.last_error = Some(err.clone());
                    return Err(err);
                }
            };
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        guard.record_child = Some(child);
        guard.record_audio_path = Some(out_wav.clone());
        guard.record_started_at = Some(Instant::now());
        guard.record_kind = rec_kind;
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
        let (mut child, audio_path, config, models_dir, fb_url, fb_key, rec_kind, started_at): (
            Child,
            PathBuf,
            VoiceConfig,
            PathBuf,
            String,
            String,
            u8,
            Instant,
        ) = {
            let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
            let Some(rec_child) = guard.record_child.take() else {
                return Err(ERR_VOICE_NOT_RECORDING.to_string());
            };
            let Some(wav_path) = guard.record_audio_path.take() else {
                return Err(ERR_VOICE_AUDIO_MISSING.to_string());
            };
            let started: Instant = guard.record_started_at.take().unwrap_or_else(Instant::now);
            let kind: u8 = guard.record_kind;
            guard.record_kind = VOICE_RECORDER_KIND_FFMPEG;
            (
                rec_child,
                wav_path,
                guard.config.clone(),
                guard.models_dir.clone(),
                guard.fallback_api_base_url.clone(),
                guard.fallback_api_key.clone(),
                kind,
                started,
            )
        };
        if rec_kind == VOICE_RECORDER_KIND_FFMPEG {
            if let Some(mut stdin_pipe) = child.stdin.take() {
                let _: Result<(), io::Error> = stdin_pipe.write_all(b"q\n");
                let _: Result<(), io::Error> = stdin_pipe.flush();
            }
        } else {
            signal_recorder_interrupt(&mut child);
        }
        let stop_deadline: Instant =
            Instant::now() + Duration::from_millis(VOICE_RECORDER_STOP_TIMEOUT_MS);
        let mut sent_sigint_fallback: bool = false;
        loop {
            match child.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) => {
                    if Instant::now() >= stop_deadline {
                        if !sent_sigint_fallback && rec_kind == VOICE_RECORDER_KIND_FFMPEG {
                            sent_sigint_fallback = true;
                            signal_recorder_interrupt(&mut child);
                            sleep(Duration::from_millis(250));
                        } else {
                            let _: Result<(), io::Error> = child.kill();
                            break;
                        }
                    } else {
                        sleep(Duration::from_millis(20));
                    }
                }
                Err(_) => {
                    let _: Result<(), io::Error> = child.kill();
                    break;
                }
            }
        }
        let output: Output = child
            .wait_with_output()
            .map_err(|err: io::Error| format!("wait microphone recorder stop failed: {err}"))?;
        if rec_kind == VOICE_RECORDER_KIND_SHERPA_MIC {
            let stdout_str: String = String::from_utf8_lossy(&output.stdout).into_owned();
            let stderr_str: String = String::from_utf8_lossy(&output.stderr).into_owned();
            let transcript: String = parse_sherpa_stt_output(&stdout_str, &stderr_str);
            self.set_last_error(None);
            return Ok(VoiceTranscriptionResult::new(
                config.get_active_stt_model_id().clone(),
                config.get_stt_language().clone(),
                transcript,
                started_at.elapsed().as_millis() as u64,
                VOICE_BACKEND_LOCAL_ONNX_STT.to_string(),
            ));
        }
        if !audio_path.is_file() {
            let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let msg: String = format!("microphone recorder produced no audio: {stderr}");
            self.set_last_error(Some(msg.clone()));
            return Err(msg);
        }
        let fb_url_opt: Option<&str> = if fb_url.is_empty() {
            None
        } else {
            Some(fb_url.as_str())
        };
        let fb_key_opt: Option<&str> = if fb_key.is_empty() {
            None
        } else {
            Some(fb_key.as_str())
        };
        let result: Result<VoiceTranscriptionResult, String> = transcribe_audio_file_with_fallback(
            &audio_path,
            &config,
            &models_dir,
            fb_url_opt,
            fb_key_opt,
        );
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
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (child_opt, path_opt): (Option<Child>, Option<PathBuf>) = {
                let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
                guard.record_started_at = None;
                (guard.record_child.take(), guard.record_audio_path.take())
            };
            if let Some(mut child) = child_opt {
                let _: Result<(), io::Error> = child.kill();
                let _: Result<ExitStatus, io::Error> = child.wait();
            }
            if let Some(path) = path_opt {
                let _: Result<(), io::Error> = fs::remove_file(path);
            }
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
        let (config, models_dir, fb_url, fb_key): (VoiceConfig, PathBuf, String, String) = {
            let guard: RwLockReadGuard<'_, VoiceEngineInner> = self.read_inner();
            (
                guard.config.clone(),
                guard.models_dir.clone(),
                guard.fallback_api_base_url.clone(),
                guard.fallback_api_key.clone(),
            )
        };
        #[cfg(not(target_arch = "wasm32"))]
        let outcome: Result<VoiceTranscriptionResult, String> = {
            let fb_url_opt: Option<&str> = if fb_url.is_empty() {
                None
            } else {
                Some(fb_url.as_str())
            };
            let fb_key_opt: Option<&str> = if fb_key.is_empty() {
                None
            } else {
                Some(fb_key.as_str())
            };
            transcribe_audio_file_with_fallback(
                audio_path,
                &config,
                &models_dir,
                fb_url_opt,
                fb_key_opt,
            )
        };
        #[cfg(target_arch = "wasm32")]
        let outcome: Result<VoiceTranscriptionResult, String> = {
            let _: (String, String) = (fb_url, fb_key);
            transcribe_audio_file(audio_path, &config, &models_dir)
        };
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

    /// Returns `true` when a native host/mobile STT bridge hook is registered for direct microphone transcription.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when native STT hook fallback is available.
    #[must_use]
    pub fn has_native_stt_hook(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            has_native_stt_transcribe_hook()
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }

    /// Executes one direct live microphone STT turn through the registered native mobile/host STT bridge hook.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Trimmed recognized utterance text or diagnostic error.
    pub fn listen_native_stt_turn(&self) -> Result<String, String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let lang: String = {
                let guard: RwLockReadGuard<'_, VoiceEngineInner> = self.read_inner();
                guard.config.get_stt_language().clone()
            };
            match invoke_native_stt_transcribe_hook(Path::new(""), &lang) {
                Some(Ok(text)) => {
                    self.set_last_error(None);
                    Ok(text.trim().to_string())
                }
                Some(Err(err)) => {
                    self.set_last_error(Some(err.clone()));
                    Err(err)
                }
                None => Err(ERR_VOICE_FFMPEG_MISSING.to_string()),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            Err(ERR_VOICE_FFMPEG_MISSING.to_string())
        }
    }

    /// Refreshes the cached lists of installed voice runner binaries and downloaded model weights outside the engine write lock.
    pub fn refresh_runners(&self) {
        let models_dir: PathBuf = self.models_dir();
        #[cfg(not(target_arch = "wasm32"))]
        let found: Vec<String> = list_open_source_voice_runners();
        let installed: Vec<String> = list_installed_voice_models(&models_dir);
        let mut guard: RwLockWriteGuard<'_, VoiceEngineInner> = self.write_inner();
        #[cfg(not(target_arch = "wasm32"))]
        {
            guard.cached_runners = found;
            guard.runners_loaded = true;
        }
        guard.cached_installed_models = installed;
        guard.installed_models_loaded = true;
        let ready: bool =
            Self::compute_active_models_ready(&guard.config, &guard.cached_installed_models);
        drop(guard);
        let Self {
            cached_active_models_ready,
            ..
        } = self;
        cached_active_models_ready.store(ready, Ordering::Release);
    }

    /// Returns `true` when the active TTS model is ready to synthesize locally (weights + runner installed) or configured for OpenAI-compatible API.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when active TTS can execute immediately without downloading assets.
    #[must_use]
    pub fn is_active_tts_ready(&self) -> bool {
        let (cfg, installed_opt, runners_opt, models_dir): (
            VoiceConfig,
            Option<Vec<String>>,
            Option<Vec<String>>,
            PathBuf,
        ) = {
            let guard: RwLockReadGuard<'_, VoiceEngineInner> = self.read_inner();
            let inst: Option<Vec<String>> = guard
                .installed_models_loaded
                .then(|| guard.cached_installed_models.clone());
            #[cfg(not(target_arch = "wasm32"))]
            let run: Option<Vec<String>> =
                guard.runners_loaded.then(|| guard.cached_runners.clone());
            #[cfg(target_arch = "wasm32")]
            let run: Option<Vec<String>> = Some(Vec::new());
            (guard.config.clone(), inst, run, guard.models_dir.clone())
        };
        let active_id: &str = cfg.get_active_tts_model_id().as_str();
        if active_id == VOICE_MODEL_ID_API_TTS || active_id == VOICE_MODEL_ID_SYSTEM_NATIVE {
            return true;
        }
        let installed: Vec<String> =
            installed_opt.unwrap_or_else(|| list_installed_voice_models(&models_dir));
        if !installed.iter().any(|id: &String| id.as_str() == active_id) {
            return false;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(runners) = runners_opt {
                return runners.iter().any(|r: &String| {
                    let s: &str = r.as_str();
                    s == VOICE_CMD_SHERPA_TTS || s == VOICE_CMD_PIPER || s == VOICE_CMD_KOKORO_TTS
                });
            }
            resolve_voice_runner_binary(&[
                VOICE_CMD_SHERPA_TTS,
                VOICE_CMD_PIPER,
                VOICE_CMD_KOKORO_TTS,
            ])
            .is_some()
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: Option<Vec<String>> = runners_opt;
            false
        }
    }

    /// Ensures the portable open-source `sherpa-onnx` voice runner binary is installed in `~/.euv-agent/bin/voice/`, streaming live progress updates.
    ///
    /// # Arguments
    ///
    /// - `&mut F` - Progress callback invoked with `(downloaded_bytes, total_bytes_opt, stage_label)`.
    ///
    /// # Returns
    ///
    /// - `Result<PathBuf, String>` - Installed runner executable path or error diagnostic.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn ensure_runner_installed_with_progress<F>(
        &self,
        on_progress: &mut F,
    ) -> Result<PathBuf, String>
    where
        F: FnMut(u64, Option<u64>, &str),
    {
        let bin_dir: PathBuf = default_voice_bin_dir();
        let outcome: Result<PathBuf, String> =
            ensure_voice_runner_installed_with_progress(&bin_dir, on_progress);
        self.refresh_runners();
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

    /// Downloads a catalog model by `model_id` into this handle's `models_dir`, optionally auto-installing the portable `sherpa-onnx` runner and streaming progress callbacks.
    ///
    /// # Arguments
    ///
    /// - `&str` - Catalog voice model identifier.
    /// - `bool` - Whether to automatically install the portable `sherpa-onnx` runner when required by the model.
    /// - `&mut F` - Progress callback invoked with `(downloaded_bytes, total_bytes_opt, stage_label)`.
    ///
    /// # Returns
    ///
    /// - `Result<PathBuf, String>` - Installed local weight path or error diagnostic.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn download_model_with_progress<F>(
        &self,
        model_id: &str,
        ensure_runner: bool,
        on_progress: &mut F,
    ) -> Result<PathBuf, String>
    where
        F: FnMut(u64, Option<u64>, &str),
    {
        let Some(spec) = find_voice_model_spec(model_id) else {
            return Err(ERR_VOICE_MODEL_NOT_FOUND.to_string());
        };
        let models_dir: PathBuf = self.models_dir();
        let acquired_slot: bool = {
            let Self {
                active_downloads, ..
            } = self;
            let mut set: RwLockWriteGuard<'_, BTreeSet<String>> =
                safe_rwlock_write(active_downloads);
            set.insert(model_id.to_string())
        };
        if !acquired_slot {
            on_progress(0, None, "Waiting for active download");
            for _ in 0..VOICE_DOWNLOAD_WAIT_MAX_ITERS {
                sleep(Duration::from_millis(VOICE_DOWNLOAD_WAIT_SLICE_MS));
                let still_running: bool = {
                    let Self {
                        active_downloads, ..
                    } = self;
                    let set: RwLockReadGuard<'_, BTreeSet<String>> =
                        safe_rwlock_read(active_downloads);
                    set.contains(model_id)
                };
                if !still_running {
                    break;
                }
            }
            let target_path: PathBuf = models_dir.join(spec.get_filename());
            if target_path.exists() {
                self.refresh_runners();
                return Ok(target_path);
            }
            let reacquired: bool = {
                let Self {
                    active_downloads, ..
                } = self;
                let mut set: RwLockWriteGuard<'_, BTreeSet<String>> =
                    safe_rwlock_write(active_downloads);
                set.insert(model_id.to_string())
            };
            if !reacquired {
                return Err(format!("concurrent download still active for {model_id}"));
            }
        }
        let needs_sherpa_runner: bool = ensure_runner
            && matches!(
                spec.get_backend(),
                VoiceBackendKind::Tts(TtsBackendKind::LocalNeuralModel)
                    | VoiceBackendKind::Stt(SttBackendKind::LocalOnnxModel)
            );
        let outcome: Result<PathBuf, String> = if needs_sherpa_runner {
            match self.ensure_runner_installed_with_progress(on_progress) {
                Ok(_) => download_voice_model_with_progress(&spec, &models_dir, on_progress),
                Err(err) => Err(err),
            }
        } else {
            download_voice_model_with_progress(&spec, &models_dir, on_progress)
        };
        {
            let Self {
                active_downloads, ..
            } = self;
            let mut set: RwLockWriteGuard<'_, BTreeSet<String>> =
                safe_rwlock_write(active_downloads);
            let _: bool = set.remove(model_id);
        }
        self.refresh_runners();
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
        let Self { inner, .. } = self;
        safe_rwlock_read(inner)
    }

    /// Acquires an exclusive write guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockWriteGuard<'_, VoiceEngineInner>` - Exclusive write guard over internal voice state.
    fn write_inner(&self) -> RwLockWriteGuard<'_, VoiceEngineInner> {
        let Self { inner, .. } = self;
        safe_rwlock_write(inner)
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
    /// Creates a 16 kHz adaptive mono VAD configured with `Turbo` (`280ms`) ultra-low-latency endpointing and 200ms pre-roll.
    ///
    /// # Returns
    ///
    /// - `Self` - Default 16 kHz adaptive voice activity detector.
    fn default() -> Self {
        Self::new(
            VOICE_VAD_DEFAULT_SAMPLE_RATE,
            VOICE_VAD_DEFAULT_THRESHOLD,
            VoiceEndpointingMode::Turbo.silence_timeout_ms(),
        )
    }
}

/// Inherent implementation of [`VoiceActivityDetector`].
impl VoiceActivityDetector {
    /// Creates a configurable pure-Rust adaptive noise-floor voice activity detector with 200ms pre-roll ring buffer.
    ///
    /// # Arguments
    ///
    /// - `u32` - PCM sample rate in Hz (e.g. `16_000`).
    /// - `f32` - Minimum normalized RMS speech onset threshold in `0.0..=1.0`.
    /// - `u64` - Trailing silence duration in milliseconds concluding an utterance.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured detector instance.
    #[must_use]
    pub fn new(sample_rate_hz: u32, energy_threshold: f32, silence_timeout_ms: u64) -> Self {
        let safe_sr: u32 = sample_rate_hz.max(8_000);
        let safe_thresh: f32 = if energy_threshold.is_finite() {
            safe_clamp_f32(energy_threshold, 0.002, 0.9)
        } else {
            VOICE_VAD_DEFAULT_THRESHOLD
        };
        let safe_timeout: u64 = silence_timeout_ms.max(100);
        let mode: VoiceEndpointingMode = if safe_timeout <= VOICE_ENDPOINTING_TURBO_MS {
            VoiceEndpointingMode::Turbo
        } else if safe_timeout <= VOICE_ENDPOINTING_BALANCED_MS {
            VoiceEndpointingMode::Balanced
        } else {
            VoiceEndpointingMode::Relaxed
        };
        Self {
            sample_rate_hz: safe_sr,
            energy_threshold: safe_thresh,
            noise_floor_ema: VOICE_VAD_NOISE_FLOOR_INIT,
            silence_timeout_ms: safe_timeout,
            endpointing_mode: mode,
            in_speech: false,
            speech_ms: 0,
            silence_ms: 0,
            pre_roll_ring: VecDeque::with_capacity(VOICE_VAD_PRE_ROLL_FRAMES),
            barge_in_frames: 0,
        }
    }

    /// Updates the silence endpointing profile (`Turbo` `280ms` | `Balanced` `420ms` | `Relaxed` `700ms`).
    ///
    /// # Arguments
    ///
    /// - `VoiceEndpointingMode` - Target endpointing responsiveness profile.
    pub fn set_endpointing_mode(&mut self, mode: VoiceEndpointingMode) {
        let Self {
            endpointing_mode,
            silence_timeout_ms,
            ..
        } = self;
        *endpointing_mode = mode;
        *silence_timeout_ms = mode.silence_timeout_ms();
    }

    /// Returns the currently configured silence endpointing profile.
    ///
    /// # Returns
    ///
    /// - `VoiceEndpointingMode` - Active endpointing mode.
    #[must_use]
    pub fn endpointing_mode(&self) -> VoiceEndpointingMode {
        let Self {
            endpointing_mode, ..
        } = self;
        *endpointing_mode
    }

    /// Returns the continuously adapted EMA ambient noise floor (`0.0..=1.0`).
    ///
    /// # Returns
    ///
    /// - `f32` - Estimated ambient noise floor RMS.
    #[must_use]
    pub fn noise_floor(&self) -> f32 {
        let Self {
            noise_floor_ema, ..
        } = self;
        *noise_floor_ema
    }

    /// Computes the active adaptive speech onset threshold (`max(min_threshold, floor * 2.8)`).
    ///
    /// # Returns
    ///
    /// - `f32` - Dynamic speech onset RMS threshold.
    #[must_use]
    pub fn onset_threshold(&self) -> f32 {
        let Self {
            energy_threshold,
            noise_floor_ema,
            ..
        } = self;
        energy_threshold.max(*noise_floor_ema * VOICE_VAD_ONSET_FLOOR_MULT)
    }

    /// Drains and returns all buffered 200ms pre-roll PCM samples captured immediately prior to speech onset so opening syllables are never clipped.
    ///
    /// # Returns
    ///
    /// - `Vec<i16>` - Concatenated pre-roll mono 16-bit PCM samples.
    pub fn take_pre_roll_samples(&mut self) -> Vec<i16> {
        let Self { pre_roll_ring, .. } = self;
        let total_len: usize = pre_roll_ring.iter().map(|f: &Vec<i16>| f.len()).sum();
        let mut out: Vec<i16> = Vec::with_capacity(total_len);
        while let Some(frame) = pre_roll_ring.pop_front() {
            out.extend_from_slice(&frame);
        }
        out
    }

    /// Resets internal speech, silence, pre-roll, and barge-in counters between utterances while preserving the learned ambient noise floor.
    pub fn reset(&mut self) {
        let Self {
            in_speech,
            speech_ms,
            silence_ms,
            pre_roll_ring,
            barge_in_frames,
            ..
        } = self;
        *in_speech = false;
        *speech_ms = 0;
        *silence_ms = 0;
        pre_roll_ring.clear();
        *barge_in_frames = 0;
    }

    /// Evaluates one audio frame against the echo-guarded automatic barge-in threshold (`>= 3` consecutive frames).
    ///
    /// # Arguments
    ///
    /// - `&[i16]` - Mono 16-bit PCM audio frame captured while AI is thinking or speaking.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` on the frame that completes sustained user barge-in speech.
    pub fn evaluate_barge_in_frame(&mut self, samples: &[i16]) -> bool {
        if samples.is_empty() {
            return false;
        }
        let (rms, peak, zcr): (f32, f32, f32) = Self::analyze_frame_metrics(samples);
        let onset: f32 = self.onset_threshold();
        let barge_thresh: f32 =
            (onset * VOICE_VAD_BARGE_IN_FLOOR_MULT).max(VOICE_VAD_BARGE_IN_MIN_RMS);
        let crest: f32 = if rms > 1e-6 { peak / rms } else { 0.0 };
        let is_click: bool = crest >= VOICE_VAD_CLICK_CREST_MIN
            && zcr >= VOICE_VAD_CLICK_ZCR_MIN
            && rms < barge_thresh * 2.5;
        let Self {
            barge_in_frames, ..
        } = self;
        if rms >= barge_thresh && !is_click {
            *barge_in_frames = barge_in_frames.saturating_add(1);
            if *barge_in_frames >= VOICE_VAD_BARGE_IN_FRAMES {
                *barge_in_frames = 0;
                return true;
            }
        } else {
            *barge_in_frames = 0;
        }
        false
    }

    /// Processes one signed 16-bit PCM frame with adaptive noise-floor tracking, hysteresis release, ZCR click rejection, and 200ms pre-roll buffering.
    ///
    /// # Arguments
    ///
    /// - `&[i16]` - Mono 16-bit PCM sample slice.
    ///
    /// # Returns
    ///
    /// - `VadFrameOutcome` - Real-time energy, 24-bar waveform, onset/speech state, noise floor, and silence-timeout trigger.
    pub fn process_pcm_i16(&mut self, samples: &[i16]) -> VadFrameOutcome {
        let onset_thresh: f32 = self.onset_threshold();
        let Self {
            sample_rate_hz,
            energy_threshold,
            noise_floor_ema,
            silence_timeout_ms,
            in_speech,
            speech_ms,
            silence_ms,
            pre_roll_ring,
            ..
        } = self;
        if samples.is_empty() {
            return VadFrameOutcome {
                energy_level: 0.0,
                waveform_bars: vec![0.0; VOICE_CALL_WAVEFORM_BARS],
                is_speech: *in_speech,
                utterance_ended: false,
                speech_onset: false,
                noise_floor: *noise_floor_ema,
                speech_duration_ms: *speech_ms,
                barge_in_triggered: false,
            };
        }
        let (rms, peak, zcr): (f32, f32, f32) = Self::analyze_frame_metrics(samples);
        let bars: Vec<f32> = Self::compute_spectrum_bars(samples);
        let frame_ms: u64 = ((samples.len() as u64).saturating_mul(1_000))
            .checked_div(u64::from(*sample_rate_hz))
            .unwrap_or(20)
            .max(1);
        let release_thresh: f32 =
            (*energy_threshold * 0.65).max(*noise_floor_ema * VOICE_VAD_RELEASE_FLOOR_MULT);
        let crest: f32 = if rms > 1e-6 { peak / rms } else { 0.0 };
        let is_click: bool = !*in_speech
            && crest >= VOICE_VAD_CLICK_CREST_MIN
            && zcr >= VOICE_VAD_CLICK_ZCR_MIN
            && rms < onset_thresh * 3.0;
        let was_in_speech: bool = *in_speech;
        let mut speech_onset: bool = false;
        let mut utterance_ended: bool = false;
        if *in_speech {
            if rms >= release_thresh {
                *speech_ms = speech_ms.saturating_add(frame_ms);
                *silence_ms = 0;
            } else {
                *silence_ms = silence_ms.saturating_add(frame_ms);
                if *silence_ms >= *silence_timeout_ms {
                    utterance_ended = true;
                    *in_speech = false;
                    *speech_ms = 0;
                    *silence_ms = 0;
                }
            }
        } else if rms >= onset_thresh && !is_click {
            *in_speech = true;
            *speech_ms = frame_ms;
            *silence_ms = 0;
            speech_onset = !was_in_speech;
        } else {
            let next_floor: f32 = safe_clamp_f32(
                *noise_floor_ema * (1.0 - VOICE_VAD_NOISE_FLOOR_ALPHA)
                    + rms * VOICE_VAD_NOISE_FLOOR_ALPHA,
                VOICE_VAD_NOISE_FLOOR_MIN,
                VOICE_VAD_NOISE_FLOOR_MAX,
            );
            *noise_floor_ema = next_floor;
            if pre_roll_ring.len() >= VOICE_VAD_PRE_ROLL_FRAMES {
                let _: Option<Vec<i16>> = pre_roll_ring.pop_front();
            }
            pre_roll_ring.push_back(samples.to_vec());
        }
        VadFrameOutcome {
            energy_level: rms,
            waveform_bars: bars,
            is_speech: *in_speech,
            utterance_ended,
            speech_onset,
            noise_floor: *noise_floor_ema,
            speech_duration_ms: *speech_ms,
            barge_in_triggered: false,
        }
    }

    /// Computes normalized `(rms, peak, zero_crossing_rate)` for one PCM frame.
    ///
    /// # Arguments
    ///
    /// - `&[i16]` - Mono 16-bit PCM samples.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32)` - Normalized RMS energy, peak amplitude, and zero-crossing rate.
    fn analyze_frame_metrics(samples: &[i16]) -> (f32, f32, f32) {
        let inv_max: f64 = 1.0 / 32_768.0;
        let mut sq_sum: f64 = 0.0;
        let mut peak: f64 = 0.0;
        let mut crossings: usize = 0;
        let mut prev_pos: bool = samples.first().copied().unwrap_or(0) >= 0;
        for (idx, sample) in samples.iter().enumerate() {
            let norm: f64 = f64::from(*sample) * inv_max;
            let abs_n: f64 = norm.abs();
            if abs_n > peak {
                peak = abs_n;
            }
            sq_sum += norm * norm;
            let cur_pos: bool = *sample >= 0;
            if idx > 0 && cur_pos != prev_pos {
                crossings += 1;
            }
            prev_pos = cur_pos;
        }
        let rms: f32 = safe_clamp_f32(
            (sq_sum / (samples.len().max(1) as f64)).sqrt() as f32,
            0.0,
            1.0,
        );
        let zcr: f32 = if samples.len() > 1 {
            (crossings as f32) / ((samples.len() - 1) as f32)
        } else {
            0.0
        };
        (
            rms,
            safe_clamp_f32(peak as f32, 0.0, 1.0),
            safe_clamp_f32(zcr, 0.0, 1.0),
        )
    }

    /// Computes the normalized 24-bar audio energy spectrum for GPU waveform rendering.
    ///
    /// # Arguments
    ///
    /// - `&[i16]` - Mono 16-bit PCM samples.
    ///
    /// # Returns
    ///
    /// - `Vec<f32>` - 24 normalized energy levels in `0.0..=1.0`.
    fn compute_spectrum_bars(samples: &[i16]) -> Vec<f32> {
        let inv_max: f64 = 1.0 / 32_768.0;
        let mut bars: Vec<f32> = Vec::with_capacity(VOICE_CALL_WAVEFORM_BARS);
        let total_samples: usize = samples.len().max(1);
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
            let bin_rms: f32 = safe_clamp_f32((bin_sq / (bin_len as f64)).sqrt() as f32, 0.0, 1.0);
            let visual_gain: f32 = safe_clamp_f32(bin_rms * 2.4, 0.0, 1.0);
            bars.push(visual_gain);
        }
        bars
    }
}

/// Inherent implementation of [`SentenceStreamSplitter`].
impl SentenceStreamSplitter {
    /// Creates an empty adaptive dual-tier streaming clause/sentence splitter armed in First-Clause Fast-Start mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Fresh sentence splitter.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears all buffered partial text, fence/think tracking state, and re-arms First-Clause Fast-Start mode for the next turn.
    pub fn clear(&mut self) {
        let Self {
            raw_buffer,
            in_think_block,
            in_code_fence,
            first_chunk_emitted,
        } = self;
        raw_buffer.clear();
        *in_think_block = false;
        *in_code_fence = false;
        *first_chunk_emitted = false;
    }

    /// Returns `true` after the opening ultra-low-latency first clause has been emitted for the current turn.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when operating in Smooth Continuation Mode.
    #[must_use]
    pub fn is_first_chunk_emitted(&self) -> bool {
        let Self {
            first_chunk_emitted,
            ..
        } = self;
        *first_chunk_emitted
    }

    /// Ingests one streaming LLM text delta and extracts ready spoken clauses/sentences using adaptive dual-tier chunking (fast-start first clause -> smooth continuation).
    ///
    /// # Arguments
    ///
    /// - `&str` - Incremental UTF-8 text chunk from `LlmStreamEvent::Delta`.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Zero or more sanitized spoken chunks ready for immediate TTS synthesis.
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
            let Self {
                raw_buffer,
                in_think_block,
                in_code_fence,
                ..
            } = self;
            if *in_think_block || *in_code_fence || raw_buffer.trim().is_empty() {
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

    /// Scans `raw_buffer` for safe clause/sentence boundaries outside `<think>` and fenced code blocks without blocking on unclosed fences.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Sanitized ready clauses removed from the front of `raw_buffer`.
    fn extract_ready_sentences(&mut self) -> Vec<String> {
        let Self {
            raw_buffer,
            in_think_block,
            in_code_fence,
            first_chunk_emitted,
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
                        *first_chunk_emitted = true;
                        emitted.push(clean_before);
                    }
                }
                let _: String = raw_buffer.drain(..VOICE_TAG_THINK_OPEN.len()).collect();
                *in_think_block = true;
                continue;
            }
            if *in_code_fence {
                if let Some(close_idx) = raw_buffer
                    .find(VOICE_FENCE_BACKTICK)
                    .or_else(|| raw_buffer.find(VOICE_FENCE_TILDE))
                {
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
            if let Some(fence_idx) = raw_buffer
                .find(VOICE_FENCE_BACKTICK)
                .or_else(|| raw_buffer.find(VOICE_FENCE_TILDE))
            {
                if fence_idx > 0 {
                    let before: String = raw_buffer.drain(..fence_idx).collect();
                    let clean_before: String = prepare_spoken_response_text(&before);
                    if !clean_before.is_empty() {
                        *first_chunk_emitted = true;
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
            if Self::has_partial_open_tag_suffix(raw_buffer) {
                break;
            }
            let split_opt: Option<usize> = if !*first_chunk_emitted {
                Self::find_first_clause_split_byte(raw_buffer)
            } else {
                Self::find_continuation_split_byte(raw_buffer)
            };
            let Some(split_byte_end) = split_opt else {
                break;
            };
            let chunk: String = raw_buffer.drain(..split_byte_end).collect();
            let cleaned: String = prepare_spoken_response_text(&chunk);
            if !cleaned.is_empty() {
                *first_chunk_emitted = true;
                emitted.push(cleaned);
            }
        }
        emitted
    }

    /// Returns `true` when `text` ends with a partial prefix of `<think>` or a fence delimiter so streaming never leaks raw tag fragments.
    ///
    /// # Arguments
    ///
    /// - `&str` - Current raw buffer contents.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when trailing characters could complete `<think>` or ` ``` `.
    fn has_partial_open_tag_suffix(text: &str) -> bool {
        let trimmed: &str = text.trim_end();
        if trimmed.is_empty() {
            return false;
        }
        for len in 1..VOICE_TAG_THINK_OPEN.len() {
            if trimmed.ends_with(&VOICE_TAG_THINK_OPEN[..len]) {
                return true;
            }
        }
        trimmed.ends_with('`') && !trimmed.ends_with(VOICE_FENCE_BACKTICK) && trimmed.len() <= 2
    }

    /// Returns `true` when `ch` is a CJK Unified Ideograph.
    ///
    /// # Arguments
    ///
    /// - `char` - Character to inspect.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for CJK ideographs.
    fn is_cjk_char(ch: char) -> bool {
        let code: u32 = ch as u32;
        (0x3400..=0x4DBF).contains(&code)
            || (0x4E00..=0x9FFF).contains(&code)
            || (0xF900..=0xFAFF).contains(&code)
    }

    /// Finds the earliest ultra-low-latency First-Clause Fast-Start boundary (flushing aggressively on the first micro-pause once `>= 4` CJK chars or `>= 14` ASCII chars / `>= 3` words, or force-breaking safely at `>= 18` chars).
    ///
    /// # Arguments
    ///
    /// - `&str` - Buffered opening reply text.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Exclusive byte offset for the opening TTS clause.
    fn find_first_clause_split_byte(text: &str) -> Option<usize> {
        let mut total_chars: usize = 0;
        let mut cjk_chars: usize = 0;
        let mut ascii_chars: usize = 0;
        let mut word_count: usize = 0;
        let mut in_word: bool = false;
        let mut last_safe_break: Option<usize> = None;
        let bytes: &[u8] = text.as_bytes();
        for (byte_idx, ch) in text.char_indices() {
            total_chars += 1;
            let next_byte: usize = byte_idx + ch.len_utf8();
            if Self::is_cjk_char(ch) {
                cjk_chars += 1;
                in_word = false;
                last_safe_break = Some(next_byte);
            } else if ch.is_ascii_alphanumeric() {
                ascii_chars += 1;
                if !in_word {
                    word_count += 1;
                    in_word = true;
                }
            } else {
                in_word = false;
                if ch.is_whitespace() {
                    last_safe_break = Some(next_byte);
                }
            }
            let is_hard_cjk: bool = matches!(ch, '。' | '！' | '？');
            if is_hard_cjk && total_chars >= VOICE_VAD_MIN_CJK_SENTENCE_CHARS {
                return Some(next_byte);
            }
            let is_hard_ascii: bool = matches!(ch, '.' | '!' | '?');
            if is_hard_ascii && total_chars >= VOICE_STREAM_MIN_SENTENCE_CHARS {
                let valid_tail: bool = next_byte >= bytes.len()
                    || bytes[next_byte].is_ascii_whitespace()
                    || !bytes[next_byte].is_ascii_alphanumeric();
                if valid_tail {
                    return Some(next_byte);
                }
            }
            let is_ascii_pause: bool = matches!(ch, ',' | ';' | ':')
                && (next_byte >= bytes.len() || bytes[next_byte].is_ascii_whitespace());
            let is_micro_pause: bool =
                matches!(ch, '，' | '；' | '：' | '、' | '—' | '\n') || is_ascii_pause;
            if is_micro_pause {
                let enough_cjk: bool = cjk_chars >= VOICE_CALL_FIRST_CLAUSE_MIN_CJK;
                let enough_ascii: bool = ascii_chars >= VOICE_CALL_FIRST_CLAUSE_MIN_ASCII
                    || word_count >= VOICE_CALL_FIRST_CLAUSE_MIN_WORDS;
                if enough_cjk || enough_ascii {
                    return Some(next_byte);
                }
            }
            if total_chars >= VOICE_CALL_FIRST_CLAUSE_MAX_CHARS {
                if let Some(break_at) = last_safe_break
                    && break_at > 0
                {
                    return Some(break_at);
                }
                if ch.is_whitespace() || Self::is_cjk_char(ch) {
                    return Some(next_byte);
                }
            }
        }
        None
    }

    /// Finds a fluid Smooth Continuation Mode boundary (`18..=96` chars on clause/sentence punctuation or safe word/CJK force-break) to preserve natural prosody while prefetch stays ahead.
    ///
    /// # Arguments
    ///
    /// - `&str` - Buffered continuation text.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Exclusive byte offset for the next continuation phrase.
    fn find_continuation_split_byte(text: &str) -> Option<usize> {
        let mut char_count: usize = 0;
        let mut last_safe_break: Option<usize> = None;
        let bytes: &[u8] = text.as_bytes();
        for (byte_idx, ch) in text.char_indices() {
            char_count += 1;
            let next_byte: usize = byte_idx + ch.len_utf8();
            if Self::is_cjk_char(ch) || ch.is_whitespace() {
                last_safe_break = Some(next_byte);
            }
            let is_cjk_end: bool = matches!(ch, '。' | '！' | '？');
            if is_cjk_end && char_count >= VOICE_VAD_MIN_CJK_SENTENCE_CHARS {
                return Some(next_byte);
            }
            if ch == '\n' && char_count >= VOICE_STREAM_MIN_SENTENCE_CHARS {
                return Some(next_byte);
            }
            let is_ascii_end: bool = matches!(ch, '.' | '!' | '?');
            if is_ascii_end && char_count >= VOICE_STREAM_MIN_SENTENCE_CHARS {
                let valid_tail: bool = next_byte >= bytes.len()
                    || bytes[next_byte].is_ascii_whitespace()
                    || !bytes[next_byte].is_ascii_alphanumeric();
                if valid_tail {
                    return Some(next_byte);
                }
            }
            let is_ascii_soft: bool = matches!(ch, ',' | ';' | ':')
                && (next_byte >= bytes.len() || bytes[next_byte].is_ascii_whitespace());
            let is_soft_clause: bool =
                matches!(ch, '，' | '；' | '：' | '、' | '—') || is_ascii_soft;
            if is_soft_clause && char_count >= VOICE_CALL_CONT_MIN_CHARS {
                return Some(next_byte);
            }
            if char_count >= VOICE_CALL_CONT_MAX_CHARS {
                if let Some(break_at) = last_safe_break
                    && break_at > 0
                {
                    return Some(break_at);
                }
                return Some(next_byte);
            }
        }
        None
    }
}

/// Inherent implementation of [`VoiceCallController`].
impl VoiceCallController {
    /// Creates a new ultra-low-latency Voice Call controller backed by `tokio::sync::RwLock` and `tokio::sync::Notify` (zero `std::sync::Mutex`).
    ///
    /// # Arguments
    ///
    /// - `VoiceEngineHandle` - Shared cross-platform open-source voice engine handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready inactive call controller configured with Turbo endpointing, auto barge-in, and earcon feedback.
    #[must_use]
    pub fn new(engine: VoiceEngineHandle) -> Self {
        let pipeline_label: String = engine.active_pipeline_mode_label().to_string();
        let inner: VoiceCallInner = VoiceCallInner {
            state: VoiceCallState::Inactive,
            #[cfg(not(target_arch = "wasm32"))]
            started_at: None,
            muted: false,
            speaker_enabled: true,
            audio_output_route: detect_active_audio_output_route(),
            user_transcript: String::new(),
            interim_transcript: String::new(),
            ai_transcript: String::new(),
            waveform_bars: vec![0.0; VOICE_CALL_WAVEFORM_BARS],
            energy_level: 0.0,
            status_hint: String::new(),
            vad: VoiceActivityDetector::default(),
            splitter: SentenceStreamSplitter::new(),
            tts_queue: VecDeque::new(),
            next_tts_seq: 0,
            playback_queue: OrderedPcmPlaybackQueue::new(0),
            generation_id: 0,
            endpointing_mode: VoiceEndpointingMode::Turbo,
            auto_barge_in: true,
            earcon_enabled: true,
            barge_in_pending: false,
            pipeline_mode_label: pipeline_label,
            last_stt_ms: 0,
            last_llm_ttft_ms: 0,
            last_tts_first_audio_ms: 0,
            last_turn_ttfa_ms: 0,
            turn_first_chunk_queued: false,
            llm_stream_open: false,
            llm_first_delta_recorded: false,
            tts_first_audio_recorded: false,
            #[cfg(not(target_arch = "wasm32"))]
            turn_speech_ended_at: None,
            #[cfg(not(target_arch = "wasm32"))]
            llm_request_sent_at: None,
            #[cfg(not(target_arch = "wasm32"))]
            first_tts_enqueued_at: None,
        };
        Self {
            engine,
            inner: Arc::new(RwLock::new(inner)),
            tts_notify: Arc::new(Notify::new()),
            playback_notify: Arc::new(Notify::new()),
            barge_in_pending: Arc::new(AtomicBool::new(false)),
            #[cfg(not(target_arch = "wasm32"))]
            worker_running: Arc::new(AtomicBool::new(false)),
            #[cfg(not(target_arch = "wasm32"))]
            playback_worker_running: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Reads the latest lock-free real-time audio meter sample (`rms`, 8 bands, and active source `Mic` vs `Tts`) for 60fps Voice Call orb rendering.
    ///
    /// # Returns
    ///
    /// - `VoiceAudioMeterSample` - Current live audio envelope sample.
    #[must_use]
    pub fn audio_meter_snapshot(&self) -> VoiceAudioMeterSample {
        let Self { engine, .. } = self;
        engine.audio_meter_snapshot()
    }

    /// Builds a [`VoiceCallSnapshot`] from an already-acquired call-state guard and pre-read engine metadata.
    ///
    /// # Arguments
    ///
    /// - `&VoiceCallInner` - Borrowed voice call state.
    /// - `&VoiceConfig` - Active voice configuration.
    /// - `bool` - Whether active STT/TTS models are ready.
    /// - `u64` - Cumulative phrase cache hits.
    ///
    /// # Returns
    ///
    /// - `VoiceCallSnapshot` - Assembled reactive call telemetry snapshot.
    #[must_use]
    fn build_snapshot_from_guard(
        guard: &VoiceCallInner,
        cfg: &VoiceConfig,
        models_ready: bool,
        cache_hits: u64,
    ) -> VoiceCallSnapshot {
        #[cfg(not(target_arch = "wasm32"))]
        let elapsed_secs: u64 = guard
            .started_at
            .map(|start: Instant| start.elapsed().as_secs())
            .unwrap_or(0);
        #[cfg(target_arch = "wasm32")]
        let elapsed_secs: u64 = 0;
        let active_gen: u64 = guard.generation_id;
        let queued_active: usize = guard
            .tts_queue
            .iter()
            .filter(|chunk: &&TtsQueuedChunk| {
                let _: (u64, bool) = (chunk.seq, chunk.is_first_of_turn);
                chunk.generation_id == active_gen && !chunk.text.is_empty()
            })
            .count();
        let queued_total: usize =
            queued_active.saturating_add(guard.playback_queue.pending_count());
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
            .set_queued_tts_sentences(queued_total)
            .set_models_ready(models_ready)
            .set_status_hint(guard.status_hint.clone())
            .set_last_stt_ms(guard.last_stt_ms)
            .set_last_llm_ttft_ms(guard.last_llm_ttft_ms)
            .set_last_tts_first_audio_ms(guard.last_tts_first_audio_ms)
            .set_last_turn_ttfa_ms(guard.last_turn_ttfa_ms)
            .set_cache_hits(cache_hits)
            .set_pipeline_mode_label(guard.pipeline_mode_label.clone())
            .set_endpointing_mode(guard.endpointing_mode)
            .set_auto_barge_in(guard.auto_barge_in)
            .set_earcon_enabled(guard.earcon_enabled)
            .set_interim_transcript(guard.interim_transcript.clone());
        snap
    }

    /// Captures a live [`VoiceCallSnapshot`] without blocking the UI thread or performing filesystem I/O; returns `None` when a worker temporarily holds the write lock.
    ///
    /// # Returns
    ///
    /// - `Option<VoiceCallSnapshot>` - Snapshot when locks were immediately readable, else `None`.
    #[must_use]
    pub fn try_snapshot(&self) -> Option<VoiceCallSnapshot> {
        let Self { engine, inner, .. } = self;
        let cfg: VoiceConfig = {
            let eng_guard: RwLockReadGuard<'_, VoiceEngineInner> = engine.inner.try_read().ok()?;
            eng_guard.config.clone()
        };
        let models_ready: bool = engine.are_active_models_ready_nonblocking();
        let cache_hits: u64 = engine.phrase_cache_hits.load(Ordering::Relaxed);
        let guard: RwLockReadGuard<'_, VoiceCallInner> = inner.try_read().ok()?;
        Some(Self::build_snapshot_from_guard(
            &guard,
            &cfg,
            models_ready,
            cache_hits,
        ))
    }

    /// Captures a live [`VoiceCallSnapshot`] including real-time latency telemetry, pipeline mode, endpointing profile, barge-in toggle, earcon toggle, and interim transcript.
    ///
    /// # Returns
    ///
    /// - `VoiceCallSnapshot` - Current reactive call telemetry snapshot.
    #[must_use]
    pub fn snapshot(&self) -> VoiceCallSnapshot {
        let Self { engine, .. } = self;
        let cfg: VoiceConfig = engine.config();
        let models_ready: bool = engine.are_active_models_ready();
        let cache_hits: u64 = engine.phrase_cache_hits.load(Ordering::Relaxed);
        let guard: RwLockReadGuard<'_, VoiceCallInner> = self.read_call_inner();
        Self::build_snapshot_from_guard(&guard, &cfg, models_ready, cache_hits)
    }

    /// Starts a live voice call session, asynchronously pre-warming local STT/TTS runners, OS page cache, persistent audio sink, and parallel synthesis workers.
    ///
    /// # Returns
    ///
    /// - `VoiceCallSnapshot` - Updated `Listening` snapshot.
    pub fn start_call(&self) -> VoiceCallSnapshot {
        let Self { engine, .. } = self;
        let models_ready: bool = engine.are_active_models_ready();
        let pipeline_label: String = engine.active_pipeline_mode_label().to_string();
        let play_chime: bool = {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            let next_gen: u64 = guard.generation_id.saturating_add(1);
            guard.generation_id = next_gen;
            guard.state = VoiceCallState::Listening;
            #[cfg(not(target_arch = "wasm32"))]
            {
                guard.started_at = Some(Instant::now());
                guard.turn_speech_ended_at = None;
                guard.llm_request_sent_at = None;
                guard.first_tts_enqueued_at = None;
            }
            guard.muted = false;
            guard.speaker_enabled = true;
            guard.audio_output_route = detect_active_audio_output_route();
            guard.user_transcript.clear();
            guard.interim_transcript.clear();
            guard.ai_transcript.clear();
            guard.waveform_bars = vec![0.0; VOICE_CALL_WAVEFORM_BARS];
            guard.energy_level = 0.0;
            guard.vad.reset();
            let ep_mode: VoiceEndpointingMode = guard.endpointing_mode;
            guard.vad.set_endpointing_mode(ep_mode);
            guard.splitter.clear();
            guard.tts_queue.clear();
            guard.next_tts_seq = 0;
            guard.playback_queue.reset(next_gen);
            guard.barge_in_pending = false;
            self.set_barge_in_atomic(false);
            guard.pipeline_mode_label = pipeline_label;
            guard.turn_first_chunk_queued = false;
            guard.llm_stream_open = false;
            guard.llm_first_delta_recorded = false;
            guard.tts_first_audio_recorded = false;
            guard.status_hint = if models_ready {
                VOICE_CALL_HINT_READY.to_string()
            } else {
                VOICE_CALL_HINT_MISSING_MODELS.to_string()
            };
            guard.earcon_enabled && guard.speaker_enabled
        };
        engine.prewarm_for_voice_call();
        if play_chime {
            engine
                .pcm_player()
                .play_earcon_nonblocking(VoiceEarconKind::CallConnected);
        }
        self.ensure_tts_worker_spawned();
        self.snapshot()
    }

    /// Returns the currently active hardware [`AudioOutputRoute`] for this voice call session.
    ///
    /// # Returns
    ///
    /// - `AudioOutputRoute` - Active audio output route.
    #[must_use]
    pub fn active_audio_output_route(&self) -> AudioOutputRoute {
        let detected: AudioOutputRoute = detect_active_audio_output_route();
        let current: AudioOutputRoute = self.read_call_inner().audio_output_route;
        if detected.is_external_headset() && current != detected {
            return detected;
        }
        current
    }

    /// Switches the voice call's hardware audio output route cleanly via the platform audio router.
    ///
    /// # Arguments
    ///
    /// - `AudioOutputRoute` - Desired audio output route (`Speaker`, `Earpiece`, `Headphones`, or `Bluetooth`).
    ///
    /// # Returns
    ///
    /// - `AudioOutputRoute` - Resulting active audio output route.
    pub fn set_audio_output_route(&self, route: AudioOutputRoute) -> AudioOutputRoute {
        let applied: AudioOutputRoute = set_audio_output_route(route);
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
        guard.audio_output_route = applied;
        guard.speaker_enabled = true;
        applied
    }

    /// Cycles the voice call's active audio output route (honoring connected Bluetooth/wired headsets, or toggling `Speaker <-> Earpiece`).
    ///
    /// # Returns
    ///
    /// - `AudioOutputRoute` - Newly active audio output route.
    pub fn cycle_audio_output_route(&self) -> AudioOutputRoute {
        let current: AudioOutputRoute = self.active_audio_output_route();
        let next_route: AudioOutputRoute = cycle_audio_output_route(current);
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
        guard.audio_output_route = next_route;
        guard.speaker_enabled = true;
        next_route
    }

    /// Enables or disables live call speaker audio output without ending the active call or stopping STT/LLM processing.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to route TTS playback to speaker output, `false` to silence speaker output.
    ///
    /// # Returns
    ///
    /// - `bool` - Resulting speaker output state.
    pub fn set_speaker_enabled(&self, enabled: bool) -> bool {
        let Self { engine, .. } = self;
        let detected: AudioOutputRoute = detect_active_audio_output_route();
        let target_route: AudioOutputRoute = if enabled {
            if detected.is_external_headset() {
                detected
            } else {
                set_audio_output_route(AudioOutputRoute::Speaker)
            }
        } else {
            AudioOutputRoute::Earpiece
        };
        {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            guard.speaker_enabled = enabled;
            guard.audio_output_route = target_route;
        }
        if !enabled {
            engine.stop_speaking();
        }
        enabled
    }

    /// Returns whether live call speaker audio output is currently enabled.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when speaker output is enabled.
    #[must_use]
    pub fn is_speaker_enabled(&self) -> bool {
        self.read_call_inner().speaker_enabled
    }

    /// Terminates the active voice call immediately, killing the persistent audio sink, Piper daemon, queued synthesis jobs, and microphone capture.
    ///
    /// # Returns
    ///
    /// - `VoiceCallSnapshot` - Updated `Inactive` snapshot.
    pub fn end_call(&self) -> VoiceCallSnapshot {
        let Self {
            engine,
            tts_notify,
            playback_notify,
            ..
        } = self;
        {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            let next_gen: u64 = guard.generation_id.saturating_add(1);
            guard.generation_id = next_gen;
            guard.state = VoiceCallState::Inactive;
            #[cfg(not(target_arch = "wasm32"))]
            {
                guard.started_at = None;
                guard.turn_speech_ended_at = None;
                guard.llm_request_sent_at = None;
                guard.first_tts_enqueued_at = None;
            }
            guard.muted = false;
            guard.speaker_enabled = true;
            guard.audio_output_route = detect_active_audio_output_route();
            guard.interim_transcript.clear();
            guard.waveform_bars = vec![0.0; VOICE_CALL_WAVEFORM_BARS];
            guard.energy_level = 0.0;
            guard.vad.reset();
            guard.splitter.clear();
            guard.tts_queue.clear();
            guard.next_tts_seq = 0;
            guard.playback_queue.reset(next_gen);
            guard.barge_in_pending = false;
            self.set_barge_in_atomic(false);
            guard.llm_stream_open = false;
            guard.status_hint.clear();
        }
        let _: u64 = engine.advance_playback_generation();
        engine.reset_audio_meter();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let engine_bg: VoiceEngineHandle = engine.clone();
            let _: JoinHandle<()> = spawn(move || {
                engine_bg.stop_speaking();
                engine_bg.cancel_mic_recording();
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            engine.stop_speaking();
            engine.cancel_mic_recording();
        }
        tts_notify.notify_waiters();
        playback_notify.notify_waiters();
        self.snapshot()
    }

    /// Switches the active VAD silence endpointing responsiveness profile (`Turbo` `280ms` | `Balanced` `420ms` | `Relaxed` `700ms`).
    ///
    /// # Arguments
    ///
    /// - `VoiceEndpointingMode` - Target endpointing profile.
    ///
    /// # Returns
    ///
    /// - `VoiceCallSnapshot` - Updated call snapshot.
    pub fn set_endpointing_mode(&self, mode: VoiceEndpointingMode) -> VoiceCallSnapshot {
        {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            guard.endpointing_mode = mode;
            guard.vad.set_endpointing_mode(mode);
        }
        self.snapshot()
    }

    /// Toggles automatic full-duplex voice barge-in while AI is thinking or speaking.
    ///
    /// # Returns
    ///
    /// - `VoiceCallSnapshot` - Updated call snapshot.
    pub fn toggle_auto_barge_in(&self) -> VoiceCallSnapshot {
        {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            guard.auto_barge_in = !guard.auto_barge_in;
        }
        self.snapshot()
    }

    /// Toggles pure-Rust instant acoustic feedback earcon chimes.
    ///
    /// # Returns
    ///
    /// - `VoiceCallSnapshot` - Updated call snapshot.
    pub fn toggle_earcon(&self) -> VoiceCallSnapshot {
        {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            guard.earcon_enabled = !guard.earcon_enabled;
        }
        self.snapshot()
    }

    /// Updates the speculative live interim STT transcript preview shown while the user is still speaking.
    ///
    /// # Arguments
    ///
    /// - `&str` - Interim partial transcription text.
    pub fn set_interim_transcript(&self, text: &str) {
        let trimmed: &str = text.trim();
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
        if guard.state == VoiceCallState::Listening {
            guard.interim_transcript = trimmed.to_string();
        }
    }

    /// Records the exact wall-clock timestamp when an LLM request is dispatched so `last_llm_ttft_ms` measures real time-to-first-token.
    pub fn mark_llm_request_sent(&self) {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
        #[cfg(not(target_arch = "wasm32"))]
        {
            guard.llm_request_sent_at = Some(Instant::now());
        }
        guard.llm_first_delta_recorded = false;
        guard.tts_first_audio_recorded = false;
        guard.turn_first_chunk_queued = false;
    }

    /// Updates the lock-free barge-in flag read by [`Self::take_barge_in_signal`].
    ///
    /// # Arguments
    ///
    /// - `&Self` - Controller handle.
    /// - `bool` - New barge-in pending flag.
    fn set_barge_in_atomic(&self, value: bool) {
        let Self {
            barge_in_pending, ..
        } = self;
        barge_in_pending.store(value, Ordering::Release);
    }

    /// Consumes and returns `true` when automatic full-duplex voice barge-in has fired without blocking on any lock.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` once per automatic barge-in trigger.
    pub fn take_barge_in_signal(&self) -> bool {
        let Self {
            barge_in_pending, ..
        } = self;
        barge_in_pending.swap(false, Ordering::AcqRel)
    }

    /// Drains the 200ms pre-roll PCM samples buffered by the adaptive VAD immediately prior to speech onset.
    ///
    /// # Returns
    ///
    /// - `Vec<i16>` - Pre-roll mono 16-bit PCM samples to prepend onto the captured utterance.
    pub fn take_vad_pre_roll(&self) -> Vec<i16> {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
        guard.vad.take_pre_roll_samples()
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
                drop(guard);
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

    /// Feeds one real-time 16 kHz PCM audio frame into the adaptive VAD, updates waveform spectrum bars, and executes `<20ms` automatic full-duplex voice barge-in when sustained user speech occurs during `Thinking` or `Speaking`.
    ///
    /// # Arguments
    ///
    /// - `&[i16]` - Mono 16-bit PCM sample frame.
    ///
    /// # Returns
    ///
    /// - `VadFrameOutcome` - Adaptive RMS energy, 24-bar spectrum, onset/speech flags, and barge-in trigger status.
    pub fn push_audio_frame(&self, pcm_i16: &[i16]) -> VadFrameOutcome {
        let Self {
            engine,
            tts_notify,
            playback_notify,
            ..
        } = self;
        let (outcome, triggered_barge, play_speech_end_chime, play_barge_chime, publish_mic_meter): (
            VadFrameOutcome,
            bool,
            bool,
            bool,
            bool,
        ) = {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            if guard.muted || guard.state == VoiceCallState::Inactive {
                return VadFrameOutcome {
                    energy_level: 0.0,
                    waveform_bars: vec![0.0; VOICE_CALL_WAVEFORM_BARS],
                    is_speech: false,
                    utterance_ended: false,
                    speech_onset: false,
                    noise_floor: guard.vad.noise_floor(),
                    speech_duration_ms: 0,
                    barge_in_triggered: false,
                };
            }
            let in_ai_turn: bool = matches!(
                guard.state,
                VoiceCallState::Speaking | VoiceCallState::Thinking
            );
            if in_ai_turn {
                let (rms, _, _): (f32, f32, f32) =
                    VoiceActivityDetector::analyze_frame_metrics(pcm_i16);
                let bars: Vec<f32> = VoiceActivityDetector::compute_spectrum_bars(pcm_i16);
                let is_speaking: bool = guard.state == VoiceCallState::Speaking;
                let barged: bool =
                    guard.auto_barge_in && guard.vad.evaluate_barge_in_frame(pcm_i16);
                let mut chime_barge: bool = false;
                if barged {
                    let next_gen: u64 = guard.generation_id.saturating_add(1);
                    guard.generation_id = next_gen;
                    guard.tts_queue.clear();
                    guard.next_tts_seq = 0;
                    guard.playback_queue.reset(next_gen);
                    guard.splitter.clear();
                    guard.interim_transcript.clear();
                    guard.barge_in_pending = true;
                    self.set_barge_in_atomic(true);
                    guard.llm_stream_open = false;
                    guard.state = VoiceCallState::Listening;
                    guard.status_hint = VOICE_CALL_HINT_BARGE_IN.to_string();
                    guard.energy_level = rms;
                    guard.waveform_bars = bars.clone();
                    chime_barge = guard.earcon_enabled;
                } else if !is_speaking {
                    guard.energy_level = rms;
                    guard.waveform_bars = bars.clone();
                }
                let out: VadFrameOutcome = VadFrameOutcome {
                    energy_level: rms,
                    waveform_bars: bars,
                    is_speech: barged,
                    utterance_ended: false,
                    speech_onset: barged,
                    noise_floor: guard.vad.noise_floor(),
                    speech_duration_ms: 0,
                    barge_in_triggered: barged,
                };
                (out, barged, false, chime_barge, barged)
            } else {
                let out: VadFrameOutcome = guard.vad.process_pcm_i16(pcm_i16);
                guard.energy_level = out.get_energy_level();
                guard.waveform_bars = out.get_waveform_bars().clone();
                let mut chime_end: bool = false;
                if out.get_utterance_ended() {
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        guard.turn_speech_ended_at = Some(Instant::now());
                    }
                    chime_end = guard.earcon_enabled;
                }
                (out, false, chime_end, false, true)
            }
        };
        if triggered_barge {
            engine.stop_speaking();
            tts_notify.notify_waiters();
            playback_notify.notify_waiters();
            if play_barge_chime {
                engine
                    .pcm_player()
                    .play_earcon_nonblocking(VoiceEarconKind::BargeIn);
            }
        } else if play_speech_end_chime {
            engine
                .pcm_player()
                .play_earcon_nonblocking(VoiceEarconKind::SpeechEnded);
        }
        if publish_mic_meter {
            engine.publish_audio_meter_pcm(pcm_i16, VoiceAudioMeterSource::Mic);
        }
        outcome
    }

    /// Transcribes a captured utterance `.wav` file locally using open-source STT, records `last_stt_ms` telemetry, and advances state `Transcribing -> Thinking`.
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
            #[cfg(not(target_arch = "wasm32"))]
            if guard.turn_speech_ended_at.is_none() {
                guard.turn_speech_ended_at = Some(Instant::now());
            }
        }
        match engine.transcribe_audio_file(wav_path) {
            Ok(result) => {
                let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
                guard.last_stt_ms = result.get_duration_ms();
                guard.user_transcript = result.get_text().clone();
                guard.interim_transcript.clear();
                guard.ai_transcript.clear();
                guard.splitter.clear();
                guard.turn_first_chunk_queued = false;
                guard.llm_first_delta_recorded = false;
                guard.tts_first_audio_recorded = false;
                #[cfg(not(target_arch = "wasm32"))]
                {
                    guard.llm_request_sent_at = Some(Instant::now());
                }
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

    /// Transitions an active call into `Thinking` for a user prompt and resets streaming AI caption buffers and per-turn latency clocks.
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
        guard.interim_transcript.clear();
        guard.ai_transcript.clear();
        guard.splitter.clear();
        guard.turn_first_chunk_queued = false;
        guard.llm_stream_open = true;
        guard.llm_first_delta_recorded = false;
        guard.tts_first_audio_recorded = false;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let now: Instant = Instant::now();
            if guard.turn_speech_ended_at.is_none() {
                guard.turn_speech_ended_at = Some(now);
            }
            guard.llm_request_sent_at = Some(now);
            guard.first_tts_enqueued_at = None;
        }
        guard.state = VoiceCallState::Thinking;
        guard.status_hint = VOICE_CALL_HINT_THINKING.to_string();
    }

    /// Ingests a live `LlmStreamEvent::Delta` chunk, measures `last_llm_ttft_ms`, applies First-Clause Fast-Start chunking, and enqueues clauses into the parallel look-ahead TTS prefetch pipeline.
    ///
    /// # Arguments
    ///
    /// - `&str` - Incremental streaming LLM delta.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Clauses newly enqueued into the ultra-low-latency TTS pipeline.
    pub fn push_llm_delta(&self, delta: &str) -> Vec<String> {
        let Self { tts_notify, .. } = self;
        let sentences: Vec<String> = {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            if guard.state == VoiceCallState::Inactive {
                return Vec::new();
            }
            if !delta.is_empty() && !guard.llm_first_delta_recorded {
                guard.llm_first_delta_recorded = true;
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(sent_at) = guard.llm_request_sent_at {
                    guard.last_llm_ttft_ms = sent_at.elapsed().as_millis() as u64;
                }
            }
            guard.ai_transcript.push_str(delta);
            guard.llm_stream_open = true;
            let ready: Vec<String> = guard.splitter.push_delta(delta);
            if !ready.is_empty() {
                let gen_id: u64 = guard.generation_id;
                for sentence in ready.iter() {
                    let is_first: bool = !guard.turn_first_chunk_queued;
                    if is_first {
                        guard.turn_first_chunk_queued = true;
                        #[cfg(not(target_arch = "wasm32"))]
                        {
                            guard.first_tts_enqueued_at = Some(Instant::now());
                        }
                    }
                    let seq: u64 = guard.next_tts_seq;
                    guard.next_tts_seq = guard.next_tts_seq.saturating_add(1);
                    guard.tts_queue.push_back(TtsQueuedChunk {
                        seq,
                        generation_id: gen_id,
                        text: sentence.clone(),
                        is_first_of_turn: is_first,
                    });
                }
                guard.state = VoiceCallState::Speaking;
                guard.status_hint = VOICE_CALL_HINT_SPEAKING.to_string();
            }
            ready
        };
        if !sentences.is_empty() {
            self.ensure_tts_worker_spawned();
            tts_notify.notify_waiters();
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
        let engine_speaking: bool = engine.is_speaking();
        let tail: Option<String> = {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            if guard.state == VoiceCallState::Inactive {
                return None;
            }
            guard.llm_stream_open = false;
            let maybe_tail: Option<String> = guard.splitter.flush();
            if let Some(ref sentence) = maybe_tail {
                let is_first: bool = !guard.turn_first_chunk_queued;
                if is_first {
                    guard.turn_first_chunk_queued = true;
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        guard.first_tts_enqueued_at = Some(Instant::now());
                    }
                }
                let seq: u64 = guard.next_tts_seq;
                guard.next_tts_seq = guard.next_tts_seq.saturating_add(1);
                let gen_id: u64 = guard.generation_id;
                guard.tts_queue.push_back(TtsQueuedChunk {
                    seq,
                    generation_id: gen_id,
                    text: sentence.clone(),
                    is_first_of_turn: is_first,
                });
                guard.state = VoiceCallState::Speaking;
                guard.status_hint = VOICE_CALL_HINT_SPEAKING.to_string();
            } else if guard.tts_queue.is_empty()
                && guard.playback_queue.pending_count() == 0
                && !engine_speaking
            {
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
            tts_notify.notify_waiters();
        }
        tail
    }

    /// Immediately barges in to interrupt AI speech, clearing queued TTS chunks, flushing the ordered prefetch buffer, and killing the persistent audio sink (`<15ms`) without ending the call.
    ///
    /// # Returns
    ///
    /// - `VoiceCallSnapshot` - Updated `Listening` (or `Muted`) snapshot.
    pub fn interrupt_ai_speech(&self) -> VoiceCallSnapshot {
        let Self {
            engine,
            tts_notify,
            playback_notify,
            ..
        } = self;
        let play_chime: bool = {
            let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
            if guard.state == VoiceCallState::Inactive {
                drop(guard);
                return self.snapshot();
            }
            let next_gen: u64 = guard.generation_id.saturating_add(1);
            guard.generation_id = next_gen;
            guard.tts_queue.clear();
            guard.next_tts_seq = 0;
            guard.playback_queue.reset(next_gen);
            guard.splitter.clear();
            guard.barge_in_pending = true;
            self.set_barge_in_atomic(true);
            guard.llm_stream_open = false;
            guard.state = if guard.muted {
                VoiceCallState::Muted
            } else {
                VoiceCallState::Listening
            };
            guard.status_hint = VOICE_CALL_HINT_INTERRUPTED.to_string();
            guard.earcon_enabled
        };
        engine.stop_speaking();
        tts_notify.notify_waiters();
        playback_notify.notify_waiters();
        if play_chime {
            engine
                .pcm_player()
                .play_earcon_nonblocking(VoiceEarconKind::BargeIn);
        }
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

    /// Explicitly records per-turn latency telemetry (`stt_ms`, `llm_ttft_ms`, `tts_first_audio_ms`, `turn_ttfa_ms`) onto the live snapshot.
    ///
    /// # Arguments
    ///
    /// - `u64` - STT recognition latency in milliseconds.
    /// - `u64` - LLM time-to-first-token latency in milliseconds.
    /// - `u64` - TTS time-to-first-audio latency in milliseconds.
    /// - `u64` - End-to-end turn Time-To-First-Audio latency in milliseconds.
    pub fn record_latency_telemetry(
        &self,
        stt_ms: u64,
        llm_ttft_ms: u64,
        tts_first_audio_ms: u64,
        turn_ttfa_ms: u64,
    ) {
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = self.write_call_inner();
        guard.last_stt_ms = stt_ms;
        guard.last_llm_ttft_ms = llm_ttft_ms;
        guard.last_tts_first_audio_ms = tts_first_audio_ms;
        guard.last_turn_ttfa_ms = turn_ttfa_ms;
    }

    /// Records the first audible audio timing for the active turn once chunk `#0` reaches hardware playback.
    ///
    /// # Arguments
    ///
    /// - `u64` - Generation ID of the played chunk.
    /// - `u64` - Synthesis duration in milliseconds (`0` on RAM cache hit).
    #[cfg(not(target_arch = "wasm32"))]
    async fn record_first_audio_reached(&self, gen_id: u64, synth_ms: u64) {
        let Self { inner, .. } = self;
        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> = inner.write().await;
        if guard.generation_id != gen_id || guard.tts_first_audio_recorded {
            return;
        }
        guard.tts_first_audio_recorded = true;
        let tts_ms: u64 = guard
            .first_tts_enqueued_at
            .map(|t: Instant| t.elapsed().as_millis() as u64)
            .unwrap_or(synth_ms);
        guard.last_tts_first_audio_ms = tts_ms;
        let ttfa_ms: u64 = guard
            .turn_speech_ended_at
            .map(|t: Instant| t.elapsed().as_millis() as u64)
            .unwrap_or_else(|| {
                guard
                    .last_stt_ms
                    .saturating_add(guard.last_llm_ttft_ms)
                    .saturating_add(tts_ms)
            });
        guard.last_turn_ttfa_ms = ttfa_ms;
        guard.turn_speech_ended_at = None;
    }

    /// Spawns the 2-worker parallel look-ahead TTS synthesis pool and the dedicated strictly ordered gapless playback worker.
    #[cfg(not(target_arch = "wasm32"))]
    fn ensure_tts_worker_spawned(&self) {
        let Self {
            worker_running,
            playback_worker_running,
            ..
        } = self;
        if worker_running
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            for worker_idx in 0..VOICE_PARALLEL_SYNTH_WORKERS {
                let controller: Self = self.clone();
                let running_flag: Arc<AtomicBool> = Arc::clone(worker_running);
                let is_primary: bool = worker_idx == 0;
                let _: JoinHandle<()> = spawn(move || {
                    let rt_res: Result<Runtime, io::Error> =
                        Builder::new_current_thread().enable_time().build();
                    let Ok(rt) = rt_res else {
                        if is_primary {
                            running_flag.store(false, Ordering::Release);
                        }
                        return;
                    };
                    let _: Result<(), Box<dyn Any + Send>> =
                        catch_unwind(AssertUnwindSafe(move || {
                            rt.block_on(async move {
                                loop {
                                    let next_item: Option<TtsQueuedChunk> = {
                                        let mut guard: RwLockWriteGuard<'_, VoiceCallInner> =
                                            controller.inner.write().await;
                                        if guard.state == VoiceCallState::Inactive {
                                            break;
                                        }
                                        guard.tts_queue.pop_front()
                                    };
                                    if let Some(chunk) = next_item {
                                        let cfg: VoiceConfig = controller.engine.config();
                                        let models_dir: PathBuf = controller.engine.models_dir();
                                        if let Some(piper_model) =
                                            PersistentPiperDaemon::resolve_streamable_model(
                                                &cfg,
                                                &models_dir,
                                            )
                                        {
                                            let sink: PersistentRawPcmPlayer =
                                                controller.engine.pcm_player();
                                            let daemon: PersistentPiperDaemon =
                                                controller.engine.piper_daemon();
                                            let start_t: Instant = Instant::now();
                                            if daemon
                                                .ensure_warm(&piper_model, cfg.get_tts_rate(), sink)
                                                .is_ok()
                                                && daemon.send_sentence(&chunk.text).is_ok()
                                            {
                                                if chunk.is_first_of_turn {
                                                    controller
                                                        .record_first_audio_reached(
                                                            chunk.generation_id,
                                                            start_t.elapsed().as_millis() as u64,
                                                        )
                                                        .await;
                                                }
                                                continue;
                                            }
                                        }
                                        match controller.engine.synthesize_pcm_cached(&chunk.text) {
                                            Ok((audio, synth_ms, from_cache)) => {
                                                let ready_chunk: SynthesizedPcmChunk =
                                                    SynthesizedPcmChunk::new(
                                                        chunk.seq,
                                                        chunk.generation_id,
                                                        audio.get_sample_rate_hz(),
                                                        Arc::clone(audio.get_pcm_bytes()),
                                                        synth_ms,
                                                        from_cache,
                                                        chunk.is_first_of_turn,
                                                    );
                                                let pushed: bool = {
                                                    let mut guard: RwLockWriteGuard<
                                                        '_,
                                                        VoiceCallInner,
                                                    > = controller.inner.write().await;
                                                    guard
                                                        .playback_queue
                                                        .push_synthesized(ready_chunk)
                                                };
                                                if pushed {
                                                    controller.playback_notify.notify_one();
                                                }
                                            }
                                            Err(err) => {
                                                let mut guard: RwLockWriteGuard<
                                                    '_,
                                                    VoiceCallInner,
                                                > = controller.inner.write().await;
                                                if guard.generation_id == chunk.generation_id
                                                    && guard.state != VoiceCallState::Inactive
                                                {
                                                    guard.status_hint = err;
                                                    guard.playback_queue.next_play_seq = guard
                                                        .playback_queue
                                                        .next_play_seq
                                                        .max(chunk.seq.saturating_add(1));
                                                }
                                                controller.playback_notify.notify_one();
                                            }
                                        }
                                        continue;
                                    }
                                    let _: Result<(), _> = timeout(
                                        Duration::from_millis(120),
                                        controller.tts_notify.notified(),
                                    )
                                    .await;
                                }
                            });
                        }));
                    if is_primary {
                        running_flag.store(false, Ordering::Release);
                    }
                });
            }
        }
        if playback_worker_running
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            let controller: Self = self.clone();
            let pb_flag: Arc<AtomicBool> = Arc::clone(playback_worker_running);
            let _: JoinHandle<()> = spawn(move || {
                let rt_res: Result<Runtime, io::Error> =
                    Builder::new_current_thread().enable_time().build();
                let Ok(rt) = rt_res else {
                    pb_flag.store(false, Ordering::Release);
                    return;
                };
                let _: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(
                    move || {
                        rt.block_on(async move {
                            loop {
                                let next_ready: Option<SynthesizedPcmChunk> = {
                                    let mut guard: RwLockWriteGuard<'_, VoiceCallInner> =
                                        controller.inner.write().await;
                                    if guard.state == VoiceCallState::Inactive {
                                        break;
                                    }
                                    guard.playback_queue.pop_next_ready()
                                };
                                if let Some(chunk) = next_ready {
                                    let gen_id: u64 = chunk.get_generation_id();
                                    let (still_valid, speaker_on): (bool, bool) = {
                                        let guard: RwLockReadGuard<'_, VoiceCallInner> =
                                            controller.inner.read().await;
                                        (
                                            guard.generation_id == gen_id
                                                && guard.state != VoiceCallState::Inactive,
                                            guard.speaker_enabled,
                                        )
                                    };
                                    if !still_valid {
                                        continue;
                                    }
                                    if chunk.get_is_first_of_turn() {
                                        controller
                                            .record_first_audio_reached(
                                                gen_id,
                                                chunk.get_synth_ms(),
                                            )
                                            .await;
                                    }
                                    if !speaker_on {
                                        continue;
                                    }
                                    let pcm_sink: PersistentRawPcmPlayer =
                                        controller.engine.pcm_player();
                                    let sr: u32 = chunk.get_sample_rate_hz().max(8_000);
                                    let pcm_slice: &[u8] = chunk.get_pcm_bytes().as_slice();
                                    let samples_per_slice: usize = ((u64::from(sr)
                                        .saturating_mul(VOICE_METER_SLICE_MS))
                                        / 1_000)
                                        .max(160)
                                        as usize;
                                    let bytes_per_slice: usize = samples_per_slice.saturating_mul(2);
                                    let streamed_ok: bool = pcm_sink.write_pcm(sr, pcm_slice).is_ok();
                                    if streamed_ok {
                                        let mut offset: usize = 0;
                                        let mut slice_i16: Vec<i16> =
                                            Vec::with_capacity(samples_per_slice);
                                        while offset < pcm_slice.len() {
                                            let keep_metering: bool = {
                                                let guard: RwLockReadGuard<'_, VoiceCallInner> =
                                                    controller.inner.read().await;
                                                guard.generation_id == gen_id
                                                    && guard.state != VoiceCallState::Inactive
                                            };
                                            if !keep_metering {
                                                break;
                                            }
                                            let end: usize = (offset.saturating_add(bytes_per_slice))
                                                .min(pcm_slice.len());
                                            slice_i16.clear();
                                            let (pairs, _): (&[[u8; 2]], &[u8]) =
                                                pcm_slice[offset..end].as_chunks::<2>();
                                            for pair in pairs.iter() {
                                                slice_i16.push(i16::from_le_bytes(*pair));
                                            }
                                            controller.engine.publish_audio_meter_pcm_at_rate(
                                                &slice_i16,
                                                sr,
                                                VoiceAudioMeterSource::Tts,
                                            );
                                            let bars: Vec<f32> =
                                                VoiceActivityDetector::compute_spectrum_bars(
                                                    &slice_i16,
                                                );
                                            let (rms, _, _): (f32, f32, f32) =
                                                VoiceActivityDetector::analyze_frame_metrics(
                                                    &slice_i16,
                                                );
                                            {
                                                let mut guard: RwLockWriteGuard<
                                                    '_,
                                                    VoiceCallInner,
                                                > = controller.inner.write().await;
                                                if guard.generation_id == gen_id
                                                    && guard.state == VoiceCallState::Speaking
                                                {
                                                    guard.energy_level = rms;
                                                    guard.waveform_bars = bars;
                                                }
                                            }
                                            offset = end;
                                            sleep(Duration::from_millis(VOICE_METER_SLICE_MS));
                                        }
                                    } else {
                                        let wav_bytes: Vec<u8> =
                                            encode_pcm_le_to_wav_bytes(sr, pcm_slice);
                                        let tmp_wav: PathBuf = make_voice_temp_path(
                                            VOICE_STEM_NEURAL_TTS,
                                            VOICE_WAV_EXT,
                                        );
                                        if fs::write(&tmp_wav, &wav_bytes).is_ok() {
                                            if let Some(Ok(())) =
                                                invoke_native_playback_hook(&tmp_wav)
                                            {
                                                let mut offset: usize = 0;
                                                let mut slice_i16: Vec<i16> =
                                                    Vec::with_capacity(samples_per_slice);
                                                while offset < pcm_slice.len() {
                                                    let keep_playing: bool = {
                                                        let guard: RwLockReadGuard<
                                                            '_,
                                                            VoiceCallInner,
                                                        > = controller.inner.read().await;
                                                        guard.generation_id == gen_id
                                                            && guard.state
                                                                != VoiceCallState::Inactive
                                                    };
                                                    if !keep_playing {
                                                        invoke_native_tts_stop_hook();
                                                        break;
                                                    }
                                                    let end: usize = (offset
                                                        .saturating_add(bytes_per_slice))
                                                    .min(pcm_slice.len());
                                                    slice_i16.clear();
                                                    let (pairs, _): (&[[u8; 2]], &[u8]) =
                                                        pcm_slice[offset..end].as_chunks::<2>();
                                                    for pair in pairs.iter() {
                                                        slice_i16.push(i16::from_le_bytes(*pair));
                                                    }
                                                    controller
                                                        .engine
                                                        .publish_audio_meter_pcm_at_rate(
                                                            &slice_i16,
                                                            sr,
                                                            VoiceAudioMeterSource::Tts,
                                                        );
                                                    offset = end;
                                                    sleep(Duration::from_millis(
                                                        VOICE_METER_SLICE_MS,
                                                    ));
                                                }
                                            } else if let Ok(mut child) = play_wav_file(&tmp_wav) {
                                                let mut offset: usize = 0;
                                                let mut slice_i16: Vec<i16> =
                                                    Vec::with_capacity(samples_per_slice);
                                                loop {
                                                    let keep_playing: bool = {
                                                        let guard: RwLockReadGuard<
                                                            '_,
                                                            VoiceCallInner,
                                                        > = controller.inner.read().await;
                                                        guard.generation_id == gen_id
                                                            && guard.state
                                                                != VoiceCallState::Inactive
                                                    };
                                                    if !keep_playing {
                                                        let _: Result<(), io::Error> = child.kill();
                                                        let _: Result<ExitStatus, io::Error> =
                                                            child.wait();
                                                        break;
                                                    }
                                                    if offset < pcm_slice.len() {
                                                        let end: usize = (offset
                                                            .saturating_add(bytes_per_slice))
                                                        .min(pcm_slice.len());
                                                        slice_i16.clear();
                                                        let (pairs, _): (&[[u8; 2]], &[u8]) =
                                                            pcm_slice[offset..end].as_chunks::<2>();
                                                        for pair in pairs.iter() {
                                                            slice_i16
                                                                .push(i16::from_le_bytes(*pair));
                                                        }
                                                        controller
                                                            .engine
                                                            .publish_audio_meter_pcm_at_rate(
                                                                &slice_i16,
                                                                sr,
                                                                VoiceAudioMeterSource::Tts,
                                                            );
                                                        let bars: Vec<f32> = VoiceActivityDetector::compute_spectrum_bars(&slice_i16);
                                                        let (rms, _, _): (f32, f32, f32) =
                                                            VoiceActivityDetector::analyze_frame_metrics(&slice_i16);
                                                        {
                                                            let mut guard: RwLockWriteGuard<
                                                                '_,
                                                                VoiceCallInner,
                                                            > = controller.inner.write().await;
                                                            if guard.generation_id == gen_id
                                                                && guard.state
                                                                    == VoiceCallState::Speaking
                                                            {
                                                                guard.energy_level = rms;
                                                                guard.waveform_bars = bars;
                                                            }
                                                        }
                                                        offset = end;
                                                    }
                                                    if matches!(
                                                        child.try_wait(),
                                                        Ok(Some(_)) | Err(_)
                                                    ) {
                                                        break;
                                                    }
                                                    sleep(Duration::from_millis(
                                                        VOICE_METER_SLICE_MS,
                                                    ));
                                                }
                                            }
                                            let _: Result<(), io::Error> =
                                                fs::remove_file(&tmp_wav);
                                        }
                                    }
                                    continue;
                                }
                                let eng_speaking_before: bool = controller.engine.is_speaking();
                                let should_finish_speaking: bool = if eng_speaking_before {
                                    false
                                } else {
                                    let guard: RwLockReadGuard<'_, VoiceCallInner> =
                                        controller.inner.read().await;
                                    guard.state == VoiceCallState::Speaking
                                        && !guard.llm_stream_open
                                        && guard.tts_queue.is_empty()
                                        && guard.playback_queue.pending_count() == 0
                                };
                                if should_finish_speaking && !controller.engine.is_speaking() {
                                    controller
                                        .engine
                                        .audio_meter
                                        .reset_if_source(VoiceAudioMeterSource::Tts);
                                    let mut guard: RwLockWriteGuard<'_, VoiceCallInner> =
                                        controller.inner.write().await;
                                    if guard.state == VoiceCallState::Speaking
                                        && !guard.llm_stream_open
                                        && guard.tts_queue.is_empty()
                                        && guard.playback_queue.pending_count() == 0
                                    {
                                        guard.state = if guard.muted {
                                            VoiceCallState::Muted
                                        } else {
                                            VoiceCallState::Listening
                                        };
                                        guard.status_hint = VOICE_CALL_HINT_READY.to_string();
                                    }
                                }
                                let _: Result<(), _> = timeout(
                                    Duration::from_millis(VOICE_CALL_WORKER_POLL_MS * 4),
                                    controller.playback_notify.notified(),
                                )
                                .await;
                            }
                        });
                    },
                ));
                pb_flag.store(false, Ordering::Release);
            });
        }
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
        safe_rwlock_read(inner)
    }

    /// Acquires an exclusive write guard on `VoiceCallInner`.
    ///
    /// # Returns
    ///
    /// - `RwLockWriteGuard<'_, VoiceCallInner>` - Exclusive write guard.
    fn write_call_inner(&self) -> RwLockWriteGuard<'_, VoiceCallInner> {
        let Self { inner, .. } = self;
        safe_rwlock_write(inner)
    }
}

/// Static associated API wrappers on `VoiceEngineHandle`.
impl VoiceEngineHandle {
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
        build_openai_tts_payload(config, text, prefer_wav)
    }

    /// Returns the cross-platform open-source local and OpenAI-compatible TTS and STT model catalog (zero OS speech dependencies).
    ///
    /// # Returns
    ///
    /// - `Vec<BuiltInVoiceModelSpec>` - Ordered catalog of 6 TTS models and 5 STT models.
    #[must_use]
    pub fn builtin_model_catalog() -> Vec<BuiltInVoiceModelSpec> {
        builtin_voice_model_catalog()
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
    pub fn cycle_audio_output_route(current: AudioOutputRoute) -> AudioOutputRoute {
        cycle_audio_output_route(current)
    }

    /// Returns the default local weights directory (`~/.euv-agent/models/voice/`).
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Resolved local directory for downloaded open-source ONNX and GGML weights.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn default_models_dir() -> PathBuf {
        default_voice_models_dir()
    }

    /// Returns the relative fallback voice models directory on WebAssembly targets.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Relative models directory path.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn default_models_dir() -> PathBuf {
        default_voice_models_dir()
    }

    /// Detects the currently active hardware [`AudioOutputRoute`] without ever blocking UI frames.
    ///
    /// # Returns
    ///
    /// - `AudioOutputRoute` - Active route reported by the platform hook or cached non-blocking OS audio probe.
    #[must_use]
    pub fn detect_active_audio_output_route() -> AudioOutputRoute {
        detect_active_audio_output_route()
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
    pub fn download_spec_with_progress<F>(
        spec: &BuiltInVoiceModelSpec,
        models_dir: &Path,
        on_progress: &mut F,
    ) -> Result<PathBuf, String>
    where
        F: FnMut(u64, Option<u64>, &str),
    {
        download_voice_model_with_progress(spec, models_dir, on_progress)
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
    pub fn find_model_spec(model_id: &str) -> Option<BuiltInVoiceModelSpec> {
        find_voice_model_spec(model_id)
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
        load_voice_config(path)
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
        load_voice_config(path)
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
        prepare_spoken_response_text(raw)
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
    pub fn read_pcm_frame_from_stdout_cancellable(
        reader: &mut BufReader<ChildStdout>,
        frame_samples: usize,
        stop_flag: &AtomicBool,
    ) -> io::Result<Vec<i16>> {
        read_pcm_frame_from_stdout_cancellable(reader, frame_samples, stop_flag)
    }

    /// Registers pluggable native audio playback and speech synthesis bridge hooks for mobile hosts (Android JNI `AudioTrack`/`TextToSpeech`, iOS `AVAudioPlayer`/`AVSpeechSynthesizer`).
    ///
    /// # Arguments
    ///
    /// - `Option<NativeAudioPlaybackHook>` - Optional callback playing a local audio file natively.
    /// - `Option<NativeTtsSpeakHook>` - Optional callback speaking UTF-8 text natively.
    /// - `Option<NativeTtsStopHook>` - Optional callback stopping native playback or speech immediately.
    pub fn register_native_bridge_hooks(
        playback_hook: Option<NativeAudioPlaybackHook>,
        speak_hook: Option<NativeTtsSpeakHook>,
        stop_hook: Option<NativeTtsStopHook>,
    ) {
        register_native_voice_bridge_hooks(playback_hook, speak_hook, stop_hook)
    }

    /// Registers extended pluggable native mobile/host hooks for live speaking-state polling and on-device speech recognition (`SFSpeechRecognizer` / `SpeechRecognizer`).
    ///
    /// # Arguments
    ///
    /// - `Option<NativeTtsIsSpeakingHook>` - Optional callback returning `true` while native TTS or audio playback is actively playing.
    /// - `Option<NativeSttTranscribeHook>` - Optional callback transcribing a local WAV/audio file with `(audio_path, language_hint)`.
    pub fn register_native_extended_hooks(
        is_speaking_hook: Option<NativeTtsIsSpeakingHook>,
        stt_transcribe_hook: Option<NativeSttTranscribeHook>,
    ) {
        register_native_voice_extended_hooks(is_speaking_hook, stt_transcribe_hook)
    }

    /// Registers optional platform-specific audio output route query and setter hooks (for example Android `AudioManager` or iOS `AVAudioSession` FFI bridges).
    ///
    /// # Arguments
    ///
    /// - `Option<AudioRouteQueryHook>` - Optional callback returning the live hardware [`AudioOutputRoute`].
    /// - `Option<AudioRouteSetHook>` - Optional callback switching the OS output route and returning the resulting route.
    pub fn register_platform_audio_output_route_hooks(
        query_hook: Option<AudioRouteQueryHook>,
        set_hook: Option<AudioRouteSetHook>,
    ) {
        register_platform_audio_output_route_hooks(query_hook, set_hook)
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
    pub fn resolve_api_base_url(config: &VoiceConfig, fallback_base_url: Option<&str>) -> String {
        resolve_voice_api_base_url(config, fallback_base_url)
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
    pub fn resolve_api_key_with_fallback(
        config: &VoiceConfig,
        fallback_api_key: Option<&str>,
    ) -> String {
        resolve_voice_api_key_with_fallback(config, fallback_api_key)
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
    pub fn set_audio_output_route(route: AudioOutputRoute) -> AudioOutputRoute {
        set_audio_output_route(route)
    }

    /// Spawns a zero-buffering cross-platform open-source live 16 kHz mono `s16le` PCM capture stream to `stdout` (`pipe:1`), preferring `ffmpeg` and falling back cleanly to `rec`/`sox` or Linux `parecord`/`arecord`.
    ///
    /// # Returns
    ///
    /// - `Result<Child, String>` - Live PCM capture child process with `stdout` piped.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn spawn_low_latency_pcm_stream() -> Result<Child, String> {
        spawn_low_latency_ffmpeg_pcm_stream()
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
        text_contains_cjk(text)
    }

    /// Detects the dominant ISO-639-1 spoken language tag (`zh`, `ja`, `ko`, `ru`, `ar`, or `en`) from Unicode scripts in `text`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Spoken text to classify.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Normalized ISO-639-1 language tag.
    #[must_use]
    pub fn detect_spoken_language_tag(text: &str) -> &'static str {
        detect_spoken_language_tag(text)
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
    pub fn transcribe_audio_file_with_config(
        audio_path: &Path,
        config: &VoiceConfig,
        models_dir: &Path,
    ) -> Result<VoiceTranscriptionResult, String> {
        transcribe_audio_file(audio_path, config, models_dir)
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
    pub fn transcribe_audio_file_with_config(
        audio_path: &Path,
        config: &VoiceConfig,
        models_dir: &Path,
    ) -> Result<VoiceTranscriptionResult, String> {
        transcribe_audio_file(audio_path, config, models_dir)
    }
}
