use super::*;

/// Extracts optional explicit `depends_on` references (array of strings or integers, or comma-separated string) from parsed JSON tool arguments.
///
/// # Arguments
///
/// - `&Value` - Parsed tool arguments JSON object.
///
/// # Returns
///
/// - `Vec<String>` - Ordered explicit dependency tokens.
#[must_use]
pub(crate) fn extract_explicit_depends_on(args: &Value) -> Vec<String> {
    let Some(val) = args.get(TOOL_SCHED_JKEY_DEPENDS_ON) else {
        return Vec::new();
    };
    if let Some(arr) = val.as_array() {
        return arr
            .iter()
            .filter_map(|item: &Value| {
                if let Some(s) = item.as_str() {
                    let clean: &str = s.trim();
                    if clean.is_empty() {
                        None
                    } else {
                        Some(clean.to_string())
                    }
                } else {
                    item.as_u64().map(|n: u64| n.to_string())
                }
            })
            .collect();
    }
    if let Some(s) = val.as_str() {
        return s
            .split(',')
            .map(|part: &str| part.trim().to_string())
            .filter(|part: &String| !part.is_empty())
            .collect();
    }
    Vec::new()
}

/// Resolves the logical MCP server name for `tool_name` using a prebuilt O(1) plugin spec map.
///
/// # Arguments
///
/// - `&str` - Invoked tool function name.
/// - `&HashMap<&str, &PluginToolSpec>` - Prebuilt name-to-spec plugin index.
///
/// # Returns
///
/// - `Option<String>` - Logical MCP server name when the tool targets an MCP server.
#[must_use]
fn resolve_mcp_server_with_index(
    tool_name: &str,
    plugin_index: &HashMap<&str, &PluginToolSpec>,
) -> Option<String> {
    if let Some(spec) = plugin_index.get(tool_name).copied()
        && let Some(DynamicToolTransport::McpBridge { server_name, .. }) = spec.transport_ref()
    {
        let clean: &str = server_name.trim();
        if !clean.is_empty() {
            return Some(clean.to_string());
        }
    }
    if let Some(rest) = tool_name.strip_prefix("mcp__")
        && let Some((server, _)) = rest.split_once("__")
        && !server.trim().is_empty()
    {
        return Some(server.trim().to_string());
    }
    if let Some(rest) = tool_name.strip_prefix("mcp_")
        && let Some((server, _)) = rest.split_once('_')
        && !server.trim().is_empty()
    {
        return Some(server.trim().to_string());
    }
    None
}

/// Classifies a single agent or MCP tool call into a [`ToolCallDescriptor`] with canonical resource locks, concurrency mode, and worker-thread eligibility.
///
/// # Arguments
///
/// - `usize` - Original 0-based index inside the LLM turn's `tool_calls` array.
/// - `&str` - Tool call identifier.
/// - `&str` - Tool function name.
/// - `&str` - Normalized JSON arguments string.
/// - `&[PluginToolSpec]` - Active plugin tool specifications for MCP/HTTP transport inspection.
/// - `bool` - Whether a thread-safe `SharedPluginDispatcher` is available to run external plugin/MCP calls on worker threads.
///
/// # Returns
///
/// - `ToolCallDescriptor` - Complete classification ready for DAG compilation.
#[must_use]
pub(crate) fn classify_tool_call_for_schedule(
    index: usize,
    call_id: &str,
    tool_name: &str,
    normalized_args_json: &str,
    plugin_tools: &[PluginToolSpec],
    has_parallel_plugin_dispatcher: bool,
) -> ToolCallDescriptor {
    let plugin_index: HashMap<&str, &PluginToolSpec> =
        ToolExecutionScheduler::build_plugin_index(plugin_tools);
    classify_tool_call_with_index(
        index,
        call_id,
        tool_name,
        normalized_args_json,
        &plugin_index,
        has_parallel_plugin_dispatcher,
    )
}

