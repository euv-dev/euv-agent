use super::*;

#[test]
fn parse_swarm_commands_covers_start_board_status_title_and_stop() {
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/swarm"),
        Some(ParsedChatModeCommand::SwarmStatus)
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/swarm status"),
        Some(ParsedChatModeCommand::SwarmStatus)
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/swarm board"),
        Some(ParsedChatModeCommand::SwarmBoardToggle)
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/swarm title Release Wave 10"),
        Some(ParsedChatModeCommand::SwarmTitle(
            "Release Wave 10".to_string()
        ))
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/swarm stop"),
        Some(ParsedChatModeCommand::SwarmStop)
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/swarm refactor parser and verify tests"),
        Some(ParsedChatModeCommand::SwarmStart(
            "refactor parser and verify tests".to_string()
        ))
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("hello world"),
        None
    );
    assert_eq!(SwarmBoardEngine::parse_chat_mode_command("/help"), None);
}

#[test]
fn parse_goal_commands_covers_default_budget_explicit_cap_status_and_cancel() {
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/goal"),
        Some(ParsedChatModeCommand::GoalStatus)
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/goal status"),
        Some(ParsedChatModeCommand::GoalStatus)
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/goal cancel"),
        Some(ParsedChatModeCommand::GoalCancel)
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/goal stop"),
        Some(ParsedChatModeCommand::GoalCancel)
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/goal make all tests pass"),
        Some(ParsedChatModeCommand::GoalStart {
            objective: "make all tests pass".to_string(),
            max_iterations: DEFAULT_GOAL_MAX_ITERATIONS,
        })
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/goal --max 6 fix build warnings"),
        Some(ParsedChatModeCommand::GoalStart {
            objective: "fix build warnings".to_string(),
            max_iterations: 6,
        })
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/goal 4x verify e2e suite"),
        Some(ParsedChatModeCommand::GoalStart {
            objective: "verify e2e suite".to_string(),
            max_iterations: 4,
        })
    );
}

#[test]
fn parse_loop_commands_covers_seconds_minutes_hours_counts_combinations_and_stop() {
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/loop"),
        Some(ParsedChatModeCommand::LoopStatus)
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/loop status"),
        Some(ParsedChatModeCommand::LoopStatus)
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/loop stop"),
        Some(ParsedChatModeCommand::LoopStop)
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/loop 30s check deployment health"),
        Some(ParsedChatModeCommand::LoopStart {
            prompt: "check deployment health".to_string(),
            interval_secs: 30,
            max_iterations: DEFAULT_LOOP_MAX_ITERATIONS,
        })
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/loop 5m watch ci queue"),
        Some(ParsedChatModeCommand::LoopStart {
            prompt: "watch ci queue".to_string(),
            interval_secs: 300,
            max_iterations: DEFAULT_LOOP_MAX_ITERATIONS,
        })
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/loop 1h summarize repo drift"),
        Some(ParsedChatModeCommand::LoopStart {
            prompt: "summarize repo drift".to_string(),
            interval_secs: 3_600,
            max_iterations: DEFAULT_LOOP_MAX_ITERATIONS,
        })
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/loop 5x poll benchmark latency"),
        Some(ParsedChatModeCommand::LoopStart {
            prompt: "poll benchmark latency".to_string(),
            interval_secs: DEFAULT_LOOP_INTERVAL_SECS,
            max_iterations: 5,
        })
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/loop 2x 1s ping health"),
        Some(ParsedChatModeCommand::LoopStart {
            prompt: "ping health".to_string(),
            interval_secs: 1,
            max_iterations: 2,
        })
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/loop check logs"),
        Some(ParsedChatModeCommand::LoopStart {
            prompt: "check logs".to_string(),
            interval_secs: DEFAULT_LOOP_INTERVAL_SECS,
            max_iterations: DEFAULT_LOOP_MAX_ITERATIONS,
        })
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/loop 5秒 check utf8"),
        Some(ParsedChatModeCommand::LoopStart {
            prompt: "5秒 check utf8".to_string(),
            interval_secs: DEFAULT_LOOP_INTERVAL_SECS,
            max_iterations: DEFAULT_LOOP_MAX_ITERATIONS,
        })
    );
}

