use super::*;

#[test]
fn swarm_enforces_roster_naming_ownership_model_guard_and_revival() {
    assert!(validate_swarm_member_name("worker-1").is_ok());
    assert!(validate_swarm_member_name("all").is_err());
    assert!(validate_swarm_member_name("coordinator").is_err());
    assert!(validate_swarm_member_name("coordinator-2").is_err());
    assert!(validate_swarm_member_name("BadCase").is_err());
    assert!(validate_swarm_member_name("-lead").is_err());
    let mut swarm: SwarmSession = SwarmSession::new_idle("gemini-pro".to_string());
    assert!(swarm.rename_swarm("worker-1", "Nope".to_string()).is_err());
    assert!(
        swarm
            .rename_swarm(SWARM_COORDINATOR_NAME, "Cross-Platform Audit".to_string())
            .is_ok()
    );
    let mut coder_spec: SwarmSpawnSpec = SwarmSpawnSpec::new(
        "coder".to_string(),
        "Audit crates".to_string(),
        SwarmWorkspaceMode::Share,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    coder_spec.set_count(1);
    coder_spec.set_tasks(vec!["protocol".to_string(), "runtime".to_string()]);
    coder_spec.set_fork(Some(SWARM_COORDINATOR_NAME.to_string()));
    let spawned: Vec<SwarmMember> = swarm.spawn_workers(coder_spec, "/repo", "12:00").unwrap();
    assert_eq!(spawned.len(), 2);
    assert_eq!(spawned[0].get_name(), "coder-1");
    assert_eq!(spawned[1].get_name(), "coder-2");
    assert_eq!(spawned[0].get_model(), "gemini-pro");
    let mut helper_spec: SwarmSpawnSpec = SwarmSpawnSpec::new(
        "helper".to_string(),
        "Inspect tests".to_string(),
        SwarmWorkspaceMode::Inherit,
        "coder-1".to_string(),
    );
    helper_spec.set_model(Some("unauthorized-model".to_string()));
    helper_spec.set_count(1);
    let helper: Vec<SwarmMember> = swarm.spawn_workers(helper_spec, "/repo", "12:01").unwrap();
    assert_eq!(helper[0].get_model(), "gemini-pro");
    assert!(
        swarm
            .update_member_state("coder-2", SwarmMemberState::Stopped, "12:02")
            .is_ok()
    );
    let _: SwarmBoardMessage = swarm
        .post_message(
            SWARM_COORDINATOR_NAME,
            "@coder-2 resume audit".to_string(),
            "12:03",
        )
        .unwrap();
    assert_eq!(
        swarm.get_members()[1].get_state(),
        SwarmMemberState::Working
    );
    assert!(swarm.kill_worker("coder-2", "helper", "12:04").is_err());
    assert!(swarm.kill_worker("coder-1", "helper", "12:04").is_ok());
    assert!(
        swarm
            .update_member_state("helper", SwarmMemberState::Waiting, "12:05")
            .is_err()
    );
}

#[test]
fn subagent_config_store_defaults_empty_clamps_limits_and_roundtrips_json() {
    let empty_store: SubAgentConfigStore = SubAgentConfigStore::default();
    assert!(empty_store.get_profiles().is_empty());
    assert_eq!(
        empty_store.get_max_concurrent_agents(),
        SUBAGENT_DEFAULT_MAX_CONCURRENT
    );
    assert_eq!(
        empty_store.get_max_handoff_hops(),
        SUBAGENT_DEFAULT_MAX_HANDOFF_HOPS
    );
    assert!(empty_store.get_auto_route_mentions());
    let partial_store: SubAgentConfigStore = serde_json::from_str("{}").unwrap();
    assert_eq!(partial_store, empty_store);
    let mut raw_profile: SubAgentProfile = SubAgentProfile::new(
        "  My Architect! ".to_string(),
        "  My Architect! ".to_string(),
        "Architect".to_string(),
        SwarmWorkspaceMode::Share,
        false,
    );
    let _: &mut SubAgentProfile = raw_profile
        .set_description("Designs modules".to_string())
        .set_model_profile_id("openai-gpt".to_string())
        .set_system_prompt("Design cleanly.".to_string())
        .set_max_tool_steps(usize::MAX)
        .set_allowed_tools(vec![
            "read_file".to_string(),
            "read_file".to_string(),
            " ".to_string(),
        ])
        .set_enabled(true)
        .set_can_delegate(true);
    let mut store: SubAgentConfigStore =
        SubAgentConfigStore::new(vec![raw_profile.clone(), raw_profile], 99, 99, false);
    let clean: SubAgentConfigStore = store.sanitized();
    assert_eq!(clean.get_profiles().len(), 1);
    assert_eq!(clean.get_profiles()[0].get_name(), "my-architect");
    assert_eq!(
        clean.get_profiles()[0].get_max_tool_steps(),
        SUBAGENT_MAX_TOOL_STEPS
    );
    assert_eq!(clean.get_profiles()[0].get_allowed_tools().len(), 1);
    assert_eq!(clean.get_max_concurrent_agents(), SUBAGENT_MAX_CONCURRENT);
    assert_eq!(clean.get_max_handoff_hops(), SUBAGENT_MAX_HANDOFF_HOPS);
    assert!(!clean.get_auto_route_mentions());
    let encoded: String = serde_json::to_string(&clean).unwrap();
    let decoded: SubAgentConfigStore = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded, clean);
    store.upsert_profile(SwarmSession::starter_subagent_template(
        SUBAGENT_TEMPLATE_RESEARCHER,
    ));
    store.upsert_profile(SwarmSession::starter_subagent_template(
        SUBAGENT_TEMPLATE_CODER,
    ));
    store.upsert_profile(SwarmSession::starter_subagent_template(
        SUBAGENT_TEMPLATE_REVIEWER,
    ));
    store.upsert_profile(SwarmSession::starter_subagent_template(
        SUBAGENT_TEMPLATE_VERIFIER,
    ));
    assert!(store.find_profile("researcher").unwrap().get_read_only());
    assert_eq!(
        store.find_profile("coder").unwrap().get_workspace_mode(),
        SwarmWorkspaceMode::Share
    );
    assert!(store.remove_profile("reviewer"));
    assert!(store.find_profile("reviewer").is_none());
}

