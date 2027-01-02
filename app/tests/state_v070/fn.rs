use super::*;

#[test]
fn per_thread_model_isolation_cold_start_reload_and_deleted_profile_fallback() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("v070-thread-model-home");
    let ws: PathBuf = make_app_temp_dir("v070-thread-model-ws");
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
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec.clone(), Some(home.clone()))
            .unwrap();
    let mut prof_a: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = prof_a
        .set_id("prof-alpha".to_string())
        .set_name("Alpha".to_string())
        .set_base_url("https://api.example.com/v1".to_string())
        .set_api_key("sk-alpha".to_string())
        .set_model_id("alpha-model".to_string());
    let mut prof_b: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = prof_b
        .set_id("prof-beta".to_string())
        .set_name("Beta".to_string())
        .set_base_url("https://api.example.com/v1".to_string())
        .set_api_key("sk-beta".to_string())
        .set_model_id("beta-model".to_string());
    let mut store: ModelConfigStore = ModelConfigStore::default();
    store.upsert_profile(prof_a, true).unwrap();
    store.upsert_profile(prof_b, false).unwrap();
    let _: bool = state.get_model_store().set(store);
    assert!(state.select_model_profile("prof-alpha"));
    let thread_a: String = state.get_active_thread_id().get_untracked();
    let thread_b: String = state.create_new_thread();
    assert!(state.select_thread_model_profile("prof-beta"));
    assert_eq!(
        state.get_active_thread_model_profile_id().get_untracked(),
        "prof-beta"
    );
    assert_eq!(state.get_active_model().get_untracked(), "beta-model");
    assert_eq!(
        state
            .get_model_store()
            .get_untracked()
            .get_active_profile_id(),
        "prof-beta"
    );
    state.select_thread(&thread_a);
    assert_eq!(
        state.get_active_thread_model_profile_id().get_untracked(),
        "prof-alpha"
    );
    assert_eq!(state.get_active_model().get_untracked(), "alpha-model");
    assert_eq!(
        state
            .resolve_thread_model_profile(&thread_b)
            .map(|p: ModelProviderProfile| p.get_id().clone()),
        Some("prof-beta".to_string())
    );
    state.select_thread(&thread_b);
    assert_eq!(
        state.get_active_thread_model_profile_id().get_untracked(),
        "prof-beta"
    );
    assert_eq!(state.get_active_model().get_untracked(), "beta-model");
    state.persist_unified_client_config();
    state.persist_threads_store();
    ReactiveRuntime::reset();
    let (_app2, state2): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    assert_eq!(state2.get_active_thread_id().get_untracked(), thread_b);
    assert_eq!(
        state2.get_active_thread_model_profile_id().get_untracked(),
        "prof-beta"
    );
    assert_eq!(state2.get_active_model().get_untracked(), "beta-model");
    assert_eq!(
        state2
            .resolve_thread_model_profile(&thread_a)
            .map(|p: ModelProviderProfile| p.get_id().clone()),
        Some("prof-alpha".to_string())
    );
    state2.delete_model_profile("prof-beta");
    assert_eq!(
        state2.get_active_thread_model_profile_id().get_untracked(),
        "prof-alpha"
    );
    assert_eq!(state2.get_active_model().get_untracked(), "alpha-model");
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn route_stack_multi_level_pop_and_seven_tier_overlay_back_priority() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("v070-route-back-home");
    let ws: PathBuf = make_app_temp_dir("v070-route-back-ws");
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
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    assert!(!state.can_go_back());
    state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    state.select_plugin_view(VIEW_ID_BUILTIN_SCHEDULES);
    state.select_plugin_view(VIEW_ID_MEMORY);
    assert!(state.can_go_back());
    assert_eq!(state.get_route_stack().get_untracked().len(), 3);
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: bool = state.get_model_form_open().set(true);
    let _: bool = state.get_header_overflow_menu_open().set(true);
    let _: bool = state
        .get_history_context_menu()
        .set(Some(("thread-1".to_string(), Point::new(10.0, 20.0))));
    let _: bool = state
        .get_chat_inspector_tab()
        .set(Some(ChatInspectorTab::Charter));
    assert!(state.handle_system_back_step());
    assert!(state.get_history_context_menu().get_untracked().is_none());
    assert!(state.get_header_overflow_menu_open().get_untracked());
    assert!(state.handle_system_back_step());
    assert!(!state.get_header_overflow_menu_open().get_untracked());
    assert!(state.get_model_form_open().get_untracked());
    assert!(state.handle_system_back_step());
    assert!(!state.get_model_form_open().get_untracked());
    assert!(state.get_settings_modal_open().get_untracked());
    assert!(state.handle_system_back_step());
    assert!(!state.get_settings_modal_open().get_untracked());
    assert!(state.get_chat_inspector_tab().get_untracked().is_some());
    assert!(state.handle_system_back_step());
    assert!(state.get_chat_inspector_tab().get_untracked().is_none());
    assert!(state.handle_system_back_step());
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_BUILTIN_SCHEDULES
    );
    assert!(state.handle_system_back_step());
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_PLUGINS
    );
    assert!(state.handle_system_back_step());
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_CHAT
    );
    assert!(!state.can_go_back());
    assert!(!state.handle_system_back_step());
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn recursive_subagent_tree_zero_focus_steal_and_cycle_safe_cascade_delete() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("v070-subagent-tree-home");
    let ws: PathBuf = make_app_temp_dir("v070-subagent-tree-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::Yolo,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec.clone(), Some(home.clone()))
            .unwrap();
    let root_id: String = state.get_active_thread_id().get_untracked();
    let rev_before: u64 = state.get_subagent_tasks_rev().get_untracked();
    let child_id: String = state.create_child_subagent_thread(
        &root_id,
        "worker-1",
        "Coder",
        "task-w1",
        "Implement parser",
    );
    let grandchild_id: String = state.create_child_subagent_thread(
        &child_id,
        "worker-2",
        "Verifier",
        "task-w2",
        "Verify parser",
    );
    assert_eq!(state.get_active_thread_id().get_untracked(), root_id);
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_CHAT
    );
    assert!(state.get_subagent_tasks_rev().get_untracked() > rev_before);
    let bg_create: Value = state
        .execute_client_control_action_for_thread(
            &root_id,
            ClientControlAction::CreateThread {
                title: Some("Helper Thread".to_string()),
                initial_message: Some("Ready to assist.".to_string()),
                execution_target: None,
            },
        )
        .unwrap();
    let helper_id: String = bg_create
        .get(TKEY_THREAD_ID)
        .and_then(Value::as_str)
        .unwrap()
        .to_string();
    assert_eq!(state.get_active_thread_id().get_untracked(), root_id);
    let bg_takeover: Value = state
        .execute_client_control_action_for_thread(
            &child_id,
            ClientControlAction::TakeoverThread {
                thread_id: child_id.clone(),
                handoff_message: Some("Child finished step.".to_string()),
                switch_view: true,
            },
        )
        .unwrap();
    assert_eq!(bg_takeover.get("switched"), Some(&Value::Bool(false)));
    assert_eq!(state.get_active_thread_id().get_untracked(), root_id);
    let threads_now: Vec<AgentConversationThread> = state.get_threads().get_untracked();
    let child_ref: &AgentConversationThread = threads_now
        .iter()
        .find(|t: &&AgentConversationThread| t.get_id().as_str() == child_id.as_str())
        .unwrap();
    assert_eq!(
        child_ref.try_get_parent_thread_id().as_deref(),
        Some(root_id.as_str())
    );
    assert_eq!(
        child_ref.try_get_subagent_name().as_deref(),
        Some("worker-1")
    );
    assert!(
        child_ref
            .get_messages()
            .first()
            .is_some_and(|m: &ChatMessageData| m.get_role() == ChatRole::User
                && m.get_author() == CHAT_AUTHOR_USER
                && m.get_content() == "Implement parser")
    );
    let gc_ref: &AgentConversationThread = threads_now
        .iter()
        .find(|t: &&AgentConversationThread| t.get_id().as_str() == grandchild_id.as_str())
        .unwrap();
    assert_eq!(
        gc_ref.try_get_parent_thread_id().as_deref(),
        Some(child_id.as_str())
    );
    state.toggle_thread_subtree_expanded(&root_id);
    assert!(
        !state
            .get_expanded_thread_subtrees()
            .get_untracked()
            .contains(&root_id)
    );
    state.toggle_thread_subtree_expanded(&root_id);
    assert!(
        state
            .get_expanded_thread_subtrees()
            .get_untracked()
            .contains(&root_id)
    );
    state.persist_threads_store();
    ReactiveRuntime::reset();
    let (_app2, state2): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let reloaded: Vec<AgentConversationThread> = state2.get_threads().get_untracked();
    assert!(
        reloaded
            .iter()
            .any(|t: &AgentConversationThread| t.get_id() == &grandchild_id
                && t.try_get_parent_thread_id().as_deref() == Some(child_id.as_str()))
    );
    let other_root: String = state2.create_new_thread();
    assert_ne!(other_root, root_id);
    let removed: usize = state2.delete_threads_batch(slice::from_ref(&root_id));
    assert_eq!(removed, 4);
    let remaining: Vec<AgentConversationThread> = state2.get_threads().get_untracked();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].get_id().as_str(), other_root.as_str());
    assert!(
        !remaining
            .iter()
            .any(|t: &AgentConversationThread| t.get_id() == &helper_id)
    );
    let mut cyclic: Vec<AgentConversationThread> = state2.get_threads().get_untracked();
    let mut cyc_a: AgentConversationThread = AgentConversationThread::new(
        "cyc-a".to_string(),
        "Cycle A".to_string(),
        String::new(),
        Vec::new(),
        Vec::new(),
    );
    let _: &mut AgentConversationThread = cyc_a.set_parent_thread_id(Some("cyc-b".to_string()));
    let mut cyc_b: AgentConversationThread = AgentConversationThread::new(
        "cyc-b".to_string(),
        "Cycle B".to_string(),
        String::new(),
        Vec::new(),
        Vec::new(),
    );
    let _: &mut AgentConversationThread = cyc_b.set_parent_thread_id(Some("cyc-a".to_string()));
    cyclic.push(cyc_a);
    cyclic.push(cyc_b);
    let _: bool = state2.get_threads().set(cyclic);
    assert_eq!(state2.delete_threads_batch(&["cyc-a".to_string()]), 2);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn subagent_completion_preserves_parent_focus_with_zero_fake_user_or_cancelled_badge() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("v070-swarm-e2e-home");
    let ws: PathBuf = make_app_temp_dir("v070-swarm-e2e-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::Yolo,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let root_id: String = state.get_active_thread_id().get_untracked();
    let child_id: String = state.create_child_subagent_thread(
        &root_id,
        "auditor",
        "Auditor",
        "sub-task-1",
        "Inspect workspace",
    );
    let profile: SubAgentProfile = SubAgentProfile::new(
        "auditor".to_string(),
        "auditor".to_string(),
        "Auditor".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
    );
    let mut req: SubAgentDispatchRequest = SubAgentDispatchRequest::from_profile(
        &profile,
        "Inspect workspace".to_string(),
        "coordinator".to_string(),
    );
    let _: &mut SubAgentDispatchRequest = req
        .set_thread_id(root_id.clone())
        .set_parent_thread_id(Some(root_id.clone()))
        .set_child_thread_id(Some(child_id.clone()));
    let task_rec: AsyncSubAgentTaskRecord = state.subagent_scheduler().spawn_async(
        req,
        |_dispatch: SubAgentDispatchRequest, _cancel: Arc<AtomicBool>| -> Result<String, String> {
            Ok("Audit passed with zero findings.".to_string())
        },
    );
    let mut delivered: bool = false;
    let start: Instant = Instant::now();
    while start.elapsed() < Duration::from_secs(3) {
        if state.poll_async_subagents() {
            delivered = true;
            break;
        }
        sleep(Duration::from_millis(15));
    }
    assert!(delivered);
    assert_eq!(state.get_active_thread_id().get_untracked(), root_id);
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_CHAT
    );
    let threads_after: Vec<AgentConversationThread> = state.get_threads().get_untracked();
    let child_after: &AgentConversationThread = threads_after
        .iter()
        .find(|t: &&AgentConversationThread| t.get_id().as_str() == child_id.as_str())
        .unwrap();
    assert_eq!(
        child_after.get_last_run_status(),
        ThreadRunStatus::Completed
    );
    assert!(
        child_after
            .get_messages()
            .iter()
            .any(|m: &ChatMessageData| m.get_role() == ChatRole::Assistant
                && m.get_content().contains("Audit passed with zero findings."))
    );
    assert!(
        child_after
            .get_messages()
            .first()
            .is_some_and(|m: &ChatMessageData| m.get_role() == ChatRole::User
                && m.get_author() == CHAT_AUTHOR_USER
                && m.get_content() == "Inspect workspace")
    );
    assert_ne!(task_rec.get_task_id(), "");
    let _: SwarmBoardSnapshot = state
        .swarm_board_engine()
        .start_swarm("Audit Swarm", "Verify workspace");
    let _: u64 = state
        .swarm_board_engine()
        .add_worker("auditor", "Auditor", "Inspect workspace");
    let _: bool = state
        .get_chat_execution_mode()
        .set(ChatExecutionMode::Swarm {
            title: "Audit Swarm".to_string(),
            board_open: false,
        });
    let _: bool = state
        .swarm_board_engine()
        .mark_worker_state("auditor", SwarmWorkerState::Done);
    let snap_done: SwarmBoardSnapshot = state.swarm_board_engine().snapshot();
    assert!(
        snap_done
            .get_messages()
            .iter()
            .all(|m: &SwarmBoardPost| !m.get_text().contains("stopped by user"))
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn plugin_sidebar_pin_persistence_defaults_empty_and_filters_disabled_plugins() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("v070-plugin-pin-home");
    let ws: PathBuf = make_app_temp_dir("v070-plugin-pin-ws");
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
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec.clone(), Some(home.clone()))
            .unwrap();
    assert!(state.pinned_sidebar_plugin_views().is_empty());
    assert!(!state.is_plugin_pinned_in_sidebar(VIEW_ID_MEMORY));
    let _: Result<(), PluginActionError> = state.toggle_plugin(PLUGIN_ID_BUILTIN_MEMORY, true);
    state.set_plugin_pinned_in_sidebar(VIEW_ID_MEMORY, true);
    assert!(state.is_plugin_pinned_in_sidebar(VIEW_ID_MEMORY));
    assert!(
        state
            .pinned_sidebar_plugin_views()
            .iter()
            .any(|v: &PluginViewSpec| v.get_id().as_str() == VIEW_ID_MEMORY)
    );
    let _: Result<(), PluginActionError> = state.toggle_plugin(PLUGIN_ID_BUILTIN_MEMORY, false);
    assert!(state.pinned_sidebar_plugin_views().is_empty());
    let _: Result<(), PluginActionError> = state.toggle_plugin(PLUGIN_ID_BUILTIN_MEMORY, true);
    assert_eq!(state.pinned_sidebar_plugin_views().len(), 1);
    ReactiveRuntime::reset();
    let (_app2, state2): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    assert!(state2.is_plugin_pinned_in_sidebar(VIEW_ID_MEMORY));
    state2.set_plugin_pinned_in_sidebar(VIEW_ID_MEMORY, false);
    assert!(!state2.is_plugin_pinned_in_sidebar(VIEW_ID_MEMORY));
    assert!(state2.pinned_sidebar_plugin_views().is_empty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn zero_false_positive_prompt_refresh_and_lazy_explorer_diff_on_file_click() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("v070-prompt-diff-home");
    let ws: PathBuf = make_app_temp_dir("v070-prompt-diff-ws");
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
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let tid: String = state.get_active_thread_id().get_untracked();
    let _: u64 = state.flush_active_thread_prompt_epoch("test-auto-safe");
    if let Some(mut snap_auto) = state.thread_prompt_snapshot(&tid) {
        let _: &mut FrozenPromptSnapshot = snap_auto.set_is_pending_freeze(false);
        state.commit_thread_prompt_snapshot(&tid, Some(snap_auto), true);
    }
    state.recompute_pending_prompt_refresh_for_all_threads();
    assert!(
        !state
            .get_active_pending_prompt_refresh()
            .get_untracked()
            .any()
    );
    state.set_permission_mode(PermissionMode::Yolo);
    let _: u64 = state.flush_active_thread_prompt_epoch("test-yolo");
    if let Some(mut snap_yolo) = state.thread_prompt_snapshot(&tid) {
        let _: &mut FrozenPromptSnapshot = snap_yolo.set_is_pending_freeze(false);
        state.commit_thread_prompt_snapshot(&tid, Some(snap_yolo), true);
    }
    state.recompute_pending_prompt_refresh_for_all_threads();
    assert!(
        !state
            .get_active_pending_prompt_refresh()
            .get_untracked()
            .any()
    );
    state.open_file_preview("src/lib.rs");
    assert!(state.get_file_preview().get_untracked().is_some());
    assert!(state.get_latest_diff().get_untracked().is_none());
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn full_app_hot_swap_state_envelope_roundtrip_and_stream_handle_preservation() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("v070-hotswap-home");
    let ws: PathBuf = make_app_temp_dir("v070-hotswap-ws");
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
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    assert!(!state.effective_app_version().is_empty());
    assert!(!state.is_guest_hot_swap_active());
    assert!(!state.can_rollback_app_wasm());
    assert!(!state.restore_persisted_app_wasm());
    let thread_b: String = state.create_new_thread();
    state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    state.select_plugin_view(VIEW_ID_MEMORY);
    let _: bool = state
        .get_composer_draft()
        .set("draft surviving full-app swap".to_string());
    let _: bool = state
        .get_active_thread_model_profile_id()
        .set("prof-hotswap".to_string());
    state.set_ui_locale(AppLocale::Ja);
    let _: bool = state.get_theme().get_scheme().set(DesignScheme::Linear);
    state.set_theme_mode_preference(ThemeModePreference::Dark, true);
    let _: bool = state.get_active_llm_stream_handle().set(42_001);
    let _: bool = state.get_active_voice_call_stream_handle().set(88_002);
    let captured: AgentHotSwapStateV1 = state.capture_hot_swap_state();
    assert_eq!(captured.get_active_thread_id().as_str(), thread_b.as_str());
    assert_eq!(captured.get_active_route().as_str(), VIEW_ID_MEMORY);
    assert_eq!(captured.get_route_stack().len(), 2);
    assert_eq!(
        captured.get_composer_draft().as_str(),
        "draft surviving full-app swap"
    );
    assert_eq!(captured.get_active_llm_stream_id(), 42_001);
    assert_eq!(captured.get_active_voice_call_stream_id(), 88_002);
    assert!(captured.has_live_streams());
    let envelope: GuestSwapEnvelope = state.snapshot_hot_swap_envelope();
    let _: bool = state.get_composer_draft().set("overwritten".to_string());
    let _: bool = state.get_active_llm_stream_handle().set(0);
    let _: bool = state.get_active_voice_call_stream_handle().set(0);
    state.set_ui_locale(AppLocale::En);
    state.select_plugin_view(VIEW_ID_CORE_CHAT);
    state.restore_hot_swap_envelope(&envelope).unwrap();
    assert_eq!(state.get_active_thread_id().get_untracked(), thread_b);
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_MEMORY
    );
    assert_eq!(state.get_route_stack().get_untracked().len(), 2);
    assert_eq!(
        state.get_composer_draft().get_untracked(),
        "draft surviving full-app swap"
    );
    assert_eq!(state.active_locale_untracked(), AppLocale::Ja);
    assert_eq!(
        state.get_theme().get_scheme().get_untracked(),
        DesignScheme::Linear
    );
    assert_eq!(
        state.get_theme().get_mode_preference().get_untracked(),
        ThemeModePreference::Dark
    );
    assert_eq!(state.get_active_llm_stream_handle().get_untracked(), 42_001);
    assert_eq!(
        state.get_active_voice_call_stream_handle().get_untracked(),
        88_002
    );
    let bad_env: GuestSwapEnvelope =
        GuestSwapEnvelope::new(1, "0.7.0".to_string(), vec![0, 1, 2], Vec::new());
    assert!(state.restore_hot_swap_envelope(&bad_env).is_err());
    state.rollback_release_app_wasm();
    assert!(!state.is_guest_hot_swap_active());
    state.restore_release_app_wasm();
    assert!(!state.is_guest_hot_swap_active());
    assert!(!state.can_rollback_app_wasm());
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn guest_hot_swap_disables_auto_rollback_and_relocate_same_dir_skips_double_restore() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("fix4-hotswap-home");
    let ws: PathBuf = make_app_temp_dir("fix4-hotswap-ws");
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
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    assert!(
        state
            .get_guest_hot_swap()
            .borrow()
            .get_config()
            .get_auto_rollback(),
        "GuestRuntimeConfig must enable auto_rollback = true to prevent crash loops"
    );
    let active_json_path: PathBuf = home
        .join(AGENT_CONFIG_DIR_NAME)
        .join("updates")
        .join("hot_app")
        .join("active-app.json");
    fs::create_dir_all(active_json_path.parent().unwrap()).unwrap();
    let initial_meta: &str = r#"{"active_version":"0.10.9","active_sha256":"deadbeef","pending_boot_count":1,"health_confirmed":false}"#;
    fs::write(&active_json_path, initial_meta).unwrap();
    let _: String = state.relocate_persistent_home(&home).unwrap();
    let meta_after_same_home: String = fs::read_to_string(&active_json_path).unwrap();
    assert_eq!(
        meta_after_same_home, initial_meta,
        "relocate_persistent_home to the same data dir must not re-run restore_persisted_app_wasm"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn full_app_hot_swap_i18n_keys_present_across_all_eleven_locales() {
    let locales: &[AppLocale] = AppLocale::all_concrete();
    assert_eq!(locales.len(), 11);
    for loc in locales {
        for key in [
            I18N_KEY_SETTINGS_UPDATE_EFFECTIVE_VERSION,
            I18N_KEY_SETTINGS_UPDATE_ROLLBACK_WASM,
            I18N_KEY_SETTINGS_UPDATE_RESTORE_BUILTIN,
        ] {
            let val: &str = t(*loc, key);
            assert!(!val.trim().is_empty());
            assert_ne!(val, key);
        }
    }
}

#[test]
fn system_back_covers_all_overlay_popovers_and_active_thread_deletion_fallbacks() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("v070-back-del-home");
    let ws: PathBuf = make_app_temp_dir("v070-back-del-ws");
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
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let _: bool = state.get_composer_model_picker_open().set(true);
    assert!(state.handle_system_back_step());
    assert!(!state.get_composer_model_picker_open().get_untracked());
    let _: bool = state.get_composer_plus_menu_open().set(true);
    assert!(state.handle_system_back_step());
    assert!(!state.get_composer_plus_menu_open().get_untracked());
    let _: bool = state
        .get_sandbox_pending_confirm()
        .set(Some("confirm-cmd".to_string()));
    assert!(state.handle_system_back_step());
    assert!(
        state
            .get_sandbox_pending_confirm()
            .get_untracked()
            .is_none()
    );
    let _: bool = state
        .get_skill_conflict_dialog()
        .set(Some("skill-a".to_string()));
    assert!(state.handle_system_back_step());
    assert!(state.get_skill_conflict_dialog().get_untracked().is_none());
    let _: bool = state.get_dynamic_webview_open().set(true);
    assert!(state.handle_system_back_step());
    assert!(!state.get_dynamic_webview_open().get_untracked());
    let _: bool = state.get_schedule_creator_open().set(true);
    assert!(state.handle_system_back_step());
    assert!(!state.get_schedule_creator_open().get_untracked());
    let _: bool = state.get_plugin_voice_cfg_open().set(true);
    assert!(state.handle_system_back_step());
    assert!(!state.get_plugin_voice_cfg_open().get_untracked());
    let _: bool = state.get_plugin_record_open().set(true);
    assert!(state.handle_system_back_step());
    assert!(!state.get_plugin_record_open().get_untracked());
    let _: bool = state.get_dynamic_modal_open().set(true);
    assert!(state.handle_system_back_step());
    assert!(!state.get_dynamic_modal_open().get_untracked());
    let root_id: String = state.get_active_thread_id().get_untracked();
    state.enter_history_multi_select(&root_id);
    assert!(state.handle_system_back_step());
    assert!(!state.get_history_multi_select().get_untracked());
    let child_id: String =
        state.create_child_subagent_thread(&root_id, "sub-a", "Coder", "task-a", "Run task");
    state.select_thread(&child_id);
    assert_eq!(state.get_active_thread_id().get_untracked(), child_id);
    assert_eq!(state.delete_threads_batch(slice::from_ref(&child_id)), 1);
    assert_eq!(state.get_active_thread_id().get_untracked(), root_id);
    let root_b: String = state.create_new_thread();
    assert_eq!(state.get_active_thread_id().get_untracked(), root_b);
    assert_eq!(state.delete_threads_batch(slice::from_ref(&root_b)), 1);
    assert_eq!(state.get_active_thread_id().get_untracked(), root_id);
    let all_ids: Vec<String> = state
        .get_threads()
        .get_untracked()
        .into_iter()
        .map(|t: AgentConversationThread| t.get_id().clone())
        .collect();
    assert!(state.delete_threads_batch(&all_ids) >= 1);
    assert!(!state.get_threads().get_untracked().is_empty());
    state.refresh_replay_plugin_view();
    let _: bool = state.poll_plugin_background_ticks();
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn swarm_turn_completion_cancellation_and_client_control_takeover_branches() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("v070-swarm-cc-home");
    let ws: PathBuf = make_app_temp_dir("v070-swarm-cc-ws");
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
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let root_id: String = state.get_active_thread_id().get_untracked();
    let _: SwarmBoardSnapshot = state
        .swarm_board_engine()
        .start_swarm("Audit Swarm", "Verify completion");
    let _: u64 = state
        .swarm_board_engine()
        .add_worker("worker-a", "Reviewer", "Audit state");
    let _: u64 = state
        .swarm_board_engine()
        .add_worker("worker-b", "Helper", "Stopped helper");
    let _: bool = state
        .swarm_board_engine()
        .mark_worker_state("worker-a", SwarmWorkerState::Waiting);
    let _: bool = state
        .swarm_board_engine()
        .mark_worker_state("worker-b", SwarmWorkerState::Killed);
    state.set_chat_mode_for_thread(
        &root_id,
        ChatExecutionMode::Swarm {
            title: "Audit Swarm".to_string(),
            board_open: true,
        },
    );
    state.advance_chat_mode_after_turn(&root_id, SWARM_COMPLETE_MARKER);
    assert_eq!(
        state.effective_chat_mode_for_thread(&root_id),
        ChatExecutionMode::Standard
    );
    let _: SwarmBoardSnapshot = state
        .swarm_board_engine()
        .start_swarm("Cancel Swarm", "Verify cancel");
    state.set_chat_mode_for_thread(
        &root_id,
        ChatExecutionMode::Swarm {
            title: "Cancel Swarm".to_string(),
            board_open: false,
        },
    );
    state.advance_chat_mode_after_turn(&root_id, SWARM_CANCELLED_MARKER);
    assert_eq!(
        state.effective_chat_mode_for_thread(&root_id),
        ChatExecutionMode::Standard
    );
    assert!(
        state
            .execute_client_control_action_for_thread(
                &root_id,
                ClientControlAction::TakeoverThread {
                    thread_id: "nonexistent-thread-id".to_string(),
                    handoff_message: None,
                    switch_view: true,
                },
            )
            .is_err()
    );
    let target_id: String = state.create_new_thread();
    state.select_thread(&root_id);
    let fg_takeover: Value = state
        .execute_client_control_action_for_thread(
            &root_id,
            ClientControlAction::TakeoverThread {
                thread_id: target_id.clone(),
                handoff_message: Some("Foreground handoff".to_string()),
                switch_view: true,
            },
        )
        .unwrap();
    assert!(fg_takeover.is_object());
    let listed: Value = state
        .execute_client_control_action_for_thread(&target_id, ClientControlAction::ListThreads)
        .unwrap();
    assert!(listed.is_object());
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn hot_swap_edge_branches_and_mobile_host_audio_route_hooks() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("v070-hotswap-edge-home");
    let ws: PathBuf = make_app_temp_dir("v070-hotswap-edge-ws");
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
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let mut empty_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = empty_snap
        .set_current_version(String::new())
        .set_latest_version(String::new())
        .set_full_app_wasm_active(true);
    let _: bool = state.get_release_update_snapshot().set(empty_snap);
    assert!(!state.effective_app_version().is_empty());
    assert!(state.is_guest_hot_swap_active());
    assert!(!state.can_rollback_app_wasm());
    let env_fallback: GuestSwapEnvelope = state.snapshot_hot_swap_envelope();
    assert!(!env_fallback.get_app_version().is_empty());
    let mut synthetic: AgentHotSwapStateV1 = AgentHotSwapStateV1::default();
    let _: &mut AgentHotSwapStateV1 = synthetic
        .set_active_thread_id("detached-thread-id".to_string())
        .set_active_route(VIEW_ID_CORE_PLUGINS.to_string())
        .set_active_model_profile_id("unregistered-prof".to_string())
        .set_composer_draft("edge draft".to_string());
    state.apply_hot_swap_state(&synthetic);
    assert_eq!(
        state.get_active_thread_id().get_untracked(),
        "detached-thread-id"
    );
    assert_eq!(
        state.get_active_thread_model_profile_id().get_untracked(),
        "unregistered-prof"
    );
    state.restore_release_wasm();
    assert!(!state.is_guest_hot_swap_active());
    ReactiveRuntime::reset();
    let (_mob_app, _mob_state): (App, AgentClientState) =
        AgentClientState::create_app_for_mobile_host(PlatformKind::Ios, RenderMode::Software)
            .unwrap();
    let _: AudioOutputRoute = VoiceEngineHandle::set_audio_output_route(AudioOutputRoute::Speaker);
    VoiceEngineHandle::register_platform_audio_output_route_hooks(None, None);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn unified_v0741_platform_audio_bridge_monotonic_clock_and_platform_kind_parity() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("v071-unified-home");
    let ws: PathBuf = make_app_temp_dir("v071-unified-ws");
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
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let host_kind: PlatformKind = PlatformKind::current();
    assert!(host_kind.is_desktop() || host_kind.is_mobile() || host_kind.is_web());
    assert_eq!(
        AgentClientState::audio_route_kind_to_voice_route(AudioRouteKind::SystemDefault),
        AudioOutputRoute::Speaker
    );
    assert_eq!(
        AgentClientState::audio_route_kind_to_voice_route(AudioRouteKind::BuiltInSpeaker),
        AudioOutputRoute::Speaker
    );
    assert_eq!(
        AgentClientState::audio_route_kind_to_voice_route(AudioRouteKind::Earpiece),
        AudioOutputRoute::Earpiece
    );
    assert_eq!(
        AgentClientState::audio_route_kind_to_voice_route(AudioRouteKind::Bluetooth),
        AudioOutputRoute::Bluetooth
    );
    assert_eq!(
        AgentClientState::audio_route_kind_to_voice_route(AudioRouteKind::WiredHeadset),
        AudioOutputRoute::Headphones
    );
    assert_eq!(
        AgentClientState::audio_route_kind_to_voice_route(AudioRouteKind::UsbAudio),
        AudioOutputRoute::Headphones
    );
    assert_eq!(
        AgentClientState::voice_route_to_audio_route_kind(AudioOutputRoute::Speaker),
        AudioRouteKind::BuiltInSpeaker
    );
    assert_eq!(
        AgentClientState::voice_route_to_audio_route_kind(AudioOutputRoute::Earpiece),
        AudioRouteKind::Earpiece
    );
    assert_eq!(
        AgentClientState::voice_route_to_audio_route_kind(AudioOutputRoute::Bluetooth),
        AudioRouteKind::Bluetooth
    );
    assert_eq!(
        AgentClientState::voice_route_to_audio_route_kind(AudioOutputRoute::Headphones),
        AudioRouteKind::WiredHeadset
    );
    PlatformAudioBridge::clear_hooks();
    AgentClientState::wire_platform_audio_bridge();
    assert_eq!(
        PlatformAudioBridge::audio_route_set_force(AudioRouteKind::Bluetooth),
        AudioRouteKind::Bluetooth
    );
    assert_eq!(
        VoiceEngineHandle::detect_active_audio_output_route(),
        AudioOutputRoute::Bluetooth
    );
    assert_eq!(
        state.sync_platform_audio_route_from_bridge(),
        AudioOutputRoute::Bluetooth
    );
    assert!(!state.get_voice_call_speaker_enabled().get_untracked());
    assert_eq!(
        VoiceEngineHandle::set_audio_output_route(AudioOutputRoute::Speaker),
        AudioOutputRoute::Bluetooth
    );
    assert_eq!(
        PlatformAudioBridge::audio_route_set_force(AudioRouteKind::BuiltInSpeaker),
        AudioRouteKind::BuiltInSpeaker
    );
    assert_eq!(
        state.sync_platform_audio_route_from_bridge(),
        AudioOutputRoute::Speaker
    );
    assert!(state.get_voice_call_speaker_enabled().get_untracked());
    let mic_cfg: AudioInputConfig = AudioInputConfig::default();
    PlatformAudioBridge::register_capture_hooks(
        Some(Arc::new(|_: &AudioInputConfig| false)),
        None,
        None,
    );
    assert_eq!(
        AgentClientState::read_platform_mic_pcm_frame(mic_cfg, 160),
        Err(AudioCaptureError::NotStarted)
    );
    PlatformAudioBridge::clear_hooks();
    assert_eq!(
        AgentClientState::read_platform_mic_pcm_frame(mic_cfg, 160),
        Err(AudioCaptureError::NotStarted)
    );
    PlatformAudioBridge::audio_capture_enable_fallback_loopback(true);
    assert_eq!(
        AgentClientState::read_platform_mic_pcm_frame(mic_cfg, 160),
        Ok(None)
    );
    PlatformAudioBridge::audio_capture_push_fallback_frame(AudioCaptureFrame::new(
        16_000,
        1,
        vec![42i16; 320],
        7,
    ));
    let captured: AudioCaptureFrame = AgentClientState::read_platform_mic_pcm_frame(mic_cfg, 128)
        .expect("captured pcm result")
        .expect("captured pcm frame");
    assert_eq!(captured.get_samples_i16().len(), 128);
    PlatformAudioBridge::audio_capture_report_error(AudioCaptureError::Disconnected);
    assert_eq!(
        AgentClientState::read_platform_mic_pcm_frame(mic_cfg, 128),
        Err(AudioCaptureError::Disconnected)
    );
    PlatformAudioBridge::audio_capture_stop();
    PlatformAudioBridge::audio_capture_enable_fallback_loopback(false);
    PlatformAudioBridge::clear_hooks();
    VoiceEngineHandle::register_platform_audio_output_route_hooks(None, None);
    let _: AudioOutputRoute = VoiceEngineHandle::set_audio_output_route(AudioOutputRoute::Speaker);
    assert!(!state.is_download_frame_pump_due());
    let _: bool = state
        .get_voice_downloading_model_id()
        .set(Some("sensevoice".to_string()));
    assert!(state.is_download_frame_pump_due());
    assert!(!state.is_download_frame_pump_due());
    let _: bool = state.get_voice_downloading_model_id().set(None);
    assert!(!state.is_download_frame_pump_due());
    state.schedule_persist_threads_store();
    state.flush_debounced_threads_store();
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn headless_e2e_v080_full_agent_state_flows_and_real_guest_app_handoff() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("v080-e2e-state-home");
    let ws: PathBuf = make_app_temp_dir("v080-e2e-state-ws");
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
        AgentClientState::create_app_for_platform_with_home(spec.clone(), Some(home.clone()))
            .expect("v080 native app");
    assert_eq!(app.present_mode(), PresentMode::VSync);

    let mut prof_a: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = prof_a
        .set_id("e2e-prof-a".to_string())
        .set_name("Provider A".to_string())
        .set_base_url("https://api.example.com/v1".to_string())
        .set_api_key("sk-e2e-a".to_string())
        .set_model_id("model-a".to_string());
    let mut prof_b: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = prof_b
        .set_id("e2e-prof-b".to_string())
        .set_name("Provider B".to_string())
        .set_base_url("https://api.example.com/v1".to_string())
        .set_api_key("sk-e2e-b".to_string())
        .set_model_id("model-b".to_string());
    let mut model_store: ModelConfigStore = ModelConfigStore::default();
    model_store.upsert_profile(prof_a, true).unwrap();
    model_store.upsert_profile(prof_b, false).unwrap();
    let _: bool = state.get_model_store().set(model_store);
    assert!(state.select_model_profile("e2e-prof-a"));
    let root_thread: String = state.get_active_thread_id().get_untracked();
    let second_thread: String = state.create_new_thread();
    assert!(state.select_thread_model_profile("e2e-prof-b"));
    state.select_thread(&root_thread);
    assert_eq!(
        state.get_active_thread_model_profile_id().get_untracked(),
        "e2e-prof-a"
    );
    state.select_thread(&second_thread);
    assert_eq!(
        state.get_active_thread_model_profile_id().get_untracked(),
        "e2e-prof-b"
    );

    state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    state.select_plugin_view(VIEW_ID_MEMORY);
    state.select_plugin_view(VIEW_ID_BUILTIN_SCHEDULES);
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: bool = state.get_model_form_open().set(true);
    let _: bool = state.get_header_overflow_menu_open().set(true);
    let _: bool = state
        .get_history_context_menu()
        .set(Some((root_thread.clone(), Point::new(16.0, 24.0))));
    let _: bool = state
        .get_chat_inspector_tab()
        .set(Some(ChatInspectorTab::Charter));
    assert!(state.handle_system_back_step());
    assert!(state.get_history_context_menu().get_untracked().is_none());
    assert!(state.handle_system_back_step());
    assert!(!state.get_header_overflow_menu_open().get_untracked());
    assert!(state.handle_system_back_step());
    assert!(!state.get_model_form_open().get_untracked());
    assert!(state.handle_system_back_step());
    assert!(!state.get_settings_modal_open().get_untracked());
    assert!(state.handle_system_back_step());
    assert!(state.get_chat_inspector_tab().get_untracked().is_none());
    assert!(state.handle_system_back_step());
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_MEMORY
    );
    assert!(state.handle_system_back_step());
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_PLUGINS
    );
    assert!(state.handle_system_back_step());
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_CHAT
    );

    state.select_thread(&root_thread);
    let lvl1: String = state.create_child_subagent_thread(
        &root_thread,
        "planner",
        "Planner",
        "t-l1",
        "Plan architecture",
    );
    let lvl2: String =
        state.create_child_subagent_thread(&lvl1, "coder", "Coder", "t-l2", "Implement module");
    let lvl3: String = state.create_child_subagent_thread(
        &lvl2,
        "verifier",
        "Verifier",
        "t-l3",
        "Verify invariants",
    );
    assert_eq!(state.get_active_thread_id().get_untracked(), root_thread);
    assert_eq!(
        state.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_CHAT
    );
    let all_threads: Vec<AgentConversationThread> = state.get_threads().get_untracked();
    assert!(all_threads.iter().any(|t: &AgentConversationThread| {
        t.get_id().as_str() == lvl3.as_str()
            && t.try_get_parent_thread_id().as_deref() == Some(lvl2.as_str())
    }));

    let _: SwarmBoardSnapshot = state
        .swarm_board_engine()
        .start_swarm("Release E2E Swarm", "Validate full stack");
    state.set_chat_mode_for_thread(
        &root_thread,
        ChatExecutionMode::Swarm {
            title: "Release E2E Swarm".to_string(),
            board_open: true,
        },
    );
    state.advance_chat_mode_after_turn(&root_thread, SWARM_COMPLETE_MARKER);
    assert_eq!(
        state.effective_chat_mode_for_thread(&root_thread),
        ChatExecutionMode::Standard
    );

    state.set_permission_mode(PermissionMode::Yolo);
    let _: u64 = state.flush_active_thread_prompt_epoch("e2e-yolo");
    if let Some(mut snap) = state.thread_prompt_snapshot(&root_thread) {
        let _: &mut FrozenPromptSnapshot = snap.set_is_pending_freeze(false);
        state.commit_thread_prompt_snapshot(&root_thread, Some(snap), true);
    }
    state.recompute_pending_prompt_refresh_for_all_threads();
    assert!(
        !state
            .get_active_pending_prompt_refresh()
            .get_untracked()
            .any()
    );

    PlatformAudioBridge::clear_hooks();
    AgentClientState::wire_platform_audio_bridge();
    assert_eq!(
        PlatformAudioBridge::audio_route_set_force(AudioRouteKind::Bluetooth),
        AudioRouteKind::Bluetooth
    );
    assert_eq!(
        state.sync_platform_audio_route_from_bridge(),
        AudioOutputRoute::Bluetooth
    );
    assert!(!state.get_voice_call_speaker_enabled().get_untracked());
    let vc_ctrl: VoiceCallController = VoiceCallController::new(state.voice_engine());
    let started_snap: VoiceCallSnapshot = vc_ctrl.start_call();
    assert_eq!(started_snap.get_state(), VoiceCallState::Listening);
    vc_ctrl.set_interim_transcript("");
    assert_eq!(vc_ctrl.snapshot().get_state(), VoiceCallState::Listening);
    let _: VoiceCallSnapshot = vc_ctrl.end_call();
    PlatformAudioBridge::clear_hooks();
    VoiceEngineHandle::register_platform_audio_output_route_hooks(None, None);
    let _: AudioOutputRoute = VoiceEngineHandle::set_audio_output_route(AudioOutputRoute::Speaker);

    state.persist_unified_client_config();
    state.persist_threads_store();

    let mut guest_init_v1: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = guest_init_v1
        .set_platform_name("macos".to_string())
        .set_viewport_width(1280.0)
        .set_viewport_height(800.0)
        .set_scale_factor(2.0)
        .set_dark_mode(true)
        .set_app_version("0.8.0".to_string());
    ReactiveRuntime::reset();
    let (mut guest_app_1, guest_state_1): (App, AgentClientState) =
        create_agent_guest_app(&guest_init_v1).expect("guest app v0.8.0");
    assert_eq!(guest_app_1.present_mode(), PresentMode::VSync);
    assert_eq!(guest_state_1.effective_app_version(), "0.8.0");
    let dl_1: &DisplayList = guest_app_1.render_guest_display_list(Size::new(1280.0, 800.0), 2.0);
    assert!(!dl_1.get_commands().is_empty());

    guest_state_1.select_plugin_view(VIEW_ID_CORE_PLUGINS);
    let _: bool = guest_state_1
        .get_composer_draft()
        .set("survives full real-app guest swap".to_string());
    guest_state_1.set_ui_locale(AppLocale::ZhCn);
    guest_state_1.set_theme_mode_preference(ThemeModePreference::Dark, true);
    let _: bool = guest_state_1.get_active_llm_stream_handle().set(55_100);
    let theme_ev: GuestHostEvent =
        GuestHostEvent::System(SystemEvent::ThemeChanged(ThemeMode::Dark));
    let _: bool = guest_app_1.dispatch_guest_host_event(&theme_ev);
    let swap_env: GuestSwapEnvelope = guest_state_1.snapshot_hot_swap_envelope();

    let mut guest_init_v2: GuestHostInit = guest_init_v1;
    let _: &mut GuestHostInit = guest_init_v2.set_app_version("0.8.1".to_string());
    ReactiveRuntime::reset();
    let (mut guest_app_2, guest_state_2): (App, AgentClientState) =
        create_agent_guest_app(&guest_init_v2).expect("guest app v0.8.1");
    guest_state_2
        .restore_hot_swap_envelope(&swap_env)
        .expect("restore v0.8.1 envelope");
    assert_eq!(guest_state_2.effective_app_version(), "0.8.1");
    assert_eq!(
        guest_state_2.get_active_plugin_view_id().get_untracked(),
        VIEW_ID_CORE_PLUGINS
    );
    assert_eq!(
        guest_state_2.get_composer_draft().get_untracked(),
        "survives full real-app guest swap"
    );
    assert_eq!(
        guest_state_2.get_active_llm_stream_handle().get_untracked(),
        55_100
    );
    let dl_2: &DisplayList = guest_app_2.render_guest_display_list(Size::new(390.0, 844.0), 3.0);
    assert!(!dl_2.get_commands().is_empty());
    PlatformKind::clear_guest_host_platform();

    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn unified_updates_dir_and_guest_host_platform_parity() {
    let _ui_guard: MutexGuard<'_, ()> = lock_ui_runtime();
    let fallback_root: PathBuf = make_app_temp_dir("agent_updates_dir_v081");
    let expected_fallback: PathBuf = fallback_root.join(UPDATER_DOWNLOAD_SUBDIR);
    let resolved_default: PathBuf = resolve_agent_updates_dir(&fallback_root);
    if env::var_os(ENV_VAR_EUV_UPDATES_DIR).is_none() {
        assert_eq!(resolved_default, expected_fallback);
    }

    let mut android_init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = android_init
        .set_platform_name("android".to_string())
        .set_viewport_width(360.0)
        .set_viewport_height(800.0)
        .set_scale_factor(3.0)
        .set_safe_area([36.0, 0.0, 24.0, 0.0])
        .set_app_version("0.8.1".to_string());
    ReactiveRuntime::reset();
    let (mut android_app, android_state): (App, AgentClientState) =
        create_agent_guest_app(&android_init).expect("android guest app");
    assert_eq!(PlatformKind::current(), PlatformKind::Android);
    assert!(PlatformKind::current().is_mobile());
    assert_eq!(android_state.effective_app_version(), "0.8.1");
    let android_dl: &DisplayList =
        android_app.render_guest_display_list(Size::new(360.0, 800.0), 3.0);
    assert!(!android_dl.get_commands().is_empty());

    let mut ios_init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = ios_init
        .set_platform_name("ios".to_string())
        .set_viewport_width(466.0)
        .set_viewport_height(678.0)
        .set_scale_factor(3.0)
        .set_safe_area([0.0, 84.0, 34.0, 0.0])
        .set_app_version("0.8.1".to_string());
    ReactiveRuntime::reset();
    let (mut ios_app, _ios_state): (App, AgentClientState) =
        create_agent_guest_app(&ios_init).expect("ios duo guest app");
    assert_eq!(PlatformKind::current(), PlatformKind::Ios);
    assert!(PlatformKind::current().is_mobile());
    let ios_dl: &DisplayList = ios_app.render_guest_display_list(Size::new(466.0, 678.0), 3.0);
    assert!(!ios_dl.get_commands().is_empty());

    PlatformKind::clear_guest_host_platform();
    let _: Result<(), io::Error> = fs::remove_dir_all(&fallback_root);
}

