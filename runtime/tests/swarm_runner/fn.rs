use super::*;

#[test]
fn swarm_runner_creates_and_cleans_isolated_git_worktrees() {
    let repo: PathBuf = make_temp_dir("swarm-repo");
    init_sample_git_repo(&repo);
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        repo.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let mut pol: SandboxPolicy = engine.sandbox_engine().policy();
        let _: &mut SandboxPolicy = pol.set_require_os_isolation(false);
        engine.set_sandbox_policy(pol);
    }
    let _: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::SwarmDispatch {
        command: SwarmCommand::Title("Parallel Refactor".to_string()),
        actor: SWARM_COORDINATOR_NAME.to_string(),
    });
    let add_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::SwarmDispatch {
        command: SwarmCommand::Add {
            name: "builder".to_string(),
            workspace: SwarmWorkspaceMode::Share,
            brief: "Build shared components".to_string(),
            count: 1,
            tasks: Vec::new(),
            fork: None,
        },
        actor: SWARM_COORDINATOR_NAME.to_string(),
    });
    let worker_ws: PathBuf = match add_resp {
        AgentRpcResponse::SwarmState(session) => {
            assert_eq!(session.get_title(), "Parallel Refactor");
            assert_eq!(session.get_members().len(), 1);
            PathBuf::from(session.get_members()[0].get_workspace_path())
        }
        other => panic!("expected SwarmState, got {other:?}"),
    };
    assert!(worker_ws.join("README.md").is_file());
    let kill_resp: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::SwarmDispatch {
        command: SwarmCommand::Kill("builder".to_string()),
        actor: SWARM_COORDINATOR_NAME.to_string(),
    });
    match kill_resp {
        AgentRpcResponse::SwarmState(session) => {
            assert_eq!(
                session.get_members()[0].get_state(),
                SwarmMemberState::Killed
            );
        }
        other => panic!("expected SwarmState after kill, got {other:?}"),
    }
    assert!(!worker_ws.exists());
    let _: Result<(), io::Error> = fs::remove_dir_all(&repo);
}

#[test]
fn subagent_config_store_persists_atomically_and_spawns_profile_member() {
    let tmp: PathBuf = make_temp_dir("subagent-cfg");
    let cfg_path: PathBuf = tmp.join(SUBAGENTS_CONFIG_FILE_NAME);
    assert!(
        AsyncSubAgentScheduler::load_config_store(&cfg_path)
            .get_profiles()
            .is_empty()
    );
    let mut store: SubAgentConfigStore = SubAgentConfigStore::default();
    store.upsert_profile(SwarmSession::starter_subagent_template(
        SUBAGENT_TEMPLATE_RESEARCHER,
    ));
    store.upsert_profile(SwarmSession::starter_subagent_template(
        SUBAGENT_TEMPLATE_CODER,
    ));
    AsyncSubAgentScheduler::save_config_store(&cfg_path, &store).unwrap();
    let loaded: SubAgentConfigStore = AsyncSubAgentScheduler::load_config_store(&cfg_path);
    assert_eq!(loaded.get_profiles().len(), 2);
    let researcher: &SubAgentProfile = loaded.find_profile("researcher").unwrap();
    assert!(researcher.get_read_only());
    let mut session: SwarmSession = SwarmSession::new_idle("active-model".to_string());
    let member: SwarmMember = spawn_member_from_profile(
        &mut session,
        researcher,
        "Audit workspace layout",
        &tmp,
        SWARM_COORDINATOR_NAME,
        "12:00",
    )
    .unwrap();
    assert_eq!(member.get_name(), "researcher");
    assert_eq!(member.get_workspace_mode(), SwarmWorkspaceMode::Inherit);
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp);
}

#[test]
fn multiagent_three_agent_collaboration_handoff_cascades_and_halts_ping_pong_loops() {
    let mut store: SubAgentConfigStore = SubAgentConfigStore::default();
    let mut arch_prof: SubAgentProfile = SubAgentProfile::new(
        "architect".to_string(),
        "architect".to_string(),
        "Architect".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
    );
    let _: &mut SubAgentProfile = arch_prof
        .set_description("Designs modules".to_string())
        .set_system_prompt("Design clean contracts.".to_string())
        .set_enabled(true)
        .set_can_delegate(true);
    store.upsert_profile(arch_prof);
    store.upsert_profile(SwarmSession::starter_subagent_template(
        SUBAGENT_TEMPLATE_CODER,
    ));
    store.upsert_profile(SwarmSession::starter_subagent_template(
        SUBAGENT_TEMPLATE_REVIEWER,
    ));
    let mut session: SwarmSession = SwarmSession::new_idle("gpt-5".to_string());
    let mut seen_roles: Vec<String> = Vec::new();
    let mut coder_wakes: usize = 0;
    let mut second_wake_has_old_seq1: bool = true;
    let events: Vec<SubAgentHandoffEvent> = run_multiagent_collaboration_round(
        &mut session,
        &store,
        SWARM_COORDINATOR_NAME,
        "@architect Design sub-agent protocol",
        |profile: &SubAgentProfile, ctx: &[LlmChatMessage], _brief: &str| {
            seen_roles.push(format!("{}:{}", profile.get_name(), profile.get_role()));
            assert_eq!(ctx.len(), 2);
            assert_eq!(ctx[0].get_role(), LlmMessageRole::System);
            assert_eq!(ctx[1].get_role(), LlmMessageRole::User);
            match profile.get_name().as_str() {
                "architect" => Ok("@coder Implement protocol and runtime".to_string()),
                "coder" => {
                    coder_wakes += 1;
                    if coder_wakes == 1 {
                        Ok("@reviewer Check implementation for edge cases".to_string())
                    } else {
                        second_wake_has_old_seq1 =
                            ctx[1].get_content().contains("[#1 @coordinator]");
                        Ok("@coordinator Fixed reviewer note and ready".to_string())
                    }
                }
                "reviewer" => Ok("@coder Add one cursor check before final report".to_string()),
                _ => Ok(String::new()),
            }
        },
    );
    assert_eq!(events.len(), 5);
    assert_eq!(events[0].get_from_agent(), "coordinator");
    assert_eq!(events[0].get_to_agent(), "architect");
    assert_eq!(events[1].get_from_agent(), "architect");
    assert_eq!(events[1].get_to_agent(), "coder");
    assert_eq!(events[2].get_from_agent(), "coder");
    assert_eq!(events[2].get_to_agent(), "reviewer");
    assert_eq!(events[3].get_from_agent(), "reviewer");
    assert_eq!(events[3].get_to_agent(), "coder");
    assert_eq!(events[4].get_from_agent(), "coder");
    assert_eq!(events[4].get_to_agent(), "coordinator");
    assert!(!second_wake_has_old_seq1);
    assert_eq!(
        seen_roles,
        vec![
            "architect:Architect".to_string(),
            "coder:Coder".to_string(),
            "reviewer:Reviewer".to_string(),
            "coder:Coder".to_string(),
        ]
    );
    let mut loop_store: SubAgentConfigStore = store.clone();
    let _: &mut SubAgentConfigStore = loop_store.set_max_handoff_hops(3);
    let mut loop_session: SwarmSession = SwarmSession::new_idle("gpt-5".to_string());
    let loop_events: Vec<SubAgentHandoffEvent> = run_multiagent_collaboration_round(
        &mut loop_session,
        &loop_store,
        SWARM_COORDINATOR_NAME,
        "@coder start ping pong",
        |profile: &SubAgentProfile, _ctx: &[LlmChatMessage], _brief: &str| {
            if profile.get_name() == "coder" {
                Ok("@reviewer ping".to_string())
            } else {
                Ok("@coder pong".to_string())
            }
        },
    );
    assert_eq!(loop_events.len(), 3);
}

#[test]
fn async_scheduler_enforces_concurrency_cap_and_promotes_queued_tasks() {
    let mut store: SubAgentConfigStore = SubAgentConfigStore::default();
    let _: &mut SubAgentConfigStore = store.set_max_concurrent_agents(2);
    let scheduler: AsyncSubAgentScheduler = AsyncSubAgentScheduler::with_store(store);
    let in_flight: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let max_observed: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let gate_a: Arc<Notify> = Arc::new(Notify::new());
    let started_count: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let started_notify: Arc<Notify> = Arc::new(Notify::new());
    let mut task_ids: Vec<String> = Vec::new();
    for idx in 1..=4usize {
        let req: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
            format!("worker-{idx}"),
            "Coder".to_string(),
            format!("Slice {idx}"),
            SwarmWorkspaceMode::Inherit,
            false,
            SWARM_COORDINATOR_NAME.to_string(),
        );
        let cur_in_flight: Arc<AtomicU64> = Arc::clone(&in_flight);
        let cur_max: Arc<AtomicU64> = Arc::clone(&max_observed);
        let cur_gate: Arc<Notify> = Arc::clone(&gate_a);
        let cur_started: Arc<AtomicU64> = Arc::clone(&started_count);
        let cur_started_notify: Arc<Notify> = Arc::clone(&started_notify);
        let rec: AsyncSubAgentTaskRecord = scheduler.spawn_async(
            req,
            move |job: SubAgentDispatchRequest, _cancel: Arc<AtomicBool>| {
                let active: u64 = cur_in_flight.fetch_add(1, Ordering::SeqCst) + 1;
                let mut prev: u64 = cur_max.load(Ordering::SeqCst);
                while active > prev {
                    match cur_max.compare_exchange(prev, active, Ordering::SeqCst, Ordering::SeqCst)
                    {
                        Ok(_) => break,
                        Err(actual) => prev = actual,
                    }
                }
                let _: u64 = cur_started.fetch_add(1, Ordering::SeqCst);
                cur_started_notify.notify_waiters();
                cur_started_notify.notify_one();
                if let Ok(rt) = Builder::new_current_thread().enable_time().build() {
                    let _: bool = rt
                        .block_on(timeout(Duration::from_millis(40), cur_gate.notified()))
                        .is_ok();
                }
                let _: u64 = cur_in_flight.fetch_sub(1, Ordering::SeqCst);
                Ok(format!("done:{}", job.get_agent_name()))
            },
        );
        task_ids.push(rec.get_task_id().clone());
    }
    let res: AsyncSubAgentWaitResult = scheduler.wait_tasks(
        &task_ids,
        AsyncSubAgentWaitMode::All,
        Duration::from_secs(5),
    );
    assert!(!res.get_timed_out());
    assert_eq!(res.get_completed().len(), 4);
    assert!(res.get_pending_task_ids().is_empty());
    assert!(max_observed.load(Ordering::SeqCst) <= 2);
    assert_eq!(scheduler.active_task_count(), 0);
}

