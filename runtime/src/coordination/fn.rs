use super::*;

/// Normalizes a workspace-relative path for territory lease matching (strips leading `./`, collapses separators, trims trailing `/`).
///
/// # Arguments
///
/// - `&str` - Raw path string.
///
/// # Returns
///
/// - `String` - Normalized lease path prefix.
#[must_use]
pub(crate) fn normalize_lease_path(raw: &str) -> String {
    let replaced: String = raw.trim().replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for seg in replaced.split('/') {
        let trimmed: &str = seg.trim();
        if trimmed.is_empty() || trimmed == "." {
            continue;
        }
        parts.push(trimmed);
    }
    parts.join("/")
}

/// Returns `true` when two normalized lease path prefixes overlap (identical, parent, or child directory).
///
/// # Arguments
///
/// - `&str` - First normalized path prefix.
/// - `&str` - Second normalized path prefix.
///
/// # Returns
///
/// - `bool` - `true` when the two paths conflict or nest within one another.
#[must_use]
pub(crate) fn lease_paths_overlap(left: &str, right: &str) -> bool {
    if left.is_empty() || right.is_empty() {
        return false;
    }
    if left == right {
        return true;
    }
    let left_prefix: String = format!("{left}/");
    let right_prefix: String = format!("{right}/");
    left.starts_with(&right_prefix) || right.starts_with(&left_prefix)
}

/// Builds the JSON object helper for coordination tool schemas.
///
/// # Arguments
///
/// - `Vec<(&str, Value)>` - Ordered field entries.
///
/// # Returns
///
/// - `Value` - Constructed JSON object value.
#[cfg(not(target_arch = "wasm32"))]
fn coord_json_obj(entries: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::with_capacity(entries.len());
    for (k, v) in entries.into_iter() {
        let _: Option<Value> = map.insert(k.to_string(), v);
    }
    Value::Object(map)
}

/// Builds a function tool schema object for coordination tools.
///
/// # Arguments
///
/// - `&str` - Tool identifier name.
/// - `&str` - Tool description.
/// - `Vec<(&str, &str, &str)>` - Parameter triples `(name, json_type, description)`.
/// - `&[&str]` - Required parameter names.
///
/// # Returns
///
/// - `Value` - OpenAI-compatible function tool schema.
#[cfg(not(target_arch = "wasm32"))]
fn build_coord_schema(
    name: &str,
    description: &str,
    properties: Vec<(&str, &str, &str)>,
    required: &[&str],
) -> Value {
    let mut prop_entries: Vec<(&str, Value)> = Vec::with_capacity(properties.len());
    for (p_name, p_type, p_desc) in properties.into_iter() {
        prop_entries.push((
            p_name,
            coord_json_obj(vec![
                (JKEY_TYPE, Value::String(p_type.to_string())),
                (JKEY_DESCRIPTION, Value::String(p_desc.to_string())),
            ]),
        ));
    }
    let mut param_entries: Vec<(&str, Value)> = vec![
        (JKEY_TYPE, Value::String(JVAL_OBJECT.to_string())),
        (JKEY_PROPERTIES, coord_json_obj(prop_entries)),
    ];
    if !required.is_empty() {
        let req_arr: Vec<Value> = required
            .iter()
            .map(|r: &&str| Value::String((*r).to_string()))
            .collect();
        param_entries.push((JKEY_REQUIRED, Value::Array(req_arr)));
    }
    coord_json_obj(vec![
        (JKEY_TYPE, Value::String(JVAL_FUNCTION.to_string())),
        (
            JKEY_FUNCTION,
            coord_json_obj(vec![
                (JKEY_NAME, Value::String(name.to_string())),
                (JKEY_DESCRIPTION, Value::String(description.to_string())),
                (JKEY_PARAMETERS, coord_json_obj(param_entries)),
            ]),
        ),
    ])
}

/// Builds schemas for the built-in societal-rule coordination tools (`update_task_charter` and `expand_toolset`).
///
/// # Returns
///
/// - `Vec<Value>` - OpenAI-compatible JSON schemas for coordination tools.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_coordination_tool_schemas() -> Vec<Value> {
    vec![
        build_coord_schema(
            TOOL_UPDATE_TASK_CHARTER,
            TOOL_DESC_UPDATE_TASK_CHARTER,
            vec![
                (CKEY_GOAL, JVAL_STRING, PDESC_CHARTER_GOAL),
                (CKEY_ADD_CONSTRAINT, JVAL_STRING, PDESC_CHARTER_CONSTRAINT),
                (CKEY_MILESTONE_ID, JVAL_STRING, PDESC_CHARTER_MILESTONE_ID),
                (
                    CKEY_MILESTONE_TITLE,
                    JVAL_STRING,
                    PDESC_CHARTER_MILESTONE_TITLE,
                ),
                (
                    CKEY_MILESTONE_STATUS,
                    JVAL_STRING,
                    PDESC_CHARTER_MILESTONE_STATUS,
                ),
                (
                    CKEY_MILESTONE_OWNER,
                    JVAL_STRING,
                    PDESC_CHARTER_MILESTONE_OWNER,
                ),
                (
                    CKEY_MILESTONE_EVIDENCE,
                    JVAL_STRING,
                    PDESC_CHARTER_MILESTONE_EVIDENCE,
                ),
                (CKEY_ADD_DECISION, JVAL_STRING, PDESC_CHARTER_DECISION),
                (CKEY_FACT_KEY, JVAL_STRING, PDESC_CHARTER_FACT_KEY),
                (CKEY_FACT_VALUE, JVAL_STRING, PDESC_CHARTER_FACT_VALUE),
                (CKEY_CURRENT_FOCUS, JVAL_STRING, PDESC_CHARTER_FOCUS),
            ],
            &[],
        ),
        build_coord_schema(
            TOOL_EXPAND_TOOLSET,
            TOOL_DESC_EXPAND_TOOLSET,
            vec![(CKEY_DOMAINS, JVAL_STRING, PDESC_EXPAND_DOMAINS)],
            &[CKEY_DOMAINS],
        ),
    ]
}

