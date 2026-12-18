use super::*;

#[test]
fn all_eleven_locale_catalogs_have_full_key_parity_and_non_empty_values() {
    let en_catalog: &BTreeMap<String, String> = locale_catalog(AppLocale::En);
    assert!(en_catalog.len() >= 200);
    let mut native_labels: BTreeSet<&'static str> = BTreeSet::new();
    for locale_ref in AppLocale::all_concrete() {
        let locale: AppLocale = *locale_ref;
        let catalog: &BTreeMap<String, String> = locale_catalog(locale);
        assert_eq!(
            catalog.len(),
            en_catalog.len(),
            "key count mismatch for locale {}",
            locale.tag()
        );
        for key in en_catalog.keys() {
            let value: Option<&String> = catalog.get(key);
            assert!(
                value.is_some(),
                "missing key `{key}` in locale {}",
                locale.tag()
            );
            let text: &str = value.map(|item: &String| item.as_str()).unwrap_or("");
            assert!(
                !text.trim().is_empty(),
                "empty translation for key `{key}` in locale {}",
                locale.tag()
            );
            let looked_up: &str = t(locale, key);
            assert_eq!(looked_up, text);
        }
        let native: &'static str = locale_native_label(locale);
        assert!(!native.trim().is_empty());
        let inserted: bool = native_labels.insert(native);
        assert!(inserted, "duplicate native label for {}", locale.tag());
    }
    assert_eq!(native_labels.len(), 11);
    assert_eq!(t(AppLocale::ZhCn, "nonexistent.i18n.key"), "");
    assert_eq!(
        t_or(AppLocale::Ja, "nonexistent.i18n.key", "fallback-label"),
        "fallback-label"
    );
}

#[test]
fn bcp47_posix_and_macos_locale_detection_covers_all_supported_languages() {
    let cases: [(&str, Option<AppLocale>); 38] = [
        ("zh", Some(AppLocale::ZhCn)),
        ("zh-CN", Some(AppLocale::ZhCn)),
        ("zh_CN.UTF-8", Some(AppLocale::ZhCn)),
        ("zh-Hans", Some(AppLocale::ZhCn)),
        ("zh-Hans-CN", Some(AppLocale::ZhCn)),
        ("zh-SG", Some(AppLocale::ZhCn)),
        ("zh-TW", Some(AppLocale::ZhTw)),
        ("zh_TW.UTF-8", Some(AppLocale::ZhTw)),
        ("zh-Hant", Some(AppLocale::ZhTw)),
        ("zh-Hant-TW", Some(AppLocale::ZhTw)),
        ("zh-HK", Some(AppLocale::ZhTw)),
        ("zh-MO", Some(AppLocale::ZhTw)),
        ("ja", Some(AppLocale::Ja)),
        ("ja-JP", Some(AppLocale::Ja)),
        ("ja_JP.UTF-8", Some(AppLocale::Ja)),
        ("ko", Some(AppLocale::Ko)),
        ("ko-KR", Some(AppLocale::Ko)),
        ("ko_KR.UTF-8", Some(AppLocale::Ko)),
        ("es", Some(AppLocale::Es)),
        ("es-ES", Some(AppLocale::Es)),
        ("es-MX", Some(AppLocale::Es)),
        ("fr", Some(AppLocale::Fr)),
        ("fr-FR", Some(AppLocale::Fr)),
        ("fr-CA", Some(AppLocale::Fr)),
        ("de", Some(AppLocale::De)),
        ("de-DE", Some(AppLocale::De)),
        ("de_AT@euro", Some(AppLocale::De)),
        ("pt", Some(AppLocale::Pt)),
        ("pt-BR", Some(AppLocale::Pt)),
        ("pt-PT", Some(AppLocale::Pt)),
        ("ru", Some(AppLocale::Ru)),
        ("ru-RU", Some(AppLocale::Ru)),
        ("ar", Some(AppLocale::Ar)),
        ("ar-SA", Some(AppLocale::Ar)),
        ("en", Some(AppLocale::En)),
        ("en-US", Some(AppLocale::En)),
        ("C", None),
        ("POSIX", None),
    ];
    for (raw, expected) in cases {
        assert_eq!(parse_locale_tag(raw), expected, "tag: {raw}");
    }
    assert_eq!(parse_locale_tag(""), None);
    assert_eq!(parse_locale_tag("zz-ZZ"), None);
    assert_eq!(
        parse_posix_language_list("zz_ZZ:zh_TW:zh_CN:en_US"),
        Some(AppLocale::ZhTw)
    );
    assert_eq!(
        parse_macos_apple_languages("(\n    \"zh-Hans-CN\",\n    \"en-US\"\n)\n"),
        Some(AppLocale::ZhCn)
    );
    assert_eq!(
        parse_macos_apple_languages("(\n    \"zh-Hant-TW\",\n    \"en-US\"\n)\n"),
        Some(AppLocale::ZhTw)
    );
    assert_eq!(
        parse_macos_apple_languages("(\n    \"ja-JP\",\n    \"en-US\"\n)\n"),
        Some(AppLocale::Ja)
    );
}

