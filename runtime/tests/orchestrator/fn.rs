use super::*;

fn text_node(id: &str) -> WorkflowNode {
    WorkflowNode::new(
        id.to_string(),
        WorkflowNodeKind::Custom,
        id.to_string(),
        Value::Null,
    )
}

#[test]
fn orchestrator_validation_cycles_missing_deps_duplicates_and_guardrails() {
    let limits: WorkflowLimits = WorkflowLimits::default();
    let empty: WorkflowGraph = WorkflowGraph::new("wf-empty".to_string(), "Empty".to_string());
    assert_eq!(
        empty.validate(&limits),
        Err(WorkflowValidationError::EmptyGraph)
    );
    let mut blank_id: WorkflowGraph =
        WorkflowGraph::new("wf-blank".to_string(), "Blank".to_string());
    let _: &mut WorkflowGraph = blank_id.add_node(text_node("   "));
    assert_eq!(
        blank_id.validate(&limits),
        Err(WorkflowValidationError::EmptyNodeId)
    );
    let mut dup: WorkflowGraph = WorkflowGraph::new("wf-dup".to_string(), "Dup".to_string());
    let _: &mut WorkflowGraph = dup.add_node(text_node("a")).add_node(text_node("a"));
    assert_eq!(
        dup.validate(&limits),
        Err(WorkflowValidationError::DuplicateNode("a".to_string()))
    );
    let mut self_dep: WorkflowGraph = WorkflowGraph::new("wf-self".to_string(), "Self".to_string());
    let _: &mut WorkflowGraph = self_dep.add_node({
        let mut item_val: WorkflowNode = text_node("a");
        let _: &mut WorkflowNode = item_val.set_dependencies(vec!["a".to_string()]);
        item_val
    });
    assert_eq!(
        self_dep.validate(&limits),
        Err(WorkflowValidationError::SelfDependency("a".to_string()))
    );
    let mut missing: WorkflowGraph = WorkflowGraph::new("wf-miss".to_string(), "Miss".to_string());
    let _: &mut WorkflowGraph = missing.add_node({
        let mut item_val: WorkflowNode = text_node("b");
        let _: &mut WorkflowNode = item_val.set_dependencies(vec!["ghost".to_string()]);
        item_val
    });
    assert_eq!(
        missing.validate(&limits),
        Err(WorkflowValidationError::MissingDependency {
            node_id: "b".to_string(),
            dependency_id: "ghost".to_string(),
        })
    );
    let mut missing_fb: WorkflowGraph = WorkflowGraph::new("wf-fb".to_string(), "Fb".to_string());
    let _: &mut WorkflowGraph = missing_fb.add_node({
        let mut item_val: WorkflowNode = text_node("a");
        let _: &mut WorkflowNode = item_val.set_fallback_node_id(Some("nope".to_string()));
        item_val
    });
    assert_eq!(
        missing_fb.validate(&limits),
        Err(WorkflowValidationError::MissingFallback {
            node_id: "a".to_string(),
            fallback_id: "nope".to_string(),
        })
    );
    let mut cyc: WorkflowGraph = WorkflowGraph::new("wf-cyc".to_string(), "Cycle".to_string());
    let _: &mut WorkflowGraph = cyc
        .add_node({
            let mut item_val: WorkflowNode = text_node("a");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["c".to_string()]);
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("b");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["a".to_string()]);
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("c");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["b".to_string()]);
            item_val
        });
    let cyc_err: WorkflowValidationError = cyc.validate(&limits).unwrap_err();
    match cyc_err {
        WorkflowValidationError::CycleDetected(ref path) => {
            assert_eq!(path.len(), 4);
            assert_eq!(path.first(), path.last());
        }
        other => panic!("expected CycleDetected, got {other:?}"),
    }
    assert!(cyc_err.to_string().contains("->"));
    let mut tight_nodes: WorkflowLimits = WorkflowLimits::default();
    let _: &mut WorkflowLimits = tight_nodes.set_max_nodes(2);
    assert_eq!(
        cyc.validate(&tight_nodes),
        Err(WorkflowValidationError::MaxNodesExceeded { count: 3, limit: 2 })
    );
    let mut deep: WorkflowGraph = WorkflowGraph::new("wf-deep".to_string(), "Deep".to_string());
    let _: &mut WorkflowGraph = deep
        .add_node(text_node("n1"))
        .add_node({
            let mut item_val: WorkflowNode = text_node("n2");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["n1".to_string()]);
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("n3");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["n2".to_string()]);
            item_val
        });
    let mut tight_depth: WorkflowLimits = WorkflowLimits::default();
    let _: &mut WorkflowLimits = tight_depth.set_max_depth(2);
    assert_eq!(
        deep.validate(&tight_depth),
        Err(WorkflowValidationError::MaxDepthExceeded { depth: 3, limit: 2 })
    );
    let mut wide: WorkflowGraph = WorkflowGraph::new("wf-wide".to_string(), "Wide".to_string());
    let _: &mut WorkflowGraph = wide
        .add_node(text_node("root"))
        .add_node({
            let mut item_val: WorkflowNode = text_node("c1");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["root".to_string()]);
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("c2");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["root".to_string()]);
            item_val
        });
    let mut tight_fan: WorkflowLimits = WorkflowLimits::default();
    let _: &mut WorkflowLimits = tight_fan.set_max_fan_out(1);
    assert_eq!(
        wide.validate(&tight_fan),
        Err(WorkflowValidationError::MaxFanOutExceeded {
            node_id: "root".to_string(),
            fan_out: 2,
            limit: 1,
        })
    );
}

