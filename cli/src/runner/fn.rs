use super::*;

/// Resolves the default local workspace root from CLI overrides or the current process working directory.
///
/// # Arguments
///
/// - `&CliArgs` - Parsed CLI arguments.
///
/// # Returns
///
/// - `PathBuf` - Effective workspace root directory.
pub(crate) fn resolve_workspace_root(args: &CliArgs) -> PathBuf {
    if let Some(explicit) = args.try_get_workspace() {
        return explicit.to_path_buf();
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        env::current_dir().unwrap_or_else(|_: io::Error| PathBuf::from(FALLBACK_WORKSPACE_DIR))
    }
    #[cfg(target_arch = "wasm32")]
    {
        PathBuf::from(FALLBACK_WORKSPACE_DIR)
    }
}

/// Boots [`AgentSessionController`] configured according to all global flags in `args`.
///
/// # Arguments
///
/// - `&CliArgs` - Parsed CLI options (`--workspace`, `--config-dir`, `--mode`, `--yolo`, `--model`, `--thread`, `--new`, `--continue`).
///
/// # Returns
///
/// - `Result<AgentSessionController, String>` - Ready headless session controller or bootstrap diagnostic.
pub(crate) fn boot_controller_from_args(args: &CliArgs) -> Result<AgentSessionController, String> {
    let workspace_root: PathBuf = resolve_workspace_root(args);
    let storage_paths: PersistentStoragePaths = match args.try_get_config_dir() {
        Some(dir) => PersistentStoragePaths::from_config_dir(dir),
        None => PersistentStoragePaths::default_platform(),
    };
    let user_home: Option<PathBuf> = if args.try_get_config_dir().is_some() {
        None
    } else {
        AgentConfigStore::resolve_persistent_home_dir()
    };
    let perm_override: Option<PermissionMode> = if args.get_yolo() {
        Some(PermissionMode::Yolo)
    } else {
        args.try_get_permission_mode()
    };
    let model_override: Option<String> = args.try_get_model().map(str::to_string);
    let switching_thread: bool = args.get_new_session() || args.try_get_thread_id().is_some();
    let mut opts: SessionBootOptions =
        SessionBootOptions::new(storage_paths, workspace_root.clone());
    let _: &mut SessionBootOptions = opts
        .set_user_home(user_home)
        .set_platform(AgentRuntimeEngine::detect_host_platform())
        .set_permission_mode_override(if switching_thread {
            None
        } else {
            perm_override
        })
        .set_model_profile_override(if switching_thread {
            None
        } else {
            model_override.clone()
        });
    let mut controller: AgentSessionController = AgentSessionController::boot(opts)?;
    if args.get_new_session() {
        let _: String = controller.create_thread(None);
    } else if let Some(tid) = args.try_get_thread_id() {
        controller.switch_thread(tid)?;
    }
    if args.try_get_workspace().is_some() {
        let ws_str: String = workspace_root.to_string_lossy().trim().to_string();
        if !ws_str.is_empty() {
            if let Some(thread) = controller.active_thread_mut() {
                let _: &mut ConversationThread = thread.set_workspace_path(Some(ws_str));
            }
            controller
                .engine()
                .set_workspace_root(workspace_root.clone());
            controller
                .engine()
                .sync_sandbox_workspace_root(&workspace_root);
        }
    }
    if switching_thread && let Some(perm) = perm_override {
        let _: Vec<SessionEvent> = controller.set_permission_mode(perm);
    }
    if let Some(ref model_q) = model_override
        && let Some(thread) = controller.active_thread_mut()
    {
        let _: &mut ConversationThread = thread.set_model_profile_id(Some(model_q.clone()));
    }
    Ok(controller)
}

