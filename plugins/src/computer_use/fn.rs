use super::*;

/// Returns the active compile-target OS accessibility backend description.
///
/// # Returns
///
/// - `&'static str` - Human-readable platform accessibility backend name.
#[must_use]
pub(crate) fn computer_use_backend_label() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        CU_BACKEND_MACOS
    }
    #[cfg(target_os = "windows")]
    {
        CU_BACKEND_WINDOWS
    }
    #[cfg(target_os = "linux")]
    {
        CU_BACKEND_LINUX
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        CU_BACKEND_UNSUPPORTED
    }
}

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
pub(crate) fn parse_computer_use_action(raw: &str) -> Option<ComputerUseActionKind> {
    let normalized: String = raw.trim().to_ascii_lowercase().replace('-', "_");
    match normalized.as_str() {
        CU_ACT_PRESS | CU_ACT_CLICK => Some(ComputerUseActionKind::Press),
        CU_ACT_FOCUS => Some(ComputerUseActionKind::Focus),
        CU_ACT_BLUR => Some(ComputerUseActionKind::Blur),
        CU_ACT_TOGGLE => Some(ComputerUseActionKind::Toggle),
        CU_ACT_SELECT => Some(ComputerUseActionKind::Select),
        CU_ACT_EXPAND => Some(ComputerUseActionKind::Expand),
        CU_ACT_COLLAPSE => Some(ComputerUseActionKind::Collapse),
        CU_ACT_SHOW_MENU => Some(ComputerUseActionKind::ShowMenu),
        CU_ACT_INCREMENT => Some(ComputerUseActionKind::Increment),
        CU_ACT_DECREMENT => Some(ComputerUseActionKind::Decrement),
        CU_ACT_SCROLL_INTO_VIEW => Some(ComputerUseActionKind::ScrollIntoView),
        CU_ACT_ACTIVATE => Some(ComputerUseActionKind::Activate),
        CU_ACT_SET_VALUE => Some(ComputerUseActionKind::SetValue),
        CU_ACT_TYPE_TEXT => Some(ComputerUseActionKind::TypeText),
        _ => None,
    }
}

/// Builds a failure [`ComputerUseReport`] with empty app/node lists.
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `String` - Target application name (or empty string).
/// - `String` - Actionable error summary.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured error report.
#[must_use]
pub(crate) fn computer_use_error_report(
    backend: String,
    target_app: String,
    summary: String,
) -> ComputerUseReport {
    ComputerUseReport::new(
        false,
        backend,
        target_app,
        summary,
        Vec::new(),
        Vec::new(),
        false,
    )
}

/// Formats a successful desktop application list into a [`ComputerUseReport`].
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `Vec<ComputerUseAppInfo>` - Discovered accessible application rows.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured success report.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn format_apps_report(
    backend: String,
    rows: Vec<ComputerUseAppInfo>,
) -> ComputerUseReport {
    let summary: String = format!(
        "Discovered {} accessible desktop application(s) via {backend} (zero screenshots).",
        rows.len()
    );
    ComputerUseReport::new(
        true,
        backend,
        String::new(),
        summary,
        rows,
        Vec::new(),
        false,
    )
}

/// Formats a captured accessibility tree into a [`ComputerUseReport`].
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `String` - Truncated target application name.
/// - `usize` - Clamped maximum depth requested.
/// - `Vec<ComputerUseNodeInfo>` - Summarized accessibility nodes.
/// - `bool` - Whether traversal hit node or child truncation bounds.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured capture report.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn format_capture_report(
    backend: String,
    target_name: String,
    clamped_depth: usize,
    nodes: Vec<ComputerUseNodeInfo>,
    truncated: bool,
) -> ComputerUseReport {
    let summary: String = format!(
        "Captured {} accessibility node(s) from `{target_name}` (depth<={clamped_depth}, truncated={truncated}) via {backend}.",
        nodes.len()
    );
    ComputerUseReport::new(
        true,
        backend,
        target_name,
        summary,
        Vec::new(),
        nodes,
        truncated,
    )
}

