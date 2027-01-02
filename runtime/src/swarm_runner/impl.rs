use super::*;

/// Concise [`Debug`] formatting for [`AsyncSubAgentScheduler`] omitting the opaque executor trait object.
impl Debug for AsyncSubAgentScheduler {
    /// Formats scheduler debug identity cleanly.
    ///
    /// # Arguments
    ///
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("AsyncSubAgentScheduler")
            .finish_non_exhaustive()
    }
}

/// Default implementation for [`AsyncSubAgentScheduler`].
impl Default for AsyncSubAgentScheduler {
    /// Creates an empty scheduler initialized with [`SubAgentConfigStore::default`].
    ///
    /// # Returns
    ///
    /// - `Self` - Ready asynchronous sub-agent scheduler.
    fn default() -> Self {
        Self::with_store(SubAgentConfigStore::default())
    }
}

/// Asynchronous sub-agent scheduling, dynamic profile registration, and reactive `Notify` waiting for [`AsyncSubAgentScheduler`].
impl AsyncSubAgentScheduler {
    /// Creates a scheduler initialized with a sanitized [`SubAgentConfigStore`].
    ///
    /// # Arguments
    ///
    /// - `SubAgentConfigStore` - Initial sub-agent profile catalog and concurrency limits.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized asynchronous scheduler handle.
    #[must_use]
    pub fn with_store(store: SubAgentConfigStore) -> Self {
        let clean: SubAgentConfigStore = store.sanitized();
        #[cfg(not(target_arch = "wasm32"))]
        let max_conc: usize = clean.get_max_concurrent_agents();
        let inner_state: AsyncSubAgentSchedulerInner = AsyncSubAgentSchedulerInner {
            store: clean,
            next_task_seq: 1,
            ..AsyncSubAgentSchedulerInner::default()
        };
        Self {
            inner: Arc::new(RwLock::new(inner_state)),
            state_notify: Arc::new(Notify::new()),
            work_executor: Arc::new(RwLock::new(None)),
            live_event_listener: Arc::new(RwLock::new(None)),
            #[cfg(not(target_arch = "wasm32"))]
            concurrency_sem: Arc::new(RwLock::new(Arc::new(Semaphore::new(max_conc)))),
        }
    }