/// Executes a single streaming agent turn loop on `controller`, rendering live events, handling interactive approvals (or blocking in `--non-interactive`), and observing optional Ctrl-C cancellation.
///
/// # Arguments
///
/// - `&mut AgentSessionController` - Active headless session controller.
/// - `&CliArgs` - Parsed CLI flags controlling `--non-interactive` and `--yolo`.
/// - `&mut TerminalRenderer` - Stateful terminal renderer.
/// - `(&mut R, &mut W, &mut E)` - Tuple of `(stdin, stdout, stderr)` I/O streams.
/// - `Vec<SessionEvent>` - Initial events emitted when the turn started.
/// - `Option<&Arc<AtomicBool>>` - Optional cooperative Ctrl-C interrupt flag.
///
/// # Returns
///
/// - `TurnExecutionReport` - Final turn disposition, assistant text, pending approvals, and recorded events.
pub(crate) fn drive_active_turn_loop<R, W, E>(
    controller: &mut AgentSessionController,
    args: &CliArgs,
    renderer: &mut TerminalRenderer,
    streams: (&mut R, &mut W, &mut E),
    initial_events: Vec<SessionEvent>,
    cancel_signal: Option<&Arc<AtomicBool>>,
) -> TurnExecutionReport
where
    R: BufRead,
    W: Write,
    E: Write,
{
    let (stdin, stdout, stderr): (&mut R, &mut W, &mut E) = streams;
    let mut report: TurnExecutionReport = TurnExecutionReport::default();
    let active_tid: String = controller.active_thread_id().to_string();
    if let Some(lease) = controller
        .remote_coordinator()
        .active_lease_for_thread(&active_tid)
        .cloned()
    {
        let peer_name: String = controller
            .remote_coordinator()
            .find_peer(lease.get_peer_id())
            .map(|p: &PairedPcProfile| p.get_name().clone())
            .unwrap_or_else(|| lease.get_peer_id().clone());
        let _: Result<(), String> =
            renderer.render_ephemeral_badge(stderr, &peer_name, lease.get_lease_id());
    }
    let mut pending_queue: Vec<LlmPendingApproval> = Vec::new();
    for ev in initial_events.into_iter() {
        let _: Result<(), String> = renderer.render_event(stdout, stderr, &ev);
        absorb_turn_event(&mut report, &mut pending_queue, ev);
    }
    loop {
        if cancel_signal.is_some_and(|flag: &Arc<AtomicBool>| flag.load(Ordering::Acquire)) {
            let cancel_events: Vec<SessionEvent> = controller.cancel_active_turn();
            for ev in cancel_events.into_iter() {
                let _: Result<(), String> = renderer.render_event(stdout, stderr, &ev);
                absorb_turn_event(&mut report, &mut pending_queue, ev);
            }
            report.outcome = TurnLoopOutcome::Cancelled;
            break;
        }
        let batch: Vec<SessionEvent> = controller.poll_events();
        for ev in batch.into_iter() {
            let _: Result<(), String> = renderer.render_event(stdout, stderr, &ev);
            absorb_turn_event(&mut report, &mut pending_queue, ev);
        }
        let still_running: bool = !controller
            .turn_orchestrator()
            .running_thread_ids()
            .is_empty();
        if still_running {
            #[cfg(not(target_arch = "wasm32"))]
            {
                sleep(Duration::from_millis(TURN_POLL_INTERVAL_MS));
            }
            continue;
        }
        if !pending_queue.is_empty() {
            if args.get_non_interactive() && !args.get_yolo() {
                report.awaiting_approval = true;
                report.pending_approvals = pending_queue;
                report.outcome = TurnLoopOutcome::ApprovalBlocked;
                break;
            }
            let mut denied_any: bool = false;
            let approvals_batch: Vec<LlmPendingApproval> = take(&mut pending_queue);
            for approval in approvals_batch.into_iter() {
                let decision: ApprovalPromptChoice = match InteractiveTerminal::prompt_approval(
                    stdin,
                    stderr,
                    &approval,
                    renderer.get_color_enabled(),
                ) {
                    Ok(choice) => choice,
                    Err(msg) => {
                        report.outcome = TurnLoopOutcome::Failed;
                        report.error = Some(msg);
                        return report;
                    }
                };
                let (approved, switch_yolo, bypass_sb): (bool, bool, bool) = match decision {
                    ApprovalPromptChoice::Approve => (true, false, false),
                    ApprovalPromptChoice::ApproveBypassSandbox => (true, false, true),
                    ApprovalPromptChoice::YoloThread => (true, true, false),
                    ApprovalPromptChoice::Deny | ApprovalPromptChoice::InspectJson => {
                        denied_any = true;
                        (false, false, false)
                    }
                };
                match controller.resolve_approval(
                    approval.get_approval_id(),
                    approved,
                    switch_yolo,
                    bypass_sb,
                ) {
                    Ok(res_events) => {
                        for ev in res_events.into_iter() {
                            let _: Result<(), String> = renderer.render_event(stdout, stderr, &ev);
                            absorb_turn_event(&mut report, &mut pending_queue, ev);
                        }
                    }
                    Err(msg) => {
                        report.outcome = TurnLoopOutcome::Failed;
                        report.error = Some(msg);
                        return report;
                    }
                }
            }
            if !controller
                .turn_orchestrator()
                .running_thread_ids()
                .is_empty()
            {
                report.awaiting_approval = false;
                continue;
            }
            if denied_any {
                report.awaiting_approval = false;
                report.outcome = TurnLoopOutcome::ApprovalBlocked;
                break;
            }
        }
        break;
    }
    let _: Result<(), String> = controller.persist_threads();
    report
}

/// Updates `report` and `pending_queue` from a single observed [`SessionEvent`].
///
/// # Arguments
///
/// - `&mut TurnExecutionReport` - Mutable turn report accumulator.
/// - `&mut Vec<LlmPendingApproval>` - Pending approval queue for the active turn.
/// - `SessionEvent` - Observed session event.
pub(crate) fn absorb_turn_event(
    report: &mut TurnExecutionReport,
    pending_queue: &mut Vec<LlmPendingApproval>,
    event: SessionEvent,
) {
    match &event {
        SessionEvent::TextDelta { delta, .. } => {
            report.content.push_str(delta);
        }
        SessionEvent::ApprovalRequired { approval, .. } => {
            report.awaiting_approval = true;
            pending_queue.push(approval.clone());
        }
        SessionEvent::TurnCompleted {
            assistant_markdown,
            awaiting_approval,
            ..
        } => {
            if !assistant_markdown.is_empty() {
                report.content = assistant_markdown.clone();
            }
            report.awaiting_approval = *awaiting_approval;
            if !awaiting_approval {
                report.outcome = TurnLoopOutcome::Completed;
            }
        }
        SessionEvent::TurnFailed { error, .. } => {
            report.outcome = TurnLoopOutcome::Failed;
            report.error = Some(error.clone());
        }
        SessionEvent::TurnCancelled { .. } => {
            report.outcome = TurnLoopOutcome::Cancelled;
        }
        _ => {}
    }
    report.events.push(event);
}

