use super::*;

fn make_test_call(
    id: &str,
    msg_id: &str,
    category: AgentCallCategory,
    source_label: &str,
    name: &str,
    status_ms: (AgentCallStatus, u64),
    output: &str,
) -> AgentCallRecord {
    let (status, duration_ms): (AgentCallStatus, u64) = status_ms;
    let mut rec: AgentCallRecord = AgentCallRecord::new(
        id.to_string(),
        category,
        source_label.to_string(),
        name.to_string(),
        "{}".to_string(),
        status,
    );
    let _: &mut AgentCallRecord = rec
        .set_message_id(msg_id.to_string())
        .set_duration_ms(duration_ms)
        .set_output_text(output.to_string())
        .set_timestamp("12:00:00".to_string());
    rec
}

fn is_visible_in_scene(tree: &SceneTree, nid: NodeId) -> bool {
    let mut cur: Option<NodeId> = Some(nid);
    while let Some(id) = cur {
        let Some(node) = tree.get_node(id) else {
            return false;
        };
        if !node.get_alive() || node.style_ref().get_layout().get_display() == Display::None {
            return false;
        }
        cur = node.parent_id();
    }
    true
}

fn find_visible_button_by_label(tree: &SceneTree, needle: &str) -> Vec<(NodeId, Rect)> {
    let mut hits: Vec<(NodeId, Rect)> = Vec::new();
    for (idx, node) in tree.get_nodes().iter().enumerate() {
        if !node.get_alive() {
            continue;
        }
        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
        if !is_visible_in_scene(tree, nid) {
            continue;
        }
        if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
            matches!(a.get_role(), A11yRole::Button | A11yRole::Tab)
                && a.get_label().contains(needle)
        }) && let Some(bounds) = tree.node_screen_bounds(nid)
        {
            hits.push((nid, bounds));
        }
    }
    hits
}

fn create_isolated_topology_app(ws: &Path, height: u32) -> (App, AgentClientState) {
    let home: PathBuf = ws.join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        height,
        ws.to_path_buf(),
        PermissionMode::AutoSafe,
    );
    AgentClientState::create_app_for_platform_with_home(spec, Some(home)).unwrap()
}

fn click_run_details(app: &mut App) {
    let _: FrameStats = settle_app_animations(app);
}

fn has_visible_text(tree: &SceneTree, needle: &str) -> bool {
    for (idx, node) in tree.get_nodes().iter().enumerate() {
        if !node.get_alive() {
            continue;
        }
        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
        if !is_visible_in_scene(tree, nid) {
            continue;
        }
        if let NodeKind::Text(txt) = node.get_kind()
            && txt.contains(needle)
        {
            return true;
        }
    }
    false
}

fn assert_zero_ui_anomaly_errors(app: &mut App, label: &str) {
    let _: FrameStats = settle_app_animations(app);
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(app, &UiAnomalyAuditConfig::default());
    let errs: Vec<&UiAnomalyFinding> = report
        .get_findings()
        .iter()
        .filter(|f: &&UiAnomalyFinding| f.get_severity() == UiAnomalySeverity::Error)
        .collect();
    assert!(
        errs.is_empty(),
        "{label}: expected 0 UI anomaly errors, got {}: {errs:#?}",
        errs.len()
    );
}

#[test]
fn group_timeline_call_bursts_collapses_consecutive_runs_and_preserves_single_calls() {
    let timeline: Vec<ChatTimelineSegment> = vec![
        ChatTimelineSegment::Text {
            markdown: "Intro text".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "c1".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "c2".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "c3".to_string(),
        },
        ChatTimelineSegment::Reasoning {
            text: "Hidden thought".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "c4".to_string(),
        },
        ChatTimelineSegment::Text {
            markdown: "Mid text".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "c5".to_string(),
        },
    ];
    let avail: BTreeSet<String> = ["c1", "c2", "c3", "c4", "c5"]
        .into_iter()
        .map(|s: &str| s.to_string())
        .collect();
    let units_full: Vec<ChatTimelineRenderUnit> =
        group_timeline_call_bursts("m1", &timeline, |cid: &str| avail.contains(cid), true, true);
    assert_eq!(units_full.len(), 6);
    assert_eq!(units_full[0], ChatTimelineRenderUnit::Segment(0));
    assert_eq!(
        units_full[1],
        ChatTimelineRenderUnit::CallBurst {
            group_id: "m1:burst:1".to_string(),
            call_ids: vec!["c1".to_string(), "c2".to_string(), "c3".to_string()],
        }
    );
    assert_eq!(units_full[2], ChatTimelineRenderUnit::Segment(4));
    assert_eq!(
        units_full[3],
        ChatTimelineRenderUnit::SingleCall("c4".to_string())
    );
    assert_eq!(units_full[4], ChatTimelineRenderUnit::Segment(6));
    assert_eq!(
        units_full[5],
        ChatTimelineRenderUnit::SingleCall("c5".to_string())
    );
    let units_no_reasoning: Vec<ChatTimelineRenderUnit> = group_timeline_call_bursts(
        "m1",
        &timeline,
        |cid: &str| avail.contains(cid),
        true,
        false,
    );
    assert_eq!(units_no_reasoning.len(), 4);
    assert_eq!(
        units_no_reasoning[1],
        ChatTimelineRenderUnit::CallBurst {
            group_id: "m1:burst:1".to_string(),
            call_ids: vec![
                "c1".to_string(),
                "c2".to_string(),
                "c3".to_string(),
                "c4".to_string(),
            ],
        }
    );
    let units_ai_only: Vec<ChatTimelineRenderUnit> = group_timeline_call_bursts(
        "m1",
        &timeline,
        |cid: &str| avail.contains(cid),
        false,
        false,
    );
    assert_eq!(
        units_ai_only,
        vec![
            ChatTimelineRenderUnit::Segment(0),
            ChatTimelineRenderUnit::Segment(6),
        ]
    );
    assert_eq!(group_trailing_call_burst("m1", Vec::new()), None);
    assert_eq!(
        group_trailing_call_burst("m1", vec!["t1".to_string()]),
        Some(ChatTimelineRenderUnit::SingleCall("t1".to_string()))
    );
    assert_eq!(
        group_trailing_call_burst("m1", vec!["t1".to_string(), "t2".to_string()]),
        Some(ChatTimelineRenderUnit::CallBurst {
            group_id: "m1:burst:tail".to_string(),
            call_ids: vec!["t1".to_string(), "t2".to_string()],
        })
    );
}

#[test]
fn resolve_smart_chat_auto_scroll_holds_turn_start_when_reply_exceeds_viewport() {
    assert_eq!(
        resolve_smart_chat_auto_scroll(false, 100.0, 600.0, 1400.0, Some(300.0)),
        SmartScrollAction::UserScrolledAway
    );
    assert_eq!(
        resolve_smart_chat_auto_scroll(true, 100.0, 0.0, 1400.0, Some(300.0)),
        SmartScrollAction::FollowBottom
    );
    assert_eq!(
        resolve_smart_chat_auto_scroll(true, 100.0, 600.0, 800.0, None),
        SmartScrollAction::FollowBottom
    );
    assert_eq!(
        resolve_smart_chat_auto_scroll(true, 200.0, 600.0, 800.0, Some(300.0)),
        SmartScrollAction::FollowBottom
    );
    assert_eq!(
        resolve_smart_chat_auto_scroll(true, 300.0, 600.0, 1200.0, Some(300.0)),
        SmartScrollAction::HoldTurnStart
    );
    assert!(!compute_chat_has_unread_below(
        SmartScrollAction::FollowBottom,
        590.0,
        600.0,
        1200.0,
        true
    ));
    assert!(compute_chat_has_unread_below(
        SmartScrollAction::HoldTurnStart,
        300.0,
        600.0,
        1200.0,
        true
    ));
    assert!(!compute_chat_has_unread_below(
        SmartScrollAction::HoldTurnStart,
        580.0,
        600.0,
        1200.0,
        true
    ));
    assert!(compute_chat_has_unread_below(
        SmartScrollAction::UserScrolledAway,
        100.0,
        600.0,
        1200.0,
        true
    ));
}

#[test]
fn build_session_call_topology_constructs_layered_graph_and_updates_live() {
    let empty_graph: AgentCallTopologyGraph =
        build_session_call_topology("gpt-5", &[], &[], &SwarmBoardSnapshot::default(), &[]);
    assert_eq!(empty_graph.get_nodes().len(), 1);
    assert!(empty_graph.get_edges().is_empty());
    assert!(!empty_graph.get_live_active());
    assert_eq!(
        empty_graph.get_nodes()[0].get_layer(),
        TopologyNodeLayer::Coordinator
    );
    assert_eq!(
        empty_graph.get_nodes()[0].get_status(),
        TopologyNodeStatus::Idle
    );
    let persisted: Vec<AgentCallRecord> = vec![
        make_test_call(
            "p1",
            "m1",
            AgentCallCategory::ToolCall,
            "builtin",
            "read_file",
            (AgentCallStatus::Succeeded, 45),
            "file contents",
        ),
        make_test_call(
            "p2",
            "m1",
            AgentCallCategory::ToolCall,
            "builtin",
            "run_command",
            (AgentCallStatus::Failed, 180),
            "exit status 1",
        ),
        make_test_call(
            "p3",
            "m1",
            AgentCallCategory::McpCall,
            "github-mcp",
            "list_prs",
            (AgentCallStatus::Succeeded, 120),
            "[]",
        ),
        make_test_call(
            "p4",
            "m1",
            AgentCallCategory::SkillLoad,
            "skill",
            "rust-standards",
            (AgentCallStatus::Succeeded, 15),
            "loaded",
        ),
        make_test_call(
            "p5",
            "m1",
            AgentCallCategory::ClientControl,
            "client",
            "client_camera_snap",
            (AgentCallStatus::Succeeded, 90),
            "frame ok",
        ),
        make_test_call(
            "p6",
            "m1",
            AgentCallCategory::ToolCall,
            "a2a",
            "a2a_send_task",
            (AgentCallStatus::Succeeded, 210),
            "delegated",
        ),
    ];
    let live: Vec<AgentCallRecord> = vec![make_test_call(
        "s1",
        "",
        AgentCallCategory::ToolCall,
        "builtin",
        "search_web",
        (AgentCallStatus::Running, 0),
        "",
    )];
    let swarm: SwarmBoardSnapshot = SwarmBoardSnapshot::new(
        "Refactor Sprint".to_string(),
        3,
        vec![
            SwarmWorkerEntry::new(
                "architect".to_string(),
                "Architect".to_string(),
                SwarmWorkerState::Working,
                "Design API".to_string(),
                2,
            ),
            SwarmWorkerEntry::new(
                "verifier".to_string(),
                "Verifier".to_string(),
                SwarmWorkerState::Done,
                "Run tests".to_string(),
                3,
            ),
        ],
        vec![
            SwarmBoardPost::new(
                1,
                "coordinator".to_string(),
                "@architect draft design".to_string(),
                "12:00:01".to_string(),
            ),
            SwarmBoardPost::new(
                2,
                "architect".to_string(),
                "@verifier please check".to_string(),
                "12:00:02".to_string(),
            ),
            SwarmBoardPost::new(
                3,
                "verifier".to_string(),
                "@coordinator [done] all green".to_string(),
                "12:00:03".to_string(),
            ),
        ],
    );
    let mut peer: A2aPeerProfile = A2aPeerProfile::default();
    let _: &mut A2aPeerProfile = peer
        .set_id("remote-coder".to_string())
        .set_name("Remote Coder".to_string())
        .set_url("https://agent.example/a2a".to_string())
        .set_enabled(true);
    let graph: AgentCallTopologyGraph =
        build_session_call_topology("claude-sonnet-4", &persisted, &live, &swarm, &[peer]);
    assert!(graph.get_live_active());
    assert!(graph.get_nodes().len() >= 8);
    assert!(graph.get_edges().len() >= 7);
    let layers: BTreeSet<TopologyNodeLayer> = graph
        .get_nodes()
        .iter()
        .map(|n: &AgentTopologyNode| n.get_layer())
        .collect();
    assert!(layers.contains(&TopologyNodeLayer::Coordinator));
    assert!(layers.contains(&TopologyNodeLayer::AgentPeer));
    assert!(layers.contains(&TopologyNodeLayer::ToolDomain));
    for node in graph.get_nodes().iter() {
        assert!(node.get_norm_x() > 0.0 && node.get_norm_x() < 1.0);
        assert!(node.get_norm_y() > 0.0 && node.get_norm_y() < 1.0);
    }
    let has_worker_edge: bool = graph.get_edges().iter().any(|e: &AgentTopologyEdge| {
        e.get_from_id() == "swarm:architect" && e.get_to_id() == "swarm:verifier"
    });
    assert!(has_worker_edge);
    let has_live_web_edge: bool = graph
        .get_edges()
        .iter()
        .any(|e: &AgentTopologyEdge| e.get_to_id() == "domain:web" && e.get_active_running());
    assert!(has_live_web_edge);
    let bounds: Rect = Rect::new(0.0, 0.0, 640.0, 240.0);
    let coord_node: &AgentTopologyNode = &graph.get_nodes()[0];
    let coord_rect: Rect = compute_topology_node_rect(coord_node, bounds);
    let hit: Option<String> = hit_test_topology_node(
        &graph,
        bounds,
        Point::new(
            coord_rect.get_x() + coord_rect.get_width() * 0.5,
            coord_rect.get_y() + coord_rect.get_height() * 0.5,
        ),
    );
    assert_eq!(hit.as_deref(), Some("coordinator"));
    assert_eq!(
        hit_test_topology_node(&graph, bounds, Point::new(-50.0, -50.0)),
        None
    );
}

#[test]
fn mounted_chat_collapses_tool_burst_expands_on_toggle_and_passes_ui_audit() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("chat-ux-burst-ws");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = create_isolated_topology_app(&ws, 760);
    state.set_ui_locale(AppLocale::En);
    state.set_chat_output_level(ChatOutputLevel::FullProcess);
    let mut records: Vec<AgentCallRecord> = Vec::new();
    let mut timeline: Vec<ChatTimelineSegment> = vec![ChatTimelineSegment::Text {
        markdown: "ANCHOR_INTRO_LINE".to_string(),
    }];
    for idx in 1..=8 {
        let cid: String = format!("burst-call-{idx}");
        let rec: AgentCallRecord = make_test_call(
            &cid,
            "msg-burst-1",
            AgentCallCategory::ToolCall,
            "builtin",
            "read_file",
            (AgentCallStatus::Succeeded, 120),
            "ok",
        );
        records.push(rec);
        timeline.push(ChatTimelineSegment::Call { call_id: cid });
    }
    timeline.push(ChatTimelineSegment::Text {
        markdown: "FINAL_SUMMARY_LINE".to_string(),
    });
    let mut msg: ChatMessageData = ChatMessageData::new(
        "msg-burst-1".to_string(),
        ChatRole::Assistant,
        "Agent".to_string(),
        "ANCHOR_INTRO_LINE\n\nFINAL_SUMMARY_LINE".to_string(),
        "12:00:00".to_string(),
    );
    let _: &mut ChatMessageData = msg.set_token_usage("42 tok".to_string());
    let _: bool = state.get_chat_messages().set(vec![msg]);
    let _: bool = state.get_thread_call_records().set(records);
    let mut tl_map: BTreeMap<String, Vec<ChatTimelineSegment>> = BTreeMap::new();
    let _: Option<Vec<ChatTimelineSegment>> = tl_map.insert("msg-burst-1".to_string(), timeline);
    let _: bool = state.get_message_timelines().set(tl_map);
    let _: FrameStats = settle_app_animations(&mut app);
    let burst_btns: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "8 steps"),
        Vec::new(),
    );
    let individual_before: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "read_file"),
        Vec::new(),
    );
    assert_eq!(burst_btns.len(), 1);
    assert!(
        burst_btns[0].1.get_height() <= 46.0,
        "collapsed burst bar must stay compact, got {}px",
        burst_btns[0].1.get_height()
    );
    assert!(
        individual_before.is_empty(),
        "individual tool call cards must be hidden while burst is collapsed"
    );
    assert_zero_ui_anomaly_errors(&mut app, "collapsed-burst");
    state.toggle_call_group_expanded("msg-burst-1:burst:1");
    let _: FrameStats = settle_app_animations(&mut app);
    let individual_after: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "read_file"),
        Vec::new(),
    );
    assert_eq!(individual_after.len(), 8);
    assert_zero_ui_anomaly_errors(&mut app, "expanded-burst");
    state.toggle_call_group_expanded("msg-burst-1:burst:1");
    let _: FrameStats = settle_app_animations(&mut app);
    let individual_collapsed: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "read_file"),
        Vec::new(),
    );
    assert!(individual_collapsed.is_empty());
}

#[test]
fn mounted_chat_topology_inspector_renders_live_graph_and_node_details_with_zero_anomalies() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("chat-ux-topo-ws");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        800,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    let _: bool = state.get_active_locale().set(AppLocale::En);
    let _: bool = state.get_thread_call_records().set(vec![
        make_test_call(
            "t1",
            "m1",
            AgentCallCategory::ToolCall,
            "builtin",
            "read_file",
            (AgentCallStatus::Succeeded, 55),
            "fn main() {}",
        ),
        make_test_call(
            "t2",
            "m1",
            AgentCallCategory::McpCall,
            "docs-mcp",
            "query_docs",
            (AgentCallStatus::Succeeded, 95),
            "matched 3 docs",
        ),
    ]);
    let _: bool = state
        .get_swarm_board_snapshot()
        .set(SwarmBoardSnapshot::new(
            "Live Topology".to_string(),
            1,
            vec![SwarmWorkerEntry::new(
                "reviewer".to_string(),
                "Reviewer".to_string(),
                SwarmWorkerState::Working,
                "Audit diff".to_string(),
                1,
            )],
            vec![SwarmBoardPost::new(
                1,
                "coordinator".to_string(),
                "@reviewer check changes".to_string(),
                "12:01:00".to_string(),
            )],
        ));
    state.toggle_chat_inspector_tab(ChatInspectorTab::Topology);
    assert_eq!(
        state.get_chat_inspector_tab().get_untracked(),
        Some(ChatInspectorTab::Topology)
    );
    assert_zero_ui_anomaly_errors(&mut app, "topology-desktop-open");
    let has_title: bool = app.get_scene().with_read(
        |tree: &SceneTree| has_visible_text(tree, "Agent Call Topology"),
        false,
    );
    assert!(has_title);
    let _: bool = state.get_streaming_call_records().set(vec![make_test_call(
        "t-live",
        "",
        AgentCallCategory::ToolCall,
        "builtin",
        "run_command",
        (AgentCallStatus::Running, 0),
        "",
    )]);
    let _: bool = state.get_composer_streaming().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    let has_live_badge: bool = app
        .get_scene()
        .with_read(|tree: &SceneTree| has_visible_text(tree, "LIVE"), false);
    assert!(has_live_badge);
    state.select_topology_node(Some("domain:fs".to_string()));
    let _: FrameStats = settle_app_animations(&mut app);
    let has_detail_target: bool = app.get_scene().with_read(
        |tree: &SceneTree| has_visible_text(tree, "read_file"),
        false,
    );
    assert!(has_detail_target);
    assert_zero_ui_anomaly_errors(&mut app, "topology-desktop-selected-live");
    let (mut mob_app, mob_state): (App, AgentClientState) =
        AgentClientState::create_app_with_viewport(
            true,
            RenderMode::Software,
            390,
            844,
            1.0,
            ws.clone(),
            PermissionMode::AutoSafe,
        )
        .unwrap();
    let _: bool = mob_state.get_active_locale().set(AppLocale::En);
    let _: bool = mob_state.get_thread_call_records().set(vec![make_test_call(
        "tm1",
        "m1",
        AgentCallCategory::ToolCall,
        "builtin",
        "read_file",
        (AgentCallStatus::Succeeded, 40),
        "ok",
    )]);
    mob_state.toggle_chat_inspector_tab(ChatInspectorTab::Topology);
    assert_zero_ui_anomaly_errors(&mut mob_app, "topology-mobile-open");
}

#[test]
fn mounted_topology_wide_unicode_card_text_fits_single_line_and_preserves_hit_regions() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("chat-ux-wide-topology-ws");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = create_isolated_topology_app(&ws, 920);
    state.set_ui_locale(AppLocale::En);
    state.set_chat_output_level(ChatOutputLevel::FullProcess);
    state.toggle_chat_inspector_tab(ChatInspectorTab::Topology);
    let wide_schedule: &str = "调度日程安排WWWWWWWW👨‍💻";
    let wide_worker: &str = "调度代理WWWWWWWW👨‍💻";
    let wide_role: &str = "调度评审WWWWWWWW👨‍💻";
    let wide_peer: &str = "远程评审调度WWWWWWWWWW👨‍💻";
    let wide_mcp: &str = "MCP文档服务调度WWWWWWWWWW👨‍💻";
    let _: bool = state.get_scheduled_tasks().set(vec![
        ScheduledAgentTask::new(
            "wide-schedule".to_string(),
            wide_schedule.to_string(),
            "wide schedule prompt".to_string(),
            300,
            true,
        ),
        ScheduledAgentTask::new(
            "daily".to_string(),
            "Daily".to_string(),
            "normal schedule prompt".to_string(),
            600,
            true,
        ),
    ]);
    let worker: SwarmWorkerEntry = SwarmWorkerEntry::new(
        wide_worker.to_string(),
        wide_role.to_string(),
        SwarmWorkerState::Working,
        "wide worker brief".to_string(),
        1,
    );
    let _: bool = state
        .get_swarm_board_snapshot()
        .set(SwarmBoardSnapshot::new(
            "Wide Swarm".to_string(),
            1,
            vec![worker],
            Vec::new(),
        ));
    let mut peer: A2aPeerProfile = A2aPeerProfile::default();
    let _: &mut A2aPeerProfile = peer
        .set_id("wide-peer".to_string())
        .set_name(wide_peer.to_string())
        .set_url("https://agent.example/wide".to_string())
        .set_enabled(true);
    let _: bool = state.get_a2a_peers().set(vec![peer]);
    let _: bool = state.get_thread_call_records().set(vec![make_test_call(
        "wide-mcp-call",
        "m1",
        AgentCallCategory::McpCall,
        wide_mcp,
        "query_docs",
        (AgentCallStatus::Succeeded, 12),
        "wide mcp output",
    )]);
    let _: FrameStats = settle_app_animations(&mut app);
    let graph: AgentCallTopologyGraph = build_session_call_topology_for_state(&state);
    let wide_worker_id: String = format!("swarm:{wide_worker}");
    assert_eq!(
        topology_node(&graph, "sched:wide-schedule").get_label(),
        wide_schedule
    );
    assert_eq!(
        topology_node(&graph, wide_worker_id.as_str()).get_label(),
        wide_worker
    );
    assert_eq!(
        topology_node(&graph, wide_worker_id.as_str()).get_role_badge(),
        wide_role
    );
    assert_eq!(
        topology_node(&graph, "a2a:wide-peer").get_label(),
        wide_peer
    );
    let mcp_node: &AgentTopologyNode = graph
        .get_nodes()
        .iter()
        .find(|node: &&AgentTopologyNode| node.get_label() == wide_mcp)
        .unwrap_or_else(|| panic!("missing wide MCP topology node: {graph:#?}"));
    assert_eq!(mcp_node.get_label(), wide_mcp);
    let (canvas_bounds, painter): (Rect, CanvasDrawCallback) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !matches!(node.get_kind(), NodeKind::Canvas(_))
                        || !is_visible_in_scene(tree, nid)
                    {
                        continue;
                    }
                    let Some(props) = node.a11y_props_ref() else {
                        continue;
                    };
                    if props.get_label() != "Live agent call topology graph" {
                        continue;
                    }
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && let Some(callback) = node.canvas_callback()
                    {
                        return Some((bounds, callback));
                    }
                }
                None
            },
            None,
        )
        .expect("mounted topology canvas");
    let viewport: Size = Size::new(1280.0, 920.0);
    let tolerance: f32 = UiAnomalyAuditConfig::default().get_painted_text_overlap_tolerance();
    for scale in [1.0_f32, 2.0] {
        let mut topology_dl: DisplayList = DisplayList::default();
        topology_dl.reset(viewport, scale);
        let _: () = SystemFontInfo::with_native_text_metrics(true, scale, || {
            painter.borrow_mut()(canvas_bounds, &mut topology_dl);
        });
        for use_native in [true, false] {
            let findings: Vec<UiAnomalyFinding> =
                UiAnomalyAuditor::audit_painted_text_overlaps_with_mode(
                    &topology_dl,
                    Rect::new(0.0, 0.0, viewport.get_width(), viewport.get_height()),
                    scale,
                    tolerance,
                    use_native,
                );
            assert!(
                findings.is_empty(),
                "scale={scale}, native={use_native}: {findings:#?}"
            );
        }
        let mut text_run_count: usize = 0;
        for command in topology_dl.get_commands() {
            if let DrawCommand::TextRun { rect, text, style } = command {
                text_run_count += 1;
                assert!(!text.contains('\n') && !text.contains('\r'), "{text:?}");
                for use_native in [true, false] {
                    let layout: TextLayoutResult =
                        SystemFontInfo::with_native_text_metrics(use_native, scale, || {
                            DeterministicTextMeasurer.measure(text, *style, Some(rect.get_width()))
                        });
                    assert_eq!(
                        layout.get_lines().len(),
                        1,
                        "scale={scale}, native={use_native}, text={text:?}, rect={rect:?}"
                    );
                    assert!(
                        layout.get_size().get_width() <= rect.get_width(),
                        "scale={scale}, native={use_native}, text={text:?}, width={} > {}",
                        layout.get_size().get_width(),
                        rect.get_width()
                    );
                }
            }
        }
        assert_eq!(
            text_run_count,
            graph.get_nodes().len() * 2,
            "expected one title and one meta run per topology card"
        );
        assert!(topology_dl.get_commands().iter().any(
            |command: &DrawCommand| matches!(command, DrawCommand::TextRun { text, .. } if text == "Daily")
        ));
        for original in [wide_schedule, wide_worker, wide_role, wide_peer, wide_mcp] {
            assert!(topology_dl.get_commands().iter().any(
                |command: &DrawCommand| matches!(command, DrawCommand::TextRun { text, style, .. }
                    if text.starts_with(original) && style.get_overflow() == TextOverflow::Ellipsis)
            ), "lost source label before font selection: {original}");
        }
    }
    let layout: BTreeMap<String, Rect> = compute_topology_dag_layout(&graph, canvas_bounds);
    for node in graph.get_nodes() {
        let rect: Rect = *layout
            .get(node.get_id().as_str())
            .expect("topology card rectangle");
        let hit: Option<String> = hit_test_topology_node(
            &graph,
            canvas_bounds,
            Point::new(
                rect.get_x() + rect.get_width() * 0.5,
                rect.get_y() + rect.get_height() * 0.5,
            ),
        );
        assert_eq!(hit.as_deref(), Some(node.get_id().as_str()));
    }
    assert_zero_ui_anomaly_errors(&mut app, "wide-unicode-topology-cards");
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn mounted_chat_smart_scroll_holds_turn_start_and_shows_jump_to_latest_pill() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("chat-ux-scroll-ws");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        420,
        620,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    let _: bool = state.get_active_locale().set(AppLocale::En);
    let user_msg: ChatMessageData = ChatMessageData::new(
        "u-1".to_string(),
        ChatRole::User,
        "You".to_string(),
        "Explain the entire architecture in great detail.".to_string(),
        "12:00:00".to_string(),
    );
    let _: bool = state.get_chat_messages().set(vec![user_msg]);
    let _: FrameStats = settle_app_animations(&mut app);
    let mut long_reply: String = String::from("TURN_START_MARKER_ALPHA\n\n");
    for line_idx in 0..45 {
        long_reply.push_str(&format!(
            "Paragraph {line_idx}: Detailed architecture walkthrough covering layout, reactivity, GPU rendering, and streaming.\n\n"
        ));
    }
    long_reply.push_str("TURN_END_MARKER_OMEGA");
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state.get_streaming_msg_content().set(long_reply);
    let _: FrameStats = settle_app_animations(&mut app);
    let pill_hits: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "Jump to latest"),
        Vec::new(),
    );
    assert_eq!(
        pill_hits.len(),
        1,
        "floating Jump to Latest pill must appear when active turn exceeds viewport"
    );
    assert_zero_ui_anomaly_errors(&mut app, "smart-scroll-hold-with-pill");
    let pill_rect: Rect = pill_hits[0].1;
    let cx: f32 = pill_rect.get_x() + pill_rect.get_width() * 0.5;
    let cy: f32 = pill_rect.get_y() + pill_rect.get_height() * 0.5;
    let wid: WindowId = app.get_window_state().get_id();
    let click_ev: PointerEvent = PointerEvent::mouse(cx, cy);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, click_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, click_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, click_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    let pill_after_click: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "Jump to latest"),
        Vec::new(),
    );
    assert!(
        pill_after_click.is_empty(),
        "clicking Jump to Latest must scroll to bottom and clear the pill"
    );
}