#[test]
fn orchestrator_parallel_fan_out_fan_in_priority_and_lane_cap() {
    let mut graph: WorkflowGraph = WorkflowGraph::new("wf-dag".to_string(), "DAG".to_string());
    let _: &mut WorkflowGraph = graph
        .add_node(text_node("root"))
        .add_node({
            let mut item_val: WorkflowNode = text_node("low");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["root".to_string()]);
            let _: &mut WorkflowNode = item_val.set_priority(1);
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("high");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["root".to_string()]);
            let _: &mut WorkflowNode = item_val.set_priority(10);
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("mid");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["root".to_string()]);
            let _: &mut WorkflowNode = item_val.set_priority(5);
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("join");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec![
                "low".to_string(),
                "high".to_string(),
                "mid".to_string(),
            ]);
            item_val
        });
    let order: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let order_cb: Arc<Mutex<Vec<String>>> = Arc::clone(&order);
    let exec: SharedWorkflowExecutor =
        WorkflowSyncFnExecutor::shared(move |ctx: WorkflowExecutionContext| {
            let id: String = ctx.get_node().get_id().clone();
            order_cb.lock().unwrap().push(id.clone());
            if id == "join" {
                let combined: String = format!(
                    "{}+{}+{}",
                    ctx.get_dependency_outputs()
                        .get("high")
                        .cloned()
                        .unwrap_or_default(),
                    ctx.get_dependency_outputs()
                        .get("mid")
                        .cloned()
                        .unwrap_or_default(),
                    ctx.get_dependency_outputs()
                        .get("low")
                        .cloned()
                        .unwrap_or_default()
                );
                return Ok(WorkflowNodeOutput::text(combined));
            }
            Ok(WorkflowNodeOutput::text(id))
        });
    let mut single_cfg: WorkflowSchedulerConfig = WorkflowSchedulerConfig::default();
    let _: &mut WorkflowLimits = single_cfg.get_mut_limits().set_max_global_concurrency(1);
    let engine: WorkflowEngine = WorkflowEngine::new(graph, single_cfg).unwrap();
    let snap: WorkflowSnapshot = engine.run_blocking(exec);
    assert_eq!(snap.get_status(), WorkflowStatus::Succeeded);
    assert_eq!(snap.get_progress_percent(), 100);
    assert_eq!(
        *order.lock().unwrap(),
        vec!["root", "high", "mid", "low", "join"]
    );
    assert_eq!(
        snap.node_record("join").unwrap().get_output_text(),
        "high+mid+low"
    );
    assert!(snap.format_summary().contains("DAG"));
    let mut lane_graph: WorkflowGraph =
        WorkflowGraph::new("wf-lane".to_string(), "Lane".to_string());
    for idx in 0..4usize {
        let _: &mut WorkflowGraph = lane_graph.add_node({
            let mut item_val: WorkflowNode = text_node(&format!("gpu-{idx}"));
            let _: &mut WorkflowNode = item_val.set_lane("gpu".to_string());
            item_val
        });
    }
    let _: &mut WorkflowGraph = lane_graph.add_node({
        let mut item_val: WorkflowNode = text_node("cpu-0");
        let _: &mut WorkflowNode = item_val.set_lane("cpu".to_string());
        item_val
    });
    let gpu_active: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let gpu_peak: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let total_active: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let total_peak: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let ga: Arc<AtomicUsize> = Arc::clone(&gpu_active);
    let gp: Arc<AtomicUsize> = Arc::clone(&gpu_peak);
    let ta: Arc<AtomicUsize> = Arc::clone(&total_active);
    let tp: Arc<AtomicUsize> = Arc::clone(&total_peak);
    let lane_exec: SharedWorkflowExecutor =
        WorkflowSyncFnExecutor::shared(move |ctx: WorkflowExecutionContext| {
            let cur_total: usize = ta.fetch_add(1, Ordering::SeqCst) + 1;
            let _: usize = tp.fetch_max(cur_total, Ordering::SeqCst);
            let is_gpu: bool = ctx.get_node().get_lane() == "gpu";
            if is_gpu {
                let cur_gpu: usize = ga.fetch_add(1, Ordering::SeqCst) + 1;
                let _: usize = gp.fetch_max(cur_gpu, Ordering::SeqCst);
            }
            sleep(Duration::from_millis(25));
            if is_gpu {
                let _: usize = ga.fetch_sub(1, Ordering::SeqCst);
            }
            let _: usize = ta.fetch_sub(1, Ordering::SeqCst);
            Ok(WorkflowNodeOutput::text("ok".to_string()))
        });
    let mut cfg: WorkflowSchedulerConfig = WorkflowSchedulerConfig::default();
    let _: &mut WorkflowLimits = cfg.get_mut_limits().set_max_global_concurrency(4);
    let _: Option<usize> = cfg.get_mut_lane_limits().insert("gpu".to_string(), 2);
    let lane_engine: WorkflowEngine = WorkflowEngine::new(lane_graph, cfg).unwrap();
    let lane_snap: WorkflowSnapshot = lane_engine.run_blocking(lane_exec);
    assert_eq!(lane_snap.get_status(), WorkflowStatus::Succeeded);
    assert!(gpu_peak.load(Ordering::SeqCst) <= 2);
    assert!(total_peak.load(Ordering::SeqCst) >= 2);
}

#[test]
fn orchestrator_retry_backoff_conditions_and_fallback() {
    let retry: WorkflowRetryPolicy = WorkflowRetryPolicy::exponential(3, 10, 50, 2000);
    let d0: u64 = retry.delay_ms(0, 42);
    let d1: u64 = retry.delay_ms(1, 42);
    let d2: u64 = retry.delay_ms(2, 42);
    assert!((8..=12).contains(&d0));
    assert!((16..=24).contains(&d1));
    assert!((32..=48).contains(&d2));
    assert_eq!(
        WorkflowCondition::parse_expr("always").unwrap(),
        WorkflowCondition::Always
    );
    assert_eq!(
        WorkflowCondition::parse_expr("never").unwrap(),
        WorkflowCondition::Never
    );
    assert_eq!(
        WorkflowCondition::parse_expr("flag:deploy").unwrap(),
        WorkflowCondition::ContextFlag("deploy".to_string())
    );
    assert_eq!(
        WorkflowCondition::parse_expr("!ok:a").unwrap(),
        WorkflowCondition::Not(Box::new(WorkflowCondition::DepSucceeded("a".to_string())))
    );
    assert!(WorkflowCondition::parse_expr("bogus:expr").is_err());
    let mut graph: WorkflowGraph = WorkflowGraph::new("wf-retry".to_string(), "Retry".to_string());
    let _: &mut WorkflowGraph = graph
        .add_node({
            let mut item_val: WorkflowNode = text_node("flaky");
            let _: &mut WorkflowNode =
                item_val.set_retry(WorkflowRetryPolicy::exponential(2, 10, 20, 0));
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("skipped_cond");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["flaky".to_string()]);
            let _: &mut WorkflowNode =
                item_val.set_condition(WorkflowCondition::DepOutputContains {
                    node_id: "flaky".to_string(),
                    needle: "NEVER_PRESENT".to_string(),
                });
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("flag_ran");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["flaky".to_string()]);
            let _: &mut WorkflowNode =
                item_val.set_condition(WorkflowCondition::ContextFlag("ready".to_string()));
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("primary");
            let _: &mut WorkflowNode = item_val.set_fallback_node_id(Some("fallback".to_string()));
            item_val
        })
        .add_node(text_node("fallback"))
        .add_node({
            let mut item_val: WorkflowNode = text_node("soft_fail");
            let _: &mut WorkflowNode =
                item_val.set_failure_policy(WorkflowFailurePolicy::ContinueOnError);
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("after_soft");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["soft_fail".to_string()]);
            item_val
        });
    let flaky_hits: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let fh: Arc<AtomicU64> = Arc::clone(&flaky_hits);
    let exec: SharedWorkflowExecutor =
        WorkflowSyncFnExecutor::shared(move |ctx: WorkflowExecutionContext| {
            match ctx.get_node().get_id().as_str() {
                "flaky" => {
                    let n: u64 = fh.fetch_add(1, Ordering::SeqCst);
                    if n < 2 {
                        return Err("transient".to_string());
                    }
                    let mut recovered: WorkflowNodeOutput =
                        WorkflowNodeOutput::json("recovered".to_string(), json!({"ok": true}));
                    let _: Option<bool> = recovered
                        .get_mut_set_flags()
                        .insert("ready".to_string(), true);
                    Ok(recovered)
                }
                "primary" | "soft_fail" => Err("boom".to_string()),
                other => Ok(WorkflowNodeOutput::text(format!("done:{other}"))),
            }
        });
    let engine: WorkflowEngine =
        WorkflowEngine::new(graph, WorkflowSchedulerConfig::default()).unwrap();
    let snap: WorkflowSnapshot = engine.run_blocking(exec);
    assert_eq!(snap.get_status(), WorkflowStatus::Succeeded);
    assert_eq!(flaky_hits.load(Ordering::SeqCst), 3);
    assert_eq!(
        snap.node_record("flaky").unwrap().get_state(),
        WorkflowNodeState::Succeeded
    );
    assert_eq!(
        snap.node_record("skipped_cond").unwrap().get_state(),
        WorkflowNodeState::Skipped
    );
    assert_eq!(
        snap.node_record("flag_ran").unwrap().get_state(),
        WorkflowNodeState::Succeeded
    );
    assert_eq!(
        snap.node_record("primary").unwrap().get_state(),
        WorkflowNodeState::Failed
    );
    assert_eq!(
        snap.node_record("fallback").unwrap().get_state(),
        WorkflowNodeState::Succeeded
    );
    assert_eq!(
        snap.node_record("soft_fail").unwrap().get_state(),
        WorkflowNodeState::Failed
    );
    assert_eq!(
        snap.node_record("after_soft").unwrap().get_state(),
        WorkflowNodeState::Succeeded
    );
    let evs: Vec<WorkflowEvent> = engine.events(0);
    assert!(
        evs.iter()
            .any(|e: &WorkflowEvent| e.get_kind() == WorkflowEventKind::Retrying)
    );
    assert!(
        evs.iter()
            .any(|e: &WorkflowEvent| e.get_kind() == WorkflowEventKind::Skipped)
    );
    assert!(
        evs.iter()
            .any(|e: &WorkflowEvent| e.get_kind() == WorkflowEventKind::Completed)
    );
}

