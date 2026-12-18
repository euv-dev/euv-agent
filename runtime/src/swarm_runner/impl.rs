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
            tasks: Vec::new(),
            cancel_flags: HashMap::new(),
            completed_inbox: VecDeque::new(),
            next_task_seq: 1,
        };
        Self {
            inner: Arc::new(RwLock::new(inner_state)),
            state_notify: Arc::new(Notify::new()),
            work_executor: Arc::new(RwLock::new(None)),
            #[cfg(not(target_arch = "wasm32"))]
            concurrency_sem: Arc::new(RwLock::new(Arc::new(Semaphore::new(max_conc)))),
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
                let _: &mut AsyncSubAgentTaskRecord = rec.set_thread_id(owner_thread_id.clone());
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
        let _: &mut AsyncSubAgentTaskRecord = record.set_thread_id(owner_thread_id);
        if let Ok(mut guard) = inner.try_write() {
            let seq: u64 = guard.next_task_seq;
            guard.next_task_seq = seq.saturating_add(1);
            let _: &mut AsyncSubAgentTaskRecord = record
                .set_task_id(format!("{ASYNC_TASK_ID_PREFIX}{seq}"))
                .set_output(output)
                .set_error(error)
                .set_finished_at(DEFAULT_SCHEDULER_TS.to_string());
            guard.tasks.push(record.clone());
            guard.completed_inbox.push_back(record.clone());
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