/// Formats selector match results into a [`ComputerUseReport`].
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `String` - Truncated target application name.
/// - `&str` - Trimmed accessibility selector.
/// - `usize` - Total matched element count before limit truncation.
/// - `Vec<ComputerUseNodeInfo>` - Summarized matched nodes up to limit.
/// - `bool` - Whether `total > limit`.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured lookup report.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn format_find_report(
    backend: String,
    target_name: String,
    trimmed_sel: &str,
    total: usize,
    nodes: Vec<ComputerUseNodeInfo>,
    truncated: bool,
) -> ComputerUseReport {
    let summary: String = format!(
        "Matched {total} element(s) for `{trimmed_sel}` in `{target_name}` (showing {}).",
        nodes.len()
    );
    ComputerUseReport::new(
        true,
        backend,
        target_name,
        summary,
        Vec::new(),
        nodes,
        truncated,
    )
}

/// Formats a native accessibility action outcome into a [`ComputerUseReport`].
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `String` - Truncated target application name.
/// - `&str` - Trimmed accessibility selector.
/// - `ComputerUseActionKind` - Executed action verb.
/// - `Result<(), String>` - Action execution result.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured execution verdict.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn format_action_report(
    backend: String,
    target_name: String,
    trimmed_sel: &str,
    action: ComputerUseActionKind,
    outcome: Result<(), String>,
) -> ComputerUseReport {
    match outcome {
        Ok(()) => ComputerUseReport::new(
            true,
            backend,
            target_name.clone(),
            format!(
                "Executed native accessibility action `{action:?}` on `{trimmed_sel}` in `{target_name}`."
            ),
            Vec::new(),
            Vec::new(),
            false,
        ),
        Err(err) => computer_use_error_report(
            backend,
            target_name,
            format!("Accessibility action `{action:?}` on `{trimmed_sel}` failed: {err}"),
        ),
    }
}

/// Summarizes raw accessibility node fields into a bounded [`ComputerUseNodeInfo`].
///
/// # Arguments
///
/// - `usize` - Node depth relative to root.
/// - `String` - Formatted accessibility role name.
/// - `(Option<&str>, Option<&str>)` - `(name, description)` pair.
/// - `(Option<&str>, Option<&str>)` - `(value, placeholder)` pair.
/// - `&[String]` - Supported action names.
/// - `&str` - Formatted accessibility state set.
///
/// # Returns
///
/// - `ComputerUseNodeInfo` - Bounded serializable node metadata.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn summarize_element_fields(
    depth: usize,
    role: String,
    label_pair: (Option<&str>, Option<&str>),
    value_pair: (Option<&str>, Option<&str>),
    actions: &[String],
    states_raw: &str,
) -> ComputerUseNodeInfo {
    let resolved_name: String = label_pair
        .0
        .or(label_pair.1)
        .map(truncate_cu_field)
        .unwrap_or_default();
    let resolved_val: String = value_pair
        .0
        .or(value_pair.1)
        .map(truncate_cu_field)
        .unwrap_or_default();
    let bounded_actions: Vec<String> = actions
        .iter()
        .take(6)
        .map(|act: &String| truncate_cu_field(act.as_str()))
        .collect();
    let states: Vec<String> = if states_raw.is_empty() {
        Vec::new()
    } else {
        vec![truncate_cu_field(states_raw)]
    };
    ComputerUseNodeInfo::new(
        depth,
        role,
        resolved_name,
        resolved_val,
        bounded_actions,
        states,
    )
}

/// Finalizes an application enumeration result into a [`ComputerUseReport`].
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `Result<Vec<ComputerUseAppInfo>, String>` - Enumerated application rows or OS error.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured success or error report.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn finalize_apps_list_result(
    backend: String,
    result: Result<Vec<ComputerUseAppInfo>, String>,
) -> ComputerUseReport {
    match result {
        Ok(rows) => format_apps_report(backend, rows),
        Err(err) => computer_use_error_report(
            backend,
            String::new(),
            format!("Accessibility app enumeration failed: {err}"),
        ),
    }
}

