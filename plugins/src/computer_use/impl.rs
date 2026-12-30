use super::*;

/// Construction and report accessors for [`ComputerUsePlugin`].
impl ComputerUsePlugin {
    /// Creates the optional `builtin.computer_use` OS Accessibility Computer Use plugin.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`ComputerUsePlugin`].
    #[must_use]
    pub fn create() -> Self {
        let seed: FirstPartyManifestSeed = FirstPartyManifestSeed::new(
            PLUGIN_ID_BUILTIN_COMPUTER_USE.to_string(),
            COMPUTER_USE_NAME.to_string(),
            COMPUTER_USE_DESC.to_string(),
            PluginCategory::Automation,
            COMPUTER_USE_ICON.to_string(),
            PluginLockPolicy::Optional,
            true,
        );
        let capabilities: Vec<PluginCapability> = vec![
            PluginCapability::SidebarView,
            PluginCapability::SlashCommands,
            PluginCapability::AgentTools,
        ];
        let views: Vec<PluginViewSpec> = vec![make_center_view(
            VIEW_ID_COMPUTER_USE,
            COMPUTER_USE_VIEW_TITLE,
            COMPUTER_USE_ICON,
            SIDEBAR_ORDER_COMPUTER_USE,
        )];
        let commands: Vec<PluginSlashCommandSpec> = vec![make_slash_command(
            CMD_COMPUTER_USE,
            CMD_COMPUTER_USE_USAGE,
            CMD_COMPUTER_USE_DESC,
            &[CMD_A11Y_ALIAS, CMD_CU_ALIAS],
        )];
        let tools: Vec<PluginToolSpec> = vec![
            make_tool_spec(
                TOOL_COMPUTER_USE_LIST_APPS,
                TOOL_COMPUTER_USE_LIST_APPS_DESC,
                EMPTY_JSON_OBJECT_SCHEMA,
                0,
            ),
            make_tool_spec(
                TOOL_COMPUTER_USE_INSPECT_TREE,
                TOOL_COMPUTER_USE_INSPECT_TREE_DESC,
                SCHEMA_COMPUTER_USE_INSPECT_TREE,
                0,
            ),
            make_tool_spec(
                TOOL_COMPUTER_USE_FIND_ELEMENTS,
                TOOL_COMPUTER_USE_FIND_ELEMENTS_DESC,
                SCHEMA_COMPUTER_USE_FIND_ELEMENTS,
                0,
            ),
            make_tool_spec(
                TOOL_COMPUTER_USE_ACT,
                TOOL_COMPUTER_USE_ACT_DESC,
                SCHEMA_COMPUTER_USE_ACT,
                1,
            ),
            make_tool_spec(
                TOOL_COMPUTER_USE_BATCH,
                TOOL_COMPUTER_USE_BATCH_DESC,
                SCHEMA_COMPUTER_USE_BATCH,
                2,
            ),
            make_tool_spec(
                TOOL_COMPUTER_USE_ZOOM,
                TOOL_COMPUTER_USE_ZOOM_DESC,
                SCHEMA_COMPUTER_USE_ZOOM,
                0,
            ),
        ];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, tools);
        Self {
            manifest,
            last_report: None,
            snapshot_cache: ComputerUseSnapshotCache::default(),
        }
    }

    /// Returns a reference to the most recent [`ComputerUseReport`] produced by this plugin.
    ///
    /// # Returns
    ///
    /// - `Option<&ComputerUseReport>` - Latest accessibility report reference if available.
    #[must_use]
    pub fn last_report_ref(&self) -> Option<&ComputerUseReport> {
        let Self { last_report, .. } = self;
        last_report.as_ref()
    }

    /// Returns the active compile-target OS accessibility backend description.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Human-readable platform accessibility backend name.
    #[must_use]
    pub fn backend_label() -> &'static str {
        computer_use_backend_label()
    }

    /// Queries live host accessibility and screen-recording trust without triggering OS prompts.
    ///
    /// # Returns
    ///
    /// - `ComputerUsePermissionStatus` - Non-prompting host permission status.
    #[must_use]
    pub fn permission_status() -> ComputerUsePermissionStatus {
        query_computer_use_permissions()
    }

    /// Triggers native OS accessibility and (on macOS 26+) screen-recording trust prompts when missing.
    ///
    /// # Returns
    ///
    /// - `ComputerUsePermissionStatus` - Refreshed permission status after triggering missing prompts.
    #[must_use]
    pub fn request_permissions() -> ComputerUsePermissionStatus {
        request_computer_use_permissions()
    }

    /// Selects the most relevant macOS System Settings privacy deep link for the given permission posture.
    ///
    /// # Arguments
    ///
    /// - `ComputerUsePermissionStatus` - Live accessibility and screen-recording permission posture.
    ///
    /// # Returns
    ///
    /// - `&'static str` - macOS `x-apple.systempreferences:` URI targeting the missing permission pane.
    #[must_use]
    pub fn recommended_settings_url(status: ComputerUsePermissionStatus) -> &'static str {
        recommended_macos_settings_url(status)
    }

    /// Returns `true` when `tool_name` belongs to the built-in Computer Use accessibility plugin.
    ///
    /// # Arguments
    ///
    /// - `&str` - Tool identifier supplied by an LLM or host dispatcher.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for any `computer_use_*` or short alias tool handled by [`ComputerUsePlugin`].
    #[must_use]
    pub fn is_computer_use_tool(tool_name: &str) -> bool {
        matches!(
            tool_name,
            TOOL_COMPUTER_USE_LIST_APPS
                | TOOL_COMPUTER_USE_INSPECT_TREE
                | TOOL_COMPUTER_USE_FIND_ELEMENTS
                | TOOL_COMPUTER_USE_ACT
                | TOOL_COMPUTER_USE_BATCH
                | TOOL_COMPUTER_BATCH_ALIAS
                | TOOL_COMPUTER_USE_ZOOM
                | TOOL_COMPUTER_ZOOM_ALIAS
        )
    }

    /// Executes a Computer Use LLM tool completely outside the shared `PluginRegistry` lock using the process-shared snapshot cache so native AX IPC never deadlocks the UI thread.
    ///
    /// # Arguments
    ///
    /// - `&PluginToolCallRequest` - Tool identifier and JSON arguments.
    /// - `PermissionMode` - Active host permission posture.
    ///
    /// # Returns
    ///
    /// - `Option<PluginToolCallResult>` - Serialized accessibility report or batch outcome when matched.
    #[must_use]
    pub fn execute_tool_lock_free(
        request: &PluginToolCallRequest,
        permission_mode: PermissionMode,
    ) -> Option<PluginToolCallResult> {
        let snap: ComputerUseSnapshotCache = lock_shared_computer_use_cache().clone();
        let (_, result, updated_cache): (
            Option<ComputerUseReport>,
            Option<PluginToolCallResult>,
            Option<ComputerUseSnapshotCache>,
        ) = Self::run_tool_with_cache(request, permission_mode, &snap);
        if let Some(next_cache) = updated_cache {
            let mut cache: MutexGuard<'static, ComputerUseSnapshotCache> =
                lock_shared_computer_use_cache();
            *cache = next_cache;
        }
        result
    }

    /// Executes a computer-use slash command statelessly without acquiring the shared `PluginRegistry` write lock.
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Normalized slash command request.
    /// - `PermissionMode` - Active host permission posture.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Accessibility report and workbench blocks when matched.
    #[must_use]
    pub fn execute_command(
        request: &PluginCommandRequest,
        permission_mode: PermissionMode,
    ) -> Option<PluginCommandResult> {
        let (_, result): (Option<ComputerUseReport>, Option<PluginCommandResult>) =
            Self::run_command_inner(request, permission_mode);
        result
    }

    /// Runs a computer-use slash command and returns both the optional structured report and rendered command result.
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Normalized slash command request.
    /// - `PermissionMode` - Active host permission posture.
    ///
    /// # Returns
    ///
    /// - `(Option<ComputerUseReport>, Option<PluginCommandResult>)` - Optional report and command outcome.
    fn run_command_inner(
        request: &PluginCommandRequest,
        permission_mode: PermissionMode,
    ) -> (Option<ComputerUseReport>, Option<PluginCommandResult>) {
        let trigger: String = PluginManifest::normalize_slash_trigger(request.get_trigger());
        if trigger != CMD_COMPUTER_USE && trigger != CMD_A11Y_ALIAS && trigger != CMD_CU_ALIAS {
            return (None, None);
        }
        let raw_args: &str = request.get_args().trim();
        let (subcmd, rest): (&str, &str) = match raw_args.split_once(char::is_whitespace) {
            Some((head, tail)) => (head.trim(), tail.trim()),
            None => (raw_args, ""),
        };
        let sub_lower: String = subcmd.to_ascii_lowercase();
        let report: ComputerUseReport = if sub_lower.is_empty()
            || sub_lower == CU_SUBCMD_APPS
            || sub_lower == CU_SUBCMD_STATUS
        {
            list_accessible_apps()
        } else if sub_lower == CU_SUBCMD_GRANT {
            format_permission_status_report(request_computer_use_permissions())
        } else if sub_lower == CU_SUBCMD_PERMISSIONS {
            format_permission_status_report(query_computer_use_permissions())
        } else if sub_lower == CU_SUBCMD_TREE {
            let mut parts: Vec<&str> = rest
                .split(CU_DELIMITER_PIPE)
                .map(str::trim)
                .filter(|seg: &&str| !seg.is_empty())
                .collect();
            let app_opt: Option<&str> = if parts.is_empty() {
                None
            } else {
                Some(parts.remove(0))
            };
            let depth: usize = parts
                .first()
                .and_then(|d: &&str| d.parse::<usize>().ok())
                .unwrap_or(DEFAULT_CU_MAX_DEPTH);
            let mut captured: ComputerUseReport =
                inspect_accessibility_tree(app_opt, None, depth, DEFAULT_CU_MAX_NODES);
            if captured.get_ok() {
                let mut cache: MutexGuard<'static, ComputerUseSnapshotCache> =
                    lock_shared_computer_use_cache();
                Self::apply_snapshot_diff_to_report(
                    &mut captured,
                    &mut cache,
                    None,
                    DEFAULT_CU_MAX_NODES,
                    true,
                );
            }
            captured
        } else if sub_lower == CU_SUBCMD_FIND {
            let segs: Vec<&str> = rest.split(CU_DELIMITER_PIPE).map(str::trim).collect();
            let (app_opt, selector): (Option<&str>, &str) = if segs.len() >= 2 {
                (Some(segs[0]), segs[1])
            } else {
                (None, rest)
            };
            find_accessibility_elements(app_opt, None, selector, DEFAULT_CU_FIND_LIMIT)
        } else if sub_lower == CU_SUBCMD_ACT {
            let segs: Vec<&str> = rest.split(CU_DELIMITER_PIPE).map(str::trim).collect();
            if segs.len() < 3 {
                return (
                    None,
                    Some(with_plugin_i18n(
                        make_callout_result(
                            false,
                            format!("Usage: `{CMD_COMPUTER_USE_USAGE}`"),
                            CU_CALLOUT_TITLE,
                            format!(
                                "Provide `<app> | <selector> | <action> [| <value>]`. Usage: {CMD_COMPUTER_USE_USAGE}"
                            ),
                            DynamicTone::Warning,
                            Some(VIEW_ID_COMPUTER_USE),
                        ),
                        I18N_PLUGIN_REPLY_CU_USAGE_DESC,
                        &[(I18N_ARG_CMD, CMD_COMPUTER_USE_USAGE)],
                    )),
                );
            }
            let app_opt: Option<&str> = if segs[0].is_empty() {
                None
            } else {
                Some(segs[0])
            };
            let selector: &str = segs[1];
            let Some(action_kind) = parse_computer_use_action(segs[2]) else {
                return (
                    None,
                    Some(with_plugin_i18n(
                        make_callout_result(
                            false,
                            format!("Unknown accessibility action `{}`.", segs[2]),
                            CU_CALLOUT_TITLE,
                            format!(
                                "Unsupported action `{}`. Use press, focus, toggle, set_value, type_text, etc.",
                                segs[2]
                            ),
                            DynamicTone::Warning,
                            Some(VIEW_ID_COMPUTER_USE),
                        ),
                        I18N_PLUGIN_REPLY_CU_UNKNOWN_ACTION,
                        &[(I18N_ARG_ACTION, segs[2])],
                    )),
                );
            };
            let value_opt: Option<&str> = segs.get(3).copied();
            execute_accessibility_action(
                app_opt,
                None,
                selector,
                action_kind,
                value_opt,
                permission_mode,
            )
        } else {
            inspect_accessibility_tree(
                Some(raw_args),
                None,
                DEFAULT_CU_MAX_DEPTH,
                DEFAULT_CU_MAX_NODES,
            )
        };
        let ok: bool = report.get_ok();
        let summary: String = report.get_summary().clone();
        let blocks: Vec<DynamicUiBlock> = build_computer_use_blocks(&report);
        let mut res: PluginCommandResult = PluginCommandResult::new(ok, summary);
        let _: &mut PluginCommandResult = res
            .set_blocks(blocks)
            .set_focus_view_id(Some(VIEW_ID_COMPUTER_USE.to_string()));
        (Some(report), Some(res))
    }

    /// Formats a typed desktop `xa11y::Error` into an actionable host-aware diagnostic string.
    ///
    /// # Arguments
    ///
    /// - `&str` - Operation context prefix.
    /// - `&xa11y::Error` - Typed error returned by `xa11y`.
    ///
    /// # Returns
    ///
    /// - `String` - Actionable diagnostic message.
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    #[must_use]
    pub fn format_xa11y_error(context: &str, err: &xa11y::Error) -> String {
        format_xa11y_error(context, err)
    }

    /// Lists running desktop applications visible through the native OS accessibility API.
    ///
    /// # Returns
    ///
    /// - `ComputerUseReport` - Structured list of accessible applications or platform diagnostic.
    #[must_use]
    pub fn list_accessible_apps() -> ComputerUseReport {
        list_accessible_apps()
    }

    /// Captures a bounded native accessibility tree for a running application without screenshots.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional case-insensitive application name filter.
    /// - `Option<u32>` - Optional explicit process identifier.
    /// - `usize` - Maximum tree traversal depth.
    /// - `usize` - Maximum serialized accessibility nodes returned.
    ///
    /// # Returns
    ///
    /// - `ComputerUseReport` - Captured accessibility hierarchy or diagnostic summary.
    #[must_use]
    pub fn inspect_accessibility_tree(
        app_name: Option<&str>,
        pid: Option<u32>,
        max_depth: usize,
        max_nodes: usize,
    ) -> ComputerUseReport {
        inspect_accessibility_tree(app_name, pid, max_depth, max_nodes)
    }

    /// Queries native accessibility elements matching a CSS-like selector without screenshots.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional case-insensitive application name filter.
    /// - `Option<u32>` - Optional explicit process identifier.
    /// - `&str` - Selector string targeting role/name/value attributes.
    /// - `usize` - Maximum number of matching elements returned.
    ///
    /// # Returns
    ///
    /// - `ComputerUseReport` - Matching accessibility nodes or diagnostic summary.
    #[must_use]
    pub fn find_accessibility_elements(
        app_name: Option<&str>,
        pid: Option<u32>,
        selector: &str,
        limit: usize,
    ) -> ComputerUseReport {
        find_accessibility_elements(app_name, pid, selector, limit)
    }

    /// Dispatches a permission-gated native accessibility action against the first matching element.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional case-insensitive application name filter.
    /// - `Option<u32>` - Optional explicit process identifier.
    /// - `&str` - Accessibility selector identifying the target UI control.
    /// - `ComputerUseActionKind` - Native accessibility action verb.
    /// - `Option<&str>` - Optional payload for `set_value` or `type_text`.
    /// - `PermissionMode` - Active session permission policy.
    ///
    /// # Returns
    ///
    /// - `ComputerUseReport` - Action execution status and updated target summary.
    #[must_use]
    pub fn execute_accessibility_action(
        app_name: Option<&str>,
        pid: Option<u32>,
        selector: &str,
        action: ComputerUseActionKind,
        value: Option<&str>,
        permission: PermissionMode,
    ) -> ComputerUseReport {
        execute_accessibility_action(app_name, pid, selector, action, value, permission)
    }

    /// Evaluates whether an accessibility action crosses an authentication, payment, or irreversible safety boundary.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target accessibility selector or reference string.
    /// - `ComputerUseActionKind` - Requested action verb.
    /// - `Option<&ComputerUseNodeInfo>` - Optional resolved accessibility node metadata.
    ///
    /// # Returns
    ///
    /// - `Option<ComputerUseEscalation>` - Structured escalation payload when explicit confirmation is required.
    #[must_use]
    pub fn classify_safety_boundary(
        selector: &str,
        action: ComputerUseActionKind,
        target_node: Option<&ComputerUseNodeInfo>,
    ) -> Option<ComputerUseEscalation> {
        classify_cu_safety_boundary(selector, action, target_node)
    }

    /// Executes a sequential batch of accessibility steps with stop-on-first-failure, 3-boundary safety escalation, and trailing semantic diffing.
    ///
    /// # Arguments
    ///
    /// - `(u32, &str)` - Target `(pid, window_key)` snapshot cache key.
    /// - `&[ComputerUseBatchStep]` - Ordered steps to execute sequentially.
    /// - `PermissionMode` - Active host permission policy (`PlanReadOnly` blocks execution).
    /// - `ExecFn` - Callback executing one resolved `(selector, action, optional_value)` step.
    /// - `CaptureFn` - Optional post-batch accessibility tree capture callback for semantic diffing.
    ///
    /// # Returns
    ///
    /// - `ComputerUseBatchOutcome` - Execution counts, per-step outcomes, escalation payload, and trailing diff.
    #[must_use]
    pub fn execute_batch_with<ExecFn, CaptureFn>(
        &mut self,
        target: (u32, &str),
        steps: &[ComputerUseBatchStep],
        permission_mode: PermissionMode,
        mut exec_step: ExecFn,
        mut capture_after: CaptureFn,
    ) -> ComputerUseBatchOutcome
    where
        ExecFn: FnMut(&str, ComputerUseActionKind, Option<&str>) -> Result<(), String>,
        CaptureFn: FnMut() -> Option<Vec<ComputerUseNodeInfo>>,
    {
        let (pid, window_key): (u32, &str) = target;
        let total_count: usize = steps.len();
        if steps.is_empty() {
            return ComputerUseBatchOutcome::new(false, 0, 0, false, Vec::new(), String::new());
        }
        let mut outcomes: Vec<ComputerUseBatchStepOutcome> = Vec::with_capacity(total_count);
        let mut executed_count: usize = 0;
        let mut failed_index: Option<usize> = None;
        let mut requires_confirmation: bool = false;
        let mut escalation: Option<ComputerUseEscalation> = None;
        if permission_mode == PermissionMode::PlanReadOnly {
            outcomes.push(ComputerUseBatchStepOutcome::new(
                0,
                steps[0].get_selector().clone(),
                steps[0].get_action().as_str().to_string(),
                false,
                false,
                CU_ERR_READ_ONLY_MODE.to_string(),
            ));
            let mut blocked: ComputerUseBatchOutcome =
                ComputerUseBatchOutcome::new(false, 0, total_count, false, outcomes, String::new());
            let _: &mut ComputerUseBatchOutcome = blocked.set_failed_index(Some(0));
            return blocked;
        }
        for (idx, step) in steps.iter().enumerate() {
            let act: ComputerUseActionKind = step.get_action();
            let act_label: String = act.as_str().to_string();
            let raw_sel: &str = step.get_selector().trim();
            let raw_ref: &str = step.get_ref_id().trim();
            let (resolved_sel, resolved_node): (String, Option<ComputerUseNodeInfo>) =
                if !raw_sel.is_empty() {
                    (raw_sel.to_string(), None)
                } else if !raw_ref.is_empty() {
                    let node_opt: Option<ComputerUseCompactNode> = self
                        .get_snapshot_cache()
                        .resolve_ref_node(pid, window_key, raw_ref)
                        .cloned();
                    let Some(compact) = node_opt else {
                        outcomes.push(ComputerUseBatchStepOutcome::new(
                            idx,
                            raw_ref.to_string(),
                            act_label,
                            false,
                            false,
                            CU_ERR_UNKNOWN_REF.to_string(),
                        ));
                        failed_index = Some(idx);
                        break;
                    };
                    let info: ComputerUseNodeInfo = ComputerUseNodeInfo::new(
                        compact.get_depth(),
                        compact.get_role().clone(),
                        compact.get_name().clone(),
                        compact.get_value().clone(),
                        Vec::new(),
                        compact.get_states().clone(),
                    );
                    (compact.to_selector(), Some(info))
                } else {
                    outcomes.push(ComputerUseBatchStepOutcome::new(
                        idx,
                        String::new(),
                        act_label,
                        false,
                        false,
                        CU_ERR_EMPTY_SELECTOR.to_string(),
                    ));
                    failed_index = Some(idx);
                    break;
                };
            if !step.get_confirmed()
                && !permission_mode.is_yolo()
                && let Some(esc) =
                    classify_cu_safety_boundary(&resolved_sel, act, resolved_node.as_ref())
            {
                outcomes.push(ComputerUseBatchStepOutcome::new(
                    idx,
                    resolved_sel,
                    act_label,
                    false,
                    true,
                    esc.get_reason().clone(),
                ));
                requires_confirmation = true;
                escalation = Some(esc);
                failed_index = Some(idx);
                break;
            }
            executed_count = executed_count.saturating_add(1);
            match exec_step(&resolved_sel, act, step.try_get_value()) {
                Ok(()) => {
                    outcomes.push(ComputerUseBatchStepOutcome::new(
                        idx,
                        resolved_sel,
                        act_label,
                        true,
                        false,
                        CU_STEP_OK_MSG.to_string(),
                    ));
                }
                Err(err) => {
                    outcomes.push(ComputerUseBatchStepOutcome::new(
                        idx,
                        resolved_sel,
                        act_label,
                        false,
                        false,
                        err,
                    ));
                    failed_index = Some(idx);
                    break;
                }
            }
        }
        let mut diff_text: String = String::new();
        let mut diff_truncated: bool = false;
        let mut diff_remaining: usize = 0;
        if executed_count > 0
            && let Some(after_nodes) = capture_after()
        {
            let (_, diff): (Vec<ComputerUseCompactNode>, ComputerUseSemanticDiff) = self
                .get_mut_snapshot_cache()
                .update_and_diff(pid, window_key, &after_nodes, DEFAULT_CU_DIFF_MAX_LINES);
            diff_text = diff.get_text().clone();
            diff_truncated = diff.get_truncated();
            diff_remaining = diff.get_remaining_count();
        }
        let mut outcome: ComputerUseBatchOutcome = ComputerUseBatchOutcome::new(
            failed_index.is_none(),
            executed_count,
            total_count,
            requires_confirmation,
            outcomes,
            diff_text,
        );
        let _: &mut ComputerUseBatchOutcome = outcome
            .set_diff_truncated(diff_truncated)
            .set_diff_remaining_count(diff_remaining)
            .set_failed_index(failed_index)
            .set_escalation(escalation);
        outcome
    }
    /// Updates `cache` with `report`'s captured nodes and writes the resulting semantic diff and optional compact tree onto `report`.
    ///
    /// # Arguments
    ///
    /// - `&mut ComputerUseReport` - Captured accessibility report to enrich.
    /// - `&mut ComputerUseSnapshotCache` - Snapshot cache updated with the captured node list.
    /// - `Option<u32>` - Optional explicit target process identifier overriding `report.get_target_pid()`.
    /// - `usize` - Maximum compact tree node budget.
    /// - `bool` - When `true`, also formats and stores the compact tree text.
    pub(crate) fn apply_snapshot_diff_to_report(
        report: &mut ComputerUseReport,
        cache: &mut ComputerUseSnapshotCache,
        pid_opt: Option<u32>,
        max_nodes: usize,
        include_compact_tree: bool,
    ) {
        let resolved_pid: u32 = pid_opt.or(report.get_target_pid()).unwrap_or(0);
        let target_key: String = report.get_target_app().clone();
        let raw_nodes: Vec<ComputerUseNodeInfo> = report.get_nodes().clone();
        let (compact, diff): (Vec<ComputerUseCompactNode>, ComputerUseSemanticDiff) = cache
            .update_and_diff(
                resolved_pid,
                &target_key,
                &raw_nodes,
                DEFAULT_CU_DIFF_MAX_LINES,
            );
        if include_compact_tree {
            let clamped_nodes: usize = max_nodes.clamp(1, MAX_CU_NODES);
            let (tree_text, tree_trunc, tree_rem): (String, bool, usize) =
                ComputerUseSnapshotCache::render_compact_tree(&compact, clamped_nodes);
            let merged_trunc: bool = report.get_truncated() || tree_trunc;
            let _: &mut ComputerUseReport = report
                .set_compact_tree(tree_text)
                .set_diff_text(diff.get_text().clone())
                .set_truncated(merged_trunc)
                .set_remaining_count(tree_rem.max(diff.get_remaining_count()));
        } else {
            let merged_trunc: bool = report.get_truncated() || diff.get_truncated();
            let _: &mut ComputerUseReport = report
                .set_diff_text(diff.get_text().clone())
                .set_truncated(merged_trunc)
                .set_remaining_count(diff.get_remaining_count());
        }
    }

    /// Executes a Computer Use LLM tool against a cloned snapshot cache without holding any lock during blocking `xa11y` OS IPC.
    ///
    /// # Arguments
    ///
    /// - `&PluginToolCallRequest` - Tool identifier and JSON arguments.
    /// - `PermissionMode` - Active host permission posture.
    /// - `&ComputerUseSnapshotCache` - Starting snapshot cache used for `ref` resolution and semantic diffing.
    ///
    /// # Returns
    ///
    /// - `ComputerUseToolExecution` - Optional report, serialized tool result, and updated snapshot cache when mutated.
    fn run_tool_with_cache(
        request: &PluginToolCallRequest,
        permission_mode: PermissionMode,
        initial_cache: &ComputerUseSnapshotCache,
    ) -> ComputerUseToolExecution {
        let tool_name: &str = request.get_tool_name().as_str();
        let args_json: &str = request.get_arguments_json().as_str();
        let mut updated_cache: Option<ComputerUseSnapshotCache> = None;
        let report: ComputerUseReport = match tool_name {
            TOOL_COMPUTER_USE_LIST_APPS => list_accessible_apps(),
            TOOL_COMPUTER_USE_INSPECT_TREE => {
                let app_opt: Option<String> = extract_json_string(args_json, CU_JSON_KEY_APP_NAME);
                let pid_opt: Option<u32> =
                    extract_json_usize(args_json, CU_JSON_KEY_PID).map(|v: usize| v as u32);
                let depth: usize = extract_json_usize(args_json, CU_JSON_KEY_MAX_DEPTH)
                    .unwrap_or(DEFAULT_CU_MAX_DEPTH);
                let max_nodes: usize = extract_json_usize(args_json, CU_JSON_KEY_MAX_NODES)
                    .unwrap_or(DEFAULT_CU_MAX_NODES);
                let mut report: ComputerUseReport =
                    inspect_accessibility_tree(app_opt.as_deref(), pid_opt, depth, max_nodes);
                if report.get_ok() {
                    let mut next_cache: ComputerUseSnapshotCache = initial_cache.clone();
                    Self::apply_snapshot_diff_to_report(
                        &mut report,
                        &mut next_cache,
                        pid_opt,
                        max_nodes,
                        true,
                    );
                    updated_cache = Some(next_cache);
                }
                report
            }
            TOOL_COMPUTER_USE_FIND_ELEMENTS => {
                let Some(selector) = extract_json_string(args_json, CU_JSON_KEY_SELECTOR) else {
                    return (
                        None,
                        Some(PluginToolCallResult::new(
                            false,
                            format!("Missing `{CU_JSON_KEY_SELECTOR}` argument."),
                        )),
                        None,
                    );
                };
                let app_opt: Option<String> = extract_json_string(args_json, CU_JSON_KEY_APP_NAME);
                let pid_opt: Option<u32> =
                    extract_json_usize(args_json, CU_JSON_KEY_PID).map(|v: usize| v as u32);
                let limit: usize = extract_json_usize(args_json, CU_JSON_KEY_LIMIT)
                    .unwrap_or(DEFAULT_CU_FIND_LIMIT);
                find_accessibility_elements(app_opt.as_deref(), pid_opt, &selector, limit)
            }
            TOOL_COMPUTER_USE_ACT => {
                let mut app_opt: Option<String> =
                    extract_json_string(args_json, CU_JSON_KEY_APP_NAME);
                let mut pid_opt: Option<u32> =
                    extract_json_usize(args_json, CU_JSON_KEY_PID).map(|v: usize| v as u32);
                let window_key: String = app_opt.clone().unwrap_or_default();
                let (selector, resolved_node): (String, Option<ComputerUseNodeInfo>) =
                    if let Some(sel) = extract_json_string(args_json, CU_JSON_KEY_SELECTOR) {
                        (sel, None)
                    } else if let Some(ref_id) = extract_json_string(args_json, CU_JSON_KEY_REF)
                        .or_else(|| extract_json_string(args_json, CU_JSON_KEY_REF_ID))
                    {
                        let looked_up: Option<(u32, String, ComputerUseCompactNode)> =
                            initial_cache
                                .resolve_ref_with_target(pid_opt.unwrap_or(0), &window_key, &ref_id)
                                .map(
                                    |(c_pid, c_key, compact): (
                                        u32,
                                        String,
                                        &ComputerUseCompactNode,
                                    )| {
                                        (c_pid, c_key, compact.clone())
                                    },
                                );
                        match looked_up {
                            Some((cached_pid, cached_key, compact)) => {
                                if app_opt.is_none() && !cached_key.is_empty() {
                                    app_opt = Some(cached_key);
                                }
                                if pid_opt.is_none() && cached_pid != 0 {
                                    pid_opt = Some(cached_pid);
                                }
                                let info: ComputerUseNodeInfo = ComputerUseNodeInfo::new(
                                    compact.get_depth(),
                                    compact.get_role().clone(),
                                    compact.get_name().clone(),
                                    compact.get_value().clone(),
                                    Vec::new(),
                                    compact.get_states().clone(),
                                );
                                (compact.to_selector(), Some(info))
                            }
                            None => {
                                return (
                                    None,
                                    Some(PluginToolCallResult::new(
                                        false,
                                        CU_ERR_UNKNOWN_REF.to_string(),
                                    )),
                                    None,
                                );
                            }
                        }
                    } else {
                        return (
                            None,
                            Some(PluginToolCallResult::new(
                                false,
                                format!("Missing `{CU_JSON_KEY_SELECTOR}` argument."),
                            )),
                            None,
                        );
                    };
                let Some(action_raw) = extract_json_string(args_json, CU_JSON_KEY_ACTION) else {
                    return (
                        None,
                        Some(PluginToolCallResult::new(
                            false,
                            format!("Missing `{CU_JSON_KEY_ACTION}` argument."),
                        )),
                        None,
                    );
                };
                let Some(action_kind) = parse_computer_use_action(&action_raw) else {
                    return (
                        None,
                        Some(PluginToolCallResult::new(
                            false,
                            format!("Unsupported accessibility action `{action_raw}`."),
                        )),
                        None,
                    );
                };
                let value_opt: Option<String> = extract_json_string(args_json, CU_JSON_KEY_VALUE);
                let confirmed: bool = from_str::<Value>(args_json)
                    .map(|val: Value| json_value_bool(&val, CU_JSON_KEY_CONFIRMED))
                    .unwrap_or(false);
                if !confirmed
                    && !permission_mode.is_yolo()
                    && let Some(node_ref) = resolved_node.as_ref()
                    && let Some(esc) =
                        classify_cu_safety_boundary(&selector, action_kind, Some(node_ref))
                {
                    let esc_report: ComputerUseReport = computer_use_escalation_report(
                        computer_use_backend_label().to_string(),
                        app_opt.unwrap_or_default(),
                        esc,
                    );
                    let blocks: Vec<DynamicUiBlock> = build_computer_use_blocks(&esc_report);
                    let payload: String = to_string(&esc_report).unwrap_or_default();
                    let mut res: PluginToolCallResult = PluginToolCallResult::new(false, payload);
                    let _: &mut PluginToolCallResult = res.set_blocks(blocks);
                    return (Some(esc_report), Some(res), None);
                }
                let mut report: ComputerUseReport = execute_accessibility_action_checked(
                    app_opt.as_deref(),
                    pid_opt,
                    &selector,
                    action_kind,
                    value_opt.as_deref(),
                    permission_mode,
                    confirmed,
                );
                if report.get_ok() {
                    let after: ComputerUseReport = inspect_accessibility_tree(
                        app_opt.as_deref(),
                        pid_opt,
                        DEFAULT_CU_MAX_DEPTH,
                        DEFAULT_CU_MAX_NODES,
                    );
                    if after.get_ok() {
                        let mut next_cache: ComputerUseSnapshotCache = initial_cache.clone();
                        let mut diff_source: ComputerUseReport = after;
                        Self::apply_snapshot_diff_to_report(
                            &mut diff_source,
                            &mut next_cache,
                            pid_opt,
                            DEFAULT_CU_MAX_NODES,
                            false,
                        );
                        updated_cache = Some(next_cache);
                        let merged_trunc: bool =
                            report.get_truncated() || diff_source.get_truncated();
                        let _: &mut ComputerUseReport = report
                            .set_diff_text(diff_source.get_diff_text().clone())
                            .set_truncated(merged_trunc)
                            .set_remaining_count(diff_source.get_remaining_count());
                    }
                }
                report
            }
            TOOL_COMPUTER_USE_BATCH | TOOL_COMPUTER_BATCH_ALIAS => {
                let (steps, app_opt, pid_opt, max_depth, max_nodes): ParsedComputerUseBatchArgs =
                    match parse_cu_batch_args(args_json) {
                        Ok(parsed) => parsed,
                        Err(err) => {
                            return (None, Some(PluginToolCallResult::new(false, err)), None);
                        }
                    };
                if steps.is_empty() {
                    return (
                        None,
                        Some(PluginToolCallResult::new(
                            false,
                            CU_ERR_EMPTY_BATCH.to_string(),
                        )),
                        None,
                    );
                }
                let pid: u32 = pid_opt.unwrap_or(0);
                let window_key: String = app_opt.clone().unwrap_or_default();
                let mut temp_plugin: ComputerUsePlugin = ComputerUsePlugin::create();
                let _: &mut ComputerUsePlugin =
                    temp_plugin.set_snapshot_cache(initial_cache.clone());
                let resolved_target: (Option<String>, Option<u32>) = if app_opt.is_none() {
                    let first_ref: Option<&str> = steps
                        .iter()
                        .map(|st: &ComputerUseBatchStep| st.get_ref_id().trim())
                        .find(|r: &&str| !r.is_empty());
                    if let Some(ref_id) = first_ref
                        && let Some((c_pid, c_key, _)) = temp_plugin
                            .get_snapshot_cache()
                            .resolve_ref_with_target(pid, &window_key, ref_id)
                    {
                        let next_app: Option<String> =
                            if c_key.is_empty() { None } else { Some(c_key) };
                        let next_pid: Option<u32> = if pid_opt.is_some() {
                            pid_opt
                        } else if c_pid != 0 {
                            Some(c_pid)
                        } else {
                            None
                        };
                        (next_app, next_pid)
                    } else {
                        (app_opt, pid_opt)
                    }
                } else {
                    (app_opt, pid_opt)
                };
                let (eff_app_opt, eff_pid_opt): (Option<String>, Option<u32>) = resolved_target;
                let eff_pid: u32 = eff_pid_opt.unwrap_or(0);
                let eff_key: String = eff_app_opt.clone().unwrap_or_default();
                let batch_outcome: ComputerUseBatchOutcome = temp_plugin.execute_batch_with(
                    (eff_pid, &eff_key),
                    &steps,
                    permission_mode,
                    |sel: &str, act: ComputerUseActionKind, val: Option<&str>| {
                        let step_rep: ComputerUseReport = execute_accessibility_action_checked(
                            eff_app_opt.as_deref(),
                            eff_pid_opt,
                            sel,
                            act,
                            val,
                            permission_mode,
                            true,
                        );
                        if step_rep.get_ok() {
                            Ok(())
                        } else {
                            Err(step_rep.get_summary().clone())
                        }
                    },
                    || {
                        let after: ComputerUseReport = inspect_accessibility_tree(
                            eff_app_opt.as_deref(),
                            eff_pid_opt,
                            max_depth,
                            max_nodes,
                        );
                        if after.get_ok() {
                            Some(after.get_nodes().clone())
                        } else {
                            None
                        }
                    },
                );
                let next_cache: Option<ComputerUseSnapshotCache> =
                    if batch_outcome.get_executed_count() > 0 {
                        Some(temp_plugin.get_snapshot_cache().clone())
                    } else {
                        None
                    };
                let ok: bool = batch_outcome.get_ok();
                let summary: String = format!(
                    "Batch executed {}/{} step(s) (ok={ok}, requires_confirmation={}).",
                    batch_outcome.get_executed_count(),
                    batch_outcome.get_total_count(),
                    batch_outcome.get_requires_confirmation()
                );
                let mut report: ComputerUseReport = ComputerUseReport::new(
                    ok,
                    computer_use_backend_label().to_string(),
                    eff_key,
                    summary,
                    Vec::new(),
                    Vec::new(),
                    batch_outcome.get_diff_truncated(),
                );
                let _: &mut ComputerUseReport = report
                    .set_diff_text(batch_outcome.get_diff_text().clone())
                    .set_remaining_count(batch_outcome.get_diff_remaining_count())
                    .set_requires_confirmation(batch_outcome.get_requires_confirmation())
                    .set_escalation(batch_outcome.try_get_escalation().cloned());
                let blocks: Vec<DynamicUiBlock> = build_computer_use_blocks(&report);
                let payload: String = to_string(&batch_outcome).unwrap_or_default();
                let mut res: PluginToolCallResult = PluginToolCallResult::new(ok, payload);
                let _: &mut PluginToolCallResult = res.set_blocks(blocks);
                return (Some(report), Some(res), next_cache);
            }
            TOOL_COMPUTER_USE_ZOOM | TOOL_COMPUTER_ZOOM_ALIAS => {
                let root: Value = match from_str::<Value>(args_json) {
                    Ok(val) => val,
                    Err(_) => {
                        return (
                            None,
                            Some(PluginToolCallResult::new(
                                false,
                                CU_ERR_INVALID_ARGS_JSON.to_string(),
                            )),
                            None,
                        );
                    }
                };
                let rect: (u32, u32, u32, u32) = (
                    json_value_u32(&root, CU_JSON_KEY_X),
                    json_value_u32(&root, CU_JSON_KEY_Y),
                    json_value_u32(&root, CU_JSON_KEY_WIDTH),
                    json_value_u32(&root, CU_JSON_KEY_HEIGHT),
                );
                let frame: (u32, u32) = (
                    json_value_u32(&root, CU_JSON_KEY_FRAME_WIDTH),
                    json_value_u32(&root, CU_JSON_KEY_FRAME_HEIGHT),
                );
                let scale: u32 = json_value_u32(&root, CU_JSON_KEY_SCALE);
                let Some(bounds) = ComputerUseZoomBounds::clamp(rect, frame, scale) else {
                    return (
                        None,
                        Some(PluginToolCallResult::new(
                            false,
                            CU_ERR_INVALID_ZOOM_FRAME.to_string(),
                        )),
                        None,
                    );
                };
                let summary: String = format!(
                    "Zoomed region ({}, {}, {}x{}) at {}x -> {}x{} within {}x{}.",
                    bounds.get_x(),
                    bounds.get_y(),
                    bounds.get_width(),
                    bounds.get_height(),
                    bounds.get_scale(),
                    bounds.get_output_width(),
                    bounds.get_output_height(),
                    bounds.get_frame_width(),
                    bounds.get_frame_height()
                );
                let report: ComputerUseReport = ComputerUseReport::new(
                    true,
                    computer_use_backend_label().to_string(),
                    String::new(),
                    summary,
                    Vec::new(),
                    Vec::new(),
                    false,
                );
                let blocks: Vec<DynamicUiBlock> = build_computer_use_blocks(&report);
                let payload: String = to_string(&bounds).unwrap_or_default();
                let mut res: PluginToolCallResult = PluginToolCallResult::new(true, payload);
                let _: &mut PluginToolCallResult = res.set_blocks(blocks);
                return (Some(report), Some(res), None);
            }
            _ => return (None, None, None),
        };
        let ok: bool = report.get_ok();
        let blocks: Vec<DynamicUiBlock> = build_computer_use_blocks(&report);
        let payload: String = to_string(&report).unwrap_or_default();
        let mut res: PluginToolCallResult = PluginToolCallResult::new(ok, payload);
        let _: &mut PluginToolCallResult = res.set_blocks(blocks);
        (Some(report), Some(res), updated_cache)
    }
}