#[test]
fn startup_default_is_auto_and_resolves_host_system_locale() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let prev_app_locale: Option<String> = env::var(I18N_ENV_APP_LOCALE).ok();
    let defaults: UserPreferences = UserPreferences::default();
    assert_eq!(defaults.get_ui_locale(), AppLocale::Auto);
    unsafe {
        env::set_var(I18N_ENV_APP_LOCALE, "zh-Hans-CN");
    }
    assert_eq!(detect_system_locale(), AppLocale::ZhCn);
    assert_eq!(
        resolve_effective_locale(defaults.get_ui_locale()),
        AppLocale::ZhCn
    );
    assert_eq!(
        t(AppLocale::Auto, I18N_KEY_NAV_CHAT),
        t(AppLocale::ZhCn, I18N_KEY_NAV_CHAT)
    );
    let auto_picker_zh: String = locale_picker_option_label(AppLocale::Auto, AppLocale::ZhCn);
    assert!(auto_picker_zh.contains(locale_native_label(AppLocale::ZhCn)));
    unsafe {
        env::set_var(I18N_ENV_APP_LOCALE, "ja-JP");
    }
    assert_eq!(detect_system_locale(), AppLocale::Ja);
    assert_eq!(resolve_effective_locale(AppLocale::Auto), AppLocale::Ja);
    assert_eq!(resolve_effective_locale(AppLocale::Fr), AppLocale::Fr);
    unsafe {
        env::set_var(I18N_ENV_APP_LOCALE, "ar-SA");
    }
    assert_eq!(detect_system_locale(), AppLocale::Ar);
    assert!(resolve_effective_locale(AppLocale::Auto).is_rtl());
    match prev_app_locale {
        Some(val) => unsafe {
            env::set_var(I18N_ENV_APP_LOCALE, val);
        },
        None => unsafe {
            env::remove_var(I18N_ENV_APP_LOCALE);
        },
    }
}

fn collect_scene_visible_texts(app: &App) -> Vec<String> {
    let mut texts: Vec<String> = Vec::new();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(ref content) = *node.get_kind() {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        texts.push(content.clone());
                    }
                }
            }
        },
        (),
    );
    texts
}