#[test]
fn async_scheduler_wait_any_timeout_cancel_and_inbox_drain_work_cleanly() {
    let scheduler: AsyncSubAgentScheduler = AsyncSubAgentScheduler::default();
    scheduler.define_dynamic_profile(SwarmSession::starter_subagent_template(
        SUBAGENT_TEMPLATE_RESEARCHER,
    ));
    assert!(scheduler.find_profile("researcher").is_some());
    let slow_gate: Arc<Notify> = Arc::new(Notify::new());
    let fast_req: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "fast-agent".to_string(),
        "Researcher".to_string(),
        "Quick scan".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let slow_req: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "slow-agent".to_string(),
        "Verifier".to_string(),
        "Long verification".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let fast_rec: AsyncSubAgentTaskRecord = scheduler.spawn_async(
        fast_req,
        |_job: SubAgentDispatchRequest, _cancel: Arc<AtomicBool>| Ok("fast-ok".to_string()),
    );
    let gate_clone: Arc<Notify> = Arc::clone(&slow_gate);
    let slow_rec: AsyncSubAgentTaskRecord = scheduler.spawn_async(
        slow_req,
        move |_job: SubAgentDispatchRequest, _cancel: Arc<AtomicBool>| {
            if let Ok(rt) = Builder::new_current_thread().enable_time().build() {
                let _: bool = rt
                    .block_on(timeout(Duration::from_secs(2), gate_clone.notified()))
                    .is_ok();
            }
            Ok("slow-ok".to_string())
        },
    );
    let ids: Vec<String> = vec![
        fast_rec.get_task_id().clone(),
        slow_rec.get_task_id().clone(),
    ];
    let any_start: Instant = Instant::now();
    let any_res: AsyncSubAgentWaitResult =
        scheduler.wait_tasks(&ids, AsyncSubAgentWaitMode::Any, Duration::from_secs(2));
    assert!(!any_res.get_timed_out());
    assert!(any_start.elapsed() < Duration::from_millis(500));
    assert_eq!(any_res.get_completed().len(), 1);
    assert_eq!(any_res.get_completed()[0].get_output(), "fast-ok");
    assert_eq!(
        any_res.get_pending_task_ids(),
        &vec![slow_rec.get_task_id().clone()]
    );
    let timeout_res: AsyncSubAgentWaitResult = scheduler.wait_tasks(
        &[slow_rec.get_task_id().clone()],
        AsyncSubAgentWaitMode::All,
        Duration::from_millis(40),
    );
    assert!(timeout_res.get_timed_out());
    assert_eq!(
        timeout_res.get_pending_task_ids(),
        &vec![slow_rec.get_task_id().clone()]
    );
    slow_gate.notify_waiters();
    slow_gate.notify_one();
    let all_res: AsyncSubAgentWaitResult =
        scheduler.wait_tasks(&ids, AsyncSubAgentWaitMode::All, Duration::from_secs(3));
    assert!(!all_res.get_timed_out());
    assert_eq!(all_res.get_completed().len(), 2);
    assert!(all_res.get_pending_task_ids().is_empty());
    let first_drain: Vec<AsyncSubAgentTaskRecord> = scheduler.drain_completed_inbox();
    assert_eq!(first_drain.len(), 2);
    let second_drain: Vec<AsyncSubAgentTaskRecord> = scheduler.drain_completed_inbox();
    assert!(second_drain.is_empty());
    let cancel_gate: Arc<Notify> = Arc::new(Notify::new());
    let cancel_gate_worker: Arc<Notify> = Arc::clone(&cancel_gate);
    let cancel_req: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "cancel-agent".to_string(),
        "Verifier".to_string(),
        "Cancellable work".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let cancel_rec: AsyncSubAgentTaskRecord = scheduler.spawn_async(
        cancel_req,
        move |_job: SubAgentDispatchRequest, _cancel: Arc<AtomicBool>| {
            if let Ok(rt) = Builder::new_current_thread().enable_time().build() {
                let _: bool = rt
                    .block_on(timeout(
                        Duration::from_secs(5),
                        cancel_gate_worker.notified(),
                    ))
                    .is_ok();
            }
            Ok("unreachable".to_string())
        },
    );
    assert!(scheduler.cancel_task(cancel_rec.get_task_id()));
    cancel_gate.notify_waiters();
    let drained_cancelled: Vec<AsyncSubAgentTaskRecord> = scheduler.drain_completed_inbox();
    assert_eq!(drained_cancelled.len(), 1);
    assert_eq!(
        drained_cancelled[0].get_state(),
        AsyncSubAgentTaskState::Cancelled
    );
}

#[test]
fn parse_ai_subagent_directives_extracts_subagent_and_agent_spawn_blocks() {
    let markdown: &str = "Planning multi-agent run:\n```rust\nfn ignored() {}\n```\n```subagent\n{\"action\":\"define\",\"name\":\"Sec Auditor\",\"role\":\"Reviewer\",\"read_only\":true,\"system_prompt\":\"Check auth boundaries.\"}\n```\n```agent-spawn\n{\"action\":\"spawn\",\"name\":\"sec-auditor\",\"brief\":\"Audit RPC token handling\",\"workspace_mode\":\"inherit\"}\n```\n```subagent\n{\"action\":\"wait\",\"wait_mode\":\"any\",\"timeout_ms\":5000,\"task_ids\":[\"task-1\",\"task-2\"]}\n```\n```subagent\n{invalid json ignored}\n```";
    let directives: Vec<AiSubAgentDirective> =
        AsyncSubAgentScheduler::parse_ai_directives(markdown);
    assert_eq!(directives.len(), 3);
    assert_eq!(
        directives[0].get_action(),
        AiSubAgentDirectiveAction::Define
    );
    assert_eq!(directives[0].get_name(), "sec-auditor");
    assert!(directives[0].get_read_only());
    assert_eq!(directives[1].get_action(), AiSubAgentDirectiveAction::Spawn);
    assert_eq!(directives[1].get_brief(), "Audit RPC token handling");
    assert_eq!(directives[2].get_action(), AiSubAgentDirectiveAction::Wait);
    assert_eq!(directives[2].get_wait_mode(), AsyncSubAgentWaitMode::Any);
    assert_eq!(directives[2].get_timeout_ms(), 5000);
    assert_eq!(directives[2].get_task_ids().len(), 2);
}

#[test]
fn static_runtime_wrappers_cover_subagent_and_dynamic_ui_entry_points() {
    let cfg_path: PathBuf = AsyncSubAgentScheduler::default_config_path();
    assert!(!cfg_path.as_os_str().is_empty());
    let tmp_ws: PathBuf = env::temp_dir().join("euv-agent-static-wrapper-cov");
    let _: Result<(), io::Error> = fs::create_dir_all(&tmp_ws);
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        tmp_ws.clone(),
        None,
        DevicePlatform::default(),
        PermissionMode::AutoSafe,
    );
    let model_store: ModelConfigStore = ModelConfigStore::default();
    let profile: SubAgentProfile = SubAgentProfile::new(
        "cov-worker".to_string(),
        "Coverage Worker".to_string(),
        "Reviewer".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
    );
    let contract: WorkContract = WorkContract::new(
        "cov-task-1".to_string(),
        "cov-worker".to_string(),
        AgentCoordinationRole::Reviewer,
        "Audit wrapper".to_string(),
    );
    let blackboard: CoordinationBlackboard = CoordinationBlackboard::default();
    let cancel_flag: AtomicBool = AtomicBool::new(false);
    let wc_res: Result<HandoverReport, String> = AsyncSubAgentScheduler::execute_work_contract(
        &engine,
        &model_store,
        &profile,
        &contract,
        &blackboard,
        &cancel_flag,
    );
    assert!(wc_res.is_err());
    let empty_args: Value = json!({});
    let ev_json: String =
        ProviderStepResponse::execute_get_dynamic_ui_events_tool(&engine, &empty_args);
    assert!(ev_json.contains("events"));
    let st_json: String =
        ProviderStepResponse::execute_get_dynamic_ui_state_tool(&engine, &empty_args);
    assert!(st_json.contains("apps") || st_json.contains("state") || !st_json.is_empty());
    let ui_err: Result<(DynamicUiBlock, String), String> =
        ProviderStepResponse::execute_render_euv_ui_tool(&empty_args);
    assert!(ui_err.is_err());
    let logic_json: String =
        ProviderStepResponse::execute_run_dynamic_logic_tool(&engine, &empty_args);
    assert!(!logic_json.is_empty());
    let fetch_err: Result<String, String> =
        ProviderStepResponse::fetch_dynamic_ui_http_get("ftp://invalid.local/test");
    assert!(fetch_err.is_err());
    let empty_prof: ModelProviderProfile = ModelProviderProfile::default();
    let models_err: Result<Vec<String>, String> =
        ProviderStepResponse::fetch_provider_models(&empty_prof);
    assert!(models_err.is_err());
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp_ws);
}

