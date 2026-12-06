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