/// Classifies a single agent or MCP tool call into a [`ToolCallDescriptor`] using an O(1) prebuilt plugin spec index.
///
/// # Arguments
///
/// - `usize` - Original 0-based index inside the LLM turn's `tool_calls` array.
/// - `&str` - Tool call identifier.
/// - `&str` - Tool function name.
/// - `&str` - Normalized JSON arguments string.
/// - `&HashMap<&str, &PluginToolSpec>` - Prebuilt name-to-spec plugin index.
/// - `bool` - Whether a thread-safe `SharedPluginDispatcher` is available to run external plugin/MCP calls on worker threads.
///
/// # Returns
///
/// - `ToolCallDescriptor` - Complete classification ready for DAG compilation.
#[must_use]
pub(crate) fn classify_tool_call_with_index(
    index: usize,
    call_id: &str,
    tool_name: &str,
    normalized_args_json: &str,
    plugin_index: &HashMap<&str, &PluginToolSpec>,
    has_parallel_plugin_dispatcher: bool,
) -> ToolCallDescriptor {
    let parsed: Value = from_str::<Value>(normalized_args_json).unwrap_or(Value::Null);
    let explicit_deps: Vec<String> = extract_explicit_depends_on(&parsed);
    let (effective_tool, effective_args): (String, Value) = if tool_name == TOOL_MCP_INVOKE {
        let target_tool: String = parsed
            .get(JKEY_TOOL)
            .and_then(Value::as_str)
            .unwrap_or(tool_name)
            .trim()
            .to_string();
        let nested_args: Value = parsed
            .get(JKEY_ARGUMENTS)
            .cloned()
            .unwrap_or_else(|| Value::Object(Map::new()));
        (target_tool, nested_args)
    } else {
        (tool_name.to_string(), parsed)
    };
    let path_arg: String = effective_args
        .get(JKEY_PATH)
        .and_then(Value::as_str)
        .map(ToolResourceKey::normalize_path)
        .unwrap_or_default();
    let app_id_arg: String = effective_args
        .get(JKEY_APP_ID)
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let (mode, worker_safe, mcp_server, resources): (
        ToolConcurrencyMode,
        bool,
        Option<String>,
        Vec<ToolResourceAccess>,
    ) = match effective_tool.as_str() {
        TOOL_READ_FILE | TOOL_FILE_OUTLINE | TOOL_FILE_STAT | TOOL_INSPECT_IMAGE => (
            ToolConcurrencyMode::ParallelRead,
            true,
            None,
            vec![ToolResourceAccess::new(
                ToolResourceKey::FilePath(path_arg),
                ResourceAccessKind::SharedRead,
            )],
        ),
        TOOL_LIST_DIRECTORY | TOOL_SEARCH_FILES | TOOL_GLOB_FILES => (
            ToolConcurrencyMode::ParallelRead,
            true,
            None,
            vec![ToolResourceAccess::new(
                ToolResourceKey::DirectoryPath(path_arg),
                ResourceAccessKind::SharedRead,
            )],
        ),
        TOOL_BATCH_READ_FILES
        | TOOL_GIT_STATUS
        | TOOL_GIT_DIFF
        | TOOL_GIT_LOG
        | TOOL_GIT_BRANCH
        | TOOL_GIT_SHOW => (ToolConcurrencyMode::ParallelRead, true, None, Vec::new()),
        TOOL_EDIT_FILE
        | TOOL_MULTI_EDIT_FILE
        | TOOL_WRITE_FILE
        | TOOL_CREATE_DIRECTORY
        | TOOL_DELETE_FILE => (
            ToolConcurrencyMode::ResourceWrite,
            true,
            None,
            vec![ToolResourceAccess::new(
                ToolResourceKey::FilePath(path_arg),
                ResourceAccessKind::ExclusiveWrite,
            )],
        ),
        TOOL_COPY_FILE | TOOL_MOVE_FILE => {
            let from_arg: String = effective_args
                .get(OMNI_KEY_FROM)
                .and_then(Value::as_str)
                .map(ToolResourceKey::normalize_path)
                .unwrap_or_default();
            let to_arg: String = effective_args
                .get(OMNI_KEY_TO)
                .and_then(Value::as_str)
                .map(ToolResourceKey::normalize_path)
                .unwrap_or_default();
            let src_kind: ResourceAccessKind = if effective_tool.as_str() == TOOL_MOVE_FILE {
                ResourceAccessKind::ExclusiveWrite
            } else {
                ResourceAccessKind::SharedRead
            };
            (
                ToolConcurrencyMode::ResourceWrite,
                true,
                None,
                vec![
                    ToolResourceAccess::new(ToolResourceKey::FilePath(from_arg), src_kind),
                    ToolResourceAccess::new(
                        ToolResourceKey::FilePath(to_arg),
                        ResourceAccessKind::ExclusiveWrite,
                    ),
                ],
            )
        }
        TOOL_APPLY_PATCH | TOOL_ASK_USER_QUESTION => (
            ToolConcurrencyMode::ExclusiveBarrier,
            true,
            None,
            vec![ToolResourceAccess::new(
                ToolResourceKey::GlobalBarrier,
                ResourceAccessKind::ExclusiveWrite,
            )],
        ),
        TOOL_TOOL_SEARCH
        | TOOL_TRANSCRIPT_SEARCH
        | TOOL_TRANSCRIPT_READ
        | HARNESS_TOOL_SPAWN_SUBAGENT
        | HARNESS_TOOL_FORK_SUBAGENT => (ToolConcurrencyMode::ParallelRead, true, None, Vec::new()),
        TOOL_GET_DYNAMIC_UI_STATE | TOOL_GET_DYNAMIC_UI_EVENTS => (
            ToolConcurrencyMode::ParallelRead,
            true,
            None,
            vec![ToolResourceAccess::new(
                ToolResourceKey::DynamicUiApp(app_id_arg),
                ResourceAccessKind::SharedRead,
            )],
        ),
        TOOL_HTTP_REQUEST_CALL => {
            let method: String = effective_args
                .get(TOOL_SCHED_JKEY_METHOD)
                .and_then(Value::as_str)
                .unwrap_or("GET")
                .trim()
                .to_ascii_uppercase();
            let is_read: bool = TOOL_SCHED_HTTP_READ_METHODS.contains(&method.as_str());
            if is_read {
                (ToolConcurrencyMode::ParallelRead, true, None, Vec::new())
            } else {
                (
                    ToolConcurrencyMode::ExclusiveBarrier,
                    true,
                    None,
                    vec![ToolResourceAccess::new(
                        ToolResourceKey::GlobalBarrier,
                        ResourceAccessKind::ExclusiveWrite,
                    )],
                )
            }
        }
        TOOL_RUN_COMMAND | TOOL_GIT_CLONE => (
            ToolConcurrencyMode::ExclusiveBarrier,
            true,
            None,
            vec![ToolResourceAccess::new(
                ToolResourceKey::GlobalBarrier,
                ResourceAccessKind::ExclusiveWrite,
            )],
        ),
        TOOL_UPDATE_TASK_CHARTER
        | TOOL_EXPAND_TOOLSET
        | TOOL_LOAD_SKILL
        | TOOL_RENDER_EUV_UI
        | TOOL_RUN_DYNAMIC_LOGIC
        | HARNESS_TOOL_TODO_WRITE
        | HARNESS_TOOL_SUBAGENT_REPORT => (
            ToolConcurrencyMode::ExclusiveBarrier,
            false,
            None,
            vec![ToolResourceAccess::new(
                ToolResourceKey::GlobalBarrier,
                ResourceAccessKind::ExclusiveWrite,
            )],
        ),
        _ => {
            if let Some(server) = resolve_mcp_server_with_index(&effective_tool, plugin_index) {
                let mcp_mode: ToolConcurrencyMode =
                    ToolResourceKey::classify_mcp_tool(&effective_tool);
                let mcp_res: Vec<ToolResourceAccess> = match mcp_mode {
                    ToolConcurrencyMode::ParallelRead => vec![ToolResourceAccess::new(
                        ToolResourceKey::McpServer(server.clone()),
                        ResourceAccessKind::SharedRead,
                    )],
                    ToolConcurrencyMode::ResourceWrite => vec![ToolResourceAccess::new(
                        ToolResourceKey::McpServer(server.clone()),
                        ResourceAccessKind::ExclusiveWrite,
                    )],
                    ToolConcurrencyMode::ExclusiveBarrier => vec![ToolResourceAccess::new(
                        ToolResourceKey::GlobalBarrier,
                        ResourceAccessKind::ExclusiveWrite,
                    )],
                };
                (
                    mcp_mode,
                    has_parallel_plugin_dispatcher,
                    Some(server),
                    mcp_res,
                )
            } else if let Some(spec) = plugin_index.get(effective_tool.as_str()).copied()
                && let Some(DynamicToolTransport::Http { method, .. }) = spec.transport_ref()
            {
                let upper: String = method.trim().to_ascii_uppercase();
                let is_read: bool = TOOL_SCHED_HTTP_READ_METHODS.contains(&upper.as_str());
                if is_read {
                    (
                        ToolConcurrencyMode::ParallelRead,
                        has_parallel_plugin_dispatcher,
                        None,
                        Vec::new(),
                    )
                } else {
                    (
                        ToolConcurrencyMode::ExclusiveBarrier,
                        has_parallel_plugin_dispatcher,
                        None,
                        vec![ToolResourceAccess::new(
                            ToolResourceKey::GlobalBarrier,
                            ResourceAccessKind::ExclusiveWrite,
                        )],
                    )
                }
            } else if is_vision_tool_name(&effective_tool) {
                (
                    ToolConcurrencyMode::ExclusiveBarrier,
                    false,
                    None,
                    vec![ToolResourceAccess::new(
                        ToolResourceKey::GlobalBarrier,
                        ResourceAccessKind::ExclusiveWrite,
                    )],
                )
            } else {
                (
                    ToolConcurrencyMode::ExclusiveBarrier,
                    has_parallel_plugin_dispatcher,
                    None,
                    vec![ToolResourceAccess::new(
                        ToolResourceKey::GlobalBarrier,
                        ResourceAccessKind::ExclusiveWrite,
                    )],
                )
            }
        }
    };
    let mut desc: ToolCallDescriptor = ToolCallDescriptor::new(
        index,
        call_id.to_string(),
        effective_tool,
        mode,
        worker_safe,
    );
    let _: &mut ToolCallDescriptor = desc
        .set_mcp_server(mcp_server)
        .set_resources(resources)
        .set_explicit_depends_on(explicit_deps);
    desc
}

