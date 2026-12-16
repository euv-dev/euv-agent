use super::*;

/// Releases a model worker even if the worker returns early or unwinds.
#[cfg(not(target_arch = "wasm32"))]
/// Implements [`Drop`] for [`VoiceDownloadWorker`].
impl Drop for VoiceDownloadWorker {
    /// Returns one slot to the generation that started this worker.
    fn drop(&mut self) {
        let Self { generation } = self;
        voice_model_download_finish(*generation);
    }
}

/// Default calm breathing initialization for [`VoiceOrbPhysicsState`].
impl Default for VoiceOrbPhysicsState {
    /// Creates a calm connecting orb physics state with zero audio energy.
    ///
    /// # Returns
    ///
    /// - `Self` - Default calm orb physics state.
    fn default() -> Self {
        Self::with_initial_state(VoiceCallState::Connecting)
    }
}

/// Continuous 60fps spring envelope, 8-band spectrum modulation, and state-morphing physics for [`VoiceOrbPhysicsState`].
impl VoiceOrbPhysicsState {
    /// Creates a new orb physics state settled on the provided initial [`VoiceCallState`].
    ///
    /// # Arguments
    ///
    /// - `VoiceCallState` - Initial call lifecycle state.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized physics state with settled state weights.
    #[must_use]
    pub fn with_initial_state(initial: VoiceCallState) -> Self {
        let speaking_init: f32 = if initial == VoiceCallState::Speaking {
            1.0
        } else {
            0.0
        };
        let thinking_init: f32 = if matches!(
            initial,
            VoiceCallState::Thinking | VoiceCallState::Transcribing
        ) {
            1.0
        } else {
            0.0
        };
        let muted_init: f32 = if initial == VoiceCallState::Muted {
            1.0
        } else {
            0.0
        };
        Self {
            phase_rad: 0.0,
            orbit_rad: 0.0,
            smoothed_energy: 0.0,
            band_envelopes: [0.0; VCALL_ORB_BAND_COUNT],
            state_blend: 1.0,
            previous_state: initial,
            target_state: initial,
            audio_source: OrbAudioSource::Silent,
            speaking_radiance: speaking_init,
            thinking_orbit: thinking_init,
            muted_calm: muted_init,
        }
    }

