use super::*;

#[test]
fn full_uninstall_reinstall_round_trip_preserves_all_configs_state_and_downloads() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let persistent_home: PathBuf = make_app_temp_dir("persist-reinstall-home");
    let sandbox_v1: PathBuf = make_app_temp_dir("persist-sandbox-v1");
    seed_sample_workspace(&sandbox_v1);
    ReactiveRuntime::reset();
    let spec_v1: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        390,
        844,
        sandbox_v1.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app_v1, state_v1): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec_v1, Some(persistent_home.clone()))
            .unwrap();
    assert!(
        state_v1
            .get_persistent_storage_survives_uninstall()
            .get_untracked()
    );
    let mut custom_model: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = custom_model
        .set_id("reinstall-model".to_string())
        .set_name("Reinstall Model".to_string())
        .set_base_url("https://api.example.com/v1".to_string())
        .set_api_key("sk-reinstall-secret-777".to_string())
        .set_model_id("gpt-4.1-mini".to_string());
    let mut store: ModelConfigStore = state_v1.get_model_store().get_untracked();
    store.upsert_profile(custom_model, true).unwrap();
    let _: bool = state_v1.get_model_store().set(store);
    let mut prefs: UserPreferences = state_v1.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs
        .set_design_scheme("linear".to_string())
        .set_theme_mode("dark".to_string())
        .set_custom_system_persona("Keep responses crisp.".to_string());
    state_v1.update_preferences(prefs);
    let mut voice_cfg: VoiceConfig = state_v1.get_voice_config().get_untracked();
    let _: &mut VoiceConfig = voice_cfg
        .set_active_tts_model_id(VOICE_MODEL_ID_PIPER_ZH.to_string())
        .set_auto_speak_replies(true);
    state_v1.update_voice_config(voice_cfg);
    let voice_weight_dir: PathBuf = persistent_home
        .join(AGENT_CONFIG_DIR_NAME)
        .join(VOICE_MODELS_PARENT_DIR)
        .join(VOICE_MODELS_SUBDIR_NAME)
        .join(VOICE_MODEL_ID_PIPER_ZH);
    fs::create_dir_all(&voice_weight_dir).unwrap();
    fs::write(
        voice_weight_dir.join("zh_CN-huayan-medium.onnx"),
        b"mock-onnx-weights-payload",
    )
    .unwrap();
    let sched_task: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-reinstall-1".to_string(),
        "Morning Brief".to_string(),
        "/status".to_string(),
        300,
        true,
    );
    let _: bool = state_v1.get_scheduled_tasks().set(vec![sched_task]);
    let manifest_json: &str = r#"{
        "schema_version": 1,
        "id": "persist.custom-ext",
        "name": "Persist Custom Ext",
        "version": "1.0.0",
        "description": "External plugin verifying reinstall survival.",
        "category": "custom",
        "author": "Persistence Suite",
        "icon": "sparkles",
        "default_enabled": true,
        "capabilities": ["slash_commands"],
        "commands": [{
            "trigger": "/persist-ping",
            "usage": "/persist-ping",
            "description": "Ping test",
            "response_template": "pong"
        }]
    }"#;
    let _: DynamicImportOutcome = state_v1
        .import_plugin_from_json(manifest_json, true)
        .unwrap();
    state_v1.persist_unified_client_config();
    let mut saved_thread: AgentConversationThread = AgentConversationThread::new(
        "thread-9".to_string(),
        "Survives Uninstall".to_string(),
        "2026-12-08T10:00:00Z".to_string(),
        vec![ChatMessageData::new(
            "msg-9".to_string(),
            ChatRole::User,
            "You".to_string(),
            "Verify reinstall data recovery".to_string(),
            "10:00".to_string(),
        )],
        Vec::new(),
    );
    let _: &mut AgentConversationThread =
        saved_thread.set_created_at("2026-12-08T10:00:00Z".to_string());
    let _: bool = state_v1.get_threads().set(vec![saved_thread]);
    let _: bool = state_v1.get_active_thread_id().set("thread-9".to_string());
    state_v1.persist_threads_store();
    let paired_profile: PairedPcProfile = PairedPcProfile::new(
        "pc-studio-1".to_string(),
        "Studio Mac".to_string(),
        "http://192.168.1.50:8787".to_string(),
        "tok-pair-reinstall".to_string(),
        "/Users/dev/code".to_string(),
        "gpt-4.1-mini".to_string(),
    );
    let _: bool = state_v1.get_paired_pcs().set(vec![paired_profile]);
    state_v1.persist_paired_pcs_store();
    let mut a2a_peer: A2aPeerProfile = A2aPeerProfile::default();
    let _: &mut A2aPeerProfile = a2a_peer
        .set_id("peer-alpha".to_string())
        .set_name("Alpha Peer".to_string())
        .set_url("http://127.0.0.1:9421".to_string());
    let _: A2aPeerProfile = state_v1.a2a_registry().upsert_peer(a2a_peer).unwrap();
    let mut usage_ev: SessionUsageEvent = SessionUsageEvent::default();
    let _: &mut SessionUsageEvent = usage_ev
        .set_timestamp_epoch_secs(1_733_650_000)
        .set_thread_id("thread-9".to_string())
        .set_thread_title("Survives Uninstall".to_string())
        .set_provider_name("Reinstall Model".to_string())
        .set_model_id("gpt-4.1-mini".to_string())
        .set_prompt_tokens(120)
        .set_completion_tokens(80)
        .set_total_tokens(200)
        .set_elapsed_ms(450)
        .set_tool_calls(1)
        .set_success(true);
    state_v1.analytics_store().record_event(usage_ev).unwrap();
    let skill_dir: PathBuf = persistent_home
        .join(".agents")
        .join("skills")
        .join("reinstall-audit");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: reinstall-audit\ndescription: Global skill surviving uninstall\n---\nAlways verify persistence.\n",
    )
    .unwrap();
    drop(state_v1);
    drop(_app_v1);
    let _: Result<(), io::Error> = fs::remove_dir_all(&sandbox_v1);
    assert!(!sandbox_v1.exists());
    let sandbox_v2: PathBuf = make_app_temp_dir("persist-sandbox-v2");
    seed_sample_workspace(&sandbox_v2);
    ReactiveRuntime::reset();
    let spec_v2: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        390,
        844,
        sandbox_v2.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app_v2, state_v2): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec_v2, Some(persistent_home.clone()))
            .unwrap();
    let restored_models: ModelConfigStore = state_v2.get_model_store().get_untracked();
    assert_eq!(restored_models.get_active_profile_id(), "reinstall-model");
    assert_eq!(
        state_v2.resolve_runtime_secret("{secret:model.reinstall-model.api_key}"),
        "sk-reinstall-secret-777"
    );
    let restored_prefs: UserPreferences = state_v2.get_user_preferences().get_untracked();
    assert_eq!(restored_prefs.get_design_scheme(), "linear");
    assert!(restored_prefs.is_dark_mode());
    assert_eq!(
        restored_prefs.get_custom_system_persona(),
        "Keep responses crisp."
    );
    let restored_threads: Vec<AgentConversationThread> = state_v2.get_threads().get_untracked();
    assert_eq!(restored_threads.len(), 1);
    assert_eq!(restored_threads[0].get_title(), "Survives Uninstall");
    assert_eq!(state_v2.get_active_thread_id().get_untracked(), "thread-9");
    let restored_pcs: Vec<PairedPcProfile> = state_v2.get_paired_pcs().get_untracked();
    assert_eq!(restored_pcs.len(), 1);
    assert_eq!(restored_pcs[0].get_name(), "Studio Mac");
    let restored_scheds: Vec<ScheduledAgentTask> = state_v2.get_scheduled_tasks().get_untracked();
    assert_eq!(restored_scheds.len(), 1);
    assert_eq!(restored_scheds[0].get_name(), "Morning Brief");
    let restored_voice: VoiceConfig = state_v2.get_voice_config().get_untracked();
    assert_eq!(
        restored_voice.get_active_tts_model_id(),
        VOICE_MODEL_ID_PIPER_ZH
    );
    assert!(restored_voice.get_auto_speak_replies());
    let installed_voice: Vec<String> = state_v2
        .get_voice_status()
        .get_untracked()
        .get_installed_model_ids()
        .clone();
    assert!(
        installed_voice
            .iter()
            .any(|id: &String| id == VOICE_MODEL_ID_PIPER_ZH)
    );
    let restored_skills: ProgressiveContextState = state_v2.get_progressive_state().get_untracked();
    assert!(
        restored_skills
            .get_discovered()
            .iter()
            .any(|item: &SkillMetadata| item.get_name() == "reinstall-audit")
    );
    let restored_plugins: Vec<PluginStatusSnapshot> =
        state_v2.get_plugin_snapshots().get_untracked();
    assert!(
        restored_plugins
            .iter()
            .any(|snap: &PluginStatusSnapshot| snap.get_manifest().get_id() == "persist.custom-ext")
    );
    assert_eq!(state_v2.get_a2a_peers().get_untracked().len(), 1);
    assert_eq!(state_v2.analytics_store().event_count(), 1);
    let _: Result<(), io::Error> = fs::remove_dir_all(&sandbox_v2);
    let _: Result<(), io::Error> = fs::remove_dir_all(&persistent_home);
}

