use super::*;

#[test]
fn default_chat_execution_mode_is_standard_and_serde_round_trips() {
    let default_mode: ChatExecutionMode = ChatExecutionMode::default();
    assert_eq!(default_mode, ChatExecutionMode::Standard);
    assert!(!default_mode.is_active());
    assert_eq!(default_mode.mode_label(), CHAT_MODE_LABEL_STANDARD);
    assert!(default_mode.summary_text().is_empty());
    let json_text: String = to_string(&default_mode).unwrap();
    let decoded: ChatExecutionMode = from_str(&json_text).unwrap();
    assert_eq!(decoded, default_mode);
}

#[test]
fn chat_execution_mode_badges_and_swarm_board_toggle_behave_accurately() {
    let mut swarm: ChatExecutionMode = ChatExecutionMode::Swarm {
        title: "Wave 10".to_string(),
        board_open: false,
    };
    assert!(swarm.is_active());
    assert!(swarm.is_swarm());
    assert!(!swarm.is_swarm_board_open());
    assert_eq!(swarm.badge_label(), "Swarm");
    assert_eq!(swarm.summary_text(), "Wave 10");
    assert!(swarm.toggle_swarm_board());
    assert!(swarm.is_swarm_board_open());
    assert!(!swarm.toggle_swarm_board());
    let goal: ChatExecutionMode = ChatExecutionMode::Goal {
        objective: "Ship release cleanly".to_string(),
        iteration: 2,
        max_iterations: 12,
        verified: false,
    };
    assert_eq!(goal.badge_label(), "Goal · 2/12");
    let verified_goal: ChatExecutionMode = ChatExecutionMode::Goal {
        objective: "Ship release cleanly".to_string(),
        iteration: 3,
        max_iterations: 12,
        verified: true,
    };
    assert_eq!(verified_goal.badge_label(), "Goal · Verified");
    let loop_unlimited: ChatExecutionMode = ChatExecutionMode::Loop {
        prompt: "Check CI".to_string(),
        interval_secs: 30,
        max_iterations: 0,
        completed_runs: 3,
        next_tick_epoch_secs: 1000,
    };
    assert_eq!(loop_unlimited.badge_label(), "Loop · #3 · 30s");
    let loop_bounded: ChatExecutionMode = ChatExecutionMode::Loop {
        prompt: "Check CI".to_string(),
        interval_secs: 300,
        max_iterations: 5,
        completed_runs: 2,
        next_tick_epoch_secs: 2000,
    };
    assert_eq!(loop_bounded.badge_label(), "Loop · 2/5 · 5m");
    let loop_hourly: ChatExecutionMode = ChatExecutionMode::Loop {
        prompt: "Hourly digest".to_string(),
        interval_secs: 3600,
        max_iterations: 0,
        completed_runs: 1,
        next_tick_epoch_secs: 3600,
    };
    assert_eq!(loop_hourly.badge_label(), "Loop · #1 · 1h");
    let plan: ChatExecutionMode = ChatExecutionMode::Plan {
        objective: String::new(),
    };
    assert!(plan.is_read_only());
    assert!(!plan.summary_text().is_empty());
}

#[test]
fn swarm_board_snapshot_counts_workers_and_round_trips_json() {
    let workers: Vec<SwarmWorkerEntry> = vec![
        SwarmWorkerEntry::new(
            "architect".to_string(),
            "Architect".to_string(),
            SwarmWorkerState::Working,
            "Design schema".to_string(),
            2,
        ),
        SwarmWorkerEntry::new(
            "verifier".to_string(),
            "Verifier".to_string(),
            SwarmWorkerState::Done,
            "Audit tests".to_string(),
            3,
        ),
        SwarmWorkerEntry::new(
            "stale".to_string(),
            "Helper".to_string(),
            SwarmWorkerState::Killed,
            "Old task".to_string(),
            1,
        ),
    ];
    let posts: Vec<SwarmBoardPost> = vec![SwarmBoardPost::new(
        1,
        SWARM_BOARD_COORDINATOR_SENDER.to_string(),
        "Start swarm".to_string(),
        "12:00:00".to_string(),
    )];
    let snap: SwarmBoardSnapshot =
        SwarmBoardSnapshot::new("Release Swarm".to_string(), 3, workers, posts);
    assert_eq!(snap.active_worker_count(), 2);
    assert_eq!(snap.working_worker_count(), 1);
    assert_eq!(SwarmWorkerState::Working.display_label(), "Working");
    assert!(!SwarmWorkerState::Waiting.is_terminal());
    assert!(SwarmWorkerState::Done.is_terminal());
    assert!(SwarmWorkerState::Killed.is_terminal());
    let raw_json: String = to_string(&snap).unwrap();
    let restored: SwarmBoardSnapshot = from_str(&raw_json).unwrap();
    assert_eq!(restored, snap);
}
