use super::*;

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
fn format_voice_call_elapsed(elapsed_secs: u64) -> String {
    let mins: u64 = elapsed_secs / 60;
    let secs: u64 = elapsed_secs % 60;
    format!("{mins:02}:{secs:02}")
}

/// Returns whether the active voice call state should route the right circular action button to barge-in interruption rather than speech flush.
///
/// # Arguments
///
/// - `VoiceCallState` - Current voice call lifecycle state.
///
/// # Returns
///
/// - `bool` - `true` during `Speaking` or `Thinking` states.
#[must_use]
fn is_voice_call_interruptible(state: VoiceCallState) -> bool {
    matches!(state, VoiceCallState::Speaking | VoiceCallState::Thinking)
}

/// Computes the 8-bit RGB chroma spread (`max(r, g, b) - min(r, g, b)`) of a theme color.
///
/// # Arguments
///
/// - `Color` - Color to inspect.
///
/// # Returns
///
/// - `u8` - Chroma spread in `[0, 255]`.
#[must_use]
fn color_chroma_spread(color: Color) -> u8 {
    let r: u8 = color.get_red();
    let g: u8 = color.get_green();
    let b: u8 = color.get_blue();
    r.max(g).max(b).saturating_sub(r.min(g).min(b))
}

/// Resolves a harmonious multi-hue orb palette strictly from [`ThemePalette`] without hardcoded hex literals.
///
/// # Arguments
///
/// - `VoiceCallState` - Current voice call lifecycle state.
/// - `ThemePalette` - Active live theme palette.
///
/// # Returns
///
/// - `((Color, Color, Color), (Color, Color, Color), bool)` - Nested tuples `((core_deep, core_bright, glow_col), (wave_a, wave_b, spec_col), is_dark_bg)`.
#[must_use]
fn resolve_orb_hues(
    state: VoiceCallState,
    pal: ThemePalette,
) -> ((Color, Color, Color), (Color, Color, Color), bool) {
    let is_dark: bool = pal.get_background().relative_luminance() < 0.25;
    let primary: Color = pal.get_primary();
    let success: Color = pal.get_success();
    let warning: Color = pal.get_warning();
    let destructive: Color = pal.get_destructive();
    let media: Color = pal.get_media_surface();
    let card: Color = pal.get_card();
    let muted: Color = pal.get_muted();
    let muted_fg: Color = pal.get_muted_foreground();
    let accent: Color = pal.get_accent();
    let fg: Color = pal.get_foreground();
    let primary_chromatic: bool = color_chroma_spread(primary) >= VCALL_ORB_CHROMA_THRESHOLD;
    let spec_col: Color = if is_dark { fg } else { card };
    let (core_deep, core_bright, glow_col, wave_a, wave_b): (Color, Color, Color, Color, Color) =
        match state {
            VoiceCallState::Listening | VoiceCallState::Connecting => {
                if primary_chromatic {
                    let deep: Color = primary.lerp(media, if is_dark { 0.42 } else { 0.24 });
                    let bright: Color = primary.lerp(spec_col, if is_dark { 0.22 } else { 0.16 });
                    let wa: Color = primary.lerp(success, 0.38);
                    let wb: Color = primary.lerp(pal.get_ring(), 0.50);
                    (deep, bright, primary, wa, wb)
                } else {
                    let deep: Color = media.lerp(success, if is_dark { 0.34 } else { 0.44 });
                    let bright: Color = success.lerp(primary, if is_dark { 0.36 } else { 0.18 });
                    let glow: Color = success.lerp(primary, if is_dark { 0.28 } else { 0.16 });
                    let wa: Color = success.lerp(spec_col, if is_dark { 0.22 } else { 0.14 });
                    let wb: Color = media.lerp(fg, if is_dark { 0.50 } else { 0.32 });
                    (deep, bright, glow, wa, wb)
                }
            }
            VoiceCallState::Speaking => {
                if primary_chromatic {
                    let deep: Color = primary.lerp(media, if is_dark { 0.30 } else { 0.18 });
                    let bright: Color = primary.lerp(success, 0.46);
                    let glow: Color = primary.lerp(success, 0.32);
                    let wa: Color = success.lerp(primary, 0.42);
                    let wb: Color = warning.lerp(primary, 0.56);
                    (deep, bright, glow, wa, wb)
                } else {
                    let deep: Color = media.lerp(success, 0.48);
                    let bright: Color = success.lerp(warning, 0.26);
                    let wa: Color = success;
                    let wb: Color = warning.lerp(success, 0.50);
                    (deep, bright, success, wa, wb)
                }
            }
            VoiceCallState::Transcribing | VoiceCallState::Thinking => {
                let deep: Color = warning.lerp(media, if is_dark { 0.42 } else { 0.22 });
                let bright: Color = warning.lerp(spec_col, if is_dark { 0.20 } else { 0.14 });
                let wb: Color = warning.lerp(destructive, 0.34);
                (deep, bright, warning, warning, wb)
            }
            VoiceCallState::Error => {
                let deep: Color = destructive.lerp(media, if is_dark { 0.40 } else { 0.20 });
                let bright: Color = destructive.lerp(warning, 0.26);
                let wb: Color = destructive.lerp(warning, 0.42);
                (deep, bright, destructive, destructive, wb)
            }
            VoiceCallState::Muted | VoiceCallState::Inactive => {
                let deep: Color = muted.lerp(media, if is_dark { 0.38 } else { 0.16 });
                let bright: Color = muted_fg.lerp(card, if is_dark { 0.32 } else { 0.40 });
                let wb: Color = accent.lerp(muted_fg, 0.48);
                (deep, bright, muted_fg, muted_fg, wb)
            }
        };
    (
        (core_deep, core_bright, glow_col),
        (wave_a, wave_b, spec_col),
        is_dark,
    )
}

