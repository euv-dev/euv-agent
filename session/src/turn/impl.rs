use super::*;

/// Safe optional field readers for [`TurnDispatchRequest`].
impl TurnDispatchRequest {
    /// Returns the optional custom user system persona slice.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Optional persona text.
    #[must_use]
    pub fn try_get_custom_system_persona(&self) -> Option<&str> {
        let Self {
            custom_system_persona,
            ..
        } = self;
        custom_system_persona.as_deref()
    }

    /// Returns the optional frozen prompt snapshot reference.
    ///
    /// # Returns
    ///
    /// - `Option<&FrozenPromptSnapshot>` - Optional frozen prompt snapshot.
    #[must_use]
    pub fn try_get_prompt_snapshot(&self) -> Option<&FrozenPromptSnapshot> {
        let Self {
            prompt_snapshot, ..
        } = self;
        prompt_snapshot.as_ref()
    }

    /// Returns the optional paired remote PC profile reference.
    ///
    /// # Returns
    ///
    /// - `Option<&PairedPcProfile>` - Paired remote PC profile when targeting a remote host.
    #[must_use]
    pub fn try_get_remote_peer(&self) -> Option<&PairedPcProfile> {
        let Self { remote_peer, .. } = self;
        remote_peer.as_ref()
    }
}

/// Safe optional field reader for [`TurnLiveProgress`].
impl TurnLiveProgress {
    /// Returns the optional paired remote PC identifier executing this turn.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Remote PC identifier slice when remote.
    #[must_use]
    pub fn try_get_remote_pc_id(&self) -> Option<&str> {
        let Self { remote_pc_id, .. } = self;
        remote_pc_id.as_deref()
    }
}

/// Metadata readers on [`ActiveSessionRun`].
#[cfg(not(target_arch = "wasm32"))]
impl ActiveSessionRun {
    /// Returns the owning conversation thread identifier for this active run.
    ///
    /// # Returns
    ///
    /// - `&str` - Owning thread identifier.
    #[must_use]
    pub fn thread_id(&self) -> &str {
        let Self { thread_id, .. } = self;
        thread_id.as_str()
    }

    /// Returns the monotonic run generation allocated when this turn started.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonic generation number.
    #[must_use]
    pub fn generation(&self) -> u64 {
        let Self { generation, .. } = self;
        *generation
    }
}

/// Local and remote turn spawning, non-blocking SSE event polling, cancellation, and retry-history assembly on [`TurnOrchestrator`].
impl TurnOrchestrator {
    /// Creates an empty [`TurnOrchestrator`] with no active runs or checkpoints.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized turn orchestrator.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Allocates and records the next monotonic generation counter for `thread_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `u64` - Newly allocated generation number.
    fn next_generation(&mut self, thread_id: &str) -> u64 {
        let Self {
            generation_counters,
            ..
        } = self;
        let next: u64 = generation_counters
            .get(thread_id)
            .copied()
            .unwrap_or(0)
            .saturating_add(1);
        let _: Option<u64> = generation_counters.insert(thread_id.to_string(), next);
        next
    }