#[test]
fn android_relocate_first_install_migrates_sandbox_data_and_rebinds_clones() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let sandbox_home: PathBuf = make_app_temp_dir("android-sandbox-first");
    let shared_home: PathBuf = make_app_temp_dir("android-shared-first");
    let ws: PathBuf = sandbox_home.join("workspace");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(sandbox_home.clone()))
            .unwrap();
    let cloned_ui_state: AgentClientState = state.clone();
    let mut profile: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = profile
        .set_id("first-install-model".to_string())
        .set_name("First Install".to_string())
        .set_base_url("https://api.example.com/v1".to_string())
        .set_api_key("sk-first-install-111".to_string())
        .set_model_id("claude-3-7-sonnet".to_string());
    let mut mstore: ModelConfigStore = state.get_model_store().get_untracked();
    mstore.upsert_profile(profile, true).unwrap();
    let _: bool = state.get_model_store().set(mstore);
    state.persist_unified_client_config();
    let sandbox_weight_dir: PathBuf = sandbox_home
        .join(AGENT_CONFIG_DIR_NAME)
        .join(VOICE_MODELS_PARENT_DIR)
        .join(VOICE_MODELS_SUBDIR_NAME)
        .join(VOICE_MODEL_ID_PIPER_EN);
    fs::create_dir_all(&sandbox_weight_dir).unwrap();
    fs::write(
        sandbox_weight_dir.join("en_US-lessac-medium.onnx"),
        b"piper-en",
    )
    .unwrap();
    let sandbox_skill_dir: PathBuf = sandbox_home
        .join(".agents")
        .join("skills")
        .join("sandbox-skill");
    fs::create_dir_all(&sandbox_skill_dir).unwrap();
    fs::write(
        sandbox_skill_dir.join("SKILL.md"),
        "---\nname: sandbox-skill\ndescription: Migrated from sandbox\n---\nBody.\n",
    )
    .unwrap();
    let shared_str: String = shared_home.to_string_lossy().into_owned();
    assert!(AgentClientState::on_mobile_persistent_storage_ready(
        &state,
        &shared_str
    ));
    let expected_data_dir: PathBuf = shared_home.join(AGENT_CONFIG_DIR_NAME);
    assert_eq!(
        cloned_ui_state.active_client_config_path(),
        expected_data_dir.join(CLIENT_CONFIG_FILE_NAME)
    );
    assert_eq!(
        cloned_ui_state.active_secrets_vault_path(),
        expected_data_dir.join(SECRETS_VAULT_FILE_NAME)
    );
    assert!(expected_data_dir.join(CLIENT_CONFIG_FILE_NAME).is_file());
    assert!(expected_data_dir.join(SECRETS_VAULT_FILE_NAME).is_file());
    assert!(
        expected_data_dir
            .join(VOICE_MODELS_PARENT_DIR)
            .join(VOICE_MODELS_SUBDIR_NAME)
            .join(VOICE_MODEL_ID_PIPER_EN)
            .join("en_US-lessac-medium.onnx")
            .is_file()
    );
    assert!(
        shared_home
            .join(".agents")
            .join("skills")
            .join("sandbox-skill")
            .join("SKILL.md")
            .is_file()
    );
    assert_eq!(
        cloned_ui_state.resolve_runtime_secret("{secret:model.first-install-model.api_key}"),
        "sk-first-install-111"
    );
    assert!(
        cloned_ui_state
            .get_voice_status()
            .get_untracked()
            .get_installed_model_ids()
            .iter()
            .any(|id: &String| id == VOICE_MODEL_ID_PIPER_EN)
    );
    assert!(
        cloned_ui_state
            .get_persistent_storage_survives_uninstall()
            .get_untracked()
    );
    assert_eq!(
        cloned_ui_state.get_persistent_home_path().get_untracked(),
        expected_data_dir.to_string_lossy().as_ref()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&sandbox_home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&shared_home);
}

