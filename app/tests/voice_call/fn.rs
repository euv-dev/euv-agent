use super::*;

fn assert_display_list_finite_and_crisp(dl: &DisplayList) {
    assert!(!dl.get_commands().is_empty());
    let mut box_shadow_count: usize = 0;
    let mut circle_count: usize = 0;
    let mut ring_count: usize = 0;
    let mut line_count: usize = 0;
    let mut clip_depth: i32 = 0;
    for cmd in dl.get_commands() {
        match cmd {
            DrawCommand::BoxShadow {
                rect,
                radius,
                shadow,
            } => {
                box_shadow_count += 1;
                assert!(rect.get_x().is_finite() && rect.get_y().is_finite());
                assert!(rect.get_width().is_finite() && rect.get_height().is_finite());
                assert!(radius.max_radius().is_finite());
                assert!(shadow.get_blur_radius().is_finite());
                assert!(shadow.get_spread_radius().is_finite());
            }
            DrawCommand::LinearGradientRect {
                rect,
                gradient,
                radius,
            } => {
                assert!(rect.get_x().is_finite() && rect.get_y().is_finite());
                assert!(rect.get_width().is_finite() && rect.get_height().is_finite());
                assert!(gradient.get_angle_deg().is_finite());
                assert!(radius.max_radius().is_finite());
            }
            DrawCommand::FillRoundedRect {
                rect,
                radius,
                border,
                ..
            } => {
                ring_count += 1;
                assert!(rect.get_x().is_finite() && rect.get_y().is_finite());
                assert!(rect.get_width().is_finite() && rect.get_height().is_finite());
                assert!(radius.max_radius().is_finite());
                assert!(border.get_width().is_finite());
            }
            DrawCommand::Circle { center, radius, .. } => {
                circle_count += 1;
                assert!(center.get_x().is_finite() && center.get_y().is_finite());
                assert!(radius.is_finite() && *radius >= 0.0);
            }
            DrawCommand::Line {
                from, to, width, ..
            } => {
                line_count += 1;
                assert!(from.get_x().is_finite() && from.get_y().is_finite());
                assert!(to.get_x().is_finite() && to.get_y().is_finite());
                assert!(width.is_finite() && *width > 0.0);
            }
            DrawCommand::PushClip(rect) => {
                clip_depth += 1;
                assert!(rect.get_x().is_finite() && rect.get_y().is_finite());
                assert!(rect.get_width().is_finite() && rect.get_height().is_finite());
            }
            DrawCommand::PushRoundedClip { rect, radius } => {
                clip_depth += 1;
                assert!(rect.get_x().is_finite() && rect.get_y().is_finite());
                assert!(rect.get_width().is_finite() && rect.get_height().is_finite());
                assert!(radius.max_radius().is_finite());
            }
            DrawCommand::PopClip => {
                clip_depth -= 1;
            }
            DrawCommand::SharedImage { .. } => {
                panic!("orb painter must never emit per-frame SharedImage commands");
            }
            DrawCommand::Triangle { .. } => {
                panic!(
                    "orb painter must avoid radial Triangle fans that cause center seam artifacts"
                );
            }
            _ => {}
        }
    }
    assert_eq!(clip_depth, 0);
    assert_eq!(
        box_shadow_count, 0,
        "orb must avoid stacked BoxShadow graininess"
    );
    assert!(
        circle_count >= 16,
        "orb must render multi-shell smooth anti-aliased radial blooms"
    );
    assert!(
        ring_count > VCALL_ORB_RIPPLE_COUNT,
        "orb must emit wide expanding acoustic ripple rings plus crisp glass rim"
    );
    assert!(line_count >= VCALL_ORB_SPEC_ARC_STEPS);
}