/// Executes a compiled [`ToolExecutionPlan`] DAG using a bounded dynamic ready-queue worker pool (`std::thread::scope`) with zero wave head-of-line blocking, per-MCP-server throttling, hybrid worker/coordinator dispatch, and strict `0..N` output order.
///
/// # Arguments
///
/// - `&ToolExecutionPlan` - Compiled DAG execution plan.
/// - `ToolScheduleConfig` - Concurrency limits (`max_concurrency`, `max_per_mcp_server`, `parallel_enabled`).
/// - `&AtomicBool` - Cooperative cancellation flag checked before dispatching every node.
/// - `WorkerFn` - `Send + Sync` executor running worker-eligible nodes and returning `(output, duration_ms, should_halt_batch)`.
/// - `MainFn` - Coordinator-thread executor running main-thread-only nodes and returning `(output, duration_ms, should_halt_batch)`.
///
/// # Returns
///
/// - `(Vec<Option<T>>, ToolScheduleStats)` - Ordered `0..N` node outputs and wall-clock speedup telemetry.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn execute_tool_plan_dag<T, WorkerFn, MainFn>(
    plan: &ToolExecutionPlan,
    cfg: ToolScheduleConfig,
    cancel_flag: &AtomicBool,
    run_worker: WorkerFn,
    mut run_main: MainFn,
) -> (Vec<Option<T>>, ToolScheduleStats)
where
    T: Send,
    WorkerFn: Fn(usize) -> (T, u64, bool) + Send + Sync,
    MainFn: FnMut(usize) -> (T, u64, bool),
{
    let n: usize = plan.get_nodes().len();
    let cfg: ToolScheduleConfig = cfg.sanitized();
    let batch_start: Instant = Instant::now();
    if n == 0 {
        return (Vec::new(), ToolScheduleStats::default());
    }
    let worker_nodes_count: usize = plan
        .get_nodes()
        .iter()
        .filter(|node: &&ToolPlanNode| node.get_descriptor().get_worker_thread_safe())
        .count();
    let worker_pool_size: usize = if !cfg.get_parallel_enabled() || worker_nodes_count <= 1 {
        0
    } else {
        cfg.get_max_concurrency().min(worker_nodes_count)
    };
    let mut initial_remaining: Vec<usize> = Vec::with_capacity(n);
    let mut worker_ready: VecDeque<usize> = VecDeque::new();
    let mut main_ready: VecDeque<usize> = VecDeque::new();
    for (idx, node) in plan.get_nodes().iter().enumerate() {
        let deg: usize = node.get_dependencies().len();
        initial_remaining.push(deg);
        if deg == 0 {
            if worker_pool_size > 0 && node.get_descriptor().get_worker_thread_safe() {
                worker_ready.push_back(idx);
            } else {
                main_ready.push_back(idx);
            }
        }
    }
    let mut mcp_intern: HashMap<&str, u16> = HashMap::new();
    let mut node_mcp_ids: Vec<Option<u16>> = Vec::with_capacity(n);
    for node in plan.get_nodes().iter() {
        let srv_id: Option<u16> = match node.get_descriptor().try_get_mcp_server() {
            Some(srv) => {
                let next_id: u16 = u16::try_from(mcp_intern.len()).unwrap_or(u16::MAX);
                let id: u16 = *mcp_intern.entry(srv.as_str()).or_insert(next_id);
                Some(id)
            }
            None => None,
        };
        node_mcp_ids.push(srv_id);
    }
    let mcp_server_count: usize = mcp_intern.len();
    let mut results_init: Vec<Option<T>> = Vec::with_capacity(n);
    for _ in 0..n {
        results_init.push(None);
    }
    let shared: Mutex<DagSchedulerState<T>> = Mutex::new(DagSchedulerState {
        remaining_deps: initial_remaining,
        worker_ready,
        main_ready,
        mcp_inflight: vec![0; mcp_server_count],
        active_inflight: 0,
        max_parallelism: 0,
        completed_count: 0,
        worker_executed: 0,
        main_executed: 0,
        sum_duration_ms: 0,
        results: results_init,
        halted: false,
    });
    let condvar: Condvar = Condvar::new();
    let max_per_server: usize = cfg.get_max_per_mcp_server();
    let worker_ref: &WorkerFn = &run_worker;
    let node_mcp_slice: &[Option<u16>] = node_mcp_ids.as_slice();
    {
        let barrier: DagScopeBarrier = DagScopeBarrier {
            pending: Mutex::new(worker_pool_size),
            done: Condvar::new(),
        };
        let _barrier_guard: DagScopeBarrierGuard<'_> = DagScopeBarrierGuard { barrier: &barrier };
        if worker_pool_size > 0 {
            let pool: &'static DagWorkerPool = DagWorkerPool::global();
            for _ in 0..worker_pool_size {
                let shared_ref: &Mutex<DagSchedulerState<T>> = &shared;
                let cv_ref: &Condvar = &condvar;
                let barrier_ref: &DagScopeBarrier = &barrier;
                let scoped_job: Box<dyn FnOnce() + Send + '_> = Box::new(move || {
                    let _res: Result<(), Box<dyn Any + Send>> =
                        catch_unwind(AssertUnwindSafe(|| {
                            loop {
                                let next_idx: Option<(usize, Option<u16>)> = {
                                    let mut guard: MutexGuard<'_, DagSchedulerState<T>> =
                                        shared_ref.lock().unwrap_or_else(PoisonError::into_inner);
                                    loop {
                                        if cancel_flag.load(Ordering::Acquire) {
                                            guard.halted = true;
                                        }
                                        if guard.halted
                                            || (guard.completed_count >= n)
                                            || (guard.active_inflight == 0
                                                && guard.worker_ready.is_empty()
                                                && guard.main_ready.is_empty())
                                        {
                                            break None;
                                        }
                                        let mut picked_pos: Option<usize> = None;
                                        for (pos, &cand) in guard.worker_ready.iter().enumerate() {
                                            let srv_ok: bool = match node_mcp_slice[cand] {
                                                Some(srv_id) => {
                                                    guard.mcp_inflight[usize::from(srv_id)]
                                                        < max_per_server
                                                }
                                                None => true,
                                            };
                                            if srv_ok {
                                                picked_pos = Some(pos);
                                                break;
                                            }
                                        }
                                        if let Some(pos) = picked_pos
                                            && let Some(idx) = guard.worker_ready.remove(pos)
                                        {
                                            let srv_opt: Option<u16> = node_mcp_slice[idx];
                                            if let Some(srv_id) = srv_opt {
                                                let slot: &mut usize =
                                                    &mut guard.mcp_inflight[usize::from(srv_id)];
                                                *slot = slot.saturating_add(1);
                                            }
                                            guard.active_inflight =
                                                guard.active_inflight.saturating_add(1);
                                            if guard.active_inflight > guard.max_parallelism {
                                                guard.max_parallelism = guard.active_inflight;
                                            }
                                            break Some((idx, srv_opt));
                                        }
                                        guard = cv_ref
                                            .wait(guard)
                                            .unwrap_or_else(PoisonError::into_inner);
                                    }
                                };
                                let Some((idx, srv_opt)) = next_idx else {
                                    break;
                                };
                                let (out, dur_ms, halt_now): (T, u64, bool) = worker_ref(idx);
                                {
                                    let mut guard: MutexGuard<'_, DagSchedulerState<T>> =
                                        shared_ref.lock().unwrap_or_else(PoisonError::into_inner);
                                    if let Some(srv_id) = srv_opt {
                                        let slot: &mut usize =
                                            &mut guard.mcp_inflight[usize::from(srv_id)];
                                        *slot = slot.saturating_sub(1);
                                    }
                                    guard.active_inflight = guard.active_inflight.saturating_sub(1);
                                    guard.completed_count = guard.completed_count.saturating_add(1);
                                    guard.worker_executed = guard.worker_executed.saturating_add(1);
                                    guard.sum_duration_ms =
                                        guard.sum_duration_ms.saturating_add(dur_ms);
                                    guard.results[idx] = Some(out);
                                    if halt_now || cancel_flag.load(Ordering::Acquire) {
                                        guard.halted = true;
                                    } else {
                                        for &child in plan.get_nodes()[idx].get_dependents().iter()
                                        {
                                            guard.remaining_deps[child] =
                                                guard.remaining_deps[child].saturating_sub(1);
                                            if guard.remaining_deps[child] == 0 {
                                                if plan.get_nodes()[child]
                                                    .get_descriptor()
                                                    .get_worker_thread_safe()
                                                {
                                                    guard.worker_ready.push_back(child);
                                                } else {
                                                    guard.main_ready.push_back(child);
                                                }
                                            }
                                        }
                                    }
                                    cv_ref.notify_all();
                                }
                            }
                        }));
                    let mut p_guard: MutexGuard<'_, usize> = barrier_ref
                        .pending
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner);
                    *p_guard = p_guard.saturating_sub(1);
                    if *p_guard == 0 {
                        barrier_ref.done.notify_all();
                    }
                });
                let erased: DagPoolJob = unsafe { transmute(scoped_job) };
                pool.submit(erased);
            }
        }
        loop {
            let next_main: Option<usize> = {
                let mut guard: MutexGuard<'_, DagSchedulerState<T>> =
                    shared.lock().unwrap_or_else(PoisonError::into_inner);
                loop {
                    if cancel_flag.load(Ordering::Acquire) {
                        guard.halted = true;
                    }
                    if let Some(idx) = guard.main_ready.pop_front() {
                        if guard.halted {
                            condvar.notify_all();
                            break None;
                        }
                        guard.active_inflight = guard.active_inflight.saturating_add(1);
                        if guard.active_inflight > guard.max_parallelism {
                            guard.max_parallelism = guard.active_inflight;
                        }
                        break Some(idx);
                    }
                    if guard.halted
                        || guard.completed_count >= n
                        || (guard.active_inflight == 0 && guard.worker_ready.is_empty())
                    {
                        condvar.notify_all();
                        break None;
                    }
                    guard = condvar.wait(guard).unwrap_or_else(PoisonError::into_inner);
                }
            };
            let Some(idx) = next_main else {
                break;
            };
            let (out, dur_ms, halt_now): (T, u64, bool) = if plan.get_nodes()[idx]
                .get_descriptor()
                .get_worker_thread_safe()
                && worker_pool_size == 0
            {
                worker_ref(idx)
            } else {
                run_main(idx)
            };
            {
                let mut guard: MutexGuard<'_, DagSchedulerState<T>> =
                    shared.lock().unwrap_or_else(PoisonError::into_inner);
                guard.active_inflight = guard.active_inflight.saturating_sub(1);
                guard.completed_count = guard.completed_count.saturating_add(1);
                guard.main_executed = guard.main_executed.saturating_add(1);
                guard.sum_duration_ms = guard.sum_duration_ms.saturating_add(dur_ms);
                guard.results[idx] = Some(out);
                if halt_now || cancel_flag.load(Ordering::Acquire) {
                    guard.halted = true;
                } else {
                    for &child in plan.get_nodes()[idx].get_dependents().iter() {
                        guard.remaining_deps[child] = guard.remaining_deps[child].saturating_sub(1);
                        if guard.remaining_deps[child] == 0 {
                            if worker_pool_size > 0
                                && plan.get_nodes()[child]
                                    .get_descriptor()
                                    .get_worker_thread_safe()
                            {
                                guard.worker_ready.push_back(child);
                            } else {
                                guard.main_ready.push_back(child);
                            }
                        }
                    }
                }
                condvar.notify_all();
            }
        }
    }
    let wall_ms: u64 = batch_start.elapsed().as_millis() as u64;
    let state: DagSchedulerState<T> = shared.into_inner().unwrap_or_else(PoisonError::into_inner);
    let saved_ms: u64 = state.sum_duration_ms.saturating_sub(wall_ms);
    let stats: ToolScheduleStats = ToolScheduleStats::from_summary(
        (
            n,
            state.completed_count,
            state.worker_executed,
            state.main_executed,
        ),
        (plan.get_waves().len(), state.max_parallelism),
        (state.sum_duration_ms, wall_ms, saved_ms),
    );
    (state.results, stats)
}