#[test]
fn top_right_overflow_and_top_inspector_collapse_animations_align_with_ui_standards() {
    let _ui_guard: MutexGuard<'static, ()> = lock_ui_runtime();
    assert!((MOTION_POPOVER_SECS - MOTION_STANDARD_SECS).abs() <= f32::EPSILON);
    assert!((MOTION_MODAL_EXIT_SECS - MOTION_STANDARD_SECS).abs() <= f32::EPSILON);
    assert!((MOTION_DRAWER_EXIT_SECS - MOTION_STANDARD_SECS).abs() <= f32::EPSILON);
    assert_eq!(MOTION_EASE_DEFAULT, MOTION_EASE_ENTER);
    const {
        assert!(MOTION_POPOVER_OFFSET_Y_PX < 0.0);
        assert!(MOTION_POPOVER_BOTTOM_OFFSET_Y_PX > 0.0);
    }

    fn find_node_by_a11y(app: &App, label: &str) -> Option<NodeId> {
        app.get_scene().with_read(
            |tree: &SceneTree| -> Option<NodeId> {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    if node
                        .a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_label() == label)
                    {
                        return Some(NodeId::new(idx as u32, node.get_generation()));
                    }
                }
                None
            },
            None,
        )
    }
    fn read_node_anim_state(
        app: &App,
        nid: NodeId,
    ) -> (Display, PointerEvents, f32, f32, f32, f32) {
        app.get_scene().with_read(
            |tree: &SceneTree| -> (Display, PointerEvents, f32, f32, f32, f32) {
                tree.get_node(nid)
                    .map(|n: &SceneNode| {
                        let st: &Style = n.style_ref();
                        let paint: PaintStyle = st.get_paint();
                        let tf: Transform2D = paint.get_transform();
                        (
                            st.get_layout().get_display(),
                            paint.get_pointer_events(),
                            paint.get_opacity(),
                            tf.get_translate_y(),
                            tf.get_scale_x(),
                            n.get_layout_box().get_bounds().get_height(),
                        )
                    })
                    .unwrap_or((Display::None, PointerEvents::None, 0.0, 0.0, 1.0, 0.0))
            },
            (Display::None, PointerEvents::None, 0.0, 0.0, 1.0, 0.0),
        )
    }

    for (label, platform, width, height) in [
        ("mobile", PlatformKind::Ios, 390u32, 844u32),
        ("desktop", PlatformKind::MacOs, 1280u32, 800u32),
    ] {
        ReactiveRuntime::reset();
        let ws: PathBuf = make_app_temp_dir(&format!("anim-align-{label}"));
        seed_sample_workspace(&ws);
        let spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            width,
            height,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform(spec).expect("create app");
        state.set_ui_locale(AppLocale::En);
        let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
        let _: &mut UserPreferences = prefs.set_reduced_motion(false);
        let _: bool = state.get_user_preferences().set(prefs);
        let _: FrameStats = settle_app_animations(&mut app);

        let overflow_card: NodeId =
            find_node_by_a11y(&app, SHELL_OVERFLOW_MENU_A11Y).expect("overflow menu card node");
        let overflow_backdrop: NodeId = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| tree.get_node(overflow_card).and_then(SceneNode::parent_id),
                None,
            )
            .expect("overflow menu backdrop node");

        let _: bool = state.get_header_overflow_menu_open().set(true);
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        assert!(
            app.has_active_animations(),
            "{label}: opening top-right overflow menu must animate smoothly"
        );
        for _ in 0..5 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let (ov_in_disp, ov_in_pe, ov_in_op, ov_in_ty, ov_in_sc, _): (
            Display,
            PointerEvents,
            f32,
            f32,
            f32,
            f32,
        ) = read_node_anim_state(&app, overflow_card);
        assert_eq!(ov_in_disp, Display::Flex);
        assert_eq!(ov_in_pe, PointerEvents::Auto);
        assert!(
            ov_in_op > 0.05 && ov_in_op < 0.995,
            "{label} open opacity={ov_in_op}"
        );
        assert!(ov_in_ty < 0.0 && ov_in_ty > MOTION_POPOVER_OFFSET_Y_PX);
        assert!(ov_in_sc > MOTION_POPOVER_FROM_SCALE && ov_in_sc < 1.0);
        let _: FrameStats = settle_app_animations(&mut app);
        let (_, _, ov_settled_op, ov_settled_ty, ov_settled_sc, ov_open_h): (
            Display,
            PointerEvents,
            f32,
            f32,
            f32,
            f32,
        ) = read_node_anim_state(&app, overflow_card);
        assert!((ov_settled_op - 1.0).abs() <= 0.01);
        assert!(ov_settled_ty.abs() <= 0.05);
        assert!((ov_settled_sc - 1.0).abs() <= 0.005);
        assert!(
            ov_open_h > 150.0,
            "{label}: settled overflow menu height must exceed 150px, got {ov_open_h}"
        );

        let _: bool = state.get_header_overflow_menu_open().set(false);
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        assert!(
            app.has_active_animations(),
            "{label}: collapsing top-right overflow menu must animate smoothly"
        );
        for _ in 0..5 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let (ov_out_disp, ov_out_pe, ov_out_op, ov_out_ty, ov_out_sc, ov_out_h): (
            Display,
            PointerEvents,
            f32,
            f32,
            f32,
            f32,
        ) = read_node_anim_state(&app, overflow_card);
        let (bd_out_disp, bd_out_pe, bd_out_op, _, _, _): (
            Display,
            PointerEvents,
            f32,
            f32,
            f32,
            f32,
        ) = read_node_anim_state(&app, overflow_backdrop);
        assert_eq!(ov_out_disp, Display::Flex);
        assert_eq!(ov_out_pe, PointerEvents::None);
        assert_eq!(bd_out_disp, Display::Flex);
        assert_eq!(bd_out_pe, PointerEvents::None);
        assert!(
            (bd_out_op - 1.0).abs() <= 0.01,
            "{label}: transparent overflow backdrop must stay opacity=1.0 to avoid double-fading card, got {bd_out_op}"
        );
        assert!(
            ov_out_h >= ov_open_h - 2.0,
            "{label}: overflow menu must retain full height during collapse instead of emptying to a sliver ({ov_out_h} vs {ov_open_h})"
        );
        assert!(
            ov_out_op > 0.02 && ov_out_op < 0.95,
            "{label}: mid-collapse overflow opacity must interpolate smoothly, got {ov_out_op}"
        );
        assert!(ov_out_ty < -0.2 && ov_out_ty > MOTION_POPOVER_OFFSET_Y_PX - 0.1);
        assert!(ov_out_sc > MOTION_POPOVER_FROM_SCALE - 0.002 && ov_out_sc < 0.999);
        let _: FrameStats = settle_app_animations(&mut app);
        let (ov_final_disp, _, _, _, _, _): (Display, PointerEvents, f32, f32, f32, f32) =
            read_node_anim_state(&app, overflow_card);
        let (bd_final_disp, _, _, _, _, _): (Display, PointerEvents, f32, f32, f32, f32) =
            read_node_anim_state(&app, overflow_backdrop);
        assert_eq!(ov_final_disp, Display::None);
        assert_eq!(bd_final_disp, Display::None);

        let inspector_pop: NodeId = find_node_by_a11y(&app, CHAT_DETACHED_POPOVER_A11Y)
            .expect("top detached inspector popover node");
        let inspector_host: NodeId = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| tree.get_node(inspector_pop).and_then(SceneNode::parent_id),
                None,
            )
            .expect("inspector host portal node");

        state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        assert!(
            app.has_active_animations(),
            "{label}: opening top inspector area must animate smoothly"
        );
        for _ in 0..5 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let (ih_in_disp, _, ih_in_op, ih_in_ty, _, _): (
            Display,
            PointerEvents,
            f32,
            f32,
            f32,
            f32,
        ) = read_node_anim_state(&app, inspector_host);
        let (ip_in_disp, ip_in_pe, ip_in_op, ip_in_ty, ip_in_sc, _): (
            Display,
            PointerEvents,
            f32,
            f32,
            f32,
            f32,
        ) = read_node_anim_state(&app, inspector_pop);
        assert_eq!(ih_in_disp, Display::Flex);
        assert!(
            (ih_in_op - 1.0).abs() <= 0.01 && ih_in_ty.abs() <= 0.05,
            "{label}: inspector_host must NOT double-fade or chrome-slide on open (op={ih_in_op}, ty={ih_in_ty})"
        );
        assert_eq!(ip_in_disp, Display::Flex);
        assert_eq!(ip_in_pe, PointerEvents::Auto);
        assert!(
            ip_in_op > 0.05 && ip_in_op < 0.995,
            "{label} inspector open op={ip_in_op}"
        );
        assert!(ip_in_ty < 0.0 && ip_in_ty > MOTION_POPOVER_OFFSET_Y_PX);
        assert!(ip_in_sc > MOTION_POPOVER_FROM_SCALE && ip_in_sc < 1.0);
        let _: FrameStats = settle_app_animations(&mut app);
        let (_, _, _, _, _, insp_open_h): (Display, PointerEvents, f32, f32, f32, f32) =
            read_node_anim_state(&app, inspector_pop);
        assert!(
            insp_open_h > 40.0,
            "{label}: settled top inspector popover height must exceed 40px, got {insp_open_h}"
        );

        state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        assert!(
            app.has_active_animations(),
            "{label}: collapsing top inspector area must animate smoothly"
        );
        for _ in 0..5 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let (ih_out_disp, ih_out_pe, ih_out_op, ih_out_ty, _, _): (
            Display,
            PointerEvents,
            f32,
            f32,
            f32,
            f32,
        ) = read_node_anim_state(&app, inspector_host);
        let (ip_out_disp, ip_out_pe, ip_out_op, ip_out_ty, ip_out_sc, ip_out_h): (
            Display,
            PointerEvents,
            f32,
            f32,
            f32,
            f32,
        ) = read_node_anim_state(&app, inspector_pop);
        assert_eq!(ih_out_disp, Display::Flex);
        assert_eq!(ih_out_pe, PointerEvents::None);
        assert!(
            (ih_out_op - 1.0).abs() <= 0.01 && ih_out_ty.abs() <= 0.05,
            "{label}: inspector_host must stay pinned without double-fade or upward chrome slide during collapse (op={ih_out_op}, ty={ih_out_ty})"
        );
        assert_eq!(ip_out_disp, Display::Flex);
        assert_eq!(ip_out_pe, PointerEvents::None);
        assert!(
            ip_out_h >= insp_open_h - 2.0,
            "{label}: top inspector popover must keep full height during collapse ({ip_out_h} vs {insp_open_h})"
        );
        assert!(
            ip_out_op > 0.02 && ip_out_op < 0.95,
            "{label}: mid-collapse top inspector opacity must interpolate smoothly, got {ip_out_op}"
        );
        assert!(ip_out_ty < -0.2 && ip_out_ty > MOTION_POPOVER_OFFSET_Y_PX - 0.1);
        assert!(ip_out_sc > MOTION_POPOVER_FROM_SCALE - 0.002 && ip_out_sc < 0.999);
        for _ in 0..8 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let (ih_late_disp, _, _, _, _, _): (Display, PointerEvents, f32, f32, f32, f32) =
            read_node_anim_state(&app, inspector_host);
        assert_eq!(
            ih_late_disp,
            Display::Flex,
            "{label}: inspector_host must NOT hide prematurely at 220ms before the 300ms popover exit finishes"
        );
        let _: FrameStats = settle_app_animations(&mut app);
        let (ih_final_disp, _, _, _, _, _): (Display, PointerEvents, f32, f32, f32, f32) =
            read_node_anim_state(&app, inspector_host);
        let (ip_final_disp, _, _, _, _, _): (Display, PointerEvents, f32, f32, f32, f32) =
            read_node_anim_state(&app, inspector_pop);
        assert_eq!(ih_final_disp, Display::None);
        assert_eq!(ip_final_disp, Display::None);

        let _: bool = state.get_composer_plus_menu_open().set(true);
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        assert!(
            app.has_active_animations(),
            "{label}: composer plus popover must animate smoothly on open"
        );
        let _: FrameStats = settle_app_animations(&mut app);
        let _: bool = state.get_composer_plus_menu_open().set(false);
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        assert!(
            app.has_active_animations(),
            "{label}: composer plus popover must animate smoothly on close"
        );
        let _: bool = state.get_composer_plus_menu_open().set(true);
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let _: FrameStats = settle_app_animations(&mut app);
        let _: bool = state.get_composer_plus_menu_open().set(false);
        let _: FrameStats = settle_app_animations(&mut app);

        state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
        let _: FrameStats = settle_app_animations(&mut app);
        state.push_overlay(OverlayLayer::SettingsModal);
        let _: FrameStats = settle_app_animations(&mut app);
        state.close_overlay(OverlayLayer::SettingsModal);
        let _: FrameStats = settle_app_animations(&mut app);
        state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let _: FrameStats = settle_app_animations(&mut app);
        state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
        let _: FrameStats = settle_app_animations(&mut app);

        let _: bool = state.get_reduced_motion().set(true);
        let _: bool = state.get_composer_plus_menu_open().set(true);
        let _: FrameStats = app.step_frame().unwrap();
        assert!(!app.has_active_animations());
        let _: bool = state.get_composer_plus_menu_open().set(false);
        let _: FrameStats = app.step_frame().unwrap();
        assert!(!app.has_active_animations());
        let _: bool = state.get_header_overflow_menu_open().set(true);
        let _: FrameStats = app.step_frame().unwrap();
        assert!(!app.has_active_animations());
        let _: bool = state.get_header_overflow_menu_open().set(false);
        let _: FrameStats = app.step_frame().unwrap();
        assert!(!app.has_active_animations());
        state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
        let _: FrameStats = app.step_frame().unwrap();
        assert!(!app.has_active_animations());
        state.toggle_chat_inspector_tab(ChatInspectorTab::Skills);
        let _: FrameStats = app.step_frame().unwrap();
        assert!(!app.has_active_animations());
        let _: bool = state.get_reduced_motion().set(false);
        let _: bool = app.get_context().get_locale().set("zh-CN".to_string());
        let _: AppLocale = detect_system_locale();
        let _: bool = app.get_context().get_locale().set("en".to_string());

        drop(app);
        ReactiveRuntime::reset();
        let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    }
}