#[test]
fn jump_latest_pill_only_shows_when_latest_message_is_below_viewport() {
    assert!(!is_latest_chat_message_below_viewport(None, 600.0, 24.0));
    assert!(!is_latest_chat_message_below_viewport(
        Some(f32::NAN),
        600.0,
        24.0
    ));
    assert!(!is_latest_chat_message_below_viewport(
        Some(580.0),
        600.0,
        24.0
    ));
    assert!(!is_latest_chat_message_below_viewport(
        Some(620.0),
        600.0,
        24.0
    ));
    assert!(is_latest_chat_message_below_viewport(
        Some(625.0),
        600.0,
        24.0
    ));

    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("jump-latest-viewport-visibility");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        960,
        720,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    let _: bool = state.get_active_locale().set(AppLocale::En);
    let msgs: Vec<ChatMessageData> = vec![
        ChatMessageData::new(
            "m-1".to_string(),
            ChatRole::Assistant,
            "step-5".to_string(),
            "Short opening reply.".to_string(),
            "18:23:38".to_string(),
        ),
        ChatMessageData::new(
            "m-2".to_string(),
            ChatRole::User,
            "You".to_string(),
            "Tell a short joke".to_string(),
            "18:23:54".to_string(),
        ),
        ChatMessageData::new(
            "m-3".to_string(),
            ChatRole::Assistant,
            "step-5".to_string(),
            "Line 1\nLine 2\nLine 3".to_string(),
            "18:23:56".to_string(),
        ),
    ];
    let _: bool = state.get_chat_messages().set(msgs);
    let _: FrameStats = settle_app_animations(&mut app);

    let wid: WindowId = app.get_window_state().get_id();
    let scroll_center: Point = Point::new(480.0, 300.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(scroll_center.get_x(), scroll_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -32.0)));
    let _: FrameStats = settle_app_animations(&mut app);
    let pill_when_visible: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "Jump to latest"),
        Vec::new(),
    );
    assert!(
        pill_when_visible.is_empty(),
        "Jump to Latest must stay hidden while the latest message is already inside the viewport"
    );

    let mut tall_msgs: Vec<ChatMessageData> = Vec::new();
    for idx in 0..24usize {
        tall_msgs.push(ChatMessageData::new(
            format!("tall-{idx}"),
            if idx % 2 == 0 {
                ChatRole::User
            } else {
                ChatRole::Assistant
            },
            if idx % 2 == 0 { "You" } else { "step-5" }.to_string(),
            format!(
                "Message {idx}: {}\nSecond line of content.",
                "detail ".repeat(14)
            ),
            "18:24:00".to_string(),
        ));
    }
    let _: bool = state.get_chat_messages().set(tall_msgs);
    let _: FrameStats = settle_app_animations(&mut app);
    for _ in 0..6 {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -240.0)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = settle_app_animations(&mut app);
    let pill_when_offscreen: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "Jump to latest"),
        Vec::new(),
    );
    assert_eq!(
        pill_when_offscreen.len(),
        1,
        "Jump to Latest must appear after scrolling up so the latest message leaves the viewport"
    );
    for _ in 0..10 {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 260.0)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = settle_app_animations(&mut app);
    let pill_after_scroll_back: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "Jump to latest"),
        Vec::new(),
    );
    assert!(
        pill_after_scroll_back.is_empty(),
        "Jump to Latest must hide immediately once scrolling brings the latest message back into view"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn jump_latest_pill_hides_immediately_when_collapsing_expanded_list_fits_viewport() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("jump-latest-collapse-hide");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        960,
        720,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    let _: bool = state.get_active_locale().set(AppLocale::En);
    state.set_chat_output_level(ChatOutputLevel::FullProcess);
    let mut burst_calls: Vec<AgentCallRecord> = Vec::new();
    let mut segs: Vec<ChatTimelineSegment> = Vec::new();
    for idx in 0..22usize {
        let cid: String = format!("burst-collapse-call-{idx}");
        let rec: AgentCallRecord = make_test_call(
            &cid,
            "m-burst-collapse",
            AgentCallCategory::ToolCall,
            "workspace",
            "read_file",
            (AgentCallStatus::Succeeded, 12),
            &format!("Read file #{idx} with detailed verification output line 1\nline 2\nline 3"),
        );
        burst_calls.push(rec);
        segs.push(ChatTimelineSegment::Call { call_id: cid });
    }
    segs.push(ChatTimelineSegment::Text {
        markdown: "All 22 workspace files verified cleanly.".to_string(),
    });
    let mut tl_map: BTreeMap<String, Vec<ChatTimelineSegment>> = BTreeMap::new();
    let _: Option<Vec<ChatTimelineSegment>> = tl_map.insert("m-burst-collapse".to_string(), segs);
    let _: bool = state.get_thread_call_records().set(burst_calls);
    let _: bool = state.get_message_timelines().set(tl_map);
    let burst_msg: ChatMessageData = ChatMessageData::new(
        "m-burst-collapse".to_string(),
        ChatRole::Assistant,
        "Agent".to_string(),
        "12:10:00".to_string(),
        "All 22 workspace files verified cleanly.".to_string(),
    );
    let _: bool = state.get_chat_messages().set(vec![burst_msg]);
    let _: FrameStats = settle_app_animations(&mut app);
    let group_id: String = "m-burst-collapse:burst:0".to_string();
    state.toggle_call_group_expanded(&group_id);
    for _ in 0..4 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = settle_app_animations(&mut app);
    let wid: WindowId = app.get_window_state().get_id();
    let scroll_pt: Point = Point::new(480.0, 300.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(scroll_pt.get_x(), scroll_pt.get_y()),
    ));
    for _ in 0..6 {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -240.0)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = settle_app_animations(&mut app);
    let pill_when_expanded: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "Jump to latest"),
        Vec::new(),
    );
    assert_eq!(
        pill_when_expanded.len(),
        1,
        "Jump to latest must appear while expanded call burst pushes latest content below viewport"
    );
    state.toggle_call_group_expanded(&group_id);
    for _ in 0..4 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = settle_app_animations(&mut app);
    let pill_after_collapse: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "Jump to latest"),
        Vec::new(),
    );
    assert!(
        pill_after_collapse.is_empty(),
        "Jump to latest must hide immediately once collapsing the call list fits all messages in the viewport"
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn retry_failed_turn_reuses_completed_tool_checkpoint_and_partial_output() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("retry-reuse-checkpoint");
    seed_sample_workspace(&ws);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    let active_tid: String = state.get_active_thread_id().get_untracked();
    let user_msg: ChatMessageData = ChatMessageData::new(
        "u-cp-1".to_string(),
        ChatRole::User,
        "You".to_string(),
        "Audit tests and summarize failures".to_string(),
        "12:20:00".to_string(),
    );
    let partial_msg: ChatMessageData = ChatMessageData::new(
        "a-partial-cp-1".to_string(),
        ChatRole::Assistant,
        "Agent".to_string(),
        "Already checked protocol suite.".to_string(),
        "12:20:05".to_string(),
    );
    let err_msg: ChatMessageData = ChatMessageData::new(
        "a-err-cp-1".to_string(),
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT.to_string(),
        "Model request error: upstream 502".to_string(),
        "12:20:06".to_string(),
    );
    let checkpoint_convo: Vec<LlmChatMessage> = vec![
        LlmChatMessage::new(
            LlmMessageRole::User,
            "Audit tests and summarize failures".to_string(),
        ),
        LlmChatMessage::new(
            LlmMessageRole::Tool,
            "protocol tests: 100 passed, 0 failed".to_string(),
        ),
        LlmChatMessage::new(
            LlmMessageRole::Assistant,
            "Already checked protocol suite.".to_string(),
        ),
    ];
    let cp: FailedTurnResumeCheckpoint = FailedTurnResumeCheckpoint::new(
        "a-err-cp-1".to_string(),
        Some("a-partial-cp-1".to_string()),
        checkpoint_convo.clone(),
        "Already checked protocol suite.".to_string(),
        1,
    );
    let resume_hist: Vec<LlmChatMessage> = AgentClientState::build_retry_resume_history(
        Some(&cp),
        &[user_msg.clone(), partial_msg.clone()],
        "Audit tests and summarize failures",
    );
    assert_eq!(resume_hist.len(), 4);
    assert_eq!(resume_hist[1].get_role(), LlmMessageRole::Tool);
    assert_eq!(
        resume_hist[1].get_content(),
        "protocol tests: 100 passed, 0 failed"
    );
    assert_eq!(resume_hist[2].get_role(), LlmMessageRole::Assistant);
    assert_eq!(
        resume_hist[2].get_content(),
        "Already checked protocol suite."
    );
    assert_eq!(resume_hist[3].get_role(), LlmMessageRole::User);
    assert_eq!(
        resume_hist[3].get_content(),
        RETRY_CONTINUE_FROM_PARTIAL_PROMPT
    );
    let _: bool =
        state
            .get_chat_messages()
            .set(vec![user_msg.clone(), partial_msg.clone(), err_msg]);
    state.record_failed_turn_resume_checkpoint(&active_tid, cp);
    assert!(state.failed_turn_resume_snapshot(&active_tid).is_some());
    assert!(state.retry_failed_turn(Some("a-err-cp-1")));
    let msgs_after_reuse: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(
        msgs_after_reuse
            .iter()
            .any(|m: &ChatMessageData| m.get_id() == "u-cp-1")
    );
    assert!(
        msgs_after_reuse
            .iter()
            .any(|m: &ChatMessageData| m.get_id() == "a-partial-cp-1")
    );
    assert!(
        !msgs_after_reuse
            .iter()
            .any(|m: &ChatMessageData| m.get_id() == "a-err-cp-1")
    );
    assert!(state.failed_turn_resume_snapshot(&active_tid).is_none());
    let step0_err: ChatMessageData = ChatMessageData::new(
        "a-err-step0".to_string(),
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT.to_string(),
        "Model request error: immediate disconnect".to_string(),
        "12:21:00".to_string(),
    );
    let _: bool = state
        .get_chat_messages()
        .set(vec![user_msg.clone(), step0_err]);
    assert!(state.retry_failed_turn(Some("a-err-step0")));
    let msgs_after_step0: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert_eq!(
        msgs_after_step0
            .iter()
            .filter(|m: &&ChatMessageData| m.get_role() == ChatRole::User)
            .count(),
        1
    );
    assert!(
        !msgs_after_step0
            .iter()
            .any(|m: &ChatMessageData| m.get_id() == "a-err-step0")
    );
    let mut stale_thread: AgentConversationThread = AgentConversationThread::new(
        "stale-t1".to_string(),
        "Stale thread".to_string(),
        "12:00:00".to_string(),
        Vec::new(),
        Vec::new(),
    );
    let mut big_call: AgentCallRecord = make_test_call(
        "stale-running-1",
        "m-stale",
        AgentCallCategory::ToolCall,
        "workspace",
        "read_file",
        (AgentCallStatus::Running, 0),
        &"x".repeat(20_000),
    );
    let _: &mut AgentCallRecord = big_call.set_arguments_json("y".repeat(20_000));
    let _: &mut AgentConversationThread = stale_thread.set_call_records(vec![big_call]);
    normalize_restored_thread(&mut stale_thread);
    assert_eq!(
        stale_thread.get_call_records()[0].get_status(),
        AgentCallStatus::Cancelled
    );
    let encoded_bundle: String = serialize_threads_bundle_json(&PersistedThreadsBundle::new(
        THREADS_BUNDLE_VERSION,
        "stale-t1".to_string(),
        vec![stale_thread],
    ))
    .unwrap();
    let decoded_bundle: PersistedThreadsBundle =
        deserialize_threads_bundle_json(&encoded_bundle).unwrap();
    assert!(
        decoded_bundle.get_threads()[0].get_call_records()[0]
            .get_output_text()
            .len()
            <= PERSISTED_CALL_TEXT_MAX_BYTES + 3
    );
    assert!(
        decoded_bundle.get_threads()[0].get_call_records()[0]
            .get_arguments_json()
            .len()
            <= PERSISTED_CALL_TEXT_MAX_BYTES + 3
    );
    let fallback_hist: Vec<LlmChatMessage> = AgentClientState::build_retry_resume_history(
        None,
        &[user_msg.clone(), partial_msg.clone()],
        "Audit tests and summarize failures",
    );
    assert!(fallback_hist.len() >= 3);
    assert_eq!(
        fallback_hist.last().unwrap().get_content(),
        RETRY_CONTINUE_FROM_PARTIAL_PROMPT
    );
    let _: bool = state.retry_failed_turn(Some("missing-msg-id"));
    let _: bool = state.retry_failed_turn(Some("u-cp-1"));
    let _: bool = state.get_chat_messages().set(vec![partial_msg.clone()]);
    assert!(!state.retry_failed_turn(Some("a-partial-cp-1")));
    let blank_user: ChatMessageData = ChatMessageData::new(
        "u-blank-1".to_string(),
        ChatRole::User,
        "You".to_string(),
        "12:22:00".to_string(),
        "   ".to_string(),
    );
    let _: bool = state
        .get_chat_messages()
        .set(vec![blank_user, partial_msg.clone()]);
    assert!(!state.retry_failed_turn(Some("a-partial-cp-1")));
    let _: bool = state
        .get_chat_messages()
        .set(vec![user_msg.clone(), partial_msg.clone()]);
    let cp_partial: FailedTurnResumeCheckpoint = FailedTurnResumeCheckpoint::new(
        "a-err-other".to_string(),
        Some("a-partial-cp-1".to_string()),
        checkpoint_convo,
        "Already checked protocol suite.".to_string(),
        1,
    );
    state.record_failed_turn_resume_checkpoint(&active_tid, cp_partial);
    assert!(state.retry_failed_turn(Some("a-partial-cp-1")));
    let kept_partial: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(
        kept_partial
            .iter()
            .any(|m: &ChatMessageData| m.get_id() == "a-partial-cp-1")
    );
    let mut cjk_call: AgentCallRecord = make_test_call(
        "cjk-call-1",
        "m-cjk",
        AgentCallCategory::ToolCall,
        "workspace",
        "read_file",
        (AgentCallStatus::Succeeded, 5),
        &"中".repeat(4_000),
    );
    let _: &mut AgentCallRecord = cjk_call.set_arguments_json("文".repeat(4_000));
    let mut cjk_thread: AgentConversationThread = AgentConversationThread::new(
        "cjk-t1".to_string(),
        "CJK thread".to_string(),
        "12:00:00".to_string(),
        Vec::new(),
        Vec::new(),
    );
    let _: &mut AgentConversationThread = cjk_thread.set_call_records(vec![cjk_call]);
    let cjk_json: String = serialize_threads_bundle_json(&PersistedThreadsBundle::new(
        THREADS_BUNDLE_VERSION,
        "cjk-t1".to_string(),
        vec![cjk_thread],
    ))
    .unwrap();
    let cjk_decoded: PersistedThreadsBundle = deserialize_threads_bundle_json(&cjk_json).unwrap();
    assert!(
        cjk_decoded.get_threads()[0].get_call_records()[0]
            .get_output_text()
            .ends_with("...")
    );
    let home_dir: PathBuf = make_app_temp_dir("retry-async-probe-home");
    let skip_dir: PathBuf = ws.join(".agents/skills/node_modules");
    let _: Result<(), io::Error> = fs::create_dir_all(&skip_dir);
    let _: Result<(), io::Error> = fs::write(skip_dir.join("ignored.md"), "skip");
    let live_state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        Some(home_dir.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    live_state.persist_threads_store_sync();
    assert!(live_state.active_threads_store_path().is_file());
    let _: bool = live_state.poll_live_config_hot_reload_if_due();
    let _: bool = live_state.poll_live_config_hot_reload_if_due();
    sleep(Duration::from_millis(80));
    let _: bool = live_state.poll_live_config_hot_reload_if_due();
    let tie_a: PluginViewSpec = PluginViewSpec::new(
        "view.tie.a".to_string(),
        "Alpha".to_string(),
        "sparkles".to_string(),
        PluginSlotKind::CenterView,
        10,
        true,
    );
    let tie_b: PluginViewSpec = PluginViewSpec::new(
        "view.tie.b".to_string(),
        "alpha".to_string(),
        "sparkles".to_string(),
        PluginSlotKind::CenterView,
        10,
        true,
    );
    let tie_c: PluginViewSpec = PluginViewSpec::new(
        "view.tie.c".to_string(),
        "Alpha".to_string(),
        "sparkles".to_string(),
        PluginSlotKind::CenterView,
        10,
        true,
    );
    assert_eq!(
        compare_sidebar_plugin_views(&tie_a, &tie_b, AppLocale::En),
        cmp::Ordering::Less
    );
    assert_eq!(
        compare_sidebar_plugin_views(&tie_a, &tie_c, AppLocale::En),
        cmp::Ordering::Less
    );
    let mock_profile: ModelProviderProfile = ModelProviderProfile::new(
        "retry-model-1".to_string(),
        "Retry Mock".to_string(),
        ProviderWireApi::OpenAiChat,
        "http://127.0.0.1:1/v1".to_string(),
        "sk-test".to_string(),
        "retry-test-model".to_string(),
    );
    let mut store: ModelConfigStore = live_state.get_model_store().get_untracked();
    store.upsert_profile(mock_profile, true).unwrap();
    let _: bool = live_state.get_model_store().set(store);
    let _: bool = live_state
        .get_chat_messages()
        .set(vec![user_msg.clone(), partial_msg.clone()]);
    assert!(live_state.retry_failed_turn(Some("a-partial-cp-1")));
    live_state.cancel_active_llm_turn();
    let _: Result<(), io::Error> = fs::remove_dir_all(&home_dir);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn duplicate_call_ids_use_latest_record_for_persisted_and_live_topology() {
    let stale: AgentCallRecord = make_test_call(
        "duplicate-call",
        "m-duplicate",
        AgentCallCategory::ToolCall,
        "builtin",
        "read_file",
        (AgentCallStatus::Running, 0),
        "stale",
    );
    let mut latest: AgentCallRecord = stale.clone();
    let _: &mut AgentCallRecord = latest
        .set_status(AgentCallStatus::Succeeded)
        .set_duration_ms(7)
        .set_output_text("latest".to_string());
    let swarm: SwarmBoardSnapshot = SwarmBoardSnapshot::default();
    let persisted: AgentCallTopologyGraph =
        build_session_call_topology("", &[stale.clone(), latest.clone()], &[], &swarm, &[]);
    let live: AgentCallTopologyGraph =
        build_session_call_topology("", &[], &[stale, latest], &swarm, &[]);
    assert_eq!(persisted, live);
    let domain: &AgentTopologyNode = persisted
        .get_nodes()
        .iter()
        .find(|node: &&AgentTopologyNode| node.get_id() == "domain:fs")
        .unwrap();
    assert_eq!(domain.get_call_count(), 1);
    assert_eq!(domain.get_status(), TopologyNodeStatus::Succeeded);
    assert_eq!(domain.get_latest_preview(), "latest");
}

#[test]
fn state_topology_tracks_active_target_and_progressive_inputs() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("topology-reactive-inputs");
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let builds: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let effect_state: AgentClientState = state.clone();
    let builds_in_effect: Rc<Cell<usize>> = Rc::clone(&builds);
    let _effect: Effect = Effect::new(move || {
        let _: AgentCallTopologyGraph = build_session_call_topology_for_state(&effect_state);
        builds_in_effect.set(builds_in_effect.get().saturating_add(1));
    });
    builds.set(0);
    let _: bool = state
        .get_active_thread_target()
        .set(ThreadExecutionTarget::RemotePc {
            pc_id: "mac-studio".to_string(),
            pc_name: "Mac Studio".to_string(),
        });
    assert_eq!(builds.get(), 1);
    let _: bool = state
        .get_progressive_state()
        .set(ProgressiveContextState::default());
    assert_eq!(builds.get(), 2);
    let graph: AgentCallTopologyGraph = build_session_call_topology_for_state(&state);
    assert!(
        graph
            .get_nodes()
            .iter()
            .any(|node: &AgentTopologyNode| node.get_label() == "Mac Studio")
    );
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn topology_and_burst_cover_all_domains_statuses_and_canvas_click_selection() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let two_layer: AgentCallTopologyGraph = build_session_call_topology(
        "",
        &[
            make_test_call(
                "d1",
                "m1",
                AgentCallCategory::ClientControl,
                "client",
                "voice_speak",
                (AgentCallStatus::AwaitingApproval, 1200),
                "",
            ),
            make_test_call(
                "d2",
                "m1",
                AgentCallCategory::ClientControl,
                "client",
                "render_euv_ui",
                (AgentCallStatus::Cancelled, 30),
                "cancelled",
            ),
            make_test_call(
                "d3",
                "m1",
                AgentCallCategory::ClientControl,
                "client",
                "client_clipboard",
                (AgentCallStatus::Succeeded, 10),
                "ok",
            ),
            make_test_call(
                "d4",
                "m1",
                AgentCallCategory::ToolCall,
                "builtin",
                "vision_capture",
                (AgentCallStatus::Succeeded, 25),
                "img",
            ),
            make_test_call(
                "d5",
                "m1",
                AgentCallCategory::ToolCall,
                "builtin",
                "dynamic_ui_card",
                (AgentCallStatus::Succeeded, 15),
                "card",
            ),
            make_test_call(
                "d6",
                "m1",
                AgentCallCategory::ToolCall,
                "builtin",
                "voice_transcribe",
                (AgentCallStatus::Succeeded, 40),
                "hi",
            ),
            make_test_call(
                "d7",
                "m1",
                AgentCallCategory::ToolCall,
                "custom-plugin",
                "custom_op",
                (AgentCallStatus::Succeeded, 20),
                "done",
            ),
            make_test_call(
                "d8",
                "m1",
                AgentCallCategory::ToolCall,
                "builtin",
                "misc_helper",
                (AgentCallStatus::Succeeded, 5),
                "ok",
            ),
            make_test_call(
                "d9",
                "m1",
                AgentCallCategory::McpCall,
                "",
                "ping",
                (AgentCallStatus::Succeeded, 12),
                "pong",
            ),
        ],
        &[],
        &SwarmBoardSnapshot::default(),
        &[],
    );
    assert!(two_layer.get_live_active());
    assert_eq!(two_layer.get_nodes().len(), 8);
    let mut a2a_peer: A2aPeerProfile = A2aPeerProfile::default();
    let _: &mut A2aPeerProfile = a2a_peer
        .set_id("qa-bot".to_string())
        .set_name("QA Bot".to_string())
        .set_url("https://qa.example/a2a".to_string())
        .set_enabled(true);
    let mut matched_a2a: AgentCallRecord = make_test_call(
        "a1",
        "m2",
        AgentCallCategory::ToolCall,
        "a2a",
        "a2a_send_task",
        (AgentCallStatus::Succeeded, 80),
        "qa ok",
    );
    let _: &mut AgentCallRecord =
        matched_a2a.set_arguments_json("{\"peer\":\"qa-bot\"}".to_string());
    let swarm_call: AgentCallRecord = make_test_call(
        "sw1",
        "m2",
        AgentCallCategory::ToolCall,
        "swarm",
        "swarm_post",
        (AgentCallStatus::Running, 0),
        "",
    );
    let worker_call: AgentCallRecord = make_test_call(
        "wc1",
        "m2",
        AgentCallCategory::ToolCall,
        "helper",
        "read_file",
        (AgentCallStatus::Succeeded, 35),
        "src",
    );
    let swarm_snap: SwarmBoardSnapshot = SwarmBoardSnapshot::new(
        "Broadcast".to_string(),
        2,
        vec![
            SwarmWorkerEntry::new(
                "helper".to_string(),
                "".to_string(),
                SwarmWorkerState::Waiting,
                "Standby".to_string(),
                1,
            ),
            SwarmWorkerEntry::new(
                "dropped".to_string(),
                "Runner".to_string(),
                SwarmWorkerState::Killed,
                "Stopped".to_string(),
                2,
            ),
        ],
        vec![SwarmBoardPost::new(
            1,
            "coordinator".to_string(),
            "@all sync checkpoint".to_string(),
            "12:00:00".to_string(),
        )],
    );
    let rich: AgentCallTopologyGraph = build_session_call_topology(
        "gpt-5",
        &[matched_a2a, worker_call],
        &[swarm_call],
        &swarm_snap,
        &[a2a_peer],
    );
    assert!(
        rich.get_nodes()
            .iter()
            .any(|n: &AgentTopologyNode| { n.get_id() == "a2a:qa-bot" && n.get_call_count() >= 1 })
    );
    assert!(rich.get_edges().iter().any(|e: &AgentTopologyEdge| {
        e.get_from_id() == "swarm:helper" && e.get_to_id() == "domain:fs"
    }));
    let ws: PathBuf = make_app_temp_dir("chat-ux-live-burst-ws");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = create_isolated_topology_app(&ws, 760);
    state.set_ui_locale(AppLocale::En);
    state.set_chat_output_level(ChatOutputLevel::FullProcess);
    let legacy_msg: ChatMessageData = ChatMessageData::new(
        "m-legacy".to_string(),
        ChatRole::Assistant,
        "Agent".to_string(),
        "Legacy message".to_string(),
        "12:00:00".to_string(),
    );
    let _: bool = state.get_chat_messages().set(vec![legacy_msg]);
    let _: bool = state.get_thread_call_records().set(vec![
        make_test_call(
            "lf1",
            "m-legacy",
            AgentCallCategory::ToolCall,
            "builtin",
            "read_file",
            (AgentCallStatus::Failed, 1500),
            "not found",
        ),
        make_test_call(
            "lf2",
            "m-legacy",
            AgentCallCategory::ToolCall,
            "builtin",
            "run_command",
            (AgentCallStatus::Succeeded, 200),
            "ok",
        ),
    ]);
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state.get_streaming_call_records().set(vec![
        make_test_call(
            "ls1",
            "",
            AgentCallCategory::ToolCall,
            "builtin",
            "read_file",
            (AgentCallStatus::Succeeded, 50),
            "ok",
        ),
        make_test_call(
            "ls2",
            "",
            AgentCallCategory::ToolCall,
            "builtin",
            "run_command",
            (AgentCallStatus::Running, 0),
            "",
        ),
    ]);
    click_run_details(&mut app);
    state.toggle_chat_inspector_tab(ChatInspectorTab::Topology);
    let _: FrameStats = settle_app_animations(&mut app);
    let has_running_burst: bool = app.get_scene().with_read(
        |tree: &SceneTree| has_visible_text(tree, "Running run_command"),
        false,
    );
    assert!(has_running_burst);
    let has_failed_burst: bool = app
        .get_scene()
        .with_read(|tree: &SceneTree| has_visible_text(tree, "1 failed"), false);
    assert!(has_failed_burst);
    assert_zero_ui_anomaly_errors(&mut app, "live-and-failed-bursts-with-topology");
    let canvas_bounds_opt: Option<Rect> = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label().contains("topology graph"))
                {
                    return tree.node_screen_bounds(nid);
                }
            }
            None
        },
        None,
    );
    let canvas_bounds: Rect = canvas_bounds_opt.expect("topology canvas must be mounted");
    let wid: WindowId = app.get_window_state().get_id();
    let coord_pt: Point = Point::new(
        canvas_bounds.get_x() + canvas_bounds.get_width() * 0.5,
        canvas_bounds.get_y() + canvas_bounds.get_height() * 0.24,
    );
    let ptr_ev: PointerEvent = PointerEvent::mouse(coord_pt.get_x(), coord_pt.get_y());
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ptr_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state
            .get_selected_topology_node_id()
            .get_untracked()
            .as_deref(),
        Some("coordinator")
    );
}