#[test]
fn voice_orb_spring_envelope_fast_attack_and_smooth_release() {
    let mut physics: VoiceOrbPhysicsState =
        VoiceOrbPhysicsState::with_initial_state(VoiceCallState::Listening);
    let dt: f32 = 1.0 / 60.0;
    let pulse_bands: [f32; VCALL_ORB_BAND_COUNT] = [0.85; VCALL_ORB_BAND_COUNT];
    physics.step(
        dt,
        VoiceCallState::Listening,
        0.90,
        pulse_bands,
        OrbAudioSource::Mic,
        false,
    );
    let after_one_attack: f32 = physics.get_smoothed_energy();
    assert!(after_one_attack > 0.25 && after_one_attack < 0.55);
    for _ in 0..4 {
        physics.step(
            dt,
            VoiceCallState::Listening,
            0.90,
            pulse_bands,
            OrbAudioSource::Mic,
            false,
        );
    }
    let peak_energy: f32 = physics.get_smoothed_energy();
    assert!(peak_energy > 0.72);
    physics.step(
        dt,
        VoiceCallState::Listening,
        0.0,
        [0.0; VCALL_ORB_BAND_COUNT],
        OrbAudioSource::Silent,
        false,
    );
    let after_one_release: f32 = physics.get_smoothed_energy();
    let single_release_drop: f32 = peak_energy - after_one_release;
    assert!(single_release_drop > 0.03 && single_release_drop < 0.14);
    let mut prev: f32 = after_one_release;
    for _ in 0..10 {
        physics.step(
            dt,
            VoiceCallState::Listening,
            0.0,
            [0.0; VCALL_ORB_BAND_COUNT],
            OrbAudioSource::Silent,
            false,
        );
        let cur: f32 = physics.get_smoothed_energy();
        assert!(cur < prev);
        prev = cur;
    }
    assert!(prev > 0.10);
    for _ in 0..60 {
        physics.step(
            dt,
            VoiceCallState::Listening,
            0.0,
            [0.0; VCALL_ORB_BAND_COUNT],
            OrbAudioSource::Silent,
            false,
        );
    }
    assert!(physics.get_smoothed_energy() < 0.02);

    let mut hz60: VoiceOrbPhysicsState =
        VoiceOrbPhysicsState::with_initial_state(VoiceCallState::Listening);
    let mut hz120: VoiceOrbPhysicsState =
        VoiceOrbPhysicsState::with_initial_state(VoiceCallState::Listening);
    hz60.step(
        1.0 / 60.0,
        VoiceCallState::Listening,
        0.8,
        [0.8; VCALL_ORB_BAND_COUNT],
        OrbAudioSource::Mic,
        false,
    );
    hz120.step(
        1.0 / 120.0,
        VoiceCallState::Listening,
        0.8,
        [0.8; VCALL_ORB_BAND_COUNT],
        OrbAudioSource::Mic,
        false,
    );
    hz120.step(
        1.0 / 120.0,
        VoiceCallState::Listening,
        0.8,
        [0.8; VCALL_ORB_BAND_COUNT],
        OrbAudioSource::Mic,
        false,
    );
    assert!((hz60.get_smoothed_energy() - hz120.get_smoothed_energy()).abs() < 0.01);
}

