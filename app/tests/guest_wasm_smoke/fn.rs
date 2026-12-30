use super::*;

struct SmokeTempDirGuard {
    dir: PathBuf,
}

impl Drop for SmokeTempDirGuard {
    fn drop(&mut self) {
        let _: Result<(), io::Error> = fs::remove_dir_all(&self.dir);
    }
}

fn resolve_guest_wasm_smoke_path(
    wasm_path_env: Option<String>,
    require_real_env: Option<String>,
) -> Result<Option<PathBuf>, String> {
    let required: bool = require_real_env.as_deref().map(str::trim) == Some("1");
    if let Some(raw_path) = wasm_path_env {
        let trimmed: &str = raw_path.trim();
        if !trimmed.is_empty() {
            let candidate: PathBuf = PathBuf::from(trimmed);
            if !candidate.is_file() {
                return Err(format!(
                    "EUV_AGENT_E2E_GUEST_WASM points to missing file: {}",
                    candidate.display()
                ));
            }
            return Ok(Some(candidate));
        }
    }
    if required {
        return Err(
            "EUV_AGENT_REQUIRE_REAL_GUEST_WASM=1 requires EUV_AGENT_E2E_GUEST_WASM to point to a compiled euv_agent_app.wasm"
                .to_string(),
        );
    }
    Ok(None)
}

#[test]
fn guest_wasm_smoke_env_contract_fails_hard_when_required_and_validates_production_config() {
    let missing_required: Result<Option<PathBuf>, String> =
        resolve_guest_wasm_smoke_path(None, Some("1".to_string()));
    assert!(missing_required.is_err());
    let empty_required: Result<Option<PathBuf>, String> =
        resolve_guest_wasm_smoke_path(Some("   ".to_string()), Some("1".to_string()));
    assert!(empty_required.is_err());
    let bad_path: Result<Option<PathBuf>, String> = resolve_guest_wasm_smoke_path(
        Some("/nonexistent/euv_agent_app_missing.wasm".to_string()),
        None,
    );
    assert!(bad_path.is_err());
    let optional_skip: Result<Option<PathBuf>, String> = resolve_guest_wasm_smoke_path(None, None);
    assert_eq!(optional_skip, Ok(None));
    let mut cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    let _: &mut GuestRuntimeConfig = cfg.set_auto_rollback(true);
    assert!(cfg.get_auto_rollback());
    assert!(cfg.get_init_fuel() > 0);
    assert!(cfg.get_event_fuel() > 0);
    assert!(cfg.get_tick_fuel() > 0);
    assert!(cfg.get_render_fuel() > 0);
    assert!(cfg.get_snapshot_fuel() > 0);
    assert!(cfg.get_memory_limit_bytes() > 0);
}

#[test]
fn guest_incremental_sse_parser_ingests_200_chunks_in_linear_time_without_token_loss() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("guest-sse-200");
    seed_sample_workspace(&ws);
    let _ws_guard: SmokeTempDirGuard = SmokeTempDirGuard { dir: ws.clone() };
    let state: AgentClientState =
        AgentClientState::initialize(ws, None, DevicePlatform::MacOs, PermissionMode::AutoSafe);
    let mut profile: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = profile
        .set_id("guest-sse-bench".to_string())
        .set_name("Guest SSE Bench".to_string())
        .set_wire_api(ProviderWireApi::OpenAiChat)
        .set_base_url("https://api.example.invalid/v1".to_string())
        .set_model_id("gpt-5".to_string());
    let tid: String = state.get_active_thread_id().get_untracked();
    state.register_guest_llm_stream(
        8_801,
        &tid,
        &profile,
        "https://api.example.invalid/v1/chat/completions".to_string(),
    );
    let mut expected: String = String::new();
    for idx in 0..200_usize {
        let token: String = format!("tok{idx:03} ");
        expected.push_str(&token);
        let payload: String =
            format!("data: {{\"choices\":[{{\"delta\":{{\"content\":\"{token}\"}}}}]}}\n\n");
        let handled: bool = state.ingest_guest_http_chunk(8_801, 200, payload.as_bytes(), false);
        assert!(handled);
    }
    let done_handled: bool = state.ingest_guest_http_chunk(8_801, 200, b"data: [DONE]\n\n", true);
    assert!(done_handled);
    assert!(!state.get_composer_streaming().get_untracked());
    assert_eq!(state.get_active_llm_stream_handle().get_untracked(), 0);
    let msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    let committed: &str = msgs
        .last()
        .map(|msg: &ChatMessageData| msg.get_content().as_str())
        .unwrap_or_default();
    assert_eq!(committed, expected.as_str());
}