/// Finalizes a tree capture result into a [`ComputerUseReport`].
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `String` - Truncated target application name.
/// - `usize` - Clamped maximum depth requested.
/// - `Result<(Vec<ComputerUseNodeInfo>, bool), String>` - Captured `(nodes, truncated)` or OS error.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured success or error report.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn finalize_capture_result(
    backend: String,
    target_name: String,
    clamped_depth: usize,
    result: Result<(Vec<ComputerUseNodeInfo>, bool), String>,
) -> ComputerUseReport {
    match result {
        Ok((nodes, truncated)) => {
            format_capture_report(backend, target_name, clamped_depth, nodes, truncated)
        }
        Err(err) => computer_use_error_report(
            backend,
            target_name,
            format!("Accessibility tree capture failed: {err}"),
        ),
    }
}

/// Finalizes a selector lookup result into a [`ComputerUseReport`].
///
/// # Arguments
///
/// - `String` - Active accessibility backend label.
/// - `String` - Truncated target application name.
/// - `&str` - Trimmed accessibility selector.
/// - `usize` - Clamped maximum returned elements.
/// - `Result<(usize, Vec<ComputerUseNodeInfo>), String>` - `(total_matches, bounded_nodes)` or OS error.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured success or error report.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn finalize_find_result(
    backend: String,
    target_name: String,
    trimmed_sel: &str,
    clamped_limit: usize,
    result: Result<(usize, Vec<ComputerUseNodeInfo>), String>,
) -> ComputerUseReport {
    match result {
        Ok((total, nodes)) => format_find_report(
            backend,
            target_name,
            trimmed_sel,
            total,
            nodes,
            total > clamped_limit,
        ),
        Err(err) => computer_use_error_report(
            backend,
            target_name,
            format!("Selector `{trimmed_sel}` lookup failed: {err}"),
        ),
    }
}

/// Lists running desktop applications visible through the native OS accessibility API.
///
/// # Returns
///
/// - `ComputerUseReport` - Structured list of accessible applications or platform diagnostic.
#[must_use]
pub(crate) fn list_accessible_apps() -> ComputerUseReport {
    let backend: String = computer_use_backend_label().to_string();
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    {
        let res: Result<Vec<ComputerUseAppInfo>, String> = map_xa11y_result(
            CU_ERR_CTX_LIST_APPS,
            xa11y::App::list().map(|apps: Vec<xa11y::App>| {
                apps.iter()
                    .map(|app: &xa11y::App| {
                        let wins: usize = app.windows().map(|w: Vec<Element>| w.len()).unwrap_or(0);
                        ComputerUseAppInfo::new(truncate_cu_field(app.name.as_str()), app.pid, wins)
                    })
                    .collect()
            }),
        );
        finalize_apps_list_result(backend, res)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        computer_use_error_report(
            backend,
            String::new(),
            CU_ERR_UNSUPPORTED_PLATFORM.to_string(),
        )
    }
}

/// Captures a bounded OS accessibility tree snapshot for the target or foreground desktop application.
///
/// # Arguments
///
/// - `Option<&str>` - Optional exact application name (defaults to foreground app when `None`).
/// - `Option<u32>` - Optional process ID override.
/// - `usize` - Maximum tree depth (`1..=16`).
/// - `usize` - Maximum captured nodes (`1..=300`).
///
/// # Returns
///
/// - `ComputerUseReport` - Bounded accessibility tree node list without screenshots.
#[must_use]
pub(crate) fn inspect_accessibility_tree(
    app_name: Option<&str>,
    pid: Option<u32>,
    max_depth: usize,
    max_nodes: usize,
) -> ComputerUseReport {
    let backend: String = computer_use_backend_label().to_string();
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    {
        let clamped_depth: usize = max_depth.clamp(1, MAX_CU_DEPTH);
        let clamped_nodes: usize = max_nodes.clamp(1, MAX_CU_NODES);
        let app: xa11y::App = match resolve_target_app(app_name, pid) {
            Ok(found) => found,
            Err(msg) => {
                return computer_use_error_report(
                    backend,
                    app_name.unwrap_or_default().to_string(),
                    msg,
                );
            }
        };
        let target_name: String = truncate_cu_field(app.name.as_str());
        let opts: CaptureOptions = CaptureOptions::new()
            .max_depth(clamped_depth)
            .max_nodes(clamped_nodes);
        let res: Result<(Vec<ComputerUseNodeInfo>, bool), String> = match app.capture(&opts) {
            Ok(cap) => {
                let trunc: bool = cap.nodes.len() >= clamped_nodes
                    || cap
                        .nodes
                        .iter()
                        .any(|n: &CapturedNode| n.children_truncated);
                let nodes: Vec<ComputerUseNodeInfo> = cap
                    .nodes
                    .iter()
                    .map(|n: &CapturedNode| summarize_xa11y_element(n.depth, &n.element))
                    .collect();
                Ok((nodes, trunc))
            }
            Err(err) => Err(format_xa11y_error(CU_ERR_CTX_CAPTURE_TREE, &err)),
        };
        finalize_capture_result(backend, target_name, clamped_depth, res)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _: (Option<u32>, usize, usize) = (pid, max_depth, max_nodes);
        computer_use_error_report(
            backend,
            app_name.unwrap_or_default().to_string(),
            CU_ERR_UNSUPPORTED_PLATFORM.to_string(),
        )
    }
}

