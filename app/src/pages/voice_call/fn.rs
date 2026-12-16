use super::*;

/// Starts one tracked voice-model download operation and returns its generation.
///
/// # Returns
///
/// - `u64` - Unique generation used to ignore stale worker completions.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn voice_model_download_begin() -> u64 {
    let state: &AtomicU64 = VOICE_MODEL_DOWNLOAD_STATE.get_or_init(|| AtomicU64::new(0));
    loop {
        let updated: Result<u64, u64> =
            state.try_update(Ordering::AcqRel, Ordering::Acquire, |packed: u64| {
                let active: u64 = packed & VOICE_MODEL_DOWNLOAD_COUNT_MASK;
                if active == 0 {
                    let generation: u64 = packed >> VOICE_MODEL_DOWNLOAD_COUNT_BITS;
                    Some((generation.saturating_add(1) << VOICE_MODEL_DOWNLOAD_COUNT_BITS) | 1)
                } else {
                    packed.checked_add(1)
                }
            });
        match updated {
            Ok(previous) => {
                let active: u64 = previous & VOICE_MODEL_DOWNLOAD_COUNT_MASK;
                let generation: u64 = previous >> VOICE_MODEL_DOWNLOAD_COUNT_BITS;
                return if active == 0 {
                    generation.saturating_add(1)
                } else {
                    generation
                };
            }
            Err(_) => continue,
        }
    }
}

/// Marks one worker in the matching voice-model download generation complete.
///
/// # Arguments
///
/// - `u64` - Generation returned when the operation started.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn voice_model_download_finish(generation: u64) {
    let state: &AtomicU64 = VOICE_MODEL_DOWNLOAD_STATE.get_or_init(|| AtomicU64::new(0));
    let _: Result<u64, u64> =
        state.try_update(Ordering::AcqRel, Ordering::Acquire, |packed: u64| {
            let current: u64 = packed >> VOICE_MODEL_DOWNLOAD_COUNT_BITS;
            let active: u64 = packed & VOICE_MODEL_DOWNLOAD_COUNT_MASK;
            if current == generation && active > 0 {
                Some(packed - 1)
            } else {
                None
            }
        });
}

/// Reports the actual tracked voice-model download operation status.
///
/// # Returns
///
/// - `(u64, bool)` - Current generation and whether any worker remains active.
#[must_use]
pub(crate) fn voice_model_download_status() -> (u64, bool) {
    let packed: u64 = VOICE_MODEL_DOWNLOAD_STATE
        .get_or_init(|| AtomicU64::new(0))
        .load(Ordering::Acquire);
    let generation: u64 = packed >> VOICE_MODEL_DOWNLOAD_COUNT_BITS;
    let active: bool = packed & VOICE_MODEL_DOWNLOAD_COUNT_MASK > 0;
    (generation, active)
}

/// Resolves the vector icon key and localized single-line label for an active [`AudioOutputRoute`].
///
/// # Arguments
///
/// - `AudioOutputRoute` - Active hardware audio output route.
/// - `AppLocale` - Active UI locale.
///
/// # Returns
///
/// - `(&'static str, &'static str)` - Tuple of `(icon_key, localized_label)`.
#[must_use]
pub fn resolve_audio_route_icon_and_label(
    route: AudioOutputRoute,
    loc: AppLocale,
) -> (&'static str, &'static str) {
    match route {
        AudioOutputRoute::Speaker => (ICON_KEY_VOLUME, t(loc, I18N_KEY_VOICE_BTN_SPEAKER)),
        AudioOutputRoute::Earpiece => (ICON_KEY_EARPIECE, t(loc, I18N_KEY_VOICE_BTN_EARPIECE)),
        AudioOutputRoute::Headphones => {
            (ICON_KEY_HEADPHONES, t(loc, I18N_KEY_VOICE_BTN_HEADPHONES))
        }
        AudioOutputRoute::Bluetooth => (ICON_KEY_BLUETOOTH, t(loc, I18N_KEY_VOICE_BTN_BLUETOOTH)),
    }
}

/// Clamps the top-left logical position of the draggable minimized voice call pill inside the viewport safe area without ever panicking.
///
/// # Arguments
///
/// - `(f32, f32)` - Desired `(left_px, top_px)` position.
/// - `Size` - Active logical viewport size.
/// - `SafeAreaInsets` - Active hardware safe-area insets.
/// - `Size` - Measured or fallback mini-pill logical dimensions.
///
/// # Returns
///
/// - `(f32, f32)` - Clamped `(left_px, top_px)` strictly inside safe-area bounds.
#[must_use]
pub fn clamp_mini_pill_position(
    pos: (f32, f32),
    vp: Size,
    safe: SafeAreaInsets,
    pill_size: Size,
) -> (f32, f32) {
    let vp_w: f32 = if vp.get_width().is_finite() {
        vp.get_width().max(0.0)
    } else {
        0.0
    };
    let vp_h: f32 = if vp.get_height().is_finite() {
        vp.get_height().max(0.0)
    } else {
        0.0
    };
    let pw: f32 = if pill_size.get_width().is_finite() && pill_size.get_width() > 1.0 {
        pill_size.get_width()
    } else {
        VCALL_MINI_FALLBACK_W_PX
    };
    let ph: f32 = if pill_size.get_height().is_finite() && pill_size.get_height() > 1.0 {
        pill_size.get_height()
    } else {
        VCALL_MINI_FALLBACK_H_PX
    };
    let min_x: f32 = safe.get_left().max(0.0) + VCALL_MINI_EDGE_MARGIN_PX;
    let max_x: f32 = (vp_w - safe.get_right().max(0.0) - pw - VCALL_MINI_EDGE_MARGIN_PX).max(min_x);
    let min_y: f32 = safe.get_top().max(0.0) + VCALL_MINI_EDGE_MARGIN_PX;
    let max_y: f32 =
        (vp_h - safe.get_bottom().max(0.0) - ph - VCALL_MINI_EDGE_MARGIN_PX).max(min_y);
    (
        safe_clamp_f32(pos.0, min_x, max_x),
        safe_clamp_f32(pos.1, min_y, max_y),
    )
}

/// Formats whole call elapsed seconds into zero-padded `MM:SS` text.
///
/// # Arguments
///
/// - `u64` - Elapsed call duration in whole seconds.
///
/// # Returns
///
/// - `String` - Formatted timer string (`"00:00"`).
#[must_use]
pub fn format_voice_call_elapsed(elapsed_secs: u64) -> String {
    let mins: u64 = elapsed_secs / 60;
    let secs: u64 = elapsed_secs % 60;
    format!("{mins:02}:{secs:02}")
}

/// Converts a 60Hz exponential smoothing coefficient into a framerate-independent per-step alpha for `frames = dt * 60.0`.
///
/// # Arguments
///
/// - `f32` - Smoothing coefficient calibrated at 60fps in `(0.0, 1.0)`.
/// - `f32` - Elapsed fractional 60Hz frames (`dt_secs * 60.0`).
///
/// # Returns
///
/// - `f32` - Clamped framerate-independent interpolation alpha in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn orb_exp_smoothing_alpha(coeff_60hz: f32, frames: f32) -> f32 {
    if !coeff_60hz.is_finite() || !frames.is_finite() || frames <= 0.0 {
        return 0.0;
    }
    let clamped_k: f32 = safe_clamp_f32(coeff_60hz, 0.0, 0.999);
    let decay: f32 = (1.0 - clamped_k).powf(frames);
    if decay.is_finite() {
        safe_clamp_f32(1.0 - decay, 0.0, 1.0)
    } else {
        1.0
    }
}

/// Samples a cyclic spectrum slice using smooth raised-cosine interpolation so adjacent frequency bands never form angular corners.
///
/// # Arguments
///
/// - `&[f32]` - Normalized spectrum band levels (`0.0..=1.0`).
/// - `f32` - Normalized cyclic angular position in `[0.0, 1.0)`.
///
/// # Returns
///
/// - `f32` - Smoothly interpolated band energy in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn sample_orb_spectrum_smooth(bars: &[f32], unit_angle: f32) -> f32 {
    if bars.is_empty() {
        return 0.0;
    }
    let count: usize = bars.len();
    let wrapped: f32 = if unit_angle.is_finite() {
        unit_angle.rem_euclid(1.0)
    } else {
        0.0
    };
    let scaled: f32 = wrapped * (count as f32);
    let idx0: usize = (scaled.floor() as usize) % count;
    let idx1: usize = (idx0 + 1) % count;
    let frac: f32 = safe_clamp_f32(scaled - scaled.floor(), 0.0, 1.0);
    let smooth_t: f32 = 0.5 - 0.5 * (frac * PI).cos();
    let raw0: f32 = bars[idx0];
    let raw1: f32 = bars[idx1];
    let v0: f32 = if raw0.is_finite() {
        safe_clamp_f32(raw0, 0.0, 1.0)
    } else {
        0.0
    };
    let v1: f32 = if raw1.is_finite() {
        safe_clamp_f32(raw1, 0.0, 1.0)
    } else {
        0.0
    };
    safe_clamp_f32(v0 + (v1 - v0) * smooth_t, 0.0, 1.0)
}

/// Downsamples an arbitrary-length waveform bar slice into 8 sanitized logarithmic-style orb spectrum bands.
///
/// # Arguments
///
/// - `&[f32]` - Raw waveform bar slice (for example 24 bars from [`VoiceCallSnapshot`]).
///
/// # Returns
///
/// - `[f32; VCALL_ORB_BAND_COUNT]` - Normalized finite 8-band spectrum array (`0.0..=1.0` each).
#[must_use]
pub fn downsample_waveform_to_orb_bands(bars: &[f32]) -> [f32; VCALL_ORB_BAND_COUNT] {
    let mut out: [f32; VCALL_ORB_BAND_COUNT] = [0.0; VCALL_ORB_BAND_COUNT];
    if bars.is_empty() {
        return out;
    }
    let len: usize = bars.len();
    for (band_idx, slot) in out.iter_mut().enumerate() {
        let start: usize = (band_idx * len) / VCALL_ORB_BAND_COUNT;
        let end: usize = (((band_idx + 1) * len) / VCALL_ORB_BAND_COUNT)
            .max(start + 1)
            .min(len);
        let mut peak: f32 = 0.0;
        let mut sum: f32 = 0.0;
        let mut count: usize = 0;
        for &sample in &bars[start..end] {
            let clean: f32 = if sample.is_finite() {
                safe_clamp_f32(sample, 0.0, 1.0)
            } else {
                0.0
            };
            peak = peak.max(clean);
            sum += clean;
            count += 1;
        }
        let avg: f32 = if count > 0 { sum / (count as f32) } else { 0.0 };
        *slot = safe_clamp_f32(peak * 0.65 + avg * 0.35, 0.0, 1.0);
    }
    out
}

/// Resolves the distinct ChatGPT-inspired high-contrast orb palette for a single [`VoiceCallState`] in light or dark theme.
///
/// # Arguments
///
/// - `VoiceCallState` - Target voice call lifecycle state.
/// - `ThemePalette` - Active live theme palette.
///
/// # Returns
///
/// - `VoiceOrbPalette` - Curated luminous orb palette with crisp contrast on the active surface.
#[must_use]
pub fn resolve_orb_state_palette(state: VoiceCallState, pal: ThemePalette) -> VoiceOrbPalette {
    let is_dark: bool = pal.get_background().relative_luminance() < 0.25;
    let destructive: Color = pal.get_destructive();
    let warning: Color = pal.get_warning();
    match state {
        VoiceCallState::Listening => {
            let deep: Color = if is_dark {
                VCALL_ORB_LISTEN_DEEP_DARK
            } else {
                VCALL_ORB_LISTEN_DEEP_LIGHT
            };
            VoiceOrbPalette {
                core_deep: deep,
                core_mid: VCALL_ORB_LISTEN_MID,
                core_bright: VCALL_ORB_LISTEN_BRIGHT,
                ribbon_primary: VCALL_ORB_LISTEN_RIBBON_A,
                ribbon_secondary: VCALL_ORB_LISTEN_RIBBON_B,
                halo_glow: VCALL_ORB_LISTEN_MID,
                specular_core: VCALL_ORB_LISTEN_SPEC,
                is_dark,
            }
        }
        VoiceCallState::Speaking => VoiceOrbPalette {
            core_deep: VCALL_ORB_SPEAK_DEEP,
            core_mid: VCALL_ORB_SPEAK_MID,
            core_bright: VCALL_ORB_SPEAK_BRIGHT,
            ribbon_primary: VCALL_ORB_SPEAK_RIBBON_A,
            ribbon_secondary: VCALL_ORB_SPEAK_RIBBON_B,
            halo_glow: VCALL_ORB_LISTEN_RIBBON_A,
            specular_core: VCALL_PURE_WHITE,
            is_dark,
        },
        VoiceCallState::Thinking | VoiceCallState::Transcribing => VoiceOrbPalette {
            core_deep: VCALL_ORB_THINK_DEEP,
            core_mid: VCALL_ORB_THINK_MID,
            core_bright: VCALL_ORB_THINK_BRIGHT,
            ribbon_primary: VCALL_ORB_THINK_RIBBON_A,
            ribbon_secondary: VCALL_ORB_THINK_RIBBON_B,
            halo_glow: VCALL_ORB_THINK_MID,
            specular_core: VCALL_ORB_THINK_SPEC,
            is_dark,
        },
        VoiceCallState::Connecting | VoiceCallState::Inactive => VoiceOrbPalette {
            core_deep: VCALL_ORB_IDLE_DEEP,
            core_mid: VCALL_ORB_IDLE_MID,
            core_bright: VCALL_ORB_IDLE_BRIGHT,
            ribbon_primary: VCALL_ORB_LISTEN_BRIGHT,
            ribbon_secondary: VCALL_ORB_IDLE_RIBBON_B,
            halo_glow: VCALL_ORB_IDLE_MID,
            specular_core: VCALL_ORB_LISTEN_SPEC,
            is_dark,
        },
        VoiceCallState::Muted => VoiceOrbPalette {
            core_deep: VCALL_ORB_MUTE_DEEP,
            core_mid: VCALL_ORB_MUTE_MID,
            core_bright: VCALL_ORB_MUTE_BRIGHT,
            ribbon_primary: VCALL_ORB_MUTE_BRIGHT,
            ribbon_secondary: VCALL_ORB_MUTE_RIBBON_B,
            halo_glow: VCALL_ORB_MUTE_MID,
            specular_core: VCALL_ORB_MUTE_SPEC,
            is_dark,
        },
        VoiceCallState::Error => {
            let deep: Color =
                destructive.lerp(pal.get_media_surface(), if is_dark { 0.34 } else { 0.16 });
            let bright: Color = destructive.lerp(warning, 0.32);
            let spec: Color = bright.lerp(VCALL_PURE_WHITE, 0.58);
            VoiceOrbPalette {
                core_deep: deep,
                core_mid: destructive,
                core_bright: bright,
                ribbon_primary: bright,
                ribbon_secondary: warning,
                halo_glow: destructive,
                specular_core: spec,
                is_dark,
            }
        }
    }
}

/// Resolves the smoothly morphed orb palette between `previous_state` and `target_state` using cubic smoothstep blending.
///
/// # Arguments
///
/// - `&VoiceOrbPhysicsState` - Current orb physics state holding state transition progress.
/// - `ThemePalette` - Active live theme palette.
///
/// # Returns
///
/// - `VoiceOrbPalette` - Smoothly interpolated orb palette for the current animation frame.
#[must_use]
pub fn resolve_blended_orb_palette(
    physics: &VoiceOrbPhysicsState,
    pal: ThemePalette,
) -> VoiceOrbPalette {
    let from_pal: VoiceOrbPalette = resolve_orb_state_palette(physics.get_previous_state(), pal);
    let to_pal: VoiceOrbPalette = resolve_orb_state_palette(physics.get_target_state(), pal);
    let raw_t: f32 = safe_clamp_f32(physics.get_state_blend(), 0.0, 1.0);
    let smooth_t: f32 = raw_t * raw_t * (3.0 - 2.0 * raw_t);
    from_pal.lerp(to_pal, smooth_t)
}