#[test]
fn mounted_streaming_timeline_bursts_trailing_calls_and_multihop_topology_edges() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("chat-ux-multihop-ws");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = create_isolated_topology_app(&ws, 760);
    state.set_ui_locale(AppLocale::En);
    state.set_chat_output_level(ChatOutputLevel::FullProcess);
    click_run_details(&mut app);
    state.toggle_chat_inspector_tab(ChatInspectorTab::Topology);
    let _: FrameStats = settle_app_animations(&mut app);
    let has_empty_or_topology_hint: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            has_visible_text(tree, "watch live agent call topology")
                || has_visible_text(tree, "Topology")
        },
        false,
    );
    assert!(has_empty_or_topology_hint);
    let persisted_msg: ChatMessageData = ChatMessageData::new(
        "m-tail".to_string(),
        ChatRole::Assistant,
        "Agent".to_string(),
        "Persisted with trailing calls".to_string(),
        "12:00:00".to_string(),
    );
    let _: bool = state.get_chat_messages().set(vec![persisted_msg]);
    let mut tl_map: BTreeMap<String, Vec<ChatTimelineSegment>> = BTreeMap::new();
    let _: Option<Vec<ChatTimelineSegment>> = tl_map.insert(
        "m-tail".to_string(),
        vec![ChatTimelineSegment::Text {
            markdown: "Persisted with trailing calls".to_string(),
        }],
    );
    let _: bool = state.get_message_timelines().set(tl_map);
    let _: bool = state.get_thread_call_records().set(vec![
        make_test_call(
            "pt1",
            "m-tail",
            AgentCallCategory::ToolCall,
            "builtin",
            "read_file",
            (AgentCallStatus::Succeeded, 20),
            "ok",
        ),
        make_test_call(
            "pt2",
            "m-tail",
            AgentCallCategory::ToolCall,
            "builtin",
            "list_dir",
            (AgentCallStatus::Succeeded, 15),
            "ok",
        ),
    ]);
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state.get_streaming_call_records().set(vec![
        make_test_call(
            "st1",
            "",
            AgentCallCategory::ToolCall,
            "builtin",
            "read_file",
            (AgentCallStatus::Succeeded, 10),
            "a",
        ),
        make_test_call(
            "st2",
            "",
            AgentCallCategory::ToolCall,
            "builtin",
            "search_files",
            (AgentCallStatus::AwaitingApproval, 0),
            "",
        ),
        make_test_call(
            "st3",
            "",
            AgentCallCategory::ToolCall,
            "builtin",
            "run_command",
            (AgentCallStatus::Succeeded, 30),
            "b",
        ),
        make_test_call(
            "st4",
            "",
            AgentCallCategory::ToolCall,
            "builtin",
            "write_file",
            (AgentCallStatus::Running, 0),
            "",
        ),
    ]);
    let _: bool = state.get_streaming_timeline().set(vec![
        ChatTimelineSegment::Text {
            markdown: "Live burst intro".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "st1".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "st2".to_string(),
        },
    ]);
    let _: bool = state
        .get_swarm_board_snapshot()
        .set(SwarmBoardSnapshot::new(
            "Multihop".to_string(),
            3,
            vec![
                SwarmWorkerEntry::new(
                    "alpha".to_string(),
                    "Coder".to_string(),
                    SwarmWorkerState::Working,
                    "Implement".to_string(),
                    2,
                ),
                SwarmWorkerEntry::new(
                    "beta".to_string(),
                    "Tester".to_string(),
                    SwarmWorkerState::Done,
                    "Verify".to_string(),
                    3,
                ),
            ],
            vec![
                SwarmBoardPost::new(
                    1,
                    "coordinator".to_string(),
                    "@alpha start".to_string(),
                    "12:00:01".to_string(),
                ),
                SwarmBoardPost::new(
                    2,
                    "alpha".to_string(),
                    "@beta check".to_string(),
                    "12:00:02".to_string(),
                ),
                SwarmBoardPost::new(
                    3,
                    "beta".to_string(),
                    "@coordinator [done] verified".to_string(),
                    "12:00:03".to_string(),
                ),
            ],
        ));
    let _: FrameStats = settle_app_animations(&mut app);
    assert_zero_ui_anomaly_errors(&mut app, "multihop-live-burst-and-topology");
    let burst_btns: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "2 steps"),
        Vec::new(),
    );
    assert!(burst_btns.len() >= 2);
    let wid: WindowId = app.get_window_state().get_id();
    let b_rect: Rect = burst_btns[0].1;
    let b_ev: PointerEvent = PointerEvent::mouse(
        b_rect.get_x() + b_rect.get_width() * 0.5,
        b_rect.get_y() + b_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(wid, b_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, b_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, b_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    let alpha_chips: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "alpha"),
        Vec::new(),
    );
    assert!(!alpha_chips.is_empty());
    let a_rect: Rect = alpha_chips[0].1;
    let a_ev: PointerEvent = PointerEvent::mouse(
        a_rect.get_x() + a_rect.get_width() * 0.5,
        a_rect.get_y() + a_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(wid, a_ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, a_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, a_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(
        state
            .get_selected_topology_node_id()
            .get_untracked()
            .as_deref(),
        Some("swarm:alpha")
    );
    app.dispatch_window_event(WindowEvent::PointerDown(wid, a_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, a_ev));
    let _: FrameStats = settle_app_animations(&mut app);
    assert_eq!(state.get_selected_topology_node_id().get_untracked(), None);
}

#[test]
fn analytics_square_heatmap_no_bottom_cache_badge_and_fullscreen_all_four_charts() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let cell_desktop: f32 = compute_heatmap_square_cell_size(700.0, 156.0, 34.0, 16.0, 3.0);
    let cell_mobile: f32 = compute_heatmap_square_cell_size(320.0, 132.0, 28.0, 16.0, 1.5);
    assert!(cell_desktop >= 12.0 && cell_desktop.is_finite());
    assert!(cell_mobile >= 4.0 && cell_mobile.is_finite());
    assert_eq!(
        compute_heatmap_square_cell_size(f32::NAN, -10.0, 28.0, 16.0, 2.0),
        4.0
    );
    let ws: PathBuf = make_app_temp_dir("analytics-v030-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        820,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    state.select_plugin_view(VIEW_ID_ANALYTICS);
    let mut snap: AnalyticsDashboardSnapshot = state.get_analytics_snapshot().get_untracked();
    let mut model_row: AnalyticsModelBreakdown = AnalyticsModelBreakdown::default();
    let _: &mut AnalyticsModelBreakdown = model_row
        .set_model_id("claude-sonnet-4".to_string())
        .set_provider_name("Anthropic".to_string())
        .set_total_tokens(12_000)
        .set_prompt_tokens(9_000)
        .set_completion_tokens(3_000)
        .set_cache_read_tokens(8_000)
        .set_cache_hit_rate_pct(88.9)
        .set_share_pct(100.0)
        .set_turn_count(4)
        .set_avg_latency_ms(420)
        .set_success_rate_pct(100.0);
    let _: &mut AnalyticsDashboardSnapshot = snap.set_models(vec![model_row]);
    let _: bool = state.get_analytics_snapshot().set(snap);
    let _: FrameStats = settle_app_animations(&mut app);
    let loc: AppLocale = state.active_locale_untracked();
    let redundant_cache_prefix: &str = t(loc, I18N_KEY_ANALYTICS_MODEL_CACHE_BADGE);
    let redundant_badge_needle: String = format!("{redundant_cache_prefix} 88.9%");
    let has_redundant_model_cache_badge: bool = app.get_scene().with_read(
        |tree: &SceneTree| has_visible_text(tree, &redundant_badge_needle),
        false,
    );
    assert!(
        !has_redundant_model_cache_badge,
        "Model Distribution card must not render redundant per-model cache hit badge"
    );
    let fs_a11y_prefix: &str = t(loc, I18N_KEY_CHART_FULLSCREEN_A11Y);
    let mut fs_btns: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, fs_a11y_prefix),
        Vec::new(),
    );
    assert_eq!(
        fs_btns.len(),
        4,
        "All 4 analytics chart cards must provide a Fullscreen button"
    );
    fs_btns.sort_by(|a: &(NodeId, Rect), b: &(NodeId, Rect)| a.1.get_y().total_cmp(&b.1.get_y()));
    assert_zero_ui_anomaly_errors(&mut app, "analytics-dashboard-square-heatmap");
    let wid: WindowId = app.get_window_state().get_id();
    let vp_h: f32 = app.get_window_state().get_logical_height();
    let first_fs_rect: Rect = fs_btns
        .iter()
        .find(|(_, r): &&(NodeId, Rect)| r.get_y() >= 0.0 && r.get_y() + r.get_height() <= vp_h)
        .map(|(_, r): &(NodeId, Rect)| *r)
        .unwrap_or(fs_btns[0].1);
    let fs_cx: f32 = first_fs_rect.get_x() + first_fs_rect.get_width() * 0.5;
    let fs_cy: f32 = first_fs_rect.get_y() + first_fs_rect.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(fs_cx, fs_cy),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(fs_cx, fs_cy),
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_chart_fullscreen_open().get_untracked());
    let close_lbl: &str = t(loc, I18N_KEY_CHART_FULLSCREEN_CLOSE);
    let close_btns: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, close_lbl),
        Vec::new(),
    );
    if let Some((_, cr)) = close_btns.last() {
        let ccx: f32 = cr.get_x() + cr.get_width() * 0.5;
        let ccy: f32 = cr.get_y() + cr.get_height() * 0.5;
        app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(ccx, ccy)));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(ccx, ccy)));
        let _: FrameStats = settle_app_animations(&mut app);
    } else {
        state.close_chart_fullscreen();
        let _: FrameStats = settle_app_animations(&mut app);
    }
    assert!(!state.get_chart_fullscreen_open().get_untracked());
    for kind in [
        AnalyticsFullscreenChartKind::TokenTrend,
        AnalyticsFullscreenChartKind::ActivityHeatmap,
        AnalyticsFullscreenChartKind::ModelDistribution,
        AnalyticsFullscreenChartKind::SessionsBreakdown,
    ]
    .into_iter()
    {
        state.open_chart_fullscreen(kind);
        let _: FrameStats = settle_app_animations(&mut app);
        assert!(state.get_chart_fullscreen_open().get_untracked());
        assert_eq!(
            state.get_analytics_fullscreen_chart().get_untracked(),
            Some(kind)
        );
        assert_zero_ui_anomaly_errors(&mut app, &format!("chart-fullscreen-{kind:?}"));
        assert!(state.handle_system_back_step());
        let _: FrameStats = settle_app_animations(&mut app);
        assert!(!state.get_chart_fullscreen_open().get_untracked());
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn topology_dag_zero_overlap_full_session_actors_and_fullscreen_modal() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("topology-v030-ws");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        820,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    let _: bool = state
        .get_swarm_board_snapshot()
        .set(SwarmBoardSnapshot::new(
            "Dense Multi-Agent Swarm".to_string(),
            1,
            vec![
                SwarmWorkerEntry::new(
                    "w1".to_string(),
                    "Coder".to_string(),
                    SwarmWorkerState::Working,
                    "Build UI".to_string(),
                    1,
                ),
                SwarmWorkerEntry::new(
                    "w2".to_string(),
                    "Tester".to_string(),
                    SwarmWorkerState::Done,
                    "Verify".to_string(),
                    2,
                ),
                SwarmWorkerEntry::new(
                    "w3".to_string(),
                    "Reviewer".to_string(),
                    SwarmWorkerState::Waiting,
                    "Audit".to_string(),
                    1,
                ),
                SwarmWorkerEntry::new(
                    "w4".to_string(),
                    "Ops".to_string(),
                    SwarmWorkerState::Working,
                    "Deploy".to_string(),
                    1,
                ),
            ],
            vec![SwarmBoardPost::new(
                1,
                "w1".to_string(),
                "@w2 ready for tests".to_string(),
                "12:00:00".to_string(),
            )],
        ));
    let mut peer: A2aPeerProfile = A2aPeerProfile::default();
    let _: &mut A2aPeerProfile = peer
        .set_id("peer-1".to_string())
        .set_name("Remote Reviewer".to_string())
        .set_url("https://a2a.example.com".to_string())
        .set_enabled(true);
    let _: bool = state.get_a2a_peers().set(vec![peer]);
    let _: bool = state
        .get_active_thread_target()
        .set(ThreadExecutionTarget::RemotePc {
            pc_id: "mac-studio".to_string(),
            pc_name: "Mac Studio".to_string(),
        });
    let sched: ScheduledAgentTask = ScheduledAgentTask::new(
        "sched-1".to_string(),
        "Nightly Check".to_string(),
        "Run audit".to_string(),
        300,
        true,
    );
    let _: bool = state.get_scheduled_tasks().set(vec![sched]);
    let calls: Vec<AgentCallRecord> = vec![
        make_test_call(
            "tc1",
            "m1",
            AgentCallCategory::ToolCall,
            "builtin",
            "read_file",
            (AgentCallStatus::Succeeded, 10),
            "ok",
        ),
        make_test_call(
            "tc2",
            "m1",
            AgentCallCategory::ToolCall,
            "builtin",
            "run_command",
            (AgentCallStatus::Running, 20),
            "running",
        ),
        make_test_call(
            "tc3",
            "m1",
            AgentCallCategory::McpCall,
            "github",
            "list_prs",
            (AgentCallStatus::Succeeded, 30),
            "[]",
        ),
        make_test_call(
            "tc4",
            "m1",
            AgentCallCategory::ToolCall,
            "builtin",
            "web_search",
            (AgentCallStatus::Succeeded, 40),
            "ok",
        ),
    ];
    let _: bool = state.get_thread_call_records().set(calls);
    let graph: AgentCallTopologyGraph = build_session_call_topology_for_state(&state);
    assert!(
        graph.get_nodes().len() >= 10,
        "Expected >= 10 multi-agent session nodes, got {}",
        graph.get_nodes().len()
    );
    assert!(
        graph
            .get_nodes()
            .iter()
            .any(|n: &AgentTopologyNode| n.get_id().starts_with("remote:"))
    );
    assert!(
        graph
            .get_nodes()
            .iter()
            .any(|n: &AgentTopologyNode| n.get_id().starts_with("sched:"))
    );
    assert!(
        graph
            .get_nodes()
            .iter()
            .any(|n: &AgentTopologyNode| n.get_id().starts_with("swarm:"))
    );
    let sz: Size = compute_topology_dag_canvas_size(&graph, 460.0, 216.0);
    let bounds: Rect = Rect::new(0.0, 0.0, sz.get_width(), sz.get_height());
    let layout: BTreeMap<String, Rect> = compute_topology_dag_layout(&graph, bounds);
    assert_eq!(layout.len(), graph.get_nodes().len());
    let rects: Vec<(&String, &Rect)> = layout.iter().collect();
    for i in 0..rects.len() {
        for j in (i + 1)..rects.len() {
            let ra: Rect = *rects[i].1;
            let rb: Rect = *rects[j].1;
            assert!(
                ra.intersect(rb).is_none(),
                "Topology DAG cards must never overlap: {} ({ra:?}) vs {} ({rb:?})",
                rects[i].0,
                rects[j].0
            );
            if (ra.get_y() - rb.get_y()).abs() < 1.0 {
                let h_gap: f32 = if ra.get_x() < rb.get_x() {
                    rb.get_x() - (ra.get_x() + ra.get_width())
                } else {
                    ra.get_x() - (rb.get_x() + rb.get_width())
                };
                assert!(h_gap >= 24.0, "Horizontal gap must be >= 24px, got {h_gap}");
            } else {
                let v_gap: f32 = if ra.get_y() < rb.get_y() {
                    rb.get_y() - (ra.get_y() + ra.get_height())
                } else {
                    ra.get_y() - (rb.get_y() + rb.get_height())
                };
                assert!(v_gap >= 36.0, "Vertical gap must be >= 36px, got {v_gap}");
            }
        }
    }
    state.open_topology_fullscreen();
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.get_topology_fullscreen_open().get_untracked());
    assert_zero_ui_anomaly_errors(&mut app, "topology-fullscreen-modal");
    let wid: WindowId = app.get_window_state().get_id();
    let chip_btns: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "Coder"),
        Vec::new(),
    );
    if let Some((_, chip_rect)) = chip_btns.first() {
        let cx: f32 = chip_rect.get_x() + chip_rect.get_width() * 0.5;
        let cy: f32 = chip_rect.get_y() + chip_rect.get_height() * 0.5;
        app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(cx, cy)));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(cx, cy)));
        let _: FrameStats = settle_app_animations(&mut app);
        assert!(
            state
                .get_selected_topology_node_id()
                .get_untracked()
                .is_some()
        );
        app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(cx, cy)));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(cx, cy)));
        let _: FrameStats = settle_app_animations(&mut app);
        assert!(
            state
                .get_selected_topology_node_id()
                .get_untracked()
                .is_none()
        );
    }
    let loc: AppLocale = state.active_locale_untracked();
    let close_lbl: &str = t(loc, I18N_KEY_TOPOLOGY_FULLSCREEN_CLOSE);
    let close_btns: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, close_lbl),
        Vec::new(),
    );
    if let Some((_, close_rect)) = close_btns.last() {
        let cx: f32 = close_rect.get_x() + close_rect.get_width() * 0.5;
        let cy: f32 = close_rect.get_y() + close_rect.get_height() * 0.5;
        app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(cx, cy)));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(cx, cy)));
        let _: FrameStats = settle_app_animations(&mut app);
        assert!(!state.get_topology_fullscreen_open().get_untracked());
        state.open_topology_fullscreen();
        let _: FrameStats = settle_app_animations(&mut app);
    }
    assert!(state.handle_system_back_step());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_topology_fullscreen_open().get_untracked());
    state.close_topology_fullscreen();
    state.close_chart_fullscreen();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn topology_node<'a>(graph: &'a AgentCallTopologyGraph, node_id: &str) -> &'a AgentTopologyNode {
    graph
        .get_nodes()
        .iter()
        .find(|node: &&AgentTopologyNode| node.get_id() == node_id)
        .unwrap_or_else(|| panic!("missing topology node {node_id}"))
}