/// Classifies a tool function name into its societal division-of-labor [`ToolDomain`].
///
/// # Arguments
///
/// - `&str` - Tool function name.
/// - `&[PluginToolSpec]` - Active plugin tool specifications inspected for MCP bridge metadata.
///
/// # Returns
///
/// - `ToolDomain` - Resolved functional domain.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn classify_tool_domain(tool_name: &str, plugin_tools: &[PluginToolSpec]) -> ToolDomain {
    if matches!(
        tool_name,
        TOOL_UPDATE_TASK_CHARTER
            | TOOL_EXPAND_TOOLSET
            | TOOL_LOAD_SKILL
            | TOOL_RENDER_EUV_UI
            | TOOL_GET_DYNAMIC_UI_STATE
            | TOOL_GET_DYNAMIC_UI_EVENTS
            | TOOL_RUN_DYNAMIC_LOGIC
            | TOOL_CAPTURE_CAMERA_FRAME
            | TOOL_FLIP_CAMERA
            | TOOL_CAPTURE_SCREEN_FRAME
    ) {
        return ToolDomain::Core;
    }
    if WORKSPACE_READ_TOOLS.contains(&tool_name) {
        return ToolDomain::WorkspaceRead;
    }
    if WORKSPACE_WRITE_TOOLS.contains(&tool_name) {
        return ToolDomain::WorkspaceWrite;
    }
    if tool_name == TOOL_RUN_COMMAND {
        return ToolDomain::Shell;
    }
    if tool_name.starts_with(PREFIX_CLIENT_SCHEDULE) {
        return ToolDomain::Schedule;
    }
    if tool_name.starts_with(PREFIX_CLIENT_VOICE) {
        return ToolDomain::Voice;
    }
    if tool_name.starts_with(PREFIX_CLIENT_ANALYTICS) {
        return ToolDomain::Analytics;
    }
    if tool_name.starts_with(PREFIX_A2A) {
        return ToolDomain::A2a;
    }
    if tool_name.starts_with(PREFIX_SUBAGENT) || tool_name.starts_with(PREFIX_SWARM) {
        return ToolDomain::SubAgent;
    }
    if ClientControlAction::is_client_control_tool(tool_name) {
        return ToolDomain::ClientControl;
    }
    if let Some(spec) = plugin_tools
        .iter()
        .find(|item: &&PluginToolSpec| item.get_name() == tool_name)
        && matches!(
            spec.transport_ref(),
            Some(DynamicToolTransport::McpBridge { .. })
        )
    {
        return ToolDomain::Mcp;
    }
    if tool_name.starts_with(MCP_TOOL_PREFIX_DOUBLE)
        || tool_name.starts_with(MCP_TOOL_PREFIX_SINGLE)
    {
        return ToolDomain::Mcp;
    }
    ToolDomain::WorkspaceRead
}

/// Returns whether `role` is authorized to access `domain`.
///
/// # Arguments
///
/// - `AgentCoordinationRole` - Active coordination role.
/// - `ToolDomain` - Candidate tool domain.
///
/// # Returns
///
/// - `bool` - `true` when the role may invoke tools in `domain`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn is_domain_authorized_for_role(
    role: AgentCoordinationRole,
    domain: ToolDomain,
) -> bool {
    if role.is_read_only() {
        return domain.is_read_only_safe();
    }
    true
}

/// Extracts the function name from an OpenAI-format JSON tool schema value.
///
/// # Arguments
///
/// - `&Value` - Tool schema object.
///
/// # Returns
///
/// - `&str` - Tool function name or empty string.
#[cfg(not(target_arch = "wasm32"))]
fn schema_tool_name(schema: &Value) -> &str {
    schema
        .pointer(JPTR_FUNCTION_NAME)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("")
}

/// Estimates prompt tokens consumed by a slice of JSON tool schemas.
///
/// # Arguments
///
/// - `&[Value]` - Tool schema definitions.
///
/// # Returns
///
/// - `u64` - Estimated token footprint of the serialized schemas.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn estimate_tool_schemas_tokens(schemas: &[Value]) -> u64 {
    let mut total_chars: usize = 0;
    for schema in schemas.iter() {
        if let Ok(raw) = to_string(schema) {
            total_chars = total_chars.saturating_add(raw.chars().count());
        }
    }
    if total_chars == 0 {
        0
    } else {
        total_chars.div_ceil(COORD_CHARS_PER_TOKEN) as u64
    }
}

