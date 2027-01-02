use super::*;

/// Wraps a single [`SessionEvent::Notice`] into a non-exiting [`SlashDispatchOutcome::Handled`].
///
/// # Arguments
///
/// - `&str` - Owning conversation thread identifier.
/// - `String` - Human-readable notice text.
///
/// # Returns
///
/// - `SlashDispatchOutcome` - Handled outcome containing one notice event.
pub(crate) fn handled_notice(thread_id: &str, message: String) -> SlashDispatchOutcome {
    SlashDispatchOutcome::Handled {
        events: vec![SessionEvent::Notice {
            thread_id: thread_id.to_string(),
            message,
        }],
        should_exit: false,
    }
}

/// Formats the canonical slash command catalog as readable multi-line help text.
///
/// # Arguments
///
/// - `&[CommandCatalogItem]` - Canonical command catalog items.
///
/// # Returns
///
/// - `String` - Multi-line formatted help listing.
pub(crate) fn format_help_catalog(items: &[CommandCatalogItem]) -> String {
    let mut lines: Vec<String> = Vec::with_capacity(items.len().saturating_add(1));
    lines.push("Available slash commands:".to_string());
    for item in items.iter() {
        lines.push(format!("  {} — {}", item.get_usage(), item.get_summary()));
    }
    lines.join("\n")
}

/// Formats a [`SessionStatusSnapshot`] into concise human-readable text for `/status`.
///
/// # Arguments
///
/// - `&SessionStatusSnapshot` - Snapshot captured from [`AgentSessionController`].
///
/// # Returns
///
/// - `String` - Multi-line status report.
pub(crate) fn format_status_report(snap: &SessionStatusSnapshot) -> String {
    format!(
        "Thread: {} ({})\nWorkspace: {}\nPermission: {} | Sandbox: {}\nModel: {} ({})\nTarget: {} | Peers: {} | Local host: {}\nRunning: {} | Pending approvals: {} | Ephemeral leases: {}\nDiscovery: {} rule(s), {} skill(s), {} MCP, {} enabled plugin(s)",
        snap.get_active_thread_id(),
        snap.get_active_thread_title(),
        snap.get_workspace_path(),
        snap.get_permission_mode().display_label(),
        snap.get_sandbox_mode(),
        snap.get_active_model_profile_id(),
        snap.get_active_model_id(),
        snap.get_execution_target().display_label(),
        snap.get_paired_peer_count(),
        snap.try_get_local_host_endpoint().unwrap_or("stopped"),
        snap.get_is_running(),
        snap.get_pending_approval_count(),
        snap.get_active_ephemeral_lease_count(),
        snap.get_discovered_rules_count(),
        snap.get_discovered_skills_count(),
        snap.get_discovered_mcp_count(),
        snap.get_enabled_plugins_count()
    )
}

/// Formats a [`CategorizedModelCatalog`] into separated Local and Remote sections with zero secrets.
///
/// # Arguments
///
/// - `&CategorizedModelCatalog` - Secret-free model catalog snapshot.
///
/// # Returns
///
/// - `String` - Human-readable catalog summary.
pub(crate) fn format_categorized_models(cat: &CategorizedModelCatalog) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push("Local models:".to_string());
    if cat.get_local_models().is_empty() {
        lines.push("  (none configured)".to_string());
    } else {
        for m in cat.get_local_models().iter() {
            let mark: &str = if m.get_is_active() { "*" } else { " " };
            lines.push(format!(
                "  {mark} {} -> {} [{}]",
                m.get_profile_id(),
                m.get_model_id(),
                m.get_wire_api().as_str()
            ));
        }
    }
    lines.push(format!(
        "Remote models ({}):",
        cat.try_get_active_peer_name().unwrap_or("disconnected")
    ));
    if cat.get_remote_models().is_empty() {
        lines.push("  (none)".to_string());
    } else {
        for m in cat.get_remote_models().iter() {
            let mark: &str = if m.get_is_active() { "*" } else { " " };
            lines.push(format!(
                "  {mark} remote:{} -> {} [{}]",
                m.get_profile_id(),
                m.get_model_id(),
                m.get_wire_api().as_str()
            ));
        }
    }
    lines.join("\n")
}