/// Executes a one-shot `run` command (inline prompt or stdin) and emits final human or JSON output.
///
/// # Arguments
///
/// - `&mut AgentSessionController` - Active headless session controller.
/// - `&CliArgs` - Parsed CLI options.
/// - `Option<&str>` - Optional inline prompt text.
/// - `bool` - When `true`, reads prompt text from `stdin`.
/// - `&mut TerminalRenderer` - Stateful terminal renderer.
/// - `(&mut R, &mut W, &mut E)` - Tuple of `(stdin, stdout, stderr)` I/O streams.
/// - `Option<&Arc<AtomicBool>>` - Optional cooperative Ctrl-C flag.
///
/// # Returns
///
/// - `i32` - Deterministic CLI exit code (`0`, `1`, `2`, `3`, or `130`).
pub(crate) fn execute_one_shot_run<R, W, E>(
    controller: &mut AgentSessionController,
    args: &CliArgs,
    inline_prompt: Option<&str>,
    read_stdin: bool,
    renderer: &mut TerminalRenderer,
    streams: (&mut R, &mut W, &mut E),
    cancel_signal: Option<&Arc<AtomicBool>>,
) -> i32
where
    R: BufRead,
    W: Write,
    E: Write,
{
    let (stdin, stdout, stderr): (&mut R, &mut W, &mut E) = streams;
    let prompt_text: String = if read_stdin || inline_prompt.is_none() {
        match InteractiveTerminal::read_all_stdin(stdin) {
            Ok(txt) => txt,
            Err(msg) => return emit_remote_error(renderer, stdout, stderr, &msg),
        }
    } else {
        inline_prompt.unwrap_or("").to_string()
    };
    if prompt_text.trim().is_empty() {
        let _: Result<(), String> =
            write_line_flushed(stderr, &format!("error: {ERR_EMPTY_PROMPT}"));
        return EXIT_USAGE_ERROR;
    }
    let initial_events: Vec<SessionEvent> =
        match SlashCommandRouter::parse_and_execute(controller, &prompt_text) {
            Ok(SlashDispatchOutcome::Handled { events, .. }) => {
                if controller
                    .turn_orchestrator()
                    .running_thread_ids()
                    .is_empty()
                {
                    let mut combined: Vec<String> = Vec::new();
                    for ev in events.iter() {
                        let _: Result<(), String> = renderer.render_event(stdout, stderr, ev);
                        if let SessionEvent::Notice { message, .. } = ev {
                            combined.push(message.clone());
                        }
                    }
                    if renderer.get_format() == CliOutputFormat::Json {
                        let payload: RunJsonOutput = RunJsonOutput {
                            ok: true,
                            exit_code: EXIT_OK,
                            thread_id: controller.active_thread_id().to_string(),
                            content: combined.join("\n"),
                            awaiting_approval: false,
                            pending_approvals: Vec::new(),
                            error: None,
                            events,
                        };
                        let _: Result<(), String> =
                            emit_serializable_or_human(renderer, stdout, &payload, "");
                    }
                    let _: Result<(), String> = controller.persist_threads();
                    return EXIT_OK;
                }
                events
            }
            Ok(SlashDispatchOutcome::DispatchPrompt { prompt }) => {
                match controller.submit_prompt(&prompt, Vec::new()) {
                    Ok(ev) => ev,
                    Err(msg) => return emit_remote_error(renderer, stdout, stderr, &msg),
                }
            }
            Err(msg) => return emit_remote_error(renderer, stdout, stderr, &msg),
        };
    let report: TurnExecutionReport = drive_active_turn_loop(
        controller,
        args,
        renderer,
        (stdin, stdout, stderr),
        initial_events,
        cancel_signal,
    );
    let exit_code: i32 = match report.outcome {
        TurnLoopOutcome::Completed => EXIT_OK,
        TurnLoopOutcome::Failed => EXIT_RUNTIME_ERROR,
        TurnLoopOutcome::Cancelled => EXIT_CANCELLED,
        TurnLoopOutcome::ApprovalBlocked => EXIT_APPROVAL_REQUIRED,
    };
    if renderer.get_format() == CliOutputFormat::Json {
        let payload: RunJsonOutput = RunJsonOutput {
            ok: exit_code == EXIT_OK,
            exit_code,
            thread_id: controller.active_thread_id().to_string(),
            content: report.content,
            awaiting_approval: report.awaiting_approval,
            pending_approvals: report.pending_approvals,
            error: report.error,
            events: report.events,
        };
        if let Err(msg) = emit_serializable_or_human(renderer, stdout, &payload, "") {
            return emit_remote_error(renderer, stdout, stderr, &msg);
        }
    }
    exit_code
}

/// Runs the interactive `chat` REPL loop executing slash commands, prefix completion, streaming turns, and interactive approval prompts.
///
/// # Arguments
///
/// - `&mut AgentSessionController` - Active headless session controller.
/// - `&CliArgs` - Parsed CLI options.
/// - `&mut TerminalRenderer` - Stateful terminal renderer.
/// - `(&mut R, &mut W, &mut E)` - Tuple of `(stdin, stdout, stderr)` I/O streams.
/// - `Option<&Arc<AtomicBool>>` - Optional cooperative Ctrl-C interrupt flag.
///
/// # Returns
///
/// - `i32` - Deterministic exit code (`EXIT_OK` on `/exit` or EOF, or error code).
pub(crate) fn execute_interactive_repl<R, W, E>(
    controller: &mut AgentSessionController,
    args: &CliArgs,
    renderer: &mut TerminalRenderer,
    streams: (&mut R, &mut W, &mut E),
    cancel_signal: Option<&Arc<AtomicBool>>,
) -> i32
where
    R: BufRead,
    W: Write,
    E: Write,
{
    let (stdin, stdout, stderr): (&mut R, &mut W, &mut E) = streams;
    let catalog: Vec<CommandCatalogItem> = SlashCommandRouter::catalog();
    if renderer.get_format() == CliOutputFormat::Human && !renderer.get_quiet() {
        let _: Result<(), String> = write_line_flushed(stderr, REPL_WELCOME_BANNER);
    }
    loop {
        if let Some(flag) = cancel_signal {
            flag.store(false, Ordering::Release);
        }
        if renderer.get_format() == CliOutputFormat::Human && !renderer.get_quiet() {
            let _: Result<(), io::Error> = write!(stderr, "{REPL_PROMPT_PREFIX}");
            let _: Result<(), io::Error> = stderr.flush();
        }
        let line: String = match InteractiveTerminal::read_line(stdin) {
            Ok(Some(l)) => l,
            Ok(None) => break,
            Err(msg) => return emit_remote_error(renderer, stdout, stderr, &msg),
        };
        let trimmed: &str = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == SLASH_ROOT_HELP_QUERY
            || (trimmed.starts_with('/') && trimmed.ends_with(SLASH_HELP_SUFFIX))
        {
            let comp: String = InteractiveTerminal::format_slash_completions(trimmed, &catalog);
            let _: Result<(), String> = write_line_flushed(stdout, &comp);
            continue;
        }
        match SlashCommandRouter::parse_and_execute(controller, trimmed) {
            Ok(SlashDispatchOutcome::Handled {
                events,
                should_exit,
            }) => {
                if !controller
                    .turn_orchestrator()
                    .running_thread_ids()
                    .is_empty()
                {
                    let _: TurnExecutionReport = drive_active_turn_loop(
                        controller,
                        args,
                        renderer,
                        (stdin, stdout, stderr),
                        events,
                        cancel_signal,
                    );
                } else {
                    for ev in events.iter() {
                        let _: Result<(), String> = renderer.render_event(stdout, stderr, ev);
                    }
                }
                let _: Result<(), String> = controller.persist_threads();
                if should_exit {
                    break;
                }
            }
            Ok(SlashDispatchOutcome::DispatchPrompt { prompt }) => {
                match controller.submit_prompt(&prompt, Vec::new()) {
                    Ok(initial) => {
                        let _: TurnExecutionReport = drive_active_turn_loop(
                            controller,
                            args,
                            renderer,
                            (stdin, stdout, stderr),
                            initial,
                            cancel_signal,
                        );
                    }
                    Err(msg) => {
                        let _: Result<(), String> =
                            write_line_flushed(stderr, &format!("error: {msg}"));
                    }
                }
            }
            Err(msg) => {
                let _: Result<(), String> = write_line_flushed(stderr, &format!("error: {msg}"));
                if trimmed.starts_with('/') {
                    let matches: Vec<CommandCatalogItem> =
                        InteractiveTerminal::complete_slash_command(trimmed, &catalog);
                    if !matches.is_empty() {
                        let comp: String =
                            InteractiveTerminal::format_slash_completions(trimmed, &catalog);
                        let _: Result<(), String> = write_line_flushed(stderr, &comp);
                    }
                }
            }
        }
    }
    let _: Result<(), String> = controller.persist_threads();
    EXIT_OK
}

