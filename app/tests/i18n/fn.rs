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

fn extract_sorted_brace_tokens<'a>(text: &'a str, context: &str) -> Vec<&'a str> {
    let mut tokens: Vec<&'a str> = Vec::new();
    let mut open_idx: Option<usize> = None;
    for (idx, ch) in text.char_indices() {
        if ch == '{' {
            assert!(
                open_idx.is_none(),
                "nested opening brace in {context}: {text}"
            );
            open_idx = Some(idx);
        } else if ch == '}' {
            if let Some(start) = open_idx.take() {
                tokens.push(&text[start..=idx]);
            } else {
                panic!("unmatched closing brace in {context}: {text}");
            }
        }
    }
    assert!(open_idx.is_none(), "unclosed brace in {context}: {text}");
    tokens.sort_unstable();
    tokens
}

fn has_ascii_letter_outside_braces(text: &str) -> bool {
    let mut in_brace: bool = false;
    for ch in text.chars() {
        if ch == '{' {
            in_brace = true;
        } else if ch == '}' {
            in_brace = false;
        } else if !in_brace && ch.is_ascii_alphabetic() {
            return true;
        }
    }
    false
}

fn parse_json_top_level_keys(raw: &str) -> Vec<String> {
    let bytes: &[u8] = raw.as_bytes();
    let mut keys: Vec<String> = Vec::new();
    let mut depth: usize = 0;
    let mut idx: usize = 0;
    while idx < bytes.len() {
        let byte: u8 = bytes[idx];
        if byte == b'{' {
            depth += 1;
            idx += 1;
        } else if byte == b'}' {
            depth = depth.saturating_sub(1);
            idx += 1;
        } else if byte == b'"' {
            let start: usize = idx + 1;
            idx = start;
            while idx < bytes.len() {
                if bytes[idx] == b'\\' {
                    idx += 2;
                } else if bytes[idx] == b'"' {
                    break;
                } else {
                    idx += 1;
                }
            }
            let end: usize = idx;
            idx = idx.saturating_add(1);
            if depth == 1 {
                let mut peek: usize = idx;
                while peek < bytes.len() && bytes[peek].is_ascii_whitespace() {
                    peek += 1;
                }
                if peek < bytes.len() && bytes[peek] == b':' {
                    keys.push(raw[start..end].to_string());
                }
            }
        } else {
            idx += 1;
        }
    }
    keys
}

fn parse_i18n_key_constants(raw: &str) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    let mut pending: bool = false;
    for line in raw.lines() {
        let trimmed: &str = line.trim();
        let search_from: Option<usize> = if trimmed.starts_with("pub const I18N_KEY_") {
            pending = true;
            trimmed.find('=')
        } else if pending {
            Some(0)
        } else {
            None
        };
        if let Some(offset) = search_from {
            let tail: &str = &trimmed[offset..];
            if let Some(open_rel) = tail.find('"') {
                let rest: &str = &tail[open_rel + 1..];
                if let Some(close_rel) = rest.find('"') {
                    values.push(rest[..close_rel].to_string());
                    pending = false;
                }
            }
        }
    }
    assert!(!pending, "unterminated pub const I18N_KEY_* declaration");
    values
}

#[test]
fn i18n_catalogs_have_placeholder_parity_balanced_braces_and_no_accidental_en_copies() {
    let en_catalog: &BTreeMap<String, String> = locale_catalog(AppLocale::En);
    assert!(en_catalog.len() >= 1200);
    let allowlist: BTreeSet<&str> = BTreeSet::from([
        "analytics.gran_min",
        "analytics.model_cache_badge",
        "analytics.series_total",
        "approval.auto",
        "approval.yolo",
        "call.cat_badge_client",
        "call.status_ok",
        "chat.snapshot_trigger_manual",
        "chat.topology_legend_peers",
        "chat_modes.worker_plural",
        "chat_modes.worker_singular",
        "common.auto",
        "common.duration_ms",
        "common.pc_prefix",
        "common.version",
        "dyn.streaming_bytes",
        "explorer.mode_code",
        "explorer.mode_diff",
        "export.format_json",
        "export.format_markdown",
        "inspector.filter_mcp",
        "logs.filter_error",
        "logs.filter_info",
        "models.field_id",
        "models.field_name",
        "models.field_url",
        "models.status_title",
        "nav.chat",
        "nav.plugins",
        "nav.terminal",
        "palette.pill_action",
        "plugins.badge_optional",
        "plugins.cat_integration",
        "plugins.cat_orchestration",
        "plugins.page_title",
        "plugins.tab_optional",
        "schedules.btn_details",
        "schedules.overlap_parallel",
        "settings.field_persona",
        "settings.opt_standard",
        "settings.sec_persona",
        "settings.tab_agent",
        "settings.tab_general",
        "sidebar.group_system",
        "skills.scope_btn_global",
        "skills.scope_global",
        "skills.source_url",
        "skills.tab_mcp",
        "status.error",
        "terminal.target_local",
        "voice.btn_bluetooth",
        "voice.session_fallback",
        "voice.title",
    ]);
    for allowed_key in allowlist.iter() {
        assert!(
            en_catalog.contains_key(*allowed_key),
            "stale allowlist key `{allowed_key}`"
        );
    }
    for (key, en_val) in en_catalog.iter() {
        let en_ctx: String = format!("en[{key}]");
        let en_tokens: Vec<&str> = extract_sorted_brace_tokens(en_val, &en_ctx);
        for locale_ref in AppLocale::all_concrete() {
            let locale: AppLocale = *locale_ref;
            if locale == AppLocale::En {
                continue;
            }
            let catalog: &BTreeMap<String, String> = locale_catalog(locale);
            let loc_val: &str = catalog
                .get(key)
                .map(|item: &String| item.as_str())
                .unwrap_or("");
            let loc_ctx: String = format!("{}[{key}]", locale.tag());
            let loc_tokens: Vec<&str> = extract_sorted_brace_tokens(loc_val, &loc_ctx);
            assert_eq!(
                loc_tokens, en_tokens,
                "placeholder mismatch in {loc_ctx}: en={en_val:?} loc={loc_val:?}"
            );
            if !key.starts_with("locale.native.")
                && has_ascii_letter_outside_braces(en_val)
                && loc_val == en_val.as_str()
            {
                assert!(
                    allowlist.contains(key.as_str()),
                    "unexpected untranslated copy in {loc_ctx}: {loc_val:?}"
                );
            }
        }
    }
}

#[test]
fn i18n_key_constants_match_en_catalog_and_locale_files_have_no_duplicate_keys() {
    let manifest_dir: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let const_path: PathBuf = manifest_dir.join("src").join("i18n").join("const.rs");
    let const_src: String = fs::read_to_string(&const_path).expect("read app/src/i18n/const.rs");
    let parsed_consts: Vec<String> = parse_i18n_key_constants(&const_src);
    let mut const_set: BTreeSet<String> = BTreeSet::new();
    for key in parsed_consts.into_iter() {
        assert!(
            const_set.insert(key.clone()),
            "duplicate I18N_KEY_* value `{key}` in app/src/i18n/const.rs"
        );
    }
    let en_catalog: &BTreeMap<String, String> = locale_catalog(AppLocale::En);
    let en_set: BTreeSet<String> = en_catalog.keys().cloned().collect();
    assert_eq!(
        const_set, en_set,
        "I18N_KEY_* constants and en.json keys must match 1:1"
    );
    let locales_dir: PathBuf = manifest_dir.join("assets").join("locales");
    let mut expected_order: Option<Vec<String>> = None;
    for locale_ref in AppLocale::all_concrete() {
        let locale: AppLocale = *locale_ref;
        let json_path: PathBuf = locales_dir.join(format!("{}.json", locale.tag()));
        let raw_json: String = fs::read_to_string(&json_path).expect("read locale json");
        let keys: Vec<String> = parse_json_top_level_keys(&raw_json);
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for key in keys.iter() {
            assert!(
                seen.insert(key.as_str()),
                "duplicate JSON key `{key}` in {}.json",
                locale.tag()
            );
        }
        assert_eq!(
            keys.len(),
            en_catalog.len(),
            "top-level JSON key count mismatch in {}.json",
            locale.tag()
        );
        if let Some(order) = expected_order.as_ref() {
            assert_eq!(
                &keys,
                order,
                "JSON key order differs in {}.json",
                locale.tag()
            );
        } else {
            expected_order = Some(keys);
        }
    }
}