    /// Advances continuous orb phase, asymmetric attack/release envelopes, 8-band spectrum damping, and smooth state morphing by real frame delta `dt_secs`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable orb physics state.
    /// - `f32` - Real elapsed frame delta in seconds.
    /// - `VoiceCallState` - Active voice call lifecycle state.
    /// - `f32` - Raw normalized scalar RMS audio energy (`0.0..=1.0`).
    /// - `[f32; VCALL_ORB_BAND_COUNT]` - Raw normalized 8-band audio spectrum (`0.0..=1.0`).
    /// - `OrbAudioSource` - Active audio source (`Silent`, `Mic`, or `Tts`).
    /// - `bool` - Whether reduced-motion accessibility mode is enabled.
    pub fn step(
        &mut self,
        dt_secs: f32,
        next_state: VoiceCallState,
        rms: f32,
        bands: [f32; VCALL_ORB_BAND_COUNT],
        source: OrbAudioSource,
        reduced_motion: bool,
    ) {
        let safe_dt: f32 = if dt_secs.is_finite() && dt_secs > 0.0 {
            AgentSafeSync::clamp_f32(dt_secs, VCALL_ORB_MIN_DT_SECS, VCALL_ORB_MAX_DT_SECS)
        } else {
            0.0
        };
        let prev_target: VoiceCallState = self.get_target_state();
        if next_state != prev_target {
            let _: &mut Self = self.set_previous_state(prev_target);
            let _: &mut Self = self.set_target_state(next_state);
            let _: &mut Self = self.set_state_blend(0.0);
        }
        let _: &mut Self = self.set_audio_source(source);
        if safe_dt <= 0.0 {
            return;
        }
        let next_blend: f32 = AgentSafeSync::clamp_f32(
            self.get_state_blend() + safe_dt * VCALL_ORB_STATE_BLEND_RATE,
            0.0,
            1.0,
        );
        let _: &mut Self = self.set_state_blend(next_blend);
        let suppress_input: bool =
            next_state == VoiceCallState::Muted && source != OrbAudioSource::Tts;
        let clean_rms: f32 = if suppress_input || !rms.is_finite() {
            0.0
        } else {
            AgentSafeSync::clamp_f32(rms, 0.0, 1.0)
        };
        let shaped_rms: f32 = if clean_rms > 0.0 {
            clean_rms.powf(0.75)
        } else {
            0.0
        };
        let frames: f32 = safe_dt * VCALL_ORB_FRAME_HZ;
        let band_atk: f32 = orb_exp_smoothing_alpha(VCALL_ORB_BAND_ATTACK_COEFF, frames);
        let band_rel: f32 = orb_exp_smoothing_alpha(VCALL_ORB_BAND_RELEASE_COEFF, frames);
        let mut next_bands: [f32; VCALL_ORB_BAND_COUNT] = self.get_band_envelopes();
        let mut band_sum: f32 = 0.0;
        for (idx, raw_band) in bands.iter().copied().enumerate() {
            let clean_b: f32 = if suppress_input || !raw_band.is_finite() {
                0.0
            } else {
                AgentSafeSync::clamp_f32(raw_band, 0.0, 1.0)
            };
            let shaped_b: f32 = if clean_b > 0.0 {
                clean_b.powf(0.75)
            } else {
                0.0
            };
            band_sum += shaped_b;
            let cur_b: f32 = if next_bands[idx].is_finite() {
                AgentSafeSync::clamp_f32(next_bands[idx], 0.0, 1.0)
            } else {
                0.0
            };
            let alpha_b: f32 = if shaped_b > cur_b { band_atk } else { band_rel };
            next_bands[idx] =
                AgentSafeSync::clamp_f32(cur_b + (shaped_b - cur_b) * alpha_b, 0.0, 1.0);
        }
        let _: &mut Self = self.set_band_envelopes(next_bands);
        let avg_band: f32 = band_sum / (VCALL_ORB_BAND_COUNT as f32);
        let target_energy: f32 =
            AgentSafeSync::clamp_f32(shaped_rms.max(avg_band * 0.92), 0.0, 1.0);
        let cur_energy: f32 = if self.get_smoothed_energy().is_finite() {
            AgentSafeSync::clamp_f32(self.get_smoothed_energy(), 0.0, 1.0)
        } else {
            0.0
        };
        let energy_alpha: f32 = if target_energy > cur_energy {
            orb_exp_smoothing_alpha(VCALL_ORB_ATTACK_COEFF, frames)
        } else {
            orb_exp_smoothing_alpha(VCALL_ORB_RELEASE_COEFF, frames)
        };
        let next_energy: f32 = AgentSafeSync::clamp_f32(
            cur_energy + (target_energy - cur_energy) * energy_alpha,
            0.0,
            1.0,
        );
        let _: &mut Self = self.set_smoothed_energy(next_energy);
        let mode_alpha: f32 = orb_exp_smoothing_alpha(VCALL_ORB_MODE_DAMP_COEFF, frames);
        let speak_target: f32 =
            if next_state == VoiceCallState::Speaking || source == OrbAudioSource::Tts {
                1.0
            } else {
                0.0
            };
        let think_target: f32 = if matches!(
            next_state,
            VoiceCallState::Thinking | VoiceCallState::Transcribing
        ) {
            1.0
        } else {
            0.0
        };
        let mute_target: f32 = if next_state == VoiceCallState::Muted {
            1.0
        } else {
            0.0
        };
        let next_speak: f32 = AgentSafeSync::clamp_f32(
            self.get_speaking_radiance()
                + (speak_target - self.get_speaking_radiance()) * mode_alpha,
            0.0,
            1.0,
        );
        let next_think: f32 = AgentSafeSync::clamp_f32(
            self.get_thinking_orbit() + (think_target - self.get_thinking_orbit()) * mode_alpha,
            0.0,
            1.0,
        );
        let next_mute: f32 = AgentSafeSync::clamp_f32(
            self.get_muted_calm() + (mute_target - self.get_muted_calm()) * mode_alpha,
            0.0,
            1.0,
        );
        let _: &mut Self = self.set_speaking_radiance(next_speak);
        let _: &mut Self = self.set_thinking_orbit(next_think);
        let _: &mut Self = self.set_muted_calm(next_mute);
        if reduced_motion {
            return;
        }
        let phase_speed: f32 = match next_state {
            VoiceCallState::Speaking => 2.55 + next_energy * 3.35,
            VoiceCallState::Thinking | VoiceCallState::Transcribing => 2.15 + next_energy * 1.15,
            VoiceCallState::Listening => 1.45 + next_energy * 2.85,
            VoiceCallState::Connecting | VoiceCallState::Inactive => 1.05 + next_energy * 1.10,
            VoiceCallState::Error => 1.35,
            VoiceCallState::Muted => 0.42,
        };
        let orbit_speed: f32 = 1.15 + next_think * 2.15 + next_speak * 1.10 + next_energy * 1.40;
        let next_phase: f32 = (self.get_phase_rad() + phase_speed * safe_dt).rem_euclid(VCALL_TAU);
        let next_orbit: f32 = (self.get_orbit_rad() + orbit_speed * safe_dt).rem_euclid(VCALL_TAU);
        let _: &mut Self = self.set_phase_rad(if next_phase.is_finite() {
            next_phase
        } else {
            0.0
        });
        let _: &mut Self = self.set_orbit_rad(if next_orbit.is_finite() {
            next_orbit
        } else {
            0.0
        });
    }