#[test]
fn ui_coverage_full_multiview_multitheme_multilocale_and_overlays_audit() {
    let _ui_guard: MutexGuard<'static, ()> = lock_ui_runtime();
    fn audit_clean_and_zero_blur(app: &App, tag: &str) {
        let rep: UiAnomalyReport =
            UiAnomalyAuditor::audit_app(app, &UiAnomalyAuditConfig::default());
        assert_eq!(
            rep.get_error_count(),
            0,
            "{tag}: expected 0 UI anomaly errors, got {:?}",
            rep.get_findings()
        );
        let blurred_nodes: usize = app.get_scene().with_read(
            |tree: &SceneTree| -> usize {
                tree.get_nodes()
                    .iter()
                    .filter(|n: &&SceneNode| {
                        n.get_alive()
                            && n.style_ref()
                                .get_paint()
                                .box_shadow()
                                .is_some_and(|sh: Shadow| sh.get_blur_radius() > 0.0)
                    })
                    .count()
            },
            0,
        );
        assert_eq!(
            blurred_nodes, 0,
            "{tag}: found {blurred_nodes} nodes with non-zero blur shadow"
        );
    }
    fn has_visible_text(app: &App, needle: &str) -> bool {
        app.get_scene().with_read(
            |tree: &SceneTree| -> bool {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_structurally_visible(nid) {
                        continue;
                    }
                    if let NodeKind::Text(ref txt) = *node.get_kind()
                        && txt.contains(needle)
                    {
                        return true;
                    }
                }
                false
            },
            false,
        )
    }

    let in_mem_theme: VscodeIconTheme =
        VscodeIconTheme::from_memory_bundle(AGENT_VSCODE_ICONS_BUNDLE_BYTES)
            .expect("in-memory vscode-icons bundle must decode on every platform");
    assert!(
        in_mem_theme
            .resolve_file_icon_path("lib.rs", ThemeMode::Dark)
            .is_some()
    );
    assert!(agent_embedded_vscode_file_raster_icon("lib.rs", ThemeMode::Dark, false).is_some());
    assert!(
        agent_embedded_vscode_folder_raster_icon("src", true, false, ThemeMode::Light, false)
            .is_some()
    );

    let ws: PathBuf = make_app_temp_dir("ui-cov-matrix");
    seed_sample_workspace(&ws);

    let viewports: [(PlatformKind, u32, u32, f32, SafeAreaInsets, bool, &str); 5] = [
        (
            PlatformKind::Android,
            320,
            640,
            2.0,
            SafeAreaInsets::new(28.0, 0.0, 20.0, 0.0),
            true,
            "android-320x640",
        ),
        (
            PlatformKind::Android,
            360,
            800,
            3.0,
            SafeAreaInsets::new(40.0, 0.0, 24.0, 0.0),
            true,
            "android-360x800",
        ),
        (
            PlatformKind::Ios,
            390,
            844,
            3.0,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
            true,
            "ios-390x844",
        ),
        (
            PlatformKind::Ios,
            466,
            678,
            3.0,
            SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0),
            true,
            "duo-466x678",
        ),
        (
            PlatformKind::MacOs,
            1280,
            800,
            2.0,
            SafeAreaInsets::default(),
            false,
            "macos-1280x800",
        ),
    ];

    let extra_views: [(&str, &str); 4] = [
        (VIEW_ID_DEEPSEARCH, "deepsearch"),
        (VIEW_ID_REPLAY, "replay"),
        (VIEW_ID_VOICE, "voice"),
        (VIEW_ID_COMPUTER_USE, "computer-use"),
    ];

    for (platform, width, height, scale, safe, is_mobile, vp_tag) in viewports.into_iter() {
        ReactiveRuntime::reset();
        let home: PathBuf = ws.join(format!("home-{vp_tag}"));
        fs::create_dir_all(&home).unwrap();
        let mut spec: AgentBootSpec = AgentBootSpec::new(
            platform,
            RenderMode::Software,
            width,
            height,
            ws.clone(),
            PermissionMode::AutoSafe,
        );
        let _: &mut AgentBootSpec = spec.set_initial_scale(scale).set_safe_area(safe);
        let (mut app, state): (App, AgentClientState) =
            AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap();
        state.set_ui_locale(AppLocale::En);
        let _: FrameStats = settle_app_animations(&mut app);

        state.push_chat_turn(
            ChatRole::User,
            "User",
            "Audit multi-viewport layout and mode banners.".to_string(),
            Vec::new(),
        );
        state.push_chat_turn(
            ChatRole::Assistant,
            CHAT_AUTHOR_CLIENT,
            "Verified responsive containers, CJK wrapping, and zero-blur borders across all tiers."
                .to_string(),
            Vec::new(),
        );
        let parent_tid: String = state.get_active_thread_id().get_untracked();
        let child_tid: String = state.create_child_subagent_thread(
            &parent_tid,
            "auditor-child",
            "Auditor",
            "task-audit-1",
            "Inspect nested sub-agent tree rendering",
        );
        let _: String = state.create_child_subagent_thread(
            &child_tid,
            "auditor-leaf",
            "Verifier",
            "task-audit-2",
            "Verify recursive sub-agent indentation",
        );
        let _: Option<SessionSnapshotSummary> = state
            .capture_active_session_snapshot("UI Audit Checkpoint", SessionSnapshotTrigger::Manual);
        let _: FrameStats = settle_app_animations(&mut app);

        for (theme_pref, dark_flag, theme_tag) in [
            (ThemeModePreference::Light, false, "light"),
            (ThemeModePreference::Dark, true, "dark"),
        ] {
            state.set_theme_mode_preference(theme_pref, dark_flag);
            let _: FrameStats = settle_app_animations(&mut app);

            let _: bool = state
                .get_chat_execution_mode()
                .set(ChatExecutionMode::Plan {
                    objective: "Verify mobile plan mode banner containment".to_string(),
                });
            let _: FrameStats = settle_app_animations(&mut app);
            audit_clean_and_zero_blur(&app, &format!("{vp_tag}/{theme_tag}/chat-plan"));

            let _: bool = state
                .get_chat_execution_mode()
                .set(ChatExecutionMode::Swarm {
                    title: "Audit Swarm".to_string(),
                    board_open: true,
                });
            let _: FrameStats = settle_app_animations(&mut app);
            audit_clean_and_zero_blur(&app, &format!("{vp_tag}/{theme_tag}/chat-swarm"));

            let _: bool = state
                .get_chat_execution_mode()
                .set(ChatExecutionMode::Standard);
            let _: FrameStats = settle_app_animations(&mut app);

            for (vid, vtag) in extra_views.into_iter() {
                state.select_plugin_view(vid);
                let _: FrameStats = settle_app_animations(&mut app);
                audit_clean_and_zero_blur(&app, &format!("{vp_tag}/{theme_tag}/{vtag}"));
                if vid == VIEW_ID_COMPUTER_USE {
                    let a11y_btn_lbl: &str = t(
                        state.active_locale_untracked(),
                        I18N_KEY_WORKBENCH_COMPUTER_USE_A11Y_SETTINGS,
                    );
                    assert_eq!(
                        has_visible_text(&app, a11y_btn_lbl),
                        platform == PlatformKind::MacOs,
                        "{vp_tag}: macOS Accessibility button must render strictly on PlatformKind::MacOs"
                    );
                }
            }
            state.select_plugin_view(VIEW_ID_CORE_CHAT);
            let _: FrameStats = settle_app_animations(&mut app);
        }

        if is_mobile {
            state.push_overlay(OverlayLayer::MobileFilesDrawer);
            let _: FrameStats = settle_app_animations(&mut app);
            audit_clean_and_zero_blur(&app, &format!("{vp_tag}/mobile-explorer-drawer"));
            state.close_overlay(OverlayLayer::MobileFilesDrawer);
            let _: FrameStats = settle_app_animations(&mut app);
        } else {
            let _: bool = state.get_right_pane_open().set_if_changed(true);
            let _: FrameStats = settle_app_animations(&mut app);
            audit_clean_and_zero_blur(&app, &format!("{vp_tag}/desktop-explorer-pane"));
        }

        for overlay in [
            OverlayLayer::CommandPalette,
            OverlayLayer::ExportModal,
            OverlayLayer::VoiceCallOverlay,
        ] {
            state.push_overlay(overlay);
            let _: FrameStats = settle_app_animations(&mut app);
            audit_clean_and_zero_blur(&app, &format!("{vp_tag}/overlay-{overlay:?}"));
            state.close_overlay(overlay);
            let _: FrameStats = settle_app_animations(&mut app);
        }

        let _: bool = state.get_header_overflow_menu_open().set(true);
        let _: FrameStats = settle_app_animations(&mut app);
        audit_clean_and_zero_blur(&app, &format!("{vp_tag}/overflow-menu"));
        let _: bool = state.get_header_overflow_menu_open().set(false);
        let _: FrameStats = settle_app_animations(&mut app);

        for insp_tab in [ChatInspectorTab::Charter, ChatInspectorTab::Snapshots] {
            state.toggle_chat_inspector_tab(insp_tab);
            let _: FrameStats = settle_app_animations(&mut app);
            audit_clean_and_zero_blur(&app, &format!("{vp_tag}/inspector-{insp_tab:?}"));
            state.toggle_chat_inspector_tab(insp_tab);
            let _: FrameStats = settle_app_animations(&mut app);
        }

        let _: bool = state.get_composer_plus_menu_open().set(true);
        let _: FrameStats = settle_app_animations(&mut app);
        audit_clean_and_zero_blur(&app, &format!("{vp_tag}/plus-menu"));
        let _: bool = state.get_composer_plus_menu_open().set(false);
        let _: FrameStats = settle_app_animations(&mut app);

        let _: bool = state.get_composer_model_picker_open().set(true);
        let _: FrameStats = settle_app_animations(&mut app);
        audit_clean_and_zero_blur(&app, &format!("{vp_tag}/model-picker"));
        let _: bool = state.get_composer_model_picker_open().set(false);
        let _: FrameStats = settle_app_animations(&mut app);

        let _: bool = state.get_composer_draft().set("/".to_string());
        let _: FrameStats = settle_app_animations(&mut app);
        audit_clean_and_zero_blur(&app, &format!("{vp_tag}/slash-popup"));
        let _: bool = state.get_composer_draft().set(String::new());
        let _: FrameStats = settle_app_animations(&mut app);

        drop(app);
    }

    set_current_ui_locale(AppLocale::En);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn ui_coverage_newly_fixed_mobile_scroll_settings_topbar_modal_and_i18n_regressions() {
    let _ui_guard: MutexGuard<'static, ()> = lock_ui_runtime();
    fn find_visible_a11y_node(app: &App, label: &str) -> Option<(NodeId, Rect)> {
        app.get_scene().with_read(
            |tree: &SceneTree| -> Option<(NodeId, Rect)> {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_structurally_visible(nid) {
                        continue;
                    }
                    if node
                        .a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_label() == label)
                        && let Some(bounds) = tree.node_screen_bounds(nid)
                    {
                        return Some((nid, bounds));
                    }
                }
                None
            },
            None,
        )
    }
    fn any_visible_text_contains(app: &App, needle: &str) -> bool {
        app.get_scene().with_read(
            |tree: &SceneTree| -> bool {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_structurally_visible(nid) {
                        continue;
                    }
                    if let NodeKind::Text(ref txt) = *node.get_kind()
                        && txt.contains(needle)
                    {
                        return true;
                    }
                }
                false
            },
            false,
        )
    }

    let ws_mob: PathBuf = make_app_temp_dir("ui-reg-mobile");
    seed_sample_workspace(&ws_mob);
    ReactiveRuntime::reset();
    let mut mob_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        844,
        ws_mob.clone(),
        PermissionMode::AutoSafe,
    );
    let _: &mut AgentBootSpec = mob_spec
        .set_initial_scale(3.0)
        .set_safe_area(SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0));
    let (mut mob_app, mob_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(mob_spec).expect("mobile ios app");
    mob_state.set_ui_locale(AppLocale::En);
    let mut prefs: UserPreferences = mob_state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = prefs.set_auto_hide_chrome_on_scroll(true);
    let _: bool = mob_state.get_user_preferences().set(prefs);
    for idx in 0..8_usize {
        mob_state.push_chat_turn(
            ChatRole::Assistant,
            CHAT_AUTHOR_CLIENT,
            format!("Long mobile conversation message #{idx} verifying invariant viewport height across mode banner and remote bar scroll auto-hide."),
            Vec::new(),
        );
    }
    let _: bool = mob_state
        .get_chat_execution_mode()
        .set(ChatExecutionMode::Plan {
            objective: "Keep scroll viewport invariant during mobile chrome hide".to_string(),
        });
    let _: bool = mob_state
        .get_active_thread_target()
        .set(ThreadExecutionTarget::RemotePc {
            pc_id: "pc-audit-1".to_string(),
            pc_name: "Audit Mac Studio".to_string(),
        });
    let _: FrameStats = settle_app_animations(&mut mob_app);

    let (_, scroll_before): (NodeId, Rect) =
        find_visible_a11y_node(&mob_app, CHAT_STREAM_SCROLL_A11Y)
            .expect("mobile stream scroll node");
    let (_, spacer_before): (NodeId, Rect) =
        find_visible_a11y_node(&mob_app, CHAT_TOP_SPACER_A11Y).expect("mobile top safe spacer");
    for cycle in 0..3_usize {
        let base_y: f32 = (cycle as f32) * 10.0;
        mob_state.handle_chat_scroll(base_y, 0.0, false, false);
        mob_state.handle_chat_scroll(base_y + 72.0, 72.0, false, false);
        let _: FrameStats = settle_app_animations(&mut mob_app);
        let (_, scroll_hidden): (NodeId, Rect) =
            find_visible_a11y_node(&mob_app, CHAT_STREAM_SCROLL_A11Y)
                .expect("stream scroll while hidden");
        let (_, spacer_hidden): (NodeId, Rect) =
            find_visible_a11y_node(&mob_app, CHAT_TOP_SPACER_A11Y)
                .expect("top spacer while hidden");
        assert!(
            (scroll_hidden.get_y() - scroll_before.get_y()).abs() <= 0.01
                && (scroll_hidden.get_height() - scroll_before.get_height()).abs() <= 0.01,
            "cycle {cycle}: stream_scroll_node must not shift on chrome hide: before={scroll_before:?} hidden={scroll_hidden:?}"
        );
        assert!(
            (spacer_hidden.get_height() - spacer_before.get_height()).abs() <= 1.0,
            "cycle {cycle}: top_safe_spacer must stay invariant while remote bar auto-hides: before={} hidden={}",
            spacer_before.get_height(),
            spacer_hidden.get_height()
        );
        mob_state.handle_chat_scroll(base_y, -72.0, false, false);
        let _: FrameStats = settle_app_animations(&mut mob_app);
        let (_, scroll_shown): (NodeId, Rect) =
            find_visible_a11y_node(&mob_app, CHAT_STREAM_SCROLL_A11Y)
                .expect("stream scroll after reveal");
        assert!(
            (scroll_shown.get_y() - scroll_before.get_y()).abs() <= 0.01
                && (scroll_shown.get_height() - scroll_before.get_height()).abs() <= 0.01,
            "cycle {cycle}: stream_scroll_node must stay invariant on reveal"
        );
    }

    let _: bool = mob_state.get_chrome_hidden().set_if_changed(true);
    let _: FrameStats = settle_app_animations(&mut mob_app);
    mob_state.select_mobile_tab(MOBILE_TAB_HISTORY);
    let _: FrameStats = settle_app_animations(&mut mob_app);
    assert!(
        !mob_state.get_chrome_hidden().get_untracked(),
        "switching mobile tab Chat -> History must reveal hidden top chrome"
    );
    mob_state.select_mobile_tab(MOBILE_TAB_CHAT);
    let _: FrameStats = settle_app_animations(&mut mob_app);

    let jump_a11y: &str = t(AppLocale::En, I18N_KEY_CHAT_JUMP_TO_LATEST_A11Y);
    assert!(
        find_visible_a11y_node(&mob_app, jump_a11y).is_none(),
        "scroll-to-latest pill must stay hidden when at bottom"
    );
    let (mob_scroll_id, mob_scroll_rect): (NodeId, Rect) =
        find_visible_a11y_node(&mob_app, CHAT_STREAM_SCROLL_A11Y)
            .expect("mobile scroll node for jump-to-latest check");
    mob_app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(mob_scroll_id, Point::new(0.0, 0.0));
        },
        (),
    );
    let _: FrameStats = mob_app.step_frame().unwrap();
    let mob_wid: WindowId = mob_app.get_window_state().get_id();
    let msx: f32 = mob_scroll_rect.get_x() + mob_scroll_rect.get_width() * 0.5;
    let msy: f32 = mob_scroll_rect.get_y() + mob_scroll_rect.get_height() * 0.5;
    mob_app.dispatch_window_event(WindowEvent::PointerMove(
        mob_wid,
        PointerEvent::mouse(msx, msy),
    ));
    mob_app.dispatch_window_event(WindowEvent::Scroll(mob_wid, Point::new(0.0, -40.0)));
    let _: FrameStats = mob_app.step_frame().unwrap();
    mob_state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Newest unread message below viewport for ellipsis check.".to_string(),
        Vec::new(),
    );
    let _: FrameStats = settle_app_animations(&mut mob_app);
    if let Some((pill_id, _)) = find_visible_a11y_node(&mob_app, jump_a11y) {
        let (pill_hidden_overflow, child_ellipsis): (bool, bool) = mob_app.get_scene().with_read(
            |tree: &SceneTree| -> (bool, bool) {
                let p_ov: bool = tree.get_node(pill_id).is_some_and(|n: &SceneNode| {
                    n.style_ref().get_layout().get_overflow() == Overflow::Hidden
                });
                let c_el: bool = tree.children_vec(pill_id).into_iter().any(|cid: NodeId| {
                    tree.get_node(cid).is_some_and(|cn: &SceneNode| {
                        cn.style_ref().get_text().get_overflow() == TextOverflow::Ellipsis
                            && cn.style_ref().get_layout().get_overflow() == Overflow::Hidden
                    })
                });
                (p_ov, c_el)
            },
            (false, false),
        );
        assert!(pill_hidden_overflow && child_ellipsis);
    }

    let mut dl_snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = dl_snap
        .set_phase(ReleaseUpdatePhase::Downloading)
        .set_downloaded_bytes(420)
        .set_total_bytes(1_000);
    let _: bool = mob_state.get_release_update_snapshot().set(dl_snap);
    let _: FrameStats = settle_app_animations(&mut mob_app);
    let upd_a11y: &str = t(AppLocale::En, I18N_KEY_SHELL_A11Y_UPDATE_PROGRESS);
    assert!(
        find_visible_a11y_node(&mob_app, upd_a11y).is_none(),
        "topbar must not render an update progress pill during Downloading"
    );
    let mut done_snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = done_snap
        .set_phase(ReleaseUpdatePhase::AppliedWasm)
        .set_full_app_wasm_active(true)
        .set_latest_version("0.8.1".to_string());
    let _: bool = mob_state.get_release_update_snapshot().set(done_snap);
    let _: FrameStats = settle_app_animations(&mut mob_app);
    assert!(
        find_visible_a11y_node(&mob_app, upd_a11y).is_none(),
        "topbar update pill must hide after hot-update completes"
    );
    assert!(
        !any_visible_text_contains(&mob_app, "v0.8.1 Hot"),
        "topbar must never render a completed Hot version badge"
    );

    mob_state.select_plugin_view(VIEW_ID_BUILTIN_SKILLS);
    let _: FrameStats = settle_app_animations(&mut mob_app);
    mob_state.select_plugin_view(VIEW_ID_CORE_CHAT);
    let _: FrameStats = settle_app_animations(&mut mob_app);

    drop(mob_app);

    ReactiveRuntime::reset();
    let narrow_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Android,
        RenderMode::Software,
        320,
        640,
        ws_mob.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut de_app, de_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(narrow_spec).expect("320dp de app");
    de_state.set_ui_locale(AppLocale::De);
    de_state.open_settings_tab(0);
    let _: FrameStats = settle_app_animations(&mut de_app);
    let tab_bar_a11y: &str = t(AppLocale::De, I18N_KEY_SETTINGS_A11Y_TAB_BAR);
    let (tab_bar_id, _): (NodeId, Rect) =
        find_visible_a11y_node(&de_app, tab_bar_a11y).expect("German Settings mobile tab bar");
    let tab_bar_scrolls: bool = de_app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            tree.get_node(tab_bar_id).is_some_and(|n: &SceneNode| {
                n.style_ref().get_layout().get_overflow() == Overflow::Scroll
            })
        },
        false,
    );
    assert!(
        tab_bar_scrolls,
        "Settings mobile tab bar must use Overflow::Scroll on 320dp viewports"
    );
    for key in [
        I18N_KEY_SETTINGS_TAB_GENERAL,
        I18N_KEY_SETTINGS_TAB_MODELS,
        I18N_KEY_SETTINGS_TAB_AGENT,
    ] {
        let de_lbl: &str = t(AppLocale::De, key);
        assert!(
            find_visible_a11y_node(&de_app, de_lbl).is_some(),
            "Settings tab a11y_label must use localized German label {de_lbl:?}"
        );
    }
    let de_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&de_app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        de_rep.get_error_count(),
        0,
        "320dp German Settings tab bar anomalies: {:?}",
        de_rep.get_findings()
    );
    drop(de_app);

    ReactiveRuntime::reset();
    let desk_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws_mob.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut desk_app, desk_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform(desk_spec).expect("desktop macOS app");
    desk_state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut desk_app);
    let (more_id, more_rect): (NodeId, Rect) =
        find_visible_a11y_node(&desk_app, SHELL_BTN_MORE_ACTIONS).expect("desktop topbar button");
    let bg_before: Option<Color> = desk_app.get_scene().with_read(
        |tree: &SceneTree| -> Option<Color> {
            tree.get_node(more_id)
                .and_then(|n: &SceneNode| n.style_ref().get_paint().background_color())
        },
        None,
    );
    let wid: WindowId = desk_app.get_window_state().get_id();
    let mx: f32 = more_rect.get_x() + more_rect.get_width() * 0.5;
    let my: f32 = more_rect.get_y() + more_rect.get_height() * 0.5;
    desk_app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(mx, my)));
    desk_app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(mx, my)));
    let _: FrameStats = desk_app.step_frame().unwrap();
    let bg_after: Option<Color> = desk_app.get_scene().with_read(
        |tree: &SceneTree| -> Option<Color> {
            tree.get_node(more_id)
                .and_then(|n: &SceneNode| n.style_ref().get_paint().background_color())
        },
        None,
    );
    assert_eq!(
        bg_before, bg_after,
        "PC topbar button background must remain invariant on hover and press"
    );

    desk_state.open_settings_tab(0);
    let _: FrameStats = settle_app_animations(&mut desk_app);
    let modal_tab_lbl: &str = t(AppLocale::En, I18N_KEY_SETTINGS_TAB_MODELS);
    let (_, models_tab_rect): (NodeId, Rect) =
        find_visible_a11y_node(&desk_app, modal_tab_lbl).expect("desktop settings Models tab");
    desk_app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(
            models_tab_rect.get_x() + models_tab_rect.get_width() * 0.5,
            models_tab_rect.get_y() + models_tab_rect.get_height() * 0.5,
        ),
    ));
    desk_app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(
            models_tab_rect.get_x() + models_tab_rect.get_width() * 0.5,
            models_tab_rect.get_y() + models_tab_rect.get_height() * 0.5,
        ),
    ));
    let _: FrameStats = desk_app.step_frame().unwrap();
    assert!(
        desk_state.get_settings_modal_open().get_untracked(),
        "inner click inside Settings modal must never dismiss or flicker backdrop"
    );
    desk_state.close_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut desk_app);

    desk_state.set_ui_locale(AppLocale::ZhCn);
    let _: FrameStats = settle_app_animations(&mut desk_app);
    let _: bool = desk_state.get_a2a_server_running().set(true);
    let stopped_msg: String = desk_state
        .toggle_a2a_server()
        .expect("stop A2A server notice");
    let expected_zh_stopped: &str = t(AppLocale::ZhCn, I18N_KEY_SETTINGS_MSG_A2A_SERVER_STOPPED);
    assert_eq!(stopped_msg, expected_zh_stopped);
    assert_eq!(
        desk_state.get_a2a_status_notice().get_untracked(),
        expected_zh_stopped
    );
    assert_ne!(
        expected_zh_stopped,
        t(AppLocale::En, I18N_KEY_SETTINGS_MSG_A2A_SERVER_STOPPED)
    );
    {
        let _: bool = desk_state
            .active_voice_downloads
            .borrow_mut()
            .insert(VOICE_RUNTIME_DOWNLOAD_KEY.to_string());
    }
    desk_state.install_voice_runtime_async();
    let expected_zh_dl: &str = t(
        AppLocale::ZhCn,
        I18N_KEY_STATE_MSG_VOICE_ALREADY_DOWNLOADING,
    );
    assert_eq!(
        desk_state.get_voice_studio_notice().get_untracked(),
        expected_zh_dl
    );
    assert_ne!(
        expected_zh_dl,
        t(AppLocale::En, I18N_KEY_STATE_MSG_VOICE_ALREADY_DOWNLOADING)
    );
    for key in [
        I18N_KEY_SHELL_BTN_DISMISS_EXPORT,
        I18N_KEY_SHELL_A11Y_DUO_RAIL_DIVIDER,
        I18N_KEY_CHAT_A11Y_COMPOSER_DOCK,
    ] {
        let zh_val: &str = t(AppLocale::ZhCn, key);
        let en_val: &str = t(AppLocale::En, key);
        assert!(!zh_val.is_empty() && zh_val != en_val);
    }

    drop(desk_app);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws_mob);
}