#[test]
fn parse_plan_commands_covers_start_empty_and_exit() {
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/plan"),
        Some(ParsedChatModeCommand::PlanStart(String::new()))
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/plan design modular kv cache"),
        Some(ParsedChatModeCommand::PlanStart(
            "design modular kv cache".to_string()
        ))
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/plan off"),
        Some(ParsedChatModeCommand::PlanExit)
    );
    assert_eq!(
        SwarmBoardEngine::parse_chat_mode_command("/plan exit"),
        Some(ParsedChatModeCommand::PlanExit)
    );
}

#[test]
fn swarm_board_engine_manages_sequence_roster_done_and_kill_lifecycle() {
    let engine: SwarmBoardEngine = SwarmBoardEngine::create();
    assert!(!engine.is_active());
    let start_snap: SwarmBoardSnapshot =
        engine.start_swarm("Wave 10 Swarm", "Implement inline chat modes");
    assert!(engine.is_active());
    assert_eq!(start_snap.get_title(), "Wave 10 Swarm");
    assert_eq!(start_snap.get_head_seq(), 1);
    assert_eq!(start_snap.get_messages().len(), 1);
    let seq_arch: u64 = engine.add_worker("architect", "Architect", "Design chat_modes protocol");
    assert_eq!(seq_arch, 2);
    let seq_ver: u64 = engine.add_worker("verifier", "Verifier", "Verify unit tests and UI");
    assert_eq!(seq_ver, 3);
    assert!(engine.mark_worker_state("verifier", SwarmWorkerState::Waiting));
    let seq_done: u64 =
        engine.post_message("architect", "@verifier [done] Protocol module complete");
    assert_eq!(seq_done, 4);
    let delta: Vec<SwarmBoardPost> = engine.read_board(2);
    assert_eq!(delta.len(), 2);
    assert_eq!(delta[0].get_seq(), 3);
    assert_eq!(delta[1].get_seq(), 4);
    assert!(engine.kill_worker("verifier"));
    let updated_title: String = engine.set_title("Wave 10 Verified");
    assert_eq!(updated_title, "Wave 10 Verified");
    let snap: SwarmBoardSnapshot = engine.snapshot();
    assert_eq!(snap.get_title(), "Wave 10 Verified");
    assert_eq!(snap.get_head_seq(), 5);
    assert_eq!(snap.get_workers().len(), 2);
    assert_eq!(snap.get_workers()[0].get_state(), SwarmWorkerState::Done);
    assert_eq!(snap.get_workers()[1].get_state(), SwarmWorkerState::Killed);
    assert_eq!(snap.active_worker_count(), 1);
    let directive: String = engine.format_coordinator_directive("Ship Wave 10");
    assert!(directive.contains("Ship Wave 10"));
    assert!(directive.contains("[done]"));
    assert!(directive.contains("#seq"));
    engine.stop_swarm();
    assert!(!engine.is_active());
}