fn spawn_gated_subagent(
    scheduler: &AsyncSubAgentScheduler,
    name: &str,
    role: &str,
    brief: &str,
    outcome: Result<&'static str, &'static str>,
) -> (AsyncSubAgentTaskRecord, Sender<()>) {
    let (gate_tx, gate_rx): (Sender<()>, Receiver<()>) = channel();
    let request: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        name.to_string(),
        role.to_string(),
        brief.to_string(),
        SwarmWorkspaceMode::Inherit,
        false,
        "coordinator".to_string(),
    );
    let record: AsyncSubAgentTaskRecord = scheduler.spawn_async(
        request,
        move |_request: SubAgentDispatchRequest, _cancel: Arc<AtomicBool>| {
            let _: Result<(), RecvTimeoutError> = gate_rx.recv_timeout(Duration::from_secs(10));
            match outcome {
                Ok(output) => Ok(output.to_string()),
                Err(error) => Err(error.to_string()),
            }
        },
    );
    (record, gate_tx)
}

fn wait_for_running_subagent_count(scheduler: &AsyncSubAgentScheduler, expected: usize) {
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    loop {
        let running: usize = scheduler
            .list_tasks()
            .iter()
            .filter(|task: &&AsyncSubAgentTaskRecord| {
                task.get_state() == AsyncSubAgentTaskState::Running
            })
            .count();
        if running >= expected {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "expected {expected} running subagents, observed {running}"
        );
        sleep(Duration::from_millis(5));
    }
}

fn wait_for_subagent_state(
    scheduler: &AsyncSubAgentScheduler,
    task_id: &str,
    expected: AsyncSubAgentTaskState,
) -> AsyncSubAgentTaskRecord {
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    loop {
        let tasks: Vec<AsyncSubAgentTaskRecord> = scheduler.list_tasks();
        if let Some(record) = tasks
            .into_iter()
            .find(|task: &AsyncSubAgentTaskRecord| task.get_task_id() == task_id)
            && record.get_state() == expected
        {
            return record;
        }
        assert!(
            Instant::now() < deadline,
            "subagent {task_id} did not reach {expected:?}"
        );
        sleep(Duration::from_millis(5));
    }
}

#[test]
fn mounted_topology_tracks_real_subagent_streams_swarm_a2a_and_trailing_calls() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("chat-ux-real-subagent-ws");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = create_isolated_topology_app(&ws, 920);
    state.set_ui_locale(AppLocale::En);
    state.set_chat_output_level(ChatOutputLevel::FullProcess);
    state.toggle_chat_inspector_tab(ChatInspectorTab::Topology);
    let _: bool = state
        .get_active_thread_target()
        .set(ThreadExecutionTarget::RemotePc {
            pc_id: "studio-node".to_string(),
            pc_name: "   ".to_string(),
        });
    let _: bool = state
        .get_scheduled_tasks()
        .set(vec![ScheduledAgentTask::new(
            "sched-empty-name".to_string(),
            "   ".to_string(),
            "Nightly topology audit".to_string(),
            300,
            true,
        )]);
    let mut peer: A2aPeerProfile = A2aPeerProfile::default();
    let _: &mut A2aPeerProfile = peer
        .set_id("remote-coder".to_string())
        .set_name("Remote Coder".to_string())
        .set_url("https://agent.example/a2a".to_string())
        .set_enabled(true);
    let _: bool = state.get_a2a_peers().set(vec![peer]);
    let _: bool = state
        .get_swarm_board_snapshot()
        .set(SwarmBoardSnapshot::new(
            "Real Swarm".to_string(),
            1,
            vec![SwarmWorkerEntry::new(
                "reviewer".to_string(),
                "Reviewer".to_string(),
                SwarmWorkerState::Working,
                "Review streaming topology".to_string(),
                1,
            )],
            vec![SwarmBoardPost::new(
                1,
                "coordinator".to_string(),
                "@reviewer inspect the live graph".to_string(),
                "12:00:00".to_string(),
            )],
        ));
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_streaming_msg_author()
        .set("topology-model".to_string());
    let (tx, rx): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
    let generation: u64 = state.get_active_llm_generation().get();
    *state.pending_llm_rx.borrow_mut() = Some((generation, rx));
    let mut a2a_started: AgentCallRecord = make_test_call(
        "stream-a2a",
        "",
        AgentCallCategory::ToolCall,
        "a2a",
        "a2a_send_task",
        (AgentCallStatus::Running, 0),
        "",
    );
    let _: &mut AgentCallRecord =
        a2a_started.set_arguments_json("{\"peer\":\"remote-coder\"}".to_string());
    let mut a2a_finished: AgentCallRecord = a2a_started.clone();
    let _: &mut AgentCallRecord = a2a_finished
        .set_status(AgentCallStatus::Succeeded)
        .set_duration_ms(80)
        .set_output_text("remote reviewer approved".to_string());
    let swarm_live: AgentCallRecord = make_test_call(
        "stream-swarm",
        "",
        AgentCallCategory::ToolCall,
        "swarm",
        "swarm_post",
        (AgentCallStatus::Running, 0),
        "",
    );
    let events: Vec<LlmStreamEvent> = vec![
        LlmStreamEvent::Delta("STREAM_TOPOLOGY_INTRO".to_string()),
        LlmStreamEvent::CallStarted(a2a_started),
        LlmStreamEvent::CallFinished(a2a_finished.clone()),
        LlmStreamEvent::CallStarted(swarm_live.clone()),
    ];
    for event in events.into_iter() {
        let _: Result<(), SendError<LlmStreamEvent>> = tx.send(event);
    }
    assert!(state.poll_pending_llm_turn());
    let streaming_calls: Vec<AgentCallRecord> = state.get_streaming_call_records().get_untracked();
    assert_eq!(streaming_calls.len(), 2);
    assert!(streaming_calls.iter().any(|record: &AgentCallRecord| {
        record.get_id() == "stream-a2a" && record.get_status() == AgentCallStatus::Succeeded
    }));
    assert!(streaming_calls.iter().any(|record: &AgentCallRecord| {
        record.get_id() == "stream-swarm" && record.get_status() == AgentCallStatus::Running
    }));
    let streaming_timeline: Vec<ChatTimelineSegment> =
        state.get_streaming_timeline().get_untracked();
    assert!(
        streaming_timeline
            .iter()
            .any(|segment: &ChatTimelineSegment| {
                matches!(segment, ChatTimelineSegment::Call { call_id } if call_id == "stream-a2a")
            })
    );
    let persisted_message: ChatMessageData = ChatMessageData::new(
        "persisted-tail".to_string(),
        ChatRole::Assistant,
        "Agent".to_string(),
        "Persisted trailing call".to_string(),
        "12:00:00".to_string(),
    );
    let _: bool = state.get_chat_messages().set(vec![persisted_message]);
    let mut records: Vec<AgentCallRecord> = state.get_thread_call_records().get_untracked();
    records.push(make_test_call(
        "persisted-tail-call",
        "persisted-tail",
        AgentCallCategory::ToolCall,
        "builtin",
        "list_dir",
        (AgentCallStatus::Succeeded, 12),
        "persisted-tail-output",
    ));
    let _: bool = state.get_thread_call_records().set(records);
    let mut timelines: BTreeMap<String, Vec<ChatTimelineSegment>> = BTreeMap::new();
    let _: Option<Vec<ChatTimelineSegment>> = timelines.insert(
        "persisted-tail".to_string(),
        vec![ChatTimelineSegment::Text {
            markdown: "Persisted trailing call".to_string(),
        }],
    );
    let _: bool = state.get_message_timelines().set(timelines);
    let scheduler: AsyncSubAgentScheduler = state.subagent_scheduler();
    let (audit_first, audit_first_gate) = spawn_gated_subagent(
        &scheduler,
        "auditor",
        "Security Auditor",
        "First audit brief",
        Ok("AUDIT_OUTPUT_READY"),
    );
    let (audit_second, audit_second_gate) = spawn_gated_subagent(
        &scheduler,
        "auditor",
        "Security Auditor",
        "Second audit brief",
        Err("AUDIT_ERROR_FOUND"),
    );
    let (failed_worker, failed_gate) = spawn_gated_subagent(
        &scheduler,
        "failed-worker",
        "Failure Analyst",
        "Fail the controlled task",
        Err("CONTROLLED_WORKER_FAILURE"),
    );
    let (cancelled_worker, cancelled_gate) = spawn_gated_subagent(
        &scheduler,
        "cancel-worker",
        "Cancellation Runner",
        "Cancellation brief",
        Ok("unused"),
    );
    let (queued_worker, queued_gate) = spawn_gated_subagent(
        &scheduler,
        "queued-worker",
        "Queue Worker",
        "Queued brief fallback",
        Ok("QUEUED_OUTPUT_READY"),
    );
    wait_for_running_subagent_count(&scheduler, 4);
    let live_graph: AgentCallTopologyGraph = build_session_call_topology_for_state(&state);
    assert!(live_graph.get_live_active());
    let live_auditor: &AgentTopologyNode = topology_node(&live_graph, "subagent:auditor");
    assert_eq!(live_auditor.get_call_count(), 2);
    assert_eq!(live_auditor.get_status(), TopologyNodeStatus::Running);
    assert_eq!(live_auditor.get_role_badge(), "Security Auditor");
    assert_eq!(live_auditor.get_latest_target(), audit_second.get_task_id());
    assert_eq!(live_auditor.get_latest_preview(), "Second audit brief");
    assert_eq!(
        topology_node(&live_graph, "subagent:queued-worker").get_latest_preview(),
        "Queued brief fallback"
    );
    assert!(
        live_graph
            .get_edges()
            .iter()
            .any(|edge: &AgentTopologyEdge| {
                edge.get_from_id() == "coordinator"
                    && edge.get_to_id() == "subagent:auditor"
                    && edge.get_active_running()
            })
    );
    assert_eq!(
        topology_node(&live_graph, "a2a:remote-coder").get_call_count(),
        1
    );
    assert_eq!(
        topology_node(&live_graph, "a2a:remote-coder").get_latest_preview(),
        "remote reviewer approved"
    );
    assert_eq!(
        topology_node(&live_graph, "remote:studio-node").get_label(),
        "studio-node"
    );
    assert_eq!(
        topology_node(&live_graph, "sched:sched-empty-name").get_label(),
        "sched-empty-name"
    );
    assert_eq!(
        topology_node(&live_graph, "sched:sched-empty-name").get_status(),
        TopologyNodeStatus::Idle
    );
    assert!(
        live_graph
            .get_nodes()
            .iter()
            .any(|node: &AgentTopologyNode| {
                node.get_id() == "swarm:reviewer"
                    && node.get_status() == TopologyNodeStatus::Running
            })
    );
    state.upsert_call_record(make_test_call(
        "topology-live-refresh",
        "",
        AgentCallCategory::ToolCall,
        "builtin",
        "search_files",
        (AgentCallStatus::Running, 0),
        "",
    ));
    state.select_topology_node(Some("subagent:auditor".to_string()));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        !app.get_scene()
            .with_read(
                |tree: &SceneTree| find_visible_button_by_label(tree, "auditor (2)"),
                Vec::new()
            )
            .is_empty()
    );
    assert!(app.get_scene().with_read(
        |tree: &SceneTree| {
            has_visible_text(tree, "LIVE")
                && has_visible_text(tree, "Second audit brief")
                && has_visible_text(tree, "Remote Coder")
                && has_visible_text(tree, "studio-node")
                && has_visible_text(tree, "sched-empty-name")
        },
        false
    ));
    assert!(
        !app.get_scene()
            .with_read(
                |tree: &SceneTree| find_visible_button_by_label(tree, "list_dir"),
                Vec::new()
            )
            .is_empty()
    );
    assert_zero_ui_anomaly_errors(&mut app, "real-subagent-stream-topology");
    let _: Result<(), SendError<()>> = audit_first_gate.send(());
    let audit_first_done: AsyncSubAgentTaskRecord = wait_for_subagent_state(
        &scheduler,
        audit_first.get_task_id(),
        AsyncSubAgentTaskState::Completed,
    );
    assert_eq!(audit_first_done.get_output(), "AUDIT_OUTPUT_READY");
    let _: AsyncSubAgentTaskRecord = wait_for_subagent_state(
        &scheduler,
        queued_worker.get_task_id(),
        AsyncSubAgentTaskState::Running,
    );
    let _: Result<(), SendError<()>> = queued_gate.send(());
    let queued_done: AsyncSubAgentTaskRecord = wait_for_subagent_state(
        &scheduler,
        queued_worker.get_task_id(),
        AsyncSubAgentTaskState::Completed,
    );
    let _: Result<(), SendError<()>> = audit_second_gate.send(());
    let audit_second_done: AsyncSubAgentTaskRecord = wait_for_subagent_state(
        &scheduler,
        audit_second.get_task_id(),
        AsyncSubAgentTaskState::Failed,
    );
    assert!(scheduler.cancel_task(cancelled_worker.get_task_id()));
    let _: Result<(), SendError<()>> = failed_gate.send(());
    let _: Result<(), SendError<()>> = cancelled_gate.send(());
    let failed_done: AsyncSubAgentTaskRecord = wait_for_subagent_state(
        &scheduler,
        failed_worker.get_task_id(),
        AsyncSubAgentTaskState::Failed,
    );
    let cancelled_done: AsyncSubAgentTaskRecord = wait_for_subagent_state(
        &scheduler,
        cancelled_worker.get_task_id(),
        AsyncSubAgentTaskState::Cancelled,
    );
    let final_graph: AgentCallTopologyGraph = build_session_call_topology_for_state(&state);
    let final_auditor: &AgentTopologyNode = topology_node(&final_graph, "subagent:auditor");
    assert_eq!(final_auditor.get_call_count(), 2);
    assert_eq!(final_auditor.get_failed_count(), 1);
    assert_eq!(final_auditor.get_status(), TopologyNodeStatus::Failed);
    assert_eq!(
        final_auditor.get_latest_target(),
        audit_second.get_task_id()
    );
    assert_eq!(final_auditor.get_latest_preview(), "AUDIT_ERROR_FOUND");
    assert_eq!(
        final_auditor.get_total_duration_ms(),
        audit_first_done
            .get_duration_ms()
            .saturating_add(audit_second_done.get_duration_ms())
    );
    assert_eq!(
        topology_node(&final_graph, "subagent:failed-worker").get_latest_preview(),
        failed_done.get_error()
    );
    assert_eq!(
        topology_node(&final_graph, "subagent:cancel-worker").get_latest_preview(),
        cancelled_done.get_error()
    );
    assert_eq!(
        topology_node(&final_graph, "subagent:queued-worker").get_status(),
        TopologyNodeStatus::Succeeded
    );
    assert_eq!(
        topology_node(&final_graph, "subagent:queued-worker").get_latest_preview(),
        queued_done.get_output()
    );
    assert!(
        final_graph
            .get_edges()
            .iter()
            .any(|edge: &AgentTopologyEdge| {
                edge.get_from_id() == "coordinator"
                    && edge.get_to_id() == "subagent:auditor"
                    && edge.get_failed_count() == 1
            })
    );
    state.upsert_call_record(make_test_call(
        "topology-refresh",
        "",
        AgentCallCategory::ToolCall,
        "builtin",
        "search_web",
        (AgentCallStatus::Running, 0),
        "",
    ));
    state.select_topology_node(Some("subagent:auditor".to_string()));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(app.get_scene().with_read(
        |tree: &SceneTree| {
            has_visible_text(tree, "AUDIT_ERROR_FOUND") && has_visible_text(tree, "1 failed")
        },
        false
    ));
    assert_zero_ui_anomaly_errors(&mut app, "real-subagent-terminal-topology");
    let mut turn: LlmAgentTurnResult = LlmAgentTurnResult::new(
        "STREAM_TOPOLOGY_FINAL".to_string(),
        "topology-model".to_string(),
        2,
        40,
        80,
        40,
    );
    let _: &mut LlmAgentTurnResult = turn
        .set_call_records(vec![a2a_finished, swarm_live])
        .set_elapsed_ms(40);
    let _: Result<(), SendError<LlmStreamEvent>> =
        tx.send(LlmStreamEvent::Completed(Box::new(Ok(turn))));
    assert!(state.poll_pending_llm_turn());
    assert!(!state.get_composer_streaming().get_untracked());
    assert!(
        state
            .get_streaming_call_records()
            .get_untracked()
            .is_empty()
    );
    let task_ids: Vec<String> = vec![
        audit_first.get_task_id().clone(),
        audit_second.get_task_id().clone(),
        failed_worker.get_task_id().clone(),
        cancelled_worker.get_task_id().clone(),
        queued_worker.get_task_id().clone(),
    ];
    let waited: AsyncSubAgentWaitResult = scheduler.wait_tasks(
        &task_ids,
        AsyncSubAgentWaitMode::All,
        Duration::from_secs(5),
    );
    assert!(!waited.get_timed_out());
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn background_stream_call_batches_stay_isolated_and_composer_focus_nonce_advances() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("chat-ux-background-batch-ws");
    seed_sample_workspace(&ws);
    let state: AgentClientState = AgentClientState::initialize(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::Yolo,
    );
    let background_id: String = state.create_new_thread();
    let (tx, rx): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
    let generation: u64 = state.get_active_llm_generation().get();
    *state.pending_llm_rx.borrow_mut() = Some((generation, rx));
    let _: bool = state.poll_pending_llm_turn();
    assert!(state.is_thread_running(&background_id));
    let foreground_id: String = state.create_new_thread();
    assert_ne!(foreground_id, background_id);
    assert_eq!(state.get_active_thread_id().get_untracked(), foreground_id);
    let mut started: AgentCallRecord = make_test_call(
        "background-call",
        "",
        AgentCallCategory::ToolCall,
        "builtin",
        "run_command",
        (AgentCallStatus::Running, 0),
        "",
    );
    let _: &mut AgentCallRecord =
        started.set_arguments_json("{\"command\":\"cargo test\"}".to_string());
    let mut finished: AgentCallRecord = started.clone();
    let _: &mut AgentCallRecord = finished
        .set_status(AgentCallStatus::Succeeded)
        .set_duration_ms(25)
        .set_output_text("background command ok".to_string());
    let second: AgentCallRecord = make_test_call(
        "background-call-2",
        "",
        AgentCallCategory::McpCall,
        "docs-mcp",
        "query_docs",
        (AgentCallStatus::Running, 0),
        "",
    );
    let events: Vec<LlmStreamEvent> = vec![
        LlmStreamEvent::Delta("background stream text".to_string()),
        LlmStreamEvent::CallStarted(started),
        LlmStreamEvent::CallFinished(finished.clone()),
        LlmStreamEvent::CallStarted(second.clone()),
    ];
    for event in events.into_iter() {
        let _: Result<(), SendError<LlmStreamEvent>> = tx.send(event);
    }
    assert!(state.poll_pending_llm_turn());
    assert!(state.get_thread_call_records().get_untracked().is_empty());
    assert!(
        state
            .get_streaming_call_records()
            .get_untracked()
            .is_empty()
    );
    let threads: Vec<AgentConversationThread> = state.get_threads().get_untracked();
    let background: &AgentConversationThread = threads
        .iter()
        .find(|thread: &&AgentConversationThread| thread.get_id() == &background_id)
        .expect("background thread must remain stored");
    let foreground: &AgentConversationThread = threads
        .iter()
        .find(|thread: &&AgentConversationThread| thread.get_id() == &foreground_id)
        .expect("foreground thread must remain stored");
    assert_eq!(background.get_call_records().len(), 2);
    assert!(foreground.get_call_records().is_empty());
    assert!(
        background
            .get_call_records()
            .iter()
            .any(|record: &AgentCallRecord| {
                record.get_id() == "background-call"
                    && record.get_status() == AgentCallStatus::Succeeded
                    && record.get_output_text() == "background command ok"
            })
    );
    assert!(
        background
            .get_call_records()
            .iter()
            .any(|record: &AgentCallRecord| {
                record.get_id() == "background-call-2"
                    && record.get_status() == AgentCallStatus::Running
            })
    );
    let run_states: BTreeMap<String, ThreadSidebarRuntime> =
        state.get_thread_run_states().get_untracked();
    assert_eq!(
        run_states
            .get(&background_id)
            .map(|runtime: &ThreadSidebarRuntime| runtime.get_status()),
        Some(ThreadRunStatus::Running)
    );
    assert_eq!(state.get_composer_focus_nonce().get_untracked(), 0);
    state.request_composer_focus();
    assert_eq!(state.get_composer_focus_nonce().get_untracked(), 1);
    state.request_composer_focus();
    assert_eq!(state.get_composer_focus_nonce().get_untracked(), 2);
    let _: bool = state.get_composer_focus_nonce().set(u64::MAX);
    state.request_composer_focus();
    assert_eq!(state.get_composer_focus_nonce().get_untracked(), 1);
    let mut turn: LlmAgentTurnResult = LlmAgentTurnResult::new(
        "background final".to_string(),
        "background-model".to_string(),
        2,
        30,
        60,
        30,
    );
    let _: &mut LlmAgentTurnResult = turn.set_call_records(vec![finished, second]);
    let _: Result<(), SendError<LlmStreamEvent>> =
        tx.send(LlmStreamEvent::Completed(Box::new(Ok(turn))));
    assert!(state.poll_pending_llm_turn());
    assert!(!state.is_thread_running(&background_id));
    assert_eq!(state.get_active_thread_id().get_untracked(), foreground_id);
    let finalized_threads: Vec<AgentConversationThread> = state.get_threads().get_untracked();
    let finalized_background: &AgentConversationThread = finalized_threads
        .iter()
        .find(|thread: &&AgentConversationThread| thread.get_id() == &background_id)
        .expect("finalized background thread must remain stored");
    assert_eq!(finalized_background.get_call_records().len(), 2);
    assert!(
        finalized_background
            .get_messages()
            .iter()
            .any(|message: &ChatMessageData| { message.get_content() == "background final" })
    );
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

fn scroll_chat_stream_to(app: &mut App, target_y: f32) {
    let _: FrameStats = settle_app_animations(app);
    let scroll_opt: Option<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == CHAT_STREAM_SCROLL_A11Y)
                {
                    return Some(NodeId::new(idx as u32, node.get_generation()));
                }
            }
            None
        },
        None,
    );
    if let Some(scroll_nid) = scroll_opt {
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let clamped_y: f32 = if target_y < 0.0 {
                    tree.get_node(scroll_nid)
                        .map(|n: &SceneNode| {
                            let lb: LayoutBox = n.get_layout_box();
                            (lb.get_content_size().get_height() - lb.get_bounds().get_height())
                                .max(0.0)
                        })
                        .unwrap_or(0.0)
                } else {
                    target_y
                };
                tree.set_scroll_offset(scroll_nid, Point::new(0.0, clamped_y));
            },
            (),
        );
        let _: FrameStats = settle_app_animations(app);
    }
}

fn click_visible_chat_btn(app: &mut App, needle: &str) -> bool {
    let _: FrameStats = settle_app_animations(app);
    let hits: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, needle),
        Vec::new(),
    );
    let Some((nid, mut rect)) = hits.into_iter().next() else {
        return false;
    };
    if rect.get_y() < 0.0 || rect.get_y() > 700.0 {
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.request_scroll_into_view(nid);
            },
            (),
        );
        let _: FrameStats = settle_app_animations(app);
        if let Some(updated) = app
            .get_scene()
            .with_read(|tree: &SceneTree| tree.node_screen_bounds(nid), None)
        {
            rect = updated;
        }
    }
    let wid: WindowId = app.get_window_state().get_id();
    let cx: f32 = rect.get_x() + rect.get_width() * 0.5;
    let cy: f32 = rect.get_y() + rect.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(cx, cy)));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(cx, cy)));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(cx, cy)));
    let _: FrameStats = settle_app_animations(app);
    true
}