#[test]
fn zero_false_positive_prompt_refresh_across_modes_skills_voice_and_workspaces() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let home: PathBuf = make_app_temp_dir("v093-prompt-clean-home");
    let ws_a: PathBuf = make_app_temp_dir("v093-prompt-clean-ws-a");
    let ws_b: PathBuf = make_app_temp_dir("v093-prompt-clean-ws-b");
    seed_sample_workspace(&ws_a);
    seed_sample_workspace(&ws_b);
    let skill_dir: PathBuf = ws_a.join(".agents/skills/ws-a-skill");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: ws-a-skill\ndescription: Workspace A skill\n---\nSkill body",
    )
    .unwrap();
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws_a.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let tid_a: String = state.get_active_thread_id().get_untracked();
    for mode in [
        PermissionMode::PlanReadOnly,
        PermissionMode::AskAlways,
        PermissionMode::AutoSafe,
        PermissionMode::Yolo,
    ] {
        state.set_permission_mode(mode);
        let _: u64 = state.flush_active_thread_prompt_epoch("test-mode-switch");
        let mut snap: FrozenPromptSnapshot = state.thread_prompt_snapshot(&tid_a).unwrap();
        let _: &mut FrozenPromptSnapshot = snap.set_is_pending_freeze(false);
        state.commit_thread_prompt_snapshot(&tid_a, Some(snap), true);
        state.recompute_pending_prompt_refresh_for_all_threads();
        assert!(
            !state
                .get_active_pending_prompt_refresh()
                .get_untracked()
                .any(),
            "false-positive prompt refresh after committing snapshot in mode {:?}",
            mode
        );
    }
    state.unload_progressive_skill("ws-a-skill");
    state.recompute_pending_prompt_refresh_for_all_threads();
    assert!(
        !state
            .get_active_pending_prompt_refresh()
            .get_untracked()
            .any()
    );
    state.load_progressive_skill("ws-a-skill");
    state.recompute_pending_prompt_refresh_for_all_threads();
    assert!(
        !state
            .get_active_pending_prompt_refresh()
            .get_untracked()
            .any()
    );
    let voice_snap: FrozenPromptSnapshot = ProviderStepResponse::build_frozen_prompt_snapshot(
        state.get_engine(),
        &state.active_plugin_tools_snapshot(),
        Some(VOICE_CALL_FAST_SYSTEM_DIRECTIVE),
        AgentCoordinationRole::from_role_and_permission(
            DEFAULT_MAIN_AGENT_ROLE,
            state.get_permission_policy().get_untracked().get_mode(),
        ),
        (128_000, 9, false, 1_700_000_000_000),
    );
    state.commit_thread_prompt_snapshot(&tid_a, Some(voice_snap.clone()), true);
    state.recompute_pending_prompt_refresh_for_all_threads();
    assert!(
        !state
            .get_active_pending_prompt_refresh()
            .get_untracked()
            .any()
    );
    let tid_b: String = state.create_new_thread();
    assert_ne!(tid_a, tid_b);
    let ws_b_str: String = ws_b.to_string_lossy().into_owned();
    let sw_res: Result<String, String> = state.switch_workspace_root(&ws_b_str);
    assert!(sw_res.is_ok(), "switch_workspace_root failed: {:?}", sw_res);
    state.recompute_pending_prompt_refresh_for_all_threads();
    state.select_thread(&tid_a);
    let after_switch: PendingPromptRefresh =
        state.get_active_pending_prompt_refresh().get_untracked();
    assert!(
        !after_switch.any(),
        "switching between two threads in different workspaces must not leave stale prompt refresh: labels={:?} added_tools={:?} removed_tools={:?} added_skills={:?} removed_skills={:?}",
        after_switch.summary_labels(),
        after_switch.get_added_tools(),
        after_switch.get_removed_tools(),
        after_switch.get_added_skills(),
        after_switch.get_removed_skills(),
    );
    state.commit_thread_prompt_snapshot("untracked-fresh-thread", Some(voice_snap.clone()), true);
    assert!(
        state
            .thread_prompt_snapshot("untracked-fresh-thread")
            .is_some()
    );
    {
        let (_tx, rx): (
            Sender<DeferredStartupResult>,
            Receiver<DeferredStartupResult>,
        ) = channel();
        *state.deferred_startup_rx.borrow_mut() = Some(rx);
        state.recompute_pending_prompt_refresh_for_all_threads();
        *state.deferred_startup_rx.borrow_mut() = None;
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws_a);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws_b);
}

