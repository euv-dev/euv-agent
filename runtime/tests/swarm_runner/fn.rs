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
