use super::*;

/// Canonical slash-command catalog and unified command router on [`SlashCommandRouter`].
impl SlashCommandRouter {
    /// Returns the canonical slash-command catalog shared across GUI palettes and CLI `/help`.
    ///
    /// # Returns
    ///
    /// - `Vec<CommandCatalogItem>` - Complete ordered list of built-in and session slash commands.
    #[must_use]
    pub fn catalog() -> Vec<CommandCatalogItem> {
        let mut items: Vec<CommandCatalogItem> = AgentCommand::default_catalog();
        let extras: [(&str, &str, &str, &str); 6] = [
            (CMD_HELP, USAGE_HELP, SUMMARY_HELP, CAT_SESSION),
            (SLASH_THREADS, USAGE_THREADS, SUMMARY_THREADS, CAT_SESSION),
            (SLASH_GOAL, USAGE_GOAL, SUMMARY_GOAL, CAT_MODES),
            (SLASH_LOOP, USAGE_LOOP, SUMMARY_LOOP, CAT_MODES),
            (SLASH_REVOKE, USAGE_REVOKE, SUMMARY_REVOKE, CAT_PEER),
            (SLASH_EXIT, USAGE_EXIT, SUMMARY_EXIT, CAT_SESSION),
        ];
        for (trigger, usage, summary, category) in extras.into_iter() {
            if !items
                .iter()
                .any(|c: &CommandCatalogItem| c.get_trigger().eq_ignore_ascii_case(trigger))
            {
                items.push(CommandCatalogItem::new(
                    trigger.to_string(),
                    Vec::new(),
                    usage.to_string(),
                    summary.to_string(),
                    category.to_string(),
                    Vec::new(),
                ));
            }
        }
        items
    }