#[test]
fn ui_i18n_strings_sync_with_app_locale() {
    let _ui_guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let en_strings: UiI18nStrings = build_euv_ui_i18n(AppLocale::En);
    assert_eq!(
        &**en_strings.get_copy(),
        t(AppLocale::En, I18N_KEY_CHAT_BTN_COPY)
    );
    assert_eq!(
        &**en_strings.get_close(),
        t(AppLocale::En, I18N_KEY_EXPLORER_CLOSE)
    );
    assert_eq!(
        &**en_strings.get_fullscreen(),
        t(AppLocale::En, I18N_KEY_TOPOLOGY_FULLSCREEN)
    );
    set_current_ui_locale(AppLocale::ZhCn);
    let zh_active: UiI18nStrings = UiI18nStrings::current();
    assert_eq!(
        &**zh_active.get_copy(),
        t(AppLocale::ZhCn, I18N_KEY_CHAT_BTN_COPY)
    );
    assert_eq!(
        &**zh_active.get_send(),
        t(AppLocale::ZhCn, I18N_KEY_CHAT_BTN_SEND)
    );
    assert_eq!(
        &**zh_active.get_show_password(),
        t(AppLocale::ZhCn, I18N_KEY_UI_SHOW_PASSWORD)
    );
    set_current_ui_locale(AppLocale::En);
    let en_restored: UiI18nStrings = UiI18nStrings::current();
    assert_eq!(
        &**en_restored.get_copy(),
        t(AppLocale::En, I18N_KEY_CHAT_BTN_COPY)
    );
    ReactiveRuntime::reset();
}