/// Finds accessibility elements matching `selector` inside the target or foreground desktop application.
///
/// # Arguments
///
/// - `Option<&str>` - Optional exact application name.
/// - `Option<u32>` - Optional process ID override.
/// - `&str` - CSS-like accessibility selector (e.g. `button[name='Save']`).
/// - `usize` - Maximum matches returned (`1..=100`).
///
/// # Returns
///
/// - `ComputerUseReport` - Matched element list or diagnostic error.
#[must_use]
pub(crate) fn find_accessibility_elements(
    app_name: Option<&str>,
    pid: Option<u32>,
    selector: &str,
    limit: usize,
) -> ComputerUseReport {
    let backend: String = computer_use_backend_label().to_string();
    let trimmed_sel: &str = selector.trim();
    if trimmed_sel.is_empty() {
        return computer_use_error_report(
            backend,
            app_name.unwrap_or_default().to_string(),
            CU_ERR_EMPTY_SELECTOR.to_string(),
        );
    }
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    {
        let clamped_limit: usize = limit.clamp(1, MAX_CU_FIND_LIMIT);
        let app: xa11y::App = match resolve_target_app(app_name, pid) {
            Ok(found) => found,
            Err(msg) => {
                return computer_use_error_report(
                    backend,
                    app_name.unwrap_or_default().to_string(),
                    msg,
                );
            }
        };
        let target_name: String = truncate_cu_field(app.name.as_str());
        let res: Result<(usize, Vec<ComputerUseNodeInfo>), String> = map_xa11y_result(
            CU_ERR_CTX_FIND_ELEMENTS,
            app.locator(trimmed_sel)
                .elements()
                .map(|els: Vec<Element>| {
                    let total: usize = els.len();
                    let nodes: Vec<ComputerUseNodeInfo> = els
                        .iter()
                        .take(clamped_limit)
                        .map(|el: &Element| summarize_xa11y_element(0, el))
                        .collect();
                    (total, nodes)
                }),
        );
        finalize_find_result(backend, target_name, trimmed_sel, clamped_limit, res)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _: (Option<u32>, usize) = (pid, limit);
        computer_use_error_report(
            backend,
            app_name.unwrap_or_default().to_string(),
            CU_ERR_UNSUPPORTED_PLATFORM.to_string(),
        )
    }
}