/// Optional-field accessor helpers for [`ComputerUseReport`].
impl ComputerUseReport {
    /// Returns the attached safety escalation payload without panicking when absent.
    ///
    /// # Returns
    ///
    /// - `Option<&ComputerUseEscalation>` - Safety escalation details when present.
    #[must_use]
    pub fn try_get_escalation(&self) -> Option<&ComputerUseEscalation> {
        let Self { escalation, .. } = self;
        escalation.as_ref()
    }
}

/// Formatting and selector conversion helpers for [`ComputerUseCompactNode`].
impl ComputerUseCompactNode {
    /// Renders this compact accessibility node as a single indented line with its stable `e<n>` reference.
    ///
    /// # Returns
    ///
    /// - `String` - Single-line representation containing ref, role, name, and decision-relevant metadata.
    #[must_use]
    pub fn format_line(&self) -> String {
        let indent: String = "  ".repeat(self.get_depth().min(16));
        let name_part: String = if self.get_name().is_empty() {
            String::new()
        } else {
            format!(" \"{}\"", escape_cu_inline(self.get_name()))
        };
        let mut meta: Vec<String> = self.get_states().clone();
        if !self.get_value().is_empty() {
            meta.push(format!("val=\"{}\"", escape_cu_inline(self.get_value())));
        }
        let meta_part: String = if meta.is_empty() {
            String::new()
        } else {
            format!(" [{}]", meta.join(CU_ACTION_JOIN_SEP))
        };
        format!(
            "{indent}{} {}{name_part}{meta_part}",
            self.get_ref_id(),
            self.get_role()
        )
    }