#[test]
fn i18n_labels_and_plugin_view_titles_cover_all_eleven_locales() {
    let slash_triggers: [&str; 62] = [
        I18N_SLASH_SWARM,
        I18N_SLASH_GOAL,
        I18N_SLASH_LOOP,
        I18N_SLASH_PLAN,
        I18N_SLASH_YOLO,
        I18N_SLASH_SENDMODE,
        I18N_SLASH_MODE,
        I18N_SLASH_ASK,
        I18N_SLASH_AUTO,
        I18N_SLASH_MODEL,
        I18N_SLASH_MODELS,
        I18N_SLASH_ATTACH,
        I18N_SLASH_EXPORT,
        I18N_SLASH_MCP,
        I18N_SLASH_SKILLS,
        I18N_SLASH_CLEAR,
        I18N_SLASH_NEW,
        I18N_SLASH_STATUS,
        I18N_SLASH_DIFF,
        I18N_SLASH_RUN,
        I18N_SLASH_CLONE,
        I18N_SLASH_CHARTER,
        I18N_SLASH_COORD,
        I18N_SLASH_SETTINGS,
        I18N_SLASH_HELP,
        I18N_SLASH_AGENT,
        I18N_SLASH_ANALYTICS,
        I18N_SLASH_COMPACT,
        I18N_SLASH_COMPUTER,
        I18N_SLASH_CONNECT,
        I18N_SLASH_DEEPSEARCH,
        I18N_SLASH_DISCONNECT,
        I18N_SLASH_EDIT,
        I18N_SLASH_EFFORT,
        I18N_SLASH_EVALS,
        I18N_SLASH_EXEC,
        I18N_SLASH_FORGET,
        I18N_SLASH_GIT,
        I18N_SLASH_HARNESS,
        I18N_SLASH_HOST,
        I18N_SLASH_LISTEN,
        I18N_SLASH_LOAD,
        I18N_SLASH_LS,
        I18N_SLASH_MEMORY,
        I18N_SLASH_PALETTE,
        I18N_SLASH_PEERS,
        I18N_SLASH_PERMISSIONS,
        I18N_SLASH_PLUGINS,
        I18N_SLASH_READ,
        I18N_SLASH_RECALL,
        I18N_SLASH_RELOAD,
        I18N_SLASH_REMEMBER,
        I18N_SLASH_REPLAY,
        I18N_SLASH_RULES,
        I18N_SLASH_SCHEDULE,
        I18N_SLASH_SEARCH,
        I18N_SLASH_SPEAK,
        I18N_SLASH_STATS,
        I18N_SLASH_STT,
        I18N_SLASH_THEME,
        I18N_SLASH_UNLOAD,
        I18N_SLASH_VOICE,
    ];
    let added_view_ids: [&str; 9] = [
        VIEW_ID_BUILTIN_COMMAND_PALETTE_MODAL,
        VIEW_ID_BUILTIN_COMMAND_PALETTE_HEADER,
        VIEW_ID_BUILTIN_EXPLORER_PANE,
        VIEW_ID_BUILTIN_EXPLORER_VIEWER,
        VIEW_ID_CORE_MODELS_MODAL,
        VIEW_ID_CORE_MODELS_HEADER,
        VIEW_ID_CORE_PERMISSIONS_HEADER,
        VIEW_ID_CORE_THEME_SETTINGS,
        VIEW_ID_CORE_THEME_HEADER,
    ];
    let sentinel: &str = "__fallback__";
    for locale_ref in AppLocale::all_concrete() {
        let locale: AppLocale = *locale_ref;
        for mode in [
            PermissionMode::AskAlways,
            PermissionMode::PlanReadOnly,
            PermissionMode::AcceptEdits,
            PermissionMode::AutoSafe,
            PermissionMode::Yolo,
        ] {
            let label: &str = I18nLabels::permission_mode(locale, mode);
            assert!(!label.trim().is_empty() && !label.contains('{') && !label.contains('}'));
        }
        let native_lbl: &str = I18nLabels::harness_kind(locale, AgentHarnessKind::Native);
        assert!(!native_lbl.trim().is_empty());
        for (harness, brand) in [
            (AgentHarnessKind::ClaudeCode, HARNESS_LABEL_CLAUDE),
            (AgentHarnessKind::Codex, HARNESS_LABEL_CODEX),
            (AgentHarnessKind::GeminiCli, HARNESS_LABEL_GEMINI),
            (AgentHarnessKind::Antigravity, HARNESS_LABEL_AGY),
            (AgentHarnessKind::OpenCode, HARNESS_LABEL_OPENCODE),
        ] {
            assert_eq!(I18nLabels::harness_kind(locale, harness), brand);
        }
        for tier in [
            BudgetTier::Normal,
            BudgetTier::AggressiveFold,
            BudgetTier::CompactRequired,
        ] {
            let base: &str = I18nLabels::budget_tier(locale, tier);
            assert!(!base.trim().is_empty());
            let default_fmt: String = I18nLabels::budget_tier_for_threshold(locale, tier, 0);
            let custom_fmt: String = I18nLabels::budget_tier_for_threshold(locale, tier, 75);
            assert!(default_fmt.contains("90") && !default_fmt.contains('{'));
            assert!(custom_fmt.contains("75") && !custom_fmt.contains('{'));
        }
        for trigger in [
            SessionSnapshotTrigger::Manual,
            SessionSnapshotTrigger::AutoBeforeClear,
            SessionSnapshotTrigger::AutoBeforeCompact,
            SessionSnapshotTrigger::AutoBeforeRollback,
        ] {
            let label: &str = I18nLabels::snapshot_trigger(locale, trigger);
            assert!(!label.trim().is_empty() && !label.contains('{'));
        }
        for task_state in [
            AsyncSubAgentTaskState::Queued,
            AsyncSubAgentTaskState::Running,
            AsyncSubAgentTaskState::Waiting,
            AsyncSubAgentTaskState::Completed,
            AsyncSubAgentTaskState::Failed,
            AsyncSubAgentTaskState::TimedOut,
            AsyncSubAgentTaskState::Cancelled,
        ] {
            let label: &str = I18nLabels::async_subagent_task_state(locale, task_state);
            assert!(!label.trim().is_empty() && !label.contains('{'));
        }
        for worker_state in [
            SwarmWorkerState::Working,
            SwarmWorkerState::Waiting,
            SwarmWorkerState::Done,
            SwarmWorkerState::Killed,
        ] {
            let label: &str = I18nLabels::swarm_worker_state(locale, worker_state);
            assert!(!label.trim().is_empty() && !label.contains('{'));
        }
        for category in [
            AgentCallCategory::SkillLoad,
            AgentCallCategory::McpCall,
            AgentCallCategory::ToolCall,
            AgentCallCategory::ClientControl,
        ] {
            let badge: &str = I18nLabels::agent_call_category_badge(locale, category);
            let display: &str = I18nLabels::agent_call_category_display(locale, category);
            assert!(!badge.trim().is_empty() && !display.trim().is_empty());
        }
        for status in [
            AgentCallStatus::Running,
            AgentCallStatus::Succeeded,
            AgentCallStatus::Failed,
            AgentCallStatus::AwaitingApproval,
            AgentCallStatus::Cancelled,
        ] {
            let badge: &str = I18nLabels::agent_call_status_badge(locale, status);
            assert!(!badge.trim().is_empty() && !badge.contains('{'));
        }
        for resolution in [
            SkillCollisionResolution::KeepExisting,
            SkillCollisionResolution::OverwriteIncoming,
            SkillCollisionResolution::AutoRename,
        ] {
            let label: &str = I18nLabels::skill_collision_resolution(locale, resolution);
            assert!(!label.trim().is_empty() && !label.contains('{'));
        }
        assert!(
            !I18nLabels::skill_source_label(locale, true)
                .trim()
                .is_empty()
        );
        assert!(
            !I18nLabels::skill_source_label(locale, false)
                .trim()
                .is_empty()
        );
        for scope in [
            SkillInstallScope::GlobalDotAgents,
            SkillInstallScope::WorkspaceDotAgents,
        ] {
            assert!(
                !I18nLabels::skill_install_scope(locale, scope)
                    .trim()
                    .is_empty()
            );
        }
        for slash in slash_triggers.iter() {
            let hint: String = I18nLabels::slash_suggestion_hint(locale, slash, sentinel);
            assert!(!hint.trim().is_empty() && hint != sentinel);
            let desc: String = I18nLabels::slash_command_description(locale, slash, sentinel);
            assert!(!desc.trim().is_empty() && !desc.starts_with('/'));
        }
        assert_eq!(
            I18nLabels::slash_suggestion_hint(locale, "/unknown_cmd", sentinel),
            sentinel
        );
        for view_id in added_view_ids.iter() {
            let title: String = localized_plugin_view_title(locale, view_id, sentinel);
            assert!(!title.trim().is_empty() && title != sentinel);
        }
        assert_eq!(
            localized_plugin_view_title(locale, "custom.unknown.view", sentinel),
            sentinel
        );
    }
    assert_ne!(
        I18nLabels::permission_mode(AppLocale::En, PermissionMode::AskAlways),
        I18nLabels::permission_mode(AppLocale::ZhCn, PermissionMode::AskAlways)
    );
    assert_ne!(
        I18nLabels::harness_kind(AppLocale::En, AgentHarnessKind::Native),
        I18nLabels::harness_kind(AppLocale::ZhCn, AgentHarnessKind::Native)
    );
    assert_ne!(
        I18nLabels::budget_tier(AppLocale::En, BudgetTier::Normal),
        I18nLabels::budget_tier(AppLocale::ZhCn, BudgetTier::Normal)
    );
    assert_ne!(
        I18nLabels::snapshot_trigger(AppLocale::En, SessionSnapshotTrigger::Manual),
        I18nLabels::snapshot_trigger(AppLocale::ZhCn, SessionSnapshotTrigger::Manual)
    );
    assert_ne!(
        I18nLabels::async_subagent_task_state(AppLocale::En, AsyncSubAgentTaskState::TimedOut),
        I18nLabels::async_subagent_task_state(AppLocale::ZhCn, AsyncSubAgentTaskState::TimedOut)
    );
    assert_ne!(
        I18nLabels::swarm_worker_state(AppLocale::En, SwarmWorkerState::Killed),
        I18nLabels::swarm_worker_state(AppLocale::ZhCn, SwarmWorkerState::Killed)
    );
    assert_ne!(
        I18nLabels::agent_call_category_display(AppLocale::En, AgentCallCategory::ToolCall),
        I18nLabels::agent_call_category_display(AppLocale::ZhCn, AgentCallCategory::ToolCall)
    );
    assert_ne!(
        I18nLabels::agent_call_status_badge(AppLocale::En, AgentCallStatus::AwaitingApproval),
        I18nLabels::agent_call_status_badge(AppLocale::ZhCn, AgentCallStatus::AwaitingApproval)
    );
    assert_ne!(
        I18nLabels::skill_collision_resolution(
            AppLocale::En,
            SkillCollisionResolution::KeepExisting
        ),
        I18nLabels::skill_collision_resolution(
            AppLocale::ZhCn,
            SkillCollisionResolution::KeepExisting
        )
    );
    assert_ne!(
        I18nLabels::skill_source_label(AppLocale::En, false),
        I18nLabels::skill_source_label(AppLocale::ZhCn, false)
    );
    assert_ne!(
        I18nLabels::skill_install_scope(AppLocale::En, SkillInstallScope::WorkspaceDotAgents),
        I18nLabels::skill_install_scope(AppLocale::ZhCn, SkillInstallScope::WorkspaceDotAgents)
    );
    assert_ne!(
        I18nLabels::slash_suggestion_hint(AppLocale::En, I18N_SLASH_HELP, ""),
        I18nLabels::slash_suggestion_hint(AppLocale::ZhCn, I18N_SLASH_HELP, "")
    );
    assert_ne!(
        localized_plugin_view_title(AppLocale::En, VIEW_ID_BUILTIN_EXPLORER_PANE, ""),
        localized_plugin_view_title(AppLocale::ZhCn, VIEW_ID_BUILTIN_EXPLORER_PANE, "")
    );
}