#[test]
fn voice_orb_eight_band_modulation_reacts_during_listening_and_speaking() {
    let dt: f32 = 1.0 / 60.0;
    let stage_r: f32 = 100.0;
    let shaped_bands: [f32; VCALL_ORB_BAND_COUNT] =
        [0.95, 0.05, 0.90, 0.05, 0.88, 0.05, 0.85, 0.05];

    let silent_state: VoiceOrbPhysicsState =
        VoiceOrbPhysicsState::with_initial_state(VoiceCallState::Listening);
    let silent_core: f32 = silent_state.resolved_core_radius(stage_r, false);

    let mut mic_state: VoiceOrbPhysicsState =
        VoiceOrbPhysicsState::with_initial_state(VoiceCallState::Listening);
    for _ in 0..18 {
        mic_state.step(
            dt,
            VoiceCallState::Listening,
            0.85,
            shaped_bands,
            OrbAudioSource::Mic,
            false,
        );
    }
    let mic_bands: [f32; VCALL_ORB_BAND_COUNT] = mic_state.get_band_envelopes();
    assert!(mic_bands[0] > 0.75);
    assert!(mic_bands[1] < 0.25);
    assert!(mic_bands[0] - mic_bands[1] > 0.50);
    let mic_core: f32 = mic_state.resolved_core_radius(stage_r, false);
    let mic_growth_pct: f32 = (mic_core - silent_core) / silent_core;
    assert!(mic_growth_pct > 0.20 && mic_growth_pct < 0.36);

    let mut tts_state: VoiceOrbPhysicsState =
        VoiceOrbPhysicsState::with_initial_state(VoiceCallState::Speaking);
    for _ in 0..24 {
        tts_state.step(
            dt,
            VoiceCallState::Speaking,
            0.90,
            shaped_bands,
            OrbAudioSource::Tts,
            false,
        );
    }
    assert!(tts_state.get_speaking_radiance() > 0.90);
    let tts_core: f32 = tts_state.resolved_core_radius(stage_r, false);
    let tts_growth_pct: f32 = (tts_core - silent_core) / silent_core;
    assert!(tts_growth_pct > 0.28 && tts_growth_pct < 0.42);
    assert!(tts_core > mic_core);
    let mut min_perim: f32 = f32::MAX;
    let mut max_perim: f32 = 0.0;
    for idx in 0..VCALL_ORB_PERIMETER_POINTS {
        let frac: f32 = (idx as f32) / (VCALL_ORB_PERIMETER_POINTS as f32);
        let r: f32 = tts_state.sample_perimeter_radius(frac, tts_core, stage_r, 0, false);
        assert!(r.is_finite());
        assert!(r <= stage_r * 0.97 + 0.01);
        min_perim = min_perim.min(r);
        max_perim = max_perim.max(r);
    }
    assert!(max_perim - min_perim > 5.0);

    let mut muted_state: VoiceOrbPhysicsState = mic_state;
    for _ in 0..45 {
        muted_state.step(
            dt,
            VoiceCallState::Muted,
            0.90,
            shaped_bands,
            OrbAudioSource::Mic,
            false,
        );
    }
    assert!(muted_state.get_muted_calm() > 0.90);
    assert!(muted_state.get_smoothed_energy() < 0.05);
}

#[test]
fn voice_orb_smooth_state_morphing_and_distinct_palettes() {
    let dt: f32 = 1.0 / 60.0;
    let mut physics: VoiceOrbPhysicsState =
        VoiceOrbPhysicsState::with_initial_state(VoiceCallState::Listening);
    assert!((physics.get_state_blend() - 1.0).abs() < 0.001);

    physics.step(
        dt,
        VoiceCallState::Thinking,
        0.0,
        [0.0; VCALL_ORB_BAND_COUNT],
        OrbAudioSource::Silent,
        false,
    );
    assert_eq!(physics.get_previous_state(), VoiceCallState::Listening);
    assert_eq!(physics.get_target_state(), VoiceCallState::Thinking);
    let mid_blend: f32 = physics.get_state_blend();
    assert!(mid_blend > 0.0 && mid_blend < 0.25);

    let dark_pal: ThemePalette =
        ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Dark).get_palette();
    let light_pal: ThemePalette =
        ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Light).get_palette();
    let listen_p: VoiceOrbPalette = resolve_orb_state_palette(VoiceCallState::Listening, dark_pal);
    let think_p: VoiceOrbPalette = resolve_orb_state_palette(VoiceCallState::Thinking, dark_pal);
    let speak_p: VoiceOrbPalette = resolve_orb_state_palette(VoiceCallState::Speaking, dark_pal);
    let mute_p: VoiceOrbPalette = resolve_orb_state_palette(VoiceCallState::Muted, dark_pal);
    assert_ne!(listen_p.get_core_mid(), think_p.get_core_mid());
    assert_ne!(think_p.get_core_mid(), speak_p.get_core_mid());
    assert_ne!(speak_p.get_core_mid(), mute_p.get_core_mid());
    assert_ne!(
        resolve_orb_state_palette(VoiceCallState::Listening, light_pal).get_is_dark(),
        listen_p.get_is_dark()
    );

    let mut prev_blend: f32 = mid_blend;
    for _ in 0..20 {
        physics.step(
            dt,
            VoiceCallState::Thinking,
            0.0,
            [0.0; VCALL_ORB_BAND_COUNT],
            OrbAudioSource::Silent,
            false,
        );
        let cur: f32 = physics.get_state_blend();
        assert!(cur >= prev_blend);
        prev_blend = cur;
    }
    assert!((physics.get_state_blend() - 1.0).abs() < 0.001);
    assert!(physics.get_thinking_orbit() > 0.80);
}