#[test]
fn async_subagent_scheduler_drops_with_weak_lookup_and_shares_runtime() {
    let scheduler: AsyncSubAgentScheduler = AsyncSubAgentScheduler::default();
    let other: AsyncSubAgentScheduler = AsyncSubAgentScheduler::default();
    let profile: SubAgentProfile = SubAgentProfile::new(
        "scout".to_string(),
        "Scout".to_string(),
        "Explorer".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
    );
    scheduler.define_dynamic_profile(profile);
    let lookup: SubAgentProfileLookup = scheduler.profile_lookup();
    let lookup_in_exec: SubAgentProfileLookup = lookup.clone();
    let probe: Arc<()> = Arc::new(());
    let probe_weak: Weak<()> = Arc::downgrade(&probe);
    scheduler.set_work_executor(
        move |req: SubAgentDispatchRequest, _: Arc<AtomicBool>| -> Result<String, String> {
            let _keep: &Arc<()> = &probe;
            Ok(lookup_in_exec
                .find_profile(req.get_agent_name())
                .map(|p: SubAgentProfile| p.get_name().clone())
                .unwrap_or_default())
        },
    );
    assert!(scheduler.find_profile("scout").is_some());
    assert!(lookup.find_profile("scout").is_some());
    assert!(lookup.find_profile("missing").is_none());
    assert!(other.find_profile("scout").is_none());
    assert_eq!(probe_weak.strong_count(), 1);
    drop(scheduler);
    assert_eq!(probe_weak.strong_count(), 0);
    assert!(lookup.find_profile("scout").is_none());
    #[cfg(not(target_arch = "wasm32"))]
    {
        let rt_a: Arc<Runtime> = shared_subagent_runtime().expect("shared subagent runtime");
        let rt_b: Arc<Runtime> = shared_subagent_runtime().expect("shared subagent runtime");
        assert!(Arc::ptr_eq(&rt_a, &rt_b));
    }
}