/// Builds a monotonic, thread-stable tool manifest locked deterministically from `(role, plugin_tools)` with `expanded_domains` strictly appended after the immutable sorted base prefix for maximum KV-cache hit rate.
///
/// # Arguments
///
/// - `&[Value]` - Full catalog of OpenAI-compatible tool schemas.
/// - `AgentCoordinationRole` - Active agent role governing read/write authorization.
/// - `&str` - Ignored turn prompt text (retained for API compatibility; never used to mutate or reorder tools).
/// - `&[ToolDomain]` - Extra domains explicitly unlocked via `expand_toolset`, appended monotonically after the base prefix.
/// - `&[PluginToolSpec]` - Active plugin tool specs for MCP bridge classification.
///
/// # Returns
///
/// - `ToolFilterOutcome` - Bit-stable base prefix plus monotonically appended expanded schemas, deferred domains, and saved schema token count.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn filter_tools_for_turn(
    all_tools: &[Value],
    role: AgentCoordinationRole,
    _prompt_and_context: &str,
    expanded_domains: &[ToolDomain],
    plugin_tools: &[PluginToolSpec],
) -> ToolFilterOutcome {
    let mut base_domains: HashSet<ToolDomain> = HashSet::new();
    let _: bool = base_domains.insert(ToolDomain::Core);
    let _: bool = base_domains.insert(ToolDomain::WorkspaceRead);
    match role {
        AgentCoordinationRole::Builder => {
            let _: bool = base_domains.insert(ToolDomain::WorkspaceWrite);
            let _: bool = base_domains.insert(ToolDomain::Shell);
        }
        AgentCoordinationRole::Coordinator => {
            let _: bool = base_domains.insert(ToolDomain::WorkspaceWrite);
            let _: bool = base_domains.insert(ToolDomain::Shell);
            let _: bool = base_domains.insert(ToolDomain::SubAgent);
            let _: bool = base_domains.insert(ToolDomain::A2a);
        }
        AgentCoordinationRole::Researcher
        | AgentCoordinationRole::Reviewer
        | AgentCoordinationRole::PlanReadOnly => {}
    }
    base_domains.retain(|dom: &ToolDomain| is_domain_authorized_for_role(role, *dom));
    let mut ordered_extra_domains: Vec<ToolDomain> = Vec::new();
    for extra in expanded_domains.iter() {
        if is_domain_authorized_for_role(role, *extra)
            && !base_domains.contains(extra)
            && !ordered_extra_domains.contains(extra)
        {
            ordered_extra_domains.push(*extra);
        }
    }
    let mut active_set: HashSet<ToolDomain> = base_domains.clone();
    for dom in ordered_extra_domains.iter() {
        let _: bool = active_set.insert(*dom);
    }
    let mut deferred_set: HashSet<ToolDomain> = HashSet::new();
    let mut base_selected: Vec<Value> = Vec::with_capacity(all_tools.len());
    let mut extra_by_domain: HashMap<ToolDomain, Vec<Value>> = HashMap::new();
    for schema in all_tools.iter() {
        let name: &str = schema_tool_name(schema);
        if name.is_empty() {
            continue;
        }
        let domain: ToolDomain = classify_tool_domain(name, plugin_tools);
        if !is_domain_authorized_for_role(role, domain) {
            continue;
        }
        if base_domains.contains(&domain) {
            base_selected.push(schema.clone());
        } else if active_set.contains(&domain) {
            extra_by_domain
                .entry(domain)
                .or_default()
                .push(schema.clone());
        } else {
            let _: bool = deferred_set.insert(domain);
        }
    }
    base_selected.sort_by(|a: &Value, b: &Value| schema_tool_name(a).cmp(schema_tool_name(b)));
    let mut selected: Vec<Value> = base_selected;
    for dom in ordered_extra_domains.iter() {
        if let Some(mut dom_tools) = extra_by_domain.remove(dom) {
            dom_tools.sort_by(|a: &Value, b: &Value| schema_tool_name(a).cmp(schema_tool_name(b)));
            selected.extend(dom_tools);
        }
    }
    let mut active_domains: Vec<ToolDomain> = active_set.into_iter().collect();
    active_domains.sort();
    let mut deferred_domains: Vec<ToolDomain> = deferred_set.into_iter().collect();
    deferred_domains.sort();
    let full_tokens: u64 = estimate_tool_schemas_tokens(all_tools);
    let emitted_tokens: u64 = estimate_tool_schemas_tokens(&selected);
    let saved_tokens: u64 = full_tokens.saturating_sub(emitted_tokens);
    let emitted_count: usize = selected.len();
    ToolFilterOutcome::new(
        selected,
        active_domains,
        deferred_domains,
        all_tools.len(),
        emitted_count,
        saved_tokens,
    )
}

/// Executes the built-in `update_task_charter` tool, mutating `charter` and mirroring verified facts to `blackboard`.
///
/// # Arguments
///
/// - `&mut TaskCharter` - Active thread mission charter.
/// - `Option<&CoordinationBlackboard>` - Optional shared blackboard receiving verified facts.
/// - `&Value` - Repaired JSON arguments object.
/// - `&str` - Acting agent roster handle.
///
/// # Returns
///
/// - `String` - Compact JSON receipt summarizing the updated charter state.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn execute_update_task_charter_tool(
    charter: &mut TaskCharter,
    blackboard: Option<&CoordinationBlackboard>,
    args: &Value,
    actor: &str,
) -> String {
    let clean_actor: &str = if actor.trim().is_empty() {
        DEFAULT_COORD_ACTOR
    } else {
        actor.trim()
    };
    if let Some(goal) = args.get(CKEY_GOAL).and_then(|v: &Value| v.as_str()) {
        let _: bool = charter.update_goal(goal);
    }
    if let Some(constraint) = args
        .get(CKEY_ADD_CONSTRAINT)
        .and_then(|v: &Value| v.as_str())
    {
        let _: bool = charter.pin_constraint(constraint);
    }
    let m_id: &str = args
        .get(CKEY_MILESTONE_ID)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("");
    let m_title: &str = args
        .get(CKEY_MILESTONE_TITLE)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("");
    if !m_id.trim().is_empty() || !m_title.trim().is_empty() {
        let m_status: MilestoneStatus = args
            .get(CKEY_MILESTONE_STATUS)
            .and_then(|v: &Value| v.as_str())
            .map(MilestoneStatus::from_str_loose)
            .unwrap_or(MilestoneStatus::InProgress);
        let m_owner: &str = args
            .get(CKEY_MILESTONE_OWNER)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or(clean_actor);
        let m_ev: &str = args
            .get(CKEY_MILESTONE_EVIDENCE)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("");
        let _: bool = charter.upsert_milestone(m_id, m_title, m_status, m_owner, m_ev);
    }
    if let Some(dec) = args.get(CKEY_ADD_DECISION).and_then(|v: &Value| v.as_str()) {
        let _: bool = charter.record_decision(dec);
    }
    if let (Some(fk), Some(fv)) = (
        args.get(CKEY_FACT_KEY).and_then(|v: &Value| v.as_str()),
        args.get(CKEY_FACT_VALUE).and_then(|v: &Value| v.as_str()),
    ) && charter.upsert_fact(fk, fv, clean_actor)
        && let Some(bb) = blackboard
    {
        let _: BlackboardFact = bb.publish_fact(fk, fv, clean_actor);
    }
    if let Some(focus) = args
        .get(CKEY_CURRENT_FOCUS)
        .and_then(|v: &Value| v.as_str())
    {
        let _: bool = charter.update_focus(focus);
    }
    let (done, total): (usize, usize) = charter.milestone_progress();
    let payload: Value = coord_json_obj(vec![
        (JKEY_OK, Value::Bool(true)),
        (CKEY_REVISION, Value::from(charter.get_revision())),
        (CKEY_MILESTONES_DONE, Value::from(done)),
        (CKEY_MILESTONES_TOTAL, Value::from(total)),
    ]);
    to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
}