    /// Registers a live event listener invoked immediately whenever any async sub-agent emits a streaming event.
    ///
    /// # Arguments
    ///
    /// - `ListenerFn` - Thread-safe callback receiving `(agent_or_task_id, LlmStreamEvent)`.
    pub fn set_live_event_listener<ListenerFn>(&self, listener: ListenerFn)
    where
        ListenerFn: Fn(&str, LlmStreamEvent) + Send + Sync + 'static,
    {
        let boxed: SubAgentLiveEventListener = Arc::new(listener);
        let Self {
            live_event_listener,
            ..
        } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _: Option<()> = self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, Option<SubAgentLiveEventListener>> =
                    live_event_listener.write().await;
                *guard = Some(boxed);
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Ok(mut guard) = live_event_listener.try_write() {
                *guard = Some(boxed);
            }
        }
    }

    /// Enqueues a live sub-agent [`LlmStreamEvent`] in the shared FIFO buffer, fires any registered listener outside the lock, and wakes waiters.
    ///
    /// # Arguments
    ///
    /// - `&str` - Sub-agent task identifier or roster handle routing this event.
    /// - `LlmStreamEvent` - Live streaming event emitted by the running child sub-agent.
    pub fn emit_live_event(&self, agent_id: &str, event: LlmStreamEvent) {
        let Self {
            inner,
            state_notify,
            live_event_listener,
            ..
        } = self;
        let queued_pair: (String, LlmStreamEvent) = (agent_id.to_string(), event.clone());
        #[cfg(not(target_arch = "wasm32"))]
        let listener_opt: Option<SubAgentLiveEventListener> = {
            let _: Option<()> = self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                if guard.live_events.len() >= 4_096 {
                    let _: Option<(String, LlmStreamEvent)> = guard.live_events.pop_front();
                }
                guard.live_events.push_back(queued_pair);
            });
            self.run_blocking(async {
                let guard: RwLockReadGuard<'_, Option<SubAgentLiveEventListener>> =
                    live_event_listener.read().await;
                guard.clone()
            })
            .flatten()
        };
        #[cfg(target_arch = "wasm32")]
        let listener_opt: Option<SubAgentLiveEventListener> = {
            if let Ok(mut guard) = inner.try_write() {
                if guard.live_events.len() >= 4_096 {
                    let _: Option<(String, LlmStreamEvent)> = guard.live_events.pop_front();
                }
                guard.live_events.push_back(queued_pair);
            }
            live_event_listener.try_read().ok().and_then(
                |g: RwLockReadGuard<
                    '_,
                    Option<Arc<dyn Fn(&str, LlmStreamEvent) + Send + Sync>>,
                >| g.clone(),
            )
        };
        if let Some(listener) = listener_opt {
            listener(agent_id, event);
        }
        state_notify.notify_waiters();
    }

    /// Drains all buffered live streaming events emitted by background sub-agents in chronological FIFO order.
    ///
    /// # Returns
    ///
    /// - `Vec<(String, LlmStreamEvent)>` - Ordered `(agent_or_task_id, LlmStreamEvent)` pairs.
    #[must_use]
    pub fn drain_live_events(&self) -> Vec<(String, LlmStreamEvent)> {
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                guard.live_events.drain(..).collect()
            })
            .unwrap_or_default()
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner
                .try_write()
                .map(
                    |mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner>| {
                        guard.live_events.drain(..).collect()
                    },
                )
                .unwrap_or_default()
        }
    }

    /// Records a rich [`HandoverReport`] for `task_key` (task ID or roster name), enriching any matching task record immediately and stashing it for atomic merge on finalization.
    ///
    /// # Arguments
    ///
    /// - `&str` - Task identifier (`task-N`) or normalized sub-agent roster name.
    /// - `&HandoverReport` - Completed child handover carrying full untruncated output, call records, reasoning, dynamic UI blocks, approvals, and tokens.
    pub fn record_task_handover(&self, task_key: &str, report: &HandoverReport) {
        let clean_key: &str = task_key.trim();
        if clean_key.is_empty() {
            return;
        }
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _: Option<()> = self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                if let Some(rec) =
                    guard
                        .tasks
                        .iter_mut()
                        .rev()
                        .find(|item: &&mut AsyncSubAgentTaskRecord| {
                            item.get_task_id() == clean_key || item.get_agent_name() == clean_key
                        })
                {
                    apply_handover_to_task_record(rec, report);
                }
                let _: Option<HandoverReport> = guard
                    .pending_handovers
                    .insert(clean_key.to_string(), report.clone());
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Ok(mut guard) = inner.try_write() {
                if let Some(rec) =
                    guard
                        .tasks
                        .iter_mut()
                        .rev()
                        .find(|item: &&mut AsyncSubAgentTaskRecord| {
                            item.get_task_id() == clean_key || item.get_agent_name() == clean_key
                        })
                {
                    apply_handover_to_task_record(rec, report);
                }
                let _: Option<HandoverReport> = guard
                    .pending_handovers
                    .insert(clean_key.to_string(), report.clone());
            }
        }
    }

    /// Registers a real LLM + tool-calling [`SubAgentWorkExecutor`] invoked automatically by [`Self::spawn_configured_async`] and [`Self::spawn_board_task`].
    ///
    /// # Arguments
    ///
    /// - `ExecFn` - Thread-safe work executor closure.
    pub fn set_work_executor<ExecFn>(&self, executor: ExecFn)
    where
        ExecFn: Fn(SubAgentDispatchRequest, Arc<AtomicBool>) -> Result<String, String>
            + Send
            + Sync
            + 'static,
    {
        let boxed: SubAgentWorkExecutor = Arc::new(executor);
        let Self { work_executor, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _: Option<()> = self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, Option<SubAgentWorkExecutor>> =
                    work_executor.write().await;
                *guard = Some(boxed);
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Ok(mut guard) = work_executor.try_write() {
                *guard = Some(boxed);
            }
        }
    }

    /// Returns a weak [`SubAgentProfileLookup`] handle that queries registered profiles without preventing this scheduler or its executor from dropping.
    ///
    /// # Returns
    ///
    /// - `SubAgentProfileLookup` - Weakly linked profile lookup handle.
    #[must_use]
    pub fn profile_lookup(&self) -> SubAgentProfileLookup {
        let Self { inner, .. } = self;
        SubAgentProfileLookup {
            inner: Arc::downgrade(inner),
        }
    }

    /// Executes an async future synchronously without panicking when invoked inside an active Tokio runtime.
    ///
    /// # Arguments
    ///
    /// - `F` - Future to drive to completion.
    ///
    /// # Returns
    ///
    /// - `Option<T>` - Resolved future output when the runtime is available.
    #[cfg(not(target_arch = "wasm32"))]
    fn run_blocking<T, F>(&self, fut: F) -> Option<T>
    where
        T: Send,
        F: Future<Output = T> + Send,
    {
        Self::run_blocking_shared(fut)
    }

    /// Executes an async future synchronously using the shared process-wide sub-agent Tokio runtime without borrowing a scheduler instance.
    ///
    /// # Arguments
    ///
    /// - `F` - Future to drive to completion.
    ///
    /// # Returns
    ///
    /// - `Option<T>` - Resolved future output when the runtime is available.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn run_blocking_shared<T, F>(fut: F) -> Option<T>
    where
        T: Send,
        F: Future<Output = T> + Send,
    {
        let runtime: Option<Arc<Runtime>> = shared_subagent_runtime();
        if let Ok(handle) = Handle::try_current() {
            if handle.runtime_flavor() == RuntimeFlavor::MultiThread {
                return Some(block_in_place(|| handle.block_on(fut)));
            }
            if let Some(rt) = runtime.as_ref() {
                let rt_clone: Arc<Runtime> = Arc::clone(rt);
                return scope(|s: &Scope<'_, '_>| {
                    s.spawn(move || rt_clone.block_on(fut)).join().ok()
                });
            }
            return None;
        }
        runtime.as_ref().map(|rt: &Arc<Runtime>| rt.block_on(fut))
    }

    /// Replaces the in-memory [`SubAgentConfigStore`] with a sanitized snapshot (used during persistent home relocation).
    ///
    /// # Arguments
    ///
    /// - `SubAgentConfigStore` - Reloaded sub-agent configuration store.
    pub fn replace_config_store(&self, store: SubAgentConfigStore) {
        let clean: SubAgentConfigStore = store.sanitized();
        #[cfg(not(target_arch = "wasm32"))]
        let next_conc: usize = clean.get_max_concurrent_agents().max(1);
        let Self {
            inner,
            #[cfg(not(target_arch = "wasm32"))]
            concurrency_sem,
            ..
        } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _: Option<()> = self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                guard.store = clean;
                drop(guard);
                let mut sem_guard: RwLockWriteGuard<'_, Arc<Semaphore>> =
                    concurrency_sem.write().await;
                *sem_guard = Arc::new(Semaphore::new(next_conc));
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Ok(mut guard) = inner.try_write() {
                guard.store = clean;
            }
        }
    }

    /// Dynamically defines or updates a [`SubAgentProfile`] at runtime.
    ///
    /// # Arguments
    ///
    /// - `SubAgentProfile` - Sub-agent profile to register or replace.
    pub fn define_dynamic_profile(&self, profile: SubAgentProfile) {
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _: Option<()> = self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                guard.store.upsert_profile(profile);
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Ok(mut guard) = inner.try_write() {
                guard.store.upsert_profile(profile);
            }
        }
    }

    /// Removes a registered sub-agent profile by `id` or `name`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Profile identifier or roster name.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching profile was removed.
    #[must_use]
    pub fn remove_profile(&self, id_or_name: &str) -> bool {
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                guard.store.remove_profile(id_or_name)
            })
            .unwrap_or(false)
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner
                .try_write()
                .map(
                    |mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner>| {
                        guard.store.remove_profile(id_or_name)
                    },
                )
                .unwrap_or(false)
        }
    }

    /// Returns a cloned snapshot of the current [`SubAgentConfigStore`].
    ///
    /// # Returns
    ///
    /// - `SubAgentConfigStore` - Snapshot of registered profiles and guardrails.
    #[must_use]
    pub fn config_store_snapshot(&self) -> SubAgentConfigStore {
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_blocking(async {
                let guard: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner> = inner.read().await;
                guard.store.clone()
            })
            .unwrap_or_default()
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner
                .try_read()
                .map(|guard: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner>| guard.store.clone())
                .unwrap_or_default()
        }
    }

    /// Looks up a registered [`SubAgentProfile`] by `id` or `name`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Profile identifier or roster name.
    ///
    /// # Returns
    ///
    /// - `Option<SubAgentProfile>` - Cloned matching profile when registered.
    #[must_use]
    pub fn find_profile(&self, id_or_name: &str) -> Option<SubAgentProfile> {
        let Self { inner, .. } = self;
        find_profile_in_inner(inner, id_or_name)
    }

    /// Spawns an asynchronous sub-agent task respecting `max_concurrent_agents`, auto-queuing overflow tasks, and wrapping execution in `catch_unwind` with cooperative cancellation.
    ///
    /// # Arguments
    ///
    /// - `SubAgentDispatchRequest` - Dispatch parameters for the sub-agent task.
    /// - `WorkFn` - Background task closure receiving `(SubAgentDispatchRequest, Arc<AtomicBool>)` and returning `Result<String, String>`.
    ///
    /// # Returns
    ///
    /// - `AsyncSubAgentTaskRecord` - Initial `Queued` (or terminal on `wasm32`) task record containing the assigned `task_id`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn spawn_async<WorkFn>(
        &self,
        req: SubAgentDispatchRequest,
        work_fn: WorkFn,
    ) -> AsyncSubAgentTaskRecord
    where
        WorkFn: FnOnce(SubAgentDispatchRequest, Arc<AtomicBool>) -> Result<String, String>
            + Send
            + 'static,
    {
        let Self {
            inner,
            state_notify,
            concurrency_sem,
            ..
        } = self;
        let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let norm_name: String = SwarmSession::normalize_subagent_name(req.get_agent_name());
        let role: String = if req.get_role().trim().is_empty() {
            DEFAULT_DYNAMIC_ROLE.to_string()
        } else {
            req.get_role().trim().to_string()
        };
        let created_ts: String = current_runtime_timestamp();
        let owner_thread_id: String = req.get_thread_id().clone();
        let parent_thread_id: Option<String> = req.try_get_parent_thread_id().map(str::to_string);
        let child_thread_id: Option<String> = req.try_get_child_thread_id().map(str::to_string);
        let initial_record: AsyncSubAgentTaskRecord = self
            .run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                let seq: u64 = guard.next_task_seq;
                guard.next_task_seq = seq.saturating_add(1);
                let task_id: String = format!("{ASYNC_TASK_ID_PREFIX}{seq}");
                let mut rec: AsyncSubAgentTaskRecord = AsyncSubAgentTaskRecord::new(
                    task_id.clone(),
                    norm_name.clone(),
                    role.clone(),
                    req.get_brief().clone(),
                    AsyncSubAgentTaskState::Queued,
                    created_ts.clone(),
                );
                let _: &mut AsyncSubAgentTaskRecord = rec
                    .set_thread_id(owner_thread_id.clone())
                    .set_parent_thread_id(parent_thread_id.clone())
                    .set_child_thread_id(child_thread_id.clone());
                guard.tasks.push(rec.clone());
                let _: Option<Arc<AtomicBool>> =
                    guard.cancel_flags.insert(task_id, Arc::clone(&cancel_flag));
                rec
            })
            .unwrap_or_else(|| {
                let mut failed: AsyncSubAgentTaskRecord = AsyncSubAgentTaskRecord::new(
                    format!("{ASYNC_TASK_ID_PREFIX}0"),
                    norm_name.clone(),
                    role.clone(),
                    req.get_brief().clone(),
                    AsyncSubAgentTaskState::Failed,
                    created_ts.clone(),
                );
                let _: &mut AsyncSubAgentTaskRecord = failed
                    .set_thread_id(owner_thread_id)
                    .set_parent_thread_id(parent_thread_id)
                    .set_child_thread_id(child_thread_id)
                    .set_error(ERR_SCHEDULER_RUNTIME_UNAVAILABLE.to_string())
                    .set_finished_at(created_ts);
                failed
            });
        let Some(rt) = shared_subagent_runtime() else {
            return initial_record;
        };
        let task_id_owned: String = initial_record.get_task_id().clone();
        let inner_arc: Arc<RwLock<AsyncSubAgentSchedulerInner>> = Arc::clone(inner);
        let notify_arc: Arc<Notify> = Arc::clone(state_notify);
        let sem_holder: Arc<RwLock<Arc<Semaphore>>> = Arc::clone(concurrency_sem);
        let rt_handle: Handle = rt.handle().clone();
        drop(rt.spawn(async move {
            let started_at: Instant = Instant::now();
            if cancel_flag.load(Ordering::Acquire) {
                finalize_async_task(
                    &inner_arc,
                    &notify_arc,
                    &task_id_owned,
                    AsyncSubAgentTaskState::Cancelled,
                    String::new(),
                    ERR_SUBAGENT_CANCELLED.to_string(),
                    started_at.elapsed().as_millis() as u64,
                )
                .await;
                return;
            }
            let sem_arc: Arc<Semaphore> = {
                let sem_guard: RwLockReadGuard<'_, Arc<Semaphore>> = sem_holder.read().await;
                Arc::clone(&sem_guard)
            };
            let Ok(_permit) = sem_arc.acquire_owned().await else {
                finalize_async_task(
                    &inner_arc,
                    &notify_arc,
                    &task_id_owned,
                    AsyncSubAgentTaskState::Cancelled,
                    String::new(),
                    ERR_SUBAGENT_CANCELLED.to_string(),
                    started_at.elapsed().as_millis() as u64,
                )
                .await;
                return;
            };
            if cancel_flag.load(Ordering::Acquire) {
                finalize_async_task(
                    &inner_arc,
                    &notify_arc,
                    &task_id_owned,
                    AsyncSubAgentTaskState::Cancelled,
                    String::new(),
                    ERR_SUBAGENT_CANCELLED.to_string(),
                    started_at.elapsed().as_millis() as u64,
                )
                .await;
                return;
            }
            {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner_arc.write().await;
                if let Some(rec) =
                    guard
                        .tasks
                        .iter_mut()
                        .find(|item: &&mut AsyncSubAgentTaskRecord| {
                            item.get_task_id() == &task_id_owned
                        })
                    && !rec.get_state().is_terminal()
                {
                    let _: &mut AsyncSubAgentTaskRecord =
                        rec.set_state(AsyncSubAgentTaskState::Running);
                }
            }
            notify_arc.notify_waiters();
            let flag_for_worker: Arc<AtomicBool> = Arc::clone(&cancel_flag);
            let work_outcome: Result<String, String> = match rt_handle
                .spawn_blocking(move || {
                    catch_unwind(AssertUnwindSafe(|| work_fn(req, flag_for_worker)))
                })
                .await
            {
                Ok(Ok(res)) => res,
                Ok(Err(_)) | Err(_) => Err(ERR_SUBAGENT_PANICKED.to_string()),
            };
            let elapsed_ms: u64 = started_at.elapsed().as_millis() as u64;
            if cancel_flag.load(Ordering::Acquire) {
                finalize_async_task(
                    &inner_arc,
                    &notify_arc,
                    &task_id_owned,
                    AsyncSubAgentTaskState::Cancelled,
                    String::new(),
                    ERR_SUBAGENT_CANCELLED.to_string(),
                    elapsed_ms,
                )
                .await;
                return;
            }
            match work_outcome {
                Ok(output) => {
                    finalize_async_task(
                        &inner_arc,
                        &notify_arc,
                        &task_id_owned,
                        AsyncSubAgentTaskState::Completed,
                        output,
                        String::new(),
                        elapsed_ms,
                    )
                    .await;
                }
                Err(err_msg) => {
                    finalize_async_task(
                        &inner_arc,
                        &notify_arc,
                        &task_id_owned,
                        AsyncSubAgentTaskState::Failed,
                        String::new(),
                        err_msg,
                        elapsed_ms,
                    )
                    .await;
                }
            }
        }));
        initial_record
    }

    /// WebAssembly single-threaded fallback executing `work_fn` inline without OS threads.
    ///
    /// # Arguments
    ///
    /// - `SubAgentDispatchRequest` - Dispatch parameters for the sub-agent task.
    /// - `WorkFn` - Task closure executed inline on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `AsyncSubAgentTaskRecord` - Terminal task record populated inline.
    #[cfg(target_arch = "wasm32")]
    pub fn spawn_async<WorkFn>(
        &self,
        req: SubAgentDispatchRequest,
        work_fn: WorkFn,
    ) -> AsyncSubAgentTaskRecord
    where
        WorkFn: FnOnce(SubAgentDispatchRequest, Arc<AtomicBool>) -> Result<String, String>
            + Send
            + 'static,
    {
        let Self {
            inner,
            state_notify,
            ..
        } = self;
        let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let norm_name: String = SwarmSession::normalize_subagent_name(req.get_agent_name());
        let role: String = if req.get_role().trim().is_empty() {
            DEFAULT_DYNAMIC_ROLE.to_string()
        } else {
            req.get_role().trim().to_string()
        };
        let brief: String = req.get_brief().clone();
        let owner_thread_id: String = req.get_thread_id().clone();
        let parent_thread_id: Option<String> = req.try_get_parent_thread_id().map(str::to_string);
        let child_thread_id: Option<String> = req.try_get_child_thread_id().map(str::to_string);
        let outcome: Result<String, String> = work_fn(req, Arc::clone(&cancel_flag));
        let (state, output, error): (AsyncSubAgentTaskState, String, String) = match outcome {
            Ok(out) => (AsyncSubAgentTaskState::Completed, out, String::new()),
            Err(err) => (AsyncSubAgentTaskState::Failed, String::new(), err),
        };
        let mut record: AsyncSubAgentTaskRecord = AsyncSubAgentTaskRecord::new(
            format!("{ASYNC_TASK_ID_PREFIX}1"),
            norm_name,
            role,
            brief,
            state,
            DEFAULT_SCHEDULER_TS.to_string(),
        );
        let _: &mut AsyncSubAgentTaskRecord = record
            .set_thread_id(owner_thread_id)
            .set_parent_thread_id(parent_thread_id)
            .set_child_thread_id(child_thread_id);
        if let Ok(mut guard) = inner.try_write() {
            let seq: u64 = guard.next_task_seq;
            guard.next_task_seq = seq.saturating_add(1);
            let task_id: String = format!("{ASYNC_TASK_ID_PREFIX}{seq}");
            let stashed: Option<HandoverReport> =
                guard.pending_handovers.remove(&task_id).or_else(|| {
                    guard
                        .pending_handovers
                        .remove(record.get_agent_name().as_str())
                });
            if let Some(ref rep) = stashed {
                apply_handover_to_task_record(&mut record, rep);
            } else if !output.is_empty() {
                let _: &mut AsyncSubAgentTaskRecord =
                    record.set_full_output_markdown(output.clone());
            }
            let _: &mut AsyncSubAgentTaskRecord = record
                .set_task_id(task_id)
                .set_output(output)
                .set_error(error)
                .set_finished_at(DEFAULT_SCHEDULER_TS.to_string());
            guard.tasks.push(record.clone());
            guard.completed_inbox.push_back(record.clone());
            guard.coalesced_buffer.push_back(record.clone());
        }
        state_notify.notify_waiters();
        record
    }

    /// Waits reactively via `tokio::sync::Notify` + `tokio::time::timeout` (zero busy-spin) until target tasks satisfy `mode` (`All` or `Any`) or `timeout_dur` elapses.
    ///
    /// # Arguments
    ///
    /// - `&[String]` - Target task IDs to wait for (empty waits on all tracked tasks).
    /// - `AsyncSubAgentWaitMode` - Barrier condition (`All` or `Any`).
    /// - `Duration` - Maximum wait timeout duration.
    ///
    /// # Returns
    ///
    /// - `AsyncSubAgentWaitResult` - Terminal task records, remaining pending IDs, and timeout flag.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn wait_tasks(
        &self,
        task_ids: &[String],
        mode: AsyncSubAgentWaitMode,
        timeout_dur: Duration,
    ) -> AsyncSubAgentWaitResult {
        let targets: Vec<String> = task_ids.to_vec();
        self.run_blocking(self.wait_tasks_async(targets, mode, timeout_dur))
            .unwrap_or_else(|| AsyncSubAgentWaitResult::new(Vec::new(), task_ids.to_vec(), true))
    }

    /// Async implementation of `wait_tasks` using `RwLock::read().await`, `Notify::notified()`, and `tokio::time::timeout`.
    ///
    /// # Arguments
    ///
    /// - `Vec<String>` - Target task IDs to monitor.
    /// - `AsyncSubAgentWaitMode` - Barrier condition (`All` or `Any`).
    /// - `Duration` - Maximum wait duration.
    ///
    /// # Returns
    ///
    /// - `AsyncSubAgentWaitResult` - Aggregated completion and timeout snapshot.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn wait_tasks_async(
        &self,
        task_ids: Vec<String>,
        mode: AsyncSubAgentWaitMode,
        timeout_dur: Duration,
    ) -> AsyncSubAgentWaitResult {
        let Self {
            inner,
            state_notify,
            ..
        } = self;
        let deadline: Instant = Instant::now() + timeout_dur;
        loop {
            let (completed, pending): (Vec<AsyncSubAgentTaskRecord>, Vec<String>) = {
                let guard: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner> = inner.read().await;
                partition_wait_targets(&guard.tasks, &task_ids)
            };
            let satisfied: bool = match mode {
                AsyncSubAgentWaitMode::All => pending.is_empty(),
                AsyncSubAgentWaitMode::Any => !completed.is_empty() || pending.is_empty(),
            };
            if satisfied {
                return AsyncSubAgentWaitResult::new(completed, pending, false);
            }
            let remaining: Duration = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return AsyncSubAgentWaitResult::new(completed, pending, true);
            }
            let wait_slice: Duration = remaining.min(Duration::from_millis(50));
            let _: bool = timeout(wait_slice, state_notify.notified()).await.is_ok();
        }
    }

    /// WebAssembly non-blocking snapshot implementation of `wait_tasks`.
    ///
    /// # Arguments
    ///
    /// - `&[String]` - Target task IDs to inspect.
    /// - `AsyncSubAgentWaitMode` - Barrier condition (`All` or `Any`).
    /// - `Duration` - Unused timeout duration on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `AsyncSubAgentWaitResult` - Immediate snapshot of completed and pending target tasks.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn wait_tasks(
        &self,
        task_ids: &[String],
        mode: AsyncSubAgentWaitMode,
        _timeout_dur: Duration,
    ) -> AsyncSubAgentWaitResult {
        let Self { inner, .. } = self;
        let (completed, pending): (Vec<AsyncSubAgentTaskRecord>, Vec<String>) =
            match inner.try_read() {
                Ok(guard) => partition_wait_targets(&guard.tasks, task_ids),
                Err(_) => (Vec::new(), task_ids.to_vec()),
            };
        let satisfied: bool = match mode {
            AsyncSubAgentWaitMode::All => pending.is_empty(),
            AsyncSubAgentWaitMode::Any => !completed.is_empty() || pending.is_empty(),
        };
        AsyncSubAgentWaitResult::new(completed, pending, !satisfied)
    }

    /// Non-blocking drain returning every newly finished task record once without duplication.
    ///
    /// # Returns
    ///
    /// - `Vec<AsyncSubAgentTaskRecord>` - Ordered list of completed/failed/cancelled task records since last drain.
    #[must_use]
    pub fn drain_completed_inbox(&self) -> Vec<AsyncSubAgentTaskRecord> {
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                guard.completed_inbox.drain(..).collect()
            })
            .unwrap_or_default()
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner
                .try_write()
                .map(
                    |mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner>| {
                        guard.completed_inbox.drain(..).collect()
                    },
                )
                .unwrap_or_default()
        }
    }

    /// Cooperatively cancels a queued or running async sub-agent task and immediately notifies waiters.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target task identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the task existed and transitioned to `Cancelled`.
    #[must_use]
    pub fn cancel_task(&self, task_id: &str) -> bool {
        let Self {
            inner,
            state_notify,
            ..
        } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let cancelled: bool = self
                .run_blocking(async {
                    let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                        inner.write().await;
                    cancel_task_locked(&mut guard, task_id, current_runtime_timestamp())
                })
                .unwrap_or(false);
            if cancelled {
                state_notify.notify_waiters();
                state_notify.notify_one();
            }
            cancelled
        }
        #[cfg(target_arch = "wasm32")]
        {
            let cancelled: bool = inner
                .try_write()
                .map(
                    |mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner>| {
                        cancel_task_locked(&mut guard, task_id, DEFAULT_SCHEDULER_TS.to_string())
                    },
                )
                .unwrap_or(false);
            if cancelled {
                state_notify.notify_waiters();
                state_notify.notify_one();
            }
            cancelled
        }
    }

    /// Returns a cloned snapshot of all tracked async sub-agent tasks.
    ///
    /// # Returns
    ///
    /// - `Vec<AsyncSubAgentTaskRecord>` - Ordered task records.
    #[must_use]
    pub fn list_tasks(&self) -> Vec<AsyncSubAgentTaskRecord> {
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_blocking(async {
                let guard: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner> = inner.read().await;
                guard.tasks.clone()
            })
            .unwrap_or_default()
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner
                .try_read()
                .map(|guard: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner>| guard.tasks.clone())
                .unwrap_or_default()
        }
    }

    /// Associates a created child conversation thread identifier with an existing scheduled sub-agent task record.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared scheduler reference.
    /// - `&str` - Scheduled sub-agent task identifier.
    /// - `&str` - Child conversation thread identifier created in the sidebar tree.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the matching task record was found and updated.
    pub fn bind_task_child_thread_id(&self, task_id: &str, child_thread_id: &str) -> bool {
        let clean_tid: &str = task_id.trim();
        let clean_child: &str = child_thread_id.trim();
        if clean_tid.is_empty() || clean_child.is_empty() {
            return false;
        }
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                if let Some(task) = guard
                    .tasks
                    .iter_mut()
                    .find(|t: &&mut AsyncSubAgentTaskRecord| t.get_task_id().as_str() == clean_tid)
                {
                    let _: &mut AsyncSubAgentTaskRecord =
                        task.set_child_thread_id(Some(clean_child.to_string()));
                    return true;
                }
                false
            })
            .unwrap_or(false)
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner
                .try_write()
                .map(
                    |mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner>| {
                        if let Some(task) =
                            guard
                                .tasks
                                .iter_mut()
                                .find(|t: &&mut AsyncSubAgentTaskRecord| {
                                    t.get_task_id().as_str() == clean_tid
                                })
                        {
                            let _: &mut AsyncSubAgentTaskRecord =
                                task.set_child_thread_id(Some(clean_child.to_string()));
                            return true;
                        }
                        false
                    },
                )
                .unwrap_or(false)
        }
    }

    /// Spawns a sub-agent task using the registered real LLM + tool [`SubAgentWorkExecutor`] when configured, falling back gracefully only in isolated unit tests without an attached runtime executor.
    ///
    /// # Arguments
    ///
    /// - `SubAgentDispatchRequest` - Dispatch parameters for the sub-agent task.
    ///
    /// # Returns
    ///
    /// - `AsyncSubAgentTaskRecord` - Assigned task record snapshot.
    #[must_use]
    pub fn spawn_configured_async(&self, req: SubAgentDispatchRequest) -> AsyncSubAgentTaskRecord {
        let Self { work_executor, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        let exec_opt: Option<SubAgentWorkExecutor> = self
            .run_blocking(async {
                let guard: RwLockReadGuard<'_, Option<SubAgentWorkExecutor>> =
                    work_executor.read().await;
                guard.clone()
            })
            .flatten();
        #[cfg(target_arch = "wasm32")]
        let exec_opt: Option<SubAgentWorkExecutor> = work_executor
            .try_read()
            .ok()
            .and_then(|g: RwLockReadGuard<'_, Option<SubAgentWorkExecutor>>| g.clone());
        if let Some(exec) = exec_opt {
            return self.spawn_async(
                req,
                move |job: SubAgentDispatchRequest, cancel: Arc<AtomicBool>| exec(job, cancel),
            );
        }
        self.spawn_async(
            req,
            |job: SubAgentDispatchRequest, _cancel: Arc<AtomicBool>| {
                Ok(format!(
                    "@coordinator [done] @{} ({}) processed: {}",
                    job.get_agent_name(),
                    job.get_role(),
                    job.get_brief()
                ))
            },
        )
    }

    /// Spawns an asynchronous task for a Swarm board dispatch request via [`Self::spawn_configured_async`].
    ///
    /// # Arguments
    ///
    /// - `SubAgentDispatchRequest` - Dispatch parameters for the sub-agent task.
    ///
    /// # Returns
    ///
    /// - `AsyncSubAgentTaskRecord` - Assigned task record snapshot.
    #[must_use]
    pub fn spawn_board_task(&self, req: SubAgentDispatchRequest) -> AsyncSubAgentTaskRecord {
        self.spawn_configured_async(req)
    }

    /// Counts non-terminal tasks currently queued, running, or waiting.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of active non-terminal sub-agent tasks.
    #[must_use]
    pub fn active_task_count(&self) -> usize {
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_blocking(async {
                let guard: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner> = inner.read().await;
                guard
                    .tasks
                    .iter()
                    .filter(|task: &&AsyncSubAgentTaskRecord| !task.get_state().is_terminal())
                    .count()
            })
            .unwrap_or(0)
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner
                .try_read()
                .map(|guard: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner>| {
                    guard
                        .tasks
                        .iter()
                        .filter(|task: &&AsyncSubAgentTaskRecord| !task.get_state().is_terminal())
                        .count()
                })
                .unwrap_or(0)
        }
    }

    /// Spawns a resumable asynchronous sub-agent task that releases its concurrency semaphore slot immediately whenever `step_fn` yields [`SubAgentStepOutcome::WaitingForHuman`].
    ///
    /// # Arguments
    ///
    /// - `SubAgentDispatchRequest` - Dispatch parameters for the sub-agent task.
    /// - `StepFn` - Step closure invoked each time the task holds a concurrency slot.
    ///
    /// # Returns
    ///
    /// - `AsyncSubAgentTaskRecord` - Initial `Queued` (or resolved on `wasm32`) task record.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn spawn_resumable_async<StepFn>(
        &self,
        req: SubAgentDispatchRequest,
        step_fn: StepFn,
    ) -> AsyncSubAgentTaskRecord
    where
        StepFn: FnMut(&SubAgentDispatchRequest, &Arc<AtomicBool>) -> SubAgentStepOutcome
            + Send
            + 'static,
    {
        let Self {
            inner,
            state_notify,
            concurrency_sem,
            ..
        } = self;
        let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let norm_name: String = SwarmSession::normalize_subagent_name(req.get_agent_name());
        let role: String = if req.get_role().trim().is_empty() {
            DEFAULT_DYNAMIC_ROLE.to_string()
        } else {
            req.get_role().trim().to_string()
        };
        let created_ts: String = current_runtime_timestamp();
        let owner_thread_id: String = req.get_thread_id().clone();
        let parent_thread_id: Option<String> = req.try_get_parent_thread_id().map(str::to_string);
        let child_thread_id: Option<String> = req.try_get_child_thread_id().map(str::to_string);
        let initial_record: AsyncSubAgentTaskRecord = self
            .run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                let seq: u64 = guard.next_task_seq;
                guard.next_task_seq = seq.saturating_add(1);
                let task_id: String = format!("{ASYNC_TASK_ID_PREFIX}{seq}");
                let mut rec: AsyncSubAgentTaskRecord = AsyncSubAgentTaskRecord::new(
                    task_id.clone(),
                    norm_name.clone(),
                    role.clone(),
                    req.get_brief().clone(),
                    AsyncSubAgentTaskState::Queued,
                    created_ts.clone(),
                );
                let _: &mut AsyncSubAgentTaskRecord = rec
                    .set_thread_id(owner_thread_id.clone())
                    .set_parent_thread_id(parent_thread_id.clone())
                    .set_child_thread_id(child_thread_id.clone());
                guard.tasks.push(rec.clone());
                let _: Option<Arc<AtomicBool>> =
                    guard.cancel_flags.insert(task_id, Arc::clone(&cancel_flag));
                rec
            })
            .unwrap_or_else(|| {
                let mut failed: AsyncSubAgentTaskRecord = AsyncSubAgentTaskRecord::new(
                    format!("{ASYNC_TASK_ID_PREFIX}0"),
                    norm_name.clone(),
                    role.clone(),
                    req.get_brief().clone(),
                    AsyncSubAgentTaskState::Failed,
                    created_ts.clone(),
                );
                let _: &mut AsyncSubAgentTaskRecord = failed
                    .set_thread_id(owner_thread_id)
                    .set_parent_thread_id(parent_thread_id)
                    .set_child_thread_id(child_thread_id)
                    .set_error(ERR_SCHEDULER_RUNTIME_UNAVAILABLE.to_string())
                    .set_finished_at(created_ts);
                failed
            });
        let Some(rt) = shared_subagent_runtime() else {
            return initial_record;
        };
        let task_id_owned: String = initial_record.get_task_id().clone();
        let inner_arc: Arc<RwLock<AsyncSubAgentSchedulerInner>> = Arc::clone(inner);
        let notify_arc: Arc<Notify> = Arc::clone(state_notify);
        let sem_holder: Arc<RwLock<Arc<Semaphore>>> = Arc::clone(concurrency_sem);
        let rt_handle: Handle = rt.handle().clone();
        drop(rt.spawn(async move {
            let started_at: Instant = Instant::now();
            let mut step_fn_opt: Option<StepFn> = Some(step_fn);
            loop {
                if cancel_flag.load(Ordering::Acquire) {
                    finalize_async_task(
                        &inner_arc,
                        &notify_arc,
                        &task_id_owned,
                        AsyncSubAgentTaskState::Cancelled,
                        String::new(),
                        ERR_SUBAGENT_CANCELLED.to_string(),
                        started_at.elapsed().as_millis() as u64,
                    )
                    .await;
                    return;
                }
                let sem_arc: Arc<Semaphore> = {
                    let sem_guard: RwLockReadGuard<'_, Arc<Semaphore>> = sem_holder.read().await;
                    Arc::clone(&sem_guard)
                };
                let Ok(permit) = sem_arc.acquire_owned().await else {
                    finalize_async_task(
                        &inner_arc,
                        &notify_arc,
                        &task_id_owned,
                        AsyncSubAgentTaskState::Cancelled,
                        String::new(),
                        ERR_SUBAGENT_CANCELLED.to_string(),
                        started_at.elapsed().as_millis() as u64,
                    )
                    .await;
                    return;
                };
                if cancel_flag.load(Ordering::Acquire) {
                    drop(permit);
                    finalize_async_task(
                        &inner_arc,
                        &notify_arc,
                        &task_id_owned,
                        AsyncSubAgentTaskState::Cancelled,
                        String::new(),
                        ERR_SUBAGENT_CANCELLED.to_string(),
                        started_at.elapsed().as_millis() as u64,
                    )
                    .await;
                    return;
                }
                {
                    let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                        inner_arc.write().await;
                    let _: Option<String> = guard.waiting_reasons.remove(&task_id_owned);
                    if let Some(rec) =
                        guard
                            .tasks
                            .iter_mut()
                            .find(|item: &&mut AsyncSubAgentTaskRecord| {
                                item.get_task_id() == &task_id_owned
                            })
                        && !rec.get_state().is_terminal()
                    {
                        let _: &mut AsyncSubAgentTaskRecord =
                            rec.set_state(AsyncSubAgentTaskState::Running);
                    }
                }
                notify_arc.notify_waiters();
                let Some(mut worker_fn) = step_fn_opt.take() else {
                    drop(permit);
                    finalize_async_task(
                        &inner_arc,
                        &notify_arc,
                        &task_id_owned,
                        AsyncSubAgentTaskState::Failed,
                        String::new(),
                        ERR_SUBAGENT_PANICKED.to_string(),
                        started_at.elapsed().as_millis() as u64,
                    )
                    .await;
                    return;
                };
                let req_for_step: SubAgentDispatchRequest = req.clone();
                let flag_for_step: Arc<AtomicBool> = Arc::clone(&cancel_flag);
                let (step_outcome, returned_fn): (SubAgentStepOutcome, StepFn) = match rt_handle
                    .spawn_blocking(move || {
                        catch_unwind(AssertUnwindSafe(move || {
                            let outcome: SubAgentStepOutcome =
                                worker_fn(&req_for_step, &flag_for_step);
                            (outcome, worker_fn)
                        }))
                    })
                    .await
                {
                    Ok(Ok(pair)) => pair,
                    Ok(Err(_)) | Err(_) => {
                        drop(permit);
                        finalize_async_task(
                            &inner_arc,
                            &notify_arc,
                            &task_id_owned,
                            AsyncSubAgentTaskState::Failed,
                            String::new(),
                            ERR_SUBAGENT_PANICKED.to_string(),
                            started_at.elapsed().as_millis() as u64,
                        )
                        .await;
                        return;
                    }
                };
                step_fn_opt = Some(returned_fn);
                let elapsed_ms: u64 = started_at.elapsed().as_millis() as u64;
                if cancel_flag.load(Ordering::Acquire) {
                    drop(permit);
                    finalize_async_task(
                        &inner_arc,
                        &notify_arc,
                        &task_id_owned,
                        AsyncSubAgentTaskState::Cancelled,
                        String::new(),
                        ERR_SUBAGENT_CANCELLED.to_string(),
                        elapsed_ms,
                    )
                    .await;
                    return;
                }
                match step_outcome {
                    SubAgentStepOutcome::Done(output) => {
                        drop(permit);
                        finalize_async_task(
                            &inner_arc,
                            &notify_arc,
                            &task_id_owned,
                            AsyncSubAgentTaskState::Completed,
                            output,
                            String::new(),
                            elapsed_ms,
                        )
                        .await;
                        return;
                    }
                    SubAgentStepOutcome::Failed(err_msg) => {
                        drop(permit);
                        finalize_async_task(
                            &inner_arc,
                            &notify_arc,
                            &task_id_owned,
                            AsyncSubAgentTaskState::Failed,
                            String::new(),
                            err_msg,
                            elapsed_ms,
                        )
                        .await;
                        return;
                    }
                    SubAgentStepOutcome::WaitingForHuman(reason) => {
                        let resume_notify: Arc<Notify> = Arc::new(Notify::new());
                        let still_active: bool = {
                            let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                                inner_arc.write().await;
                            let already_cancelled: bool = cancel_flag.load(Ordering::Acquire);
                            if already_cancelled {
                                false
                            } else if let Some(rec) = guard.tasks.iter_mut().find(
                                |item: &&mut AsyncSubAgentTaskRecord| {
                                    item.get_task_id() == &task_id_owned
                                },
                            ) && !rec.get_state().is_terminal()
                            {
                                let _: &mut AsyncSubAgentTaskRecord =
                                    rec.set_state(AsyncSubAgentTaskState::Waiting);
                                let snapshot: AsyncSubAgentTaskRecord = rec.clone();
                                guard.coalesced_buffer.push_back(snapshot);
                                let _: Option<String> =
                                    guard.waiting_reasons.insert(task_id_owned.clone(), reason);
                                let _: Option<Arc<Notify>> = guard
                                    .resume_notifiers
                                    .insert(task_id_owned.clone(), Arc::clone(&resume_notify));
                                true
                            } else {
                                false
                            }
                        };
                        drop(permit);
                        if !still_active {
                            finalize_async_task(
                                &inner_arc,
                                &notify_arc,
                                &task_id_owned,
                                AsyncSubAgentTaskState::Cancelled,
                                String::new(),
                                ERR_SUBAGENT_CANCELLED.to_string(),
                                elapsed_ms,
                            )
                            .await;
                            return;
                        }
                        notify_arc.notify_waiters();
                        notify_arc.notify_one();
                        resume_notify.notified().await;
                    }
                }
            }
        }));
        initial_record
    }

    /// WebAssembly single-step fallback for `spawn_resumable_async`.
    ///
    /// # Arguments
    ///
    /// - `SubAgentDispatchRequest` - Dispatch parameters for the sub-agent task.
    /// - `StepFn` - Step closure invoked inline on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `AsyncSubAgentTaskRecord` - Resulting task record snapshot.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn spawn_resumable_async<StepFn>(
        &self,
        req: SubAgentDispatchRequest,
        mut step_fn: StepFn,
    ) -> AsyncSubAgentTaskRecord
    where
        StepFn: FnMut(&SubAgentDispatchRequest, &Arc<AtomicBool>) -> SubAgentStepOutcome
            + Send
            + 'static,
    {
        let Self {
            inner,
            state_notify,
            ..
        } = self;
        let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let norm_name: String = SwarmSession::normalize_subagent_name(req.get_agent_name());
        let role: String = if req.get_role().trim().is_empty() {
            DEFAULT_DYNAMIC_ROLE.to_string()
        } else {
            req.get_role().trim().to_string()
        };
        let outcome: SubAgentStepOutcome = step_fn(&req, &cancel_flag);
        let (state, output, error, wait_reason): (
            AsyncSubAgentTaskState,
            String,
            String,
            Option<String>,
        ) = match outcome {
            SubAgentStepOutcome::Done(out) => {
                (AsyncSubAgentTaskState::Completed, out, String::new(), None)
            }
            SubAgentStepOutcome::Failed(err) => {
                (AsyncSubAgentTaskState::Failed, String::new(), err, None)
            }
            SubAgentStepOutcome::WaitingForHuman(reason) => (
                AsyncSubAgentTaskState::Waiting,
                String::new(),
                String::new(),
                Some(reason),
            ),
        };
        let mut record: AsyncSubAgentTaskRecord = AsyncSubAgentTaskRecord::new(
            format!("{ASYNC_TASK_ID_PREFIX}1"),
            norm_name,
            role,
            req.get_brief().clone(),
            state,
            DEFAULT_SCHEDULER_TS.to_string(),
        );
        let _: &mut AsyncSubAgentTaskRecord = record
            .set_thread_id(req.get_thread_id().clone())
            .set_parent_thread_id(req.try_get_parent_thread_id().map(str::to_string))
            .set_child_thread_id(req.try_get_child_thread_id().map(str::to_string));
        if let Ok(mut guard) = inner.try_write() {
            let seq: u64 = guard.next_task_seq;
            guard.next_task_seq = seq.saturating_add(1);
            let task_id: String = format!("{ASYNC_TASK_ID_PREFIX}{seq}");
            let _: &mut AsyncSubAgentTaskRecord = record
                .set_task_id(task_id.clone())
                .set_output(output)
                .set_error(error);
            if state.is_terminal() {
                let _: &mut AsyncSubAgentTaskRecord =
                    record.set_finished_at(DEFAULT_SCHEDULER_TS.to_string());
                guard.completed_inbox.push_back(record.clone());
            } else if let Some(reason) = wait_reason {
                let _: Option<String> = guard.waiting_reasons.insert(task_id, reason);
            }
            guard.tasks.push(record.clone());
            guard.coalesced_buffer.push_back(record.clone());
        }
        state_notify.notify_waiters();
        record
    }

    /// Resumes a `Waiting` sub-agent task so it re-queues to acquire a concurrency slot in FIFO order.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target task identifier currently suspended in `Waiting`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the task was waiting and has been signaled to resume.
    #[must_use]
    pub fn resume_waiting_task(&self, task_id: &str) -> bool {
        let Self {
            inner,
            state_notify,
            ..
        } = self;
        #[cfg(not(target_arch = "wasm32"))]
        let notify_opt: Option<Arc<Notify>> = self
            .run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                let is_waiting: bool = guard.tasks.iter().any(|t: &AsyncSubAgentTaskRecord| {
                    t.get_task_id() == task_id && t.get_state() == AsyncSubAgentTaskState::Waiting
                });
                if !is_waiting {
                    return None;
                }
                if let Some(rec) = guard
                    .tasks
                    .iter_mut()
                    .find(|t: &&mut AsyncSubAgentTaskRecord| t.get_task_id() == task_id)
                {
                    let _: &mut AsyncSubAgentTaskRecord =
                        rec.set_state(AsyncSubAgentTaskState::Queued);
                }
                let _: Option<String> = guard.waiting_reasons.remove(task_id);
                guard.resume_notifiers.remove(task_id)
            })
            .flatten();
        #[cfg(target_arch = "wasm32")]
        let notify_opt: Option<Arc<Notify>> = inner.try_write().ok().and_then(
            |mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner>| {
                let is_waiting: bool = guard.tasks.iter().any(|t: &AsyncSubAgentTaskRecord| {
                    t.get_task_id() == task_id && t.get_state() == AsyncSubAgentTaskState::Waiting
                });
                if !is_waiting {
                    return None;
                }
                if let Some(rec) = guard
                    .tasks
                    .iter_mut()
                    .find(|t: &&mut AsyncSubAgentTaskRecord| t.get_task_id() == task_id)
                {
                    let _: &mut AsyncSubAgentTaskRecord =
                        rec.set_state(AsyncSubAgentTaskState::Queued);
                }
                let _: Option<String> = guard.waiting_reasons.remove(task_id);
                Some(
                    guard
                        .resume_notifiers
                        .remove(task_id)
                        .unwrap_or_else(|| Arc::new(Notify::new())),
                )
            },
        );
        if let Some(notify) = notify_opt {
            notify.notify_one();
            notify.notify_waiters();
            state_notify.notify_waiters();
            return true;
        }
        false
    }

    /// Returns the human-readable waiting prompt recorded for a task currently suspended in `Waiting`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target task identifier.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Waiting reason when the task is suspended for human input.
    #[must_use]
    pub fn waiting_reason(&self, task_id: &str) -> Option<String> {
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_blocking(async {
                let guard: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner> = inner.read().await;
                guard.waiting_reasons.get(task_id).cloned()
            })
            .flatten()
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner.try_read().ok().and_then(
                |guard: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner>| {
                    guard.waiting_reasons.get(task_id).cloned()
                },
            )
        }
    }

    /// Returns the number of currently available concurrency semaphore slots (`0` on WebAssembly).
    ///
    /// # Returns
    ///
    /// - `usize` - Free worker execution slots immediately available to run tasks.
    #[must_use]
    pub fn available_slots(&self) -> usize {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                concurrency_sem, ..
            } = self;
            self.run_blocking(async {
                let sem_guard: RwLockReadGuard<'_, Arc<Semaphore>> = concurrency_sem.read().await;
                sem_guard.available_permits()
            })
            .unwrap_or(0)
        }
        #[cfg(target_arch = "wasm32")]
        {
            0
        }
    }

    /// Marks the start of a parent coordinator turn so arriving sub-agent reports buffer until [`Self::end_coordinator_turn`].
    pub fn begin_coordinator_turn(&self) {
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _: Option<()> = self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                guard.in_turn = true;
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Ok(mut guard) = inner.try_write() {
                guard.in_turn = true;
            }
        }
    }

    /// Updates whether the human user is actively typing in the composer so background reports defer until Enter/idle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scheduler handle.
    /// - `bool` - `true` while the user is actively typing; `false` when idle or submitted.
    pub fn set_user_typing(&self, typing: bool) {
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _: Option<()> = self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                guard.user_typing = typing;
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Ok(mut guard) = inner.try_write() {
                guard.user_typing = typing;
            }
        }
    }

    /// Updates whether context compaction is currently running so background events stay parked in the inbox until compaction finishes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scheduler handle.
    /// - `bool` - `true` while compacting; `false` when compaction completes.
    pub fn set_compacting(&self, compacting: bool) {
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _: Option<()> = self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                guard.compacting = compacting;
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Ok(mut guard) = inner.try_write() {
                guard.compacting = compacting;
            }
        }
    }

    /// Re-queues unclosed subagent reports back into the coalesced inbox when a coordinator review turn is interrupted by a new user message.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scheduler handle.
    /// - `Vec<AsyncSubAgentTaskRecord>` - Unclosed reports to preserve for the next verification turn.
    pub fn requeue_interrupted_reports(&self, reports: Vec<AsyncSubAgentTaskRecord>) {
        if reports.is_empty() {
            return;
        }
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _: Option<()> = self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                for rec in reports.into_iter().rev() {
                    guard.coalesced_buffer.push_front(rec);
                }
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Ok(mut guard) = inner.try_write() {
                for rec in reports.into_iter().rev() {
                    guard.coalesced_buffer.push_front(rec);
                }
            }
        }
    }

    /// Classifies a sub-agent task record and optional Step-1 mechanical pre-check into the L0/L1/L2 Outbox interruption tier.
    ///
    /// # Arguments
    ///
    /// - `&AsyncSubAgentTaskRecord` - Sub-agent task record.
    /// - `Option<&DeliveryPreCheckOutcome>` - Optional Step-1 mechanical pre-check verdict.
    ///
    /// # Returns
    ///
    /// - `OutboxDeliveryLevel` - `L0Silent` (rework/running), `L1FeedOnly` (cancelled/routine), or `L2Interrupt` (blocking/verified deliverable).
    #[must_use]
    pub fn classify_outbox_level(
        record: &AsyncSubAgentTaskRecord,
        precheck: Option<&DeliveryPreCheckOutcome>,
    ) -> OutboxDeliveryLevel {
        match record.get_state() {
            AsyncSubAgentTaskState::Queued | AsyncSubAgentTaskState::Running => {
                OutboxDeliveryLevel::L0Silent
            }
            AsyncSubAgentTaskState::Cancelled => OutboxDeliveryLevel::L1FeedOnly,
            AsyncSubAgentTaskState::Waiting
            | AsyncSubAgentTaskState::Failed
            | AsyncSubAgentTaskState::TimedOut => OutboxDeliveryLevel::L2Interrupt,
            AsyncSubAgentTaskState::Completed => match precheck {
                Some(outcome) if !outcome.get_passed() => OutboxDeliveryLevel::L0Silent,
                _ => OutboxDeliveryLevel::L2Interrupt,
            },
        }
    }

    /// Marks the end of a parent coordinator turn and flushes coalesced reports if outside the 60-second rate-limit window.
    ///
    /// # Arguments
    ///
    /// - `u64` - Current Unix epoch timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Vec<AsyncSubAgentTaskRecord>` - Prioritized drained reports, or empty when rate-limited or empty.
    #[must_use]
    pub fn end_coordinator_turn(&self, now_ms: u64) -> Vec<AsyncSubAgentTaskRecord> {
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                guard.in_turn = false;
                try_flush_coalesced_locked(&mut guard, now_ms, false)
            })
            .unwrap_or_default()
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner
                .try_write()
                .map(
                    |mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner>| {
                        guard.in_turn = false;
                        try_flush_coalesced_locked(&mut guard, now_ms, false)
                    },
                )
                .unwrap_or_default()
        }
    }

    /// Attempts to flush buffered coalesced sub-agent reports, sorting `Failed`/`Waiting` ahead of `Completed`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Current Unix epoch timestamp in milliseconds.
    /// - `bool` - When `true`, flushes immediately regardless of `in_turn` or the 60-second sliding-window limit.
    ///
    /// # Returns
    ///
    /// - `Vec<AsyncSubAgentTaskRecord>` - Prioritized drained reports, or empty when deferred.
    #[must_use]
    pub fn try_flush_coalesced_reports(
        &self,
        now_ms: u64,
        force: bool,
    ) -> Vec<AsyncSubAgentTaskRecord> {
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                try_flush_coalesced_locked(&mut guard, now_ms, force)
            })
            .unwrap_or_default()
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner
                .try_write()
                .map(
                    |mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner>| {
                        try_flush_coalesced_locked(&mut guard, now_ms, force)
                    },
                )
                .unwrap_or_default()
        }
    }

    /// Claims a non-overlapping handoff guard key so at most one worker runs a given handoff at a time.
    ///
    /// # Arguments
    ///
    /// - `&str` - Non-empty logical handoff key.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when claimed exclusively; `false` when empty or already held.
    #[must_use]
    pub fn try_acquire_handoff(&self, handoff_key: &str) -> bool {
        let trimmed: &str = handoff_key.trim();
        if trimmed.is_empty() {
            return false;
        }
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                guard.active_handoff_keys.insert(trimmed.to_string())
            })
            .unwrap_or(false)
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner
                .try_write()
                .map(
                    |mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner>| {
                        guard.active_handoff_keys.insert(trimmed.to_string())
                    },
                )
                .unwrap_or(false)
        }
    }

    /// Releases a previously claimed non-overlapping handoff guard key.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical handoff key to release.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the key was actively held and removed.
    #[must_use]
    pub fn release_handoff(&self, handoff_key: &str) -> bool {
        let trimmed: &str = handoff_key.trim();
        if trimmed.is_empty() {
            return false;
        }
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                guard.active_handoff_keys.remove(trimmed)
            })
            .unwrap_or(false)
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner
                .try_write()
                .map(
                    |mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner>| {
                        guard.active_handoff_keys.remove(trimmed)
                    },
                )
                .unwrap_or(false)
        }
    }

    /// Cooperatively cancels `old_task_id` before spawning replacement work `new_req` so superseded tasks never overlap.
    ///
    /// # Arguments
    ///
    /// - `&str` - Task identifier to supersede and cancel.
    /// - `SubAgentDispatchRequest` - Replacement dispatch request.
    /// - `WorkFn` - Replacement worker closure.
    ///
    /// # Returns
    ///
    /// - `AsyncSubAgentTaskRecord` - Newly spawned replacement task record.
    #[must_use]
    pub fn supersede_task<WorkFn>(
        &self,
        old_task_id: &str,
        new_req: SubAgentDispatchRequest,
        work_fn: WorkFn,
    ) -> AsyncSubAgentTaskRecord
    where
        WorkFn: FnOnce(SubAgentDispatchRequest, Arc<AtomicBool>) -> Result<String, String>
            + Send
            + 'static,
    {
        let _: bool = self.cancel_task(old_task_id);
        self.spawn_async(new_req, work_fn)
    }

    /// Increments the active foreground review counter, preventing premature task closure while non-zero.
    ///
    /// # Returns
    ///
    /// - `usize` - Updated count of active foreground reviews.
    #[must_use]
    pub fn begin_foreground_review(&self) -> usize {
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                guard.active_foreground_reviews = guard.active_foreground_reviews.saturating_add(1);
                guard.active_foreground_reviews
            })
            .unwrap_or(0)
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner
                .try_write()
                .map(
                    |mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner>| {
                        guard.active_foreground_reviews =
                            guard.active_foreground_reviews.saturating_add(1);
                        guard.active_foreground_reviews
                    },
                )
                .unwrap_or(0)
        }
    }

    /// Decrements the active foreground review counter using saturating subtraction.
    ///
    /// # Returns
    ///
    /// - `usize` - Updated count of active foreground reviews.
    #[must_use]
    pub fn end_foreground_review(&self) -> usize {
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                guard.active_foreground_reviews = guard.active_foreground_reviews.saturating_sub(1);
                guard.active_foreground_reviews
            })
            .unwrap_or(0)
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner
                .try_write()
                .map(
                    |mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner>| {
                        guard.active_foreground_reviews =
                            guard.active_foreground_reviews.saturating_sub(1);
                        guard.active_foreground_reviews
                    },
                )
                .unwrap_or(0)
        }
    }

    /// Returns `true` when zero foreground reviews are actively running and the owning task may safely close.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `active_foreground_reviews == 0`.
    #[must_use]
    pub fn can_close_task(&self) -> bool {
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_blocking(async {
                let guard: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner> = inner.read().await;
                guard.active_foreground_reviews == 0
            })
            .unwrap_or(true)
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner
                .try_read()
                .map(|guard: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner>| {
                    guard.active_foreground_reviews == 0
                })
                .unwrap_or(true)
        }
    }
}