    /// Converts this compact node into a quote-safe Playwright-style `xa11y` accessibility selector string.
    ///
    /// # Returns
    ///
    /// - `String` - Role-only or quote-safe `role[name=...]` accessibility selector.
    #[must_use]
    pub fn to_selector(&self) -> String {
        build_cu_selector(self.get_role(), self.get_name())
    }
}

/// Default bounded cache initializer for [`ComputerUseSnapshotCache`].
impl Default for ComputerUseSnapshotCache {
    /// Creates an empty snapshot cache with [`DEFAULT_CU_SNAPSHOT_CACHE_CAP`] capacity.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty bounded snapshot cache.
    fn default() -> Self {
        Self::with_capacity(DEFAULT_CU_SNAPSHOT_CACHE_CAP)
    }
}

/// Bounded snapshot caching, stable ref assignment, and semantic diffing for [`ComputerUseSnapshotCache`].
impl ComputerUseSnapshotCache {
    /// Creates an empty snapshot cache retaining at most `max_entries.max(1)` window snapshots.
    ///
    /// # Arguments
    ///
    /// - `usize` - Maximum cached `(pid, window_key)` entries.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty snapshot cache with the requested capacity.
    #[must_use]
    pub fn with_capacity(max_entries: usize) -> Self {
        Self::new(max_entries.max(1), Vec::new())
    }