#[test]
fn parse_progress_percent_from_text_handles_cjk_prefixes_without_panicking() {
    assert_eq!(parse_progress_percent_from_text("下载进度42%"), Some(42));
    assert_eq!(parse_progress_percent_from_text("进度：100%"), Some(100));
    assert_eq!(
        parse_progress_percent_from_text("Downloading 50%"),
        Some(50)
    );
    assert_eq!(parse_progress_percent_from_text("进度：150%"), Some(100));
    assert_eq!(parse_progress_percent_from_text("下载进度%"), None);
    assert_eq!(parse_progress_percent_from_text("无进度文本"), None);
}

#[test]
fn error_boundary_fallbacks_preserve_top_chrome_clearance_and_scroll_overflow() {
    let _ui_guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let desktop_vp: Size = Size::new(1280.0, 800.0);
    let zero_safe: SafeAreaInsets = SafeAreaInsets::default();
    let notch_safe: SafeAreaInsets = SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0);
    let chat_desktop_top: f32 =
        compute_chat_error_boundary_top_clearance(desktop_vp, zero_safe, PlatformKind::MacOs);
    assert!(chat_desktop_top >= 68.0);
    let chat_mobile_top: f32 = compute_chat_error_boundary_top_clearance(
        Size::new(390.0, 844.0),
        notch_safe,
        PlatformKind::Ios,
    );
    assert!(chat_mobile_top >= 115.0);
    let ws_macos_top: f32 = compute_workspace_error_boundary_top_clearance(zero_safe);
    assert!(ws_macos_top >= 44.0 + SPACE_MD);
    let ws_notch_top: f32 = compute_workspace_error_boundary_top_clearance(notch_safe);
    assert!(ws_notch_top >= 59.0 + SPACE_MD);
    ReactiveRuntime::reset();
    let home: PathBuf = make_app_temp_dir("v0108-eb-home");
    let ws: PathBuf = make_app_temp_dir("v0108-eb-ws");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, _state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    let opaque_portals_ok: bool = app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            let mut portal_count: usize = 0;
            let mut all_visible_chrome_opaque: bool = true;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if !matches!(node.get_kind(), NodeKind::Portal) {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_structurally_visible(nid) {
                    continue;
                }
                let bounds: Rect = node.get_layout_box().get_bounds();
                if bounds.get_width() < 200.0 || bounds.get_height() < 20.0 {
                    continue;
                }
                portal_count += 1;
                let bg_opaque: bool = node
                    .style_ref()
                    .get_paint()
                    .background_color()
                    .is_some_and(|col: Color| col.get_alpha() == 255);
                if !bg_opaque {
                    all_visible_chrome_opaque = false;
                }
            }
            portal_count >= 2 && all_visible_chrome_opaque
        },
        false,
    );
    assert!(opaque_portals_ok);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    ReactiveRuntime::reset();
}