/// Static associated API wrappers on `AsyncSubAgentScheduler`.
impl AsyncSubAgentScheduler {
    /// Returns the default persistent path (`~/.euv-agent/subagents.json`) for storing sub-agent configurations.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Resolved local JSON configuration file path.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn default_config_path() -> PathBuf {
        default_subagents_config_path()
    }

    /// Returns the relative fallback sub-agent configuration path on WebAssembly targets.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Relative `subagents.json` path.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn default_config_path() -> PathBuf {
        default_subagents_config_path()
    }

    /// Executes a sub-agent strictly scoped to a [`WorkContract`], enforcing territory leases on `blackboard`, role-scoped tool filtering, and returning a bounded [`HandoverReport`].
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Parent runtime engine supplying workspace root and device metadata.
    /// - `&ModelConfigStore` - User-configured custom model provider catalog.
    /// - `&SubAgentProfile` - Target sub-agent profile.
    /// - `&WorkContract` - Scoped work order replacing raw parent chat history.
    /// - `&CoordinationBlackboard` - Shared blackboard enforcing territory leases and verified fact sharing.
    /// - `&AtomicBool` - Cooperative cancellation flag.
    ///
    /// # Returns
    ///
    /// - `Result<HandoverReport, String>` - Compact bounded handover report or execution error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn execute_work_contract(
        parent_engine: &AgentRuntimeEngine,
        model_store: &ModelConfigStore,
        profile: &SubAgentProfile,
        contract: &WorkContract,
        blackboard: &CoordinationBlackboard,
        cancel_flag: &AtomicBool,
    ) -> Result<HandoverReport, String> {
        execute_subagent_work_contract(
            parent_engine,
            model_store,
            profile,
            contract,
            blackboard,
            cancel_flag,
        )
    }

    /// WebAssembly stub returning an unsupported error for native coordinated sub-agent work-contract execution.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Unused parent runtime engine on WebAssembly.
    /// - `&ModelConfigStore` - Unused model store on WebAssembly.
    /// - `&SubAgentProfile` - Unused sub-agent profile on WebAssembly.
    /// - `&WorkContract` - Unused scoped work contract on WebAssembly.
    /// - `&CoordinationBlackboard` - Unused shared blackboard on WebAssembly.
    /// - `&AtomicBool` - Unused cancellation flag on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<HandoverReport, String>` - Always returns `Err(ERR_SUBAGENT_WASM_UNSUPPORTED)`.
    #[cfg(target_arch = "wasm32")]
    pub fn execute_work_contract(
        _parent_engine: &AgentRuntimeEngine,
        _model_store: &ModelConfigStore,
        _profile: &SubAgentProfile,
        _contract: &WorkContract,
        _blackboard: &CoordinationBlackboard,
        _cancel_flag: &AtomicBool,
    ) -> Result<HandoverReport, String> {
        execute_subagent_work_contract(
            _parent_engine,
            _model_store,
            _profile,
            _contract,
            _blackboard,
            _cancel_flag,
        )
    }

    /// Executes a sub-agent scoped to a [`WorkContract`], optionally sharing the parent's committed [`FrozenPromptSnapshot`] for byte-identical `tools` and `system` prefix reuse with execution-time gating.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Parent runtime engine supplying workspace root and device metadata.
    /// - `&ModelConfigStore` - User-configured custom model provider catalog.
    /// - `&SubAgentProfile` - Target sub-agent profile.
    /// - `&WorkContract` - Scoped work order replacing raw parent chat history.
    /// - `&CoordinationBlackboard` - Shared blackboard enforcing territory leases and verified fact sharing.
    /// - `Option<&FrozenPromptSnapshot>` - Optional parent committed prompt snapshot shared for KV-cache prefix reuse.
    /// - `&AtomicBool` - Cooperative cancellation flag.
    ///
    /// # Returns
    ///
    /// - `Result<HandoverReport, String>` - Compact bounded handover report or execution error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn execute_work_contract_with_snapshot(
        parent_engine: &AgentRuntimeEngine,
        model_store: &ModelConfigStore,
        profile: &SubAgentProfile,
        contract: &WorkContract,
        blackboard: &CoordinationBlackboard,
        parent_snapshot: Option<&FrozenPromptSnapshot>,
        cancel_flag: &AtomicBool,
    ) -> Result<HandoverReport, String> {
        execute_subagent_work_contract_with_snapshot(
            parent_engine,
            model_store,
            profile,
            contract,
            blackboard,
            parent_snapshot,
            cancel_flag,
        )
    }

    /// WebAssembly stub returning an unsupported error for snapshot-sharing sub-agent work-contract execution.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Unused parent runtime engine on WebAssembly.
    /// - `&ModelConfigStore` - Unused model store on WebAssembly.
    /// - `&SubAgentProfile` - Unused sub-agent profile on WebAssembly.
    /// - `&WorkContract` - Unused scoped work contract on WebAssembly.
    /// - `&CoordinationBlackboard` - Unused shared blackboard on WebAssembly.
    /// - `Option<&FrozenPromptSnapshot>` - Unused optional parent prompt snapshot on WebAssembly.
    /// - `&AtomicBool` - Unused cancellation flag on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<HandoverReport, String>` - Always returns `Err(ERR_SUBAGENT_WASM_UNSUPPORTED)`.
    #[cfg(target_arch = "wasm32")]
    pub fn execute_work_contract_with_snapshot(
        _parent_engine: &AgentRuntimeEngine,
        _model_store: &ModelConfigStore,
        _profile: &SubAgentProfile,
        _contract: &WorkContract,
        _blackboard: &CoordinationBlackboard,
        _parent_snapshot: Option<&FrozenPromptSnapshot>,
        _cancel_flag: &AtomicBool,
    ) -> Result<HandoverReport, String> {
        execute_subagent_work_contract_with_snapshot(
            _parent_engine,
            _model_store,
            _profile,
            _contract,
            _blackboard,
            _parent_snapshot,
            _cancel_flag,
        )
    }

    /// Executes a sub-agent scoped to a [`WorkContract`], streaming live child [`LlmStreamEvent`] updates into `on_event` while inheriting parent permission and sandbox posture.
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Parent runtime engine supplying workspace root and device metadata.
    /// - `&ModelConfigStore` - User-configured custom model provider catalog.
    /// - `&SubAgentProfile` - Target sub-agent profile.
    /// - `&WorkContract` - Scoped work order replacing raw parent chat history.
    /// - `&CoordinationBlackboard` - Shared blackboard enforcing territory leases and verified fact sharing.
    /// - `SubAgentExecutionControl<'_>` - Optional parent committed prompt snapshot and cooperative cancellation flag.
    /// - `EventFn` - Live streaming event callback receiving incremental text, reasoning, tool calls, and dynamic UI events.
    ///
    /// # Returns
    ///
    /// - `Result<HandoverReport, String>` - Handover report carrying compact summary plus full untruncated child session details.
    pub fn execute_work_contract_with_events<EventFn>(
        parent_engine: &AgentRuntimeEngine,
        model_store: &ModelConfigStore,
        profile: &SubAgentProfile,
        contract: &WorkContract,
        blackboard: &CoordinationBlackboard,
        control: SubAgentExecutionControl<'_>,
        on_event: EventFn,
    ) -> Result<HandoverReport, String>
    where
        EventFn: FnMut(LlmStreamEvent),
    {
        execute_subagent_work_contract_with_events(
            parent_engine,
            model_store,
            profile,
            contract,
            blackboard,
            control,
            on_event,
        )
    }

    /// Executes a sub-agent scoped to a [`WorkContract`], streaming all live child [`LlmStreamEvent`] updates directly into this scheduler's live queue/listener and recording full handover details onto the matching [`AsyncSubAgentTaskRecord`].
    ///
    /// # Arguments
    ///
    /// - `&AgentRuntimeEngine` - Parent runtime engine supplying workspace root and device metadata.
    /// - `&ModelConfigStore` - User-configured custom model provider catalog.
    /// - `&SubAgentProfile` - Target sub-agent profile.
    /// - `&WorkContract` - Scoped work order replacing raw parent chat history.
    /// - `&CoordinationBlackboard` - Shared blackboard enforcing territory leases and verified fact sharing.
    /// - `SubAgentExecutionControl<'_>` - Optional parent committed prompt snapshot and cooperative cancellation flag.
    ///
    /// # Returns
    ///
    /// - `Result<HandoverReport, String>` - Handover report carrying compact summary plus full untruncated child session details.
    pub fn execute_work_contract_streaming(
        &self,
        parent_engine: &AgentRuntimeEngine,
        model_store: &ModelConfigStore,
        profile: &SubAgentProfile,
        contract: &WorkContract,
        blackboard: &CoordinationBlackboard,
        control: SubAgentExecutionControl<'_>,
    ) -> Result<HandoverReport, String> {
        let route_key: String = if contract.get_task_id().trim().is_empty() {
            contract.get_agent_name().clone()
        } else {
            contract.get_task_id().clone()
        };
        let report: HandoverReport = execute_subagent_work_contract_with_events(
            parent_engine,
            model_store,
            profile,
            contract,
            blackboard,
            control,
            |ev: LlmStreamEvent| {
                self.emit_live_event(&route_key, ev);
            },
        )?;
        self.record_task_handover(&route_key, &report);
        if contract.get_agent_name() != &route_key {
            self.record_task_handover(contract.get_agent_name(), &report);
        }
        Ok(report)
    }

    /// Resolves a sub-agent [`SandboxEngine`] inheriting parent `PermissionMode` (including `Yolo`) and optional `SandboxEngine` policy.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Workspace root directory path.
    /// - `PermissionMode` - Inherited parent permission posture.
    /// - `Option<&SandboxEngine>` - Optional parent sandbox engine to inherit.
    /// - `bool` - Whether read-only enforcement is required.
    ///
    /// # Returns
    ///
    /// - `SandboxEngine` - Effective child sandbox engine.
    #[must_use]
    pub fn resolve_sandbox_engine(
        base_root: &Path,
        parent_mode: PermissionMode,
        parent_sandbox: Option<&SandboxEngine>,
        read_only: bool,
    ) -> SandboxEngine {
        resolve_subagent_sandbox_engine(base_root, parent_mode, parent_sandbox, read_only)
    }

    /// Builds a bounded [`HandoverReport`] from a completed child [`LlmAgentTurnResult`], preserving `4_000`-token (`800+800` head/tail) parent handover truncation while retaining 100% untruncated child Markdown, tool calls, reasoning, dynamic UI blocks, approvals, model identity, and token counters.
    ///
    /// # Arguments
    ///
    /// - `&WorkContract` - Originating scoped work contract.
    /// - `&LlmAgentTurnResult` - Completed child LLM turn result carrying markdown and usage counters.
    /// - `Option<String>` - Optional persisted full-transcript pointer.
    ///
    /// # Returns
    ///
    /// - `HandoverReport` - Handover report with compact parent summary plus full child session details and telemetry.
    #[must_use]
    pub fn build_handover_from_turn_result(
        contract: &WorkContract,
        outcome: &LlmAgentTurnResult,
        transcript_ref: Option<String>,
    ) -> HandoverReport {
        let mut report: HandoverReport = HandoverReport::from_raw_output_bounded(
            contract.get_task_id(),
            contract.get_agent_name(),
            outcome.get_assistant_markdown(),
            transcript_ref,
        );
        let cache_read_u32: u32 =
            u32::try_from(outcome.get_cache_read_tokens()).unwrap_or(u32::MAX);
        let _: &mut HandoverReport = report
            .set_input_tokens(u64::from(outcome.get_prompt_tokens()))
            .set_cached_tokens(outcome.get_cache_read_tokens())
            .set_output_tokens(u64::from(outcome.get_completion_tokens()))
            .set_request_count(outcome.get_model_request_count())
            .set_retry_count(outcome.get_retry_count())
            .set_duration_ms(outcome.get_elapsed_ms())
            .set_full_output_markdown(outcome.get_assistant_markdown().clone())
            .set_call_records(outcome.get_call_records().clone())
            .set_reasoning_content(outcome.get_reasoning_content().clone())
            .set_dynamic_blocks(outcome.get_dynamic_blocks().clone())
            .set_pending_approvals(outcome.get_pending_approvals().clone())
            .set_model_id(outcome.get_model_id().clone())
            .set_prompt_tokens(outcome.get_prompt_tokens())
            .set_completion_tokens(outcome.get_completion_tokens())
            .set_cache_read_tokens(cache_read_u32);
        if !outcome.get_pending_approvals().is_empty() {
            let mut risks: Vec<String> = report.get_open_risks().clone();
            for apr in outcome.get_pending_approvals().iter() {
                risks.push(format!(
                    "{}: {}",
                    apr.get_command_or_path(),
                    apr.get_reason()
                ));
            }
            let _: &mut HandoverReport = report
                .set_status(HandoverStatus::Blocked)
                .set_open_risks(risks);
            if report.get_summary().trim().is_empty() {
                let _: &mut HandoverReport =
                    report.set_summary(HANDOVER_APPROVAL_BLOCKED_PREFIX.to_string());
            }
        }
        report
    }

    /// Resolves the non-hanging effective [`PermissionMode`] for a background sub-agent execution engine.
    ///
    /// # Arguments
    ///
    /// - `PermissionMode` - Inherited parent thread or engine permission mode.
    /// - `AgentCoordinationRole` - Assigned coordination role for the work contract.
    /// - `bool` - Whether the sub-agent profile enforces read-only execution.
    ///
    /// # Returns
    ///
    /// - `PermissionMode` - Effective permission mode preventing background approval stalls.
    #[must_use]
    pub fn resolve_effective_permission_mode(
        parent_mode: PermissionMode,
        role: AgentCoordinationRole,
        read_only: bool,
    ) -> PermissionMode {
        resolve_subagent_effective_permission_mode(parent_mode, role, read_only)
    }

    /// Deduplicates and records verified findings from `report` into `blackboard`, returning newly recorded count and conflict warnings without altering `report`.
    ///
    /// # Arguments
    ///
    /// - `&CoordinationBlackboard` - Shared thread blackboard receiving newly verified findings.
    /// - `&HandoverReport` - Completed sub-agent handover report supplying verified evidence or summary text.
    ///
    /// # Returns
    ///
    /// - `(usize, Vec<String>)` - Count of newly recorded findings and any conflict warnings detected against grounded facts.
    #[must_use]
    pub fn record_handover_findings(
        blackboard: &CoordinationBlackboard,
        report: &HandoverReport,
    ) -> (usize, Vec<String>) {
        record_handover_findings_to_blackboard(blackboard, report)
    }

    /// Loads persisted sub-agent configurations from `path`, returning a clean empty store when absent or invalid.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Path to `subagents.json`.
    ///
    /// # Returns
    ///
    /// - `SubAgentConfigStore` - Sanitized loaded sub-agent store or clean default store.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn load_config_store(path: &Path) -> SubAgentConfigStore {
        load_subagent_config_store(path)
    }

    /// Returns an empty sub-agent configuration store stub on WebAssembly targets.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Ignored path on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `SubAgentConfigStore` - Clean empty sub-agent store.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn load_config_store(path: &Path) -> SubAgentConfigStore {
        load_subagent_config_store(path)
    }

    /// Parses fenced ```` ```subagent ```` and ```` ```agent-spawn ```` JSON blocks emitted directly inside AI Markdown output so models can dynamically define, spawn, batch-dispatch, and wait on sub-agents even without native tool-calling.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw Markdown output emitted by an assistant turn.
    ///
    /// # Returns
    ///
    /// - `Vec<AiSubAgentDirective>` - Validated sub-agent directives in order of appearance.
    #[must_use]
    pub fn parse_ai_directives(markdown: &str) -> Vec<AiSubAgentDirective> {
        parse_ai_subagent_directives(markdown)
    }

    /// Atomically persists a sanitized [`SubAgentConfigStore`] to `path`, creating parent directories as needed.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Destination `subagents.json` file path.
    /// - `&SubAgentConfigStore` - Sub-agent configuration store to persist.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on durable write or filesystem error diagnostic.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_config_store(path: &Path, store: &SubAgentConfigStore) -> Result<(), String> {
        save_subagent_config_store(path, store)
    }

    /// No-op sub-agent configuration persistence stub on WebAssembly targets.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Ignored destination path on WebAssembly.
    /// - `&SubAgentConfigStore` - Ignored sub-agent store on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Always `Ok(())` on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    pub fn save_config_store(path: &Path, store: &SubAgentConfigStore) -> Result<(), String> {
        save_subagent_config_store(path, store)
    }
}