/// Resolves the concise localized status badge label and crisp live indicator dot color for a [`VoiceCallState`].
///
/// # Arguments
///
/// - `VoiceCallState` - Current voice call lifecycle state.
/// - `AppLocale` - Active UI locale.
/// - `ThemePalette` - Active live theme palette.
///
/// # Returns
///
/// - `(&'static str, Color)` - Tuple of `(status_text, indicator_dot_color)`.
#[must_use]
fn resolve_voice_call_status_badge(
    state: VoiceCallState,
    loc: AppLocale,
    pal: ThemePalette,
) -> (&'static str, Color) {
    let is_zh: bool = matches!(loc, AppLocale::ZhCn);
    let orb_pal: VoiceOrbPalette = resolve_orb_state_palette(state, pal);
    let text: &'static str = match state {
        VoiceCallState::Listening => {
            if is_zh {
                VCALL_STATUS_ZH_LISTENING
            } else {
                VCALL_STATUS_LISTENING
            }
        }
        VoiceCallState::Speaking => {
            if is_zh {
                VCALL_STATUS_ZH_SPEAKING
            } else {
                VCALL_STATUS_SPEAKING
            }
        }
        VoiceCallState::Thinking => {
            if is_zh {
                VCALL_STATUS_ZH_THINKING
            } else {
                VCALL_STATUS_THINKING
            }
        }
        VoiceCallState::Transcribing => {
            if is_zh {
                VCALL_STATUS_ZH_TRANSCRIBING
            } else {
                VCALL_STATUS_TRANSCRIBING
            }
        }
        VoiceCallState::Connecting => {
            if is_zh {
                VCALL_STATUS_ZH_CONNECTING
            } else {
                VCALL_STATUS_CONNECTING
            }
        }
        VoiceCallState::Muted => {
            if is_zh {
                VCALL_STATUS_ZH_MUTED
            } else {
                VCALL_STATUS_MUTED
            }
        }
        VoiceCallState::Error => {
            if is_zh {
                VCALL_STATUS_ZH_ERROR
            } else {
                VCALL_STATUS_ERROR
            }
        }
        VoiceCallState::Inactive => {
            if is_zh {
                VCALL_STATUS_ZH_READY
            } else {
                VCALL_STATUS_READY
            }
        }
    };
    (text, orb_pal.get_core_mid())
}

/// Emits one smooth analytical Gaussian SDF volumetric cloud or luminous petal via [`DrawCommand::BoxShadow`].
///
/// # Arguments
///
/// - `&mut DisplayList` - Target GPU/software display list.
/// - `Point` - Cloud center point in logical pixels.
/// - `(f32, f32)` - Cloud pill `(width_px, height_px)` in logical pixels.
/// - `f32` - Analytical Gaussian blur radius in logical pixels.
/// - `Color` - Premultiplied cloud tint and opacity.
fn draw_orb_gaussian_cloud(
    dl: &mut DisplayList,
    center: Point,
    size: (f32, f32),
    blur: f32,
    color: Color,
) {
    let (w, h): (f32, f32) = size;
    if !center.get_x().is_finite()
        || !center.get_y().is_finite()
        || !w.is_finite()
        || !h.is_finite()
        || w <= 0.5
        || h <= 0.5
        || color.get_alpha() == 0
    {
        return;
    }
    let safe_blur: f32 = if blur.is_finite() {
        safe_clamp_f32(blur, 1.0, 48.0)
    } else {
        8.0
    };
    let rect: Rect = Rect::new(center.get_x() - w * 0.5, center.get_y() - h * 0.5, w, h);
    let corner_r: f32 = w.min(h) * 0.5;
    dl.push(DrawCommand::BoxShadow {
        rect,
        radius: CornerRadius::all(corner_r),
        shadow: Shadow::new(0.0, 0.0, safe_blur, 0.0, color),
    });
}

/// Paints a smooth 128-point closed anti-aliased harmonic wave contour around the orb without center-seam triangle artifacts.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target display list.
/// - `&VoiceOrbPhysicsState` - Current 60fps orb physics state.
/// - `Point` - Orb center in logical pixels.
/// - `(f32, f32)` - Tuple of `(core_radius_px, max_stage_radius_px)`.
/// - `usize` - Contour layer index (`0` = outer crown, `1` = inner ribbon).
/// - `(Color, f32)` - Tuple of `(stroke_color, stroke_width_px)`.
/// - `bool` - Whether reduced-motion accessibility mode is enabled.
fn draw_orb_smooth_wave_contour(
    dl: &mut DisplayList,
    physics: &VoiceOrbPhysicsState,
    center: Point,
    radii: (f32, f32),
    layer_idx: usize,
    paint: (Color, f32),
    reduced_motion: bool,
) {
    let (core_r, max_r): (f32, f32) = radii;
    let (stroke_col, stroke_w): (Color, f32) = paint;
    let cx: f32 = center.get_x();
    let cy: f32 = center.get_y();
    let mut ring: [Point; VCALL_ORB_PERIMETER_POINTS] = [center; VCALL_ORB_PERIMETER_POINTS];
    let inv_seg: f32 = 1.0 / (VCALL_ORB_PERIMETER_POINTS as f32);
    for (idx, slot) in ring.iter_mut().enumerate() {
        let frac: f32 = (idx as f32) * inv_seg;
        let theta: f32 = frac * VCALL_TAU;
        let r: f32 =
            physics.sample_perimeter_radius(frac, core_r, max_r, layer_idx, reduced_motion);
        *slot = Point::new(cx + r * theta.cos(), cy + r * theta.sin());
    }
    let safe_w: f32 = if stroke_w.is_finite() {
        safe_clamp_f32(stroke_w, 0.8, 4.0)
    } else {
        1.5
    };
    for idx in 0..VCALL_ORB_PERIMETER_POINTS {
        let next_idx: usize = (idx + 1) % VCALL_ORB_PERIMETER_POINTS;
        dl.push(DrawCommand::Line {
            from: ring[idx],
            to: ring[next_idx],
            color: stroke_col,
            width: safe_w,
        });
    }
}

/// Paints a smoothly tapered curved specular highlight or orbital comet arc along a circle perimeter.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target display list.
/// - `Point` - Circle center in logical pixels.
/// - `f32` - Arc radius in logical pixels.
/// - `(f32, f32)` - Angular span `(start_rad, end_rad)`.
/// - `Color` - Base tint whose alpha is tapered along a sine bell curve.
/// - `f32` - Peak stroke width in logical pixels.
fn draw_orb_tapered_arc(
    dl: &mut DisplayList,
    center: Point,
    radius: f32,
    span: (f32, f32),
    color: Color,
    width: f32,
) {
    let (arc_start, arc_end): (f32, f32) = span;
    if !radius.is_finite() || radius <= 1.0 || color.get_alpha() == 0 {
        return;
    }
    let cx: f32 = center.get_x();
    let cy: f32 = center.get_y();
    let peak_alpha: f32 = f32::from(color.get_alpha());
    let denom: f32 = VCALL_ORB_SPEC_ARC_STEPS as f32;
    let safe_w: f32 = safe_clamp_f32(width, 0.8, 3.6);
    for step in 0..VCALL_ORB_SPEC_ARC_STEPS {
        let t0: f32 = (step as f32) / denom;
        let t1: f32 = ((step + 1) as f32) / denom;
        let mid: f32 = (t0 + t1) * 0.5;
        let taper: f32 = (mid * PI).sin();
        let seg_alpha: u8 = safe_clamp_f32(peak_alpha * taper, 1.0, 255.0) as u8;
        let a0: f32 = arc_start + (arc_end - arc_start) * t0;
        let a1: f32 = arc_start + (arc_end - arc_start) * t1;
        dl.push(DrawCommand::Line {
            from: Point::new(cx + radius * a0.cos(), cy + radius * a0.sin()),
            to: Point::new(cx + radius * a1.cos(), cy + radius * a1.sin()),
            color: color.with_alpha(seg_alpha),
            width: safe_w * (0.65 + 0.35 * taper),
        });
    }
}

/// Paints the ChatGPT-inspired crisp, luminous, 60fps audio-reactive Voice Call orb with analytical Gaussian SDF clouds, 128-point smooth fluid wave contours, directional 8-band energy petals, and razor-sharp DPR-aware glass rim.
///
/// # Arguments
///
/// - `&VoiceOrbPhysicsState` - Continuous 60fps spring-damped orb physics state.
/// - `Rect` - Canvas bounds in logical pixels.
/// - `&mut DisplayList` - Target GPU/software display list.
/// - `ThemeTokens` - Base theme tokens remapped live on every paint.
/// - `bool` - Whether reduced-motion accessibility mode is enabled.
pub fn draw_voice_call_orb(
    physics: &VoiceOrbPhysicsState,
    bounds: Rect,
    dl: &mut DisplayList,
    base_tok: ThemeTokens,
    reduced_motion: bool,
) {
    let live_tok: ThemeTokens = live_tokens_untracked(base_tok);
    let pal: ThemePalette = live_tok.get_palette();
    let orb_pal: VoiceOrbPalette = resolve_blended_orb_palette(physics, pal);
    let is_dark: bool = orb_pal.get_is_dark();
    let energy: f32 = safe_clamp_f32(physics.get_smoothed_energy(), 0.0, 1.0);
    let speak: f32 = safe_clamp_f32(physics.get_speaking_radiance(), 0.0, 1.0);
    let think: f32 = safe_clamp_f32(physics.get_thinking_orbit(), 0.0, 1.0);
    let calm: f32 = safe_clamp_f32(physics.get_muted_calm(), 0.0, 1.0);
    let live_activity: f32 = 1.0 - calm * 0.85;
    let phase: f32 = physics.get_phase_rad();
    let orbit: f32 = physics.get_orbit_rad();
    let bands: [f32; VCALL_ORB_BAND_COUNT] = physics.get_band_envelopes();

    let safe_w: f32 = if bounds.get_width().is_finite() {
        bounds.get_width().max(0.0)
    } else {
        0.0
    };
    let safe_h: f32 = if bounds.get_height().is_finite() {
        bounds.get_height().max(0.0)
    } else {
        0.0
    };
    let safe_x: f32 = if bounds.get_x().is_finite() {
        bounds.get_x()
    } else {
        0.0
    };
    let safe_y: f32 = if bounds.get_y().is_finite() {
        bounds.get_y()
    } else {
        0.0
    };
    dl.push(DrawCommand::PushClip(Rect::new(
        safe_x, safe_y, safe_w, safe_h,
    )));
    let cx: f32 = safe_x + safe_w * 0.5;
    let cy: f32 = safe_y + safe_h * 0.5;
    let center: Point = Point::new(cx, cy);
    let max_r: f32 = (safe_w.min(safe_h) * 0.5 - 3.0).max(24.0);
    let core_r: f32 = physics.resolved_core_radius(max_r, reduced_motion);
    let core_rect: Rect = Rect::new(cx - core_r, cy - core_r, core_r * 2.0, core_r * 2.0);
    let core_rad: CornerRadius = CornerRadius::all(core_r);

    let outer_glow_alpha: u8 = safe_clamp_f32(
        (if is_dark { 66.0 } else { 42.0 }) + (energy * 74.0 + speak * 24.0) * live_activity
            - calm * 24.0,
        14.0,
        168.0,
    ) as u8;
    dl.push(DrawCommand::BoxShadow {
        rect: core_rect,
        radius: core_rad,
        shadow: Shadow::new(
            0.0,
            0.0,
            safe_clamp_f32(core_r * (0.58 + energy * 0.24), 12.0, 46.0),
            core_r * (0.04 + energy * 0.08) * live_activity,
            orb_pal.get_halo_glow().with_alpha(outer_glow_alpha),
        ),
    });

    let tight_aura_alpha: u8 = safe_clamp_f32(
        (if is_dark { 82.0 } else { 54.0 }) + (energy * 86.0 + speak * 32.0) * live_activity
            - calm * 32.0,
        16.0,
        196.0,
    ) as u8;
    dl.push(DrawCommand::BoxShadow {
        rect: core_rect,
        radius: core_rad,
        shadow: Shadow::new(
            0.0,
            0.0,
            safe_clamp_f32(core_r * 0.24, 6.0, 22.0),
            core_r * 0.02,
            orb_pal.get_core_bright().with_alpha(tight_aura_alpha),
        ),
    });

    if live_activity > 0.15 {
        for (band_idx, band_energy) in bands.iter().copied().enumerate() {
            let b: f32 = safe_clamp_f32(band_energy, 0.0, 1.0);
            if b < 0.06 {
                continue;
            }
            let base_angle: f32 =
                ((band_idx as f32) / (VCALL_ORB_BAND_COUNT as f32)) * VCALL_TAU + phase * 0.18;
            let petal_dist: f32 = core_r * (0.86 + b * 0.22);
            let petal_pt: Point = Point::new(
                cx + petal_dist * base_angle.cos(),
                cy + petal_dist * base_angle.sin(),
            );
            let petal_size: f32 = core_r * (0.28 + b * 0.24);
            let petal_col: Color = if band_idx % 2 == 0 {
                orb_pal.get_ribbon_primary()
            } else {
                orb_pal.get_ribbon_secondary()
            };
            let petal_alpha: u8 = safe_clamp_f32(
                (b * (if is_dark { 116.0 } else { 88.0 }) + speak * 28.0) * live_activity,
                12.0,
                172.0,
            ) as u8;
            draw_orb_gaussian_cloud(
                dl,
                petal_pt,
                (petal_size, petal_size),
                safe_clamp_f32(core_r * 0.28, 6.0, 26.0),
                petal_col.with_alpha(petal_alpha),
            );
        }
    }

    let outer_wave_alpha: u8 = safe_clamp_f32(
        (if is_dark { 72.0 } else { 58.0 })
            + (energy * 136.0 + speak * 32.0 + think * 40.0) * live_activity
            - calm * 24.0,
        36.0,
        232.0,
    ) as u8;
    let inner_wave_alpha: u8 = safe_clamp_f32(
        (if is_dark { 96.0 } else { 80.0 })
            + (energy * 124.0 + speak * 36.0 + think * 34.0) * live_activity
            - calm * 26.0,
        46.0,
        244.0,
    ) as u8;
    draw_orb_smooth_wave_contour(
        dl,
        physics,
        center,
        (core_r, max_r),
        0,
        (
            orb_pal.get_ribbon_primary().with_alpha(outer_wave_alpha),
            1.45 + energy * 1.10,
        ),
        reduced_motion,
    );
    draw_orb_smooth_wave_contour(
        dl,
        physics,
        center,
        (core_r, max_r),
        1,
        (
            orb_pal.get_ribbon_secondary().with_alpha(inner_wave_alpha),
            1.25 + energy * 0.90,
        ),
        reduced_motion,
    );

    dl.push(DrawCommand::PushRoundedClip {
        rect: core_rect,
        radius: core_rad,
    });

    let grad_angle: f32 = if reduced_motion {
        136.0
    } else {
        136.0 + (phase * 0.45).sin() * 24.0
    };
    let top_fill: Color = orb_pal
        .get_core_bright()
        .lerp(orb_pal.get_core_mid(), 0.34)
        .with_alpha(if is_dark { 250 } else { 246 });
    let bottom_fill: Color = orb_pal
        .get_core_deep()
        .with_alpha(if is_dark { 252 } else { 248 });
    dl.push(DrawCommand::LinearGradientRect {
        rect: core_rect,
        gradient: LinearGradient::new(grad_angle, top_fill, bottom_fill),
        radius: core_rad,
    });

    let low_band: f32 = (bands[0] + bands[1]) * 0.5;
    let mid_band: f32 = (bands[2] + bands[3] + bands[4]) / 3.0;
    let high_band: f32 = (bands[5] + bands[6] + bands[7]) / 3.0;

    let cloud_a_pt: Point = Point::new(
        cx - core_r * 0.18 + (phase * 0.85).cos() * core_r * 0.28,
        cy - core_r * 0.14 + (phase * 1.05).sin() * core_r * 0.24,
    );
    draw_orb_gaussian_cloud(
        dl,
        cloud_a_pt,
        (
            core_r * (1.16 + low_band * 0.30),
            core_r * (0.76 + mid_band * 0.24),
        ),
        safe_clamp_f32(core_r * 0.42, 10.0, 38.0),
        orb_pal.get_ribbon_primary().with_alpha(safe_clamp_f32(
            165.0 + energy * 68.0 - calm * 60.0,
            72.0,
            238.0,
        ) as u8),
    );

    let cloud_b_pt: Point = Point::new(
        cx + core_r * 0.20 - (phase * 0.72 + 1.4).cos() * core_r * 0.26,
        cy + core_r * 0.24 + (phase * 0.92).sin() * core_r * 0.22,
    );
    draw_orb_gaussian_cloud(
        dl,
        cloud_b_pt,
        (
            core_r * (1.08 + high_band * 0.26),
            core_r * (0.82 + low_band * 0.22),
        ),
        safe_clamp_f32(core_r * 0.44, 10.0, 40.0),
        orb_pal.get_core_deep().with_alpha(safe_clamp_f32(
            148.0 + (1.0 - energy) * 44.0,
            96.0,
            210.0,
        ) as u8),
    );

    let ribbon_pt: Point = Point::new(
        cx + (phase * 0.62).sin() * core_r * 0.16,
        cy - core_r * 0.06 + (phase * 1.18).cos() * core_r * (0.18 + mid_band * 0.10),
    );
    let ribbon_alpha: u8 = safe_clamp_f32(
        118.0 + (energy * 108.0 + speak * 38.0) * live_activity - calm * 52.0,
        48.0,
        244.0,
    ) as u8;
    draw_orb_gaussian_cloud(
        dl,
        ribbon_pt,
        (
            core_r * (1.36 + mid_band * 0.24),
            core_r * (0.42 + energy * 0.26),
        ),
        safe_clamp_f32(core_r * 0.32, 8.0, 30.0),
        orb_pal
            .get_ribbon_secondary()
            .lerp(orb_pal.get_specular_core(), 0.45 + speak * 0.30)
            .with_alpha(ribbon_alpha),
    );

    let vortex_dist: f32 = core_r * (0.34 + think * 0.12 + speak * 0.06);
    let vortex_pt: Point = Point::new(
        cx + vortex_dist * orbit.cos(),
        cy + vortex_dist * orbit.sin(),
    );
    let vortex_alpha: u8 = safe_clamp_f32(
        (78.0 + think * 116.0 + speak * 82.0 + high_band * 64.0) * live_activity,
        24.0,
        235.0,
    ) as u8;
    draw_orb_gaussian_cloud(
        dl,
        vortex_pt,
        (core_r * (0.58 + high_band * 0.22), core_r * 0.50),
        safe_clamp_f32(core_r * 0.30, 8.0, 28.0),
        orb_pal.get_specular_core().with_alpha(vortex_alpha),
    );

    let heart_w: f32 = core_r * (0.42 + energy * 0.34 + speak * 0.12);
    let heart_alpha: u8 = safe_clamp_f32(
        68.0 + (energy * 148.0 + speak * 42.0) * live_activity - calm * 38.0,
        28.0,
        246.0,
    ) as u8;
    draw_orb_gaussian_cloud(
        dl,
        Point::new(cx - core_r * 0.06, cy - core_r * 0.10),
        (heart_w, heart_w * 0.92),
        safe_clamp_f32(core_r * 0.30, 8.0, 28.0),
        orb_pal.get_specular_core().with_alpha(heart_alpha),
    );

    dl.push(DrawCommand::PopClip);

    let rim_col: Color = orb_pal
        .get_core_bright()
        .lerp(orb_pal.get_specular_core(), 0.56 + energy * 0.26);
    let rim_alpha: u8 = safe_clamp_f32(
        (if is_dark { 188.0 } else { 172.0 }) + energy * 56.0,
        130.0,
        248.0,
    ) as u8;
    dl.push(DrawCommand::FillRoundedRect {
        rect: core_rect,
        color: COLOR_TRANSPARENT,
        radius: core_rad,
        border: Border::new(VCALL_ORB_RIM_STROKE_PX, rim_col.with_alpha(rim_alpha)),
    });

    let catchlight_alpha: u8 = if is_dark { 148 } else { 176 };
    draw_orb_tapered_arc(
        dl,
        center,
        core_r * 0.88,
        (-2.54, -1.68),
        orb_pal.get_specular_core().with_alpha(catchlight_alpha),
        1.75,
    );

    if think > 0.08 && !reduced_motion {
        let comet_alpha: u8 = safe_clamp_f32(think * 230.0, 12.0, 240.0) as u8;
        draw_orb_tapered_arc(
            dl,
            center,
            core_r * 1.04,
            (orbit - 0.72, orbit + 0.72),
            orb_pal.get_specular_core().with_alpha(comet_alpha),
            2.4,
        );
    }
    dl.push(DrawCommand::PopClip);
}