#[test]
fn streaming_token_and_openui_caches_match_uncached_estimates_bit_for_bit() {
    let _ui_guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let home: PathBuf = make_app_temp_dir("v0108-cache-home");
    let ws: PathBuf = make_app_temp_dir("v0108-cache-ws");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (_app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let chunks: [&str; 8] = [
        "   ",
        "Hello ",
        "世界今天天气真不错 ",
        "with streaming tokens ",
        "and 🚀✨ emojis ",
        "   ",
        "tail!   ",
        "\n\n",
    ];
    let mut full: String = String::new();
    for chunk in chunks.iter() {
        full.push_str(chunk);
        let _: bool = state.get_streaming_msg_content().set(full.clone());
        assert_eq!(
            state.cached_streaming_content_tokens(),
            AgentClientState::estimate_text_tokens(full.as_str())
        );
    }
    let _: bool = state.get_streaming_msg_content().set(String::new());
    assert_eq!(state.cached_streaming_content_tokens(), 0);
    let _: bool = state
        .get_streaming_msg_content()
        .set("全新替换内容 12345".to_string());
    assert_eq!(
        state.cached_streaming_content_tokens(),
        AgentClientState::estimate_text_tokens("全新替换内容 12345")
    );
    state.push_chat_turn(
        ChatRole::User,
        CHAT_AUTHOR_USER,
        "First message 你好世界".to_string(),
        Vec::new(),
    );
    let (tok_after_one, empty_one): (u64, bool) = state.cached_committed_message_tokens();
    assert!(!empty_one);
    assert_eq!(
        tok_after_one,
        AgentClientState::estimate_text_tokens("First message 你好世界")
    );
    state.push_chat_turn(
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT,
        "Second assistant message with more words.".to_string(),
        Vec::new(),
    );
    let (tok_after_two, empty_two): (u64, bool) = state.cached_committed_message_tokens();
    assert!(!empty_two);
    assert_eq!(
        tok_after_two,
        AgentClientState::estimate_text_tokens("First message 你好世界")
            + AgentClientState::estimate_text_tokens("Second assistant message with more words.")
    );
    let mut openui_cache: StreamingOpenUiParseCache = StreamingOpenUiParseCache::default();
    let stream_steps: [&str; 5] = [
        "Plain intro prose without fences.",
        "Intro with normal code:\n```rust\nfn demo() {}\n```\nDone.",
        "Intro\n```openui\nroot = Card([Text(\"Hi\")])\n```",
        "Intro\n```openui\nroot = Card([Text(\"Hi\")])\n```\nTrailing ",
        "Intro\n```openui\nroot = Card([Text(\"Hi\")])\n```\nTrailing prose complete!",
    ];
    for step in stream_steps.iter() {
        let cached_res: (String, Vec<DynamicUiBlock>) =
            split_streaming_markdown_and_openui_cached(step, &mut openui_cache);
        let direct_res: (String, Vec<DynamicUiBlock>) = split_streaming_markdown_and_openui(step);
        assert_eq!(cached_res, direct_res);
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    ReactiveRuntime::reset();
}

#[test]
fn faulted_error_boundary_fallback_renders_below_top_clearance_with_scroll_overflow() {
    let _ui_guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win_cfg
        .set_title("eb-clearance-test".to_string())
        .set_size(1024, 720)
        .set_render(RenderConfig::default());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(win_cfg).set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    let tokens: ThemeTokens = ThemeTokens::default();
    app.mount(move || -> NodeId {
        let host_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
        };
        let panic_content = move || -> NodeId {
            panic_any("simulated chat boundary panic");
        };
        let mut boundary: EuvErrorBoundary =
            EuvErrorBoundary::new("test-chat-clearance".to_string(), tokens)
                .content(panic_content)
                .fallback(
                    move |record: &FaultRecord,
                          telemetry: ErrorBoundaryTelemetry,
                          retry: ErrorBoundaryRetryHandle|
                          -> NodeId {
                        mount_safe_error_boundary_fallback(record, telemetry, retry, tokens, 72.0)
                    },
                );
        let _: &mut EuvErrorBoundary = boundary.set_style(Some(host_style));
        boundary.mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (alert_y, parent_scrollable): (f32, bool) = app.get_scene().with_read(
        |tree: &SceneTree| -> (f32, bool) {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Alert)
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    let y: f32 = tree
                        .node_screen_bounds(nid)
                        .map(|r: Rect| r.get_y())
                        .unwrap_or(0.0);
                    let parent_scroll: bool = node
                        .parent_id()
                        .and_then(|pid: NodeId| tree.get_node(pid))
                        .is_some_and(|p: &SceneNode| {
                            p.style_ref().get_layout().get_overflow() == Overflow::Scroll
                        });
                    return (y, parent_scroll);
                }
            }
            (0.0, false)
        },
        (0.0, false),
    );
    assert!(alert_y >= 71.5);
    assert!(parent_scrollable);
    drop(app);
    ReactiveRuntime::reset();
}

