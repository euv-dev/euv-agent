use super::*;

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
        #[cfg(not(target_arch = "wasm32"))]
        let runtime: Option<Arc<Runtime>> = Builder::new_multi_thread()
            .worker_threads(SCHEDULER_WORKER_THREADS)
            .thread_name(SCHEDULER_THREAD_NAME)
            .enable_all()
            .build()
            .ok()
            .map(Arc::new);
        Self {
            inner: Arc::new(RwLock::new(inner_state)),
            state_notify: Arc::new(Notify::new()),
            #[cfg(not(target_arch = "wasm32"))]
            concurrency_sem: Arc::new(Semaphore::new(max_conc)),
            #[cfg(not(target_arch = "wasm32"))]
            runtime,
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
        let Self { runtime, .. } = self;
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
        let Self { inner, .. } = self;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _: Option<()> = self.run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                guard.store = clean;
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
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_blocking(async {
                let guard: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner> = inner.read().await;
                guard.store.find_profile(id_or_name).cloned()
            })
            .flatten()
        }
        #[cfg(target_arch = "wasm32")]
        {
            inner.try_read().ok().and_then(
                |guard: RwLockReadGuard<'_, AsyncSubAgentSchedulerInner>| {
                    guard.store.find_profile(id_or_name).cloned()
                },
            )
        }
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
            runtime,
        } = self;
        let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let norm_name: String = normalize_subagent_name(req.get_agent_name());
        let role: String = if req.get_role().trim().is_empty() {
            DEFAULT_DYNAMIC_ROLE.to_string()
        } else {
            req.get_role().trim().to_string()
        };
        let created_ts: String = current_runtime_timestamp();
        let initial_record: AsyncSubAgentTaskRecord = self
            .run_blocking(async {
                let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> =
                    inner.write().await;
                let seq: u64 = guard.next_task_seq;
                guard.next_task_seq = seq.saturating_add(1);
                let task_id: String = format!("{ASYNC_TASK_ID_PREFIX}{seq}");
                let rec: AsyncSubAgentTaskRecord = AsyncSubAgentTaskRecord::new(
                    task_id.clone(),
                    norm_name.clone(),
                    role.clone(),
                    req.get_brief().clone(),
                    AsyncSubAgentTaskState::Queued,
                    created_ts.clone(),
                );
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
                    .set_error(ERR_SCHEDULER_RUNTIME_UNAVAILABLE.to_string())
                    .set_finished_at(created_ts);
                failed
            });
        let Some(rt) = runtime.as_ref() else {
            return initial_record;
        };
        let task_id_owned: String = initial_record.get_task_id().clone();
        let inner_arc: Arc<RwLock<AsyncSubAgentSchedulerInner>> = Arc::clone(inner);
        let notify_arc: Arc<Notify> = Arc::clone(state_notify);
        let sem_arc: Arc<Semaphore> = Arc::clone(concurrency_sem);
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
        let norm_name: String = normalize_subagent_name(req.get_agent_name());
        let role: String = if req.get_role().trim().is_empty() {
            DEFAULT_DYNAMIC_ROLE.to_string()
        } else {
            req.get_role().trim().to_string()
        };
        let brief: String = req.get_brief().clone();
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

    /// Spawns a lightweight asynchronous task that processes a board dispatch request without requiring callers to supply a custom closure or `AtomicBool` import.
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
