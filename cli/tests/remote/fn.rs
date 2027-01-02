use super::*;

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn live_loopback_host_qr_pairing_and_categorized_models_never_leak_secrets() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv-cli-remote-{nanos}"));
    let host_ws: PathBuf = root.join("host-ws");
    let client_cfg: PathBuf = root.join("client-cfg");
    let client_ws: PathBuf = root.join("client-ws");
    fs::create_dir_all(&host_ws).expect("host ws");
    fs::create_dir_all(&client_cfg).expect("client cfg");
    fs::create_dir_all(&client_ws).expect("client ws");
    let host_secret: &str = "sk-host-secret-must-never-leak-777";
    let pair_token: &str = "pair-cli-token-secret-999";
    let host_opts: SessionBootOptions = SessionBootOptions::isolated_memory(host_ws.clone());
    let mut host_ctrl: AgentSessionController =
        AgentSessionController::boot(host_opts).expect("boot host");
    let host_prof: ModelProviderProfile = ModelProviderProfile::new(
        "host-primary".to_string(),
        "Host Primary".to_string(),
        ProviderWireApi::OpenAiChat,
        "http://127.0.0.1:19999/v1".to_string(),
        host_secret.to_string(),
        "gpt-5-host".to_string(),
    );
    host_ctrl
        .upsert_local_model_profile(host_prof, true)
        .expect("upsert host profile");
    let renderer: TerminalRenderer =
        TerminalRenderer::new(CliOutputFormat::Human, false, false, false);
    let mut host_out: Vec<u8> = Vec::new();
    let mut host_err: Vec<u8> = Vec::new();
    let endpoint: String = CliRemoteFlow::start_host_session(
        &mut host_ctrl,
        Some("127.0.0.1:0"),
        Some(pair_token),
        true,
        &renderer,
        &mut host_out,
        &mut host_err,
    )
    .expect("start host session");
    assert!(endpoint.starts_with("http://127.0.0.1:"));
    let host_banner: String = String::from_utf8_lossy(&host_out).into_owned();
    assert!(host_banner.contains("euv-agent://pair"));
    assert!(
        host_banner.contains('█') || host_banner.contains('▀') || host_banner.contains('▄'),
        "expected ASCII QR block characters in host output"
    );
    assert!(!host_banner.contains(host_secret));
    let qr_matrix: QrCodeMatrix =
        QrCodeMatrix::encode("euv-agent://pair?v=1&token=test").expect("encode qr");
    let qr_ascii: String = TerminalRenderer::render_ascii_qr(&qr_matrix);
    let qr_lines: Vec<&str> = qr_ascii.lines().collect();
    assert!(qr_lines.len() >= 10);
    let first_width: usize = qr_lines[0].chars().count();
    assert!(first_width >= 21);
    assert!(
        qr_lines
            .iter()
            .all(|line: &&str| line.chars().count() == first_width)
    );
    let direct_uri: String = PeerPairingPayload::new(
        1,
        "host-pc-cli".to_string(),
        "Host Workstation".to_string(),
        endpoint,
        pair_token.to_string(),
        "host-ws".to_string(),
    )
    .to_unified_pair_uri();
    let client_cfg_s: String = client_cfg.to_string_lossy().into_owned();
    let client_ws_s: String = client_ws.to_string_lossy().into_owned();
    let local_secret: &str = "sk-client-local-secret-888";
    let mut stdin_buf: Cursor<Vec<u8>> = Cursor::new(Vec::new());
    let mut add_out: Vec<u8> = Vec::new();
    let mut add_err: Vec<u8> = Vec::new();
    let add_code: i32 = CliApp::run_with_io(
        vec![
            "models".to_string(),
            "add".to_string(),
            "http://127.0.0.1:18888/v1".to_string(),
            "claude-local".to_string(),
            local_secret.to_string(),
            "--config-dir".to_string(),
            client_cfg_s.clone(),
            "--workspace".to_string(),
            client_ws_s.clone(),
        ],
        &mut stdin_buf,
        &mut add_out,
        &mut add_err,
    );
    assert_eq!(add_code, EXIT_OK);
    let mut pair_out: Vec<u8> = Vec::new();
    let mut pair_err: Vec<u8> = Vec::new();
    let pair_code: i32 = CliApp::run_with_io(
        vec![
            "peers".to_string(),
            "pair".to_string(),
            direct_uri,
            "--config-dir".to_string(),
            client_cfg_s.clone(),
            "--workspace".to_string(),
            client_ws_s.clone(),
        ],
        &mut stdin_buf,
        &mut pair_out,
        &mut pair_err,
    );
    assert_eq!(
        pair_code,
        EXIT_OK,
        "pair err: {}",
        String::from_utf8_lossy(&pair_err)
    );
    let pair_text: String = String::from_utf8_lossy(&pair_out).into_owned();
    assert!(!pair_text.contains(pair_token));
    assert!(!pair_text.contains(host_secret));
    let mut peers_out: Vec<u8> = Vec::new();
    let mut peers_err: Vec<u8> = Vec::new();
    let peers_code: i32 = CliApp::run_with_io(
        vec![
            "peers".to_string(),
            "list".to_string(),
            "--json".to_string(),
            "--config-dir".to_string(),
            client_cfg_s.clone(),
            "--workspace".to_string(),
            client_ws_s.clone(),
        ],
        &mut stdin_buf,
        &mut peers_out,
        &mut peers_err,
    );
    assert_eq!(peers_code, EXIT_OK);
    let peers_text: String = String::from_utf8_lossy(&peers_out).into_owned();
    assert!(!peers_text.contains(pair_token));
    let peers_json: Value = from_str::<Value>(&peers_text).expect("peers json");
    let peer_id: String = peers_json["peers"][0]["id"]
        .as_str()
        .expect("paired peer id")
        .to_string();
    let mut client_opts: SessionBootOptions = SessionBootOptions::new(
        PersistentStoragePaths::from_config_dir(&client_cfg),
        client_ws.clone(),
    );
    let _: &mut SessionBootOptions = client_opts.set_user_home(None);
    let mut client_ctrl: AgentSessionController =
        AgentSessionController::boot(client_opts).expect("boot client");
    client_ctrl
        .remote_coordinator_mut()
        .set_active_peer(Some(peer_id.clone()))
        .expect("activate peer");
    let _: Result<RemoteCatalogFetchOutcome, String> = client_ctrl
        .remote_coordinator_mut()
        .refresh_remote_models_for_peer(&peer_id);
    let catalog: CategorizedModelCatalog = client_ctrl.categorized_model_catalog();
    let table: String = renderer.render_categorized_models(&catalog);
    assert!(table.contains("Local Models"));
    assert!(table.contains("Remote Models"));
    assert!(table.contains("claude-local"));
    assert!(table.contains("gpt-5-host"));
    assert!(!table.contains(local_secret));
    assert!(!table.contains(host_secret));
    assert!(!table.contains(pair_token));
    let _: bool = host_ctrl.remote_coordinator_mut().stop_local_host();
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn renderer_formats_dynamic_ui_subagent_tree_and_approval_prompt_inspect() {
    let mut renderer: TerminalRenderer =
        TerminalRenderer::new(CliOutputFormat::Human, false, false, false);
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let start_sub: SessionEvent = SessionEvent::SubagentStarted {
        root_thread_id: "thread-1".to_string(),
        child_thread_id: "sub-1".to_string(),
        agent_id: "a1".to_string(),
        agent_name: "worker".to_string(),
        role: "auditor".to_string(),
    };
    renderer
        .render_event(&mut out, &mut err, &start_sub)
        .expect("render sub start");
    let err_start: String = String::from_utf8_lossy(&err).into_owned();
    assert!(err_start.contains("@worker"));
    assert!(err_start.contains("running"));
    let done_sub: SessionEvent = SessionEvent::SubagentFinished {
        root_thread_id: "thread-1".to_string(),
        child_thread_id: "sub-1".to_string(),
        agent_id: "a1".to_string(),
        agent_name: "worker".to_string(),
        succeeded: true,
    };
    renderer
        .render_event(&mut out, &mut err, &done_sub)
        .expect("render sub done");
    let err_done: String = String::from_utf8_lossy(&err).into_owned();
    assert!(err_done.contains("completed"));
    renderer
        .render_ephemeral_badge(&mut err, "StudioPC", "eph-1")
        .expect("render badge");
    let err_badge: String = String::from_utf8_lossy(&err).into_owned();
    assert!(err_badge.contains("Local -> Remote"));
    assert!(err_badge.contains("ephemeral lease active"));
    let block: DynamicUiBlock = DynamicUiBlock::Callout {
        title: "Build Status".to_string(),
        description: "All checks passed".to_string(),
        tone: DynamicTone::Success,
    };
    let fallback: String = TerminalRenderer::render_dynamic_ui_fallback(&block);
    assert!(fallback.contains("Build Status"));
    assert!(fallback.contains("All checks passed"));
    let approval: LlmPendingApproval = LlmPendingApproval::new(
        "apr-42".to_string(),
        "rm -rf build".to_string(),
        "Mutating shell command".to_string(),
    );
    let mut prompt_in: Cursor<Vec<u8>> = Cursor::new(b"i\nb\n".to_vec());
    let mut prompt_out: Vec<u8> = Vec::new();
    let choice: ApprovalPromptChoice =
        InteractiveTerminal::prompt_approval(&mut prompt_in, &mut prompt_out, &approval, false)
            .expect("prompt approval");
    assert_eq!(choice, ApprovalPromptChoice::ApproveBypassSandbox);
    let prompt_txt: String = String::from_utf8_lossy(&prompt_out).into_owned();
    assert!(prompt_txt.contains("apr-42"));
    assert!(prompt_txt.contains("rm -rf build"));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn peer_bridge_server_secure_hex_token_has_256_bit_hex_entropy() {
    let tok1: String = PeerBridgeServer::generate_secure_hex_token(32);
    let tok2: String = PeerBridgeServer::generate_secure_hex_token(32);
    assert_eq!(tok1.len(), 64);
    assert_eq!(tok2.len(), 64);
    assert!(
        tok1.chars()
            .all(|ch: char| ch.is_ascii_hexdigit() && !ch.is_ascii_uppercase())
    );
    assert!(
        tok2.chars()
            .all(|ch: char| ch.is_ascii_hexdigit() && !ch.is_ascii_uppercase())
    );
    assert_ne!(tok1, tok2);
}

#[test]
fn renderer_covers_every_session_event_dynamic_ui_variant_and_output_mode() {
    let all_blocks: Vec<DynamicUiBlock> = vec![
        DynamicUiBlock::MetricGrid {
            title: "KPI".to_string(),
            items: vec![DynamicMetricItem::new(
                "Latency".to_string(),
                "12ms".to_string(),
                "-5%".to_string(),
                DynamicTone::Success,
            )],
        },
        DynamicUiBlock::Callout {
            title: "EmptyDesc".to_string(),
            description: String::new(),
            tone: DynamicTone::Neutral,
        },
        DynamicUiBlock::DataTable {
            title: "Users".to_string(),
            columns: vec!["ID".to_string(), "Name".to_string()],
            rows: vec![vec!["1".to_string(), "Ada".to_string()]],
        },
        DynamicUiBlock::Chart {
            title: "Trend".to_string(),
            kind: DynamicChartKind::Bar,
            points: vec![DynamicChartDatum::new("Q1".to_string(), 10.0)],
        },
        DynamicUiBlock::Diagram {
            title: "Flow".to_string(),
            mermaid_source: "graph TD; A-->B;".to_string(),
        },
        DynamicUiBlock::CodePreview {
            title: "Snippet".to_string(),
            filename: "main.rs".to_string(),
            language: "rust".to_string(),
            code: "fn main() {}\n".to_string(),
            highlight_lines: vec![1],
        },
        DynamicUiBlock::DiffPreview {
            title: "Patch".to_string(),
            old_title: "a.rs".to_string(),
            new_title: "b.rs".to_string(),
            old_text: "a".to_string(),
            new_text: "b".to_string(),
            side_by_side: false,
        },
        DynamicUiBlock::JsonInspector {
            title: "Payload".to_string(),
            json_source: "{\"ok\":true}".to_string(),
        },
        DynamicUiBlock::Questionnaire {
            id: "q1".to_string(),
            prompt: "Choose?".to_string(),
            options: vec!["A".to_string(), "B".to_string()],
        },
        DynamicUiBlock::ActionPanel {
            title: "Actions".to_string(),
            subtitle: "Pick one".to_string(),
            actions: Vec::new(),
        },
        DynamicUiBlock::WorkflowSteps {
            title: "Deploy".to_string(),
            labels: vec!["Build".to_string(), "Ship".to_string()],
            active_index: 0,
        },
        DynamicUiBlock::ExecutionTrace {
            title: "Trace".to_string(),
            spans: Vec::new(),
        },
        DynamicUiBlock::ProgressCard {
            title: "Indexing".to_string(),
            detail: "Halfway".to_string(),
            progress: 0.5,
            tone: DynamicTone::Warning,
        },
        DynamicUiBlock::KeyValues {
            title: "Meta".to_string(),
            items: vec![DynamicKeyValue::new("Env".to_string(), "Prod".to_string())],
        },
        DynamicUiBlock::ApprovalGate {
            approval_id: "apr-1".to_string(),
            title: "Write".to_string(),
            command_or_path: "Cargo.toml".to_string(),
            risk_summary: "Modifies manifest".to_string(),
            allow_yolo_shortcut: true,
        },
        DynamicUiBlock::SwarmSummary {
            title: "Swarm".to_string(),
            goal: "Ship".to_string(),
            active_workers: 2,
            waiting_workers: 1,
            completed_tasks: 3,
        },
        DynamicUiBlock::WebViewSurface {
            title: "Docs".to_string(),
            url: "https://example.com".to_string(),
            height_px: 400.0,
            auto_open_sheet: false,
        },
        DynamicUiBlock::LiveEuvApp {
            app_id: "app-1".to_string(),
            title: "Widget".to_string(),
            initial_state: BTreeMap::new(),
            root: Box::new(EuvDynamicNode::Text {
                id: String::new(),
                text: "Hi".to_string(),
                muted: false,
                monospace: false,
                on_click_action: String::new(),
            }),
            handlers: BTreeMap::new(),
        },
    ];
    for blk in all_blocks.iter() {
        let rendered: String = TerminalRenderer::render_dynamic_ui_fallback(blk);
        assert!(rendered.starts_with("[ui:"));
    }
    let call_ok: AgentCallRecord = AgentCallRecord::new(
        "c-1".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        "read_file".to_string(),
        "{}".to_string(),
        AgentCallStatus::Succeeded,
    );
    let mut call_fail: AgentCallRecord = call_ok.clone();
    let _: &mut AgentCallRecord = call_fail.set_status(AgentCallStatus::Failed);
    let mut call_wait: AgentCallRecord = call_ok.clone();
    let _: &mut AgentCallRecord = call_wait.set_status(AgentCallStatus::AwaitingApproval);
    let mut call_cancel: AgentCallRecord = call_ok.clone();
    let _: &mut AgentCallRecord = call_cancel.set_status(AgentCallStatus::Cancelled);
    let mut call_run: AgentCallRecord = call_ok.clone();
    let _: &mut AgentCallRecord = call_run.set_status(AgentCallStatus::Running);
    let mut summary: SessionSnapshotSummary = SessionSnapshotSummary::default();
    let _: &mut SessionSnapshotSummary = summary
        .set_id("snap-1".to_string())
        .set_label("before-edit".to_string());
    let approval: LlmPendingApproval = LlmPendingApproval::new(
        "apr-9".to_string(),
        "git push".to_string(),
        "Network write".to_string(),
    );
    let mut charter: TaskCharter = TaskCharter::default();
    let _: bool = charter.update_goal("Complete coverage");
    let events: Vec<SessionEvent> = vec![
        SessionEvent::Notice {
            thread_id: "t-1".to_string(),
            message: "Notice".to_string(),
        },
        SessionEvent::Error {
            thread_id: "t-1".to_string(),
            message: "Boom".to_string(),
        },
        SessionEvent::ThreadCreated {
            thread_id: "t-2".to_string(),
            title: "Two".to_string(),
            parent_thread_id: None,
        },
        SessionEvent::ThreadSwitched {
            thread_id: "t-2".to_string(),
            title: "Two".to_string(),
        },
        SessionEvent::TurnStarted {
            thread_id: "t-1".to_string(),
            model_id: "gpt-5".to_string(),
            is_remote: true,
        },
        SessionEvent::ReasoningDelta {
            thread_id: "t-1".to_string(),
            delta: "Thinking...".to_string(),
        },
        SessionEvent::TextDelta {
            thread_id: "t-1".to_string(),
            delta: "Answer".to_string(),
        },
        SessionEvent::ToolStarted {
            thread_id: "t-1".to_string(),
            tool_name: "read_file".to_string(),
        },
        SessionEvent::CallStarted {
            thread_id: "t-1".to_string(),
            record: call_run,
        },
        SessionEvent::CallFinished {
            thread_id: "t-1".to_string(),
            record: call_ok,
        },
        SessionEvent::CallFinished {
            thread_id: "t-1".to_string(),
            record: call_fail,
        },
        SessionEvent::CallFinished {
            thread_id: "t-1".to_string(),
            record: call_wait,
        },
        SessionEvent::CallFinished {
            thread_id: "t-1".to_string(),
            record: call_cancel,
        },
        SessionEvent::DynamicUiMounted {
            thread_id: "t-1".to_string(),
            block: all_blocks[0].clone(),
        },
        SessionEvent::SubagentStarted {
            root_thread_id: "t-1".to_string(),
            child_thread_id: "c-1".to_string(),
            agent_id: "a1".to_string(),
            agent_name: "alpha".to_string(),
            role: "auditor".to_string(),
        },
        SessionEvent::SubagentStarted {
            root_thread_id: "t-1".to_string(),
            child_thread_id: "c-2".to_string(),
            agent_id: "a2".to_string(),
            agent_name: "beta".to_string(),
            role: "builder".to_string(),
        },
        SessionEvent::SubagentFinished {
            root_thread_id: "t-1".to_string(),
            child_thread_id: "c-2".to_string(),
            agent_id: "a2".to_string(),
            agent_name: "beta".to_string(),
            succeeded: false,
        },
        SessionEvent::ApprovalRequired {
            thread_id: "t-1".to_string(),
            approval,
        },
        SessionEvent::ApprovalResolved {
            thread_id: "t-1".to_string(),
            approval_id: "apr-9".to_string(),
            approved: true,
            remaining: 1,
        },
        SessionEvent::ApprovalResolved {
            thread_id: "t-1".to_string(),
            approval_id: "apr-10".to_string(),
            approved: false,
            remaining: 0,
        },
        SessionEvent::TurnCompleted {
            thread_id: "t-1".to_string(),
            message_id: "m-1".to_string(),
            assistant_markdown: "Done".to_string(),
            model_id: "gpt-5".to_string(),
            prompt_tokens: 10,
            completion_tokens: 5,
            elapsed_ms: 42,
            awaiting_approval: false,
        },
        SessionEvent::TurnFailed {
            thread_id: "t-1".to_string(),
            error: "timeout".to_string(),
            resumable: true,
        },
        SessionEvent::TurnFailed {
            thread_id: "t-1".to_string(),
            error: "fatal".to_string(),
            resumable: false,
        },
        SessionEvent::TurnCancelled {
            thread_id: "t-1".to_string(),
        },
        SessionEvent::PermissionChanged {
            thread_id: "t-1".to_string(),
            mode: PermissionMode::Yolo,
            sandbox_mode: "full_access".to_string(),
        },
        SessionEvent::ModelChanged {
            thread_id: "t-1".to_string(),
            profile_id: "p1".to_string(),
            source: ThreadModelSource::Local,
        },
        SessionEvent::ModelChanged {
            thread_id: "t-1".to_string(),
            profile_id: "rp1".to_string(),
            source: ThreadModelSource::Remote {
                pc_id: "pc-1".to_string(),
                profile_id: "rp1".to_string(),
            },
        },
        SessionEvent::SnapshotCreated {
            thread_id: "t-1".to_string(),
            summary: summary.clone(),
        },
        SessionEvent::SnapshotRestored {
            thread_id: "t-1".to_string(),
            summary,
        },
        SessionEvent::ExportCompleted {
            thread_id: "t-1".to_string(),
            format: "markdown".to_string(),
            content: "# Export".to_string(),
        },
        SessionEvent::EphemeralLeaseRevoked {
            thread_id: "t-1".to_string(),
            lease_id: "eph-9".to_string(),
            revoked: true,
        },
        SessionEvent::CharterUpdated {
            thread_id: "t-1".to_string(),
            charter,
        },
        SessionEvent::MetricsUpdated {
            thread_id: "t-1".to_string(),
            metrics: CoordinationMetrics::default(),
        },
        SessionEvent::CatalogUpdated {
            catalog: CategorizedModelCatalog::default(),
        },
    ];
    let configs: [(CliOutputFormat, bool, bool, bool); 4] = [
        (CliOutputFormat::Human, true, false, true),
        (CliOutputFormat::Human, false, false, false),
        (CliOutputFormat::Human, false, true, false),
        (CliOutputFormat::Json, false, false, false),
    ];
    for (fmt, color, quiet, verbose) in configs.into_iter() {
        let mut r: TerminalRenderer = TerminalRenderer::new(fmt, color, quiet, verbose);
        let mut out: Vec<u8> = Vec::new();
        let mut err: Vec<u8> = Vec::new();
        for ev in events.iter() {
            r.render_event(&mut out, &mut err, ev)
                .expect("render event");
        }
        r.render_ephemeral_badge(&mut err, "Host", "eph-1")
            .expect("render badge");
        let tree: String = r.render_subagent_tree();
        if fmt == CliOutputFormat::Human {
            assert!(tree.contains("@alpha"));
            assert!(tree.contains("@beta"));
        }
    }
    let empty_cat: CategorizedModelCatalog = CategorizedModelCatalog::default();
    let r_plain: TerminalRenderer =
        TerminalRenderer::new(CliOutputFormat::Human, true, false, false);
    let empty_tbl: String = r_plain.render_categorized_models(&empty_cat);
    assert!(empty_tbl.contains("Local Models"));
    assert!(empty_tbl.contains("Remote Models"));
    let snap: SessionStatusSnapshot = SessionStatusSnapshot::default();
    let snap_txt: String = r_plain.render_status_snapshot(&snap);
    assert!(snap_txt.contains("Thread:"));
}

#[cfg(not(target_arch = "wasm32"))]
fn run_cli_remote_one(args: Vec<String>) -> (i32, String, String) {
    let mut stdin: Cursor<Vec<u8>> = Cursor::new(Vec::new());
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let code: i32 = CliApp::run_with_io(args, &mut stdin, &mut stdout, &mut stderr);
    (
        code,
        String::from_utf8_lossy(&stdout).into_owned(),
        String::from_utf8_lossy(&stderr).into_owned(),
    )
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn cli_remote_models_and_peers_subcommands_cover_refresh_connect_disconnect_and_errors() {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv-cli-rem-cov-{nanos}"));
    let host_ws: PathBuf = root.join("host-ws");
    let cli_cfg: PathBuf = root.join("cli-cfg");
    let cli_ws: PathBuf = root.join("cli-ws");
    fs::create_dir_all(&host_ws).expect("host ws");
    fs::create_dir_all(&cli_cfg).expect("cli cfg");
    fs::create_dir_all(&cli_ws).expect("cli ws");
    let cfg_s: String = cli_cfg.to_string_lossy().into_owned();
    let ws_s: String = cli_ws.to_string_lossy().into_owned();
    let (r_empty, _, _): (i32, String, String) = run_cli_remote_one(vec![
        "models".to_string(),
        "refresh-remote".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(r_empty, EXIT_RUNTIME_ERROR);
    let (rm_miss, _, _): (i32, String, String) = run_cli_remote_one(vec![
        "models".to_string(),
        "remove".to_string(),
        "no-such-profile".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(rm_miss, EXIT_RUNTIME_ERROR);
    let (p_empty, p_empty_out, _): (i32, String, String) = run_cli_remote_one(vec![
        "peers".to_string(),
        "list".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(p_empty, EXIT_OK);
    assert!(p_empty_out.contains("No paired"));
    let (p_disc0, _, _): (i32, String, String) = run_cli_remote_one(vec![
        "peers".to_string(),
        "disconnect".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(p_disc0, EXIT_OK);
    let (p_mod0, _, _): (i32, String, String) = run_cli_remote_one(vec![
        "peers".to_string(),
        "models".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(p_mod0, EXIT_RUNTIME_ERROR);
    let (p_rev0, _, _): (i32, String, String) = run_cli_remote_one(vec![
        "peers".to_string(),
        "revoke-lease".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(p_rev0, EXIT_OK);
    let mut host_ctrl: AgentSessionController =
        AgentSessionController::boot(SessionBootOptions::isolated_memory(host_ws))
            .expect("boot host");
    let host_prof: ModelProviderProfile = ModelProviderProfile::new(
        "host-m1".to_string(),
        "Host M1".to_string(),
        ProviderWireApi::OpenAiChat,
        "http://127.0.0.1:19876/v1".to_string(),
        "sk-host-m1".to_string(),
        "gpt-host-m1".to_string(),
    );
    host_ctrl
        .upsert_local_model_profile(host_prof, true)
        .expect("upsert host prof");
    let r_human: TerminalRenderer =
        TerminalRenderer::new(CliOutputFormat::Human, false, false, false);
    let mut h_out: Vec<u8> = Vec::new();
    let mut h_err: Vec<u8> = Vec::new();
    let ep: String = CliRemoteFlow::start_host_session(
        &mut host_ctrl,
        Some("127.0.0.1:0"),
        Some("cli-rem-tok-55"),
        false,
        &r_human,
        &mut h_out,
        &mut h_err,
    )
    .expect("start host");
    let pair_uri: String = PeerPairingPayload::new(
        1,
        "pc-cli-cov".to_string(),
        "CLI Cov PC".to_string(),
        ep,
        "cli-rem-tok-55".to_string(),
        "host-ws".to_string(),
    )
    .to_unified_pair_uri();
    let (conn_uri, _, _): (i32, String, String) = run_cli_remote_one(vec![
        "peers".to_string(),
        "connect".to_string(),
        pair_uri,
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(conn_uri, EXIT_OK);
    let (p_list_h, p_list_out, _): (i32, String, String) = run_cli_remote_one(vec![
        "peers".to_string(),
        "list".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(p_list_h, EXIT_OK);
    assert!(p_list_out.contains("http://127.0.0.1:"));
    let (p_list_j, p_list_j_out, _): (i32, String, String) = run_cli_remote_one(vec![
        "peers".to_string(),
        "list".to_string(),
        "--json".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(p_list_j, EXIT_OK);
    let peers_val: Value = from_str::<Value>(&p_list_j_out).expect("peers json");
    let peer_id: String = peers_val["peers"][0]["id"]
        .as_str()
        .expect("peer id")
        .to_string();
    let (conn_id, _, _): (i32, String, String) = run_cli_remote_one(vec![
        "peers".to_string(),
        "connect".to_string(),
        peer_id.clone(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(conn_id, EXIT_OK);
    let (conn_miss, _, _): (i32, String, String) = run_cli_remote_one(vec![
        "peers".to_string(),
        "connect".to_string(),
        "no-such-peer".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(conn_miss, EXIT_RUNTIME_ERROR);
    let (p_models, p_models_out, _): (i32, String, String) = run_cli_remote_one(vec![
        "peers".to_string(),
        "models".to_string(),
        peer_id.clone(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(p_models, EXIT_OK);
    assert!(p_models_out.contains("gpt-host-m1"));
    let (use_rem, _, _): (i32, String, String) = run_cli_remote_one(vec![
        "models".to_string(),
        "use-remote".to_string(),
        peer_id,
        "host-m1".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(use_rem, EXIT_OK);
    let (ref_upd, ref_upd_out, _): (i32, String, String) = run_cli_remote_one(vec![
        "models".to_string(),
        "refresh-remote".to_string(),
        "--config-dir".to_string(),
        cfg_s.clone(),
        "--workspace".to_string(),
        ws_s.clone(),
    ]);
    assert_eq!(ref_upd, EXIT_OK);
    assert!(ref_upd_out.contains("updated") || ref_upd_out.contains("not_modified"));
    let (p_disc1, _, _): (i32, String, String) = run_cli_remote_one(vec![
        "peers".to_string(),
        "disconnect".to_string(),
        "--config-dir".to_string(),
        cfg_s,
        "--workspace".to_string(),
        ws_s,
    ]);
    assert_eq!(p_disc1, EXIT_OK);
    let _: bool = host_ctrl.remote_coordinator_mut().stop_local_host();
    let mut host_out_human: Vec<u8> = Vec::new();
    let mut host_err_human: Vec<u8> = Vec::new();
    let renderer_human: TerminalRenderer =
        TerminalRenderer::new(CliOutputFormat::Human, false, false, false);
    let ep_qr: String = CliRemoteFlow::start_host_session(
        &mut host_ctrl,
        Some("127.0.0.1:0"),
        None,
        true,
        &renderer_human,
        &mut host_out_human,
        &mut host_err_human,
    )
    .expect("start host with qr and auto token");
    assert!(ep_qr.starts_with("http://127.0.0.1:"));
    let human_host_txt: String = String::from_utf8_lossy(&host_out_human).into_owned();
    assert!(human_host_txt.contains("Pairing URI:"));
    let _: bool = host_ctrl.remote_coordinator_mut().stop_local_host();
    let (def_bind, def_tok): (String, String) = resolve_host_bind_and_token(&host_ctrl, None, None);
    assert!(!def_bind.is_empty());
    assert!(!def_tok.is_empty());
    let mut err_json_out: Vec<u8> = Vec::new();
    let mut err_json_err: Vec<u8> = Vec::new();
    let renderer_json: TerminalRenderer =
        TerminalRenderer::new(CliOutputFormat::Json, false, false, false);
    let err_code: i32 =
        emit_remote_error(&renderer_json, &mut err_json_out, &mut err_json_err, "boom");
    assert_eq!(err_code, EXIT_RUNTIME_ERROR);
    let parsed_err: Value =
        from_str::<Value>(&String::from_utf8_lossy(&err_json_out)).expect("valid err json");
    assert_eq!(parsed_err["ok"].as_bool(), Some(false));
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn cli_remote_flow_handles_not_modified_refresh_error_paths_and_invalid_host_bind() {
    struct BrokenWriter;
    impl Write for BrokenWriter {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("broken pipe"))
        }
        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::other("broken pipe"))
        }
    }
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv-cli-remote-err-{nanos}"));
    let host_ws: PathBuf = root.join("host-ws");
    let client_ws: PathBuf = root.join("client-ws");
    fs::create_dir_all(&host_ws).expect("host ws");
    fs::create_dir_all(&client_ws).expect("client ws");
    let mut host_ctrl: AgentSessionController =
        AgentSessionController::boot(SessionBootOptions::isolated_memory(host_ws))
            .expect("boot host");
    let host_prof: ModelProviderProfile = ModelProviderProfile::new(
        "host-etag-1".to_string(),
        "Host ETag".to_string(),
        ProviderWireApi::OpenAiChat,
        "http://127.0.0.1:19890/v1".to_string(),
        "sk-host-etag".to_string(),
        "gpt-host-etag".to_string(),
    );
    host_ctrl
        .upsert_local_model_profile(host_prof, true)
        .expect("upsert host");
    let renderer: TerminalRenderer =
        TerminalRenderer::new(CliOutputFormat::Human, false, false, false);
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let ep: String = CliRemoteFlow::start_host_session(
        &mut host_ctrl,
        Some("127.0.0.1:0"),
        Some("etag-tok-42"),
        false,
        &renderer,
        &mut out,
        &mut err,
    )
    .expect("start host");
    let mut client_ctrl: AgentSessionController =
        AgentSessionController::boot(SessionBootOptions::isolated_memory(client_ws))
            .expect("boot client");
    let no_peer_ref: i32 = CliRemoteFlow::handle_models(
        &mut client_ctrl,
        &ModelsSubcommand::RefreshRemote,
        &renderer,
        &mut out,
        &mut err,
    );
    assert_eq!(no_peer_ref, EXIT_RUNTIME_ERROR);
    let bad_use: i32 = CliRemoteFlow::handle_models(
        &mut client_ctrl,
        &ModelsSubcommand::Use {
            profile_id: "missing-profile".to_string(),
        },
        &renderer,
        &mut out,
        &mut err,
    );
    assert_eq!(bad_use, EXIT_RUNTIME_ERROR);
    let bad_use_rem: i32 = CliRemoteFlow::handle_models(
        &mut client_ctrl,
        &ModelsSubcommand::UseRemote {
            peer_id: "missing-peer".to_string(),
            profile_id: "missing-prof".to_string(),
        },
        &renderer,
        &mut out,
        &mut err,
    );
    assert_eq!(bad_use_rem, EXIT_RUNTIME_ERROR);
    let bad_add: i32 = CliRemoteFlow::handle_models(
        &mut client_ctrl,
        &ModelsSubcommand::Add {
            base_url: "   ".to_string(),
            model_id: "   ".to_string(),
            api_key: String::new(),
            wire_api: None,
        },
        &renderer,
        &mut out,
        &mut err,
    );
    assert_eq!(bad_add, EXIT_RUNTIME_ERROR);
    let bad_rm: i32 = CliRemoteFlow::handle_models(
        &mut client_ctrl,
        &ModelsSubcommand::Remove {
            profile_id: "missing-rm".to_string(),
        },
        &renderer,
        &mut out,
        &mut err,
    );
    assert_eq!(bad_rm, EXIT_RUNTIME_ERROR);
    let bad_pair: i32 = CliRemoteFlow::handle_peers(
        &mut client_ctrl,
        &PeersSubcommand::Pair {
            uri: "not-a-valid-uri".to_string(),
        },
        &renderer,
        &mut out,
        &mut err,
    );
    assert_eq!(bad_pair, EXIT_RUNTIME_ERROR);
    let bad_host: i32 = CliRemoteFlow::handle_host(
        &mut client_ctrl,
        Some("999.999.999.999:0"),
        Some("tok"),
        false,
        &renderer,
        &mut out,
        &mut err,
    );
    assert_eq!(bad_host, EXIT_RUNTIME_ERROR);
    let pair_uri: String = PeerPairingPayload::new(
        1,
        "pc-etag-1".to_string(),
        "ETag Host".to_string(),
        ep,
        "etag-tok-42".to_string(),
        "host-ws".to_string(),
    )
    .to_unified_pair_uri();
    let paired_code: i32 = CliRemoteFlow::handle_peers(
        &mut client_ctrl,
        &PeersSubcommand::Pair { uri: pair_uri },
        &renderer,
        &mut out,
        &mut err,
    );
    assert_eq!(paired_code, EXIT_OK);
    out.clear();
    let ref_not_mod: i32 = CliRemoteFlow::handle_models(
        &mut client_ctrl,
        &ModelsSubcommand::RefreshRemote,
        &renderer,
        &mut out,
        &mut err,
    );
    assert_eq!(ref_not_mod, EXIT_OK);
    assert!(String::from_utf8_lossy(&out).contains("not_modified"));
    out.clear();
    let models_default_peer: i32 = CliRemoteFlow::handle_peers(
        &mut client_ctrl,
        &PeersSubcommand::Models { peer_id: None },
        &renderer,
        &mut out,
        &mut err,
    );
    assert_eq!(models_default_peer, EXIT_OK);
    assert!(String::from_utf8_lossy(&out).contains("gpt-host-etag"));
    let mut broken_out: BrokenWriter = BrokenWriter;
    let broken_list: i32 = CliRemoteFlow::handle_models(
        &mut client_ctrl,
        &ModelsSubcommand::List,
        &renderer,
        &mut broken_out,
        &mut err,
    );
    assert_eq!(broken_list, EXIT_RUNTIME_ERROR);
    let broken_peers: i32 = CliRemoteFlow::handle_peers(
        &mut client_ctrl,
        &PeersSubcommand::List,
        &renderer,
        &mut broken_out,
        &mut err,
    );
    assert_eq!(broken_peers, EXIT_RUNTIME_ERROR);
    let _: bool = host_ctrl.remote_coordinator_mut().stop_local_host();
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}