#[test]
fn orchestrator_dynamic_expansion_and_cycle_rejection() {
    let mut graph: WorkflowGraph = WorkflowGraph::new("wf-exp".to_string(), "Expand".to_string());
    let _: &mut WorkflowGraph = graph.add_node(text_node("plan")).add_node({
        let mut item_val: WorkflowNode = text_node("summarize");
        let _: &mut WorkflowNode = item_val.set_dependencies(vec!["plan".to_string()]);
        item_val
    });
    let exec: SharedWorkflowExecutor =
        WorkflowSyncFnExecutor::shared(|ctx: WorkflowExecutionContext| {
            if ctx.get_node().get_id() == "plan" {
                let mut exp: WorkflowExpansion = WorkflowExpansion::default();
                let _: &mut WorkflowExpansion = exp.set_nodes(vec![
                    {
                        let mut item_val: WorkflowNode = text_node("sub-1");
                        let _: &mut WorkflowNode =
                            item_val.set_dependencies(vec!["plan".to_string()]);
                        item_val
                    },
                    {
                        let mut item_val: WorkflowNode = text_node("sub-2");
                        let _: &mut WorkflowNode =
                            item_val.set_dependencies(vec!["plan".to_string()]);
                        item_val
                    },
                ]);
                let _: &mut WorkflowExpansion = exp.set_edges(vec![
                    WorkflowEdge::new("sub-1".to_string(), "summarize".to_string()),
                    WorkflowEdge::new("sub-2".to_string(), "summarize".to_string()),
                ]);
                return Ok({
                    let mut item_val: WorkflowNodeOutput =
                        WorkflowNodeOutput::text("planned".to_string());
                    let _: &mut WorkflowNodeOutput = item_val.set_expansion(exp);
                    item_val
                });
            }
            if ctx.get_node().get_id() == "summarize" {
                let s1: String = ctx
                    .get_dependency_outputs()
                    .get("sub-1")
                    .cloned()
                    .unwrap_or_default();
                let s2: String = ctx
                    .get_dependency_outputs()
                    .get("sub-2")
                    .cloned()
                    .unwrap_or_default();
                return Ok(WorkflowNodeOutput::text(format!("{s1}|{s2}")));
            }
            Ok(WorkflowNodeOutput::text(ctx.get_node().get_id().clone()))
        });
    let engine: WorkflowEngine =
        WorkflowEngine::new(graph, WorkflowSchedulerConfig::default()).unwrap();
    let snap: WorkflowSnapshot = engine.run_blocking(exec);
    assert_eq!(snap.get_status(), WorkflowStatus::Succeeded);
    assert_eq!(snap.get_total_nodes(), 4);
    assert_eq!(
        snap.node_record("summarize").unwrap().get_output_text(),
        "sub-1|sub-2"
    );
    assert!(
        engine
            .events(0)
            .iter()
            .any(|e: &WorkflowEvent| e.get_kind() == WorkflowEventKind::Expanded)
    );
    let mut bad_graph: WorkflowGraph =
        WorkflowGraph::new("wf-bad-exp".to_string(), "BadExp".to_string());
    let _: &mut WorkflowGraph = bad_graph.add_node(text_node("a"));
    let bad_exec: SharedWorkflowExecutor =
        WorkflowSyncFnExecutor::shared(|_: WorkflowExecutionContext| {
            let mut exp: WorkflowExpansion = WorkflowExpansion::default();
            let _: &mut WorkflowExpansion = exp.set_nodes(vec![
                {
                    let mut item_val: WorkflowNode = text_node("x");
                    let _: &mut WorkflowNode = item_val.set_dependencies(vec!["y".to_string()]);
                    item_val
                },
                {
                    let mut item_val: WorkflowNode = text_node("y");
                    let _: &mut WorkflowNode = item_val.set_dependencies(vec!["x".to_string()]);
                    item_val
                },
            ]);
            Ok({
                let mut item_val: WorkflowNodeOutput = WorkflowNodeOutput::text("ok".to_string());
                let _: &mut WorkflowNodeOutput = item_val.set_expansion(exp);
                item_val
            })
        });
    let bad_engine: WorkflowEngine =
        WorkflowEngine::new(bad_graph, WorkflowSchedulerConfig::default()).unwrap();
    let bad_snap: WorkflowSnapshot = bad_engine.run_blocking(bad_exec);
    assert_eq!(bad_snap.get_status(), WorkflowStatus::Failed);
    assert_eq!(
        bad_snap.node_record("a").unwrap().get_state(),
        WorkflowNodeState::Failed
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn orchestrator_timeout_cancellation_and_pause_resume() {
    let mut t_graph: WorkflowGraph = WorkflowGraph::new("wf-to".to_string(), "Timeout".to_string());
    let _: &mut WorkflowGraph = t_graph
        .add_node({
            let mut item_val: WorkflowNode = text_node("slow");
            let _: &mut WorkflowNode = item_val.set_timeout_ms(Some(80));
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("after");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["slow".to_string()]);
            item_val
        });
    let async_exec: SharedWorkflowExecutor =
        WorkflowAsyncFnExecutor::shared(|ctx: WorkflowExecutionContext| {
            Box::pin(async move {
                drop(timeout(Duration::from_secs(5), ctx.cancel_notifier().notified()).await);
                if ctx.is_cancelled() {
                    return Err("cancelled".to_string());
                }
                Ok(WorkflowNodeOutput::text("late".to_string()))
            })
        });
    let t_engine: WorkflowEngine =
        WorkflowEngine::new(t_graph, WorkflowSchedulerConfig::default()).unwrap();
    let t_snap: WorkflowSnapshot = t_engine.run_blocking(async_exec);
    assert_eq!(t_snap.get_status(), WorkflowStatus::Failed);
    assert_eq!(
        t_snap.node_record("slow").unwrap().get_state(),
        WorkflowNodeState::Failed
    );
    assert!(
        t_snap
            .node_record("slow")
            .unwrap()
            .try_get_error()
            .unwrap_or("")
            .contains("timed out")
    );
    assert_eq!(
        t_snap.node_record("after").unwrap().get_state(),
        WorkflowNodeState::Skipped
    );
    let mut c_graph: WorkflowGraph =
        WorkflowGraph::new("wf-cancel".to_string(), "Cancel".to_string());
    let _: &mut WorkflowGraph = c_graph
        .add_node(text_node("a"))
        .add_node({
            let mut item_val: WorkflowNode = text_node("b");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["a".to_string()]);
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("c");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["b".to_string()]);
            item_val
        });
    let c_engine: WorkflowEngine =
        WorkflowEngine::new(c_graph, WorkflowSchedulerConfig::default()).unwrap();
    assert!(c_engine.cancel_node("b"));
    assert_eq!(
        c_engine.snapshot().node_record("b").unwrap().get_state(),
        WorkflowNodeState::Cancelled
    );
    assert_eq!(
        c_engine.snapshot().node_record("c").unwrap().get_state(),
        WorkflowNodeState::Cancelled
    );
    let mut p_graph: WorkflowGraph =
        WorkflowGraph::new("wf-pause".to_string(), "Pause".to_string());
    let _: &mut WorkflowGraph = p_graph.add_node(text_node("step1")).add_node({
        let mut item_val: WorkflowNode = text_node("step2");
        let _: &mut WorkflowNode = item_val.set_dependencies(vec!["step1".to_string()]);
        item_val
    });
    let mut pause_cfg: WorkflowSchedulerConfig = WorkflowSchedulerConfig::default();
    let _: &mut WorkflowLimits = pause_cfg.get_mut_limits().set_max_global_concurrency(1);
    let p_engine: WorkflowEngine = WorkflowEngine::new(p_graph, pause_cfg).unwrap();
    let p_engine_bg: WorkflowEngine = p_engine.clone();
    let step2_ran: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let step2_flag: Arc<AtomicBool> = Arc::clone(&step2_ran);
    let p_exec: SharedWorkflowExecutor =
        WorkflowSyncFnExecutor::shared(move |ctx: WorkflowExecutionContext| {
            if ctx.get_node().get_id() == "step1" {
                p_engine_bg.pause();
                return Ok(WorkflowNodeOutput::text("s1".to_string()));
            }
            step2_flag.store(true, Ordering::SeqCst);
            Ok(WorkflowNodeOutput::text("s2".to_string()))
        });
    let runner_engine: WorkflowEngine = p_engine.clone();
    let handle: JoinHandle<WorkflowSnapshot> = spawn(move || runner_engine.run_blocking(p_exec));
    let start: Instant = Instant::now();
    while p_engine.snapshot().get_status() != WorkflowStatus::Paused {
        assert!(
            start.elapsed() < Duration::from_secs(3),
            "engine did not pause"
        );
        sleep(Duration::from_millis(10));
    }
    sleep(Duration::from_millis(40));
    assert!(!step2_ran.load(Ordering::SeqCst));
    p_engine.resume();
    let p_snap: WorkflowSnapshot = handle.join().unwrap();
    assert_eq!(p_snap.get_status(), WorkflowStatus::Succeeded);
    assert!(step2_ran.load(Ordering::SeqCst));
    assert!(
        p_engine
            .events(0)
            .iter()
            .any(|e: &WorkflowEvent| e.get_kind() == WorkflowEventKind::Paused)
    );
    assert!(
        p_engine
            .events(0)
            .iter()
            .any(|e: &WorkflowEvent| e.get_kind() == WorkflowEventKind::Resumed)
    );
}

