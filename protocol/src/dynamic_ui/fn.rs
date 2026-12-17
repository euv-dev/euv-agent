use super::*;

/// Returns the default WebView height in logical pixels for serde deserialization.
///
/// # Returns
///
/// - `f32` - Default WebView height (`420.0`).
#[must_use]
pub(crate) fn default_webview_height_px() -> f32 {
    DEFAULT_DYNAMIC_WEBVIEW_HEIGHT_PX
}

/// Returns the default `auto_open_sheet` flag (`true`) for serde deserialization.
///
/// # Returns
///
/// - `bool` - Default `auto_open_sheet` flag.
#[must_use]
pub(crate) fn default_auto_open_sheet() -> bool {
    true
}

/// Returns the default node flex gap in logical pixels for serde deserialization.
///
/// # Returns
///
/// - `f32` - Default child spacing (`8.0`).
#[must_use]
pub(crate) fn default_node_gap_px() -> f32 {
    DEFAULT_DYNAMIC_NODE_GAP_PX
}

/// Returns the default grid column count for serde deserialization.
///
/// # Returns
///
/// - `usize` - Default grid columns (`2`).
#[must_use]
pub(crate) fn default_grid_columns() -> usize {
    DEFAULT_DYNAMIC_GRID_COLUMNS
}

/// Returns the default maximum scroll height in logical pixels for serde deserialization.
///
/// # Returns
///
/// - `f32` - Default scroll max height (`320.0`).
#[must_use]
pub(crate) fn default_scroll_max_height_px() -> f32 {
    DEFAULT_DYNAMIC_SCROLL_MAX_HEIGHT_PX
}

/// Returns the default heading level (`2`) for serde deserialization.
///
/// # Returns
///
/// - `u8` - Default heading level.
#[must_use]
pub(crate) fn default_heading_level() -> u8 {
    DEFAULT_DYNAMIC_HEADING_LEVEL
}

/// Returns the default canvas width in logical pixels for serde deserialization.
///
/// # Returns
///
/// - `f32` - Default canvas width (`360.0`).
#[must_use]
pub(crate) fn default_canvas_width_px() -> f32 {
    DEFAULT_DYNAMIC_CANVAS_WIDTH_PX
}

/// Returns the default canvas height in logical pixels for serde deserialization.
///
/// # Returns
///
/// - `f32` - Default canvas height (`180.0`).
#[must_use]
pub(crate) fn default_canvas_height_px() -> f32 {
    DEFAULT_DYNAMIC_CANVAS_HEIGHT_PX
}

/// Returns the default slider upper bound for serde deserialization.
///
/// # Returns
///
/// - `f32` - Default slider maximum (`100.0`).
#[must_use]
pub(crate) fn default_slider_max() -> f32 {
    DEFAULT_DYNAMIC_SLIDER_MAX
}

/// Returns the default slider step size for serde deserialization.
///
/// # Returns
///
/// - `f32` - Default slider step (`1.0`).
#[must_use]
pub(crate) fn default_slider_step() -> f32 {
    DEFAULT_DYNAMIC_SLIDER_STEP
}

/// Returns the default canvas filled flag (`true`) for serde deserialization.
///
/// # Returns
///
/// - `bool` - Default filled flag.
#[must_use]
pub(crate) fn default_canvas_filled() -> bool {
    true
}

/// Returns the default maximum iteration cap for `DynamicLogicOp::While`.
///
/// # Returns
///
/// - `usize` - Default maximum iterations (`256`).
#[must_use]
pub(crate) fn default_while_max_iterations() -> usize {
    DEFAULT_DYNAMIC_WHILE_MAX_ITERATIONS
}

/// Returns the default canvas line stroke width in pixels for serde deserialization.
///
/// # Returns
///
/// - `f32` - Default stroke thickness (`2.0`).
#[must_use]
pub(crate) fn default_canvas_stroke_px() -> f32 {
    DEFAULT_DYNAMIC_CANVAS_STROKE_PX
}

/// Returns the default canvas text size in logical pixels for serde deserialization.
///
/// # Returns
///
/// - `f32` - Default canvas font size (`13.0`).
#[must_use]
pub(crate) fn default_canvas_font_px() -> f32 {
    DEFAULT_DYNAMIC_CANVAS_FONT_PX
}

/// Returns the default numeric increment delta (`1.0`) for serde deserialization.
///
/// # Returns
///
/// - `f64` - Default increment delta.
#[must_use]
pub(crate) fn default_increment_delta() -> f64 {
    DEFAULT_DYNAMIC_INCREMENT_DELTA
}

/// Returns the default loop item variable name (`"item"`) for `EuvDynamicNode::Repeat`.
///
/// # Returns
///
/// - `String` - Default item variable identifier.
#[must_use]
pub(crate) fn default_repeat_item_var() -> String {
    DEFAULT_REPEAT_ITEM_VAR.to_string()
}

/// Returns the default loop index variable name (`"index"`) for `EuvDynamicNode::Repeat`.
///
/// # Returns
///
/// - `String` - Default index variable identifier.
#[must_use]
pub(crate) fn default_repeat_index_var() -> String {
    DEFAULT_REPEAT_INDEX_VAR.to_string()
}

/// Returns the default `auto_rotate` flag (`true`) for `EuvDynamicNode::Viewport3d`.
///
/// # Returns
///
/// - `bool` - Default `auto_rotate` flag.
#[must_use]
pub(crate) fn default_viewport3d_auto_rotate() -> bool {
    true
}

/// Strips optional leading/trailing triple-backtick Markdown JSON fences emitted around LLM dynamic UI payloads.
///
/// # Arguments
///
/// - `&str` - Raw string potentially wrapped in Markdown code fences.
///
/// # Returns
///
/// - `&str` - Inner JSON text slice ready for `serde_json` parsing.
#[must_use]
pub(crate) fn strip_dynamic_ui_json_fence(raw: &str) -> &str {
    let trimmed: &str = raw.trim();
    let Some(after_open) = trimmed.strip_prefix(MARKDOWN_FENCE_PREFIX) else {
        return trimmed;
    };
    let body_start: &str = match after_open.find('\n') {
        Some(nl) => &after_open[nl + 1..],
        None => after_open,
    };
    let body_trimmed: &str = body_start.trim_end();
    if let Some(without_close) = body_trimmed.strip_suffix(MARKDOWN_FENCE_PREFIX) {
        without_close.trim()
    } else {
        body_trimmed.trim()
    }
}

/// Returns `true` when `url` is a syntactically safe non-empty `http://` or `https://` web URL.
///
/// # Arguments
///
/// - `&str` - Candidate URL string.
///
/// # Returns
///
/// - `bool` - `true` when `url` begins with `http://` or `https://` followed by a host.
#[must_use]
pub(crate) fn is_valid_dynamic_webview_url(url: &str) -> bool {
    let trimmed: &str = url.trim();
    if trimmed.contains('\n') || trimmed.contains('\r') {
        return false;
    }
    let lower: String = trimmed.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix(URL_SCHEME_HTTPS) {
        return !rest.trim().is_empty() && !rest.starts_with('/');
    }
    if let Some(rest) = lower.strip_prefix(URL_SCHEME_HTTP) {
        return !rest.trim().is_empty() && !rest.starts_with('/');
    }
    false
}

/// Returns `true` when a Markdown fence language tag denotes a dynamic `euv-ui` component payload.
///
/// # Arguments
///
/// - `&str` - Trimmed language info string following opening triple backticks.
///
/// # Returns
///
/// - `bool` - `true` for `euv-ui`, `ui-component`, or `json:ui`.
#[must_use]
pub(crate) fn is_dynamic_ui_fence_tag(tag: &str) -> bool {
    let lower: String = tag.trim().to_ascii_lowercase();
    matches!(
        lower.as_str(),
        FENCE_TAG_OPENUI
            | FENCE_TAG_OPENUI_LANG
            | FENCE_TAG_OPENUI_UNDERSCORE
            | FENCE_TAG_EUV_UI
            | FENCE_TAG_UI_COMPONENT
            | FENCE_TAG_JSON_UI
    )
}

