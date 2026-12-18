use super::*;

/// Returns the current Unix epoch timestamp in milliseconds across native and WebAssembly targets.
///
/// # Returns
///
/// - `u64` - Current Unix epoch timestamp in milliseconds.
#[must_use]
pub(crate) fn orchestrator_now_ms() -> u64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|dur: Duration| dur.as_millis() as u64)
            .unwrap_or(0)
    }
    #[cfg(target_arch = "wasm32")]
    {
        Local::now().timestamp_millis().max(0) as u64
    }
}

/// Applies one SplitMix64 mixing round to produce deterministic pseudo-random jitter bits.
///
/// # Arguments
///
/// - `u64` - Input seed value.
///
/// # Returns
///
/// - `u64` - Mixed deterministic 64-bit output.
#[must_use]
pub(crate) fn splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(ORCH_SM64_INC);
    value = (value ^ (value >> 30)).wrapping_mul(ORCH_SM64_MUL1);
    value = (value ^ (value >> 27)).wrapping_mul(ORCH_SM64_MUL2);
    value ^ (value >> 31)
}

/// Computes a deterministic 64-bit FNV-1a-style seed for `(node_id, attempt)`.
///
/// # Arguments
///
/// - `&str` - Node identifier.
/// - `u32` - Zero-based attempt index.
///
/// # Returns
///
/// - `u64` - Deterministic seed.
#[must_use]
pub(crate) fn retry_seed_for(node_id: &str, attempt: u32) -> u64 {
    let mut hash: u64 = u64::from(attempt).wrapping_mul(ORCH_SM64_INC);
    for byte in node_id.as_bytes() {
        hash = splitmix64(hash ^ u64::from(*byte));
    }
    hash
}

/// Runs recursive 3-color DFS to extract the exact closed directed cycle path `[c0, ..., ck, c0]`.
///
/// # Arguments
///
/// - `usize` - Current vertex index.
/// - `&[Vec<usize>]` - Adjacency list mapping each node to its outbound dependents.
/// - `&mut [u8]` - Three-color visitation array (`0` unvisited, `1` visiting, `2` done).
/// - `&mut Vec<usize>` - Active recursion stack.
///
/// # Returns
///
/// - `Option<Vec<usize>>` - Closed cycle of vertex indices when found.
fn dfs_find_cycle(
    node: usize,
    adj: &[Vec<usize>],
    color: &mut [u8],
    stack: &mut Vec<usize>,
) -> Option<Vec<usize>> {
    color[node] = ORCH_DFS_VISITING;
    stack.push(node);
    for &next in &adj[node] {
        if color[next] == ORCH_DFS_VISITING {
            if let Some(pos) = stack.iter().position(|&idx: &usize| idx == next) {
                let mut cycle: Vec<usize> = stack[pos..].to_vec();
                cycle.push(next);
                return Some(cycle);
            }
        } else if color[next] == ORCH_DFS_UNVISITED
            && let Some(found) = dfs_find_cycle(next, adj, color, stack)
        {
            return Some(found);
        }
    }
    let _: Option<usize> = stack.pop();
    color[node] = ORCH_DFS_DONE;
    None
}

/// Extracts the first deterministic closed cycle path of node identifiers from an adjacency list.
///
/// # Arguments
///
/// - `&[Vec<usize>]` - Adjacency list mapping each node to its outbound dependents.
/// - `&[String]` - Node identifier lookup table indexed by vertex index.
///
/// # Returns
///
/// - `Vec<String>` - Closed cycle path of node identifiers.
#[must_use]
pub(crate) fn extract_cycle_path(adj: &[Vec<usize>], names: &[String]) -> Vec<String> {
    let mut color: Vec<u8> = vec![ORCH_DFS_UNVISITED; adj.len()];
    let mut stack: Vec<usize> = Vec::new();
    for start in 0..adj.len() {
        if color[start] == ORCH_DFS_UNVISITED
            && let Some(indices) = dfs_find_cycle(start, adj, &mut color, &mut stack)
        {
            return indices
                .into_iter()
                .map(|idx: usize| names[idx].clone())
                .collect();
        }
    }
    Vec::new()
}