#[test]
fn orchestrator_checkpoint_and_restore_round_trip() {
    let mut graph: WorkflowGraph =
        WorkflowGraph::new("wf-ckpt".to_string(), "Checkpoint".to_string());
    let _: &mut WorkflowGraph = graph
        .add_node(text_node("s1"))
        .add_node({
            let mut item_val: WorkflowNode = text_node("s2");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["s1".to_string()]);
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("s3");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["s2".to_string()]);
            item_val
        });
    let mut ckpt_cfg: WorkflowSchedulerConfig = WorkflowSchedulerConfig::default();
    let _: &mut WorkflowLimits = ckpt_cfg.get_mut_limits().set_max_global_concurrency(1);
    let engine: WorkflowEngine = WorkflowEngine::new(graph, ckpt_cfg).unwrap();
    let engine_cb: WorkflowEngine = engine.clone();
    let exec_1: SharedWorkflowExecutor =
        WorkflowSyncFnExecutor::shared(move |ctx: WorkflowExecutionContext| {
            if ctx.get_node().get_id() == "s1" {
                engine_cb.cancel();
                return Ok(WorkflowNodeOutput::text("v1".to_string()));
            }
            Ok(WorkflowNodeOutput::text("unexpected".to_string()))
        });
    let _: WorkflowSnapshot = engine.run_blocking(exec_1);
    let mut ckpt: WorkflowCheckpoint = engine.checkpoint();
    let _: &mut WorkflowCheckpoint = ckpt.set_cancelled(false);
    let _: &mut WorkflowCheckpoint = ckpt.set_status(WorkflowStatus::Running);
    if let Some(rec) = ckpt.get_mut_records().get_mut("s1") {
        let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Succeeded);
        let _: &mut WorkflowNodeRecord = rec.set_output_text("v1".to_string());
    }
    if let Some(rec) = ckpt.get_mut_records().get_mut("s2") {
        let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Running);
    }
    if let Some(rec) = ckpt.get_mut_records().get_mut("s3") {
        let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Pending);
    }
    ckpt.get_mut_cancelled_nodes().clear();
    let encoded: String = ckpt.to_json().unwrap();
    let decoded: WorkflowCheckpoint = WorkflowCheckpoint::from_json(&encoded).unwrap();
    assert_eq!(decoded, ckpt);
    let restored: WorkflowEngine = WorkflowEngine::from_checkpoint(decoded).unwrap();
    assert_eq!(
        restored.snapshot().node_record("s1").unwrap().get_state(),
        WorkflowNodeState::Succeeded
    );
    assert_eq!(
        restored.snapshot().node_record("s2").unwrap().get_state(),
        WorkflowNodeState::Pending
    );
    let s1_runs: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let s1_cb: Arc<AtomicU64> = Arc::clone(&s1_runs);
    let exec_2: SharedWorkflowExecutor =
        WorkflowSyncFnExecutor::shared(move |ctx: WorkflowExecutionContext| {
            if ctx.get_node().get_id() == "s1" {
                let _: u64 = s1_cb.fetch_add(1, Ordering::SeqCst);
            }
            let prev: String = ctx
                .get_dependency_outputs()
                .values()
                .cloned()
                .collect::<Vec<String>>()
                .join(",");
            Ok(WorkflowNodeOutput::text(format!(
                "{prev}->{}",
                ctx.get_node().get_id()
            )))
        });
    let final_snap: WorkflowSnapshot = restored.run_blocking(exec_2);
    assert_eq!(final_snap.get_status(), WorkflowStatus::Succeeded);
    assert_eq!(s1_runs.load(Ordering::SeqCst), 0);
    assert_eq!(
        final_snap.node_record("s3").unwrap().get_output_text(),
        "v1->s2->s3"
    );
}