/// Executes `/threads [list|switch <id>|delete <id>]` against `controller`.
///
/// # Arguments
///
/// - `&mut AgentSessionController` - Active session controller.
/// - `&str` - Trimmed subcommand argument tail.
///
/// # Returns
///
/// - `Result<SlashDispatchOutcome, String>` - Handled events or validation error.
pub(crate) fn exec_threads_command(
    controller: &mut AgentSessionController,
    rest: &str,
) -> Result<SlashDispatchOutcome, String> {
    let mut parts: SplitWhitespace<'_> = rest.split_whitespace();
    let sub: &str = parts.next().unwrap_or(SUB_LIST);
    let active_id: String = controller.active_thread_id().to_string();
    if sub.eq_ignore_ascii_case(SUB_LIST) {
        let mut lines: Vec<String> = Vec::with_capacity(controller.threads().len());
        for t in controller.threads().iter() {
            let mark: &str = if t.get_id().as_str() == active_id.as_str() {
                "*"
            } else {
                " "
            };
            lines.push(format!(
                "{mark} {} [{}] ({} msg) — {}",
                t.get_id(),
                t.get_last_run_status().display_label(),
                t.get_messages().len(),
                t.get_title()
            ));
        }
        return Ok(handled_notice(&active_id, lines.join("\n")));
    }
    if sub.eq_ignore_ascii_case(SUB_SWITCH) {
        let target: &str = parts
            .next()
            .ok_or_else(|| format!("Usage: {USAGE_THREADS}"))?;
        controller.switch_thread(target)?;
        let title: String = controller
            .active_thread()
            .map(|t: &ConversationThread| t.get_title().clone())
            .unwrap_or_default();
        return Ok(SlashDispatchOutcome::Handled {
            events: vec![SessionEvent::ThreadSwitched {
                thread_id: target.to_string(),
                title,
            }],
            should_exit: false,
        });
    }
    if sub.eq_ignore_ascii_case(SUB_DELETE) {
        let target: &str = parts
            .next()
            .ok_or_else(|| format!("Usage: {USAGE_THREADS}"))?;
        controller.delete_thread(target)?;
        let next_active: String = controller.active_thread_id().to_string();
        return Ok(handled_notice(
            &next_active,
            format!("Deleted thread `{target}`"),
        ));
    }
    Err(format!("Usage: {USAGE_THREADS}"))
}

