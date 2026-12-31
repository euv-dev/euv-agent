use super::*;

static RICH_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

fn make_rich_tmp_dir(prefix: &str) -> PathBuf {
    let seq: u64 = RICH_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir: PathBuf = env::temp_dir().join(format!("{prefix}-{}-{seq}", process::id()));
    let _: Result<(), io::Error> = fs::create_dir_all(&dir);
    dir
}

fn create_rich_registry(workspace: &Path, config_dir: &Path) -> PluginRegistry {
    let exec: SharedToolExecutor = Arc::new(NoopExternalToolExecutor);
    let mut reg: PluginRegistry = PluginRegistry::create(
        workspace.to_path_buf(),
        PermissionMode::default(),
        config_dir.join(PLUGINS_CONFIG_FILE_NAME),
        config_dir.join(PLUGINS_DIR_NAME),
        exec,
    );
    register_all_first_party_plugins(&mut reg);
    reg
}

#[test]
fn memory_plugin_executes_remember_recall_forget_persists_json_and_emits_ui_blocks() {
    let tmp: PathBuf = make_rich_tmp_dir("euv-plugins-memory");
    let mut reg: PluginRegistry = create_rich_registry(&tmp, &tmp);
    let remember_pref: PluginCommandRequest = PluginCommandRequest::new(
        "/remember".to_string(),
        "preference: Always enforce explicit let type annotations in Rust".to_string(),
        "/remember preference: Always enforce explicit let type annotations in Rust".to_string(),
    );
    let res1: PluginCommandResult = reg.dispatch_command(&remember_pref).unwrap();
    assert!(res1.get_ok());
    assert_eq!(res1.focus_view_id_ref(), Some(VIEW_ID_MEMORY));
    assert!(
        res1.get_blocks()
            .iter()
            .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::DataTable { .. }))
    );
    let remember_play: PluginCommandRequest = PluginCommandRequest::new(
        "/remember".to_string(),
        "playbook: Run cargo clippy and wasm32 check before closing tasks".to_string(),
        "/remember playbook: Run cargo clippy and wasm32 check before closing tasks".to_string(),
    );
    let res2: PluginCommandResult = reg.dispatch_command(&remember_play).unwrap();
    assert!(res2.get_ok());
    let mem_file: PathBuf = tmp.join(MEMORY_STORE_FILE_NAME);
    assert!(mem_file.is_file());
    let reloaded: MemoryPlugin = MemoryPlugin::with_storage_path(mem_file.clone());
    assert_eq!(reloaded.get_store().get_entries().len(), 2);
    assert_eq!(
        reloaded.get_store().get_entries()[0].get_category(),
        "preference"
    );
    assert_eq!(
        reloaded.get_store().get_entries()[1].get_category(),
        "playbook"
    );
    let recall_req: PluginCommandRequest = PluginCommandRequest::new(
        "/recall".to_string(),
        "clippy wasm32".to_string(),
        "/recall clippy wasm32".to_string(),
    );
    let recall_res: PluginCommandResult = reg.dispatch_command(&recall_req).unwrap();
    assert!(recall_res.get_ok());
    assert!(
        recall_res
            .get_blocks()
            .iter()
            .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::MetricGrid { .. }))
    );
    let has_matched_row: bool = recall_res.get_blocks().iter().any(|b: &DynamicUiBlock| {
        if let DynamicUiBlock::DataTable { rows, .. } = b {
            rows.len() == 1 && rows[0].iter().any(|cell: &String| cell.contains("clippy"))
        } else {
            false
        }
    });
    assert!(has_matched_row);
    let forget_req: PluginCommandRequest = PluginCommandRequest::new(
        "/forget".to_string(),
        "mem-1".to_string(),
        "/forget mem-1".to_string(),
    );
    let forget_res: PluginCommandResult = reg.dispatch_command(&forget_req).unwrap();
    assert!(forget_res.get_ok());
    let reloaded_after: MemoryPlugin = MemoryPlugin::with_storage_path(mem_file);
    assert_eq!(reloaded_after.get_store().get_entries().len(), 1);
    assert_eq!(
        reloaded_after.get_store().get_entries()[0].get_id(),
        "mem-2"
    );
    let mem_view_req: PluginCommandRequest =
        PluginCommandRequest::new("/memory".to_string(), String::new(), "/memory".to_string());
    let mem_view_res: PluginCommandResult = reg.dispatch_command(&mem_view_req).unwrap();
    assert!(mem_view_res.get_ok());
    assert_eq!(mem_view_res.focus_view_id_ref(), Some(VIEW_ID_MEMORY));
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn deepsearch_plugin_searches_deduplicates_ranks_and_emits_evidence_blocks() {
    let tmp: PathBuf = make_rich_tmp_dir("euv-plugins-deepsearch");
    let ws: PathBuf = tmp.join("ws");
    let src_dir: PathBuf = ws.join("src");
    let ignored_dir: PathBuf = ws.join("target");
    let _: Result<(), io::Error> = fs::create_dir_all(&src_dir);
    let _: Result<(), io::Error> = fs::create_dir_all(&ignored_dir);
    let _: Result<(), io::Error> = fs::write(
        src_dir.join("microkernel.rs"),
        "pub fn microkernel_registry_dispatch() {}\nlet note = \"microkernel registry\";\nlet note = \"microkernel registry\";\n",
    );
    let _: Result<(), io::Error> = fs::write(
        src_dir.join("notes.md"),
        "Architecture overview for microkernel registry routing.\n",
    );
    let _: Result<(), io::Error> = fs::write(
        ignored_dir.join("ignored.rs"),
        "pub fn microkernel_registry_ignored() {}\n",
    );
    let mut reg: PluginRegistry = create_rich_registry(&ws, &tmp);
    let ds_req: PluginCommandRequest = PluginCommandRequest::new(
        "/deepsearch".to_string(),
        "microkernel registry".to_string(),
        "/deepsearch microkernel registry".to_string(),
    );
    let ds_res: PluginCommandResult = reg.dispatch_command(&ds_req).unwrap();
    assert!(ds_res.get_ok());
    assert_eq!(ds_res.focus_view_id_ref(), Some(VIEW_ID_DEEPSEARCH));
    let has_callout: bool = ds_res
        .get_blocks()
        .iter()
        .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::Callout { .. }));
    assert!(has_callout);
    let mut table_rows: Vec<Vec<String>> = Vec::new();
    for block in ds_res.get_blocks().iter() {
        if let DynamicUiBlock::DataTable { rows, .. } = block {
            table_rows = rows.clone();
        }
    }
    assert_eq!(table_rows.len(), 3);
    assert!(
        table_rows
            .iter()
            .all(|row: &Vec<String>| !row[2].contains("ignored.rs"))
    );
    assert!(table_rows[0][2].contains("microkernel.rs:1"));
    let tool_req: PluginToolCallRequest = PluginToolCallRequest::new(
        "deepsearch_workspace".to_string(),
        r#"{"query":"microkernel registry","max_results":2}"#.to_string(),
    );
    let tool_res: PluginToolCallResult = reg.dispatch_tool_call(&tool_req).unwrap();
    assert!(tool_res.get_ok());
    let parsed_report: DeepSearchReport = from_str(tool_res.get_output()).unwrap();
    assert_eq!(parsed_report.get_files_scanned(), 2);
    assert_eq!(parsed_report.get_hits().len(), 2);
    assert!(
        tool_res
            .get_blocks()
            .iter()
            .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::DataTable { .. }))
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn replay_plugin_records_hooks_and_emits_metric_grid_and_execution_trace() {
    let tmp: PathBuf = make_rich_tmp_dir("euv-plugins-replay");
    let mut reg: PluginRegistry = create_rich_registry(&tmp, &tmp);
    let status_req: PluginCommandRequest =
        PluginCommandRequest::new("/status".to_string(), String::new(), "/status".to_string());
    let _: Option<PluginCommandResult> = reg.dispatch_command(&status_req);
    let tool_req: PluginToolCallRequest = PluginToolCallRequest::new(
        "memory_recall".to_string(),
        r#"{"query":"rust"}"#.to_string(),
    );
    let _: Option<PluginToolCallResult> = reg.dispatch_tool_call(&tool_req);
    let replay_req: PluginCommandRequest =
        PluginCommandRequest::new("/replay".to_string(), String::new(), "/replay".to_string());
    let replay_res: PluginCommandResult = reg.dispatch_command(&replay_req).unwrap();
    assert!(replay_res.get_ok());
    assert_eq!(replay_res.focus_view_id_ref(), Some(VIEW_ID_REPLAY));
    let has_metrics: bool = replay_res
        .get_blocks()
        .iter()
        .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::MetricGrid { .. }));
    assert!(has_metrics);
    let mut trace_len: usize = 0;
    for block in replay_res.get_blocks().iter() {
        if let DynamicUiBlock::ExecutionTrace { spans, .. } = block {
            trace_len = spans.len();
            for span in spans.iter() {
                assert!(span.get_offset_frac() >= 0.0 && span.get_offset_frac() <= 1.0);
                assert!(span.get_width_frac() > 0.0 && span.get_width_frac() <= 1.0);
            }
        }
    }
    assert!(trace_len >= 4);
    let add_eval_1: PluginCommandRequest = PluginCommandRequest::new(
        "/evals".to_string(),
        "add tool_accuracy 94.0 Verified recall and search precision".to_string(),
        "/evals add tool_accuracy 94.0 Verified recall and search precision".to_string(),
    );
    let eval_res_1: PluginCommandResult = reg.dispatch_command(&add_eval_1).unwrap();
    assert!(eval_res_1.get_ok());
    assert_eq!(eval_res_1.focus_view_id_ref(), Some(VIEW_ID_REPLAY));
    assert!(
        eval_res_1
            .get_blocks()
            .iter()
            .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::MetricGrid { .. }))
    );
    assert!(
        eval_res_1
            .get_blocks()
            .iter()
            .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::ExecutionTrace { .. }))
    );
    let eval_tool: PluginToolCallRequest = PluginToolCallRequest::new(
        "eval_record".to_string(),
        r#"{"suite":"safety_gate","score":88.0,"note":"Zero locked plugin bypasses"}"#.to_string(),
    );
    let eval_tool_res: PluginToolCallResult = reg.dispatch_tool_call(&eval_tool).unwrap();
    assert!(eval_tool_res.get_ok());
    let eval_list: PluginCommandRequest =
        PluginCommandRequest::new("/evals".to_string(), String::new(), "/evals".to_string());
    let eval_list_res: PluginCommandResult = reg.dispatch_command(&eval_list).unwrap();
    assert!(eval_list_res.get_ok());
    assert!(eval_list_res.get_markdown().contains("2 run(s)"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn voice_plugin_status_commands_toggle_and_tool_schemas_work_cleanly() {
    let tmp: PathBuf = make_rich_tmp_dir("euv-plugins-voice");
    let mut reg: PluginRegistry = create_rich_registry(&tmp, &tmp);
    assert!(reg.is_enabled(PLUGIN_ID_BUILTIN_VOICE));
    let tools: Vec<(String, PluginToolSpec)> = reg.active_tools();
    assert!(
        tools
            .iter()
            .any(|(_, t): &(String, PluginToolSpec)| t.get_name().as_str() == TOOL_TEXT_TO_SPEECH)
    );
    assert!(
        tools
            .iter()
            .any(|(_, t): &(String, PluginToolSpec)| t.get_name().as_str() == TOOL_SPEECH_TO_TEXT)
    );
    let voice_req: PluginCommandRequest =
        PluginCommandRequest::new(CMD_VOICE.to_string(), String::new(), CMD_VOICE.to_string());
    let voice_res: PluginCommandResult = reg.dispatch_command(&voice_req).unwrap();
    assert!(voice_res.get_ok());
    assert_eq!(voice_res.focus_view_id_ref(), Some(VIEW_ID_VOICE));
    assert!(
        voice_res
            .get_blocks()
            .iter()
            .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::MetricGrid { .. }))
    );
    let table_rows: usize = voice_res
        .get_blocks()
        .iter()
        .find_map(|b: &DynamicUiBlock| match b {
            DynamicUiBlock::DataTable { rows, .. } => Some(rows.len()),
            _ => None,
        })
        .unwrap_or(0);
    assert!(table_rows >= 9);
    let listen_req: PluginCommandRequest = PluginCommandRequest::new(
        CMD_LISTEN.to_string(),
        "status".to_string(),
        "/listen status".to_string(),
    );
    let listen_res: PluginCommandResult = reg.dispatch_command(&listen_req).unwrap();
    assert!(listen_res.get_ok());
    assert_eq!(listen_res.focus_view_id_ref(), Some(VIEW_ID_VOICE));
    let tts_missing: PluginToolCallRequest =
        PluginToolCallRequest::new(TOOL_TEXT_TO_SPEECH.to_string(), "{}".to_string());
    let tts_missing_res: PluginToolCallResult = reg.dispatch_tool_call(&tts_missing).unwrap();
    assert!(!tts_missing_res.get_ok());
    let stt_missing: PluginToolCallRequest = PluginToolCallRequest::new(
        TOOL_SPEECH_TO_TEXT.to_string(),
        r#"{"audio_path":"/nonexistent/euv_voice_missing.wav"}"#.to_string(),
    );
    let stt_missing_res: PluginToolCallResult = reg.dispatch_tool_call(&stt_missing).unwrap();
    assert!(!stt_missing_res.get_ok());
    assert!(reg.disable_plugin(PLUGIN_ID_BUILTIN_VOICE).is_err());
    assert!(reg.is_enabled(PLUGIN_ID_BUILTIN_VOICE));
    assert!(reg.find_enabled_view(VIEW_ID_VOICE).is_some());
    let skewed: Vec<DynamicTraceSpan> = build_execution_trace_spans(&[
        ReplaySpanRecord::new(
            "span-1".to_string(),
            "llm.turn".to_string(),
            "step-1".to_string(),
            "slow model".to_string(),
            10_000.0,
            true,
            1_000,
        ),
        ReplaySpanRecord::new(
            "span-2".to_string(),
            "tool.end".to_string(),
            "fast".to_string(),
            "quick tool".to_string(),
            1.0,
            true,
            11_000,
        ),
    ]);
    assert_eq!(skewed.len(), 2);
    for span in skewed.iter() {
        assert!(span.get_offset_frac().is_finite());
        assert!(span.get_width_frac().is_finite() && span.get_width_frac() > 0.0);
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn swarm_plugin_agent_commands_dynamic_tools_and_async_wait_work_cleanly() {
    let tmp: PathBuf = make_rich_tmp_dir("euv-plugins-swarm");
    let cfg_path: PathBuf = tmp.join("subagents.json");
    let exec: SharedToolExecutor = Arc::new(NoopExternalToolExecutor);
    let mut reg: PluginRegistry = PluginRegistry::create(
        tmp.clone(),
        PermissionMode::default(),
        tmp.join(PLUGINS_CONFIG_FILE_NAME),
        tmp.join(PLUGINS_DIR_NAME),
        exec,
    );
    reg.register_plugin(Box::new(SwarmPlugin::with_config_path(cfg_path.clone())))
        .unwrap();
    let tools: Vec<(String, PluginToolSpec)> = reg.active_tools();
    for expected_tool in [
        "subagent_list_profiles",
        "subagent_define",
        "subagent_spawn",
        "subagent_spawn_async",
        "subagent_wait",
        "subagent_status",
        "subagent_cancel",
        "subagent_message",
        "subagent_board_read",
    ] {
        assert!(
            tools
                .iter()
                .any(|(_, spec): &(String, PluginToolSpec)| spec.get_name() == expected_tool)
        );
    }
    let tpl_req: PluginCommandRequest = PluginCommandRequest::new(
        "/agent".to_string(),
        "template researcher".to_string(),
        "/agent template researcher".to_string(),
    );
    let tpl_res: PluginCommandResult = reg.dispatch_command(&tpl_req).unwrap();
    assert!(tpl_res.get_ok());
    assert_eq!(tpl_res.focus_view_id_ref(), Some(VIEW_ID_BUILTIN_SWARM));
    assert!(cfg_path.is_file());
    let add_req: PluginCommandRequest = PluginCommandRequest::new(
        "/agent".to_string(),
        "add architect Architect Design clean boundaries".to_string(),
        "/agent add architect Architect Design clean boundaries".to_string(),
    );
    let add_res: PluginCommandResult = reg.dispatch_command(&add_req).unwrap();
    assert!(add_res.get_ok());
    let list_req: PluginCommandRequest = PluginCommandRequest::new(
        "/agent".to_string(),
        "list".to_string(),
        "/agent list".to_string(),
    );
    let list_res: PluginCommandResult = reg.dispatch_command(&list_req).unwrap();
    assert!(list_res.get_ok());
    assert!(list_res.get_markdown().contains("2 configured"));
    let collab_req: PluginCommandRequest = PluginCommandRequest::new(
        "/agent".to_string(),
        "collab architect,researcher Audit multi-agent board".to_string(),
        "/agent collab architect,researcher Audit multi-agent board".to_string(),
    );
    let collab_res: PluginCommandResult = reg.dispatch_command(&collab_req).unwrap();
    assert!(collab_res.get_ok());
    assert_eq!(collab_res.focus_view_id_ref(), None);
    let def_tool: PluginToolCallRequest = PluginToolCallRequest::new(
        "subagent_define".to_string(),
        r#"{"name":"auditor","role":"Reviewer","read_only":true,"workspace_mode":"inherit","system_prompt":"Audit carefully."}"#.to_string(),
    );
    let def_res: PluginToolCallResult = reg.dispatch_tool_call(&def_tool).unwrap();
    assert!(def_res.get_ok());
    let def_prof: SubAgentProfile = from_str(def_res.get_output()).unwrap();
    assert_eq!(def_prof.get_name(), "auditor");
    assert!(def_prof.get_read_only());
    let mut spawn_async_tool: PluginToolCallRequest = PluginToolCallRequest::new(
        "subagent_spawn_async".to_string(),
        r#"{"name":"auditor","brief":"Verify sub-agent isolation"}"#.to_string(),
    );
    let _: &mut PluginToolCallRequest =
        spawn_async_tool.set_caller_thread_id(Some("thread-parent-42".to_string()));
    let spawn_async_res: PluginToolCallResult = reg.dispatch_tool_call(&spawn_async_tool).unwrap();
    assert!(spawn_async_res.get_ok());
    let task_rec: AsyncSubAgentTaskRecord = from_str(spawn_async_res.get_output()).unwrap();
    assert_eq!(
        task_rec.try_get_parent_thread_id(),
        Some("thread-parent-42")
    );
    assert_eq!(task_rec.get_thread_id(), "thread-parent-42");
    let wait_tool: PluginToolCallRequest = PluginToolCallRequest::new(
        "subagent_wait".to_string(),
        format!(
            r#"{{"task_ids":["{}"],"mode":"all","timeout_ms":5000}}"#,
            task_rec.get_task_id()
        ),
    );
    let wait_res: PluginToolCallResult = reg.dispatch_tool_call(&wait_tool).unwrap();
    assert!(wait_res.get_ok());
    let wait_out: AsyncSubAgentWaitResult = from_str(wait_res.get_output()).unwrap();
    assert!(!wait_out.get_timed_out());
    assert_eq!(wait_out.get_completed().len(), 1);
    assert_eq!(
        wait_out.get_completed()[0].get_state(),
        AsyncSubAgentTaskState::Completed
    );
    let msg_tool: PluginToolCallRequest = PluginToolCallRequest::new(
        "subagent_message".to_string(),
        r#"{"from":"architect","to":"auditor","text":"Please inspect handoff"}"#.to_string(),
    );
    let msg_res: PluginToolCallResult = reg.dispatch_tool_call(&msg_tool).unwrap();
    assert!(msg_res.get_ok());
    let read_tool: PluginToolCallRequest = PluginToolCallRequest::new(
        "subagent_board_read".to_string(),
        r#"{"since_seq":0,"limit":20}"#.to_string(),
    );
    let read_res: PluginToolCallResult = reg.dispatch_tool_call(&read_tool).unwrap();
    assert!(read_res.get_ok());
    let board_msgs: Vec<SwarmBoardMessage> = from_str(read_res.get_output()).unwrap();
    assert!(
        board_msgs
            .iter()
            .any(|m: &SwarmBoardMessage| m.get_sender() == "architect"
                && m.get_mentions().iter().any(|t: &String| t == "auditor"))
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn computer_use_plugin_accessibility_tools_commands_permissions_and_toggle_work() {
    let tmp: PathBuf = make_rich_tmp_dir("euv-plugins-computer-use");
    let mut reg: PluginRegistry = create_rich_registry(&tmp, &tmp);
    assert!(reg.is_enabled(PLUGIN_ID_BUILTIN_COMPUTER_USE));
    let tools: Vec<(String, PluginToolSpec)> = reg.active_tools();
    for expected in [
        TOOL_COMPUTER_USE_LIST_APPS,
        TOOL_COMPUTER_USE_INSPECT_TREE,
        TOOL_COMPUTER_USE_FIND_ELEMENTS,
        TOOL_COMPUTER_USE_ACT,
    ] {
        assert!(
            tools
                .iter()
                .any(|(_, t): &(String, PluginToolSpec)| t.get_name().as_str() == expected)
        );
    }
    assert_eq!(
        ComputerUseActionKind::parse("press"),
        Some(ComputerUseActionKind::Press)
    );
    assert_eq!(
        ComputerUseActionKind::parse("CLICK"),
        Some(ComputerUseActionKind::Press)
    );
    assert_eq!(
        ComputerUseActionKind::parse("focus"),
        Some(ComputerUseActionKind::Focus)
    );
    assert_eq!(
        ComputerUseActionKind::parse("blur"),
        Some(ComputerUseActionKind::Blur)
    );
    assert_eq!(
        ComputerUseActionKind::parse("toggle"),
        Some(ComputerUseActionKind::Toggle)
    );
    assert_eq!(
        ComputerUseActionKind::parse("select"),
        Some(ComputerUseActionKind::Select)
    );
    assert_eq!(
        ComputerUseActionKind::parse("expand"),
        Some(ComputerUseActionKind::Expand)
    );
    assert_eq!(
        ComputerUseActionKind::parse("collapse"),
        Some(ComputerUseActionKind::Collapse)
    );
    assert_eq!(
        ComputerUseActionKind::parse("show_menu"),
        Some(ComputerUseActionKind::ShowMenu)
    );
    assert_eq!(
        ComputerUseActionKind::parse("increment"),
        Some(ComputerUseActionKind::Increment)
    );
    assert_eq!(
        ComputerUseActionKind::parse("decrement"),
        Some(ComputerUseActionKind::Decrement)
    );
    assert_eq!(
        ComputerUseActionKind::parse("scroll_into_view"),
        Some(ComputerUseActionKind::ScrollIntoView)
    );
    assert_eq!(
        ComputerUseActionKind::parse("activate"),
        Some(ComputerUseActionKind::Activate)
    );
    assert_eq!(
        ComputerUseActionKind::parse("set-value"),
        Some(ComputerUseActionKind::SetValue)
    );
    assert_eq!(
        ComputerUseActionKind::parse("type_text"),
        Some(ComputerUseActionKind::TypeText)
    );
    assert_eq!(ComputerUseActionKind::parse("unknown_verb"), None);
    assert!(!ComputerUsePlugin::backend_label().is_empty());

    let apps_report: ComputerUseReport = ComputerUseReport::new(
        true,
        ComputerUsePlugin::backend_label().to_string(),
        String::new(),
        "ok".to_string(),
        vec![
            ComputerUseAppInfo::new("Safari".to_string(), Some(42), 2),
            ComputerUseAppInfo::new("Finder".to_string(), None, 1),
        ],
        Vec::new(),
        false,
    );
    let app_blocks: Vec<DynamicUiBlock> = build_computer_use_blocks(&apps_report);
    assert_eq!(app_blocks.len(), 3);
    let nodes_report: ComputerUseReport = ComputerUseReport::new(
        true,
        ComputerUsePlugin::backend_label().to_string(),
        "Safari".to_string(),
        "captured".to_string(),
        Vec::new(),
        vec![
            ComputerUseNodeInfo::new(
                0,
                "Button".to_string(),
                "Submit".to_string(),
                String::new(),
                vec!["press".to_string()],
                vec!["enabled".to_string()],
            ),
            ComputerUseNodeInfo::new(
                1,
                "TextField".to_string(),
                "Search".to_string(),
                "hello".to_string(),
                Vec::new(),
                Vec::new(),
            ),
            ComputerUseNodeInfo::new(
                2,
                "Group".to_string(),
                "Empty".to_string(),
                String::new(),
                Vec::new(),
                Vec::new(),
            ),
        ],
        false,
    );
    let node_blocks: Vec<DynamicUiBlock> = build_computer_use_blocks(&nodes_report);
    assert_eq!(node_blocks.len(), 3);

    let empty_sel_act: ComputerUseReport = ComputerUsePlugin::execute_accessibility_action(
        Some("Finder"),
        None,
        "   ",
        ComputerUseActionKind::Press,
        None,
        PermissionMode::Yolo,
    );
    assert!(!empty_sel_act.get_ok());

    let tree_cmd_req: PluginCommandRequest = PluginCommandRequest::new(
        CMD_COMPUTER_USE.to_string(),
        "tree __nonexistent_euv_app__ | 3".to_string(),
        "/computer tree __nonexistent_euv_app__ | 3".to_string(),
    );
    let _: PluginCommandResult = reg.dispatch_command(&tree_cmd_req).unwrap();

    let find_cmd_req: PluginCommandRequest = PluginCommandRequest::new(
        CMD_COMPUTER_USE.to_string(),
        "find __nonexistent_euv_app__ | button".to_string(),
        "/computer find __nonexistent_euv_app__ | button".to_string(),
    );
    let _: PluginCommandResult = reg.dispatch_command(&find_cmd_req).unwrap();

    let direct_app_req: PluginCommandRequest = PluginCommandRequest::new(
        CMD_COMPUTER_USE.to_string(),
        "__nonexistent_euv_app__".to_string(),
        "/computer __nonexistent_euv_app__".to_string(),
    );
    let _: PluginCommandResult = reg.dispatch_command(&direct_app_req).unwrap();

    let inspect_tool_req: PluginToolCallRequest = PluginToolCallRequest::new(
        TOOL_COMPUTER_USE_INSPECT_TREE.to_string(),
        r#"{"app_name":"__nonexistent_euv_app__","max_depth":4,"max_nodes":20}"#.to_string(),
    );
    let _: PluginToolCallResult = reg.dispatch_tool_call(&inspect_tool_req).unwrap();

    let find_tool_req: PluginToolCallRequest = PluginToolCallRequest::new(
        TOOL_COMPUTER_USE_FIND_ELEMENTS.to_string(),
        r#"{"app_name":"__nonexistent_euv_app__","selector":"button","limit":5}"#.to_string(),
    );
    let _: PluginToolCallResult = reg.dispatch_tool_call(&find_tool_req).unwrap();

    let act_missing_action: PluginToolCallRequest = PluginToolCallRequest::new(
        TOOL_COMPUTER_USE_ACT.to_string(),
        r#"{"selector":"button"}"#.to_string(),
    );
    let act_missing_action_res: PluginToolCallResult =
        reg.dispatch_tool_call(&act_missing_action).unwrap();
    assert!(!act_missing_action_res.get_ok());

    let apps_req: PluginCommandRequest = PluginCommandRequest::new(
        CMD_COMPUTER_USE.to_string(),
        "apps".to_string(),
        "/computer apps".to_string(),
    );
    let apps_res: PluginCommandResult = reg.dispatch_command(&apps_req).unwrap();
    assert_eq!(apps_res.focus_view_id_ref(), Some(VIEW_ID_COMPUTER_USE));
    assert!(
        apps_res
            .get_blocks()
            .iter()
            .any(|b: &DynamicUiBlock| matches!(b, DynamicUiBlock::MetricGrid { .. }))
    );

    let act_usage_req: PluginCommandRequest = PluginCommandRequest::new(
        CMD_A11Y_ALIAS.to_string(),
        "act incomplete".to_string(),
        "/a11y act incomplete".to_string(),
    );
    let act_usage_res: PluginCommandResult = reg.dispatch_command(&act_usage_req).unwrap();
    assert!(!act_usage_res.get_ok());

    let act_unknown_req: PluginCommandRequest = PluginCommandRequest::new(
        CMD_CU_ALIAS.to_string(),
        "act Finder | button | teleport".to_string(),
        "/cu act Finder | button | teleport".to_string(),
    );
    let act_unknown_res: PluginCommandResult = reg.dispatch_command(&act_unknown_req).unwrap();
    assert!(!act_unknown_res.get_ok());

    let read_only_res: ComputerUseReport = ComputerUsePlugin::execute_accessibility_action(
        Some("Finder"),
        None,
        "button",
        ComputerUseActionKind::Press,
        None,
        PermissionMode::PlanReadOnly,
    );
    assert!(!read_only_res.get_ok());
    assert!(read_only_res.get_summary().contains("PlanReadOnly"));

    let empty_sel_find: ComputerUseReport = find_accessibility_elements(None, None, "   ", 10);
    assert!(!empty_sel_find.get_ok());

    let find_missing: PluginToolCallRequest = PluginToolCallRequest::new(
        TOOL_COMPUTER_USE_FIND_ELEMENTS.to_string(),
        "{}".to_string(),
    );
    let find_missing_res: PluginToolCallResult = reg.dispatch_tool_call(&find_missing).unwrap();
    assert!(!find_missing_res.get_ok());

    let act_missing_sel: PluginToolCallRequest =
        PluginToolCallRequest::new(TOOL_COMPUTER_USE_ACT.to_string(), "{}".to_string());
    let act_missing_sel_res: PluginToolCallResult =
        reg.dispatch_tool_call(&act_missing_sel).unwrap();
    assert!(!act_missing_sel_res.get_ok());

    let act_bad_verb: PluginToolCallRequest = PluginToolCallRequest::new(
        TOOL_COMPUTER_USE_ACT.to_string(),
        r#"{"selector":"button","action":"invalid"}"#.to_string(),
    );
    let act_bad_verb_res: PluginToolCallResult = reg.dispatch_tool_call(&act_bad_verb).unwrap();
    assert!(!act_bad_verb_res.get_ok());

    let list_tool_req: PluginToolCallRequest =
        PluginToolCallRequest::new(TOOL_COMPUTER_USE_LIST_APPS.to_string(), "{}".to_string());
    let list_tool_res: PluginToolCallResult = reg.dispatch_tool_call(&list_tool_req).unwrap();
    let parsed_report: ComputerUseReport = from_str(list_tool_res.get_output()).unwrap();
    assert_eq!(parsed_report.get_backend(), computer_use_backend_label());

    reg.disable_plugin(PLUGIN_ID_BUILTIN_COMPUTER_USE).unwrap();
    assert!(!reg.is_enabled(PLUGIN_ID_BUILTIN_COMPUTER_USE));
    assert!(reg.find_enabled_view(VIEW_ID_COMPUTER_USE).is_none());
    reg.enable_plugin(PLUGIN_ID_BUILTIN_COMPUTER_USE).unwrap();
    assert!(reg.is_enabled(PLUGIN_ID_BUILTIN_COMPUTER_USE));
    assert!(reg.find_enabled_view(VIEW_ID_COMPUTER_USE).is_some());

    let long_field: String = "x".repeat(MAX_CU_FIELD_CHARS + 16);
    let truncated_field: String = truncate_cu_field(long_field.as_str());
    assert!(truncated_field.ends_with(CU_ELLIPSIS));
    assert_eq!(truncate_cu_field("  short  "), "short");

    let node_val: ComputerUseNodeInfo = summarize_element_fields(
        1,
        "TextField".to_string(),
        (Some("Search"), None),
        (Some("query"), None),
        &["focus".to_string()],
        "focused",
    );
    let node_act: ComputerUseNodeInfo = summarize_element_fields(
        2,
        "Button".to_string(),
        (None, Some("Submit")),
        (None, None),
        &["press".to_string(), "focus".to_string()],
        "",
    );
    let node_empty: ComputerUseNodeInfo = summarize_element_fields(
        3,
        "Group".to_string(),
        (None, None),
        (None, Some("hint")),
        &[],
        "visible",
    );
    assert_eq!(node_val.get_name(), "Search");
    assert_eq!(node_act.get_name(), "Submit");
    assert_eq!(node_empty.get_value(), "hint");
    assert!(node_act.get_states().is_empty());

    let ok_apps_fin: ComputerUseReport = finalize_apps_list_result(
        computer_use_backend_label().to_string(),
        Ok(vec![ComputerUseAppInfo::new(
            "Finder".to_string(),
            Some(1),
            1,
        )]),
    );
    assert!(ok_apps_fin.get_ok());
    let err_apps_fin: ComputerUseReport = finalize_apps_list_result(
        computer_use_backend_label().to_string(),
        Err("denied".to_string()),
    );
    assert!(!err_apps_fin.get_ok());
    let ok_cap_fin: ComputerUseReport = finalize_capture_result(
        computer_use_backend_label().to_string(),
        "Finder".to_string(),
        4,
        Ok((vec![node_val.clone()], false)),
    );
    assert!(ok_cap_fin.get_ok());
    let err_cap_fin: ComputerUseReport = finalize_capture_result(
        computer_use_backend_label().to_string(),
        "Finder".to_string(),
        4,
        Err("timeout".to_string()),
    );
    assert!(!err_cap_fin.get_ok());
    let ok_find_fin: ComputerUseReport = finalize_find_result(
        computer_use_backend_label().to_string(),
        "Finder".to_string(),
        "button",
        10,
        Ok((1, vec![node_val.clone()])),
    );
    assert!(ok_find_fin.get_ok());
    let err_find_fin: ComputerUseReport = finalize_find_result(
        computer_use_backend_label().to_string(),
        "Finder".to_string(),
        "button",
        10,
        Err("bad selector".to_string()),
    );
    assert!(!err_find_fin.get_ok());

    let apps_rep: ComputerUseReport = format_apps_report(
        computer_use_backend_label().to_string(),
        vec![
            ComputerUseAppInfo::new("Finder".to_string(), Some(123), 2),
            ComputerUseAppInfo::new("Notes".to_string(), None, 0),
        ],
    );
    assert!(apps_rep.get_ok());
    let app_blocks: Vec<DynamicUiBlock> = build_computer_use_blocks(&apps_rep);
    assert_eq!(app_blocks.len(), 3);

    let cap_rep: ComputerUseReport = format_capture_report(
        computer_use_backend_label().to_string(),
        "Finder".to_string(),
        4,
        vec![node_val.clone(), node_act.clone(), node_empty],
        true,
    );
    assert!(cap_rep.get_truncated());
    let cap_blocks: Vec<DynamicUiBlock> = build_computer_use_blocks(&cap_rep);
    assert_eq!(cap_blocks.len(), 3);

    let find_rep: ComputerUseReport = format_find_report(
        computer_use_backend_label().to_string(),
        "Finder".to_string(),
        "button",
        5,
        vec![node_act],
        true,
    );
    assert!(find_rep.get_summary().contains("Matched 5 element(s)"));

    let ok_act: ComputerUseReport = format_action_report(
        computer_use_backend_label().to_string(),
        "Finder".to_string(),
        "button",
        ComputerUseActionKind::Press,
        Ok(()),
    );
    assert!(ok_act.get_ok());
    let err_act: ComputerUseReport = format_action_report(
        computer_use_backend_label().to_string(),
        "Finder".to_string(),
        "button",
        ComputerUseActionKind::SetValue,
        Err("not found".to_string()),
    );
    assert!(!err_act.get_ok());

    let fg_tree: ComputerUseReport =
        ComputerUsePlugin::inspect_accessibility_tree(None, None, 2, 10);
    assert_eq!(fg_tree.get_backend(), computer_use_backend_label());
    let miss_pid_tree: ComputerUseReport =
        ComputerUsePlugin::inspect_accessibility_tree(None, Some(u32::MAX), 2, 10);
    assert!(!miss_pid_tree.get_ok());
    let miss_name_find: ComputerUseReport = ComputerUsePlugin::find_accessibility_elements(
        Some("__euv_nonexistent_app__"),
        None,
        "button",
        5,
    );
    assert!(!miss_name_find.get_ok());
    let miss_empty_act: ComputerUseReport = ComputerUsePlugin::execute_accessibility_action(
        Some("__euv_nonexistent_app__"),
        None,
        "   ",
        ComputerUseActionKind::Focus,
        None,
        PermissionMode::AutoSafe,
    );
    assert!(!miss_empty_act.get_ok());
    let miss_name_act: ComputerUseReport = ComputerUsePlugin::execute_accessibility_action(
        Some("__euv_nonexistent_app__"),
        None,
        "button",
        ComputerUseActionKind::TypeText,
        Some("hi"),
        PermissionMode::AutoSafe,
    );
    assert!(!miss_name_act.get_ok());
    for kind in [
        ComputerUseActionKind::Press,
        ComputerUseActionKind::Focus,
        ComputerUseActionKind::Blur,
        ComputerUseActionKind::Toggle,
        ComputerUseActionKind::Select,
        ComputerUseActionKind::Expand,
        ComputerUseActionKind::Collapse,
        ComputerUseActionKind::ShowMenu,
        ComputerUseActionKind::Increment,
        ComputerUseActionKind::Decrement,
        ComputerUseActionKind::ScrollIntoView,
        ComputerUseActionKind::Activate,
        ComputerUseActionKind::SetValue,
        ComputerUseActionKind::TypeText,
    ] {
        let mut seen: Option<(ComputerUseActionKind, Option<String>)> = None;
        let res: Result<(), String> = dispatch_computer_use_action_with(
            kind,
            Some("payload"),
            |k: ComputerUseActionKind, v: Option<&str>| {
                seen = Some((k, v.map(str::to_string)));
                Ok(())
            },
        );
        assert!(res.is_ok());
        assert_eq!(
            seen.as_ref()
                .map(|x: &(ComputerUseActionKind, Option<String>)| x.0),
            Some(kind)
        );
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
#[test]
fn computer_use_formats_typed_xa11y_errors_and_executes_without_registry_lock() {
    let a11y_err: xa11y::Error = xa11y::Error::PermissionDenied {
        instructions: "Enable Accessibility".to_string(),
    };
    let a11y_msg: String = ComputerUsePlugin::format_xa11y_error("ctx", &a11y_err);
    assert!(a11y_msg.starts_with("ctx: "));
    assert!(a11y_msg.contains("Accessibility"));
    let screen_err: xa11y::Error = xa11y::Error::PermissionDenied {
        instructions: "Enable Screen Recording in settings".to_string(),
    };
    let screen_msg: String = ComputerUsePlugin::format_xa11y_error("ctx", &screen_err);
    assert!(screen_msg.contains("Screen Recording"));
    let disabled_err: xa11y::Error = xa11y::Error::AccessibilityNotEnabled {
        app: "DemoApp".to_string(),
        instructions: "pass flag".to_string(),
    };
    let disabled_msg: String = ComputerUsePlugin::format_xa11y_error("ctx", &disabled_err);
    assert!(disabled_msg.contains("DemoApp"));
    assert!(disabled_msg.contains("AXManualAccessibility"));
    let other_msg: String =
        ComputerUsePlugin::format_xa11y_error("ctx", &xa11y::Error::NoElementBounds);
    assert!(other_msg.starts_with("ctx: "));
    let unknown_req: PluginCommandRequest =
        PluginCommandRequest::new("/other".to_string(), String::new(), "/other".to_string());
    assert!(ComputerUsePlugin::execute_command(&unknown_req, PermissionMode::AutoSafe).is_none());
    let bad_act: PluginCommandRequest = PluginCommandRequest::new(
        "/computer".to_string(),
        "act Finder".to_string(),
        "/computer act Finder".to_string(),
    );
    let bad_res: PluginCommandResult =
        ComputerUsePlugin::execute_command(&bad_act, PermissionMode::AutoSafe).unwrap();
    assert!(!bad_res.get_ok());
    let bad_verb: PluginCommandRequest = PluginCommandRequest::new(
        "/computer".to_string(),
        "act Finder | button | teleport".to_string(),
        "/computer act Finder | button | teleport".to_string(),
    );
    let verb_res: PluginCommandResult =
        ComputerUsePlugin::execute_command(&bad_verb, PermissionMode::AutoSafe).unwrap();
    assert!(!verb_res.get_ok());
}

#[test]
fn computer_use_snapshot_cache_diff_compact_tree_zoom_safety_and_batch_work() {
    let tmp: PathBuf = make_rich_tmp_dir("euv-plugins-cu-p1");
    let mut plugin: ComputerUsePlugin = ComputerUsePlugin::create();
    let tools: &[PluginToolSpec] = plugin.manifest().get_tools();
    assert!(
        tools
            .iter()
            .any(|t: &PluginToolSpec| t.get_name() == TOOL_COMPUTER_USE_BATCH)
    );
    assert!(
        tools
            .iter()
            .any(|t: &PluginToolSpec| t.get_name() == TOOL_COMPUTER_USE_ZOOM)
    );
    for (kind, wire) in [
        (ComputerUseActionKind::Press, "press"),
        (ComputerUseActionKind::Focus, "focus"),
        (ComputerUseActionKind::Blur, "blur"),
        (ComputerUseActionKind::Toggle, "toggle"),
        (ComputerUseActionKind::Select, "select"),
        (ComputerUseActionKind::Expand, "expand"),
        (ComputerUseActionKind::Collapse, "collapse"),
        (ComputerUseActionKind::ShowMenu, "show_menu"),
        (ComputerUseActionKind::Increment, "increment"),
        (ComputerUseActionKind::Decrement, "decrement"),
        (ComputerUseActionKind::ScrollIntoView, "scroll_into_view"),
        (ComputerUseActionKind::Activate, "activate"),
        (ComputerUseActionKind::SetValue, "set_value"),
        (ComputerUseActionKind::TypeText, "type_text"),
    ] {
        assert_eq!(kind.as_str(), wire);
    }
    let long_val: String = format!("line1\n{}", "x".repeat(MAX_CU_COMPACT_VALUE_CHARS + 10));
    let initial_nodes: Vec<ComputerUseNodeInfo> = vec![
        ComputerUseNodeInfo::new(
            0,
            "Button".to_string(),
            "Save's Draft".to_string(),
            String::new(),
            vec!["press".to_string()],
            vec!["ENABLED | FOCUSED".to_string()],
        ),
        ComputerUseNodeInfo::new(
            1,
            "text_field".to_string(),
            "Notes".to_string(),
            long_val,
            Vec::new(),
            vec!["required".to_string(), "visible".to_string()],
        ),
        ComputerUseNodeInfo::new(
            1,
            "button".to_string(),
            String::new(),
            String::new(),
            Vec::new(),
            vec!["disabled".to_string()],
        ),
        ComputerUseNodeInfo::new(
            1,
            "button".to_string(),
            String::new(),
            String::new(),
            Vec::new(),
            Vec::new(),
        ),
    ];
    let mut cache: ComputerUseSnapshotCache = ComputerUseSnapshotCache::with_capacity(2);
    let (compact_1, diff_1): (Vec<ComputerUseCompactNode>, ComputerUseSemanticDiff) =
        cache.update_and_diff(42, "Editor", &initial_nodes, DEFAULT_CU_DIFF_MAX_LINES);
    assert_eq!(compact_1.len(), 4);
    assert_eq!(compact_1[0].get_ref_id(), "e1");
    assert_eq!(compact_1[0].get_states(), &vec!["focused".to_string()]);
    assert_eq!(compact_1[1].get_states(), &vec!["required".to_string()]);
    assert!(!compact_1[1].get_value().contains('\n'));
    assert!(compact_1[1].get_value().ends_with("..."));
    assert_eq!(compact_1[2].get_ref_id(), "e3");
    assert_eq!(compact_1[3].get_ref_id(), "e4");
    assert_ne!(
        compact_1[2].get_fingerprint(),
        compact_1[3].get_fingerprint()
    );
    assert!(diff_1.get_entries().is_empty());
    assert_eq!(
        cache.resolve_ref_selector(42, "editor", "e1"),
        Some("button[name=\"Save's Draft\"]".to_string())
    );
    assert_eq!(
        cache.resolve_ref_selector(42, "editor", "E3"),
        Some("button".to_string())
    );
    assert!(cache.resolve_ref_selector(42, "editor", "e99").is_none());
    assert!(cache.resolve_ref_selector(99, "editor", "e1").is_none());
    let (tree_text, tree_trunc, tree_rem): (String, bool, usize) =
        ComputerUseSnapshotCache::render_compact_tree(&compact_1, 2);
    assert!(tree_trunc);
    assert_eq!(tree_rem, 2);
    assert_eq!(tree_text.lines().count(), 2);
    assert!(tree_text.contains("e1 button \"Save's Draft\" [focused]"));
    let updated_nodes: Vec<ComputerUseNodeInfo> = vec![
        initial_nodes[0].clone(),
        ComputerUseNodeInfo::new(
            1,
            "text_field".to_string(),
            "Notes".to_string(),
            "Updated".to_string(),
            Vec::new(),
            vec!["required".to_string()],
        ),
        ComputerUseNodeInfo::new(
            1,
            "button".to_string(),
            "Close".to_string(),
            String::new(),
            Vec::new(),
            Vec::new(),
        ),
    ];
    let (compact_2, diff_2): (Vec<ComputerUseCompactNode>, ComputerUseSemanticDiff) =
        cache.update_and_diff(42, "editor", &updated_nodes, 2);
    assert_eq!(compact_2[0].get_ref_id(), "e1");
    assert_eq!(compact_2[1].get_ref_id(), "e2");
    assert_eq!(compact_2[2].get_ref_id(), "e5");
    assert!(diff_2.get_truncated());
    assert_eq!(diff_2.get_remaining_count(), 2);
    assert!(diff_2.get_text().contains("- "));
    let (_, _): (Vec<ComputerUseCompactNode>, ComputerUseSemanticDiff) =
        cache.update_and_diff(43, "Browser", &[], DEFAULT_CU_DIFF_MAX_LINES);
    let (_, _): (Vec<ComputerUseCompactNode>, ComputerUseSemanticDiff) =
        cache.update_and_diff(44, "Terminal", &[], DEFAULT_CU_DIFF_MAX_LINES);
    assert_eq!(cache.get_entries().len(), 2);
    assert!(cache.resolve_ref_selector(42, "editor", "e1").is_none());
    let auth_node: ComputerUseNodeInfo = ComputerUseNodeInfo::new(
        1,
        "text_field".to_string(),
        "PIN".to_string(),
        String::new(),
        Vec::new(),
        vec!["password".to_string()],
    );
    let auth_esc: ComputerUseEscalation = ComputerUsePlugin::classify_safety_boundary(
        "text_field[name='PIN']",
        ComputerUseActionKind::TypeText,
        Some(&auth_node),
    )
    .expect("password field escalates");
    assert_eq!(
        auth_esc.get_boundary(),
        ComputerUseSafetyBoundary::Authentication
    );
    assert_eq!(auth_esc.get_status(), CU_STATUS_REQUIRES_CONFIRMATION);
    let pay_esc: ComputerUseEscalation = ComputerUsePlugin::classify_safety_boundary(
        "button[name='Proceed to Checkout']",
        ComputerUseActionKind::Press,
        None,
    )
    .expect("checkout escalates");
    assert_eq!(pay_esc.get_boundary(), ComputerUseSafetyBoundary::Payment);
    let del_esc: ComputerUseEscalation = ComputerUsePlugin::classify_safety_boundary(
        "button[name='Delete Account']",
        ComputerUseActionKind::Press,
        None,
    )
    .expect("delete escalates");
    assert_eq!(
        del_esc.get_boundary(),
        ComputerUseSafetyBoundary::IrreversibleAction
    );
    assert!(
        ComputerUsePlugin::classify_safety_boundary(
            "text_field[name='Password']",
            ComputerUseActionKind::Focus,
            None,
        )
        .is_none()
    );
    assert!(
        ComputerUsePlugin::classify_safety_boundary(
            "text_field[name='Submit query']",
            ComputerUseActionKind::TypeText,
            None,
        )
        .is_none()
    );
    assert!(
        ComputerUsePlugin::classify_safety_boundary(
            "button[name='Cancel']",
            ComputerUseActionKind::Press,
            None,
        )
        .is_none()
    );
    let (_, _): (Vec<ComputerUseCompactNode>, ComputerUseSemanticDiff) =
        plugin.get_mut_snapshot_cache().update_and_diff(
            7,
            "Demo",
            &[
                ComputerUseNodeInfo::new(
                    0,
                    "button".to_string(),
                    "Next".to_string(),
                    String::new(),
                    Vec::new(),
                    Vec::new(),
                ),
                auth_node,
            ],
            DEFAULT_CU_DIFF_MAX_LINES,
        );
    let empty_batch: ComputerUseBatchOutcome = plugin.execute_batch_with(
        (7, "Demo"),
        &[],
        PermissionMode::AutoSafe,
        |_: &str, _: ComputerUseActionKind, _: Option<&str>| Ok(()),
        || None,
    );
    assert!(!empty_batch.get_ok());
    assert_eq!(empty_batch.get_total_count(), 0);
    let ro_step: ComputerUseBatchStep = ComputerUseBatchStep::new(
        "button[name='Next']".to_string(),
        String::new(),
        ComputerUseActionKind::Press,
    );
    let ro_batch: ComputerUseBatchOutcome = plugin.execute_batch_with(
        (7, "Demo"),
        &[ro_step],
        PermissionMode::PlanReadOnly,
        |_: &str, _: ComputerUseActionKind, _: Option<&str>| Ok(()),
        || None,
    );
    assert!(!ro_batch.get_ok());
    assert_eq!(ro_batch.get_executed_count(), 0);
    assert_eq!(ro_batch.try_get_failed_index(), Some(0));
    let mut ran: Vec<String> = Vec::new();
    let ref_step: ComputerUseBatchStep = ComputerUseBatchStep::new(
        String::new(),
        "e1".to_string(),
        ComputerUseActionKind::Press,
    );
    let ok_batch: ComputerUseBatchOutcome = plugin.execute_batch_with(
        (7, "Demo"),
        &[ref_step],
        PermissionMode::AutoSafe,
        |sel: &str, _: ComputerUseActionKind, _: Option<&str>| {
            ran.push(sel.to_string());
            Ok(())
        },
        || {
            Some(vec![ComputerUseNodeInfo::new(
                0,
                "button".to_string(),
                "Next".to_string(),
                "done".to_string(),
                Vec::new(),
                Vec::new(),
            )])
        },
    );
    assert!(ok_batch.get_ok());
    assert_eq!(ok_batch.get_executed_count(), 1);
    assert_eq!(ran, vec!["button[name='Next']".to_string()]);
    assert!(ok_batch.get_diff_text().contains("~ e1"));
    assert!(ok_batch.try_get_failed_index().is_none());
    let mut stop_ran: Vec<String> = Vec::new();
    let stop_steps: Vec<ComputerUseBatchStep> = vec![
        ComputerUseBatchStep::new(
            "b1".to_string(),
            String::new(),
            ComputerUseActionKind::Press,
        ),
        ComputerUseBatchStep::new(
            "b2".to_string(),
            String::new(),
            ComputerUseActionKind::Press,
        ),
        ComputerUseBatchStep::new(
            "b3".to_string(),
            String::new(),
            ComputerUseActionKind::Press,
        ),
    ];
    let stop_batch: ComputerUseBatchOutcome = plugin.execute_batch_with(
        (7, "Demo"),
        &stop_steps,
        PermissionMode::AutoSafe,
        |sel: &str, _: ComputerUseActionKind, _: Option<&str>| {
            stop_ran.push(sel.to_string());
            if sel == "b2" {
                Err("boom".to_string())
            } else {
                Ok(())
            }
        },
        || None,
    );
    assert!(!stop_batch.get_ok());
    assert_eq!(stop_batch.get_executed_count(), 2);
    assert_eq!(stop_batch.try_get_failed_index(), Some(1));
    assert_eq!(stop_ran, vec!["b1".to_string(), "b2".to_string()]);
    let mut esc_ran: Vec<String> = Vec::new();
    let esc_steps: Vec<ComputerUseBatchStep> = vec![
        ComputerUseBatchStep::new(
            "b1".to_string(),
            String::new(),
            ComputerUseActionKind::Press,
        ),
        ComputerUseBatchStep::new(
            "button[name='Delete Account']".to_string(),
            String::new(),
            ComputerUseActionKind::Press,
        ),
        ComputerUseBatchStep::new(
            "b3".to_string(),
            String::new(),
            ComputerUseActionKind::Press,
        ),
    ];
    let esc_batch: ComputerUseBatchOutcome = plugin.execute_batch_with(
        (7, "Demo"),
        &esc_steps,
        PermissionMode::AutoSafe,
        |sel: &str, _: ComputerUseActionKind, _: Option<&str>| {
            esc_ran.push(sel.to_string());
            Ok(())
        },
        || None,
    );
    assert!(!esc_batch.get_ok());
    assert!(esc_batch.get_requires_confirmation());
    assert_eq!(esc_batch.get_executed_count(), 1);
    assert_eq!(esc_batch.try_get_failed_index(), Some(1));
    assert!(esc_batch.try_get_escalation().is_some());
    assert_eq!(esc_ran, vec!["b1".to_string()]);
    let mut confirmed_step: ComputerUseBatchStep = ComputerUseBatchStep::new(
        "button[name='Delete Account']".to_string(),
        String::new(),
        ComputerUseActionKind::Press,
    );
    let _: &mut ComputerUseBatchStep = confirmed_step
        .set_value(Some("ok".to_string()))
        .set_confirmed(true);
    let conf_batch: ComputerUseBatchOutcome = plugin.execute_batch_with(
        (7, "Demo"),
        &[confirmed_step],
        PermissionMode::AutoSafe,
        |_: &str, _: ComputerUseActionKind, _: Option<&str>| Ok(()),
        || None,
    );
    assert!(conf_batch.get_ok());
    let bad_ref_batch: ComputerUseBatchOutcome = plugin.execute_batch_with(
        (7, "Demo"),
        &[ComputerUseBatchStep::new(
            String::new(),
            "e404".to_string(),
            ComputerUseActionKind::Press,
        )],
        PermissionMode::AutoSafe,
        |_: &str, _: ComputerUseActionKind, _: Option<&str>| Ok(()),
        || None,
    );
    assert!(!bad_ref_batch.get_ok());
    let empty_sel_batch: ComputerUseBatchOutcome = plugin.execute_batch_with(
        (7, "Demo"),
        &[ComputerUseBatchStep::new(
            String::new(),
            String::new(),
            ComputerUseActionKind::Press,
        )],
        PermissionMode::AutoSafe,
        |_: &str, _: ComputerUseActionKind, _: Option<&str>| Ok(()),
        || None,
    );
    assert!(!empty_sel_batch.get_ok());
    assert!(ComputerUseZoomBounds::clamp((0, 0, 10, 10), (0, 100), 2).is_none());
    assert!(ComputerUseZoomBounds::clamp((0, 0, 10, 10), (100, 0), 2).is_none());
    let zb: ComputerUseZoomBounds =
        ComputerUseZoomBounds::clamp((10, 20, 50, 40), (200, 100), 2).expect("valid zoom bounds");
    assert_eq!(zb.get_output_width(), 100);
    assert_eq!(zb.get_output_height(), 80);
    assert_eq!(zb.map_point_to_source(5, 7), (12, 23));
    assert_eq!(zb.map_point_to_source(999, 999), (59, 59));
    let zb_max: ComputerUseZoomBounds =
        ComputerUseZoomBounds::clamp((u32::MAX, u32::MAX, u32::MAX, u32::MAX), (100, 80), 99)
            .expect("clamped overflow bounds");
    assert_eq!(zb_max.get_x(), 99);
    assert_eq!(zb_max.get_y(), 79);
    assert_eq!(zb_max.get_width(), 1);
    assert_eq!(zb_max.get_height(), 1);
    assert_eq!(zb_max.get_scale(), CU_ZOOM_MAX_SCALE);
    let zb_step: ComputerUseZoomBounds =
        ComputerUseZoomBounds::clamp((0, 0, 0, 0), (1500, 100), 4).expect("step down zoom");
    assert_eq!(zb_step.get_scale(), 1);
    let mut host: PluginHostContext = PluginHostContext::create(
        tmp.clone(),
        PermissionMode::AutoSafe,
        Arc::new(NoopExternalToolExecutor),
    );
    let zoom_req: PluginToolCallRequest = PluginToolCallRequest::new(
        TOOL_COMPUTER_ZOOM_ALIAS.to_string(),
        r#"{"x":10,"y":20,"width":40,"height":30,"frame_width":200,"frame_height":100,"scale":3}"#
            .to_string(),
    );
    let zoom_res: PluginToolCallResult = plugin.handle_tool_call(&zoom_req, &mut host).unwrap();
    assert!(zoom_res.get_ok());
    let parsed_zoom: ComputerUseZoomBounds = from_str(zoom_res.get_output()).unwrap();
    assert_eq!(parsed_zoom.get_scale(), 3);
    assert_eq!(parsed_zoom.get_output_width(), 120);
    let zoom_bad: PluginToolCallResult = plugin
        .handle_tool_call(
            &PluginToolCallRequest::new(
                TOOL_COMPUTER_USE_ZOOM.to_string(),
                r#"{"frame_width":0,"frame_height":100}"#.to_string(),
            ),
            &mut host,
        )
        .unwrap();
    assert!(!zoom_bad.get_ok());
    let zoom_bad_json: PluginToolCallResult = plugin
        .handle_tool_call(
            &PluginToolCallRequest::new(TOOL_COMPUTER_USE_ZOOM.to_string(), "{".to_string()),
            &mut host,
        )
        .unwrap();
    assert!(!zoom_bad_json.get_ok());
    let batch_esc_req: PluginToolCallRequest = PluginToolCallRequest::new(
        TOOL_COMPUTER_BATCH_ALIAS.to_string(),
        r#"{"steps":[{"selector":"button[name='Delete Account']","action":"press"}]}"#.to_string(),
    );
    let batch_esc_res: PluginToolCallResult =
        plugin.handle_tool_call(&batch_esc_req, &mut host).unwrap();
    assert!(!batch_esc_res.get_ok());
    let parsed_batch: ComputerUseBatchOutcome = from_str(batch_esc_res.get_output()).unwrap();
    assert!(parsed_batch.get_requires_confirmation());
    assert!(
        plugin
            .last_report_ref()
            .and_then(ComputerUseReport::try_get_escalation)
            .is_some()
    );
    for bad_args in [
        "{",
        "{}",
        r#"{"steps":[]}"#,
        r#"{"steps":[{}]}"#,
        r#"{"steps":[{"action":"nope"}]}"#,
    ] {
        let res: PluginToolCallResult = plugin
            .handle_tool_call(
                &PluginToolCallRequest::new(
                    TOOL_COMPUTER_USE_BATCH.to_string(),
                    bad_args.to_string(),
                ),
                &mut host,
            )
            .unwrap();
        assert!(!res.get_ok());
    }
    let act_esc_req: PluginToolCallRequest = PluginToolCallRequest::new(
        TOOL_COMPUTER_USE_ACT.to_string(),
        r#"{"selector":"button[name='Delete Account']","action":"press"}"#.to_string(),
    );
    let act_esc_res: PluginToolCallResult =
        plugin.handle_tool_call(&act_esc_req, &mut host).unwrap();
    assert!(!act_esc_res.get_ok());
    let parsed_act: ComputerUseReport = from_str(act_esc_res.get_output()).unwrap();
    assert!(parsed_act.get_requires_confirmation());
    assert_eq!(
        parsed_act.try_get_escalation().unwrap().get_boundary(),
        ComputerUseSafetyBoundary::IrreversibleAction
    );
    let (_, _): (Vec<ComputerUseCompactNode>, ComputerUseSemanticDiff) =
        plugin.get_mut_snapshot_cache().update_and_diff(
            77,
            "Vault",
            &[ComputerUseNodeInfo::new(
                0,
                "text_field".to_string(),
                "PIN".to_string(),
                String::new(),
                Vec::new(),
                vec!["password".to_string()],
            )],
            DEFAULT_CU_DIFF_MAX_LINES,
        );
    let act_ref_esc: PluginToolCallResult = plugin
        .handle_tool_call(
            &PluginToolCallRequest::new(
                TOOL_COMPUTER_USE_ACT.to_string(),
                r#"{"app_name":"Vault","pid":77,"ref":"e1","action":"type_text","value":"1234"}"#
                    .to_string(),
            ),
            &mut host,
        )
        .unwrap();
    assert!(!act_ref_esc.get_ok());
    let parsed_ref_act: ComputerUseReport = from_str(act_ref_esc.get_output()).unwrap();
    assert!(parsed_ref_act.get_requires_confirmation());
    assert_eq!(
        parsed_ref_act.try_get_escalation().unwrap().get_boundary(),
        ComputerUseSafetyBoundary::Authentication
    );
    let act_bad_ref: PluginToolCallResult = plugin
        .handle_tool_call(
            &PluginToolCallRequest::new(
                TOOL_COMPUTER_USE_ACT.to_string(),
                r#"{"ref":"e999","action":"press"}"#.to_string(),
            ),
            &mut host,
        )
        .unwrap();
    assert!(!act_bad_ref.get_ok());
    assert!(
        plugin
            .handle_tool_call(
                &PluginToolCallRequest::new("unrelated_tool".to_string(), "{}".to_string()),
                &mut host,
            )
            .is_none()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn deepsearch_incremental_cache_handles_add_update_delete_punctuation_and_batch() {
    let tmp: PathBuf = make_rich_tmp_dir("euv-plugins-deepsearch-cache");
    let ws: PathBuf = tmp.join("ws");
    let src_dir: PathBuf = ws.join("src");
    let _: Result<(), io::Error> = fs::create_dir_all(&src_dir);
    let alpha_path: PathBuf = src_dir.join("alpha.rs");
    let beta_path: PathBuf = src_dir.join("beta.rs");
    let delta_path: PathBuf = src_dir.join("delta.rs");
    let _: Result<(), io::Error> = fs::write(
        &alpha_path,
        "pub fn alpha_router() { let mut counter: u32 = 1; counter += 2; }\n",
    );
    let _: Result<(), io::Error> = fs::write(&beta_path, "pub fn beta_engine() {}\n");
    let mut plugin: DeepSearchPlugin = DeepSearchPlugin::create();
    let first: DeepSearchReport = plugin.run_workspace_deepsearch_cached(&ws, "alpha router", 8);
    assert_eq!(plugin.cached_file_count(), 2);
    assert_eq!(first.get_files_scanned(), 2);
    assert!(!first.get_hits().is_empty());
    assert_eq!(first.get_hits()[0].get_relative_path(), "src/alpha.rs");
    let cached_second: DeepSearchReport =
        plugin.run_workspace_deepsearch_cached(&ws, "beta engine", 8);
    assert_eq!(plugin.cached_file_count(), 2);
    assert_eq!(cached_second.get_files_scanned(), 2);
    assert!(!cached_second.get_hits().is_empty());
    assert_eq!(
        cached_second.get_hits()[0].get_relative_path(),
        "src/beta.rs"
    );
    let _: Result<(), io::Error> = fs::write(
        &beta_path,
        "pub fn beta_engine() {}\npub fn gamma_quantum_kernel() {}\n",
    );
    let _: Result<(), io::Error> = fs::write(&delta_path, "pub fn delta_bridge_service() {}\n");
    let updated: DeepSearchReport = plugin.run_workspace_deepsearch_cached(&ws, "gamma quantum", 8);
    assert_eq!(plugin.cached_file_count(), 3);
    assert_eq!(updated.get_files_scanned(), 3);
    assert!(!updated.get_hits().is_empty());
    assert_eq!(updated.get_hits()[0].get_relative_path(), "src/beta.rs");
    let _: Result<(), io::Error> = fs::remove_file(&delta_path);
    let after_delete: DeepSearchReport =
        plugin.run_workspace_deepsearch_cached(&ws, "delta bridge", 8);
    assert_eq!(plugin.cached_file_count(), 2);
    assert_eq!(after_delete.get_files_scanned(), 2);
    assert!(after_delete.get_hits().is_empty());
    let punct_fallback: DeepSearchReport = plugin.run_workspace_deepsearch_cached(&ws, "+=", 8);
    assert_eq!(punct_fallback.get_files_scanned(), 2);
    assert!(!punct_fallback.get_hits().is_empty());
    assert_eq!(
        punct_fallback.get_hits()[0].get_relative_path(),
        "src/alpha.rs"
    );
    let batch_queries: [&str; 4] = ["alpha router", "gamma quantum", "+=", ""];
    let (batch_reports, backend): (Vec<DeepSearchReport>, SparseBackendKind) =
        plugin.run_workspace_deepsearch_batch(&ws, &batch_queries, 5);
    assert_eq!(batch_reports.len(), 4);
    assert_eq!(
        batch_reports[0].get_hits()[0].get_relative_path(),
        "src/alpha.rs"
    );
    assert_eq!(
        batch_reports[1].get_hits()[0].get_relative_path(),
        "src/beta.rs"
    );
    assert_eq!(
        batch_reports[2].get_hits()[0].get_relative_path(),
        "src/alpha.rs"
    );
    assert!(batch_reports[3].get_hits().is_empty());
    assert!(matches!(
        backend,
        SparseBackendKind::CpuSingle | SparseBackendKind::CpuMulti | SparseBackendKind::Gpu
    ));
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn command_palette_plugin_matches_bilingual_cjk_and_english_queries() {
    let candidates: [(&str, &str, &str); 3] = [
        (
            "toggle_theme",
            "Toggle Light/Dark Theme",
            "switch light dark theme appearance mode",
        ),
        (
            "/remember",
            "/remember",
            "long-term memory remember recall preference fact playbook",
        ),
        (
            "/deepsearch",
            "/deepsearch",
            "deepsearch workspace code search evidence synthesis",
        ),
    ];
    let theme_hits: Vec<SparseSearchHit> =
        CommandPalettePlugin::match_natural_language_command("深色模式", &candidates, 3);
    assert!(!theme_hits.is_empty());
    assert_eq!(theme_hits[0].get_id(), "toggle_theme");
    let mem_hits: Vec<SparseSearchHit> =
        CommandPalettePlugin::match_natural_language_command("长期记忆", &candidates, 3);
    assert!(!mem_hits.is_empty());
    assert_eq!(mem_hits[0].get_id(), "/remember");
    let search_hits: Vec<SparseSearchHit> =
        CommandPalettePlugin::match_natural_language_command("代码搜索", &candidates, 3);
    assert!(!search_hits.is_empty());
    assert_eq!(search_hits[0].get_id(), "/deepsearch");
    assert!(CommandPalettePlugin::match_natural_language_command("", &candidates, 3).is_empty());
    assert!(
        CommandPalettePlugin::match_natural_language_command("theme", &candidates, 0).is_empty()
    );
}

#[test]
fn voice_plugin_error_and_usage_command_paths_emit_localized_callouts() {
    let tmp: PathBuf = make_rich_tmp_dir("euv-plugins-voice-errors");
    let engine: VoiceEngineHandle = VoiceEngineHandle::new(VoiceConfig::default(), tmp.clone());
    let mut plugin: VoicePlugin = VoicePlugin::with_engine(engine);
    let exec: SharedToolExecutor = Arc::new(NoopExternalToolExecutor);
    let mut host: PluginHostContext =
        PluginHostContext::create(tmp.clone(), PermissionMode::default(), exec);
    let speak_fail_req: PluginCommandRequest = PluginCommandRequest::new(
        "/speak".to_string(),
        "<think>hidden thoughts only</think>".to_string(),
        "/speak <think>hidden thoughts only</think>".to_string(),
    );
    let speak_fail: PluginCommandResult = plugin
        .handle_command(&speak_fail_req, &mut host)
        .expect("speak failure should emit callout");
    assert!(!speak_fail.get_ok());
    assert_eq!(speak_fail.focus_view_id_ref(), Some(VIEW_ID_VOICE));
    assert_eq!(
        speak_fail.i18n_key_ref(),
        Some(I18N_PLUGIN_REPLY_VOICE_TTS_FAILED)
    );
    let stt_empty_req: PluginCommandRequest =
        PluginCommandRequest::new("/stt".to_string(), String::new(), "/stt".to_string());
    let stt_empty: PluginCommandResult = plugin
        .handle_command(&stt_empty_req, &mut host)
        .expect("empty stt should emit usage");
    assert!(!stt_empty.get_ok());
    assert_eq!(stt_empty.i18n_key_ref(), Some(I18N_PLUGIN_REPLY_USAGE));
    let stt_fail_req: PluginCommandRequest = PluginCommandRequest::new(
        "/stt".to_string(),
        tmp.join("missing_audio_cov.wav").display().to_string(),
        "/stt missing".to_string(),
    );
    let stt_fail: PluginCommandResult = plugin
        .handle_command(&stt_fail_req, &mut host)
        .expect("missing audio stt should fail");
    assert!(!stt_fail.get_ok());
    assert_eq!(
        stt_fail.i18n_key_ref(),
        Some(I18N_PLUGIN_REPLY_VOICE_STT_FAILED)
    );
    let listen_stop_req: PluginCommandRequest = PluginCommandRequest::new(
        "/listen".to_string(),
        "stop".to_string(),
        "/listen stop".to_string(),
    );
    let listen_stop_fail: PluginCommandResult = plugin
        .handle_command(&listen_stop_req, &mut host)
        .expect("idle listen stop should fail");
    assert!(!listen_stop_fail.get_ok());
    assert_eq!(
        listen_stop_fail.i18n_key_ref(),
        Some(I18N_PLUGIN_REPLY_VOICE_LISTEN_STOP_FAILED)
    );
    let listen_start_req: PluginCommandRequest = PluginCommandRequest::new(
        "/listen".to_string(),
        "start".to_string(),
        "/listen start".to_string(),
    );
    let first_start: PluginCommandResult = plugin
        .handle_command(&listen_start_req, &mut host)
        .expect("listen start should respond");
    if first_start.get_ok() {
        let second_start: PluginCommandResult = plugin
            .handle_command(&listen_start_req, &mut host)
            .expect("duplicate listen start should fail");
        assert!(!second_start.get_ok());
        assert_eq!(
            second_start.i18n_key_ref(),
            Some(I18N_PLUGIN_REPLY_VOICE_LISTEN_START_FAILED)
        );
        let cancel_req: PluginCommandRequest = PluginCommandRequest::new(
            "/listen".to_string(),
            "cancel".to_string(),
            "/listen cancel".to_string(),
        );
        let cancel_res: PluginCommandResult = plugin
            .handle_command(&cancel_req, &mut host)
            .expect("listen cancel should respond");
        assert!(cancel_res.get_ok());
    } else {
        assert_eq!(
            first_start.i18n_key_ref(),
            Some(I18N_PLUGIN_REPLY_VOICE_LISTEN_START_FAILED)
        );
    }
    let listen_usage_req: PluginCommandRequest = PluginCommandRequest::new(
        "/listen".to_string(),
        "unknown_arg".to_string(),
        "/listen unknown_arg".to_string(),
    );
    let listen_usage: PluginCommandResult = plugin
        .handle_command(&listen_usage_req, &mut host)
        .expect("unknown listen subcommand should emit usage");
    assert!(!listen_usage.get_ok());
    assert_eq!(listen_usage.i18n_key_ref(), Some(I18N_PLUGIN_REPLY_USAGE));
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn swarm_plugin_tasks_cancel_unknown_and_inline_swarm_commands_emit_i18n_callouts() {
    let tmp: PathBuf = make_rich_tmp_dir("euv-plugins-swarm-cmds");
    let cfg_path: PathBuf = tmp.join("subagents.json");
    let mut plugin: SwarmPlugin = SwarmPlugin::with_config_path(cfg_path);
    let exec: SharedToolExecutor = Arc::new(NoopExternalToolExecutor);
    let mut host: PluginHostContext =
        PluginHostContext::create(tmp.clone(), PermissionMode::default(), exec);
    let dispatch_req: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "auditor".to_string(),
        "Reviewer".to_string(),
        "Hold active task for cancel coverage".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        "coordinator".to_string(),
    );
    let task: AsyncSubAgentTaskRecord = plugin.get_scheduler().spawn_async(
        dispatch_req,
        move |_req: SubAgentDispatchRequest, flag: Arc<AtomicBool>| {
            while !flag.load(Ordering::Acquire) {
                thread::yield_now();
            }
            Ok("cancelled cleanly".to_string())
        },
    );
    let tasks_req: PluginCommandRequest = PluginCommandRequest::new(
        "/agent".to_string(),
        "tasks".to_string(),
        "/agent tasks".to_string(),
    );
    let tasks_res: PluginCommandResult = plugin
        .handle_command(&tasks_req, &mut host)
        .expect("agent tasks should return table");
    assert!(tasks_res.get_ok());
    assert_eq!(tasks_res.focus_view_id_ref(), Some(VIEW_ID_BUILTIN_SWARM));
    assert_eq!(
        tasks_res.i18n_key_ref(),
        Some(I18N_PLUGIN_REPLY_SWARM_TASKS)
    );
    let cancel_ok_req: PluginCommandRequest = PluginCommandRequest::new(
        "/agent".to_string(),
        format!("cancel {}", task.get_task_id()),
        format!("/agent cancel {}", task.get_task_id()),
    );
    let cancel_ok: PluginCommandResult = plugin
        .handle_command(&cancel_ok_req, &mut host)
        .expect("agent cancel active task should succeed");
    assert!(cancel_ok.get_ok());
    assert_eq!(
        cancel_ok.i18n_key_ref(),
        Some(I18N_PLUGIN_REPLY_SWARM_CANCELLED)
    );
    let cancel_miss_req: PluginCommandRequest = PluginCommandRequest::new(
        "/agent".to_string(),
        "cancel task-does-not-exist".to_string(),
        "/agent cancel task-does-not-exist".to_string(),
    );
    let cancel_miss: PluginCommandResult = plugin
        .handle_command(&cancel_miss_req, &mut host)
        .expect("agent cancel missing task should return warning");
    assert!(!cancel_miss.get_ok());
    assert_eq!(
        cancel_miss.i18n_key_ref(),
        Some(I18N_PLUGIN_REPLY_SWARM_TASK_NOT_FOUND)
    );
    let unknown_req: PluginCommandRequest = PluginCommandRequest::new(
        "/agent".to_string(),
        "bogus_subcmd".to_string(),
        "/agent bogus_subcmd".to_string(),
    );
    let unknown_res: PluginCommandResult = plugin
        .handle_command(&unknown_req, &mut host)
        .expect("unknown agent subcommand should warn");
    assert!(!unknown_res.get_ok());
    assert_eq!(
        unknown_res.i18n_key_ref(),
        Some(I18N_PLUGIN_REPLY_SWARM_UNKNOWN_SUBCMD)
    );
    let swarm_default_req: PluginCommandRequest =
        PluginCommandRequest::new("/swarm".to_string(), String::new(), "/swarm".to_string());
    let swarm_default: PluginCommandResult = plugin
        .handle_command(&swarm_default_req, &mut host)
        .expect("swarm default should dispatch inline");
    assert!(swarm_default.get_ok());
    assert_eq!(
        swarm_default.i18n_key_ref(),
        Some(I18N_PLUGIN_REPLY_SWARM_INLINE)
    );
    let swarm_custom_req: PluginCommandRequest = PluginCommandRequest::new(
        "/swarm".to_string(),
        "audit".to_string(),
        "/swarm audit".to_string(),
    );
    let swarm_custom: PluginCommandResult = plugin
        .handle_command(&swarm_custom_req, &mut host)
        .expect("swarm custom action should dispatch inline");
    assert!(swarm_custom.get_ok());
    assert!(swarm_custom.get_markdown().contains("audit"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn replay_schedules_deepsearch_and_permissions_usage_and_error_paths() {
    let tmp: PathBuf = make_rich_tmp_dir("euv-plugins-usage-cov");
    let mut reg: PluginRegistry = create_rich_registry(&tmp, &tmp);
    let evals_no_suite_req: PluginCommandRequest = PluginCommandRequest::new(
        "/evals".to_string(),
        "add".to_string(),
        "/evals add".to_string(),
    );
    let evals_no_suite: PluginCommandResult = reg.dispatch_command(&evals_no_suite_req).unwrap();
    assert!(!evals_no_suite.get_ok());
    assert_eq!(evals_no_suite.i18n_key_ref(), Some(I18N_PLUGIN_REPLY_USAGE));
    let evals_bad_score_req: PluginCommandRequest = PluginCommandRequest::new(
        "/evals".to_string(),
        "add suite_cov not_a_number".to_string(),
        "/evals add suite_cov not_a_number".to_string(),
    );
    let evals_bad_score: PluginCommandResult = reg.dispatch_command(&evals_bad_score_req).unwrap();
    assert!(!evals_bad_score.get_ok());
    assert_eq!(
        evals_bad_score.i18n_key_ref(),
        Some(I18N_PLUGIN_REPLY_USAGE)
    );
    let sched_no_prompt_req: PluginCommandRequest = PluginCommandRequest::new(
        "/schedule".to_string(),
        "add 60".to_string(),
        "/schedule add 60".to_string(),
    );
    let sched_no_prompt: PluginCommandResult = reg.dispatch_command(&sched_no_prompt_req).unwrap();
    assert!(!sched_no_prompt.get_ok());
    assert_eq!(
        sched_no_prompt.i18n_key_ref(),
        Some(I18N_PLUGIN_REPLY_USAGE)
    );
    let sched_add_req: PluginCommandRequest = PluginCommandRequest::new(
        "/schedule".to_string(),
        "add 60 run nightly audit".to_string(),
        "/schedule add 60 run nightly audit".to_string(),
    );
    let sched_add: PluginCommandResult = reg.dispatch_command(&sched_add_req).unwrap();
    assert!(sched_add.get_ok());
    let sched_list_req: PluginCommandRequest = PluginCommandRequest::new(
        "/schedule".to_string(),
        String::new(),
        "/schedule".to_string(),
    );
    let sched_list: PluginCommandResult = reg.dispatch_command(&sched_list_req).unwrap();
    assert!(sched_list.get_ok());
    assert_eq!(
        sched_list.focus_view_id_ref(),
        Some(VIEW_ID_BUILTIN_SCHEDULES)
    );
    assert_eq!(
        sched_list.i18n_key_ref(),
        Some(I18N_PLUGIN_REPLY_SCHED_LIST)
    );
    let ds_empty_req: PluginCommandRequest = PluginCommandRequest::new(
        "/deepsearch".to_string(),
        String::new(),
        "/deepsearch".to_string(),
    );
    let ds_empty: PluginCommandResult = reg.dispatch_command(&ds_empty_req).unwrap();
    assert!(!ds_empty.get_ok());
    assert_eq!(ds_empty.focus_view_id_ref(), Some(VIEW_ID_DEEPSEARCH));
    assert_eq!(
        ds_empty.i18n_key_ref(),
        Some(I18N_PLUGIN_REPLY_DS_USAGE_DESC)
    );
    let mode_unknown_req: PluginCommandRequest = PluginCommandRequest::new(
        "/mode".to_string(),
        "unknown_mode_cov".to_string(),
        "/mode unknown_mode_cov".to_string(),
    );
    let mode_unknown: PluginCommandResult = reg.dispatch_command(&mode_unknown_req).unwrap();
    assert!(!mode_unknown.get_ok());
    assert_eq!(
        mode_unknown.i18n_key_ref(),
        Some(I18N_PLUGIN_REPLY_PERM_UNKNOWN)
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
#[test]
fn computer_use_preserves_macos27_device_control_and_screen_recording_instructions() {
    let macos27_err: xa11y::Error = xa11y::Error::PermissionDenied {
        instructions: "Enable Accessibility in System Settings → Privacy & Security → Device Control and Data Access".to_string(),
    };
    let macos27_msg: String = ComputerUsePlugin::format_xa11y_error("ctx", &macos27_err);
    assert!(
        macos27_msg.contains("Device Control and Data Access"),
        "expected macOS 27 pane instructions to be preserved, got: {macos27_msg}"
    );
    let screen_rec_err: xa11y::Error = xa11y::Error::PermissionDenied {
        instructions: "Enable Screen Recording in System Settings → Privacy & Security → Screen & System Audio Recording, then restart this process.".to_string(),
    };
    let screen_rec_msg: String = ComputerUsePlugin::format_xa11y_error("ctx", &screen_rec_err);
    assert!(
        screen_rec_msg.contains("Screen & System Audio Recording"),
        "expected Screen & System Audio Recording instructions to be preserved, got: {screen_rec_msg}"
    );
}

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
#[test]
fn computer_use_compact_nodes_emit_snake_case_quote_safe_xa11y_selectors() {
    let mut cache: ComputerUseSnapshotCache = ComputerUseSnapshotCache::default();
    let raw_nodes: Vec<ComputerUseNodeInfo> = vec![
        ComputerUseNodeInfo::new(
            0,
            "TextField".to_string(),
            "Don't Save".to_string(),
            String::new(),
            vec!["focus".to_string()],
            Vec::new(),
        ),
        ComputerUseNodeInfo::new(
            1,
            "CheckBox".to_string(),
            "Enable \"Pro\"".to_string(),
            String::new(),
            vec!["toggle".to_string()],
            Vec::new(),
        ),
        ComputerUseNodeInfo::new(
            1,
            "MenuItem".to_string(),
            "Mix 'single' and \"double\"".to_string(),
            String::new(),
            vec!["press".to_string()],
            Vec::new(),
        ),
        ComputerUseNodeInfo::new(
            1,
            "StaticText".to_string(),
            "Ready".to_string(),
            String::new(),
            Vec::new(),
            Vec::new(),
        ),
    ];
    let (compact, _): (Vec<ComputerUseCompactNode>, ComputerUseSemanticDiff) =
        cache.update_and_diff(42, "Finder", &raw_nodes, 32);
    assert_eq!(compact[0].get_role(), "text_field");
    assert_eq!(compact[1].get_role(), "check_box");
    assert_eq!(compact[2].get_role(), "menu_item");
    assert_eq!(compact[3].get_role(), "static_text");
    assert_eq!(compact[0].to_selector(), "text_field[name=\"Don't Save\"]");
    for node in compact.iter() {
        let sel: String = node.to_selector();
        assert!(
            Selector::parse(&sel).is_ok(),
            "generated selector `{sel}` must parse under xa11y"
        );
    }
}

#[test]
fn computer_use_snapshot_cache_resolves_ref_when_app_name_or_pid_omitted() {
    let mut cache: ComputerUseSnapshotCache = ComputerUseSnapshotCache::default();
    let nodes: Vec<ComputerUseNodeInfo> = vec![ComputerUseNodeInfo::new(
        0,
        "Button".to_string(),
        "Continue".to_string(),
        String::new(),
        vec!["press".to_string()],
        Vec::new(),
    )];
    let (compact, _): (Vec<ComputerUseCompactNode>, ComputerUseSemanticDiff) =
        cache.update_and_diff(42, "Finder", &nodes, 32);
    let ref_id: &str = compact[0].get_ref_id().as_str();
    assert!(cache.resolve_ref_node(0, "", ref_id).is_some());
    assert!(cache.resolve_ref_node(0, "Finder", ref_id).is_some());
    assert!(cache.resolve_ref_node(42, "", ref_id).is_some());
    assert!(cache.resolve_ref_node(999, "Finder", ref_id).is_none());
    let (compact_zero, _): (Vec<ComputerUseCompactNode>, ComputerUseSemanticDiff) =
        cache.update_and_diff(0, "Notes", &nodes, 32);
    assert!(
        cache
            .resolve_ref_node(777, "Notes", compact_zero[0].get_ref_id())
            .is_some()
    );
}

#[test]
fn computer_use_permission_helpers_app_matching_and_lock_free_dispatch_work() {
    assert_eq!(parse_macos_major_version("27.3.1"), 27);
    assert_eq!(parse_macos_major_version("15.4"), 15);
    assert_eq!(parse_macos_major_version("invalid"), 0);
    let missing_ax: ComputerUsePermissionStatus =
        ComputerUsePermissionStatus::new(false, false, true, 27);
    assert_eq!(
        ComputerUsePlugin::recommended_settings_url(missing_ax),
        CU_MACOS_URL_ACCESSIBILITY
    );
    let ax_report: ComputerUseReport = format_permission_status_report(missing_ax);
    assert!(!ax_report.get_ok());
    assert!(
        ax_report
            .get_summary()
            .contains("Device Control and Data Access")
    );
    assert!(
        ax_report
            .get_summary()
            .contains("Screen & System Audio Recording")
    );
    let missing_sr: ComputerUsePermissionStatus =
        ComputerUsePermissionStatus::new(true, false, true, 27);
    assert_eq!(
        ComputerUsePlugin::recommended_settings_url(missing_sr),
        CU_MACOS_URL_SCREEN_CAPTURE
    );
    let legacy_missing_ax: ComputerUsePermissionStatus =
        ComputerUsePermissionStatus::new(false, true, false, 15);
    let legacy_report: ComputerUseReport = format_permission_status_report(legacy_missing_ax);
    assert!(!legacy_report.get_ok());
    assert!(
        legacy_report
            .get_summary()
            .contains("Privacy & Security -> Accessibility")
    );
    let ready: ComputerUsePermissionStatus = ComputerUsePermissionStatus::new(true, true, true, 27);
    assert_eq!(
        ComputerUsePlugin::recommended_settings_url(ready),
        CU_MACOS_URL_ACCESSIBILITY
    );
    assert!(format_permission_status_report(ready).get_ok());
    let apps: Vec<String> = vec![
        "Finder".to_string(),
        "Google Chrome".to_string(),
        "Visual Studio Code".to_string(),
    ];
    assert_eq!(select_app_name_match(&apps, "finder"), Some(0));
    assert_eq!(select_app_name_match(&apps, "chrome"), Some(1));
    assert_eq!(select_app_name_match(&apps, "Studio"), Some(2));
    assert_eq!(select_app_name_match(&apps, "  "), None);
    assert_eq!(select_app_name_match(&apps, "Nonexistent"), None);
    assert_eq!(normalize_cu_role_name("AXButton"), "AXButton");
    assert_eq!(normalize_cu_role_name("scroll_bar"), "scroll_bar");
    assert_eq!(normalize_cu_role_name(""), "");
    assert_eq!(normalize_cu_role_name("你Button"), "你_button");
    assert_eq!(normalize_cu_role_name("😀TextField"), "😀_text_field");
    assert_eq!(build_cu_selector("Button", ""), "button");
    assert!(ComputerUsePlugin::is_computer_use_tool(
        TOOL_COMPUTER_USE_LIST_APPS
    ));
    assert!(ComputerUsePlugin::is_computer_use_tool(
        TOOL_COMPUTER_BATCH_ALIAS
    ));
    assert!(!ComputerUsePlugin::is_computer_use_tool("shell_exec"));
    let perm_cmd: PluginCommandRequest = PluginCommandRequest::new(
        CMD_COMPUTER_USE.to_string(),
        "permissions".to_string(),
        "/computer permissions".to_string(),
    );
    let perm_res: PluginCommandResult =
        ComputerUsePlugin::execute_command(&perm_cmd, PermissionMode::AutoSafe).unwrap();
    assert_eq!(perm_res.focus_view_id_ref(), Some(VIEW_ID_COMPUTER_USE));
    let zoom_req: PluginToolCallRequest = PluginToolCallRequest::new(
        TOOL_COMPUTER_USE_ZOOM.to_string(),
        r#"{"x":10,"y":20,"width":100,"height":80,"frame_width":1000,"frame_height":800,"scale":2}"#
            .to_string(),
    );
    let zoom_res: PluginToolCallResult =
        ComputerUsePlugin::execute_tool_lock_free(&zoom_req, PermissionMode::AutoSafe).unwrap();
    assert!(zoom_res.get_ok());
    let tmp: PathBuf = make_rich_tmp_dir("euv-plugins-cu-lockfree");
    let mut reg: PluginRegistry = create_rich_registry(&tmp, &tmp);
    assert_eq!(
        reg.prepare_lock_free_plugin_tool(&zoom_req, PLUGIN_ID_BUILTIN_COMPUTER_USE)
            .unwrap(),
        Some(PermissionMode::AskAlways)
    );
    reg.disable_plugin(PLUGIN_ID_BUILTIN_COMPUTER_USE).unwrap();
    assert_eq!(
        reg.prepare_lock_free_plugin_tool(&zoom_req, PLUGIN_ID_BUILTIN_COMPUTER_USE)
            .unwrap(),
        None
    );
    let perm_status: ComputerUsePermissionStatus = ComputerUsePlugin::permission_status();
    let _: &'static str = recommended_macos_settings_url(perm_status);
    let mut ready_status: ComputerUsePermissionStatus =
        ComputerUsePermissionStatus::new(true, true, true, 27);
    let ready_rep: ComputerUseReport = format_permission_status_report(ready_status);
    assert!(ready_rep.get_ok());
    let _: &mut ComputerUsePermissionStatus = ready_status.set_accessibility_trusted(false);
    assert!(!format_permission_status_report(ready_status).get_ok());
    let legacy_missing: ComputerUsePermissionStatus =
        ComputerUsePermissionStatus::new(false, true, false, 15);
    assert!(!format_permission_status_report(legacy_missing).get_ok());
    let sr_only_missing: ComputerUsePermissionStatus =
        ComputerUsePermissionStatus::new(true, false, true, 27);
    assert_eq!(
        recommended_macos_settings_url(sr_only_missing),
        CU_MACOS_URL_SCREEN_CAPTURE
    );
    assert_eq!(
        build_cu_selector("Button", "Save \"Now\" and 'Later'"),
        "button[name*='Later']"
    );
    assert_eq!(build_cu_selector("Button", "\"'\""), "button");
    assert_eq!(
        build_cu_selector("TextField", "Search"),
        "text_field[name='Search']"
    );
    let help_cmd: PluginCommandRequest = PluginCommandRequest::new(
        CMD_COMPUTER_USE.to_string(),
        "unknown-subcommand".to_string(),
        "/computer unknown-subcommand".to_string(),
    );
    let help_res: PluginCommandResult =
        ComputerUsePlugin::execute_command(&help_cmd, PermissionMode::AutoSafe).unwrap();
    assert_eq!(help_res.focus_view_id_ref(), Some(VIEW_ID_COMPUTER_USE));
    let find_missing: PluginToolCallResult = ComputerUsePlugin::execute_tool_lock_free(
        &PluginToolCallRequest::new(
            TOOL_COMPUTER_USE_FIND_ELEMENTS.to_string(),
            "{}".to_string(),
        ),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    assert!(!find_missing.get_ok());
    let act_missing_sel: PluginToolCallResult = ComputerUsePlugin::execute_tool_lock_free(
        &PluginToolCallRequest::new(TOOL_COMPUTER_USE_ACT.to_string(), "{}".to_string()),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    assert!(!act_missing_sel.get_ok());
    let act_missing_action: PluginToolCallResult = ComputerUsePlugin::execute_tool_lock_free(
        &PluginToolCallRequest::new(
            TOOL_COMPUTER_USE_ACT.to_string(),
            r#"{"selector":"button"}"#.to_string(),
        ),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    assert!(!act_missing_action.get_ok());
    let act_bad_action: PluginToolCallResult = ComputerUsePlugin::execute_tool_lock_free(
        &PluginToolCallRequest::new(
            TOOL_COMPUTER_USE_ACT.to_string(),
            r#"{"selector":"button","action":"teleport"}"#.to_string(),
        ),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    assert!(!act_bad_action.get_ok());
    let batch_bad_json: PluginToolCallResult = ComputerUsePlugin::execute_tool_lock_free(
        &PluginToolCallRequest::new(TOOL_COMPUTER_USE_BATCH.to_string(), "{bad".to_string()),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    assert!(!batch_bad_json.get_ok());
    let batch_empty: PluginToolCallResult = ComputerUsePlugin::execute_tool_lock_free(
        &PluginToolCallRequest::new(
            TOOL_COMPUTER_USE_BATCH.to_string(),
            r#"{"steps":[]}"#.to_string(),
        ),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    assert!(!batch_empty.get_ok());
    {
        let mut shared_guard: MutexGuard<'_, ComputerUseSnapshotCache> =
            lock_shared_computer_use_cache();
        let _: (Vec<ComputerUseCompactNode>, ComputerUseSemanticDiff) = shared_guard
            .update_and_diff(
                4242,
                "SecretBank",
                &[ComputerUseNodeInfo::new(
                    0,
                    "button".to_string(),
                    "Delete Everything".to_string(),
                    String::new(),
                    Vec::new(),
                    Vec::new(),
                )],
                DEFAULT_CU_DIFF_MAX_LINES,
            );
    }
    let act_ref_omitted_app: PluginToolCallResult = ComputerUsePlugin::execute_tool_lock_free(
        &PluginToolCallRequest::new(
            TOOL_COMPUTER_USE_ACT.to_string(),
            r#"{"ref":"e1","action":"press"}"#.to_string(),
        ),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    assert!(!act_ref_omitted_app.get_ok());
    let batch_ref_omitted_app: PluginToolCallResult = ComputerUsePlugin::execute_tool_lock_free(
        &PluginToolCallRequest::new(
            TOOL_COMPUTER_USE_BATCH.to_string(),
            r#"{"steps":[{"ref":"e1","action":"press"}]}"#.to_string(),
        ),
        PermissionMode::PlanReadOnly,
    )
    .unwrap();
    assert!(!batch_ref_omitted_app.get_ok());
    let mut snap_cache: ComputerUseSnapshotCache = ComputerUseSnapshotCache::default();
    let mut snap_rep: ComputerUseReport = ComputerUseReport::new(
        true,
        "test-backend".to_string(),
        "DemoApp".to_string(),
        "ok".to_string(),
        Vec::new(),
        vec![ComputerUseNodeInfo::new(
            0,
            "button".to_string(),
            "Run".to_string(),
            String::new(),
            Vec::new(),
            Vec::new(),
        )],
        false,
    );
    ComputerUsePlugin::apply_snapshot_diff_to_report(
        &mut snap_rep,
        &mut snap_cache,
        Some(99),
        16,
        true,
    );
    assert!(!snap_rep.get_compact_tree().is_empty());
    ComputerUsePlugin::apply_snapshot_diff_to_report(
        &mut snap_rep,
        &mut snap_cache,
        Some(99),
        16,
        false,
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}