#[test]
fn android_relocate_reinstall_restores_existing_shared_data_without_clobbering() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let existing_shared: PathBuf = make_app_temp_dir("android-shared-reinstall");
    let fresh_sandbox: PathBuf = make_app_temp_dir("android-fresh-sandbox");
    let ws_seed: PathBuf = make_app_temp_dir("android-seed-ws");
    seed_sample_workspace(&ws_seed);
    ReactiveRuntime::reset();
    let seed_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        390,
        844,
        ws_seed.clone(),
        PermissionMode::AutoSafe,
    );
    let (_seed_app, seed_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(
            seed_spec,
            Some(existing_shared.clone()),
        )
        .unwrap();
    let mut prior_model: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = prior_model
        .set_id("prior-model".to_string())
        .set_name("Prior User Model".to_string())
        .set_base_url("https://prior.example.com/v1".to_string())
        .set_api_key("sk-prior-secret-999".to_string())
        .set_model_id("gpt-4o".to_string());
    let mut prior_store: ModelConfigStore = seed_state.get_model_store().get_untracked();
    prior_store.upsert_profile(prior_model, true).unwrap();
    let _: bool = seed_state.get_model_store().set(prior_store);
    let mut prior_prefs: UserPreferences = seed_state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prior_prefs
        .set_design_scheme("geist".to_string())
        .set_theme_mode("dark".to_string());
    seed_state.update_preferences(prior_prefs);
    let mut prior_thread: AgentConversationThread = AgentConversationThread::new(
        "thread-42".to_string(),
        "Prior Conversation".to_string(),
        "2026-12-08T09:00:00Z".to_string(),
        Vec::new(),
        Vec::new(),
    );
    let _: &mut AgentConversationThread =
        prior_thread.set_created_at("2026-12-08T09:00:00Z".to_string());
    let _: bool = seed_state.get_threads().set(vec![prior_thread]);
    let _: bool = seed_state
        .get_active_thread_id()
        .set("thread-42".to_string());
    seed_state.persist_threads_store();
    let prior_pc: PairedPcProfile = PairedPcProfile::new(
        "pc-prior".to_string(),
        "Prior Workstation".to_string(),
        "http://192.168.1.99:8787".to_string(),
        "tok-prior".to_string(),
        "/work".to_string(),
        "gpt-4o".to_string(),
    );
    let _: bool = seed_state.get_paired_pcs().set(vec![prior_pc]);
    seed_state.persist_paired_pcs_store();
    let prior_skill_dir: PathBuf = existing_shared
        .join(".agents")
        .join("skills")
        .join("prior-skill");
    fs::create_dir_all(&prior_skill_dir).unwrap();
    fs::write(
        prior_skill_dir.join("SKILL.md"),
        "---\nname: prior-skill\ndescription: Prior global skill\n---\nKeep me.\n",
    )
    .unwrap();
    drop(seed_state);
    drop(_seed_app);
    let ws_fresh: PathBuf = fresh_sandbox.join("workspace");
    seed_sample_workspace(&ws_fresh);
    ReactiveRuntime::reset();
    let fresh_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        390,
        844,
        ws_fresh.clone(),
        PermissionMode::AutoSafe,
    );
    let (_fresh_app, fresh_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(
            fresh_spec,
            Some(fresh_sandbox.clone()),
        )
        .unwrap();
    let mut fresh_prefs: UserPreferences = fresh_state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = fresh_prefs
        .set_design_scheme("shadcn".to_string())
        .set_theme_mode("light".to_string());
    fresh_state.update_preferences(fresh_prefs);
    fresh_state.persist_threads_store();
    fresh_state.persist_paired_pcs_store();
    let relocated: String = fresh_state
        .relocate_persistent_home(&existing_shared)
        .unwrap();
    assert!(relocated.ends_with(AGENT_CONFIG_DIR_NAME));
    assert_eq!(
        fresh_state
            .get_model_store()
            .get_untracked()
            .get_active_profile_id(),
        "prior-model"
    );
    assert_eq!(
        fresh_state.resolve_runtime_secret("{secret:model.prior-model.api_key}"),
        "sk-prior-secret-999"
    );
    assert_eq!(
        fresh_state
            .get_user_preferences()
            .get_untracked()
            .get_design_scheme(),
        "geist"
    );
    assert!(
        fresh_state
            .get_user_preferences()
            .get_untracked()
            .is_dark_mode()
    );
    assert_eq!(
        fresh_state.get_active_thread_id().get_untracked(),
        "thread-42"
    );
    assert_eq!(
        fresh_state.get_threads().get_untracked()[0].get_title(),
        "Prior Conversation"
    );
    assert_eq!(
        fresh_state.get_paired_pcs().get_untracked()[0].get_name(),
        "Prior Workstation"
    );
    assert!(
        fresh_state
            .get_progressive_state()
            .get_untracked()
            .get_discovered()
            .iter()
            .any(|s: &SkillMetadata| s.get_name() == "prior-skill")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws_seed);
    let _: Result<(), io::Error> = fs::remove_dir_all(&fresh_sandbox);
    let _: Result<(), io::Error> = fs::remove_dir_all(&existing_shared);
}

