use super::*;

/// Transitions an async sub-agent task to a terminal state once, enqueues it in the completed inbox, and notifies waiters.
///
/// # Arguments
///
/// - `&Arc<RwLock<AsyncSubAgentSchedulerInner>>` - Shared scheduler state lock.
/// - `&Arc<Notify>` - Reactive state-change notifier.
/// - `&str` - Target task identifier.
/// - `AsyncSubAgentTaskState` - Terminal state to apply.
/// - `String` - Captured task output text.
/// - `String` - Captured error message when failed or cancelled.
/// - `u64` - Elapsed wall-clock duration in milliseconds.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) async fn finalize_async_task(
    inner: &Arc<RwLock<AsyncSubAgentSchedulerInner>>,
    state_notify: &Arc<Notify>,
    task_id: &str,
    next_state: AsyncSubAgentTaskState,
    output: String,
    error: String,
    duration_ms: u64,
) {
    let finished_ts: String = current_runtime_timestamp();
    {
        let mut guard: RwLockWriteGuard<'_, AsyncSubAgentSchedulerInner> = inner.write().await;
        let maybe_rec: Option<AsyncSubAgentTaskRecord> = guard
            .tasks
            .iter_mut()
            .find(|item: &&mut AsyncSubAgentTaskRecord| item.get_task_id() == task_id)
            .and_then(|rec: &mut AsyncSubAgentTaskRecord| {
                if rec.get_state().is_terminal() {
                    return None;
                }
                let _: &mut AsyncSubAgentTaskRecord = rec
                    .set_state(next_state)
                    .set_output(output)
                    .set_error(error)
                    .set_finished_at(finished_ts)
                    .set_duration_ms(duration_ms);
                Some(rec.clone())
            });
        if let Some(done_rec) = maybe_rec {
            guard.completed_inbox.push_back(done_rec);
        }
        let _: Option<Arc<AtomicBool>> = guard.cancel_flags.remove(task_id);
    }
    state_notify.notify_waiters();
    state_notify.notify_one();
}

/// Marks a non-terminal task as `Cancelled` under an already-acquired write lock and pushes it once into `completed_inbox`.
///
/// # Arguments
///
/// - `&mut AsyncSubAgentSchedulerInner` - Mutable scheduler state.
/// - `&str` - Target task identifier.
/// - `String` - Formatted cancellation timestamp.
///
/// # Returns
///
/// - `bool` - `true` when the task transitioned to `Cancelled`.
pub(crate) fn cancel_task_locked(
    guard: &mut AsyncSubAgentSchedulerInner,
    task_id: &str,
    finished_ts: String,
) -> bool {
    if let Some(flag) = guard.cancel_flags.get(task_id) {
        #[cfg(not(target_arch = "wasm32"))]
        flag.store(true, Ordering::Release);
        #[cfg(target_arch = "wasm32")]
        let _: &Arc<AtomicBool> = flag;
    }
    let maybe_rec: Option<AsyncSubAgentTaskRecord> = guard
        .tasks
        .iter_mut()
        .find(|item: &&mut AsyncSubAgentTaskRecord| item.get_task_id() == task_id)
        .and_then(|rec: &mut AsyncSubAgentTaskRecord| {
            if rec.get_state().is_terminal() {
                return None;
            }
            let _: &mut AsyncSubAgentTaskRecord = rec
                .set_state(AsyncSubAgentTaskState::Cancelled)
                .set_error(ERR_SUBAGENT_CANCELLED.to_string())
                .set_finished_at(finished_ts);
            Some(rec.clone())
        });
    if let Some(done_rec) = maybe_rec {
        guard.completed_inbox.push_back(done_rec);
        return true;
    }
    false
}

/// Partitions target task IDs into terminal completed records and non-terminal pending task IDs.
///
/// # Arguments
///
/// - `&[AsyncSubAgentTaskRecord]` - Current tracked task records.
/// - `&[String]` - Requested target task IDs (empty matches all tracked tasks).
///
/// # Returns
///
/// - `(Vec<AsyncSubAgentTaskRecord>, Vec<String>)` - `(completed, pending_task_ids)`.
pub(crate) fn partition_wait_targets(
    tasks: &[AsyncSubAgentTaskRecord],
    task_ids: &[String],
) -> (Vec<AsyncSubAgentTaskRecord>, Vec<String>) {
    let mut completed: Vec<AsyncSubAgentTaskRecord> = Vec::new();
    let mut pending: Vec<String> = Vec::new();
    if task_ids.is_empty() {
        for task in tasks.iter() {
            if task.get_state().is_terminal() {
                completed.push(task.clone());
            } else {
                pending.push(task.get_task_id().clone());
            }
        }
        return (completed, pending);
    }
    for target_id in task_ids.iter() {
        if let Some(task) = tasks
            .iter()
            .find(|item: &&AsyncSubAgentTaskRecord| item.get_task_id() == target_id)
        {
            if task.get_state().is_terminal() {
                completed.push(task.clone());
            } else {
                pending.push(target_id.clone());
            }
        }
    }
    (completed, pending)
}