#[test]
fn i18n_t_replace_and_zh_cn_ar_wave_b2_surfaces_localize_without_fallback() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    for locale_ref in AppLocale::all_concrete() {
        let locale: AppLocale = *locale_ref;
        let q_msg: String = t_replace(
            locale,
            I18N_KEY_DYN_QUESTIONNAIRE_SELECTED,
            &[(I18N_PH_ID, "q1"), (I18N_PH_CHOICE, "optA")],
        );
        assert!(q_msg.contains("q1") && q_msg.contains("optA") && !q_msg.contains('{'));
        let meta_msg: String = t_replace(
            locale,
            I18N_KEY_SCHEDULES_CARD_META,
            &[
                (I18N_PH_RUNS, "3"),
                (I18N_PH_LAST, "10:00"),
                (I18N_PH_DURATION, "2s"),
                (I18N_PH_NEXT, "11:00"),
                (I18N_PH_STATE, "OK"),
                (I18N_PH_FAILS, ""),
            ],
        );
        assert!(
            meta_msg.contains('3')
                && meta_msg.contains("10:00")
                && meta_msg.contains("11:00")
                && !meta_msg.contains('{')
                && !meta_msg.contains('}')
        );
        let sb_err: String = t_replace(
            locale,
            I18N_KEY_SANDBOX_ERR_WORKSPACE_OUTSIDE_ROOTS,
            &[(I18N_PH_PATH, "/tmp/out")],
        );
        assert!(sb_err.contains("/tmp/out") && !sb_err.contains('{'));
    }
    let sample_keys: [&str; 8] = [
        I18N_KEY_EXPLORER_A11Y_MOBILE_FILES,
        I18N_KEY_VOICE_DEFAULT_TEST_TEXT,
        I18N_KEY_DYN_GATE_FALLBACK_TITLE,
        I18N_KEY_SKILLS_RESOLUTION_KEEP,
        I18N_KEY_SANDBOX_SEC_TITLE,
        I18N_KEY_SANDBOX_REQUIRE_OS_LABEL,
        I18N_KEY_SANDBOX_ERR_WORKSPACE_OUTSIDE_ROOTS,
        I18N_KEY_CHAT_SNAPSHOT_UNCHANGED,
    ];
    for key in sample_keys.iter() {
        let en_val: &str = t(AppLocale::En, key);
        for locale in [AppLocale::ZhCn, AppLocale::Ar] {
            let loc_val: &str = t(locale, key);
            assert!(!loc_val.trim().is_empty() && loc_val != en_val);
        }
    }
    let en_record: &str = t(AppLocale::En, I18N_KEY_VOICE_BTN_RECORD_MIC);
    for locale in [AppLocale::ZhCn, AppLocale::Ar] {
        let home: PathBuf = make_app_temp_dir("i18n-b2-home");
        let ws: PathBuf = make_app_temp_dir("i18n-b2-ws");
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
        state.set_ui_locale(locale);
        state.select_plugin_view(VIEW_ID_VOICE);
        let _: FrameStats = settle_app_animations(&mut app);
        let texts: Vec<String> = collect_scene_visible_texts(&app);
        let expected_record: &str = t(locale, I18N_KEY_VOICE_BTN_RECORD_MIC);
        assert!(texts.iter().any(|txt: &String| txt == expected_record));
        assert!(!texts.iter().any(|txt: &String| txt == en_record));
        drop(app);
        drop(state);
        ReactiveRuntime::reset();
        let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
        let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    }
}

fn i18n_cov_node_visible(tree: &SceneTree, node_id: NodeId) -> bool {
    let mut current: Option<NodeId> = Some(node_id);
    while let Some(nid) = current {
        let Some(node) = tree.get_node(nid) else {
            return false;
        };
        if !node.get_alive() || node.style_ref().get_layout().get_display() == Display::None {
            return false;
        }
        current = node.parent_id();
    }
    true
}

fn i18n_cov_find_node(app: &App, label: &str, exact: bool) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut a11y_hits: Vec<(f32, f32, usize, NodeId)> = Vec::new();
            let mut text_fallback: Option<NodeId> = None;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !i18n_cov_node_visible(tree, nid) {
                    continue;
                }
                let Some(bounds) = tree.node_screen_bounds(nid) else {
                    continue;
                };
                if bounds.get_width() <= 0.0 || bounds.get_height() <= 0.0 {
                    continue;
                }
                let a11y_matches: bool = node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    if exact {
                        a.get_label() == label
                    } else {
                        a.get_label().contains(label)
                    }
                });
                if a11y_matches {
                    a11y_hits.push((bounds.get_y(), bounds.get_x(), idx, nid));
                    continue;
                }
                if text_fallback.is_none()
                    && let NodeKind::Text(ref txt) = *node.get_kind()
                {
                    let matched: bool = if exact {
                        txt.trim() == label
                    } else {
                        txt.contains(label)
                    };
                    if matched {
                        text_fallback = Some(node.parent_id().unwrap_or(nid));
                    }
                }
            }
            a11y_hits.sort_by(
                |a: &(f32, f32, usize, NodeId), b: &(f32, f32, usize, NodeId)| {
                    a.0.total_cmp(&b.0)
                        .then_with(|| a.1.total_cmp(&b.1))
                        .then_with(|| a.2.cmp(&b.2))
                },
            );
            a11y_hits
                .first()
                .map(|entry: &(f32, f32, usize, NodeId)| entry.3)
                .or(text_fallback)
        },
        None,
    )
}

fn i18n_cov_scroll_into_view(app: &mut App, node_id: NodeId) {
    let vp_w: f32 = app.get_window_state().get_logical_width();
    let vp_h: f32 = app.get_window_state().get_logical_height();
    let sx: f32 = vp_w * 0.55;
    let sy: f32 = vp_h * 0.5;
    let wid: WindowId = app.get_window_state().get_id();
    for _ in 0..10 {
        let bounds_opt: Option<Rect> = app
            .get_scene()
            .with_read(|tree: &SceneTree| tree.node_screen_bounds(node_id), None);
        let Some(bounds) = bounds_opt else {
            return;
        };
        let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
        if cy >= 80.0 && cy <= vp_h - 80.0 {
            return;
        }
        let delta_y: f32 = cy - sy;
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(sx, sy)));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, delta_y)));
        let _: FrameStats = app.step_frame().unwrap();
    }
}

fn i18n_cov_click(app: &mut App, label: &str, exact: bool) {
    let nid: NodeId = i18n_cov_find_node(app, label, exact)
        .unwrap_or_else(|| panic!("missing visible control `{label}`"));
    i18n_cov_scroll_into_view(app, nid);
    let bounds: Rect = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.node_screen_bounds(nid), None)
        .expect("missing bounds for click");
    let x: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let y: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::mouse(x, y);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
}