/// Computes the monotonic animation phase increment per snapshot tick for smooth organic fluid motion.
///
/// # Arguments
///
/// - `VoiceCallState` - Current voice call lifecycle state.
/// - `f32` - Normalized scalar voice energy (`0.0..=1.0`).
/// - `bool` - Whether reduced-motion mode is enabled.
///
/// # Returns
///
/// - `f32` - Phase advance in radians.
#[must_use]
fn voice_orb_phase_step(state: VoiceCallState, energy: f32, reduced_motion: bool) -> f32 {
    if reduced_motion {
        return 0.0;
    }
    let clamped: f32 = energy.clamp(0.0, 1.0);
    match state {
        VoiceCallState::Speaking => 0.064 + clamped * 0.056,
        VoiceCallState::Thinking | VoiceCallState::Transcribing => 0.052 + clamped * 0.032,
        VoiceCallState::Listening | VoiceCallState::Connecting => 0.034 + clamped * 0.048,
        VoiceCallState::Error => 0.028,
        VoiceCallState::Muted | VoiceCallState::Inactive => 0.012,
    }
}

/// Samples the normalized audio spectrum bar energy smoothly at a fractional angular position around the orb perimeter.
///
/// # Arguments
///
/// - `&[f32]` - Normalized waveform spectrum bars (`0.0..=1.0`).
/// - `f32` - Normalized angular fraction in `[0.0, 1.0)`.
///
/// # Returns
///
/// - `f32` - Linearly interpolated energy value in `[0.0, 1.0]`.
#[must_use]
fn sample_orb_spectrum(bars: &[f32], unit_angle: f32) -> f32 {
    if bars.is_empty() {
        return 0.0;
    }
    let count: usize = bars.len();
    let scaled: f32 = unit_angle.rem_euclid(1.0) * (count as f32);
    let idx0: usize = (scaled.floor() as usize) % count;
    let idx1: usize = (idx0 + 1) % count;
    let frac: f32 = scaled - scaled.floor();
    let v0: f32 = bars[idx0].clamp(0.0, 1.0);
    let v1: f32 = bars[idx1].clamp(0.0, 1.0);
    v0 + (v1 - v0) * frac
}

/// Paints a single closed multi-lobe organic harmonic fluid wave layer using a zero-allocation stack vertex ring.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target GPU display list.
/// - `Point` - Orb center coordinate in logical pixels.
/// - `(f32, f32, f32)` - Tuple of `(base_radius, max_radius, wave_amplitude)`.
/// - `(f32, f32, f32)` - Tuple of `(phase_rad, primary_lobes, secondary_lobes)`.
/// - `(&[f32], f32)` - Spectrum bars and per-bar radial boost in logical pixels.
/// - `(Color, Color, f32)` - Tuple of `(fill_color, contour_stroke_color, stroke_width_px)`.
fn draw_harmonic_fluid_layer(
    dl: &mut DisplayList,
    center: Point,
    radii: (f32, f32, f32),
    harmonics: (f32, f32, f32),
    spectrum: (&[f32], f32),
    paint: (Color, Color, f32),
) {
    let (base_r, max_r, amp): (f32, f32, f32) = radii;
    let (phase, lobe_a, lobe_b): (f32, f32, f32) = harmonics;
    let (bars, bar_boost): (&[f32], f32) = spectrum;
    let (fill_col, stroke_col, stroke_w): (Color, Color, f32) = paint;
    let cx: f32 = center.get_x();
    let cy: f32 = center.get_y();
    let mut ring: [Point; VCALL_ORB_WAVE_SEGMENTS] = [center; VCALL_ORB_WAVE_SEGMENTS];
    let inv_seg: f32 = 1.0 / (VCALL_ORB_WAVE_SEGMENTS as f32);
    for (idx, slot) in ring.iter_mut().enumerate() {
        let frac: f32 = (idx as f32) * inv_seg;
        let theta: f32 = frac * VCALL_TAU;
        let wave_a: f32 = (lobe_a * theta + phase).sin();
        let wave_b: f32 = (lobe_b * theta - 1.3 * phase).cos() * 0.58;
        let wave_c: f32 = (2.0 * theta + 0.65 * phase).sin() * 0.32;
        let bar_e: f32 = sample_orb_spectrum(bars, frac);
        let radius: f32 = (base_r + (wave_a + wave_b + wave_c) * amp + bar_e * bar_boost)
            .clamp(base_r * 0.72, max_r);
        *slot = Point::new(cx + radius * theta.cos(), cy + radius * theta.sin());
    }
    for idx in 0..VCALL_ORB_WAVE_SEGMENTS {
        let next_idx: usize = (idx + 1) % VCALL_ORB_WAVE_SEGMENTS;
        dl.push(DrawCommand::Triangle {
            p0: center,
            p1: ring[idx],
            p2: ring[next_idx],
            color: fill_col,
        });
    }
    for idx in 0..VCALL_ORB_WAVE_SEGMENTS {
        let next_idx: usize = (idx + 1) % VCALL_ORB_WAVE_SEGMENTS;
        dl.push(DrawCommand::Line {
            from: ring[idx],
            to: ring[next_idx],
            color: stroke_col,
            width: stroke_w,
        });
    }
}