#[test]
fn voice_orb_adversarial_nan_inf_inputs_produce_zero_nonfinite_geometry() {
    let mut physics: VoiceOrbPhysicsState = VoiceOrbPhysicsState::default();
    let bad_bands: [f32; VCALL_ORB_BAND_COUNT] = [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        -5.0,
        99.0,
        f32::NAN,
        0.5,
        f32::INFINITY,
    ];
    for bad_dt in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0, 0.0, 999.0] {
        physics.step(
            bad_dt,
            VoiceCallState::Speaking,
            f32::NAN,
            bad_bands,
            OrbAudioSource::Tts,
            false,
        );
        assert!(physics.get_phase_rad().is_finite());
        assert!(physics.get_orbit_rad().is_finite());
        assert!(physics.get_smoothed_energy().is_finite());
        assert!(physics.get_state_blend().is_finite());
        assert!(physics.get_speaking_radiance().is_finite());
        assert!(physics.get_thinking_orbit().is_finite());
        assert!(physics.get_muted_calm().is_finite());
        for band in physics.get_band_envelopes() {
            assert!(band.is_finite());
            assert!((0.0..=1.0).contains(&band));
        }
    }

    let downsampled: [f32; VCALL_ORB_BAND_COUNT] = downsample_waveform_to_orb_bands(&[
        f32::NAN,
        f32::INFINITY,
        -2.0,
        0.75,
        0.5,
        0.25,
        0.9,
        0.1,
    ]);
    for val in downsampled {
        assert!(val.is_finite());
        assert!((0.0..=1.0).contains(&val));
    }

    let states: [VoiceCallState; 8] = [
        VoiceCallState::Inactive,
        VoiceCallState::Connecting,
        VoiceCallState::Listening,
        VoiceCallState::Transcribing,
        VoiceCallState::Thinking,
        VoiceCallState::Speaking,
        VoiceCallState::Muted,
        VoiceCallState::Error,
    ];
    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), mode);
        for st in states {
            let mut st_phys: VoiceOrbPhysicsState = VoiceOrbPhysicsState::with_initial_state(st);
            st_phys.step(
                1.0 / 60.0,
                st,
                0.65,
                [0.7, 0.4, 0.8, 0.3, 0.6, 0.5, 0.9, 0.2],
                if st == VoiceCallState::Speaking {
                    OrbAudioSource::Tts
                } else {
                    OrbAudioSource::Mic
                },
                false,
            );
            for bounds in [
                Rect::new(0.0, 0.0, 216.0, 216.0),
                Rect::new(0.0, 0.0, 120.0, 120.0),
                Rect::new(0.0, 0.0, 0.0, 0.0),
            ] {
                let mut dl: DisplayList = DisplayList::default();
                draw_voice_call_orb(&st_phys, bounds, &mut dl, tok, false);
                assert_display_list_finite_and_crisp(&dl);
            }
        }
    }
}