/// Selects a calm, bounded single-stream borderless live caption from the active [`VoiceCallSnapshot`].
///
/// # Arguments
///
/// - `&VoiceCallSnapshot` - Current live voice call snapshot.
///
/// # Returns
///
/// - `(String, bool)` - Tuple of `(caption_text, is_muted_placeholder)`.
#[must_use]
fn resolve_live_voice_caption(snap: &VoiceCallSnapshot) -> (String, bool) {
    let call_state: VoiceCallState = snap.get_state();
    let loc: AppLocale = current_ui_locale();
    let (raw_text, is_muted_style): (&str, bool) = if call_state == VoiceCallState::Muted {
        return (t(loc, I18N_KEY_VOICE_MUTED_CAPTION).to_string(), true);
    } else if call_state == VoiceCallState::Speaking && !snap.get_ai_transcript().trim().is_empty()
    {
        (snap.get_ai_transcript().trim(), false)
    } else if call_state == VoiceCallState::Listening
        && !snap.get_interim_transcript().trim().is_empty()
    {
        (snap.get_interim_transcript().trim(), false)
    } else if !snap.get_ai_transcript().trim().is_empty() {
        (snap.get_ai_transcript().trim(), false)
    } else if !snap.get_user_transcript().trim().is_empty() {
        (snap.get_user_transcript().trim(), false)
    } else if !snap.get_status_hint().trim().is_empty() {
        let prominent: bool = call_state == VoiceCallState::Error || !snap.get_models_ready();
        (snap.get_status_hint().trim(), !prominent)
    } else {
        return (t(loc, I18N_KEY_VOICE_EMPTY_CAPTION).to_string(), true);
    };
    let char_count: usize = raw_text.chars().count();
    if char_count <= VCALL_CAPTION_MAX_CHARS {
        (raw_text.to_string(), is_muted_style)
    } else {
        let skip: usize = char_count.saturating_sub(VCALL_CAPTION_MAX_CHARS);
        let tail: String = raw_text.chars().skip(skip).collect();
        (format!("…{}", tail.trim_start()), is_muted_style)
    }
}

/// Resolves idle background, hover background, and invariant border colors for a circular call control button.
///
/// # Arguments
///
/// - `ThemePalette` - Active live theme palette.
/// - `(bool, bool)` - Tuple of `(destructive, active)` visual emphasis flags.
///
/// # Returns
///
/// - `(Color, Color, Color)` - Tuple of `(idle_bg, hover_bg, border_color)`.
#[must_use]
fn resolve_circle_btn_colors(pal: ThemePalette, emphasis: (bool, bool)) -> (Color, Color, Color) {
    let (destructive, active): (bool, bool) = emphasis;
    if destructive {
        let idle: Color = pal.get_destructive();
        let hover: Color = blend_over(pal.get_background().with_alpha(28), idle);
        (idle, hover, idle)
    } else if active {
        let bg: Color = pal.get_foreground();
        let hover: Color = blend_over(pal.get_background().with_alpha(32), bg);
        (bg, hover, bg)
    } else {
        let frosted_bg: Color = blend_over(pal.get_foreground().with_alpha(22), pal.get_card());
        let hover: Color = blend_over(pal.get_foreground().with_alpha(38), pal.get_card());
        (frosted_bg, hover, COLOR_TRANSPARENT)
    }
}

/// Resolves crisp icon foreground color for a circular Voice Call button matching its active or frosted surface.
///
/// # Arguments
///
/// - `ThemePalette` - Active live theme palette.
/// - `(bool, bool)` - Tuple of `(destructive, active)` visual emphasis flags.
///
/// # Returns
///
/// - `Color` - High-contrast vector icon stroke color.
#[must_use]
fn resolve_circle_btn_icon_color(pal: ThemePalette, emphasis: (bool, bool)) -> Color {
    let (destructive, active): (bool, bool) = emphasis;
    if destructive {
        return pal.get_destructive_foreground();
    }
    if active {
        return pal.get_background();
    }
    pal.readable_foreground_with(pal.get_foreground(), pal.get_card())
}

/// Mounts the crisp HD rounded-squircle application logo badge displayed at top-center of Voice Call and inside the floating mini-pill.
///
/// # Arguments
///
/// - `ThemeTokens` - Active design tokens.
/// - `f32` - Outer square card size in logical pixels.
/// - `f32` - Rounded-squircle corner radius in logical pixels.
/// - `f32` - Card size used to rasterize the retained HD logo source.
/// - `&str` - Accessibility label attached to the logo container.
///
/// # Returns
///
/// - `(NodeId, NodeId)` - Tuple of `(logo_badge_id, logo_image_id)`.
#[must_use]
fn mount_voice_call_hd_logo(
    tokens: ThemeTokens,
    card_px: f32,
    radius_px: f32,
    source_card_px: f32,
    a11y_label: &str,
) -> (NodeId, NodeId) {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let optical_inset: f32 = (card_px * 0.11).round().max(2.0);
    let inner_px: f32 = (card_px - optical_inset * 2.0).max(12.0);
    let source_inset: f32 = (source_card_px * 0.11).round().max(2.0);
    let source_inner_px: f32 = (source_card_px - source_inset * 2.0).max(12.0);
    let hd_logo: ImageBuffer = euv_brand_logo_image_for_scale(source_inner_px, 3.0);
    let card_style: Style = style! {
        Width::Size(Length::Number(card_px))
        Height::Size(Length::Number(card_px))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Paint::Radius(Length::Number(radius_px))
        Paint::Background(VCALL_PURE_WHITE)
        Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
        Layout::Overflow(Overflow::Hidden)
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
        Paint::Shadow(geo.get_shadow_md())
    };
    let img_style: Style = style! {
        Width::Size(Length::Number(inner_px))
        Height::Size(Length::Number(inner_px))
        Interact::PointerEvents(PointerEvents::None)
    };
    let a11y_owned: String = a11y_label.to_string();
    let image_node: NodeId = view! {
        image {
            source: hd_logo
            style: img_style
        }
    };
    let badge_node: NodeId = view! {
        row {
            style: card_style
            role: A11yRole::Image
            a11y_label: a11y_owned
            { image_node }
        }
    };
    (badge_node, image_node)
}

/// Applies idle and hover paint styles (`RADIUS_PILL` invariant) to an already-mounted circular call button node.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable UI scene tree.
/// - `NodeId` - Circular button container handle.
/// - `NodeId` - Centered vector icon canvas handle.
/// - `ThemeTokens` - Active live design tokens.
/// - `(bool, bool)` - Tuple of `(destructive, active)` visual emphasis flags.
fn apply_circle_btn_theme(
    tree: &mut SceneTree,
    btn: NodeId,
    icon_canvas: NodeId,
    tokens: ThemeTokens,
    emphasis: (bool, bool),
) {
    let pal: ThemePalette = tokens.get_palette();
    let (idle_bg, hover_bg, border_col): (Color, Color, Color) =
        resolve_circle_btn_colors(pal, emphasis);
    let border: Border = Border::new(VCALL_BTN_BORDER_PX, border_col);
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(VCALL_BTN_BORDER_PX, border_col))
        Paint::Radius(Length::Number(RADIUS_PILL))
    }
    .get_paint();
    if let Some(node) = tree.get_node_mut(btn) {
        let paint: &mut PaintStyle = node.get_mut_style().get_mut_paint();
        let _: &mut PaintStyle = paint.set_background(Some(idle_bg));
        let _: &mut PaintStyle = paint.set_border(border);
        let _: &mut PaintStyle = paint.set_radius(CornerRadius::all(RADIUS_PILL));
        let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
    }
    tree.mark_dirty(btn, DIRTY_PAINT);
    tree.mark_dirty(icon_canvas, DIRTY_PAINT);
}

/// Mounts one permanent circular phone-call icon button (`56px` side control or `64px` red Hang Up) with dynamic painter callback and stable `NodeId`.
///
/// # Arguments
///
/// - `&str` - Initial accessible screen-reader and automation label.
/// - `(f32, f32)` - Tuple of `(diameter_px, icon_px)` in logical pixels.
/// - `(bool, bool)` - Initial `(destructive, active)` visual emphasis flags.
/// - `ThemeTokens` - Initial design tokens.
/// - `P` - Live icon painter closure reading current call state without rebuilding DOM nodes.
/// - `F` - Click event handler closure.
///
/// # Returns
///
/// - `(NodeId, NodeId)` - Tuple of `(button_node_id, icon_canvas_node_id)`.
#[must_use]
fn mount_stable_circle_btn<P, F>(
    a11y_label: &str,
    metrics: (f32, f32),
    emphasis: (bool, bool),
    tokens: ThemeTokens,
    paint_icon: P,
    on_click: F,
) -> (NodeId, NodeId)
where
    P: Fn(Rect, &mut DisplayList) + 'static,
    F: Fn(&Event) + 'static,
{
    let (diameter_px, icon_px): (f32, f32) = metrics;
    let pal: ThemePalette = tokens.get_palette();
    let (idle_bg, hover_bg, border_col): (Color, Color, Color) =
        resolve_circle_btn_colors(pal, emphasis);
    let icon_style: Style = style! {
        Width::Size(Length::Number(icon_px))
        Height::Size(Length::Number(icon_px))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let icon_canvas: NodeId = view! {
        canvas {
            style: icon_style
            painter: paint_icon
        }
    };
    let btn_style: Style = style! {
        Width::Size(Length::Number(diameter_px))
        Height::Size(Length::Number(diameter_px))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Paint::Background(idle_bg)
        Paint::Border(Border::new(VCALL_BTN_BORDER_PX, border_col))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(VCALL_BTN_BORDER_PX, border_col))
        Paint::Radius(Length::Number(RADIUS_PILL))
    }
    .get_paint();
    let a11y_owned: String = a11y_label.to_string();
    let btn: NodeId = view! {
        row {
            style: btn_style
            role: A11yRole::Button
            a11y_label: a11y_owned
            on_click: on_click
            { icon_canvas }
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(btn) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
        },
        (),
    );
    (btn, icon_canvas)
}