/// Recursively validates an [`EuvDynamicNode`] subtree against depth, count, and WebView URL safety invariants.
///
/// # Arguments
///
/// - `&EuvDynamicNode` - Node to validate.
/// - `usize` - Current zero-based tree nesting depth.
/// - `&mut usize` - Running total node counter across the app tree.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` when compliant or an invariant error message.
fn validate_dynamic_node(
    node: &EuvDynamicNode,
    depth: usize,
    total_nodes: &mut usize,
) -> Result<(), String> {
    *total_nodes += 1;
    if depth > MAX_DYNAMIC_NODE_DEPTH || *total_nodes > MAX_DYNAMIC_NODE_COUNT {
        return Err(ERR_DYNAMIC_TREE_LIMIT.to_string());
    }
    match node {
        EuvDynamicNode::Column { children, .. }
        | EuvDynamicNode::Row { children, .. }
        | EuvDynamicNode::Card { children, .. }
        | EuvDynamicNode::Grid { children, .. }
        | EuvDynamicNode::Scroll { children, .. }
        | EuvDynamicNode::Collapsible { children, .. } => {
            for child in children.iter() {
                validate_dynamic_node(child, depth + 1, total_nodes)?;
            }
            Ok(())
        }
        EuvDynamicNode::Conditional {
            then_nodes,
            else_nodes,
            ..
        } => {
            for child in then_nodes.iter() {
                validate_dynamic_node(child, depth + 1, total_nodes)?;
            }
            for child in else_nodes.iter() {
                validate_dynamic_node(child, depth + 1, total_nodes)?;
            }
            Ok(())
        }
        EuvDynamicNode::Repeat { template, .. } => {
            validate_dynamic_node(template, depth + 1, total_nodes)
        }
        EuvDynamicNode::Tabs { tabs, .. } => {
            for pane in tabs.iter() {
                for child in pane.get_children().iter() {
                    validate_dynamic_node(child, depth + 1, total_nodes)?;
                }
            }
            Ok(())
        }
        EuvDynamicNode::WebView { url, height_px, .. } => {
            if !height_px.is_finite() || *height_px <= 0.0 {
                return Err(ERR_INVALID_WEBVIEW_HEIGHT.to_string());
            }
            let trimmed: &str = url.trim();
            if trimmed.is_empty()
                || (!trimmed.contains(TEMPLATE_OPEN) && !is_valid_dynamic_webview_url(trimmed))
            {
                return Err(ERR_INVALID_WEBVIEW_URL.to_string());
            }
            Ok(())
        }
        EuvDynamicNode::Canvas2d { draw_script, .. } => {
            if !draw_script.trim().is_empty() {
                DynamicScriptVm::validate_syntax(draw_script)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Counts total nested [`DynamicLogicOp`] entries inside a handler pipeline for sandbox safety enforcement.
///
/// # Arguments
///
/// - `&[DynamicLogicOp]` - Slice of logic operations.
/// - `&mut usize` - Running total operation counter.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` when within [`MAX_DYNAMIC_LOGIC_OPS`].
fn count_dynamic_logic_ops(ops: &[DynamicLogicOp], total: &mut usize) -> Result<(), String> {
    for op in ops.iter() {
        *total += 1;
        if *total > MAX_DYNAMIC_LOGIC_OPS {
            return Err(ERR_DYNAMIC_LOGIC_LIMIT.to_string());
        }
        match op {
            DynamicLogicOp::If {
                then_ops, else_ops, ..
            } => {
                count_dynamic_logic_ops(then_ops, total)?;
                count_dynamic_logic_ops(else_ops, total)?;
            }
            DynamicLogicOp::ForEach { ops: body_ops, .. }
            | DynamicLogicOp::While { ops: body_ops, .. } => {
                count_dynamic_logic_ops(body_ops, total)?;
            }
            DynamicLogicOp::RunScript { code } => {
                DynamicScriptVm::validate_syntax(code)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// Validates a parsed [`DynamicUiBlock`] against `euv-ui-standards` design and safety invariants.
///
/// # Arguments
///
/// - `&DynamicUiBlock` - Candidate dynamic UI block emitted by an AI model or runtime.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` when compliant or an explanation of the violated invariant.
pub(crate) fn validate_dynamic_ui_block(block: &DynamicUiBlock) -> Result<(), String> {
    match block {
        DynamicUiBlock::ActionPanel { actions, .. } => {
            let primary_count: usize = actions
                .iter()
                .filter(|item: &&DynamicActionItem| {
                    item.get_variant() == DynamicButtonVariant::Primary
                })
                .count();
            if primary_count > 1 {
                return Err(ERR_MULTI_PRIMARY_ACTION.to_string());
            }
            Ok(())
        }
        DynamicUiBlock::Questionnaire {
            prompt, options, ..
        } => {
            if prompt.trim().is_empty() || options.len() < 2 {
                return Err(ERR_INVALID_QUESTIONNAIRE.to_string());
            }
            Ok(())
        }
        DynamicUiBlock::ProgressCard { progress, .. } => {
            if !progress.is_finite() || *progress < 0.0 || *progress > 1.0 {
                return Err(ERR_INVALID_PROGRESS_RANGE.to_string());
            }
            Ok(())
        }
        DynamicUiBlock::ExecutionTrace { spans, .. } => {
            for span in spans.iter() {
                let off: f32 = span.get_offset_frac();
                let wid: f32 = span.get_width_frac();
                if !off.is_finite()
                    || !wid.is_finite()
                    || !(0.0..=1.0).contains(&off)
                    || !(0.0..=1.0).contains(&wid)
                {
                    return Err(ERR_INVALID_TRACE_SPAN.to_string());
                }
            }
            Ok(())
        }
        DynamicUiBlock::WebViewSurface { url, height_px, .. } => {
            if !is_valid_dynamic_webview_url(url) {
                return Err(ERR_INVALID_WEBVIEW_URL.to_string());
            }
            if !height_px.is_finite() || *height_px <= 0.0 {
                return Err(ERR_INVALID_WEBVIEW_HEIGHT.to_string());
            }
            Ok(())
        }
        DynamicUiBlock::LiveEuvApp { root, handlers, .. } => {
            let mut total_nodes: usize = 0;
            validate_dynamic_node(root, 0, &mut total_nodes)?;
            let mut total_ops: usize = 0;
            for ops in handlers.values() {
                count_dynamic_logic_ops(ops, &mut total_ops)?;
            }
            Ok(())
        }
        DynamicUiBlock::ApprovalGate { .. } => Ok(()),
        _ => Ok(()),
    }
}

/// Normalizes flexible LLM-emitted JSON node objects (for example `"kind"` alias -> `"type"`).
///
/// # Arguments
///
/// - `&mut serde_json::Value` - Mutable JSON node value to normalize in place.
fn normalize_dynamic_node_json(node_val: &mut serde_json::Value) {
    let Some(obj) = node_val.as_object_mut() else {
        return;
    };
    if !obj.contains_key(PAYLOAD_KEY_TYPE)
        && let Some(kind_val) = obj.remove(PAYLOAD_KEY_KIND)
    {
        let _: Option<serde_json::Value> = obj.insert(PAYLOAD_KEY_TYPE.to_string(), kind_val);
    }
    if let Some(serde_json::Value::String(raw_type)) = obj.get(PAYLOAD_KEY_TYPE).cloned() {
        let lower: String = raw_type.trim().to_ascii_lowercase();
        let canonical: &str = match lower.as_str() {
            ALIAS_WEB_VIEW | COMP_KIND_WEBVIEW_SURFACE => ALIAS_WEBVIEW,
            ALIAS_VSTACK | ALIAS_VBOX => CANON_NODE_COLUMN,
            ALIAS_HSTACK | ALIAS_HBOX => CANON_NODE_ROW,
            ALIAS_BTN => CANON_NODE_BUTTON,
            ALIAS_IF | ALIAS_COND => CANON_NODE_CONDITIONAL,
            ALIAS_LIST | ALIAS_EACH | ALIAS_FOR_EACH => CANON_NODE_REPEAT,
            ALIAS_CANVAS_2D => CANON_NODE_CANVAS2D,
            ALIAS_VIEWPORT_3D | ALIAS_MESH_3D => CANON_NODE_VIEWPORT3D,
            "3d" => CANON_NODE_VIEWPORT3D,
            "kv" => CANON_NODE_KEY_VALUE,
            ALIAS_KPI | ALIAS_METRIC => CANON_NODE_STAT,
            ALIAS_ACCORDION | ALIAS_DETAILS => CANON_NODE_COLLAPSIBLE,
            ALIAS_STEPPER => CANON_NODE_STEPS,
            other => other,
        };
        if canonical != raw_type.as_str() {
            let _: Option<serde_json::Value> = obj.insert(
                PAYLOAD_KEY_TYPE.to_string(),
                serde_json::Value::String(canonical.to_string()),
            );
        }
    }
    if !obj.contains_key(PAYLOAD_KEY_WHEN_EXPR) {
        for alt_key in [
            PAYLOAD_KEY_WHEN,
            PAYLOAD_KEY_CONDITION,
            PAYLOAD_KEY_CONDITION_EXPR,
        ]
        .into_iter()
        {
            if let Some(val) = obj.remove(alt_key) {
                let _: Option<serde_json::Value> =
                    obj.insert(PAYLOAD_KEY_WHEN_EXPR.to_string(), val);
                break;
            }
        }
    }
    if !obj.contains_key(PAYLOAD_KEY_THEN_NODES)
        && let Some(val) = obj.remove(PAYLOAD_KEY_THEN)
    {
        let _: Option<serde_json::Value> = obj.insert(PAYLOAD_KEY_THEN_NODES.to_string(), val);
    }
    if !obj.contains_key(PAYLOAD_KEY_ELSE_NODES)
        && let Some(val) = obj.remove(PAYLOAD_KEY_ELSE)
    {
        let _: Option<serde_json::Value> = obj.insert(PAYLOAD_KEY_ELSE_NODES.to_string(), val);
    }
    for array_key in [
        PAYLOAD_KEY_CHILDREN,
        PAYLOAD_KEY_THEN_NODES,
        PAYLOAD_KEY_ELSE_NODES,
    ]
    .into_iter()
    {
        if let Some(serde_json::Value::Array(children)) = obj.get_mut(array_key) {
            for child in children.iter_mut() {
                normalize_dynamic_node_json(child);
            }
        }
    }
    if let Some(template_val) = obj.get_mut(PAYLOAD_KEY_TEMPLATE) {
        normalize_dynamic_node_json(template_val);
    }
    if let Some(serde_json::Value::Array(cmds)) = obj.get_mut(PAYLOAD_KEY_COMMANDS) {
        for cmd in cmds.iter_mut() {
            if let Some(cmd_obj) = cmd.as_object_mut()
                && !cmd_obj.contains_key(PAYLOAD_KEY_OP)
            {
                if let Some(alt) = cmd_obj.remove(PAYLOAD_KEY_CMD) {
                    let _: Option<serde_json::Value> =
                        cmd_obj.insert(PAYLOAD_KEY_OP.to_string(), alt);
                } else if let Some(alt) = cmd_obj.remove(PAYLOAD_KEY_TYPE) {
                    let _: Option<serde_json::Value> =
                        cmd_obj.insert(PAYLOAD_KEY_OP.to_string(), alt);
                }
            }
        }
    }
    if let Some(serde_json::Value::Array(tabs)) = obj.get_mut(PAYLOAD_KEY_TABS) {
        for pane in tabs.iter_mut() {
            if let Some(pane_obj) = pane.as_object_mut()
                && let Some(serde_json::Value::Array(pane_children)) =
                    pane_obj.get_mut(PAYLOAD_KEY_CHILDREN)
            {
                for child in pane_children.iter_mut() {
                    normalize_dynamic_node_json(child);
                }
            }
        }
    }
}

/// Normalizes flexible LLM-emitted JSON logic operation objects (`"action"`/`"type"` alias -> `"op"`).
///
/// # Arguments
///
/// - `&mut serde_json::Value` - Mutable JSON logic op value to normalize in place.
fn normalize_dynamic_logic_op_json(op_val: &mut serde_json::Value) {
    let Some(obj) = op_val.as_object_mut() else {
        return;
    };
    if !obj.contains_key(PAYLOAD_KEY_OP) {
        if let Some(alt) = obj.remove(PAYLOAD_KEY_ACTION) {
            let _: Option<serde_json::Value> = obj.insert(PAYLOAD_KEY_OP.to_string(), alt);
        } else if let Some(alt) = obj.remove(PAYLOAD_KEY_TYPE) {
            let _: Option<serde_json::Value> = obj.insert(PAYLOAD_KEY_OP.to_string(), alt);
        }
    }
    if let Some(serde_json::Value::String(raw_op)) = obj.get(PAYLOAD_KEY_OP).cloned() {
        let lower: String = raw_op.trim().to_ascii_lowercase();
        let canonical: &str = match lower.as_str() {
            ALIAS_OP_APPEND => CANON_OP_APPEND_ITEM,
            ALIAS_OP_REMOVE => CANON_OP_REMOVE_ITEM,
            ALIAS_OP_RESET => CANON_OP_RESET_STATE,
            other => other,
        };
        if canonical != raw_op.as_str() {
            let _: Option<serde_json::Value> = obj.insert(
                PAYLOAD_KEY_OP.to_string(),
                serde_json::Value::String(canonical.to_string()),
            );
        }
    }
    if let Some(serde_json::Value::Array(then_list)) = obj.get_mut(PAYLOAD_KEY_THEN_OPS) {
        for item in then_list.iter_mut() {
            normalize_dynamic_logic_op_json(item);
        }
    }
    if let Some(serde_json::Value::Array(else_list)) = obj.get_mut(PAYLOAD_KEY_ELSE_OPS) {
        for item in else_list.iter_mut() {
            normalize_dynamic_logic_op_json(item);
        }
    }
    if let Some(serde_json::Value::Array(body_list)) = obj.get_mut(PAYLOAD_KEY_OPS) {
        for item in body_list.iter_mut() {
            normalize_dynamic_logic_op_json(item);
        }
    }
}

/// Unwraps optional `{ "spec": ... }`, `{ "block": ... }`, or `{ "ui": ... }` envelopes (including stringified JSON payloads).
///
/// # Arguments
///
/// - `&serde_json::Value` - Candidate tool argument or fenced block JSON value.
///
/// # Returns
///
/// - `Result<Map<String, serde_json::Value>, String>` - Normalized top-level JSON object map.
fn unwrap_dynamic_ui_object(
    args: &serde_json::Value,
) -> Result<Map<String, serde_json::Value>, String> {
    if let Some(raw_str) = args.as_str() {
        let clean_str: &str = strip_dynamic_ui_json_fence(raw_str);
        let parsed: serde_json::Value = from_str::<serde_json::Value>(clean_str)
            .map_err(|err: Error| format!("{ERR_INVALID_DYNAMIC_UI_PAYLOAD}: {err}"))?;
        return unwrap_dynamic_ui_object(&parsed);
    }
    let Some(obj) = args.as_object() else {
        return Err(ERR_INVALID_DYNAMIC_UI_PAYLOAD.to_string());
    };
    for wrapper_key in [PAYLOAD_KEY_SPEC, PAYLOAD_KEY_BLOCK, PAYLOAD_KEY_UI].into_iter() {
        if !obj.contains_key(PAYLOAD_KEY_COMPONENT)
            && !obj.contains_key(PAYLOAD_KEY_TYPE)
            && let Some(inner) = obj.get(wrapper_key)
        {
            return unwrap_dynamic_ui_object(inner);
        }
    }
    Ok(obj.clone())
}

/// Parses and validates a flexible JSON payload from either the `render_euv_ui` tool or a ```` ```euv-ui ```` fenced block into a canonical [`DynamicUiBlock`].
///
/// # Arguments
///
/// - `&serde_json::Value` - Raw JSON tool arguments or parsed fenced JSON value.
///
/// # Returns
///
/// - `Result<DynamicUiBlock, String>` - Validated [`DynamicUiBlock`] or human-readable schema error.
pub(crate) fn parse_dynamic_ui_payload(args: &serde_json::Value) -> Result<DynamicUiBlock, String> {
    let mut obj: Map<String, serde_json::Value> = unwrap_dynamic_ui_object(args)?;
    let raw_tag: String = obj
        .get(PAYLOAD_KEY_COMPONENT)
        .or_else(|| obj.get(PAYLOAD_KEY_TYPE))
        .or_else(|| obj.get(PAYLOAD_KEY_KIND))
        .and_then(|val: &serde_json::Value| val.as_str())
        .map(|s: &str| s.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let tag: String = if raw_tag.is_empty() && obj.contains_key(PAYLOAD_KEY_URL) {
        COMP_KIND_WEBVIEW_SURFACE.to_string()
    } else if raw_tag.is_empty() && obj.contains_key(PAYLOAD_KEY_ROOT) {
        COMP_KIND_LIVE_EUV_APP.to_string()
    } else {
        raw_tag
    };
    if tag == ALIAS_WEBVIEW || tag == ALIAS_WEB_VIEW || tag == COMP_KIND_WEBVIEW_SURFACE {
        let url: String = obj
            .get(PAYLOAD_KEY_URL)
            .and_then(|val: &serde_json::Value| val.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let title_raw: String = obj
            .get(PAYLOAD_KEY_TITLE)
            .and_then(|val: &serde_json::Value| val.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let title: String = if title_raw.is_empty() {
            DEFAULT_DYNAMIC_WEBVIEW_TITLE.to_string()
        } else {
            title_raw
        };
        let height_px: f32 = obj
            .get(PAYLOAD_KEY_HEIGHT_PX)
            .or_else(|| obj.get(PAYLOAD_KEY_HEIGHT))
            .and_then(|val: &serde_json::Value| val.as_f64())
            .map(|h: f64| h as f32)
            .unwrap_or(DEFAULT_DYNAMIC_WEBVIEW_HEIGHT_PX)
            .clamp(MIN_DYNAMIC_WEBVIEW_HEIGHT_PX, MAX_DYNAMIC_WEBVIEW_HEIGHT_PX);
        let auto_open_sheet: bool = obj
            .get(PAYLOAD_KEY_AUTO_OPEN_SHEET)
            .or_else(|| obj.get(PAYLOAD_KEY_AUTO_OPEN))
            .and_then(|val: &serde_json::Value| val.as_bool())
            .unwrap_or(true);
        let block: DynamicUiBlock = DynamicUiBlock::WebViewSurface {
            title,
            url,
            height_px,
            auto_open_sheet,
        };
        validate_dynamic_ui_block(&block)?;
        return Ok(block);
    }
    if tag == COMP_KIND_LIVE_EUV_APP || tag == ALIAS_LIVE_APP || tag == ALIAS_APP {
        if !obj.contains_key(PAYLOAD_KEY_INITIAL_STATE)
            && let Some(state_val) = obj.remove(PAYLOAD_KEY_STATE)
        {
            let _: Option<serde_json::Value> =
                obj.insert(PAYLOAD_KEY_INITIAL_STATE.to_string(), state_val);
        }
        if !obj.contains_key(PAYLOAD_KEY_HANDLERS)
            && let Some(logic_val) = obj.remove(PAYLOAD_KEY_LOGIC)
        {
            let _: Option<serde_json::Value> =
                obj.insert(PAYLOAD_KEY_HANDLERS.to_string(), logic_val);
        }
        if let Some(root_val) = obj.get_mut(PAYLOAD_KEY_ROOT) {
            normalize_dynamic_node_json(root_val);
        }
        if let Some(serde_json::Value::Object(handlers_map)) = obj.get_mut(PAYLOAD_KEY_HANDLERS) {
            for op_list in handlers_map.values_mut() {
                if let serde_json::Value::Array(ops) = op_list {
                    for op in ops.iter_mut() {
                        normalize_dynamic_logic_op_json(op);
                    }
                }
            }
        }
        let _: Option<serde_json::Value> = obj.insert(
            PAYLOAD_KEY_COMPONENT.to_string(),
            serde_json::Value::String(COMP_KIND_LIVE_EUV_APP.to_string()),
        );
        let mut block: DynamicUiBlock = serde_json::from_value(serde_json::Value::Object(obj))
            .map_err(|err: Error| format!("{ERR_INVALID_DYNAMIC_UI_PAYLOAD}: {err}"))?;
        if let DynamicUiBlock::LiveEuvApp { app_id, title, .. } = &mut block {
            if app_id.trim().is_empty() {
                *app_id = DEFAULT_LIVE_APP_ID.to_string();
            }
            if title.trim().is_empty() {
                *title = DEFAULT_LIVE_APP_TITLE.to_string();
            }
        }
        validate_dynamic_ui_block(&block)?;
        return Ok(block);
    }
    if !obj.contains_key(PAYLOAD_KEY_COMPONENT) && !tag.is_empty() {
        let _: Option<serde_json::Value> = obj.insert(
            PAYLOAD_KEY_COMPONENT.to_string(),
            serde_json::Value::String(tag),
        );
    }
    let block: DynamicUiBlock = serde_json::from_value(serde_json::Value::Object(obj))
        .map_err(|err: Error| format!("{ERR_INVALID_DYNAMIC_UI_PAYLOAD}: {err}"))?;
    validate_dynamic_ui_block(&block)?;
    Ok(block)
}

/// Parses an AI response (complete or mid-stream) into ordered Markdown prose and validated native `DynamicUiBlock` segments.
///
/// # Arguments
///
/// - `&str` - Raw AI assistant response Markdown text.
///
/// # Returns
///
/// - `ParsedAiResponse` - Ordered segments, extracted UI block count, and streaming placeholder status.
#[must_use]
pub(crate) fn parse_ai_response_segments(raw_markdown: &str) -> ParsedAiResponse {
    let normalized: String = raw_markdown.replace("\r\n", "\n");
    let mut segments: Vec<ParsedResponseSegment> = Vec::new();
    let mut markdown_buf: Vec<String> = Vec::new();
    let mut in_ui_fence: bool = false;
    let mut active_tag: String = String::new();
    let mut ui_payload_lines: Vec<String> = Vec::new();
    let mut ui_block_count: usize = 0;
    let mut has_pending_ui_stream: bool = false;
    for line in normalized.lines() {
        let trimmed: &str = line.trim();
        if !in_ui_fence {
            if let Some(after_fence) = trimmed.strip_prefix(MARKDOWN_FENCE_PREFIX) {
                let tag: &str = after_fence.trim();
                if is_dynamic_ui_fence_tag(tag) {
                    if !markdown_buf.is_empty() {
                        let md_text: String = markdown_buf.join("\n").trim().to_string();
                        if !md_text.is_empty() {
                            segments.push(ParsedResponseSegment::Markdown(md_text));
                        }
                        markdown_buf.clear();
                    }
                    in_ui_fence = true;
                    active_tag = tag.to_string();
                    ui_payload_lines.clear();
                    continue;
                }
            }
            markdown_buf.push(line.to_string());
        } else if trimmed == MARKDOWN_FENCE_PREFIX {
            let payload: String = ui_payload_lines.join("\n");
            let parsed_block: Result<DynamicUiBlock, String> =
                if OpenUiLangParser::looks_like_openui(&payload) {
                    OpenUiLangParser::compile_to_block(&payload, false)
                } else {
                    from_str::<serde_json::Value>(&payload)
                        .map_err(|err: Error| err.to_string())
                        .and_then(|val: serde_json::Value| parse_dynamic_ui_payload(&val))
                };
            match parsed_block {
                Ok(block) => {
                    segments.push(ParsedResponseSegment::UiBlock(block));
                    ui_block_count += 1;
                }
                Err(_) => {
                    markdown_buf.push(format!("{MARKDOWN_FENCE_PREFIX}{active_tag}"));
                    markdown_buf.extend(ui_payload_lines.iter().cloned());
                    markdown_buf.push(MARKDOWN_FENCE_PREFIX.to_string());
                }
            }
            in_ui_fence = false;
            active_tag.clear();
            ui_payload_lines.clear();
        } else {
            ui_payload_lines.push(line.to_string());
        }
    }
    if in_ui_fence {
        has_pending_ui_stream = true;
        let partial_payload: String = ui_payload_lines.join("\n");
        if OpenUiLangParser::looks_like_openui(&partial_payload)
            && let Ok(live_block) = OpenUiLangParser::compile_to_block(&partial_payload, true)
        {
            segments.push(ParsedResponseSegment::UiBlock(live_block));
            ui_block_count += 1;
        } else {
            let bytes_received: usize = ui_payload_lines
                .iter()
                .map(|entry: &String| entry.len() + 1)
                .sum();
            segments.push(ParsedResponseSegment::StreamingUiPlaceholder {
                tag: active_tag,
                bytes_received,
            });
        }
    } else if !markdown_buf.is_empty() {
        let md_text: String = markdown_buf.join("\n").trim().to_string();
        if !md_text.is_empty() {
            segments.push(ParsedResponseSegment::Markdown(md_text));
        }
    }
    ParsedAiResponse::new(segments, ui_block_count, has_pending_ui_stream)
}

/// Formats a [`serde_json::Value`] concisely for live `{{state.key}}` template interpolation.
///
/// # Arguments
///
/// - `&serde_json::Value` - Value stored in a reactive `LiveEuvApp` state map.
///
/// # Returns
///
/// - `String` - Human-readable string representation (unquoted for strings, clean integers when integral).
#[must_use]
pub(crate) fn format_dynamic_value(val: &serde_json::Value) -> String {
    match val {
        serde_json::Value::Null => String::new(),
        serde_json::Value::Bool(flag) => flag.to_string(),
        serde_json::Value::Number(num) => {
            if let Some(i) = num.as_i64() {
                i.to_string()
            } else if let Some(u) = num.as_u64() {
                u.to_string()
            } else if let Some(f) = num.as_f64() {
                if f.fract().abs() <= f64::EPSILON && f.abs() < 1e15 {
                    (f as i64).to_string()
                } else {
                    format!("{f}")
                }
            } else {
                num.to_string()
            }
        }
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Array(_) | serde_json::Value::Object(_) => {
            to_string(val).unwrap_or_default()
        }
    }
}

/// Evaluates JavaScript-like truthiness of a reactive [`serde_json::Value`].
///
/// # Arguments
///
/// - `&serde_json::Value` - Candidate value.
///
/// # Returns
///
/// - `bool` - `false` for `null`, `false`, `0`, empty string, empty array, or empty object; `true` otherwise.
#[must_use]
pub(crate) fn value_is_truthy(val: &serde_json::Value) -> bool {
    match val {
        serde_json::Value::Null => false,
        serde_json::Value::Bool(flag) => *flag,
        serde_json::Value::Number(num) => {
            num.as_f64().is_some_and(|v: f64| v.is_finite() && v != 0.0)
        }
        serde_json::Value::String(s) => !s.is_empty(),
        serde_json::Value::Array(arr) => !arr.is_empty(),
        serde_json::Value::Object(map) => !map.is_empty(),
    }
}

/// Resolves a `key` or dotted `state.key.nested` lookup path against a reactive state map.
///
/// # Arguments
///
/// - `&str` - Lookup path (`"count"`, `"state.count"`, or `"state.user.name"`).
/// - `&'a BTreeMap<String, serde_json::Value>` - Reactive app state map.
///
/// # Returns
///
/// - `Option<&'a serde_json::Value>` - Matching value when found.
#[must_use]
pub(crate) fn lookup_dynamic_state_path<'a>(
    raw_path: &str,
    state: &'a BTreeMap<String, serde_json::Value>,
) -> Option<&'a serde_json::Value> {
    let trimmed: &str = raw_path.trim();
    let stripped: &str = trimmed.strip_prefix(STATE_PREFIX).unwrap_or(trimmed);
    if let Some(direct) = state.get(stripped) {
        return Some(direct);
    }
    let mut parts: Split<'_, char> = stripped.split('.');
    let first: &str = parts.next()?;
    let mut current: &serde_json::Value = state.get(first)?;
    for segment in parts {
        match current {
            serde_json::Value::Object(map) => {
                current = map.get(segment)?;
            }
            serde_json::Value::Array(arr) => {
                let idx: usize = segment.parse::<usize>().ok()?;
                current = arr.get(idx)?;
            }
            _ => return None,
        }
    }
    Some(current)
}

/// Interpolates all `{{state.key}}` and `{{key}}` placeholders inside `template` from `state`.
///
/// # Arguments
///
/// - `&str` - Template string containing zero or more `{{...}}` placeholders.
/// - `&BTreeMap<String, serde_json::Value>` - Active reactive state map.
///
/// # Returns
///
/// - `String` - Expanded string with live state values substituted.
#[must_use]
pub(crate) fn interpolate_dynamic_template(
    template: &str,
    state: &BTreeMap<String, serde_json::Value>,
) -> String {
    if !template.contains(TEMPLATE_OPEN) {
        return template.to_string();
    }
    let mut output: String = String::with_capacity(template.len());
    let mut cursor: usize = 0;
    while let Some(open_rel) = template[cursor..].find(TEMPLATE_OPEN) {
        let open_idx: usize = cursor + open_rel;
        output.push_str(&template[cursor..open_idx]);
        let expr_start: usize = open_idx + TEMPLATE_OPEN.len();
        let Some(close_rel) = template[expr_start..].find(TEMPLATE_CLOSE) else {
            output.push_str(&template[open_idx..]);
            return output;
        };
        let close_idx: usize = expr_start + close_rel;
        let inner: &str = template[expr_start..close_idx].trim();
        if let Some(found) = lookup_dynamic_state_path(inner, state) {
            output.push_str(&format_dynamic_value(found));
        } else if let Ok(evaluated) = evaluate_dynamic_expr(inner, state) {
            output.push_str(&format_dynamic_value(&evaluated));
        }
        cursor = close_idx + TEMPLATE_CLOSE.len();
    }
    output.push_str(&template[cursor..]);
    output
}

/// Resolves a string expression or `{{state.key}}` template to a concrete string value.
///
/// # Arguments
///
/// - `&str` - Template string or sandboxed expression.
/// - `&BTreeMap<String, serde_json::Value>` - Active reactive state map.
///
/// # Returns
///
/// - `String` - Resolved string result.
#[must_use]
pub(crate) fn resolve_dynamic_string_expr(
    raw_expr: &str,
    state: &BTreeMap<String, serde_json::Value>,
) -> String {
    let trimmed: &str = raw_expr.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.contains(TEMPLATE_OPEN) {
        return interpolate_dynamic_template(trimmed, state);
    }
    if is_valid_dynamic_webview_url(trimmed) {
        return trimmed.to_string();
    }
    if let Ok(evaluated) = evaluate_dynamic_expr(trimmed, state) {
        let formatted: String = format_dynamic_value(&evaluated);
        if !formatted.is_empty() || !matches!(evaluated, serde_json::Value::Null) {
            return formatted;
        }
    }
    trimmed.to_string()
}

/// Converts a finite `f64` into a compact JSON number (preserving exact integers where lossless).
///
/// # Arguments
///
/// - `f64` - Numeric value.
///
/// # Returns
///
/// - `serde_json::Value` - JSON number (or `Null` if non-finite).
#[must_use]
pub(crate) fn dynamic_f64_to_json(val: f64) -> serde_json::Value {
    if !val.is_finite() {
        return serde_json::Value::Null;
    }
    if val.fract().abs() <= f64::EPSILON && val >= (i64::MIN as f64) && val <= (i64::MAX as f64) {
        return serde_json::Value::Number(serde_json::Number::from(val as i64));
    }
    serde_json::Number::from_f64(val)
        .map(serde_json::Value::Number)
        .unwrap_or(serde_json::Value::Null)
}

/// Coerces a [`serde_json::Value`] into a finite `f64` for sandboxed arithmetic and numeric comparisons.
///
/// # Arguments
///
/// - `&serde_json::Value` - Candidate value.
///
/// # Returns
///
/// - `f64` - Numeric value (`0.0` when non-numeric or `null`).
#[must_use]
pub(crate) fn dynamic_value_to_f64(val: &serde_json::Value) -> f64 {
    match val {
        serde_json::Value::Number(num) => num.as_f64().unwrap_or(0.0),
        serde_json::Value::Bool(flag) => {
            if *flag {
                1.0
            } else {
                0.0
            }
        }
        serde_json::Value::String(s) => s.trim().parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    }
}

/// Compares two [`serde_json::Value`] operands for loose dynamic equality.
///
/// # Arguments
///
/// - `&serde_json::Value` - Left operand.
/// - `&serde_json::Value` - Right operand.
///
/// # Returns
///
/// - `bool` - `true` when numerically or structurally equal.
#[must_use]
pub(crate) fn dynamic_values_equal(left: &serde_json::Value, right: &serde_json::Value) -> bool {
    if left == right {
        return true;
    }
    if let (Some(a), Some(b)) = (left.as_f64(), right.as_f64()) {
        return (a - b).abs() <= f64::EPSILON;
    }
    false
}

/// Orders two [`serde_json::Value`] operands returning `-1`, `0`, or `+1`.
///
/// # Arguments
///
/// - `&serde_json::Value` - Left operand.
/// - `&serde_json::Value` - Right operand.
///
/// # Returns
///
/// - `i8` - Comparison sign (`-1`, `0`, or `1`).
#[must_use]
pub(crate) fn dynamic_value_cmp(left: &serde_json::Value, right: &serde_json::Value) -> i8 {
    if let (serde_json::Value::String(a), serde_json::Value::String(b)) = (left, right) {
        return match a.cmp(b) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        };
    }
    let a: f64 = dynamic_value_to_f64(left);
    let b: f64 = dynamic_value_to_f64(right);
    if (a - b).abs() <= f64::EPSILON {
        0
    } else if a < b {
        -1
    } else {
        1
    }
}

/// Evaluates a sandboxed built-in expression helper (`len`, `round`, `floor`, `ceil`, `abs`, `min`, `max`, `upper`, `lower`, `trim`, `str`, `num`).
///
/// # Arguments
///
/// - `&str` - Function identifier.
/// - `&[serde_json::Value]` - Evaluated argument values.
///
/// # Returns
///
/// - `Result<serde_json::Value, String>` - Computed value or error for unknown functions.
pub(crate) fn eval_dynamic_builtin_fn(
    name: &str,
    args: &[serde_json::Value],
) -> Result<serde_json::Value, String> {
    let lower: String = name.to_ascii_lowercase();
    match lower.as_str() {
        EXPR_FN_LEN => {
            let count: usize = match args.first() {
                Some(serde_json::Value::String(s)) => s.chars().count(),
                Some(serde_json::Value::Array(arr)) => arr.len(),
                Some(serde_json::Value::Object(map)) => map.len(),
                _ => 0,
            };
            Ok(serde_json::Value::Number(serde_json::Number::from(
                count as u64,
            )))
        }
        EXPR_FN_ROUND => {
            let val: f64 = args.first().map(dynamic_value_to_f64).unwrap_or(0.0);
            let digits: i32 = args
                .get(1)
                .map(dynamic_value_to_f64)
                .map(|d: f64| d.clamp(0.0, 6.0) as i32)
                .unwrap_or(0);
            if digits == 0 {
                Ok(dynamic_f64_to_json(val.round()))
            } else {
                let scale: f64 = 10.0_f64.powi(digits);
                Ok(dynamic_f64_to_json((val * scale).round() / scale))
            }
        }
        EXPR_FN_FLOOR => {
            let val: f64 = args.first().map(dynamic_value_to_f64).unwrap_or(0.0);
            Ok(dynamic_f64_to_json(val.floor()))
        }
        EXPR_FN_CEIL => {
            let val: f64 = args.first().map(dynamic_value_to_f64).unwrap_or(0.0);
            Ok(dynamic_f64_to_json(val.ceil()))
        }
        EXPR_FN_ABS => {
            let val: f64 = args.first().map(dynamic_value_to_f64).unwrap_or(0.0);
            Ok(dynamic_f64_to_json(val.abs()))
        }
        EXPR_FN_MIN => {
            let a: f64 = args.first().map(dynamic_value_to_f64).unwrap_or(0.0);
            let b: f64 = args.get(1).map(dynamic_value_to_f64).unwrap_or(a);
            Ok(dynamic_f64_to_json(a.min(b)))
        }
        EXPR_FN_MAX => {
            let a: f64 = args.first().map(dynamic_value_to_f64).unwrap_or(0.0);
            let b: f64 = args.get(1).map(dynamic_value_to_f64).unwrap_or(a);
            Ok(dynamic_f64_to_json(a.max(b)))
        }
        EXPR_FN_UPPER => {
            let s: String = args
                .first()
                .map(format_dynamic_value)
                .unwrap_or_default()
                .to_uppercase();
            Ok(serde_json::Value::String(s))
        }
        EXPR_FN_LOWER => {
            let s: String = args
                .first()
                .map(format_dynamic_value)
                .unwrap_or_default()
                .to_lowercase();
            Ok(serde_json::Value::String(s))
        }
        EXPR_FN_TRIM => {
            let s: String = args
                .first()
                .map(format_dynamic_value)
                .unwrap_or_default()
                .trim()
                .to_string();
            Ok(serde_json::Value::String(s))
        }
        EXPR_FN_STR => {
            let s: String = args.first().map(format_dynamic_value).unwrap_or_default();
            Ok(serde_json::Value::String(s))
        }
        EXPR_FN_NUM => {
            let val: f64 = args.first().map(dynamic_value_to_f64).unwrap_or(0.0);
            Ok(dynamic_f64_to_json(val))
        }
        EXPR_FN_POW => {
            let base: f64 = args.first().map(dynamic_value_to_f64).unwrap_or(0.0);
            let exp: f64 = args.get(1).map(dynamic_value_to_f64).unwrap_or(1.0);
            Ok(dynamic_f64_to_json(base.powf(exp)))
        }
        EXPR_FN_SQRT => {
            let val: f64 = args.first().map(dynamic_value_to_f64).unwrap_or(0.0);
            Ok(dynamic_f64_to_json(val.max(0.0).sqrt()))
        }
        EXPR_FN_CLAMP => {
            let val: f64 = args.first().map(dynamic_value_to_f64).unwrap_or(0.0);
            let lo: f64 = args.get(1).map(dynamic_value_to_f64).unwrap_or(0.0);
            let hi: f64 = args.get(2).map(dynamic_value_to_f64).unwrap_or(lo.max(1.0));
            Ok(dynamic_f64_to_json(val.clamp(lo.min(hi), lo.max(hi))))
        }
        EXPR_FN_SIN => {
            let val: f64 = args.first().map(dynamic_value_to_f64).unwrap_or(0.0);
            Ok(dynamic_f64_to_json(val.sin()))
        }
        EXPR_FN_COS => {
            let val: f64 = args.first().map(dynamic_value_to_f64).unwrap_or(0.0);
            Ok(dynamic_f64_to_json(val.cos()))
        }
        EXPR_FN_SUM => {
            let field: Option<&str> = args.get(1).and_then(|v: &serde_json::Value| v.as_str());
            let total: f64 = match args.first() {
                Some(serde_json::Value::Array(arr)) => arr
                    .iter()
                    .map(|elem: &serde_json::Value| match field {
                        Some(f) => elem.get(f).map(dynamic_value_to_f64).unwrap_or(0.0),
                        None => dynamic_value_to_f64(elem),
                    })
                    .sum(),
                _ => args.iter().map(dynamic_value_to_f64).sum(),
            };
            Ok(dynamic_f64_to_json(total))
        }
        EXPR_FN_AVG => {
            let field: Option<&str> = args.get(1).and_then(|v: &serde_json::Value| v.as_str());
            let (total, count): (f64, usize) = match args.first() {
                Some(serde_json::Value::Array(arr)) if !arr.is_empty() => {
                    let s: f64 = arr
                        .iter()
                        .map(|elem: &serde_json::Value| match field {
                            Some(f) => elem.get(f).map(dynamic_value_to_f64).unwrap_or(0.0),
                            None => dynamic_value_to_f64(elem),
                        })
                        .sum();
                    (s, arr.len())
                }
                _ => (0.0, 0),
            };
            let avg: f64 = if count == 0 {
                0.0
            } else {
                total / (count as f64)
            };
            Ok(dynamic_f64_to_json(avg))
        }
        EXPR_FN_CONTAINS => {
            let found: bool = match (args.first(), args.get(1)) {
                (Some(serde_json::Value::String(hay)), Some(needle)) => {
                    hay.contains(&format_dynamic_value(needle))
                }
                (Some(serde_json::Value::Array(arr)), Some(needle)) => arr
                    .iter()
                    .any(|elem: &serde_json::Value| dynamic_values_equal(elem, needle)),
                (Some(serde_json::Value::Object(map)), Some(key)) => {
                    map.contains_key(&format_dynamic_value(key))
                }
                _ => false,
            };
            Ok(serde_json::Value::Bool(found))
        }
        EXPR_FN_STARTS_WITH => {
            let hay: String = args.first().map(format_dynamic_value).unwrap_or_default();
            let pre: String = args.get(1).map(format_dynamic_value).unwrap_or_default();
            Ok(serde_json::Value::Bool(hay.starts_with(&pre)))
        }
        EXPR_FN_ENDS_WITH => {
            let hay: String = args.first().map(format_dynamic_value).unwrap_or_default();
            let suf: String = args.get(1).map(format_dynamic_value).unwrap_or_default();
            Ok(serde_json::Value::Bool(hay.ends_with(&suf)))
        }
        EXPR_FN_REPLACE => {
            let src: String = args.first().map(format_dynamic_value).unwrap_or_default();
            let from_s: String = args.get(1).map(format_dynamic_value).unwrap_or_default();
            let to_s: String = args.get(2).map(format_dynamic_value).unwrap_or_default();
            Ok(serde_json::Value::String(src.replace(&from_s, &to_s)))
        }
        EXPR_FN_SPLIT => {
            let src: String = args.first().map(format_dynamic_value).unwrap_or_default();
            let sep: String = args
                .get(1)
                .map(format_dynamic_value)
                .unwrap_or_else(|| ",".to_string());
            let parts: Vec<serde_json::Value> = src
                .split(&sep)
                .map(|s: &str| serde_json::Value::String(s.to_string()))
                .collect();
            Ok(serde_json::Value::Array(parts))
        }
        EXPR_FN_JOIN => {
            let sep: String = args
                .get(1)
                .map(format_dynamic_value)
                .unwrap_or_else(|| ", ".to_string());
            let joined: String = match args.first() {
                Some(serde_json::Value::Array(arr)) => arr
                    .iter()
                    .map(format_dynamic_value)
                    .collect::<Vec<String>>()
                    .join(&sep),
                Some(other) => format_dynamic_value(other),
                None => String::new(),
            };
            Ok(serde_json::Value::String(joined))
        }
        EXPR_FN_SLICE => {
            let start_i: usize = args
                .get(1)
                .map(dynamic_value_to_f64)
                .map(|n: f64| n.max(0.0) as usize)
                .unwrap_or(0);
            match args.first() {
                Some(serde_json::Value::Array(arr)) => {
                    let end_i: usize = args
                        .get(2)
                        .map(dynamic_value_to_f64)
                        .map(|n: f64| (n.max(0.0) as usize).min(arr.len()))
                        .unwrap_or(arr.len());
                    let lo: usize = start_i.min(end_i);
                    Ok(serde_json::Value::Array(arr[lo..end_i].to_vec()))
                }
                Some(serde_json::Value::String(s)) => {
                    let chars: Vec<char> = s.chars().collect();
                    let end_i: usize = args
                        .get(2)
                        .map(dynamic_value_to_f64)
                        .map(|n: f64| (n.max(0.0) as usize).min(chars.len()))
                        .unwrap_or(chars.len());
                    let lo: usize = start_i.min(end_i);
                    Ok(serde_json::Value::String(chars[lo..end_i].iter().collect()))
                }
                _ => Ok(serde_json::Value::Null),
            }
        }
        EXPR_FN_INDEX_OF => {
            let idx_val: i64 = match (args.first(), args.get(1)) {
                (Some(serde_json::Value::String(hay)), Some(needle)) => hay
                    .find(&format_dynamic_value(needle))
                    .map(|p: usize| p as i64)
                    .unwrap_or(-1),
                (Some(serde_json::Value::Array(arr)), Some(needle)) => arr
                    .iter()
                    .position(|elem: &serde_json::Value| dynamic_values_equal(elem, needle))
                    .map(|p: usize| p as i64)
                    .unwrap_or(-1),
                _ => -1,
            };
            Ok(serde_json::Value::from(idx_val))
        }
        EXPR_FN_GET => {
            let Some(container) = args.first() else {
                return Ok(serde_json::Value::Null);
            };
            let key_val: serde_json::Value =
                args.get(1).cloned().unwrap_or(serde_json::Value::Null);
            let res: serde_json::Value = index_dynamic_value(container, &key_val);
            if res.is_null()
                && let Some(fallback) = args.get(2)
            {
                return Ok(fallback.clone());
            }
            Ok(res)
        }
        EXPR_FN_KEYS => {
            let keys: Vec<serde_json::Value> = match args.first() {
                Some(serde_json::Value::Object(map)) => map
                    .keys()
                    .map(|k: &String| serde_json::Value::String(k.clone()))
                    .collect(),
                _ => Vec::new(),
            };
            Ok(serde_json::Value::Array(keys))
        }
        EXPR_FN_VALUES => {
            let vals: Vec<serde_json::Value> = match args.first() {
                Some(serde_json::Value::Object(map)) => map.values().cloned().collect(),
                Some(serde_json::Value::Array(arr)) => arr.clone(),
                _ => Vec::new(),
            };
            Ok(serde_json::Value::Array(vals))
        }
        EXPR_FN_CONCAT => {
            let mut out: Vec<serde_json::Value> = Vec::new();
            for arg in args.iter() {
                match arg {
                    serde_json::Value::Array(arr) => out.extend(arr.iter().cloned()),
                    other => out.push(other.clone()),
                }
            }
            Ok(serde_json::Value::Array(out))
        }
        EXPR_FN_REVERSE => match args.first() {
            Some(serde_json::Value::Array(arr)) => {
                let mut cloned: Vec<serde_json::Value> = arr.clone();
                cloned.reverse();
                Ok(serde_json::Value::Array(cloned))
            }
            Some(serde_json::Value::String(s)) => {
                Ok(serde_json::Value::String(s.chars().rev().collect()))
            }
            _ => Ok(serde_json::Value::Null),
        },
        EXPR_FN_COALESCE => {
            for arg in args.iter() {
                if !arg.is_null() {
                    return Ok(arg.clone());
                }
            }
            Ok(serde_json::Value::Null)
        }
        EXPR_FN_TYPEOF => {
            let kind: &str = match args.first() {
                None | Some(serde_json::Value::Null) => "null",
                Some(serde_json::Value::Bool(_)) => "boolean",
                Some(serde_json::Value::Number(_)) => "number",
                Some(serde_json::Value::String(_)) => "string",
                Some(serde_json::Value::Array(_)) => "array",
                Some(serde_json::Value::Object(_)) => "object",
            };
            Ok(serde_json::Value::String(kind.to_string()))
        }
        EXPR_FN_JSON_STRINGIFY => {
            let raw: String = args
                .first()
                .and_then(|v: &serde_json::Value| serde_json::to_string(v).ok())
                .unwrap_or_default();
            Ok(serde_json::Value::String(raw))
        }
        EXPR_FN_JSON_PARSE => {
            let raw: String = args.first().map(format_dynamic_value).unwrap_or_default();
            let parsed: serde_json::Value =
                from_str::<serde_json::Value>(raw.trim()).unwrap_or(serde_json::Value::Null);
            Ok(parsed)
        }
        EXPR_FN_PLUCK => {
            let field: String = args.get(1).map(format_dynamic_value).unwrap_or_default();
            let vals: Vec<serde_json::Value> = match args.first() {
                Some(serde_json::Value::Array(arr)) => arr
                    .iter()
                    .map(|elem: &serde_json::Value| {
                        elem.get(&field).cloned().unwrap_or(serde_json::Value::Null)
                    })
                    .collect(),
                _ => Vec::new(),
            };
            Ok(serde_json::Value::Array(vals))
        }
        EXPR_FN_COUNT_WHERE => {
            let field: String = args.get(1).map(format_dynamic_value).unwrap_or_default();
            let target: Option<&serde_json::Value> = args.get(2);
            let count: usize = match args.first() {
                Some(serde_json::Value::Array(arr)) => arr
                    .iter()
                    .filter(
                        |elem: &&serde_json::Value| match (elem.get(&field), target) {
                            (Some(v), Some(t)) => dynamic_values_equal(v, t),
                            (Some(v), None) => value_is_truthy(v),
                            _ => false,
                        },
                    )
                    .count(),
                _ => 0,
            };
            Ok(serde_json::Value::from(count as u64))
        }
        EXPR_FN_FILTER_EQ => {
            let field: String = args.get(1).map(format_dynamic_value).unwrap_or_default();
            let target: serde_json::Value = args
                .get(2)
                .cloned()
                .unwrap_or(serde_json::Value::Bool(true));
            let out: Vec<serde_json::Value> = match args.first() {
                Some(serde_json::Value::Array(arr)) => arr
                    .iter()
                    .filter(|elem: &&serde_json::Value| {
                        elem.get(&field)
                            .is_some_and(|v: &serde_json::Value| dynamic_values_equal(v, &target))
                    })
                    .cloned()
                    .collect(),
                _ => Vec::new(),
            };
            Ok(serde_json::Value::Array(out))
        }
        _ => Err(format!("{ERR_DYNAMIC_EXPR_UNKNOWN_FN}: {name}")),
    }
}

/// Indexes a JSON array, object, or string by numeric index or string key.
///
/// # Arguments
///
/// - `&serde_json::Value` - Container value.
/// - `&serde_json::Value` - Index or property key.
///
/// # Returns
///
/// - `serde_json::Value` - Indexed element or `Null` when out of bounds/missing.
#[must_use]
pub(crate) fn index_dynamic_value(
    container: &serde_json::Value,
    key: &serde_json::Value,
) -> serde_json::Value {
    match container {
        serde_json::Value::Array(arr) => {
            let idx_f: f64 = dynamic_value_to_f64(key);
            if idx_f.is_finite() && idx_f >= 0.0 {
                arr.get(idx_f as usize)
                    .cloned()
                    .unwrap_or(serde_json::Value::Null)
            } else {
                serde_json::Value::Null
            }
        }
        serde_json::Value::Object(map) => {
            let k: String = format_dynamic_value(key);
            map.get(&k).cloned().unwrap_or(serde_json::Value::Null)
        }
        serde_json::Value::String(s) => {
            let idx_f: f64 = dynamic_value_to_f64(key);
            if idx_f.is_finite() && idx_f >= 0.0 {
                s.chars()
                    .nth(idx_f as usize)
                    .map(|c: char| serde_json::Value::String(c.to_string()))
                    .unwrap_or(serde_json::Value::Null)
            } else {
                serde_json::Value::Null
            }
        }
        _ => serde_json::Value::Null,
    }
}

/// Tokenizes a sandboxed dynamic expression string into a flat vector of [`DynamicExprToken`].
///
/// # Arguments
///
/// - `&str` - Raw expression string.
///
/// # Returns
///
/// - `Result<Vec<DynamicExprToken>, String>` - Token stream or lexical error.
fn tokenize_dynamic_expr(input: &str) -> Result<Vec<DynamicExprToken>, String> {
    let chars: Vec<char> = input.chars().collect();
    let len: usize = chars.len();
    let mut idx: usize = 0;
    let mut tokens: Vec<DynamicExprToken> = Vec::new();
    while idx < len {
        let ch: char = chars[idx];
        if ch.is_whitespace() {
            idx += 1;
            continue;
        }
        if ch == '{' && idx + 1 < len && chars[idx + 1] == '{' {
            idx += 2;
            let start: usize = idx;
            while idx + 1 < len && !(chars[idx] == '}' && chars[idx + 1] == '}') {
                idx += 1;
            }
            if idx + 1 >= len {
                return Err(ERR_DYNAMIC_EXPR_SYNTAX.to_string());
            }
            let path: String = chars[start..idx]
                .iter()
                .collect::<String>()
                .trim()
                .to_string();
            idx += 2;
            tokens.push(DynamicExprToken::Ident(path));
            continue;
        }
        if ch == '"' || ch == '\'' {
            let quote: char = ch;
            idx += 1;
            let mut buf: String = String::new();
            let mut closed: bool = false;
            while idx < len {
                let c: char = chars[idx];
                if c == '\\' && idx + 1 < len {
                    let next: char = chars[idx + 1];
                    match next {
                        'n' => buf.push('\n'),
                        't' => buf.push('\t'),
                        'r' => buf.push('\r'),
                        _ => buf.push(next),
                    }
                    idx += 2;
                } else if c == quote {
                    idx += 1;
                    closed = true;
                    break;
                } else {
                    buf.push(c);
                    idx += 1;
                }
            }
            if !closed {
                return Err(ERR_DYNAMIC_EXPR_SYNTAX.to_string());
            }
            tokens.push(DynamicExprToken::String(buf));
            continue;
        }
        if ch.is_ascii_digit() || (ch == '.' && idx + 1 < len && chars[idx + 1].is_ascii_digit()) {
            let start: usize = idx;
            let mut seen_dot: bool = false;
            while idx < len {
                let c: char = chars[idx];
                if c.is_ascii_digit() {
                    idx += 1;
                } else if c == '.' && !seen_dot {
                    seen_dot = true;
                    idx += 1;
                } else {
                    break;
                }
            }
            let raw_num: String = chars[start..idx].iter().collect();
            let parsed: f64 = raw_num
                .parse::<f64>()
                .map_err(|_: ParseFloatError| ERR_DYNAMIC_EXPR_SYNTAX.to_string())?;
            tokens.push(DynamicExprToken::Number(parsed));
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' || ch == '$' {
            let start: usize = idx;
            while idx < len
                && (chars[idx].is_ascii_alphanumeric()
                    || chars[idx] == '_'
                    || chars[idx] == '$'
                    || chars[idx] == '.'
                    || chars[idx] == '-')
            {
                if chars[idx] == '-' {
                    break;
                }
                idx += 1;
            }
            let ident: String = chars[start..idx].iter().collect();
            match ident.as_str() {
                EXPR_KW_TRUE => tokens.push(DynamicExprToken::Bool(true)),
                EXPR_KW_FALSE => tokens.push(DynamicExprToken::Bool(false)),
                EXPR_KW_NULL => tokens.push(DynamicExprToken::Null),
                _ => tokens.push(DynamicExprToken::Ident(ident)),
            }
            continue;
        }
        let next_ch: Option<char> = chars.get(idx + 1).copied();
        match (ch, next_ch) {
            ('=', Some('=')) => {
                tokens.push(DynamicExprToken::EqEq);
                idx += 2;
            }
            ('!', Some('=')) => {
                tokens.push(DynamicExprToken::BangEq);
                idx += 2;
            }
            ('<', Some('=')) => {
                tokens.push(DynamicExprToken::LtEq);
                idx += 2;
            }
            ('>', Some('=')) => {
                tokens.push(DynamicExprToken::GtEq);
                idx += 2;
            }
            ('&', Some('&')) => {
                tokens.push(DynamicExprToken::AndAnd);
                idx += 2;
            }
            ('|', Some('|')) => {
                tokens.push(DynamicExprToken::OrOr);
                idx += 2;
            }
            ('(', _) => {
                tokens.push(DynamicExprToken::LParen);
                idx += 1;
            }
            (')', _) => {
                tokens.push(DynamicExprToken::RParen);
                idx += 1;
            }
            (',', _) => {
                tokens.push(DynamicExprToken::Comma);
                idx += 1;
            }
            ('+', _) => {
                tokens.push(DynamicExprToken::Plus);
                idx += 1;
            }
            ('-', _) => {
                tokens.push(DynamicExprToken::Minus);
                idx += 1;
            }
            ('*', _) => {
                tokens.push(DynamicExprToken::Star);
                idx += 1;
            }
            ('/', _) => {
                tokens.push(DynamicExprToken::Slash);
                idx += 1;
            }
            ('%', _) => {
                tokens.push(DynamicExprToken::Percent);
                idx += 1;
            }
            ('<', _) => {
                tokens.push(DynamicExprToken::Lt);
                idx += 1;
            }
            ('>', _) => {
                tokens.push(DynamicExprToken::Gt);
                idx += 1;
            }
            ('!', _) => {
                tokens.push(DynamicExprToken::Bang);
                idx += 1;
            }
            ('?', _) => {
                tokens.push(DynamicExprToken::Question);
                idx += 1;
            }
            (':', _) => {
                tokens.push(DynamicExprToken::Colon);
                idx += 1;
            }
            ('[', _) => {
                tokens.push(DynamicExprToken::LBracket);
                idx += 1;
            }
            (']', _) => {
                tokens.push(DynamicExprToken::RBracket);
                idx += 1;
            }
            ('.', _) => {
                tokens.push(DynamicExprToken::Dot);
                idx += 1;
            }
            _ => return Err(ERR_DYNAMIC_EXPR_SYNTAX.to_string()),
        }
    }
    Ok(tokens)
}

/// Evaluates a safe sandboxed expression supporting arithmetic (`+ - * / %`), parentheses, comparisons (`== != < <= > >=`), boolean logic (`&& || !`), string concatenation, `{{state.key}}` lookup, `len(...)`, and `round(...)`.
///
/// # Arguments
///
/// - `&str` - Expression source string.
/// - `&BTreeMap<String, serde_json::Value>` - Reactive state map consulted during variable lookups.
///
/// # Returns
///
/// - `Result<serde_json::Value, String>` - Evaluated value or human-readable syntax/runtime error.
pub(crate) fn evaluate_dynamic_expr(
    expr: &str,
    state: &BTreeMap<String, serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let trimmed: &str = expr.trim();
    if trimmed.is_empty() {
        return Ok(serde_json::Value::Null);
    }
    let tokens: Vec<DynamicExprToken> = tokenize_dynamic_expr(trimmed)?;
    if tokens.is_empty() {
        return Ok(serde_json::Value::Null);
    }
    let mut parser: DynamicExprParser<'_> = DynamicExprParser {
        tokens: &tokens,
        pos: 0,
        state,
        depth: 0,
    };
    let value: serde_json::Value = parser.parse_ternary()?;
    if !parser.is_eof() {
        return Err(ERR_DYNAMIC_EXPR_SYNTAX.to_string());
    }
    Ok(value)
}

/// Searches an [`EuvDynamicNode`] subtree for the first `WebView` node requesting `auto_open_sheet == true`.
///
/// # Arguments
///
/// - `&EuvDynamicNode` - Root node to inspect.
/// - `&BTreeMap<String, serde_json::Value>` - Initial app state for interpolating templated URLs and titles.
///
/// # Returns
///
/// - `Option<(String, String)>` - `(url, title)` pair when an auto-opening WebView is found.
fn find_auto_open_webview_in_node(
    node: &EuvDynamicNode,
    state: &BTreeMap<String, serde_json::Value>,
) -> Option<(String, String)> {
    match node {
        EuvDynamicNode::WebView {
            title,
            url,
            auto_open_sheet,
            ..
        } if *auto_open_sheet => {
            let resolved_url: String = interpolate_dynamic_template(url, state);
            if is_valid_dynamic_webview_url(&resolved_url) {
                let resolved_title: String = interpolate_dynamic_template(title, state);
                let final_title: String = if resolved_title.trim().is_empty() {
                    DEFAULT_DYNAMIC_WEBVIEW_TITLE.to_string()
                } else {
                    resolved_title
                };
                return Some((resolved_url, final_title));
            }
            None
        }
        EuvDynamicNode::Column { children, .. }
        | EuvDynamicNode::Row { children, .. }
        | EuvDynamicNode::Card { children, .. }
        | EuvDynamicNode::Grid { children, .. }
        | EuvDynamicNode::Scroll { children, .. }
        | EuvDynamicNode::Collapsible { children, .. } => {
            for child in children.iter() {
                if let Some(found) = find_auto_open_webview_in_node(child, state) {
                    return Some(found);
                }
            }
            None
        }
        EuvDynamicNode::Conditional {
            then_nodes,
            else_nodes,
            ..
        } => {
            for child in then_nodes.iter().chain(else_nodes.iter()) {
                if let Some(found) = find_auto_open_webview_in_node(child, state) {
                    return Some(found);
                }
            }
            None
        }
        EuvDynamicNode::Repeat { template, .. } => find_auto_open_webview_in_node(template, state),
        EuvDynamicNode::Tabs { tabs, .. } => {
            for pane in tabs.iter() {
                for child in pane.get_children().iter() {
                    if let Some(found) = find_auto_open_webview_in_node(child, state) {
                        return Some(found);
                    }
                }
            }
            None
        }
        _ => None,
    }
}

/// Returns `(url, title)` when `block` requests immediate native `EuvWebViewSheet` auto-opening on fresh AI mount.
///
/// # Arguments
///
/// - `&DynamicUiBlock` - Freshly mounted dynamic UI block.
///
/// # Returns
///
/// - `Option<(String, String)>` - Validated `(url, title)` pair to open immediately, or `None`.
#[must_use]
pub(crate) fn find_auto_open_webview(block: &DynamicUiBlock) -> Option<(String, String)> {
    match block {
        DynamicUiBlock::WebViewSurface {
            title,
            url,
            auto_open_sheet,
            ..
        } if *auto_open_sheet && is_valid_dynamic_webview_url(url) => {
            let final_title: String = if title.trim().is_empty() {
                DEFAULT_DYNAMIC_WEBVIEW_TITLE.to_string()
            } else {
                title.clone()
            };
            Some((url.clone(), final_title))
        }
        DynamicUiBlock::LiveEuvApp {
            initial_state,
            root,
            ..
        } => find_auto_open_webview_in_node(root, initial_state),
        _ => None,
    }
}

/// Parses and normalizes a JSON array of [`DynamicLogicOp`] objects emitted by an LLM tool call.
///
/// # Arguments
///
/// - `&serde_json::Value` - JSON array (or stringified JSON array) of logic operation objects.
///
/// # Returns
///
/// - `Result<Vec<DynamicLogicOp>, String>` - Validated logic operations bounded by [`MAX_DYNAMIC_LOGIC_OPS`].
#[cfg(test)]
pub(crate) fn parse_dynamic_logic_ops_json(
    raw_ops: &serde_json::Value,
) -> Result<Vec<DynamicLogicOp>, String> {
    let mut normalized: serde_json::Value = if let Some(s) = raw_ops.as_str() {
        from_str::<serde_json::Value>(strip_dynamic_ui_json_fence(s))
            .map_err(|err: Error| format!("{ERR_INVALID_DYNAMIC_UI_PAYLOAD}: {err}"))?
    } else {
        raw_ops.clone()
    };
    if let serde_json::Value::Array(ref mut list) = normalized {
        for item in list.iter_mut() {
            normalize_dynamic_logic_op_json(item);
        }
    } else {
        return Err(ERR_INVALID_DYNAMIC_UI_PAYLOAD.to_string());
    }
    let ops: Vec<DynamicLogicOp> = serde_json::from_value::<Vec<DynamicLogicOp>>(normalized)
        .map_err(|err: Error| format!("{ERR_INVALID_DYNAMIC_UI_PAYLOAD}: {err}"))?;
    let mut total: usize = 0;
    count_dynamic_logic_ops(&ops, &mut total)?;
    Ok(ops)
}

/// Updates a nested dotted or indexed state path (for example `user.profile.score` or `items.0.done`) in place.
///
/// # Arguments
///
/// - `&mut BTreeMap<String, serde_json::Value>` - Mutable reactive state map.
/// - `&str` - Dotted path (optionally prefixed with `state.`).
/// - `serde_json::Value` - Value to write at the resolved path.
pub(crate) fn set_dynamic_state_path(
    state: &mut BTreeMap<String, serde_json::Value>,
    raw_path: &str,
    value: serde_json::Value,
) {
    let clean: &str = raw_path
        .trim()
        .strip_prefix(STATE_PREFIX)
        .unwrap_or(raw_path.trim());
    let segments: Vec<&str> = clean.split('.').filter(|s: &&str| !s.is_empty()).collect();
    let Some((first, rest)) = segments.split_first() else {
        return;
    };
    if rest.is_empty() {
        let _: Option<serde_json::Value> = state.insert((*first).to_string(), value);
        return;
    }
    let root_entry: &mut serde_json::Value = state
        .entry((*first).to_string())
        .or_insert_with(|| serde_json::Value::Object(Map::new()));
    let mut cursor: &mut serde_json::Value = root_entry;
    for (idx, seg) in rest.iter().enumerate() {
        let is_last: bool = idx + 1 == rest.len();
        if let Ok(arr_idx) = seg.parse::<usize>()
            && let serde_json::Value::Array(arr) = cursor
        {
            if arr_idx >= arr.len() {
                if arr_idx >= 1024 {
                    return;
                }
                arr.resize(arr_idx + 1, serde_json::Value::Null);
            }
            if is_last {
                arr[arr_idx] = value;
                return;
            }
            if !arr[arr_idx].is_object() && !arr[arr_idx].is_array() {
                arr[arr_idx] = serde_json::Value::Object(Map::new());
            }
            cursor = &mut arr[arr_idx];
            continue;
        }
        if !cursor.is_object() {
            *cursor = serde_json::Value::Object(Map::new());
        }
        if let serde_json::Value::Object(map) = cursor {
            if is_last {
                let _: Option<serde_json::Value> = map.insert((*seg).to_string(), value);
                return;
            }
            let next_is_index: bool = rest
                .get(idx + 1)
                .is_some_and(|n: &&str| n.parse::<usize>().is_ok());
            cursor = map.entry((*seg).to_string()).or_insert_with(|| {
                if next_is_index {
                    serde_json::Value::Array(Vec::new())
                } else {
                    serde_json::Value::Object(Map::new())
                }
            });
        }
    }
}

/// Evaluates a string/template/expression into a JSON [`serde_json::Value`] against `state`.
///
/// # Arguments
///
/// - `&str` - Raw JSON literal, `{{...}}` template, or sandboxed expression.
/// - `&BTreeMap<String, serde_json::Value>` - Active state map.
///
/// # Returns
///
/// - `serde_json::Value` - Evaluated JSON value.
#[must_use]
pub(crate) fn eval_dynamic_value_expr_with_state(
    raw_expr: &str,
    state: &BTreeMap<String, serde_json::Value>,
) -> serde_json::Value {
    let trimmed: &str = raw_expr.trim();
    if trimmed.is_empty() {
        return serde_json::Value::Null;
    }
    if trimmed.contains(TEMPLATE_OPEN) {
        let expanded: String = interpolate_dynamic_template(trimmed, state);
        if let Ok(parsed) = from_str::<serde_json::Value>(expanded.trim()) {
            return parsed;
        }
        if let Ok(val) = evaluate_dynamic_expr(trimmed, state) {
            return val;
        }
        return serde_json::Value::String(expanded);
    }
    if let Ok(parsed) = from_str::<serde_json::Value>(trimmed) {
        return parsed;
    }
    evaluate_dynamic_expr(trimmed, state)
        .unwrap_or_else(|_: String| serde_json::Value::String(trimmed.to_string()))
}

/// Resolves a template or expression into a display string against `state`.
///
/// # Arguments
///
/// - `&str` - Raw template or expression string.
/// - `&BTreeMap<String, serde_json::Value>` - Active state map.
///
/// # Returns
///
/// - `String` - Resolved display string.
#[must_use]
pub(crate) fn resolve_dynamic_string_expr_with_state(
    raw_expr: &str,
    state: &BTreeMap<String, serde_json::Value>,
) -> String {
    let trimmed: &str = raw_expr.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.contains(TEMPLATE_OPEN) {
        return interpolate_dynamic_template(trimmed, state);
    }
    match evaluate_dynamic_expr(trimmed, state) {
        Ok(val) if !val.is_null() => format_dynamic_value(&val),
        _ => trimmed.to_string(),
    }
}

/// Evaluates an expression into a zero-based array index when finite and non-negative.
///
/// # Arguments
///
/// - `&str` - Index expression or template.
/// - `&BTreeMap<String, serde_json::Value>` - Active state map.
///
/// # Returns
///
/// - `Option<usize>` - Valid zero-based index.
#[must_use]
fn eval_dynamic_index_with_state(
    raw_expr: &str,
    state: &BTreeMap<String, serde_json::Value>,
) -> Option<usize> {
    let val: serde_json::Value = eval_dynamic_value_expr_with_state(raw_expr, state);
    let num: f64 = dynamic_value_to_f64(&val);
    if num.is_finite() && num >= 0.0 {
        Some(num as usize)
    } else {
        None
    }
}

/// Borrows `state` directly when `locals` is empty, otherwise overlays `locals` on a cloned map.
///
/// # Arguments
///
/// - `&'a BTreeMap<String, serde_json::Value>` - Base reactive state map.
/// - `&BTreeMap<String, serde_json::Value>` - Optional scoped local variables (`item`, `index`, `event`).
///
/// # Returns
///
/// - `Cow<'a, BTreeMap<String, serde_json::Value>>` - Zero-clone borrowed map when `locals` is empty.
#[must_use]
pub(crate) fn borrow_or_merge_dynamic_state<'a>(
    state: &'a BTreeMap<String, serde_json::Value>,
    locals: &BTreeMap<String, serde_json::Value>,
) -> Cow<'a, BTreeMap<String, serde_json::Value>> {
    if locals.is_empty() {
        Cow::Borrowed(state)
    } else {
        let mut merged: BTreeMap<String, serde_json::Value> = state.clone();
        for (k, v) in locals.iter() {
            let _: Option<serde_json::Value> = merged.insert(k.clone(), v.clone());
        }
        Cow::Owned(merged)
    }
}

/// Executes a pure sandboxed [`DynamicLogicOp`] pipeline headlessly with strict step and recursion budgets.
///
/// # Arguments
///
/// - `&[DynamicLogicOp]` - Ordered logic operations to execute.
/// - `&BTreeMap<String, serde_json::Value>` - Starting reactive state map.
/// - `&BTreeMap<String, Vec<DynamicLogicOp>>` - Named subroutine handlers callable via `CallHandler`.
/// - `&BTreeMap<String, serde_json::Value>` - Initial state snapshot used by `ResetState`.
/// - `&BTreeMap<String, serde_json::Value>` - Scoped local bindings (`event`, `$event`, `item`, `index`).
/// - `&str` - Owning `app_id` attached to any emitted [`DynamicUiEventRecord`].
///
/// # Returns
///
/// - `DynamicLogicExecutionReport` - Final state, emitted events, toasts, step count, return value, and optional error.
#[must_use]
pub(crate) fn execute_dynamic_logic_pipeline(
    ops: &[DynamicLogicOp],
    start_state: &BTreeMap<String, serde_json::Value>,
    handlers: &BTreeMap<String, Vec<DynamicLogicOp>>,
    initial_state: &BTreeMap<String, serde_json::Value>,
    locals: &BTreeMap<String, serde_json::Value>,
    app_id: &str,
) -> DynamicLogicExecutionReport {
    let mut state: BTreeMap<String, serde_json::Value> = start_state.clone();
    let mut report: DynamicLogicExecutionReport = DynamicLogicExecutionReport::default();
    let mut steps: usize = 0;
    let err: Option<String> = execute_dynamic_logic_slice(
        ops,
        &mut state,
        (handlers, initial_state, locals, app_id),
        0,
        &mut steps,
        &mut report,
    )
    .err();
    report.set_state(state);
    report.set_steps_executed(steps);
    report.set_error(err);
    report
}

/// Internal recursive bounded executor for [`execute_dynamic_logic_pipeline`].
fn execute_dynamic_logic_slice(
    ops: &[DynamicLogicOp],
    state: &mut BTreeMap<String, serde_json::Value>,
    context: DynamicLogicExecutionContext<'_>,
    depth: usize,
    steps: &mut usize,
    report: &mut DynamicLogicExecutionReport,
) -> Result<(), String> {
    let (handlers, initial_state, locals, app_id): DynamicLogicExecutionContext<'_> = context;
    if depth > 12 {
        return Err(ERR_DYNAMIC_EXPR_DEPTH.to_string());
    }
    for op in ops.iter() {
        *steps += 1;
        if *steps > MAX_DYNAMIC_LOGIC_STEPS {
            return Err(ERR_DYNAMIC_LOGIC_STEP_LIMIT.to_string());
        }
        let eval_map: Cow<'_, BTreeMap<String, serde_json::Value>> =
            borrow_or_merge_dynamic_state(state, locals);
        match op {
            DynamicLogicOp::SetState { key, value } => {
                let resolved: serde_json::Value = match value {
                    serde_json::Value::String(raw) if raw.contains(TEMPLATE_OPEN) => {
                        serde_json::Value::String(interpolate_dynamic_template(raw, &eval_map))
                    }
                    other => other.clone(),
                };
                let _: Option<serde_json::Value> = state.insert(key.clone(), resolved);
            }
            DynamicLogicOp::ToggleState { key } => {
                let next_flag: bool = !state.get(key).is_some_and(value_is_truthy);
                let _: Option<serde_json::Value> =
                    state.insert(key.clone(), serde_json::Value::Bool(next_flag));
            }
            DynamicLogicOp::Increment { key, delta } => {
                let cur: f64 = state.get(key).map(dynamic_value_to_f64).unwrap_or(0.0);
                let _: Option<serde_json::Value> =
                    state.insert(key.clone(), dynamic_f64_to_json(cur + *delta));
            }
            DynamicLogicOp::EvalExpr { target_key, expr } => {
                let result: serde_json::Value = evaluate_dynamic_expr(expr, &eval_map)?;
                let _: Option<serde_json::Value> = state.insert(target_key.clone(), result);
            }
            DynamicLogicOp::SetPath { path, value_expr } => {
                let resolved: serde_json::Value =
                    eval_dynamic_value_expr_with_state(value_expr, &eval_map);
                set_dynamic_state_path(state, path, resolved);
            }
            DynamicLogicOp::If {
                condition_expr,
                then_ops,
                else_ops,
            } => {
                let cond_ok: bool = evaluate_dynamic_expr(condition_expr, &eval_map)
                    .map(|val: serde_json::Value| value_is_truthy(&val))
                    .unwrap_or(false);
                drop(eval_map);
                let branch: &[DynamicLogicOp] = if cond_ok { then_ops } else { else_ops };
                execute_dynamic_logic_slice(
                    branch,
                    state,
                    (handlers, initial_state, locals, app_id),
                    depth + 1,
                    steps,
                    report,
                )?;
            }
            DynamicLogicOp::ForEach {
                items_expr,
                item_var,
                index_var,
                ops: body_ops,
            } => {
                let items_val: serde_json::Value =
                    eval_dynamic_value_expr_with_state(items_expr, &eval_map);
                drop(eval_map);
                let arr: Vec<serde_json::Value> = match items_val {
                    serde_json::Value::Array(list) => list,
                    _ => Vec::new(),
                };
                let iv: &str = if item_var.trim().is_empty() {
                    DEFAULT_REPEAT_ITEM_VAR
                } else {
                    item_var.trim()
                };
                let idxv: &str = if index_var.trim().is_empty() {
                    DEFAULT_REPEAT_INDEX_VAR
                } else {
                    index_var.trim()
                };
                for (idx, item) in arr.into_iter().enumerate() {
                    let mut child_locals: BTreeMap<String, serde_json::Value> = locals.clone();
                    let _: Option<serde_json::Value> = child_locals.insert(iv.to_string(), item);
                    let _: Option<serde_json::Value> =
                        child_locals.insert(idxv.to_string(), serde_json::Value::from(idx as u64));
                    execute_dynamic_logic_slice(
                        body_ops,
                        state,
                        (handlers, initial_state, &child_locals, app_id),
                        depth + 1,
                        steps,
                        report,
                    )?;
                }
            }
            DynamicLogicOp::While {
                condition_expr,
                max_iterations,
                ops: body_ops,
            } => {
                drop(eval_map);
                let cap: usize = (*max_iterations).clamp(1, MAX_DYNAMIC_LOGIC_STEPS);
                for _ in 0..cap {
                    let cond_ok: bool = {
                        let loop_map: Cow<'_, BTreeMap<String, serde_json::Value>> =
                            borrow_or_merge_dynamic_state(state, locals);
                        evaluate_dynamic_expr(condition_expr, &loop_map)
                            .map(|val: serde_json::Value| value_is_truthy(&val))
                            .unwrap_or(false)
                    };
                    if !cond_ok {
                        break;
                    }
                    execute_dynamic_logic_slice(
                        body_ops,
                        state,
                        (handlers, initial_state, locals, app_id),
                        depth + 1,
                        steps,
                        report,
                    )?;
                }
            }
            DynamicLogicOp::FilterItems {
                source_key,
                target_key,
                item_var,
                predicate_expr,
            } => {
                let items: Vec<serde_json::Value> =
                    lookup_dynamic_state_path(source_key, &eval_map)
                        .and_then(|v: &serde_json::Value| v.as_array())
                        .cloned()
                        .unwrap_or_default();
                drop(eval_map);
                let iv: &str = if item_var.trim().is_empty() {
                    DEFAULT_REPEAT_ITEM_VAR
                } else {
                    item_var.trim()
                };
                let mut filtered: Vec<serde_json::Value> = Vec::new();
                for (idx, item) in items.into_iter().enumerate() {
                    *steps += 1;
                    if *steps > MAX_DYNAMIC_LOGIC_STEPS {
                        return Err(ERR_DYNAMIC_LOGIC_STEP_LIMIT.to_string());
                    }
                    let mut item_locals: BTreeMap<String, serde_json::Value> = locals.clone();
                    let _: Option<serde_json::Value> =
                        item_locals.insert(iv.to_string(), item.clone());
                    let _: Option<serde_json::Value> = item_locals.insert(
                        DEFAULT_REPEAT_INDEX_VAR.to_string(),
                        serde_json::Value::from(idx as u64),
                    );
                    let pred_map: Cow<'_, BTreeMap<String, serde_json::Value>> =
                        borrow_or_merge_dynamic_state(state, &item_locals);
                    if evaluate_dynamic_expr(predicate_expr, &pred_map)
                        .map(|v: serde_json::Value| value_is_truthy(&v))
                        .unwrap_or(false)
                    {
                        filtered.push(item);
                    }
                }
                let _: Option<serde_json::Value> =
                    state.insert(target_key.clone(), serde_json::Value::Array(filtered));
            }
            DynamicLogicOp::MapItems {
                source_key,
                target_key,
                item_var,
                index_var,
                value_expr,
            } => {
                let items: Vec<serde_json::Value> =
                    lookup_dynamic_state_path(source_key, &eval_map)
                        .and_then(|v: &serde_json::Value| v.as_array())
                        .cloned()
                        .unwrap_or_default();
                drop(eval_map);
                let iv: &str = if item_var.trim().is_empty() {
                    DEFAULT_REPEAT_ITEM_VAR
                } else {
                    item_var.trim()
                };
                let idxv: &str = if index_var.trim().is_empty() {
                    DEFAULT_REPEAT_INDEX_VAR
                } else {
                    index_var.trim()
                };
                let mut mapped: Vec<serde_json::Value> = Vec::with_capacity(items.len());
                for (idx, item) in items.into_iter().enumerate() {
                    *steps += 1;
                    if *steps > MAX_DYNAMIC_LOGIC_STEPS {
                        return Err(ERR_DYNAMIC_LOGIC_STEP_LIMIT.to_string());
                    }
                    let mut item_locals: BTreeMap<String, serde_json::Value> = locals.clone();
                    let _: Option<serde_json::Value> = item_locals.insert(iv.to_string(), item);
                    let _: Option<serde_json::Value> =
                        item_locals.insert(idxv.to_string(), serde_json::Value::from(idx as u64));
                    let map_env: Cow<'_, BTreeMap<String, serde_json::Value>> =
                        borrow_or_merge_dynamic_state(state, &item_locals);
                    mapped.push(eval_dynamic_value_expr_with_state(value_expr, &map_env));
                }
                let _: Option<serde_json::Value> =
                    state.insert(target_key.clone(), serde_json::Value::Array(mapped));
            }
            DynamicLogicOp::SortItems {
                key,
                by_field,
                descending,
            } => {
                drop(eval_map);
                if let Some(serde_json::Value::Array(arr)) = state.get_mut(key) {
                    let field_trimmed: &str = by_field.trim();
                    arr.sort_by(|a: &serde_json::Value, b: &serde_json::Value| {
                        let va: &serde_json::Value = if field_trimmed.is_empty() {
                            a
                        } else {
                            a.get(field_trimmed).unwrap_or(&serde_json::Value::Null)
                        };
                        let vb: &serde_json::Value = if field_trimmed.is_empty() {
                            b
                        } else {
                            b.get(field_trimmed).unwrap_or(&serde_json::Value::Null)
                        };
                        let ord: i8 = dynamic_value_cmp(va, vb);
                        let std_ord: Ordering = if ord < 0 {
                            Ordering::Less
                        } else if ord > 0 {
                            Ordering::Greater
                        } else {
                            Ordering::Equal
                        };
                        if *descending {
                            std_ord.reverse()
                        } else {
                            std_ord
                        }
                    });
                }
            }
            DynamicLogicOp::AppendItem { key, value_expr } => {
                let item_val: serde_json::Value =
                    eval_dynamic_value_expr_with_state(value_expr, &eval_map);
                drop(eval_map);
                let entry: &mut serde_json::Value = state
                    .entry(key.clone())
                    .or_insert_with(|| serde_json::Value::Array(Vec::new()));
                if let serde_json::Value::Array(arr) = entry {
                    arr.push(item_val);
                } else {
                    *entry = serde_json::Value::Array(vec![item_val]);
                }
            }
            DynamicLogicOp::RemoveItem { key, index_expr } => {
                let idx_opt: Option<usize> = eval_dynamic_index_with_state(index_expr, &eval_map);
                drop(eval_map);
                if let Some(idx) = idx_opt
                    && let Some(serde_json::Value::Array(arr)) = state.get_mut(key)
                    && idx < arr.len()
                {
                    let _: serde_json::Value = arr.remove(idx);
                }
            }
            DynamicLogicOp::UpdateItemField {
                key,
                index_expr,
                field,
                value_expr,
            } => {
                let idx_opt: Option<usize> = eval_dynamic_index_with_state(index_expr, &eval_map);
                let next_val: serde_json::Value =
                    eval_dynamic_value_expr_with_state(value_expr, &eval_map);
                drop(eval_map);
                if let Some(idx) = idx_opt
                    && let Some(serde_json::Value::Array(arr)) = state.get_mut(key)
                    && let Some(serde_json::Value::Object(obj)) = arr.get_mut(idx)
                {
                    let _: Option<serde_json::Value> = obj.insert(field.clone(), next_val);
                }
            }
            DynamicLogicOp::ToggleItemField {
                key,
                index_expr,
                field,
            } => {
                let idx_opt: Option<usize> = eval_dynamic_index_with_state(index_expr, &eval_map);
                drop(eval_map);
                if let Some(idx) = idx_opt
                    && let Some(serde_json::Value::Array(arr)) = state.get_mut(key)
                    && let Some(serde_json::Value::Object(obj)) = arr.get_mut(idx)
                {
                    let next_flag: bool = !obj.get(field).is_some_and(value_is_truthy);
                    let _: Option<serde_json::Value> =
                        obj.insert(field.clone(), serde_json::Value::Bool(next_flag));
                }
            }
            DynamicLogicOp::CallHandler { handler_id, args } => {
                let mut sub_locals: BTreeMap<String, serde_json::Value> = locals.clone();
                for (arg_k, arg_expr) in args.iter() {
                    let arg_val: serde_json::Value =
                        eval_dynamic_value_expr_with_state(arg_expr, &eval_map);
                    let _: Option<serde_json::Value> = sub_locals.insert(arg_k.clone(), arg_val);
                }
                drop(eval_map);
                if let Some(sub_ops) = handlers.get(handler_id) {
                    execute_dynamic_logic_slice(
                        sub_ops,
                        state,
                        (handlers, initial_state, &sub_locals, app_id),
                        depth + 1,
                        steps,
                        report,
                    )?;
                }
            }
            DynamicLogicOp::EmitEvent {
                event_type,
                target_id,
                payload_expr,
            } => {
                let ev_type: String = if event_type.trim().is_empty() {
                    DYNAMIC_EVENT_CUSTOM.to_string()
                } else {
                    resolve_dynamic_string_expr_with_state(event_type, &eval_map)
                };
                let target: String = resolve_dynamic_string_expr_with_state(target_id, &eval_map);
                let payload: serde_json::Value =
                    eval_dynamic_value_expr_with_state(payload_expr, &eval_map);
                drop(eval_map);
                report
                    .get_mut_emitted_events()
                    .push(DynamicUiEventRecord::new(
                        0,
                        app_id.to_string(),
                        ev_type,
                        target,
                        String::new(),
                        payload,
                        0,
                    ));
            }
            DynamicLogicOp::Return { value_expr } => {
                let ret: serde_json::Value =
                    eval_dynamic_value_expr_with_state(value_expr, &eval_map);
                drop(eval_map);
                report.set_result(ret);
            }
            DynamicLogicOp::Toast { message_expr } => {
                let msg: String = resolve_dynamic_string_expr_with_state(message_expr, &eval_map);
                drop(eval_map);
                report.get_mut_toasts().push(msg);
            }
            DynamicLogicOp::ResetState => {
                drop(eval_map);
                *state = initial_state.clone();
            }
            DynamicLogicOp::RunScript { code } => {
                let mut event_map: BTreeMap<String, serde_json::Value> = BTreeMap::new();
                if let Some(serde_json::Value::Object(ev_obj)) = eval_map.get(DYNAMIC_EVENT_VAR) {
                    for (k, v) in ev_obj.iter() {
                        let _: Option<serde_json::Value> = event_map.insert(k.clone(), v.clone());
                    }
                }
                drop(eval_map);
                if let Ok(exec_res) =
                    DynamicScriptVm::execute(code, state, &event_map, (400.0, 280.0))
                {
                    *state = exec_res.get_next_state().clone();
                    if let Some(toast) = exec_res.try_get_toast_message() {
                        report.get_mut_toasts().push(toast.clone());
                    }
                    if let Some(ret) = exec_res.try_get_return_value() {
                        report.set_result(ret.clone());
                    }
                }
            }
            DynamicLogicOp::OpenWebView { .. }
            | DynamicLogicOp::CloseWebView
            | DynamicLogicOp::CopyText { .. }
            | DynamicLogicOp::SendPrompt { .. }
            | DynamicLogicOp::HttpFetch { .. } => {}
        }
    }
    Ok(())
}