    /// Updates the cached snapshot for `(pid, window_key)`, preserving stable `e<n>` refs and emitting a bounded `~/+/-` diff.
    ///
    /// # Arguments
    ///
    /// - `u32` - Target process identifier (`0` when scoped solely by application name).
    /// - `&str` - Application or window key (matched ASCII case-insensitively).
    /// - `&[ComputerUseNodeInfo]` - Newly captured raw accessibility nodes.
    /// - `usize` - Maximum diff lines emitted before setting `truncated = true`.
    ///
    /// # Returns
    ///
    /// - `(Vec<ComputerUseCompactNode>, ComputerUseSemanticDiff)` - Assigned compact nodes and semantic diff against the previous snapshot.
    #[must_use]
    pub fn update_and_diff(
        &mut self,
        pid: u32,
        window_key: &str,
        raw_nodes: &[ComputerUseNodeInfo],
        max_lines: usize,
    ) -> (Vec<ComputerUseCompactNode>, ComputerUseSemanticDiff) {
        let norm_key: String = window_key.trim().to_ascii_lowercase();
        let existing_idx: Option<usize> =
            self.get_entries()
                .iter()
                .position(|e: &ComputerUseSnapshotEntry| {
                    e.get_pid() == pid && e.get_window_key() == &norm_key
                });
        let had_prev: bool = existing_idx.is_some();
        let prev_nodes: Vec<ComputerUseCompactNode> = existing_idx
            .map(|i: usize| self.get_entries()[i].get_nodes().clone())
            .unwrap_or_default();
        let mut next_ref_seq: usize = existing_idx
            .map(|i: usize| self.get_entries()[i].get_next_ref_seq().max(1))
            .unwrap_or(1);
        let mut occ_counts: Vec<(String, usize)> = Vec::new();
        let mut compact_nodes: Vec<ComputerUseCompactNode> = Vec::with_capacity(raw_nodes.len());
        for raw in raw_nodes.iter() {
            let role: String = normalize_cu_role_name(raw.get_role());
            let name: String = escape_cu_inline(raw.get_name().trim());
            let base_key: String = format!("{}|{role}|{name}", raw.get_depth());
            let occ_idx: usize = if let Some(pair) = occ_counts
                .iter_mut()
                .find(|p: &&mut (String, usize)| p.0 == base_key)
            {
                pair.1 = pair.1.saturating_add(1);
                pair.1
            } else {
                occ_counts.push((base_key.clone(), 0));
                0
            };
            let fingerprint: String = format!("{base_key}#{occ_idx}");
            let ref_id: String = if let Some(prev) = prev_nodes
                .iter()
                .find(|p: &&ComputerUseCompactNode| p.get_fingerprint() == &fingerprint)
            {
                prev.get_ref_id().clone()
            } else {
                let assigned: String = format!("{CU_REF_PREFIX}{next_ref_seq}");
                next_ref_seq = next_ref_seq.saturating_add(1);
                assigned
            };
            let value: String = truncate_cu_compact_value(raw.get_value());
            let states: Vec<String> = filter_cu_decision_states(raw.get_states());
            compact_nodes.push(ComputerUseCompactNode::new(
                ref_id,
                raw.get_depth(),
                role,
                name,
                value,
                states,
                fingerprint,
            ));
        }
        let mut all_entries: Vec<ComputerUseDiffEntry> = Vec::new();
        if had_prev {
            for prev in prev_nodes.iter() {
                let still_present: bool = compact_nodes.iter().any(|c: &ComputerUseCompactNode| {
                    c.get_fingerprint() == prev.get_fingerprint()
                });
                if !still_present {
                    all_entries.push(ComputerUseDiffEntry::new(
                        ComputerUseDiffKind::Removed,
                        prev.get_ref_id().clone(),
                        format!("- {}", prev.format_line()),
                    ));
                }
            }
            for curr in compact_nodes.iter() {
                match prev_nodes.iter().find(|p: &&ComputerUseCompactNode| {
                    p.get_fingerprint() == curr.get_fingerprint()
                }) {
                    None => {
                        all_entries.push(ComputerUseDiffEntry::new(
                            ComputerUseDiffKind::Added,
                            curr.get_ref_id().clone(),
                            format!("+ {}", curr.format_line()),
                        ));
                    }
                    Some(prev) => {
                        if prev.get_value() != curr.get_value()
                            || prev.get_states() != curr.get_states()
                        {
                            all_entries.push(ComputerUseDiffEntry::new(
                                ComputerUseDiffKind::Changed,
                                curr.get_ref_id().clone(),
                                format!("~ {}", curr.format_line()),
                            ));
                        }
                    }
                }
            }
        }
        let (truncated, remaining_count): (bool, usize) = if all_entries.len() > max_lines {
            let rem: usize = all_entries.len() - max_lines;
            all_entries.truncate(max_lines);
            (true, rem)
        } else {
            (false, 0)
        };
        let text: String = all_entries
            .iter()
            .map(|e: &ComputerUseDiffEntry| e.get_line().as_str())
            .collect::<Vec<&str>>()
            .join("\n");
        let updated: ComputerUseSnapshotEntry =
            ComputerUseSnapshotEntry::new(pid, norm_key, next_ref_seq, compact_nodes.clone());
        let cap: usize = self.get_max_entries().max(1);
        let entries: &mut Vec<ComputerUseSnapshotEntry> = self.get_mut_entries();
        if let Some(idx) = existing_idx {
            entries[idx] = updated;
        } else {
            entries.push(updated);
            if entries.len() > cap {
                let excess: usize = entries.len() - cap;
                let _: Vec<ComputerUseSnapshotEntry> = entries.drain(..excess).collect();
            }
        }
        (
            compact_nodes,
            ComputerUseSemanticDiff::new(all_entries, text, truncated, remaining_count),
        )
    }