#[test]
fn live_ui_locale_switch_updates_shell_sidebar_and_settings_without_restart() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let prev_app_locale: Option<String> = env::var(I18N_ENV_APP_LOCALE).ok();
    unsafe {
        env::set_var(I18N_ENV_APP_LOCALE, "zh-Hans-CN");
    }
    let home: PathBuf = make_app_temp_dir("i18n-live-home");
    let ws: PathBuf = make_app_temp_dir("i18n-live-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws,
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
    assert_eq!(
        state.get_user_preferences().get_untracked().get_ui_locale(),
        AppLocale::Auto
    );
    assert_eq!(state.active_locale_untracked(), AppLocale::ZhCn);
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = app.run_frames(Some(3)).unwrap();
    let zh_texts: Vec<String> = collect_scene_visible_texts(&app);
    assert!(
        zh_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::ZhCn, I18N_KEY_LOCALE_SECTION_TITLE))
    );
    assert!(
        zh_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::ZhCn, I18N_KEY_SIDEBAR_WORKSPACE))
    );
    assert!(
        zh_texts
            .iter()
            .any(|txt: &String| txt == locale_native_label(AppLocale::Ja))
    );
    state.set_ui_locale(AppLocale::Ja);
    assert_eq!(state.active_locale_untracked(), AppLocale::Ja);
    assert_eq!(
        state.get_user_preferences().get_untracked().get_ui_locale(),
        AppLocale::Ja
    );
    let _: FrameStats = app.run_frames(Some(3)).unwrap();
    let ja_texts: Vec<String> = collect_scene_visible_texts(&app);
    assert!(
        ja_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::Ja, I18N_KEY_LOCALE_SECTION_TITLE))
    );
    assert!(
        ja_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::Ja, I18N_KEY_SIDEBAR_WORKSPACE))
    );
    state.set_ui_locale(AppLocale::En);
    assert_eq!(state.active_locale_untracked(), AppLocale::En);
    let _: FrameStats = app.run_frames(Some(3)).unwrap();
    let en_texts: Vec<String> = collect_scene_visible_texts(&app);
    assert!(
        en_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::En, I18N_KEY_LOCALE_SECTION_TITLE))
    );
    assert!(
        en_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::En, I18N_KEY_SIDEBAR_WORKSPACE))
    );
    match prev_app_locale {
        Some(val) => unsafe {
            env::set_var(I18N_ENV_APP_LOCALE, val);
        },
        None => unsafe {
            env::remove_var(I18N_ENV_APP_LOCALE);
        },
    }
}

#[test]
fn all_builtin_plugins_views_categories_and_analytics_labels_localize_across_locales() {
    let plugin_ids: [&str; 18] = [
        PLUGIN_ID_CORE_CHAT,
        PLUGIN_ID_CORE_MODELS,
        PLUGIN_ID_CORE_PERMISSIONS,
        PLUGIN_ID_CORE_PLUGINS,
        PLUGIN_ID_CORE_THEME,
        PLUGIN_ID_BUILTIN_VOICE,
        PLUGIN_ID_BUILTIN_PEER_BRIDGE,
        PLUGIN_ID_BUILTIN_SWARM,
        PLUGIN_ID_BUILTIN_SKILLS,
        PLUGIN_ID_BUILTIN_EXPLORER,
        PLUGIN_ID_BUILTIN_TERMINAL,
        PLUGIN_ID_BUILTIN_SCHEDULES,
        PLUGIN_ID_BUILTIN_COMMAND_PALETTE,
        PLUGIN_ID_BUILTIN_ANALYTICS,
        PLUGIN_ID_BUILTIN_MEMORY,
        PLUGIN_ID_BUILTIN_DEEPSEARCH,
        PLUGIN_ID_BUILTIN_REPLAY,
        PLUGIN_ID_BUILTIN_COMPUTER_USE,
    ];
    for pid in plugin_ids.into_iter() {
        let en_name: String = localized_plugin_name(AppLocale::En, pid, "fallback");
        let zh_name: String = localized_plugin_name(AppLocale::ZhCn, pid, "fallback");
        let ja_name: String = localized_plugin_name(AppLocale::Ja, pid, "fallback");
        assert_ne!(en_name, "fallback", "missing en plugin name for {pid}");
        assert_ne!(zh_name, "fallback", "missing zh plugin name for {pid}");
        assert_ne!(zh_name, en_name, "untranslated zh plugin name for {pid}");
        assert_ne!(ja_name, "fallback", "missing ja plugin name for {pid}");
        let en_desc: String = localized_plugin_desc(AppLocale::En, pid, "fallback");
        let zh_desc: String = localized_plugin_desc(AppLocale::ZhCn, pid, "fallback");
        assert_ne!(en_desc, "fallback", "missing en plugin desc for {pid}");
        assert_ne!(zh_desc, en_desc, "untranslated zh plugin desc for {pid}");
    }
    let view_ids: [&str; 13] = [
        VIEW_ID_CORE_CHAT,
        VIEW_ID_BUILTIN_SCHEDULES,
        VIEW_ID_BUILTIN_TERMINAL,
        VIEW_ID_BUILTIN_SWARM,
        VIEW_ID_BUILTIN_SKILLS,
        VIEW_ID_CORE_PLUGINS,
        VIEW_ID_ANALYTICS,
        VIEW_ID_VOICE,
        VIEW_ID_MEMORY,
        VIEW_ID_DEEPSEARCH,
        VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS,
        VIEW_ID_REPLAY,
        VIEW_ID_COMPUTER_USE,
    ];
    for vid in view_ids.into_iter() {
        let en_v: String = localized_plugin_view_title(AppLocale::En, vid, "fallback");
        let zh_v: String = localized_plugin_view_title(AppLocale::ZhCn, vid, "fallback");
        assert_ne!(en_v, "fallback", "missing en view title for {vid}");
        assert_ne!(zh_v, en_v, "untranslated zh view title for {vid}");
    }
    for gran in AnalyticsGranularity::all().iter() {
        assert_ne!(
            localized_granularity_label(AppLocale::ZhCn, *gran),
            localized_granularity_label(AppLocale::En, *gran)
        );
    }
    for day in 0..7usize {
        assert_ne!(
            localized_weekday_label(AppLocale::ZhCn, day),
            localized_weekday_label(AppLocale::En, day)
        );
    }
}