/// Builds a fresh `Pending` [`WorkflowNodeRecord`] for `node_id` at `insertion_seq`.
///
/// # Arguments
///
/// - `String` - Node identifier.
/// - `u64` - Monotonic insertion sequence number.
///
/// # Returns
///
/// - `WorkflowNodeRecord` - Initialized pending node record.
#[must_use]
pub(crate) fn make_pending_record(node_id: String, insertion_seq: u64) -> WorkflowNodeRecord {
    WorkflowNodeRecord {
        node_id,
        state: WorkflowNodeState::Pending,
        attempts: 0,
        insertion_seq,
        output_text: String::new(),
        output_data: Value::Null,
        error: None,
        started_at_ms: None,
        finished_at_ms: None,
        next_retry_at_ms: None,
        elapsed_ms: 0,
    }
}

/// Builds a temporary Tokio runtime for [`WorkflowEngine::run_blocking`] on native targets.
///
/// # Arguments
///
/// - `usize` - Desired concurrency cap informing worker thread count.
///
/// # Returns
///
/// - `Option<Runtime>` - Multi-thread Tokio runtime, falling back to current-thread if thread spawning fails.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_workflow_runtime(concurrency: usize) -> Option<Runtime> {
    let workers: usize = concurrency.clamp(ORCH_MIN_RT_WORKERS, ORCH_MAX_RT_WORKERS);
    if let Ok(rt) = Builder::new_multi_thread()
        .worker_threads(workers)
        .thread_name(ORCH_RT_THREAD_NAME)
        .enable_all()
        .build()
    {
        return Some(rt);
    }
    Builder::new_current_thread().enable_all().build().ok()
}