/// Weak profile lookup operations for [`SubAgentProfileLookup`].
impl SubAgentProfileLookup {
    /// Looks up a registered [`SubAgentProfile`] by `id` or `name`, returning `None` once the owning scheduler has been dropped.
    ///
    /// # Arguments
    ///
    /// - `&str` - Profile identifier or roster name.
    ///
    /// # Returns
    ///
    /// - `Option<SubAgentProfile>` - Cloned matching profile while the scheduler is still alive.
    #[must_use]
    pub fn find_profile(&self, id_or_name: &str) -> Option<SubAgentProfile> {
        let Self { inner } = self;
        let strong: Arc<RwLock<AsyncSubAgentSchedulerInner>> = inner.upgrade()?;
        find_profile_in_inner(&strong, id_or_name)
    }
}

/// Guardrail enforcement helpers for [`SubAgentContractGuard`].
impl SubAgentContractGuard {
    /// Derives a [`SubAgentContractGuard`] from a scoped [`WorkContract`] and [`SubAgentProfile`], inheriting `contract.max_tool_rounds` (or `SUBAGENT_DEFAULT_MAX_TOOL_STEPS`) for unpinned/default profiles while honoring any explicit smaller positive per-profile override, and clamping delegation depth to at least `1`.
    ///
    /// # Arguments
    ///
    /// - `&WorkContract` - Scoped work order for the sub-agent worker.
    /// - `&SubAgentProfile` - Target sub-agent profile supplying optional `allowed_tools` and `max_tool_steps`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized runtime guardrail ready for execution.
    #[must_use]
    pub fn from_contract_and_profile(contract: &WorkContract, profile: &SubAgentProfile) -> Self {
        let allowed_tools: Vec<String> = profile
            .get_allowed_tools()
            .iter()
            .map(|t: &String| t.trim().to_ascii_lowercase())
            .filter(|t: &String| !t.is_empty())
            .collect();
        let contract_rounds: usize = contract.get_max_tool_rounds();
        let profile_steps: usize = profile.get_max_tool_steps();
        let max_tool_rounds: usize = match (contract_rounds, profile_steps) {
            (0, 0) => SUBAGENT_DEFAULT_MAX_TOOL_STEPS,
            (0, p) => p,
            (c, 0) => c,
            (c, p) if p == SUBAGENT_DEFAULT_MAX_TOOL_STEPS => c,
            (c, p) => c.min(p),
        };
        let depth: u8 = contract.get_depth().max(1);
        Self::new(
            allowed_tools,
            max_tool_rounds,
            contract.get_token_budget(),
            depth,
        )
    }

