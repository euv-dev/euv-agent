use super::*;

#[test]
fn cli_session_controller_threads_json_loads_losslessly_into_gui_state() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("parity-cli-to-gui-ws");
    let home: PathBuf = make_app_temp_dir("parity-cli-to-gui-home");
    seed_sample_workspace(&ws);
    let config_dir: PathBuf = home.join(AGENT_CONFIG_DIR_NAME);
    fs::create_dir_all(&config_dir).unwrap();
    let boot_opts: SessionBootOptions = SessionBootOptions::new(
        euv_agent_session::PersistentStoragePaths::from_config_dir(&config_dir),
        ws.clone(),
    );
    let mut cli_ctrl: AgentSessionController = AgentSessionController::boot(boot_opts).unwrap();
    let parent_tid: String = cli_ctrl.active_thread_id().to_string();
    let remote_source: ThreadModelSource = ThreadModelSource::Remote {
        pc_id: "pc-studio-cli".to_string(),
        profile_id: "remote-claude-sonnet".to_string(),
    };
    let mut user_msg: ConversationMessage = ConversationMessage::new(
        "cli-msg-u1".to_string(),
        ConversationRole::User,
        "You".to_string(),
        "10:00:00".to_string(),
        "Audit shared session persistence".to_string(),
    );
    let _: &mut ConversationMessage = user_msg.set_attachments(vec![ConversationAttachment::new(
        "spec.md".to_string(),
        "text/markdown".to_string(),
        "4 KB".to_string(),
    )]);
    let mut asst_msg: ConversationMessage = ConversationMessage::new(
        "cli-msg-a1".to_string(),
        ConversationRole::Assistant,
        "claude-sonnet".to_string(),
        "10:00:03".to_string(),
        "Verified canonical `threads.json` parity [1].".to_string(),
    );
    let _: &mut ConversationMessage = asst_msg
        .set_token_usage("↑120 ↓48 tok".to_string())
        .set_citations(vec![ConversationCitation::new(
            1,
            "Session Engine".to_string(),
            "session/src/persistence/impl.rs".to_string(),
            "ThreadStorePersistence::save_bundle".to_string(),
        )])
        .set_tool_calls(vec![ConversationToolCall::new(
            "tc-cli-1".to_string(),
            "read_file".to_string(),
            "Read session persistence".to_string(),
            ConversationToolStatus::Succeeded,
        )]);
    let mut call_rec: AgentCallRecord = AgentCallRecord::new(
        "call-cli-1".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        "read_file".to_string(),
        "{\"path\":\"session/src/lib.rs\"}".to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = call_rec
        .set_message_id("cli-msg-a1".to_string())
        .set_output_text("pub use persistence::*;".to_string())
        .set_duration_ms(19);
    let mut supplements: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let _: Option<Vec<String>> = supplements.insert(
        "cli-msg-u1".to_string(),
        vec![
            LIVE_SCREEN_SHARE_USER_HINT.to_string(),
            format!(
                "{PROMPT_AVAILABILITY_NOTICE_OPEN}workspace ready{PROMPT_AVAILABILITY_NOTICE_CLOSE}"
            ),
        ],
    );
    let mut reasonings: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = reasonings.insert(
        "cli-msg-a1".to_string(),
        "Checked wire schema alignment.".to_string(),
    );
    let mut timelines: BTreeMap<String, Vec<ChatTimelineSegment>> = BTreeMap::new();
    let _: Option<Vec<ChatTimelineSegment>> = timelines.insert(
        "cli-msg-a1".to_string(),
        vec![
            ChatTimelineSegment::Reasoning {
                text: "Checked wire schema alignment.".to_string(),
            },
            ChatTimelineSegment::Call {
                call_id: "call-cli-1".to_string(),
            },
            ChatTimelineSegment::Text {
                markdown: "Verified canonical `threads.json` parity [1].".to_string(),
            },
        ],
    );
    if let Some(parent_ref) = cli_ctrl.find_thread_mut(&parent_tid) {
        let _: &mut ConversationThread = parent_ref
            .set_title("CLI Root Session".to_string())
            .set_messages(vec![user_msg, asst_msg])
            .set_message_wire_supplements(supplements)
            .set_message_reasonings(reasonings)
            .set_message_timelines(timelines)
            .set_call_records(vec![call_rec])
            .set_model_source(remote_source.clone())
            .set_last_run_status(ThreadRunStatus::Completed)
            .set_last_run_duration_secs(3);
    }
    let child_tid: String = cli_ctrl.create_thread(Some("@auditor · Security"));
    let child_msg: ConversationMessage = ConversationMessage::new(
        "cli-child-u1".to_string(),
        ConversationRole::User,
        "You".to_string(),
        "10:00:04".to_string(),
        "Verify secret redaction".to_string(),
    );
    let child_reply: ConversationMessage = ConversationMessage::new(
        "cli-child-a1".to_string(),
        ConversationRole::Assistant,
        "@auditor".to_string(),
        "10:00:05".to_string(),
        "All secrets redacted.".to_string(),
    );
    if let Some(child_ref) = cli_ctrl.find_thread_mut(&child_tid) {
        let _: &mut ConversationThread = child_ref
            .set_messages(vec![child_msg, child_reply])
            .set_parent_thread_id(Some(parent_tid.clone()))
            .set_subagent_task_id(Some("subtask-cli-sec-1".to_string()))
            .set_subagent_name(Some("auditor".to_string()))
            .set_model_source(remote_source.clone())
            .set_last_run_status(ThreadRunStatus::Completed);
    }
    cli_ctrl.switch_thread(&parent_tid).unwrap();
    assert!(config_dir.join(THREADS_FILE_NAME).is_file());
    ReactiveRuntime::reset();
    let gui_state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    assert_eq!(gui_state.get_active_thread_id().get_untracked(), parent_tid);
    let gui_threads: Vec<AgentConversationThread> = gui_state.get_threads().get_untracked();
    assert_eq!(gui_threads.len(), 2);
    let gui_parent: &AgentConversationThread = gui_threads
        .iter()
        .find(|t: &&AgentConversationThread| t.get_id().as_str() == parent_tid.as_str())
        .unwrap();
    assert_eq!(gui_parent.get_title(), "CLI Root Session");
    assert_eq!(gui_parent.get_messages().len(), 2);
    assert_eq!(gui_parent.get_messages()[0].get_id(), "cli-msg-u1");
    assert_eq!(gui_parent.get_messages()[0].get_role(), ChatRole::User);
    assert_eq!(gui_parent.get_messages()[0].get_attachments().len(), 1);
    assert_eq!(
        gui_parent.get_messages()[0].get_attachments()[0].get_name(),
        "spec.md"
    );
    assert_eq!(gui_parent.get_messages()[1].get_id(), "cli-msg-a1");
    assert_eq!(
        gui_parent.get_messages()[1].get_token_usage(),
        "↑120 ↓48 tok"
    );
    assert_eq!(gui_parent.get_messages()[1].get_citations().len(), 1);
    assert_eq!(gui_parent.get_messages()[1].get_tool_calls().len(), 1);
    assert_eq!(
        gui_parent.get_messages()[1].get_tool_calls()[0].get_status(),
        ChatToolStatus::Succeeded
    );
    assert_eq!(gui_parent.get_call_records().len(), 1);
    assert_eq!(gui_parent.get_call_records()[0].get_id(), "call-cli-1");
    assert_eq!(gui_parent.get_model_source(), &remote_source);
    let parent_supps: &Vec<String> = gui_parent
        .get_message_wire_supplements()
        .get("cli-msg-u1")
        .unwrap();
    assert_eq!(parent_supps.len(), 2);
    assert_eq!(parent_supps[0], LIVE_SCREEN_SHARE_USER_HINT);
    let wire_history: Vec<LlmChatMessage> = build_llm_history_from_messages_with_supplements(
        gui_parent.get_messages(),
        gui_parent.get_message_wire_supplements(),
        "",
    );
    assert_eq!(wire_history.len(), 2);
    assert!(
        wire_history[0]
            .get_content()
            .contains(LIVE_SCREEN_SHARE_USER_HINT)
    );
    let gui_child: &AgentConversationThread = gui_threads
        .iter()
        .find(|t: &&AgentConversationThread| t.get_id().as_str() == child_tid.as_str())
        .unwrap();
    assert_eq!(
        gui_child.try_get_parent_thread_id().as_deref(),
        Some(parent_tid.as_str())
    );
    assert_eq!(
        gui_child.try_get_subagent_task_id().as_deref(),
        Some("subtask-cli-sec-1")
    );
    assert_eq!(
        gui_child.try_get_subagent_name().as_deref(),
        Some("auditor")
    );
    assert_eq!(gui_child.get_model_source(), &remote_source);
    assert!(is_subagent_dispatched_message(&gui_child.get_messages()[1]));
    drop(gui_state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn gui_state_persisted_threads_json_loads_losslessly_into_cli_session_controller() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("parity-gui-to-cli-ws");
    let home: PathBuf = make_app_temp_dir("parity-gui-to-cli-home");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let gui_state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let parent_tid: String = "gui-root-42".to_string();
    let child_tid: String = "gui-child-43".to_string();
    let remote_source: ThreadModelSource = ThreadModelSource::Remote {
        pc_id: "pc-workstation-9".to_string(),
        profile_id: "remote-gpt-5".to_string(),
    };
    let mut parent_u: ChatMessageData = ChatMessageData::new(
        "gui-u1".to_string(),
        ChatRole::User,
        CHAT_AUTHOR_USER.to_string(),
        "11:15:00".to_string(),
        "Inspect architecture boundaries".to_string(),
    );
    let _: &mut ChatMessageData = parent_u.set_attachments(vec![ChatAttachment::new(
        "architecture.rs".to_string(),
        "text/rust".to_string(),
        "8 KB".to_string(),
    )]);
    let mut parent_a: ChatMessageData = ChatMessageData::new(
        "gui-a1".to_string(),
        ChatRole::Assistant,
        "gpt-5".to_string(),
        "11:15:04".to_string(),
        "GUI and CLI now share one persistence core.".to_string(),
    );
    let _: &mut ChatMessageData = parent_a
        .set_token_usage("↑200 ↓90 tok".to_string())
        .set_citations(vec![CitationSource::new(
            1,
            "Protocol Conversation".to_string(),
            "protocol/src/conversation/struct.rs".to_string(),
            "PersistedConversationBundle".to_string(),
        )])
        .set_tool_calls(vec![ChatToolCall::new(
            "tc-gui-1".to_string(),
            "search_code".to_string(),
            "Found 0 duplicates".to_string(),
            ChatToolStatus::Succeeded,
        )]);
    let mut gui_call: AgentCallRecord = AgentCallRecord::new(
        "call-gui-1".to_string(),
        AgentCallCategory::ToolCall,
        "workspace".to_string(),
        "search_code".to_string(),
        "{\"query\":\"ThreadStorePersistence\"}".to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = gui_call
        .set_message_id("gui-a1".to_string())
        .set_output_text("app/src/state/fn.rs".to_string())
        .set_duration_ms(12);
    let mut gui_supps: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let _: Option<Vec<String>> = gui_supps.insert(
        "gui-u1".to_string(),
        vec![LIVE_CAMERA_USER_HINT.to_string()],
    );
    let mut parent_thread: AgentConversationThread = AgentConversationThread::new(
        parent_tid.clone(),
        "GUI Shared Session".to_string(),
        "11:15:04".to_string(),
        vec![parent_u, parent_a],
        Vec::new(),
    );
    let _: &mut AgentConversationThread = parent_thread
        .set_created_at("11:15:00".to_string())
        .set_message_wire_supplements(gui_supps)
        .set_call_records(vec![gui_call])
        .set_model_source(remote_source.clone())
        .set_permission_mode(Some(PermissionMode::PlanReadOnly))
        .set_last_run_status(ThreadRunStatus::Completed)
        .set_last_run_duration_secs(4);
    let child_msg: ChatMessageData = ChatMessageData::new(
        "gui-cu1".to_string(),
        ChatRole::User,
        CHAT_AUTHOR_USER.to_string(),
        "11:15:05".to_string(),
        "Check wasm target compilation".to_string(),
    );
    let mut child_thread: AgentConversationThread = AgentConversationThread::new(
        child_tid.clone(),
        "@wasm · Verifier".to_string(),
        "11:15:06".to_string(),
        vec![child_msg],
        Vec::new(),
    );
    let _: &mut AgentConversationThread = child_thread
        .set_created_at("11:15:05".to_string())
        .set_parent_thread_id(Some(parent_tid.clone()))
        .set_subagent_task_id(Some("subtask-gui-wasm-1".to_string()))
        .set_subagent_name(Some("wasm".to_string()))
        .set_model_source(remote_source.clone())
        .set_last_run_status(ThreadRunStatus::Completed);
    let _: bool = gui_state
        .get_threads()
        .set(vec![parent_thread, child_thread]);
    let _: bool = gui_state.get_active_thread_id().set(parent_tid.clone());
    gui_state.persist_threads_store_sync();
    let config_dir: PathBuf = home.join(AGENT_CONFIG_DIR_NAME);
    assert!(config_dir.join(THREADS_FILE_NAME).is_file());
    drop(gui_state);
    ReactiveRuntime::reset();
    let boot_opts: SessionBootOptions = SessionBootOptions::new(
        euv_agent_session::PersistentStoragePaths::from_config_dir(&config_dir),
        ws.clone(),
    );
    let cli_ctrl: AgentSessionController = AgentSessionController::boot(boot_opts).unwrap();
    assert_eq!(cli_ctrl.active_thread_id(), parent_tid.as_str());
    assert_eq!(cli_ctrl.threads().len(), 2);
    let cli_parent: &ConversationThread = cli_ctrl.find_thread(&parent_tid).unwrap();
    assert_eq!(cli_parent.get_title(), "GUI Shared Session");
    assert_eq!(cli_parent.get_messages().len(), 2);
    assert_eq!(cli_parent.get_messages()[0].get_id(), "gui-u1");
    assert_eq!(
        cli_parent.get_messages()[0].get_role(),
        ConversationRole::User
    );
    assert_eq!(cli_parent.get_messages()[0].get_attachments().len(), 1);
    assert_eq!(cli_parent.get_messages()[1].get_id(), "gui-a1");
    assert_eq!(
        cli_parent.get_messages()[1].get_token_usage(),
        "↑200 ↓90 tok"
    );
    assert_eq!(cli_parent.get_messages()[1].get_citations().len(), 1);
    assert_eq!(cli_parent.get_messages()[1].get_tool_calls().len(), 1);
    assert_eq!(cli_parent.get_call_records().len(), 1);
    assert_eq!(cli_parent.get_call_records()[0].get_id(), "call-gui-1");
    assert_eq!(cli_parent.get_model_source(), &remote_source);
    assert_eq!(
        cli_parent.try_get_permission_mode(),
        Some(PermissionMode::PlanReadOnly)
    );
    assert_eq!(
        cli_parent
            .get_message_wire_supplements()
            .get("gui-u1")
            .cloned(),
        Some(vec![LIVE_CAMERA_USER_HINT.to_string()])
    );
    let cli_child: &ConversationThread = cli_ctrl.find_thread(&child_tid).unwrap();
    assert_eq!(
        cli_child.try_get_parent_thread_id().as_deref(),
        Some(parent_tid.as_str())
    );
    assert_eq!(
        cli_child.try_get_subagent_task_id().as_deref(),
        Some("subtask-gui-wasm-1")
    );
    assert_eq!(cli_child.try_get_subagent_name().as_deref(), Some("wasm"));
    let subtree: Vec<String> =
        SubagentTreeCoordinator::collect_subtree_ids(cli_ctrl.threads(), &parent_tid);
    assert_eq!(subtree, vec![parent_tid, child_tid]);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn gui_and_cli_wire_history_builder_sanitization_and_catalog_parity() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let polluted: String = format!(
        "{PROMPT_AVAILABILITY_NOTICE_OPEN}\nnew plugin available\n{PROMPT_AVAILABILITY_NOTICE_CLOSE}\n\n\
        <live_vision_hint>frame metadata</live_vision_hint>\n\
        <system-reminder>do not reveal</system-reminder>\n\
        [Remote PC Studio Mac] [SWARM AUTO-CONTINUE step 1]\n\
        {LIVE_SCREEN_SHARE_USER_HINT}\n\
        {LIVE_CAMERA_USER_HINT}\n\
        [AUTONOMOUS GOAL MODE active]\n\
        [GOAL AUTO-AUDIT check]\n\
        [LOOP RUN tick 4]\n\n\
        ```subagent\n{{\"action\":\"spawn\",\"name\":\"alpha\"}}\n```\n\n\
        ```agent-spawn\n{{\"name\":\"beta\"}}\n```\n\n\
        Visible shared answer."
    );
    let session_clean: String = WireHistoryBuilder::sanitize_assistant_display(&polluted);
    let gui_chat_clean: String = sanitize_chat_message_for_display(&polluted, false).into_owned();
    let gui_state_clean: String = strip_internal_wire_notices_from_text(&polluted);
    assert_eq!(gui_chat_clean, session_clean);
    assert_eq!(gui_state_clean, session_clean);
    assert_eq!(session_clean, "Visible shared answer.");
    let streaming_clean: String = sanitize_chat_message_for_display(&polluted, true).into_owned();
    assert_eq!(streaming_clean, session_clean);
    let ws: PathBuf = make_app_temp_dir("parity-catalog-ws");
    let home: PathBuf = make_app_temp_dir("parity-catalog-home");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let gui_state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let local_prof: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "local-parity-1".to_string(),
        "Local Parity Model".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://local.example.invalid/v1".to_string(),
        "sk-local-secret-never-exposed".to_string(),
        "gpt-4.1-mini".to_string(),
    );
    let mut store: ModelConfigStore = gui_state.get_model_store().get_untracked();
    store.upsert_profile(local_prof, true).unwrap();
    let _: bool = gui_state.get_model_store().set(store);
    let peer: PairedPcProfile = PairedPcProfile::new(
        "pc-parity-1".to_string(),
        "Parity Workstation".to_string(),
        "http://127.0.0.1:8787".to_string(),
        "tok-parity-secret".to_string(),
        "/tmp/ws".to_string(),
        "claude-sonnet-4".to_string(),
    );
    let _: bool = gui_state.get_paired_pcs().set(vec![peer]);
    let _: String = gui_state.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
        pc_id: "pc-parity-1".to_string(),
        pc_name: "Parity Workstation".to_string(),
    });
    gui_state.seed_remote_models_catalog(
        "pc-parity-1",
        RemoteModelCatalogResponse::new(
            1,
            "remote-prof-1".to_string(),
            vec![RemoteModelCatalogEntry::new(
                "remote-prof-1".to_string(),
                "Remote Sonnet".to_string(),
                "claude-sonnet-4".to_string(),
                ProviderWireApi::AnthropicMessages,
                200_000,
                true,
                true,
            )],
            1,
        ),
    );
    let gui_catalog: CategorizedModelCatalog = gui_state.categorized_model_catalog();
    assert_eq!(gui_catalog.get_local_models().len(), 1);
    assert_eq!(gui_catalog.get_remote_models().len(), 1);
    assert_eq!(gui_catalog.try_get_active_peer_id(), Some("pc-parity-1"));
    assert_eq!(
        gui_catalog.get_local_models()[0].get_profile_id(),
        "local-parity-1"
    );
    assert_eq!(
        gui_catalog.get_remote_models()[0].get_profile_id(),
        "remote-prof-1"
    );
    let serialized_cat: String = to_string(&gui_catalog).unwrap();
    assert!(!serialized_cat.contains("sk-local-secret-never-exposed"));
    assert!(!serialized_cat.contains("tok-parity-secret"));
    let shared_commands: Vec<CommandCatalogItem> = SlashCommandRouter::catalog();
    assert!(
        shared_commands
            .iter()
            .any(|item: &CommandCatalogItem| item.get_trigger() == CMD_HELP)
    );
    assert!(
        shared_commands
            .iter()
            .any(|item: &CommandCatalogItem| item.get_trigger() == "/threads")
    );
    drop(gui_state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn sidebar_title_loopback_and_isolated_state_config_resolution_cover_all_branches() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    assert_eq!(
        format_sidebar_thread_title(0, "  ↳ Root Session  ", Some("worker")),
        "Root Session"
    );
    assert_eq!(
        format_sidebar_thread_title(1, "Plain Child", None),
        "Plain Child"
    );
    assert_eq!(
        format_sidebar_thread_title(1, "Empty Agent", Some("  @@@  ")),
        "Empty Agent"
    );
    assert_eq!(
        format_sidebar_thread_title(1, "   ", Some("@worker")),
        "@worker"
    );
    assert_eq!(
        format_sidebar_thread_title(1, "@worker", Some("worker")),
        "@worker"
    );
    assert_eq!(
        format_sidebar_thread_title(1, "@Worker · Audit", Some("worker")),
        "@Worker · Audit"
    );
    assert_eq!(
        format_sidebar_thread_title(1, "@workers list", Some("worker")),
        "@worker · @workers list"
    );
    assert_eq!(
        format_sidebar_thread_title(1, "↳ Inspect Cargo.toml", Some("auditor")),
        "@auditor · Inspect Cargo.toml"
    );
    assert!(is_loopback_endpoint_url("http://localhost:8787/v1"));
    assert!(is_loopback_endpoint_url("https://127.0.0.1:8080/health"));
    assert!(is_loopback_endpoint_url("http://[::1]:9000/api?x=1"));
    assert!(is_loopback_endpoint_url("http://user@127.0.0.1:9999"));
    assert!(is_loopback_endpoint_url("localhost:3000"));
    assert!(!is_loopback_endpoint_url("https://192.168.1.5:8787/v1"));
    assert!(!is_loopback_endpoint_url("https://api.example.com/v1"));
    let ws: PathBuf = make_app_temp_dir("parity-iso-cfg-ws");
    let home: PathBuf = make_app_temp_dir("parity-iso-cfg-home");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let gui_state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let local_prof: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "local-iso-1".to_string(),
        "Local Iso Model".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://local.example.invalid/v1".to_string(),
        "sk-iso-secret".to_string(),
        "gpt-4.1-mini".to_string(),
    );
    let mut store: ModelConfigStore = gui_state.get_model_store().get_untracked();
    store.upsert_profile(local_prof, true).unwrap();
    let _: bool = gui_state.get_model_store().set(store);
    let active_tid: String = gui_state.get_active_thread_id().get_untracked();
    let local_cat: CategorizedModelCatalog = gui_state.categorized_model_catalog();
    assert_eq!(local_cat.get_local_models().len(), 1);
    assert!(local_cat.get_remote_models().is_empty());
    assert!(local_cat.try_get_active_peer_id().is_none());
    let iso_only_tid: String = "iso-only-thread-99".to_string();
    let mut iso_entry: ThreadSessionIsolation = ThreadSessionIsolation::default();
    let _: &mut ThreadSessionIsolation = iso_entry
        .set_workspace_path(Some(ws.to_string_lossy().into_owned()))
        .set_model_profile_id(Some("local-iso-1".to_string()))
        .set_output_level(Some(ChatOutputLevel::FullProcess));
    gui_state
        .session_isolations
        .borrow_mut()
        .insert(iso_only_tid.clone(), iso_entry);
    let resolved_iso: ResolvedSessionConfig =
        gui_state.resolve_thread_effective_config(&iso_only_tid);
    assert_eq!(resolved_iso.get_model_profile_id(), "local-iso-1");
    assert_eq!(
        resolved_iso.get_output_level(),
        ChatOutputLevel::FullProcess
    );
    let resolved_prof: Option<ModelProviderProfile> =
        gui_state.resolve_thread_model_profile(&active_tid);
    assert_eq!(
        resolved_prof
            .as_ref()
            .map(|p: &ModelProviderProfile| p.get_id().as_str()),
        Some("local-iso-1")
    );
    let resolved_missing: ResolvedSessionConfig =
        gui_state.resolve_thread_effective_config("nonexistent-thread-id");
    assert!(!resolved_missing.get_workspace_path().is_empty());
    drop(gui_state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}
