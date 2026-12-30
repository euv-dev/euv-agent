use super::*;

#[test]
fn in_memory_storage_hooks_roundtrip_gui_compatible_threads_json() {
    let hooks: InMemoryStorageHooks = InMemoryStorageHooks::create();
    let mut msg: ConversationMessage = ConversationMessage::new(
        "m-1".to_string(),
        ConversationRole::User,
        "You".to_string(),
        "2026-01-01 10:00:00".to_string(),
        "Hello headless engine".to_string(),
    );
    let _: &mut ConversationMessage = msg.set_is_streaming(true);
    let mut thread: ConversationThread = ConversationThread::new(
        "thread-1".to_string(),
        "First Thread".to_string(),
        "2026-01-01 10:00:00".to_string(),
        vec![msg],
        Vec::new(),
    );
    let _: &mut ConversationThread = thread
        .set_last_run_status(ThreadRunStatus::Running)
        .set_permission_mode(Some(PermissionMode::AutoSafe))
        .set_model_profile_id(Some("openai-main".to_string()));
    let bundle: PersistedConversationBundle = PersistedConversationBundle::new(
        CONVERSATION_BUNDLE_VERSION,
        "thread-1".to_string(),
        vec![thread],
    );
    let save_res: Result<(), String> = ThreadStorePersistence::save_bundle(&hooks, &bundle);
    assert!(save_res.is_ok(), "save failed: {save_res:?}");
    let raw_json_opt: Option<String> = hooks.load_threads_json().expect("load raw json");
    let raw_json: String = raw_json_opt.expect("stored json present");
    let parsed_val: Value = from_str(&raw_json).expect("valid json");
    assert_eq!(parsed_val["version"], CONVERSATION_BUNDLE_VERSION);
    assert_eq!(parsed_val["active_thread_id"], "thread-1");
    assert_eq!(parsed_val["threads"][0]["id"], "thread-1");
    let loaded: PersistedConversationBundle =
        ThreadStorePersistence::load_bundle(&hooks, "2026-01-01 10:01:00")
            .expect("load bundle")
            .expect("bundle exists");
    assert_eq!(loaded.get_active_thread_id(), "thread-1");
    assert_eq!(loaded.get_threads().len(), 1);
    let restored: &ConversationThread = &loaded.get_threads()[0];
    assert_eq!(restored.get_last_run_status(), ThreadRunStatus::Idle);
    assert!(!restored.get_messages()[0].get_is_streaming());
    assert_eq!(
        restored.try_get_permission_mode(),
        Some(PermissionMode::AutoSafe)
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_fs_storage_hooks_persists_threads_and_paired_pcs_atomically() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir: PathBuf = env::temp_dir().join(format!("euv-session-persist-{nanos}"));
    let paths: PersistentStoragePaths = PersistentStoragePaths::from_config_dir(&dir);
    assert_eq!(paths.get_config_path(), &dir.join("config.json"));
    assert_eq!(paths.get_secrets_path(), &dir.join("secrets.json"));
    assert_eq!(paths.get_models_path(), &dir.join("models.json"));
    assert_eq!(paths.get_threads_path(), &dir.join("threads.json"));
    assert_eq!(paths.get_paired_pcs_path(), &dir.join("paired_pcs.json"));
    assert_eq!(paths.get_schedules_path(), &dir.join("schedules.json"));
    assert_eq!(paths.get_preferences_path(), &dir.join("preferences.json"));
    assert_eq!(paths.get_voice_path(), &dir.join("voice.json"));
    let hooks: NativeFsStorageHooks = NativeFsStorageHooks::new(
        paths.get_threads_path().clone(),
        paths.get_paired_pcs_path().clone(),
    );
    let thread: ConversationThread = ConversationThread::new(
        "t-disk".to_string(),
        "Disk Thread".to_string(),
        "2026-01-01 12:00:00".to_string(),
        Vec::new(),
        Vec::new(),
    );
    let bundle: PersistedConversationBundle = PersistedConversationBundle::new(
        CONVERSATION_BUNDLE_VERSION,
        "t-disk".to_string(),
        vec![thread],
    );
    ThreadStorePersistence::save_bundle(&hooks, &bundle).expect("save to disk");
    assert!(paths.get_threads_path().is_file());
    let reloaded: PersistedConversationBundle =
        ThreadStorePersistence::load_bundle(&hooks, "2026-01-01 12:00:00")
            .expect("reload")
            .expect("present");
    assert_eq!(reloaded.get_active_thread_id(), "t-disk");
    let mut pc_store: PairedPcStore = PairedPcStore::default();
    let peer: PairedPcProfile = PairedPcProfile::new(
        "pc-1".to_string(),
        "Workstation".to_string(),
        "http://127.0.0.1:47890".to_string(),
        "secret-tok-123".to_string(),
        "repo".to_string(),
        "gpt-5".to_string(),
    );
    pc_store.upsert_peer(peer);
    ThreadStorePersistence::save_paired_pcs(&hooks, &pc_store).expect("save paired pcs");
    let loaded_pcs: PairedPcStore =
        ThreadStorePersistence::load_paired_pcs(&hooks).expect("load paired pcs");
    assert_eq!(loaded_pcs.get_peers().len(), 1);
    assert_eq!(loaded_pcs.get_peers()[0].get_id(), "pc-1");
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn persistent_storage_paths_home_dir_and_isolated_memory() {
    let home: PathBuf = PathBuf::from("/tmp/fake-home");
    let from_home: PersistentStoragePaths = PersistentStoragePaths::from_home_dir(&home);
    assert_eq!(from_home.get_data_dir(), &home.join(".euv-agent"));
    assert!(!from_home.get_memory_only());
    let mem: PersistentStoragePaths = PersistentStoragePaths::isolated_memory();
    assert!(mem.get_memory_only());
}