    /// Exports these guardrails as a [`SubAgentTurnLimits`] snapshot for `run_agent_turn_streaming_with_limits`.
    ///
    /// # Returns
    ///
    /// - `SubAgentTurnLimits` - Enforcement parameters passed into the LLM turn loop.
    #[must_use]
    pub fn limits(&self) -> SubAgentTurnLimits {
        SubAgentTurnLimits::new(
            self.get_allowed_tools().clone(),
            self.get_max_tool_rounds(),
            self.get_token_budget(),
            self.get_depth(),
        )
    }

    /// Returns `true` when this guard operates at root depth (`0`) and may spawn nested sub-agents.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only when `depth == 0`.
    #[must_use]
    pub fn can_spawn_child(&self) -> bool {
        self.get_depth() == 0
    }

    /// Validates whether `tool_name` is permitted by `allowed_tools` (empty allowlist permits all role-approved tools).
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate tool identifier.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when allowed or a denial diagnostic.
    pub fn check_tool_call(&self, tool_name: &str) -> Result<(), String> {
        if self.get_allowed_tools().is_empty() {
            return Ok(());
        }
        let norm: String = tool_name.trim().to_ascii_lowercase();
        if self
            .get_allowed_tools()
            .iter()
            .any(|allowed: &String| allowed == &norm)
        {
            return Ok(());
        }
        Err(format!("{ERR_SUBAGENT_TOOL_NOT_ALLOWED}: {tool_name}"))
    }