fn find_voice_node_rect_by_a11y(app: &App, label: &str) -> Option<Rect> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let matched: bool = node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == label);
                if !matched {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(rect) = tree.node_screen_bounds(nid)
                    && rect.get_width() > 2.0
                    && rect.get_height() > 2.0
                {
                    return Some(rect);
                }
            }
            None
        },
        None,
    )
}

#[test]
fn voice_call_overlay_60fps_tick_and_responsive_layout_zero_overlap() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    for (w, h, safe_top, safe_bot) in [
        (320_u32, 568_u32, 20.0_f32, 0.0_f32),
        (390_u32, 844_u32, 47.0_f32, 34.0_f32),
        (1280_u32, 800_u32, 0.0_f32, 0.0_f32),
    ] {
        let ws: PathBuf = make_app_temp_dir(&format!("voice-orb-60fps-{w}x{h}"));
        seed_sample_workspace(&ws);
        let home: PathBuf = ws.join("isolated-home");
        fs::create_dir_all(&home).unwrap();
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            PlatformKind::Ios,
            RenderMode::Software,
            w,
            h,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let _: &mut AgentBootSpec = spec
            .set_initial_scale(2.0)
            .set_safe_area(SafeAreaInsets::new(safe_top, 0.0, safe_bot, 0.0));
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
        let _: FrameStats = settle_app_animations(&mut app);
        state.start_voice_call();
        let _: FrameStats = settle_app_animations(&mut app);

        let orb_before: Rect = find_voice_node_rect_by_a11y(&app, VCALL_A11Y_ORB).unwrap();
        let status_rect: Rect =
            find_voice_node_rect_by_a11y(&app, VCALL_A11Y_STATUS_BADGE).unwrap();
        let spk_rect: Rect = find_voice_node_rect_by_a11y(&app, VCALL_A11Y_SPEAKER).unwrap();
        let end_rect: Rect = find_voice_node_rect_by_a11y(&app, VCALL_A11Y_END_CALL).unwrap();
        let mute_rect: Rect = find_voice_node_rect_by_a11y(&app, VCALL_A11Y_MUTE).unwrap();

        assert!(spk_rect.get_width() >= 56.0 && spk_rect.get_height() >= 56.0);
        assert!(end_rect.get_width() >= 56.0 && end_rect.get_height() >= 56.0);
        assert!(mute_rect.get_width() >= 56.0 && mute_rect.get_height() >= 56.0);
        assert!(status_rect.get_y() >= safe_top - 0.5);
        assert!(end_rect.get_y() + end_rect.get_height() <= (h as f32) - safe_bot + 0.5);
        assert!(spk_rect.get_x() + spk_rect.get_width() <= end_rect.get_x() + 0.5);
        assert!(end_rect.get_x() + end_rect.get_width() <= mute_rect.get_x() + 0.5);

        for _ in 0..10 {
            let _: bool = state.tick_voice_call_audio_frame(1.0 / 60.0);
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let orb_after: Rect = find_voice_node_rect_by_a11y(&app, VCALL_A11Y_ORB).unwrap();
        assert!((orb_after.get_x() - orb_before.get_x()).abs() <= 0.01);
        assert!((orb_after.get_y() - orb_before.get_y()).abs() <= 0.01);

        let report: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
        let errors: Vec<&UiAnomalyFinding> = report
            .get_findings()
            .iter()
            .filter(|finding: &&UiAnomalyFinding| {
                finding.get_severity() == UiAnomalySeverity::Error
            })
            .collect();
        assert!(errors.is_empty(), "{w}x{h} voice anomalies: {errors:#?}");
        state.end_voice_call();
        let _: FrameStats = settle_app_animations(&mut app);
        let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    }
}