    /// Resolves a short reference (`e1..`) inside `(pid, window_key)` along with its owning cached target `(pid, window_key)`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Target process identifier (`0` when unspecified).
    /// - `&str` - Application or window key (empty falls back to the latest matching snapshot).
    /// - `&str` - Compact reference identifier (e.g. `"e2"`).
    ///
    /// # Returns
    ///
    /// - `Option<(u32, String, &ComputerUseCompactNode)>` - Resolved `(pid, window_key, compact_node)` tuple when found.
    #[must_use]
    pub fn resolve_ref_with_target(
        &self,
        pid: u32,
        window_key: &str,
        ref_id: &str,
    ) -> Option<(u32, String, &ComputerUseCompactNode)> {
        let norm_key: String = window_key.trim().to_ascii_lowercase();
        let norm_ref: &str = ref_id.trim();
        let entries: &[ComputerUseSnapshotEntry] = self.get_entries().as_slice();
        if !norm_key.is_empty() {
            if let Some(found) = entries
                .iter()
                .rev()
                .find(|e: &&ComputerUseSnapshotEntry| {
                    e.get_pid() == pid && e.get_window_key() == &norm_key
                })
                .and_then(|e: &ComputerUseSnapshotEntry| {
                    e.get_nodes()
                        .iter()
                        .find(|n: &&ComputerUseCompactNode| {
                            n.get_ref_id().eq_ignore_ascii_case(norm_ref)
                        })
                        .map(|n: &ComputerUseCompactNode| {
                            (e.get_pid(), e.get_window_key().clone(), n)
                        })
                })
            {
                return Some(found);
            }
            return entries
                .iter()
                .rev()
                .filter(|e: &&ComputerUseSnapshotEntry| {
                    e.get_window_key() == &norm_key && (pid == 0 || e.get_pid() == 0)
                })
                .find_map(|e: &ComputerUseSnapshotEntry| {
                    e.get_nodes()
                        .iter()
                        .find(|n: &&ComputerUseCompactNode| {
                            n.get_ref_id().eq_ignore_ascii_case(norm_ref)
                        })
                        .map(|n: &ComputerUseCompactNode| {
                            (e.get_pid(), e.get_window_key().clone(), n)
                        })
                });
        }
        if pid != 0
            && let Some(found) = entries
                .iter()
                .rev()
                .filter(|e: &&ComputerUseSnapshotEntry| e.get_pid() == pid)
                .find_map(|e: &ComputerUseSnapshotEntry| {
                    e.get_nodes()
                        .iter()
                        .find(|n: &&ComputerUseCompactNode| {
                            n.get_ref_id().eq_ignore_ascii_case(norm_ref)
                        })
                        .map(|n: &ComputerUseCompactNode| {
                            (e.get_pid(), e.get_window_key().clone(), n)
                        })
                })
        {
            return Some(found);
        }
        entries
            .iter()
            .rev()
            .find_map(|e: &ComputerUseSnapshotEntry| {
                e.get_nodes()
                    .iter()
                    .find(|n: &&ComputerUseCompactNode| {
                        n.get_ref_id().eq_ignore_ascii_case(norm_ref)
                    })
                    .map(|n: &ComputerUseCompactNode| (e.get_pid(), e.get_window_key().clone(), n))
            })
    }