/// Executes a native OS accessibility action on the element matched by `selector`.
///
/// # Arguments
///
/// - `Option<&str>` - Optional exact application name.
/// - `Option<u32>` - Optional process ID override.
/// - `&str` - CSS-like accessibility selector.
/// - `ComputerUseActionKind` - Native accessibility action verb.
/// - `Option<&str>` - Optional text payload for `SetValue` or `TypeText`.
/// - `PermissionMode` - Active host permission policy (`PlanReadOnly` blocks mutations).
///
/// # Returns
///
/// - `ComputerUseReport` - Execution verdict and summary.
#[must_use]
pub(crate) fn execute_accessibility_action(
    app_name: Option<&str>,
    pid: Option<u32>,
    selector: &str,
    action: ComputerUseActionKind,
    value: Option<&str>,
    permission_mode: PermissionMode,
) -> ComputerUseReport {
    let backend: String = computer_use_backend_label().to_string();
    if permission_mode == PermissionMode::PlanReadOnly {
        return computer_use_error_report(
            backend,
            app_name.unwrap_or_default().to_string(),
            CU_ERR_READ_ONLY_MODE.to_string(),
        );
    }
    let trimmed_sel: &str = selector.trim();
    if trimmed_sel.is_empty() {
        return computer_use_error_report(
            backend,
            app_name.unwrap_or_default().to_string(),
            CU_ERR_EMPTY_SELECTOR.to_string(),
        );
    }
    #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
    {
        let app: xa11y::App = match resolve_target_app(app_name, pid) {
            Ok(found) => found,
            Err(msg) => {
                return computer_use_error_report(
                    backend,
                    app_name.unwrap_or_default().to_string(),
                    msg,
                );
            }
        };
        let target_name: String = truncate_cu_field(app.name.as_str());
        let locator: Locator = app.locator(trimmed_sel);
        let outcome: Result<(), String> = dispatch_computer_use_action_with(
            action,
            value,
            |kind: ComputerUseActionKind, txt: Option<&str>| {
                map_xa11y_result(
                    CU_ERR_CTX_ACTION,
                    dispatch_xa11y_locator_action(&locator, kind, txt),
                )
            },
        );
        format_action_report(backend, target_name, trimmed_sel, action, outcome)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _: (Option<u32>, ComputerUseActionKind, Option<&str>) = (pid, action, value);
        computer_use_error_report(
            backend,
            app_name.unwrap_or_default().to_string(),
            CU_ERR_UNSUPPORTED_PLATFORM.to_string(),
        )
    }
}

/// Dispatches a [`ComputerUseActionKind`] through a caller-supplied operation handler.
///
/// # Arguments
///
/// - `ComputerUseActionKind` - Action verb to invoke.
/// - `Option<&str>` - Optional text payload for `SetValue` or `TypeText`.
/// - `F` - Callback receiving `(canonical_verb, optional_text)`.
///
/// # Returns
///
/// - `Result<(), String>` - Handler execution outcome.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
pub(crate) fn dispatch_computer_use_action_with<F>(
    action: ComputerUseActionKind,
    value: Option<&str>,
    mut exec: F,
) -> Result<(), String>
where
    F: FnMut(ComputerUseActionKind, Option<&str>) -> Result<(), String>,
{
    let text_arg: Option<&str> = match action {
        ComputerUseActionKind::SetValue | ComputerUseActionKind::TypeText => {
            Some(value.unwrap_or_default())
        }
        _ => None,
    };
    exec(action, text_arg)
}

/// Dispatches a [`ComputerUseActionKind`] against a live `xa11y::Locator`.
///
/// # Arguments
///
/// - `&Locator` - Target accessibility element locator.
/// - `ComputerUseActionKind` - Action verb to invoke.
/// - `Option<&str>` - Optional text payload for `SetValue` or `TypeText`.
///
/// # Returns
///
/// - `Result<(), xa11y::Error>` - Native OS accessibility invocation result.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn dispatch_xa11y_locator_action(
    locator: &Locator,
    action: ComputerUseActionKind,
    value: Option<&str>,
) -> Result<(), xa11y::Error> {
    let text_val: &str = value.unwrap_or_default();
    match action {
        ComputerUseActionKind::Press => locator.press(),
        ComputerUseActionKind::Focus => locator.focus(),
        ComputerUseActionKind::Blur => locator.blur(),
        ComputerUseActionKind::Toggle => locator.toggle(),
        ComputerUseActionKind::Select => locator.select(),
        ComputerUseActionKind::Expand => locator.expand(),
        ComputerUseActionKind::Collapse => locator.collapse(),
        ComputerUseActionKind::ShowMenu => locator.show_menu(),
        ComputerUseActionKind::Increment => locator.increment(),
        ComputerUseActionKind::Decrement => locator.decrement(),
        ComputerUseActionKind::ScrollIntoView => locator.scroll_into_view(),
        ComputerUseActionKind::Activate => locator.activate(),
        ComputerUseActionKind::SetValue => locator.set_value(text_val),
        ComputerUseActionKind::TypeText => locator.type_text(text_val),
    }
}