/// Executes parsed inline chat mode commands (`/swarm`, `/goal`, `/loop`, `/plan`) cleanly on `controller`.
///
/// # Arguments
///
/// - `&mut AgentSessionController` - Active session controller.
/// - `ParsedChatModeCommand` - Structured chat mode command from `SwarmBoardEngine::parse_chat_mode_command`.
///
/// # Returns
///
/// - `Result<SlashDispatchOutcome, String>` - Handled mode update events or `DispatchPrompt` for mode-seeded tasks.
pub(crate) fn exec_chat_mode_command(
    controller: &mut AgentSessionController,
    cmd: ParsedChatModeCommand,
) -> Result<SlashDispatchOutcome, String> {
    let active_id: String = controller.active_thread_id().to_string();
    match cmd {
        ParsedChatModeCommand::PlanStart(objective) => {
            if let Some(thread) = controller.active_thread_mut() {
                let _: &mut ConversationThread =
                    thread.set_chat_execution_mode(ChatExecutionMode::Plan {
                        objective: objective.clone(),
                    });
            }
            let mut events: Vec<SessionEvent> =
                controller.set_permission_mode(PermissionMode::PlanReadOnly);
            events.push(SessionEvent::Notice {
                thread_id: active_id,
                message: if objective.is_empty() {
                    "Entered read-only Plan mode.".to_string()
                } else {
                    format!("Entered read-only Plan mode: {objective}")
                },
            });
            Ok(SlashDispatchOutcome::Handled {
                events,
                should_exit: false,
            })
        }
        ParsedChatModeCommand::PlanExit => {
            if let Some(thread) = controller.active_thread_mut() {
                let _: &mut ConversationThread =
                    thread.set_chat_execution_mode(ChatExecutionMode::Standard);
            }
            let mut events: Vec<SessionEvent> =
                controller.set_permission_mode(PermissionMode::AutoSafe);
            events.push(SessionEvent::Notice {
                thread_id: active_id,
                message: "Exited Plan mode.".to_string(),
            });
            Ok(SlashDispatchOutcome::Handled {
                events,
                should_exit: false,
            })
        }
        ParsedChatModeCommand::SwarmStart(task) => {
            let title: String = if task.trim().is_empty() {
                "Swarm Session".to_string()
            } else {
                WireHistoryBuilder::derive_thread_title(&task)
            };
            if let Some(thread) = controller.active_thread_mut() {
                let _: &mut ConversationThread =
                    thread.set_chat_execution_mode(ChatExecutionMode::Swarm {
                        title: title.clone(),
                        board_open: true,
                    });
            }
            let _: Result<(), String> = controller.persist_threads();
            if task.trim().is_empty() {
                Ok(handled_notice(
                    &active_id,
                    format!("Swarm mode active: {title}"),
                ))
            } else {
                Ok(SlashDispatchOutcome::DispatchPrompt { prompt: task })
            }
        }
        ParsedChatModeCommand::SwarmBoardToggle => {
            if let Some(thread) = controller.active_thread_mut()
                && let ChatExecutionMode::Swarm {
                    ref title,
                    board_open,
                } = *thread.get_chat_execution_mode()
            {
                let next: ChatExecutionMode = ChatExecutionMode::Swarm {
                    title: title.clone(),
                    board_open: !board_open,
                };
                let _: &mut ConversationThread = thread.set_chat_execution_mode(next);
            }
            Ok(handled_notice(
                &active_id,
                "Toggled swarm board.".to_string(),
            ))
        }
        ParsedChatModeCommand::SwarmStatus => {
            let resp: AgentRpcResponse = controller
                .engine()
                .dispatch_rpc(AgentRpcRequest::SwarmStatus);
            let msg: String = match resp {
                AgentRpcResponse::SwarmState(st) => format!(
                    "Swarm `{}` — {} member(s), {} board post(s)",
                    st.get_title(),
                    st.get_members().len(),
                    st.get_board().len()
                ),
                other => format!("Swarm status: {other:?}"),
            };
            Ok(handled_notice(&active_id, msg))
        }
        ParsedChatModeCommand::SwarmTitle(title) => {
            let _: AgentRpcResponse =
                controller
                    .engine()
                    .dispatch_rpc(AgentRpcRequest::SwarmDispatch {
                        command: SwarmCommand::Title(title.clone()),
                        actor: CMD_LOCAL_ORIGIN_DEVICE.to_string(),
                    });
            if let Some(thread) = controller.active_thread_mut() {
                let _: &mut ConversationThread =
                    thread.set_chat_execution_mode(ChatExecutionMode::Swarm {
                        title: title.clone(),
                        board_open: true,
                    });
            }
            let _: Result<(), String> = controller.persist_threads();
            Ok(handled_notice(
                &active_id,
                format!("Swarm title set to `{title}`"),
            ))
        }
        ParsedChatModeCommand::SwarmStop => {
            if let Some(thread) = controller.active_thread_mut() {
                let _: &mut ConversationThread =
                    thread.set_chat_execution_mode(ChatExecutionMode::Standard);
            }
            let _: Result<(), String> = controller.persist_threads();
            Ok(handled_notice(
                &active_id,
                "Stopped Swarm mode.".to_string(),
            ))
        }
        ParsedChatModeCommand::GoalStart {
            objective,
            max_iterations,
        } => {
            if let Some(thread) = controller.active_thread_mut() {
                let _: &mut ConversationThread =
                    thread.set_chat_execution_mode(ChatExecutionMode::Goal {
                        objective: objective.clone(),
                        iteration: 1,
                        max_iterations,
                        verified: false,
                    });
            }
            let _: Result<(), String> = controller.persist_threads();
            if objective.trim().is_empty() {
                Ok(handled_notice(
                    &active_id,
                    "Goal mode initialized.".to_string(),
                ))
            } else {
                Ok(SlashDispatchOutcome::DispatchPrompt { prompt: objective })
            }
        }
        ParsedChatModeCommand::GoalStatus => {
            let mode_txt: String = controller
                .active_thread()
                .map(|t: &ConversationThread| format!("{:?}", t.get_chat_execution_mode()))
                .unwrap_or_default();
            Ok(handled_notice(&active_id, format!("Goal mode: {mode_txt}")))
        }
        ParsedChatModeCommand::GoalCancel => {
            if let Some(thread) = controller.active_thread_mut() {
                let _: &mut ConversationThread =
                    thread.set_chat_execution_mode(ChatExecutionMode::Standard);
            }
            let _: Result<(), String> = controller.persist_threads();
            Ok(handled_notice(
                &active_id,
                "Cancelled Goal mode.".to_string(),
            ))
        }
        ParsedChatModeCommand::LoopStart {
            prompt,
            interval_secs,
            max_iterations,
        } => {
            let next_tick: u64 =
                AgentRuntimeEngine::current_epoch_secs().saturating_add(interval_secs);
            if let Some(thread) = controller.active_thread_mut() {
                let _: &mut ConversationThread =
                    thread.set_chat_execution_mode(ChatExecutionMode::Loop {
                        prompt: prompt.clone(),
                        interval_secs,
                        max_iterations,
                        completed_runs: 0,
                        next_tick_epoch_secs: next_tick,
                    });
            }
            let _: Result<(), String> = controller.persist_threads();
            Ok(handled_notice(
                &active_id,
                format!("Loop configured every {interval_secs}s (max {max_iterations}): {prompt}"),
            ))
        }
        ParsedChatModeCommand::LoopStatus => {
            let mode_txt: String = controller
                .active_thread()
                .map(|t: &ConversationThread| format!("{:?}", t.get_chat_execution_mode()))
                .unwrap_or_default();
            Ok(handled_notice(&active_id, format!("Loop mode: {mode_txt}")))
        }
        ParsedChatModeCommand::LoopStop => {
            if let Some(thread) = controller.active_thread_mut() {
                let _: &mut ConversationThread =
                    thread.set_chat_execution_mode(ChatExecutionMode::Standard);
            }
            let _: Result<(), String> = controller.persist_threads();
            Ok(handled_notice(&active_id, "Stopped Loop mode.".to_string()))
        }
    }
}