#[test]
fn round10_schedules_inspector_run_history_and_creator_coverage() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("i18n-r10-sched-home");
    let ws: PathBuf = make_app_temp_dir("i18n-r10-sched-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        3200,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let loc: AppLocale = AppLocale::En;
    state.set_ui_locale(loc);
    let now_epoch: u64 = current_epoch_secs();
    let mut run_fail: ScheduledTaskRunRecord = ScheduledTaskRunRecord::new(
        "run-cov-fail".to_string(),
        "sched-cov-1".to_string(),
        "10:00:00".to_string(),
        "10:01:05".to_string(),
        65_000,
        ScheduledTaskRunState::Failed,
    );
    let _: &mut ScheduledTaskRunRecord = run_fail
        .set_retry_attempt(1)
        .set_output_preview("Step 2 failed output".to_string())
        .set_error(Some("network timeout".to_string()));
    let run_ok: ScheduledTaskRunRecord = ScheduledTaskRunRecord::new(
        "run-cov-ok".to_string(),
        "sched-cov-1".to_string(),
        "09:00:00".to_string(),
        "09:00:01".to_string(),
        420,
        ScheduledTaskRunState::Succeeded,
    );
    let mut t1: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-cov-1".to_string(),
        "Audit Main".to_string(),
        "/status".to_string(),
        300,
        true,
    );
    let _: &mut ScheduledAgentTask = t1
        .set_overlap_policy(ScheduleOverlapPolicy::SkipIfRunning)
        .set_last_status("Succeeded".to_string())
        .set_last_run_at("10:01:05".to_string())
        .set_next_run_epoch_secs(now_epoch.saturating_add(30))
        .set_last_duration_ms(65_000)
        .set_dedicated_thread_id(Some("thr-cov-1".to_string()))
        .set_checkpoint_summary("step 2 verified".to_string())
        .set_run_count(2)
        .set_run_history(vec![run_fail, run_ok]);
    let mut t2: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-cov-2".to_string(),
        "Paused Job".to_string(),
        "/status".to_string(),
        300,
        false,
    );
    let _: &mut ScheduledAgentTask = t2
        .set_overlap_policy(ScheduleOverlapPolicy::QueueOne)
        .set_next_run_epoch_secs(now_epoch.saturating_add(3600));
    let mut t3: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-cov-3".to_string(),
        "Running Job".to_string(),
        "/status".to_string(),
        300,
        true,
    );
    let _: &mut ScheduledAgentTask = t3
        .set_overlap_policy(ScheduleOverlapPolicy::AllowConcurrent)
        .set_last_status("Running".to_string())
        .set_next_run_epoch_secs(now_epoch.saturating_add(3600));
    let mut t4: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-cov-4".to_string(),
        "Queued Job".to_string(),
        "/status".to_string(),
        300,
        true,
    );
    let _: &mut ScheduledAgentTask = t4
        .set_last_status("Queued".to_string())
        .set_next_run_epoch_secs(now_epoch.saturating_add(3600));
    let mut t5: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-cov-5".to_string(),
        "Retrying Job".to_string(),
        "/status".to_string(),
        300,
        true,
    );
    let _: &mut ScheduledAgentTask = t5
        .set_last_status("Failed".to_string())
        .set_max_retries(3)
        .set_consecutive_failures(1)
        .set_next_run_epoch_secs(now_epoch.saturating_add(3600));
    let _: bool = state.get_scheduled_tasks().set(vec![t1, t2, t3, t4, t5]);
    state.select_plugin_view(VIEW_ID_BUILTIN_SCHEDULES);
    let _: FrameStats = settle_app_animations(&mut app);
    let runs_two_lbl: String = t_replace(
        loc,
        I18N_KEY_SCHEDULES_RUNS_HEADING,
        &[(I18N_PH_COUNT, "2")],
    );
    i18n_cov_click(&mut app, &runs_two_lbl, true);
    i18n_cov_click(&mut app, "run-cov-fail", false);
    let texts_fail: Vec<String> = collect_scene_visible_texts(&app);
    assert!(
        texts_fail
            .iter()
            .any(|txt: &String| txt == "Step 2 failed output")
    );
    assert!(
        texts_fail
            .iter()
            .any(|txt: &String| txt == "network timeout")
    );
    i18n_cov_click(&mut app, t(loc, I18N_KEY_CHAT_BTN_COPY), true);
    let texts_copied: Vec<String> = collect_scene_visible_texts(&app);
    assert!(
        texts_copied
            .iter()
            .any(|txt: &String| txt == t(loc, I18N_KEY_CHAT_BTN_COPIED))
    );
    i18n_cov_click(&mut app, "run-cov-ok", false);
    let texts_ok: Vec<String> = collect_scene_visible_texts(&app);
    assert!(
        texts_ok
            .iter()
            .any(|txt: &String| txt == t(loc, I18N_KEY_SCHEDULES_EMPTY_RUN_PAYLOAD))
    );
    i18n_cov_click(&mut app, t(loc, I18N_KEY_SCHEDULES_BTN_HIDE_FULL), true);
    let details_lbl: &str = t(loc, I18N_KEY_SCHEDULES_BTN_DETAILS);
    for _ in 0..4 {
        i18n_cov_click(&mut app, details_lbl, true);
    }
    i18n_cov_click(&mut app, t(loc, I18N_KEY_SCHEDULES_BTN_NEW), true);
    let _: bool = state
        .get_schedule_form_name()
        .set("nightly-cov".to_string());
    let _: bool = state.get_schedule_form_prompt().set("/status".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    i18n_cov_click(&mut app, t(loc, I18N_KEY_SCHEDULES_BTN_ADD), true);
    assert_eq!(state.get_scheduled_tasks().get_untracked().len(), 6);
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn round10_dynamic_renderer_fallbacks_and_empty_swarm_board_coverage() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    listener.set_nonblocking(true).unwrap();
    let stop_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let server_stop: Arc<AtomicBool> = Arc::clone(&stop_flag);
    let server: JoinHandle<()> = spawn(move || {
        let resp: &str =
            "HTTP/1.1 404 Not Found\r\nContent-Length: 4\r\nConnection: close\r\n\r\nnope";
        while !server_stop.load(Ordering::Acquire) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _: Result<(), io::Error> =
                        stream.set_read_timeout(Some(Duration::from_millis(500)));
                    let mut req_buf: [u8; 1024] = [0u8; 1024];
                    let _: usize = stream.read(&mut req_buf).unwrap_or(0);
                    let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                }
                Err(err) if err.kind() == ErrorKind::WouldBlock => {
                    sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });
    let home: PathBuf = make_app_temp_dir("i18n-r10-dyn-home");
    let ws: PathBuf = make_app_temp_dir("i18n-r10-dyn-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        2600,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let loc: AppLocale = AppLocale::En;
    state.set_ui_locale(loc);
    state.select_plugin_view(VIEW_ID_CORE_CHAT);
    let _: bool = state
        .get_swarm_board_snapshot()
        .set(SwarmBoardSnapshot::default());
    let _: bool = state
        .get_chat_execution_mode()
        .set(ChatExecutionMode::Swarm {
            title: String::new(),
            board_open: true,
        });
    let _: FrameStats = settle_app_animations(&mut app);
    let swarm_texts: Vec<String> = collect_scene_visible_texts(&app);
    assert!(
        swarm_texts
            .iter()
            .any(|txt: &String| txt == t(loc, I18N_KEY_CHAT_MODES_EMPTY_WORKERS))
    );
    assert!(
        swarm_texts
            .iter()
            .any(|txt: &String| txt == t(loc, I18N_KEY_CHAT_MODES_EMPTY_MESSAGES))
    );
    let _: bool = state
        .get_chat_execution_mode()
        .set(ChatExecutionMode::Standard);
    let fail_url: String = format!("http://{addr}/fail");
    let live_spec: Value = json!({
        "component": "live_euv_app",
        "app_id": "",
        "title": "",
        "initial_state": {},
        "root": {
            "type": "column",
            "children": [
                { "type": "button", "label": "" },
                { "type": "collapsible", "title": "" },
                { "type": "viewport3d", "title": "" },
                { "type": "button", "label": "CovCopy", "action_id": "copy_it" },
                { "type": "button", "label": "CovFetchFail", "action_id": "fetch_fail" }
            ]
        },
        "handlers": {
            "copy_it": [
                { "op": "copy_text", "text_expr": "\"cov-clipboard\"" }
            ],
            "fetch_fail": [
                {
                    "op": "http_fetch",
                    "url_expr": format!("\"{fail_url}\""),
                    "target_key": "out"
                }
            ]
        }
    });
    let live_block: DynamicUiBlock = from_str::<DynamicUiBlock>(&live_spec.to_string()).unwrap();
    let blocks: Vec<DynamicUiBlock> = vec![
        DynamicUiBlock::ProgressCard {
            title: "Syncing".to_string(),
            detail: "Halfway".to_string(),
            progress: 0.5,
            tone: DynamicTone::Primary,
        },
        DynamicUiBlock::ProgressCard {
            title: "Finished".to_string(),
            detail: "All done".to_string(),
            progress: 1.0,
            tone: DynamicTone::Success,
        },
        DynamicUiBlock::Questionnaire {
            id: "q-cov".to_string(),
            prompt: "Pick one".to_string(),
            options: vec!["AlphaChoice".to_string(), "BetaChoice".to_string()],
        },
        live_block,
    ];
    state.push_chat_turn(
        ChatRole::Assistant,
        "Assistant",
        "Coverage blocks".to_string(),
        blocks,
    );
    let _: FrameStats = settle_app_animations(&mut app);
    let dyn_texts: Vec<String> = collect_scene_visible_texts(&app);
    assert!(
        dyn_texts
            .iter()
            .any(|txt: &String| txt.contains(t(loc, I18N_KEY_DYN_PROGRESS_RUNNING)))
    );
    assert!(
        dyn_texts
            .iter()
            .any(|txt: &String| txt.contains(t(loc, I18N_KEY_DYN_PROGRESS_COMPLETE)))
    );
    assert!(
        dyn_texts
            .iter()
            .any(|txt: &String| txt.contains(t(loc, I18N_KEY_DYN_BADGE_LIVE_EUV_APP)))
    );
    assert!(
        dyn_texts
            .iter()
            .any(|txt: &String| txt.contains(t(loc, I18N_KEY_DYN_VIEWPORT3D_TITLE)))
    );
    i18n_cov_click(&mut app, "AlphaChoice", true);
    i18n_cov_click(&mut app, "CovCopy", true);
    let copied_texts: Vec<String> = collect_scene_visible_texts(&app);
    assert!(
        copied_texts
            .iter()
            .any(|txt: &String| txt.contains(t(loc, I18N_KEY_COMMON_COPIED_CLIPBOARD)))
    );
    i18n_cov_click(&mut app, "CovFetchFail", true);
    let err_prefix: &str = t(loc, I18N_KEY_DYN_ERR_LOGIC_PREFIX);
    let mut fetch_err_seen: bool = false;
    for _ in 0..100 {
        let _: bool = state.poll_dynamic_fetches();
        let _: FrameStats = app.step_frame().unwrap();
        let texts_now: Vec<String> = collect_scene_visible_texts(&app);
        if texts_now
            .iter()
            .any(|txt: &String| txt.contains(err_prefix))
        {
            fetch_err_seen = true;
            break;
        }
        sleep(Duration::from_millis(20));
    }
    assert!(fetch_err_seen, "expected HttpFetch error prefix toast");
    let _: bool = state
        .get_dynamic_blocks()
        .set(vec![DynamicUiBlock::ApprovalGate {
            approval_id: "ap-cov-1".to_string(),
            title: String::new(),
            command_or_path: "echo ok".to_string(),
            risk_summary: String::new(),
            allow_yolo_shortcut: false,
        }]);
    let _: FrameStats = settle_app_animations(&mut app);
    let gate_texts: Vec<String> = collect_scene_visible_texts(&app);
    assert!(
        gate_texts
            .iter()
            .any(|txt: &String| txt == t(loc, I18N_KEY_DYN_GATE_FALLBACK_TITLE))
    );
    assert!(
        gate_texts
            .iter()
            .any(|txt: &String| txt == t(loc, I18N_KEY_DYN_GATE_DEFAULT_RISK))
    );
    let _: bool = state.get_dynamic_blocks().set(Vec::new());
    stop_flag.store(true, Ordering::Release);
    server.join().unwrap();
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

fn i18n_gate_has_han(text: &str) -> bool {
    text.chars()
        .any(|ch: char| ('\u{4E00}'..='\u{9FFF}').contains(&ch))
}

fn i18n_gate_has_kana(text: &str) -> bool {
    text.chars()
        .any(|ch: char| ('\u{3040}'..='\u{30FF}').contains(&ch))
}

fn i18n_gate_has_hangul(text: &str) -> bool {
    text.chars()
        .any(|ch: char| ('\u{AC00}'..='\u{D7A3}').contains(&ch))
}

fn i18n_gate_has_cyrillic(text: &str) -> bool {
    text.chars()
        .any(|ch: char| ('\u{0400}'..='\u{04FF}').contains(&ch))
}

fn i18n_gate_has_arabic(text: &str) -> bool {
    text.chars()
        .any(|ch: char| ('\u{0600}'..='\u{06FF}').contains(&ch))
}

fn i18n_gate_strip_backticks(text: &str) -> String {
    let mut out: String = String::with_capacity(text.len());
    let mut in_code: bool = false;
    for ch in text.chars() {
        if ch == '`' {
            in_code = !in_code;
        } else if !in_code {
            out.push(ch);
        }
    }
    out
}

fn i18n_gate_contains_whole_ascii_word(text: &str, needle: &str) -> bool {
    let lower: String = text.to_ascii_lowercase();
    let needle_lower: String = needle.to_ascii_lowercase();
    let bytes: &[u8] = lower.as_bytes();
    let nlen: usize = needle_lower.len();
    if nlen == 0 || bytes.len() < nlen {
        return false;
    }
    let mut start: usize = 0;
    while let Some(rel) = lower[start..].find(needle_lower.as_str()) {
        let pos: usize = start + rel;
        let end: usize = pos + nlen;
        let left_ok: bool = pos == 0 || !bytes[pos - 1].is_ascii_alphanumeric();
        let right_ok: bool = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
        if left_ok && right_ok {
            return true;
        }
        start = pos + 1;
    }
    false
}

fn i18n_gate_allowed_exact_keys_for_locale(locale: AppLocale) -> BTreeSet<&'static str> {
    let mut set: BTreeSet<&'static str> = BTreeSet::from([
        "approval.yolo",
        "chat.topology_legend_peers",
        "export.format_json",
        "export.format_markdown",
        "inspector.filter_mcp",
        "skills.source_url",
        "skills.tab_mcp",
        "voice.title",
    ]);
    match locale {
        AppLocale::Ru => {
            let _: bool = set.insert("models.field_id");
        }
        AppLocale::Ja | AppLocale::Ko => {
            let _: bool = set.insert("models.field_id");
            let _: bool = set.insert("common.pc_prefix");
        }
        AppLocale::De => {
            let extra: [&str; 28] = [
                "analytics.gran_min",
                "analytics.model_cache_badge",
                "call.cat_badge_client",
                "call.status_ok",
                "common.auto",
                "common.pc_prefix",
                "common.version",
                "explorer.mode_code",
                "logs.filter_info",
                "models.field_id",
                "models.field_name",
                "models.status_title",
                "nav.chat",
                "nav.plugins",
                "nav.terminal",
                "plugins.badge_optional",
                "plugins.cat_integration",
                "plugins.page_title",
                "plugins.tab_optional",
                "schedules.btn_details",
                "schedules.overlap_parallel",
                "settings.opt_standard",
                "settings.sec_persona",
                "settings.tab_agent",
                "sidebar.group_system",
                "skills.scope_btn_global",
                "skills.scope_global",
                "voice.btn_bluetooth",
            ];
            for item in extra.into_iter() {
                let _: bool = set.insert(item);
            }
        }
        AppLocale::Es => {
            let extra: [&str; 22] = [
                "analytics.gran_min",
                "analytics.series_total",
                "call.status_ok",
                "chat.snapshot_trigger_manual",
                "common.auto",
                "common.duration_ms",
                "common.pc_prefix",
                "dyn.streaming_bytes",
                "logs.filter_error",
                "logs.filter_info",
                "models.field_id",
                "nav.chat",
                "nav.plugins",
                "nav.terminal",
                "plugins.page_title",
                "settings.sec_persona",
                "settings.tab_general",
                "skills.scope_btn_global",
                "skills.scope_global",
                "status.error",
                "terminal.target_local",
                "voice.btn_bluetooth",
            ];
            for item in extra.into_iter() {
                let _: bool = set.insert(item);
            }
        }
        AppLocale::Fr => {
            let extra: [&str; 25] = [
                "analytics.gran_min",
                "analytics.model_cache_badge",
                "analytics.series_total",
                "call.cat_badge_client",
                "call.status_ok",
                "common.auto",
                "common.pc_prefix",
                "common.version",
                "explorer.mode_code",
                "logs.filter_info",
                "models.field_id",
                "nav.plugins",
                "nav.terminal",
                "palette.pill_action",
                "plugins.cat_orchestration",
                "plugins.page_title",
                "settings.field_persona",
                "settings.opt_standard",
                "settings.sec_persona",
                "settings.tab_agent",
                "skills.scope_btn_global",
                "skills.scope_global",
                "terminal.target_local",
                "voice.btn_bluetooth",
                "voice.session_fallback",
            ];
            for item in extra.into_iter() {
                let _: bool = set.insert(item);
            }
        }
        AppLocale::Pt => {
            let extra: [&str; 21] = [
                "analytics.gran_min",
                "analytics.model_cache_badge",
                "analytics.series_total",
                "call.status_ok",
                "chat.snapshot_trigger_manual",
                "common.auto",
                "common.duration_ms",
                "common.pc_prefix",
                "dyn.streaming_bytes",
                "logs.filter_info",
                "models.field_id",
                "models.status_title",
                "nav.chat",
                "nav.plugins",
                "nav.terminal",
                "plugins.page_title",
                "settings.sec_persona",
                "skills.scope_btn_global",
                "skills.scope_global",
                "terminal.target_local",
                "voice.btn_bluetooth",
            ];
            for item in extra.into_iter() {
                let _: bool = set.insert(item);
            }
        }
        AppLocale::Auto | AppLocale::En | AppLocale::ZhCn | AppLocale::ZhTw | AppLocale::Ar => {}
    }
    set
}