/// Supervises a single dispatched workflow node with panic capture, cooperative cancel, and timeout enforcement.
///
/// # Arguments
///
/// - `Handle` - Active Tokio runtime handle.
/// - `SharedWorkflowExecutor` - Executor invoked for the node.
/// - `DispatchedNode` - Prepared node dispatch ticket.
/// - `UnboundedSender<NodeCompletion>` - Channel delivering the completion back to the scheduler loop.
/// - `Arc<Notify>` - Engine-level notifier awakened immediately after enqueuing the completion.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) async fn supervise_dispatched_node(
    handle: Handle,
    executor: SharedWorkflowExecutor,
    ticket: DispatchedNode,
    done_tx: UnboundedSender<NodeCompletion>,
    engine_notify: Arc<Notify>,
) {
    let node_id: String = ticket.context.get_node().get_id().clone();
    let cancel_flag: Arc<AtomicBool> = ticket.context.cancel_token();
    let cancel_notify: Arc<Notify> = ticket.context.cancel_notifier();
    let wake: Arc<Notify> = ticket.supervisor_wake;
    let started: Instant = Instant::now();
    if cancel_flag.load(Ordering::SeqCst) {
        let _: Result<(), SendError<NodeCompletion>> = done_tx.send(NodeCompletion {
            node_id,
            attempt_number: ticket.attempt_number,
            cancelled: true,
            elapsed_ms: 0,
            outcome: Err(ORCH_ERR_NODE_CANCELLED.to_string()),
        });
        engine_notify.notify_waiters();
        return;
    }
    let slot: Arc<RwLock<Option<Result<WorkflowNodeOutput, String>>>> = Arc::new(RwLock::new(None));
    let slot_w: Arc<RwLock<Option<Result<WorkflowNodeOutput, String>>>> = Arc::clone(&slot);
    let wake_w: Arc<Notify> = Arc::clone(&wake);
    let ctx: WorkflowExecutionContext = ticket.context;
    let worker_abort: AbortHandle = if executor.is_async() {
        handle
            .spawn(async move {
                let guard: WorkerPanicGuard = WorkerPanicGuard {
                    slot: Arc::clone(&slot_w),
                    wake: Arc::clone(&wake_w),
                };
                let outcome: Result<WorkflowNodeOutput, String> = executor.execute_async(ctx).await;
                let mut write_guard: RwLockWriteGuard<
                    '_,
                    Option<Result<WorkflowNodeOutput, String>>,
                > = slot_w.write().await;
                *write_guard = Some(outcome);
                drop(write_guard);
                drop(guard);
                wake_w.notify_waiters();
            })
            .abort_handle()
    } else {
        handle
            .spawn_blocking(move || {
                let caught: Result<Result<WorkflowNodeOutput, String>, Box<dyn Any + Send>> =
                    catch_unwind(AssertUnwindSafe(|| executor.execute_sync(ctx)));
                let outcome: Result<WorkflowNodeOutput, String> = match caught {
                    Ok(res) => res,
                    Err(_) => Err(ORCH_ERR_NODE_PANICKED.to_string()),
                };
                let mut write_guard: RwLockWriteGuard<
                    '_,
                    Option<Result<WorkflowNodeOutput, String>>,
                > = safe_rwlock_write(&slot_w);
                *write_guard = Some(outcome);
                drop(write_guard);
                wake_w.notify_waiters();
            })
            .abort_handle()
    };
    let deadline: Option<Instant> = ticket
        .timeout_ms
        .and_then(|ms: u64| started.checked_add(Duration::from_millis(ms.max(1))));
    let (outcome, cancelled): (Result<WorkflowNodeOutput, String>, bool) = loop {
        let mut notified: Pin<Box<Notified<'_>>> = Box::pin(wake.notified());
        notified.as_mut().enable();
        if let Some(res) = slot.write().await.take() {
            let was_cancelled: bool = cancel_flag.load(Ordering::SeqCst);
            break (res, was_cancelled);
        }
        if cancel_flag.load(Ordering::SeqCst) {
            worker_abort.abort();
            break (Err(ORCH_ERR_NODE_CANCELLED.to_string()), true);
        }
        if let Some(limit) = deadline {
            let now: Instant = Instant::now();
            if now >= limit {
                cancel_flag.store(true, Ordering::SeqCst);
                cancel_notify.notify_waiters();
                worker_abort.abort();
                let ms: u64 = ticket.timeout_ms.unwrap_or(1).max(1);
                break (
                    Err(format!("node `{node_id}` timed out after {ms}ms")),
                    false,
                );
            }
            drop(timeout(limit - now, notified).await);
        } else {
            notified.await;
        }
    };
    if worker_abort.is_finished()
        && let Err(ref err) = outcome
        && err.is_empty()
    {
        let _: Result<(), SendError<NodeCompletion>> = done_tx.send(NodeCompletion {
            node_id,
            attempt_number: ticket.attempt_number,
            cancelled,
            elapsed_ms: started.elapsed().as_millis() as u64,
            outcome: Err(ORCH_ERR_WORKER_JOIN.to_string()),
        });
        engine_notify.notify_waiters();
        return;
    }
    let _: Result<(), SendError<NodeCompletion>> = done_tx.send(NodeCompletion {
        node_id,
        attempt_number: ticket.attempt_number,
        cancelled,
        elapsed_ms: started.elapsed().as_millis() as u64,
        outcome,
    });
    engine_notify.notify_waiters();
}

/// Executes a workflow node synchronously with deterministic `catch_unwind` error reporting (used on WebAssembly).
///
/// # Arguments
///
/// - `&SharedWorkflowExecutor` - Executor invoked for the node.
/// - `WorkflowExecutionContext` - Prepared execution context.
///
/// # Returns
///
/// - `Result<WorkflowNodeOutput, String>` - Node execution outcome.
#[cfg(target_arch = "wasm32")]
pub(crate) fn run_node_sync_wasm(
    executor: &SharedWorkflowExecutor,
    context: WorkflowExecutionContext,
) -> Result<WorkflowNodeOutput, String> {
    executor.execute_sync(context)
}