/// Executes `euv-agent-cli threads <subcommand>` operations against `controller`.
///
/// # Arguments
///
/// - `&mut AgentSessionController` - Active headless session controller.
/// - `&ThreadsSubcommand` - Parsed threads subcommand.
/// - `&TerminalRenderer` - Active terminal renderer.
/// - `&mut W` - Primary output stream.
/// - `&mut E` - Diagnostic output stream.
///
/// # Returns
///
/// - `i32` - Deterministic CLI exit code.
pub(crate) fn execute_threads_command<W, E>(
    controller: &mut AgentSessionController,
    sub: &ThreadsSubcommand,
    renderer: &TerminalRenderer,
    out: &mut W,
    err: &mut E,
) -> i32
where
    W: Write,
    E: Write,
{
    match sub {
        ThreadsSubcommand::List => {
            let active_id: String = controller.active_thread_id().to_string();
            let items: Vec<ThreadSummaryItem> = controller
                .threads()
                .iter()
                .map(|t: &ConversationThread| ThreadSummaryItem {
                    id: t.get_id().clone(),
                    title: t.get_title().clone(),
                    status: t.get_last_run_status().display_label().to_string(),
                    message_count: t.get_messages().len(),
                    updated_at: t.get_updated_at().clone(),
                    active: t.get_id().as_str() == active_id.as_str(),
                    parent_thread_id: t.try_get_parent_thread_id().clone(),
                })
                .collect();
            let human: String = items
                .iter()
                .map(|item: &ThreadSummaryItem| {
                    let mark: &str = if item.active { "*" } else { " " };
                    format!(
                        "{mark} {} [{}] ({} msg) — {}",
                        item.id, item.status, item.message_count, item.title
                    )
                })
                .collect::<Vec<String>>()
                .join("\n");
            let payload: ThreadListPayload = ThreadListPayload {
                active_thread_id: active_id,
                threads: items,
            };
            match emit_serializable_or_human(renderer, out, &payload, &human) {
                Ok(()) => EXIT_OK,
                Err(msg) => emit_remote_error(renderer, out, err, &msg),
            }
        }
        ThreadsSubcommand::Show { thread_id } => {
            let Some(thread) = controller.find_thread(thread_id) else {
                return emit_remote_error(
                    renderer,
                    out,
                    err,
                    &format!("{ERR_CLI_THREAD_NOT_FOUND}: `{thread_id}`"),
                );
            };
            let mut lines: Vec<String> = vec![
                format!("Thread: {} ({})", thread.get_id(), thread.get_title()),
                format!(
                    "Status: {} | Messages: {} | Updated: {}",
                    thread.get_last_run_status().display_label(),
                    thread.get_messages().len(),
                    thread.get_updated_at()
                ),
            ];
            if thread.get_messages().is_empty() {
                lines.push(MSG_THREAD_NO_MESSAGES.to_string());
            } else {
                for msg in thread.get_messages().iter() {
                    lines.push(format!(
                        "[{}] {}: {}",
                        msg.get_role().as_str(),
                        msg.get_author(),
                        msg.get_content()
                    ));
                }
            }
            match emit_serializable_or_human(renderer, out, thread, &lines.join("\n")) {
                Ok(()) => EXIT_OK,
                Err(msg) => emit_remote_error(renderer, out, err, &msg),
            }
        }
        ThreadsSubcommand::New { title } => {
            let tid: String = controller.create_thread(title.as_deref());
            let resolved_title: String = controller
                .find_thread(&tid)
                .map(|t: &ConversationThread| t.get_title().clone())
                .unwrap_or_default();
            let human: String = format!("Created thread `{tid}` ({resolved_title}).");
            let payload: ThreadCreatedPayload = ThreadCreatedPayload {
                ok: true,
                thread_id: tid,
                title: resolved_title,
            };
            match emit_serializable_or_human(renderer, out, &payload, &human) {
                Ok(()) => EXIT_OK,
                Err(msg) => emit_remote_error(renderer, out, err, &msg),
            }
        }
        ThreadsSubcommand::Delete { thread_id } => {
            if let Err(msg) = controller.delete_thread(thread_id) {
                return emit_remote_error(renderer, out, err, &msg);
            }
            let active_id: String = controller.active_thread_id().to_string();
            let human: String =
                format!("Deleted thread `{thread_id}` (active thread: `{active_id}`).");
            let payload: ThreadDeletedPayload = ThreadDeletedPayload {
                ok: true,
                deleted_thread_id: thread_id.clone(),
                active_thread_id: active_id,
            };
            match emit_serializable_or_human(renderer, out, &payload, &human) {
                Ok(()) => EXIT_OK,
                Err(msg) => emit_remote_error(renderer, out, err, &msg),
            }
        }
        ThreadsSubcommand::Export { thread_id, format } => {
            let target_id: String = thread_id
                .clone()
                .unwrap_or_else(|| controller.active_thread_id().to_string());
            let Some(thread) = controller.find_thread(&target_id).cloned() else {
                return emit_remote_error(
                    renderer,
                    out,
                    err,
                    &format!("{ERR_CLI_THREAD_NOT_FOUND}: `{target_id}`"),
                );
            };
            let ws_lbl: String = controller.status_snapshot().get_workspace_path().clone();
            let secrets: Vec<String> = controller.collect_known_secrets();
            let fmt_lower: String = format.trim().to_ascii_lowercase();
            let (is_json, export_payload): (bool, SanitizedExportPayload) = if fmt_lower
                == EXPORT_FMT_JSON
            {
                match SessionWorkspaceServices::export_thread_json(&thread, &ws_lbl, &secrets) {
                    Ok(p) => (true, p),
                    Err(msg) => return emit_remote_error(renderer, out, err, &msg),
                }
            } else if fmt_lower.is_empty()
                || fmt_lower == EXPORT_FMT_MARKDOWN
                || fmt_lower == EXPORT_FMT_MD
            {
                match SessionWorkspaceServices::export_thread_markdown(&thread, &ws_lbl, &secrets) {
                    Ok(p) => (false, p),
                    Err(msg) => return emit_remote_error(renderer, out, err, &msg),
                }
            } else {
                let _: Result<(), String> = write_line_flushed(
                    err,
                    &format!("error: {ERR_UNSUPPORTED_EXPORT_FORMAT}: `{format}`"),
                );
                return EXIT_USAGE_ERROR;
            };
            if renderer.get_format() == CliOutputFormat::Json {
                if is_json && let Ok(parsed) = from_str::<Value>(export_payload.as_str()) {
                    return match TerminalRenderer::render_json_value(out, &parsed) {
                        Ok(()) => EXIT_OK,
                        Err(msg) => emit_remote_error(renderer, out, err, &msg),
                    };
                }
                let wrapped: ThreadExportPayload = ThreadExportPayload {
                    ok: true,
                    thread_id: target_id,
                    format: if is_json {
                        EXPORT_FMT_JSON.to_string()
                    } else {
                        EXPORT_FMT_MARKDOWN.to_string()
                    },
                    content: export_payload.as_str().to_string(),
                };
                return match emit_serializable_or_human(renderer, out, &wrapped, "") {
                    Ok(()) => EXIT_OK,
                    Err(msg) => emit_remote_error(renderer, out, err, &msg),
                };
            }
            match write_line_flushed(out, export_payload.as_str()) {
                Ok(()) => EXIT_OK,
                Err(msg) => emit_remote_error(renderer, out, err, &msg),
            }
        }
    }
}

