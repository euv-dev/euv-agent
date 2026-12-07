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
    reg.disable_plugin(PLUGIN_ID_BUILTIN_VOICE).unwrap();
    assert!(!reg.is_enabled(PLUGIN_ID_BUILTIN_VOICE));
    assert!(reg.find_enabled_view(VIEW_ID_VOICE).is_none());
    reg.enable_plugin(PLUGIN_ID_BUILTIN_VOICE).unwrap();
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
    let def_tool: PluginToolCallRequest = PluginToolCallRequest::new(
        "subagent_define".to_string(),
        r#"{"name":"auditor","role":"Reviewer","read_only":true,"workspace_mode":"inherit","system_prompt":"Audit carefully."}"#.to_string(),
    );
    let def_res: PluginToolCallResult = reg.dispatch_tool_call(&def_tool).unwrap();
    assert!(def_res.get_ok());
    let def_prof: SubAgentProfile = from_str(def_res.get_output()).unwrap();
    assert_eq!(def_prof.get_name(), "auditor");
    assert!(def_prof.get_read_only());
    let spawn_async_tool: PluginToolCallRequest = PluginToolCallRequest::new(
        "subagent_spawn_async".to_string(),
        r#"{"name":"auditor","brief":"Verify sub-agent isolation"}"#.to_string(),
    );
    let spawn_async_res: PluginToolCallResult = reg.dispatch_tool_call(&spawn_async_tool).unwrap();
    assert!(spawn_async_res.get_ok());
    let task_rec: AsyncSubAgentTaskRecord = from_str(spawn_async_res.get_output()).unwrap();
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