/// Executes the built-in `expand_toolset` escape hatch, unlocking requested authorized domains for subsequent rounds.
///
/// # Arguments
///
/// - `AgentCoordinationRole` - Active coordination role enforcing read-only boundaries.
/// - `&Value` - Repaired JSON arguments object containing `domains`.
/// - `&mut Vec<ToolDomain>` - Mutable list of dynamically unlocked domains for the turn.
///
/// # Returns
///
/// - `String` - Compact JSON receipt listing unlocked and denied domains.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn execute_expand_toolset_tool(
    role: AgentCoordinationRole,
    args: &Value,
    expanded_domains: &mut Vec<ToolDomain>,
) -> String {
    let raw: &str = args
        .get(CKEY_DOMAINS)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("");
    let mut unlocked: Vec<Value> = Vec::new();
    let mut denied: Vec<Value> = Vec::new();
    let mut newly_unlocked: Vec<ToolDomain> = Vec::new();
    for token in raw.split(|c: char| c == ',' || c == ';' || c.is_whitespace()) {
        let trimmed: &str = token.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some(dom) = ToolDomain::from_str_loose(trimmed) else {
            denied.push(Value::String(trimmed.to_string()));
            continue;
        };
        if is_domain_authorized_for_role(role, dom) {
            if !expanded_domains.contains(&dom) && !newly_unlocked.contains(&dom) {
                newly_unlocked.push(dom);
            }
            unlocked.push(Value::String(dom.as_str().to_string()));
        } else {
            denied.push(Value::String(dom.as_str().to_string()));
        }
    }
    newly_unlocked.sort();
    expanded_domains.extend(newly_unlocked);
    let payload: Value = coord_json_obj(vec![
        (JKEY_OK, Value::Bool(!unlocked.is_empty())),
        (CKEY_UNLOCKED, Value::Array(unlocked)),
        (CKEY_DENIED, Value::Array(denied)),
    ]);
    to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
}

/// Returns `true` when the recency `<mission_anchor>` block should be attached to an outgoing LLM request.
///
/// # Arguments
///
/// - `&TaskCharter` - Active thread mission charter.
/// - `usize` - Zero-based tool-calling round index within the current turn.
///
/// # Returns
///
/// - `bool` - `true` when `round >= 3`, a compaction occurred, or explicit milestones/constraints are active.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn should_inject_mission_anchor(charter: &TaskCharter, round_idx: usize) -> bool {
    if !charter.has_active_content() {
        return false;
    }
    round_idx >= MISSION_ANCHOR_MIN_ROUND
        || charter.get_compaction_count() > 0
        || !charter.get_milestones().is_empty()
        || !charter.get_hard_constraints().is_empty()
}

/// Produces a request message view with `<mission_anchor>` placed at the recency edge while leaving the leading `System` prefix 100% static and preserving strict `[Assistant(tool_calls) -> Tool]` wire alternation.
///
/// # Arguments
///
/// - `&[LlmChatMessage]` - Current conversation message sequence.
/// - `&TaskCharter` - Active thread mission charter.
/// - `usize` - Zero-based tool-calling round index.
///
/// # Returns
///
/// - `Vec<LlmChatMessage>` - Outgoing message list with recency anchor injected when active.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn inject_recency_mission_anchor(
    messages: &[LlmChatMessage],
    charter: &TaskCharter,
    round_idx: usize,
) -> Vec<LlmChatMessage> {
    let mut out: Vec<LlmChatMessage> = messages.to_vec();
    if !should_inject_mission_anchor(charter, round_idx) {
        return out;
    }
    let anchor: String = charter.render_mission_anchor(DEFAULT_MISSION_ANCHOR_MAX_TOKENS);
    if anchor.is_empty() {
        return out;
    }
    if let Some(last) = out.last_mut() {
        match last.get_role() {
            LlmMessageRole::User => {
                if !last.get_content().contains(MISSION_ANCHOR_OPEN_TAG) {
                    let combined: String = if last.get_content().trim().is_empty() {
                        anchor
                    } else {
                        format!("{}\n\n{anchor}", last.get_content())
                    };
                    let _: &mut LlmChatMessage = last.set_content(combined);
                }
                return out;
            }
            LlmMessageRole::Tool => {
                if !last.get_content().contains(MISSION_ANCHOR_OPEN_TAG) {
                    let updated: String =
                        if let Ok(Value::Object(mut map)) = from_str::<Value>(last.get_content()) {
                            let _: Option<Value> =
                                map.insert(JKEY_MISSION_ANCHOR.to_string(), Value::String(anchor));
                            to_string(&Value::Object(map))
                                .unwrap_or_else(|_| last.get_content().clone())
                        } else if last.get_content().trim().is_empty() {
                            anchor
                        } else {
                            format!("{}\n\n{anchor}", last.get_content())
                        };
                    let _: &mut LlmChatMessage = last.set_content(updated);
                }
                return out;
            }
            LlmMessageRole::System | LlmMessageRole::Assistant => {}
        }
    }
    out.push(LlmChatMessage::new(LlmMessageRole::User, anchor));
    out
}

/// Estimates total prompt tokens across a slice of protocol [`LlmChatMessage`] records (including content, reasoning, tool calls, and per-message framing overhead).
///
/// # Arguments
///
/// - `&[LlmChatMessage]` - Protocol conversation messages to measure.
///
/// # Returns
///
/// - `u64` - Estimated total token footprint across `messages`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn estimate_messages_tokens(messages: &[LlmChatMessage]) -> u64 {
    messages
        .iter()
        .map(|m: &LlmChatMessage| {
            let tc_chars: usize = m
                .get_tool_calls()
                .iter()
                .map(|tc: &LlmToolCall| {
                    tc.get_name().chars().count() + tc.get_arguments_json().chars().count()
                })
                .sum();
            let tc_tokens: u64 = if tc_chars == 0 {
                0
            } else {
                tc_chars.div_ceil(COORD_CHARS_PER_TOKEN) as u64
            };
            let reasoning_tokens: u64 = TaskCharter::estimate_tokens(m.get_reasoning_content());
            TaskCharter::estimate_tokens(m.get_content())
                .saturating_add(reasoning_tokens)
                .saturating_add(tc_tokens)
                .saturating_add(12)
        })
        .sum()
}