#[test]
fn orchestrator_conditions_abort_panics_edges_and_labels() {
    assert_eq!(
        WorkflowCondition::parse_expr("all_ok").unwrap(),
        WorkflowCondition::AllDepsSucceeded
    );
    assert_eq!(
        WorkflowCondition::parse_expr("any_ok").unwrap(),
        WorkflowCondition::AnyDepSucceeded
    );
    assert_eq!(
        WorkflowCondition::parse_expr("failed:a").unwrap(),
        WorkflowCondition::DepFailed("a".to_string())
    );
    assert_eq!(
        WorkflowCondition::parse_expr("contains:a:hi").unwrap(),
        WorkflowCondition::DepOutputContains {
            node_id: "a".to_string(),
            needle: "hi".to_string(),
        }
    );
    assert_eq!(
        WorkflowCondition::parse_expr("eq:a:hi").unwrap(),
        WorkflowCondition::DepOutputEquals {
            node_id: "a".to_string(),
            expected: "hi".to_string(),
        }
    );
    for bad in ["", "ok:", "failed:", "flag:", "contains:nope", "eq:nope"] {
        assert!(
            WorkflowCondition::parse_expr(bad).is_err(),
            "expected err for {bad}"
        );
    }
    let mut g: WorkflowGraph = WorkflowGraph::new("wf-conds".to_string(), "Conds".to_string());
    let _: &mut WorkflowGraph = g
        .add_node({
            let mut item_val: WorkflowNode = text_node("a");
            let _: &mut WorkflowNode = item_val.set_fallback_node_id(Some("unused_fb".to_string()));
            item_val
        })
        .add_node(text_node("unused_fb"))
        .add_node({
            let mut item_val: WorkflowNode = text_node("never_n");
            let _: &mut WorkflowNode = item_val.set_condition(WorkflowCondition::Never);
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("b");
            let _: &mut WorkflowNode = item_val.set_condition(WorkflowCondition::All(vec![
                WorkflowCondition::AllDepsSucceeded,
                WorkflowCondition::AnyDepSucceeded,
                WorkflowCondition::DepSucceeded("a".to_string()),
                WorkflowCondition::DepOutputEquals {
                    node_id: "a".to_string(),
                    expected: "ok".to_string(),
                },
                WorkflowCondition::DepJsonEquals {
                    node_id: "a".to_string(),
                    key: "code".to_string(),
                    expected: json!(200),
                },
                WorkflowCondition::Any(vec![WorkflowCondition::DepSucceeded("a".to_string())]),
            ]));
            item_val
        })
        .add_node(text_node("panic_n"));
    g.add_edge("a".to_string(), "b".to_string()).unwrap();
    assert!(g.add_edge("a".to_string(), "a".to_string()).is_err());
    assert!(g.add_edge("a".to_string(), "missing".to_string()).is_err());
    let exec: SharedWorkflowExecutor =
        WorkflowSyncFnExecutor::shared(|ctx: WorkflowExecutionContext| {
            match ctx.get_node().get_id().as_str() {
                "a" => Ok(WorkflowNodeOutput::json(
                    "ok".to_string(),
                    json!({"code": 200}),
                )),
                "panic_n" => panic!("intentional test panic"),
                other => Ok(WorkflowNodeOutput::text(other.to_string())),
            }
        });
    let engine: WorkflowEngine = WorkflowEngine::new(g, {
        let mut item_val: WorkflowSchedulerConfig = WorkflowSchedulerConfig::default();
        let _: &mut WorkflowSchedulerConfig = item_val.set_limits(WorkflowLimits::default());
        item_val
    })
    .unwrap();
    let snap: WorkflowSnapshot = engine.run_blocking(exec);
    assert_eq!(snap.get_status(), WorkflowStatus::Failed);
    assert_eq!(
        snap.node_record("b").unwrap().get_state(),
        WorkflowNodeState::Succeeded
    );
    assert_eq!(
        snap.node_record("unused_fb").unwrap().get_state(),
        WorkflowNodeState::Skipped
    );
    assert_eq!(
        snap.node_record("never_n").unwrap().get_state(),
        WorkflowNodeState::Skipped
    );
    assert_eq!(
        snap.node_record("panic_n").unwrap().get_state(),
        WorkflowNodeState::Failed
    );
    let mut bad_exp: WorkflowExpansion = WorkflowExpansion::default();
    let _: &mut WorkflowExpansion =
        bad_exp.set_edges(vec![WorkflowEdge::new("b".to_string(), "a".to_string())]);
    assert!(matches!(
        engine.expand(None, bad_exp),
        Err(WorkflowValidationError::EdgeTargetNotPending { .. })
    ));
    assert!(!engine.cancel_node("a"));
    assert!(!engine.cancel_node("does-not-exist"));
    let mut abort_g: WorkflowGraph =
        WorkflowGraph::new("wf-abort".to_string(), "Abort".to_string());
    let _: &mut WorkflowGraph = abort_g
        .add_node({
            let mut item_val: WorkflowNode = text_node("fail_fast");
            let _: &mut WorkflowNode =
                item_val.set_failure_policy(WorkflowFailurePolicy::AbortWorkflow);
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("later");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["fail_fast".to_string()]);
            item_val
        });
    let abort_eng: WorkflowEngine =
        WorkflowEngine::new(abort_g, WorkflowSchedulerConfig::default()).unwrap();
    let abort_snap: WorkflowSnapshot = abort_eng.run_blocking(WorkflowSyncFnExecutor::shared(
        |_: WorkflowExecutionContext| Err("fatal".to_string()),
    ));
    assert_eq!(abort_snap.get_status(), WorkflowStatus::Cancelled);
    let mut bad_ckpt: WorkflowCheckpoint = abort_eng.checkpoint();
    let _: &mut WorkflowCheckpoint = bad_ckpt.set_version(99);
    assert!(WorkflowCheckpoint::from_json("not-json").is_err());
    assert!(WorkflowCheckpoint::from_json(&bad_ckpt.to_json().unwrap()).is_err());
    assert!(WorkflowEngine::from_checkpoint(bad_ckpt).is_err());
    let sync_wrap: WorkflowSyncFnExecutor =
        WorkflowSyncFnExecutor::new(|_: WorkflowExecutionContext| {
            Ok(WorkflowNodeOutput::text("x".to_string()))
        });
    let _: WorkflowSyncFnExecutor = sync_wrap.clone();
    assert!(format!("{sync_wrap:?}").contains("WorkflowSyncFnExecutor"));
    let async_wrap: WorkflowAsyncFnExecutor =
        WorkflowAsyncFnExecutor::new(|_: WorkflowExecutionContext| {
            Box::pin(async { Ok(WorkflowNodeOutput::text("y".to_string())) })
        });
    let _: WorkflowAsyncFnExecutor = async_wrap.clone();
    assert!(format!("{async_wrap:?}").contains("WorkflowAsyncFnExecutor"));
    let errs: [WorkflowValidationError; 11] = [
        WorkflowValidationError::EmptyGraph,
        WorkflowValidationError::EmptyNodeId,
        WorkflowValidationError::DuplicateNode("a".to_string()),
        WorkflowValidationError::SelfDependency("a".to_string()),
        WorkflowValidationError::MissingDependency {
            node_id: "b".to_string(),
            dependency_id: "a".to_string(),
        },
        WorkflowValidationError::MissingFallback {
            node_id: "a".to_string(),
            fallback_id: "f".to_string(),
        },
        WorkflowValidationError::MaxNodesExceeded { count: 2, limit: 1 },
        WorkflowValidationError::MaxDepthExceeded { depth: 2, limit: 1 },
        WorkflowValidationError::MaxFanOutExceeded {
            node_id: "a".to_string(),
            fan_out: 2,
            limit: 1,
        },
        WorkflowValidationError::EdgeTargetNotPending {
            from: "a".to_string(),
            to: "b".to_string(),
        },
        WorkflowValidationError::InvalidCheckpoint("bad".to_string()),
    ];
    for e in errs {
        assert!(!e.to_string().is_empty());
    }
    let states: [WorkflowNodeState; 8] = [
        WorkflowNodeState::Pending,
        WorkflowNodeState::Queued,
        WorkflowNodeState::Running,
        WorkflowNodeState::Retrying,
        WorkflowNodeState::Succeeded,
        WorkflowNodeState::Failed,
        WorkflowNodeState::Skipped,
        WorkflowNodeState::Cancelled,
    ];
    for st in states {
        assert!(!st.as_str().is_empty());
    }
    let statuses: [WorkflowStatus; 6] = [
        WorkflowStatus::Pending,
        WorkflowStatus::Running,
        WorkflowStatus::Paused,
        WorkflowStatus::Succeeded,
        WorkflowStatus::Failed,
        WorkflowStatus::Cancelled,
    ];
    for st in statuses {
        assert!(!st.as_str().is_empty());
    }
    let kinds: [WorkflowEventKind; 11] = [
        WorkflowEventKind::Queued,
        WorkflowEventKind::Started,
        WorkflowEventKind::Retrying,
        WorkflowEventKind::Succeeded,
        WorkflowEventKind::Failed,
        WorkflowEventKind::Skipped,
        WorkflowEventKind::Cancelled,
        WorkflowEventKind::Expanded,
        WorkflowEventKind::Paused,
        WorkflowEventKind::Resumed,
        WorkflowEventKind::Completed,
    ];
    for k in kinds {
        assert!(!k.as_str().is_empty());
    }
}