#[test]
fn context_ring_pill_updates_in_place_without_teardown_on_streaming_telemetry() {
    let _ui_guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let home: PathBuf = make_app_temp_dir("v0108-ring-inplace-home");
    let ws: PathBuf = make_app_temp_dir("v0108-ring-inplace-ws");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    state.set_ui_locale(AppLocale::En);
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences =
        prefs.set_telemetry(TelemetryVisibility::new(true, false, false, false));
    let _: bool = state.get_user_preferences().set(prefs);
    let high_ctx_tokens: u64 = state.active_context_window_tokens() * 65 / 100;
    state.get_last_context_tokens().set(high_ctx_tokens);
    let _: bool = state
        .get_composer_telemetry()
        .set("0.1s · 100 tok · 65%".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    let find_ring_id: fn(&App) -> Option<NodeId> = |target_app: &App| -> Option<NodeId> {
        target_app.get_scene().with_read(
            |tree: &SceneTree| -> Option<NodeId> {
                let prefix: &str = t(AppLocale::En, I18N_KEY_CHAT_A11Y_CONTEXT_RING);
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_structurally_visible(nid) {
                        continue;
                    }
                    if node
                        .a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_label().starts_with(prefix))
                    {
                        return Some(nid);
                    }
                }
                None
            },
            None,
        )
    };
    let initial_ring_id: NodeId = find_ring_id(&app).expect("context ring pill must be visible");
    for step in 0..10_u32 {
        let _: bool = state
            .get_composer_telemetry()
            .set(format!("0.{step}s · {} tok · 65%", 110 + step));
        let _: FrameStats = app.step_frame().unwrap();
    }
    let after_ring_id: NodeId =
        find_ring_id(&app).expect("context ring pill must stay mounted in place");
    assert_eq!(initial_ring_id, after_ring_id);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    ReactiveRuntime::reset();
}