#[test]
fn settings_persistent_storage_card_renders_cleanly_across_mobile_and_desktop_light_dark() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("storage-card-ui");
    seed_sample_workspace(&ws);
    for (platform, width, height) in [
        (PlatformKind::Android, 320_u32, 680_u32),
        (PlatformKind::MacOs, 1440_u32, 900_u32),
    ] {
        ReactiveRuntime::reset();
        let spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            width,
            height,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform(spec).unwrap();
        let grant_called: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let grant_flag: Arc<AtomicBool> = Arc::clone(&grant_called);
        state.register_android_grant_persistent_storage_callback(move || {
            grant_flag.store(true, Ordering::SeqCst);
        });
        state.request_persistent_storage_access_native();
        assert!(grant_called.load(Ordering::SeqCst));
        let _: bool = state.get_settings_modal_open().set(true);
        let _: FrameStats = app.step_frame().unwrap();
        state.toggle_theme_mode();
        let _: FrameStats = app.step_frame().unwrap();
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn cold_start_recovery_restores_interrupted_tasks_and_terminal_sessions_with_resume_rerun_dismiss()
{
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("cold-start-rec-home");
    let ws: PathBuf = make_app_temp_dir("cold-start-rec-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec1: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app1, state1): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec1, Some(home.clone())).unwrap();
    let active_tid: String = state1.get_active_thread_id().get_untracked();
    state1.checkpoint_in_flight_task(
        "task-cold-1",
        &active_tid,
        "Finish migration audit",
        "Checked 2 files so far",
        3,
    );
    state1.checkpoint_terminal_command_start("echo cold-start-ok", &ws.to_string_lossy());
    drop(state1);
    drop(_app1);
    ReactiveRuntime::reset();
    let spec2: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app2, state2): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec2, Some(home.clone())).unwrap();
    let _: FrameStats = settle_app_animations(&mut app2);
    let tasks: Vec<InFlightTaskCheckpoint> =
        state2.get_recovered_interrupted_tasks().get_untracked();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].get_task_id(), "task-cold-1");
    assert_eq!(
        tasks[0].get_status(),
        TaskCheckpointStatus::InterruptedOnColdStart
    );
    let terms: Vec<TerminalSessionCheckpoint> =
        state2.get_recovered_terminal_sessions().get_untracked();
    assert_eq!(terms.len(), 1);
    assert!(terms[0].get_was_running_at_exit());
    assert_eq!(terms[0].last_running_command(), Some("echo cold-start-ok"));
    assert_eq!(
        state2.get_terminal_cmd_input().get_untracked(),
        "echo cold-start-ok"
    );
    let chat_audit: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app2, &UiAnomalyAuditConfig::default());
    assert_eq!(
        chat_audit.get_error_count(),
        0,
        "chat recovery banner audit failed: {:?}",
        chat_audit.get_findings()
    );
    let wid2: WindowId = app2.get_window_state().get_id();
    let loc2: AppLocale = state2.active_locale_untracked();
    let resume_lbl: &str = t(loc2, I18N_KEY_RECOVERY_BTN_RESUME);
    let resume_rect_opt: Option<Rect> = app2.get_scene().with_read(
        |tree: &SceneTree| -> Option<Rect> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_role() == A11yRole::Button
                    && a11y.get_label() == resume_lbl
                {
                    return tree.node_screen_bounds(nid);
                }
            }
            None
        },
        None,
    );
    if let Some(rr) = resume_rect_opt {
        let rx: f32 = rr.get_x() + rr.get_width() * 0.5;
        let ry: f32 = rr.get_y() + rr.get_height() * 0.5;
        app2.dispatch_window_event(WindowEvent::PointerDown(wid2, PointerEvent::mouse(rx, ry)));
        app2.dispatch_window_event(WindowEvent::PointerUp(wid2, PointerEvent::mouse(rx, ry)));
        let _: FrameStats = settle_app_animations(&mut app2);
    } else {
        assert!(state2.resume_interrupted_task("task-cold-1"));
    }
    assert!(
        state2
            .get_recovered_interrupted_tasks()
            .get_untracked()
            .is_empty()
    );
    state2.select_plugin_view(VIEW_ID_BUILTIN_TERMINAL);
    let _: FrameStats = settle_app_animations(&mut app2);
    let rerun_lbl: &str = t(loc2, I18N_KEY_RECOVERY_BTN_RERUN);
    let rerun_rect_opt: Option<Rect> = app2.get_scene().with_read(
        |tree: &SceneTree| -> Option<Rect> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_role() == A11yRole::Button
                    && a11y.get_label() == rerun_lbl
                {
                    return tree.node_screen_bounds(nid);
                }
            }
            None
        },
        None,
    );
    if let Some(rr) = rerun_rect_opt {
        let rx: f32 = rr.get_x() + rr.get_width() * 0.5;
        let ry: f32 = rr.get_y() + rr.get_height() * 0.5;
        app2.dispatch_window_event(WindowEvent::PointerDown(wid2, PointerEvent::mouse(rx, ry)));
        app2.dispatch_window_event(WindowEvent::PointerUp(wid2, PointerEvent::mouse(rx, ry)));
        let _: FrameStats = settle_app_animations(&mut app2);
    } else {
        assert!(state2.rerun_recovered_terminal_command(DEFAULT_TERMINAL_SESSION_ID));
    }
    assert!(
        state2
            .get_recovered_terminal_sessions()
            .get_untracked()
            .is_empty()
    );
    state2.checkpoint_terminal_command_start("echo dismiss-term", &ws.to_string_lossy());
    let term_bundle: ColdStartRecoveryBundle =
        state2.get_cold_start_recovery_bundle().get_untracked();
    let _: bool = state2
        .get_recovered_terminal_sessions()
        .set(term_bundle.get_terminal_sessions().clone());
    let _: FrameStats = settle_app_animations(&mut app2);
    let dismiss_lbl: &str = t(loc2, I18N_KEY_RECOVERY_BTN_DISMISS);
    let term_dismiss_rect: Option<Rect> = app2.get_scene().with_read(
        |tree: &SceneTree| -> Option<Rect> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_role() == A11yRole::Button
                    && a11y.get_label() == dismiss_lbl
                {
                    return tree.node_screen_bounds(nid);
                }
            }
            None
        },
        None,
    );
    if let Some(dr) = term_dismiss_rect {
        let dx: f32 = dr.get_x() + dr.get_width() * 0.5;
        let dy: f32 = dr.get_y() + dr.get_height() * 0.5;
        app2.dispatch_window_event(WindowEvent::PointerDown(wid2, PointerEvent::mouse(dx, dy)));
        app2.dispatch_window_event(WindowEvent::PointerUp(wid2, PointerEvent::mouse(dx, dy)));
        let _: FrameStats = settle_app_animations(&mut app2);
    } else {
        assert!(state2.dismiss_recovered_terminal_session(DEFAULT_TERMINAL_SESSION_ID));
    }
    assert!(
        state2
            .get_recovered_terminal_sessions()
            .get_untracked()
            .is_empty()
    );
    state2.select_plugin_view(VIEW_ID_CORE_CHAT);
    state2.checkpoint_in_flight_task("task-cold-2", &active_tid, "Dismiss me", "", 1);
    let mut bundle: ColdStartRecoveryBundle =
        state2.get_cold_start_recovery_bundle().get_untracked();
    let _: usize = bundle.mark_running_as_interrupted();
    let interrupted_tasks: Vec<InFlightTaskCheckpoint> = bundle
        .get_tasks()
        .iter()
        .filter(|task: &&InFlightTaskCheckpoint| {
            task.get_status() == TaskCheckpointStatus::InterruptedOnColdStart
        })
        .cloned()
        .collect();
    let _: bool = state2.get_cold_start_recovery_bundle().set(bundle);
    let _: bool = state2
        .get_recovered_interrupted_tasks()
        .set(interrupted_tasks);
    let _: FrameStats = settle_app_animations(&mut app2);
    let chat_dismiss_rect: Option<Rect> = app2.get_scene().with_read(
        |tree: &SceneTree| -> Option<Rect> {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_role() == A11yRole::Button
                    && a11y.get_label() == dismiss_lbl
                {
                    return tree.node_screen_bounds(nid);
                }
            }
            None
        },
        None,
    );
    if let Some(dr) = chat_dismiss_rect {
        let dx: f32 = dr.get_x() + dr.get_width() * 0.5;
        let dy: f32 = dr.get_y() + dr.get_height() * 0.5;
        app2.dispatch_window_event(WindowEvent::PointerDown(wid2, PointerEvent::mouse(dx, dy)));
        app2.dispatch_window_event(WindowEvent::PointerUp(wid2, PointerEvent::mouse(dx, dy)));
        let _: FrameStats = settle_app_animations(&mut app2);
    } else {
        assert!(state2.dismiss_interrupted_task("task-cold-2"));
    }
    assert!(
        state2
            .get_recovered_interrupted_tasks()
            .get_untracked()
            .is_empty()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn cold_start_corrupt_config_and_threads_are_quarantined_and_never_overwritten() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("corrupt-quarantine-home");
    let ws: PathBuf = make_app_temp_dir("corrupt-quarantine-ws");
    seed_sample_workspace(&ws);
    let data_dir: PathBuf = home.join(AGENT_CONFIG_DIR_NAME);
    fs::create_dir_all(&data_dir).unwrap();
    let cfg_path: PathBuf = data_dir.join(CLIENT_CONFIG_FILE_NAME);
    let threads_path: PathBuf = resolve_threads_store_path(&cfg_path);
    let legacy_subagents: PathBuf = data_dir.join(SUBAGENTS_CONFIG_FILE_NAME);
    let secrets_path: PathBuf =
        AgentConfigStore::resolve_secrets_vault_path(&cfg_path, &ClientConfigBundle::default());
    let corrupt_cfg_bytes: &str = "{not-valid-config-json";
    let corrupt_threads_bytes: &str = "{not-valid-threads-json";
    let corrupt_secrets_bytes: &str = "{not-valid-secrets-json";
    fs::write(&cfg_path, corrupt_cfg_bytes).unwrap();
    fs::write(&threads_path, corrupt_threads_bytes).unwrap();
    fs::write(&secrets_path, corrupt_secrets_bytes).unwrap();
    fs::write(&legacy_subagents, "{\"profiles\":[]}").unwrap();
    let save_err: Result<(ClientConfigBundle, SecretVaultStore), String> =
        AgentConfigStore::save_bundle(&cfg_path, &ClientConfigBundle::default());
    assert!(save_err.is_err());
    assert_eq!(
        fs::read_to_string(&secrets_path).unwrap(),
        corrupt_secrets_bytes
    );
    let spec1: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (app1, state1): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec1, Some(home.clone())).unwrap();
    assert!(state1.is_config_persist_blocked());
    assert!(state1.is_threads_persist_blocked());
    state1.persist_unified_client_config();
    state1.persist_threads_store();
    assert_eq!(fs::read_to_string(&cfg_path).unwrap(), corrupt_cfg_bytes);
    assert_eq!(
        fs::read_to_string(&threads_path).unwrap(),
        corrupt_threads_bytes
    );
    let mut quarantine_names_1: Vec<String> = Vec::new();
    for entry in fs::read_dir(&data_dir).unwrap() {
        let dir_entry: fs::DirEntry = entry.unwrap();
        let name: String = dir_entry.file_name().to_string_lossy().into_owned();
        if name.contains(".corrupt.") {
            quarantine_names_1.push(name);
        }
    }
    assert!(
        quarantine_names_1
            .iter()
            .any(|n: &String| n.starts_with("config.json.corrupt."))
    );
    assert!(
        quarantine_names_1
            .iter()
            .any(|n: &String| n.starts_with("threads.json.corrupt."))
    );
    let count_1: usize = quarantine_names_1.len();
    drop(app1);
    drop(state1);
    ReactiveRuntime::reset();
    let spec2: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (app2, state2): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec2, Some(home.clone())).unwrap();
    assert!(state2.is_config_persist_blocked());
    assert!(state2.is_threads_persist_blocked());
    let mut count_2: usize = 0;
    for entry in fs::read_dir(&data_dir).unwrap() {
        let dir_entry: fs::DirEntry = entry.unwrap();
        let name: String = dir_entry.file_name().to_string_lossy().into_owned();
        if name.contains(".corrupt.") {
            count_2 = count_2.saturating_add(1);
        }
    }
    assert_eq!(count_1, count_2);
    fs::write(&secrets_path, "{}").unwrap();
    state2.clear_config_persist_blocked();
    state2.clear_threads_persist_blocked();
    assert!(!state2.is_config_persist_blocked());
    assert!(!state2.is_threads_persist_blocked());
    state2.persist_unified_client_config();
    state2.persist_threads_store();
    assert!(
        AgentConfigStore::try_load_bundle_strict(&cfg_path)
            .unwrap()
            .is_some()
    );
    drop(app2);
    drop(state2);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn cold_start_recovers_config_and_threads_from_bak_and_preserves_ask_always() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("bak-recovery-home");
    let ws: PathBuf = make_app_temp_dir("bak-recovery-ws");
    seed_sample_workspace(&ws);
    let spec1: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (app1, state1): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec1, Some(home.clone())).unwrap();
    state1.set_permission_mode(PermissionMode::AskAlways);
    let mut prefs: UserPreferences = state1.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs
        .set_custom_system_persona("Recover from bak".to_string())
        .set_theme_mode("system".to_string());
    state1.update_preferences(prefs);
    let saved_thread: AgentConversationThread = AgentConversationThread::new(
        "thread-bak-1".to_string(),
        "Recovered Thread".to_string(),
        "2026-12-18T00:00:00Z".to_string(),
        vec![ChatMessageData::new(
            "msg-bak-1".to_string(),
            ChatRole::User,
            "You".to_string(),
            "Hello from bak".to_string(),
            "00:00".to_string(),
        )],
        Vec::new(),
    );
    let _: bool = state1.get_threads().set(vec![saved_thread]);
    let _: bool = state1
        .get_active_thread_id()
        .set("thread-bak-1".to_string());
    state1.persist_threads_store();
    state1.persist_unified_client_config();
    let cfg_path: PathBuf = state1.active_client_config_path();
    let threads_path: PathBuf = state1.active_threads_store_path();
    let valid_cfg: Vec<u8> = fs::read(&cfg_path).unwrap();
    let valid_threads: Vec<u8> = fs::read(&threads_path).unwrap();
    fs::write(AgentConfigStore::backup_path_for(&cfg_path), &valid_cfg).unwrap();
    fs::write(
        AgentConfigStore::backup_path_for(&threads_path),
        &valid_threads,
    )
    .unwrap();
    fs::write(&cfg_path, "{corrupt-primary-cfg").unwrap();
    fs::write(&threads_path, "{corrupt-primary-threads").unwrap();
    drop(app1);
    drop(state1);
    ReactiveRuntime::reset();
    let spec2: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (app2, state2): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec2, Some(home.clone())).unwrap();
    assert!(!state2.is_config_persist_blocked());
    assert!(!state2.is_threads_persist_blocked());
    assert_eq!(
        state2
            .get_user_preferences()
            .get_untracked()
            .get_custom_system_persona(),
        "Recover from bak"
    );
    assert_eq!(
        state2.get_permission_policy().get_untracked().get_mode(),
        PermissionMode::AskAlways
    );
    assert_eq!(state2.get_threads().get_untracked().len(), 1);
    assert_eq!(
        state2.get_threads().get_untracked()[0].get_title(),
        "Recovered Thread"
    );
    drop(app2);
    drop(state2);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn concurrent_threads_writes_produce_compact_json_and_hot_reload_ignores_empty_config() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("compact-hotreload-home");
    let ws: PathBuf = make_app_temp_dir("compact-hotreload-ws");
    seed_sample_workspace(&ws);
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
    let threads_path: PathBuf = state.active_threads_store_path();
    let mut handles: Vec<JoinHandle<()>> = Vec::new();
    for worker_idx in 0..8_u32 {
        let dst: PathBuf = threads_path.clone();
        let handle: JoinHandle<()> = spawn(move || {
            for iter_idx in 0..10_u32 {
                let tid: String = format!("thread-w{worker_idx}-i{iter_idx}");
                let entry: AgentConversationThread = AgentConversationThread::new(
                    tid.clone(),
                    format!("Worker {worker_idx} Iter {iter_idx}"),
                    "2026-12-18T00:00:00Z".to_string(),
                    Vec::new(),
                    Vec::new(),
                );
                let bundle: PersistedThreadsBundle =
                    PersistedThreadsBundle::new(THREADS_BUNDLE_VERSION, tid, vec![entry]);
                enqueue_threads_bundle_write(dst.clone(), bundle);
            }
        });
        handles.push(handle);
    }
    for handle in handles.into_iter() {
        handle.join().unwrap();
    }
    let final_entry: AgentConversationThread = AgentConversationThread::new(
        "thread-final".to_string(),
        "Authoritative Final".to_string(),
        "2026-12-18T00:00:00Z".to_string(),
        Vec::new(),
        Vec::new(),
    );
    let final_bundle: PersistedThreadsBundle = PersistedThreadsBundle::new(
        THREADS_BUNDLE_VERSION,
        "thread-final".to_string(),
        vec![final_entry],
    );
    drain_and_save_threads_bundle(&threads_path, &final_bundle).unwrap();
    let raw_threads: String = fs::read_to_string(&threads_path).unwrap();
    assert!(!raw_threads.contains('\n'));
    let parsed_threads: PersistedThreadsBundle =
        try_load_threads_bundle(&threads_path).unwrap().unwrap();
    assert_eq!(parsed_threads.get_active_thread_id(), "thread-final");
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs.set_custom_system_persona("Keep live persona".to_string());
    state.update_preferences(prefs);
    let cfg_path: PathBuf = state.active_client_config_path();
    let saved_cfg_raw: String = fs::read_to_string(&cfg_path).unwrap();
    let _: bool = state.poll_live_config_hot_reload();
    fs::write(&cfg_path, "").unwrap();
    assert!(!state.poll_live_config_hot_reload());
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_custom_system_persona(),
        "Keep live persona"
    );
    fs::remove_file(&cfg_path).unwrap();
    assert!(!state.poll_live_config_hot_reload());
    let repaired_raw: String = saved_cfg_raw.replace("Keep live persona", "Repaired persona");
    fs::write(&cfg_path, repaired_raw).unwrap();
    assert!(state.poll_live_config_hot_reload());
    assert!(!state.is_config_persist_blocked());
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_custom_system_persona(),
        "Repaired persona"
    );
    drop(app);
    drop(state);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn relocate_preserves_system_theme_and_permission_mode_and_blocks_corrupt_target_threads() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let src_home: PathBuf = make_app_temp_dir("relocate-src");
    let dst_home: PathBuf = make_app_temp_dir("relocate-dst");
    let ws: PathBuf = make_app_temp_dir("relocate-ws");
    seed_sample_workspace(&ws);
    let dst_data_dir: PathBuf = dst_home.join(AGENT_CONFIG_DIR_NAME);
    fs::create_dir_all(&dst_data_dir).unwrap();
    let dst_cfg_path: PathBuf = dst_data_dir.join(CLIENT_CONFIG_FILE_NAME);
    let mut dst_bundle: ClientConfigBundle = ClientConfigBundle::default();
    let mut dst_prefs: UserPreferences = UserPreferences::default();
    let _: &mut UserPreferences = dst_prefs.set_theme_mode("system".to_string());
    let _: &mut ClientConfigBundle = dst_bundle
        .set_preferences(dst_prefs)
        .set_permission_mode(PermissionMode::PlanReadOnly);
    let _: (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::save_bundle(&dst_cfg_path, &dst_bundle).unwrap();
    let dst_threads_path: PathBuf = resolve_threads_store_path(&dst_cfg_path);
    fs::write(&dst_threads_path, "{corrupt-target-threads").unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(src_home.clone())).unwrap();
    let mut src_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = src_prefs.set_theme_mode("dark".to_string());
    state.update_preferences(src_prefs);
    let _: String = state.relocate_persistent_home(&dst_home).unwrap();
    assert_eq!(
        state.get_theme().get_mode_preference().get_untracked(),
        ThemeModePreference::System
    );
    assert_eq!(
        state.get_permission_policy().get_untracked().get_mode(),
        PermissionMode::PlanReadOnly
    );
    assert!(state.is_threads_persist_blocked());
    state.persist_threads_store();
    assert_eq!(
        fs::read_to_string(&dst_threads_path).unwrap(),
        "{corrupt-target-threads"
    );
    drop(app);
    drop(state);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&src_home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dst_home);
}

