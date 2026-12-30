use super::*;

/// Terminal event rendering, ANSI color detection, categorized model tables, dynamic UI fallbacks, and ASCII QR rendering on [`TerminalRenderer`].
impl TerminalRenderer {
    /// Determines whether ANSI color output should be enabled given `--no-color`, `NO_COLOR`, and terminal attachment.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` when `--no-color` was passed on the CLI.
    /// - `bool` - `true` when standard output is attached to an interactive terminal.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when ANSI escape sequences should be emitted.
    #[must_use]
    pub fn should_enable_color(no_color_flag: bool, stdout_is_terminal: bool) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            !no_color_flag && stdout_is_terminal && env::var_os(ENV_NO_COLOR).is_none()
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: (bool, bool) = (no_color_flag, stdout_is_terminal);
            false
        }
    }

    /// Writes a formatted pretty JSON [`Value`] document followed by a newline to `out`.
    ///
    /// # Arguments
    ///
    /// - `&mut W` - Target output stream.
    /// - `&Value` - Serializable JSON value to emit.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on write success or serialization/I/O error.
    pub fn render_json_value<W>(out: &mut W, value: &Value) -> Result<(), String>
    where
        W: Write,
    {
        let encoded: String = to_string_pretty(value)
            .map_err(|err: Error| format!("{ERR_RENDER_JSON_FAILED}: {err}"))?;
        write_line_flushed(out, &encoded)
    }

    /// Renders a Unicode half-block ASCII QR code from `matrix` suitable for `euv-agent-cli host --qr`.
    ///
    /// # Arguments
    ///
    /// - `&QrCodeMatrix` - Encoded QR code module matrix.
    ///
    /// # Returns
    ///
    /// - `String` - Multi-line terminal QR code representation.
    #[must_use]
    pub fn render_ascii_qr(matrix: &QrCodeMatrix) -> String {
        format_ascii_qr_matrix(matrix)
    }

    /// Renders a plain-text terminal fallback for a [`DynamicUiBlock`].
    ///
    /// # Arguments
    ///
    /// - `&DynamicUiBlock` - Declarative dynamic UI block to render.
    ///
    /// # Returns
    ///
    /// - `String` - Readable text fallback representation.
    #[must_use]
    pub fn render_dynamic_ui_fallback(block: &DynamicUiBlock) -> String {
        format_dynamic_ui_block(block)
    }

    /// Renders the live sub-agent tree snapshot (`├─ @worker [running]`, `└─ @worker [completed]`).
    ///
    /// # Returns
    ///
    /// - `String` - Multi-line sub-agent tree display string.
    #[must_use]
    pub fn render_subagent_tree(&self) -> String {
        let rows: &[(String, String, String)] = self.get_active_subagents().as_slice();
        let last_idx: usize = rows.len().saturating_sub(1);
        let mut lines: Vec<String> = Vec::with_capacity(rows.len());
        for (idx, (_, name, status)) in rows.iter().enumerate() {
            let branch: &str = if idx == last_idx {
                TREE_BRANCH_LAST
            } else {
                TREE_BRANCH_MID
            };
            lines.push(format!("{branch} @{name} [{status}]"));
        }
        lines.join("\n")
    }

    /// Renders a human-readable [`SessionStatusSnapshot`] summary table.
    ///
    /// # Arguments
    ///
    /// - `&SessionStatusSnapshot` - Snapshot captured from [`AgentSessionController::status_snapshot`].
    ///
    /// # Returns
    ///
    /// - `String` - Multi-line formatted status report.
    #[must_use]
    pub fn render_status_snapshot(&self, snap: &SessionStatusSnapshot) -> String {
        let color: bool = self.get_color_enabled();
        let header: String = style_text(snap.get_active_thread_id(), TerminalTone::Bold, color);
        let host_lbl: &str = snap
            .try_get_local_host_endpoint()
            .unwrap_or(LABEL_HOST_STOPPED);
        format!(
            "Thread: {header} ({})\nWorkspace: {}\nPermission: {} | Sandbox: {}\nModel: {} ({})\nTarget: {} | Peers: {} | Local host: {}\nRunning: {} | Pending approvals: {} | Ephemeral leases: {}\nDiscovery: {} rule(s), {} skill(s), {} MCP, {} enabled plugin(s)",
            snap.get_active_thread_title(),
            snap.get_workspace_path(),
            snap.get_permission_mode().display_label(),
            snap.get_sandbox_mode(),
            snap.get_active_model_profile_id(),
            snap.get_active_model_id(),
            snap.get_execution_target().display_label(),
            snap.get_paired_peer_count(),
            host_lbl,
            snap.get_is_running(),
            snap.get_pending_approval_count(),
            snap.get_active_ephemeral_lease_count(),
            snap.get_discovered_rules_count(),
            snap.get_discovered_skills_count(),
            snap.get_discovered_mcp_count(),
            snap.get_enabled_plugins_count()
        )
    }

    /// Renders a strictly secret-free categorized model table separating `Local Models` and `Remote Models`.
    ///
    /// # Arguments
    ///
    /// - `&CategorizedModelCatalog` - Secret-free model catalog from [`AgentSessionController::categorized_model_catalog`].
    ///
    /// # Returns
    ///
    /// - `String` - Formatted categorized model table containing zero API keys or tokens.
    #[must_use]
    pub fn render_categorized_models(&self, catalog: &CategorizedModelCatalog) -> String {
        let color: bool = self.get_color_enabled();
        let mut lines: Vec<String> = Vec::new();
        lines.push(style_text(
            &format!("{HEADING_LOCAL_MODELS}:"),
            TerminalTone::Bold,
            color,
        ));
        if catalog.get_local_models().is_empty() {
            lines.push(format!("  {LABEL_NONE_CONFIGURED}"));
        } else {
            for entry in catalog.get_local_models().iter() {
                let mark: &str = if entry.get_is_active() { "*" } else { " " };
                let key_lbl: &str = if entry.get_has_api_key() {
                    LABEL_KEY_SET
                } else {
                    LABEL_KEY_NONE
                };
                lines.push(format!(
                    "  {mark} {} -> {} [{}] ctx={} key={key_lbl}",
                    entry.get_profile_id(),
                    entry.get_model_id(),
                    entry.get_wire_api().as_str(),
                    entry.get_context_window()
                ));
            }
        }
        let peer_lbl: &str = catalog
            .try_get_active_peer_name()
            .or_else(|| catalog.try_get_active_peer_id())
            .unwrap_or(LABEL_DISCONNECTED);
        lines.push(style_text(
            &format!("{HEADING_REMOTE_MODELS} ({peer_lbl}):"),
            TerminalTone::Bold,
            color,
        ));
        if catalog.get_remote_models().is_empty() {
            lines.push(format!("  {LABEL_NONE_CONFIGURED}"));
        } else {
            for entry in catalog.get_remote_models().iter() {
                let mark: &str = if entry.get_is_active() { "*" } else { " " };
                let key_lbl: &str = if entry.get_has_api_key() {
                    LABEL_KEY_SET
                } else {
                    LABEL_KEY_NONE
                };
                lines.push(format!(
                    "  {mark} remote:{} -> {} [{}] ctx={} key={key_lbl}",
                    entry.get_profile_id(),
                    entry.get_model_id(),
                    entry.get_wire_api().as_str(),
                    entry.get_context_window()
                ));
            }
        }
        lines.join("\n")
    }

    /// Emits the ephemeral local-model forwarding badge (`[Local -> Remote · ephemeral lease active]`) to `err`.
    ///
    /// # Arguments
    ///
    /// - `&mut E` - Diagnostic output stream.
    /// - `&str` - Paired remote PC display name.
    /// - `&str` - Active ephemeral lease identifier.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on write success or I/O error.
    pub fn render_ephemeral_badge<E>(
        &self,
        err: &mut E,
        peer_name: &str,
        lease_id: &str,
    ) -> Result<(), String>
    where
        E: Write,
    {
        if self.get_quiet() || self.get_format() != CliOutputFormat::Human {
            return Ok(());
        }
        let raw: String = format!("[{LABEL_EPHEMERAL_FORWARD_BADGE} · {peer_name} · {lease_id}]");
        let styled: String = style_text(&raw, TerminalTone::Yellow, self.get_color_enabled());
        write_line_flushed(err, &styled)
    }

    /// Finishes any open inline streaming line on `out` before printing a status line.
    ///
    /// # Arguments
    ///
    /// - `&mut W` - Primary output stream.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on write success or I/O error.
    fn finish_streamed_line<W>(&mut self, out: &mut W) -> Result<(), String>
    where
        W: Write,
    {
        if self.get_streamed_text_active() {
            writeln!(out).map_err(|err: io::Error| format!("{ERR_RENDER_WRITE_FAILED}: {err}"))?;
            out.flush()
                .map_err(|err: io::Error| format!("{ERR_RENDER_WRITE_FAILED}: {err}"))?;
            let _: &mut Self = self.set_streamed_text_active(false);
        }
        Ok(())
    }

    /// Records or updates a tracked sub-agent status entry and returns its formatted tree line.
    ///
    /// # Arguments
    ///
    /// - `&str` - Deterministic sub-agent identifier.
    /// - `&str` - Sub-agent roster name.
    /// - `&str` - Lifecycle status label (`running`, `completed`, or `failed`).
    ///
    /// # Returns
    ///
    /// - `String` - Formatted single-line sub-agent tree entry.
    fn update_subagent_row(&mut self, agent_id: &str, agent_name: &str, status: &str) -> String {
        let clean_name: &str = agent_name.trim_start_matches('@');
        let rows: &mut Vec<(String, String, String)> = self.get_mut_active_subagents();
        if let Some(entry) = rows
            .iter_mut()
            .find(|row: &&mut (String, String, String)| row.0.as_str() == agent_id)
        {
            entry.1 = clean_name.to_string();
            entry.2 = status.to_string();
        } else {
            rows.push((
                agent_id.to_string(),
                clean_name.to_string(),
                status.to_string(),
            ));
        }
        let branch: &str = if status == LABEL_SUBAGENT_RUNNING {
            TREE_BRANCH_MID
        } else {
            TREE_BRANCH_LAST
        };
        format!("{branch} @{clean_name} [{status}]")
    }

    /// Renders a single [`SessionEvent`] according to the active [`CliOutputFormat`].
    ///
    /// # Arguments
    ///
    /// - `&mut W` - Primary output stream receiving assistant text, notices, or NDJSON frames.
    /// - `&mut E` - Secondary diagnostic stream receiving progress indicators, tool calls, and errors.
    /// - `&SessionEvent` - Session event emitted by [`AgentSessionController`].
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on write success or serialization/I/O error.
    pub fn render_event<W, E>(
        &mut self,
        out: &mut W,
        err: &mut E,
        event: &SessionEvent,
    ) -> Result<(), String>
    where
        W: Write,
        E: Write,
    {
        match self.get_format() {
            CliOutputFormat::StreamJson => {
                let line: String = to_string(event)
                    .map_err(|ser: Error| format!("{ERR_RENDER_JSON_FAILED}: {ser}"))?;
                return write_line_flushed(out, &line);
            }
            CliOutputFormat::Json => {
                return Ok(());
            }
            CliOutputFormat::Human => {}
        }
        let color: bool = self.get_color_enabled();
        let quiet: bool = self.get_quiet();
        let verbose: bool = self.get_verbose();
        match event {
            SessionEvent::Notice { message, .. } => {
                self.finish_streamed_line(out)?;
                write_line_flushed(out, message)
            }
            SessionEvent::Error { message, .. } => {
                self.finish_streamed_line(out)?;
                let styled: String =
                    style_text(&format!("error: {message}"), TerminalTone::Red, color);
                write_line_flushed(err, &styled)
            }
            SessionEvent::ThreadCreated {
                thread_id, title, ..
            } => {
                self.finish_streamed_line(out)?;
                if quiet {
                    return Ok(());
                }
                write_line_flushed(out, &format!("[thread created] {thread_id} ({title})"))
            }
            SessionEvent::ThreadSwitched { thread_id, title } => {
                self.finish_streamed_line(out)?;
                if quiet {
                    return Ok(());
                }
                write_line_flushed(out, &format!("[thread switched] {thread_id} ({title})"))
            }
            SessionEvent::TurnStarted {
                model_id,
                is_remote,
                ..
            } => {
                let _: &mut Self = self
                    .set_streamed_text_active(false)
                    .set_reasoning_header_printed(false);
                if quiet {
                    return Ok(());
                }
                let origin: &str = if *is_remote {
                    LABEL_ORIGIN_REMOTE
                } else {
                    LABEL_ORIGIN_LOCAL
                };
                let line: String = style_text(
                    &format!("[turn] model={model_id} ({origin})"),
                    TerminalTone::Dim,
                    color,
                );
                write_line_flushed(err, &line)
            }
            SessionEvent::TextDelta { delta, .. } => {
                if self.get_reasoning_header_printed() && verbose {
                    writeln!(err).map_err(|io_err: io::Error| {
                        format!("{ERR_RENDER_WRITE_FAILED}: {io_err}")
                    })?;
                    let _: &mut Self = self.set_reasoning_header_printed(false);
                }
                write!(out, "{delta}")
                    .map_err(|io_err: io::Error| format!("{ERR_RENDER_WRITE_FAILED}: {io_err}"))?;
                out.flush()
                    .map_err(|io_err: io::Error| format!("{ERR_RENDER_WRITE_FAILED}: {io_err}"))?;
                let _: &mut Self = self.set_streamed_text_active(true);
                Ok(())
            }
            SessionEvent::ReasoningDelta { delta, .. } => {
                if quiet {
                    return Ok(());
                }
                if verbose {
                    let styled: String = style_text(delta, TerminalTone::Dim, color);
                    write!(err, "{styled}").map_err(|io_err: io::Error| {
                        format!("{ERR_RENDER_WRITE_FAILED}: {io_err}")
                    })?;
                    err.flush().map_err(|io_err: io::Error| {
                        format!("{ERR_RENDER_WRITE_FAILED}: {io_err}")
                    })?;
                    let _: &mut Self = self.set_reasoning_header_printed(true);
                    return Ok(());
                }
                if !self.get_reasoning_header_printed() {
                    let _: &mut Self = self.set_reasoning_header_printed(true);
                    let ind: String =
                        style_text(LABEL_THINKING_INDICATOR, TerminalTone::Dim, color);
                    return write_line_flushed(err, &ind);
                }
                Ok(())
            }
            SessionEvent::ToolStarted { tool_name, .. } => {
                self.finish_streamed_line(out)?;
                if quiet {
                    return Ok(());
                }
                let line: String = style_text(
                    &format!("[tool] {tool_name} ..."),
                    TerminalTone::Cyan,
                    color,
                );
                write_line_flushed(err, &line)
            }
            SessionEvent::CallStarted { record, .. } => {
                self.finish_streamed_line(out)?;
                if quiet {
                    return Ok(());
                }
                let line: String = style_text(
                    &format!("[tool] {} ...", record.display_target()),
                    TerminalTone::Cyan,
                    color,
                );
                write_line_flushed(err, &line)
            }
            SessionEvent::CallFinished { record, .. } => {
                self.finish_streamed_line(out)?;
                if quiet {
                    return Ok(());
                }
                let (badge, tone): (&str, TerminalTone) = call_status_badge(record.get_status());
                let line: String = style_text(
                    &format!(
                        "[tool] {} ... {badge} ({}ms)",
                        record.display_target(),
                        record.get_duration_ms()
                    ),
                    tone,
                    color,
                );
                write_line_flushed(err, &line)
            }
            SessionEvent::DynamicUiMounted { block, .. } => {
                self.finish_streamed_line(out)?;
                let fallback: String = Self::render_dynamic_ui_fallback(block);
                write_line_flushed(out, &fallback)
            }
            SessionEvent::SubagentStarted {
                agent_id,
                agent_name,
                role,
                ..
            } => {
                self.finish_streamed_line(out)?;
                let row: String =
                    self.update_subagent_row(agent_id, agent_name, LABEL_SUBAGENT_RUNNING);
                if quiet {
                    return Ok(());
                }
                let line: String =
                    style_text(&format!("{row} ({role})"), TerminalTone::Cyan, color);
                write_line_flushed(err, &line)
            }
            SessionEvent::SubagentFinished {
                agent_id,
                agent_name,
                succeeded,
                ..
            } => {
                self.finish_streamed_line(out)?;
                let status: &str = if *succeeded {
                    LABEL_SUBAGENT_COMPLETED
                } else {
                    LABEL_SUBAGENT_FAILED
                };
                let row: String = self.update_subagent_row(agent_id, agent_name, status);
                if quiet {
                    return Ok(());
                }
                let tone: TerminalTone = if *succeeded {
                    TerminalTone::Green
                } else {
                    TerminalTone::Red
                };
                let line: String = style_text(&row, tone, color);
                write_line_flushed(err, &line)
            }
            SessionEvent::ApprovalRequired { approval, .. } => {
                self.finish_streamed_line(out)?;
                let line: String = style_text(
                    &format!(
                        "[approval] {} `{}` — {}",
                        approval.get_approval_id(),
                        approval.get_command_or_path(),
                        approval.get_reason()
                    ),
                    TerminalTone::Yellow,
                    color,
                );
                write_line_flushed(err, &line)
            }
            SessionEvent::ApprovalResolved {
                approval_id,
                approved,
                remaining,
                ..
            } => {
                self.finish_streamed_line(out)?;
                if quiet {
                    return Ok(());
                }
                let verdict: &str = if *approved {
                    LABEL_DECISION_APPROVED
                } else {
                    LABEL_DECISION_DENIED
                };
                let tone: TerminalTone = if *approved {
                    TerminalTone::Green
                } else {
                    TerminalTone::Yellow
                };
                let line: String = style_text(
                    &format!("[approval] {approval_id} {verdict} (remaining: {remaining})"),
                    tone,
                    color,
                );
                write_line_flushed(err, &line)
            }
            SessionEvent::TurnCompleted {
                assistant_markdown,
                model_id,
                prompt_tokens,
                completion_tokens,
                elapsed_ms,
                awaiting_approval,
                ..
            } => {
                if !self.get_streamed_text_active()
                    && !assistant_markdown.trim().is_empty()
                    && !awaiting_approval
                {
                    write_line_flushed(out, assistant_markdown)?;
                } else {
                    self.finish_streamed_line(out)?;
                }
                let _: &mut Self = self.set_reasoning_header_printed(false);
                if quiet || *awaiting_approval {
                    return Ok(());
                }
                let footer: String = style_text(
                    &format!(
                        "[done · {model_id} · in:{prompt_tokens} out:{completion_tokens} · {elapsed_ms}ms]"
                    ),
                    TerminalTone::Dim,
                    color,
                );
                write_line_flushed(err, &footer)
            }
            SessionEvent::TurnFailed {
                error, resumable, ..
            } => {
                self.finish_streamed_line(out)?;
                let body: String = if *resumable {
                    format!("error: {error} {LABEL_RESUMABLE_HINT}")
                } else {
                    format!("error: {error}")
                };
                let styled: String = style_text(&body, TerminalTone::Red, color);
                write_line_flushed(err, &styled)
            }
            SessionEvent::TurnCancelled { .. } => {
                self.finish_streamed_line(out)?;
                let styled: String = style_text(LABEL_TURN_CANCELLED, TerminalTone::Yellow, color);
                write_line_flushed(err, &styled)
            }
            SessionEvent::PermissionChanged {
                mode, sandbox_mode, ..
            } => {
                self.finish_streamed_line(out)?;
                if quiet {
                    return Ok(());
                }
                write_line_flushed(
                    out,
                    &format!(
                        "[permission] {} (sandbox: {sandbox_mode})",
                        mode.display_label()
                    ),
                )
            }
            SessionEvent::ModelChanged {
                profile_id, source, ..
            } => {
                self.finish_streamed_line(out)?;
                if quiet {
                    return Ok(());
                }
                let origin: &str = match source {
                    ThreadModelSource::Local => LABEL_ORIGIN_LOCAL,
                    ThreadModelSource::Remote { .. } => LABEL_ORIGIN_REMOTE,
                };
                write_line_flushed(out, &format!("[model] {profile_id} ({origin})"))
            }
            SessionEvent::SnapshotCreated { summary, .. } => {
                self.finish_streamed_line(out)?;
                write_line_flushed(
                    out,
                    &format!(
                        "[snapshot created] {} ({})",
                        summary.get_id(),
                        summary.get_label()
                    ),
                )
            }
            SessionEvent::SnapshotRestored { summary, .. } => {
                self.finish_streamed_line(out)?;
                write_line_flushed(
                    out,
                    &format!(
                        "[snapshot restored] {} ({})",
                        summary.get_id(),
                        summary.get_label()
                    ),
                )
            }
            SessionEvent::ExportCompleted { content, .. } => {
                self.finish_streamed_line(out)?;
                write_line_flushed(out, content)
            }
            SessionEvent::EphemeralLeaseRevoked {
                lease_id, revoked, ..
            } => {
                self.finish_streamed_line(out)?;
                if quiet {
                    return Ok(());
                }
                let styled: String = style_text(
                    &format!("[ephemeral lease] {lease_id} revoked={revoked}"),
                    TerminalTone::Dim,
                    color,
                );
                write_line_flushed(err, &styled)
            }
            SessionEvent::CharterUpdated { charter, .. } => {
                if verbose && !quiet {
                    self.finish_streamed_line(out)?;
                    return write_line_flushed(
                        err,
                        &format!("[charter] {}", charter.render_mission_anchor(160)),
                    );
                }
                Ok(())
            }
            SessionEvent::MetricsUpdated { metrics, .. } => {
                if verbose && !quiet {
                    self.finish_streamed_line(out)?;
                    return write_line_flushed(
                        err,
                        &format!(
                            "[metrics] tool_calls={} succeeded={}",
                            metrics.get_tool_calls_attempted(),
                            metrics.get_tool_calls_succeeded()
                        ),
                    );
                }
                Ok(())
            }
            SessionEvent::CatalogUpdated { .. } => Ok(()),
        }
    }
}