/// Resolves the effective context window token budget for `profile` and optional `window_override_tokens`.
///
/// # Arguments
///
/// - `&ModelProviderProfile` - Active model provider profile.
/// - `u64` - Optional user preference context window override (`0` means auto-detect).
///
/// # Returns
///
/// - `u64` - Effective context window size in tokens (`>= 1`).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn effective_context_window(
    profile: &ModelProviderProfile,
    window_override_tokens: u64,
) -> u64 {
    if window_override_tokens > 0 {
        return window_override_tokens;
    }
    if profile.get_context_window() > 0 {
        return u64::from(profile.get_context_window());
    }
    let model_lower: String = profile.get_model_id().to_ascii_lowercase();
    if model_lower.contains(COMPACT_MODEL_HINT_GEMINI) {
        COMPACT_WINDOW_FALLBACK_GEMINI
    } else if model_lower.contains(COMPACT_MODEL_HINT_CLAUDE) {
        COMPACT_WINDOW_FALLBACK_CLAUDE
    } else {
        COMPACT_DEFAULT_CONTEXT_WINDOW
    }
}

/// Returns `true` when an upstream provider error diagnostic indicates a context-length or token-limit overflow eligible for automatic compaction recovery.
///
/// # Arguments
///
/// - `&str` - Error string returned by the model provider call.
///
/// # Returns
///
/// - `bool` - `true` if `err_msg` matches a known context-length overflow signature.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn is_context_overflow_error(err_msg: &str) -> bool {
    let lower: String = err_msg.to_ascii_lowercase();
    OVERFLOW_ERR_PATTERNS
        .iter()
        .any(|pat: &&str| lower.contains(*pat))
}

/// Evaluates the three-tier fiscal budget governor from current context occupancy and configured compaction threshold.
///
/// # Arguments
///
/// - `u8` - Current context window occupancy percentage (`0..=100`).
/// - `u8` - Configured auto-compaction threshold percentage.
///
/// # Returns
///
/// - `BudgetTier` - Active budget tier (`Normal`, `AggressiveFold`, or `CompactRequired`).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn evaluate_budget_tier(occupancy_pct: u8, compact_threshold_pct: u8) -> BudgetTier {
    let threshold: u8 =
        compact_threshold_pct.clamp(COMPACT_MIN_THRESHOLD_PCT, COMPACT_HARD_OVERFLOW_PCT);
    if occupancy_pct >= threshold || occupancy_pct >= COMPACT_HARD_OVERFLOW_PCT {
        BudgetTier::CompactRequired
    } else if occupancy_pct >= BUDGET_AGGRESSIVE_FOLD_PCT {
        BudgetTier::AggressiveFold
    } else {
        BudgetTier::Normal
    }
}

/// Distills a stale tool result payload into a compact 1-line summary receipt while detecting OK vs ERR status.
///
/// # Arguments
///
/// - `&str` - Invoked tool name.
/// - `&str` - Raw tool result text or JSON payload.
///
/// # Returns
///
/// - `String` - Compact `[folded: <tool> -> OK/ERR (<chars> chars); summary: ...]` receipt.
#[cfg(not(target_arch = "wasm32"))]
fn format_folded_tool_receipt(tool_name: &str, raw_content: &str) -> String {
    let orig_chars: usize = raw_content.chars().count();
    let is_err: bool = is_tool_result_error(raw_content);
    let status: &str = if is_err {
        FOLDED_STATUS_ERR
    } else {
        FOLDED_STATUS_OK
    };
    let summary_src: String = if let Ok(val) = from_str::<Value>(raw_content)
        && let Some(obj) = val.as_object()
    {
        if let Some(err_s) = obj.get(JKEY_ERROR).and_then(|v: &Value| v.as_str()) {
            err_s.to_string()
        } else if let Some(rel) = obj.get(JKEY_REL_PATH).and_then(|v: &Value| v.as_str()) {
            format!("path={rel}")
        } else if let Some(msg) = obj.get(JKEY_MESSAGE).and_then(|v: &Value| v.as_str()) {
            msg.to_string()
        } else if let Some(stdout) = obj.get(JKEY_STDOUT).and_then(|v: &Value| v.as_str()) {
            stdout.lines().next().unwrap_or(raw_content).to_string()
        } else {
            raw_content.lines().next().unwrap_or("").to_string()
        }
    } else {
        raw_content.lines().next().unwrap_or("").to_string()
    };
    let compact_summary: String =
        TaskCharter::normalize_single_line(&summary_src, FOLDED_SUMMARY_MAX_CHARS);
    format!(
        "{FOLDED_RECEIPT_PREFIX} {tool_name} -> {status} ({orig_chars} chars); summary: {compact_summary}]"
    )
}

/// Progressively folds stale `Tool` observation messages older than `keep_recent_rounds` into crisp 1-line receipts while strictly preserving `tool_call_id` and wire validity.
///
/// # Arguments
///
/// - `&[LlmChatMessage]` - Conversation message list containing historical tool calls and results.
/// - `usize` - Number of most recent tool rounds preserved verbatim (default `8`, so age `>= 9` rounds fold).
///
/// # Returns
///
/// - `ObservationFoldOutcome` - Folded message sequence, count of folded messages, and exact saved tokens.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn fold_stale_tool_observations(
    messages: &[LlmChatMessage],
    keep_recent_rounds: usize,
) -> ObservationFoldOutcome {
    let mut round_groups: Vec<Vec<usize>> = Vec::new();
    let mut idx: usize = 0;
    while idx < messages.len() {
        if messages[idx].get_role() == LlmMessageRole::Tool {
            let mut group: Vec<usize> = Vec::new();
            while idx < messages.len() && messages[idx].get_role() == LlmMessageRole::Tool {
                group.push(idx);
                idx += 1;
            }
            round_groups.push(group);
        } else {
            idx += 1;
        }
    }
    let total_rounds: usize = round_groups.len();
    if total_rounds <= keep_recent_rounds {
        return ObservationFoldOutcome::new(messages.to_vec(), 0, 0);
    }
    let fold_round_limit: usize = total_rounds.saturating_sub(keep_recent_rounds);
    let mut to_fold: HashSet<usize> = HashSet::new();
    for group in round_groups.iter().take(fold_round_limit) {
        for msg_idx in group.iter() {
            let _: bool = to_fold.insert(*msg_idx);
        }
    }
    let mut out: Vec<LlmChatMessage> = messages.to_vec();
    let mut folded_count: usize = 0;
    let mut saved_tokens: u64 = 0;
    for (pos, msg) in out.iter_mut().enumerate() {
        if !to_fold.contains(&pos) {
            continue;
        }
        let raw: &str = msg.get_content().as_str();
        if raw.starts_with(FOLDED_RECEIPT_PREFIX) {
            continue;
        }
        let receipt: String = format_folded_tool_receipt(msg.get_tool_name(), raw);
        let before_tok: u64 = TaskCharter::estimate_tokens(raw);
        let after_tok: u64 = TaskCharter::estimate_tokens(&receipt);
        if after_tok < before_tok {
            saved_tokens = saved_tokens.saturating_add(before_tok.saturating_sub(after_tok));
            let _: &mut LlmChatMessage = msg.set_content(receipt);
            folded_count = folded_count.saturating_add(1);
        }
    }
    ObservationFoldOutcome::new(out, folded_count, saved_tokens)
}

