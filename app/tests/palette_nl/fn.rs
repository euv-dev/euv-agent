use super::*;

fn palette_scene_has_text(app: &App, needle: &str) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|node: &SceneNode| {
                node.get_alive()
                    && (matches!(*node.get_kind(), NodeKind::Text(ref txt) if txt.contains(needle))
                        || node
                            .a11y_props_ref()
                            .is_some_and(|a: &A11yProps| a.get_label().contains(needle)))
            })
        },
        false,
    )
}

fn assert_palette_zero_anomalies(app: &mut App, label: &str) {
    let stats: FrameStats = settle_app_animations(app);
    assert_ne!(stats.get_frame_hash(), 0, "{label}: zero frame hash");
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        report.get_error_count(),
        0,
        "{label} UI anomaly errors: {:?}",
        report.get_findings()
    );
}

#[test]
fn palette_bilingual_cjk_queries_match_theme_memory_and_deepsearch() {
    let candidates: Vec<(String, String)> = vec![
        (
            PAL_ACT_TOGGLE_THEME.to_string(),
            format!("{PAL_ACT_TOGGLE_THEME} {PAL_ACT_TOGGLE_THEME_DESC}"),
        ),
        (
            "/remember".to_string(),
            "/remember Persist a user preference, fact, or reusable playbook to long-term memory."
                .to_string(),
        ),
        (
            "/deepsearch".to_string(),
            "/deepsearch Run multi-file workspace search, deduplicate matches, score relevance."
                .to_string(),
        ),
        (
            PAL_ACT_NEW_THREAD.to_string(),
            format!("{PAL_ACT_NEW_THREAD} {PAL_ACT_NEW_THREAD_DESC}"),
        ),
    ];
    let theme_ranked: Vec<usize> = palette_rank_candidate_indices("深色模式", &candidates);
    assert!(!theme_ranked.is_empty());
    assert_eq!(theme_ranked[0], 0);
    assert!(palette_fuzzy_matches(&candidates[0].1, "深色模式"));
    let mem_ranked: Vec<usize> = palette_rank_candidate_indices("长期记忆", &candidates);
    assert!(!mem_ranked.is_empty());
    assert_eq!(mem_ranked[0], 1);
    assert!(palette_fuzzy_matches(&candidates[1].1, "长期记忆"));
    let search_ranked: Vec<usize> = palette_rank_candidate_indices("代码搜索", &candidates);
    assert!(!search_ranked.is_empty());
    assert_eq!(search_ranked[0], 2);
    assert!(palette_fuzzy_matches(&candidates[2].1, "代码搜索"));
    let no_match: Vec<usize> = palette_rank_candidate_indices("zzzz-nomatch-cov", &candidates);
    assert!(no_match.is_empty());
    assert!(!palette_fuzzy_matches(&candidates[0].1, "zzzz-nomatch-cov"));
}

#[test]
fn palette_exact_and_substring_ascii_matches_outrank_sparse_fallback() {
    let candidates: Vec<(String, String)> = vec![
        (
            "Appearance Switcher".to_string(),
            "Appearance Switcher dark light appearance".to_string(),
        ),
        (
            "theme".to_string(),
            "theme exact trigger command".to_string(),
        ),
        (
            "Toggle Light/Dark Theme".to_string(),
            "Toggle Light/Dark Theme switch light dark".to_string(),
        ),
    ];
    let ranked: Vec<usize> = palette_rank_candidate_indices("theme", &candidates);
    assert!(!ranked.is_empty());
    assert_eq!(ranked[0], 1);
    assert!(ranked.contains(&2));
    let empty_ranked: Vec<usize> = palette_rank_candidate_indices("   ", &candidates);
    assert_eq!(empty_ranked, vec![0, 1, 2]);
    let subseq_ranked: Vec<usize> = palette_rank_candidate_indices("tldt", &candidates);
    assert!(subseq_ranked.contains(&2));
}

#[test]
fn palette_ui_renders_bilingual_cjk_nl_queries_with_zero_anomalies() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("palette-nl-e2e");
    seed_sample_workspace(&ws);
    let mut spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    spec.set_initial_scale(2.0);
    let home: PathBuf = make_app_temp_dir("palette-nl-home");
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.set_ui_locale(AppLocale::En);
    let loc: AppLocale = state.active_locale_untracked();
    state.push_overlay(OverlayLayer::CommandPalette);
    let _: bool = state
        .get_command_palette_query()
        .set("深色模式".to_string());
    assert_palette_zero_anomalies(&mut app, "Command Palette CJK query dark mode");
    assert!(palette_scene_has_text(
        &app,
        t(loc, I18N_KEY_PALETTE_ACT_TOGGLE_THEME)
    ));
    let _: bool = state
        .get_command_palette_query()
        .set("长期记忆".to_string());
    assert_palette_zero_anomalies(&mut app, "Command Palette CJK query memory");
    assert!(palette_scene_has_text(&app, "/remember"));
    let _: bool = state
        .get_command_palette_query()
        .set("代码搜索".to_string());
    assert_palette_zero_anomalies(&mut app, "Command Palette CJK query deepsearch");
    assert!(palette_scene_has_text(&app, "/deepsearch"));
    let _: bool = state
        .get_command_palette_query()
        .set("zzzz-nomatch-cov".to_string());
    assert_palette_zero_anomalies(&mut app, "Command Palette no match");
    assert!(palette_scene_has_text(&app, t(loc, I18N_KEY_PALETTE_EMPTY)));
    state.set_ui_locale(AppLocale::ZhCn);
    let _: bool = state
        .get_command_palette_query()
        .set("长期记忆".to_string());
    assert_palette_zero_anomalies(&mut app, "Command Palette ZhCn query memory");
    assert!(palette_scene_has_text(&app, "/remember"));
    state.close_overlay(OverlayLayer::CommandPalette);
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}