    /// Returns `true` when `thread_id` currently has an active background streaming turn in flight.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while a turn is running for `thread_id`.
    #[must_use]
    pub fn is_thread_running(&self, thread_id: &str) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { active_runs, .. } = self;
            active_runs.contains_key(thread_id)
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: &str = thread_id;
            false
        }
    }

    /// Returns the list of conversation thread identifiers currently executing active turns.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Active thread IDs.
    #[must_use]
    pub fn running_thread_ids(&self) -> Vec<String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { active_runs, .. } = self;
            active_runs.keys().cloned().collect()
        }
        #[cfg(target_arch = "wasm32")]
        {
            Vec::new()
        }
    }

    /// Spawns a local multi-turn streaming agent execution on a worker thread with effective sandbox, permission posture, workspace root, progressive context, MCP/skills, plugin tools, and cooperative cancellation.
    ///
    /// # Arguments
    ///
    /// - `TurnDispatchRequest` - Fully resolved local turn dispatch request.
    /// - `AgentRuntimeEngine` - Active runtime engine executing tools.
    /// - `Arc<RwLock<PluginRegistry>>` - Shared microkernel plugin registry.
    /// - `CoordinationBlackboard` - Shared thread coordination blackboard.
    /// - `&UserPreferences` - Persisted user preferences driving effective sandbox policy.
    ///
    /// # Returns
    ///
    /// - `Result<u64, String>` - Allocated run generation on success or platform/validation error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn spawn_local_turn(
        &mut self,
        req: TurnDispatchRequest,
        engine: AgentRuntimeEngine,
        plugin_registry: Arc<RwLock<PluginRegistry>>,
        blackboard: CoordinationBlackboard,
        prefs: &UserPreferences,
    ) -> Result<u64, String> {
        let tid: String = req.get_thread_id().clone();
        let _: bool = self.cancel_turn(&tid, None);
        let generation: u64 = self.next_generation(&tid);
        let ws_root: PathBuf = req.get_workspace_root().clone();
        engine.set_workspace_root(ws_root.clone());
        let _: AgentRpcResponse = engine.dispatch_rpc(AgentRpcRequest::SetPermissionMode {
            mode: req.get_permission_mode(),
        });
        let base_sb: SandboxPolicy = engine.sandbox_engine().policy();
        let eff_sb: SandboxPolicy = SessionWorkspaceServices::effective_sandbox_policy(
            &ws_root,
            req.get_permission_mode(),
            prefs,
            &base_sb,
        );
        engine.set_sandbox_policy(eff_sb);
        let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let cancel_bg: Arc<AtomicBool> = Arc::clone(&cancel_flag);
        let (tx, rx): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
        let model_id: String = req.get_profile().get_model_id().clone();
        let provider_name: String = if req.get_profile().get_name().trim().is_empty() {
            TURN_FALLBACK_PROVIDER_NAME.to_string()
        } else {
            req.get_profile().get_name().clone()
        };
        let _: JoinHandle<()> = spawn(move || {
            let active_tools: Vec<PluginToolSpec> = AgentSafeSync::rwlock_read(&plugin_registry)
                .active_tools()
                .into_iter()
                .map(|(_, spec): (String, PluginToolSpec)| spec)
                .collect();
            let role: AgentCoordinationRole = AgentCoordinationRole::from_role_and_permission(
                TURN_DEFAULT_MAIN_ROLE,
                req.get_permission_mode(),
            );
            let mut charter: TaskCharter = req.get_charter().clone();
            let persona: Option<&str> = req.try_get_custom_system_persona();
            let snapshot: Option<&FrozenPromptSnapshot> = req.try_get_prompt_snapshot();
            let tx_events: Sender<LlmStreamEvent> = tx.clone();
            let tool_registry: Arc<RwLock<PluginRegistry>> = Arc::clone(&plugin_registry);
            let outcome: Result<LlmAgentTurnResult, String> =
                ProviderStepResponse::run_agent_turn_streaming_with_snapshot(
                    &engine,
                    req.get_profile(),
                    req.get_history(),
                    (&active_tools, persona, None),
                    (
                        &mut charter,
                        &blackboard,
                        role,
                        req.get_occupancy_pct(),
                        req.get_compact_threshold_pct(),
                    ),
                    snapshot,
                    (
                        cancel_bg.as_ref(),
                        move |ev: LlmStreamEvent| {
                            let _: Result<(), SendError<LlmStreamEvent>> = tx_events.send(ev);
                        },
                        move |tool_req: &PluginToolCallRequest| -> Option<PluginToolCallResult> {
                            dispatch_shared_plugin_tool(&tool_registry, tool_req)
                        },
                    ),
                );
            let _: Result<(), SendError<LlmStreamEvent>> =
                tx.send(LlmStreamEvent::Completed(Box::new(outcome)));
        });
        let mut progress: TurnLiveProgress = TurnLiveProgress::default();
        let _: &mut TurnLiveProgress = progress
            .set_model_id(model_id)
            .set_provider_name(provider_name)
            .set_is_remote(false);
        let run: ActiveSessionRun = ActiveSessionRun {
            thread_id: tid.clone(),
            generation,
            cancel_flag,
            event_rx: rx,
            started_at: Instant::now(),
            progress,
        };
        let Self { active_runs, .. } = self;
        let _: Option<ActiveSessionRun> = active_runs.insert(tid, run);
        Ok(generation)
    }

    /// WebAssembly stub returning an unsupported error for native worker-thread local turns.
    ///
    /// # Arguments
    ///
    /// - `TurnDispatchRequest` - Ignored on WebAssembly.
    /// - `AgentRuntimeEngine` - Ignored on WebAssembly.
    /// - `Arc<RwLock<PluginRegistry>>` - Ignored on WebAssembly.
    /// - `CoordinationBlackboard` - Ignored on WebAssembly.
    /// - `&UserPreferences` - Ignored on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<u64, String>` - Always returns `Err(ERR_WASM_TURN_UNSUPPORTED)`.
    #[cfg(target_arch = "wasm32")]
    pub fn spawn_local_turn(
        &mut self,
        _req: TurnDispatchRequest,
        _engine: AgentRuntimeEngine,
        _plugin_registry: Arc<RwLock<PluginRegistry>>,
        _blackboard: CoordinationBlackboard,
        _prefs: &UserPreferences,
    ) -> Result<u64, String> {
        Err(ERR_WASM_TURN_UNSUPPORTED.to_string())
    }

    /// Spawns a remote streaming turn forwarded through [`PeerBridgeClient::stream_remote_chat`] with either a remote host model or an AEAD-encrypted ephemeral local model selection.
    ///
    /// # Arguments
    ///
    /// - `TurnDispatchRequest` - Remote turn dispatch request containing `remote_peer` and `remote_model_selection`.
    ///
    /// # Returns
    ///
    /// - `Result<u64, String>` - Allocated run generation on success or validation/platform error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn spawn_remote_turn(&mut self, req: TurnDispatchRequest) -> Result<u64, String> {
        let Some(peer) = req.try_get_remote_peer().cloned() else {
            return Err(ERR_REMOTE_TURN_MISSING_PEER.to_string());
        };
        let tid: String = req.get_thread_id().clone();
        let _: bool = self.cancel_turn(&tid, Some(&peer));
        let generation: u64 = self.next_generation(&tid);
        let mut wire_req: RemoteChatStreamRequest = RemoteChatStreamRequest::new(
            tid.clone(),
            req.get_history().clone(),
            req.get_permission_mode(),
            req.try_get_custom_system_persona().map(str::to_string),
            req.get_charter().clone(),
            req.get_occupancy_pct(),
            req.get_compact_threshold_pct(),
        );
        let _: &mut RemoteChatStreamRequest =
            wire_req.set_model_selection(req.get_remote_model_selection().clone());
        let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let cancel_bg: Arc<AtomicBool> = Arc::clone(&cancel_flag);
        let (tx, rx): (Sender<LlmStreamEvent>, Receiver<LlmStreamEvent>) = channel();
        let peer_id: String = peer.get_id().clone();
        let peer_name: String = peer.get_name().clone();
        let model_id: String = req.get_profile().get_model_id().clone();
        let _: JoinHandle<()> = spawn(move || {
            let client: PeerBridgeClient =
                PeerBridgeClient::new(peer.get_endpoint_url().clone(), peer.get_token().clone());
            let tx_events: Sender<LlmStreamEvent> = tx.clone();
            let outcome: Result<LlmAgentTurnResult, String> = client.stream_remote_chat(
                &wire_req,
                cancel_bg.as_ref(),
                move |ev: LlmStreamEvent| {
                    let _: Result<(), SendError<LlmStreamEvent>> = tx_events.send(ev);
                },
            );
            let _: Result<(), SendError<LlmStreamEvent>> =
                tx.send(LlmStreamEvent::Completed(Box::new(outcome)));
        });
        let mut progress: TurnLiveProgress = TurnLiveProgress::default();
        let _: &mut TurnLiveProgress = progress
            .set_model_id(model_id)
            .set_provider_name(peer_name)
            .set_remote_pc_id(Some(peer_id))
            .set_is_remote(true);
        let run: ActiveSessionRun = ActiveSessionRun {
            thread_id: tid.clone(),
            generation,
            cancel_flag,
            event_rx: rx,
            started_at: Instant::now(),
            progress,
        };
        let Self { active_runs, .. } = self;
        let _: Option<ActiveSessionRun> = active_runs.insert(tid, run);
        Ok(generation)
    }

    /// WebAssembly stub returning an unsupported error for native worker-thread remote turns.
    ///
    /// # Arguments
    ///
    /// - `TurnDispatchRequest` - Ignored on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<u64, String>` - Always returns `Err(ERR_WASM_TURN_UNSUPPORTED)`.
    #[cfg(target_arch = "wasm32")]
    pub fn spawn_remote_turn(&mut self, _req: TurnDispatchRequest) -> Result<u64, String> {
        Err(ERR_WASM_TURN_UNSUPPORTED.to_string())
    }

    /// Cooperatively cancels any active turn for `thread_id`, notifying `remote_peer` when targeting a remote host.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier to cancel.
    /// - `Option<&PairedPcProfile>` - Optional paired remote PC profile notified via `POST /api/v1/chat/cancel`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an active run was cancelled.
    pub fn cancel_turn(&mut self, thread_id: &str, remote_peer: Option<&PairedPcProfile>) -> bool {
        let _: u64 = self.next_generation(thread_id);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let run_opt: Option<ActiveSessionRun> = {
                let Self { active_runs, .. } = self;
                active_runs.remove(thread_id)
            };
            let Some(run) = run_opt else {
                return false;
            };
            run.cancel_flag.store(true, Ordering::Release);
            if run.progress.get_is_remote()
                && let Some(peer) = remote_peer
            {
                let client: PeerBridgeClient = PeerBridgeClient::new(
                    peer.get_endpoint_url().clone(),
                    peer.get_token().clone(),
                );
                let _: Result<(), String> = client.cancel_remote_chat(thread_id);
            }
            true
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: Option<&PairedPcProfile> = remote_peer;
            false
        }
    }

    /// Polls all active streaming turns without blocking, drains every queued [`LlmStreamEvent`] (including recursive `SubagentEvent` frames), finalizes completed/failed turns, and returns emitted [`SessionEvent`]s plus any queued follow-up `(thread_id, prompt)` items ready to auto-dispatch.
    ///
    /// # Arguments
    ///
    /// - `&mut TurnPollTargets<'_>` - Mutable subsystem targets (`threads`, `subagents`, `approvals`, `remote`, `analytics`, `scheduler`).
    /// - `TurnPollDefaults<'_>` - Fallback `(workspace_path, permission_mode, output_level)` for spawned sub-agents.
    /// - `&mut MsgIdFn` - Monotonic message ID allocator callback invoked when persisting terminal assistant or error messages.
    ///
    /// # Returns
    ///
    /// - `(Vec<SessionEvent>, Vec<(String, String)>)` - Tuple `(emitted_events, queued_followups_to_dispatch)`.
    pub fn poll_runs<MsgIdFn>(
        &mut self,
        targets: &mut TurnPollTargets<'_>,
        defaults: TurnPollDefaults<'_>,
        next_msg_id: &mut MsgIdFn,
    ) -> (Vec<SessionEvent>, Vec<(String, String)>)
    where
        MsgIdFn: FnMut() -> String,
    {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut events: Vec<SessionEvent> = Vec::new();
            let mut queued_followups: Vec<(String, String)> = Vec::new();
            let run_ids: Vec<String> = self.running_thread_ids();
            let now_ts: String = AgentRuntimeEngine::current_timestamp();
            for tid in run_ids.into_iter() {
                let expected_gen: u64 = {
                    let Self {
                        generation_counters,
                        ..
                    } = self;
                    generation_counters.get(&tid).copied().unwrap_or(0)
                };
                let mut terminal_outcome: Option<Result<LlmAgentTurnResult, String>> = None;
                let mut disconnected: bool = false;
                let mut stale_generation: bool = false;
                let mut drained: Vec<LlmStreamEvent> = Vec::new();
                {
                    let Self { active_runs, .. } = self;
                    if let Some(run) = active_runs.get(&tid) {
                        if run.generation() != expected_gen || run.thread_id() != tid.as_str() {
                            stale_generation = true;
                        } else {
                            loop {
                                match run.event_rx.try_recv() {
                                    Ok(LlmStreamEvent::Completed(outcome)) => {
                                        terminal_outcome = Some(*outcome);
                                        break;
                                    }
                                    Ok(ev) => drained.push(ev),
                                    Err(TryRecvError::Empty) => break,
                                    Err(TryRecvError::Disconnected) => {
                                        disconnected = true;
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
                if stale_generation {
                    let Self { active_runs, .. } = self;
                    let _: Option<ActiveSessionRun> = active_runs.remove(&tid);
                    continue;
                }
                for ev in drained.into_iter() {
                    self.apply_live_stream_event(&tid, ev, targets, defaults, &now_ts, &mut events);
                }
                if let Some(outcome) = terminal_outcome {
                    let removed: Option<ActiveSessionRun> = {
                        let Self { active_runs, .. } = self;
                        active_runs.remove(&tid)
                    };
                    if let Some(run) = removed {
                        let elapsed_secs: u64 = run.started_at.elapsed().as_secs();
                        let was_cancelled: bool = run.cancel_flag.load(Ordering::Acquire);
                        match outcome {
                            Ok(turn_res) => {
                                let msg_id: String = next_msg_id();
                                if let Some(next_q) = commit_completed_turn(
                                    &tid,
                                    run.progress,
                                    turn_res,
                                    targets,
                                    (&msg_id, &now_ts),
                                    &mut events,
                                ) {
                                    queued_followups.push(next_q);
                                }
                            }
                            Err(err_msg) if was_cancelled => {
                                let (threads, _, _, remote, _, _): &mut TurnPollTargets<'_> =
                                    targets;
                                if let Some(thread) =
                                    threads.iter_mut().find(|t: &&mut ConversationThread| {
                                        t.get_id().as_str() == tid.as_str()
                                    })
                                {
                                    let _: &mut ConversationThread = thread
                                        .set_last_run_status(ThreadRunStatus::Idle)
                                        .set_last_run_duration_secs(elapsed_secs);
                                }
                                let _: Result<bool, String> =
                                    remote.revoke_ephemeral_lease_for_thread(&tid);
                                let _: String = err_msg;
                                events.push(SessionEvent::TurnCancelled {
                                    thread_id: tid.clone(),
                                });
                            }
                            Err(err_msg) => {
                                let partial_id: String = next_msg_id();
                                let err_id: String = next_msg_id();
                                let Self {
                                    failed_checkpoints, ..
                                } = self;
                                commit_failed_turn(
                                    &tid,
                                    run.progress,
                                    (err_msg, elapsed_secs),
                                    targets,
                                    (&partial_id, &err_id, &now_ts),
                                    failed_checkpoints,
                                    &mut events,
                                );
                            }
                        }
                    }
                } else if disconnected {
                    let removed: Option<ActiveSessionRun> = {
                        let Self { active_runs, .. } = self;
                        active_runs.remove(&tid)
                    };
                    if let Some(run) = removed {
                        let elapsed_secs: u64 = run.started_at.elapsed().as_secs();
                        let partial_id: String = next_msg_id();
                        let err_id: String = next_msg_id();
                        let Self {
                            failed_checkpoints, ..
                        } = self;
                        commit_failed_turn(
                            &tid,
                            run.progress,
                            (ERR_TURN_STREAM_DISCONNECTED.to_string(), elapsed_secs),
                            targets,
                            (&partial_id, &err_id, &now_ts),
                            failed_checkpoints,
                            &mut events,
                        );
                    }
                }
            }
            (events, queued_followups)
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: (&mut TurnPollTargets<'_>, TurnPollDefaults<'_>, &mut MsgIdFn) =
                (targets, defaults, next_msg_id);
            (Vec::new(), Vec::new())
        }
    }

    /// Processes a single non-terminal [`LlmStreamEvent`] for `thread_id`, updating live progress and pushing corresponding [`SessionEvent`]s.
    ///
    /// # Arguments
    ///
    /// - `&str` - Owning conversation thread identifier.
    /// - `LlmStreamEvent` - Incoming non-terminal stream event.
    /// - `&mut TurnPollTargets<'_>` - Mutable subsystem targets.
    /// - `TurnPollDefaults<'_>` - Fallback `(workspace_path, permission_mode, output_level)` for spawned sub-agents.
    /// - `&str` - Formatted current timestamp string.
    /// - `&mut Vec<SessionEvent>` - Outbound event buffer.
    #[cfg(not(target_arch = "wasm32"))]
    fn apply_live_stream_event(
        &mut self,
        thread_id: &str,
        event: LlmStreamEvent,
        targets: &mut TurnPollTargets<'_>,
        defaults: TurnPollDefaults<'_>,
        timestamp: &str,
        events: &mut Vec<SessionEvent>,
    ) {
        let (threads, subagents, _, _, analytics, scheduler): &mut TurnPollTargets<'_> = targets;
        match event {
            LlmStreamEvent::Delta(chunk) => {
                let Self { active_runs, .. } = self;
                if let Some(run) = active_runs.get_mut(thread_id) {
                    run.progress.get_mut_streaming_text().push_str(&chunk);
                    append_timeline_text_delta(run.progress.get_mut_live_timeline(), &chunk);
                }
                events.push(SessionEvent::TextDelta {
                    thread_id: thread_id.to_string(),
                    delta: chunk,
                });
            }
            LlmStreamEvent::ReasoningDelta(chunk) => {
                let Self { active_runs, .. } = self;
                if let Some(run) = active_runs.get_mut(thread_id) {
                    run.progress.get_mut_streaming_reasoning().push_str(&chunk);
                    append_timeline_reasoning_delta(run.progress.get_mut_live_timeline(), &chunk);
                }
                events.push(SessionEvent::ReasoningDelta {
                    thread_id: thread_id.to_string(),
                    delta: chunk,
                });
            }
            LlmStreamEvent::ToolStarted(tool_name) => {
                events.push(SessionEvent::ToolStarted {
                    thread_id: thread_id.to_string(),
                    tool_name,
                });
            }
            LlmStreamEvent::CallStarted(rec) => {
                let Self { active_runs, .. } = self;
                if let Some(run) = active_runs.get_mut(thread_id) {
                    WireHistoryBuilder::upsert_call_record(
                        run.progress.get_mut_live_calls(),
                        rec.clone(),
                    );
                    push_unique_timeline_call(run.progress.get_mut_live_timeline(), rec.get_id());
                }
                events.push(SessionEvent::CallStarted {
                    thread_id: thread_id.to_string(),
                    record: rec,
                });
            }
            LlmStreamEvent::CallFinished(rec) => {
                let Self { active_runs, .. } = self;
                if let Some(run) = active_runs.get_mut(thread_id) {
                    WireHistoryBuilder::upsert_call_record(
                        run.progress.get_mut_live_calls(),
                        rec.clone(),
                    );
                    push_unique_timeline_call(run.progress.get_mut_live_timeline(), rec.get_id());
                }
                events.push(SessionEvent::CallFinished {
                    thread_id: thread_id.to_string(),
                    record: rec,
                });
            }
            LlmStreamEvent::DynamicUiMounted(blk) => {
                let Self { active_runs, .. } = self;
                if let Some(run) = active_runs.get_mut(thread_id) {
                    let idx: usize = run.progress.get_mounted_blocks().len();
                    run.progress.get_mut_mounted_blocks().push(blk.clone());
                    run.progress
                        .get_mut_live_timeline()
                        .push(ChatTimelineSegment::DynamicBlock { block_index: idx });
                }
                events.push(SessionEvent::DynamicUiMounted {
                    thread_id: thread_id.to_string(),
                    block: blk,
                });
            }
            LlmStreamEvent::CharterUpdated(charter) => {
                if let Some(thread) = threads
                    .iter_mut()
                    .find(|t: &&mut ConversationThread| t.get_id().as_str() == thread_id)
                {
                    let _: &mut ConversationThread = thread.set_task_charter(charter.clone());
                }
                events.push(SessionEvent::CharterUpdated {
                    thread_id: thread_id.to_string(),
                    charter,
                });
            }
            LlmStreamEvent::MetricsUpdated(metrics) => {
                if let Some(thread) = threads
                    .iter_mut()
                    .find(|t: &&mut ConversationThread| t.get_id().as_str() == thread_id)
                {
                    let _: &mut ConversationThread =
                        thread.set_coordination_metrics(metrics.clone());
                }
                events.push(SessionEvent::MetricsUpdated {
                    thread_id: thread_id.to_string(),
                    metrics,
                });
            }
            LlmStreamEvent::PromptEpochRefreshed(snap) => {
                if let Some(thread) = threads
                    .iter_mut()
                    .find(|t: &&mut ConversationThread| t.get_id().as_str() == thread_id)
                {
                    let _: &mut ConversationThread = thread.set_prompt_snapshot(Some(*snap));
                }
            }
            LlmStreamEvent::TurnCheckpoint(convo) => {
                let Self { active_runs, .. } = self;
                if let Some(run) = active_runs.get_mut(thread_id) {
                    let _: &mut TurnLiveProgress = run.progress.set_last_checkpoint_convo(convo);
                }
            }
            LlmStreamEvent::SubagentStarted(sub_ev) => {
                let (def_ws, def_perm, def_out): (&str, PermissionMode, ChatOutputLevel) = defaults;
                if let Some(child_tid) = subagents.apply_subagent_lifecycle_event(
                    threads,
                    thread_id,
                    false,
                    &sub_ev,
                    Some(scheduler),
                    (def_ws, def_perm, def_out, timestamp),
                ) {
                    events.push(SessionEvent::SubagentStarted {
                        root_thread_id: thread_id.to_string(),
                        child_thread_id: child_tid,
                        agent_id: sub_ev.get_agent_id().clone(),
                        agent_name: sub_ev.get_agent_name().clone(),
                        role: sub_ev.get_role().clone(),
                    });
                }
            }
            LlmStreamEvent::SubagentFinished(sub_ev) => {
                let (def_ws, def_perm, def_out): (&str, PermissionMode, ChatOutputLevel) = defaults;
                let child_tid_opt: Option<String> = subagents.apply_subagent_lifecycle_event(
                    threads,
                    thread_id,
                    false,
                    &sub_ev,
                    Some(scheduler),
                    (def_ws, def_perm, def_out, timestamp),
                );
                if let Some(child_tid) = child_tid_opt {
                    let msg_id: String = subagents.next_child_message_id();
                    if let Some(usage) = subagents
                        .finalize_child_thread(threads, &child_tid, &sub_ev, msg_id, timestamp)
                    {
                        let _: Result<(), String> = analytics.record_event(usage);
                    }
                    events.push(SessionEvent::SubagentFinished {
                        root_thread_id: thread_id.to_string(),
                        child_thread_id: child_tid,
                        agent_id: sub_ev.get_agent_id().clone(),
                        agent_name: sub_ev.get_agent_name().clone(),
                        succeeded: sub_ev.get_succeeded(),
                    });
                }
            }
            LlmStreamEvent::SubagentEvent {
                agent_id,
                event: inner,
            } => {
                subagents.apply_subagent_stream_event(threads, &agent_id, inner.as_ref());
            }
            LlmStreamEvent::Completed(_) => {}
        }
    }

    /// Returns a reference to the stored [`FailedTurnResumeCheckpoint`] for `thread_id`, if any.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&FailedTurnResumeCheckpoint>` - Reusable retry checkpoint reference.
    #[must_use]
    pub fn failed_checkpoint(&self, thread_id: &str) -> Option<&FailedTurnResumeCheckpoint> {
        let Self {
            failed_checkpoints, ..
        } = self;
        failed_checkpoints.get(thread_id)
    }

    /// Removes and returns the stored [`FailedTurnResumeCheckpoint`] for `thread_id`, if any.
    ///
    /// # Arguments
    ///
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `Option<FailedTurnResumeCheckpoint>` - Consumed retry checkpoint.
    pub fn take_failed_checkpoint(
        &mut self,
        thread_id: &str,
    ) -> Option<FailedTurnResumeCheckpoint> {
        let Self {
            failed_checkpoints, ..
        } = self;
        failed_checkpoints.remove(thread_id)
    }

    /// Builds the continuation [`LlmChatMessage`] history for `/retry`, reusing completed tool results and partial assistant output when available.
    ///
    /// # Arguments
    ///
    /// - `Option<&FailedTurnResumeCheckpoint>` - Optional in-memory checkpoint captured prior to failure.
    /// - `&[ConversationMessage]` - Preserved conversation messages up to any partial assistant output.
    /// - `&BTreeMap<String, Vec<String>>` - Wire-only prompt supplements keyed by message ID.
    /// - `&str` - Fallback user prompt text.
    ///
    /// # Returns
    ///
    /// - `Vec<LlmChatMessage>` - Continuation protocol history ready for retry dispatch.
    #[must_use]
    pub fn build_retry_resume_history(
        checkpoint: Option<&FailedTurnResumeCheckpoint>,
        preserved_messages: &[ConversationMessage],
        wire_supplements: &BTreeMap<String, Vec<String>>,
        fallback_prompt: &str,
    ) -> Vec<LlmChatMessage> {
        if let Some(cp) = checkpoint
            && !cp.get_checkpoint_convo().is_empty()
        {
            let mut exact: Vec<LlmChatMessage> = cp.get_checkpoint_convo().clone();
            if exact
                .last()
                .is_some_and(|m: &LlmChatMessage| m.get_role() == LlmMessageRole::Assistant)
            {
                exact.push(LlmChatMessage::new(
                    LlmMessageRole::User,
                    RETRY_CONTINUE_PROMPT.to_string(),
                ));
            }
            ProviderStepResponse::ensure_complete_trailing_tool_results(&mut exact);
            return exact;
        }
        let trailing_prompt: &str = if preserved_messages
            .last()
            .is_some_and(|m: &ConversationMessage| m.get_role() == ConversationRole::Assistant)
        {
            RETRY_CONTINUE_PROMPT
        } else {
            fallback_prompt
        };
        WireHistoryBuilder::build_llm_history_with_fallback(
            preserved_messages,
            wire_supplements,
            &[],
            trailing_prompt,
        )
    }
}