/// Executes `/sandbox [status|mode <m> [--confirm]|audit|check <path>]`.
///
/// # Arguments
///
/// - `&mut AgentSessionController` - Active session controller.
/// - `Option<&str>` - Optional sandbox subcommand arguments.
///
/// # Returns
///
/// - `Result<SlashDispatchOutcome, String>` - Handled sandbox report or validation error.
pub(crate) fn exec_sandbox_command(
    controller: &mut AgentSessionController,
    arg: Option<&str>,
) -> Result<SlashDispatchOutcome, String> {
    let active_id: String = controller.active_thread_id().to_string();
    let raw: &str = arg.unwrap_or("").trim();
    let mut parts: SplitWhitespace<'_> = raw.split_whitespace();
    let sub: &str = parts.next().unwrap_or(SUB_STATUS);
    if sub.eq_ignore_ascii_case(SUB_STATUS) {
        let snap: SandboxStatusSnapshot = controller.engine().sandbox_engine().status(32);
        return Ok(handled_notice(
            &active_id,
            format!(
                "Sandbox mode: {} | Backend: {} ({}) | Allowed: {} | Denied: {}",
                snap.get_policy().get_mode().as_str(),
                snap.get_capabilities().get_backend().as_str(),
                snap.get_capabilities().get_isolation_level().as_str(),
                snap.get_total_allowed(),
                snap.get_total_denied()
            ),
        ));
    }
    if sub.eq_ignore_ascii_case(SUB_MODE) {
        let mode_raw: &str = parts
            .next()
            .ok_or_else(|| "Usage: /sandbox mode <read_only|workspace_write|restricted|full_access|disabled> [--confirm]".to_string())?;
        let mode: SandboxMode = SandboxMode::parse(mode_raw)
            .ok_or_else(|| format!("Unknown sandbox mode `{mode_raw}`"))?;
        let confirmed: bool = parts.any(|tok: &str| {
            tok.eq_ignore_ascii_case(FLAG_CONFIRM) || tok.eq_ignore_ascii_case(WORD_CONFIRM)
        });
        let applied: SandboxPolicy = controller.set_sandbox_mode(mode, confirmed)?;
        return Ok(handled_notice(
            &active_id,
            format!("Sandbox mode updated to `{}`.", applied.get_mode().as_str()),
        ));
    }
    if sub.eq_ignore_ascii_case(SUB_AUDIT) {
        let snap: SandboxStatusSnapshot = controller.engine().sandbox_engine().status(32);
        let mut lines: Vec<String> = Vec::new();
        for entry in snap.get_recent_audit().iter().rev().take(15) {
            lines.push(format!(
                "#{} [{}] {} {} — {}",
                entry.get_seq(),
                entry.get_verdict().as_str(),
                entry.get_action(),
                entry.get_target(),
                entry.get_reason()
            ));
        }
        let body: String = if lines.is_empty() {
            "No sandbox audit entries recorded.".to_string()
        } else {
            lines.join("\n")
        };
        return Ok(handled_notice(&active_id, body));
    }
    if sub.eq_ignore_ascii_case(SUB_CHECK) {
        let target: &str = parts
            .next()
            .ok_or_else(|| "Usage: /sandbox check <path>".to_string())?;
        let decision: SandboxDecision = controller
            .engine()
            .sandbox_engine()
            .check_path(Path::new(target), SandboxAccessKind::Write);
        return Ok(handled_notice(
            &active_id,
            format!(
                "Sandbox write check `{target}`: {} ({}) — {}",
                decision.get_verdict().as_str(),
                decision.get_rule(),
                decision.get_reason()
            ),
        ));
    }
    if let Some(direct_mode) = SandboxMode::parse(sub) {
        let confirmed: bool = parts.any(|tok: &str| {
            tok.eq_ignore_ascii_case(FLAG_CONFIRM) || tok.eq_ignore_ascii_case(WORD_CONFIRM)
        });
        let applied: SandboxPolicy = controller.set_sandbox_mode(direct_mode, confirmed)?;
        return Ok(handled_notice(
            &active_id,
            format!("Sandbox mode updated to `{}`.", applied.get_mode().as_str()),
        ));
    }
    Err(format!("Unknown sandbox subcommand `{sub}`"))
}

