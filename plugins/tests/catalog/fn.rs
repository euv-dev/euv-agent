use super::*;

static CATALOG_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

fn make_catalog_tmp_dir(prefix: &str) -> PathBuf {
    let seq: u64 = CATALOG_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir: PathBuf = env::temp_dir().join(format!("{prefix}-{}-{seq}", process::id()));
    let _: Result<(), io::Error> = fs::create_dir_all(&dir);
    dir
}

fn create_catalog_registry(base: &Path) -> PluginRegistry {
    let exec: SharedToolExecutor = Arc::new(NoopExternalToolExecutor);
    let mut reg: PluginRegistry = PluginRegistry::create(
        base.to_path_buf(),
        PermissionMode::default(),
        base.join(PLUGINS_CONFIG_FILE_NAME),
        base.join(PLUGINS_DIR_NAME),
        exec,
    );
    register_all_first_party_plugins(&mut reg);
    reg
}

#[test]
fn all_sixteen_first_party_plugins_register_with_unique_ids_and_valid_manifests() {
    let tmp: PathBuf = make_catalog_tmp_dir("euv-plugins-catalog");
    let reg: PluginRegistry = create_catalog_registry(&tmp);
    let snaps: Vec<PluginStatusSnapshot> = reg.snapshots();
    assert_eq!(snaps.len(), 18);
    let mut seen_ids: HashSet<String> = HashSet::new();
    let mut core_count: usize = 0;
    let mut optional_count: usize = 0;
    for snap in snaps.iter() {
        let manifest: &PluginManifest = snap.get_manifest();
        assert!(PluginManifest::validate(manifest).is_ok());
        assert!(seen_ids.insert(manifest.get_id().clone()));
        assert!(snap.get_enabled());
        assert_eq!(manifest.get_origin(), PluginOrigin::FirstPartyBuiltin);
        assert!(!snap.get_can_uninstall());
        if manifest.is_required() {
            core_count = core_count.saturating_add(1);
            assert!(snap.get_locked());
        } else {
            optional_count = optional_count.saturating_add(1);
            assert!(!snap.get_locked());
        }
    }
    assert_eq!(core_count, 7);
    assert_eq!(optional_count, 11);
    assert_eq!(reg.next_tick_delay_ms(1_000), None);
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn sidebar_views_appear_in_exact_canonical_order() {
    let tmp: PathBuf = make_catalog_tmp_dir("euv-plugins-sidebar");
    let reg: PluginRegistry = create_catalog_registry(&tmp);
    let sidebar: Vec<(String, PluginViewSpec)> = reg.enabled_sidebar_views();
    let titles: Vec<&str> = sidebar
        .iter()
        .map(|(_, view): &(String, PluginViewSpec)| view.get_title().as_str())
        .collect();
    let view_ids: Vec<&str> = sidebar
        .iter()
        .map(|(_, view): &(String, PluginViewSpec)| view.get_id().as_str())
        .collect();
    assert_eq!(titles, vec!["Chat", "Plugins"]);
    assert_eq!(view_ids, vec![VIEW_ID_CORE_CHAT, VIEW_ID_CORE_PLUGINS]);
    assert!(!view_ids.contains(&VIEW_ID_BUILTIN_SWARM));
    let center: Vec<(String, PluginViewSpec)> =
        reg.enabled_views_for_slot(PluginSlotKind::CenterView);
    let hidden_center_ids: Vec<&str> = center
        .iter()
        .filter(|(_, view): &&(String, PluginViewSpec)| !view.get_show_in_sidebar())
        .map(|(_, view): &(String, PluginViewSpec)| view.get_id().as_str())
        .collect();
    assert_eq!(
        hidden_center_ids,
        vec![
            VIEW_ID_BUILTIN_SCHEDULES,
            VIEW_ID_MEMORY,
            VIEW_ID_DEEPSEARCH,
            VIEW_ID_REPLAY,
            VIEW_ID_ANALYTICS,
            VIEW_ID_VOICE,
            VIEW_ID_COMPUTER_USE,
            VIEW_ID_BUILTIN_SKILLS,
            VIEW_ID_BUILTIN_TERMINAL,
            VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS,
        ]
    );
    assert!(!hidden_center_ids.contains(&VIEW_ID_BUILTIN_SWARM));
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}