    /// Parses and executes `raw_input` against `controller`, returning either [`SlashDispatchOutcome::Handled`] events or [`SlashDispatchOutcome::DispatchPrompt`] for plain prompts.
    ///
    /// # Arguments
    ///
    /// - `&mut AgentSessionController` - Active headless session controller mutated by command execution.
    /// - `&str` - Raw user input line from GUI composer or CLI REPL.
    ///
    /// # Returns
    ///
    /// - `Result<SlashDispatchOutcome, String>` - Structured command dispatch outcome or actionable syntax/execution error.
    pub fn parse_and_execute(
        controller: &mut AgentSessionController,
        raw_input: &str,
    ) -> Result<SlashDispatchOutcome, String> {
        let trimmed: &str = raw_input.trim();
        if trimmed.is_empty() {
            return Ok(SlashDispatchOutcome::Handled {
                events: Vec::new(),
                should_exit: false,
            });
        }
        if let Some(unescaped) = AgentCommand::unescape_prefix(trimmed) {
            return Ok(SlashDispatchOutcome::DispatchPrompt { prompt: unescaped });
        }
        let active_id: String = controller.active_thread_id().to_string();
        if trimmed.starts_with('/') {
            let head_raw: &str = trimmed.split_whitespace().next().unwrap_or("");
            let head: String = head_raw.to_ascii_lowercase();
            let rest: &str = trimmed.get(head_raw.len()..).unwrap_or("").trim();
            if head.as_str() == SLASH_EXIT || head.as_str() == SLASH_QUIT {
                return Ok(SlashDispatchOutcome::Handled {
                    events: vec![SessionEvent::Notice {
                        thread_id: active_id,
                        message: "Exiting session.".to_string(),
                    }],
                    should_exit: true,
                });
            }
            if head.as_str() == SLASH_THREADS {
                return exec_threads_command(controller, rest);
            }
            if head.as_str() == SLASH_REVOKE {
                let target_tid: &str = if rest.is_empty() {
                    active_id.as_str()
                } else {
                    rest
                };
                let lease_id: String = controller
                    .remote_coordinator()
                    .active_lease_for_thread(target_tid)
                    .map(|l: &ActiveEphemeralLease| l.get_lease_id().clone())
                    .unwrap_or_default();
                let revoked: bool = controller
                    .remote_coordinator_mut()
                    .revoke_ephemeral_lease_for_thread(target_tid)?;
                return Ok(SlashDispatchOutcome::Handled {
                    events: vec![SessionEvent::EphemeralLeaseRevoked {
                        thread_id: target_tid.to_string(),
                        lease_id,
                        revoked,
                    }],
                    should_exit: false,
                });
            }
            if head.as_str() == SLASH_LIST {
                let path: String = rest.to_string();
                let resp: AgentRpcResponse = controller
                    .engine()
                    .dispatch_rpc(AgentRpcRequest::ListDirectory { path, max_depth: 3 });
                let text: String = to_string_pretty(&resp)
                    .map_err(|err: Error| format!("format list failed: {err}"))?;
                return Ok(handled_notice(&active_id, text));
            }
            let is_chat_mode_trigger: bool =
                [SLASH_GOAL, SLASH_LOOP, SLASH_SWARM, SLASH_PLAN].contains(&head.as_str());
            if is_chat_mode_trigger
                && let Some(mode_cmd) = SwarmBoardEngine::parse_chat_mode_command(trimmed)
            {
                return exec_chat_mode_command(controller, mode_cmd);
            }
        }
        let parsed: AgentCommand = AgentCommand::parse(trimmed)?;
        match parsed {
            AgentCommand::Prompt(prompt) => Ok(SlashDispatchOutcome::DispatchPrompt { prompt }),
            AgentCommand::Help => {
                let catalog: Vec<CommandCatalogItem> = Self::catalog();
                Ok(handled_notice(&active_id, format_help_catalog(&catalog)))
            }
            AgentCommand::Status => {
                let snap: SessionStatusSnapshot = controller.status_snapshot();
                Ok(handled_notice(&active_id, format_status_report(&snap)))
            }
            AgentCommand::Clear => {
                let safety: Option<SessionSnapshotSummary> = controller.clear_active_thread()?;
                let msg: String = match safety {
                    Some(s) => format!("Cleared conversation (safety snapshot `{}`).", s.get_id()),
                    None => "Cleared conversation.".to_string(),
                };
                Ok(handled_notice(&active_id, msg))
            }
            AgentCommand::NewSession => {
                let next_id: String = controller.create_thread(None);
                Ok(SlashDispatchOutcome::Handled {
                    events: vec![SessionEvent::ThreadCreated {
                        thread_id: next_id,
                        title: CONVERSATION_DEFAULT_THREAD_TITLE.to_string(),
                        parent_thread_id: None,
                    }],
                    should_exit: false,
                })
            }
            AgentCommand::Yolo(explicit) => {
                let events: Vec<SessionEvent> = controller.toggle_yolo(explicit);
                Ok(SlashDispatchOutcome::Handled {
                    events,
                    should_exit: false,
                })
            }
            AgentCommand::Permissions(mode_opt) => match mode_opt {
                Some(mode) => {
                    let events: Vec<SessionEvent> = controller.set_permission_mode(mode);
                    Ok(SlashDispatchOutcome::Handled {
                        events,
                        should_exit: false,
                    })
                }
                None => {
                    let cur: PermissionMode = controller.status_snapshot().get_permission_mode();
                    Ok(handled_notice(
                        &active_id,
                        format!("Active permission mode: {}", cur.display_label()),
                    ))
                }
            },
            AgentCommand::Plan(obj_opt) => {
                let obj: String = obj_opt.unwrap_or_default();
                exec_chat_mode_command(controller, ParsedChatModeCommand::PlanStart(obj))
            }
            AgentCommand::Model(query_opt) => match query_opt {
                None => {
                    let snap: SessionStatusSnapshot = controller.status_snapshot();
                    Ok(handled_notice(
                        &active_id,
                        format!(
                            "Active model: {} ({})",
                            snap.get_active_model_profile_id(),
                            snap.get_active_model_id()
                        ),
                    ))
                }
                Some(raw_query) => {
                    if let Some(remote_pid) = raw_query.trim().strip_prefix(PREFIX_REMOTE_MODEL) {
                        let peer_id: String = controller
                            .remote_coordinator()
                            .active_peer_id()
                            .map(str::to_string)
                            .ok_or_else(|| ERR_NO_ACTIVE_PEER_FOR_REMOTE_MODEL.to_string())?;
                        let events: Vec<SessionEvent> =
                            controller.select_remote_model(&peer_id, remote_pid)?;
                        Ok(SlashDispatchOutcome::Handled {
                            events,
                            should_exit: false,
                        })
                    } else {
                        let events: Vec<SessionEvent> =
                            controller.select_local_model(&raw_query)?;
                        Ok(SlashDispatchOutcome::Handled {
                            events,
                            should_exit: false,
                        })
                    }
                }
            },
            AgentCommand::ConfigureModel {
                base_url,
                model_id,
                api_key,
                wire_api,
            } => {
                let events: Vec<SessionEvent> =
                    controller.configure_model_direct(&base_url, &model_id, &api_key, wire_api)?;
                Ok(SlashDispatchOutcome::Handled {
                    events,
                    should_exit: false,
                })
            }
            AgentCommand::Models => {
                let cat: CategorizedModelCatalog = controller.categorized_model_catalog();
                let text: String = format_categorized_models(&cat);
                Ok(SlashDispatchOutcome::Handled {
                    events: vec![
                        SessionEvent::CatalogUpdated { catalog: cat },
                        SessionEvent::Notice {
                            thread_id: active_id,
                            message: text,
                        },
                    ],
                    should_exit: false,
                })
            }
            AgentCommand::Compact(_) => {
                let msg: String = controller.compact_active_thread()?;
                Ok(handled_notice(&active_id, msg))
            }
            AgentCommand::Charter(arg) => exec_charter_command(controller, arg.as_deref()),
            AgentCommand::Sandbox(arg) => exec_sandbox_command(controller, arg.as_deref()),
            AgentCommand::Snapshot(arg) => exec_snapshot_command(controller, arg.as_deref()),
            AgentCommand::Snapshots => exec_snapshot_command(controller, Some(SUB_LIST)),
            AgentCommand::Rollback(selector_opt) => {
                if controller.storage_paths().get_memory_only() {
                    return Err(ERR_SNAPSHOT_MEMORY_ONLY.to_string());
                }
                let data_dir: PathBuf = controller.storage_paths().get_data_dir().clone();
                let cleaned_tokens: Vec<&str> = selector_opt
                    .as_deref()
                    .unwrap_or("")
                    .split_whitespace()
                    .filter(|tok: &&str| {
                        !tok.eq_ignore_ascii_case(FLAG_CONFIRM)
                            && !tok.eq_ignore_ascii_case(WORD_CONFIRM)
                    })
                    .collect();
                let selector_owned: String = if cleaned_tokens.is_empty() {
                    SNAPSHOT_SELECTOR_LATEST.to_string()
                } else {
                    cleaned_tokens.join(" ")
                };
                let thread_mut: &mut ConversationThread = controller
                    .active_thread_mut()
                    .ok_or_else(|| ERR_THREAD_NOT_FOUND.to_string())?;
                let summary: SessionSnapshotSummary = SessionWorkspaceServices::rollback_snapshot(
                    &data_dir,
                    thread_mut,
                    &selector_owned,
                    DEFAULT_SNAPSHOT_MAX_KEEP,
                )?;
                controller.sync_engine_to_active_thread();
                let _: Result<(), String> = controller.persist_threads();
                Ok(SlashDispatchOutcome::Handled {
                    events: vec![SessionEvent::SnapshotRestored {
                        thread_id: active_id,
                        summary,
                    }],
                    should_exit: false,
                })
            }
            AgentCommand::Diff(path_opt) => {
                let ws: PathBuf = controller.engine().workspace_root();
                let out: String = match path_opt {
                    Some(rel) => {
                        let current_text: String =
                            match controller.engine().dispatch_rpc(AgentRpcRequest::ReadFile {
                                path: rel.clone(),
                                max_bytes: 262_144,
                            }) {
                                AgentRpcResponse::FilePreview(preview) => {
                                    preview.get_content().clone()
                                }
                                _ => String::new(),
                            };
                        let payload: FileDiffPayload =
                            WorkspaceTools::compute_git_diff(&ws, &rel, &current_text);
                        if payload.get_added_lines() == 0 && payload.get_removed_lines() == 0 {
                            format!("No diff for `{rel}`.")
                        } else {
                            format!(
                                "Diff `{}`: +{} / -{} lines",
                                payload.get_rel_path(),
                                payload.get_added_lines(),
                                payload.get_removed_lines()
                            )
                        }
                    }
                    None => {
                        let porcelain: String = WorkspaceTools::read_git_porcelain(&ws);
                        if porcelain.trim().is_empty() {
                            "Working tree clean (no diff).".to_string()
                        } else {
                            porcelain
                        }
                    }
                };
                Ok(handled_notice(&active_id, out))
            }
            AgentCommand::ExecShell(cmd) => {
                let resp: AgentRpcResponse =
                    controller
                        .engine()
                        .dispatch_rpc(AgentRpcRequest::ExecuteCommand {
                            command: cmd,
                            cwd: None,
                            harness: AgentHarnessKind::Native,
                            origin_device: CMD_LOCAL_ORIGIN_DEVICE.to_string(),
                        });
                let text: String = to_string_pretty(&resp)
                    .map_err(|err: Error| format!("format exec result failed: {err}"))?;
                Ok(handled_notice(&active_id, text))
            }
            AgentCommand::Git(args) => {
                let resp: AgentRpcResponse =
                    controller
                        .engine()
                        .dispatch_rpc(AgentRpcRequest::ExecuteCommand {
                            command: format!("git {args}"),
                            cwd: None,
                            harness: AgentHarnessKind::Native,
                            origin_device: CMD_LOCAL_ORIGIN_DEVICE.to_string(),
                        });
                let text: String = to_string_pretty(&resp)
                    .map_err(|err: Error| format!("format git result failed: {err}"))?;
                Ok(handled_notice(&active_id, text))
            }
            AgentCommand::Search(pattern) => {
                let ws: PathBuf = controller.engine().workspace_root();
                let hits: Vec<String> = WorkspaceTools::search_text(&ws, &pattern, 40)?;
                let body: String = if hits.is_empty() {
                    format!("No matches for `{pattern}`.")
                } else {
                    hits.join("\n")
                };
                Ok(handled_notice(&active_id, body))
            }
            AgentCommand::ListDir(path_opt) => {
                let resp: AgentRpcResponse =
                    controller
                        .engine()
                        .dispatch_rpc(AgentRpcRequest::ListDirectory {
                            path: path_opt.unwrap_or_default(),
                            max_depth: 3,
                        });
                let text: String = to_string_pretty(&resp)
                    .map_err(|err: Error| format!("format directory failed: {err}"))?;
                Ok(handled_notice(&active_id, text))
            }
            AgentCommand::ReadFile(path) => {
                let resp: AgentRpcResponse =
                    controller.engine().dispatch_rpc(AgentRpcRequest::ReadFile {
                        path,
                        max_bytes: 65_536,
                    });
                let text: String = match resp {
                    AgentRpcResponse::FilePreview(preview) => preview.get_content().clone(),
                    other => to_string_pretty(&other)
                        .map_err(|err: Error| format!("format read failed: {err}"))?,
                };
                Ok(handled_notice(&active_id, text))
            }
            AgentCommand::EditFile { path, content } => {
                let resp: AgentRpcResponse =
                    controller
                        .engine()
                        .dispatch_rpc(AgentRpcRequest::WriteFile {
                            path,
                            content,
                            origin_device: CMD_LOCAL_ORIGIN_DEVICE.to_string(),
                        });
                let text: String = to_string_pretty(&resp)
                    .map_err(|err: Error| format!("format write failed: {err}"))?;
                Ok(handled_notice(&active_id, text))
            }
            AgentCommand::CloneRepo { url, target_dir } => {
                let resp: AgentRpcResponse =
                    controller.engine().dispatch_rpc(AgentRpcRequest::GitClone {
                        url,
                        target_dir,
                        origin_device: CMD_LOCAL_ORIGIN_DEVICE.to_string(),
                    });
                let text: String = to_string_pretty(&resp)
                    .map_err(|err: Error| format!("format clone failed: {err}"))?;
                Ok(handled_notice(&active_id, text))
            }
            AgentCommand::Rules | AgentCommand::Memory(_) => {
                let prog: ProgressiveContextState = controller.engine().progressive_snapshot();
                let body: String = if prog.get_discovered().is_empty() {
                    "No progressive rules discovered.".to_string()
                } else {
                    prog.get_discovered()
                        .iter()
                        .map(|r: &SkillMetadata| {
                            format!("- {} ({})", r.get_id(), r.get_entry_path())
                        })
                        .collect::<Vec<String>>()
                        .join("\n")
                };
                Ok(handled_notice(&active_id, body))
            }
            AgentCommand::Skills => {
                let prog: ProgressiveContextState = controller.engine().progressive_snapshot();
                let body: String = if prog.get_discovered().is_empty() {
                    "No progressive skills discovered.".to_string()
                } else {
                    prog.get_discovered()
                        .iter()
                        .map(|s: &SkillMetadata| {
                            format!("- {} — {}", s.get_id(), s.get_description())
                        })
                        .collect::<Vec<String>>()
                        .join("\n")
                };
                Ok(handled_notice(&active_id, body))
            }
            AgentCommand::LoadSkill(skill_id) => {
                let resp: AgentRpcResponse =
                    controller
                        .engine()
                        .dispatch_rpc(AgentRpcRequest::LoadProgressiveSkill {
                            skill_id: skill_id.clone(),
                        });
                Ok(handled_notice(
                    &active_id,
                    format!("Loaded skill `{skill_id}`: {resp:?}"),
                ))
            }
            AgentCommand::UnloadSkill(skill_id) => {
                let resp: AgentRpcResponse =
                    controller
                        .engine()
                        .dispatch_rpc(AgentRpcRequest::UnloadProgressiveSkill {
                            skill_id: skill_id.clone(),
                        });
                Ok(handled_notice(
                    &active_id,
                    format!("Unloaded skill `{skill_id}`: {resp:?}"),
                ))
            }
            AgentCommand::ReloadRules => {
                let _: AgentRpcResponse =
                    controller
                        .engine()
                        .dispatch_rpc(AgentRpcRequest::ScanProgressiveRules {
                            workspace_root: None,
                        });
                let prog: ProgressiveContextState = controller.engine().progressive_snapshot();
                Ok(handled_notice(
                    &active_id,
                    format!(
                        "Reloaded progressive context: {} discovered rule/skill(s), {} active skill(s), {} MCP server(s).",
                        prog.get_discovered().len(),
                        prog.get_active_skills().len(),
                        prog.get_mcp_servers().len()
                    ),
                ))
            }
            AgentCommand::Mcp => {
                let prog: ProgressiveContextState = controller.engine().progressive_snapshot();
                let body: String = if prog.get_mcp_servers().is_empty() {
                    "No MCP servers discovered.".to_string()
                } else {
                    prog.get_mcp_servers()
                        .iter()
                        .map(|m: &DiscoveredMcpServer| {
                            format!("- {} [{}]", m.get_name(), m.get_source_path())
                        })
                        .collect::<Vec<String>>()
                        .join("\n")
                };
                Ok(handled_notice(&active_id, body))
            }
            AgentCommand::Plugins(arg) => exec_plugins_command(controller, arg.as_deref()),
            AgentCommand::Workspace(path_opt) => match path_opt {
                None => {
                    let ws: String = controller.status_snapshot().get_workspace_path().clone();
                    Ok(handled_notice(
                        &active_id,
                        format!("Active workspace: {ws}"),
                    ))
                }
                Some(raw_path) => {
                    let updated: String = controller.set_workspace_path(Path::new(&raw_path))?;
                    Ok(handled_notice(
                        &active_id,
                        format!("Workspace switched to `{updated}`."),
                    ))
                }
            },
            AgentCommand::Cancel(_) => {
                let events: Vec<SessionEvent> = controller.cancel_active_turn();
                Ok(SlashDispatchOutcome::Handled {
                    events,
                    should_exit: false,
                })
            }
            AgentCommand::Retry(prompt_opt) => {
                let events: Vec<SessionEvent> =
                    controller.retry_failed_turn(prompt_opt.as_deref())?;
                Ok(SlashDispatchOutcome::Handled {
                    events,
                    should_exit: false,
                })
            }
            AgentCommand::Export(fmt_opt) => {
                let fmt_raw: &str = fmt_opt.as_deref().unwrap_or(FMT_LABEL_MARKDOWN).trim();
                let is_json: bool = fmt_raw.eq_ignore_ascii_case(SUB_JSON);
                let thread: ConversationThread = controller
                    .active_thread()
                    .cloned()
                    .ok_or_else(|| ERR_THREAD_NOT_FOUND.to_string())?;
                let ws_lbl: String = controller.status_snapshot().get_workspace_path().clone();
                let secrets: Vec<String> = controller.collect_known_secrets();
                let payload: SanitizedExportPayload = if is_json {
                    SessionWorkspaceServices::export_thread_json(&thread, &ws_lbl, &secrets)?
                } else if fmt_raw.is_empty()
                    || fmt_raw.eq_ignore_ascii_case(SUB_MARKDOWN)
                    || fmt_raw.eq_ignore_ascii_case("md")
                {
                    SessionWorkspaceServices::export_thread_markdown(&thread, &ws_lbl, &secrets)?
                } else {
                    return Err(format!(
                        "Unsupported export format `{fmt_raw}` (use `markdown` or `json`)"
                    ));
                };
                let format_lbl: String = if is_json {
                    FMT_LABEL_JSON.to_string()
                } else {
                    FMT_LABEL_MARKDOWN.to_string()
                };
                Ok(SlashDispatchOutcome::Handled {
                    events: vec![SessionEvent::ExportCompleted {
                        thread_id: active_id,
                        format: format_lbl,
                        content: payload.as_str().to_string(),
                    }],
                    should_exit: false,
                })
            }
            AgentCommand::HostPeer { bind_addr, token } => {
                exec_host_command(controller, bind_addr, token)
            }
            AgentCommand::ConnectPeer { endpoint, token } => {
                let peer: PairedPcProfile = if endpoint.starts_with(PREFIX_EUV_AGENT_URI)
                    || endpoint.starts_with(PREFIX_EUV_PAIR_URI)
                {
                    controller
                        .remote_coordinator_mut()
                        .pair_from_uri(&endpoint)?
                } else {
                    controller
                        .remote_coordinator_mut()
                        .connect_direct(&endpoint, token.as_deref().unwrap_or(""))?
                };
                let _: Result<(), String> = controller.persist_paired_pcs();
                let cat: CategorizedModelCatalog = controller.categorized_model_catalog();
                Ok(SlashDispatchOutcome::Handled {
                    events: vec![
                        SessionEvent::CatalogUpdated { catalog: cat },
                        SessionEvent::Notice {
                            thread_id: active_id,
                            message: format!(
                                "Connected to paired peer `{}` ({}) — {} remote model(s) cached.",
                                peer.get_name(),
                                peer.get_endpoint_url(),
                                controller
                                    .remote_coordinator()
                                    .cached_models(peer.get_id())
                                    .len()
                            ),
                        },
                    ],
                    should_exit: false,
                })
            }
            AgentCommand::DisconnectPeer => {
                let prev: Option<String> =
                    controller.remote_coordinator_mut().disconnect_active_peer();
                let msg: String = match prev {
                    Some(pid) => format!("Disconnected from remote peer `{pid}`."),
                    None => "No active remote peer connected.".to_string(),
                };
                Ok(handled_notice(&active_id, msg))
            }
            AgentCommand::Peers => {
                let active_peer_id: Option<String> = controller
                    .remote_coordinator()
                    .active_peer_id()
                    .map(str::to_string);
                let peers: &[PairedPcProfile] = controller.remote_coordinator().peers();
                let body: String = if peers.is_empty() {
                    "No paired remote PCs configured.".to_string()
                } else {
                    peers
                        .iter()
                        .map(|p: &PairedPcProfile| {
                            let mark: &str = if active_peer_id.as_deref() == Some(p.get_id()) {
                                "*"
                            } else {
                                " "
                            };
                            format!(
                                "{mark} {} ({}) — {} [online={}]",
                                p.get_id(),
                                p.get_name(),
                                p.get_endpoint_url(),
                                p.get_online()
                            )
                        })
                        .collect::<Vec<String>>()
                        .join("\n")
                };
                Ok(handled_notice(&active_id, body))
            }
            AgentCommand::Swarm(swarm_cmd) => {
                let resp: AgentRpcResponse =
                    controller
                        .engine()
                        .dispatch_rpc(AgentRpcRequest::SwarmDispatch {
                            command: swarm_cmd,
                            actor: CMD_LOCAL_ORIGIN_DEVICE.to_string(),
                        });
                let text: String = to_string_pretty(&resp)
                    .map_err(|err: Error| format!("format swarm response failed: {err}"))?;
                Ok(handled_notice(&active_id, text))
            }
            AgentCommand::Effort(eff) => Ok(handled_notice(
                &active_id,
                format!("Reasoning effort: {}", eff.as_deref().unwrap_or("default")),
            )),
            AgentCommand::Harness(harness) => Ok(handled_notice(
                &active_id,
                format!(
                    "Active harness: {}",
                    harness.unwrap_or(AgentHarnessKind::Native).display_label()
                ),
            )),
            AgentCommand::RunWorkflow(arg) => Ok(handled_notice(
                &active_id,
                format!(
                    "Workflow run requested: {}",
                    arg.as_deref().unwrap_or("default")
                ),
            )),
            AgentCommand::Settings
            | AgentCommand::Theme(_)
            | AgentCommand::Lang(_)
            | AgentCommand::Update(_) => Ok(handled_notice(
                &active_id,
                "Command is handled by interactive frontend settings.".to_string(),
            )),
        }
    }
}