#[test]
fn voice_orb_smoothing_spectrum_and_reduced_motion_edge_branches() {
    assert_eq!(orb_exp_smoothing_alpha(f32::NAN, 1.0), 0.0);
    assert_eq!(orb_exp_smoothing_alpha(0.35, f32::NAN), 0.0);
    assert_eq!(orb_exp_smoothing_alpha(0.35, 0.0), 0.0);
    assert_eq!(orb_exp_smoothing_alpha(0.35, -2.0), 0.0);
    assert_eq!(orb_exp_smoothing_alpha(0.35, f32::INFINITY), 0.0);
    let alpha_one: f32 = orb_exp_smoothing_alpha(0.35, 1.0);
    assert!((alpha_one - 0.35).abs() < 0.001);
    assert_eq!(orb_exp_smoothing_alpha(0.0, 1.0), 0.0);
    let alpha_high: f32 = orb_exp_smoothing_alpha(2.0, 1.0);
    assert!(alpha_high > 0.99 && alpha_high <= 1.0);
    let alpha_huge_frames: f32 = orb_exp_smoothing_alpha(0.999, 1.0e38);
    assert!(alpha_huge_frames.is_finite() && (0.0..=1.0).contains(&alpha_huge_frames));
    assert_eq!(sample_orb_spectrum_smooth(&[], 0.25), 0.0);
    let mixed_bars: [f32; 5] = [f32::NAN, 0.6, f32::INFINITY, -1.0, 2.0];
    for angle in [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        -0.25,
        0.0,
        0.1,
        0.3,
        0.5,
        0.7,
        0.9,
        1.25,
    ] {
        let sampled: f32 = sample_orb_spectrum_smooth(&mixed_bars, angle);
        assert!(sampled.is_finite() && (0.0..=1.0).contains(&sampled));
    }
    assert_eq!(
        downsample_waveform_to_orb_bands(&[]),
        [0.0; VCALL_ORB_BAND_COUNT]
    );
    let short_down: [f32; VCALL_ORB_BAND_COUNT] = downsample_waveform_to_orb_bands(&[0.8]);
    assert!(short_down[0] > 0.7);
    let long_bars: [f32; 24] = [
        0.1,
        0.2,
        f32::NAN,
        0.4,
        0.5,
        f32::INFINITY,
        0.7,
        0.8,
        -0.5,
        1.5,
        0.3,
        0.6,
        0.9,
        0.2,
        0.4,
        0.8,
        0.5,
        0.7,
        0.1,
        0.9,
        0.6,
        0.3,
        0.8,
        0.4,
    ];
    let long_down: [f32; VCALL_ORB_BAND_COUNT] = downsample_waveform_to_orb_bands(&long_bars);
    for val in long_down {
        assert!(val.is_finite() && (0.0..=1.0).contains(&val));
    }
    let mut bad_phys: VoiceOrbPhysicsState = VoiceOrbPhysicsState::default();
    let _: &mut VoiceOrbPhysicsState = bad_phys
        .set_smoothed_energy(f32::NAN)
        .set_band_envelopes([f32::NAN; VCALL_ORB_BAND_COUNT])
        .set_phase_rad(f32::INFINITY)
        .set_orbit_rad(f32::NAN);
    let r_bad_rm: f32 = bad_phys.resolved_core_radius(f32::NAN, true);
    let r_neg_max: f32 = bad_phys.resolved_core_radius(-5.0, false);
    assert!(r_bad_rm.is_finite() && r_bad_rm > 0.0);
    assert!(r_neg_max.is_finite() && r_neg_max > 0.0);
    let p_bad_rm: f32 = bad_phys.sample_perimeter_radius(f32::NAN, f32::NAN, f32::NAN, 0, true);
    let p_zero: f32 = bad_phys.sample_perimeter_radius(0.5, 0.0, 0.0, 1, false);
    assert!(p_bad_rm.is_finite() && p_bad_rm > 0.0);
    assert!(p_zero.is_finite() && p_zero > 0.0);
    bad_phys.step(
        1.0 / 60.0,
        VoiceCallState::Listening,
        0.5,
        [0.4; VCALL_ORB_BAND_COUNT],
        OrbAudioSource::Mic,
        true,
    );
    assert!(bad_phys.get_smoothed_energy().is_finite());
    bad_phys.step(
        1.0 / 60.0,
        VoiceCallState::Speaking,
        0.7,
        [0.6; VCALL_ORB_BAND_COUNT],
        OrbAudioSource::Tts,
        false,
    );
    assert!(bad_phys.get_phase_rad().is_finite());
    assert!(bad_phys.get_orbit_rad().is_finite());
    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), mode);
        let mut dl_nan: DisplayList = DisplayList::default();
        draw_voice_call_orb(
            &bad_phys,
            Rect::new(f32::NAN, f32::INFINITY, f32::NAN, f32::NEG_INFINITY),
            &mut dl_nan,
            tok,
            true,
        );
        assert_display_list_finite_and_crisp(&dl_nan);
        let mut muted_phys: VoiceOrbPhysicsState =
            VoiceOrbPhysicsState::with_initial_state(VoiceCallState::Muted);
        for _ in 0..30 {
            muted_phys.step(
                1.0 / 60.0,
                VoiceCallState::Muted,
                0.0,
                [0.0; VCALL_ORB_BAND_COUNT],
                OrbAudioSource::Silent,
                false,
            );
        }
        let mut dl_muted: DisplayList = DisplayList::default();
        draw_voice_call_orb(
            &muted_phys,
            Rect::new(0.0, 0.0, 180.0, 180.0),
            &mut dl_muted,
            tok,
            false,
        );
        assert_display_list_finite_and_crisp(&dl_muted);
        let silent_listen: VoiceOrbPhysicsState =
            VoiceOrbPhysicsState::with_initial_state(VoiceCallState::Listening);
        let mut dl_silent: DisplayList = DisplayList::default();
        draw_voice_call_orb(
            &silent_listen,
            Rect::new(0.0, 0.0, 180.0, 180.0),
            &mut dl_silent,
            tok,
            true,
        );
        assert_display_list_finite_and_crisp(&dl_silent);
    }
}