    /// Computes the finite dynamic core sphere radius with 25-38% audio-reactive breathing expansion.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Current orb physics state.
    /// - `f32` - Available half-extent stage radius in logical pixels.
    /// - `bool` - Whether reduced-motion accessibility mode is enabled.
    ///
    /// # Returns
    ///
    /// - `f32` - Clamped core sphere radius in logical pixels.
    #[must_use]
    pub fn resolved_core_radius(&self, max_r: f32, reduced_motion: bool) -> f32 {
        let safe_max: f32 = if max_r.is_finite() && max_r > 1.0 {
            max_r
        } else {
            24.0
        };
        let energy: f32 = if self.get_smoothed_energy().is_finite() {
            AgentSafeSync::clamp_f32(self.get_smoothed_energy(), 0.0, 1.0)
        } else {
            0.0
        };
        let speak: f32 = AgentSafeSync::clamp_f32(self.get_speaking_radiance(), 0.0, 1.0);
        let calm: f32 = AgentSafeSync::clamp_f32(self.get_muted_calm(), 0.0, 1.0);
        let scale_gain: f32 = VCALL_ORB_SCALE_BOOST_MIC
            + (VCALL_ORB_SCALE_BOOST_TTS - VCALL_ORB_SCALE_BOOST_MIC) * speak;
        let breathe: f32 = if reduced_motion {
            0.0
        } else {
            let phase: f32 = self.get_phase_rad();
            (phase * 1.25).sin() * (0.028 * (1.0 - calm * 0.70))
        };
        let energy_factor: f32 = if reduced_motion {
            energy * 0.14
        } else {
            energy * scale_gain * (1.0 - calm * 0.75)
        };
        let ratio: f32 = AgentSafeSync::clamp_f32(
            VCALL_ORB_BASE_RADIUS_RATIO + energy_factor + breathe,
            VCALL_ORB_MIN_CORE_RATIO,
            VCALL_ORB_MAX_CORE_RATIO,
        );
        safe_max * ratio
    }