/// Executes `/plugins [list|enable <id>|disable <id>]`.
///
/// # Arguments
///
/// - `&mut AgentSessionController` - Active session controller.
/// - `Option<&str>` - Optional plugins subcommand arguments.
///
/// # Returns
///
/// - `Result<SlashDispatchOutcome, String>` - Handled plugin listing or toggle confirmation.
pub(crate) fn exec_plugins_command(
    controller: &mut AgentSessionController,
    arg: Option<&str>,
) -> Result<SlashDispatchOutcome, String> {
    let active_id: String = controller.active_thread_id().to_string();
    let raw: &str = arg.unwrap_or("").trim();
    let mut parts: SplitWhitespace<'_> = raw.split_whitespace();
    let sub: &str = parts.next().unwrap_or(SUB_LIST);
    if sub.eq_ignore_ascii_case(SUB_LIST) {
        let snaps: Vec<PluginStatusSnapshot> =
            AgentSafeSync::rwlock_read(controller.plugin_registry()).snapshots();
        let mut lines: Vec<String> = Vec::with_capacity(snaps.len());
        for s in snaps.iter() {
            let state: &str = if s.get_enabled() {
                "enabled"
            } else {
                "disabled"
            };
            lines.push(format!(
                "  {} [{}] — {}",
                s.get_manifest().get_id(),
                state,
                s.get_manifest().get_name()
            ));
        }
        return Ok(handled_notice(&active_id, lines.join("\n")));
    }
    if sub.eq_ignore_ascii_case(SUB_ENABLE) {
        let pid: &str = parts
            .next()
            .ok_or_else(|| "Usage: /plugins enable <plugin_id>".to_string())?;
        let cfg: PluginRegistryConfig = {
            let mut guard: RwLockWriteGuard<'_, PluginRegistry> =
                AgentSafeSync::rwlock_write(controller.plugin_registry());
            guard
                .enable_plugin(pid)
                .map_err(|err: PluginActionError| format!("{err:?}"))?;
            guard.export_config()
        };
        let _: &mut ClientConfigBundle = controller.config_bundle_mut().set_plugins(cfg);
        let _: Result<(), String> = controller.persist_config();
        return Ok(handled_notice(
            &active_id,
            format!("Enabled plugin `{pid}`."),
        ));
    }
    if sub.eq_ignore_ascii_case(SUB_DISABLE) {
        let pid: &str = parts
            .next()
            .ok_or_else(|| "Usage: /plugins disable <plugin_id>".to_string())?;
        let cfg: PluginRegistryConfig = {
            let mut guard: RwLockWriteGuard<'_, PluginRegistry> =
                AgentSafeSync::rwlock_write(controller.plugin_registry());
            guard
                .disable_plugin(pid)
                .map_err(|err: PluginActionError| format!("{err:?}"))?;
            guard.export_config()
        };
        let _: &mut ClientConfigBundle = controller.config_bundle_mut().set_plugins(cfg);
        let _: Result<(), String> = controller.persist_config();
        return Ok(handled_notice(
            &active_id,
            format!("Disabled plugin `{pid}`."),
        ));
    }
    Err(format!("Unknown plugins subcommand `{sub}`"))
}