fn collect_scene_visible_texts_and_a11y(app: &App) -> Vec<String> {
    let mut items: Vec<String> = Vec::new();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                let visible: bool = tree.node_screen_bounds(nid).is_some_and(|bounds: Rect| {
                    bounds.get_width() > 0.0 && bounds.get_height() > 0.0
                });
                if !visible {
                    continue;
                }
                if let NodeKind::Text(ref content) = *node.get_kind() {
                    items.push(content.clone());
                }
                if let Some(a11y) = node.a11y_props_ref() {
                    let lbl: &str = a11y.get_label();
                    if !lbl.is_empty() {
                        items.push(lbl.to_string());
                    }
                }
            }
        },
        (),
    );
    items
}

fn collect_rs_files_recursive(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries: fs::ReadDir = fs::read_dir(dir).expect("read source directory");
    for entry_res in entries {
        let entry: fs::DirEntry = entry_res.expect("read dir entry");
        let path: PathBuf = entry.path();
        if path.is_dir() {
            collect_rs_files_recursive(&path, out);
        } else if path.extension().and_then(|ext: &OsStr| ext.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

#[test]
fn i18n_per_locale_catalog_quality_and_script_purity_gate() {
    let en_catalog: &BTreeMap<String, String> = locale_catalog(AppLocale::En);
    assert!(en_catalog.len() >= 1800);
    let zh_tw_sc_chars: &str = "设软认网络链数缓权弹扫执时节务语键码标签检显隐关删复贴录载连断远简页换错败启写读请输选确归档压缩测验证暂释获";
    let zh_tw_banned_idioms: [&str; 14] = [
        "掃碼",
        "本地",
        "執行時",
        "數據",
        "彈窗",
        "軟件",
        "默認",
        "服務器",
        "客戶端",
        "緩存",
        "內存",
        "字節",
        "接口",
        "設置",
    ];
    let banned_english_phrases: [&str; 3] = ["Base URL", "Voice Studio", "GitHub Releases"];
    for locale_ref in AppLocale::all_concrete() {
        let locale: AppLocale = *locale_ref;
        if locale == AppLocale::En {
            continue;
        }
        let catalog: &BTreeMap<String, String> = locale_catalog(locale);
        assert_eq!(
            catalog.len(),
            en_catalog.len(),
            "key count mismatch for {}",
            locale.tag()
        );
        let allowed_exact: BTreeSet<&'static str> = i18n_gate_allowed_exact_keys_for_locale(locale);
        for (key, en_val) in en_catalog.iter() {
            let loc_val: &str = catalog
                .get(key)
                .map(|val: &String| val.as_str())
                .unwrap_or("");
            assert!(
                !loc_val.trim().is_empty(),
                "empty translation {}[{key}]",
                locale.tag()
            );
            let en_ctx: String = format!("en[{key}]");
            let loc_ctx: String = format!("{}[{key}]", locale.tag());
            assert_eq!(
                extract_sorted_brace_tokens(loc_val, &loc_ctx),
                extract_sorted_brace_tokens(en_val, &en_ctx),
                "placeholder mismatch in {loc_ctx}"
            );
            assert_eq!(
                loc_val.matches("**").count(),
                en_val.matches("**").count(),
                "bold marker count mismatch in {loc_ctx}"
            );
            assert_eq!(
                loc_val.matches('\n').count(),
                en_val.matches('\n').count(),
                "newline count mismatch in {loc_ctx}"
            );
            if key.starts_with("locale.native.") {
                continue;
            }
            if has_ascii_letter_outside_braces(en_val) && loc_val == en_val.as_str() {
                assert!(
                    allowed_exact.contains(key.as_str()),
                    "unexpected exact EN copy in {loc_ctx}: {loc_val:?}"
                );
            }
            if !allowed_exact.contains(key.as_str()) {
                match locale {
                    AppLocale::ZhCn | AppLocale::ZhTw => {
                        assert!(
                            i18n_gate_has_han(loc_val),
                            "missing Han characters in {loc_ctx}: {loc_val:?}"
                        );
                    }
                    AppLocale::Ja => {
                        assert!(
                            i18n_gate_has_kana(loc_val) || i18n_gate_has_han(loc_val),
                            "missing Japanese script in {loc_ctx}: {loc_val:?}"
                        );
                    }
                    AppLocale::Ko => {
                        assert!(
                            i18n_gate_has_hangul(loc_val),
                            "missing Hangul characters in {loc_ctx}: {loc_val:?}"
                        );
                    }
                    AppLocale::Ru => {
                        assert!(
                            i18n_gate_has_cyrillic(loc_val),
                            "missing Cyrillic characters in {loc_ctx}: {loc_val:?}"
                        );
                    }
                    AppLocale::Ar => {
                        assert!(
                            i18n_gate_has_arabic(loc_val),
                            "missing Arabic characters in {loc_ctx}: {loc_val:?}"
                        );
                    }
                    AppLocale::Auto
                    | AppLocale::En
                    | AppLocale::De
                    | AppLocale::Es
                    | AppLocale::Fr
                    | AppLocale::Pt => {}
                }
            }
            if !matches!(locale, AppLocale::ZhCn | AppLocale::ZhTw | AppLocale::Ja) {
                assert!(
                    !i18n_gate_has_han(loc_val),
                    "wrong-script Han leak in {loc_ctx}: {loc_val:?}"
                );
            }
            if locale != AppLocale::Ja {
                assert!(
                    !i18n_gate_has_kana(loc_val),
                    "wrong-script Kana leak in {loc_ctx}: {loc_val:?}"
                );
            }
            if locale != AppLocale::Ko {
                assert!(
                    !i18n_gate_has_hangul(loc_val),
                    "wrong-script Hangul leak in {loc_ctx}: {loc_val:?}"
                );
            }
            if locale != AppLocale::Ru {
                assert!(
                    !i18n_gate_has_cyrillic(loc_val),
                    "wrong-script Cyrillic leak in {loc_ctx}: {loc_val:?}"
                );
            }
            if locale != AppLocale::Ar {
                assert!(
                    !i18n_gate_has_arabic(loc_val),
                    "wrong-script Arabic leak in {loc_ctx}: {loc_val:?}"
                );
            }
            for banned in banned_english_phrases.into_iter() {
                assert!(
                    !loc_val.contains(banned),
                    "partial English leak `{banned}` in {loc_ctx}: {loc_val:?}"
                );
            }
            if matches!(locale, AppLocale::Fr | AppLocale::Pt) {
                let prose: String = i18n_gate_strip_backticks(loc_val);
                assert!(
                    !i18n_gate_contains_whole_ascii_word(&prose, "worker")
                        && !i18n_gate_contains_whole_ascii_word(&prose, "workers"),
                    "untranslated worker leak in {loc_ctx}: {loc_val:?}"
                );
            }
            if matches!(
                locale,
                AppLocale::ZhCn | AppLocale::ZhTw | AppLocale::Ja | AppLocale::Ko | AppLocale::Ar
            ) {
                assert!(
                    !loc_val.contains("S:{schema}"),
                    "untranslated S:/F:/C: leak in {loc_ctx}: {loc_val:?}"
                );
            }
            if locale == AppLocale::ZhTw {
                for sc_char in zh_tw_sc_chars.chars() {
                    assert!(
                        !loc_val.contains(sc_char),
                        "Simplified Chinese char `{sc_char}` leaked into {loc_ctx}: {loc_val:?}"
                    );
                }
                for idiom in zh_tw_banned_idioms.into_iter() {
                    assert!(
                        !loc_val.contains(idiom),
                        "Mainland idiom `{idiom}` leaked into {loc_ctx}: {loc_val:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn i18n_all_registered_plugins_views_slash_commands_and_voice_models_localized() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("i18n-reg-home");
    let ws: PathBuf = make_app_temp_dir("i18n-reg-ws");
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
    let (app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let snapshots: Vec<PluginStatusSnapshot> = state.get_plugin_snapshots().get_untracked();
    assert!(snapshots.len() >= 17);
    let non_latin: [AppLocale; 6] = [
        AppLocale::ZhCn,
        AppLocale::ZhTw,
        AppLocale::Ja,
        AppLocale::Ko,
        AppLocale::Ru,
        AppLocale::Ar,
    ];
    let eu_locales: [AppLocale; 4] = [AppLocale::De, AppLocale::Es, AppLocale::Fr, AppLocale::Pt];
    for snap in snapshots.iter() {
        let manifest: &PluginManifest = snap.get_manifest();
        let pid: &str = manifest.get_id().as_str();
        let en_name: String = localized_plugin_name(AppLocale::En, pid, "__MISSING__");
        let en_desc: String = localized_plugin_desc(AppLocale::En, pid, "__MISSING__");
        assert_ne!(en_name, "__MISSING__", "unmapped plugin name {pid}");
        assert_ne!(en_desc, "__MISSING__", "unmapped plugin desc {pid}");
        for loc in non_latin.into_iter() {
            let loc_name: String = localized_plugin_name(loc, pid, "__MISSING__");
            let loc_desc: String = localized_plugin_desc(loc, pid, "__MISSING__");
            assert_ne!(
                loc_name,
                "__MISSING__",
                "missing plugin name {pid} in {}",
                loc.tag()
            );
            assert_ne!(
                loc_desc,
                "__MISSING__",
                "missing plugin desc {pid} in {}",
                loc.tag()
            );
            assert_ne!(
                loc_name,
                en_name,
                "untranslated plugin name {pid} in {}",
                loc.tag()
            );
            assert_ne!(
                loc_desc,
                en_desc,
                "untranslated plugin desc {pid} in {}",
                loc.tag()
            );
        }
        for loc in eu_locales.into_iter() {
            assert_ne!(
                localized_plugin_name(loc, pid, "__MISSING__"),
                "__MISSING__",
                "missing EU plugin name {pid} in {}",
                loc.tag()
            );
            assert_ne!(
                localized_plugin_desc(loc, pid, "__MISSING__"),
                "__MISSING__",
                "missing EU plugin desc {pid} in {}",
                loc.tag()
            );
        }
        for view in manifest.get_views().iter() {
            let vid: &str = view.get_id().as_str();
            let en_title: String = localized_plugin_view_title(AppLocale::En, vid, "__MISSING__");
            assert_ne!(en_title, "__MISSING__", "unmapped plugin view {vid}");
            for loc in non_latin.into_iter() {
                let loc_title: String = localized_plugin_view_title(loc, vid, "__MISSING__");
                assert_ne!(
                    loc_title,
                    "__MISSING__",
                    "missing view title {vid} in {}",
                    loc.tag()
                );
                assert_ne!(
                    loc_title,
                    en_title,
                    "untranslated view title {vid} in {}",
                    loc.tag()
                );
            }
        }
        for cmd in manifest.get_commands().iter() {
            let mut triggers: Vec<&str> = vec![cmd.get_trigger().as_str()];
            for alias in cmd.get_aliases().iter() {
                triggers.push(alias.as_str());
            }
            for trigger in triggers.into_iter() {
                let en_hint: String =
                    I18nLabels::slash_suggestion_hint(AppLocale::En, trigger, "__MISSING__");
                assert_ne!(
                    en_hint, "__MISSING__",
                    "unmapped plugin slash trigger {trigger}"
                );
                for loc in non_latin.into_iter() {
                    let loc_hint: String =
                        I18nLabels::slash_suggestion_hint(loc, trigger, "__MISSING__");
                    assert_ne!(
                        loc_hint,
                        "__MISSING__",
                        "missing slash trigger {trigger} in {}",
                        loc.tag()
                    );
                    assert_ne!(
                        loc_hint,
                        en_hint,
                        "untranslated slash trigger {trigger} in {}",
                        loc.tag()
                    );
                }
                for loc in eu_locales.into_iter() {
                    assert_ne!(
                        I18nLabels::slash_suggestion_hint(loc, trigger, "__MISSING__"),
                        "__MISSING__",
                        "missing EU slash trigger {trigger} in {}",
                        loc.tag()
                    );
                }
            }
        }
    }
    for (trigger, _, _) in HERMES_SLASH_SUGGESTIONS.iter() {
        let en_hint: String =
            I18nLabels::slash_suggestion_hint(AppLocale::En, trigger, "__MISSING__");
        assert_ne!(
            en_hint, "__MISSING__",
            "unmapped HERMES slash trigger {trigger}"
        );
        for loc in non_latin.into_iter() {
            let loc_hint: String = I18nLabels::slash_suggestion_hint(loc, trigger, "__MISSING__");
            assert_ne!(
                loc_hint,
                "__MISSING__",
                "missing HERMES trigger {trigger} in {}",
                loc.tag()
            );
            assert_ne!(
                loc_hint,
                en_hint,
                "untranslated HERMES trigger {trigger} in {}",
                loc.tag()
            );
        }
    }
    let voice_catalog: Vec<BuiltInVoiceModelSpec> = VoiceEngineHandle::builtin_model_catalog();
    assert_eq!(voice_catalog.len(), 14);
    for model_spec in voice_catalog.iter() {
        let en_name: String = I18nLabels::voice_model_name(AppLocale::En, model_spec);
        let en_desc: String = I18nLabels::voice_model_desc(AppLocale::En, model_spec);
        for loc in non_latin.into_iter() {
            let loc_name: String = I18nLabels::voice_model_name(loc, model_spec);
            let loc_desc: String = I18nLabels::voice_model_desc(loc, model_spec);
            assert_ne!(
                loc_name,
                en_name,
                "untranslated voice model name {} in {}",
                model_spec.get_id(),
                loc.tag()
            );
            assert_ne!(
                loc_desc,
                en_desc,
                "untranslated voice model desc {} in {}",
                model_spec.get_id(),
                loc.tag()
            );
        }
    }
    for loc in non_latin.into_iter().chain(eu_locales) {
        assert_ne!(
            I18nLabels::voice_model_size_chip(loc, "Cloud API"),
            "Cloud API"
        );
        assert_ne!(
            I18nLabels::voice_model_size_chip(loc, "Built-in"),
            "Built-in"
        );
        assert_eq!(I18nLabels::voice_model_size_chip(loc, "326 MB"), "326 MB");
        assert_ne!(
            I18nLabels::chat_author_label(loc, CHAT_AUTHOR_USER),
            CHAT_AUTHOR_USER
        );
        assert_ne!(
            I18nLabels::chat_author_label(loc, CHAT_AUTHOR_CLIENT),
            CHAT_AUTHOR_CLIENT
        );
        assert_eq!(I18nLabels::chat_author_label(loc, "Claude"), "Claude");
        assert_ne!(
            I18nLabels::default_thread_title(loc, DEFAULT_THREAD_TITLE),
            DEFAULT_THREAD_TITLE
        );
        assert_ne!(
            I18nLabels::default_thread_title(loc, ""),
            DEFAULT_THREAD_TITLE
        );
        assert_eq!(
            I18nLabels::default_thread_title(loc, "Custom Thread"),
            "Custom Thread"
        );
        assert_ne!(I18nLabels::format_schedule_interval(loc, 7_200), "Every 2h");
        assert_ne!(I18nLabels::format_schedule_interval(loc, 300), "Every 5m");
        assert_ne!(I18nLabels::format_schedule_interval(loc, 45), "Every 45s");
        for run_state in [
            ScheduledTaskRunState::Queued,
            ScheduledTaskRunState::Running,
            ScheduledTaskRunState::Succeeded,
            ScheduledTaskRunState::Failed,
            ScheduledTaskRunState::TimedOut,
            ScheduledTaskRunState::Cancelled,
        ] {
            assert!(!I18nLabels::scheduled_run_state(loc, run_state).is_empty());
        }
        for ws_mode in [
            SwarmWorkspaceMode::Inherit,
            SwarmWorkspaceMode::Share,
            SwarmWorkspaceMode::Branch,
        ] {
            assert!(!I18nLabels::swarm_workspace_mode(loc, ws_mode).is_empty());
        }
        for member_state in [
            SwarmMemberState::Waiting,
            SwarmMemberState::Working,
            SwarmMemberState::Stopped,
            SwarmMemberState::Killed,
        ] {
            assert!(!I18nLabels::swarm_member_state(loc, member_state).is_empty());
        }
        for run_status in [
            ThreadRunStatus::Idle,
            ThreadRunStatus::Running,
            ThreadRunStatus::AwaitingApproval,
            ThreadRunStatus::Completed,
            ThreadRunStatus::Failed,
        ] {
            assert!(!I18nLabels::thread_run_status(loc, run_status).is_empty());
        }
    }
    assert_eq!(I18nLabels::format_packed_version_code(6_025), "0.6.25");
    assert_eq!(I18nLabels::format_packed_version_code(1_002_003), "1.2.3");
    for phase in [
        ReleaseUpdatePhase::Idle,
        ReleaseUpdatePhase::Checking,
        ReleaseUpdatePhase::UpToDate,
        ReleaseUpdatePhase::Available,
        ReleaseUpdatePhase::Downloading,
        ReleaseUpdatePhase::Verifying,
        ReleaseUpdatePhase::ReadyToInstall,
        ReleaseUpdatePhase::AppliedWasm,
        ReleaseUpdatePhase::Installing,
        ReleaseUpdatePhase::Failed,
    ] {
        let mut upd: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
        let _: &mut ReleaseUpdateSnapshot = upd
            .set_phase(phase)
            .set_current_version("0.6.24".to_string())
            .set_latest_version("0.6.25".to_string())
            .set_asset_name("euv-agent.dmg".to_string())
            .set_downloaded_bytes(2048)
            .set_wasm_version(6_025)
            .set_error(if phase == ReleaseUpdatePhase::Failed {
                "download cancelled".to_string()
            } else {
                String::new()
            });
        let zh_detail: String = I18nLabels::localize_updater_detail(AppLocale::ZhCn, &upd);
        if phase == ReleaseUpdatePhase::Idle {
            assert!(zh_detail.is_empty());
        } else {
            assert!(
                i18n_gate_has_han(&zh_detail),
                "unlocalized updater phase {phase:?}: {zh_detail:?}"
            );
        }
    }
    let mut web_reload_snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = web_reload_snap
        .set_phase(ReleaseUpdatePhase::AppliedWasm)
        .set_wasm_version(6_025)
        .set_downloaded_bytes(4096)
        .set_detail("Verified .wasm update in browser; reload the page to activate.".to_string());
    assert!(i18n_gate_has_han(&I18nLabels::localize_updater_detail(
        AppLocale::ZhCn,
        &web_reload_snap
    )));
    for err_sample in [
        "download cancelled",
        "invalid release JSON: unexpected EOF",
        "download failed (503): service unavailable",
        "HTTP 502",
        "custom upstream error",
    ] {
        let zh_err: String = I18nLabels::localize_updater_error(AppLocale::ZhCn, err_sample);
        assert!(
            i18n_gate_has_han(&zh_err),
            "unlocalized updater err {err_sample:?}: {zh_err:?}"
        );
    }
    assert!(I18nLabels::localize_updater_error(AppLocale::ZhCn, "   ").is_empty());
    let zh_rt_err: String = I18nLabels::localize_runtime_error(
        AppLocale::ZhCn,
        "no custom model profile configured; open Models to add one",
    );
    assert!(i18n_gate_has_han(&zh_rt_err));
    assert_eq!(
        I18nLabels::localize_runtime_error(AppLocale::ZhCn, "unrecognized io error"),
        "unrecognized io error"
    );
    assert!(I18nLabels::localize_runtime_error(AppLocale::ZhCn, "").is_empty());
    let plugin_msg_bare: String = I18nLabels::localize_plugin_key(
        AppLocale::ZhCn,
        I18N_KEY_PLUGIN_REPLY_TERM_QUEUED,
        &[("cmd", "ls"), ("mode", "Auto")],
        "fallback",
    );
    let plugin_msg_braced: String = I18nLabels::localize_plugin_key(
        AppLocale::ZhCn,
        I18N_KEY_PLUGIN_REPLY_TERM_QUEUED,
        &[(I18N_PH_CMD, "ls"), (I18N_PH_MODE, "Auto")],
        "fallback",
    );
    assert_eq!(plugin_msg_bare, plugin_msg_braced);
    assert!(plugin_msg_bare.contains("ls"));
    assert!(i18n_gate_has_han(&plugin_msg_bare));
    assert_eq!(
        I18nLabels::localize_plugin_key(
            AppLocale::ZhCn,
            "plugin_reply.nonexistent",
            &[],
            "fallback"
        ),
        "fallback"
    );
    assert_eq!(
        I18nLabels::localize_plugin_key(AppLocale::ZhCn, "", &[], "fallback"),
        "fallback"
    );
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn i18n_source_code_hardcoded_ui_text_and_display_label_guard() {
    let manifest_dir: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files: Vec<PathBuf> = Vec::new();
    collect_rs_files_recursive(&manifest_dir.join("src").join("pages"), &mut files);
    collect_rs_files_recursive(&manifest_dir.join("src").join("plugin_ui"), &mut files);
    files.sort();
    assert!(!files.is_empty());
    let prop_prefixes: [&str; 5] = [
        "label: \"",
        "title: \"",
        "subtitle: \"",
        "placeholder: \"",
        "a11y_label: \"",
    ];
    let banned_fmt_units: [&str; 9] = [
        " turns", " threads", " tools", "Avg ", "% ok", "Every ", " entries", " entry", "env: ",
    ];
    for file_path in files.iter() {
        let src: String = fs::read_to_string(file_path).expect("read ui source file");
        let lines: Vec<&str> = src.lines().collect();
        for (idx, line) in lines.iter().enumerate() {
            let trimmed: &str = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            if trimmed.contains(".display_label()") {
                let allowed_brand: bool = trimmed.contains("get_wire_api().display_label()")
                    || trimmed.contains("get_trigger().display_label()");
                assert!(
                    allowed_brand,
                    "raw .display_label() UI leak at {}:{}: {trimmed}",
                    file_path.display(),
                    idx + 1
                );
            }
            for prop in prop_prefixes.into_iter() {
                if let Some(pos) = trimmed.find(prop) {
                    let after: &str = &trimmed[pos + prop.len()..];
                    let literal: &str = after.split('"').next().unwrap_or("");
                    let has_alpha_prose: bool = literal.len() >= 3
                        && literal.chars().any(|ch: char| ch.is_ascii_alphabetic());
                    assert!(
                        !has_alpha_prose,
                        "hardcoded English UI prop literal at {}:{}: {trimmed}",
                        file_path.display(),
                        idx + 1
                    );
                }
            }
            let prev_is_format: bool = idx > 0 && lines[idx - 1].contains("format!(");
            if trimmed.contains("format!(") || (prev_is_format && trimmed.contains('"')) {
                for unit in banned_fmt_units.into_iter() {
                    assert!(
                        !trimmed.contains(unit),
                        "hardcoded English format! unit `{unit}` at {}:{}: {trimmed}",
                        file_path.display(),
                        idx + 1
                    );
                }
            }
        }
    }
}

#[test]
fn i18n_live_multi_locale_full_workbench_sweep() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("i18n-full-sweep-home");
    let ws: PathBuf = make_app_temp_dir("i18n-full-sweep-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        960,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let _: bool = state.get_log_entries().set(Vec::new());
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "Hello world".to_string(),
        Vec::new(),
    );
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Done".to_string(),
        Vec::new(),
    );
    let now_epoch: u64 = current_epoch_secs();
    let run_ok: ScheduledTaskRunRecord = ScheduledTaskRunRecord::new(
        "run-sweep-1".to_string(),
        "sched-sweep-1".to_string(),
        "10:00:00".to_string(),
        "10:00:02".to_string(),
        2_000,
        ScheduledTaskRunState::Succeeded,
    );
    let mut sched_task: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-sweep-1".to_string(),
        "Audit Sweep".to_string(),
        "/status".to_string(),
        300,
        true,
    );
    let _: &mut ScheduledAgentTask = sched_task
        .set_next_run_epoch_secs(now_epoch.saturating_add(300))
        .set_run_count(1)
        .set_run_history(vec![run_ok]);
    let _: bool = state.get_scheduled_tasks().set(vec![sched_task]);
    let mut upd_snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = upd_snap
        .set_phase(ReleaseUpdatePhase::Available)
        .set_current_version("0.6.24".to_string())
        .set_latest_version("0.6.25".to_string())
        .set_asset_name("euv-agent-0.6.25.dmg".to_string())
        .set_detail("Downloaded euv-agent-0.6.25.dmg (v0.6.25)".to_string());
    let _: bool = state.get_release_update_snapshot().set(upd_snap);
    let banned_non_latin: [&str; 22] = [
        "New Conversation",
        "Agent Client",
        "Plan (Read-Only)",
        "Filter logs...",
        "Collapse All",
        "No execution logs yet",
        " turns",
        " threads",
        " tools",
        "Avg ",
        "% ok",
        "Every ",
        "Cloud API",
        "Built-in",
        "Ready · 0 built-in",
        "Streaming…",
        "Dynamic WebView",
        "MCP Server",
        "Base URL",
        "Downloaded ",
        "ready to install",
        "download cancelled",
    ];
    let non_latin_locales: [AppLocale; 6] = [
        AppLocale::ZhCn,
        AppLocale::ZhTw,
        AppLocale::Ja,
        AppLocale::Ko,
        AppLocale::Ru,
        AppLocale::Ar,
    ];
    let views: [&str; 6] = [
        VIEW_ID_CORE_CHAT,
        VIEW_ID_BUILTIN_TERMINAL,
        VIEW_ID_ANALYTICS,
        VIEW_ID_BUILTIN_SCHEDULES,
        VIEW_ID_VOICE,
        VIEW_ID_BUILTIN_SWARM,
    ];
    for loc in non_latin_locales.into_iter() {
        state.set_ui_locale(loc);
        for view_id in views.into_iter() {
            state.select_plugin_view(view_id);
            let _: FrameStats = settle_app_animations(&mut app);
            let rendered: Vec<String> = collect_scene_visible_texts_and_a11y(&app);
            assert!(
                !rendered.is_empty(),
                "expected visible scene text on {view_id} in {}",
                loc.tag()
            );
            for item in rendered.iter() {
                for banned in banned_non_latin.into_iter() {
                    assert!(
                        !item.contains(banned),
                        "English UI leak `{banned}` rendered on {view_id} ({}) in node {item:?}",
                        loc.tag()
                    );
                }
            }
        }
        state.open_settings_tab(0);
        let _: FrameStats = settle_app_animations(&mut app);
        let settings_rendered: Vec<String> = collect_scene_visible_texts_and_a11y(&app);
        for item in settings_rendered.iter() {
            for banned in banned_non_latin.into_iter() {
                assert!(
                    !item.contains(banned),
                    "English UI leak `{banned}` rendered in Settings ({}) in node {item:?}",
                    loc.tag()
                );
            }
        }
        state.close_overlay(OverlayLayer::SettingsModal);
    }
    let eu_spot_locales: [AppLocale; 4] =
        [AppLocale::De, AppLocale::Es, AppLocale::Fr, AppLocale::Pt];
    let eu_banned: [&str; 12] = [
        "New Conversation",
        "Plan (Read-Only)",
        "Filter logs...",
        "Collapse All",
        "No execution logs yet",
        "Cloud API",
        "Built-in",
        "Base URL",
        "Downloaded ",
        "ready to install",
        "download cancelled",
        "Voice Studio",
    ];
    for loc in eu_spot_locales.into_iter() {
        state.set_ui_locale(loc);
        for view_id in [VIEW_ID_CORE_CHAT, VIEW_ID_BUILTIN_TERMINAL, VIEW_ID_VOICE] {
            state.select_plugin_view(view_id);
            let _: FrameStats = settle_app_animations(&mut app);
            let rendered: Vec<String> = collect_scene_visible_texts_and_a11y(&app);
            for item in rendered.iter() {
                for banned in eu_banned.into_iter() {
                    assert!(
                        !item.contains(banned),
                        "EU English UI leak `{banned}` rendered on {view_id} ({}) in node {item:?}",
                        loc.tag()
                    );
                }
                if matches!(loc, AppLocale::Fr | AppLocale::Pt) {
                    assert!(
                        item != "worker" && item != "workers",
                        "untranslated worker chip rendered on {view_id} ({}) in node {item:?}",
                        loc.tag()
                    );
                }
            }
        }
    }
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn i18n_slash_hints_t_replace_voice_fallback_and_posix_locale_coverage() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let triggers: [&str; 23] = [
        I18N_SLASH_A2A,
        I18N_SLASH_CANCEL,
        I18N_SLASH_CD,
        I18N_SLASH_CONTEXT,
        I18N_SLASH_COST,
        I18N_SLASH_LANG,
        I18N_SLASH_LANGUAGE,
        I18N_SLASH_OPEN,
        I18N_SLASH_PERMISSION,
        I18N_SLASH_PREVIEW,
        I18N_SLASH_RESET,
        I18N_SLASH_RETRY,
        I18N_SLASH_ROLLBACK,
        I18N_SLASH_SANDBOX,
        I18N_SLASH_SNAPSHOT,
        I18N_SLASH_SNAPSHOTS,
        I18N_SLASH_STOP,
        I18N_SLASH_SYNC,
        I18N_SLASH_TREE,
        I18N_SLASH_UPDATE,
        I18N_SLASH_USAGE,
        I18N_SLASH_WORKSPACE,
        I18N_SLASH_SKILL,
    ];
    for trigger in triggers {
        let zh_hint: String =
            I18nLabels::slash_suggestion_hint(AppLocale::ZhCn, trigger, "fallback-slash-hint");
        assert!(!zh_hint.trim().is_empty());
        assert_ne!(zh_hint, "fallback-slash-hint", "untranslated {trigger}");
        let en_hint: String =
            I18nLabels::slash_suggestion_hint(AppLocale::En, trigger, "fallback-slash-hint");
        assert!(!en_hint.trim().is_empty());
        assert_ne!(en_hint, "fallback-slash-hint", "missing en {trigger}");
    }
    assert_eq!(
        I18nLabels::slash_suggestion_hint(AppLocale::ZhCn, "/not-a-real-cmd", "fallback-hint"),
        "fallback-hint"
    );
    let empty_pairs_out: String =
        t_replace(AppLocale::En, I18N_KEY_SETTINGS_UPD_DETAIL_UP_TO_DATE, &[]);
    assert_eq!(
        empty_pairs_out,
        t(AppLocale::En, I18N_KEY_SETTINGS_UPD_DETAIL_UP_TO_DATE)
    );
    let non_braced_out: String = t_replace(
        AppLocale::En,
        I18N_KEY_SETTINGS_UPD_DETAIL_UP_TO_DATE,
        &[("version", "VER")],
    );
    assert!(non_braced_out.contains("VER"));
    let unmatched_brace_out: String = t_replace(
        AppLocale::En,
        I18N_KEY_SETTINGS_UPD_DETAIL_AVAILABLE,
        &[("{unmatched_placeholder}", "VAL")],
    );
    assert!(unmatched_brace_out.contains('{'));
    let custom_voice: BuiltInVoiceModelSpec = BuiltInVoiceModelSpec::new(
        "custom-unknown-voice-id".to_string(),
        "Custom Voice Display".to_string(),
        VoiceModelKind::Tts,
        VoiceBackendKind::Tts(TtsBackendKind::LocalNeuralModel),
        vec!["en".to_string()],
        "12 MB".to_string(),
        "Custom Voice Description".to_string(),
    );
    assert_eq!(
        localized_voice_model_name(AppLocale::ZhCn, &custom_voice),
        "Custom Voice Display"
    );
    assert_eq!(
        localized_voice_model_desc(AppLocale::ZhCn, &custom_voice),
        "Custom Voice Description"
    );
    let mut wasm_zero_snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = wasm_zero_snap
        .set_phase(ReleaseUpdatePhase::AppliedWasm)
        .set_wasm_version(0)
        .set_latest_version("v0.6.26".to_string())
        .set_downloaded_bytes(4096);
    let wasm_zero_detail: String = localized_updater_detail(AppLocale::ZhCn, &wasm_zero_snap);
    assert!(wasm_zero_detail.contains("0.6.26"));
    let prev_app_locale: Option<String> = env::var(I18N_ENV_APP_LOCALE).ok();
    unsafe {
        env::set_var(I18N_ENV_APP_LOCALE, "C.UTF-8");
    }
    assert_eq!(detect_system_locale(), AppLocale::En);
    unsafe {
        env::set_var(I18N_ENV_APP_LOCALE, "   ");
    }
    let _: AppLocale = detect_system_locale();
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
fn sidebar_default_workspace_localizes_and_cross_page_a11y_roles_are_complete() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    assert_eq!(
        I18nLabels::workspace_display_name(AppLocale::En, "workspace"),
        "Workspace"
    );
    assert_eq!(
        I18nLabels::workspace_display_name(AppLocale::ZhCn, "workspace"),
        "工作区"
    );
    assert_eq!(
        I18nLabels::workspace_display_name(AppLocale::ZhCn, "Workspace"),
        "工作区"
    );
    assert_eq!(
        I18nLabels::workspace_display_name(AppLocale::ZhCn, ""),
        "工作区"
    );
    assert_eq!(
        I18nLabels::workspace_display_name(AppLocale::Ja, "workspace"),
        "ワークスペース"
    );
    assert_eq!(
        I18nLabels::workspace_display_name(AppLocale::En, APP_BRAND_NAME),
        "Workspace"
    );
    assert_eq!(
        I18nLabels::workspace_display_name(AppLocale::ZhCn, "my-custom-repo"),
        "my-custom-repo"
    );
    let home: PathBuf = make_app_temp_dir("i18n-a11y-home");
    let parent: PathBuf = make_app_temp_dir("i18n-a11y-ws-parent");
    let ws: PathBuf = parent.join("workspace");
    let _: () = fs::create_dir_all(&ws).unwrap();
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
    assert_eq!(
        state.workspace_display_name(AppLocale::ZhCn),
        t(AppLocale::ZhCn, I18N_KEY_SIDEBAR_DEFAULT_WORKSPACE)
    );
    let _: FrameStats = settle_app_animations(&mut app);
    let zh_texts: Vec<String> = collect_scene_visible_texts(&app);
    assert!(
        zh_texts
            .iter()
            .any(|txt: &String| txt == t(AppLocale::ZhCn, I18N_KEY_SIDEBAR_DEFAULT_WORKSPACE)),
        "expected localized default workspace title in zh-CN sidebar"
    );
    assert!(
        !zh_texts.iter().any(|txt: &String| txt == "workspace"),
        "raw English 'workspace' leaked in zh-CN sidebar"
    );
    let has_zh_nav_and_main: (bool, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut has_nav: bool = false;
            let mut has_main: bool = false;
            for node in tree.get_nodes().iter() {
                if !node.get_alive() {
                    continue;
                }
                if let Some(a11y) = node.a11y_props_ref() {
                    if a11y.get_role() == A11yRole::Navigation
                        && a11y.get_label() == t(AppLocale::ZhCn, I18N_KEY_SHELL_A11Y_SIDEBAR_NAV)
                    {
                        has_nav = true;
                    }
                    if a11y.get_role() == A11yRole::Group
                        && a11y.get_label() == t(AppLocale::ZhCn, I18N_KEY_SHELL_A11Y_MAIN_CONTENT)
                    {
                        has_main = true;
                    }
                }
            }
            (has_nav, has_main)
        },
        (false, false),
    );
    assert!(
        has_zh_nav_and_main.0,
        "missing Navigation landmark in zh-CN"
    );
    assert!(
        has_zh_nav_and_main.1,
        "missing main workspace stage landmark in zh-CN"
    );
    state.set_ui_locale(AppLocale::Ja);
    let _: FrameStats = settle_app_animations(&mut app);
    let has_ja_nav: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|node: &SceneNode| {
                node.get_alive()
                    && node.a11y_props_ref().is_some_and(|a11y: &A11yProps| {
                        a11y.get_role() == A11yRole::Navigation
                            && a11y.get_label() == t(AppLocale::Ja, I18N_KEY_SHELL_A11Y_SIDEBAR_NAV)
                    })
            })
        },
        false,
    );
    assert!(
        has_ja_nav,
        "sidebar Navigation landmark did not reactively switch to ja"
    );
    state.set_ui_locale(AppLocale::ZhCn);
    state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    let _: FrameStats = settle_app_animations(&mut app);
    let has_plugin_switches: (bool, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut has_locked: bool = false;
            let mut has_toggle: bool = false;
            for node in tree.get_nodes().iter() {
                if !node.get_alive() {
                    continue;
                }
                if let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_role() == A11yRole::Switch
                {
                    if a11y.get_disabled() && a11y.checked_state() == Some(true) {
                        has_locked = true;
                    }
                    if !a11y.get_disabled() && a11y.checked_state().is_some() {
                        has_toggle = true;
                    }
                }
            }
            (has_locked, has_toggle)
        },
        (false, false),
    );
    assert!(
        has_plugin_switches.0,
        "locked core plugin switch should expose checked=Some(true) and disabled=true"
    );
    assert!(
        has_plugin_switches.1,
        "optional plugin switch should expose checked state"
    );
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    let has_settings_tab: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|node: &SceneNode| {
                node.get_alive()
                    && node.a11y_props_ref().is_some_and(|a11y: &A11yProps| {
                        a11y.get_role() == A11yRole::Tab && !a11y.get_label().is_empty()
                    })
            })
        },
        false,
    );
    assert!(
        has_settings_tab,
        "settings modal should expose Tab role items"
    );
    state.close_overlay(OverlayLayer::SettingsModal);
    state.start_voice_call();
    state.minimize_voice_call();
    let _: FrameStats = settle_app_animations(&mut app);
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    state.end_voice_call();
}