    /// Computes one smooth, finite radial sample along the 128-point organic audio-reactive wave contour.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Current orb physics state.
    /// - `f32` - Normalized angular fraction in `[0.0, 1.0)`.
    /// - `f32` - Resolved core sphere radius in logical pixels.
    /// - `f32` - Maximum stage radius in logical pixels.
    /// - `usize` - Contour layer index (`0` = outer crown, `1` = inner luminous ribbon).
    /// - `bool` - Whether reduced-motion accessibility mode is enabled.
    ///
    /// # Returns
    ///
    /// - `f32` - Clamped finite contour radius strictly inside `[core_r * 0.90, max_r * 0.97]`.
    #[must_use]
    pub fn sample_perimeter_radius(
        &self,
        unit_angle: f32,
        core_r: f32,
        max_r: f32,
        layer_idx: usize,
        reduced_motion: bool,
    ) -> f32 {
        let safe_max: f32 = if max_r.is_finite() && max_r > 1.0 {
            max_r
        } else {
            24.0
        };
        let safe_core: f32 = if core_r.is_finite() && core_r > 1.0 {
            AgentSafeSync::clamp_f32(core_r, 1.0, safe_max * 0.95)
        } else {
            safe_max * VCALL_ORB_BASE_RADIUS_RATIO
        };
        let frac: f32 = if unit_angle.is_finite() {
            unit_angle.rem_euclid(1.0)
        } else {
            0.0
        };
        let theta: f32 = frac * VCALL_TAU;
        let energy: f32 = AgentSafeSync::clamp_f32(self.get_smoothed_energy(), 0.0, 1.0);
        let speak: f32 = AgentSafeSync::clamp_f32(self.get_speaking_radiance(), 0.0, 1.0);
        let think: f32 = AgentSafeSync::clamp_f32(self.get_thinking_orbit(), 0.0, 1.0);
        let calm: f32 = AgentSafeSync::clamp_f32(self.get_muted_calm(), 0.0, 1.0);
        let live_activity: f32 = 1.0 - calm * 0.88;
        let phase: f32 = self.get_phase_rad();
        let orbit: f32 = self.get_orbit_rad();
        let bands: [f32; VCALL_ORB_BAND_COUNT] = self.get_band_envelopes();
        let shifted_frac: f32 = if layer_idx == 0 {
            (frac + phase * 0.025).rem_euclid(1.0)
        } else {
            (frac - phase * 0.032 + 0.125).rem_euclid(1.0)
        };
        let band_val: f32 = sample_orb_spectrum_smooth(&bands, shifted_frac);
        let base_offset: f32 = if layer_idx == 0 {
            safe_max * (0.045 + energy * 0.075 + speak * 0.025) * live_activity
        } else {
            safe_max * (0.020 + energy * 0.045 + speak * 0.015) * live_activity
        };
        let harmonic: f32 = if reduced_motion {
            0.0
        } else if layer_idx == 0 {
            let h2: f32 = (2.0 * theta + phase).sin() * 0.45;
            let h3: f32 = (3.0 * theta - 1.35 * phase).cos() * 0.35;
            let h5: f32 = (5.0 * theta + 0.85 * phase).sin() * 0.20;
            (h2 + h3 + h5) * safe_max * (0.014 + energy * 0.055 + speak * 0.020) * live_activity
        } else {
            let h2: f32 = (3.0 * theta - 0.90 * phase + 1.1).sin() * 0.50;
            let h4: f32 = (4.0 * theta + 1.25 * phase).cos() * 0.32;
            (h2 + h4) * safe_max * (0.010 + energy * 0.038 + speak * 0.015) * live_activity
        };
        let band_push: f32 = if layer_idx == 0 {
            band_val * safe_max * (0.14 + speak * 0.05) * live_activity
        } else {
            band_val * safe_max * (0.09 + speak * 0.035) * live_activity
        };
        let orbit_crest: f32 = if reduced_motion {
            0.0
        } else {
            let delta: f32 = (theta - orbit).cos();
            let lobe: f32 = ((delta + 1.0) * 0.5).powf(4.0);
            lobe * think * safe_max * (if layer_idx == 0 { 0.075 } else { 0.045 })
        };
        let raw_r: f32 = safe_core + base_offset + harmonic + band_push + orbit_crest;
        AgentSafeSync::clamp_f32(raw_r, safe_core * 0.90, safe_max * 0.97)
    }
}

/// Smooth chromatic interpolation helpers for [`VoiceOrbPalette`].
impl VoiceOrbPalette {
    /// Linearly interpolates every orb palette channel toward `other` by clamped weight `t`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source orb color palette.
    /// - `Self` - Destination orb color palette.
    /// - `f32` - Normalized blend weight in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Blended orb color palette.
    #[must_use]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let w: f32 = if t.is_finite() {
            AgentSafeSync::clamp_f32(t, 0.0, 1.0)
        } else {
            1.0
        };
        Self {
            core_deep: self.get_core_deep().lerp(other.get_core_deep(), w),
            core_mid: self.get_core_mid().lerp(other.get_core_mid(), w),
            core_bright: self.get_core_bright().lerp(other.get_core_bright(), w),
            ribbon_primary: self
                .get_ribbon_primary()
                .lerp(other.get_ribbon_primary(), w),
            ribbon_secondary: self
                .get_ribbon_secondary()
                .lerp(other.get_ribbon_secondary(), w),
            halo_glow: self.get_halo_glow().lerp(other.get_halo_glow(), w),
            specular_core: self.get_specular_core().lerp(other.get_specular_core(), w),
            is_dark: other.get_is_dark(),
        }
    }
}