#[test]
fn zh_cn_multi_page_ui_sweep_renders_localized_tabs_plugins_and_workbenches() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("i18n-sweep-home");
    let ws: PathBuf = make_app_temp_dir("i18n-sweep-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.set_ui_locale(AppLocale::ZhCn);
    let _: FrameStats = settle_app_animations(&mut app);
    let chat_texts: Vec<String> = collect_scene_visible_texts(&app);
    assert!(
        chat_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::ZhCn, I18N_KEY_NAV_SETTINGS))
    );
    assert!(
        chat_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::ZhCn, I18N_KEY_NAV_PLUGINS))
    );
    assert!(
        !chat_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::ZhCn, I18N_KEY_NAV_PEER_BRIDGE))
    );
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    let set_texts: Vec<String> = collect_scene_visible_texts(&app);
    assert!(
        set_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::ZhCn, I18N_KEY_SETTINGS_TAB_GENERAL))
    );
    assert!(
        set_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::ZhCn, I18N_KEY_SETTINGS_TAB_MODELS))
    );
    assert!(
        set_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::ZhCn, I18N_KEY_SETTINGS_TAB_AGENT))
    );
    state.close_overlay(OverlayLayer::SettingsModal);
    state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    let _: FrameStats = settle_app_animations(&mut app);
    let plg_texts: Vec<String> = collect_scene_visible_texts(&app);
    assert!(
        plg_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::ZhCn, I18N_KEY_PLUGIN_NAME_VOICE))
    );
    assert!(
        plg_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::ZhCn, I18N_KEY_PLUGIN_NAME_PEER_BRIDGE))
    );
    state.select_plugin_view(VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS);
    let _: FrameStats = settle_app_animations(&mut app);
    let peer_texts: Vec<String> = collect_scene_visible_texts(&app);
    assert!(
        peer_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::ZhCn, I18N_KEY_SETTINGS_TAB_EXTENSIONS))
    );
    state.select_plugin_view(VIEW_ID_VOICE);
    let _: FrameStats = settle_app_animations(&mut app);
    let voice_texts: Vec<String> = collect_scene_visible_texts(&app);
    assert!(
        voice_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::ZhCn, I18N_KEY_VOICE_STUDIO_TITLE))
    );
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}