/// Returns the default persistent path (`~/.euv-agent/subagents.json`) for storing sub-agent configurations.
///
/// # Returns
///
/// - `PathBuf` - Resolved local JSON configuration file path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn default_subagents_config_path() -> PathBuf {
    if let Ok(home) = env::var(ENV_VAR_HOME)
        && !home.trim().is_empty()
    {
        return PathBuf::from(home)
            .join(AGENT_CONFIG_DIR_NAME)
            .join(SUBAGENTS_CONFIG_FILE_NAME);
    }
    if let Ok(profile) = env::var(ENV_VAR_USERPROFILE)
        && !profile.trim().is_empty()
    {
        return PathBuf::from(profile)
            .join(AGENT_CONFIG_DIR_NAME)
            .join(SUBAGENTS_CONFIG_FILE_NAME);
    }
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(SUBAGENTS_CONFIG_FILE_NAME)
}

/// Returns the relative fallback sub-agent configuration path on WebAssembly targets.
///
/// # Returns
///
/// - `PathBuf` - Relative `subagents.json` path.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn default_subagents_config_path() -> PathBuf {
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(SUBAGENTS_CONFIG_FILE_NAME)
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
pub fn load_subagent_config_store(path: &Path) -> SubAgentConfigStore {
    let Ok(raw) = fs::read_to_string(path) else {
        return SubAgentConfigStore::default();
    };
    from_str::<SubAgentConfigStore>(&raw)
        .map(|store: SubAgentConfigStore| store.sanitized())
        .unwrap_or_default()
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
pub fn load_subagent_config_store(path: &Path) -> SubAgentConfigStore {
    let _: &Path = path;
    SubAgentConfigStore::default()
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
pub fn save_subagent_config_store(path: &Path, store: &SubAgentConfigStore) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create subagents config dir failed: {err}"))?;
    }
    let clean: SubAgentConfigStore = store.sanitized();
    let json_text: String = to_string_pretty(&clean)
        .map_err(|err: Error| format!("serialize subagents config failed: {err}"))?;
    let tmp_path: PathBuf = path.with_extension(SUBAGENTS_TMP_EXT);
    fs::write(&tmp_path, json_text.as_bytes())
        .map_err(|err: io::Error| format!("write temp subagents config failed: {err}"))?;
    fs::rename(&tmp_path, path)
        .map_err(|err: io::Error| format!("commit subagents config failed: {err}"))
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
pub fn save_subagent_config_store(path: &Path, store: &SubAgentConfigStore) -> Result<(), String> {
    let _: (&Path, &SubAgentConfigStore) = (path, store);
    Ok(())
}

/// Spawns a Swarm roster member directly from a configured [`SubAgentProfile`] and prepares its workspace isolation directory.
///
/// # Arguments
///
/// - `&mut SwarmSession` - Mutable target swarm session.
/// - `&SubAgentProfile` - Configured sub-agent profile.
/// - `&str` - Assignment brief posted publicly to the board.
/// - `&Path` - Coordinator workspace root directory.
/// - `&str` - Requesting roster actor (`coordinator` or delegating worker).
/// - `&str` - Formatted creation timestamp.
///
/// # Returns
///
/// - `Result<SwarmMember, String>` - Newly spawned roster member or validation error.
pub fn spawn_member_from_profile(
    session: &mut SwarmSession,
    profile: &SubAgentProfile,
    brief: &str,
    base_root: &Path,
    requested_by: &str,
    timestamp: &str,
) -> Result<SwarmMember, String> {
    let clean: SubAgentProfile = profile.sanitized();
    let mut spec: SwarmSpawnSpec = SwarmSpawnSpec::new(
        clean.get_name().clone(),
        brief.to_string(),
        clean.get_workspace_mode(),
        requested_by.to_string(),
    );
    let _: &mut SwarmSpawnSpec = spec.set_count(1);
    if !clean.get_model_profile_id().is_empty() {
        let _: &mut SwarmSpawnSpec = spec.set_model(Some(clean.get_model_profile_id().clone()));
    }
    let base_text: String = base_root.to_string_lossy().to_string();
    let spawned: Vec<SwarmMember> = session.spawn_workers(spec, &base_text, timestamp)?;
    let Some(mut member) = spawned.into_iter().next() else {
        return Err(ERR_SUBAGENT_PROFILE_NOT_FOUND.to_string());
    };
    let effective_ws: String = prepare_swarm_workspace(base_root, &member)?;
    let _: &mut SwarmMember = member.set_workspace_path(effective_ws.clone());
    if let Some(entry) = session
        .get_mut_members()
        .iter_mut()
        .find(|item: &&mut SwarmMember| item.get_name() == member.get_name())
    {
        let _: &mut SwarmMember = entry.set_workspace_path(effective_ws);
    }
    Ok(member)
}

/// Builds an isolated per-agent conversation context containing its custom system prompt, role/workspace rules, unread shared board messages (`id > since_seq`), and `@mention` handoff instructions.
///
/// # Arguments
///
/// - `&SubAgentProfile` - Sub-agent profile supplying custom prompt, role, workspace mode, and read-only policy.
/// - `&[SwarmBoardMessage]` - Chronological shared swarm board history.
/// - `u64` - Highest board message sequence already observed by this agent (`0` for first wake).
/// - `&str` - Immediate assignment brief or handoff message.
///
/// # Returns
///
/// - `Vec<LlmChatMessage>` - Isolated `[System, User]` chat messages ready for a sub-agent turn.
#[must_use]
pub fn build_subagent_context_messages(
    profile: &SubAgentProfile,
    board_messages: &[SwarmBoardMessage],
    since_seq: u64,
    task_brief: &str,
) -> Vec<LlmChatMessage> {
    let clean: SubAgentProfile = profile.sanitized();
    let mut sys_parts: Vec<String> = Vec::new();
    if !clean.get_system_prompt().is_empty() {
        sys_parts.push(clean.get_system_prompt().clone());
    }
    sys_parts.push(format!(
        "Agent identity: @{} | Role: {} | Workspace mode: {}",
        clean.get_name(),
        clean.get_role(),
        clean.get_workspace_mode().as_str()
    ));
    if clean.get_read_only() {
        sys_parts.push(COLLAB_READONLY_RULE.to_string());
    }
    if !clean.get_allowed_tools().is_empty() {
        sys_parts.push(format!(
            "Allowed tools: {}",
            clean.get_allowed_tools().join(", ")
        ));
    }
    sys_parts.push(COLLAB_HANDOFF_RULE.to_string());
    let mut board_lines: Vec<String> = Vec::new();
    for msg in board_messages.iter() {
        if msg.get_id() > since_seq {
            board_lines.push(format!(
                "[#{} @{}] {}",
                msg.get_id(),
                msg.get_sender(),
                msg.get_body()
            ));
        }
    }
    let unread_section: String = if board_lines.is_empty() {
        COLLAB_BOARD_EMPTY.to_string()
    } else {
        board_lines.join("\n")
    };
    let user_body: String = format!(
        "Unread shared board messages (since #{since_seq}):\n{unread_section}\n\nCurrent assignment:\n{task_brief}"
    );
    vec![
        LlmChatMessage::new(LlmMessageRole::System, sys_parts.join("\n")),
        LlmChatMessage::new(LlmMessageRole::User, user_body),
    ]
}

/// Resolves a target profile for collaboration routing from `store` or active roster metadata, skipping disabled profiles and permanently killed members.
///
/// # Arguments
///
/// - `&SwarmSession` - Active swarm session roster.
/// - `&SubAgentConfigStore` - Sanitized sub-agent configuration store.
/// - `&str` - Target roster handle.
///
/// # Returns
///
/// - `Option<SubAgentProfile>` - Executable sub-agent profile when target is eligible.
fn resolve_collaborator_profile(
    session: &SwarmSession,
    store: &SubAgentConfigStore,
    target_name: &str,
) -> Option<SubAgentProfile> {
    let killed: bool = session.get_members().iter().any(|member: &SwarmMember| {
        member.get_name() == target_name && member.get_state() == SwarmMemberState::Killed
    });
    if killed {
        return None;
    }
    if let Some(prof) = store.find_profile(target_name) {
        if !prof.get_enabled() {
            return None;
        }
        return Some(prof.sanitized());
    }
    session
        .get_members()
        .iter()
        .find(|member: &&SwarmMember| member.get_name() == target_name)
        .map(|member: &SwarmMember| {
            let mut fallback: SubAgentProfile = SubAgentProfile::new(
                member.get_name().clone(),
                member.get_name().clone(),
                DEFAULT_DYNAMIC_ROLE.to_string(),
                member.get_workspace_mode(),
                false,
            );
            let _: &mut SubAgentProfile = fallback
                .set_description(member.get_brief().clone())
                .set_model_profile_id(member.get_model().clone())
                .set_max_tool_steps(SUBAGENT_DEFAULT_MAX_TOOL_STEPS)
                .set_enabled(true)
                .set_can_delegate(true);
            fallback.sanitized()
        })
}

/// Collects ordered collaboration targets referenced by a posted [`SwarmBoardMessage`], expanding `@all` to enabled non-killed collaborators excluding the sender.
///
/// # Arguments
///
/// - `&SwarmSession` - Active swarm session.
/// - `&SubAgentConfigStore` - Sanitized profile store.
/// - `&SwarmBoardMessage` - Newly posted board message.
/// - `&str` - Sender roster name excluded from self-wakeup.
///
/// # Returns
///
/// - `Vec<String>` - Ordered deduplicated target roster names.
fn resolve_message_targets(
    session: &SwarmSession,
    store: &SubAgentConfigStore,
    msg: &SwarmBoardMessage,
    sender: &str,
) -> Vec<String> {
    let mut targets: Vec<String> = Vec::new();
    for mention in msg.get_mentions().iter() {
        if mention != sender && !targets.iter().any(|item: &String| item == mention) {
            targets.push(mention.clone());
        }
    }
    if msg.get_broadcast_all() {
        for prof in store.enabled_profiles().into_iter() {
            let name: &String = prof.get_name();
            if name != sender && !targets.iter().any(|item: &String| item == name) {
                targets.push(name.clone());
            }
        }
        for member in session.get_members().iter() {
            let name: &String = member.get_name();
            if member.get_state() != SwarmMemberState::Killed
                && name != sender
                && !targets.iter().any(|item: &String| item == name)
            {
                targets.push(name.clone());
            }
        }
    }
    targets
}

/// Executes a real multi-agent `@mention` collaboration round across the shared [`SwarmSession`] board, automatically cascading peer-to-peer handoffs with per-agent board cursors and a strict `max_handoff_hops` loop guard.
///
/// # Arguments
///
/// - `&mut SwarmSession` - Shared swarm session owning the roster and chronological message board.
/// - `&SubAgentConfigStore` - Configured sub-agent profiles and handoff guardrails.
/// - `&str` - Initial posting actor (typically `"coordinator"`).
/// - `&str` - Initial board post containing `@mention` targets.
/// - `TurnFn` - Per-agent turn executor receiving `(&SubAgentProfile, &[LlmChatMessage], &str)` and returning `Result<String, String>`.
///
/// # Returns
///
/// - `Vec<SubAgentHandoffEvent>` - Ordered peer-to-peer handoff trace recorded during this round.
pub fn run_multiagent_collaboration_round<TurnFn>(
    session: &mut SwarmSession,
    profiles: &SubAgentConfigStore,
    initial_sender: &str,
    initial_message: &str,
    mut turn_runner: TurnFn,
) -> Vec<SubAgentHandoffEvent>
where
    TurnFn: FnMut(&SubAgentProfile, &[LlmChatMessage], &str) -> Result<String, String>,
{
    let clean_store: SubAgentConfigStore = profiles.sanitized();
    let max_hops: usize = clean_store.get_max_handoff_hops();
    let mut events: Vec<SubAgentHandoffEvent> = Vec::new();
    let ts: String = current_runtime_timestamp();
    let Ok(seed_msg) = session.post_message(initial_sender, initial_message.to_string(), &ts)
    else {
        return events;
    };
    let mut cursors: HashMap<String, u64> = HashMap::new();
    let _: Option<u64> = cursors.insert(initial_sender.to_string(), seed_msg.get_id());
    let mut queue: VecDeque<(String, String, u64, String)> = VecDeque::new();
    for target in resolve_message_targets(session, &clean_store, &seed_msg, initial_sender) {
        queue.push_back((
            initial_sender.to_string(),
            target,
            seed_msg.get_id(),
            seed_msg.get_body().clone(),
        ));
    }
    let mut hop_count: usize = 0;
    while let Some((from_agent, to_agent, trigger_seq, trigger_body)) = queue.pop_front() {
        if hop_count >= max_hops {
            break;
        }
        if to_agent == SWARM_COORDINATOR_NAME {
            hop_count += 1;
            events.push(SubAgentHandoffEvent::new(
                trigger_seq,
                from_agent,
                to_agent,
                trigger_body,
                hop_count,
                current_runtime_timestamp(),
            ));
            continue;
        }
        let Some(profile) = resolve_collaborator_profile(session, &clean_store, &to_agent) else {
            continue;
        };
        hop_count += 1;
        let step_ts: String = current_runtime_timestamp();
        events.push(SubAgentHandoffEvent::new(
            trigger_seq,
            from_agent.clone(),
            to_agent.clone(),
            trigger_body.clone(),
            hop_count,
            step_ts.clone(),
        ));
        let exists_on_roster: bool = session
            .get_members()
            .iter()
            .any(|m: &SwarmMember| m.get_name() == &to_agent);
        if !exists_on_roster {
            let mut member: SwarmMember = SwarmMember::new(
                profile.get_name().clone(),
                from_agent.clone(),
                if profile.get_model_profile_id().is_empty() {
                    session.get_coordinator_model().clone()
                } else {
                    profile.get_model_profile_id().clone()
                },
                SwarmMemberState::Working,
                profile.get_workspace_mode(),
                trigger_body.clone(),
            );
            let _: &mut SwarmMember = member
                .set_started_at(step_ts.clone())
                .set_last_activity(step_ts.clone());
            session.get_mut_members().push(member);
        } else {
            let _: Result<(), String> =
                session.update_member_state(&to_agent, SwarmMemberState::Working, &step_ts);
        }
        let since_seq: u64 = cursors.get(&to_agent).copied().unwrap_or(0);
        let latest_seq: u64 = session
            .get_board()
            .last()
            .map(|m: &SwarmBoardMessage| m.get_id())
            .unwrap_or(since_seq);
        let ctx_msgs: Vec<LlmChatMessage> = build_subagent_context_messages(
            &profile,
            session.get_board(),
            since_seq,
            &trigger_body,
        );
        let _: Option<u64> = cursors.insert(to_agent.clone(), latest_seq);
        let turn_res: Result<String, String> = turn_runner(&profile, &ctx_msgs, &trigger_body);
        let done_ts: String = current_runtime_timestamp();
        let _: Result<(), String> =
            session.update_member_state(&to_agent, SwarmMemberState::Waiting, &done_ts);
        let Ok(reply_text) = turn_res else {
            continue;
        };
        if reply_text.trim().is_empty() {
            continue;
        }
        if let Ok(reply_msg) = session.post_message(&to_agent, reply_text, &done_ts) {
            let _: Option<u64> = cursors.insert(to_agent.clone(), reply_msg.get_id());
            if clean_store.get_auto_route_mentions() {
                for next_target in
                    resolve_message_targets(session, &clean_store, &reply_msg, &to_agent)
                {
                    queue.push_back((
                        to_agent.clone(),
                        next_target,
                        reply_msg.get_id(),
                        reply_msg.get_body().clone(),
                    ));
                }
            }
        }
    }
    events
}

/// Runs a real LLM turn for a [`SubAgentProfile`] on native targets, enforcing `PermissionMode::PlanReadOnly` when `read_only` is enabled and selecting the profile's model or active fallback.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Parent runtime engine supplying workspace root and device metadata.
/// - `&ModelConfigStore` - User-configured custom model provider catalog.
/// - `&SubAgentProfile` - Target sub-agent profile.
/// - `&[LlmChatMessage]` - Isolated conversation history built for this sub-agent.
/// - `&AtomicBool` - Cooperative cancellation flag.
///
/// # Returns
///
/// - `Result<SubAgentTurnOutcome, String>` - Structured sub-agent turn outcome or execution error.
#[cfg(not(target_arch = "wasm32"))]
pub fn execute_subagent_llm_turn(
    parent_engine: &AgentRuntimeEngine,
    model_store: &ModelConfigStore,
    profile: &SubAgentProfile,
    messages: &[LlmChatMessage],
    cancel_flag: &AtomicBool,
) -> Result<SubAgentTurnOutcome, String> {
    let clean: SubAgentProfile = profile.sanitized();
    let chosen_model: Option<&ModelProviderProfile> = if !clean.get_model_profile_id().is_empty() {
        model_store
            .get_profiles()
            .iter()
            .find(|p: &&ModelProviderProfile| p.get_id() == clean.get_model_profile_id())
            .or_else(|| model_store.active_profile())
    } else {
        model_store.active_profile()
    }
    .or_else(|| model_store.get_profiles().first());
    let Some(model_profile) = chosen_model else {
        return Err(ERR_SUBAGENT_NO_MODEL.to_string());
    };
    let parent_device: PeerDeviceInfo = parent_engine.device_info();
    let effective_mode: PermissionMode = if clean.get_read_only() {
        PermissionMode::PlanReadOnly
    } else {
        parent_device.get_permission_mode()
    };
    let child_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        parent_engine.workspace_root(),
        None,
        parent_device.get_platform(),
        effective_mode,
    );
    let custom_persona: Option<&str> = if clean.get_system_prompt().is_empty() {
        None
    } else {
        Some(clean.get_system_prompt().as_str())
    };
    let turn_res: LlmAgentTurnResult = run_agent_turn_streaming_with_plugins(
        &child_engine,
        model_profile,
        messages,
        (&[], custom_persona),
        cancel_flag,
        |_: LlmStreamEvent| {},
        |_: &PluginToolCallRequest| None,
    )?;
    let mentions: Vec<String> = extract_mention_targets(turn_res.get_assistant_markdown());
    Ok(SubAgentTurnOutcome::new(
        clean.get_name().clone(),
        true,
        turn_res.get_assistant_markdown().clone(),
        String::new(),
        mentions,
        0,
        turn_res.get_elapsed_ms(),
    ))
}