/// Fluent prop setters and declarative rendering for [`VoiceCallOverlay`].
impl VoiceCallOverlay {
    /// Binds the reactive voice call snapshot signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `Signal<VoiceCallSnapshot>` - Reactive snapshot signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn snapshot_sig(mut self, value: Signal<VoiceCallSnapshot>) -> Self {
        self.set_snapshot_sig(Some(value));
        self
    }

    /// Binds the reactive speaker output signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `Signal<bool>` - Reactive speaker enabled signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn speaker_sig(mut self, value: Signal<bool>) -> Self {
        self.set_speaker_sig(Some(value));
        self
    }

    /// Binds the reactive hardware [`AudioOutputRoute`] signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `Signal<AudioOutputRoute>` - Reactive hardware audio output route signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn audio_route_sig(mut self, value: Signal<AudioOutputRoute>) -> Self {
        self.set_audio_route_sig(Some(value));
        self
    }

    /// Binds the reactive call duration signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `Signal<u64>` - Reactive elapsed seconds signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn elapsed_sig(mut self, value: Signal<u64>) -> Self {
        self.set_elapsed_sig(Some(value));
        self
    }

    /// Binds the minimize button click handler fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `ActionFn` - Click callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn on_minimize<ActionFn>(mut self, callback: ActionFn) -> Self
    where
        ActionFn: Fn(&Event) + 'static,
    {
        self.set_on_minimize(Some(Rc::new(callback)));
        self
    }

    /// Binds the speaker toggle button click handler fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `ActionFn` - Click callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn on_toggle_speaker<ActionFn>(mut self, callback: ActionFn) -> Self
    where
        ActionFn: Fn(&Event) + 'static,
    {
        self.set_on_toggle_speaker(Some(Rc::new(callback)));
        self
    }

    /// Binds the end-call button click handler fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `ActionFn` - Click callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn on_end_call<ActionFn>(mut self, callback: ActionFn) -> Self
    where
        ActionFn: Fn(&Event) + 'static,
    {
        self.set_on_end_call(Some(Rc::new(callback)));
        self
    }

    /// Binds the mute toggle button click handler fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `ActionFn` - Click callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn on_toggle_mute<ActionFn>(mut self, callback: ActionFn) -> Self
    where
        ActionFn: Fn(&Event) + 'static,
    {
        self.set_on_toggle_mute(Some(Rc::new(callback)));
        self
    }

    /// Binds the download-models action click handler fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `ActionFn` - Click callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn on_download_models<ActionFn>(mut self, callback: ActionFn) -> Self
    where
        ActionFn: Fn(&Event) + 'static,
    {
        self.set_on_download_models(Some(Rc::new(callback)));
        self
    }

    /// Binds the optional shared [`AgentClientState`] supplying 60Hz dual-source orb audio telemetry.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `AgentClientState` - Shared reactive client state.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn state(mut self, value: AgentClientState) -> Self {
        let _: &mut Self = self.set_state(Some(value));
        self
    }

    /// Renders the full-screen voice call overlay into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted voice call overlay root handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let (Some(snapshot_sig), Some(speaker_sig), Some(elapsed_sig)) = (
            self.try_get_snapshot_sig(),
            self.try_get_speaker_sig(),
            self.try_get_elapsed_sig(),
        ) else {
            return view! { fragment {} };
        };
        let noop: VoiceCallActionHandler = Rc::new(|_: &Event| {});
        let on_min: VoiceCallActionHandler = self
            .try_get_on_minimize()
            .clone()
            .unwrap_or_else(|| Rc::clone(&noop));
        let on_spk: VoiceCallActionHandler = self
            .try_get_on_toggle_speaker()
            .clone()
            .unwrap_or_else(|| Rc::clone(&noop));
        let on_end: VoiceCallActionHandler = self
            .try_get_on_end_call()
            .clone()
            .unwrap_or_else(|| Rc::clone(&noop));
        let on_mute: VoiceCallActionHandler = self
            .try_get_on_toggle_mute()
            .clone()
            .unwrap_or_else(|| Rc::clone(&noop));
        let on_dl: VoiceCallActionHandler =
            self.try_get_on_download_models().clone().unwrap_or(noop);
        render_voice_call_overlay(
            *snapshot_sig,
            (*speaker_sig, *self.try_get_audio_route_sig()),
            *elapsed_sig,
            self.get_caller_title().clone(),
            (on_min, on_spk, on_end, on_mute, on_dl),
            (self.get_tokens(), self.get_reduced_motion()),
            self.try_get_state().clone(),
        )
    }
}

/// Fluent prop setters and declarative rendering for [`VoiceCallMiniPill`].
impl VoiceCallMiniPill {
    /// Binds the shared [`AgentClientState`] prop fluently for declarative `view!` mounting.
    ///
    /// # Arguments
    ///
    /// - `Self` - Component builder instance.
    /// - `AgentClientState` - Shared reactive client state.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component instance.
    #[must_use]
    pub fn state(mut self, value: AgentClientState) -> Self {
        self.set_state(Some(value));
        self
    }

    /// Renders the floating minimized voice call pill into the ambient `euv` scene context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component instance reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted voice call mini-pill portal handle.
    #[must_use]
    pub fn render(&self) -> NodeId {
        let Some(state) = self.try_get_state() else {
            return view! { fragment {} };
        };
        render_voice_call_mini_pill(state, self.get_tokens())
    }
}