/// Executes `euv-agent-cli approvals <list|approve|deny>` operations against `controller`.
///
/// # Arguments
///
/// - `&mut AgentSessionController` - Active headless session controller.
/// - `&ApprovalsSubcommand` - Parsed approvals subcommand.
/// - `&TerminalRenderer` - Active terminal renderer.
/// - `&mut W` - Primary output stream.
/// - `&mut E` - Diagnostic output stream.
///
/// # Returns
///
/// - `i32` - Deterministic CLI exit code.
pub(crate) fn execute_approvals_command<W, E>(
    controller: &mut AgentSessionController,
    sub: &ApprovalsSubcommand,
    renderer: &TerminalRenderer,
    out: &mut W,
    err: &mut E,
) -> i32
where
    W: Write,
    E: Write,
{
    match sub {
        ApprovalsSubcommand::List => {
            let mut items: Vec<ApprovalPendingItem> = Vec::new();
            for (tid, appr) in controller.approval_coordinator().pending_approvals_all() {
                items.push(ApprovalPendingItem {
                    approval_id: appr.get_approval_id().clone(),
                    thread_id: Some(tid),
                    tool_name: appr.get_tool_name().clone(),
                    command_or_path: appr.get_command_or_path().clone(),
                    reason: appr.get_reason().clone(),
                    source: APPROVAL_SOURCE_TURN.to_string(),
                });
            }
            for eng in controller
                .engine()
                .permission_policy_snapshot()
                .get_pending()
                .iter()
            {
                let already: bool = items.iter().any(|it: &ApprovalPendingItem| {
                    it.approval_id.as_str() == eng.get_id().as_str()
                });
                if !already {
                    items.push(ApprovalPendingItem {
                        approval_id: eng.get_id().clone(),
                        thread_id: None,
                        tool_name: String::new(),
                        command_or_path: eng.get_command_or_path().clone(),
                        reason: eng.get_reason().clone(),
                        source: APPROVAL_SOURCE_ENGINE.to_string(),
                    });
                }
            }
            let human: String = if items.is_empty() {
                MSG_NO_PENDING_APPROVALS.to_string()
            } else {
                items
                    .iter()
                    .map(|it: &ApprovalPendingItem| {
                        format!(
                            "  {} [{}] `{}` — {}",
                            it.approval_id, it.source, it.command_or_path, it.reason
                        )
                    })
                    .collect::<Vec<String>>()
                    .join("\n")
            };
            let payload: ApprovalsListPayload = ApprovalsListPayload { pending: items };
            match emit_serializable_or_human(renderer, out, &payload, &human) {
                Ok(()) => EXIT_OK,
                Err(msg) => emit_remote_error(renderer, out, err, &msg),
            }
        }
        ApprovalsSubcommand::Approve {
            approval_id,
            bypass_sandbox,
        } => {
            let events: Vec<SessionEvent> =
                match controller.resolve_approval(approval_id, true, false, *bypass_sandbox) {
                    Ok(ev) => ev,
                    Err(msg) => return emit_remote_error(renderer, out, err, &msg),
                };
            let has_err: bool = events
                .iter()
                .any(|ev: &SessionEvent| matches!(ev, SessionEvent::Error { .. }));
            if has_err {
                let err_msg: String = events
                    .iter()
                    .find_map(|ev: &SessionEvent| match ev {
                        SessionEvent::Error { message, .. } => Some(message.clone()),
                        _ => None,
                    })
                    .unwrap_or_default();
                return emit_remote_error(renderer, out, err, &err_msg);
            }
            let human: String =
                format!("Approved `{approval_id}` (bypass_sandbox={bypass_sandbox}).");
            let payload: ApprovalActionPayload = ApprovalActionPayload {
                ok: true,
                approval_id: approval_id.clone(),
                decision: LABEL_APPROVAL_APPROVED.to_string(),
                bypass_sandbox: *bypass_sandbox,
                events,
            };
            match emit_serializable_or_human(renderer, out, &payload, &human) {
                Ok(()) => EXIT_OK,
                Err(msg) => emit_remote_error(renderer, out, err, &msg),
            }
        }
        ApprovalsSubcommand::Deny { approval_id } => {
            let events: Vec<SessionEvent> =
                match controller.resolve_approval(approval_id, false, false, false) {
                    Ok(ev) => ev,
                    Err(msg) => return emit_remote_error(renderer, out, err, &msg),
                };
            let has_err: bool = events
                .iter()
                .any(|ev: &SessionEvent| matches!(ev, SessionEvent::Error { .. }));
            if has_err {
                let err_msg: String = events
                    .iter()
                    .find_map(|ev: &SessionEvent| match ev {
                        SessionEvent::Error { message, .. } => Some(message.clone()),
                        _ => None,
                    })
                    .unwrap_or_default();
                return emit_remote_error(renderer, out, err, &err_msg);
            }
            let human: String = format!("Denied `{approval_id}`.");
            let payload: ApprovalActionPayload = ApprovalActionPayload {
                ok: true,
                approval_id: approval_id.clone(),
                decision: LABEL_APPROVAL_DENIED.to_string(),
                bypass_sandbox: false,
                events,
            };
            match emit_serializable_or_human(renderer, out, &payload, &human) {
                Ok(()) => EXIT_OK,
                Err(msg) => emit_remote_error(renderer, out, err, &msg),
            }
        }
    }
}

