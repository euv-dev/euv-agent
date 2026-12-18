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
        ];
        let manifest: PluginManifest =
            build_first_party_manifest(seed, capabilities, views, commands, tools);
        Self {
            manifest,
            last_report: None,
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
            inspect_accessibility_tree(app_opt, None, depth, DEFAULT_CU_MAX_NODES)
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
                    Some(make_callout_result(
                        false,
                        format!("Usage: `{CMD_COMPUTER_USE_USAGE}`"),
                        CU_CALLOUT_TITLE,
                        format!(
                            "Provide `<app> | <selector> | <action> [| <value>]`. Usage: {CMD_COMPUTER_USE_USAGE}"
                        ),
                        DynamicTone::Warning,
                        Some(VIEW_ID_COMPUTER_USE),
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
                    Some(make_callout_result(
                        false,
                        format!("Unknown accessibility action `{}`.", segs[2]),
                        CU_CALLOUT_TITLE,
                        format!(
                            "Unsupported action `{}`. Use press, focus, toggle, set_value, type_text, etc.",
                            segs[2]
                        ),
                        DynamicTone::Warning,
                        Some(VIEW_ID_COMPUTER_USE),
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
        let tool_name: &str = request.get_tool_name().as_str();
        let args_json: &str = request.get_arguments_json().as_str();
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
                inspect_accessibility_tree(app_opt.as_deref(), pid_opt, depth, max_nodes)
            }
            TOOL_COMPUTER_USE_FIND_ELEMENTS => {
                let Some(selector) = extract_json_string(args_json, CU_JSON_KEY_SELECTOR) else {
                    return Some(PluginToolCallResult::new(
                        false,
                        format!("Missing `{CU_JSON_KEY_SELECTOR}` argument."),
                    ));
                };
                let app_opt: Option<String> = extract_json_string(args_json, CU_JSON_KEY_APP_NAME);
                let pid_opt: Option<u32> =
                    extract_json_usize(args_json, CU_JSON_KEY_PID).map(|v: usize| v as u32);
                let limit: usize = extract_json_usize(args_json, CU_JSON_KEY_LIMIT)
                    .unwrap_or(DEFAULT_CU_FIND_LIMIT);
                find_accessibility_elements(app_opt.as_deref(), pid_opt, &selector, limit)
            }
            TOOL_COMPUTER_USE_ACT => {
                let Some(selector) = extract_json_string(args_json, CU_JSON_KEY_SELECTOR) else {
                    return Some(PluginToolCallResult::new(
                        false,
                        format!("Missing `{CU_JSON_KEY_SELECTOR}` argument."),
                    ));
                };
                let Some(action_raw) = extract_json_string(args_json, CU_JSON_KEY_ACTION) else {
                    return Some(PluginToolCallResult::new(
                        false,
                        format!("Missing `{CU_JSON_KEY_ACTION}` argument."),
                    ));
                };
                let Some(action_kind) = parse_computer_use_action(&action_raw) else {
                    return Some(PluginToolCallResult::new(
                        false,
                        format!("Unsupported accessibility action `{action_raw}`."),
                    ));
                };
                let app_opt: Option<String> = extract_json_string(args_json, CU_JSON_KEY_APP_NAME);
                let pid_opt: Option<u32> =
                    extract_json_usize(args_json, CU_JSON_KEY_PID).map(|v: usize| v as u32);
                let value_opt: Option<String> = extract_json_string(args_json, CU_JSON_KEY_VALUE);
                execute_accessibility_action(
                    app_opt.as_deref(),
                    pid_opt,
                    &selector,
                    action_kind,
                    value_opt.as_deref(),
                    host.get_permission_mode(),
                )
            }
            _ => return None,
        };
        let ok: bool = report.get_ok();
        let blocks: Vec<DynamicUiBlock> = build_computer_use_blocks(&report);
        let payload: String = to_string(&report).unwrap_or_default();
        let _: &mut Self = self.set_last_report(Some(report));
        let mut res: PluginToolCallResult = PluginToolCallResult::new(ok, payload);
        let _: &mut PluginToolCallResult = res.set_blocks(blocks);
        Some(res)
    }
}