#[test]
fn chat_read_aloud_voice_notice_dismiss_and_windowed_load_earlier() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("chat-read-aloud-window");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = create_isolated_topology_app(&ws, 860);
    state.set_ui_locale(AppLocale::En);
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let mut tele: TelemetryVisibility = prefs.get_telemetry();
    let _: &mut TelemetryVisibility = tele.set_show_message_tokens(true);
    let _: &mut UserPreferences = prefs
        .set_output_level(ChatOutputLevel::FullProcess)
        .set_telemetry(tele);
    let _: bool = state.get_user_preferences().set(prefs);
    let mut seeded: Vec<ChatMessageData> = Vec::new();
    for idx in 0..34usize {
        let role: ChatRole = if idx % 2 == 0 {
            ChatRole::User
        } else {
            ChatRole::Assistant
        };
        let author: &str = if idx % 2 == 0 {
            CHAT_AUTHOR_USER
        } else {
            CHAT_AUTHOR_CLIENT
        };
        let mut msg: ChatMessageData = ChatMessageData::new(
            format!("win-msg-{idx}"),
            role,
            author.to_string(),
            format!("Windowed message {idx} verifying read aloud and history windowing."),
            "12:00".to_string(),
        );
        if idx == 33 {
            let _: &mut ChatMessageData = msg.set_token_usage("120 tok".to_string());
        }
        seeded.push(msg);
    }
    let fallback_msg: ChatMessageData = ChatMessageData::new(
        "win-msg-fallback".to_string(),
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT.to_string(),
        String::new(),
        "12:01".to_string(),
    );
    seeded.push(fallback_msg);
    let mut timelines: BTreeMap<String, Vec<ChatTimelineSegment>> = BTreeMap::new();
    let _: Option<Vec<ChatTimelineSegment>> = timelines.insert(
        "win-msg-fallback".to_string(),
        vec![ChatTimelineSegment::Text {
            markdown: "Fallback timeline prose for read aloud.".to_string(),
        }],
    );
    let _: bool = state.get_message_timelines().set(timelines);
    let _: bool = state.get_chat_messages().set(seeded);
    let _: FrameStats = settle_app_animations(&mut app);
    let before_load_has_first: bool = app.get_scene().with_read(
        |tree: &SceneTree| has_visible_text(tree, "Windowed message 0"),
        false,
    );
    assert!(!before_load_has_first);
    scroll_chat_stream_to(&mut app, 0.0);
    assert!(click_visible_chat_btn(&mut app, CHAT_LOAD_EARLIER_A11Y));
    let after_load_has_first: bool = app.get_scene().with_read(
        |tree: &SceneTree| has_visible_text(tree, "Windowed message 0"),
        false,
    );
    assert!(after_load_has_first);
    scroll_chat_stream_to(&mut app, -1.0);
    assert!(click_visible_chat_btn(&mut app, CHAT_MSG_READ_ALOUD_A11Y));
    let _: bool = state
        .get_speaking_message_id()
        .set(Some("win-msg-33".to_string()));
    let _: bool = state.get_voice_is_speaking().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    let has_stop_btn: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            !find_visible_button_by_label(tree, CHAT_MSG_STOP_READING_A11Y).is_empty()
        },
        false,
    );
    assert!(has_stop_btn);
    let mut msgs_after: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    msgs_after.push(ChatMessageData::new(
        "win-msg-35".to_string(),
        ChatRole::User,
        CHAT_AUTHOR_USER.to_string(),
        "Trigger remount while win-msg-33 is actively speaking.".to_string(),
        "12:02".to_string(),
    ));
    let _: bool = state.get_chat_messages().set(msgs_after);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(click_visible_chat_btn(&mut app, CHAT_MSG_STOP_READING_A11Y));
    let _: bool = state.get_voice_is_speaking().set(false);
    let _: bool = state.get_speaking_message_id().set(None);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(click_visible_chat_btn(&mut app, CHAT_CALL_BTN_COPY));
    let _: bool = state
        .get_voice_notice()
        .set("TTS error: synthesis unavailable".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(click_visible_chat_btn(
        &mut app,
        CHAT_VOICE_NOTICE_DISMISS_A11Y
    ));
    assert!(state.get_voice_notice().get_untracked().is_empty());
    drop(app);
    ReactiveRuntime::reset();
    let mobile_home: PathBuf = ws.join("mobile-home");
    fs::create_dir_all(&mobile_home).unwrap();
    let mobile_spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::Ios,
        RenderMode::Software,
        390,
        844,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut mobile_app, mobile_state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(mobile_spec, Some(mobile_home))
            .unwrap();
    mobile_state.set_ui_locale(AppLocale::En);
    let mut mobile_msgs: Vec<ChatMessageData> = Vec::new();
    for idx in 0..33usize {
        mobile_msgs.push(ChatMessageData::new(
            format!("mob-msg-{idx}"),
            if idx % 2 == 0 {
                ChatRole::User
            } else {
                ChatRole::Assistant
            },
            CHAT_AUTHOR_CLIENT.to_string(),
            format!("Mobile message {idx}"),
            "12:00".to_string(),
        ));
    }
    let mut mobile_charter: TaskCharter = TaskCharter::new("Mobile goal".to_string());
    let _: &mut TaskCharter = mobile_charter.set_milestones(vec![CharterMilestone::new(
        "m-1".to_string(),
        "Ship mobile".to_string(),
        MilestoneStatus::Done,
    )]);
    let _: bool = mobile_state.get_task_charter().set(mobile_charter);
    let _: bool = mobile_state.get_chat_messages().set(mobile_msgs);
    let _: bool = mobile_state
        .get_voice_notice()
        .set("TTS error: audio device unavailable".to_string());
    let _: bool = mobile_state.get_chrome_hidden().set(true);
    let _: bool = mobile_state.get_composer_streaming().set(true);
    let _: bool = mobile_state
        .get_active_plugin_view_id()
        .set(VIEW_ID_ANALYTICS.to_string());
    let _: FrameStats = settle_app_animations(&mut mobile_app);
    let _: bool = mobile_state
        .get_active_plugin_view_id()
        .set(VIEW_ID_CORE_CHAT.to_string());
    let _: FrameStats = settle_app_animations(&mut mobile_app);
    let _: bool = mobile_state.get_composer_streaming().set(false);
    mobile_state.reveal_chrome();
    let _: FrameStats = settle_app_animations(&mut mobile_app);
    scroll_chat_stream_to(&mut mobile_app, 0.0);
    assert!(click_visible_chat_btn(
        &mut mobile_app,
        CHAT_LOAD_EARLIER_A11Y
    ));
    assert!(click_visible_chat_btn(
        &mut mobile_app,
        CHAT_VOICE_NOTICE_DISMISS_A11Y
    ));
    drop(mobile_app);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn chat_plus_popover_actions_voice_call_plugin_toggle_and_inspector_chips() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("chat-plus-inspector-chips");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = create_isolated_topology_app(&ws, 860);
    let loc: AppLocale = state.active_locale_untracked();
    let cam_label: &str = t(loc, I18N_KEY_VISION_CAMERA);
    let scr_label: &str = t(loc, I18N_KEY_VISION_SCREEN_SHARE);
    let topo_a11y: &str = t(loc, I18N_KEY_CHAT_INSPECTOR_TOPOLOGY_A11Y);
    let return_local_lbl: &str = t(loc, I18N_KEY_CHAT_REMOTE_RETURN_LOCAL);
    assert!(click_visible_chat_btn(&mut app, CHAT_ATTACH_A11Y_BTN));
    assert!(click_visible_chat_btn(
        &mut app,
        CHAT_PLUS_ACTION_ATTACH_A11Y
    ));
    assert!(
        state
            .get_overlay_stack()
            .get_untracked()
            .contains(&OverlayLayer::AttachModal)
    );
    assert!(state.pop_top_overlay());
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(click_visible_chat_btn(&mut app, CHAT_ATTACH_A11Y_BTN));
    assert!(click_visible_chat_btn(&mut app, cam_label));
    let _: bool = state.get_camera_active().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(click_visible_chat_btn(&mut app, CHAT_ATTACH_A11Y_BTN));
    assert!(click_visible_chat_btn(&mut app, scr_label));
    let _: bool = state.get_screen_share_active().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(click_visible_chat_btn(&mut app, CHAT_ATTACH_A11Y_BTN));
    assert!(click_visible_chat_btn(&mut app, CHAT_VOICE_CALL_A11Y_BTN));
    state.end_voice_call();
    let _: bool = state.get_camera_active().set(false);
    let _: bool = state.get_screen_share_active().set(false);
    let _: FrameStats = settle_app_animations(&mut app);
    let orig_snaps: Vec<PluginStatusSnapshot> = state.get_plugin_snapshots().get_untracked();
    let disabled_snaps: Vec<PluginStatusSnapshot> = orig_snaps
        .iter()
        .map(|snap: &PluginStatusSnapshot| {
            let mut copy: PluginStatusSnapshot = snap.clone();
            if copy.get_manifest().get_id() == PLUGIN_ID_BUILTIN_VOICE {
                let _: &mut PluginStatusSnapshot = copy.set_enabled(false);
            }
            copy
        })
        .collect();
    let _: bool = state.get_plugin_snapshots().set(disabled_snaps);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_plugin_snapshots().set(orig_snaps);
    let _: FrameStats = settle_app_animations(&mut app);
    let more_a11y: &str = t(loc, I18N_KEY_SHELL_BTN_MORE_ACTIONS);
    assert!(click_visible_chat_btn(&mut app, more_a11y));
    assert!(click_visible_chat_btn(&mut app, CHAT_INSPECTOR_A11Y_MCP));
    assert_eq!(
        state.get_chat_inspector_tab().get_untracked(),
        Some(ChatInspectorTab::Mcp)
    );
    assert!(click_visible_chat_btn(&mut app, more_a11y));
    assert!(click_visible_chat_btn(&mut app, CHAT_INSPECTOR_A11Y_CALLS));
    assert_eq!(
        state.get_chat_inspector_tab().get_untracked(),
        Some(ChatInspectorTab::Calls)
    );
    assert!(click_visible_chat_btn(&mut app, more_a11y));
    assert!(click_visible_chat_btn(&mut app, topo_a11y));
    assert_eq!(
        state.get_chat_inspector_tab().get_untracked(),
        Some(ChatInspectorTab::Topology)
    );
    assert!(click_visible_chat_btn(&mut app, more_a11y));
    assert!(click_visible_chat_btn(
        &mut app,
        CHAT_INSPECTOR_A11Y_CHARTER
    ));
    assert_eq!(
        state.get_chat_inspector_tab().get_untracked(),
        Some(ChatInspectorTab::Charter)
    );
    state.toggle_chat_inspector_tab(ChatInspectorTab::Charter);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: String = state.create_new_thread_with_target(ThreadExecutionTarget::RemotePc {
        pc_id: "pc-test-1".to_string(),
        pc_name: "Studio Mac".to_string(),
    });
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(click_visible_chat_btn(&mut app, return_local_lbl));
    assert_eq!(
        state.get_active_thread_target().get_untracked(),
        ThreadExecutionTarget::Local
    );
    drop(app);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn chat_live_streaming_slot_reasoning_scroll_copy_and_failed_call_card() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("chat-stream-reasoning-failed");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = create_isolated_topology_app(&ws, 860);
    state.set_ui_locale(AppLocale::En);
    let mut full_prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let _: &mut UserPreferences = full_prefs.set_output_level(ChatOutputLevel::FullProcess);
    let _: bool = state.get_user_preferences().set(full_prefs);
    let failed_call: AgentCallRecord = make_test_call(
        "failed-c1",
        "persisted-m1",
        AgentCallCategory::ToolCall,
        "shell",
        "run_check",
        (AgentCallStatus::Failed, 42),
        "stderr: exit code 1",
    );
    let persisted_msg: ChatMessageData = ChatMessageData::new(
        "persisted-m1".to_string(),
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT.to_string(),
        "Persisted answer with failed call and reasoning.".to_string(),
        "12:00".to_string(),
    );
    let mut reasonings: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = reasonings.insert(
        "persisted-m1".to_string(),
        "Persisted reasoning trace line 1\nPersisted reasoning trace line 2".to_string(),
    );
    let _: bool = state.get_thread_call_records().set(vec![failed_call]);
    let _: bool = state.get_message_reasonings().set(reasonings);
    let _: bool = state.get_chat_messages().set(vec![persisted_msg]);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(click_visible_chat_btn(&mut app, "run_check"));
    assert!(click_visible_chat_btn(&mut app, "run_check"));
    assert!(click_visible_chat_btn(&mut app, CHAT_REASONING_TITLE));
    assert!(click_visible_chat_btn(&mut app, CHAT_REASONING_A11Y_COPY));
    assert!(click_visible_chat_btn(&mut app, CHAT_REASONING_TITLE));
    let long_thought: String = (0..28usize)
        .map(|idx: usize| format!("Step {idx}: inspecting streaming reasoning buffer line."))
        .collect::<Vec<String>>()
        .join("\n");
    let live_call: AgentCallRecord = make_test_call(
        "live-c1",
        "",
        AgentCallCategory::ToolCall,
        "workspace",
        "read_file",
        (AgentCallStatus::Running, 15),
        "reading...",
    );
    let live_callout: DynamicUiBlock = DynamicUiBlock::Callout {
        title: "Live status".to_string(),
        description: "Streaming callout block.".to_string(),
        tone: DynamicTone::Primary,
    };
    let live_gate: DynamicUiBlock = DynamicUiBlock::ApprovalGate {
        approval_id: "req-live-1".to_string(),
        title: "Approve shell".to_string(),
        command_or_path: "echo hi".to_string(),
        risk_summary: "low risk".to_string(),
        allow_yolo_shortcut: false,
    };
    let _: bool = state.get_streaming_call_records().set(vec![live_call]);
    let _: bool = state
        .get_streaming_dynamic_blocks()
        .set(vec![live_callout.clone(), live_gate]);
    let _: bool = state.get_streaming_timeline().set(vec![
        ChatTimelineSegment::Text {
            markdown: "   ".to_string(),
        },
        ChatTimelineSegment::Reasoning {
            text: String::new(),
        },
        ChatTimelineSegment::Call {
            call_id: "live-c1".to_string(),
        },
        ChatTimelineSegment::DynamicBlock { block_index: 0 },
        ChatTimelineSegment::DynamicBlock { block_index: 1 },
        ChatTimelineSegment::Text {
            markdown: "Live alpha prose".to_string(),
        },
        ChatTimelineSegment::Reasoning {
            text: long_thought.clone(),
        },
    ]);
    let _: bool = state.get_composer_streaming().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    let scroll_well_opt: Option<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !is_visible_in_scene(tree, nid) {
                    continue;
                }
                if node.style_ref().get_layout().get_overflow() == Overflow::Scroll
                    && let Some(bounds) = tree.node_screen_bounds(nid)
                    && bounds.get_height() > 20.0
                    && bounds.get_height() <= CHAT_REASONING_MAX_HEIGHT_PX + 8.0
                {
                    return Some((nid, bounds));
                }
            }
            None
        },
        None,
    );
    if let Some((well_nid, well_rect)) = scroll_well_opt {
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_scroll_offset(well_nid, Point::new(0.0, 24.0));
            },
            (),
        );
        let wid: WindowId = app.get_window_state().get_id();
        let wx: f32 = well_rect.get_x() + well_rect.get_width() * 0.5;
        let wy: f32 = well_rect.get_y() + well_rect.get_height() * 0.5;
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(wx, wy)));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 20.0)));
        let _: FrameStats = settle_app_animations(&mut app);
    }
    let mut updated_tl: Vec<ChatTimelineSegment> = state.get_streaming_timeline().get_untracked();
    if let Some(ChatTimelineSegment::Text { markdown }) = updated_tl.get_mut(5) {
        markdown.push_str(" + delta");
    }
    if let Some(ChatTimelineSegment::Reasoning { text }) = updated_tl.get_mut(6) {
        text.push_str("\nStep 28: final live reasoning delta.");
    }
    let _: bool = state.get_streaming_timeline().set(updated_tl.clone());
    let _: FrameStats = settle_app_animations(&mut app);
    updated_tl.push(ChatTimelineSegment::Text {
        markdown: "Continuation tail segment.".to_string(),
    });
    let _: bool = state.get_streaming_timeline().set(updated_tl);
    let _: FrameStats = settle_app_animations(&mut app);
    let reasoning_btns: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, CHAT_REASONING_LIVE_BADGE),
        Vec::new(),
    );
    if let Some((_, live_hdr_rect)) = reasoning_btns.last() {
        let wid: WindowId = app.get_window_state().get_id();
        let cx: f32 = live_hdr_rect.get_x() + live_hdr_rect.get_width() * 0.5;
        let cy: f32 = live_hdr_rect.get_y() + live_hdr_rect.get_height() * 0.5;
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(cx, cy)));
        app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(cx, cy)));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(cx, cy)));
        let _: FrameStats = settle_app_animations(&mut app);
        app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(cx, cy)));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(cx, cy)));
        let _: FrameStats = settle_app_animations(&mut app);
    }
    let _: bool = state.get_streaming_timeline().set(Vec::new());
    let _: bool = state.get_streaming_dynamic_blocks().set(vec![live_callout]);
    let _: bool = state
        .get_streaming_msg_content()
        .set("Flat streaming prose.".to_string());
    let _: bool = state
        .get_streaming_reasoning_content()
        .set("Flat reasoning trace.".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_composer_streaming().set(false);
    let _: FrameStats = settle_app_animations(&mut app);
    drop(app);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn send_while_streaming_retry_code_preview_topology_pan_and_list_cache_work_end_to_end() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("chat-ux-full-upgrade-ws");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = create_isolated_topology_app(&ws, 430);
    state.set_ui_locale(AppLocale::En);
    state.set_send_dispatch_mode(SendDispatchMode::Queue);

    let _: bool = state.get_composer_streaming().set(true);
    state.submit_user_input("queued follow up prompt");
    let queued: Vec<String> = state.get_queued_user_prompts().get_untracked();
    assert_eq!(queued, vec!["queued follow up prompt".to_string()]);
    assert!(
        !state
            .get_status_banner()
            .get_untracked()
            .contains("AI 正在回复中")
    );

    state.set_send_dispatch_mode(SendDispatchMode::Interrupt);
    let _: bool = state
        .get_streaming_msg_content()
        .set("partial answer".to_string());
    state.submit_user_input("interrupt prompt now");
    assert!(
        state
            .get_chat_messages()
            .get_untracked()
            .iter()
            .any(|m: &ChatMessageData| m.get_role() == ChatRole::User
                && m.get_content() == "interrupt prompt now")
    );

    let u1: ChatMessageData = ChatMessageData::new(
        "u-retry-1".to_string(),
        ChatRole::User,
        "You".to_string(),
        "Please summarize this".to_string(),
        "12:00:00".to_string(),
    );
    let a_partial: ChatMessageData = ChatMessageData::new(
        "a-partial-1".to_string(),
        ChatRole::Assistant,
        "Agent".to_string(),
        "Partial...".to_string(),
        "12:00:01".to_string(),
    );
    let a_err: ChatMessageData = ChatMessageData::new(
        "a-err-1".to_string(),
        ChatRole::Assistant,
        CHAT_AUTHOR_CLIENT.to_string(),
        "Model request error: timeout".to_string(),
        "12:00:02".to_string(),
    );
    let _: bool = state
        .get_chat_messages()
        .set(vec![u1.clone(), a_partial, a_err]);
    assert!(state.retry_failed_turn(Some("a-err-1")));
    let msgs_after_retry: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(
        !msgs_after_retry
            .iter()
            .any(|m: &ChatMessageData| m.get_id() == "a-err-1")
    );
    assert!(
        msgs_after_retry
            .iter()
            .any(|m: &ChatMessageData| m.get_id() == "a-partial-1")
    );
    assert!(
        msgs_after_retry
            .iter()
            .any(|m: &ChatMessageData| m.get_id() == "u-retry-1")
    );
    assert!(state.retry_failed_turn(None));
    let _: bool = state.get_chat_messages().set(Vec::new());
    assert!(!state.retry_failed_turn(None));
    assert_eq!(
        state.get_status_banner().get_untracked(),
        MSG_RETRY_NO_FAILED_TURN
    );

    let m_keep_1: ChatMessageData = ChatMessageData::new(
        "cache-m1".to_string(),
        ChatRole::User,
        "You".to_string(),
        "First cached message".to_string(),
        "12:01:00".to_string(),
    );
    let m_keep_2: ChatMessageData = ChatMessageData::new(
        "cache-m2".to_string(),
        ChatRole::Assistant,
        "Agent".to_string(),
        "Second cached message".to_string(),
        "12:01:01".to_string(),
    );
    let _: bool = state
        .get_chat_messages()
        .set(vec![m_keep_1.clone(), m_keep_2.clone()]);
    let _: FrameStats = settle_app_animations(&mut app);
    fn find_text_node(tree: &SceneTree, needle: &str) -> Option<NodeId> {
        for (idx, node) in tree.get_nodes().iter().enumerate() {
            if !node.get_alive() {
                continue;
            }
            if let NodeKind::Text(ref txt) = *node.get_kind()
                && txt.contains(needle)
            {
                return Some(NodeId::new(idx as u32, node.get_generation()));
            }
        }
        None
    }
    let m1_node_before: Option<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| find_text_node(tree, "First cached message"),
        None,
    );
    let m_keep_3: ChatMessageData = ChatMessageData::new(
        "cache-m3".to_string(),
        ChatRole::User,
        "You".to_string(),
        "Third appended message".to_string(),
        "12:01:02".to_string(),
    );
    let _: bool = state
        .get_chat_messages()
        .set(vec![m_keep_1, m_keep_2, m_keep_3]);
    let _: FrameStats = settle_app_animations(&mut app);
    let m1_node_after: Option<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| find_text_node(tree, "First cached message"),
        None,
    );
    assert!(m1_node_before.is_some());
    assert_eq!(m1_node_before, m1_node_after);

    state.open_file_preview("src/lib.rs");
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(state.is_layer_visible(OverlayLayer::CodeViewer));
    let _: bool = state
        .get_code_stage_mode()
        .set_if_changed(CodeStageMode::Diff);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state
        .get_code_stage_mode()
        .set_if_changed(CodeStageMode::Preview);
    let _: FrameStats = settle_app_animations(&mut app);
    let has_collapse_btn: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|n: &SceneNode| {
                n.get_alive()
                    && n.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        a.get_label() == "Collapse" || a.get_label() == "Expand"
                    })
            })
        },
        false,
    );
    assert!(!has_collapse_btn);
    let close_pt_opt: Option<Point> = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, n) in tree.get_nodes().iter().enumerate() {
                if !n.get_alive() {
                    continue;
                }
                if n.a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == EXP_BTN_CLOSE_MODAL)
                {
                    let nid: NodeId = NodeId::new(idx as u32, n.get_generation());
                    if let Some(b) = tree.node_screen_bounds(nid)
                        && b.get_width() > 0.0
                    {
                        return Some(Point::new(
                            b.get_x() + b.get_width() * 0.5,
                            b.get_y() + b.get_height() * 0.5,
                        ));
                    }
                }
            }
            None
        },
        None,
    );
    let close_pt: Point = close_pt_opt.expect("code preview close action button");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(close_pt.get_x(), close_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(close_pt.get_x(), close_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(close_pt.get_x(), close_pt.get_y()),
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.is_layer_visible(OverlayLayer::CodeViewer));

    let _: bool = state.get_thread_call_records().set(vec![
        make_test_call(
            "tp-1",
            "cache-m2",
            AgentCallCategory::ToolCall,
            "builtin",
            "read_file",
            (AgentCallStatus::Succeeded, 40),
            "ok",
        ),
        make_test_call(
            "tp-2",
            "cache-m2",
            AgentCallCategory::ToolCall,
            "builtin",
            "run_command",
            (AgentCallStatus::Succeeded, 60),
            "ok",
        ),
    ]);
    state.open_topology_fullscreen();
    let _: FrameStats = settle_app_animations(&mut app);
    fn find_fs_canvas(tree: &SceneTree) -> Option<(NodeId, NodeId, Rect)> {
        for (idx, n) in tree.get_nodes().iter().enumerate() {
            if !n.get_alive() {
                continue;
            }
            if matches!(n.get_kind(), NodeKind::Canvas(_))
                && n.a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label().contains("topology graph"))
            {
                let cid: NodeId = NodeId::new(idx as u32, n.get_generation());
                if let Some(pid) = n.parent_id()
                    && let Some(b) = tree.node_screen_bounds(cid)
                    && b.get_width() >= 700.0
                {
                    return Some((pid, cid, b));
                }
            }
        }
        None
    }
    let (fs_scroll, fs_canvas, fs_bounds): (NodeId, NodeId, Rect) = app
        .get_scene()
        .with_read(find_fs_canvas, None)
        .expect("fullscreen topology canvas");
    let start_x: f32 = fs_bounds.get_x() + 180.0;
    let start_y: f32 = fs_bounds.get_y() + 140.0;
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(start_x, start_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(start_x, start_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(start_x, start_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(start_x, start_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerCancel(wid, 1));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(start_x, start_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(start_x - 120.0, start_y - 30.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(start_x - 120.0, start_y - 30.0),
    ));
    let _: FrameStats = settle_app_animations(&mut app);
    let (scroll_after_pan, scroll_lb): (Point, LayoutBox) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let lb: LayoutBox = tree
                .get_node(fs_scroll)
                .map(|n: &SceneNode| n.get_layout_box())
                .unwrap_or_default();
            (lb.get_scroll_offset(), lb)
        },
        (Point::default(), LayoutBox::default()),
    );
    assert!(
        scroll_after_pan.get_y() >= 25.0,
        "expected drag pan scroll_y >= 25, got scroll={scroll_after_pan:?}, scroll_lb={scroll_lb:?}, canvas_bounds={fs_bounds:?}"
    );

    let same_calls: Vec<AgentCallRecord> = state.get_thread_call_records().get_untracked();
    let _: bool = state.get_thread_call_records().set(same_calls);
    let _: FrameStats = settle_app_animations(&mut app);
    let (fs_scroll_after, fs_canvas_after, _): (NodeId, NodeId, Rect) = app
        .get_scene()
        .with_read(find_fs_canvas, None)
        .expect("fullscreen topology canvas retained");
    assert_eq!(fs_scroll, fs_scroll_after);
    assert_eq!(fs_canvas, fs_canvas_after);
    let scroll_after_tick: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(fs_scroll)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset())
                .unwrap_or_default()
        },
        Point::default(),
    );
    assert!((scroll_after_tick.get_y() - scroll_after_pan.get_y()).abs() < 0.5);
    state.close_topology_fullscreen();

    let (tx, rx): (Sender<VoiceAsyncEvent>, Receiver<VoiceAsyncEvent>) = channel();
    {
        let AgentClientState {
            pending_voice_rxs,
            voice_tts_generation,
            ..
        } = &state;
        pending_voice_rxs.borrow_mut().push(rx);
        voice_tts_generation.set(5);
    }
    let _: bool = state.get_voice_is_speaking().set(true);
    let _: bool = state
        .get_speaking_message_id()
        .set(Some("active-msg".to_string()));
    let _: Result<(), SendError<VoiceAsyncEvent>> = tx.send(VoiceAsyncEvent::SynthesisFinished {
        generation: 3,
        outcome: Err("stale cancelled tts".to_string()),
    });
    let _: bool = state.poll_voice_events();
    assert!(state.get_voice_is_speaking().get_untracked());
    assert_eq!(
        state.get_speaking_message_id().get_untracked().as_deref(),
        Some("active-msg")
    );

    drop(app);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn motion_reveal_and_popover_enter_exit_cover_animated_and_reduced_modes() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.create_view(Style::default());
    tree.set_root(root);
    let section: NodeId = tree.create_view(Style::default());
    let backdrop: NodeId = tree.create_view(Style::default());
    let card: NodeId = tree.create_view(Style::default());
    tree.append_child(root, section);
    tree.append_child(root, backdrop);
    tree.append_child(backdrop, card);

    animate_reveal_section(&mut tree, section, false);
    assert!(tree.has_active_transitions());
    animate_reveal_exit(&mut tree, section, false);
    assert!(tree.has_active_transitions());
    animate_reveal_section(&mut tree, section, true);
    animate_reveal_exit(&mut tree, section, true);
    animate_reveal_exit(&mut tree, section, false);

    animate_popover_enter(&mut tree, backdrop, card, false);
    assert!(tree.has_active_transitions());
    animate_popover_enter(&mut tree, backdrop, card, false);
    animate_popover_exit(&mut tree, backdrop, card, false);
    assert!(tree.has_active_transitions());
    animate_popover_enter(&mut tree, backdrop, card, true);
    animate_popover_exit(&mut tree, backdrop, card, true);
    animate_popover_exit(&mut tree, backdrop, card, false);
}