/// Paints a soft multi-step feathered radial caustic or specular highlight disc with smooth alpha falloff.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target GPU display list.
/// - `Point` - Center of the soft highlight pool.
/// - `f32` - Outer radius in logical pixels.
/// - `Color` - Base tint color (alpha channel overridden per feathered step).
/// - `(usize, f32)` - Tuple of `(step_count, peak_step_alpha)`.
fn draw_feathered_disc(
    dl: &mut DisplayList,
    center: Point,
    radius: f32,
    tint: Color,
    feather: (usize, f32),
) {
    let (steps, peak_alpha): (usize, f32) = feather;
    if steps == 0 || radius <= 0.5 {
        return;
    }
    let denom: f32 = (steps.saturating_sub(1)).max(1) as f32;
    for step in 0..steps {
        let t: f32 = (step as f32) / denom;
        let cur_r: f32 = radius * (1.0 - t * 0.68);
        let alpha_u8: u8 = ((t * t * peak_alpha + 2.0).clamp(1.0, 255.0)) as u8;
        dl.push(DrawCommand::Circle {
            center,
            radius: cur_r,
            color: tint.with_alpha(alpha_u8),
        });
    }
}

/// Paints the Siri/ChatGPT-grade luminous fluid GPU Voice Orb with 14-layer feathered exponential atmospheric glow, 3 overlapping organic harmonic wave contours, translucent glass depth core, drifting internal caustics, and crisp glass rim specular highlight.
///
/// # Arguments
///
/// - `VoiceCallState` - Active call state controlling orb color semantics.
/// - `f32` - Normalized scalar audio RMS energy (`0.0..=1.0`).
/// - `&[f32]` - Normalized audio spectrum levels (`0.0..=1.0`).
/// - `(f32, bool)` - Tuple of `(animation_phase_rad, reduced_motion)`.
/// - `Rect` - Canvas bounds in logical pixels.
/// - `&mut DisplayList` - Target GPU display list.
/// - `ThemeTokens` - Base theme tokens remapped live on every paint.
fn draw_voice_call_orb(
    state: VoiceCallState,
    energy: f32,
    bars: &[f32],
    motion: (f32, bool),
    bounds: Rect,
    dl: &mut DisplayList,
    base_tok: ThemeTokens,
) {
    let (phase, reduced_motion): (f32, bool) = motion;
    let live_tok: ThemeTokens = live_tokens_untracked(base_tok);
    let pal: ThemePalette = live_tok.get_palette();
    let ((core_deep, core_bright, glow_col), (wave_a, wave_b, spec_col), is_dark): (
        (Color, Color, Color),
        (Color, Color, Color),
        bool,
    ) = resolve_orb_hues(state, pal);
    let avg_bar: f32 = if bars.is_empty() {
        0.0
    } else {
        bars.iter().copied().sum::<f32>() / (bars.len() as f32)
    };
    let eff_energy: f32 = if reduced_motion {
        0.16
    } else {
        energy.max(avg_bar).clamp(0.0, 1.0)
    };
    let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let center: Point = Point::new(cx, cy);
    let max_r: f32 = (bounds.get_width().min(bounds.get_height()) * 0.5 - 4.0).max(28.0);
    let breathe: f32 = if reduced_motion {
        0.0
    } else {
        (phase * 0.85).sin() * 0.028
    };
    let core_r: f32 = max_r * (0.43 + eff_energy * 0.065 + breathe);
    let halo_max_r: f32 = (core_r + max_r * (0.44 + eff_energy * 0.11)).min(max_r);
    let core_rect: Rect = Rect::new(cx - core_r, cy - core_r, core_r * 2.0, core_r * 2.0);
    let core_rad: CornerRadius = CornerRadius::all(core_r);
    dl.push(DrawCommand::BoxShadow {
        rect: core_rect,
        radius: core_rad,
        shadow: Shadow::new(
            0.0,
            0.0,
            core_r * 0.56,
            core_r * 0.06,
            glow_col.with_alpha(if is_dark { 54 } else { 38 }),
        ),
    });
    let glow_denom: f32 = (VCALL_ORB_GLOW_LAYERS.saturating_sub(1)).max(1) as f32;
    let peak_halo_alpha: f32 = if is_dark {
        16.0 + eff_energy * 7.0
    } else {
        12.0 + eff_energy * 6.0
    };
    for step in 0..VCALL_ORB_GLOW_LAYERS {
        let t: f32 = (step as f32) / glow_denom;
        let cur_r: f32 = halo_max_r - (halo_max_r - core_r * 0.94) * t;
        let step_col: Color = wave_b.lerp(glow_col, t);
        let alpha_u8: u8 = ((t * t * t * peak_halo_alpha + 1.5).clamp(1.0, 255.0)) as u8;
        dl.push(DrawCommand::Circle {
            center,
            radius: cur_r,
            color: step_col.with_alpha(alpha_u8),
        });
    }
    let rim_col: Color = core_bright.lerp(spec_col, 0.52);
    let wave_amp_base: f32 = max_r * (0.040 + eff_energy * 0.062);
    let bar_boost: f32 = max_r * (0.045 + eff_energy * 0.065);
    draw_harmonic_fluid_layer(
        dl,
        center,
        (core_r * 1.15, max_r, wave_amp_base * 1.18),
        (phase, 3.0, 5.0),
        (bars, bar_boost),
        (
            wave_b.with_alpha(if is_dark { 30 } else { 24 }),
            wave_b.with_alpha(if is_dark { 78 } else { 66 }),
            1.15,
        ),
    );
    draw_harmonic_fluid_layer(
        dl,
        center,
        (core_r * 1.07, max_r, wave_amp_base * 0.94),
        (-phase * 0.82 + 1.1, 4.0, 7.0),
        (bars, bar_boost * 0.82),
        (
            wave_a.with_alpha(if is_dark { 42 } else { 34 }),
            wave_a.with_alpha(if is_dark { 104 } else { 88 }),
            1.25,
        ),
    );
    draw_harmonic_fluid_layer(
        dl,
        center,
        (core_r * 1.01, max_r, wave_amp_base * 0.72),
        (phase * 1.24 + 2.3, 3.0, 6.0),
        (bars, bar_boost * 0.62),
        (
            core_bright.with_alpha(if is_dark { 50 } else { 42 }),
            rim_col.with_alpha(if is_dark { 126 } else { 110 }),
            1.35,
        ),
    );
    dl.push(DrawCommand::PushRoundedClip {
        rect: core_rect,
        radius: core_rad,
    });
    dl.push(DrawCommand::LinearGradientRect {
        rect: core_rect,
        gradient: LinearGradient::new(
            138.0,
            core_bright.with_alpha(if is_dark { 236 } else { 228 }),
            core_deep.with_alpha(if is_dark { 244 } else { 238 }),
        ),
        radius: core_rad,
    });
    let drift_a: Point = Point::new(
        cx + (phase * 0.72).cos() * core_r * 0.24,
        cy + (phase * 0.91).sin() * core_r * 0.22,
    );
    draw_feathered_disc(dl, drift_a, core_r * 0.68, wave_a, (5, 28.0));
    let drift_b: Point = Point::new(
        cx - (phase * 0.58).cos() * core_r * 0.26,
        cy + core_r * 0.24 + (phase * 0.76).sin() * core_r * 0.14,
    );
    draw_feathered_disc(dl, drift_b, core_r * 0.64, wave_b, (5, 24.0));
    let heart_col: Color = core_bright.lerp(spec_col, 0.46);
    draw_feathered_disc(
        dl,
        center,
        core_r * (0.48 + eff_energy * 0.14),
        heart_col,
        (5, 22.0 + eff_energy * 12.0),
    );
    let bounce_pt: Point = Point::new(cx + core_r * 0.26, cy + core_r * 0.30);
    let bounce_col: Color = wave_a.lerp(spec_col, 0.36);
    draw_feathered_disc(dl, bounce_pt, core_r * 0.52, bounce_col, (4, 18.0));
    let spec_pt: Point = Point::new(cx - core_r * 0.29, cy - core_r * 0.31);
    draw_feathered_disc(
        dl,
        spec_pt,
        core_r * 0.44,
        spec_col,
        (5, if is_dark { 28.0 } else { 36.0 }),
    );
    dl.push(DrawCommand::PopClip);
    dl.push(DrawCommand::FillRoundedRect {
        rect: core_rect,
        color: COLOR_TRANSPARENT,
        radius: core_rad,
        border: Border::new(
            VCALL_ORB_RIM_STROKE_PX,
            rim_col.with_alpha(if is_dark { 176 } else { 154 }),
        ),
    });
    let arc_start: f32 = -2.58;
    let arc_end: f32 = -1.78;
    let arc_r: f32 = core_r * 0.87;
    let arc_color: Color = spec_col.with_alpha(if is_dark { 96 } else { 118 });
    let arc_denom: f32 = VCALL_ORB_SPEC_ARC_STEPS as f32;
    for step in 0..VCALL_ORB_SPEC_ARC_STEPS {
        let t0: f32 = (step as f32) / arc_denom;
        let t1: f32 = ((step + 1) as f32) / arc_denom;
        let a0: f32 = arc_start + (arc_end - arc_start) * t0;
        let a1: f32 = arc_start + (arc_end - arc_start) * t1;
        dl.push(DrawCommand::Line {
            from: Point::new(cx + arc_r * a0.cos(), cy + arc_r * a0.sin()),
            to: Point::new(cx + arc_r * a1.cos(), cy + arc_r * a1.sin()),
            color: arc_color,
            width: 1.5,
        });
    }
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
        let bg: Color = pal.get_destructive();
        let tint_src: Color = if bg.relative_luminance() > 0.45 {
            pal.get_background()
        } else {
            pal.get_foreground()
        };
        let hover: Color = blend_over(tint_src.with_alpha(26), bg);
        (bg, hover, bg)
    } else if active {
        let bg: Color = pal.get_primary();
        let tint_src: Color = if bg.relative_luminance() > 0.45 {
            pal.get_background()
        } else {
            pal.get_foreground()
        };
        let hover: Color = blend_over(tint_src.with_alpha(24), bg);
        (bg, hover, bg)
    } else {
        let bg: Color = pal.get_card();
        let hover: Color = pal.get_muted();
        (bg, hover, pal.get_border())
    }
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
    let geo: ThemeGeometry = tokens.get_geometry();
    let (idle_bg, hover_bg, border_col): (Color, Color, Color) =
        resolve_circle_btn_colors(pal, emphasis);
    let border: Border = Border::new(geo.get_border_width(), border_col);
    let hover_paint: PaintStyle = style! {
        Background(hover_bg)
        Border::new(geo.get_border_width(), border_col)
        Radius(RADIUS_PILL)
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
    F: Fn(&UiEvent) + 'static,
{
    let (diameter_px, icon_px): (f32, f32) = metrics;
    let pal: ThemePalette = tokens.get_palette();
    let geo: ThemeGeometry = tokens.get_geometry();
    let (idle_bg, hover_bg, border_col): (Color, Color, Color) =
        resolve_circle_btn_colors(pal, emphasis);
    let icon_style: Style = style! {
        Width(Length::Px(icon_px))
        Height(Length::Px(icon_px))
        FlexShrink(0.0)
        PointerEvents::None
    };
    let icon_canvas: NodeId = view! {
        canvas {
            style: icon_style
            painter: paint_icon
        }
    };
    let btn_style: Style = style! {
        Width(Length::Px(diameter_px))
        Height(Length::Px(diameter_px))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::Center
        Background(idle_bg)
        Border::new(geo.get_border_width(), border_col)
        Radius(RADIUS_PILL)
        CursorIcon::Pointer
        FlexShrink(0.0)
    };
    let hover_paint: PaintStyle = style! {
        Background(hover_bg)
        Border::new(geo.get_border_width(), border_col)
        Radius(RADIUS_PILL)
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
    let hover_paint: PaintStyle = style! {
        Background(hover_bg)
        Border::new(geo.get_border_width(), border_col)
        Radius(RADIUS_PILL)
    }
    .get_paint();
    if let Some(node) = tree.get_node_mut(pill_btn) {
        let paint: &mut PaintStyle = node.get_mut_style().get_mut_paint();
        let _: &mut PaintStyle = paint.set_background(Some(bg));
        let _: &mut PaintStyle = paint.set_border(border);
        let _: &mut PaintStyle = paint.set_radius(CornerRadius::all(RADIUS_PILL));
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
    F: Fn(&UiEvent) + 'static,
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
        FontSize(12.5)
        FontWeight::Medium
        TextColor(fg)
        PointerEvents::None
    };
    let label_node: NodeId = view! {
        text {
            style: lbl_style
            { init_label }
        }
    };
    let mut pill_style: Style = style! {
        Width(Length::FitContent)
        Height(Length::Px(32.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::Center
        Padding(Edges::symmetric(0.0, 14.0))
        Background(bg)
        Border::new(geo.get_border_width(), border_col)
        Radius(RADIUS_PILL)
        CursorIcon::Pointer
        FlexShrink(0.0)
    };
    if !visible {
        let _: &mut LayoutStyle = pill_style.get_mut_layout().set_display(Display::None);
    }
    let hover_paint: PaintStyle = style! {
        Background(hover_bg)
        Border::new(geo.get_border_width(), border_col)
        Radius(RADIUS_PILL)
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

/// Mounts the radical minimalist full-screen edge-to-edge native phone Voice Call interface with 100% stable statically mounted control `NodeId`s and targeted 60Hz reactive updates: centered caller header (`Euv Agent` + `State · MM:SS`), luminous fluid GPU Voice Orb + borderless caption, persistent download pill, and 3 circular phone controls (`Mute`, `Hang Up`, `Interrupt`/`Send`).
///
/// # Arguments
///
/// - `Signal<VoiceCallSnapshot>` - Reactive live voice call snapshot driving orb, timer, state, and caption.
/// - `(FM, FF, FI)` - Tuple of `(on_toggle_mute, on_flush_utterance, on_interrupt)` callbacks.
/// - `(FE, FD)` - Tuple of `(on_end_call, on_download_models)` callbacks.
/// - `(FMode, FB, FC)` - Reserved tuning callbacks kept for API stability (`Turbo` + `Auto Barge-In` stay active under the hood).
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - Whether reduced-motion mode is enabled.
///
/// # Returns
///
/// - `NodeId` - Mounted full-screen Voice Call surface handle.
#[must_use]
pub fn mount_voice_call_overlay<FM, FF, FI, FE, FD, FMode, FB, FC>(
    snapshot_sig: Signal<VoiceCallSnapshot>,
    speech_actions: (FM, FF, FI),
    session_actions: (FE, FD),
    _tuning_actions: (FMode, FB, FC),
    tokens: ThemeTokens,
    reduced_motion: bool,
) -> NodeId
where
    FM: Fn(&UiEvent) + 'static,
    FF: Fn(&UiEvent) + 'static,
    FI: Fn(&UiEvent) + 'static,
    FE: Fn(&UiEvent) + 'static,
    FD: Fn(&UiEvent) + 'static,
    FMode: Fn(VoiceEndpointingMode) + 'static,
    FB: Fn(&UiEvent) + 'static,
    FC: Fn(&UiEvent) + 'static,
{
    let (on_mute_raw, on_flush_raw, on_interrupt_raw): (FM, FF, FI) = speech_actions;
    let (on_end_raw, on_download_raw): (FE, FD) = session_actions;
    let on_mute: Rc<FM> = Rc::new(on_mute_raw);
    let on_flush: Rc<FF> = Rc::new(on_flush_raw);
    let on_interrupt: Rc<FI> = Rc::new(on_interrupt_raw);
    let on_end: Rc<FE> = Rc::new(on_end_raw);
    let on_download: Rc<FD> = Rc::new(on_download_raw);
    let (safe_sig, _): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = use_window();
    let vp_sig: Signal<Size> = use_viewport_size();
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_vp: Size = vp_sig.get_untracked();
    let init_snap: VoiceCallSnapshot = snapshot_sig.get_untracked();
    let init_pal: ThemePalette = init_tok.get_palette();
    let init_state: VoiceCallState = init_snap.get_state();
    let init_short: bool = init_vp.get_height() <= VCALL_COMPACT_HEIGHT_BP_PX;
    let init_orb_edge: f32 = if init_short {
        VCALL_ORB_STAGE_COMPACT_PX
    } else {
        VCALL_ORB_STAGE_PX
    };
    let init_subtitle: String = format!(
        "{} · {}",
        init_state.display_label(),
        format_voice_call_elapsed(init_snap.get_elapsed_secs())
    );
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
    let init_interruptible: bool = is_voice_call_interruptible(init_state);
    let orb_phase: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
    let dl_clicked: Rc<Cell<bool>> = Rc::new(Cell::new(init_dl_busy));
    let compute_pad = |safe: SafeAreaInsets| -> Edges {
        Edges::new(
            safe.get_top().max(0.0) + SPACE_LG,
            safe.get_right().max(0.0) + SPACE_LG,
            safe.get_bottom().max(0.0) + SPACE_LG,
            safe.get_left().max(0.0) + SPACE_LG,
        )
    };
    let title_style: Style = style! {
        FontSize(22.0)
        FontWeight::SemiBold
        TextColor(init_pal.get_foreground())
        TextAlign::Center
    };
    let sub_style: Style = style! {
        FontFamily::Monospace
        FontSize(13.0)
        FontWeight::Medium
        TextColor(init_pal.get_muted_foreground())
        TextAlign::Center
    };
    let title_node: NodeId = view! {
        text {
            style: title_style
            { VCALL_TITLE }
        }
    };
    let subtitle_node: NodeId = view! {
        text {
            style: sub_style
            { init_subtitle.clone() }
        }
    };
    let top_zone_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Column
        AlignItems::Center
        Gap(6.0)
        FlexShrink(0.0)
    };
    let top_zone: NodeId = view! {
        column {
            style: top_zone_style
            { title_node }
            { subtitle_node }
        }
    };
    let orb_canvas_style: Style = style! {
        Width(Length::Px(init_orb_edge))
        Height(Length::Px(init_orb_edge))
        MaxWidth(Length::Percent(100.0))
        FlexShrink(0.0)
    };
    let orb_phase_paint: Rc<Cell<f32>> = Rc::clone(&orb_phase);
    let paint_orb = move |bounds: Rect, dl: &mut DisplayList| {
        let snap: VoiceCallSnapshot = snapshot_sig.get_untracked();
        draw_voice_call_orb(
            snap.get_state(),
            snap.get_energy_level(),
            snap.get_waveform_bars(),
            (orb_phase_paint.get(), reduced_motion),
            bounds,
            dl,
            init_tok,
        );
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
        Width(Length::Percent(100.0))
        MaxWidth(Length::Px(VCALL_CAPTION_MAX_WIDTH_PX))
        FontSize(14.5)
        LineHeight(1.45)
        TextColor(init_caption_col)
        TextAlign::Center
        TextOverflow::Wrap
    };
    let caption_node: NodeId = view! {
        text {
            style: caption_style
            { init_caption.clone() }
        }
    };
    let ctx: Context = current_context();
    let dl_label_slot: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let dl_label_click: Rc<Cell<Option<NodeId>>> = Rc::clone(&dl_label_slot);
    let dl_clicked_cb: Rc<Cell<bool>> = Rc::clone(&dl_clicked);
    let dl_scene_click: SceneHandle = ctx.get_scene().clone();
    let cb_download: Rc<FD> = Rc::clone(&on_download);
    let (download_btn, download_label_node): (NodeId, NodeId) = mount_stable_download_pill(
        init_tok,
        (!init_models_ready, init_dl_busy),
        move |ev: &UiEvent| {
            dl_clicked_cb.set(true);
            if let Some(lbl_id) = dl_label_click.get() {
                dl_scene_click.with_write(
                    |tree: &mut SceneTree| {
                        tree.set_text(lbl_id, VCALL_BTN_DOWNLOADING_MODELS.to_string());
                    },
                    (),
                );
            }
            cb_download(ev);
        },
    );
    dl_label_slot.set(Some(download_label_node));
    let center_zone_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinHeight(Length::Px(0.0))
        FlexDirection::Column
        AlignItems::Center
        JustifyContent::Center
        Gap(SPACE_MD)
        Padding(Edges::symmetric(SPACE_SM, 0.0))
    };
    let center_zone: NodeId = view! {
        column {
            style: center_zone_style
            { orb_canvas }
            { caption_node }
            { download_btn }
        }
    };
    let cb_mute: Rc<FM> = Rc::clone(&on_mute);
    let (mute_btn, mute_icon_canvas): (NodeId, NodeId) = mount_stable_circle_btn(
        VCALL_A11Y_MUTE,
        (VCALL_SIDE_BTN_PX, VCALL_SIDE_ICON_PX),
        (false, init_muted),
        init_tok,
        move |bounds: Rect, dl: &mut DisplayList| {
            let lp: ThemePalette = live_tokens_untracked(init_tok).get_palette();
            let is_muted_now: bool = snapshot_sig.get_untracked().get_muted();
            let (icon_key, mapped): (&'static str, Color) = if is_muted_now {
                (
                    ICON_KEY_MIC_OFF,
                    lp.readable_foreground_with(lp.get_primary_foreground(), lp.get_primary()),
                )
            } else {
                (
                    ICON_KEY_VOICE,
                    lp.readable_foreground_with(lp.get_foreground(), lp.get_card()),
                )
            };
            draw_exquisite_icon_by_key(icon_key, bounds, dl, mapped);
        },
        move |ev: &UiEvent| cb_mute(ev),
    );
    let cb_end: Rc<FE> = Rc::clone(&on_end);
    let (hangup_btn, hangup_icon_canvas): (NodeId, NodeId) = mount_stable_circle_btn(
        VCALL_A11Y_END_CALL,
        (VCALL_HANGUP_BTN_PX, VCALL_HANGUP_ICON_PX),
        (true, false),
        init_tok,
        move |bounds: Rect, dl: &mut DisplayList| {
            let lp: ThemePalette = live_tokens_untracked(init_tok).get_palette();
            let mapped: Color =
                lp.readable_foreground_with(lp.get_destructive_foreground(), lp.get_destructive());
            draw_exquisite_icon_by_key(ICON_KEY_PHONE_OFF, bounds, dl, mapped);
        },
        move |ev: &UiEvent| cb_end(ev),
    );
    let cb_int: Rc<FI> = Rc::clone(&on_interrupt);
    let cb_flush: Rc<FF> = Rc::clone(&on_flush);
    let init_right_a11y: &str = if init_interruptible {
        VCALL_A11Y_INTERRUPT
    } else {
        VCALL_A11Y_FLUSH
    };
    let (right_btn, right_icon_canvas): (NodeId, NodeId) = mount_stable_circle_btn(
        init_right_a11y,
        (VCALL_SIDE_BTN_PX, VCALL_SIDE_ICON_PX),
        (false, init_interruptible),
        init_tok,
        move |bounds: Rect, dl: &mut DisplayList| {
            let lp: ThemePalette = live_tokens_untracked(init_tok).get_palette();
            let state_now: VoiceCallState = snapshot_sig.get_untracked().get_state();
            let (icon_key, mapped): (&'static str, Color) =
                if is_voice_call_interruptible(state_now) {
                    (
                        ICON_KEY_VOLUME,
                        lp.readable_foreground_with(lp.get_primary_foreground(), lp.get_primary()),
                    )
                } else {
                    (
                        ICON_KEY_SEND,
                        lp.readable_foreground_with(lp.get_foreground(), lp.get_card()),
                    )
                };
            draw_exquisite_icon_by_key(icon_key, bounds, dl, mapped);
        },
        move |ev: &UiEvent| {
            let state_now: VoiceCallState = snapshot_sig.get_untracked().get_state();
            if is_voice_call_interruptible(state_now) {
                cb_int(ev);
            } else {
                cb_flush(ev);
            }
        },
    );
    let slot_style: Style = style! {
        Width(Length::Px(VCALL_HANGUP_BTN_PX))
        Height(Length::Px(VCALL_HANGUP_BTN_PX))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::Center
        FlexShrink(0.0)
    };
    let bottom_dock_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexDirection::Row
        AlignItems::Center
        JustifyContent::Center
        Gap(SPACE_LG)
        Padding(Edges::new(SPACE_SM, 0.0, SPACE_XS, 0.0))
        FlexShrink(0.0)
    };
    let bottom_dock: NodeId = view! {
        row {
            style: bottom_dock_style
            row {
                style: slot_style
                { mute_btn }
            }
            row {
                style: slot_style
                { hangup_btn }
            }
            row {
                style: slot_style
                { right_btn }
            }
        }
    };
    let root_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexDirection::Column
        JustifyContent::SpaceBetween
        AlignItems::Center
        Padding(compute_pad(init_safe))
        Background(init_pal.get_background())
        Overflow::Hidden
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
    let handle_theme: SceneHandle = ctx.get_scene().clone();
    let handle_vp: SceneHandle = ctx.get_scene().clone();
    let handle_safe: SceneHandle = ctx.get_scene().clone();
    let prev_theme_key: Cell<ThemeKey> = Cell::new(init_tok.key());
    let prev_short: Cell<bool> = Cell::new(init_short);
    let prev_subtitle: RefCell<String> = RefCell::new(init_subtitle);
    let prev_caption: RefCell<String> = RefCell::new(init_caption);
    let prev_caption_muted: Cell<bool> = Cell::new(init_caption_muted);
    let prev_models_ready: Cell<bool> = Cell::new(init_models_ready);
    let prev_dl_label_busy: Cell<bool> = Cell::new(init_dl_busy);
    let prev_muted: Cell<bool> = Cell::new(init_muted);
    let prev_interruptible: Cell<bool> = Cell::new(init_interruptible);
    let orb_phase_effect: Rc<Cell<f32>> = Rc::clone(&orb_phase);
    let dl_clicked_effect: Rc<Cell<bool>> = Rc::clone(&dl_clicked);
    let (overlay_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let snap: VoiceCallSnapshot = snapshot_sig.get();
            let live_tok: ThemeTokens = live_tokens_untracked(init_tok);
            let pal: ThemePalette = live_tok.get_palette();
            let call_state: VoiceCallState = snap.get_state();
            let step: f32 =
                voice_orb_phase_step(call_state, snap.get_energy_level(), reduced_motion);
            if step > 0.0 {
                let next_phase: f32 = (orb_phase_effect.get() + step) % VCALL_TAU;
                orb_phase_effect.set(next_phase);
            }
            let next_subtitle: String = format!(
                "{} · {}",
                call_state.display_label(),
                format_voice_call_elapsed(snap.get_elapsed_secs())
            );
            let subtitle_changed: bool = prev_subtitle.borrow().as_str() != next_subtitle;
            if subtitle_changed {
                let _: String = prev_subtitle.replace(next_subtitle.clone());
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
            if models_ready {
                dl_clicked_effect.set(false);
            }
            let models_vis_changed: bool = prev_models_ready.replace(models_ready) != models_ready;
            let hint_downloading: bool = snap
                .get_status_hint()
                .to_ascii_lowercase()
                .contains(VCALL_HINT_DOWNLOADING_LC);
            let dl_busy_now: bool = !models_ready && (dl_clicked_effect.get() || hint_downloading);
            let dl_label_changed: bool = prev_dl_label_busy.replace(dl_busy_now) != dl_busy_now;
            let is_muted: bool = snap.get_muted();
            let muted_changed: bool = prev_muted.replace(is_muted) != is_muted;
            let is_interruptible: bool = is_voice_call_interruptible(call_state);
            let right_changed: bool =
                prev_interruptible.replace(is_interruptible) != is_interruptible;
            handle_snap.with_write(
                |tree: &mut SceneTree| {
                    tree.mark_dirty(orb_canvas, DIRTY_PAINT);
                    if subtitle_changed {
                        tree.set_text(subtitle_node, next_subtitle);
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
                        let lbl_str: &str = if dl_busy_now {
                            VCALL_BTN_DOWNLOADING_MODELS
                        } else {
                            VCALL_BTN_DOWNLOAD_MODELS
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
                    }
                    if right_changed {
                        apply_circle_btn_theme(
                            tree,
                            right_btn,
                            right_icon_canvas,
                            live_tok,
                            (false, is_interruptible),
                        );
                        let next_a11y: &str = if is_interruptible {
                            VCALL_A11Y_INTERRUPT
                        } else {
                            VCALL_A11Y_FLUSH
                        };
                        if let Some(node) = tree.get_node_mut(right_btn) {
                            let _: &mut SceneNode = node.set_a11y(Some(A11yProps::new(
                                A11yRole::Button,
                                next_a11y.to_string(),
                            )));
                        }
                    }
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
            let is_interruptible: bool = is_voice_call_interruptible(snap.get_state());
            handle_theme.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(root) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(pal.get_background()));
                        tree.mark_dirty(root, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(title_node) {
                        let _: &mut TextStyle = node
                            .get_mut_style()
                            .get_mut_text()
                            .set_color(pal.get_foreground());
                        tree.mark_dirty(title_node, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(subtitle_node) {
                        let _: &mut TextStyle = node
                            .get_mut_style()
                            .get_mut_text()
                            .set_color(pal.get_muted_foreground());
                        tree.mark_dirty(subtitle_node, DIRTY_PAINT);
                    }
                    if let Some(node) = tree.get_node_mut(caption_node) {
                        let _: &mut TextStyle =
                            node.get_mut_style().get_mut_text().set_color(cap_col);
                        tree.mark_dirty(caption_node, DIRTY_PAINT);
                    }
                    tree.mark_dirty(orb_canvas, DIRTY_PAINT);
                    apply_download_pill_theme(tree, download_btn, download_label_node, live_tok);
                    apply_circle_btn_theme(
                        tree,
                        mute_btn,
                        mute_icon_canvas,
                        live_tok,
                        (false, is_muted),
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
                        right_btn,
                        right_icon_canvas,
                        live_tok,
                        (false, is_interruptible),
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
            handle_vp.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(orb_canvas) {
                        let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                        let _: &mut LayoutStyle = layout.set_width(Length::Px(orb_edge));
                        let _: &mut LayoutStyle = layout.set_height(Length::Px(orb_edge));
                        tree.mark_dirty(orb_canvas, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let safe: SafeAreaInsets = safe_sig.get();
            let next_pad: Edges = compute_pad(safe);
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
                    title_node,
                    subtitle_node,
                    orb_canvas,
                    caption_node,
                    download_btn,
                    download_label_node,
                    mute_btn,
                    mute_icon_canvas,
                    hangup_btn,
                    hangup_icon_canvas,
                    right_btn,
                    right_icon_canvas,
                ],
            );
            tree.attach_scope(root, overlay_scope);
        },
        (),
    );
    root
}