#[test]
fn extract_board_mentions_deduplicates_handles_all_and_ignores_code_and_emails() {
    let body: &str = "Hi @Architect and @coder-1, also ping @coder-1 and @all!\nContact alice@example.com or `skip @inline-ghost`.\n```rust\n// @fenced_ghost\nlet s = \"@also_ignored\";\n```\nFinal handoff to @reviewer_2.";
    let (mentions, broadcast_all): (Vec<String>, bool) = extract_board_mentions(body);
    assert!(broadcast_all);
    assert_eq!(
        mentions,
        vec![
            "architect".to_string(),
            "coder-1".to_string(),
            "reviewer_2".to_string(),
        ]
    );
    let flat: Vec<String> = SwarmSession::extract_mention_targets(body);
    assert_eq!(
        flat,
        vec![
            "architect".to_string(),
            "coder-1".to_string(),
            "reviewer_2".to_string(),
            "all".to_string(),
        ]
    );
}

#[test]
fn subagent_dispatch_and_task_record_preserve_parent_child_thread_lineage_and_permission() {
    let mut req: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "worker-1".to_string(),
        "Reviewer".to_string(),
        "Audit module".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        SWARM_COORDINATOR_NAME.to_string(),
    );
    assert!(req.try_get_parent_thread_id().is_none());
    assert!(req.try_get_child_thread_id().is_none());
    assert!(req.try_get_permission_mode().is_none());
    let _: &mut SubAgentDispatchRequest = req
        .set_thread_id("thread-root".to_string())
        .set_parent_thread_id(Some("thread-root".to_string()))
        .set_child_thread_id(Some("thread-child-1".to_string()))
        .set_permission_mode(Some(PermissionMode::Yolo));
    let req_json: String = to_string(&req).unwrap();
    let req_back: SubAgentDispatchRequest = from_str(&req_json).unwrap();
    assert_eq!(req_back.try_get_parent_thread_id(), Some("thread-root"));
    assert_eq!(req_back.try_get_child_thread_id(), Some("thread-child-1"));
    assert_eq!(
        req_back.try_get_permission_mode(),
        Some(PermissionMode::Yolo)
    );
    let mut rec: AsyncSubAgentTaskRecord = AsyncSubAgentTaskRecord::new(
        "task-9".to_string(),
        "worker-1".to_string(),
        "Reviewer".to_string(),
        "Audit module".to_string(),
        AsyncSubAgentTaskState::Completed,
        "2026-12-20T00:00:00Z".to_string(),
    );
    let _: &mut AsyncSubAgentTaskRecord = rec
        .set_parent_thread_id(Some("thread-root".to_string()))
        .set_child_thread_id(Some("thread-child-1".to_string()));
    let rec_json: String = to_string(&rec).unwrap();
    let rec_back: AsyncSubAgentTaskRecord = from_str(&rec_json).unwrap();
    assert_eq!(rec_back.try_get_parent_thread_id(), Some("thread-root"));
    assert_eq!(rec_back.try_get_child_thread_id(), Some("thread-child-1"));
}

#[test]
fn subagent_default_max_tool_steps_aligns_with_user_preference_default() {
    assert_eq!(SUBAGENT_DEFAULT_MAX_TOOL_STEPS, DEFAULT_MAX_TOOL_CALLS);
    assert_eq!(SUBAGENT_DEFAULT_MAX_TOOL_STEPS, 1_024_000);
    let default_profile: SubAgentProfile = SubAgentProfile::default();
    assert_eq!(default_profile.get_max_tool_steps(), DEFAULT_MAX_TOOL_CALLS);
    let zero_steps_profile: SubAgentProfile = SubAgentProfile::new(
        "worker-zero".to_string(),
        "worker-zero".to_string(),
        "Implementer".to_string(),
        SwarmWorkspaceMode::Inherit,
        false,
    )
    .sanitized();
    assert_eq!(
        zero_steps_profile.get_max_tool_steps(),
        DEFAULT_MAX_TOOL_CALLS
    );
    let mut pinned_profile: SubAgentProfile = SubAgentProfile::new(
        "worker-pinned".to_string(),
        "worker-pinned".to_string(),
        "Reviewer".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
    );
    let _: &mut SubAgentProfile = pinned_profile.set_max_tool_steps(25);
    assert_eq!(pinned_profile.sanitized().get_max_tool_steps(), 25);
    let starter: SubAgentProfile = SwarmSession::starter_subagent_template(SUBAGENT_TEMPLATE_CODER);
    assert_eq!(starter.get_max_tool_steps(), DEFAULT_MAX_TOOL_CALLS);
    let mut directive: AiSubAgentDirective = AiSubAgentDirective::default();
    let _: &mut AiSubAgentDirective = directive
        .set_name("helper-1".to_string())
        .set_role("Builder".to_string())
        .set_brief("Investigate module".to_string());
    assert_eq!(
        directive.to_subagent_profile().get_max_tool_steps(),
        DEFAULT_MAX_TOOL_CALLS
    );
}