/// Executes `/snapshot [label|save <label>|list|delete <id>]` and `/snapshots`.
///
/// # Arguments
///
/// - `&mut AgentSessionController` - Active session controller.
/// - `Option<&str>` - Optional snapshot subcommand or label.
///
/// # Returns
///
/// - `Result<SlashDispatchOutcome, String>` - Handled snapshot events or error.
pub(crate) fn exec_snapshot_command(
    controller: &mut AgentSessionController,
    arg: Option<&str>,
) -> Result<SlashDispatchOutcome, String> {
    let active_id: String = controller.active_thread_id().to_string();
    if controller.storage_paths().get_memory_only() {
        return Err(ERR_SNAPSHOT_MEMORY_ONLY.to_string());
    }
    let data_dir: PathBuf = controller.storage_paths().get_data_dir().clone();
    let raw: &str = arg.unwrap_or("").trim();
    if raw.eq_ignore_ascii_case(SUB_LIST) {
        let list: Vec<SessionSnapshotSummary> =
            SessionWorkspaceServices::list_snapshots(&data_dir, &active_id);
        let body: String = if list.is_empty() {
            "No snapshots saved for this thread.".to_string()
        } else {
            list.iter()
                .enumerate()
                .map(|(i, s): (usize, &SessionSnapshotSummary)| {
                    format!(
                        "{}. {} ({}, {} msg) — {}",
                        i + 1,
                        s.get_id(),
                        s.get_created_at(),
                        s.get_message_count(),
                        s.get_label()
                    )
                })
                .collect::<Vec<String>>()
                .join("\n")
        };
        return Ok(handled_notice(&active_id, body));
    }
    let mut parts: SplitWhitespace<'_> = raw.split_whitespace();
    let first: &str = parts.next().unwrap_or("");
    if first.eq_ignore_ascii_case(SUB_DELETE) {
        let selector: &str = parts
            .next()
            .ok_or_else(|| "Usage: /snapshot delete <id|latest|N>".to_string())?;
        let (removed, _): (SessionSnapshotRecord, SessionSnapshotBundle) =
            SessionSnapshotStore::delete(&data_dir, &active_id, selector)?;
        return Ok(handled_notice(
            &active_id,
            format!(
                "Deleted snapshot `{}` ({}).",
                removed.get_id(),
                removed.get_label()
            ),
        ));
    }
    let label: &str = if first.eq_ignore_ascii_case(SUB_SAVE) {
        raw.get(first.len()..).unwrap_or("").trim()
    } else {
        raw
    };
    let thread: ConversationThread = controller
        .active_thread()
        .cloned()
        .ok_or_else(|| ERR_THREAD_NOT_FOUND.to_string())?;
    let record: SessionSnapshotRecord = SessionWorkspaceServices::create_snapshot(
        &data_dir,
        &thread,
        label,
        SessionSnapshotTrigger::Manual,
        DEFAULT_SNAPSHOT_MAX_KEEP,
    )?;
    let summary: SessionSnapshotSummary = record.to_summary();
    Ok(SlashDispatchOutcome::Handled {
        events: vec![SessionEvent::SnapshotCreated {
            thread_id: active_id,
            summary,
        }],
        should_exit: false,
    })
}