#[test]
fn goal_loop_evaluator_handles_complete_cancelled_auto_audit_and_limit() {
    let directive: String =
        GoalLoopEvaluator::build_goal_system_directive("Verify all tests pass", 1, 5);
    assert!(directive.contains("Iteration 1/5"));
    assert!(directive.contains("Verify all tests pass"));
    assert!(directive.contains(GOAL_COMPLETE_MARKER));
    assert!(directive.contains(GOAL_CANCELLED_MARKER));
    let complete_verdict: GoalTurnDecision = GoalLoopEvaluator::evaluate_goal_turn_output(
        "All checks passed.\n<!-- GOAL_COMPLETE -->",
        1,
        5,
    );
    assert_eq!(complete_verdict, GoalTurnDecision::Complete);
    let cancel_verdict: GoalTurnDecision = GoalLoopEvaluator::evaluate_goal_turn_output(
        "Blocked by missing secret.\n<!-- GOAL_CANCELLED -->",
        2,
        5,
    );
    assert_eq!(cancel_verdict, GoalTurnDecision::Cancelled);
    let audit_verdict: GoalTurnDecision =
        GoalLoopEvaluator::evaluate_goal_turn_output("Partial progress made.", 2, 5);
    match audit_verdict {
        GoalTurnDecision::ContinueWithAudit(prompt) => {
            assert!(prompt.contains("Iteration 3/5"));
            assert!(prompt.contains(GOAL_COMPLETE_MARKER));
        }
        other => panic!("expected ContinueWithAudit, got {other:?}"),
    }
    let limit_verdict: GoalTurnDecision =
        GoalLoopEvaluator::evaluate_goal_turn_output("Still missing verification.", 5, 5);
    assert_eq!(limit_verdict, GoalTurnDecision::ReachedLimit);
    let bounded_tick: String = GoalLoopEvaluator::build_loop_tick_prompt("Check CI", 2, 5);
    assert!(bounded_tick.contains("2/5"));
    assert!(bounded_tick.contains("Check CI"));
    let unbounded_tick: String = GoalLoopEvaluator::build_loop_tick_prompt("Check CI", 4, 0);
    assert!(unbounded_tick.contains("#4"));
    assert!(unbounded_tick.contains("Check CI"));
    let unbounded_goal: GoalTurnDecision =
        GoalLoopEvaluator::evaluate_goal_turn_output("Still working on round 10", 25, 0);
    assert!(matches!(
        unbounded_goal,
        GoalTurnDecision::ContinueWithAudit(_)
    ));

    let swarm_engine: SwarmBoardEngine = SwarmBoardEngine::create();
    let _: SwarmBoardSnapshot = swarm_engine.start_swarm("Auto Swarm", "Ship all modules");
    let _: u64 = swarm_engine.add_worker("coder", "Coder", "Implement core");
    let active_snap: SwarmBoardSnapshot = swarm_engine.snapshot();
    assert!(matches!(
        SwarmBoardEngine::evaluate_swarm_turn_output(
            "All good <!-- SWARM_COMPLETE -->",
            &active_snap,
            0
        ),
        GoalTurnDecision::ContinueWithAudit(_)
    ));
    let _: u64 = swarm_engine.post_message("coder", "[done] Finished implementation");
    let done_snap: SwarmBoardSnapshot = swarm_engine.snapshot();
    assert!(matches!(
        SwarmBoardEngine::evaluate_swarm_turn_output("Summary without sentinel", &done_snap, 0),
        GoalTurnDecision::ContinueWithAudit(_)
    ));
    assert!(matches!(
        SwarmBoardEngine::evaluate_swarm_turn_output(
            "Verified <!-- SWARM_COMPLETE -->",
            &done_snap,
            1
        ),
        GoalTurnDecision::ContinueWithAudit(_)
    ));
    assert_eq!(
        SwarmBoardEngine::evaluate_swarm_turn_output(
            "Verified <!-- SWARM_COMPLETE -->",
            &done_snap,
            0
        ),
        GoalTurnDecision::Complete
    );
    assert_eq!(
        SwarmBoardEngine::evaluate_swarm_turn_output(
            "Aborted <!-- SWARM_CANCELLED -->",
            &done_snap,
            1
        ),
        GoalTurnDecision::Cancelled
    );
}

#[test]
fn swarm_and_goal_sentinel_evaluation_ignores_code_quoted_cancel_and_prefers_final_complete() {
    let engine: SwarmBoardEngine = SwarmBoardEngine::create();
    let _: SwarmBoardSnapshot = engine.start_swarm("Sentinel Test", "Verify sentinel precedence");
    let _: u64 = engine.add_worker("coder", "Coder", "Implement");
    let _: u64 = engine.post_message("coder", "[done] Finished");
    let done_snap: SwarmBoardSnapshot = engine.snapshot();
    let quoted_reply: String = concat!(
        "We handled `<!-- SWARM_CANCELLED -->` properly.\n",
        "```markdown\n",
        "<!-- SWARM_CANCELLED -->\n",
        "```\n",
        "All verification passed.\n",
        "<!-- SWARM_COMPLETE -->"
    )
    .to_string();
    assert_eq!(
        SwarmBoardEngine::evaluate_swarm_turn_output(&quoted_reply, &done_snap, 0),
        GoalTurnDecision::Complete
    );
    let goal_quoted: String = concat!(
        "Note: only emit `<!-- GOAL_CANCELLED -->` if impossible.\n",
        "All checks verified.\n",
        "<!-- GOAL_COMPLETE -->"
    )
    .to_string();
    assert_eq!(
        GoalLoopEvaluator::evaluate_goal_turn_output(&goal_quoted, 1, 5),
        GoalTurnDecision::Complete
    );
    let only_quoted_cancel: String =
        "Docs mention `<!-- SWARM_CANCELLED -->` in inline code.".to_string();
    assert!(matches!(
        SwarmBoardEngine::evaluate_swarm_turn_output(&only_quoted_cancel, &done_snap, 0),
        GoalTurnDecision::ContinueWithAudit(_)
    ));
}