    /// Resolves a short reference (`e1..`) inside `(pid, window_key)` to its cached [`ComputerUseCompactNode`].
    ///
    /// # Arguments
    ///
    /// - `u32` - Target process identifier.
    /// - `&str` - Application or window key.
    /// - `&str` - Compact reference identifier (e.g. `"e2"`).
    ///
    /// # Returns
    ///
    /// - `Option<&ComputerUseCompactNode>` - Cached compact node when found.
    #[must_use]
    pub fn resolve_ref_node(
        &self,
        pid: u32,
        window_key: &str,
        ref_id: &str,
    ) -> Option<&ComputerUseCompactNode> {
        self.resolve_ref_with_target(pid, window_key, ref_id)
            .map(|(_, _, node): (u32, String, &ComputerUseCompactNode)| node)
    }

    /// Resolves a short reference (`e1..`) inside `(pid, window_key)` into a Playwright-style accessibility selector.
    ///
    /// # Arguments
    ///
    /// - `u32` - Target process identifier.
    /// - `&str` - Application or window key.
    /// - `&str` - Compact reference identifier (e.g. `"e2"`).
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Accessibility selector string when the ref exists in the cached snapshot.
    #[must_use]
    pub fn resolve_ref_selector(&self, pid: u32, window_key: &str, ref_id: &str) -> Option<String> {
        self.resolve_ref_node(pid, window_key, ref_id)
            .map(ComputerUseCompactNode::to_selector)
    }