#[test]
fn orchestrator_coverage_trait_defaults_conditions_checkpoints_and_runtime() {
    struct DefaultTraitWorkflowExecutor;
    impl WorkflowExecutor for DefaultTraitWorkflowExecutor {}
    let dummy_ctx: WorkflowExecutionContext = WorkflowExecutionContext {
        workflow_id: "wf-default".to_string(),
        node: text_node("n"),
        attempt: 0,
        dependency_outputs: BTreeMap::new(),
        dependency_data: BTreeMap::new(),
        flags: BTreeMap::new(),
        cancel_flag: Arc::new(AtomicBool::new(false)),
        cancel_notify: Arc::new(Notify::new()),
    };
    assert!(
        DefaultTraitWorkflowExecutor
            .execute_sync(dummy_ctx.clone())
            .is_err()
    );
    #[cfg(not(target_arch = "wasm32"))]
    {
        let rt: Runtime = Builder::new_current_thread().enable_all().build().unwrap();
        assert!(
            rt.block_on(DefaultTraitWorkflowExecutor.execute_async(dummy_ctx))
                .is_err()
        );
    }
    let tiny_jitter: WorkflowRetryPolicy = WorkflowRetryPolicy::exponential(1, 1, 10, 1);
    assert_eq!(tiny_jitter.delay_ms(0, 7), 1);
    assert!(
        orchestrator::extract_cycle_path(
            &[vec![1], Vec::new()],
            &["a".to_string(), "b".to_string()],
        )
        .is_empty()
    );
    let branch_cycle: Vec<String> = orchestrator::extract_cycle_path(
        &[vec![1, 2], vec![3], vec![3, 2], Vec::new()],
        &[
            "n0".to_string(),
            "n1".to_string(),
            "n2".to_string(),
            "n3".to_string(),
        ],
    );
    assert_eq!(branch_cycle, vec!["n2".to_string(), "n2".to_string()]);
    let mut self_fb: WorkflowGraph = WorkflowGraph::new("wf-sfb".to_string(), "Sfb".to_string());
    let _: &mut WorkflowGraph = self_fb.add_node({
        let mut item_val: WorkflowNode = text_node("a");
        let _: &mut WorkflowNode = item_val.set_fallback_node_id(Some("a".to_string()));
        item_val
    });
    assert_eq!(
        self_fb.validate(&WorkflowLimits::default()),
        Err(WorkflowValidationError::SelfDependency("a".to_string()))
    );
    let mut cond_g: WorkflowGraph = WorkflowGraph::new("wf-df".to_string(), "Df".to_string());
    let _: &mut WorkflowGraph = cond_g
        .add_node({
            let mut item_val: WorkflowNode = text_node("root_any");
            let _: &mut WorkflowNode = item_val.set_condition(WorkflowCondition::AnyDepSucceeded);
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("fail_p");
            let _: &mut WorkflowNode =
                item_val.set_failure_policy(WorkflowFailurePolicy::ContinueOnError);
            let _: &mut WorkflowNode = item_val.set_fallback_node_id(Some("fb_dup".to_string()));
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("fb_dup");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["fail_p".to_string()]);
            item_val
        })
        .add_node({
            let mut item_val: WorkflowNode = text_node("recover");
            let _: &mut WorkflowNode =
                item_val.set_dependencies(vec!["fail_p".to_string(), "fail_p".to_string()]);
            let _: &mut WorkflowNode = item_val.set_allow_failed_deps(true);
            let _: &mut WorkflowNode =
                item_val.set_condition(WorkflowCondition::Not(Box::new(WorkflowCondition::Not(
                    Box::new(WorkflowCondition::DepFailed("fail_p".to_string())),
                ))));
            item_val
        });
    cond_g
        .add_edge("fail_p".to_string(), "recover".to_string())
        .unwrap();
    cond_g
        .add_edge("fail_p".to_string(), "recover".to_string())
        .unwrap();
    let cond_eng: WorkflowEngine =
        WorkflowEngine::new(cond_g, WorkflowSchedulerConfig::default()).unwrap();
    cond_eng.resume();
    cond_eng.pause();
    cond_eng.pause();
    assert!(cond_eng.snapshot().get_paused());
    let paused_ckpt: WorkflowCheckpoint = cond_eng.checkpoint();
    let restored_paused: WorkflowEngine = WorkflowEngine::from_checkpoint(paused_ckpt).unwrap();
    assert_eq!(
        restored_paused.snapshot().get_status(),
        WorkflowStatus::Paused
    );
    cond_eng.resume();
    assert!(
        cond_eng
            .expand(None, WorkflowExpansion::default())
            .unwrap()
            .is_empty()
    );
    let mut add_exp: WorkflowExpansion = WorkflowExpansion::default();
    let _: &mut WorkflowExpansion = add_exp.set_nodes(vec![text_node("added_dyn")]);
    assert_eq!(
        cond_eng.expand(Some("root_any"), add_exp).unwrap(),
        vec!["added_dyn".to_string()]
    );
    let cond_snap: WorkflowSnapshot = cond_eng.run_blocking(WorkflowSyncFnExecutor::shared(
        |ctx: WorkflowExecutionContext| {
            if ctx.get_node().get_id() == "fail_p" {
                Err("expected-fail".to_string())
            } else {
                Ok(WorkflowNodeOutput::text("ok".to_string()))
            }
        },
    ));
    assert_eq!(cond_snap.get_status(), WorkflowStatus::Succeeded);
    assert_eq!(
        cond_snap.node_record("recover").unwrap().get_state(),
        WorkflowNodeState::Succeeded
    );
    let rec_ok: &WorkflowNodeRecord = cond_snap.node_record("root_any").unwrap();
    assert!(rec_ok.try_get_started_at_ms().is_some());
    assert!(rec_ok.try_get_finished_at_ms().is_some());
    let evs: Vec<WorkflowEvent> = cond_eng.events(0);
    assert!(
        evs.iter()
            .any(|e: &WorkflowEvent| e.try_get_node_id() == Some("root_any"))
    );
    assert!(
        evs.iter()
            .any(|e: &WorkflowEvent| e.try_get_node_id().is_none())
    );
    cond_eng.pause();
    let rerun_snap: WorkflowSnapshot = cond_eng.run_blocking(WorkflowSyncFnExecutor::shared(
        |_: WorkflowExecutionContext| Ok(WorkflowNodeOutput::text("noop".to_string())),
    ));
    assert_eq!(rerun_snap.get_status(), WorkflowStatus::Succeeded);
    let done_ckpt: WorkflowCheckpoint = cond_eng.checkpoint();
    let restored_done: WorkflowEngine = WorkflowEngine::from_checkpoint(done_ckpt.clone()).unwrap();
    assert_eq!(
        restored_done.snapshot().get_status(),
        WorkflowStatus::Succeeded
    );
    let mut missing_rec_ckpt: WorkflowCheckpoint = done_ckpt;
    let _: Option<WorkflowNodeRecord> = missing_rec_ckpt.get_mut_records().remove("added_dyn");
    let restored_missing: WorkflowEngine =
        WorkflowEngine::from_checkpoint(missing_rec_ckpt).unwrap();
    assert_eq!(
        restored_missing
            .snapshot()
            .node_record("added_dyn")
            .unwrap()
            .get_state(),
        WorkflowNodeState::Pending
    );
    let mut pre_cancel_g: WorkflowGraph =
        WorkflowGraph::new("wf-prec".to_string(), "PreC".to_string());
    let _: &mut WorkflowGraph = pre_cancel_g.add_node(text_node("x"));
    let pre_cancel_eng: WorkflowEngine =
        WorkflowEngine::new(pre_cancel_g, WorkflowSchedulerConfig::default()).unwrap();
    let mut pre_cancel_ckpt: WorkflowCheckpoint = pre_cancel_eng.checkpoint();
    pre_cancel_ckpt
        .get_mut_cancelled_nodes()
        .push("x".to_string());
    let restored_prec: WorkflowEngine = WorkflowEngine::from_checkpoint(pre_cancel_ckpt).unwrap();
    let prec_snap: WorkflowSnapshot = restored_prec.run_blocking(WorkflowSyncFnExecutor::shared(
        |_: WorkflowExecutionContext| Ok(WorkflowNodeOutput::text("no".to_string())),
    ));
    assert_eq!(
        prec_snap.node_record("x").unwrap().get_state(),
        WorkflowNodeState::Cancelled
    );
    let mut abort_exp_g: WorkflowGraph =
        WorkflowGraph::new("wf-aexp".to_string(), "Aexp".to_string());
    let _: &mut WorkflowGraph = abort_exp_g.add_node({
        let mut item_val: WorkflowNode = text_node("a");
        let _: &mut WorkflowNode =
            item_val.set_failure_policy(WorkflowFailurePolicy::AbortWorkflow);
        item_val
    });
    let abort_exp_eng: WorkflowEngine =
        WorkflowEngine::new(abort_exp_g, WorkflowSchedulerConfig::default()).unwrap();
    let abort_exp_snap: WorkflowSnapshot = abort_exp_eng.run_blocking(
        WorkflowSyncFnExecutor::shared(|_: WorkflowExecutionContext| {
            let mut exp: WorkflowExpansion = WorkflowExpansion::default();
            let _: &mut WorkflowExpansion = exp.set_nodes(vec![
                {
                    let mut item_val: WorkflowNode = text_node("c1");
                    let _: &mut WorkflowNode = item_val.set_dependencies(vec!["c2".to_string()]);
                    item_val
                },
                {
                    let mut item_val: WorkflowNode = text_node("c2");
                    let _: &mut WorkflowNode = item_val.set_dependencies(vec!["c1".to_string()]);
                    item_val
                },
            ]);
            Ok({
                let mut item_val: WorkflowNodeOutput = WorkflowNodeOutput::text("ok".to_string());
                let _: &mut WorkflowNodeOutput = item_val.set_expansion(exp);
                item_val
            })
        }),
    );
    assert_eq!(abort_exp_snap.get_status(), WorkflowStatus::Cancelled);
    let mut ev_lim: WorkflowLimits = WorkflowLimits::default();
    let _: &mut WorkflowLimits = ev_lim.set_max_events(0);
    let mut ev_g: WorkflowGraph = WorkflowGraph::new("wf-ev0".to_string(), "Ev0".to_string());
    let _: &mut WorkflowGraph = ev_g.add_node(text_node("a"));
    let ev0_eng: WorkflowEngine = WorkflowEngine::new(ev_g.clone(), {
        let mut item_val: WorkflowSchedulerConfig = WorkflowSchedulerConfig::default();
        let _: &mut WorkflowSchedulerConfig = item_val.set_limits(ev_lim);
        item_val
    })
    .unwrap();
    let _: WorkflowSnapshot = ev0_eng.run_blocking(WorkflowSyncFnExecutor::shared(
        |_: WorkflowExecutionContext| Ok(WorkflowNodeOutput::text("ok".to_string())),
    ));
    assert!(ev0_eng.events(0).is_empty());
    let _: &mut WorkflowLimits = ev_lim.set_max_events(2);
    let ev2_eng: WorkflowEngine = WorkflowEngine::new(ev_g, {
        let mut item_val: WorkflowSchedulerConfig = WorkflowSchedulerConfig::default();
        let _: &mut WorkflowSchedulerConfig = item_val.set_limits(ev_lim);
        item_val
    })
    .unwrap();
    let _: WorkflowSnapshot = ev2_eng.run_blocking(WorkflowSyncFnExecutor::shared(
        |_: WorkflowExecutionContext| Ok(WorkflowNodeOutput::text("ok".to_string())),
    ));
    assert_eq!(ev2_eng.events(0).len(), 2);
    let mut stalled_g: WorkflowGraph =
        WorkflowGraph::new("wf-stall".to_string(), "Stall".to_string());
    let _: &mut WorkflowGraph = stalled_g.add_node(text_node("a")).add_node(text_node("b"));
    let stalled_eng: WorkflowEngine =
        WorkflowEngine::new(stalled_g, WorkflowSchedulerConfig::default()).unwrap();
    {
        let mut guard: RwLockWriteGuard<'_, orchestrator::WorkflowEngineState> =
            safe_rwlock_write(&stalled_eng.inner);
        guard
            .graph
            .add_edge("a".to_string(), "b".to_string())
            .unwrap();
        guard
            .graph
            .add_edge("b".to_string(), "a".to_string())
            .unwrap();
    }
    let stalled_snap: WorkflowSnapshot = stalled_eng.run_blocking(WorkflowSyncFnExecutor::shared(
        |_: WorkflowExecutionContext| Ok(WorkflowNodeOutput::text("no".to_string())),
    ));
    assert_eq!(stalled_snap.get_status(), WorkflowStatus::Failed);
    {
        let mut guard: RwLockWriteGuard<'_, orchestrator::WorkflowEngineState> =
            safe_rwlock_write(&stalled_eng.inner);
        guard.records.clear();
    }
    assert_eq!(stalled_eng.snapshot().get_progress_percent(), 100);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut one_g: WorkflowGraph = WorkflowGraph::new("wf-rt".to_string(), "Rt".to_string());
        let _: &mut WorkflowGraph = one_g
            .add_node(text_node("ok_async"))
            .add_node(text_node("panic_async"))
            .add_node(text_node("empty_err_async"));
        let async_ok_exec: SharedWorkflowExecutor =
            WorkflowAsyncFnExecutor::shared(|ctx: WorkflowExecutionContext| {
                Box::pin(async move {
                    assert!(!ctx.is_cancelled());
                    match ctx.get_node().get_id().as_str() {
                        "ok_async" => Ok(WorkflowNodeOutput::text("done".to_string())),
                        "panic_async" => panic!("async panic"),
                        _ => Err(String::new()),
                    }
                })
            });
        let mt_rt: Runtime = Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let mt_eng: WorkflowEngine =
            WorkflowEngine::new(one_g, WorkflowSchedulerConfig::default()).unwrap();
        let mt_snap: WorkflowSnapshot =
            mt_rt.block_on(async { mt_eng.run_blocking(async_ok_exec) });
        assert_eq!(mt_snap.get_status(), WorkflowStatus::Failed);
        assert_eq!(
            mt_snap.node_record("ok_async").unwrap().get_state(),
            WorkflowNodeState::Succeeded
        );
        assert_eq!(
            mt_snap.node_record("panic_async").unwrap().get_state(),
            WorkflowNodeState::Failed
        );
        assert_eq!(
            mt_snap.node_record("empty_err_async").unwrap().get_state(),
            WorkflowNodeState::Failed
        );
        let ct_rt: Runtime = Builder::new_current_thread().enable_all().build().unwrap();
        let mut ct_g: WorkflowGraph = WorkflowGraph::new("wf-ct".to_string(), "Ct".to_string());
        let _: &mut WorkflowGraph = ct_g.add_node(text_node("x"));
        let ct_eng: WorkflowEngine =
            WorkflowEngine::new(ct_g, WorkflowSchedulerConfig::default()).unwrap();
        let ct_snap: WorkflowSnapshot = ct_rt.block_on(async {
            ct_eng.run_blocking(WorkflowSyncFnExecutor::shared(
                |_: WorkflowExecutionContext| Ok(WorkflowNodeOutput::text("ct".to_string())),
            ))
        });
        assert_eq!(ct_snap.get_status(), WorkflowStatus::Succeeded);
        let pre_done: bool = ct_rt.block_on(async {
            let (tx, mut rx): (
                UnboundedSender<orchestrator::NodeCompletion>,
                UnboundedReceiver<orchestrator::NodeCompletion>,
            ) = unbounded_channel();
            let notify: Arc<Notify> = Arc::new(Notify::new());
            let ticket: orchestrator::DispatchedNode = orchestrator::DispatchedNode {
                context: WorkflowExecutionContext {
                    workflow_id: "wf-sup".to_string(),
                    node: text_node("pre"),
                    attempt: 0,
                    dependency_outputs: BTreeMap::new(),
                    dependency_data: BTreeMap::new(),
                    flags: BTreeMap::new(),
                    cancel_flag: Arc::new(AtomicBool::new(true)),
                    cancel_notify: Arc::new(Notify::new()),
                },
                supervisor_wake: Arc::new(Notify::new()),
                timeout_ms: None,
                attempt_number: 1,
            };
            orchestrator::supervise_dispatched_node(
                Handle::current(),
                Arc::new(DefaultTraitWorkflowExecutor),
                ticket,
                tx,
                notify,
            )
            .await;
            rx.recv().await.unwrap().cancelled
        });
        assert!(pre_done);
        let mut rc_g: WorkflowGraph = WorkflowGraph::new("wf-rc".to_string(), "Rc".to_string());
        let _: &mut WorkflowGraph = rc_g.add_node(text_node("slow")).add_node({
            let mut item_val: WorkflowNode = text_node("after");
            let _: &mut WorkflowNode = item_val.set_dependencies(vec!["slow".to_string()]);
            item_val
        });
        let rc_eng: WorkflowEngine =
            WorkflowEngine::new(rc_g, WorkflowSchedulerConfig::default()).unwrap();
        let started: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let started_cb: Arc<AtomicBool> = Arc::clone(&started);
        let rc_exec: SharedWorkflowExecutor =
            WorkflowAsyncFnExecutor::shared(move |ctx: WorkflowExecutionContext| {
                let s: Arc<AtomicBool> = Arc::clone(&started_cb);
                Box::pin(async move {
                    s.store(true, Ordering::SeqCst);
                    drop(timeout(Duration::from_secs(5), ctx.cancel_notifier().notified()).await);
                    Ok(WorkflowNodeOutput::text("late".to_string()))
                })
            });
        let rc_bg: WorkflowEngine = rc_eng.clone();
        let rc_handle: JoinHandle<WorkflowSnapshot> = spawn(move || rc_bg.run_blocking(rc_exec));
        let t0: Instant = Instant::now();
        while !started.load(Ordering::SeqCst) {
            assert!(
                t0.elapsed() < Duration::from_secs(3),
                "slow node did not start"
            );
            sleep(Duration::from_millis(5));
        }
        assert_eq!(rc_eng.snapshot().get_running_nodes(), 1);
        assert!(rc_eng.cancel_node("slow"));
        let rc_snap: WorkflowSnapshot = rc_handle.join().unwrap();
        assert_eq!(
            rc_snap.node_record("slow").unwrap().get_state(),
            WorkflowNodeState::Cancelled
        );
        assert_eq!(
            rc_snap.node_record("after").unwrap().get_state(),
            WorkflowNodeState::Cancelled
        );
        let mut ret_g: WorkflowGraph = WorkflowGraph::new("wf-ret".to_string(), "Ret".to_string());
        let _: &mut WorkflowGraph = ret_g.add_node({
            let mut item_val: WorkflowNode = text_node("r");
            let _: &mut WorkflowNode =
                item_val.set_retry(WorkflowRetryPolicy::exponential(1, 250, 250, 0));
            item_val
        });
        let ret_eng: WorkflowEngine =
            WorkflowEngine::new(ret_g, WorkflowSchedulerConfig::default()).unwrap();
        let ret_bg: WorkflowEngine = ret_eng.clone();
        let ret_handle: JoinHandle<WorkflowSnapshot> = spawn(move || {
            ret_bg.run_blocking(WorkflowSyncFnExecutor::shared(
                |_: WorkflowExecutionContext| Err("try-again".to_string()),
            ))
        });
        let t1: Instant = Instant::now();
        while ret_eng.snapshot().get_retrying_nodes() == 0 {
            assert!(
                t1.elapsed() < Duration::from_secs(3),
                "node did not enter retrying"
            );
            sleep(Duration::from_millis(5));
        }
        ret_eng.cancel();
        let ret_snap: WorkflowSnapshot = ret_handle.join().unwrap();
        assert_eq!(ret_snap.get_status(), WorkflowStatus::Cancelled);
    }
}