/// Executes `/charter [status|goal <text>|clear]`.
///
/// # Arguments
///
/// - `&mut AgentSessionController` - Active session controller.
/// - `Option<&str>` - Optional charter subcommand.
///
/// # Returns
///
/// - `Result<SlashDispatchOutcome, String>` - Handled charter event or error.
pub(crate) fn exec_charter_command(
    controller: &mut AgentSessionController,
    arg: Option<&str>,
) -> Result<SlashDispatchOutcome, String> {
    let active_id: String = controller.active_thread_id().to_string();
    let raw: &str = arg.unwrap_or("").trim();
    if raw.is_empty() || raw.eq_ignore_ascii_case(SUB_STATUS) {
        let charter: TaskCharter = controller
            .active_thread()
            .map(|t: &ConversationThread| t.get_task_charter().clone())
            .unwrap_or_default();
        let summary: String = if charter.has_active_content() {
            charter.render_mission_anchor(512)
        } else {
            "Mission charter is empty.".to_string()
        };
        return Ok(handled_notice(&active_id, summary));
    }
    if raw.eq_ignore_ascii_case(SUB_CLEAR) {
        if let Some(thread) = controller.active_thread_mut() {
            let _: &mut ConversationThread = thread.set_task_charter(TaskCharter::default());
        }
        let _: Result<(), String> = controller.persist_threads();
        return Ok(handled_notice(
            &active_id,
            "Cleared Mission Charter.".to_string(),
        ));
    }
    let goal_text: &str = raw
        .strip_prefix(SUB_GOAL)
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty())
        .unwrap_or(raw);
    let updated: TaskCharter = if let Some(thread) = controller.active_thread_mut() {
        let _: bool = thread.get_mut_task_charter().update_goal(goal_text);
        thread.get_task_charter().clone()
    } else {
        TaskCharter::default()
    };
    let _: Result<(), String> = controller.persist_threads();
    Ok(SlashDispatchOutcome::Handled {
        events: vec![SessionEvent::CharterUpdated {
            thread_id: active_id,
            charter: updated,
        }],
        should_exit: false,
    })
}

