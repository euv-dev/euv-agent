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

#[test]
fn voice_call_pcm_frame_processing_disconnect_reconnect_and_self_control_actions() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("voice-pcm-and-self-control");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    assert_ne!(
        hash_voice_call_thread_tag("thread-a"),
        hash_voice_call_thread_tag("thread-b")
    );
    let ctrl: VoiceCallController = VoiceCallController::new(state.voice_engine().clone());
    let _: VoiceCallSnapshot = ctrl.start_call();
    let (tx, rx): VoiceCallUtteranceChannel = channel();
    let mut pcm_buf: Vec<i16> = Vec::new();
    let mut counters: (u64, usize) = (0, 0);
    let spec_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let loud_frame: [i16; 320] = [20_000_i16; 320];
    let quiet_frame: [i16; 320] = [0_i16; 320];
    for _ in 0..45 {
        let keep: bool = process_voice_call_pcm_frame(
            &loud_frame,
            hash_voice_call_thread_tag("thread-a"),
            (&ctrl, &state.voice_engine(), &tx),
            &mut pcm_buf,
            &mut counters,
            &spec_flag,
        );
        assert!(keep);
    }
    for _ in 0..35 {
        let _: bool = process_voice_call_pcm_frame(
            &quiet_frame,
            hash_voice_call_thread_tag("thread-a"),
            (&ctrl, &state.voice_engine(), &tx),
            &mut pcm_buf,
            &mut counters,
            &spec_flag,
        );
    }
    assert!(rx.try_recv().is_ok());
    drop(rx);
    for _ in 0..10 {
        let _: bool = process_voice_call_pcm_frame(
            &loud_frame,
            hash_voice_call_thread_tag("thread-a"),
            (&ctrl, &state.voice_engine(), &tx),
            &mut pcm_buf,
            &mut counters,
            &spec_flag,
        );
    }
    let mut saw_disconnect_stop: bool = false;
    for _ in 0..35 {
        if !process_voice_call_pcm_frame(
            &quiet_frame,
            hash_voice_call_thread_tag("thread-a"),
            (&ctrl, &state.voice_engine(), &tx),
            &mut pcm_buf,
            &mut counters,
            &spec_flag,
        ) {
            saw_disconnect_stop = true;
            break;
        }
    }
    assert!(saw_disconnect_stop);
    let _: VoiceCallSnapshot = ctrl.end_call();
    let mut init_map: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = init_map.insert("count".to_string(), Value::from(1));
    let sig_a: Signal<BTreeMap<String, Value>> =
        state.dynamic_app_state_signal("shared-demo", &init_map);
    let mut updated_map: BTreeMap<String, Value> = sig_a.get_untracked();
    let _: Option<Value> = updated_map.insert("count".to_string(), Value::from(42));
    let _: bool = sig_a.set(updated_map);
    let mut extra_init: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = extra_init.insert("count".to_string(), Value::from(1));
    let _: Option<Value> = extra_init.insert("label".to_string(), Value::from("kept"));
    let sig_b: Signal<BTreeMap<String, Value>> =
        state.dynamic_app_state_signal("shared-demo", &extra_init);
    assert_eq!(sig_b.get_untracked().get("count"), Some(&Value::from(42)));
    assert_eq!(
        sig_b.get_untracked().get("label"),
        Some(&Value::from("kept"))
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::GetClientSnapshot)
            .is_ok()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::VoiceCallControl {
                op: "status".to_string(),
                thread_id: None,
                audio_route: None,
                endpointing_mode: None,
                model_id: None,
            })
            .is_ok()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::VoiceCallControl {
                op: "set_endpointing".to_string(),
                thread_id: None,
                audio_route: None,
                endpointing_mode: Some("balanced".to_string()),
                model_id: None,
            })
            .is_ok()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::UpdateControl {
                op: "status".to_string(),
                kind: None,
                auto_install: None,
            })
            .is_ok()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SandboxControl {
                op: "status".to_string(),
                mode: None,
                path: None,
                network_policy: None,
                confirmed: None,
            })
            .is_ok()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SandboxControl {
                op: "set_network".to_string(),
                mode: None,
                path: None,
                network_policy: Some("loopback_only".to_string()),
                confirmed: None,
            })
            .is_ok()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::PeerA2aControl {
                op: "status".to_string(),
                bind_addr: None,
                token: None,
                peer_id: None,
                peer_name: None,
                peer_url: None,
                uri: None,
            })
            .is_ok()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::SessionControl {
                op: "set_max_subagents".to_string(),
                thread_id: None,
                max_subagents: Some(3),
                message_id: None,
                path: None,
            })
            .is_ok()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::ExtensionsControl {
                op: "list_skills".to_string(),
                id: None,
                scope: None,
                url: None,
                content: None,
            })
            .is_ok()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::UiControl {
                op: "open_settings".to_string(),
                overlay: None,
                settings_tab: Some(1),
            })
            .is_ok()
    );
    assert!(
        state
            .execute_client_control_action(ClientControlAction::UiControl {
                op: "close_settings".to_string(),
                overlay: None,
                settings_tab: None,
            })
            .is_ok()
    );
    for (op, route, ep, expect_ok) in [
        ("toggle_mute", None, None, true),
        ("toggle_speaker", None, None, true),
        ("minimize", None, None, true),
        ("restore", None, None, true),
        ("set_audio_route", Some("cycle"), None, true),
        ("set_audio_route", Some("speaker"), None, true),
        ("set_audio_route", Some("earpiece"), None, true),
        ("set_audio_route", Some("headphones"), None, true),
        ("set_audio_route", Some("bluetooth"), None, true),
        ("set_audio_route", Some("invalid"), None, false),
        ("set_endpointing", None, Some("turbo"), true),
        ("set_endpointing", None, Some("relaxed"), true),
        ("set_endpointing", None, Some("invalid"), false),
        ("interrupt", None, None, true),
        ("flush_utterance", None, None, true),
        ("end", None, None, true),
        ("unknown_op", None, None, false),
    ] {
        let res: Result<Value, String> =
            state.execute_client_control_action(ClientControlAction::VoiceCallControl {
                op: op.to_string(),
                thread_id: None,
                audio_route: route.map(str::to_string),
                endpointing_mode: ep.map(str::to_string),
                model_id: None,
            });
        assert_eq!(res.is_ok(), expect_ok);
    }
    for (op, kind, auto_inst, expect_ok) in [
        ("download", Some("invalid"), None, false),
        ("cancel", None, None, true),
        ("install", None, None, true),
        ("rollback", None, None, true),
        ("restore_builtin", None, None, true),
        ("set_auto_install", None, Some(false), true),
        ("set_auto_install", None, None, false),
        ("unknown_op", None, None, false),
    ] {
        let res: Result<Value, String> =
            state.execute_client_control_action(ClientControlAction::UpdateControl {
                op: op.to_string(),
                kind: kind.map(str::to_string),
                auto_install: auto_inst,
            });
        assert_eq!(res.is_ok(), expect_ok);
    }
    let extra_path: String = ws.to_string_lossy().to_string();
    for (op, mode, path, net, expect_ok) in [
        ("set_mode", Some("read_only"), None, None, true),
        ("set_mode", Some("workspace_write"), None, None, true),
        ("set_mode", Some("restricted"), None, None, true),
        ("set_mode", Some("invalid"), None, None, false),
        ("add_read_path", None, Some(extra_path.as_str()), None, true),
        (
            "remove_read_path",
            None,
            Some(extra_path.as_str()),
            None,
            true,
        ),
        (
            "add_write_path",
            None,
            Some(extra_path.as_str()),
            None,
            true,
        ),
        (
            "remove_write_path",
            None,
            Some(extra_path.as_str()),
            None,
            true,
        ),
        (
            "add_denied_path",
            None,
            Some(extra_path.as_str()),
            None,
            true,
        ),
        (
            "remove_denied_path",
            None,
            Some(extra_path.as_str()),
            None,
            true,
        ),
        ("add_read_path", None, None, None, false),
        ("set_network", None, None, Some("deny_all"), true),
        ("set_network", None, None, Some("allow_all"), true),
        ("set_network", None, None, Some("invalid"), false),
        ("clear_audit", None, None, None, true),
        ("unknown_op", None, None, None, false),
    ] {
        let res: Result<Value, String> =
            state.execute_client_control_action(ClientControlAction::SandboxControl {
                op: op.to_string(),
                mode: mode.map(str::to_string),
                path: path.map(str::to_string),
                network_policy: net.map(str::to_string),
                confirmed: Some(true),
            });
        assert_eq!(res.is_ok(), expect_ok);
    }
    for (op, pid, purl, expect_ok) in [
        ("stop_peer_host", None, None, true),
        ("disconnect_peer", None, None, true),
        ("probe_peer", None, None, false),
        ("stop_a2a_server", None, None, true),
        ("add_a2a_peer", None, None, false),
        ("remove_a2a_peer", Some("nonexistent"), None, true),
        ("remove_a2a_peer", None, None, false),
        ("refresh_a2a_peers", None, None, true),
        ("unknown_op", None, None, false),
    ] {
        let res: Result<Value, String> =
            state.execute_client_control_action(ClientControlAction::PeerA2aControl {
                op: op.to_string(),
                bind_addr: None,
                token: None,
                peer_id: pid.map(str::to_string),
                peer_name: None,
                peer_url: purl.map(str::to_string),
                uri: None,
            });
        assert_eq!(res.is_ok(), expect_ok);
    }
    for (op, max_sub, expect_ok) in [
        ("status", None, true),
        ("cancel_turn", None, true),
        ("clear_logs", None, true),
        ("list_subagents", None, true),
        ("set_max_subagents", None, false),
        ("unknown_op", None, false),
    ] {
        let res: Result<Value, String> =
            state.execute_client_control_action(ClientControlAction::SessionControl {
                op: op.to_string(),
                thread_id: None,
                max_subagents: max_sub,
                message_id: None,
                path: None,
            });
        assert_eq!(res.is_ok(), expect_ok);
    }
    for (op, id, expect_ok) in [
        ("load_skill", None, false),
        ("unload_skill", None, false),
        ("list_mcp", None, true),
        ("probe_mcp", None, false),
        ("refresh_plugins", None, true),
        ("unknown_op", None, false),
    ] {
        let res: Result<Value, String> =
            state.execute_client_control_action(ClientControlAction::ExtensionsControl {
                op: op.to_string(),
                id: id.map(str::to_string),
                scope: None,
                url: None,
                content: None,
            });
        assert_eq!(res.is_ok(), expect_ok);
    }
    for (op, overlay, expect_ok) in [
        ("status", None, true),
        ("open_overlay", Some("settings"), true),
        ("close_overlay", Some("settings"), true),
        ("toggle_overlay", Some("command_palette"), true),
        ("open_overlay", Some("voice_call"), true),
        ("open_overlay", Some("code_viewer"), true),
        ("open_overlay", Some("export"), true),
        ("open_overlay", Some("attach"), true),
        ("open_overlay", Some("topology"), true),
        ("open_overlay", Some("chart"), true),
        ("open_overlay", Some("history_drawer"), true),
        ("open_overlay", Some("files_drawer"), true),
        ("pop_overlay", None, true),
        ("open_overlay", Some("bogus"), false),
        ("open_overlay", None, false),
        ("close_overlay", None, false),
        ("toggle_overlay", None, false),
        ("unknown_op", None, false),
    ] {
        let res: Result<Value, String> =
            state.execute_client_control_action(ClientControlAction::UiControl {
                op: op.to_string(),
                overlay: overlay.map(str::to_string),
                settings_tab: None,
            });
        assert_eq!(res.is_ok(), expect_ok);
    }
    VoiceEngineHandle::register_platform_audio_output_route_hooks(None, None);
    let _: AudioOutputRoute = VoiceEngineHandle::set_audio_output_route(AudioOutputRoute::Speaker);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn voice_call_pcm_barge_in_speculative_native_mic_and_client_control_coverage() {
    let _guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("voice-barge-native-cov");
    seed_sample_workspace(&ws);
    let home: PathBuf = ws.join("home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    let ctrl: VoiceCallController = VoiceCallController::new(state.voice_engine().clone());
    let _: VoiceCallSnapshot = ctrl.start_call();
    let (tx, _rx): VoiceCallUtteranceChannel = channel();
    let mut pcm_buf: Vec<i16> = Vec::new();
    let mut counters: (u64, usize) = (0, 0);
    let spec_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let loud: [i16; 320] = [24_000_i16; 320];
    let needed_frames: usize = (VOICE_CALL_SPECULATIVE_MIN_SAMPLES / loud.len()) + 6;
    for _ in 0..needed_frames {
        let _: bool = process_voice_call_pcm_frame(
            &loud,
            hash_voice_call_thread_tag("spec-cov"),
            (&ctrl, &state.voice_engine(), &tx),
            &mut pcm_buf,
            &mut counters,
            &spec_flag,
        );
    }
    sleep(Duration::from_millis(40));
    let _: Vec<String> = ctrl.push_llm_delta("Hello world from euv agent. ");
    let mut saw_barge_in: bool = false;
    for _ in 0..12 {
        let prev_len: usize = pcm_buf.len();
        let _: bool = process_voice_call_pcm_frame(
            &loud,
            hash_voice_call_thread_tag("spec-cov"),
            (&ctrl, &state.voice_engine(), &tx),
            &mut pcm_buf,
            &mut counters,
            &spec_flag,
        );
        if pcm_buf.len() == loud.len() && prev_len > loud.len() {
            saw_barge_in = true;
            break;
        }
    }
    assert!(saw_barge_in);
    let _: VoiceCallSnapshot = ctrl.end_call();
    let start_calls: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let read_calls: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let stop_calls: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let sc: Arc<AtomicU64> = Arc::clone(&start_calls);
    let rc: Arc<AtomicU64> = Arc::clone(&read_calls);
    let stc: Arc<AtomicU64> = Arc::clone(&stop_calls);
    VoiceEngineHandle::register_native_mic_pcm_hooks(
        Some(Arc::new(move || -> Result<(), String> {
            let n: u64 = sc.fetch_add(1, Ordering::AcqRel);
            if n == 0 {
                Err("transient-mic-busy".to_string())
            } else {
                Ok(())
            }
        })),
        Some(Arc::new(move |_max: usize| -> Result<Vec<i16>, String> {
            let n: u64 = rc.fetch_add(1, Ordering::AcqRel);
            if n == 0 {
                Ok(Vec::new())
            } else if n == 1 {
                Ok(vec![100_i16; 320])
            } else if n == 2 {
                Err("read-glitch".to_string())
            } else {
                Ok(Vec::new())
            }
        })),
        Some(Arc::new(move || {
            let _: u64 = stc.fetch_add(1, Ordering::AcqRel);
        })),
    );
    state.start_voice_call();
    sleep(Duration::from_millis(520));
    state.end_voice_call();
    sleep(Duration::from_millis(40));
    assert!(start_calls.load(Ordering::Acquire) >= 2);
    assert!(read_calls.load(Ordering::Acquire) >= 2);
    assert!(stop_calls.load(Ordering::Acquire) >= 1);
    VoiceEngineHandle::register_native_mic_pcm_hooks(None, None, None);
    let tid: String = state.get_active_thread_id().get_untracked();
    for action in [
        ClientControlAction::VoiceCallControl {
            op: "mute".to_string(),
            thread_id: Some(tid.clone()),
            audio_route: None,
            endpointing_mode: None,
            model_id: None,
        },
        ClientControlAction::VoiceCallControl {
            op: "restore".to_string(),
            thread_id: Some(tid.clone()),
            audio_route: None,
            endpointing_mode: None,
            model_id: None,
        },
        ClientControlAction::VoiceCallControl {
            op: "end".to_string(),
            thread_id: Some(tid.clone()),
            audio_route: None,
            endpointing_mode: None,
            model_id: None,
        },
        ClientControlAction::VoiceCallControl {
            op: "set_audio_route".to_string(),
            thread_id: None,
            audio_route: None,
            endpointing_mode: None,
            model_id: None,
        },
        ClientControlAction::UpdateControl {
            op: "download".to_string(),
            kind: Some("wasm".to_string()),
            auto_install: None,
        },
        ClientControlAction::UpdateControl {
            op: "download".to_string(),
            kind: Some("installer".to_string()),
            auto_install: None,
        },
        ClientControlAction::SandboxControl {
            op: "set_mode".to_string(),
            mode: Some("disabled".to_string()),
            path: None,
            network_policy: None,
            confirmed: Some(true),
        },
        ClientControlAction::SandboxControl {
            op: "set_mode".to_string(),
            mode: Some("full_access".to_string()),
            path: None,
            network_policy: None,
            confirmed: Some(true),
        },
        ClientControlAction::PeerA2aControl {
            op: "start_peer_host".to_string(),
            bind_addr: Some("127.0.0.1:0".to_string()),
            token: Some("tok".to_string()),
            peer_id: None,
            peer_name: None,
            peer_url: None,
            uri: None,
        },
        ClientControlAction::PeerA2aControl {
            op: "stop_peer_host".to_string(),
            bind_addr: None,
            token: None,
            peer_id: None,
            peer_name: None,
            peer_url: None,
            uri: None,
        },
        ClientControlAction::PeerA2aControl {
            op: "start_a2a_server".to_string(),
            bind_addr: Some("127.0.0.1:0".to_string()),
            token: Some("tok".to_string()),
            peer_id: None,
            peer_name: None,
            peer_url: None,
            uri: None,
        },
        ClientControlAction::PeerA2aControl {
            op: "add_a2a_peer".to_string(),
            bind_addr: None,
            token: Some("tok".to_string()),
            peer_id: None,
            peer_name: Some("p1".to_string()),
            peer_url: Some("http://127.0.0.1:1".to_string()),
            uri: None,
        },
        ClientControlAction::PeerA2aControl {
            op: "probe_peer".to_string(),
            bind_addr: None,
            token: None,
            peer_id: Some("p1".to_string()),
            peer_name: None,
            peer_url: None,
            uri: None,
        },
        ClientControlAction::PeerA2aControl {
            op: "stop_a2a_server".to_string(),
            bind_addr: None,
            token: None,
            peer_id: None,
            peer_name: None,
            peer_url: None,
            uri: None,
        },
    ] {
        let _: Result<Value, String> = state.execute_client_control_action(action);
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