#[test]
fn workflow_engine_precheck_grounded_fact_short_circuits_grounded_and_flags_contradictions() {
    let bb: CoordinationBlackboard = CoordinationBlackboard::default();
    let unknown: GroundedPreCheckResult =
        WorkflowEngine::precheck_grounded_fact(&bb, "release_channel is ?");
    assert_eq!(unknown.get_verdict(), GroundedVerdictKind::Unknown);
    let _: BlackboardFact = bb.publish_fact("release_channel", "stable", "ci-bot");
    let grounded: GroundedPreCheckResult =
        WorkflowEngine::precheck_grounded_fact(&bb, "release_channel is ?");
    assert_eq!(grounded.get_verdict(), GroundedVerdictKind::Grounded);
    assert_eq!(grounded.get_answer(), "stable");
    assert!(!grounded.get_citations().is_empty());
    let mut graph: WorkflowGraph = WorkflowGraph::new(
        "wf-grounded-precheck".to_string(),
        "Grounded Precheck".to_string(),
    );
    let _: &mut WorkflowGraph = graph.add_node(text_node("guard"));
    let engine: WorkflowEngine =
        WorkflowEngine::new(graph, WorkflowSchedulerConfig::default()).expect("valid graph");
    let bb_clone: CoordinationBlackboard = bb.clone();
    let snap: WorkflowSnapshot = engine.run_blocking(WorkflowSyncFnExecutor::shared(
        move |_: WorkflowExecutionContext| {
            let check: GroundedPreCheckResult =
                WorkflowEngine::precheck_grounded_fact(&bb_clone, "release_channel is ?");
            if check.get_verdict() == GroundedVerdictKind::Grounded {
                Ok(WorkflowNodeOutput::text(check.get_answer().clone()))
            } else {
                Err("ungrounded".to_string())
            }
        },
    ));
    assert_eq!(snap.get_status(), WorkflowStatus::Succeeded);
    assert_eq!(
        snap.node_record("guard")
            .expect("guard record")
            .get_output_text(),
        "stable"
    );
    let (_, conflict): (BlackboardFact, Option<String>) = bb.publish_fact_guarded(
        "release_channel".to_string(),
        "nightly".to_string(),
        "ci-bot-2".to_string(),
    );
    assert!(conflict.is_some());
    let contradicted: GroundedPreCheckResult =
        WorkflowEngine::precheck_grounded_fact(&bb, "release_channel is ?");
    assert_eq!(
        contradicted.get_verdict(),
        GroundedVerdictKind::Contradicted
    );
    assert!(!contradicted.get_conflict_detail().is_empty());
}