#[test]
fn strip_sentinel_markers_and_streaming_preserve_code_spans_and_hide_partial_suffix() {
    let raw: &str = concat!(
        "Task complete.\n",
        "Inline docs keep `<!-- SWARM_CANCELLED -->` intact.\n",
        "```html\n",
        "<!-- GOAL_COMPLETE -->\n",
        "```\n",
        "<!-- SWARM_CANCELLED -->\n",
        "<!-- SWARM_COMPLETE -->\n",
        "<!-- GOAL_COMPLETE -->\n",
        "<!-- GOAL_CANCELLED -->"
    );
    let cleaned: String = SwarmBoardEngine::strip_sentinel_markers(raw);
    assert!(cleaned.contains("Task complete."));
    assert!(cleaned.contains("`<!-- SWARM_CANCELLED -->`"));
    assert!(cleaned.contains("```html\n<!-- GOAL_COMPLETE -->\n```"));
    assert!(!cleaned.ends_with("<!-- GOAL_CANCELLED -->"));
    assert!(!cleaned.contains("\n<!-- SWARM_CANCELLED -->"));
    assert!(!cleaned.contains("\n<!-- SWARM_COMPLETE -->"));
    let partial_stream: &str = "Finished work.\n<!-- SWARM_CANC";
    let streamed: String = SwarmBoardEngine::strip_sentinel_markers_streaming(partial_stream);
    assert_eq!(streamed, "Finished work.");
    let partial_goal: &str = "All done <!-- GOAL_COM";
    let streamed_goal: String = SwarmBoardEngine::strip_sentinel_markers_streaming(partial_goal);
    assert_eq!(streamed_goal, "All done");
    let plain_comment: &str = "Hello world";
    assert_eq!(
        SwarmBoardEngine::strip_sentinel_markers_streaming(plain_comment),
        "Hello world"
    );
}

#[test]
fn strip_sentinel_markers_streaming_handles_cjk_and_emoji_utf8_boundaries() {
    let exact_live_crash: &str = "你好世界天气晴今天天气真不错呀";
    assert_eq!(exact_live_crash.len(), 45);
    assert_eq!(
        SwarmBoardEngine::strip_sentinel_markers_streaming(exact_live_crash),
        exact_live_crash
    );
    let partial_cjk_sentinel: &str = "你好世界今天天气真不错<!-- SWARM";
    assert_eq!(
        SwarmBoardEngine::strip_sentinel_markers_streaming(partial_cjk_sentinel),
        "你好世界今天天气真不错"
    );
    let full_cjk_sentinel: &str = "你好世界今天天气真不错\n<!-- GOAL_COMPLETE -->";
    assert_eq!(
        SwarmBoardEngine::strip_sentinel_markers_streaming(full_cjk_sentinel),
        "你好世界今天天气真不错"
    );
    let emoji_partial: &str = "🚀✨🎉你好世界今天天气真不错🚀✨🎉<!-- GOAL_CANC";
    assert_eq!(
        SwarmBoardEngine::strip_sentinel_markers_streaming(emoji_partial),
        "🚀✨🎉你好世界今天天气真不错🚀✨🎉"
    );
    let screenshot_reply: &str = "你好，我在听。今天想聊点什么？";
    assert_eq!(screenshot_reply.len(), 45);
    assert!(!screenshot_reply.is_char_boundary(22));
    assert_eq!(
        SwarmBoardEngine::strip_sentinel_markers_streaming(screenshot_reply),
        screenshot_reply
    );
    let mut prefix: String = String::new();
    for ch in screenshot_reply.chars() {
        prefix.push(ch);
        assert_eq!(
            SwarmBoardEngine::strip_sentinel_markers_streaming(&prefix),
            prefix
        );
    }
}