#[test]
fn subagent_pairing_preset_inversion_regime_snapshot_guard_and_telemetry() {
    assert_eq!(SUBAGENT_MAX_CONCURRENT, 32);
    let mut store: SubAgentConfigStore = SubAgentConfigStore::default();
    let _: &mut SubAgentConfigStore = store
        .set_max_concurrent_agents(99)
        .set_coordinator_model_profile_id("coord-opus".to_string())
        .set_default_worker_model_profile_id("worker-flash".to_string())
        .set_execution_regime(SubAgentExecutionRegime::Auto);
    let clean: SubAgentConfigStore = store.sanitized();
    assert_eq!(clean.get_max_concurrent_agents(), SUBAGENT_MAX_CONCURRENT);
    assert_eq!(clean.get_coordinator_model_profile_id(), "coord-opus");
    assert_eq!(clean.get_default_worker_model_profile_id(), "worker-flash");
    assert_eq!(clean.effective_regime(0), SubAgentExecutionRegime::Solo);
    assert_eq!(clean.effective_regime(1), SubAgentExecutionRegime::Solo);
    assert_eq!(
        clean.effective_regime(2),
        SubAgentExecutionRegime::Delegated
    );
    let mut forced_solo: SubAgentConfigStore = clean.clone();
    let _: &mut SubAgentConfigStore =
        forced_solo.set_execution_regime(SubAgentExecutionRegime::Solo);
    assert_eq!(
        forced_solo.effective_regime(8),
        SubAgentExecutionRegime::Solo
    );
    let mut forced_del: SubAgentConfigStore = clean;
    let _: &mut SubAgentConfigStore =
        forced_del.set_execution_regime(SubAgentExecutionRegime::Delegated);
    assert_eq!(
        forced_del.effective_regime(1),
        SubAgentExecutionRegime::Delegated
    );
    let empty_preset: SubAgentModelPairingPreset =
        SubAgentModelPairingPreset::recommended_90_10(&[]);
    assert!(empty_preset.get_coordinator_model_id().is_empty());
    assert!(empty_preset.get_worker_model_id().is_empty());
    assert_eq!(empty_preset.get_coordinator_traffic_pct(), 10);
    assert_eq!(empty_preset.get_worker_traffic_pct(), 90);
    let mut frontier: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = frontier
        .set_id("p-opus".to_string())
        .set_name("Frontier Opus".to_string())
        .set_model_id("claude-opus-4".to_string())
        .set_pricing(Some(ModelPricingPerMillion::new(
            15.0,
            1.5,
            18.0,
            75.0,
            "USD".to_string(),
        )));
    let mut flash: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = flash
        .set_id("p-flash".to_string())
        .set_name("Fast Flash".to_string())
        .set_model_id("gemini-2.5-flash".to_string())
        .set_pricing(Some(ModelPricingPerMillion::new(
            0.3,
            0.05,
            0.4,
            2.5,
            "USD".to_string(),
        )));
    let single_preset: SubAgentModelPairingPreset =
        SubAgentModelPairingPreset::recommended_90_10(&[flash.clone()]);
    assert_eq!(single_preset.get_coordinator_model_id(), "p-flash");
    assert_eq!(single_preset.get_worker_model_id(), "p-flash");
    let pair_preset: SubAgentModelPairingPreset =
        SubAgentModelPairingPreset::recommended_90_10(&[flash.clone(), frontier.clone()]);
    assert_eq!(pair_preset.get_coordinator_model_id(), "p-opus");
    assert_eq!(pair_preset.get_worker_model_id(), "p-flash");
    let valid_check: SubAgentPairingCheck = SubAgentPairingCheck::evaluate(&frontier, &flash);
    assert!(!valid_check.get_inverted());
    assert!(valid_check.get_warning().is_empty());
    let inverted_check: SubAgentPairingCheck = SubAgentPairingCheck::evaluate(&flash, &frontier);
    assert!(inverted_check.get_inverted());
    assert!(inverted_check.get_warning().contains("Inverted"));
    let mut cheap_std: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = cheap_std
        .set_id("std-cheap".to_string())
        .set_name("Custom A".to_string())
        .set_model_id("custom-model-a".to_string())
        .set_pricing(Some(ModelPricingPerMillion::new(
            1.0,
            0.1,
            1.0,
            2.0,
            "USD".to_string(),
        )));
    let mut pricey_std: ModelProviderProfile = ModelProviderProfile::default();
    let _: &mut ModelProviderProfile = pricey_std
        .set_id("std-pricey".to_string())
        .set_name("Custom B".to_string())
        .set_model_id("custom-model-b".to_string())
        .set_pricing(Some(ModelPricingPerMillion::new(
            5.0,
            0.5,
            5.0,
            10.0,
            "USD".to_string(),
        )));
    let cost_inv: SubAgentPairingCheck = SubAgentPairingCheck::evaluate(&cheap_std, &pricey_std);
    assert!(cost_inv.get_inverted());
    assert!(cost_inv.get_estimated_cost_ratio_pct() >= SUBAGENT_PAIRING_INVERSION_PCT);
    let mut contract: WorkContract = WorkContract::new(
        "task-42".to_string(),
        "coder".to_string(),
        AgentCoordinationRole::Builder,
        "Add bounded handover telemetry".to_string(),
    );
    let _: &mut WorkContract = contract
        .set_done_when(vec![
            "All 6 telemetry fields copied".to_string(),
            "UTF-8 truncation safe".to_string(),
        ])
        .set_user_words("Keep child tokens and trim huge handovers".to_string())
        .set_max_tool_rounds(6)
        .set_token_budget(1_000)
        .set_depth(0);
    let snap: ReviewerImmutableSnapshot = ReviewerImmutableSnapshot::from_contract_and_output(
        &contract,
        "Raw worker stdout",
        vec!["runtime/src/swarm_runner/fn.rs".to_string()],
        Some("transcripts/task-42.jsonl".to_string()),
        1_700_000_000_000,
    );
    assert_eq!(
        snap.try_get_transcript_ref(),
        Some("transcripts/task-42.jsonl")
    );
    let prompt: String = snap.render_review_prompt();
    assert!(prompt.contains("task-42"));
    assert!(prompt.contains("Keep child tokens and trim huge handovers"));
    assert!(prompt.contains("All 6 telemetry fields copied"));
    assert!(prompt.contains("runtime/src/swarm_runner/fn.rs"));
    assert!(prompt.contains("transcripts/task-42.jsonl"));
    assert!(prompt.contains("Raw worker stdout"));
    let mut profile: SubAgentProfile = SubAgentProfile::new(
        "coder".to_string(),
        "Coder".to_string(),
        "Implementer".to_string(),
        SwarmWorkspaceMode::Inherit,
        false,
    );
    let _: &mut SubAgentProfile = profile
        .set_allowed_tools(vec!["Read_File".to_string(), "edit_file".to_string()])
        .set_max_tool_steps(4);
    let mut guard: SubAgentContractGuard =
        SubAgentContractGuard::from_contract_and_profile(&contract, &profile);
    assert_eq!(guard.get_max_tool_rounds(), 4);
    assert_eq!(guard.get_token_budget(), 1_000);
    assert_eq!(guard.get_depth(), 1);
    assert!(!guard.can_spawn_child());
    let root_guard: SubAgentContractGuard = SubAgentContractGuard::new(Vec::new(), 0, 0, 0);
    assert!(root_guard.can_spawn_child());
    assert!(root_guard.check_tool_call("anything").is_ok());
    let limits: SubAgentTurnLimits = guard.limits();
    assert_eq!(limits.get_max_tool_rounds(), 4);
    assert_eq!(limits.get_token_budget(), 1_000);
    assert_eq!(limits.get_depth(), 1);
    assert!(guard.check_tool_call("read_file").is_ok());
    assert!(guard.check_tool_call("run_command").is_err());
    assert!(guard.record_round_and_tokens(400).is_ok());
    assert!(guard.record_round_and_tokens(400).is_ok());
    assert!(guard.record_round_and_tokens(300).is_err());
    let mut round_guard: SubAgentContractGuard = SubAgentContractGuard::new(Vec::new(), 1, 0, 1);
    assert!(round_guard.record_round_and_tokens(10).is_ok());
    assert!(round_guard.record_round_and_tokens(10).is_err());
    let mut zero_round_contract: WorkContract = WorkContract::new(
        "t-z".to_string(),
        "coder".to_string(),
        AgentCoordinationRole::Builder,
        "obj".to_string(),
    );
    let _: &mut WorkContract = zero_round_contract.set_depth(2);
    let from_profile_only: SubAgentContractGuard =
        SubAgentContractGuard::from_contract_and_profile(&zero_round_contract, &profile);
    assert_eq!(from_profile_only.get_max_tool_rounds(), 4);
    assert_eq!(from_profile_only.get_depth(), 2);
    let mut zero_step_profile: SubAgentProfile = profile;
    let _: &mut SubAgentProfile = zero_step_profile.set_max_tool_steps(0);
    let from_contract_only: SubAgentContractGuard =
        SubAgentContractGuard::from_contract_and_profile(&contract, &zero_step_profile);
    assert_eq!(from_contract_only.get_max_tool_rounds(), 6);
    let mut huge_raw: String = "HEAD-\u{4e2d}\u{1f680}-".to_string();
    for _ in 0..(HANDOVER_MAX_CHARS + 500) {
        huge_raw.push('\u{4e2d}');
    }
    huge_raw.push_str("-TAIL-\u{1f680}");
    let mut turn_res: LlmAgentTurnResult = LlmAgentTurnResult::new(
        huge_raw,
        "gemini-2.5-flash".to_string(),
        3,
        2_450,
        1_200,
        350,
    );
    let _: &mut LlmAgentTurnResult = turn_res
        .set_cache_read_tokens(900)
        .set_model_request_count(4)
        .set_retry_count(1);
    let report: HandoverReport = AsyncSubAgentScheduler::build_handover_from_turn_result(
        &contract,
        &turn_res,
        Some("logs/t42.txt".to_string()),
    );
    assert!(report.get_truncated());
    assert!(report.get_summary().chars().count() <= HANDOVER_SUMMARY_MAX_CHARS);
    assert!(report.get_body().starts_with("HEAD-\u{4e2d}\u{1f680}-"));
    assert!(report.get_body().ends_with("-TAIL-\u{1f680}"));
    assert_eq!(report.try_get_transcript_ref(), Some("logs/t42.txt"));
    assert_eq!(report.get_input_tokens(), 1_200);
    assert_eq!(report.get_cached_tokens(), 900);
    assert_eq!(report.get_output_tokens(), 350);
    assert_eq!(report.get_request_count(), 4);
    assert_eq!(report.get_retry_count(), 1);
    assert_eq!(report.get_duration_ms(), 2_450);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn async_subagent_scheduler_slot_release_coalescing_handoff_supersede_and_review_guard() {
    let mut store: SubAgentConfigStore = SubAgentConfigStore::default();
    let _: &mut SubAgentConfigStore = store.set_max_concurrent_agents(1);
    let scheduler: AsyncSubAgentScheduler = AsyncSubAgentScheduler::with_store(store);
    assert_eq!(scheduler.available_slots(), 1);
    let step_counter: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let step_counter_bg: Arc<AtomicUsize> = Arc::clone(&step_counter);
    let req_1: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "worker-a".to_string(),
        "Implementer".to_string(),
        "Wait for approval".to_string(),
        SwarmWorkspaceMode::Inherit,
        false,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let t1: AsyncSubAgentTaskRecord = scheduler.spawn_resumable_async(
        req_1,
        move |_: &SubAgentDispatchRequest, _: &Arc<AtomicBool>| -> SubAgentStepOutcome {
            let n: usize = step_counter_bg.fetch_add(1, Ordering::AcqRel);
            if n == 0 {
                SubAgentStepOutcome::WaitingForHuman("Approve release".to_string())
            } else {
                SubAgentStepOutcome::Done("release-done".to_string())
            }
        },
    );
    let mut saw_waiting: bool = false;
    for _ in 0..400 {
        let waiting: bool = scheduler
            .list_tasks()
            .iter()
            .any(|t: &AsyncSubAgentTaskRecord| {
                t.get_task_id() == t1.get_task_id()
                    && t.get_state() == AsyncSubAgentTaskState::Waiting
            });
        if waiting {
            saw_waiting = true;
            break;
        }
        sleep(Duration::from_millis(5));
    }
    assert!(saw_waiting);
    assert_eq!(
        scheduler.waiting_reason(t1.get_task_id()),
        Some("Approve release".to_string())
    );
    assert_eq!(scheduler.available_slots(), 1);
    let req_2: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "worker-b".to_string(),
        "Scout".to_string(),
        "Run while worker-a waits".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let t2: AsyncSubAgentTaskRecord = scheduler
        .spawn_async(req_2, |_: SubAgentDispatchRequest, _: Arc<AtomicBool>| {
            Ok("second-done".to_string())
        });
    let wait_2: AsyncSubAgentWaitResult = scheduler.wait_tasks(
        slice::from_ref(t2.get_task_id()),
        AsyncSubAgentWaitMode::All,
        Duration::from_secs(2),
    );
    assert!(!wait_2.get_timed_out());
    assert_eq!(wait_2.get_completed()[0].get_output(), "second-done");
    assert!(scheduler.resume_waiting_task(t1.get_task_id()));
    assert!(!scheduler.resume_waiting_task(t1.get_task_id()));
    let wait_1: AsyncSubAgentWaitResult = scheduler.wait_tasks(
        slice::from_ref(t1.get_task_id()),
        AsyncSubAgentWaitMode::All,
        Duration::from_secs(2),
    );
    assert!(!wait_1.get_timed_out());
    assert_eq!(wait_1.get_completed()[0].get_output(), "release-done");
    assert!(scheduler.waiting_reason(t1.get_task_id()).is_none());
    let _: Vec<AsyncSubAgentTaskRecord> = scheduler.try_flush_coalesced_reports(1_000, true);
    scheduler.begin_coordinator_turn();
    let req_ok: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "alpha".to_string(),
        "Scout".to_string(),
        "ok".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let req_fail: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "beta".to_string(),
        "Scout".to_string(),
        "fail".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let t_ok: AsyncSubAgentTaskRecord = scheduler
        .spawn_async(req_ok, |_: SubAgentDispatchRequest, _: Arc<AtomicBool>| {
            Ok("ok".to_string())
        });
    let t_fail: AsyncSubAgentTaskRecord = scheduler.spawn_async(
        req_fail,
        |_: SubAgentDispatchRequest, _: Arc<AtomicBool>| Err("boom".to_string()),
    );
    let _: AsyncSubAgentWaitResult = scheduler.wait_tasks(
        &[t_ok.get_task_id().clone(), t_fail.get_task_id().clone()],
        AsyncSubAgentWaitMode::All,
        Duration::from_secs(2),
    );
    assert!(
        scheduler
            .try_flush_coalesced_reports(100_000, false)
            .is_empty()
    );
    let flushed: Vec<AsyncSubAgentTaskRecord> = scheduler.end_coordinator_turn(100_000);
    assert_eq!(flushed.len(), 2);
    assert_eq!(flushed[0].get_state(), AsyncSubAgentTaskState::Failed);
    assert_eq!(flushed[1].get_state(), AsyncSubAgentTaskState::Completed);
    let req_later: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "gamma".to_string(),
        "Scout".to_string(),
        "later".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let t_later: AsyncSubAgentTaskRecord = scheduler.spawn_async(
        req_later,
        |_: SubAgentDispatchRequest, _: Arc<AtomicBool>| Ok("later".to_string()),
    );
    let _: AsyncSubAgentWaitResult = scheduler.wait_tasks(
        slice::from_ref(t_later.get_task_id()),
        AsyncSubAgentWaitMode::All,
        Duration::from_secs(2),
    );
    assert!(
        scheduler
            .try_flush_coalesced_reports(130_000, false)
            .is_empty()
    );
    let after_window: Vec<AsyncSubAgentTaskRecord> =
        scheduler.try_flush_coalesced_reports(160_000, false);
    assert_eq!(after_window.len(), 1);
    let req_forced: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "delta".to_string(),
        "Scout".to_string(),
        "forced".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let t_forced: AsyncSubAgentTaskRecord = scheduler.spawn_resumable_async(
        req_forced,
        |_: &SubAgentDispatchRequest, _: &Arc<AtomicBool>| {
            SubAgentStepOutcome::Failed("step-err".to_string())
        },
    );
    let _: AsyncSubAgentWaitResult = scheduler.wait_tasks(
        slice::from_ref(t_forced.get_task_id()),
        AsyncSubAgentWaitMode::All,
        Duration::from_secs(2),
    );
    let forced_flush: Vec<AsyncSubAgentTaskRecord> =
        scheduler.try_flush_coalesced_reports(161_000, true);
    assert_eq!(forced_flush.len(), 1);
    assert_eq!(forced_flush[0].get_error(), "step-err");
    assert!(!scheduler.try_acquire_handoff("   "));
    assert!(!scheduler.release_handoff("   "));
    assert!(scheduler.try_acquire_handoff("handoff-1"));
    assert!(!scheduler.try_acquire_handoff("handoff-1"));
    assert!(scheduler.release_handoff("handoff-1"));
    assert!(!scheduler.release_handoff("handoff-1"));
    assert!(scheduler.try_acquire_handoff("handoff-1"));
    let req_old: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "old-worker".to_string(),
        "Scout".to_string(),
        "old".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let t_old: AsyncSubAgentTaskRecord = scheduler.spawn_resumable_async(
        req_old,
        |_: &SubAgentDispatchRequest, _: &Arc<AtomicBool>| {
            SubAgentStepOutcome::WaitingForHuman("hold".to_string())
        },
    );
    for _ in 0..400 {
        if scheduler
            .list_tasks()
            .iter()
            .any(|t: &AsyncSubAgentTaskRecord| {
                t.get_task_id() == t_old.get_task_id()
                    && t.get_state() == AsyncSubAgentTaskState::Waiting
            })
        {
            break;
        }
        sleep(Duration::from_millis(5));
    }
    let req_new: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "new-worker".to_string(),
        "Scout".to_string(),
        "new".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let t_new: AsyncSubAgentTaskRecord = scheduler.supersede_task(
        t_old.get_task_id(),
        req_new,
        |_: SubAgentDispatchRequest, _: Arc<AtomicBool>| Ok("replaced".to_string()),
    );
    assert!(!scheduler.bind_task_child_thread_id("", "thread-child-99"));
    assert!(!scheduler.bind_task_child_thread_id("missing-task", "thread-child-99"));
    assert!(scheduler.bind_task_child_thread_id(t_new.get_task_id(), "thread-child-99"));
    assert!(
        scheduler
            .list_tasks()
            .iter()
            .any(|t: &AsyncSubAgentTaskRecord| {
                t.get_task_id() == t_new.get_task_id()
                    && t.try_get_child_thread_id() == Some("thread-child-99")
            })
    );
    let wait_sup: AsyncSubAgentWaitResult = scheduler.wait_tasks(
        &[t_old.get_task_id().clone(), t_new.get_task_id().clone()],
        AsyncSubAgentWaitMode::All,
        Duration::from_secs(2),
    );
    assert!(!wait_sup.get_timed_out());
    assert!(
        wait_sup
            .get_completed()
            .iter()
            .any(|t: &AsyncSubAgentTaskRecord| {
                t.get_task_id() == t_old.get_task_id()
                    && t.get_state() == AsyncSubAgentTaskState::Cancelled
            })
    );
    assert!(
        wait_sup
            .get_completed()
            .iter()
            .any(|t: &AsyncSubAgentTaskRecord| {
                t.get_task_id() == t_new.get_task_id() && t.get_output() == "replaced"
            })
    );
    assert!(scheduler.can_close_task());
    assert_eq!(scheduler.begin_foreground_review(), 1);
    assert!(!scheduler.can_close_task());
    assert_eq!(scheduler.begin_foreground_review(), 2);
    assert!(!scheduler.can_close_task());
    assert_eq!(scheduler.end_foreground_review(), 1);
    assert!(!scheduler.can_close_task());
    assert_eq!(scheduler.end_foreground_review(), 0);
    assert!(scheduler.can_close_task());
    assert_eq!(scheduler.end_foreground_review(), 0);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn swarm_workspace_rejects_unsafe_member_names_and_symlink_escape() {
    let base: PathBuf = make_temp_dir("swarm-sec");
    let ws: PathBuf = base.join("ws");
    fs::create_dir_all(&ws).unwrap();
    let sandbox: SandboxEngine = SandboxEngine::new(SandboxPolicy::workspace_write(ws.clone()));
    for bad_name in ["", ".", "..", "../escape", "a/b", "a\\b", "-flag", "bad\0x"] {
        let member: SwarmMember = SwarmMember::new(
            bad_name.to_string(),
            "coordinator".to_string(),
            DEFAULT_SWARM_MODEL.to_string(),
            SwarmMemberState::Working,
            SwarmWorkspaceMode::Share,
            String::new(),
        );
        assert!(prepare_swarm_workspace_with_sandbox(&sandbox, &ws, &member).is_err());
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn round10_resumable_scheduler_cancel_panic_closed_sem_and_coalesce_edges() {
    assert_eq!(coalesced_state_rank(AsyncSubAgentTaskState::Queued), 3);
    assert_eq!(coalesced_state_rank(AsyncSubAgentTaskState::Running), 3);
    let mut empty_inner: AsyncSubAgentSchedulerInner = AsyncSubAgentSchedulerInner::default();
    assert!(try_flush_coalesced_locked(&mut empty_inner, 1_000, false).is_empty());
    let mut store: SubAgentConfigStore = SubAgentConfigStore::default();
    let _: &mut SubAgentConfigStore = store.set_max_concurrent_agents(1);
    let scheduler: AsyncSubAgentScheduler = AsyncSubAgentScheduler::with_store(store);
    let rt: Arc<Runtime> = shared_subagent_runtime().expect("subagent runtime");
    let AsyncSubAgentScheduler {
        inner,
        state_notify,
        concurrency_sem,
        ..
    } = &scheduler;
    rt.block_on(async {
        let mut g: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> = inner.write().await;
        let _: Option<Arc<Notify>> = g
            .resume_notifiers
            .insert("manual-resume".to_string(), Arc::new(Notify::new()));
    });
    rt.block_on(finalize_async_task(
        inner,
        state_notify,
        "manual-resume",
        AsyncSubAgentTaskState::Cancelled,
        String::new(),
        "manual".to_string(),
        1,
    ));
    assert!(rt.block_on(async {
        let g: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner> = inner.read().await;
        !g.resume_notifiers.contains_key("manual-resume")
    }));
    let sem_for_term: Arc<Semaphore> = rt.block_on(async {
        let g: RwLockReadGuard<'_, Arc<Semaphore>> = concurrency_sem.read().await;
        Arc::clone(&g)
    });
    let held_term: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let held_term_bg: Arc<AtomicBool> = Arc::clone(&held_term);
    let rel_term: Arc<Notify> = Arc::new(Notify::new());
    let rel_term_bg: Arc<Notify> = Arc::clone(&rel_term);
    drop(rt.spawn(async move {
        if let Ok(_permit) = sem_for_term.acquire_owned().await {
            held_term_bg.store(true, Ordering::Release);
            rel_term_bg.notified().await;
        }
    }));
    for _ in 0..400 {
        if held_term.load(Ordering::Acquire) {
            break;
        }
        sleep(Duration::from_millis(2));
    }
    assert!(held_term.load(Ordering::Acquire));
    let req_empty_role: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "term-before-run".to_string(),
        "   ".to_string(),
        "default role".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let t_term: AsyncSubAgentTaskRecord = scheduler.spawn_resumable_async(
        req_empty_role,
        |_: &SubAgentDispatchRequest, _: &Arc<AtomicBool>| {
            SubAgentStepOutcome::Done("done".to_string())
        },
    );
    assert_eq!(t_term.get_role(), DEFAULT_DYNAMIC_ROLE);
    sleep(Duration::from_millis(80));
    rt.block_on(async {
        let mut g: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> = inner.write().await;
        if let Some(rec) = g
            .tasks
            .iter_mut()
            .find(|item: &&mut AsyncSubAgentTaskRecord| item.get_task_id() == t_term.get_task_id())
        {
            let _: &mut AsyncSubAgentTaskRecord = rec.set_state(AsyncSubAgentTaskState::Failed);
        }
    });
    rel_term.notify_one();
    let mut term_cleared: bool = false;
    for _ in 0..400 {
        let done: bool = rt.block_on(async {
            let g: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner> = inner.read().await;
            !g.cancel_flags.contains_key(t_term.get_task_id())
        });
        if done && scheduler.available_slots() == 1 {
            term_cleared = true;
            break;
        }
        sleep(Duration::from_millis(5));
    }
    assert!(term_cleared);
    let sem_for_q: Arc<Semaphore> = rt.block_on(async {
        let g: RwLockReadGuard<'_, Arc<Semaphore>> = concurrency_sem.read().await;
        Arc::clone(&g)
    });
    let held_q: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let held_q_bg: Arc<AtomicBool> = Arc::clone(&held_q);
    let rel_q: Arc<Notify> = Arc::new(Notify::new());
    let rel_q_bg: Arc<Notify> = Arc::clone(&rel_q);
    drop(rt.spawn(async move {
        if let Ok(_permit) = sem_for_q.acquire_owned().await {
            held_q_bg.store(true, Ordering::Release);
            rel_q_bg.notified().await;
        }
    }));
    for _ in 0..400 {
        if held_q.load(Ordering::Acquire) {
            break;
        }
        sleep(Duration::from_millis(2));
    }
    assert!(held_q.load(Ordering::Acquire));
    let req_q: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "queued-cancel".to_string(),
        "Scout".to_string(),
        "cancel while waiting slot".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let t_q: AsyncSubAgentTaskRecord = scheduler.spawn_resumable_async(
        req_q,
        |_: &SubAgentDispatchRequest, _: &Arc<AtomicBool>| {
            SubAgentStepOutcome::Done("unreachable".to_string())
        },
    );
    sleep(Duration::from_millis(80));
    assert!(scheduler.cancel_task(t_q.get_task_id()));
    rel_q.notify_one();
    let mut q_cleared: bool = false;
    for _ in 0..400 {
        let done: bool = rt.block_on(async {
            let g: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner> = inner.read().await;
            !g.cancel_flags.contains_key(t_q.get_task_id())
        });
        if done && scheduler.available_slots() == 1 {
            q_cleared = true;
            break;
        }
        sleep(Duration::from_millis(5));
    }
    assert!(q_cleared);
    let req_panic: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "panic-worker".to_string(),
        "Scout".to_string(),
        "panic".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let t_panic: AsyncSubAgentTaskRecord = scheduler.spawn_resumable_async(
        req_panic,
        |_: &SubAgentDispatchRequest, _: &Arc<AtomicBool>| -> SubAgentStepOutcome {
            panic!("intentional resumable worker panic");
        },
    );
    let wait_panic: AsyncSubAgentWaitResult = scheduler.wait_tasks(
        slice::from_ref(t_panic.get_task_id()),
        AsyncSubAgentWaitMode::All,
        Duration::from_secs(2),
    );
    assert!(!wait_panic.get_timed_out());
    assert_eq!(
        wait_panic.get_completed()[0].get_state(),
        AsyncSubAgentTaskState::Failed
    );
    assert_eq!(
        wait_panic.get_completed()[0].get_error(),
        ERR_SUBAGENT_PANICKED
    );
    let req_mid: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "mid-cancel".to_string(),
        "Scout".to_string(),
        "cancel in step".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let t_mid: AsyncSubAgentTaskRecord = scheduler.spawn_resumable_async(
        req_mid,
        |_: &SubAgentDispatchRequest, flag: &Arc<AtomicBool>| {
            flag.store(true, Ordering::Release);
            SubAgentStepOutcome::Done("ignored".to_string())
        },
    );
    let wait_mid: AsyncSubAgentWaitResult = scheduler.wait_tasks(
        slice::from_ref(t_mid.get_task_id()),
        AsyncSubAgentWaitMode::All,
        Duration::from_secs(2),
    );
    assert!(!wait_mid.get_timed_out());
    assert_eq!(
        wait_mid.get_completed()[0].get_state(),
        AsyncSubAgentTaskState::Cancelled
    );
    assert_eq!(
        wait_mid.get_completed()[0].get_error(),
        ERR_SUBAGENT_CANCELLED
    );
    let ent_wc: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let ent_wc_bg: Arc<AtomicBool> = Arc::clone(&ent_wc);
    let go_wc: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let go_wc_bg: Arc<AtomicBool> = Arc::clone(&go_wc);
    let req_wc: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "wait-cancel".to_string(),
        "Scout".to_string(),
        "cancel on waiting transition".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let t_wc: AsyncSubAgentTaskRecord = scheduler.spawn_resumable_async(
        req_wc,
        move |_: &SubAgentDispatchRequest, _: &Arc<AtomicBool>| {
            ent_wc_bg.store(true, Ordering::Release);
            for _ in 0..1000 {
                if go_wc_bg.load(Ordering::Acquire) {
                    break;
                }
                sleep(Duration::from_millis(2));
            }
            SubAgentStepOutcome::WaitingForHuman("gate-cancel".to_string())
        },
    );
    for _ in 0..1000 {
        if ent_wc.load(Ordering::Acquire) {
            break;
        }
        sleep(Duration::from_millis(2));
    }
    assert!(ent_wc.load(Ordering::Acquire));
    let mut guard_wc: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
        rt.block_on(inner.write());
    go_wc.store(true, Ordering::Release);
    sleep(Duration::from_millis(80));
    assert!(cancel_task_locked(
        &mut guard_wc,
        t_wc.get_task_id(),
        "2026-01-01T00:00:00Z".to_string(),
    ));
    drop(guard_wc);
    let mut wc_cleared: bool = false;
    for _ in 0..400 {
        let done: bool = rt.block_on(async {
            let g: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner> = inner.read().await;
            !g.cancel_flags.contains_key(t_wc.get_task_id())
        });
        if done && scheduler.available_slots() == 1 {
            wc_cleared = true;
            break;
        }
        sleep(Duration::from_millis(5));
    }
    assert!(wc_cleared);
    let ent_wt: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let ent_wt_bg: Arc<AtomicBool> = Arc::clone(&ent_wt);
    let go_wt: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let go_wt_bg: Arc<AtomicBool> = Arc::clone(&go_wt);
    let req_wt: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "wait-term".to_string(),
        "Scout".to_string(),
        "terminal on waiting transition".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let t_wt: AsyncSubAgentTaskRecord = scheduler.spawn_resumable_async(
        req_wt,
        move |_: &SubAgentDispatchRequest, _: &Arc<AtomicBool>| {
            ent_wt_bg.store(true, Ordering::Release);
            for _ in 0..1000 {
                if go_wt_bg.load(Ordering::Acquire) {
                    break;
                }
                sleep(Duration::from_millis(2));
            }
            SubAgentStepOutcome::WaitingForHuman("gate-term".to_string())
        },
    );
    for _ in 0..1000 {
        if ent_wt.load(Ordering::Acquire) {
            break;
        }
        sleep(Duration::from_millis(2));
    }
    assert!(ent_wt.load(Ordering::Acquire));
    let mut guard_wt: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
        rt.block_on(inner.write());
    go_wt.store(true, Ordering::Release);
    sleep(Duration::from_millis(80));
    if let Some(rec) = guard_wt
        .tasks
        .iter_mut()
        .find(|item: &&mut AsyncSubAgentTaskRecord| item.get_task_id() == t_wt.get_task_id())
    {
        let _: &mut AsyncSubAgentTaskRecord = rec.set_state(AsyncSubAgentTaskState::Failed);
    }
    drop(guard_wt);
    let mut wt_cleared: bool = false;
    for _ in 0..400 {
        let done: bool = rt.block_on(async {
            let g: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner> = inner.read().await;
            !g.cancel_flags.contains_key(t_wt.get_task_id())
        });
        if done && scheduler.available_slots() == 1 {
            wt_cleared = true;
            break;
        }
        sleep(Duration::from_millis(5));
    }
    assert!(wt_cleared);
    let sem_close: Arc<Semaphore> = rt.block_on(async {
        let g: RwLockReadGuard<'_, Arc<Semaphore>> = concurrency_sem.read().await;
        Arc::clone(&g)
    });
    sem_close.close();
    let req_closed: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "closed-sem".to_string(),
        "Scout".to_string(),
        "closed semaphore".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    let t_closed: AsyncSubAgentTaskRecord = scheduler.spawn_resumable_async(
        req_closed,
        |_: &SubAgentDispatchRequest, _: &Arc<AtomicBool>| {
            SubAgentStepOutcome::Done("unreachable".to_string())
        },
    );
    let wait_closed: AsyncSubAgentWaitResult = scheduler.wait_tasks(
        slice::from_ref(t_closed.get_task_id()),
        AsyncSubAgentWaitMode::All,
        Duration::from_secs(2),
    );
    assert!(!wait_closed.get_timed_out());
    assert_eq!(
        wait_closed.get_completed()[0].get_state(),
        AsyncSubAgentTaskState::Cancelled
    );
    assert_eq!(
        wait_closed.get_completed()[0].get_error(),
        ERR_SUBAGENT_CANCELLED
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn round10_swarm_workspace_sandbox_denial_branch_mode_and_cleanup_guards() {
    let base: PathBuf = make_temp_dir("swarm-r10-cov");
    let repo: PathBuf = base.join("repo");
    let outside: PathBuf = base.join("outside");
    fs::create_dir_all(&repo).unwrap();
    fs::create_dir_all(&outside).unwrap();
    let _hook_guard: MutexGuard<'static, ()> = super::super::voice::r#fn::lock_voice_native_hooks();
    init_sample_git_repo(&repo);
    let mut ro_pol: SandboxPolicy = SandboxPolicy::read_only(repo.clone());
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let _: &mut SandboxPolicy = ro_pol.set_require_os_isolation(false);
    }
    let ro_sandbox: SandboxEngine = SandboxEngine::new(ro_pol);
    let share_member: SwarmMember = SwarmMember::new(
        "denied-worker".to_string(),
        "coordinator".to_string(),
        DEFAULT_SWARM_MODEL.to_string(),
        SwarmMemberState::Working,
        SwarmWorkspaceMode::Share,
        String::new(),
    );
    assert!(
        prepare_swarm_workspace_with_sandbox(&ro_sandbox, &repo, &share_member)
            .unwrap_err()
            .contains("sandbox denied")
    );
    let bad_member: SwarmMember = SwarmMember::new(
        "../escape".to_string(),
        "coordinator".to_string(),
        DEFAULT_SWARM_MODEL.to_string(),
        SwarmMemberState::Working,
        SwarmWorkspaceMode::Share,
        String::new(),
    );
    cleanup_swarm_workspace_with_sandbox(&ro_sandbox, &repo, &bad_member);
    let mut ww_pol: SandboxPolicy = SandboxPolicy::workspace_write(repo.clone());
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let _: &mut SandboxPolicy = ww_pol.set_require_os_isolation(false);
    }
    let ww_sandbox: SandboxEngine = SandboxEngine::new(ww_pol);
    let branch_member: SwarmMember = SwarmMember::new(
        "feat-worker".to_string(),
        "coordinator".to_string(),
        DEFAULT_SWARM_MODEL.to_string(),
        SwarmMemberState::Working,
        SwarmWorkspaceMode::Branch,
        String::new(),
    );
    let branch_ws: String =
        prepare_swarm_workspace_with_sandbox(&ww_sandbox, &repo, &branch_member)
            .expect("branch worktree");
    assert!(Path::new(&branch_ws).exists());
    cleanup_swarm_workspace_with_sandbox(&ro_sandbox, &repo, &branch_member);
    assert!(Path::new(&branch_ws).exists());
    cleanup_swarm_workspace_with_sandbox(&ww_sandbox, &repo, &branch_member);
    #[cfg(unix)]
    {
        let sym_root_a: PathBuf = base.join("sym-a");
        fs::create_dir_all(&sym_root_a).unwrap();
        symlink(&outside, sym_root_a.join(SWARM_WORKSPACES_DIR)).unwrap();
        let sym_sb_a: SandboxEngine =
            SandboxEngine::new(SandboxPolicy::workspace_write(sym_root_a.clone()));
        cleanup_swarm_workspace_with_sandbox(&sym_sb_a, &sym_root_a, &share_member);
        let sym_root_b: PathBuf = base.join("sym-b");
        fs::create_dir_all(sym_root_b.join(SWARM_WORKSPACES_DIR)).unwrap();
        symlink(
            &outside,
            sym_root_b.join(SWARM_WORKSPACES_DIR).join("denied-worker"),
        )
        .unwrap();
        let sym_sb_b: SandboxEngine =
            SandboxEngine::new(SandboxPolicy::workspace_write(sym_root_b.clone()));
        cleanup_swarm_workspace_with_sandbox(&sym_sb_b, &sym_root_b, &share_member);
        assert!(outside.exists());
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn swarm_runner_record_handover_findings_deduplicates_and_surfaces_conflicts() {
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let empty_report: HandoverReport = HandoverReport::new(
        String::new(),
        "worker-empty".to_string(),
        HandoverStatus::Completed,
        String::new(),
    );
    let (empty_count, empty_conflicts): (usize, Vec<String>) =
        SwarmRunner::record_handover_findings(&bb, &empty_report);
    assert_eq!(empty_count, 0);
    assert!(empty_conflicts.is_empty());
    let mut report_a: HandoverReport = HandoverReport::new(
        "task-a".to_string(),
        "worker-a".to_string(),
        HandoverStatus::Completed,
        "Worker A completed checks".to_string(),
    );
    let _: &mut HandoverReport = report_a.set_verified_evidence(vec![
        "cargo clippy passed with zero warnings across runtime workspace".to_string(),
        "rust_edition: 2024".to_string(),
        "CARGO CLIPPY PASSED WITH ZERO WARNINGS ACROSS RUNTIME WORKSPACE".to_string(),
        "   ".to_string(),
    ]);
    let (count_a, conflicts_a): (usize, Vec<String>) =
        SwarmRunner::record_handover_findings(&bb, &report_a);
    assert_eq!(count_a, 2);
    assert!(conflicts_a.is_empty());
    let mut report_b: HandoverReport = HandoverReport::new(
        "task-b".to_string(),
        "worker-b".to_string(),
        HandoverStatus::Completed,
        "Worker B completed checks".to_string(),
    );
    let _: &mut HandoverReport = report_b.set_verified_evidence(vec![
        "cargo clippy passed with zero warnings across runtime workspace".to_string(),
        "rust_edition: 2021".to_string(),
        "wasm32 bulk-memory compilation check passed cleanly".to_string(),
    ]);
    let (count_b, conflicts_b): (usize, Vec<String>) =
        SwarmRunner::record_handover_findings(&bb, &report_b);
    assert_eq!(count_b, 2);
    assert_eq!(conflicts_b.len(), 1);
    assert!(conflicts_b[0].contains("rust_edition"));
    let huge_raw: String = "verified release pipeline check passed cleanly\n".repeat(600);
    let mut bounded_report: HandoverReport =
        HandoverReport::from_raw_output_bounded("", "worker-c", &huge_raw, None);
    let _: &mut HandoverReport = bounded_report.set_input_tokens(1234).set_output_tokens(567);
    assert!(bounded_report.get_truncated());
    let (count_c, conflicts_c): (usize, Vec<String>) =
        AsyncSubAgentScheduler::record_handover_findings(&bb, &bounded_report);
    assert_eq!(count_c, 1);
    assert!(conflicts_c.is_empty());
    assert!(bounded_report.get_truncated());
    assert_eq!(bounded_report.get_input_tokens(), 1234);
    assert_eq!(bounded_report.get_output_tokens(), 567);
    let (count_c_dup, conflicts_c_dup): (usize, Vec<String>) =
        AsyncSubAgentScheduler::record_handover_findings(&bb, &bounded_report);
    assert_eq!(count_c_dup, 0);
    assert!(conflicts_c_dup.is_empty());
}

#[test]
fn subagent_effective_permission_mode_prevents_background_approval_stalls_and_reports_blocked_handover()
 {
    assert_eq!(
        AsyncSubAgentScheduler::resolve_effective_permission_mode(
            PermissionMode::AskAlways,
            AgentCoordinationRole::Builder,
            false,
        ),
        PermissionMode::AutoSafe
    );
    assert_eq!(
        AsyncSubAgentScheduler::resolve_effective_permission_mode(
            PermissionMode::AcceptEdits,
            AgentCoordinationRole::Builder,
            false,
        ),
        PermissionMode::AutoSafe
    );
    assert_eq!(
        AsyncSubAgentScheduler::resolve_effective_permission_mode(
            PermissionMode::Yolo,
            AgentCoordinationRole::Builder,
            false,
        ),
        PermissionMode::Yolo
    );
    assert_eq!(
        AsyncSubAgentScheduler::resolve_effective_permission_mode(
            PermissionMode::Yolo,
            AgentCoordinationRole::Reviewer,
            false,
        ),
        PermissionMode::PlanReadOnly
    );
    assert_eq!(
        AsyncSubAgentScheduler::resolve_effective_permission_mode(
            PermissionMode::Yolo,
            AgentCoordinationRole::Builder,
            true,
        ),
        PermissionMode::PlanReadOnly
    );
    let contract: WorkContract = WorkContract::new(
        "task-apr".to_string(),
        "builder".to_string(),
        AgentCoordinationRole::Builder,
        "Run command".to_string(),
    );
    let mut turn_res: LlmAgentTurnResult =
        LlmAgentTurnResult::new(String::new(), "mock-model".to_string(), 1, 50, 100, 20);
    let apr: LlmPendingApproval = LlmPendingApproval::new(
        "apr-1".to_string(),
        "rm -rf /tmp/x".to_string(),
        "Mutating shell requires approval".to_string(),
    );
    let _: &mut LlmAgentTurnResult = turn_res.set_pending_approvals(vec![apr]);
    let report: HandoverReport =
        AsyncSubAgentScheduler::build_handover_from_turn_result(&contract, &turn_res, None);
    assert_eq!(report.get_status(), HandoverStatus::Blocked);
    assert!(!report.get_summary().is_empty());
    assert_eq!(report.get_open_risks().len(), 1);
    assert!(report.get_open_risks()[0].contains("rm -rf /tmp/x"));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn snapshot_live_prompt_state_matches_frozen_prompt_snapshot_across_permission_modes() {
    let base: PathBuf = make_temp_dir("prompt-refresh-parity");
    for (perm_mode, role) in [
        (
            PermissionMode::PlanReadOnly,
            AgentCoordinationRole::PlanReadOnly,
        ),
        (PermissionMode::AutoSafe, AgentCoordinationRole::Builder),
        (
            PermissionMode::AskAlways,
            AgentCoordinationRole::Coordinator,
        ),
    ] {
        let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
            base.clone(),
            Some(base.clone()),
            DevicePlatform::MacOs,
            perm_mode,
        );
        let frozen: FrozenPromptSnapshot = ProviderStepResponse::build_frozen_prompt_snapshot(
            &engine,
            &[],
            None,
            role,
            (128_000, 1, false, 1_700_000_000_000),
        );
        let prog: ProgressiveContextState = engine.progressive_snapshot();
        let (live_fp, live_tools, live_skills, live_digest): LivePromptStateTuple =
            ProviderStepResponse::snapshot_live_prompt_state(&engine, &prog, &[], None, role);
        let prev: PendingPromptRefresh = PendingPromptRefresh::default();
        let diff: PendingPromptRefresh = PendingPromptRefresh::diff_against(
            &prev,
            &frozen,
            &live_fp,
            &live_tools,
            &live_skills,
            live_digest,
        );
        assert!(
            !diff.any(),
            "unexpected prompt refresh drift for {:?}/{:?}: added={:?} removed={:?}",
            perm_mode,
            role,
            diff.get_added_tools(),
            diff.get_removed_tools(),
        );
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn prompt_refresh_ignores_transient_voice_directive_and_runtime_skill_toggles() {
    let base: PathBuf = make_temp_dir("prompt-refresh-no-false-positive");
    let skill_dir: PathBuf = base.join(".agents/skills/demo-skill");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: demo-skill\ndescription: Demo skill\n---\nDemo body",
    )
    .unwrap();
    let engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        base.clone(),
        Some(base.clone()),
        DevicePlatform::MacOs,
        PermissionMode::PlanReadOnly,
    );
    let voice_persona: String = format!(
        "Custom concise persona\n\n{VOICE_CALL_FAST_SYSTEM_DIRECTIVE_PREFIX} Reply concisely."
    );
    let frozen: FrozenPromptSnapshot = ProviderStepResponse::build_frozen_prompt_snapshot(
        &engine,
        &[],
        Some(&voice_persona),
        AgentCoordinationRole::PlanReadOnly,
        (128_000, 1, false, 1_700_000_000_000),
    );
    let _: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::UnloadProgressiveSkill {
        skill_id: "demo-skill".to_string(),
    });
    let prog: ProgressiveContextState = engine.progressive_snapshot();
    let (live_fp, live_tools, live_skills, live_digest): LivePromptStateTuple =
        ProviderStepResponse::snapshot_live_prompt_state(
            &engine,
            &prog,
            &[],
            Some("Custom concise persona"),
            AgentCoordinationRole::PlanReadOnly,
        );
    let diff: PendingPromptRefresh = PendingPromptRefresh::diff_against(
        &PendingPromptRefresh::default(),
        &frozen,
        &live_fp,
        &live_tools,
        &live_skills,
        live_digest,
    );
    assert!(
        !diff.any(),
        "voice directive or unload_progressive_skill must not trigger false refresh: {:?}",
        diff.summary_labels()
    );
    let (changed_fp, changed_tools, changed_skills, changed_digest): LivePromptStateTuple =
        ProviderStepResponse::snapshot_live_prompt_state(
            &engine,
            &prog,
            &[],
            Some("Different user persona"),
            AgentCoordinationRole::PlanReadOnly,
        );
    let real_diff: PendingPromptRefresh = PendingPromptRefresh::diff_against(
        &PendingPromptRefresh::default(),
        &frozen,
        &changed_fp,
        &changed_tools,
        &changed_skills,
        changed_digest,
    );
    assert!(real_diff.get_persona_changed());
    let plugin_dir: PathBuf = base.join("sample-skill-pack");
    fs::create_dir_all(plugin_dir.join("skills/refs")).unwrap();
    fs::write(
        plugin_dir.join("plugin.json"),
        r#"{"schema_version":1,"id":"sample.rust-review-pack","name":"Rust Review Skill Pack","version":"1.0.0","description":"Test skill pack","category":"knowledge","author":"Test","icon":"rules","default_enabled":true,"capabilities":["skill_pack"],"skill_packs":[{"id":"rust-review","name":"Rust Review","description":"Test pack","relative_markdown_path":"skills/SKILL.md"}]}"#,
    )
    .unwrap();
    fs::write(
        plugin_dir.join("skills/SKILL.md"),
        "---\nname: rust-review\ndescription: Plugin review skill\n---\nReview body",
    )
    .unwrap();
    fs::write(plugin_dir.join("skills/refs/guide.md"), "Tier2 guide").unwrap();
    let mut reg: PluginRegistry = PluginRegistry::create(
        base.clone(),
        PermissionMode::AutoSafe,
        base.join(".euv-agent/plugins.json"),
        base.join(".euv-agent/plugins"),
        RuntimeExternalToolExecutor::create_shared(engine.clone()),
    );
    let _: DynamicImportOutcome = reg.import_from_directory(&plugin_dir).unwrap();
    assert!(engine.sync_registry_skill_packs(&reg) >= 1);
    let plugin_sid: String = engine
        .progressive_snapshot()
        .get_discovered()
        .iter()
        .find(|m: &&SkillMetadata| m.get_id().starts_with(PLUGIN_SKILL_ID_PREFIX))
        .map(|m: &SkillMetadata| m.get_id().clone())
        .unwrap();
    let _: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::LoadProgressiveSkill {
        skill_id: plugin_sid.clone(),
    });
    let _: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::LoadProgressiveResource {
        skill_id: plugin_sid.clone(),
        rel_path: "refs/guide.md".to_string(),
    });
    let _: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::ScanProgressiveRules {
        workspace_root: None,
    });
    let after_scan: ProgressiveContextState = engine.progressive_snapshot();
    assert!(
        after_scan
            .get_discovered()
            .iter()
            .any(|m: &SkillMetadata| m.get_id().as_str() == plugin_sid.as_str())
    );
    assert!(after_scan.get_active_skills().contains_key(&plugin_sid));
    let mut empty_path_prog: ProgressiveContextState = ProgressiveContextState::default();
    empty_path_prog.register_discovered(SkillMetadata::new(
        "inline-skill".to_string(),
        "Inline".to_string(),
        "No disk path".to_string(),
        AgentRuleVendor::AgentSkills,
        RuleScope::GlobalUser,
        String::new(),
    ));
    let _: LivePromptStateTuple = ProviderStepResponse::snapshot_live_prompt_state(
        &engine,
        &empty_path_prog,
        &[],
        None,
        AgentCoordinationRole::PlanReadOnly,
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn attention_gated_scheduler_defers_while_typing_or_compacting_and_requeues_interrupted() {
    let scheduler: AsyncSubAgentScheduler = AsyncSubAgentScheduler::default();
    let req: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "bunny-worker".to_string(),
        "Implementer".to_string(),
        "run verification".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    scheduler.set_user_typing(true);
    let rec: AsyncSubAgentTaskRecord =
        scheduler.spawn_resumable_async(req, |_: &SubAgentDispatchRequest, _: &Arc<AtomicBool>| {
            SubAgentStepOutcome::Done("All checks passed.".to_string())
        });
    let _: AsyncSubAgentWaitResult = scheduler.wait_tasks(
        slice::from_ref(rec.get_task_id()),
        AsyncSubAgentWaitMode::All,
        Duration::from_secs(2),
    );
    assert!(
        scheduler
            .try_flush_coalesced_reports(50_000, false)
            .is_empty()
    );
    scheduler.set_user_typing(false);
    scheduler.set_compacting(true);
    assert!(
        scheduler
            .try_flush_coalesced_reports(50_000, false)
            .is_empty()
    );
    scheduler.set_compacting(false);
    let flushed: Vec<AsyncSubAgentTaskRecord> =
        scheduler.try_flush_coalesced_reports(50_000, false);
    assert_eq!(flushed.len(), 1);
    scheduler.requeue_interrupted_reports(flushed);
    scheduler.requeue_interrupted_reports(Vec::new());
    let re_flushed: Vec<AsyncSubAgentTaskRecord> =
        scheduler.try_flush_coalesced_reports(120_000, false);
    assert_eq!(re_flushed.len(), 1);
    let pass_check: DeliveryPreCheckOutcome =
        DeliveryPreCheck::verify_deliverable(re_flushed[0].get_output(), &[], None);
    let fail_check: DeliveryPreCheckOutcome =
        DeliveryPreCheck::verify_deliverable("TODO: pending", &[], None);
    assert_eq!(
        AsyncSubAgentScheduler::classify_outbox_level(&re_flushed[0], Some(&pass_check)),
        OutboxDeliveryLevel::L2Interrupt
    );
    assert_eq!(
        AsyncSubAgentScheduler::classify_outbox_level(&re_flushed[0], Some(&fail_check)),
        OutboxDeliveryLevel::L0Silent
    );
    let mut running_rec: AsyncSubAgentTaskRecord = re_flushed[0].clone();
    let _: &mut AsyncSubAgentTaskRecord = running_rec.set_state(AsyncSubAgentTaskState::Running);
    assert_eq!(
        AsyncSubAgentScheduler::classify_outbox_level(&running_rec, None),
        OutboxDeliveryLevel::L0Silent
    );
    let _: &mut AsyncSubAgentTaskRecord = running_rec.set_state(AsyncSubAgentTaskState::Cancelled);
    assert_eq!(
        AsyncSubAgentScheduler::classify_outbox_level(&running_rec, None),
        OutboxDeliveryLevel::L1FeedOnly
    );
    let _: &mut AsyncSubAgentTaskRecord = running_rec.set_state(AsyncSubAgentTaskState::Failed);
    assert_eq!(
        AsyncSubAgentScheduler::classify_outbox_level(&running_rec, None),
        OutboxDeliveryLevel::L2Interrupt
    );
}

#[test]
fn subagent_contract_guard_inherits_configured_max_tool_calls_unless_profile_overrides() {
    let default_profile: SubAgentProfile = SubAgentProfile::default();
    assert_eq!(default_profile.get_max_tool_steps(), DEFAULT_MAX_TOOL_CALLS);
    let mut default_contract: WorkContract = WorkContract::new(
        "t-default".to_string(),
        "worker-a".to_string(),
        AgentCoordinationRole::Builder,
        "Run full audit".to_string(),
    );
    let _: &mut WorkContract = default_contract.set_max_tool_rounds(DEFAULT_MAX_TOOL_CALLS);
    let guard_default: SubAgentContractGuard =
        SubAgentContractGuard::from_contract_and_profile(&default_contract, &default_profile);
    assert_eq!(guard_default.get_max_tool_rounds(), DEFAULT_MAX_TOOL_CALLS);
    let mut higher_contract: WorkContract = default_contract.clone();
    let _: &mut WorkContract = higher_contract.set_max_tool_rounds(2_048_000);
    let guard_higher: SubAgentContractGuard =
        SubAgentContractGuard::from_contract_and_profile(&higher_contract, &default_profile);
    assert_eq!(guard_higher.get_max_tool_rounds(), 2_048_000);
    let mut lower_contract: WorkContract = default_contract.clone();
    let _: &mut WorkContract = lower_contract.set_max_tool_rounds(256);
    let guard_lower: SubAgentContractGuard =
        SubAgentContractGuard::from_contract_and_profile(&lower_contract, &default_profile);
    assert_eq!(guard_lower.get_max_tool_rounds(), 256);
    let mut pinned_profile: SubAgentProfile = default_profile.clone();
    let _: &mut SubAgentProfile = pinned_profile.set_max_tool_steps(8);
    let guard_pinned: SubAgentContractGuard =
        SubAgentContractGuard::from_contract_and_profile(&default_contract, &pinned_profile);
    assert_eq!(guard_pinned.get_max_tool_rounds(), 8);
    let zero_contract: WorkContract = WorkContract::new(
        "t-zero".to_string(),
        "worker-b".to_string(),
        AgentCoordinationRole::Builder,
        "Zero cap fallback".to_string(),
    );
    let mut zero_profile: SubAgentProfile = default_profile;
    let _: &mut SubAgentProfile = zero_profile.set_max_tool_steps(0);
    let guard_zero_both: SubAgentContractGuard =
        SubAgentContractGuard::from_contract_and_profile(&zero_contract, &zero_profile);
    assert_eq!(
        guard_zero_both.get_max_tool_rounds(),
        DEFAULT_MAX_TOOL_CALLS
    );
}