    /// Renders compact accessibility nodes as a bounded 1-line-per-node string.
    ///
    /// # Arguments
    ///
    /// - `&[ComputerUseCompactNode]` - Ordered compact accessibility nodes.
    /// - `usize` - Maximum number of lines to render.
    ///
    /// # Returns
    ///
    /// - `(String, bool, usize)` - `(rendered_text, truncated, remaining_count)`.
    #[must_use]
    pub fn render_compact_tree(
        nodes: &[ComputerUseCompactNode],
        max_lines: usize,
    ) -> (String, bool, usize) {
        let total: usize = nodes.len();
        let shown: usize = total.min(max_lines);
        let lines: Vec<String> = nodes
            .iter()
            .take(shown)
            .map(ComputerUseCompactNode::format_line)
            .collect();
        let remaining: usize = total.saturating_sub(shown);
        (lines.join("\n"), remaining > 0, remaining)
    }
}

/// Optional-field accessor helpers for [`ComputerUseBatchStep`].
impl ComputerUseBatchStep {
    /// Returns the optional text payload for `SetValue` or `TypeText` without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Payload string slice when supplied.
    #[must_use]
    pub fn try_get_value(&self) -> Option<&str> {
        let Self { value, .. } = self;
        value.as_deref()
    }
}

/// Optional-field accessor helpers for [`ComputerUseBatchOutcome`].
impl ComputerUseBatchOutcome {
    /// Returns the zero-based index of the first failing or escalating step without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Failing step index when the batch halted early.
    #[must_use]
    pub fn try_get_failed_index(&self) -> Option<usize> {
        let Self { failed_index, .. } = self;
        *failed_index
    }