#[test]
fn chronological_call_topology_and_resizable_workspace_panel_widths_and_subagent_limits() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("round2-topology-split-ws");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1360,
        820,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    let _: FrameStats = settle_app_animations(&mut app);

    state.set_max_subagents(12);
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_max_subagents(),
        12
    );
    assert_eq!(
        state
            .subagent_config_store_snapshot()
            .get_max_concurrent_agents(),
        12
    );

    state.set_workspace_panel_widths(Some(320.0), Some(360.0), Some(600.0));
    let prefs_after: UserPreferences = state.get_user_preferences().get_untracked();
    assert!((prefs_after.get_sidebar_width_px() - 320.0).abs() < 0.5);
    assert!((prefs_after.get_right_explorer_width_px() - 360.0).abs() < 0.5);
    assert!((prefs_after.get_code_viewer_width_px() - 600.0).abs() < 0.5);

    let swarm_engine: SwarmBoardEngine = SwarmBoardEngine::create();
    let _: SwarmBoardSnapshot = swarm_engine.start_swarm("Audit", "Verify topology order");
    let _: u64 = swarm_engine.add_worker("researcher", "Researcher", "Scan workspace");
    let swarm_snap: SwarmBoardSnapshot = swarm_engine.snapshot();
    let mut call_shell: AgentCallRecord = AgentCallRecord::new(
        "c-1".to_string(),
        AgentCallCategory::ToolCall,
        "subagent:researcher".to_string(),
        "run_command".to_string(),
        r#"{"command":"cargo check"}"#.to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = call_shell.set_duration_ms(42);
    let mut call_fs: AgentCallRecord = AgentCallRecord::new(
        "c-2".to_string(),
        AgentCallCategory::ToolCall,
        "coordinator".to_string(),
        "read_file".to_string(),
        r#"{"path":"Cargo.toml"}"#.to_string(),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = call_fs.set_duration_ms(12);
    let graph: AgentCallTopologyGraph =
        build_session_call_topology("gpt-5", &[call_shell, call_fs], &[], &swarm_snap, &[]);
    let researcher_edge: &AgentTopologyEdge = graph
        .get_edges()
        .iter()
        .find(|e: &&AgentTopologyEdge| e.get_latest_label().contains("#1 · run_command"))
        .expect("chronological #1 edge from researcher");
    assert_eq!(researcher_edge.get_from_id(), "swarm:researcher");
    let fs_edge: &AgentTopologyEdge = graph
        .get_edges()
        .iter()
        .find(|e: &&AgentTopologyEdge| e.get_latest_label().contains("#2 · read_file"))
        .expect("chronological #2 edge from coordinator");
    assert_eq!(fs_edge.get_from_id(), CHAT_TOPOLOGY_NODE_COORDINATOR);
    assert!(researcher_edge.get_first_seq() < fs_edge.get_first_seq());

    assert_zero_ui_anomaly_errors(&mut app, "round2-resizable-workspace");

    let wid: WindowId = app.get_window_state().get_id();
    let gutter_x: f32 = 323.0;
    let gutter_y: f32 = 360.0;
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(gutter_x, gutter_y),
    ));
    let _: FrameStats = app.step_frame().expect("hover gutter");
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(gutter_x, gutter_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(gutter_x + 40.0, gutter_y),
    ));
    let _: FrameStats = app.step_frame().expect("drag gutter");
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(gutter_x + 40.0, gutter_y),
    ));
    let _: FrameStats = app.step_frame().expect("release gutter");
    let widened_w: f32 = state
        .get_user_preferences()
        .get_untracked()
        .get_sidebar_width_px();
    assert!(
        widened_w > 340.0,
        "dragging left workspace gutter right must widen sidebar (got {widened_w})"
    );
    let reset_x: f32 = widened_w + 3.0;
    for _ in 0..2 {
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(reset_x, gutter_y),
        ));
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::mouse(reset_x, gutter_y),
        ));
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::mouse(reset_x, gutter_y),
        ));
    }
    let _: FrameStats = app.step_frame().expect("double click reset gutter");
    let reset_w: f32 = state
        .get_user_preferences()
        .get_untracked()
        .get_sidebar_width_px();
    assert!(
        (reset_w - DEFAULT_SIDEBAR_WIDTH_PX).abs() < 1.0,
        "double-clicking gutter must reset sidebar to default (got {reset_w})"
    );

    let _: bool = Context::take_toggle_window_maximize_request();
    let hdr_x: f32 = 760.0;
    let hdr_y: f32 = 24.0;
    for _ in 0..2 {
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(hdr_x, hdr_y),
        ));
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::mouse(hdr_x, hdr_y),
        ));
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::mouse(hdr_x, hdr_y),
        ));
    }
    assert!(
        Context::take_toggle_window_maximize_request(),
        "double-clicking desktop header bar must request OS window maximize toggle"
    );
    let _: FrameStats = app.step_frame().expect("step after header double-click");

    drop(app);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn round3_settings_mobile_tabs_model_empty_add_numeric_tuning_qr_and_voice_caption() {
    let mut snap: VoiceCallSnapshot = VoiceCallSnapshot::default();
    let _: &mut VoiceCallSnapshot = snap
        .set_state(VoiceCallState::Listening)
        .set_ai_transcript("Previous AI reply".to_string())
        .set_interim_transcript("Hello multilingual".to_string());
    let (cap_interim, muted_interim): (String, bool) = resolve_live_voice_caption(&snap);
    assert_eq!(cap_interim, "Hello multilingual");
    assert!(!muted_interim);
    let _: &mut VoiceCallSnapshot = snap
        .set_interim_transcript(String::new())
        .set_user_transcript("Recognized user question".to_string())
        .set_state(VoiceCallState::Thinking);
    let (cap_user, muted_user): (String, bool) = resolve_live_voice_caption(&snap);
    assert_eq!(cap_user, "Recognized user question");
    assert!(!muted_user);
    let _: &mut VoiceCallSnapshot = snap.set_state(VoiceCallState::Speaking);
    let (cap_ai, _): (String, bool) = resolve_live_voice_caption(&snap);
    assert_eq!(cap_ai, "Previous AI reply");
    let _: &mut VoiceCallSnapshot = snap
        .set_state(VoiceCallState::Inactive)
        .set_ai_transcript(String::new());
    let (cap_idle_user, _): (String, bool) = resolve_live_voice_caption(&snap);
    assert_eq!(cap_idle_user, "Recognized user question");
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("round3-settings-models-qr");
    let (mut app, state): (App, AgentClientState) = create_isolated_topology_app(&ws, 820);
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(!state.get_model_form_open().get_untracked());
    assert!(state.get_model_form_id().get_untracked().is_empty());
    assert!(state.get_model_form_base_url().get_untracked().is_empty());
    assert!(state.get_model_form_model_id().get_untracked().is_empty());
    state.open_empty_model_form();
    assert!(state.get_model_form_open().get_untracked());
    assert!(state.get_model_form_base_url().get_untracked().is_empty());
    state.close_model_form();
    assert!(!state.get_model_form_open().get_untracked());
    let _: bool = state.on_foreground_resume();
    SystemCapabilities::clear_clipboard_cache();
    state.scan_qr_to_pair_pc();
    SystemCapabilities::cache_clipboard_text(
        "euv-pair://v1?url=http%3A%2F%2F127.0.0.1%3A9&token=abc&name=TestPC",
    );
    state.scan_qr_to_pair_pc();
    SystemCapabilities::clear_clipboard_cache();
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_zero_ui_anomaly_errors(&mut app, "round3-desktop-settings-split-scroll");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    let _: FrameStats = settle_app_animations(&mut app);
    let mob_loc: AppLocale = state.active_locale_untracked();
    let mobile_tabs_ok: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            has_visible_text(tree, t(mob_loc, I18N_KEY_SETTINGS_TAB_GENERAL))
                && has_visible_text(tree, t(mob_loc, I18N_KEY_SETTINGS_TAB_MODELS))
                && has_visible_text(tree, t(mob_loc, I18N_KEY_SETTINGS_TAB_AGENT))
                && !has_visible_text(tree, t(mob_loc, I18N_KEY_SETTINGS_TAB_VOICE))
                && !has_visible_text(tree, t(mob_loc, I18N_KEY_SETTINGS_TAB_EXTENSIONS))
        },
        false,
    );
    assert!(
        mobile_tabs_ok,
        "only the 3 core Settings tabs must be mounted and visible on mobile"
    );
    assert_zero_ui_anomaly_errors(&mut app, "round3-mobile-settings-3-core-tabs");
    drop(app);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn round3_deferred_post_frame1_startup_runs_off_thread_without_blocking_cold_start() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("round3-deferred-startup-ws");
    let home: PathBuf = make_app_temp_dir("round3-deferred-startup-home");
    seed_sample_workspace(&ws);
    let _: Result<(), io::Error> = fs::create_dir_all(ws.join("Library").join("Caches"));
    let _: Result<(), io::Error> =
        fs::write(ws.join("Library").join("Caches").join("huge.bin"), "x");
    let state: AgentClientState = AgentClientState::initialize_deferred(
        ws.clone(),
        Some(home.clone()),
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    assert!(
        state
            .get_workspace_tree()
            .get_untracked()
            .get_children()
            .is_empty()
    );
    assert!(!state.has_pending_deferred_startup());
    assert!(!state.poll_deferred_post_frame1_init());
    state.run_deferred_post_frame1_init();
    let mut applied: bool = false;
    for _ in 0..600 {
        if state.poll_deferred_post_frame1_init() {
            applied = true;
            break;
        }
        if !state.has_pending_deferred_startup() {
            applied = state.poll_deferred_post_frame1_init();
            break;
        }
        sleep(Duration::from_millis(20));
    }
    assert!(
        applied,
        "background post-frame1 startup scan must complete and apply"
    );
    assert!(!state.has_pending_deferred_startup());
    let tree: FileTreeNode = state.get_workspace_tree().get_untracked();
    assert!(!tree.get_children().is_empty());
    let library_node: Option<&FileTreeNode> = tree
        .get_children()
        .iter()
        .find(|child: &&FileTreeNode| child.get_name() == "Library");
    assert!(
        library_node.is_some_and(|node: &FileTreeNode| node.get_children().is_empty()),
        "OS Library folder must stay collapsed without recursive traversal"
    );
    let headless_deferred: AgentClientState = AgentClientState::initialize_deferred(
        ws.clone(),
        None,
        DevicePlatform::MacOs,
        PermissionMode::AutoSafe,
    );
    headless_deferred.run_deferred_post_frame1_init();
    assert!(!headless_deferred.has_pending_deferred_startup());
    assert!(
        !headless_deferred
            .get_workspace_tree()
            .get_untracked()
            .get_children()
            .is_empty()
    );
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn round4_cold_start_first_frame_produces_non_blank_pixels_under_budget() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("round4-cold-start-gate-ws");
    let home: PathBuf = make_app_temp_dir("round4-cold-start-gate-home");
    seed_sample_workspace(&ws);
    let t0: Instant = Instant::now();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
    let stats: FrameStats = app.step_frame().unwrap();
    let cold_start_ms: f64 = t0.elapsed().as_secs_f64() * 1_000.0;
    let non_blank_pixels: usize = app
        .get_renderer()
        .framebuffer()
        .map(|fb: &Framebuffer| {
            fb.get_pixels()
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|px: &&[u8; 4]| px[0] != 255 || px[1] != 255 || px[2] != 255)
                .count()
        })
        .unwrap_or(0);
    assert!(stats.get_draw_batches() > 0);
    assert!(
        non_blank_pixels > 20_000,
        "agent cold-start Frame 1 must paint real non-blank UI pixels, got {non_blank_pixels}"
    );
    let cold_limit_ms: f64 = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        10_000.0
    } else {
        2_500.0
    };
    assert!(
        cold_start_ms < cold_limit_ms,
        "agent cold-start Frame 1 exceeded debug white-screen ceiling: {cold_start_ms:.1}ms (limit={cold_limit_ms:.0}ms)"
    );
    let audit: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(
        audit.get_error_count(),
        0,
        "agent cold-start 16-rule UI anomaly audit failed: {:?}",
        audit.get_findings()
    );
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn round5_global_permission_settings_cleanup_and_live_swarm_panel() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("round5-global-perm-swarm-ws");
    let home: PathBuf = make_app_temp_dir("round5-global-perm-swarm-home");
    seed_sample_workspace(&ws);
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        820,
        ws.clone(),
        PermissionMode::AutoSafe,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone())).unwrap();
    let tid_a: String = state.get_active_thread_id().get_untracked();
    let tid_b: String = state.create_new_thread();
    state.set_permission_mode(PermissionMode::Yolo);
    state.select_thread(&tid_a);
    assert_eq!(
        state.get_permission_policy().get_untracked().get_mode(),
        PermissionMode::Yolo
    );
    assert_eq!(
        state.effective_permission_mode_for_thread(&tid_a),
        PermissionMode::Yolo
    );
    assert_eq!(
        state.effective_permission_mode_for_thread(&tid_b),
        PermissionMode::Yolo
    );
    state.set_permission_mode(PermissionMode::AskAlways);
    state.select_thread(&tid_b);
    assert_eq!(
        state.get_permission_policy().get_untracked().get_mode(),
        PermissionMode::AskAlways
    );
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    let agent_tab_lbl: &str = t(state.active_locale_untracked(), I18N_KEY_SETTINGS_TAB_AGENT);
    let agent_tab_pt: Option<(f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(ref txt) = *node.get_kind()
                    && txt == agent_tab_lbl
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return Some((
                            bounds.get_x() + bounds.get_width() * 0.5,
                            bounds.get_y() + bounds.get_height() * 0.5,
                        ));
                    }
                }
            }
            None
        },
        None,
    );
    assert!(agent_tab_pt.is_some());
    let (ax, ay): (f32, f32) = agent_tab_pt.unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::mouse(ax, ay);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
    let _: FrameStats = settle_app_animations(&mut app);
    let has_redundant_approval: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|node: &SceneNode| {
                node.get_alive()
                    && matches!(
                        node.get_kind(),
                        NodeKind::Text(txt) if txt == "Approval Policy" || txt == "Plan Mode (Read-Only)"
                    )
            })
        },
        false,
    );
    assert!(!has_redundant_approval);
    assert_zero_ui_anomaly_errors(&mut app, "round5-settings-agent-tab");
    state.close_overlay(OverlayLayer::SettingsModal);
    let scheduler: AsyncSubAgentScheduler = state.subagent_scheduler();
    let (live_worker, live_gate): (AsyncSubAgentTaskRecord, Sender<()>) = spawn_gated_subagent(
        &scheduler,
        "live-worker",
        "Live Swarm Worker",
        "Verify live swarm panel wiring",
        Ok("LIVE_SWARM_OK"),
    );
    assert!(!live_worker.get_task_id().is_empty());
    state.select_plugin_view(VIEW_ID_BUILTIN_SWARM);
    let _: FrameStats = settle_app_animations(&mut app);
    let roster_lbl: &str = t(state.active_locale_untracked(), I18N_KEY_SWARM_TAB_ROSTER);
    let roster_tab_pt: Option<(f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(ref txt) = *node.get_kind()
                    && txt == roster_lbl
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return Some((
                            bounds.get_x() + bounds.get_width() * 0.5,
                            bounds.get_y() + bounds.get_height() * 0.5,
                        ));
                    }
                }
            }
            None
        },
        None,
    );
    assert!(roster_tab_pt.is_some());
    let (rx, ry): (f32, f32) = roster_tab_pt.unwrap();
    let rev: PointerEvent = PointerEvent::mouse(rx, ry);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, rev));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, rev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, rev));
    let _: FrameStats = settle_app_animations(&mut app);
    let shows_live_worker: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|node: &SceneNode| {
                node.get_alive()
                    && matches!(
                        node.get_kind(),
                        NodeKind::Text(txt) if txt.contains("Live Swarm Worker") || txt.contains("live-worker")
                    )
            })
        },
        false,
    );
    assert!(shows_live_worker);
    assert_zero_ui_anomaly_errors(&mut app, "round5-swarm-live-roster");
    let _: Result<(), SendError<()>> = live_gate.send(());
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn round5_locked_core_plugins_mobile_tabs_plugins_center_and_download_coalescing() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("round5-plugins-tabs-ws");
    let home: PathBuf = make_app_temp_dir("round5-plugins-tabs-home");
    seed_sample_workspace(&ws);
    let viewports: [(&str, u32, u32); 4] = [
        ("mobile-360", 360, 800),
        ("mobile-390", 390, 844),
        ("tablet-768", 768, 1024),
        ("desktop-1280", 1280, 820),
    ];
    for (vp_name, vw, vh) in viewports.into_iter() {
        for is_dark in [false, true] {
            ReactiveRuntime::reset();
            let mut spec: AgentBootSpec = AgentBootSpec::new(
                if vw < 600 {
                    PlatformKind::Android
                } else {
                    PlatformKind::MacOs
                },
                RenderMode::Software,
                vw,
                vh,
                ws.clone(),
                PermissionMode::AutoSafe,
            );
            let _: &mut AgentBootSpec = spec.set_initial_scale(1.0);
            let (mut app, state): (App, AgentClientState) =
                AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone()))
                    .expect("create round5 audit app");
            state.set_ui_locale(AppLocale::En);
            state.set_theme_mode_preference(
                if is_dark {
                    ThemeModePreference::Dark
                } else {
                    ThemeModePreference::Light
                },
                is_dark,
            );
            let _: FrameStats = settle_app_animations(&mut app);
            let snaps: Vec<PluginStatusSnapshot> = state.get_plugin_snapshots().get_untracked();
            let voice_snap: &PluginStatusSnapshot = snaps
                .iter()
                .find(|s: &&PluginStatusSnapshot| {
                    s.get_manifest().get_id() == PLUGIN_ID_BUILTIN_VOICE
                })
                .expect("VoicePlugin must be registered");
            assert!(voice_snap.get_enabled());
            assert_eq!(
                voice_snap.get_manifest().get_lock_policy(),
                PluginLockPolicy::MandatoryLocked
            );
            let peer_snap: &PluginStatusSnapshot = snaps
                .iter()
                .find(|s: &&PluginStatusSnapshot| {
                    s.get_manifest().get_id() == PLUGIN_ID_BUILTIN_PEER_BRIDGE
                })
                .expect("PeerBridgePlugin must be registered");
            assert!(peer_snap.get_enabled());
            assert_eq!(
                peer_snap.get_manifest().get_lock_policy(),
                PluginLockPolicy::MandatoryLocked
            );
            assert!(state.toggle_plugin(PLUGIN_ID_BUILTIN_VOICE, false).is_err());
            assert!(
                state
                    .toggle_plugin(PLUGIN_ID_BUILTIN_PEER_BRIDGE, false)
                    .is_err()
            );
            state.select_plugin_view(VIEW_ID_CORE_PLUGINS);
            let _: FrameStats = settle_app_animations(&mut app);
            assert_zero_ui_anomaly_errors(
                &mut app,
                &format!("round5-plugins-center-{vp_name}-dark-{is_dark}"),
            );
            state.select_plugin_view(VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS);
            let _: FrameStats = settle_app_animations(&mut app);
            assert_zero_ui_anomaly_errors(
                &mut app,
                &format!("round5-peer-bridge-plugin-{vp_name}-dark-{is_dark}"),
            );
            state.select_plugin_view(VIEW_ID_VOICE);
            let _: FrameStats = settle_app_animations(&mut app);
            assert_zero_ui_anomaly_errors(
                &mut app,
                &format!("round5-voice-studio-plugin-{vp_name}-dark-{is_dark}"),
            );
            if vw < 600 {
                state.push_overlay(OverlayLayer::SettingsModal);
                let _: FrameStats = settle_app_animations(&mut app);
                assert_zero_ui_anomaly_errors(
                    &mut app,
                    &format!("round5-mobile-settings-{vp_name}-dark-{is_dark}"),
                );
                let _: bool = state.pop_top_overlay();
                let _: FrameStats = settle_app_animations(&mut app);
            }
            drop(app);
            drop(state);
        }
    }
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn round6_streaming_openui_progressive_list_and_playable_game_canvas() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let partial_md: &str = "Building list:\n```openui\nroot = Stack([r1, r2, r3])\nr1 = Card([Text(\"Item Alpha\")])\nr2 = Card([Text(\"Item Beta\")])\nr3 = Card([Text(\"Item Ga";
    let (prose, blocks): (String, Vec<DynamicUiBlock>) =
        split_streaming_markdown_and_openui(partial_md);
    assert!(prose.contains("Building list:"));
    assert!(!prose.contains("Item Alpha"));
    assert_eq!(blocks.len(), 1);
    let ws: PathBuf = make_app_temp_dir("round6-openui-game-ws");
    let home: PathBuf = make_app_temp_dir("round6-openui-game-home");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AskAlways,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone()))
            .expect("create round6 openui app");
    state.set_ui_locale(AppLocale::En);
    let game_md: &str = "Play Snake:\n```openui\nroot = Stack([game])\ngame = GameCanvas(\"Mini Snake\", 320, 180, draw_fn, tick_fn, 33, key_fn, \"\", \"\", true)\ndraw_fn = Script(\"\"\"clear(\"#0f172a\"); rect(state.x, 40, 20, 20, \"#22c55e\");\"\"\")\ntick_fn = Script(\"\"\"state.x = state.x + 2;\"\"\")\nkey_fn = Script(\"\"\"if (event.key == \"ArrowRight\") { state.x = state.x + 10; }\"\"\")\n```";
    let (_, game_blocks): (String, Vec<DynamicUiBlock>) =
        split_streaming_markdown_and_openui(game_md);
    assert_eq!(game_blocks.len(), 1);
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_streaming_timeline()
        .set(vec![ChatTimelineSegment::Text {
            markdown: game_md.to_string(),
        }]);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_zero_ui_anomaly_errors(&mut app, "round6-streaming-game-canvas");
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn round6_three_tier_config_per_session_workspace_keep_ratio_and_thread_hint_removed() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws_a: PathBuf = make_app_temp_dir("round6-ws-a");
    let ws_b: PathBuf = make_app_temp_dir("round6-ws-b");
    let ws_default: PathBuf = make_app_temp_dir("round6-ws-default");
    let home: PathBuf = make_app_temp_dir("round6-3tier-home");
    seed_sample_workspace(&ws_a);
    seed_sample_workspace(&ws_b);
    seed_sample_workspace(&ws_default);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws_a.clone(),
        PermissionMode::AskAlways,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone()))
            .expect("create round6 3tier app");
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let tid_a: String = state.get_active_thread_id().get_untracked();
    let mut prefs: UserPreferences = state.get_user_preferences().get_untracked();
    let mut defs: NewSessionDefaults = prefs.get_new_session_defaults().clone();
    let _: &mut NewSessionDefaults = defs
        .set_default_workspace_path(ws_default.to_string_lossy().into_owned())
        .set_default_permission_mode(PermissionMode::PlanReadOnly)
        .set_default_output_level(ChatOutputLevel::ToolCalls);
    let _: &mut UserPreferences = prefs
        .set_auto_compact_keep_ratio_pct(40)
        .set_new_session_defaults(defs);
    state.update_preferences(prefs);
    assert_eq!(
        state
            .get_user_preferences()
            .get_untracked()
            .get_auto_compact_keep_ratio_pct(),
        40
    );
    let ws_default_canon: String = fs::canonicalize(&ws_default)
        .unwrap_or_else(|_: io::Error| ws_default.clone())
        .to_string_lossy()
        .into_owned();
    let tid_b: String = state.create_new_thread_with_target(ThreadExecutionTarget::Local);
    assert_eq!(state.get_workspace_path().get_untracked(), ws_default_canon);
    assert_eq!(
        state
            .resolve_thread_effective_config(&tid_b)
            .get_permission_mode(),
        PermissionMode::PlanReadOnly
    );
    let ws_b_str: String = ws_b.to_string_lossy().into_owned();
    let ws_b_canon: String = state.switch_workspace_root(&ws_b_str).unwrap();
    assert_eq!(state.get_workspace_path().get_untracked(), ws_b_canon);
    let ws_a_canon: String = fs::canonicalize(&ws_a)
        .unwrap_or_else(|_: io::Error| ws_a.clone())
        .to_string_lossy()
        .into_owned();
    state.select_thread(&tid_a);
    assert_eq!(state.get_workspace_path().get_untracked(), ws_a_canon);
    state.select_thread(&tid_b);
    assert_eq!(state.get_workspace_path().get_untracked(), ws_b_canon);
    let resolved_b: ResolvedSessionConfig = state.resolve_thread_effective_config(&tid_b);
    assert_eq!(
        resolved_b.get_workspace_path().as_str(),
        ws_b_canon.as_str()
    );
    let _: FrameStats = settle_app_animations(&mut app);
    let hint_leaked: bool = app.get_scene().with_read(
        |tree: &SceneTree| has_visible_text(tree, "Right-click") || has_visible_text(tree, "右键"),
        false,
    );
    assert!(!hint_leaked);
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws_a);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws_b);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws_default);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn round6_workbench_isolation_remote_offline_topology_isolation_and_analytics_non_negative() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("round6-iso-ws");
    let home: PathBuf = make_app_temp_dir("round6-iso-home");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        800,
        ws.clone(),
        PermissionMode::AskAlways,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone()))
            .expect("create round6 isolation app");
    state.set_ui_locale(AppLocale::En);
    let _: FrameStats = settle_app_animations(&mut app);
    let before_msgs: usize = state.get_chat_messages().get_untracked().len();
    let handled: bool = state.dispatch_plugin_command_in_workbench("/memory list");
    assert!(handled);
    assert_eq!(state.get_chat_messages().get_untracked().len(), before_msgs);
    let tid_1: String = state.get_active_thread_id().get_untracked();
    let mut sub_req: SubAgentDispatchRequest = SubAgentDispatchRequest::new(
        "scout".to_string(),
        "Researcher".to_string(),
        "Check isolated topology".to_string(),
        SwarmWorkspaceMode::Inherit,
        true,
        "coordinator".to_string(),
    );
    let _: &mut SubAgentDispatchRequest = sub_req.set_thread_id(tid_1.clone());
    let _: AsyncSubAgentTaskRecord = state.subagent_scheduler().spawn_async(
        sub_req,
        |_req: SubAgentDispatchRequest, _cancel: Arc<AtomicBool>| Ok("done".to_string()),
    );
    let topo_1: AgentCallTopologyGraph = build_session_call_topology_for_state(&state);
    assert!(
        topo_1
            .get_nodes()
            .iter()
            .any(|n: &AgentTopologyNode| n.get_id() == "subagent:scout")
    );
    let _tid_2: String = state.create_new_thread_with_target(ThreadExecutionTarget::Local);
    let topo_2: AgentCallTopologyGraph = build_session_call_topology_for_state(&state);
    assert!(
        !topo_2
            .get_nodes()
            .iter()
            .any(|n: &AgentTopologyNode| n.get_id() == "subagent:scout")
    );
    let mut pc: PairedPcProfile = PairedPcProfile::new(
        "pc-r6".to_string(),
        "Mac Studio".to_string(),
        "http://127.0.0.1:49999".to_string(),
        "tok".to_string(),
        "euv-agent".to_string(),
        "gpt-4.1".to_string(),
    );
    let _: &mut PairedPcProfile = pc.set_online(true);
    let _: bool = state.get_paired_pcs().set(vec![pc]);
    let _: bool = state
        .get_active_thread_target()
        .set(ThreadExecutionTarget::RemotePc {
            pc_id: "pc-r6".to_string(),
            pc_name: "Mac Studio".to_string(),
        });
    state.set_remote_peer_online("pc-r6", false);
    let _: FrameStats = settle_app_animations(&mut app);
    let shows_offline: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            has_visible_text(tree, "Disconnected") && has_visible_text(tree, "Reconnect")
        },
        false,
    );
    assert!(shows_offline);
    assert_zero_ui_anomaly_errors(&mut app, "round6-remote-offline-banner");
    let snap: AnalyticsDashboardSnapshot =
        AnalyticsDashboardSnapshot::empty(AnalyticsGranularity::Hour);
    let opt: EuvChartOption = build_token_line_chart_option(&snap, ThemeTokens::default());
    assert!(format!("{:?}", opt.get_y_axes()[0]).contains("min: Some(0.0)"));
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    assert_zero_ui_anomaly_errors(&mut app, "round6-settings-roles-and-tier2");
    let _: bool = state.pop_top_overlay();
    let _: bool = state.get_center_view().set(WorkspaceCenterView::Skills);
    let _: FrameStats = settle_app_animations(&mut app);
    let has_skill_delete: bool = app.get_scene().with_read(
        |tree: &SceneTree| !find_visible_button_by_label(tree, "Delete").is_empty(),
        false,
    );
    assert!(!has_skill_delete);
    assert_zero_ui_anomaly_errors(&mut app, "round6-skills-no-delete");
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn round6_interactive_game_canvas_settings_roles_and_tier_coverage() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("round6-cov-ws");
    let home: PathBuf = make_app_temp_dir("round6-cov-home");
    seed_sample_workspace(&ws);
    ReactiveRuntime::reset();
    let spec: AgentBootSpec = AgentBootSpec::new(
        PlatformKind::MacOs,
        RenderMode::Software,
        1280,
        2400,
        ws.clone(),
        PermissionMode::AskAlways,
    );
    let (mut app, state): (App, AgentClientState) =
        AgentClientState::create_app_for_platform_with_home(spec, Some(home.clone()))
            .expect("create round6 cov app");
    state.set_ui_locale(AppLocale::En);
    let wid: WindowId = app.get_window_state().get_id();
    let game_md: &str = "Interactive Game:\n```openui\nstate = { x: 20, y: 30, score: 0 }\nroot = Stack([game, run_btn, err_btn])\nrun_btn = Button(\"Boost\", @Script(\"state.score = state.score + 5; toast('boosted');\"), \"primary\")\nerr_btn = Button(\"BadScript\", @Script(\"let z = 1 / 0;\"), \"outline\")\ngame = GameCanvas(\"Arcade\", 320, 180, draw_fn, { on_tick: @tick_fn, tick_ms: 20, on_key: @key_fn, on_pointer_down: @ptr_down_fn, on_pointer_move: @ptr_move_fn, controls: true })\ndraw_fn = Script(\"\"\"clear(\"#0f172a\"); rect(state.x, state.y, 20, 20, \"#22c55e\", 4); rect_stroke(2, 2, 316, 176, \"#38bdf8\", 2, 4); circle(100, 90, 12, \"#f59e0b\"); circle_stroke(140, 90, 14, \"#a855f7\", 2); line(0, 0, 80, 60, \"#ef4444\", 2); text(12, 16, \"Score\", 12, \"#ffffff\");\"\"\")\ntick_fn = Script(\"\"\"state.x = state.x + 2;\"\"\")\nkey_fn = Script(\"\"\"state.score = state.score + 1;\"\"\")\nptr_down_fn = Script(\"\"\"state.x = event.x;\"\"\")\nptr_move_fn = Script(\"\"\"state.y = event.y;\"\"\")\n```";
    let _: bool = state.get_composer_streaming().set(true);
    let _: bool = state
        .get_streaming_timeline()
        .set(vec![ChatTimelineSegment::Text {
            markdown: game_md.to_string(),
        }]);
    let _: FrameStats = settle_app_animations(&mut app);
    for label in [
        "Boost",
        "BadScript",
        "Pause",
        "Play",
        "Reset",
        "◀",
        "▲",
        "▼",
        "▶",
    ] {
        let hits: Vec<(NodeId, Rect)> = app.get_scene().with_read(
            |tree: &SceneTree| find_visible_button_by_label(tree, label),
            Vec::new(),
        );
        assert!(
            !hits.is_empty(),
            "expected visible game control button: {label}"
        );
        let (_, bounds): (NodeId, Rect) = hits[0];
        let pt: Point = Point::new(
            bounds.get_x() + bounds.get_width() * 0.5,
            bounds.get_y() + bounds.get_height() * 0.5,
        );
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::new(
                1,
                PointerDevice::Mouse,
                pt,
                PointerButton::Primary,
                1.0,
                Modifiers::default(),
            ),
        ));
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::new(
                1,
                PointerDevice::Mouse,
                pt,
                PointerButton::Primary,
                0.0,
                Modifiers::default(),
            ),
        ));
        let _: FrameStats = app.step_frame().unwrap();
    }
    let canvas_hit_opt: Option<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if matches!(node.get_kind(), NodeKind::Canvas(_)) {
                        let b: Rect = node.get_layout_box().get_bounds();
                        if b.get_width() >= 200.0 && b.get_height() >= 100.0 {
                            return Some((nid, b));
                        }
                    }
                    for ch in tree.children_iter(nid) {
                        stack.push(ch);
                    }
                }
            }
            None
        },
        None,
    );
    if let Some((canvas_nid, cb)) = canvas_hit_opt {
        let c_pt1: Point = Point::new(cb.get_x() + 40.0, cb.get_y() + 40.0);
        let c_pt2: Point = Point::new(cb.get_x() + 80.0, cb.get_y() + 60.0);
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::new(
                1,
                PointerDevice::Mouse,
                c_pt1,
                PointerButton::Primary,
                1.0,
                Modifiers::default(),
            ),
        ));
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::new(
                1,
                PointerDevice::Mouse,
                c_pt2,
                PointerButton::Primary,
                1.0,
                Modifiers::default(),
            ),
        ));
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::new(
                1,
                PointerDevice::Mouse,
                c_pt2,
                PointerButton::Primary,
                0.0,
                Modifiers::default(),
            ),
        ));
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(canvas_nid));
            },
            (),
        );
        for key_code in [
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
            KeyCode::Space,
            KeyCode::Enter,
            KeyCode::Escape,
            KeyCode::Character('w'),
            KeyCode::Tab,
        ] {
            app.dispatch_window_event(WindowEvent::KeyDown(
                wid,
                KeyEvent::new(key_code, Modifiers::default(), false),
            ));
        }
        let _: FrameStats = app.step_frame().unwrap();
    }
    sleep(Duration::from_millis(35));
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_composer_streaming().set(false);
    let _: bool = state.get_streaming_timeline().set(Vec::new());
    let _: FrameStats = settle_app_animations(&mut app);
    sleep(Duration::from_millis(30));
    let _: FrameStats = app.step_frame().unwrap();
    state.push_overlay(OverlayLayer::SettingsModal);
    let _: FrameStats = settle_app_animations(&mut app);
    for label in [
        "Save Defaults",
        "Agent",
        "Researcher",
        "Edit",
        "Save Profile",
        "OFF",
        "ON",
        "Delete",
    ] {
        let hits: Vec<(NodeId, Rect)> = app.get_scene().with_read(
            |tree: &SceneTree| find_visible_button_by_label(tree, label),
            Vec::new(),
        );
        assert!(
            !hits.is_empty(),
            "expected visible settings button: {label}"
        );
        let (_, bounds): (NodeId, Rect) = hits[0];
        let pt: Point = Point::new(
            bounds.get_x() + bounds.get_width() * 0.5,
            bounds.get_y() + bounds.get_height() * 0.5,
        );
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::new(
                1,
                PointerDevice::Mouse,
                pt,
                PointerButton::Primary,
                1.0,
                Modifiers::default(),
            ),
        ));
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::new(
                1,
                PointerDevice::Mouse,
                pt,
                PointerButton::Primary,
                0.0,
                Modifiers::default(),
            ),
        ));
        let _: FrameStats = settle_app_animations(&mut app);
    }
    let _: bool = state.pop_top_overlay();
    let _: bool = state.get_center_view().set(WorkspaceCenterView::Swarm);
    let _: FrameStats = settle_app_animations(&mut app);
    for label in ["Researcher", "Edit"] {
        let hits: Vec<(NodeId, Rect)> = app.get_scene().with_read(
            |tree: &SceneTree| find_visible_button_by_label(tree, label),
            Vec::new(),
        );
        if let Some((_, bounds)) = hits.first().copied() {
            let pt: Point = Point::new(
                bounds.get_x() + bounds.get_width() * 0.5,
                bounds.get_y() + bounds.get_height() * 0.5,
            );
            app.dispatch_window_event(WindowEvent::PointerDown(
                wid,
                PointerEvent::new(
                    1,
                    PointerDevice::Mouse,
                    pt,
                    PointerButton::Primary,
                    1.0,
                    Modifiers::default(),
                ),
            ));
            app.dispatch_window_event(WindowEvent::PointerUp(
                wid,
                PointerEvent::new(
                    1,
                    PointerDevice::Mouse,
                    pt,
                    PointerButton::Primary,
                    0.0,
                    Modifiers::default(),
                ),
            ));
            let _: FrameStats = settle_app_animations(&mut app);
        }
    }
    let _: bool = state.dispatch_plugin_command_in_workbench("/skills list");
    let _: bool = state.dispatch_plugin_command_in_workbench("/swarm status");
    assert!(state.open_external_url("   ").is_err());
    state.set_remote_peer_online("pc-r6", true);
    let active_tid: String = state.get_active_thread_id().get_untracked();
    let _: Result<(), SendError<RemoteMirrorTurn>> = state.remote_mirror_tx.send((
        "mirror-remote-1".to_string(),
        "Phone Remote Session".to_string(),
        "Check build".to_string(),
        "Build green".to_string(),
    ));
    let _: Result<(), SendError<RemoteMirrorTurn>> = state.remote_mirror_tx.send((
        "mirror-remote-1".to_string(),
        "Phone Remote Session".to_string(),
        "Follow up".to_string(),
        "All good".to_string(),
    ));
    let _: Result<(), SendError<RemoteMirrorTurn>> = state.remote_mirror_tx.send((
        active_tid,
        "Active Mirror".to_string(),
        "Ping active".to_string(),
        "Pong active".to_string(),
    ));
    assert!(state.poll_remote_mirrored_turns());
    assert!(!state.poll_remote_mirrored_turns());
    state.refresh_workspace_tree_async();
    sleep(Duration::from_millis(60));
    let _: bool = state.poll_async_workspace_tree_refresh();
    let _: bool = state
        .get_active_thread_target()
        .set(ThreadExecutionTarget::RemotePc {
            pc_id: "missing-pc".to_string(),
            pc_name: "Missing".to_string(),
        });
    state.refresh_workspace_tree_async();
    sleep(Duration::from_millis(60));
    let _: bool = state.poll_async_workspace_tree_refresh();
    let _: bool = state
        .get_active_thread_target()
        .set(ThreadExecutionTarget::Local);
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn chat_messages_code_blocks_tool_calls_and_explorer_preview_enable_text_selection() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let ws: PathBuf = make_app_temp_dir("chat-text-select-and-tree-v095");
    seed_sample_workspace(&ws);
    let probe_file: PathBuf = ws.join("select_probe.rs");
    fs::write(
        &probe_file,
        "pub fn explorer_select_probe() -> usize {\n    99\n}\n",
    )
    .unwrap();
    let (mut app, state): (App, AgentClientState) = AgentClientState::create_app_with_viewport(
        true,
        RenderMode::Software,
        1280,
        820,
        1.0,
        ws.clone(),
        PermissionMode::AutoSafe,
    )
    .unwrap();
    let _: bool = state.get_active_locale().set(AppLocale::En);
    state.set_chat_output_level(ChatOutputLevel::FullProcess);
    let mut call_read: AgentCallRecord = make_test_call(
        "sel-call-1",
        "msg-sel-assist",
        AgentCallCategory::ToolCall,
        "workspace",
        "read_file",
        (AgentCallStatus::Succeeded, 18),
        "Read 42 lines from select_probe.rs",
    );
    let _: &mut AgentCallRecord = call_read.set_arguments_json(
        "{\"path\":\"select_probe.rs\",\"probe_arg\":\"arg_select_token\"}".to_string(),
    );
    let mut call_cmd: AgentCallRecord = make_test_call(
        "sel-call-2",
        "msg-sel-assist",
        AgentCallCategory::ToolCall,
        "terminal",
        TOOL_RUN_COMMAND,
        (AgentCallStatus::Failed, 64),
        "{\"exit_code\":1,\"duration_ms\":64,\"stdout\":\"\",\"stderr\":\"error_select_stderr_line\"}",
    );
    let _: &mut AgentCallRecord =
        call_cmd.set_arguments_json("{\"command\":\"cargo check\"}".to_string());
    let call_mcp: AgentCallRecord = make_test_call(
        "sel-call-3",
        "msg-sel-assist",
        AgentCallCategory::McpCall,
        "mcp-search",
        "web_search",
        (AgentCallStatus::Running, 0),
        "",
    );
    let call_skill: AgentCallRecord = make_test_call(
        "sel-call-4",
        "msg-sel-assist",
        AgentCallCategory::SkillLoad,
        "skills",
        "memory_recall",
        (AgentCallStatus::AwaitingApproval, 0),
        "",
    );
    let call_client: AgentCallRecord = make_test_call(
        "sel-call-5",
        "msg-sel-assist",
        AgentCallCategory::ClientControl,
        "swarm-ctrl",
        "swarm_dispatch",
        (AgentCallStatus::Cancelled, 5),
        "",
    );
    let timeline: Vec<ChatTimelineSegment> = vec![
        ChatTimelineSegment::Text {
            markdown: "Assistant prose select probe\n\n```rust\nfn chat_code_select_probe() -> i32 { 7 }\n```".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "sel-call-1".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "sel-call-2".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "sel-call-3".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "sel-call-4".to_string(),
        },
        ChatTimelineSegment::Call {
            call_id: "sel-call-5".to_string(),
        },
        ChatTimelineSegment::Text {
            markdown: "Continuation prose select probe".to_string(),
        },
    ];
    let mut tl_map: BTreeMap<String, Vec<ChatTimelineSegment>> = BTreeMap::new();
    let _: Option<Vec<ChatTimelineSegment>> = tl_map.insert("msg-sel-assist".to_string(), timeline);
    let _: bool = state.get_thread_call_records().set(vec![
        call_read,
        call_cmd,
        call_mcp,
        call_skill,
        call_client,
    ]);
    let _: bool = state.get_message_timelines().set(tl_map);
    let user_msg: ChatMessageData = ChatMessageData::new(
        "msg-sel-user".to_string(),
        ChatRole::User,
        "You".to_string(),
        "12:30:00".to_string(),
        "User prompt select probe".to_string(),
    );
    let assist_msg: ChatMessageData = ChatMessageData::new(
        "msg-sel-assist".to_string(),
        ChatRole::Assistant,
        "Agent".to_string(),
        "12:30:02".to_string(),
        "Assistant prose select probe".to_string(),
    );
    let _: bool = state.get_chat_messages().set(vec![user_msg, assist_msg]);
    let _: FrameStats = settle_app_animations(&mut app);
    let find_selectable_text: fn(&SceneTree, &str) -> Option<TextSelectMode> =
        |tree: &SceneTree, needle: &str| -> Option<TextSelectMode> {
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if let NodeKind::Text(ref txt) = *node.get_kind()
                        && txt.contains(needle)
                    {
                        return Some(tree.effective_text_select_mode(nid));
                    }
                    for child_id in tree.children_iter(nid) {
                        stack.push(child_id);
                    }
                }
            }
            None
        };
    let user_mode: Option<TextSelectMode> = app.get_scene().with_read(
        |tree: &SceneTree| find_selectable_text(tree, "User prompt select probe"),
        None,
    );
    assert_eq!(user_mode, Some(TextSelectMode::SelectAndCopy));
    let assist_mode: Option<TextSelectMode> = app.get_scene().with_read(
        |tree: &SceneTree| find_selectable_text(tree, "Assistant prose select probe"),
        None,
    );
    assert_eq!(assist_mode, Some(TextSelectMode::SelectAndCopy));
    let cont_mode: Option<TextSelectMode> = app.get_scene().with_read(
        |tree: &SceneTree| find_selectable_text(tree, "Continuation prose select probe"),
        None,
    );
    assert_eq!(cont_mode, Some(TextSelectMode::SelectAndCopy));
    let code_mode: Option<TextSelectMode> = app.get_scene().with_read(
        |tree: &SceneTree| find_selectable_text(tree, "chat_code_select_probe"),
        None,
    );
    assert_eq!(code_mode, Some(TextSelectMode::SelectAndCopy));
    let burst_btns: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "5 steps"),
        Vec::new(),
    );
    assert_eq!(burst_btns.len(), 1);
    assert!(
        burst_btns[0].1.get_height() <= 46.0,
        "collapsed execution-tree burst header must remain <= 46px, got {}px",
        burst_btns[0].1.get_height()
    );
    state.toggle_call_group_expanded("msg-sel-assist:burst:1");
    let _: FrameStats = settle_app_animations(&mut app);
    let outcome_mode: Option<TextSelectMode> = app.get_scene().with_read(
        |tree: &SceneTree| find_selectable_text(tree, "Read 42 lines from select_probe.rs"),
        None,
    );
    assert_eq!(outcome_mode, Some(TextSelectMode::SelectAndCopy));
    let err_outcome_mode: Option<TextSelectMode> = app.get_scene().with_read(
        |tree: &SceneTree| find_selectable_text(tree, "error_select_stderr_line"),
        None,
    );
    assert_eq!(err_outcome_mode, Some(TextSelectMode::SelectAndCopy));
    state.toggle_call_record_expanded("sel-call-1");
    let _: FrameStats = settle_app_animations(&mut app);
    let call_arg_mode: Option<TextSelectMode> = app.get_scene().with_read(
        |tree: &SceneTree| find_selectable_text(tree, "arg_select_token"),
        None,
    );
    assert_eq!(call_arg_mode, Some(TextSelectMode::SelectAndCopy));
    assert_zero_ui_anomaly_errors(&mut app, "call-tree-light");
    state.toggle_theme_mode();
    let _: FrameStats = settle_app_animations(&mut app);
    assert_zero_ui_anomaly_errors(&mut app, "call-tree-dark");
    let preview_payload: FilePreviewPayload = FilePreviewPayload::new(
        "select_probe.rs".to_string(),
        "rust".to_string(),
        "pub fn explorer_select_probe() -> usize {\n    99\n}\n".to_string(),
        3,
        52,
        false,
    );
    let _: bool = state.get_file_preview().set(Some(preview_payload));
    let _: bool = state
        .get_code_stage_mode()
        .set_if_changed(CodeStageMode::Preview);
    state.push_overlay(OverlayLayer::CodeViewer);
    let _: FrameStats = settle_app_animations(&mut app);
    let explorer_code_mode: Option<TextSelectMode> = app.get_scene().with_read(
        |tree: &SceneTree| find_selectable_text(tree, "explorer_select_probe"),
        None,
    );
    assert_eq!(explorer_code_mode, Some(TextSelectMode::SelectAndCopy));
    let ts_mode: Option<TextSelectMode> = app.get_scene().with_read(
        |tree: &SceneTree| find_selectable_text(tree, "12:30:00"),
        None,
    );
    assert_eq!(ts_mode, Some(TextSelectMode::None));
    let author_mode: Option<TextSelectMode> = app
        .get_scene()
        .with_read(|tree: &SceneTree| find_selectable_text(tree, "Agent"), None);
    assert_eq!(author_mode, Some(TextSelectMode::None));
    let copy_btn_mode: Option<TextSelectMode> = app
        .get_scene()
        .with_read(|tree: &SceneTree| find_selectable_text(tree, "Copy"), None);
    if let Some(cm) = copy_btn_mode {
        assert_eq!(cm, TextSelectMode::None);
    }
    let sample_diff: FileDiffPayload = FileDiffPayload::new(
        "select_probe.rs".to_string(),
        "pub fn diff_old_select_probe() -> usize { 1 }\n".to_string(),
        "pub fn diff_new_select_probe() -> usize { 2 }\n".to_string(),
        1,
        1,
    );
    let _: bool = state.get_latest_diff().set(Some(sample_diff));
    let _: bool = state
        .get_code_stage_mode()
        .set_if_changed(CodeStageMode::Diff);
    let _: FrameStats = settle_app_animations(&mut app);
    let diff_code_mode: Option<TextSelectMode> = app.get_scene().with_read(
        |tree: &SceneTree| find_selectable_text(tree, "diff_new_select_probe"),
        None,
    );
    assert_eq!(diff_code_mode, Some(TextSelectMode::SelectAndCopy));
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn agent_dropdown_and_popover_lists_scroll_only_within_component_bounds() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("agent-dropdown-scroll-bounds");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = create_isolated_topology_app(&ws, 960);
    state.set_ui_locale(AppLocale::En);
    let mut store: ModelConfigStore = state.get_model_store().get_untracked();
    for idx in 1..=14usize {
        let mut prof: ModelProviderProfile = ModelProviderProfile::default();
        let _: &mut ModelProviderProfile = prof
            .set_id(format!("probe-model-{idx}"))
            .set_name(format!("Probe Model {idx}"))
            .set_model_id(format!("probe-model-{idx}"));
        store.get_mut_profiles().push(prof);
    }
    let _: bool = state.get_model_store().set(store);
    let _: FrameStats = settle_app_animations(&mut app);
    let wid: WindowId = app.get_window_state().get_id();
    fn find_menu_scroll(app_ref: &App, a11y_label: &str) -> Option<(NodeId, Rect)> {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if node
                        .a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_label() == a11y_label)
                    {
                        for child_id in tree.children_iter(nid) {
                            if let Some(cnode) = tree.get_node(child_id)
                                && cnode.layout_ref().get_overflow() == Overflow::Scroll
                                && let Some(rect) = tree.node_screen_bounds(child_id)
                                && rect.get_height() > 20.0
                            {
                                return Some((child_id, rect));
                            }
                        }
                    }
                }
                None
            },
            None,
        )
    }
    fn read_sy(app_ref: &App, nid: NodeId) -> f32 {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(nid)
                    .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                    .unwrap_or(0.0)
            },
            0.0,
        )
    }
    let _: bool = state.get_composer_draft().set("/".to_string());
    let _: FrameStats = settle_app_animations(&mut app);
    let slash_lbl: &str = t(AppLocale::En, I18N_KEY_CHAT_A11Y_SLASH_SUGGESTIONS);
    let (slash_scroll, slash_rect): (NodeId, Rect) =
        find_menu_scroll(&app, slash_lbl).expect("visible slash suggestions scroll list");
    let slash_out_x: f32 = if slash_rect.get_x() > 60.0 {
        slash_rect.get_x() - 40.0
    } else {
        slash_rect.right() + 40.0
    };
    let slash_out_y: f32 = (slash_rect.get_y() - 40.0).max(20.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(slash_out_x, slash_out_y),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(read_sy(&app, slash_scroll).abs() <= 0.01);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            slash_rect.get_x() + slash_rect.get_width() * 0.5,
            slash_rect.get_y() + slash_rect.get_height() * 0.5,
        ),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let slash_inside_y: f32 = read_sy(&app, slash_scroll);
    assert!(slash_inside_y > 20.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(slash_out_x, slash_out_y),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!((read_sy(&app, slash_scroll) - slash_inside_y).abs() <= 0.01);
    let _: bool = state.get_composer_draft().set(String::new());
    let _: FrameStats = settle_app_animations(&mut app);
    let _: bool = state.get_composer_model_picker_open().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    let picker_lbl: &str = t(AppLocale::En, I18N_KEY_MODELS_TITLE);
    let (picker_scroll, picker_rect): (NodeId, Rect) =
        find_menu_scroll(&app, picker_lbl).expect("visible model picker scroll list");
    let picker_out_x: f32 = if picker_rect.get_x() > 80.0 {
        picker_rect.get_x() - 60.0
    } else {
        picker_rect.right() + 60.0
    };
    let picker_out_y: f32 = (picker_rect.get_y() - 40.0).max(20.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(picker_out_x, picker_out_y),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(read_sy(&app, picker_scroll).abs() <= 0.01);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            picker_rect.get_x() + picker_rect.get_width() * 0.5,
            picker_rect.get_y() + picker_rect.get_height() * 0.5,
        ),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let picker_inside_y: f32 = read_sy(&app, picker_scroll);
    assert!(picker_inside_y > 20.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(picker_out_x, picker_out_y),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!((read_sy(&app, picker_scroll) - picker_inside_y).abs() <= 0.01);
    let _: bool = state.get_composer_model_picker_open().set(false);
    let _: FrameStats = settle_app_animations(&mut app);
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn chat_code_blocks_fullscreen_explorer_preview_and_diff_viewer_support_ctrl_f_and_attachment_send()
{
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    ReactiveRuntime::reset();
    let ws: PathBuf = make_app_temp_dir("agent-ctrl-f-attach-send");
    seed_sample_workspace(&ws);
    let (mut app, state): (App, AgentClientState) = create_isolated_topology_app(&ws, 1280);
    state.set_ui_locale(AppLocale::En);
    let wid: WindowId = app.get_window_state().get_id();
    let ctrl_f: KeyEvent = KeyEvent::new(
        KeyCode::Character('f'),
        Modifiers::new(false, true, false, false),
        false,
    );
    let enter_key: KeyEvent = KeyEvent::new(KeyCode::Enter, Modifiers::default(), false);
    let shift_enter: KeyEvent = KeyEvent::new(
        KeyCode::Enter,
        Modifiers::new(true, false, false, false),
        false,
    );
    let alt_c: KeyEvent = KeyEvent::new(
        KeyCode::Character('c'),
        Modifiers::new(false, false, true, false),
        false,
    );
    let esc_key: KeyEvent = KeyEvent::new(KeyCode::Escape, Modifiers::default(), false);
    fn find_text_node_id(tree: &SceneTree, needle: &str) -> Option<NodeId> {
        let mut stack: Vec<NodeId> = vec![tree.get_root()];
        while let Some(nid) = stack.pop() {
            if let Some(node) = tree.get_node(nid) {
                if node.layout_ref().get_display() == Display::None {
                    continue;
                }
                if let NodeKind::Text(ref txt) = *node.get_kind()
                    && txt.contains(needle)
                {
                    return Some(nid);
                }
                for child_id in tree.children_iter(nid) {
                    stack.push(child_id);
                }
            }
        }
        None
    }
    fn find_find_input_id(tree: &SceneTree) -> Option<NodeId> {
        let mut stack: Vec<NodeId> = vec![tree.get_root()];
        while let Some(nid) = stack.pop() {
            if let Some(node) = tree.get_node(nid) {
                if node.layout_ref().get_display() == Display::None {
                    continue;
                }
                if matches!(node.get_kind(), NodeKind::Input(_))
                    && node
                        .a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_label() == "Find")
                {
                    return Some(nid);
                }
                for child_id in tree.children_iter(nid) {
                    stack.push(child_id);
                }
            }
        }
        None
    }
    fn count_visible_bg(tree: &SceneTree, bg: Color) -> usize {
        let mut count: usize = 0;
        let mut stack: Vec<NodeId> = vec![tree.get_root()];
        while let Some(nid) = stack.pop() {
            if let Some(node) = tree.get_node(nid) {
                if node.layout_ref().get_display() == Display::None {
                    continue;
                }
                if node.style_ref().get_paint().background_color() == Some(bg) {
                    count += 1;
                }
                for child_id in tree.children_iter(nid) {
                    stack.push(child_id);
                }
            }
        }
        count
    }
    fn set_find_query(app_ref: &mut App, input_id: NodeId, query: &str) {
        let handler_opt: Option<EventHandler> = app_ref.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(input_id)
                    && let NodeKind::Input(st) = node.get_mut_kind()
                {
                    let _: &mut InputNodeState = st.set_value(query.to_string());
                }
                tree.get_node(input_id).and_then(|n: &SceneNode| {
                    n.get_handlers()
                        .handler_for(&EventKind::Change(String::new()))
                })
            },
            None,
        );
        if let Some(handler) = handler_opt
            && let Ok(mut guard) = handler.try_borrow_mut()
        {
            let ev: Event = Event::new(input_id, EventKind::Change(query.to_string()));
            (guard)(&ev);
        }
    }
    fn click_node_id(app_ref: &mut App, node_id: NodeId) {
        let handler_opt: Option<EventHandler> = app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(node_id).and_then(|n: &SceneNode| {
                    n.get_handlers()
                        .handler_for(&EventKind::Click(Point::default()))
                })
            },
            None,
        );
        if let Some(handler) = handler_opt
            && let Ok(mut guard) = handler.try_borrow_mut()
        {
            let ev: Event = Event::new(node_id, EventKind::Click(Point::default()));
            (guard)(&ev);
        }
    }
    let code_md: String = concat!(
        "Code find probe:\n\n```rust\n",
        "fn ctrl_f_chat_probe() {\n",
        "    let alpha = 1;\n",
        "    let Alpha = alpha + 2;\n",
        "}\n```"
    )
    .to_string();
    let assist_msg: ChatMessageData = ChatMessageData::new(
        "msg-ctrl-f-assist".to_string(),
        ChatRole::Assistant,
        "Agent".to_string(),
        "12:40:00".to_string(),
        code_md,
    );
    let _: bool = state.get_chat_messages().set(vec![assist_msg]);
    let _: FrameStats = settle_app_animations(&mut app);
    let chat_fs_btns: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "Fullscreen"),
        Vec::new(),
    );
    assert!(!chat_fs_btns.is_empty());
    let chat_code_node: NodeId = chat_fs_btns[0].0;
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.get_mut_focus().set_hovered(Some(chat_code_node));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(wid, ctrl_f));
    let _: FrameStats = settle_app_animations(&mut app);
    let chat_find_input: NodeId = app
        .get_scene()
        .with_read(find_find_input_id, None)
        .expect("chat code block Ctrl+F find input");
    set_find_query(&mut app, chat_find_input, "alpha");
    let _: FrameStats = settle_app_animations(&mut app);
    let light_cur: usize = app.get_scene().with_read(
        |tree: &SceneTree| count_visible_bg(tree, Color::hex(CODE_FIND_LIGHT_MATCH_CURRENT_BG)),
        0,
    );
    let light_other: usize = app.get_scene().with_read(
        |tree: &SceneTree| count_visible_bg(tree, Color::hex(CODE_FIND_LIGHT_MATCH_OTHER_BG)),
        0,
    );
    assert_eq!(light_cur, 1);
    assert!(light_other >= 2);
    assert!(
        app.get_scene()
            .with_read(|tree: &SceneTree| find_text_node_id(tree, "1 of 3"), None)
            .is_some()
    );
    app.dispatch_window_event(WindowEvent::KeyDown(wid, enter_key));
    app.dispatch_window_event(WindowEvent::KeyDown(wid, shift_enter));
    app.dispatch_window_event(WindowEvent::KeyDown(wid, alt_c));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        app.get_scene()
            .with_read(|tree: &SceneTree| find_text_node_id(tree, "1 of 2"), None)
            .is_some()
    );
    assert_zero_ui_anomaly_errors(&mut app, "ctrl-f-chat-light");
    state.toggle_theme_mode();
    let _: FrameStats = settle_app_animations(&mut app);
    let dark_fs_btns: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "Fullscreen"),
        Vec::new(),
    );
    assert!(!dark_fs_btns.is_empty());
    let dark_code_node: NodeId = dark_fs_btns[0].0;
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.get_mut_focus().set_hovered(Some(dark_code_node));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(wid, ctrl_f));
    let _: FrameStats = settle_app_animations(&mut app);
    let dark_find_input: NodeId = app
        .get_scene()
        .with_read(find_find_input_id, None)
        .expect("dark chat code block Ctrl+F find input");
    set_find_query(&mut app, dark_find_input, "alpha");
    let _: FrameStats = settle_app_animations(&mut app);
    let dark_cur: usize = app.get_scene().with_read(
        |tree: &SceneTree| count_visible_bg(tree, Color::hex(CODE_FIND_DARK_MATCH_CURRENT_BG)),
        0,
    );
    let dark_other: usize = app.get_scene().with_read(
        |tree: &SceneTree| count_visible_bg(tree, Color::hex(CODE_FIND_DARK_MATCH_OTHER_BG)),
        0,
    );
    assert_eq!(dark_cur, 1);
    assert!(dark_other >= 2);
    assert_zero_ui_anomaly_errors(&mut app, "ctrl-f-chat-dark");
    app.dispatch_window_event(WindowEvent::KeyDown(wid, esc_key));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        app.get_scene()
            .with_read(find_find_input_id, None)
            .is_none()
    );
    let fs_btns: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "Fullscreen"),
        Vec::new(),
    );
    assert!(!fs_btns.is_empty());
    click_node_id(&mut app, fs_btns[0].0);
    let _: FrameStats = settle_app_animations(&mut app);
    app.dispatch_window_event(WindowEvent::KeyDown(wid, ctrl_f));
    let _: FrameStats = settle_app_animations(&mut app);
    let fs_find_input: NodeId = app
        .get_scene()
        .with_read(find_find_input_id, None)
        .expect("fullscreen code block Ctrl+F input");
    set_find_query(&mut app, fs_find_input, "ctrl_f_chat_probe");
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        app.get_scene().with_read(
            |tree: &SceneTree| count_visible_bg(tree, Color::hex(CODE_FIND_DARK_MATCH_CURRENT_BG)),
            0,
        ) >= 1
    );
    assert_zero_ui_anomaly_errors(&mut app, "ctrl-f-fullscreen-dark");
    app.dispatch_window_event(WindowEvent::KeyDown(wid, esc_key));
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        app.get_scene()
            .with_read(find_find_input_id, None)
            .is_none()
    );
    app.dispatch_window_event(WindowEvent::KeyDown(wid, esc_key));
    let _: FrameStats = settle_app_animations(&mut app);
    let preview_payload: FilePreviewPayload = FilePreviewPayload::new(
        "ctrl_f_preview.rs".to_string(),
        "rust".to_string(),
        "pub fn explorer_find_needle() -> usize {\n    let needle = 7;\n    needle\n}\n"
            .to_string(),
        4,
        74,
        false,
    );
    let _: bool = state.get_file_preview().set(Some(preview_payload));
    let _: bool = state
        .get_code_stage_mode()
        .set_if_changed(CodeStageMode::Preview);
    state.push_overlay(OverlayLayer::CodeViewer);
    let _: FrameStats = settle_app_animations(&mut app);
    let prev_node: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_text_node_id(tree, "explorer_find_needle"),
            None,
        )
        .expect("explorer preview text node");
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.get_mut_focus().set_hovered(Some(prev_node));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(wid, ctrl_f));
    let _: FrameStats = settle_app_animations(&mut app);
    let prev_find_input: NodeId = app
        .get_scene()
        .with_read(find_find_input_id, None)
        .expect("explorer preview Ctrl+F input");
    set_find_query(&mut app, prev_find_input, "needle");
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        app.get_scene()
            .with_read(|tree: &SceneTree| find_text_node_id(tree, "1 of 3"), None)
            .is_some()
    );
    assert_zero_ui_anomaly_errors(&mut app, "ctrl-f-explorer-preview");
    app.dispatch_window_event(WindowEvent::KeyDown(wid, esc_key));
    let _: FrameStats = settle_app_animations(&mut app);
    let sample_diff: FileDiffPayload = FileDiffPayload::new(
        "ctrl_f_diff.rs".to_string(),
        "pub fn diff_find_target_old() -> usize { 1 }\n".to_string(),
        "pub fn diff_find_target_new() -> usize { 2 }\n".to_string(),
        1,
        1,
    );
    let _: bool = state.get_latest_diff().set(Some(sample_diff));
    let _: bool = state
        .get_code_stage_mode()
        .set_if_changed(CodeStageMode::Diff);
    let _: FrameStats = settle_app_animations(&mut app);
    let diff_node: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_text_node_id(tree, "diff_find_target_new"),
            None,
        )
        .expect("explorer diff text node");
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.get_mut_focus().set_hovered(Some(diff_node));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(wid, ctrl_f));
    let _: FrameStats = settle_app_animations(&mut app);
    let diff_find_input: NodeId = app
        .get_scene()
        .with_read(find_find_input_id, None)
        .expect("explorer diff Ctrl+F input");
    set_find_query(&mut app, diff_find_input, "diff_find_target");
    let _: FrameStats = settle_app_animations(&mut app);
    assert!(
        app.get_scene()
            .with_read(|tree: &SceneTree| find_text_node_id(tree, "1 of 2"), None)
            .is_some()
    );
    assert_zero_ui_anomaly_errors(&mut app, "ctrl-f-explorer-diff");
    app.dispatch_window_event(WindowEvent::KeyDown(wid, esc_key));
    let _: FrameStats = settle_app_animations(&mut app);
    state.close_overlay(OverlayLayer::CodeViewer);
    let _: FrameStats = settle_app_animations(&mut app);
    let att_file: PathBuf = ws.join("stream_attach.txt");
    fs::write(&att_file, "attachment-only payload during stream").unwrap();
    let _: bool = state.get_composer_draft().set(String::new());
    let _: bool = state.get_composer_streaming().set(true);
    let _: FrameStats = settle_app_animations(&mut app);
    let _: LlmMediaAttachment = state
        .attach_file_from_path(&att_file.to_string_lossy())
        .unwrap();
    let _: FrameStats = settle_app_animations(&mut app);
    let send_btns_streaming: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "Send"),
        Vec::new(),
    );
    let stop_btns_streaming: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "Stop"),
        Vec::new(),
    );
    assert!(!stop_btns_streaming.is_empty());
    assert!(!send_btns_streaming.is_empty());
    let _: bool = state.get_composer_streaming().set(false);
    let _: FrameStats = settle_app_animations(&mut app);
    let before_msgs: usize = state.get_chat_messages().get_untracked().len();
    let send_btns: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| find_visible_button_by_label(tree, "Send"),
        Vec::new(),
    );
    assert!(!send_btns.is_empty());
    click_node_id(&mut app, send_btns[0].0);
    let _: FrameStats = settle_app_animations(&mut app);
    let after_msgs: Vec<ChatMessageData> = state.get_chat_messages().get_untracked();
    assert!(after_msgs.len() > before_msgs);
    assert!(state.get_pending_attachments().get_untracked().is_empty());
    assert!(after_msgs.iter().any(
        |m: &ChatMessageData| m.get_role() == ChatRole::User && !m.get_attachments().is_empty()
    ));
    assert_zero_ui_anomaly_errors(&mut app, "ctrl-f-and-attachment-send-final");
    drop(app);
    drop(state);
    ReactiveRuntime::reset();
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[cfg(target_os = "linux")]
fn write_linux_picker_stub(dir: &Path, name: &str, script: &str) {
    fs::create_dir_all(dir).unwrap();
    let tmp: PathBuf = dir.join(format!(".{name}.tmp"));
    let target: PathBuf = dir.join(name);
    fs::write(&tmp, script).unwrap();
    fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755)).unwrap();
    fs::rename(&tmp, &target).unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn linux_native_attachment_file_picker_covers_zenity_kdialog_and_errors() {
    let _guard: MutexGuard<'static, ()> = lock_ui_runtime();
    let root: PathBuf = make_app_temp_dir("linux-file-picker");
    let prev_path: Option<OsString> = env::var_os("PATH");
    let outcome: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(|| {
        let zenity_ok: PathBuf = root.join("zenity-ok");
        write_linux_picker_stub(
            &zenity_ok,
            OS_TOOL_ZENITY,
            "#!/bin/sh\nprintf '%s\\n' '/tmp/picked-zenity.txt'\nexit 0\n",
        );
        unsafe {
            env::set_var("PATH", &zenity_ok);
        }
        assert_eq!(
            pick_native_attachment_file_dialog(&root).unwrap(),
            Some("/tmp/picked-zenity.txt".to_string())
        );
        let zenity_empty: PathBuf = root.join("zenity-empty");
        write_linux_picker_stub(
            &zenity_empty,
            OS_TOOL_ZENITY,
            "#!/bin/sh\nprintf '   \\n'\nexit 0\n",
        );
        unsafe {
            env::set_var("PATH", &zenity_empty);
        }
        assert_eq!(pick_native_attachment_file_dialog(&root).unwrap(), None);
        let zenity_cancel: PathBuf = root.join("zenity-cancel");
        write_linux_picker_stub(&zenity_cancel, OS_TOOL_ZENITY, "#!/bin/sh\nexit 1\n");
        unsafe {
            env::set_var("PATH", &zenity_cancel);
        }
        assert_eq!(pick_native_attachment_file_dialog(&root).unwrap(), None);
        let kdialog_ok: PathBuf = root.join("kdialog-ok");
        write_linux_picker_stub(
            &kdialog_ok,
            OS_TOOL_KDIALOG,
            "#!/bin/sh\nprintf '%s\\n' '/tmp/picked-kdialog.txt'\nexit 0\n",
        );
        unsafe {
            env::set_var("PATH", &kdialog_ok);
        }
        assert_eq!(
            pick_native_attachment_file_dialog(&root).unwrap(),
            Some("/tmp/picked-kdialog.txt".to_string())
        );
        let kdialog_cancel: PathBuf = root.join("kdialog-cancel");
        write_linux_picker_stub(&kdialog_cancel, OS_TOOL_KDIALOG, "#!/bin/sh\nexit 1\n");
        unsafe {
            env::set_var("PATH", &kdialog_cancel);
        }
        assert_eq!(pick_native_attachment_file_dialog(&root).unwrap(), None);
        let empty_dir: PathBuf = root.join("empty-bin");
        fs::create_dir_all(&empty_dir).unwrap();
        unsafe {
            env::set_var("PATH", &empty_dir);
        }
        let err: String = pick_native_attachment_file_dialog(&root).unwrap_err();
        assert!(err.contains("zenity="));
        assert!(err.contains("kdialog="));
    }));
    unsafe {
        match prev_path {
            Some(val) => env::set_var("PATH", val),
            None => env::remove_var("PATH"),
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
    assert!(outcome.is_ok(), "linux native file picker test panicked");
}