/// Renders a [`ComputerUseReport`] into structured native [`DynamicUiBlock`] cards for the workbench and chat.
///
/// # Arguments
///
/// - `&ComputerUseReport` - Completed accessibility report.
///
/// # Returns
///
/// - `Vec<DynamicUiBlock>` - MetricGrid, DataTable (when rows exist), and Callout summary.
#[must_use]
pub(crate) fn build_computer_use_blocks(report: &ComputerUseReport) -> Vec<DynamicUiBlock> {
    let mut blocks: Vec<DynamicUiBlock> = Vec::new();
    let metrics: DynamicUiBlock = DynamicUiBlock::MetricGrid {
        title: CU_METRIC_TITLE.to_string(),
        items: vec![
            DynamicMetricItem::new(
                CU_LABEL_BACKEND.to_string(),
                report.get_backend().clone(),
                CU_DELTA_LIVE.to_string(),
                DynamicTone::Primary,
            ),
            DynamicMetricItem::new(
                CU_LABEL_MODE.to_string(),
                CU_VALUE_NO_SCREENSHOT.to_string(),
                CU_DELTA_NATIVE_TREE.to_string(),
                DynamicTone::Success,
            ),
            DynamicMetricItem::new(
                CU_LABEL_APPS.to_string(),
                report.get_apps().len().to_string(),
                CU_DELTA_LIVE.to_string(),
                DynamicTone::Neutral,
            ),
            DynamicMetricItem::new(
                CU_LABEL_NODES.to_string(),
                report.get_nodes().len().to_string(),
                CU_DELTA_BOUNDED.to_string(),
                DynamicTone::Neutral,
            ),
        ],
    };
    blocks.push(metrics);
    if !report.get_apps().is_empty() {
        let rows: Vec<Vec<String>> = report
            .get_apps()
            .iter()
            .map(|app: &ComputerUseAppInfo| {
                let pid_str: String = app
                    .get_pid()
                    .map(|p: u32| p.to_string())
                    .unwrap_or_else(|| CU_DASH.to_string());
                vec![
                    app.get_name().clone(),
                    pid_str,
                    app.get_window_count().to_string(),
                ]
            })
            .collect();
        blocks.push(DynamicUiBlock::DataTable {
            title: CU_TABLE_APPS_TITLE.to_string(),
            columns: vec![
                CU_COL_APP.to_string(),
                CU_COL_PID.to_string(),
                CU_COL_WINDOWS.to_string(),
            ],
            rows,
        });
    } else if !report.get_nodes().is_empty() {
        let rows: Vec<Vec<String>> = report
            .get_nodes()
            .iter()
            .map(|node: &ComputerUseNodeInfo| {
                let val_or_act: String = if !node.get_value().is_empty() {
                    node.get_value().clone()
                } else if !node.get_actions().is_empty() {
                    node.get_actions().join(CU_ACTION_JOIN_SEP)
                } else {
                    CU_DASH.to_string()
                };
                vec![
                    node.get_depth().to_string(),
                    node.get_role().clone(),
                    node.get_name().clone(),
                    val_or_act,
                ]
            })
            .collect();
        blocks.push(DynamicUiBlock::DataTable {
            title: CU_TABLE_NODES_TITLE.to_string(),
            columns: vec![
                CU_COL_DEPTH.to_string(),
                CU_COL_ROLE.to_string(),
                CU_COL_NAME.to_string(),
                CU_COL_VALUE.to_string(),
            ],
            rows,
        });
    }
    let tone: DynamicTone = if report.get_ok() {
        DynamicTone::Success
    } else {
        DynamicTone::Warning
    };
    blocks.push(DynamicUiBlock::Callout {
        title: CU_CALLOUT_TITLE.to_string(),
        description: report.get_summary().clone(),
        tone,
    });
    blocks
}