/// Executes `/host [start [bind] [token]|stop|status|uri]`.
///
/// # Arguments
///
/// - `&mut AgentSessionController` - Active session controller.
/// - `Option<String>` - Optional bind address or subcommand keyword.
/// - `Option<String>` - Optional pairing bearer token.
///
/// # Returns
///
/// - `Result<SlashDispatchOutcome, String>` - Handled host status/start/stop notice or error.
pub(crate) fn exec_host_command(
    controller: &mut AgentSessionController,
    bind_or_sub: Option<String>,
    token_opt: Option<String>,
) -> Result<SlashDispatchOutcome, String> {
    let active_id: String = controller.active_thread_id().to_string();
    let first: String = bind_or_sub.unwrap_or_default();
    let trimmed: &str = first.trim();
    if trimmed.eq_ignore_ascii_case(SUB_STOP) {
        let stopped: bool = controller.remote_coordinator_mut().stop_local_host();
        return Ok(handled_notice(
            &active_id,
            if stopped {
                "Stopped local peer bridge host.".to_string()
            } else {
                "Local peer bridge host was not running.".to_string()
            },
        ));
    }
    if trimmed.eq_ignore_ascii_case(SUB_STATUS) {
        let endpoint: Option<String> = controller.remote_coordinator().local_host_endpoint();
        return Ok(handled_notice(
            &active_id,
            match endpoint {
                Some(ep) => format!("Local peer bridge host listening on {ep}"),
                None => "Local peer bridge host is stopped.".to_string(),
            },
        ));
    }
    if trimmed.eq_ignore_ascii_case(SUB_URI) {
        let uri: String = controller
            .remote_coordinator()
            .local_host_pairing_uri()
            .ok_or_else(|| ERR_LOCAL_HOST_NOT_RUNNING.to_string())?;
        return Ok(handled_notice(&active_id, uri));
    }
    let bind_addr: String = if trimmed.is_empty() || trimmed.eq_ignore_ascii_case(SUB_START) {
        DEFAULT_LOCAL_HOST_BIND_ADDR.to_string()
    } else {
        trimmed.to_string()
    };
    let token: String = token_opt.unwrap_or_else(|| {
        AgentConfigStore::resolve_secret_value(
            controller
                .config_bundle()
                .get_peer()
                .get_pairing_token_ref(),
            controller.secrets_vault(),
        )
    });
    let cfg: ResolvedSessionConfig = controller.resolve_effective_config(&active_id);
    let engine: AgentRuntimeEngine = controller.engine().clone();
    let registry: Arc<RwLock<PluginRegistry>> = Arc::clone(controller.plugin_registry());
    let blackboard: CoordinationBlackboard = controller.blackboard().clone();
    let models: ModelConfigStore = controller.config_bundle().get_models().clone();
    let vault: SecretVaultStore = controller.secrets_vault().clone();
    let host_cfg: LocalHostStartConfig = LocalHostStartConfig::new(
        bind_addr,
        token,
        cfg.get_model_profile_id().clone(),
        cfg.get_permission_mode(),
    );
    let endpoint: String = controller
        .remote_coordinator_mut()
        .start_local_host(engine, registry, blackboard, &models, &vault, host_cfg)?;
    let uri_line: String = controller
        .remote_coordinator()
        .local_host_pairing_uri()
        .unwrap_or_default();
    Ok(handled_notice(
        &active_id,
        format!("Started local peer bridge host at {endpoint}\nPairing URI: {uri_line}"),
    ))
}