#[test]
fn updater_detail_uses_effective_version_and_omits_zero_bytes_on_applied_wasm() {
    let mut up_to_date_wasm: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = up_to_date_wasm
        .set_phase(ReleaseUpdatePhase::UpToDate)
        .set_current_version("0.10.8".to_string())
        .set_latest_version("0.10.10".to_string())
        .set_full_app_wasm_active(true);
    let en_up: String = I18nLabels::localize_updater_detail(AppLocale::En, &up_to_date_wasm);
    assert!(
        en_up.contains("0.10.10"),
        "UpToDate with active guest WASM must display effective version 0.10.10, got: {en_up}"
    );
    assert!(!en_up.contains("0.10.8"));
    let zh_up: String = I18nLabels::localize_updater_detail(AppLocale::ZhCn, &up_to_date_wasm);
    assert!(zh_up.contains("0.10.10"));
    let mut applied_zero: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = applied_zero
        .set_phase(ReleaseUpdatePhase::AppliedWasm)
        .set_current_version("0.10.8".to_string())
        .set_latest_version("0.10.10".to_string())
        .set_wasm_version(10_010)
        .set_downloaded_bytes(0)
        .set_full_app_wasm_active(true);
    let en_applied: String = I18nLabels::localize_updater_detail(AppLocale::En, &applied_zero);
    assert!(en_applied.contains("0.10.10"));
    assert!(
        !en_applied.contains("0 B"),
        "AppliedWasm with 0 downloaded bytes must omit '0 B', got: {en_applied}"
    );
    assert!(!en_applied.contains("()"));
    let zh_applied: String = I18nLabels::localize_updater_detail(AppLocale::ZhCn, &applied_zero);
    assert!(i18n_gate_has_han(&zh_applied));
    assert!(!zh_applied.contains("0 B"));
    assert!(!zh_applied.contains("（）"));
}
