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
            .iter()
            .all(|m: &ChatMessageData| m.get_role() != ChatRole::User)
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
            .iter()
            .all(|m: &ChatMessageData| m.get_role() != ChatRole::User)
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
    assert!(state.can_rollback_app_wasm());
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
    assert!(AgentClientState::read_platform_mic_pcm_frame(mic_cfg, 160).is_none());
    PlatformAudioBridge::clear_hooks();
    assert!(AgentClientState::read_platform_mic_pcm_frame(mic_cfg, 160).is_none());
    PlatformAudioBridge::audio_capture_push_fallback_frame(AudioCaptureFrame::new(
        16_000,
        1,
        vec![42i16; 320],
        7,
    ));
    let captured: AudioCaptureFrame =
        AgentClientState::read_platform_mic_pcm_frame(mic_cfg, 128).expect("captured pcm frame");
    assert_eq!(captured.get_samples_i16().len(), 128);
    PlatformAudioBridge::audio_capture_stop();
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

    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