/// Formats a typed [`xa11y::Error`] into an actionable diagnostic, distinguishing macOS Screen Recording from Accessibility trust and disabled app bridges.
///
/// # Arguments
///
/// - `&str` - Context prefix describing the accessibility operation.
/// - `&xa11y::Error` - Typed error returned by `xa11y`.
///
/// # Returns
///
/// - `String` - Actionable diagnostic message.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
#[must_use]
pub(crate) fn format_xa11y_error(context: &str, err: &xa11y::Error) -> String {
    match err {
        xa11y::Error::PermissionDenied { instructions } => {
            #[cfg(target_os = "macos")]
            {
                let lower: String = instructions.to_ascii_lowercase();
                if lower.contains(CU_ERR_MARKER_SCREEN_REC) {
                    return format!("{context}: {CU_MACOS_SCREEN_REC_HINT}");
                }
                let _: &str = instructions.as_str();
                format!("{context}: {CU_MACOS_PERM_HINT}")
            }
            #[cfg(not(target_os = "macos"))]
            {
                format!("{context}: Permission denied: {instructions}")
            }
        }
        xa11y::Error::AccessibilityNotEnabled { app, instructions } => {
            format!(
                "{context}: Accessibility tree is disabled for `{app}` (enable `AXManualAccessibility` or the app's accessibility bridge). {instructions}"
            )
        }
        other => format!("{context}: {other}"),
    }
}

/// Normalizes OS accessibility lookup results via [`format_xa11y_error`].
///
/// # Arguments
///
/// - `&str` - Context prefix describing the lookup operation.
/// - `Result<T, xa11y::Error>` - Raw accessibility lookup result returned by `xa11y`.
///
/// # Returns
///
/// - `Result<T, String>` - Unwrapped accessibility handle or actionable diagnostic message.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn map_xa11y_result<T>(context: &str, res: Result<T, xa11y::Error>) -> Result<T, String> {
    res.map_err(|err: xa11y::Error| format_xa11y_error(context, &err))
}

/// Resolves the target desktop application by PID, exact name, or current foreground focus.
///
/// # Arguments
///
/// - `Option<&str>` - Optional exact desktop application name.
/// - `Option<u32>` - Optional operating system process identifier.
///
/// # Returns
///
/// - `Result<xa11y::App, String>` - Matched accessible application handle or diagnostic message.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn resolve_target_app(app_name: Option<&str>, pid: Option<u32>) -> Result<xa11y::App, String> {
    let lookup_timeout: Duration = Duration::from_millis(250);
    if let Some(target_pid) = pid {
        return map_xa11y_result(
            &format!("Could not resolve app pid={target_pid}"),
            xa11y::App::by_pid(target_pid, lookup_timeout),
        );
    }
    if let Some(raw_name) = app_name {
        let trimmed: &str = raw_name.trim();
        if !trimmed.is_empty() {
            return map_xa11y_result(
                &format!("Could not resolve app `{trimmed}`"),
                xa11y::App::by_name(trimmed, lookup_timeout),
            );
        }
    }
    map_xa11y_result(
        CU_ERR_CTX_FOREGROUND,
        xa11y::App::foreground(Duration::ZERO),
    )
}

/// Converts a live `xa11y::Element` into a bounded, serializable [`ComputerUseNodeInfo`].
///
/// # Arguments
///
/// - `usize` - Depth of the element relative to the inspected application root.
/// - `&Element` - Live accessibility element reference.
///
/// # Returns
///
/// - `ComputerUseNodeInfo` - Sanitized node metadata summary.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn summarize_xa11y_element(depth: usize, el: &Element) -> ComputerUseNodeInfo {
    let states_raw: String = format!("{:?}", el.states);
    summarize_element_fields(
        depth,
        format!("{:?}", el.role),
        (el.name.as_deref(), el.description.as_deref()),
        (el.value.as_deref(), el.placeholder.as_deref()),
        el.actions.as_slice(),
        states_raw.as_str(),
    )
}

/// Trims and bounds free-text accessibility fields to [`MAX_CU_FIELD_CHARS`] characters.
///
/// # Arguments
///
/// - `&str` - Raw field text read from the OS accessibility API.
///
/// # Returns
///
/// - `String` - Bounded field string with trailing ellipsis when truncated.
#[cfg(any(test, target_os = "macos", target_os = "windows", target_os = "linux"))]
pub(crate) fn truncate_cu_field(input: &str) -> String {
    let trimmed: &str = input.trim();
    if trimmed.chars().count() <= MAX_CU_FIELD_CHARS {
        return trimmed.to_string();
    }
    let mut out: String = trimmed.chars().take(MAX_CU_FIELD_CHARS).collect();
    out.push_str(CU_ELLIPSIS);
    out
}