/// WebAssembly stub returning an unsupported error for native LLM sub-agent execution.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Unused parent runtime engine on WebAssembly.
/// - `&ModelConfigStore` - Unused model configuration store on WebAssembly.
/// - `&SubAgentProfile` - Unused sub-agent profile on WebAssembly.
/// - `&[LlmChatMessage]` - Unused conversation history on WebAssembly.
/// - `&AtomicBool` - Unused cancellation flag on WebAssembly.
///
/// # Returns
///
/// - `Result<SubAgentTurnOutcome, String>` - Always returns `Err(ERR_SUBAGENT_WASM_UNSUPPORTED)`.
#[cfg(target_arch = "wasm32")]
pub fn execute_subagent_llm_turn(
    _parent_engine: &AgentRuntimeEngine,
    _model_store: &ModelConfigStore,
    _profile: &SubAgentProfile,
    _messages: &[LlmChatMessage],
    _cancel_flag: &AtomicBool,
) -> Result<SubAgentTurnOutcome, String> {
    Err(ERR_SUBAGENT_WASM_UNSUPPORTED.to_string())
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
pub fn execute_subagent_work_contract(
    parent_engine: &AgentRuntimeEngine,
    model_store: &ModelConfigStore,
    profile: &SubAgentProfile,
    contract: &WorkContract,
    blackboard: &CoordinationBlackboard,
    cancel_flag: &AtomicBool,
) -> Result<HandoverReport, String> {
    let clean: SubAgentProfile = profile.sanitized();
    let exclusive: bool = !contract.get_role().is_read_only() && !clean.get_read_only();
    if !contract.get_owned_paths().is_empty()
        && let Err(conflict) = blackboard.claim_paths(
            contract.get_agent_name(),
            contract.get_owned_paths(),
            exclusive,
        )
    {
        let mut blocked: HandoverReport = HandoverReport::new(
            contract.get_task_id().clone(),
            contract.get_agent_name().clone(),
            HandoverStatus::Blocked,
            conflict.clone(),
        );
        let _: &mut HandoverReport = blocked.set_open_risks(vec![conflict]);
        return Ok(blocked.sanitized());
    }
    let chosen_model: Option<&ModelProviderProfile> = if !clean.get_model_profile_id().is_empty() {
        model_store
            .get_profiles()
            .iter()
            .find(|p: &&ModelProviderProfile| p.get_id() == clean.get_model_profile_id())
            .or_else(|| model_store.active_profile())
    } else {
        model_store.active_profile()
    }
    .or_else(|| model_store.get_profiles().first());
    let Some(model_profile) = chosen_model else {
        let _: usize = blackboard.release_paths(contract.get_agent_name());
        return Err(ERR_SUBAGENT_NO_MODEL.to_string());
    };
    let parent_device: PeerDeviceInfo = parent_engine.device_info();
    let effective_mode: PermissionMode =
        if contract.get_role().is_read_only() || clean.get_read_only() {
            PermissionMode::PlanReadOnly
        } else {
            parent_device.get_permission_mode()
        };
    let child_engine: AgentRuntimeEngine = AgentRuntimeEngine::create(
        parent_engine.workspace_root(),
        None,
        parent_device.get_platform(),
        effective_mode,
    );
    let scoped_msgs: Vec<LlmChatMessage> = build_subagent_messages_from_contract(&clean, contract);
    let mut child_charter: TaskCharter = TaskCharter::new(contract.get_objective().clone());
    for constraint in contract.get_constraints().iter() {
        let _: bool = child_charter.pin_constraint(constraint);
    }
    let turn_res: Result<LlmAgentTurnResult, String> = run_agent_turn_streaming_coordinated(
        &child_engine,
        model_profile,
        &scoped_msgs,
        (&[], None, None),
        (
            &mut child_charter,
            blackboard,
            contract.get_role(),
            0,
            DEFAULT_AUTO_COMPACT_THRESHOLD_PCT,
        ),
        (
            cancel_flag,
            |_: LlmStreamEvent| {},
            |_: &PluginToolCallRequest| None,
        ),
    );
    let _: usize = blackboard.release_paths(contract.get_agent_name());
    let outcome: LlmAgentTurnResult = turn_res?;
    Ok(HandoverReport::from_raw_output(
        contract.get_task_id(),
        contract.get_agent_name(),
        outcome.get_assistant_markdown(),
    ))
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
pub fn execute_subagent_work_contract(
    _parent_engine: &AgentRuntimeEngine,
    _model_store: &ModelConfigStore,
    _profile: &SubAgentProfile,
    _contract: &WorkContract,
    _blackboard: &CoordinationBlackboard,
    _cancel_flag: &AtomicBool,
) -> Result<HandoverReport, String> {
    Err(ERR_SUBAGENT_WASM_UNSUPPORTED.to_string())
}

/// Normalizes a parsed [`AiSubAgentDirective`] and its nested batch items so names and timeouts are always valid.
///
/// # Arguments
///
/// - `AiSubAgentDirective` - Raw deserialized directive.
///
/// # Returns
///
/// - `AiSubAgentDirective` - Normalized directive safe for scheduler dispatch.
fn normalize_ai_directive(mut directive: AiSubAgentDirective) -> AiSubAgentDirective {
    if !directive.get_name().trim().is_empty() {
        let normalized: String = normalize_subagent_name(directive.get_name());
        let _: &mut AiSubAgentDirective = directive.set_name(normalized);
    }
    if directive.get_timeout_ms() == 0 {
        let _: &mut AiSubAgentDirective =
            directive.set_timeout_ms(SUBAGENT_DEFAULT_WAIT_TIMEOUT_MS);
    }
    if !directive.get_agents().is_empty() {
        let children: Vec<AiSubAgentDirective> = directive
            .get_agents()
            .iter()
            .cloned()
            .map(normalize_ai_directive)
            .collect();
        let _: &mut AiSubAgentDirective = directive.set_agents(children);
    }
    directive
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
pub fn parse_ai_subagent_directives(markdown: &str) -> Vec<AiSubAgentDirective> {
    let mut directives: Vec<AiSubAgentDirective> = Vec::new();
    let mut in_target_fence: bool = false;
    let mut in_other_fence: bool = false;
    let mut block_buf: String = String::new();
    for line in markdown.lines() {
        let trimmed: &str = line.trim();
        if let Some(rest) = trimmed.strip_prefix(FENCE_TRIPLE_BACKTICK) {
            if in_target_fence {
                let raw_json: &str = block_buf.trim();
                if let Ok(single) = from_str::<AiSubAgentDirective>(raw_json) {
                    directives.push(normalize_ai_directive(single));
                } else if let Ok(list) = from_str::<Vec<AiSubAgentDirective>>(raw_json) {
                    for item in list.into_iter() {
                        directives.push(normalize_ai_directive(item));
                    }
                }
                block_buf.clear();
                in_target_fence = false;
                continue;
            }
            if in_other_fence {
                in_other_fence = false;
                continue;
            }
            let tag: String = rest
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            if tag == AI_FENCE_TAG_SUBAGENT || tag == AI_FENCE_TAG_AGENT_SPAWN {
                in_target_fence = true;
                block_buf.clear();
            } else {
                in_other_fence = true;
            }
            continue;
        }
        if in_target_fence {
            block_buf.push_str(line);
            block_buf.push('\n');
        }
    }
    directives
}

/// Prepares the physical filesystem workspace for a spawned Antigravity Swarm worker (`Inherit`, `Share`, or `Branch`).
///
/// # Arguments
///
/// - `&Path` - Coordinator workspace root directory.
/// - `&SwarmMember` - Newly spawned roster member metadata.
///
/// # Returns
///
/// - `Result<String, String>` - Effective workspace directory path assigned to the worker.
#[cfg(not(target_arch = "wasm32"))]
pub fn prepare_swarm_workspace(base_root: &Path, member: &SwarmMember) -> Result<String, String> {
    if member.get_workspace_mode() == SwarmWorkspaceMode::Inherit {
        return Ok(base_root.to_string_lossy().to_string());
    }
    let swarm_dir: PathBuf = base_root.join(SWARM_WORKSPACES_DIR);
    fs::create_dir_all(&swarm_dir)
        .map_err(|err: io::Error| format!("swarm dir creation error: {err}"))?;
    let worker_dir: PathBuf = swarm_dir.join(member.get_name());
    if base_root.join(GIT_DIR_MARKER).exists() {
        let mut cmd: Command = Command::new(GIT_BIN);
        let _: &mut Command = cmd.arg(GIT_SUBCMD_WORKTREE).arg(GIT_WORKTREE_ADD);
        if member.get_workspace_mode() == SwarmWorkspaceMode::Branch {
            let branch_name: String = format!("{SWARM_BRANCH_PREFIX}{}", member.get_name());
            let _: &mut Command = cmd.arg("-b").arg(branch_name);
        } else {
            let _: &mut Command = cmd.arg(GIT_FLAG_DETACH);
        }
        let status_res: Result<Output, io::Error> =
            cmd.arg(&worker_dir).current_dir(base_root).output();
        if let Ok(output) = status_res
            && output.status.success()
        {
            return Ok(worker_dir.to_string_lossy().to_string());
        }
    }
    fs::create_dir_all(&worker_dir)
        .map_err(|err: io::Error| format!("worker dir creation error: {err}"))?;
    Ok(worker_dir.to_string_lossy().to_string())
}

/// WebAssembly fallback returning the logical worker workspace path without host filesystem writes.
///
/// # Arguments
///
/// - `&Path` - Logical coordinator workspace root.
/// - `&SwarmMember` - Newly spawned roster member metadata.
///
/// # Returns
///
/// - `Result<String, String>` - Assigned workspace path string.
#[cfg(target_arch = "wasm32")]
pub fn prepare_swarm_workspace(_base_root: &Path, member: &SwarmMember) -> Result<String, String> {
    Ok(member.get_workspace_path().clone())
}

/// Removes an isolated `Share` or `Branch` worker workspace upon permanent `kill`, never modifying `Inherit` workspaces.
///
/// # Arguments
///
/// - `&Path` - Coordinator workspace root directory.
/// - `&SwarmMember` - Killed swarm member snapshot.
#[cfg(not(target_arch = "wasm32"))]
pub fn cleanup_swarm_workspace(base_root: &Path, member: &SwarmMember) {
    if member.get_workspace_mode() == SwarmWorkspaceMode::Inherit {
        return;
    }
    let worker_dir: PathBuf = base_root.join(SWARM_WORKSPACES_DIR).join(member.get_name());
    if base_root.join(GIT_DIR_MARKER).exists() {
        let _: Result<Output, io::Error> = Command::new(GIT_BIN)
            .arg(GIT_SUBCMD_WORKTREE)
            .arg(GIT_WORKTREE_REMOVE)
            .arg(GIT_FLAG_FORCE)
            .arg(&worker_dir)
            .current_dir(base_root)
            .output();
    }
    if worker_dir.exists() {
        let _: Result<(), io::Error> = fs::remove_dir_all(&worker_dir);
    }
}

/// WebAssembly no-op cleanup for killed Swarm workers.
///
/// # Arguments
///
/// - `&Path` - Unused coordinator root on WebAssembly.
/// - `&SwarmMember` - Killed swarm member snapshot.
#[cfg(target_arch = "wasm32")]
pub fn cleanup_swarm_workspace(_base_root: &Path, _member: &SwarmMember) {}