/// Applies live theme tokens to the persistent quiet download pill button and its inner text node.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable UI scene tree.
/// - `NodeId` - Download pill button handle.
/// - `NodeId` - Download pill text label handle.
/// - `ThemeTokens` - Active live design tokens.
fn apply_download_pill_theme(
    tree: &mut SceneTree,
    pill_btn: NodeId,
    pill_label: NodeId,
    tokens: ThemeTokens,
) {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let bg: Color = pal.get_card();
    let hover_bg: Color = pal.get_muted();
    let border_col: Color = pal.get_border();
    let fg: Color = pal.readable_foreground_with(pal.get_primary(), bg);
    let border: Border = Border::new(geo.get_border_width(), border_col);
    let btn_rad: f32 = geo.get_radius_md();
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(geo.get_border_width(), border_col))
        Paint::Radius(Length::Number(btn_rad))
    }
    .get_paint();
    if let Some(node) = tree.get_node_mut(pill_btn) {
        let paint: &mut PaintStyle = node.get_mut_style().get_mut_paint();
        let _: &mut PaintStyle = paint.set_background(Some(bg));
        let _: &mut PaintStyle = paint.set_border(border);
        let _: &mut PaintStyle = paint.set_radius(CornerRadius::all(btn_rad));
        let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
    }
    if let Some(lbl) = tree.get_node_mut(pill_label) {
        let _: &mut TextStyle = lbl.get_mut_style().get_mut_text().set_color(fg);
    }
    tree.mark_dirty(pill_btn, DIRTY_PAINT);
    tree.mark_dirty(pill_label, DIRTY_PAINT);
}

/// Mounts the permanent quiet pill CTA button for downloading missing local voice models with a stable `NodeId` and live-updatable label node.
///
/// # Arguments
///
/// - `ThemeTokens` - Initial design tokens.
/// - `(bool, bool)` - Tuple of `(visible, initially_downloading)`.
/// - `F` - Click callback initiating background model download.
///
/// # Returns
///
/// - `(NodeId, NodeId)` - Tuple of `(pill_button_id, label_text_id)`.
#[must_use]
fn mount_stable_download_pill<F>(
    tokens: ThemeTokens,
    state_flags: (bool, bool),
    on_click: F,
) -> (NodeId, NodeId)
where
    F: Fn(&Event) + 'static,
{
    let (visible, initially_busy): (bool, bool) = state_flags;
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let bg: Color = pal.get_card();
    let hover_bg: Color = pal.get_muted();
    let border_col: Color = pal.get_border();
    let fg: Color = pal.readable_foreground_with(pal.get_primary(), bg);
    let loc: AppLocale = current_ui_locale();
    let init_label: &str = if initially_busy {
        t(loc, I18N_KEY_VOICE_DOWNLOADING)
    } else {
        t(loc, I18N_KEY_VOICE_DOWNLOAD)
    };
    let lbl_style: Style = style! {
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::Medium)
        Text::Color(fg)
        Interact::PointerEvents(PointerEvents::None)
    };
    let label_node: NodeId = view! {
        text {
            style: lbl_style
            { init_label }
        }
    };
    let btn_rad: f32 = geo.get_radius_md();
    let mut pill_style: Style = style! {
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(32.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Padding(Edges::symmetric(0.0, 14.0))
        Paint::Background(bg)
        Paint::Border(Border::new(geo.get_border_width(), border_col))
        Paint::Radius(Length::Number(btn_rad))
        Interact::Cursor(CursorIcon::Pointer)
        Flex::Shrink(FlexFactor::None)
    };
    if !visible {
        let _: &mut LayoutStyle = pill_style.get_mut_layout().set_display(Display::None);
    }
    let hover_paint: PaintStyle = style! {
        Paint::Background(hover_bg)
        Paint::Border(Border::new(geo.get_border_width(), border_col))
        Paint::Radius(Length::Number(btn_rad))
    }
    .get_paint();
    let btn: NodeId = view! {
        row {
            style: pill_style
            role: A11yRole::Button
            a11y_label: VCALL_BTN_DOWNLOAD_MODELS.to_string()
            on_click: on_click
            { label_node }
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(btn) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
        },
        (),
    );
    (btn, label_node)
}

/// Computes safe-area-cleared outer padding for the full-screen Voice Call overlay.
///
/// # Arguments
///
/// - `Size` - Active logical viewport size.
/// - `SafeAreaInsets` - Active hardware safe-area insets.
///
/// # Returns
///
/// - `Edges` - Resolved outer padding keeping top-left minimize and bottom action bar clear of notches and rounded corners.
#[must_use]
fn compute_voice_call_pad(vp: Size, safe: SafeAreaInsets) -> Edges {
    let fs_layout: FullscreenSafeLayout = resolve_fullscreen_safe_layout(vp, safe);
    let hdr_pad: Edges = fs_layout.get_header_padding();
    let ftr_pad: Edges = fs_layout.get_footer_padding();
    Edges::new(
        hdr_pad.get_top().max(safe.get_top().max(0.0) + SPACE_MD),
        hdr_pad
            .get_right()
            .max(safe.get_right().max(0.0) + SPACE_MD),
        ftr_pad.get_bottom().max(safe.get_bottom().max(0.0) + 28.0),
        hdr_pad.get_left().max(safe.get_left().max(0.0) + SPACE_MD),
    )
}

/// Computes top-right safe-area anchor offsets `(top, right)` for the minimized floating Voice Call mini-pill.
///
/// # Arguments
///
/// - `Size` - Active logical viewport size.
/// - `SafeAreaInsets` - Active hardware safe-area insets.
///
/// # Returns
///
/// - `(f32, f32)` - Logical `(top_px, right_px)` anchor coordinates below the workspace header.
#[must_use]
fn compute_voice_call_mini_anchor(vp: Size, safe: SafeAreaInsets) -> (f32, f32) {
    let mode: WorkspaceViewportMode = AgentClientState::classify_viewport(vp.get_width());
    let (hdr_h, _, _, _): (f32, Edges, f32, f32) =
        compute_workspace_header_geometry(vp, safe, mode, false);
    let top_px: f32 = hdr_h + 10.0;
    let right_px: f32 = safe.get_right().max(0.0) + 12.0;
    (top_px, right_px)
}

/// Mounts the redesigned full-screen native phone Voice Call interface with permanent stable `NodeId`s: top-left frosted Minimize button, top-center HD app logo + assistant title + live `MM:SS` duration timer, existing live reactive fluid GPU Voice Orb + caption + download pill, and the 3-column bottom circular action bar (`Speaker` / vivid red `End` / `Mute`).
///
/// # Arguments
///
/// - `Signal<VoiceCallSnapshot>` - Reactive live voice call snapshot driving orb, mute, state, and caption.
/// - `Signal<bool>` - Reactive Speaker output enabled signal.
/// - `Signal<u64>` - Reactive live call elapsed duration in whole seconds.
/// - `String` - Header assistant / application title displayed below the HD logo.
/// - `(FMin, FSpk, FEnd, FMute, FDl)` - Tuple of `(on_minimize, on_toggle_speaker, on_end_call, on_toggle_mute, on_download_models)` callbacks.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - Whether reduced-motion mode is enabled.
///
/// # Returns
///
/// - `NodeId` - Mounted full-screen Voice Call surface handle.
#[must_use]
pub fn mount_voice_call_overlay<FMin, FSpk, FEnd, FMute, FDl>(
    snapshot_sig: Signal<VoiceCallSnapshot>,
    speaker_sig: Signal<bool>,
    elapsed_sig: Signal<u64>,
    caller_title: String,
    actions: (FMin, FSpk, FEnd, FMute, FDl),
    tokens: ThemeTokens,
    reduced_motion: bool,
) -> NodeId
where
    FMin: Fn(&Event) + 'static,
    FSpk: Fn(&Event) + 'static,
    FEnd: Fn(&Event) + 'static,
    FMute: Fn(&Event) + 'static,
    FDl: Fn(&Event) + 'static,
{
    let (on_min, on_spk, on_end, on_mute, on_dl): (FMin, FSpk, FEnd, FMute, FDl) = actions;
    view! {
        VoiceCallOverlay {
            snapshot_sig: snapshot_sig
            speaker_sig: speaker_sig
            elapsed_sig: elapsed_sig
            caller_title: caller_title
            on_minimize: on_min
            on_toggle_speaker: on_spk
            on_end_call: on_end
            on_toggle_mute: on_mute
            on_download_models: on_dl
            tokens: tokens
            reduced_motion: reduced_motion
        }
    }
}

/// Merges live 60Hz dual-source orb telemetry with fallback [`VoiceCallSnapshot`] energy and waveform bars.
///
/// # Arguments
///
/// - `&VoiceCallSnapshot` - Current live voice call snapshot.
/// - `f32` - Live scalar RMS energy from [`AgentClientState`].
/// - `[f32; VCALL_ORB_BAND_COUNT]` - Live 8-band audio spectrum from [`AgentClientState`].
/// - `OrbAudioSource` - Live active audio source (`Silent`, `Mic`, or `Tts`).
///
/// # Returns
///
/// - `(f32, [f32; VCALL_ORB_BAND_COUNT], OrbAudioSource)` - Sanitized merged `(rms, bands, source)` telemetry.
#[must_use]
fn resolve_orb_audio_telemetry(
    snap: &VoiceCallSnapshot,
    live_rms: f32,
    live_bands: [f32; VCALL_ORB_BAND_COUNT],
    live_src: OrbAudioSource,
) -> (f32, [f32; VCALL_ORB_BAND_COUNT], OrbAudioSource) {
    let snap_rms_raw: f32 = snap.get_energy_level();
    let snap_rms: f32 = if snap_rms_raw.is_finite() {
        safe_clamp_f32(snap_rms_raw, 0.0, 1.0)
    } else {
        0.0
    };
    let clean_live_rms: f32 = if live_rms.is_finite() {
        safe_clamp_f32(live_rms, 0.0, 1.0)
    } else {
        0.0
    };
    let snap_bands: [f32; VCALL_ORB_BAND_COUNT] =
        downsample_waveform_to_orb_bands(snap.get_waveform_bars());
    let mut merged_bands: [f32; VCALL_ORB_BAND_COUNT] = [0.0; VCALL_ORB_BAND_COUNT];
    for (idx, slot) in merged_bands.iter_mut().enumerate() {
        let lb: f32 = if live_bands[idx].is_finite() {
            safe_clamp_f32(live_bands[idx], 0.0, 1.0)
        } else {
            0.0
        };
        *slot = lb.max(snap_bands[idx]);
    }
    let merged_rms: f32 = clean_live_rms.max(snap_rms);
    let merged_src: OrbAudioSource = if live_src != OrbAudioSource::Silent {
        live_src
    } else if snap.get_state() == VoiceCallState::Speaking {
        OrbAudioSource::Tts
    } else if snap.get_state() == VoiceCallState::Listening && merged_rms > 0.01 {
        OrbAudioSource::Mic
    } else {
        OrbAudioSource::Silent
    };
    (merged_rms, merged_bands, merged_src)
}

/// Applies live theme tokens to the top-bar voice call status indicator pill.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable UI scene tree.
/// - `NodeId` - Status pill container node handle.
/// - `NodeId` - Status colored dot node handle.
/// - `NodeId` - Status text label node handle.
/// - `ThemeTokens` - Active live design tokens.
/// - `VoiceCallState` - Current voice call lifecycle state.
fn apply_status_pill_theme(
    tree: &mut SceneTree,
    pill: NodeId,
    dot: NodeId,
    label: NodeId,
    tokens: ThemeTokens,
    state: VoiceCallState,
) {
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let (_, dot_col): (&'static str, Color) =
        resolve_voice_call_status_badge(state, current_ui_locale(), pal);
    let pill_bg: Color = blend_over(pal.get_foreground().with_alpha(16), pal.get_card());
    let pill_border: Border = Border::new(geo.get_border_width(), pal.get_border().with_alpha(140));
    if let Some(node) = tree.get_node_mut(pill) {
        let paint: &mut PaintStyle = node.get_mut_style().get_mut_paint();
        let _: &mut PaintStyle = paint.set_background(Some(pill_bg));
        let _: &mut PaintStyle = paint.set_border(pill_border);
        let _: &mut PaintStyle = paint.set_radius(CornerRadius::all(RADIUS_PILL));
        tree.mark_dirty(pill, DIRTY_PAINT);
    }
    if let Some(node) = tree.get_node_mut(dot) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_background(Some(dot_col));
        tree.mark_dirty(dot, DIRTY_PAINT);
    }
    if let Some(node) = tree.get_node_mut(label) {
        let fg: Color = pal.readable_foreground_with(pal.get_foreground(), pill_bg);
        let _: &mut TextStyle = node.get_mut_style().get_mut_text().set_color(fg);
        tree.mark_dirty(label, DIRTY_PAINT);
    }
}