/// Executes `euv-agent-cli sandbox <status|set>` operations against `controller`.
///
/// # Arguments
///
/// - `&mut AgentSessionController` - Active headless session controller.
/// - `&SandboxSubcommand` - Parsed sandbox subcommand.
/// - `bool` - Whether `--confirm` was passed for elevated sandbox modes.
/// - `&TerminalRenderer` - Active terminal renderer.
/// - `&mut W` - Primary output stream.
/// - `&mut E` - Diagnostic output stream.
///
/// # Returns
///
/// - `i32` - Deterministic CLI exit code.
pub(crate) fn execute_sandbox_command<W, E>(
    controller: &mut AgentSessionController,
    sub: &SandboxSubcommand,
    confirmed: bool,
    renderer: &TerminalRenderer,
    out: &mut W,
    err: &mut E,
) -> i32
where
    W: Write,
    E: Write,
{
    match sub {
        SandboxSubcommand::Status => {
            let snap: SandboxStatusSnapshot = controller.engine().sandbox_engine().status(32);
            let human: String = format!(
                "Sandbox mode: {} | Backend: {} ({}) | Allowed: {} | Denied: {}",
                snap.get_policy().get_mode().as_str(),
                snap.get_capabilities().get_backend().as_str(),
                snap.get_capabilities().get_isolation_level().as_str(),
                snap.get_total_allowed(),
                snap.get_total_denied()
            );
            match emit_serializable_or_human(renderer, out, &snap, &human) {
                Ok(()) => EXIT_OK,
                Err(msg) => emit_remote_error(renderer, out, err, &msg),
            }
        }
        SandboxSubcommand::Set { mode } => {
            let Some(parsed_mode) = SandboxMode::parse(mode) else {
                let _: Result<(), String> = write_line_flushed(
                    err,
                    &format!("error: {ERR_UNKNOWN_SANDBOX_MODE}: `{mode}`"),
                );
                return EXIT_USAGE_ERROR;
            };
            let policy: SandboxPolicy = match controller.set_sandbox_mode(parsed_mode, confirmed) {
                Ok(p) => p,
                Err(msg) => return emit_remote_error(renderer, out, err, &msg),
            };
            let mode_str: String = policy.get_mode().as_str().to_string();
            let human: String = format!("Sandbox mode updated to `{mode_str}`.");
            let payload: SandboxSetPayload = SandboxSetPayload {
                ok: true,
                mode: mode_str,
                policy,
            };
            match emit_serializable_or_human(renderer, out, &payload, &human) {
                Ok(()) => EXIT_OK,
                Err(msg) => emit_remote_error(renderer, out, err, &msg),
            }
        }
    }
}