    /// Records one completed tool round and `tokens_delta` consumed, failing when `max_tool_rounds` or `token_budget` is exceeded.
    ///
    /// # Arguments
    ///
    /// - `u64` - Additional prompt and completion tokens consumed during this round.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` while within budgets, or an enforcement error diagnostic.
    pub fn record_round_and_tokens(&mut self, tokens_delta: u64) -> Result<(), String> {
        let next_rounds: usize = self.get_rounds_used().saturating_add(1);
        let next_tokens: u64 = self.get_tokens_used().saturating_add(tokens_delta);
        let _: &mut Self = self
            .set_rounds_used(next_rounds)
            .set_tokens_used(next_tokens);
        let max_rounds: usize = self.get_max_tool_rounds();
        if max_rounds > 0 && next_rounds > max_rounds {
            return Err(ERR_SUBAGENT_MAX_ROUNDS_EXCEEDED.to_string());
        }
        let budget: u32 = self.get_token_budget();
        if budget > 0 && next_tokens > u64::from(budget) {
            return Err(ERR_SUBAGENT_TOKEN_BUDGET_EXCEEDED.to_string());
        }
        Ok(())
    }
}

/// Static handover ingestion and deduplication helpers on [`SwarmRunner`].
impl SwarmRunner {
    /// Deduplicates and records verified findings from `report` into `blackboard`, returning newly recorded count and conflict warnings without altering `report`.
    ///
    /// # Arguments
    ///
    /// - `&CoordinationBlackboard` - Shared thread blackboard receiving newly verified findings.
    /// - `&HandoverReport` - Completed sub-agent handover report supplying verified evidence or summary text.
    ///
    /// # Returns
    ///
    /// - `(usize, Vec<String>)` - Count of newly recorded findings and any conflict warnings detected against grounded facts.
    #[must_use]
    pub fn record_handover_findings(
        blackboard: &CoordinationBlackboard,
        report: &HandoverReport,
    ) -> (usize, Vec<String>) {
        record_handover_findings_to_blackboard(blackboard, report)
    }