/// Renders the full-screen immersive Voice Call overlay backing [`VoiceCallOverlay`].
///
/// # Arguments
///
/// - `Signal<VoiceCallSnapshot>` - Reactive voice call snapshot signal.
/// - `(Signal<bool>, Option<Signal<AudioOutputRoute>>)` - Tuple of `(speaker_sig, audio_route_sig)` reactive audio route signals.
/// - `Signal<u64>` - Reactive elapsed seconds signal.
/// - `String` - Display caller title.
/// - `VoiceCallActionHandlers` - Action handler tuple.
/// - `(ThemeTokens, bool)` - Tuple of `(tokens, reduced_motion)` active design tokens and accessibility flag.
/// - `Option<AgentClientState>` - Optional shared reactive client state supplying 60Hz dual-source orb telemetry.
///
/// # Returns
///
/// - `NodeId` - Mounted full-screen Voice Call surface handle.
#[must_use]
pub(crate) fn render_voice_call_overlay(
    snapshot_sig: Signal<VoiceCallSnapshot>,
    audio_signals: (Signal<bool>, Option<Signal<AudioOutputRoute>>),
    elapsed_sig: Signal<u64>,
    caller_title: String,
    actions: VoiceCallActionHandlers,
    theme_motion: (ThemeTokens, bool),
    client_state: Option<AgentClientState>,
) -> NodeId {
    let (tokens, reduced_motion): (ThemeTokens, bool) = theme_motion;
    let (speaker_sig, audio_route_sig): (Signal<bool>, Option<Signal<AudioOutputRoute>>) =
        audio_signals;
    let (on_minimize, on_speaker, on_end, on_mute, on_download): VoiceCallActionHandlers = actions;
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = use_window();
    let vp_sig: Signal<Size> = use_viewport_size();
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_vp: Size = vp_sig.get_untracked();
    let init_snap: VoiceCallSnapshot = snapshot_sig.get_untracked();
    let init_pal: ThemePalette = init_tok.get_palette();
    let init_geo: ThemeGeometry = init_tok.get_geometry();
    let init_loc: AppLocale = current_ui_locale();
    let init_short: bool = init_vp.get_height() <= VCALL_COMPACT_HEIGHT_BP_PX;
    let init_orb_edge: f32 = if init_short {
        VCALL_ORB_STAGE_COMPACT_PX
    } else {
        VCALL_ORB_STAGE_PX
    };
    let init_elapsed: u64 = elapsed_sig
        .get_untracked()
        .max(init_snap.get_elapsed_secs());
    let init_timer_text: String = format_voice_call_elapsed(init_elapsed);
    let (init_caption, init_caption_muted): (String, bool) = resolve_live_voice_caption(&init_snap);
    let init_caption_col: Color = if init_caption_muted {
        init_pal.get_muted_foreground()
    } else {
        init_pal.get_foreground()
    };
    let init_models_ready: bool = init_snap.get_models_ready();
    let init_dl_busy: bool = !init_models_ready
        && init_snap
            .get_status_hint()
            .to_ascii_lowercase()
            .contains(VCALL_HINT_DOWNLOADING_LC);
    let init_muted: bool = init_snap.get_muted();
    let init_state: VoiceCallState = init_snap.get_state();
    let init_route: AudioOutputRoute = audio_route_sig
        .map(|sig: Signal<AudioOutputRoute>| sig.get_untracked())
        .unwrap_or_else(|| {
            if speaker_sig.get_untracked() {
                AudioOutputRoute::Speaker
            } else {
                AudioOutputRoute::Earpiece
            }
        });
    let init_route_active: bool = init_route != AudioOutputRoute::Earpiece;
    let orb_physics: Rc<Cell<VoiceOrbPhysicsState>> = Rc::new(Cell::new(
        VoiceOrbPhysicsState::with_initial_state(init_state),
    ));
    let dl_clicked: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    let dl_label_busy: Rc<Cell<bool>> = Rc::new(Cell::new(init_dl_busy));
    let cb_min: VoiceCallActionHandler = Rc::clone(&on_minimize);
    let (minimize_btn, minimize_icon_canvas): (NodeId, NodeId) = mount_stable_circle_btn(
        VCALL_A11Y_MINIMIZE,
        (VCALL_MINIMIZE_BTN_PX, VCALL_MINIMIZE_ICON_PX),
        (false, false),
        init_tok,
        move |bounds: Rect, dl: &mut DisplayList| {
            let lp: ThemePalette = live_tokens_untracked(init_tok).get_palette();
            let col: Color = resolve_circle_btn_icon_color(lp, (false, false));
            draw_exquisite_icon_by_key(ICON_KEY_MINIMIZE_CALL, bounds, dl, col);
        },
        move |ev: &Event| cb_min(ev),
    );
    let (init_status_text, init_status_dot_col): (&'static str, Color) =
        resolve_voice_call_status_badge(init_state, init_loc, init_pal);
    let init_status_bg: Color = blend_over(
        init_pal.get_foreground().with_alpha(16),
        init_pal.get_card(),
    );
    let init_status_fg: Color =
        init_pal.readable_foreground_with(init_pal.get_foreground(), init_status_bg);
    let status_dot_style: Style = style! {
        Width::Size(Length::Number(VCALL_STATUS_DOT_PX))
        Height::Size(Length::Number(VCALL_STATUS_DOT_PX))
        Paint::Background(init_status_dot_col)
        Paint::Radius(Length::Number(RADIUS_PILL))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let status_dot: NodeId = view! {
        view {
            style: status_dot_style
        }
    };
    let status_text_style: Style = style! {
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::Medium)
        Text::Color(init_status_fg)
        Interact::PointerEvents(PointerEvents::None)
    };
    let status_text_node: NodeId = view! {
        text {
            style: status_text_style
            { init_status_text }
        }
    };
    let status_pill_style: Style = style! {
        Width::Size(Length::FitContent)
        Height::Size(Length::Number(VCALL_STATUS_PILL_HEIGHT_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Gap(Length::Number(6.0))
        Space::Padding(Edges::symmetric(0.0, 12.0))
        Paint::Background(init_status_bg)
        Paint::Border(Border::new(init_geo.get_border_width(), init_pal.get_border().with_alpha(140)))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let status_pill: NodeId = view! {
        row {
            style: status_pill_style
            role: A11yRole::Text
            a11y_label: VCALL_A11Y_STATUS_BADGE.to_string()
            { status_dot }
            { status_text_node }
        }
    };
    let top_bar_spacer_style: Style = style! {
        Width::Size(Length::Number(VCALL_MINIMIZE_BTN_PX))
        Height::Size(Length::Number(VCALL_MINIMIZE_BTN_PX))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let top_bar_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Flex::Shrink(FlexFactor::None)
    };
    let top_bar_row: NodeId = view! {
        row {
            style: top_bar_row_style
            { minimize_btn }
            { status_pill }
            view {
                style: top_bar_spacer_style
            }
        }
    };
    let (hd_logo_badge, hd_logo_image): (NodeId, NodeId) = mount_voice_call_hd_logo(
        init_tok,
        if init_short {
            VCALL_LOGO_CARD_COMPACT_PX
        } else {
            VCALL_LOGO_CARD_PX
        },
        if init_short {
            VCALL_LOGO_CARD_COMPACT_RADIUS_PX
        } else {
            VCALL_LOGO_CARD_RADIUS_PX
        },
        VCALL_LOGO_CARD_PX,
        VCALL_A11Y_APP_LOGO,
    );
    let resolved_title: String = if caller_title.trim().is_empty() {
        VCALL_TITLE.to_string()
    } else {
        caller_title
    };
    let title_style: Style = style! {
        Text::Size(Length::Number(18.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(init_pal.get_foreground())
        Text::Align(TextAlign::Center)
    };
    let timer_style: Style = style! {
        Height::Size(Length::Number(VCALL_TIMER_SLOT_HEIGHT_PX))
        Text::Family(FontFamily::Monospace)
        Text::Size(Length::Number(30.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(init_pal.get_foreground())
        Text::Align(TextAlign::Center)
        Flex::Shrink(FlexFactor::None)
    };
    let title_node: NodeId = view! {
        text {
            style: title_style
            { resolved_title }
        }
    };
    let timer_node: NodeId = view! {
        text {
            style: timer_style
            role: A11yRole::Text
            a11y_label: VCALL_A11Y_TIMER.to_string()
            { init_timer_text.clone() }
        }
    };
    let top_zone_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(8.0))
        Flex::Shrink(FlexFactor::None)
    };
    let top_zone: NodeId = view! {
        column {
            style: top_zone_style
            { top_bar_row }
            { hd_logo_badge }
            { title_node }
            { timer_node }
        }
    };
    let orb_canvas_style: Style = style! {
        Width::Size(Length::Number(init_orb_edge))
        Height::Size(Length::Number(init_orb_edge))
        Width::Max(Length::Percent(100.0))
        Flex::Shrink(FlexFactor::One)
        Layout::Overflow(Overflow::Hidden)
    };
    let orb_physics_paint: Rc<Cell<VoiceOrbPhysicsState>> = Rc::clone(&orb_physics);
    let paint_orb = move |bounds: Rect, dl: &mut DisplayList| {
        let phys_now: VoiceOrbPhysicsState = orb_physics_paint.get();
        draw_voice_call_orb(&phys_now, bounds, dl, init_tok, reduced_motion);
    };
    let orb_canvas: NodeId = view! {
        canvas {
            style: orb_canvas_style
            role: A11yRole::Image
            a11y_label: VCALL_A11Y_ORB.to_string()
            painter: paint_orb
        }
    };
    let caption_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Max(Length::Number(VCALL_CAPTION_MAX_WIDTH_PX))
        Text::Size(Length::Number(14.0))
        Text::LineHeight(LineHeight::Number(1.45))
        Text::Color(init_caption_col)
        Text::Align(TextAlign::Center)
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let caption_node: NodeId = view! {
        text {
            style: caption_style
            { init_caption.clone() }
        }
    };
    let caption_slot_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Max(Length::Number(VCALL_CAPTION_MAX_WIDTH_PX))
        Height::Size(Length::Number(VCALL_CAPTION_SLOT_HEIGHT_PX))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Layout::Overflow(Overflow::Hidden)
        Flex::Shrink(FlexFactor::None)
    };
    let caption_slot: NodeId = view! {
        column {
            style: caption_slot_style
            { caption_node }
        }
    };
    let ctx: Context = current_context();
    let dl_label_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let dl_label_click: Rc<Cell<Option<NodeId>>> = Rc::clone(&dl_label_slot);
    let dl_clicked_cb: Rc<Cell<u64>> = Rc::clone(&dl_clicked);
    let dl_label_busy_cb: Rc<Cell<bool>> = Rc::clone(&dl_label_busy);
    let dl_scene_click: SceneHandle = ctx.get_scene().clone();
    let cb_download: VoiceCallActionHandler = Rc::clone(&on_download);
    let (download_btn, download_label_node): (NodeId, NodeId) = mount_stable_download_pill(
        init_tok,
        (!init_models_ready, init_dl_busy),
        move |ev: &Event| {
            let (_, operation_busy): (u64, bool) = voice_model_download_status();
            let snap_now: VoiceCallSnapshot = snapshot_sig.get_untracked();
            let hint_busy: bool = !snap_now.get_models_ready()
                && snap_now
                    .get_status_hint()
                    .to_ascii_lowercase()
                    .contains(VCALL_HINT_DOWNLOADING_LC);
            if operation_busy || (dl_clicked_cb.get() == 0 && hint_busy) {
                return;
            }
            if let Some(lbl_id) = dl_label_click.get() {
                dl_scene_click.with_write(
                    |tree: &mut SceneTree| {
                        let loc_now: AppLocale = current_ui_locale();
                        tree.set_text(lbl_id, t(loc_now, I18N_KEY_VOICE_DOWNLOADING).to_string());
                    },
                    (),
                );
            }
            cb_download(ev);
            let (generation, started): (u64, bool) = voice_model_download_status();
            if started {
                dl_clicked_cb.set(generation);
                dl_label_busy_cb.set(true);
            } else {
                dl_label_busy_cb.set(false);
            }
        },
    );
    dl_label_slot.set(Some(download_label_node));
    let center_zone_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Gap(Length::Number(SPACE_SM))
        Space::Padding(Edges::symmetric(SPACE_XS, 0.0))
        Layout::Overflow(Overflow::Hidden)
    };
    let center_zone: NodeId = view! {
        column {
            style: center_zone_style
            { orb_canvas }
            { caption_slot }
            { download_btn }
        }
    };
    let cb_speaker: VoiceCallActionHandler = Rc::clone(&on_speaker);
    let (speaker_btn, speaker_icon_canvas): (NodeId, NodeId) = mount_stable_circle_btn(
        VCALL_A11Y_SPEAKER,
        (VCALL_ACTION_BTN_PX, VCALL_ACTION_ICON_PX),
        (false, init_route_active),
        init_tok,
        move |bounds: Rect, dl: &mut DisplayList| {
            let lp: ThemePalette = live_tokens_untracked(init_tok).get_palette();
            let route_now: AudioOutputRoute = audio_route_sig
                .map(|sig: Signal<AudioOutputRoute>| sig.get_untracked())
                .unwrap_or_else(|| {
                    if speaker_sig.get_untracked() {
                        AudioOutputRoute::Speaker
                    } else {
                        AudioOutputRoute::Earpiece
                    }
                });
            let (icon_key, _): (&'static str, &'static str) =
                resolve_audio_route_icon_and_label(route_now, current_ui_locale());
            let is_active: bool = route_now != AudioOutputRoute::Earpiece;
            let mapped: Color = resolve_circle_btn_icon_color(lp, (false, is_active));
            draw_exquisite_icon_by_key(icon_key, bounds, dl, mapped);
        },
        move |ev: &Event| cb_speaker(ev),
    );
    let cb_end: VoiceCallActionHandler = Rc::clone(&on_end);
    let (hangup_btn, hangup_icon_canvas): (NodeId, NodeId) = mount_stable_circle_btn(
        VCALL_A11Y_END_CALL,
        (VCALL_ACTION_BTN_PX, VCALL_ACTION_ICON_PX),
        (true, false),
        init_tok,
        move |bounds: Rect, dl: &mut DisplayList| {
            let lp: ThemePalette = live_tokens_untracked(init_tok).get_palette();
            draw_exquisite_icon_by_key(
                ICON_KEY_PHONE_OFF,
                bounds,
                dl,
                lp.get_destructive_foreground(),
            );
        },
        move |ev: &Event| cb_end(ev),
    );
    let cb_mute: VoiceCallActionHandler = Rc::clone(&on_mute);
    let (mute_btn, mute_icon_canvas): (NodeId, NodeId) = mount_stable_circle_btn(
        VCALL_A11Y_MUTE,
        (VCALL_ACTION_BTN_PX, VCALL_ACTION_ICON_PX),
        (false, init_muted),
        init_tok,
        move |bounds: Rect, dl: &mut DisplayList| {
            let lp: ThemePalette = live_tokens_untracked(init_tok).get_palette();
            let is_muted_now: bool =
                snapshot_sig.with_ref(|snap: &VoiceCallSnapshot| snap.get_muted());
            let icon_key: &'static str = if is_muted_now {
                ICON_KEY_MIC_OFF
            } else {
                ICON_KEY_VOICE
            };
            let mapped: Color = resolve_circle_btn_icon_color(lp, (false, is_muted_now));
            draw_exquisite_icon_by_key(icon_key, bounds, dl, mapped);
        },
        move |ev: &Event| cb_mute(ev),
    );
    let action_lbl_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(VCALL_ACTION_LABEL_HEIGHT_PX))
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::Medium)
        Text::Color(init_pal.get_muted_foreground())
        Text::Align(TextAlign::Center)
        Layout::Overflow(Overflow::Hidden)
        Text::Overflow(TextOverflow::Ellipsis)
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(PointerEvents::None)
    };
    let (_, init_route_lbl): (&'static str, &'static str) =
        resolve_audio_route_icon_and_label(init_route, init_loc);
    let speaker_lbl_node: NodeId = view! {
        text {
            style: action_lbl_style
            { init_route_lbl }
        }
    };
    let end_lbl_node: NodeId = view! {
        text {
            style: action_lbl_style
            { t(init_loc, I18N_KEY_VOICE_BTN_END) }
        }
    };
    let init_mute_lbl: &str = if init_muted {
        t(init_loc, I18N_KEY_VOICE_BTN_UNMUTE)
    } else {
        t(init_loc, I18N_KEY_VOICE_BTN_MUTE)
    };
    let mute_lbl_node: NodeId = view! {
        text {
            style: action_lbl_style
            { init_mute_lbl }
        }
    };
    let action_col_style: Style = style! {
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Flex::Basis(Length::Number(0.0))
        Width::Min(Length::Number(0.0))
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::Center)
        Space::Gap(Length::Number(8.0))
    };
    let bottom_dock_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Max(Length::Number(VCALL_BOTTOM_BAR_MAX_W_PX))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Start)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_MD))
        Space::Padding(Edges::new(SPACE_SM, 0.0, 0.0, 0.0))
        Flex::Shrink(FlexFactor::None)
    };
    let bottom_dock: NodeId = view! {
        row {
            style: bottom_dock_style
            column {
                style: action_col_style
                { speaker_btn }
                { speaker_lbl_node }
            }
            column {
                style: action_col_style
                { hangup_btn }
                { end_lbl_node }
            }
            column {
                style: action_col_style
                { mute_btn }
                { mute_lbl_node }
            }
        }
    };
    let root_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Column)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Flex::AlignItems(AlignItems::Center)
        Space::Padding(compute_voice_call_pad(init_vp, init_safe))
        Paint::Background(init_pal.get_background())
        Layout::Overflow(Overflow::Hidden)
    };
    let root: NodeId = view! {
        column {
            style: root_style
            role: A11yRole::Group
            a11y_label: VCALL_OVERLAY_A11Y.to_string()
            { top_zone }
            { center_zone }
            { bottom_dock }
        }
    };
    let handle_snap: SceneHandle = ctx.get_scene().clone();
    let handle_orb_tick: SceneHandle = ctx.get_scene().clone();
    let handle_spk: SceneHandle = ctx.get_scene().clone();
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let handle_vp: SceneHandle = ctx.get_scene().clone();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let prev_theme_key: Cell<ThemeKey> = Cell::new(init_tok.key());
    let prev_short: Cell<bool> = Cell::new(init_short);
    let prev_timer: RefCell<String> = RefCell::new(init_timer_text);
    let prev_caption: RefCell<String> = RefCell::new(init_caption);
    let prev_caption_muted: Cell<bool> = Cell::new(init_caption_muted);
    let prev_models_ready: Cell<bool> = Cell::new(init_models_ready);
    let prev_muted: Cell<bool> = Cell::new(init_muted);
    let prev_state: Cell<VoiceCallState> = Cell::new(init_state);
    let prev_route: Cell<AudioOutputRoute> = Cell::new(init_route);
    let has_live_orb_tick: bool = client_state.is_some();
    let orb_phys_snap: Rc<Cell<VoiceOrbPhysicsState>> = Rc::clone(&orb_physics);
    let orb_phys_tick: Rc<Cell<VoiceOrbPhysicsState>> = Rc::clone(&orb_physics);
    let dl_clicked_effect: Rc<Cell<u64>> = Rc::clone(&dl_clicked);
    let dl_label_busy_effect: Rc<Cell<bool>> = Rc::clone(&dl_label_busy);
    let (overlay_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        if let Some(st_orb) = client_state {
            let orb_tick_sig: Signal<u64> = st_orb.get_orb_frame_tick();
            let orb_rms_sig: Signal<f32> = st_orb.get_orb_audio_rms();
            let orb_bands_sig: Signal<[f32; VCALL_ORB_BAND_COUNT]> = st_orb.get_orb_audio_bands();
            let orb_src_sig: Signal<OrbAudioSource> = st_orb.get_orb_audio_source();
            let _: Effect = Effect::new(move || {
                let tick_val: u64 = orb_tick_sig.get();
                if tick_val == 0 {
                    return;
                }
                let dt_secs: f32 = st_orb.orb_last_dt_secs();
                let (call_state, eff_rms, eff_bands, eff_src): (
                    VoiceCallState,
                    f32,
                    [f32; VCALL_ORB_BAND_COUNT],
                    OrbAudioSource,
                ) = snapshot_sig.with_ref(|snap_now: &VoiceCallSnapshot| {
                    let (rms, bands, src): (f32, [f32; VCALL_ORB_BAND_COUNT], OrbAudioSource) =
                        resolve_orb_audio_telemetry(
                            snap_now,
                            orb_rms_sig.get_untracked(),
                            orb_bands_sig.get_untracked(),
                            orb_src_sig.get_untracked(),
                        );
                    (snap_now.get_state(), rms, bands, src)
                });
                let mut cur_phys: VoiceOrbPhysicsState = orb_phys_tick.get();
                cur_phys.step(
                    dt_secs,
                    call_state,
                    eff_rms,
                    eff_bands,
                    eff_src,
                    reduced_motion,
                );
                orb_phys_tick.set(cur_phys);
                handle_orb_tick.with_write(
                    |tree: &mut SceneTree| {
                        tree.mark_dirty(orb_canvas, DIRTY_PAINT);
                    },
                    (),
                );
            });
        }
        let _: Effect = Effect::new(move || {
            let snap: VoiceCallSnapshot = snapshot_sig.get();
            let live_elapsed: u64 = elapsed_sig.get().max(snap.get_elapsed_secs());
            let live_tok: ThemeTokens = live_tokens_untracked(init_tok);
            let pal: ThemePalette = live_tok.get_palette();
            let call_state: VoiceCallState = snap.get_state();
            let state_changed: bool = prev_state.replace(call_state) != call_state;
            if !has_live_orb_tick || state_changed {
                let step_dt: f32 = if has_live_orb_tick {
                    VCALL_ORB_MIN_DT_SECS
                } else {
                    1.0 / VCALL_ORB_FRAME_HZ
                };
                let (eff_rms, eff_bands, eff_src): (
                    f32,
                    [f32; VCALL_ORB_BAND_COUNT],
                    OrbAudioSource,
                ) = resolve_orb_audio_telemetry(
                    &snap,
                    0.0,
                    [0.0; VCALL_ORB_BAND_COUNT],
                    OrbAudioSource::Silent,
                );
                let mut cur_phys: VoiceOrbPhysicsState = orb_phys_snap.get();
                cur_phys.step(
                    step_dt,
                    call_state,
                    eff_rms,
                    eff_bands,
                    eff_src,
                    reduced_motion,
                );
                orb_phys_snap.set(cur_phys);
            }
            let (next_status_text, next_status_dot_col): (&'static str, Color) =
                resolve_voice_call_status_badge(call_state, current_ui_locale(), pal);
            let next_timer: String = format_voice_call_elapsed(live_elapsed);
            let timer_changed: bool = prev_timer.borrow().as_str() != next_timer;
            if timer_changed {
                let _: String = prev_timer.replace(next_timer.clone());
            }
            let (next_caption, next_caption_muted): (String, bool) =
                resolve_live_voice_caption(&snap);
            let caption_text_changed: bool = prev_caption.borrow().as_str() != next_caption;
            if caption_text_changed {
                let _: String = prev_caption.replace(next_caption.clone());
            }
            let caption_tone_changed: bool =
                prev_caption_muted.replace(next_caption_muted) != next_caption_muted;
            let models_ready: bool = snap.get_models_ready();
            let (download_generation, operation_busy): (u64, bool) = voice_model_download_status();
            if operation_busy {
                dl_clicked_effect.set(download_generation);
            } else if dl_clicked_effect.get() == download_generation {
                dl_clicked_effect.set(0);
            }
            let models_vis_changed: bool = prev_models_ready.replace(models_ready) != models_ready;
            let hint_downloading: bool = snap
                .get_status_hint()
                .to_ascii_lowercase()
                .contains(VCALL_HINT_DOWNLOADING_LC);
            let dl_busy_now: bool = !models_ready
                && (operation_busy || (dl_clicked_effect.get() == 0 && hint_downloading));
            let dl_label_changed: bool = dl_label_busy_effect.replace(dl_busy_now) != dl_busy_now;
            let is_muted: bool = snap.get_muted();
            let muted_changed: bool = prev_muted.replace(is_muted) != is_muted;
            handle_snap.with_write(
                |tree: &mut SceneTree| {
                    tree.mark_dirty(orb_canvas, DIRTY_PAINT);
                    if state_changed {
                        let logo_display: Display = if call_state == VoiceCallState::Inactive {
                            Display::None
                        } else {
                            Display::Flex
                        };
                        for &logo_nid in [hd_logo_badge, hd_logo_image].iter() {
                            if let Some(node) = tree.get_node_mut(logo_nid) {
                                let _: &mut LayoutStyle = node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(logo_display);
                                tree.mark_dirty(logo_nid, DIRTY_LAYOUT | DIRTY_PAINT);
                            }
                        }
                        tree.set_text(status_text_node, next_status_text.to_string());
                        if let Some(node) = tree.get_node_mut(status_dot) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_status_dot_col));
                            tree.mark_dirty(status_dot, DIRTY_PAINT);
                        }
                    }
                    if timer_changed {
                        tree.set_text(timer_node, next_timer);
                    }
                    if caption_text_changed {
                        tree.set_text(caption_node, next_caption);
                    }
                    if caption_tone_changed {
                        let next_col: Color = if next_caption_muted {
                            pal.get_muted_foreground()
                        } else {
                            pal.get_foreground()
                        };
                        if let Some(node) = tree.get_node_mut(caption_node) {
                            let _: &mut TextStyle =
                                node.get_mut_style().get_mut_text().set_color(next_col);
                            tree.mark_dirty(caption_node, DIRTY_PAINT);
                        }
                    }
                    if models_vis_changed {
                        let next_display: Display = if models_ready {
                            Display::None
                        } else {
                            Display::Flex
                        };
                        if let Some(node) = tree.get_node_mut(download_btn) {
                            let _: &mut LayoutStyle = node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_display(next_display);
                            tree.mark_dirty(download_btn, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                    if dl_label_changed {
                        let loc_now: AppLocale = current_ui_locale();
                        let lbl_str: &str = if dl_busy_now {
                            t(loc_now, I18N_KEY_VOICE_DOWNLOADING)
                        } else {
                            t(loc_now, I18N_KEY_VOICE_DOWNLOAD)
                        };
                        tree.set_text(download_label_node, lbl_str.to_string());
                    }
                    if muted_changed {
                        apply_circle_btn_theme(
                            tree,
                            mute_btn,
                            mute_icon_canvas,
                            live_tok,
                            (false, is_muted),
                        );
                        let loc_now: AppLocale = current_ui_locale();
                        let next_mute_lbl: &str = if is_muted {
                            t(loc_now, I18N_KEY_VOICE_BTN_UNMUTE)
                        } else {
                            t(loc_now, I18N_KEY_VOICE_BTN_MUTE)
                        };
                        tree.set_text(mute_lbl_node, next_mute_lbl.to_string());
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let spk_flag: bool = speaker_sig.get();
            let route_now: AudioOutputRoute = audio_route_sig
                .map(|sig: Signal<AudioOutputRoute>| sig.get())
                .unwrap_or_else(|| {
                    if spk_flag {
                        AudioOutputRoute::Speaker
                    } else {
                        AudioOutputRoute::Earpiece
                    }
                });
            if prev_route.replace(route_now) == route_now {
                return;
            }
            let live_tok: ThemeTokens = live_tokens_untracked(init_tok);
            let is_active: bool = route_now != AudioOutputRoute::Earpiece;
            let (_, next_lbl): (&'static str, &'static str) =
                resolve_audio_route_icon_and_label(route_now, current_ui_locale());
            handle_spk.with_write(
                |tree: &mut SceneTree| {
                    apply_circle_btn_theme(
                        tree,
                        speaker_btn,
                        speaker_icon_canvas,
                        live_tok,
                        (false, is_active),
                    );
                    tree.set_text(speaker_lbl_node, next_lbl.to_string());
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let live_tok: ThemeTokens = use_live_tokens(init_tok);
            if prev_theme_key.replace(live_tok.key()) == live_tok.key() {
                return;
            }
            let pal: ThemePalette = live_tok.get_palette();
            let snap: VoiceCallSnapshot = snapshot_sig.get_untracked();
            let (_, cap_muted): (String, bool) = resolve_live_voice_caption(&snap);
            let cap_col: Color = if cap_muted {
                pal.get_muted_foreground()
            } else {
                pal.get_foreground()
            };
            let is_muted: bool = snap.get_muted();
            let route_now: AudioOutputRoute = audio_route_sig
                .map(|sig: Signal<AudioOutputRoute>| sig.get_untracked())
                .unwrap_or_else(|| {
                    if speaker_sig.get_untracked() {
                        AudioOutputRoute::Speaker
                    } else {
                        AudioOutputRoute::Earpiece
                    }
                });
            let is_speaker_on: bool = route_now != AudioOutputRoute::Earpiece;
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(root) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(pal.get_background()));
                        tree.mark_dirty(root, DIRTY_PAINT);
                    }
                    for &txt_id in [title_node, timer_node].iter() {
                        if let Some(node) = tree.get_node_mut(txt_id) {
                            let _: &mut TextStyle = node
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(pal.get_foreground());
                            tree.mark_dirty(txt_id, DIRTY_PAINT);
                        }
                    }
                    for &lbl_id in [speaker_lbl_node, end_lbl_node, mute_lbl_node].iter() {
                        if let Some(node) = tree.get_node_mut(lbl_id) {
                            let _: &mut TextStyle = node
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(pal.get_muted_foreground());
                            tree.mark_dirty(lbl_id, DIRTY_PAINT);
                        }
                    }
                    if let Some(node) = tree.get_node_mut(caption_node) {
                        let _: &mut TextStyle =
                            node.get_mut_style().get_mut_text().set_color(cap_col);
                        tree.mark_dirty(caption_node, DIRTY_PAINT);
                    }
                    tree.mark_dirty(orb_canvas, DIRTY_PAINT);
                    apply_status_pill_theme(
                        tree,
                        status_pill,
                        status_dot,
                        status_text_node,
                        live_tok,
                        snap.get_state(),
                    );
                    apply_download_pill_theme(tree, download_btn, download_label_node, live_tok);
                    apply_circle_btn_theme(
                        tree,
                        minimize_btn,
                        minimize_icon_canvas,
                        live_tok,
                        (false, false),
                    );
                    apply_circle_btn_theme(
                        tree,
                        speaker_btn,
                        speaker_icon_canvas,
                        live_tok,
                        (false, is_speaker_on),
                    );
                    apply_circle_btn_theme(
                        tree,
                        hangup_btn,
                        hangup_icon_canvas,
                        live_tok,
                        (true, false),
                    );
                    apply_circle_btn_theme(
                        tree,
                        mute_btn,
                        mute_icon_canvas,
                        live_tok,
                        (false, is_muted),
                    );
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            let vp: Size = vp_sig.get();
            let is_short: bool = vp.get_height() <= VCALL_COMPACT_HEIGHT_BP_PX;
            if prev_short.replace(is_short) == is_short {
                return;
            }
            let orb_edge: f32 = if is_short {
                VCALL_ORB_STAGE_COMPACT_PX
            } else {
                VCALL_ORB_STAGE_PX
            };
            let logo_edge: f32 = if is_short {
                VCALL_LOGO_CARD_COMPACT_PX
            } else {
                VCALL_LOGO_CARD_PX
            };
            let logo_radius: f32 = if is_short {
                VCALL_LOGO_CARD_COMPACT_RADIUS_PX
            } else {
                VCALL_LOGO_CARD_RADIUS_PX
            };
            let logo_inset: f32 = (logo_edge * 0.11).round().max(2.0);
            let logo_inner: f32 = (logo_edge - logo_inset * 2.0).max(12.0);
            handle_vp.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(orb_canvas) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        let _: &mut LayoutStyle = layout.set_width(Length::Number(orb_edge));
                        let _: &mut LayoutStyle = layout.set_height(Length::Number(orb_edge));
                        tree.mark_dirty(orb_canvas, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(hd_logo_badge) {
                        let style: &mut Style = node.get_mut_style();
                        let layout: &mut LayoutStyle = style.get_mut_layout();
                        let _: &mut LayoutStyle = layout.set_width(Length::Number(logo_edge));
                        let _: &mut LayoutStyle = layout.set_height(Length::Number(logo_edge));
                        let _: &mut PaintStyle = style
                            .get_mut_paint()
                            .set_radius(CornerRadius::all(logo_radius));
                        tree.mark_dirty(hd_logo_badge, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(hd_logo_image) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        let _: &mut LayoutStyle = layout.set_width(Length::Number(logo_inner));
                        let _: &mut LayoutStyle = layout.set_height(Length::Number(logo_inner));
                        tree.mark_dirty(hd_logo_image, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let vp: Size = vp_sig.get();
            let next_pad: Edges = compute_voice_call_pad(vp, safe);
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(root) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if layout.get_padding() != next_pad {
                            let _: &mut LayoutStyle = layout.set_padding(next_pad);
                            tree.mark_dirty(root, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            mark_theme_owned(
                tree,
                &[
                    root,
                    minimize_btn,
                    minimize_icon_canvas,
                    status_pill,
                    status_dot,
                    status_text_node,
                    hd_logo_badge,
                    hd_logo_image,
                    title_node,
                    timer_node,
                    orb_canvas,
                    caption_node,
                    download_btn,
                    download_label_node,
                    speaker_btn,
                    speaker_icon_canvas,
                    speaker_lbl_node,
                    hangup_btn,
                    hangup_icon_canvas,
                    end_lbl_node,
                    mute_btn,
                    mute_icon_canvas,
                    mute_lbl_node,
                ],
            );
            tree.attach_scope(root, overlay_scope);
        },
        (),
    );
    root
}

/// Mounts the floating active-call mini-pill anchored inside safe area top-right while Voice Call is minimized in the background.
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state driving call open, minimized, elapsed, and mute signals.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted floating mini-pill portal handle (hidden until `voice_call_open && voice_call_minimized`).
#[must_use]
pub fn mount_voice_call_mini_pill(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    view! {
        VoiceCallMiniPill {
            state: state.clone()
            tokens: tokens
        }
    }
}

/// Renders the floating minimized Voice Call mini-pill backing [`VoiceCallMiniPill`].
///
/// # Arguments
///
/// - `&AgentClientState` - Shared reactive client state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted floating mini-pill portal handle.
#[must_use]
pub(crate) fn render_voice_call_mini_pill(state: &AgentClientState, tokens: ThemeTokens) -> NodeId {
    let mut ctx: Context = current_context();
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let sessions_sig: Signal<Vec<VoiceCallSessionSummary>> = state.get_voice_call_sessions();
    let pos_sig: Signal<Option<(f32, f32)>> = state.get_voice_call_mini_pill_pos();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_vp: Size = vp_sig.get_untracked();
    let (init_top, init_right): (f32, f32) = compute_voice_call_mini_anchor(init_vp, init_safe);
    let init_saved_pos: Option<(f32, f32)> = pos_sig.get_untracked().map(|p: (f32, f32)| {
        clamp_mini_pill_position(
            p,
            init_vp,
            init_safe,
            Size::new(VCALL_MINI_FALLBACK_W_PX, VCALL_MINI_FALLBACK_H_PX),
        )
    });
    let minimized_ids: fn(&Vec<VoiceCallSessionSummary>) -> Vec<String> =
        |list: &Vec<VoiceCallSessionSummary>| {
            list.iter()
                .filter(|s: &&VoiceCallSessionSummary| !s.get_is_expanded())
                .map(|s: &VoiceCallSessionSummary| s.get_thread_id().clone())
                .collect()
        };
    let init_minimized_ids: Vec<String> = sessions_sig
        .try_with_ref_untracked(minimized_ids)
        .unwrap_or_default();
    let init_visible: bool = !init_minimized_ids.is_empty();
    let minimized_ids_sig: Signal<Vec<String>> = Signal::new(init_minimized_ids);
    let drag_armed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let drag_active: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let suppress_restore_click: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let drag_start_pt: Rc<Cell<(f32, f32)>> = Rc::new(Cell::new((0.0, 0.0)));
    let drag_start_origin: Rc<Cell<(f32, f32)>> = Rc::new(Cell::new((0.0, 0.0)));
    let pill_w: f32 = VCALL_MINI_FALLBACK_W_PX.max(244.0).min(
        (init_vp.get_width()
            - init_safe.get_left().max(0.0)
            - init_safe.get_right().max(0.0)
            - 24.0)
            .max(180.0),
    );
    let mut stack_style: Style = style! {
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(Some(init_top), Some(init_right), None, None))
        Width::Size(Length::Number(pill_w))
        Height::Size(Length::Auto)
        Flex::Direction(FlexDirection::Column)
        Flex::AlignItems(AlignItems::Stretch)
        Space::Gap(Length::Number(8.0))
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_MODAL + 5))
        if init_visible { Layout::Display(Display::Flex) } else { Layout::Display(Display::None) }
        if init_visible { Interact::PointerEvents(PointerEvents::Auto) } else { Interact::PointerEvents(PointerEvents::None) }
    };
    if let Some((saved_left, saved_top)) = init_saved_pos {
        let _: &mut LayoutStyle = stack_style
            .get_mut_layout()
            .set_left(Some(saved_left))
            .set_top(Some(saved_top))
            .set_right(None);
    }
    let pill: NodeId = view! {
        portal {
            style: stack_style
            role: A11yRole::Group
            a11y_label: VCALL_A11Y_MINI_PILL.to_string()
        }
    };
    let st_items: AgentClientState = state.clone();
    let suppress_items: Rc<Cell<bool>> = Rc::clone(&suppress_restore_click);
    let drag_armed_items: Rc<Cell<bool>> = Rc::clone(&drag_armed);
    let drag_active_items: Rc<Cell<bool>> = Rc::clone(&drag_active);
    let drag_start_pt_items: Rc<Cell<(f32, f32)>> = Rc::clone(&drag_start_pt);
    let drag_start_origin_items: Rc<Cell<(f32, f32)>> = Rc::clone(&drag_start_origin);
    ctx.bind_children_keyed(
        pill,
        move || minimized_ids_sig.get(),
        |tid: &String| tid.clone(),
        move |tid: String| -> NodeId {
            let item_ctx: Context = current_context();
            let cur_tok: ThemeTokens = live_tokens_untracked(init_tok);
            let pal: ThemePalette = cur_tok.get_palette();
            let geo: ThemeGeometry = cur_tok.get_geometry();
            let thread_id: String = tid;
            let init_summary: Option<VoiceCallSessionSummary> = sessions_sig
                .try_with_ref_untracked(|list: &Vec<VoiceCallSessionSummary>| {
                    list.iter()
                        .find(|s: &&VoiceCallSessionSummary| s.get_thread_id() == &thread_id)
                        .cloned()
                })
                .flatten();
            let init_title: String = format_session_badge_label(
                init_summary
                    .as_ref()
                    .map(|s: &VoiceCallSessionSummary| s.get_thread_title().as_str())
                    .unwrap_or(VCALL_SESSION_FALLBACK),
            );
            let init_timer: String = format_voice_call_elapsed(
                init_summary
                    .as_ref()
                    .map(VoiceCallSessionSummary::get_elapsed_secs)
                    .unwrap_or(0),
            );
            let init_muted: bool = init_summary
                .as_ref()
                .map(VoiceCallSessionSummary::get_muted)
                .unwrap_or(false);
            let (mini_logo, _): (NodeId, NodeId) = mount_voice_call_hd_logo(
                cur_tok,
                VCALL_MINI_LOGO_PX,
                7.0,
                VCALL_MINI_LOGO_PX,
                VCALL_A11Y_APP_LOGO,
            );
            let dot_style: Style = style! {
                Width::Size(Length::Number(8.0))
                Height::Size(Length::Number(8.0))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(pal.get_success())
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let badge_text_style: Style = style! {
                Text::Size(Length::Number(11.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(pal.get_foreground())
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let badge_text_node: NodeId = view! {
                text {
                    style: badge_text_style
                    { init_title.clone() }
                }
            };
            let badge_pill_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::new(2.0, 7.0, 2.0, 7.0))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(pal.get_accent())
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let badge_pill: NodeId = view! {
                row {
                    style: badge_pill_style
                    { badge_text_node }
                }
            };
            let timer_style: Style = style! {
                Text::Family(FontFamily::Monospace)
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(pal.get_foreground())
                Flex::Shrink(FlexFactor::None)
                Interact::PointerEvents(PointerEvents::None)
            };
            let timer_node: NodeId = view! {
                text {
                    style: timer_style
                    { init_timer.clone() }
                }
            };
            let restore_btn_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Layout::Overflow(Overflow::Hidden)
                Space::Gap(Length::Number(6.0))
                Space::Padding(Edges::new(2.0, 6.0, 2.0, 2.0))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Interact::Cursor(CursorIcon::Pointer)
            };
            let st_restore: AgentClientState = st_items.clone();
            let tid_restore: String = thread_id.clone();
            let suppress_click_cb: Rc<Cell<bool>> = Rc::clone(&suppress_items);
            let restore_btn: NodeId = view! {
                row {
                    style: restore_btn_style
                    role: A11yRole::Button
                    a11y_label: VCALL_A11Y_MINI_PILL.to_string()
                    on_click: move |_: &Event| {
                        if suppress_click_cb.replace(false) {
                            return;
                        }
                        st_restore.restore_voice_call_for_thread(&tid_restore);
                    }
                    { mini_logo }
                    view {
                        style: dot_style
                    }
                    { badge_pill }
                    { timer_node }
                }
            };
            {
                let mut drag_ctx: Context = current_context();
                let armed_down: Rc<Cell<bool>> = Rc::clone(&drag_armed_items);
                let active_down: Rc<Cell<bool>> = Rc::clone(&drag_active_items);
                let suppress_down: Rc<Cell<bool>> = Rc::clone(&suppress_items);
                let start_pt_down: Rc<Cell<(f32, f32)>> = Rc::clone(&drag_start_pt_items);
                let start_org_down: Rc<Cell<(f32, f32)>> = Rc::clone(&drag_start_origin_items);
                let h_down: SceneHandle = drag_ctx.get_scene().clone();
                drag_ctx.on_pointer_down(restore_btn, move |ev: &Event| {
                    if let EventKind::PointerDown(pt) = ev.get_kind() {
                        armed_down.set(true);
                        active_down.set(false);
                        suppress_down.set(false);
                        start_pt_down.set((pt.get_x(), pt.get_y()));
                        let vp_now: Size = vp_sig.get_untracked();
                        let safe_now: SafeAreaInsets = safe_sig.get_untracked();
                        let origin: (f32, f32) = h_down
                            .with_read(
                                |tree: &SceneTree| {
                                    tree.node_screen_bounds(pill)
                                        .map(|r: Rect| (r.get_x(), r.get_y()))
                                },
                                None,
                            )
                            .or_else(|| pos_sig.get_untracked())
                            .unwrap_or_else(|| {
                                let (def_top, def_right): (f32, f32) =
                                    compute_voice_call_mini_anchor(vp_now, safe_now);
                                (
                                    (vp_now.get_width() - def_right - VCALL_MINI_FALLBACK_W_PX)
                                        .max(0.0),
                                    def_top,
                                )
                            });
                        start_org_down.set(origin);
                    }
                });
                let armed_move: Rc<Cell<bool>> = Rc::clone(&drag_armed_items);
                let active_move: Rc<Cell<bool>> = Rc::clone(&drag_active_items);
                let suppress_move: Rc<Cell<bool>> = Rc::clone(&suppress_items);
                let start_pt_move: Rc<Cell<(f32, f32)>> = Rc::clone(&drag_start_pt_items);
                let start_org_move: Rc<Cell<(f32, f32)>> = Rc::clone(&drag_start_origin_items);
                let h_move: SceneHandle = drag_ctx.get_scene().clone();
                drag_ctx.on_pointer_move(restore_btn, move |ev: &Event| {
                    if !armed_move.get() {
                        return;
                    }
                    if let EventKind::PointerMove(pt) = ev.get_kind() {
                        let (sx, sy): (f32, f32) = start_pt_move.get();
                        let dx: f32 = pt.get_x() - sx;
                        let dy: f32 = pt.get_y() - sy;
                        let dist: f32 = (dx * dx + dy * dy).sqrt();
                        if !active_move.get() {
                            if dist < VCALL_MINI_DRAG_THRESHOLD_PX {
                                return;
                            }
                            active_move.set(true);
                            suppress_move.set(true);
                        }
                        let (ox, oy): (f32, f32) = start_org_move.get();
                        let vp_now: Size = vp_sig.get_untracked();
                        let safe_now: SafeAreaInsets = safe_sig.get_untracked();
                        let pill_sz: Size = h_move.with_read(
                            |tree: &SceneTree| {
                                tree.node_screen_bounds(pill)
                                    .map(|r: Rect| Size::new(r.get_width(), r.get_height()))
                                    .unwrap_or_else(|| {
                                        Size::new(
                                            VCALL_MINI_FALLBACK_W_PX,
                                            VCALL_MINI_FALLBACK_H_PX,
                                        )
                                    })
                            },
                            Size::new(VCALL_MINI_FALLBACK_W_PX, VCALL_MINI_FALLBACK_H_PX),
                        );
                        let next_pos: (f32, f32) =
                            clamp_mini_pill_position((ox + dx, oy + dy), vp_now, safe_now, pill_sz);
                        let _: bool = pos_sig.set_if_changed(Some(next_pos));
                        h_move.with_write(
                            |tree: &mut SceneTree| {
                                if let Some(node) = tree.get_node_mut(pill) {
                                    let layout: &mut LayoutStyle =
                                        node.get_mut_style().get_mut_layout();
                                    let _: &mut LayoutStyle = layout
                                        .set_left(Some(next_pos.0))
                                        .set_top(Some(next_pos.1))
                                        .set_right(None);
                                    tree.mark_dirty(pill, DIRTY_LAYOUT | DIRTY_PAINT);
                                }
                            },
                            (),
                        );
                    }
                });
                let armed_up: Rc<Cell<bool>> = Rc::clone(&drag_armed_items);
                let active_up: Rc<Cell<bool>> = Rc::clone(&drag_active_items);
                let suppress_up: Rc<Cell<bool>> = Rc::clone(&suppress_items);
                let start_pt_up: Rc<Cell<(f32, f32)>> = Rc::clone(&drag_start_pt_items);
                let start_org_up: Rc<Cell<(f32, f32)>> = Rc::clone(&drag_start_origin_items);
                let h_up: SceneHandle = drag_ctx.get_scene().clone();
                drag_ctx.on_pointer_up(restore_btn, move |ev: &Event| {
                    let was_armed: bool = armed_up.replace(false);
                    let was_dragging: bool = active_up.replace(false);
                    if !was_armed {
                        return;
                    }
                    if let EventKind::PointerUp(pt) = ev.get_kind() {
                        let (sx, sy): (f32, f32) = start_pt_up.get();
                        let dx: f32 = pt.get_x() - sx;
                        let dy: f32 = pt.get_y() - sy;
                        let dist: f32 = (dx * dx + dy * dy).sqrt();
                        if was_dragging || dist >= VCALL_MINI_DRAG_THRESHOLD_PX {
                            suppress_up.set(true);
                            let (ox, oy): (f32, f32) = start_org_up.get();
                            let vp_now: Size = vp_sig.get_untracked();
                            let safe_now: SafeAreaInsets = safe_sig.get_untracked();
                            let pill_sz: Size = h_up.with_read(
                                |tree: &SceneTree| {
                                    tree.node_screen_bounds(pill)
                                        .map(|r: Rect| Size::new(r.get_width(), r.get_height()))
                                        .unwrap_or_else(|| {
                                            Size::new(
                                                VCALL_MINI_FALLBACK_W_PX,
                                                VCALL_MINI_FALLBACK_H_PX,
                                            )
                                        })
                                },
                                Size::new(VCALL_MINI_FALLBACK_W_PX, VCALL_MINI_FALLBACK_H_PX),
                            );
                            let final_pos: (f32, f32) = clamp_mini_pill_position(
                                (ox + dx, oy + dy),
                                vp_now,
                                safe_now,
                                pill_sz,
                            );
                            let _: bool = pos_sig.set_if_changed(Some(final_pos));
                        }
                    }
                });
            }
            let tid_mute_draw: String = thread_id.clone();
            let tid_mute_click: String = thread_id.clone();
            let st_mute: AgentClientState = st_items.clone();
            let (mini_mute_btn, mini_mute_canvas): (NodeId, NodeId) = mount_stable_circle_btn(
                VCALL_A11Y_MINI_MUTE,
                (VCALL_MINI_BTN_PX, VCALL_MINI_ICON_PX),
                (false, init_muted),
                cur_tok,
                move |bounds: Rect, dl: &mut DisplayList| {
                    let lp: ThemePalette = live_tokens_untracked(init_tok).get_palette();
                    let muted_now: bool = sessions_sig
                        .try_with_ref_untracked(|list: &Vec<VoiceCallSessionSummary>| {
                            list.iter().any(|s: &VoiceCallSessionSummary| {
                                s.get_thread_id() == &tid_mute_draw && s.get_muted()
                            })
                        })
                        .unwrap_or(false);
                    let icon_key: &'static str = if muted_now {
                        ICON_KEY_MIC_OFF
                    } else {
                        ICON_KEY_VOICE
                    };
                    let mapped: Color = resolve_circle_btn_icon_color(lp, (false, muted_now));
                    draw_exquisite_icon_by_key(icon_key, bounds, dl, mapped);
                },
                move |_: &Event| {
                    st_mute.toggle_voice_call_mute_for_thread(&tid_mute_click);
                },
            );
            let tid_end_click: String = thread_id.clone();
            let st_end: AgentClientState = st_items.clone();
            let (mini_end_btn, mini_end_canvas): (NodeId, NodeId) = mount_stable_circle_btn(
                VCALL_A11Y_MINI_END,
                (VCALL_MINI_BTN_PX, VCALL_MINI_ICON_PX),
                (true, false),
                cur_tok,
                move |bounds: Rect, dl: &mut DisplayList| {
                    let lp: ThemePalette = live_tokens_untracked(cur_tok).get_palette();
                    draw_exquisite_icon_by_key(
                        ICON_KEY_PHONE_OFF,
                        bounds,
                        dl,
                        lp.get_destructive_foreground(),
                    );
                },
                move |_: &Event| {
                    st_end.end_voice_call_for_thread(&tid_end_click);
                },
            );
            let item_pill_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Space::Gap(Length::Number(6.0))
                Space::Padding(Edges::new(5.0, 8.0, 5.0, 6.0))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(pal.get_card())
                Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                Paint::Shadow(geo.get_shadow_lg())
            };
            let item_row: NodeId = view! {
                row {
                    style: item_pill_style
                    { restore_btn }
                    { mini_mute_btn }
                    { mini_end_btn }
                }
            };
            let handle_item: SceneHandle = item_ctx.get_scene().clone();
            let handle_item_theme: SceneHandle = item_ctx.get_scene().clone();
            let prev_timer: RefCell<String> = RefCell::new(init_timer);
            let prev_title: RefCell<String> = RefCell::new(init_title);
            let prev_muted: Cell<bool> = Cell::new(init_muted);
            let prev_item_theme: Cell<ThemeKey> = Cell::new(cur_tok.key());
            let tid_watch: String = thread_id.clone();
            let tid_theme_watch: String = thread_id;
            let (item_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                let _: Effect = Effect::new(move || {
                    let item: Option<(String, String, bool)> =
                        sessions_sig.with_ref(|list: &Vec<VoiceCallSessionSummary>| {
                            let session: &VoiceCallSessionSummary =
                                list.iter().find(|s: &&VoiceCallSessionSummary| {
                                    s.get_thread_id() == &tid_watch
                                })?;
                            Some((
                                format_voice_call_elapsed(session.get_elapsed_secs()),
                                format_session_badge_label(session.get_thread_title()),
                                session.get_muted(),
                            ))
                        });
                    let Some((next_timer, next_title, muted_val)) = item else {
                        return;
                    };
                    let timer_changed: bool = prev_timer.borrow().as_str() != next_timer;
                    if timer_changed {
                        let _: String = prev_timer.replace(next_timer.clone());
                    }
                    let title_changed: bool = prev_title.borrow().as_str() != next_title;
                    if title_changed {
                        let _: String = prev_title.replace(next_title.clone());
                    }
                    let mute_changed: bool = prev_muted.replace(muted_val) != muted_val;
                    if !timer_changed && !title_changed && !mute_changed {
                        return;
                    }
                    let live_tok: ThemeTokens = live_tokens_untracked(init_tok);
                    handle_item.with_write(
                        |tree: &mut SceneTree| {
                            if timer_changed {
                                tree.set_text(timer_node, next_timer);
                            }
                            if title_changed {
                                tree.set_text(badge_text_node, next_title);
                            }
                            if mute_changed {
                                apply_circle_btn_theme(
                                    tree,
                                    mini_mute_btn,
                                    mini_mute_canvas,
                                    live_tok,
                                    (false, muted_val),
                                );
                            }
                        },
                        (),
                    );
                });
                Effect::new(move || {
                    let live_tok: ThemeTokens = use_live_tokens(init_tok);
                    if prev_item_theme.replace(live_tok.key()) == live_tok.key() {
                        return;
                    }
                    let lp: ThemePalette = live_tok.get_palette();
                    let lg: ThemeGeometry = live_tok.get_geometry();
                    let muted_now: bool = sessions_sig
                        .try_with_ref_untracked(|list: &Vec<VoiceCallSessionSummary>| {
                            list.iter().any(|s: &VoiceCallSessionSummary| {
                                s.get_thread_id() == &tid_theme_watch && s.get_muted()
                            })
                        })
                        .unwrap_or(false);
                    handle_item_theme.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(node) = tree.get_node_mut(item_row) {
                                let _: &mut PaintStyle = node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(lp.get_card()))
                                    .set_border(Border::new(
                                        lg.get_border_width(),
                                        lp.get_border(),
                                    ));
                                tree.mark_dirty(item_row, DIRTY_PAINT);
                            }
                            if let Some(node) = tree.get_node_mut(badge_pill) {
                                let _: &mut PaintStyle = node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(lp.get_accent()));
                                tree.mark_dirty(badge_pill, DIRTY_PAINT);
                            }
                            if let Some(node) = tree.get_node_mut(badge_text_node) {
                                let _: &mut TextStyle = node
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_color(lp.get_foreground());
                                tree.mark_dirty(badge_text_node, DIRTY_PAINT);
                            }
                            if let Some(node) = tree.get_node_mut(timer_node) {
                                let _: &mut TextStyle = node
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_color(lp.get_foreground());
                                tree.mark_dirty(timer_node, DIRTY_PAINT);
                            }
                            apply_circle_btn_theme(
                                tree,
                                mini_mute_btn,
                                mini_mute_canvas,
                                live_tok,
                                (false, muted_now),
                            );
                            apply_circle_btn_theme(
                                tree,
                                mini_end_btn,
                                mini_end_canvas,
                                live_tok,
                                (true, false),
                            );
                        },
                        (),
                    );
                })
            });
            item_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    mark_theme_owned(
                        tree,
                        &[
                            item_row,
                            restore_btn,
                            mini_logo,
                            badge_pill,
                            badge_text_node,
                            timer_node,
                            mini_mute_btn,
                            mini_mute_canvas,
                            mini_end_btn,
                            mini_end_canvas,
                        ],
                    );
                    tree.attach_scope(item_row, item_scope);
                },
                (),
            );
            item_row
        },
    );
    let armed_down: Rc<Cell<bool>> = Rc::clone(&drag_armed);
    let active_down: Rc<Cell<bool>> = Rc::clone(&drag_active);
    let suppress_down: Rc<Cell<bool>> = Rc::clone(&suppress_restore_click);
    let start_pt_down: Rc<Cell<(f32, f32)>> = Rc::clone(&drag_start_pt);
    let start_org_down: Rc<Cell<(f32, f32)>> = Rc::clone(&drag_start_origin);
    let h_down: SceneHandle = ctx.get_scene().clone();
    ctx.on_pointer_down(pill, move |ev: &Event| {
        if let EventKind::PointerDown(pt) = ev.get_kind() {
            armed_down.set(true);
            active_down.set(false);
            suppress_down.set(false);
            start_pt_down.set((pt.get_x(), pt.get_y()));
            let vp_now: Size = vp_sig.get_untracked();
            let safe_now: SafeAreaInsets = safe_sig.get_untracked();
            let origin: (f32, f32) = h_down
                .with_read(
                    |tree: &SceneTree| {
                        tree.node_screen_bounds(pill)
                            .map(|r: Rect| (r.get_x(), r.get_y()))
                    },
                    None,
                )
                .or_else(|| pos_sig.get_untracked())
                .unwrap_or_else(|| {
                    let (def_top, def_right): (f32, f32) =
                        compute_voice_call_mini_anchor(vp_now, safe_now);
                    (
                        (vp_now.get_width() - def_right - VCALL_MINI_FALLBACK_W_PX).max(0.0),
                        def_top,
                    )
                });
            start_org_down.set(origin);
        }
    });
    let armed_move: Rc<Cell<bool>> = Rc::clone(&drag_armed);
    let active_move: Rc<Cell<bool>> = Rc::clone(&drag_active);
    let suppress_move: Rc<Cell<bool>> = Rc::clone(&suppress_restore_click);
    let start_pt_move: Rc<Cell<(f32, f32)>> = Rc::clone(&drag_start_pt);
    let start_org_move: Rc<Cell<(f32, f32)>> = Rc::clone(&drag_start_origin);
    let h_move: SceneHandle = ctx.get_scene().clone();
    ctx.on_pointer_move(pill, move |ev: &Event| {
        if !armed_move.get() {
            return;
        }
        if let EventKind::PointerMove(pt) = ev.get_kind() {
            let (sx, sy): (f32, f32) = start_pt_move.get();
            let dx: f32 = pt.get_x() - sx;
            let dy: f32 = pt.get_y() - sy;
            let dist: f32 = (dx * dx + dy * dy).sqrt();
            if !active_move.get() {
                if dist < VCALL_MINI_DRAG_THRESHOLD_PX {
                    return;
                }
                active_move.set(true);
                suppress_move.set(true);
            }
            let (ox, oy): (f32, f32) = start_org_move.get();
            let vp_now: Size = vp_sig.get_untracked();
            let safe_now: SafeAreaInsets = safe_sig.get_untracked();
            let pill_sz: Size = h_move.with_read(
                |tree: &SceneTree| {
                    tree.node_screen_bounds(pill)
                        .map(|r: Rect| Size::new(r.get_width(), r.get_height()))
                        .unwrap_or_else(|| {
                            Size::new(VCALL_MINI_FALLBACK_W_PX, VCALL_MINI_FALLBACK_H_PX)
                        })
                },
                Size::new(VCALL_MINI_FALLBACK_W_PX, VCALL_MINI_FALLBACK_H_PX),
            );
            let next_pos: (f32, f32) =
                clamp_mini_pill_position((ox + dx, oy + dy), vp_now, safe_now, pill_sz);
            let _: bool = pos_sig.set_if_changed(Some(next_pos));
            h_move.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(pill) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        let _: &mut LayoutStyle = layout
                            .set_left(Some(next_pos.0))
                            .set_top(Some(next_pos.1))
                            .set_right(None);
                        tree.mark_dirty(pill, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        }
    });
    let armed_up: Rc<Cell<bool>> = drag_armed;
    let active_up: Rc<Cell<bool>> = drag_active;
    let suppress_up: Rc<Cell<bool>> = suppress_restore_click;
    let start_pt_up: Rc<Cell<(f32, f32)>> = drag_start_pt;
    let start_org_up: Rc<Cell<(f32, f32)>> = drag_start_origin;
    let h_up: SceneHandle = ctx.get_scene().clone();
    ctx.on_pointer_up(pill, move |ev: &Event| {
        let was_armed: bool = armed_up.replace(false);
        let was_dragging: bool = active_up.replace(false);
        if !was_armed {
            return;
        }
        if let EventKind::PointerUp(pt) = ev.get_kind() {
            let (sx, sy): (f32, f32) = start_pt_up.get();
            let dx: f32 = pt.get_x() - sx;
            let dy: f32 = pt.get_y() - sy;
            let dist: f32 = (dx * dx + dy * dy).sqrt();
            if was_dragging || dist >= VCALL_MINI_DRAG_THRESHOLD_PX {
                suppress_up.set(true);
                let (ox, oy): (f32, f32) = start_org_up.get();
                let vp_now: Size = vp_sig.get_untracked();
                let safe_now: SafeAreaInsets = safe_sig.get_untracked();
                let pill_sz: Size = h_up.with_read(
                    |tree: &SceneTree| {
                        tree.node_screen_bounds(pill)
                            .map(|r: Rect| Size::new(r.get_width(), r.get_height()))
                            .unwrap_or_else(|| {
                                Size::new(VCALL_MINI_FALLBACK_W_PX, VCALL_MINI_FALLBACK_H_PX)
                            })
                    },
                    Size::new(VCALL_MINI_FALLBACK_W_PX, VCALL_MINI_FALLBACK_H_PX),
                );
                let final_pos: (f32, f32) =
                    clamp_mini_pill_position((ox + dx, oy + dy), vp_now, safe_now, pill_sz);
                let _: bool = pos_sig.set_if_changed(Some(final_pos));
            }
        }
    });
    let handle_vis: SceneHandle = ctx.get_scene().clone();
    let handle_anchor: SceneHandle = ctx.get_scene().clone();
    let prev_vis: Cell<bool> = Cell::new(init_visible);
    let (pill_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let next_ids: Vec<String> = sessions_sig.with_ref(minimized_ids);
            let show: bool = !next_ids.is_empty();
            let _: bool = minimized_ids_sig.set_if_changed(next_ids);
            if prev_vis.replace(show) == show {
                return;
            }
            handle_vis.with_write(
                |tree: &mut SceneTree| {
                    if show {
                        if let Some(node) = tree.get_node_mut(pill) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_pointer_events(PointerEvents::Auto);
                        }
                        animate_reveal_section(tree, pill, is_reduced_motion());
                    } else {
                        if let Some(node) = tree.get_node_mut(pill) {
                            let _: &mut PaintStyle = node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_pointer_events(PointerEvents::None);
                        }
                        animate_reveal_exit(tree, pill, is_reduced_motion());
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let vp_now: Size = vp_sig.get();
            let safe_now: SafeAreaInsets = safe_sig.get();
            let custom_pos: Option<(f32, f32)> = pos_sig.get();
            let (next_top, next_right): (f32, f32) =
                compute_voice_call_mini_anchor(vp_now, safe_now);
            handle_anchor.with_write(
                |tree: &mut SceneTree| {
                    let pill_sz: Size = tree
                        .node_screen_bounds(pill)
                        .map(|r: Rect| Size::new(r.get_width(), r.get_height()))
                        .unwrap_or_else(|| {
                            Size::new(VCALL_MINI_FALLBACK_W_PX, VCALL_MINI_FALLBACK_H_PX)
                        });
                    if let Some(node) = tree.get_node_mut(pill) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        if let Some(pos) = custom_pos {
                            let clamped: (f32, f32) =
                                clamp_mini_pill_position(pos, vp_now, safe_now, pill_sz);
                            let _: &mut LayoutStyle = layout
                                .set_left(Some(clamped.0))
                                .set_top(Some(clamped.1))
                                .set_right(None);
                        } else {
                            let _: &mut LayoutStyle = layout
                                .set_left(None)
                                .set_top(Some(next_top))
                                .set_right(Some(next_right));
                        }
                        tree.mark_dirty(pill, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(pill, pill_scope);
        },
        (),
    );
    pill
}

/// Truncates a conversation title into a compact floating pill session badge label.
///
/// # Arguments
///
/// - `&str` - Conversation title.
///
/// # Returns
///
/// - `String` - Compact label for the active call.
#[must_use]
fn format_session_badge_label(raw: &str) -> String {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return VCALL_SESSION_FALLBACK.to_string();
    }
    let mut chars: Chars<'_> = trimmed.chars();
    let prefix: String = chars.by_ref().take(12).collect();
    if chars.next().is_some() {
        format!("{prefix}…")
    } else {
        prefix
    }
}