#[test]
fn voice_call_overlay_cycles_all_states_locales_themes_and_telemetry_fallbacks() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("voice-orb-states-locales");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = spec
        .set_initial_scale(2.0)
        .set_safe_area(SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0));
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    state.start_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    let all_states: [VoiceCallState; 8] = [
        VoiceCallState::Connecting,
        VoiceCallState::Listening,
        VoiceCallState::Transcribing,
        VoiceCallState::Thinking,
        VoiceCallState::Speaking,
        VoiceCallState::Muted,
        VoiceCallState::Error,
        VoiceCallState::Inactive,
    ];
    for (loc_idx, locale) in [AppLocale::En, AppLocale::ZhCn].into_iter().enumerate() {
        state.set_ui_locale(locale);
        let target_mode: ThemeMode = if loc_idx == 0 {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };
        let _: bool = state.get_theme().get_mode().set(target_mode);
        let _: FrameStats = settle_app_animations(&mut app);
        for (st_idx, vc_state) in all_states.into_iter().enumerate() {
            let mut snap: VoiceCallSnapshot = state.get_voice_call_snapshot().get_untracked();
            let _: &mut VoiceCallSnapshot = snap
                .set_state(vc_state)
                .set_muted(vc_state == VoiceCallState::Muted);
            if st_idx == 0 {
                let _: &mut VoiceCallSnapshot = snap.set_energy_level(f32::NAN);
                let _: bool = state.get_orb_audio_rms().set(f32::NAN);
                let _: bool = state
                    .get_orb_audio_bands()
                    .set([f32::NAN; VCALL_ORB_BAND_COUNT]);
                let _: bool = state.get_orb_audio_source().set(OrbAudioSource::Silent);
            } else if vc_state == VoiceCallState::Speaking {
                let _: &mut VoiceCallSnapshot =
                    snap.set_energy_level(0.75).set_waveform_bars(vec![0.8; 24]);
                let _: bool = state.get_orb_audio_rms().set(0.0);
                let _: bool = state.get_orb_audio_bands().set([0.0; VCALL_ORB_BAND_COUNT]);
                let _: bool = state.get_orb_audio_source().set(OrbAudioSource::Silent);
            } else if vc_state == VoiceCallState::Listening {
                let _: &mut VoiceCallSnapshot =
                    snap.set_energy_level(0.55).set_waveform_bars(vec![0.5; 24]);
                let _: bool = state.get_orb_audio_rms().set(0.45);
                let _: bool = state.get_orb_audio_bands().set([0.6; VCALL_ORB_BAND_COUNT]);
                let _: bool = state.get_orb_audio_source().set(if loc_idx == 0 {
                    OrbAudioSource::Silent
                } else {
                    OrbAudioSource::Mic
                });
            } else {
                let _: &mut VoiceCallSnapshot =
                    snap.set_energy_level(0.0).set_waveform_bars(Vec::new());
                let _: bool = state.get_orb_audio_rms().set(0.0);
                let _: bool = state.get_orb_audio_bands().set([0.0; VCALL_ORB_BAND_COUNT]);
                let _: bool = state.get_orb_audio_source().set(OrbAudioSource::Silent);
            }
            let _: bool = state.get_voice_call_snapshot().set(snap);
            let next_tick: u64 = state.get_orb_frame_tick().get_untracked().wrapping_add(1);
            let _: bool = state.get_orb_frame_tick().set(next_tick);
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            let _: bool = state.tick_voice_call_audio_frame(1.0 / 60.0);
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
    }
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    let errors: Vec<&UiAnomalyFinding> = report
        .get_findings()
        .iter()
        .filter(|finding: &&UiAnomalyFinding| finding.get_severity() == UiAnomalySeverity::Error)
        .collect();
    assert!(
        errors.is_empty(),
        "state-cycle voice anomalies: {errors:#?}"
    );
    state.end_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn voice_orb_draw_target_guard_and_desktop_docked_code_viewer_branches() {
    let opaque: Color = Color::rgba(80, 160, 255, 220);
    let clear: Color = Color::rgba(80, 160, 255, 0);
    assert!(!is_valid_orb_draw_target(
        Point::new(f32::NAN, 10.0),
        20.0,
        1.0,
        opaque
    ));
    assert!(!is_valid_orb_draw_target(
        Point::new(10.0, f32::NAN),
        20.0,
        1.0,
        opaque
    ));
    assert!(!is_valid_orb_draw_target(
        Point::new(10.0, 10.0),
        f32::NAN,
        1.0,
        opaque
    ));
    assert!(!is_valid_orb_draw_target(
        Point::new(10.0, 10.0),
        1.0,
        1.0,
        opaque
    ));
    assert!(!is_valid_orb_draw_target(
        Point::new(10.0, 10.0),
        20.0,
        1.0,
        clear
    ));
    assert!(is_valid_orb_draw_target(
        Point::new(10.0, 10.0),
        20.0,
        1.0,
        opaque
    ));
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("desktop-docked-code-viewer-branch");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        800,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .expect("desktop app");
    let _: FrameStats = settle_app_animations(&mut app);
    state.push_overlay(OverlayLayer::CodeViewer);
    let _: FrameStats = settle_app_animations(&mut app);
    let wid: WindowId = app.get_window_state().get_id();
    let ptr: PointerEvent = PointerEvent::mouse(400.0, 400.0);
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
    let _: FrameStats = settle_app_animations(&mut app);
    state.push_overlay(OverlayLayer::CommandPalette);
    let _: FrameStats = settle_app_animations(&mut app);
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
    let _: FrameStats = settle_app_animations(&mut app);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