    /// Returns the safety escalation payload that halted this batch, if any.
    ///
    /// # Returns
    ///
    /// - `Option<&ComputerUseEscalation>` - Escalation details when present.
    #[must_use]
    pub fn try_get_escalation(&self) -> Option<&ComputerUseEscalation> {
        let Self { escalation, .. } = self;
        escalation.as_ref()
    }
}

/// Bounds clamping and coordinate reverse-mapping helpers for [`ComputerUseZoomBounds`].
impl ComputerUseZoomBounds {
    /// Bounds-clamps a requested zoom crop rectangle and integer scale against `(frame_width, frame_height)`.
    ///
    /// # Arguments
    ///
    /// - `(u32, u32, u32, u32)` - Requested `(x, y, width, height)` rectangle (`0` width/height takes remaining extent).
    /// - `(u32, u32)` - Total source `(frame_width, frame_height)` in pixels.
    /// - `u32` - Requested integer magnification factor (`1..=4`).
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Clamped zoom bounds, or `None` when either frame dimension is zero.
    #[must_use]
    pub fn clamp(
        rect: (u32, u32, u32, u32),
        frame: (u32, u32),
        requested_scale: u32,
    ) -> Option<Self> {
        clamp_cu_zoom_bounds(rect, frame, requested_scale)
    }

    /// Maps a pixel coordinate inside the magnified crop back to the source frame without panicking.
    ///
    /// # Arguments
    ///
    /// - `u32` - Horizontal pixel offset inside the zoomed crop.
    /// - `u32` - Vertical pixel offset inside the zoomed crop.
    ///
    /// # Returns
    ///
    /// - `(u32, u32)` - Clamped `(source_x, source_y)` coordinate inside the original frame.
    #[must_use]
    pub fn map_point_to_source(&self, zoom_x: u32, zoom_y: u32) -> (u32, u32) {
        let eff_scale: u32 = self.get_scale().max(1);
        let max_dx: u32 = self.get_width().saturating_sub(1);
        let max_dy: u32 = self.get_height().saturating_sub(1);
        let dx: u32 = (zoom_x / eff_scale).min(max_dx);
        let dy: u32 = (zoom_y / eff_scale).min(max_dy);
        (
            self.get_x().saturating_add(dx),
            self.get_y().saturating_add(dy),
        )
    }
}

/// Parsing helpers for [`ComputerUseActionKind`].
impl ComputerUseActionKind {
    /// Parses a snake_case or alias action string into a [`ComputerUseActionKind`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw action name supplied by a slash command or LLM tool call.
    ///
    /// # Returns
    ///
    /// - `Option<ComputerUseActionKind>` - Parsed native accessibility action verb.
    #[must_use]
    pub fn parse(raw: &str) -> Option<ComputerUseActionKind> {
        parse_computer_use_action(raw)
    }

    /// Returns the canonical lowercase snake_case wire name for this action verb.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical action name string.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Press => CU_ACT_PRESS,
            Self::Focus => CU_ACT_FOCUS,
            Self::Blur => CU_ACT_BLUR,
            Self::Toggle => CU_ACT_TOGGLE,
            Self::Select => CU_ACT_SELECT,
            Self::Expand => CU_ACT_EXPAND,
            Self::Collapse => CU_ACT_COLLAPSE,
            Self::ShowMenu => CU_ACT_SHOW_MENU,
            Self::Increment => CU_ACT_INCREMENT,
            Self::Decrement => CU_ACT_DECREMENT,
            Self::ScrollIntoView => CU_ACT_SCROLL_INTO_VIEW,
            Self::Activate => CU_ACT_ACTIVATE,
            Self::SetValue => CU_ACT_SET_VALUE,
            Self::TypeText => CU_ACT_TYPE_TEXT,
        }
    }
}

/// [`AgentPlugin`] implementation for [`ComputerUsePlugin`].
impl AgentPlugin for ComputerUsePlugin {
    /// Returns the immutable manifest for `builtin.computer_use`.
    ///
    /// # Returns
    ///
    /// - `&PluginManifest` - Plugin manifest reference.
    fn manifest(&self) -> &PluginManifest {
        self.get_manifest()
    }

    /// Executes `/computer` (`/a11y`, `/cu`) commands against the native OS accessibility tree.
    ///
    /// # Arguments
    ///
    /// - `&PluginCommandRequest` - Parsed slash command payload.
    /// - `&mut PluginHostContext` - Mutable host context providing active permission mode.
    ///
    /// # Returns
    ///
    /// - `Option<PluginCommandResult>` - Accessibility report and structured workbench blocks.
    fn handle_command(
        &mut self,
        request: &PluginCommandRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginCommandResult> {
        let (report_opt, result): (Option<ComputerUseReport>, Option<PluginCommandResult>) =
            Self::run_command_inner(request, host.get_permission_mode());
        if let Some(report) = report_opt {
            let _: &mut Self = self.set_last_report(Some(report));
        }
        result
    }

    /// Executes accessibility Computer Use LLM tools (`computer_use_*`).
    ///
    /// # Arguments
    ///
    /// - `&PluginToolCallRequest` - Tool identifier and JSON arguments.
    /// - `&mut PluginHostContext` - Mutable host context providing permission mode.
    ///
    /// # Returns
    ///
    /// - `Option<PluginToolCallResult>` - Serialized [`ComputerUseReport`] JSON plus workbench UI blocks.
    fn handle_tool_call(
        &mut self,
        request: &PluginToolCallRequest,
        host: &mut PluginHostContext,
    ) -> Option<PluginToolCallResult> {
        let (report_opt, result, updated_cache): (
            Option<ComputerUseReport>,
            Option<PluginToolCallResult>,
            Option<ComputerUseSnapshotCache>,
        ) = Self::run_tool_with_cache(
            request,
            host.get_permission_mode(),
            self.get_snapshot_cache(),
        );
        if let Some(report) = report_opt {
            let _: &mut Self = self.set_last_report(Some(report));
        }
        if let Some(next_cache) = updated_cache {
            let _: &mut Self = self.set_snapshot_cache(next_cache);
        }
        result
    }
}