/// WebAssembly sequential deterministic fallback for [`ToolExecutionPlan`] execution.
///
/// # Arguments
///
/// - `&ToolExecutionPlan` - Compiled DAG execution plan.
/// - `ToolScheduleConfig` - Unused concurrency configuration on single-threaded WebAssembly.
/// - `&AtomicBool` - Cooperative cancellation flag.
/// - `WorkerFn` - Executor for worker-eligible nodes.
/// - `MainFn` - Executor for coordinator-only nodes.
///
/// # Returns
///
/// - `(Vec<Option<T>>, ToolScheduleStats)` - Ordered `0..N` node outputs and execution telemetry.
#[cfg(target_arch = "wasm32")]
pub(crate) fn execute_tool_plan_dag<T, WorkerFn, MainFn>(
    plan: &ToolExecutionPlan,
    _cfg: ToolScheduleConfig,
    cancel_flag: &AtomicBool,
    run_worker: WorkerFn,
    mut run_main: MainFn,
) -> (Vec<Option<T>>, ToolScheduleStats)
where
    WorkerFn: Fn(usize) -> (T, u64, bool),
    MainFn: FnMut(usize) -> (T, u64, bool),
{
    let n: usize = plan.get_nodes().len();
    let mut results: Vec<Option<T>> = Vec::with_capacity(n);
    for _ in 0..n {
        results.push(None);
    }
    let mut executed: usize = 0;
    let mut sum_ms: u64 = 0;
    'outer: for wave in plan.get_waves().iter() {
        for &idx in wave.get_node_indices().iter() {
            if cancel_flag.load(Ordering::Acquire) {
                break 'outer;
            }
            let (out, dur_ms, halt_now): (T, u64, bool) = if plan.get_nodes()[idx]
                .get_descriptor()
                .get_worker_thread_safe()
            {
                run_worker(idx)
            } else {
                run_main(idx)
            };
            results[idx] = Some(out);
            executed += 1;
            sum_ms = sum_ms.saturating_add(dur_ms);
            if halt_now {
                break 'outer;
            }
        }
    }
    let stats: ToolScheduleStats = ToolScheduleStats::from_summary(
        (n, executed, 0, executed),
        (plan.get_waves().len(), usize::from(executed > 0)),
        (sum_ms, sum_ms, 0),
    );
    (results, stats)
}