    /// Spawns a Swarm roster member directly from a configured [`SubAgentProfile`] while inheriting `parent_mode` and `parent_sandbox`.
    ///
    /// # Arguments
    ///
    /// - `&mut SwarmSession` - Mutable target swarm session.
    /// - `&SubAgentProfile` - Configured sub-agent profile.
    /// - `&str` - Assignment brief posted publicly to the board.
    /// - `&Path` - Coordinator workspace root directory.
    /// - `&str` - Requesting roster actor (`coordinator` or delegating worker).
    /// - `&str` - Formatted creation timestamp.
    /// - `SubAgentSandboxContext<'_>` - Inherited parent permission posture and optional parent sandbox engine.
    ///
    /// # Returns
    ///
    /// - `Result<SwarmMember, String>` - Newly spawned roster member or validation error.
    pub fn spawn_member_from_profile_with_sandbox(
        session: &mut SwarmSession,
        profile: &SubAgentProfile,
        brief: &str,
        base_root: &Path,
        requested_by: &str,
        timestamp: &str,
        sandbox_context: SubAgentSandboxContext<'_>,
    ) -> Result<SwarmMember, String> {
        spawn_member_from_profile_with_sandbox(
            session,
            profile,
            brief,
            base_root,
            requested_by,
            timestamp,
            sandbox_context,
        )
    }
}