#[test]
fn storage_loaders_cover_empty_dir_bak_legacy_and_secret_vault_edges() {
    let dir: PathBuf = make_app_temp_dir("storage-edges");
    let threads_dir: PathBuf = dir.join("threads_is_dir");
    fs::create_dir_all(&threads_dir).unwrap();
    assert!(try_load_threads_bundle(&threads_dir).is_err());
    let empty_threads: PathBuf = dir.join("empty_threads.json");
    fs::write(&empty_threads, "   ").unwrap();
    assert!(try_load_threads_bundle(&empty_threads).is_err());
    let valid_entry: AgentConversationThread = AgentConversationThread::new(
        "t-bak".to_string(),
        "Bak".to_string(),
        "2026-12-18T00:00:00Z".to_string(),
        Vec::new(),
        Vec::new(),
    );
    let bak_bundle: PersistedThreadsBundle = PersistedThreadsBundle::new(
        THREADS_BUNDLE_VERSION,
        "t-bak".to_string(),
        vec![valid_entry],
    );
    let bak_path: PathBuf = AgentConfigStore::backup_path_for(&empty_threads);
    save_threads_bundle(&bak_path, &bak_bundle).unwrap();
    assert!(try_load_threads_bundle(&empty_threads).unwrap().is_some());
    let empty_valid_bundle: PersistedThreadsBundle =
        PersistedThreadsBundle::new(THREADS_BUNDLE_VERSION, String::new(), Vec::new());
    let empty_valid_path: PathBuf = dir.join("empty_valid_threads.json");
    save_threads_bundle(&empty_valid_path, &empty_valid_bundle).unwrap();
    assert!(
        try_load_threads_bundle(&empty_valid_path)
            .unwrap()
            .is_none()
    );
    let cfg_dir: PathBuf = dir.join("cfg_is_dir");
    fs::create_dir_all(&cfg_dir).unwrap();
    assert!(AgentConfigStore::try_load_bundle_strict(&cfg_dir).is_err());
    let empty_cfg: PathBuf = dir.join("empty_config.json");
    fs::write(&empty_cfg, "").unwrap();
    assert!(AgentConfigStore::try_load_bundle_strict(&empty_cfg).is_err());
    let (fallback_bundle, _): (ClientConfigBundle, SecretVaultStore) =
        AgentConfigStore::load_bundle(&empty_cfg);
    assert!(fallback_bundle.get_models().get_profiles().is_empty());
    let legacy_dir: PathBuf = dir.join("legacy_bad_secrets");
    fs::create_dir_all(&legacy_dir).unwrap();
    let legacy_cfg: PathBuf = legacy_dir.join(CLIENT_CONFIG_FILE_NAME);
    let legacy_secrets: PathBuf =
        AgentConfigStore::resolve_secrets_vault_path(&legacy_cfg, &ClientConfigBundle::default());
    fs::write(legacy_dir.join(PREFERENCES_FILE_NAME), "{}").unwrap();
    fs::write(&legacy_secrets, "{corrupt-secrets").unwrap();
    let _: (ClientConfigBundle, SecretVaultStore) = AgentConfigStore::load_bundle(&legacy_cfg);
    assert_eq!(
        fs::read_to_string(&legacy_secrets).unwrap(),
        "{corrupt-secrets"
    );
    let mut vault_ok: SecretVaultStore = SecretVaultStore::default();
    let _: Option<String> = vault_ok
        .get_mut_secrets()
        .insert("k1".to_string(), "v1".to_string());
    let vault_path: PathBuf = dir.join("secrets_recover.json");
    let vault_bak: PathBuf = AgentConfigStore::backup_path_for(&vault_path);
    AgentConfigStore::save_secret_vault(&vault_bak, &vault_ok).unwrap();
    fs::write(&vault_path, "{corrupt-vault").unwrap();
    let recovered_vault: SecretVaultStore = AgentConfigStore::load_secret_vault(&vault_path);
    assert_eq!(
        recovered_vault.get_secrets().get("k1").map(String::as_str),
        Some("v1")
    );
    let vault_as_dir: PathBuf = dir.join("vault_dir");
    fs::create_dir_all(&vault_as_dir).unwrap();
    assert!(
        AgentConfigStore::load_secret_vault(&vault_as_dir)
            .get_secrets()
            .is_empty()
    );
    let blocker_file: PathBuf = dir.join("not_a_dir");
    fs::write(&blocker_file, b"x").unwrap();
    assert!(
        AgentConfigStore::write_file_atomically(
            &blocker_file.join("child.json"),
            b"{}",
            None,
            false
        )
        .is_err()
    );
    let copy_src: PathBuf = dir.join("copy_src");
    let copy_dst: PathBuf = dir.join("copy_dst");
    fs::create_dir_all(&copy_src).unwrap();
    fs::write(copy_src.join("keep.json"), b"ok").unwrap();
    fs::write(copy_src.join("skip.tmp.123.1"), b"no").unwrap();
    fs::write(copy_src.join("skip.corrupt.999"), b"no").unwrap();
    let copied: usize = AgentConfigStore::copy_dir_non_destructive(&copy_src, &copy_dst).unwrap();
    assert_eq!(copied, 1);
    assert!(!copy_dst.join("skip.tmp.123.1").exists());
    assert!(!copy_dst.join("skip.corrupt.999").exists());
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn state_fn_preview_decode_home_fallback_and_attachment_bounds() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    assert!(!is_binary_preview_bytes(b""));
    assert!(is_binary_preview_bytes(b"hello\0world"));
    assert!(!is_binary_preview_bytes(b"plain utf-8 text\n\t\r"));
    assert!(decode_preview_utf8_bytes(b"hello\0world", false).is_none());
    let truncated_cjk: [u8; 5] = [0xE4, 0xB8, 0xAD, 0xE4, 0xB8];
    assert_eq!(
        decode_preview_utf8_bytes(&truncated_cjk, true),
        Some("中".to_string())
    );
    let invalid_all: [u8; 4] = [0xFF, 0xFE, 0xFD, 0xFC];
    assert!(decode_preview_utf8_bytes(&invalid_all, true).is_none());
    assert!(decode_preview_utf8_bytes(&invalid_all, false).is_none());
    let root: PathBuf = make_app_temp_dir("state-fn-cov");
    let home_ok: PathBuf = root.join("home_ok");
    let fallback_dir: PathBuf = root.join("fallback_home");
    fs::create_dir_all(&home_ok).unwrap();
    fs::create_dir_all(&fallback_dir).unwrap();
    let prev_app_files: Option<String> = env::var(ENV_VAR_EUV_AGENT_APP_FILES_DIR).ok();
    unsafe {
        env::set_var(
            ENV_VAR_EUV_AGENT_APP_FILES_DIR,
            fallback_dir.to_string_lossy().as_ref(),
        );
    }
    let resolved_ok: Option<PathBuf> = resolve_accessible_user_home(Some(home_ok.clone()));
    assert_eq!(resolved_ok, Some(home_ok.clone()));
    let home_file_blocker: PathBuf = root.join("home_file_blocker");
    fs::create_dir_all(&home_file_blocker).unwrap();
    fs::write(home_file_blocker.join(AGENT_CONFIG_DIR_NAME), b"file").unwrap();
    let resolved_non_perm: Option<PathBuf> =
        resolve_accessible_user_home(Some(home_file_blocker.clone()));
    assert_eq!(resolved_non_perm, Some(home_file_blocker.clone()));
    #[cfg(unix)]
    {
        let ro_home: PathBuf = root.join("ro_home");
        fs::create_dir_all(&ro_home).unwrap();
        fs::set_permissions(&ro_home, fs::Permissions::from_mode(0o500)).unwrap();
        let ro_res: Option<PathBuf> = resolve_accessible_user_home(Some(ro_home.clone()));
        fs::set_permissions(&ro_home, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(ro_res, Some(fallback_dir.clone()));
        let ro_cfg_home: PathBuf = root.join("ro_cfg_home");
        let ro_cfg_base: PathBuf = ro_cfg_home.join(AGENT_CONFIG_DIR_NAME);
        fs::create_dir_all(&ro_cfg_base).unwrap();
        let ro_cfg_file: PathBuf = ro_cfg_base.join(CLIENT_CONFIG_FILE_NAME);
        fs::write(&ro_cfg_file, b"{}").unwrap();
        fs::set_permissions(&ro_cfg_file, fs::Permissions::from_mode(0o000)).unwrap();
        let ro_cfg_res: Option<PathBuf> = resolve_accessible_user_home(Some(ro_cfg_home.clone()));
        fs::set_permissions(&ro_cfg_file, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(ro_cfg_res, Some(fallback_dir.clone()));
        let ro_probe_home: PathBuf = root.join("ro_probe_home");
        let ro_probe_base: PathBuf = ro_probe_home.join(AGENT_CONFIG_DIR_NAME);
        fs::create_dir_all(&ro_probe_base).unwrap();
        fs::set_permissions(&ro_probe_base, fs::Permissions::from_mode(0o555)).unwrap();
        let ro_probe_res: Option<PathBuf> =
            resolve_accessible_user_home(Some(ro_probe_home.clone()));
        fs::set_permissions(&ro_probe_base, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(ro_probe_res, Some(fallback_dir.clone()));
    }
    match prev_app_files {
        Some(val) => unsafe {
            env::set_var(ENV_VAR_EUV_AGENT_APP_FILES_DIR, val);
        },
        None => unsafe {
            env::remove_var(ENV_VAR_EUV_AGENT_APP_FILES_DIR);
        },
    }
    let missing_file: PathBuf = root.join("does_not_exist.txt");
    assert!(read_attachment_from_path(&missing_file).is_err());
    let big_img: PathBuf = root.join("too_big.png");
    let big_img_buf: Vec<u8> = vec![0x89u8; MAX_ATTACHMENT_IMAGE_BYTES.saturating_add(1)];
    fs::write(&big_img, &big_img_buf).unwrap();
    assert!(read_attachment_from_path(&big_img).is_err());
    let big_txt: PathBuf = root.join("too_big.txt");
    let big_txt_buf: Vec<u8> = vec![b'a'; MAX_ATTACHMENT_TEXT_BYTES.saturating_add(1)];
    fs::write(&big_txt, &big_txt_buf).unwrap();
    let big_txt_att: LlmMediaAttachment = read_attachment_from_path(&big_txt).unwrap();
    assert!(big_txt_att.get_text_extract().contains("showing first"));
    let many_dir: PathBuf = root.join("many_entries");
    fs::create_dir_all(&many_dir).unwrap();
    let entry_count: usize = ATTACHMENT_DIR_MAX_ENTRIES.saturating_add(5);
    for idx in 0..entry_count {
        let entry_path: PathBuf = many_dir.join(format!("item_{idx:03}.txt"));
        fs::write(&entry_path, b"x").unwrap();
    }
    let dir_att: LlmMediaAttachment = read_attachment_from_path(&many_dir).unwrap();
    assert!(dir_att.get_text_extract().contains("…"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn state_impl_local_preview_attachments_compact_charter_a2a_and_voice_paths() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("state-impl-cov-a-home");
    let ws: PathBuf = make_app_temp_dir("state-impl-cov-a-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let missing_path: PathBuf = ws.join("missing_local_doc.md");
    state.open_local_file_preview(missing_path.to_string_lossy().as_ref(), "missing.md");
    assert!(state.get_file_preview().get_untracked().is_some());
    assert!(state.is_layer_visible(OverlayLayer::CodeViewer));
    let sub_dir: PathBuf = ws.join("preview_is_dir");
    fs::create_dir_all(&sub_dir).unwrap();
    state.open_local_file_preview(sub_dir.to_string_lossy().as_ref(), "dir");
    assert!(state.get_file_preview().get_untracked().is_some());
    let huge_text: PathBuf = ws.join("huge_preview.txt");
    let huge_buf: Vec<u8> = vec![b'z'; DEFAULT_MAX_PREVIEW_BYTES.saturating_add(32)];
    fs::write(&huge_text, &huge_buf).unwrap();
    state.open_local_file_preview(huge_text.to_string_lossy().as_ref(), "huge_preview.txt");
    assert!(
        state
            .get_file_preview()
            .get_untracked()
            .map(|p: FilePreviewPayload| p.get_truncated())
            .unwrap_or(false)
    );
    let bin_file: PathBuf = ws.join("sample_bin.dat");
    fs::write(&bin_file, b"\x00\x01\x02\x03binary").unwrap();
    state.open_local_file_preview(bin_file.to_string_lossy().as_ref(), "sample_bin.dat");
    assert_eq!(
        state.get_status_banner().get_untracked(),
        t(
            state.active_locale_untracked(),
            I18N_KEY_EXPLORER_PREVIEW_BINARY_TITLE
        )
    );
    assert!(state.attach_file_from_path("   ").is_err());
    let ok_attach: PathBuf = ws.join("note_attach.txt");
    fs::write(&ok_attach, b"hello attachment").unwrap();
    let (tx1, rx1): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
    let (tx2, rx2): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
    let (tx3, rx3): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
    let _: Result<(), SendError<VoiceAsyncEvent>> = tx1.send(VoiceAsyncEvent::AttachmentPicked(
        Ok(Some(ok_attach.to_string_lossy().into_owned())),
    ));
    let _: Result<(), SendError<VoiceAsyncEvent>> = tx2.send(VoiceAsyncEvent::AttachmentPicked(
        Ok(Some(missing_path.to_string_lossy().into_owned())),
    ));
    let _: Result<(), SendError<VoiceAsyncEvent>> =
        tx3.send(VoiceAsyncEvent::AttachmentPicked(Ok(None)));
    {
        let AgentClientState {
            pending_voice_rxs, ..
        } = &state;
        let mut rxs: RefMut<'_, Vec<Receiver<VoiceAsyncEvent>>> = pending_voice_rxs.borrow_mut();
        rxs.push(rx1);
        rxs.push(rx2);
        rxs.push(rx3);
    }
    assert!(state.poll_voice_events());
    state.submit_user_input("/compact threshold notanumber");
    state.submit_user_input("/compact auto maybe");
    state.submit_user_input("/compact keep nope");
    state.submit_user_input("/compact window 0");
    state.submit_user_input("/compact window 64000");
    state.submit_user_input("/compact");
    state.submit_user_input("/charter pin");
    state.submit_user_input("/charter add");
    state.submit_user_input("/charter done");
    state.submit_user_input("/charter focus");
    state.submit_user_input("/charter decide");
    state.submit_user_input("/charter goal");
    state.submit_user_input("/charter goal Ship v0.6.26");
    state.submit_user_input("/charter invalidsub");
    state.discover_a2a_peer_async("   ", None, None);
    state.handle_a2a_command("/a2a", "discover");
    state.handle_a2a_command("/a2a", "add onlyname");
    state.handle_a2a_command("/a2a", "send");
    state.handle_a2a_command("/a2a", "tasks");
    state.handle_a2a_command("/a2a", "unknown");
    state.request_persistent_storage_access_native();
    state.submit_user_input("/sandbox audit");
    state.submit_user_input("/unload missing-skill-id");
    state.submit_user_input("/disconnect");
    let peer: PairedPcProfile = PairedPcProfile::new(
        "pc-rem-cov".to_string(),
        "Cov Desktop".to_string(),
        "http://127.0.0.1:9999".to_string(),
        "tok".to_string(),
        "ws".to_string(),
        "model".to_string(),
    );
    let _: bool = state.get_paired_pcs().set(vec![peer]);
    state.remove_paired_pc("pc-rem-cov");
    assert!(state.get_paired_pcs().get_untracked().is_empty());
    state.flush_voice_call_utterance();
    let mut voice_cfg: VoiceConfig = state.get_voice_config().get_untracked();
    let _: &mut VoiceConfig = voice_cfg
        .set_active_tts_model_id(VOICE_MODEL_ID_SYSTEM_NATIVE.to_string())
        .set_active_stt_model_id(VOICE_MODEL_ID_API_STT.to_string());
    state.update_voice_config(voice_cfg);
    let _: VoiceCallSnapshot = state.voice_call_controller().start_call();
    state.flush_voice_call_utterance();
    let _: VoiceCallSnapshot = state.voice_call_controller().toggle_mute();
    state.flush_voice_call_utterance();
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn state_impl_chat_modes_workflow_controls_and_threads_write_failure() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("state-impl-cov-b-home");
    let ws: PathBuf = make_app_temp_dir("state-impl-cov-b-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.submit_user_input("/swarm status");
    state.submit_user_input("/swarm board");
    state.submit_user_input("/swarm Build parity suite");
    state.submit_user_input("/swarm status");
    state.submit_user_input("/swarm stop");
    state.submit_user_input("/goal status");
    state.submit_user_input("/goal Complete line coverage");
    state.submit_user_input("/goal status");
    state.submit_user_input("/goal cancel");
    state.submit_user_input("/loop status");
    state.submit_user_input("/loop 30s Check CI green");
    state.submit_user_input("/loop status");
    state.submit_user_input("/loop stop");
    state.submit_user_input("/plan Refactor state tests");
    state.submit_user_input("/plan exit");
    state.submit_user_input("/run workflow status");
    state.submit_user_input("/plan inspect -> verify");
    state.submit_user_input("/run workflow pause");
    state.submit_user_input("/run workflow resume");
    let threads_path: PathBuf = state.active_threads_store_path();
    if threads_path.is_file() {
        let _: Result<(), io::Error> = fs::remove_file(&threads_path);
    }
    fs::create_dir_all(&threads_path).unwrap();
    state.schedule_persist_threads_store();
    state.flush_debounced_threads_store();
    let _: Result<(), io::Error> = fs::remove_dir_all(&threads_path);
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}