/// Executes `euv-agent-cli plugins <list|enable|disable>` operations against `controller`.
///
/// # Arguments
///
/// - `&mut AgentSessionController` - Active headless session controller.
/// - `&PluginsSubcommand` - Parsed plugins subcommand.
/// - `&TerminalRenderer` - Active terminal renderer.
/// - `&mut W` - Primary output stream.
/// - `&mut E` - Diagnostic output stream.
///
/// # Returns
///
/// - `i32` - Deterministic CLI exit code.
pub(crate) fn execute_plugins_command<W, E>(
    controller: &mut AgentSessionController,
    sub: &PluginsSubcommand,
    renderer: &TerminalRenderer,
    out: &mut W,
    err: &mut E,
) -> i32
where
    W: Write,
    E: Write,
{
    match sub {
        PluginsSubcommand::List => {
            let snaps: Vec<PluginStatusSnapshot> =
                AgentSafeSync::rwlock_read(controller.plugin_registry()).snapshots();
            let items: Vec<PluginSummaryItem> = snaps
                .iter()
                .map(|s: &PluginStatusSnapshot| PluginSummaryItem {
                    id: s.get_manifest().get_id().clone(),
                    name: s.get_manifest().get_name().clone(),
                    description: s.get_manifest().get_description().clone(),
                    enabled: s.get_enabled(),
                    locked: s.get_locked(),
                })
                .collect();
            let human: String = items
                .iter()
                .map(|it: &PluginSummaryItem| {
                    let st: &str = if it.enabled {
                        LABEL_PLUGIN_ENABLED
                    } else {
                        LABEL_PLUGIN_DISABLED
                    };
                    format!("  {} [{st}] — {}", it.id, it.name)
                })
                .collect::<Vec<String>>()
                .join("\n");
            let payload: PluginsListPayload = PluginsListPayload { plugins: items };
            match emit_serializable_or_human(renderer, out, &payload, &human) {
                Ok(()) => EXIT_OK,
                Err(msg) => emit_remote_error(renderer, out, err, &msg),
            }
        }
        PluginsSubcommand::Enable { plugin_id } => {
            let cfg_res: Result<PluginRegistryConfig, String> = {
                let mut guard: RwLockWriteGuard<'_, PluginRegistry> =
                    AgentSafeSync::rwlock_write(controller.plugin_registry());
                guard
                    .enable_plugin(plugin_id)
                    .map_err(|err_act: PluginActionError| format!("{err_act:?}"))
                    .map(|(): ()| guard.export_config())
            };
            let cfg: PluginRegistryConfig = match cfg_res {
                Ok(c) => c,
                Err(msg) => return emit_remote_error(renderer, out, err, &msg),
            };
            let _: &mut ClientConfigBundle = controller.config_bundle_mut().set_plugins(cfg);
            if let Err(msg) = controller.persist_config() {
                return emit_remote_error(renderer, out, err, &msg);
            }
            let human: String = format!("Enabled plugin `{plugin_id}`.");
            let payload: PluginTogglePayload = PluginTogglePayload {
                ok: true,
                plugin_id: plugin_id.clone(),
                enabled: true,
            };
            match emit_serializable_or_human(renderer, out, &payload, &human) {
                Ok(()) => EXIT_OK,
                Err(msg) => emit_remote_error(renderer, out, err, &msg),
            }
        }
        PluginsSubcommand::Disable { plugin_id } => {
            let cfg_res: Result<PluginRegistryConfig, String> = {
                let mut guard: RwLockWriteGuard<'_, PluginRegistry> =
                    AgentSafeSync::rwlock_write(controller.plugin_registry());
                guard
                    .disable_plugin(plugin_id)
                    .map_err(|err_act: PluginActionError| format!("{err_act:?}"))
                    .map(|(): ()| guard.export_config())
            };
            let cfg: PluginRegistryConfig = match cfg_res {
                Ok(c) => c,
                Err(msg) => return emit_remote_error(renderer, out, err, &msg),
            };
            let _: &mut ClientConfigBundle = controller.config_bundle_mut().set_plugins(cfg);
            if let Err(msg) = controller.persist_config() {
                return emit_remote_error(renderer, out, err, &msg);
            }
            let human: String = format!("Disabled plugin `{plugin_id}`.");
            let payload: PluginTogglePayload = PluginTogglePayload {
                ok: true,
                plugin_id: plugin_id.clone(),
                enabled: false,
            };
            match emit_serializable_or_human(renderer, out, &payload, &human) {
                Ok(()) => EXIT_OK,
                Err(msg) => emit_remote_error(renderer, out, err, &msg),
            }
        }
    }
}

/// Executes `euv-agent-cli mcp <list|status>` operations against `controller`.
///
/// # Arguments
///
/// - `&AgentSessionController` - Active headless session controller.
/// - `&TerminalRenderer` - Active terminal renderer.
/// - `&mut W` - Primary output stream.
/// - `&mut E` - Diagnostic output stream.
///
/// # Returns
///
/// - `i32` - Deterministic CLI exit code.
pub(crate) fn execute_mcp_command<W, E>(
    controller: &AgentSessionController,
    renderer: &TerminalRenderer,
    out: &mut W,
    err: &mut E,
) -> i32
where
    W: Write,
    E: Write,
{
    let servers: Vec<DiscoveredMcpServer> = controller
        .engine()
        .progressive_snapshot()
        .get_mcp_servers()
        .clone();
    let human: String = if servers.is_empty() {
        MSG_NO_MCP_SERVERS.to_string()
    } else {
        servers
            .iter()
            .map(|srv: &DiscoveredMcpServer| {
                let state: &str = if srv.get_disabled() {
                    LABEL_MCP_DISABLED
                } else {
                    LABEL_MCP_ENABLED
                };
                format!(
                    "  {} [{} / {}] {} ({})",
                    srv.get_name(),
                    srv.get_transport(),
                    state,
                    srv.get_command_or_url(),
                    srv.get_source_path()
                )
            })
            .collect::<Vec<String>>()
            .join("\n")
    };
    let payload: McpStatusPayload = McpStatusPayload {
        count: servers.len(),
        servers,
    };
    match emit_serializable_or_human(renderer, out, &payload, &human) {
        Ok(()) => EXIT_OK,
        Err(msg) => emit_remote_error(renderer, out, err, &msg),
    }
}