/// Trims an oversized message body to `max_chars`, preserving head and tail context around a truncation notice.
///
/// # Arguments
///
/// - `&str` - Original message body text.
/// - `usize` - Maximum UTF-8 characters to retain.
///
/// # Returns
///
/// - `Option<String>` - Compacted text when `raw` exceeded `max_chars`, or `None` when already within budget.
#[cfg(not(target_arch = "wasm32"))]
fn trim_oversized_llm_body(raw: &str, max_chars: usize) -> Option<String> {
    let char_count: usize = raw.chars().count();
    if char_count <= max_chars || max_chars < 256 {
        return None;
    }
    let head_len: usize = (max_chars * 2) / 3;
    let tail_len: usize = max_chars.saturating_sub(head_len);
    let head: String = raw.chars().take(head_len).collect();
    let tail: String = raw
        .chars()
        .skip(char_count.saturating_sub(tail_len))
        .collect();
    Some(format!("{head}{COMPACT_TRUNCATED_SUFFIX}{tail}"))
}

/// Compacts older non-system LLM conversation messages while preserving leading static `System` messages and embedding the verbatim [`TaskCharter`] preservation section.
///
/// # Arguments
///
/// - `&[LlmChatMessage]` - Current protocol-level conversation sequence.
/// - `&mut TaskCharter` - Active mission charter preserved verbatim and updated with `record_compaction`.
/// - `usize` - Minimum count of most recent non-system messages kept verbatim.
///
/// # Returns
///
/// - `(Vec<LlmChatMessage>, u64)` - Compacted conversation sequence and estimated tokens saved.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn compact_llm_messages_with_charter(
    messages: &[LlmChatMessage],
    charter: &mut TaskCharter,
    keep_recent: usize,
) -> (Vec<LlmChatMessage>, u64) {
    let sys_end: usize = messages
        .iter()
        .take_while(|m: &&LlmChatMessage| m.get_role() == LlmMessageRole::System)
        .count();
    let body: &[LlmChatMessage] = &messages[sys_end..];
    let keep: usize = keep_recent.max(2);
    if body.len() <= keep {
        let mut trimmed_out: Vec<LlmChatMessage> = messages.to_vec();
        let mut saved: u64 = 0;
        for msg in trimmed_out.iter_mut().skip(sys_end) {
            if let Some(shorter) =
                trim_oversized_llm_body(msg.get_content(), COMPACT_SINGLE_MSG_MAX_CHARS)
            {
                let before_tok: u64 = TaskCharter::estimate_tokens(msg.get_content());
                let after_tok: u64 = TaskCharter::estimate_tokens(&shorter);
                saved = saved.saturating_add(before_tok.saturating_sub(after_tok));
                let _: &mut LlmChatMessage = msg.set_content(shorter);
            }
        }
        if saved > 0 {
            charter.record_compaction();
        }
        return (trimmed_out, saved);
    }
    let mut split_idx: usize = body.len().saturating_sub(keep);
    while split_idx < body.len() && body[split_idx].get_role() == LlmMessageRole::Tool {
        split_idx += 1;
    }
    if split_idx >= body.len() {
        split_idx = body.len().saturating_sub(keep);
        while split_idx > 1 && body[split_idx].get_role() == LlmMessageRole::Tool {
            split_idx -= 1;
        }
    }
    if split_idx == 0 || split_idx >= body.len() {
        let mut trimmed_out: Vec<LlmChatMessage> = messages.to_vec();
        let mut saved: u64 = 0;
        for msg in trimmed_out.iter_mut().skip(sys_end) {
            if let Some(shorter) =
                trim_oversized_llm_body(msg.get_content(), COMPACT_SINGLE_MSG_MAX_CHARS)
            {
                let before_tok: u64 = TaskCharter::estimate_tokens(msg.get_content());
                let after_tok: u64 = TaskCharter::estimate_tokens(&shorter);
                saved = saved.saturating_add(before_tok.saturating_sub(after_tok));
                let _: &mut LlmChatMessage = msg.set_content(shorter);
            }
        }
        if saved > 0 {
            charter.record_compaction();
        }
        return (trimmed_out, saved);
    }
    let older: &[LlmChatMessage] = &body[..split_idx];
    let recent: &[LlmChatMessage] = &body[split_idx..];
    let before_tokens: u64 = estimate_messages_tokens(older);
    charter.record_compaction();
    let mut summary_parts: Vec<String> = vec![format!(
        "{COMPACT_LLM_SUMMARY_PREFIX} Summarized {} earlier message(s); kept {} recent message(s).",
        older.len(),
        recent.len()
    )];
    let charter_block: String = charter.render_compaction_section();
    if !charter_block.is_empty() {
        summary_parts.push(charter_block);
    }
    let mut highlights: Vec<String> = Vec::new();
    for msg in older.iter() {
        if msg.get_role() == LlmMessageRole::User || msg.get_role() == LlmMessageRole::Assistant {
            let line: String = TaskCharter::normalize_single_line(msg.get_content(), 120);
            if !line.is_empty() && highlights.len() < 4 {
                highlights.push(format!("- {line}"));
            }
        }
    }
    if !highlights.is_empty() {
        summary_parts.push(format!(
            "### Archived Highlights\n{}",
            highlights.join("\n")
        ));
    }
    let summary_text: String = summary_parts.join("\n\n");
    let after_tokens: u64 = TaskCharter::estimate_tokens(&summary_text);
    let summary_role: LlmMessageRole = if recent
        .first()
        .is_some_and(|m: &LlmChatMessage| m.get_role() == LlmMessageRole::Assistant)
    {
        LlmMessageRole::User
    } else {
        LlmMessageRole::Assistant
    };
    let mut out: Vec<LlmChatMessage> = Vec::with_capacity(sys_end + recent.len() + 1);
    out.extend_from_slice(&messages[..sys_end]);
    out.push(LlmChatMessage::new(summary_role, summary_text));
    out.extend_from_slice(recent);
    (out, before_tokens.saturating_sub(after_tokens))
}