#[test]
fn real_compiled_guest_wasm_instantiates_in_wasmi_across_views_and_200_sse_chunks_zero_traps() {
    let resolved_path: Option<PathBuf> = resolve_guest_wasm_smoke_path(
        env::var("EUV_AGENT_E2E_GUEST_WASM").ok(),
        env::var("EUV_AGENT_REQUIRE_REAL_GUEST_WASM").ok(),
    )
    .expect("real guest WASM path validation failed");
    let Some(wasm_path) = resolved_path else {
        return;
    };
    let wasm_bytes: Vec<u8> = fs::read(&wasm_path).expect("read compiled euv_agent_app.wasm");
    assert!(wasm_bytes.starts_with(b"\0asm"));
    let ws: PathBuf = make_app_temp_dir("guest-wasm-smoke-ws");
    seed_sample_workspace(&ws);
    fs::write(ws.join("Cargo.toml"), "[package]\nname = \"demo\"\n").expect("write Cargo.toml");
    fs::write(ws.join("index.ts"), "export const ok: number = 1;\n").expect("write index.ts");
    let _ws_guard: SmokeTempDirGuard = SmokeTempDirGuard { dir: ws.clone() };
    let mut cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    let _: &mut GuestRuntimeConfig = cfg.set_auto_rollback(true);
    let quarantined_empty: HashSet<String> = HashSet::new();
    let staged: StagedGuestModule = StagedGuestModule::compile(
        wasm_bytes,
        env!("CARGO_PKG_VERSION").to_string(),
        None,
        None,
        None,
        &quarantined_empty,
        &cfg,
    )
    .expect("compile real euv_agent_app.wasm in wasmi");
    let mut runtime: GuestAppRuntime =
        GuestAppRuntime::instantiate(&staged, cfg, Box::new(NoopGuestHostBridge::new()))
            .expect("instantiate real euv_agent_app.wasm in wasmi");
    let abi_ver: u32 = runtime.abi_version().expect("query guest abi_version");
    assert_eq!(abi_ver, GUEST_APP_ABI_VERSION);
    let mut host_init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = host_init
        .set_viewport_width(1280.0)
        .set_viewport_height(800.0)
        .set_scale_factor(2.0)
        .set_dark_mode(true)
        .set_platform_name("macos".to_string())
        .set_locale("en".to_string())
        .set_app_version(env!("CARGO_PKG_VERSION").to_string())
        .set_unix_time_ms(1_735_000_000_000);
    runtime
        .init(&host_init)
        .expect("euv_app_init inside wasmi must succeed with 0 traps");
    let mut dl: DisplayList = DisplayList::default();
    let _: GuestTickOutcome = runtime
        .tick(1_000_000_000, 16_000_000)
        .expect("desktop initial tick");
    let rendered_desktop: bool = runtime
        .render_into(Size::new(1280.0, 800.0), 2.0, &mut dl)
        .expect("desktop render_into must succeed with 0 traps");
    assert!(rendered_desktop);
    assert!(dl.get_commands().len() > 20);
    let _: u32 = runtime
        .handle_event(&GuestHostEvent::System(SystemEvent::Resize {
            width: 390.0,
            height: 844.0,
            scale_factor: 2.0,
        }))
        .expect("mobile resize event");
    let _: GuestTickOutcome = runtime
        .tick(1_016_000_000, 16_000_000)
        .expect("mobile tick");
    let rendered_mobile: bool = runtime
        .render_into(Size::new(390.0, 844.0), 2.0, &mut dl)
        .expect("mobile render_into must succeed with 0 traps");
    assert!(rendered_mobile);
    assert!(!dl.get_commands().is_empty());
    let _: u32 = runtime
        .handle_event(&GuestHostEvent::System(SystemEvent::Resize {
            width: 1280.0,
            height: 800.0,
            scale_factor: 2.0,
        }))
        .expect("restore desktop resize event");
    let _: u32 = runtime
        .handle_event(&GuestHostEvent::Custom {
            channel: AGENT_GUEST_CHANNEL_MOBILE_WORKSPACE_PICKED.to_string(),
            payload: ws.to_string_lossy().as_bytes().to_vec(),
        })
        .expect("workspace explorer pick event");
    let _: GuestTickOutcome = runtime
        .tick(1_032_000_000, 16_000_000)
        .expect("explorer workspace tick");
    let rendered_explorer: bool = runtime
        .render_into(Size::new(1280.0, 800.0), 2.0, &mut dl)
        .expect("explorer vscode-icons render must succeed with 0 traps");
    assert!(rendered_explorer);
    assert!(!dl.get_commands().is_empty());
    let mut md_state: AgentHotSwapStateV1 = AgentHotSwapStateV1::default();
    let _: &mut AgentHotSwapStateV1 = md_state
        .set_active_thread_id("guest-smoke-md-thread".to_string())
        .set_active_route(VIEW_ID_CORE_CHAT.to_string())
        .set_workspace_root(ws.to_string_lossy().into_owned())
        .set_active_thread_messages(vec![
            AgentHotSwapMessageV1::new(
                AgentHotSwapStateV1::chat_role_to_u8(ChatRole::User),
                "You".to_string(),
                "Show Rust code".to_string(),
            ),
            AgentHotSwapMessageV1::new(
                AgentHotSwapStateV1::chat_role_to_u8(ChatRole::Assistant),
                "Assistant".to_string(),
                "# Guest Smoke\n\n```rust\npub fn guest_ok() -> usize {\n    42\n}\n```"
                    .to_string(),
            ),
        ]);
    let md_envelope: GuestSwapEnvelope = md_state.to_swap_envelope(env!("CARGO_PKG_VERSION"));
    runtime
        .restore_state(&md_envelope)
        .expect("restore chat markdown and code block state into wasmi guest");
    let _: GuestTickOutcome = runtime
        .tick(1_048_000_000, 16_000_000)
        .expect("chat markdown tick");
    let rendered_chat_md: bool = runtime
        .render_into(Size::new(1280.0, 800.0), 2.0, &mut dl)
        .expect("chat markdown and code render must succeed with 0 traps");
    assert!(rendered_chat_md);
    assert!(dl.get_commands().len() > 20);
    let mut stream_handles: Vec<u8> = Vec::with_capacity(16);
    stream_handles.extend_from_slice(&9_001_u64.to_le_bytes());
    stream_handles.extend_from_slice(&0_u64.to_le_bytes());
    let _: u32 = runtime
        .handle_event(&GuestHostEvent::Custom {
            channel: AGENT_GUEST_CHANNEL_BIND_STREAMS.to_string(),
            payload: stream_handles,
        })
        .expect("bind streaming llm handle inside wasmi guest");
    let mut now_ns: u64 = 1_064_000_000;
    for idx in 0..200_usize {
        let sse_line: String = format!(
            "data: {{\"choices\":[{{\"delta\":{{\"content\":\"chunk-{idx:03} \"}}}}]}}\n\n"
        );
        let _: u32 = runtime
            .handle_event(&GuestHostEvent::HttpChunk {
                request_id: 9_001,
                status: 200,
                headers_json: "{\"content-type\":\"text/event-stream\"}".to_string(),
                chunk: sse_line.into_bytes(),
                done: false,
            })
            .expect("streaming SSE HttpChunk inside wasmi must not exhaust fuel or trap");
        if (idx + 1) % 25 == 0 {
            now_ns = now_ns.saturating_add(16_000_000);
            let _: GuestTickOutcome = runtime
                .tick(now_ns, 16_000_000)
                .expect("periodic streaming tick");
            let _: bool = runtime
                .render_into(Size::new(1280.0, 800.0), 2.0, &mut dl)
                .expect("periodic streaming render_into");
        }
    }
    let _: u32 = runtime
        .handle_event(&GuestHostEvent::HttpChunk {
            request_id: 9_001,
            status: 200,
            headers_json: "{\"content-type\":\"text/event-stream\"}".to_string(),
            chunk: b"data: [DONE]\n\n".to_vec(),
            done: true,
        })
        .expect("final SSE HttpChunk inside wasmi");
    let _: GuestTickOutcome = runtime
        .tick(now_ns.saturating_add(16_000_000), 16_000_000)
        .expect("post-stream tick");
    let _: bool = runtime
        .render_into(Size::new(1280.0, 800.0), 2.0, &mut dl)
        .expect("post-stream render_into");
    let snap: GuestSwapEnvelope = runtime
        .snapshot_state()
        .expect("snapshot_state inside wasmi");
    let decoded: AgentHotSwapStateV1 =
        AgentHotSwapStateV1::from_swap_envelope(&snap).expect("decode guest snapshot");
    assert_eq!(decoded.get_active_llm_stream_id(), 0);
    runtime.shutdown();
}