/// Dispatches parsed [`CliArgs`] with injected I/O streams, TTY flags, and an optional cooperative Ctrl-C flag.
///
/// # Arguments
///
/// - `Vec<String>` - CLI arguments excluding `argv[0]`.
/// - `(&mut R, &mut W, &mut E)` - Tuple of `(stdin, stdout, stderr)` I/O streams.
/// - `(bool, bool)` - Tuple `(stdin_is_tty, stdout_is_tty)` controlling piped stdin auto-detection and ANSI color defaults.
/// - `Option<&Arc<AtomicBool>>` - Optional cooperative Ctrl-C flag checked during turn execution.
///
/// # Returns
///
/// - `i32` - Deterministic CLI exit code (`0`, `1`, `2`, `3`, or `130`).
pub(crate) fn run_cli_with_context<R, W, E>(
    raw_args: Vec<String>,
    streams: (&mut R, &mut W, &mut E),
    tty_flags: (bool, bool),
    cancel_signal: Option<&Arc<AtomicBool>>,
) -> i32
where
    R: BufRead,
    W: Write,
    E: Write,
{
    let (stdin, stdout, stderr): (&mut R, &mut W, &mut E) = streams;
    let (stdin_is_tty, stdout_is_tty): (bool, bool) = tty_flags;
    let explicit_chat: bool = raw_args.iter().any(|tok: &String| tok == CMD_CHAT);
    let mut parsed: CliArgs = match CliArgs::parse_from_iter(raw_args) {
        Ok(a) => a,
        Err(msg) => {
            let _: Result<(), String> = write_line_flushed(stderr, &format!("error: {msg}"));
            let _: Result<(), String> = write_line_flushed(stderr, HINT_RUN_HELP);
            return EXIT_USAGE_ERROR;
        }
    };
    if !stdin_is_tty && !explicit_chat && *parsed.get_command() == CliCommand::Chat {
        let _: &mut CliArgs = parsed.set_command(CliCommand::Run {
            prompt: None,
            stdin: true,
        });
    }
    match parsed.get_command() {
        CliCommand::Version => {
            return match write_line_flushed(stdout, &CliArgs::render_version()) {
                Ok(()) => EXIT_OK,
                Err(_) => EXIT_RUNTIME_ERROR,
            };
        }
        CliCommand::Help => {
            return match write_line_flushed(stdout, &CliArgs::render_help()) {
                Ok(()) => EXIT_OK,
                Err(_) => EXIT_RUNTIME_ERROR,
            };
        }
        _ => {}
    }
    let color_enabled: bool =
        TerminalRenderer::should_enable_color(parsed.get_no_color(), stdout_is_tty);
    let mut renderer: TerminalRenderer = TerminalRenderer::new(
        parsed.get_output_format(),
        color_enabled,
        parsed.get_quiet(),
        parsed.get_verbose(),
    );
    let mut controller: AgentSessionController = match boot_controller_from_args(&parsed) {
        Ok(c) => c,
        Err(msg) => return emit_remote_error(&renderer, stdout, stderr, &msg),
    };
    match parsed.get_command().clone() {
        CliCommand::Version | CliCommand::Help => EXIT_OK,
        CliCommand::Status => {
            let snap: SessionStatusSnapshot = controller.status_snapshot();
            let human: String = renderer.render_status_snapshot(&snap);
            match emit_serializable_or_human(&renderer, stdout, &snap, &human) {
                Ok(()) => EXIT_OK,
                Err(msg) => emit_remote_error(&renderer, stdout, stderr, &msg),
            }
        }
        CliCommand::Threads(ref sub) => {
            execute_threads_command(&mut controller, sub, &renderer, stdout, stderr)
        }
        CliCommand::Models(ref sub) => {
            CliRemoteFlow::handle_models(&mut controller, sub, &renderer, stdout, stderr)
        }
        CliCommand::Peers(ref sub) => {
            CliRemoteFlow::handle_peers(&mut controller, sub, &renderer, stdout, stderr)
        }
        CliCommand::Host {
            bind_addr,
            token,
            show_qr,
        } => CliRemoteFlow::handle_host(
            &mut controller,
            bind_addr.as_deref(),
            token.as_deref(),
            show_qr,
            &renderer,
            stdout,
            stderr,
        ),
        CliCommand::Approvals(ref sub) => {
            execute_approvals_command(&mut controller, sub, &renderer, stdout, stderr)
        }
        CliCommand::Sandbox(ref sub) => execute_sandbox_command(
            &mut controller,
            sub,
            parsed.get_confirm(),
            &renderer,
            stdout,
            stderr,
        ),
        CliCommand::Plugins(ref sub) => {
            execute_plugins_command(&mut controller, sub, &renderer, stdout, stderr)
        }
        CliCommand::Mcp(_) => execute_mcp_command(&controller, &renderer, stdout, stderr),
        CliCommand::Run {
            prompt,
            stdin: use_stdin,
        } => execute_one_shot_run(
            &mut controller,
            &parsed,
            prompt.as_deref(),
            use_stdin,
            &mut renderer,
            (stdin, stdout, stderr),
            cancel_signal,
        ),
        CliCommand::Chat => execute_interactive_repl(
            &mut controller,
            &parsed,
            &mut renderer,
            (stdin, stdout, stderr),
            cancel_signal,
        ),
    }
}

/// Spawns a lightweight background Ctrl-C listener thread setting `flag` on SIGINT for native CLI runs.
///
/// # Arguments
///
/// - `&Arc<AtomicBool>` - Shared interrupt flag read by active turn loops.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn spawn_ctrl_c_watcher(flag: &Arc<AtomicBool>) {
    let flag_bg: Arc<AtomicBool> = Arc::clone(flag);
    let _: JoinHandle<()> = spawn(move || {
        if let Ok(rt) = Builder::new_current_thread().enable_all().build() {
            loop {
                if rt.block_on(ctrl_c()).is_err() {
                    break;
                }
                flag_bg.store(true, Ordering::Release);
            }
        }
    });
}