/// Validates whether a workspace-relative path is free of null bytes and parent-directory traversal segments.
///
/// # Arguments
///
/// - `&str` - Candidate workspace path.
///
/// # Returns
///
/// - `bool` - `true` when safe to pass to workspace tools.
#[cfg(not(target_arch = "wasm32"))]
fn is_safe_workspace_rel_path(path: &str) -> bool {
    if path.contains('\0') {
        return false;
    }
    for comp in Path::new(path).components() {
        if matches!(comp, Component::ParentDir) {
            return false;
        }
    }
    true
}

/// Normalizes tool arguments, repairs syntax/aliases, checks required fields, and pre-validates `edit_file` target existence and uniqueness before execution.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine supplying workspace root for `edit_file` pre-flight verification.
/// - `&str` - Invoked tool function name.
/// - `&str` - Raw arguments JSON string emitted by the model.
///
/// # Returns
///
/// - `PreFlightValidationResult` - Repaired JSON, repair indicator, canonical target key, and optional pre-flight error.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn preflight_validate_tool_call(
    engine: &AgentRuntimeEngine,
    tool_name: &str,
    raw_args_json: &str,
) -> PreFlightValidationResult {
    let (mut repaired, initial_compact): (Value, String) =
        repair_tool_call_arguments(tool_name, raw_args_json);
    let mut was_repaired: bool = raw_args_json.trim() != initial_compact.trim()
        && !(raw_args_json.trim().is_empty() && initial_compact == EMPTY_JSON_OBJ);
    if let Some(obj) = repaired.as_object_mut()
        && let Some(raw_path) = obj
            .get(JKEY_PATH)
            .and_then(|v: &Value| v.as_str())
            .map(str::to_string)
    {
        let norm_path: String = normalize_lease_path(&raw_path);
        if norm_path != raw_path && !raw_path.trim().is_empty() {
            let _: Option<Value> = obj.insert(JKEY_PATH.to_string(), Value::String(norm_path));
            was_repaired = true;
        }
    }
    let normalized_json: String =
        to_string(&repaired).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string());
    let target_key: String = repaired
        .get(JKEY_PATH)
        .or_else(|| repaired.get(JKEY_COMMAND))
        .or_else(|| repaired.get(JKEY_QUERY))
        .or_else(|| repaired.get(JKEY_SKILL_ID))
        .or_else(|| repaired.get(JKEY_URL))
        .and_then(|v: &Value| v.as_str())
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| normalized_json.clone());
    let mut result: PreFlightValidationResult =
        PreFlightValidationResult::new(repaired.clone(), normalized_json, was_repaired, target_key);
    let get_non_empty: &(dyn Fn(&str) -> Option<String> + '_) = &|key: &str| -> Option<String> {
        repaired
            .get(key)
            .and_then(|v: &Value| v.as_str())
            .map(str::trim)
            .filter(|s: &&str| !s.is_empty())
            .map(str::to_string)
    };
    let validation_error: Option<String> = match tool_name {
        TOOL_LIST_DIRECTORY => match get_non_empty(JKEY_PATH) {
            Some(ref p) if !is_safe_workspace_rel_path(p) => {
                Some(ERR_PREFLIGHT_UNSAFE_PATH.to_string())
            }
            _ => None,
        },
        TOOL_READ_FILE | TOOL_WRITE_FILE => match get_non_empty(JKEY_PATH) {
            None => Some(ERR_PREFLIGHT_MISSING_PATH.to_string()),
            Some(ref p) if !is_safe_workspace_rel_path(p) => {
                Some(ERR_PREFLIGHT_UNSAFE_PATH.to_string())
            }
            _ => None,
        },
        TOOL_EDIT_FILE => match (get_non_empty(JKEY_PATH), get_non_empty(JKEY_OLD_TEXT)) {
            (None, _) => Some(ERR_PREFLIGHT_MISSING_PATH.to_string()),
            (Some(ref p), _) if !is_safe_workspace_rel_path(p) => {
                Some(ERR_PREFLIGHT_UNSAFE_PATH.to_string())
            }
            (_, None) => Some(ERR_PREFLIGHT_MISSING_OLD_TEXT.to_string()),
            (Some(rel_path), Some(old_text)) => {
                let replace_all: bool = repaired
                    .get(JKEY_REPLACE_ALL)
                    .and_then(|v: &Value| v.as_bool())
                    .unwrap_or(false);
                let ws_root: String = engine.device_info().get_workspace_root().clone();
                let full_path: PathBuf = Path::new(&ws_root).join(&rel_path);
                if !full_path.exists() {
                    Some(format!(
                        "pre-flight: target file `{rel_path}` does not exist; call `list_directory` or `write_file`"
                    ))
                } else if let Ok(existing) = fs::read_to_string(&full_path) {
                    let count: usize = existing.matches(&old_text).count();
                    if count == 0 {
                        Some(format!(
                            "pre-flight: `old_text` not found in `{rel_path}`; call `read_file` to verify exact lines"
                        ))
                    } else if count > 1 && !replace_all {
                        Some(format!(
                            "pre-flight: `old_text` matched {count} locations in `{rel_path}`; include more surrounding context or pass `replace_all: true`"
                        ))
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
        },
        TOOL_SEARCH_FILES => {
            if get_non_empty(JKEY_QUERY).is_none() {
                Some(ERR_PREFLIGHT_MISSING_QUERY.to_string())
            } else {
                None
            }
        }
        TOOL_RUN_COMMAND => {
            if get_non_empty(JKEY_COMMAND).is_none() {
                Some(ERR_PREFLIGHT_MISSING_COMMAND.to_string())
            } else {
                None
            }
        }
        TOOL_GIT_CLONE => {
            if get_non_empty(JKEY_URL).is_none() {
                Some(ERR_PREFLIGHT_MISSING_URL.to_string())
            } else {
                None
            }
        }
        TOOL_LOAD_SKILL => {
            if get_non_empty(JKEY_SKILL_ID).is_none() {
                Some(ERR_PREFLIGHT_MISSING_SKILL_ID.to_string())
            } else {
                None
            }
        }
        TOOL_A2A_DISCOVER_AGENT => {
            if get_non_empty(A2A_KEY_URL).is_none() {
                Some(ERR_PREFLIGHT_MISSING_URL.to_string())
            } else {
                None
            }
        }
        TOOL_A2A_SEND_TASK => {
            if get_non_empty(A2A_KEY_PEER).is_none() {
                Some(ERR_PREFLIGHT_MISSING_A2A_PEER.to_string())
            } else if get_non_empty(A2A_KEY_MESSAGE).is_none() {
                Some(ERR_PREFLIGHT_MISSING_A2A_MESSAGE.to_string())
            } else {
                None
            }
        }
        TOOL_A2A_GET_TASK | TOOL_A2A_CANCEL_TASK => {
            if get_non_empty(A2A_KEY_PEER).is_none() {
                Some(ERR_PREFLIGHT_MISSING_A2A_PEER.to_string())
            } else if get_non_empty(A2A_KEY_TASK_ID_SNAKE)
                .or_else(|| get_non_empty(A2A_KEY_TASK_ID))
                .or_else(|| get_non_empty(A2A_KEY_ID))
                .is_none()
            {
                Some(ERR_PREFLIGHT_MISSING_A2A_TASK_ID.to_string())
            } else {
                None
            }
        }
        _ => None,
    };
    let _: &mut PreFlightValidationResult = result.set_validation_error(validation_error);
    result
}

/// Constructs a scoped [`WorkContract`] for a sub-agent pulling only relevant constraints and verified facts instead of raw parent chat history.
///
/// # Arguments
///
/// - `&SubAgentProfile` - Sub-agent profile supplying roster name, role, read-only policy, and step limit.
/// - `&TaskCharter` - Parent thread mission charter supplying hard constraints.
/// - `&CoordinationBlackboard` - Shared blackboard supplying relevant verified workspace facts.
/// - `&str` - Assigned task identifier.
/// - `&str` - Concise single-purpose assignment objective.
/// - `Vec<String>` - Explicit workspace paths owned by this sub-agent.
///
/// # Returns
///
/// - `WorkContract` - Compact structured work order ready for isolated sub-agent execution.
#[must_use]
pub(crate) fn build_subagent_work_contract(
    profile: &SubAgentProfile,
    charter: &TaskCharter,
    blackboard: &CoordinationBlackboard,
    task_id: &str,
    objective: &str,
    owned_paths: Vec<String>,
) -> WorkContract {
    let clean: SubAgentProfile = profile.sanitized();
    let mode: PermissionMode = if clean.get_read_only() {
        PermissionMode::PlanReadOnly
    } else {
        PermissionMode::AutoSafe
    };
    let role: AgentCoordinationRole =
        AgentCoordinationRole::from_role_and_permission(clean.get_role(), mode);
    let mut facts: Vec<BlackboardFact> =
        blackboard.relevant_facts(objective, DEFAULT_CONTRACT_MAX_FACTS);
    for cfact in charter.get_verified_facts().iter() {
        if facts.len() >= DEFAULT_CONTRACT_MAX_FACTS {
            break;
        }
        if !facts
            .iter()
            .any(|existing: &BlackboardFact| existing.get_key() == cfact.get_key())
        {
            facts.push(cfact.clone());
        }
    }
    let max_rounds: usize = if clean.get_max_tool_steps() == 0 {
        DEFAULT_WORK_CONTRACT_MAX_ROUNDS
    } else {
        clean.get_max_tool_steps()
    };
    let mut contract: WorkContract = WorkContract::new(
        task_id.to_string(),
        clean.get_name().clone(),
        role,
        objective.trim().to_string(),
    );
    let _: &mut WorkContract = contract
        .set_owned_paths(owned_paths)
        .set_constraints(charter.get_hard_constraints().clone())
        .set_relevant_facts(facts)
        .set_max_tool_rounds(max_rounds)
        .set_token_budget(DEFAULT_WORK_CONTRACT_TOKEN_BUDGET);
    contract
}

/// Builds isolated `[System, User]` LLM messages for a sub-agent strictly from its scoped [`WorkContract`] (60%–85% smaller than raw parent history).
///
/// # Arguments
///
/// - `&SubAgentProfile` - Sub-agent profile supplying optional custom system prompt.
/// - `&WorkContract` - Scoped work order for this sub-agent.
///
/// # Returns
///
/// - `Vec<LlmChatMessage>` - Isolated `[System, User]` message pair.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_subagent_messages_from_contract(
    profile: &SubAgentProfile,
    contract: &WorkContract,
) -> Vec<LlmChatMessage> {
    let clean: SubAgentProfile = profile.sanitized();
    let mut sys_parts: Vec<String> = Vec::new();
    if !clean.get_system_prompt().is_empty() {
        sys_parts.push(clean.get_system_prompt().clone());
    }
    sys_parts.push(format!(
        "Sub-agent @{} | Role: {} | Task: {}",
        contract.get_agent_name(),
        contract.get_role().display_name(),
        contract.get_task_id()
    ));
    if contract.get_role().is_read_only() || clean.get_read_only() {
        sys_parts.push(CONTRACT_READONLY_DIRECTIVE.to_string());
    }
    vec![
        LlmChatMessage::new(LlmMessageRole::System, sys_parts.join("\n")),
        LlmChatMessage::new(LlmMessageRole::User, contract.render_scoped_prompt()),
    ]
}
