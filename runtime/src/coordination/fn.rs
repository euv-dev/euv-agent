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

/// Builds schemas for the built-in societal-rule coordination tools (`update_task_charter`, `expand_toolset`, `tool_search`, and `mcp_invoke`).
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
                (
                    CKEY_INVALIDATE_CONSTRAINT,
                    JVAL_STRING,
                    PDESC_CHARTER_INVALIDATE_CONSTRAINT,
                ),
                (
                    CKEY_INVALIDATION_REASON,
                    JVAL_STRING,
                    PDESC_CHARTER_INVALIDATION_REASON,
                ),
                (
                    CKEY_SUPERSEDE_DECISION,
                    JVAL_STRING,
                    PDESC_CHARTER_SUPERSEDE_DECISION,
                ),
                (
                    CKEY_REPLACEMENT_DECISION,
                    JVAL_STRING,
                    PDESC_CHARTER_REPLACEMENT_DECISION,
                ),
                (
                    CKEY_SUPERSEDE_REASON,
                    JVAL_STRING,
                    PDESC_CHARTER_SUPERSEDE_REASON,
                ),
                (
                    CKEY_ADD_OPEN_QUESTION,
                    JVAL_STRING,
                    PDESC_CHARTER_ADD_OPEN_QUESTION,
                ),
                (
                    CKEY_RESOLVE_OPEN_QUESTION,
                    JVAL_STRING,
                    PDESC_CHARTER_RESOLVE_OPEN_QUESTION,
                ),
            ],
            &[],
        ),
        build_coord_schema(
            TOOL_EXPAND_TOOLSET,
            TOOL_DESC_EXPAND_TOOLSET,
            vec![(CKEY_DOMAINS, JVAL_STRING, PDESC_EXPAND_DOMAINS)],
            &[CKEY_DOMAINS],
        ),
        build_coord_schema(
            TOOL_TOOL_SEARCH,
            TOOL_DESC_TOOL_SEARCH,
            vec![
                (JKEY_QUERY, JVAL_STRING, PDESC_SEARCH_QUERY),
                (CKEY_SERVER, JVAL_STRING, PDESC_SEARCH_SERVER),
                (CKEY_PREFIX, JVAL_STRING, PDESC_SEARCH_PREFIX),
                (JKEY_LIMIT, JVAL_INTEGER, PDESC_SEARCH_LIMIT),
                (CKEY_OFFSET, JVAL_INTEGER, PDESC_SEARCH_OFFSET),
                (
                    CKEY_INCLUDE_SCHEMAS,
                    JVAL_BOOLEAN,
                    PDESC_SEARCH_INCLUDE_SCHEMAS,
                ),
            ],
            &[],
        ),
        build_coord_schema(
            TOOL_MCP_INVOKE,
            TOOL_DESC_MCP_INVOKE,
            vec![
                (JKEY_TOOL, JVAL_STRING, PDESC_INVOKE_TOOL),
                (JKEY_ARGUMENTS, JVAL_OBJECT, PDESC_INVOKE_ARGUMENTS),
            ],
            &[JKEY_TOOL],
        ),
        build_coord_schema(
            TOOL_TRANSCRIPT_SEARCH,
            TOOL_DESC_TRANSCRIPT_SEARCH,
            vec![
                (JKEY_QUERY, JVAL_STRING, PDESC_TRANSCRIPT_QUERY),
                (CKEY_SEGMENT_ID, JVAL_STRING, PDESC_TRANSCRIPT_SEGMENT_ID),
                (JKEY_LIMIT, JVAL_INTEGER, PDESC_TRANSCRIPT_LIMIT),
            ],
            &[],
        ),
        build_coord_schema(
            TOOL_TRANSCRIPT_READ,
            TOOL_DESC_TRANSCRIPT_READ,
            vec![
                (CKEY_SEGMENT_ID, JVAL_STRING, PDESC_TRANSCRIPT_SEGMENT_ID),
                (CKEY_START_TURN, JVAL_INTEGER, PDESC_TRANSCRIPT_START_TURN),
                (CKEY_END_TURN, JVAL_INTEGER, PDESC_TRANSCRIPT_END_TURN),
                (JKEY_START_LINE, JVAL_INTEGER, PDESC_TRANSCRIPT_START_LINE),
                (JKEY_END_LINE, JVAL_INTEGER, PDESC_TRANSCRIPT_END_LINE),
                (CKEY_MAX_CHARS, JVAL_INTEGER, PDESC_TRANSCRIPT_MAX_CHARS),
            ],
            &[],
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
            | TOOL_TOOL_SEARCH
            | TOOL_MCP_INVOKE
            | TOOL_TRANSCRIPT_SEARCH
            | TOOL_TRANSCRIPT_READ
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
    if tool_name.starts_with(PREFIX_COMPUTER_USE) {
        return ToolDomain::ComputerUse;
    }
    if NETWORK_TOOLS.contains(&tool_name) {
        return ToolDomain::Network;
    }
    if MEMORY_WRITE_TOOLS.contains(&tool_name) {
        return ToolDomain::Memory;
    }
    if EXTERNAL_WRITE_TOOLS.contains(&tool_name) {
        return ToolDomain::ExternalWrite;
    }
    if SYSTEM_TOOLS.contains(&tool_name) {
        return ToolDomain::System;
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
    ToolDomain::ExternalWrite
}

/// Returns whether `role` is authorized to access `domain` at delegation `depth` (fail-closed; `SubAgent` requires `Coordinator` at `depth < MAX_DELEGATION_DEPTH`).
///
/// # Arguments
///
/// - `AgentCoordinationRole` - Active coordination role.
/// - `ToolDomain` - Candidate tool domain.
/// - `u8` - Current sub-agent delegation depth (`0` for root agent).
///
/// # Returns
///
/// - `bool` - `true` when the role may invoke tools in `domain` at `depth`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn is_domain_authorized_for_role_at_depth(
    role: AgentCoordinationRole,
    domain: ToolDomain,
    depth: u8,
) -> bool {
    if domain == ToolDomain::SubAgent {
        return role == AgentCoordinationRole::Coordinator && depth < MAX_DELEGATION_DEPTH;
    }
    if role.is_read_only() {
        return domain.is_read_only_safe();
    }
    if role == AgentCoordinationRole::Coordinator {
        return !matches!(
            domain,
            ToolDomain::WorkspaceWrite
                | ToolDomain::Shell
                | ToolDomain::ComputerUse
                | ToolDomain::ExternalWrite
        );
    }
    true
}

/// Returns whether `role` is authorized to access `domain` at root delegation depth (`0`).
///
/// # Arguments
///
/// - `AgentCoordinationRole` - Active coordination role.
/// - `ToolDomain` - Candidate tool domain.
///
/// # Returns
///
/// - `bool` - `true` when the role may invoke tools in `domain`.
#[cfg(all(test, not(target_arch = "wasm32")))]
#[must_use]
pub(crate) fn is_domain_authorized_for_role(
    role: AgentCoordinationRole,
    domain: ToolDomain,
) -> bool {
    is_domain_authorized_for_role_at_depth(role, domain, 0)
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

/// Builds a monotonic, thread-stable tool manifest locked deterministically from `(role, depth, plugin_tools)` with `expanded_domains` strictly appended after the immutable sorted base prefix for maximum KV-cache hit rate.
///
/// # Arguments
///
/// - `&[Value]` - Full catalog of OpenAI-compatible tool schemas.
/// - `AgentCoordinationRole` - Active agent role governing read/write authorization.
/// - `u8` - Current sub-agent delegation depth (`0` for root agent).
/// - `&str` - Ignored turn prompt text (retained for API compatibility; never used to mutate or reorder tools).
/// - `&[ToolDomain]` - Extra domains explicitly unlocked via `expand_toolset`, appended monotonically after the base prefix.
/// - `&[PluginToolSpec]` - Active plugin tool specs for MCP bridge classification.
///
/// # Returns
///
/// - `ToolFilterOutcome` - Bit-stable base prefix plus monotonically appended expanded schemas, deferred domains, and saved schema token count.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn filter_tools_for_turn_at_depth(
    all_tools: &[Value],
    role: AgentCoordinationRole,
    depth: u8,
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
            let _: bool = base_domains.insert(ToolDomain::SubAgent);
            let _: bool = base_domains.insert(ToolDomain::A2a);
        }
        AgentCoordinationRole::Researcher
        | AgentCoordinationRole::Reviewer
        | AgentCoordinationRole::PlanReadOnly => {}
    }
    base_domains
        .retain(|dom: &ToolDomain| is_domain_authorized_for_role_at_depth(role, *dom, depth));
    let mut ordered_extra_domains: Vec<ToolDomain> = Vec::new();
    for extra in expanded_domains.iter() {
        if is_domain_authorized_for_role_at_depth(role, *extra, depth)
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
        if !is_domain_authorized_for_role_at_depth(role, domain, depth) {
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

/// Builds a monotonic, thread-stable tool manifest at root delegation depth (`0`).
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
#[cfg(all(test, not(target_arch = "wasm32")))]
#[must_use]
pub(crate) fn filter_tools_for_turn(
    all_tools: &[Value],
    role: AgentCoordinationRole,
    prompt_and_context: &str,
    expanded_domains: &[ToolDomain],
    plugin_tools: &[PluginToolSpec],
) -> ToolFilterOutcome {
    filter_tools_for_turn_at_depth(
        all_tools,
        role,
        0,
        prompt_and_context,
        expanded_domains,
        plugin_tools,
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
    if let Some(retired) = args
        .get(CKEY_INVALIDATE_CONSTRAINT)
        .and_then(|v: &Value| v.as_str())
    {
        let reason: &str = args
            .get(CKEY_INVALIDATION_REASON)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("");
        let _: bool = charter.invalidate_constraint(retired, reason);
    }
    if let (Some(prev_dec), Some(next_dec)) = (
        args.get(CKEY_SUPERSEDE_DECISION)
            .and_then(|v: &Value| v.as_str()),
        args.get(CKEY_REPLACEMENT_DECISION)
            .and_then(|v: &Value| v.as_str()),
    ) {
        let reason: &str = args
            .get(CKEY_SUPERSEDE_REASON)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("");
        let _: bool = charter.supersede_decision(prev_dec, next_dec, reason);
    }
    if let Some(question) = args
        .get(CKEY_ADD_OPEN_QUESTION)
        .and_then(|v: &Value| v.as_str())
    {
        let _: bool = charter.add_open_question(question);
    }
    if let Some(question) = args
        .get(CKEY_RESOLVE_OPEN_QUESTION)
        .and_then(|v: &Value| v.as_str())
    {
        let _: bool = charter.resolve_open_question(question);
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

/// Executes the built-in `expand_toolset` escape hatch at `depth`, unlocking requested authorized domains for subsequent rounds.
///
/// # Arguments
///
/// - `AgentCoordinationRole` - Active coordination role enforcing read-only and role boundaries.
/// - `u8` - Current sub-agent delegation depth (`0` for root agent).
/// - `&Value` - Repaired JSON arguments object containing `domains`.
/// - `&mut Vec<ToolDomain>` - Mutable list of dynamically unlocked domains for the turn.
///
/// # Returns
///
/// - `String` - Compact JSON receipt listing unlocked and denied domains.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn execute_expand_toolset_tool_at_depth(
    role: AgentCoordinationRole,
    depth: u8,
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
        if is_domain_authorized_for_role_at_depth(role, dom, depth) {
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
    let mut entries: Vec<(&str, Value)> = vec![
        (JKEY_OK, Value::Bool(!unlocked.is_empty())),
        (CKEY_UNLOCKED, Value::Array(unlocked)),
        (CKEY_DENIED, Value::Array(denied)),
    ];
    if matches!(entries.first(), Some((_, Value::Bool(true)))) {
        entries.push((
            JKEY_HINT,
            Value::String(HINT_EXPAND_TOOLSET_DEFERRED.to_string()),
        ));
    }
    let payload: Value = coord_json_obj(entries);
    to_string(&payload).unwrap_or_else(|_: Error| EMPTY_JSON_OBJ.to_string())
}

/// Executes the built-in `expand_toolset` escape hatch at root delegation depth (`0`).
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
#[cfg(all(test, not(target_arch = "wasm32")))]
#[must_use]
pub(crate) fn execute_expand_toolset_tool(
    role: AgentCoordinationRole,
    args: &Value,
    expanded_domains: &mut Vec<ToolDomain>,
) -> String {
    execute_expand_toolset_tool_at_depth(role, 0, args, expanded_domains)
}

/// Returns `true` when extended tool schemas exceed `64` tools or `min(27_500, 15% * effective_window)` estimated tokens.
///
/// # Arguments
///
/// - `&[Value]` - Extended (MCP and plugin) OpenAI-compatible tool schemas.
/// - `u64` - Effective model context window size in tokens.
///
/// # Returns
///
/// - `bool` - `true` when extended tools should be deferred behind a frozen server-grouped catalog.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn should_defer_extended_tools(extended_tools: &[Value], effective_window: u64) -> bool {
    if extended_tools.len() > DEFERRED_TOOLS_COUNT_THRESHOLD {
        return true;
    }
    let pct_budget: u64 = effective_window.saturating_mul(DEFERRED_TOOLS_WINDOW_PCT) / 100;
    let token_limit: u64 = DEFERRED_TOOLS_MAX_TOKENS.min(pct_budget);
    estimate_tool_schemas_tokens(extended_tools) > token_limit
}

/// Resolves the canonical server or domain group label owning `tool_name`.
///
/// # Arguments
///
/// - `&str` - Tool function identifier.
/// - `&[PluginToolSpec]` - Active plugin tool specs inspected for MCP bridge metadata.
///
/// # Returns
///
/// - `String` - Logical MCP server name or canonical [`ToolDomain`] token.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn tool_server_group(tool_name: &str, plugin_tools: &[PluginToolSpec]) -> String {
    if let Some(spec) = plugin_tools
        .iter()
        .find(|item: &&PluginToolSpec| item.get_name() == tool_name)
        && let Some(DynamicToolTransport::McpBridge { server_name, .. }) = spec.transport_ref()
    {
        let clean: &str = server_name.trim();
        if !clean.is_empty() {
            return clean.to_string();
        }
    }
    if let Some(rest) = tool_name.strip_prefix(MCP_TOOL_PREFIX_DOUBLE)
        && let Some((server, _)) = rest.split_once(MCP_DOUBLE_UNDERSCORE_SEP)
        && !server.is_empty()
    {
        return server.to_string();
    }
    if let Some(rest) = tool_name.strip_prefix(MCP_TOOL_PREFIX_SINGLE)
        && let Some((server, _)) = rest.split_once('_')
        && !server.is_empty()
    {
        return server.to_string();
    }
    classify_tool_domain(tool_name, plugin_tools)
        .as_str()
        .to_string()
}

/// Estimates prompt tokens for a character count using [`COORD_CHARS_PER_TOKEN`].
///
/// # Arguments
///
/// - `usize` - Total Unicode scalar count.
///
/// # Returns
///
/// - `usize` - Rounded-up estimated token count.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn estimate_catalog_tokens(chars: usize) -> usize {
    chars.div_ceil(COORD_CHARS_PER_TOKEN)
}

/// Builds a deterministic, canonically sorted server-grouped catalog using strict all-or-count per-server lines capped at `max_tokens`.
///
/// # Arguments
///
/// - `&[Value]` - Deferred OpenAI-compatible tool schemas.
/// - `&[PluginToolSpec]` - Active plugin tool specs for MCP bridge server grouping.
/// - `usize` - Maximum estimated token budget (typically [`DEFERRED_CATALOG_MAX_TOKENS`]).
///
/// # Returns
///
/// - `String` - Frozen catalog block where each server either lists all its tool names or collapses to a single count line.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_frozen_tool_catalog(
    deferred_tools: &[Value],
    plugin_tools: &[PluginToolSpec],
    max_tokens: usize,
) -> String {
    if deferred_tools.is_empty() || max_tokens == 0 {
        return String::new();
    }
    let mut grouped: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for schema in deferred_tools.iter() {
        let name: &str = schema_tool_name(schema);
        if name.is_empty() {
            continue;
        }
        let server: String = tool_server_group(name, plugin_tools);
        grouped.entry(server).or_default().push(name.to_string());
    }
    if grouped.is_empty() {
        return String::new();
    }
    let max_chars: usize = max_tokens.saturating_mul(COORD_CHARS_PER_TOKEN);
    let header_chars: usize = DEFERRED_CATALOG_HEADER.chars().count();
    if header_chars > max_chars {
        return DEFERRED_CATALOG_HEADER.chars().take(max_chars).collect();
    }
    let mut used_chars: usize = header_chars;
    let mut rendered: Vec<String> = Vec::with_capacity(grouped.len() + 1);
    let mut expanded_candidates: Vec<String> = Vec::with_capacity(grouped.len());
    let mut included_counts: Vec<usize> = Vec::with_capacity(grouped.len());
    let mut omitted_servers: usize = 0;
    let mut omitted_tools: usize = 0;
    for (server, mut names) in grouped.into_iter() {
        names.sort();
        names.dedup();
        let count: usize = names.len();
        let collapsed: String = format!("- {server} ({count} tools; server=\"{server}\")");
        let expanded: String = format!("- {server}: {}", names.join(", "));
        let line_cost: usize = 1 + collapsed.chars().count();
        if omitted_servers == 0 && estimate_catalog_tokens(used_chars + line_cost) <= max_tokens {
            used_chars = used_chars.saturating_add(line_cost);
            rendered.push(collapsed);
            expanded_candidates.push(expanded);
            included_counts.push(count);
        } else {
            omitted_servers = omitted_servers.saturating_add(1);
            omitted_tools = omitted_tools.saturating_add(count);
        }
    }
    if omitted_servers > 0 {
        loop {
            let footer: String = format!(
                "- ... (+{omitted_servers} servers, {omitted_tools} tools; use tool_search)"
            );
            let footer_cost: usize = 1 + footer.chars().count();
            if estimate_catalog_tokens(used_chars + footer_cost) <= max_tokens {
                rendered.push(footer);
                break;
            }
            let Some(removed_line) = rendered.pop() else {
                break;
            };
            let removed_count: usize = included_counts.pop().unwrap_or(0);
            used_chars = used_chars.saturating_sub(1 + removed_line.chars().count());
            omitted_servers = omitted_servers.saturating_add(1);
            omitted_tools = omitted_tools.saturating_add(removed_count);
        }
    } else {
        for (slot, full_line) in rendered.iter_mut().zip(expanded_candidates) {
            let old_len: usize = slot.chars().count();
            let new_len: usize = full_line.chars().count();
            let next_chars: usize = used_chars.saturating_sub(old_len).saturating_add(new_len);
            if estimate_catalog_tokens(next_chars) <= max_tokens {
                *slot = full_line;
                used_chars = next_chars;
            }
        }
    }
    let mut out_lines: Vec<String> = Vec::with_capacity(rendered.len() + 1);
    out_lines.push(DEFERRED_CATALOG_HEADER.to_string());
    out_lines.extend(rendered);
    out_lines.join("\n")
}

/// Extracts the description string from an OpenAI-format JSON tool schema value.
///
/// # Arguments
///
/// - `&Value` - Tool schema object.
///
/// # Returns
///
/// - `&str` - Tool description or empty string.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn schema_tool_description(schema: &Value) -> &str {
    schema
        .get(JKEY_FUNCTION)
        .and_then(|f: &Value| f.get(JKEY_DESCRIPTION))
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("")
}

/// Joins sorted parameter property names of an OpenAI-format tool schema into a searchable string.
///
/// # Arguments
///
/// - `&Value` - Tool schema object.
///
/// # Returns
///
/// - `String` - Space-separated parameter names.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn schema_param_names_text(schema: &Value) -> String {
    let Some(props) = schema
        .get(JKEY_FUNCTION)
        .and_then(|f: &Value| f.get(JKEY_PARAMETERS))
        .and_then(|p: &Value| p.get(JKEY_PROPERTIES))
        .and_then(|m: &Value| m.as_object())
    else {
        return String::new();
    };
    let mut keys: Vec<&str> = props.keys().map(String::as_str).collect();
    keys.sort();
    keys.join(" ")
}

/// Executes `tool_search`, returning ranked matching authorized tools (with schemas strictly inside the JSON result) without mutating top-level `tools`.
///
/// # Arguments
///
/// - `&[Value]` - Full catalog of OpenAI-compatible tool schemas.
/// - `AgentCoordinationRole` - Active coordination role governing authorization.
/// - `u8` - Current sub-agent delegation depth (`0` for root agent).
/// - `&Value` - Parsed `tool_search` arguments object.
/// - `&[PluginToolSpec]` - Active plugin tool specs for MCP server grouping and classification.
///
/// # Returns
///
/// - `String` - Compact JSON tool result payload with paginated matches and optional inline schemas.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn execute_tool_search_tool(
    all_tools: &[Value],
    role: AgentCoordinationRole,
    depth: u8,
    args: &Value,
    plugin_tools: &[PluginToolSpec],
) -> String {
    let query: &str = args
        .get(JKEY_QUERY)
        .and_then(|v: &Value| v.as_str())
        .map(str::trim)
        .unwrap_or("");
    let server_filter: String = args
        .get(CKEY_SERVER)
        .and_then(|v: &Value| v.as_str())
        .map(|s: &str| s.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let prefix_filter: String = args
        .get(CKEY_PREFIX)
        .and_then(|v: &Value| v.as_str())
        .map(|s: &str| s.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let limit: usize = args
        .get(JKEY_LIMIT)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(DEFAULT_TOOL_SEARCH_LIMIT as u64)
        .clamp(1, MAX_TOOL_SEARCH_LIMIT as u64) as usize;
    let offset: usize = args
        .get(CKEY_OFFSET)
        .and_then(|v: &Value| v.as_u64())
        .unwrap_or(0) as usize;
    let include_schemas: bool = args
        .get(CKEY_INCLUDE_SCHEMAS)
        .and_then(|v: &Value| v.as_bool())
        .unwrap_or(true);
    let mut candidates: Vec<&Value> = Vec::new();
    for schema in all_tools.iter() {
        let name: &str = schema_tool_name(schema);
        if name.is_empty() {
            continue;
        }
        let domain: ToolDomain = classify_tool_domain(name, plugin_tools);
        if !is_domain_authorized_for_role_at_depth(role, domain, depth) {
            continue;
        }
        if !prefix_filter.is_empty() && !name.to_ascii_lowercase().starts_with(&prefix_filter) {
            continue;
        }
        if !server_filter.is_empty() {
            let group: String = tool_server_group(name, plugin_tools);
            if !group.eq_ignore_ascii_case(&server_filter) {
                continue;
            }
        }
        candidates.push(schema);
    }
    candidates.sort_by(|a: &&Value, b: &&Value| schema_tool_name(a).cmp(schema_tool_name(b)));
    let servers: Vec<String> = candidates
        .iter()
        .map(|s: &&Value| tool_server_group(schema_tool_name(s), plugin_tools))
        .collect();
    let params_texts: Vec<String> = candidates
        .iter()
        .map(|s: &&Value| schema_param_names_text(s))
        .collect();
    let ranked_indices: Vec<usize> = if query.is_empty() {
        (0..candidates.len()).collect()
    } else {
        let docs: Vec<Vec<(&str, f64)>> = candidates
            .iter()
            .enumerate()
            .map(|(idx, s): (usize, &&Value)| {
                vec![
                    (schema_tool_name(s), TOOL_SEARCH_WEIGHT_NAME),
                    (servers[idx].as_str(), TOOL_SEARCH_WEIGHT_SERVER),
                    (schema_tool_description(s), TOOL_SEARCH_WEIGHT_DESC),
                    (params_texts[idx].as_str(), TOOL_SEARCH_WEIGHT_PARAMS),
                ]
            })
            .collect();
        let mut score_map: HashMap<usize, f64> = score_weighted_texts_bm25(&docs, query)
            .into_iter()
            .collect();
        let mut sparse_router: SparseIndexRouter = SparseIndexRouter::new();
        for (idx, s) in candidates.iter().enumerate() {
            let id_str: String = idx.to_string();
            let doc_text: String = format!(
                "{} {} {} {}",
                schema_tool_name(s),
                servers[idx],
                schema_tool_description(s),
                params_texts[idx]
            );
            sparse_router.upsert(&id_str, &doc_text);
        }
        let sparse_hits: Vec<SparseSearchHit> =
            sparse_router.query(query, TOOL_SEARCH_SPARSE_MIN_OVERLAP, candidates.len());
        for hit in sparse_hits.iter() {
            if hit.get_score_bps() < TOOL_SEARCH_SPARSE_MIN_SCORE_BPS {
                continue;
            }
            if let Ok(idx) = hit.get_id().parse::<usize>() {
                let sparse_boost: f64 = (f64::from(hit.get_score_bps())
                    / TOOL_SEARCH_SPARSE_BPS_DIVISOR)
                    * TOOL_SEARCH_WEIGHT_SPARSE;
                let slot: &mut f64 = score_map.entry(idx).or_insert(0.0);
                *slot += sparse_boost;
            }
        }
        let query_lower: String = query.to_ascii_lowercase();
        for (idx, s) in candidates.iter().enumerate() {
            let name: &str = schema_tool_name(s);
            let boost: f64 = if name.eq_ignore_ascii_case(query) {
                TOOL_SEARCH_EXACT_BOOST
            } else if name.to_ascii_lowercase().contains(&query_lower) {
                TOOL_SEARCH_SUBSTR_BOOST
            } else {
                0.0
            };
            if boost > 0.0 {
                let slot: &mut f64 = score_map.entry(idx).or_insert(0.0);
                *slot += boost;
            }
        }
        let mut scored: Vec<(usize, f64)> = score_map.into_iter().collect();
        scored.sort_by(|a: &(usize, f64), b: &(usize, f64)| {
            b.1.total_cmp(&a.1).then_with(|| {
                schema_tool_name(candidates[a.0]).cmp(schema_tool_name(candidates[b.0]))
            })
        });
        scored
            .into_iter()
            .map(|(idx, _): (usize, f64)| idx)
            .collect()
    };
    let total_matches: usize = ranked_indices.len();
    let mut hits: Vec<Value> = Vec::new();
    for idx in ranked_indices.into_iter().skip(offset).take(limit) {
        let schema: &Value = candidates[idx];
        let name: &str = schema_tool_name(schema);
        let domain: ToolDomain = classify_tool_domain(name, plugin_tools);
        let mut entry: Vec<(&str, Value)> = vec![
            (JKEY_NAME, Value::String(name.to_string())),
            (CKEY_SERVER, Value::String(servers[idx].clone())),
            (CKEY_DOMAIN, Value::String(domain.as_str().to_string())),
            (
                JKEY_DESCRIPTION,
                Value::String(schema_tool_description(schema).to_string()),
            ),
        ];
        if include_schemas {
            entry.push((CKEY_SCHEMA, schema.clone()));
        }
        hits.push(coord_json_obj(entry));
    }
    let returned: usize = hits.len();
    let payload: Value = coord_json_obj(vec![
        (JKEY_OK, Value::Bool(true)),
        (CKEY_TOTAL_MATCHES, Value::from(total_matches)),
        (CKEY_OFFSET, Value::from(offset)),
        (JKEY_LIMIT, Value::from(limit)),
        (CKEY_RETURNED, Value::from(returned)),
        (JKEY_TOOLS, Value::Array(hits)),
    ]);
    to_string(&payload).unwrap_or_else(|_: Error| EMPTY_JSON_OBJ.to_string())
}

/// Losslessly coerces JSON arguments against `parameters_schema` without precision loss, truncation, or ambiguous fabrication.
///
/// # Arguments
///
/// - `&Value` - Candidate JSON argument value.
/// - `&Value` - JSON Schema describing the expected value type and nested structure.
///
/// # Returns
///
/// - `(Value, bool)` - Coerced JSON value and `true` when at least one transformation occurred.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn coerce_args_lossless(args: &Value, parameters_schema: &Value) -> (Value, bool) {
    let explicit_type: &str = parameters_schema
        .get(JKEY_TYPE)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("");
    let schema_type: &str = if explicit_type.is_empty()
        && parameters_schema
            .get(JKEY_PROPERTIES)
            .is_some_and(Value::is_object)
    {
        JVAL_OBJECT
    } else {
        explicit_type
    };
    if schema_type == JVAL_OBJECT {
        if let Value::String(raw) = args
            && let Ok(parsed) = from_str::<Value>(raw.trim())
            && parsed.is_object()
        {
            let (inner, _): (Value, bool) = coerce_args_lossless(&parsed, parameters_schema);
            return (inner, true);
        }
        if let Value::Object(map) = args {
            let props: Option<&Map<String, Value>> = parameters_schema
                .get(JKEY_PROPERTIES)
                .and_then(Value::as_object);
            let mut out: Map<String, Value> = Map::with_capacity(map.len());
            let mut changed: bool = false;
            for (key, val) in map.iter() {
                if let Some(prop_schema) = props.and_then(|p: &Map<String, Value>| p.get(key)) {
                    let (coerced_val, did_change): (Value, bool) =
                        coerce_args_lossless(val, prop_schema);
                    if did_change {
                        changed = true;
                    }
                    let _: Option<Value> = out.insert(key.clone(), coerced_val);
                } else {
                    let _: Option<Value> = out.insert(key.clone(), val.clone());
                }
            }
            return (Value::Object(out), changed);
        }
        return (args.clone(), false);
    }
    if schema_type == JVAL_ARRAY {
        let item_schema: &Value = parameters_schema.get(CKEY_ITEMS).unwrap_or(&Value::Null);
        if let Value::String(raw) = args
            && let Ok(parsed) = from_str::<Value>(raw.trim())
            && parsed.is_array()
        {
            let (inner, _): (Value, bool) = coerce_args_lossless(&parsed, parameters_schema);
            return (inner, true);
        }
        if let Value::Object(map) = args
            && map.len() == 1
            && let Some((_, sole)) = map.iter().next()
            && sole.is_array()
        {
            let (inner, _): (Value, bool) = coerce_args_lossless(sole, parameters_schema);
            return (inner, true);
        }
        if let Value::Array(items) = args {
            let mut out: Vec<Value> = Vec::with_capacity(items.len());
            let mut changed: bool = false;
            for item in items.iter() {
                let (coerced_item, did_change): (Value, bool) =
                    coerce_args_lossless(item, item_schema);
                if did_change {
                    changed = true;
                }
                out.push(coerced_item);
            }
            return (Value::Array(out), changed);
        }
        return (args.clone(), false);
    }
    if schema_type == JVAL_INTEGER {
        if let Value::String(raw) = args {
            let trimmed: &str = raw.trim();
            if let Ok(signed) = trimmed.parse::<i64>()
                && signed.to_string() == trimmed
            {
                return (Value::from(signed), true);
            }
            if let Ok(unsigned) = trimmed.parse::<u64>()
                && unsigned.to_string() == trimmed
            {
                return (Value::from(unsigned), true);
            }
        }
        return (args.clone(), false);
    }
    if schema_type == JVAL_NUMBER {
        if let Value::String(raw) = args {
            let trimmed: &str = raw.trim();
            if let Ok(Value::Number(num)) = from_str::<Value>(trimmed)
                && num.to_string() == trimmed
            {
                return (Value::Number(num), true);
            }
        }
        return (args.clone(), false);
    }
    if schema_type == JVAL_BOOLEAN {
        if let Value::String(raw) = args {
            let trimmed: &str = raw.trim();
            if trimmed == COERCE_BOOL_TRUE {
                return (Value::Bool(true), true);
            }
            if trimmed == COERCE_BOOL_FALSE {
                return (Value::Bool(false), true);
            }
        }
        return (args.clone(), false);
    }
    (args.clone(), false)
}

/// Formats a structured JSON error payload returned by `mcp_invoke` preparation.
///
/// # Arguments
///
/// - `&str` - Machine-readable error code.
/// - `&str` - Target tool name (may be empty).
/// - `&str` - Human-readable diagnostic message.
///
/// # Returns
///
/// - `String` - Compact JSON error object string.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn format_tool_invoke_error(code: &str, tool_name: &str, message: &str) -> String {
    let payload: Value = coord_json_obj(vec![
        (JKEY_OK, Value::Bool(false)),
        (JKEY_ERROR, Value::String(code.to_string())),
        (JKEY_TOOL, Value::String(tool_name.to_string())),
        (JKEY_MESSAGE, Value::String(message.to_string())),
    ]);
    to_string(&payload).unwrap_or_else(|_: Error| EMPTY_JSON_OBJ.to_string())
}

/// Formats the structured `tool_unavailable_pending_compact` JSON error when a frozen catalog tool was removed from the live server.
///
/// # Arguments
///
/// - `&str` - Frozen tool function name that is no longer live.
/// - `&str` - Server or domain group owning the tool.
///
/// # Returns
///
/// - `String` - Compact JSON error advising `/compact` or `/compact refresh` without mutating the cache prefix.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn format_tool_unavailable_pending_compact(
    tool_name: &str,
    server_name: &str,
) -> String {
    let payload: Value = coord_json_obj(vec![
        (JKEY_OK, Value::Bool(false)),
        (
            JKEY_ERROR,
            Value::String(TOOL_ERR_UNAVAILABLE_PENDING_COMPACT.to_string()),
        ),
        (JKEY_TOOL, Value::String(tool_name.to_string())),
        (CKEY_SERVER, Value::String(server_name.to_string())),
        (
            JKEY_HINT,
            Value::String(HINT_TOOL_UNAVAILABLE_PENDING_COMPACT.to_string()),
        ),
    ]);
    to_string(&payload).unwrap_or_else(|_: Error| EMPTY_JSON_OBJ.to_string())
}

/// Validates, authorizes, checks live availability, and losslessly coerces arguments for an `mcp_invoke` call.
///
/// # Arguments
///
/// - `&[Value]` - Frozen catalog of OpenAI-compatible tool schemas.
/// - `Option<&HashSet<String>>` - Optional live tool name set detecting frozen-but-removed tools.
/// - `AgentCoordinationRole` - Active agent role governing domain authorization.
/// - `u8` - Current sub-agent delegation depth (`0` for root agent).
/// - `&Value` - Parsed `mcp_invoke` arguments object.
/// - `&[PluginToolSpec]` - Active plugin tool specs for MCP server grouping and classification.
///
/// # Returns
///
/// - `Result<PreparedMcpInvoke, String>` - Ready invocation payload or structured JSON error string.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn prepare_mcp_invoke_call(
    all_tools: &[Value],
    live_tool_names: Option<&HashSet<String>>,
    role: AgentCoordinationRole,
    depth: u8,
    args: &Value,
    plugin_tools: &[PluginToolSpec],
) -> Result<PreparedMcpInvoke, String> {
    let raw_name: &str = args
        .get(JKEY_TOOL)
        .or_else(|| args.get(JKEY_NAME))
        .and_then(|v: &Value| v.as_str())
        .map(str::trim)
        .unwrap_or("");
    if raw_name.is_empty() {
        return Err(format_tool_invoke_error(
            TOOL_ERR_INVALID_ARGS,
            "",
            ERR_INVOKE_MISSING_TOOL,
        ));
    }
    if raw_name == TOOL_MCP_INVOKE {
        return Err(format_tool_invoke_error(
            TOOL_ERR_INVALID_ARGS,
            raw_name,
            ERR_INVOKE_RECURSIVE,
        ));
    }
    let Some(schema) = all_tools
        .iter()
        .find(|item: &&Value| schema_tool_name(item) == raw_name)
    else {
        return Err(format_tool_invoke_error(
            TOOL_ERR_NOT_FOUND,
            raw_name,
            MSG_TOOL_NOT_FOUND,
        ));
    };
    let domain: ToolDomain = classify_tool_domain(raw_name, plugin_tools);
    if !is_domain_authorized_for_role_at_depth(role, domain, depth) {
        return Err(format_tool_invoke_error(
            TOOL_ERR_UNAUTHORIZED,
            raw_name,
            MSG_TOOL_UNAUTHORIZED,
        ));
    }
    let server_name: String = tool_server_group(raw_name, plugin_tools);
    if let Some(live) = live_tool_names
        && !live.contains(raw_name)
    {
        return Err(format_tool_unavailable_pending_compact(
            raw_name,
            &server_name,
        ));
    }
    let raw_args: Value = match args.get(JKEY_ARGUMENTS) {
        None | Some(Value::Null) => Value::Object(Map::new()),
        Some(val @ Value::Object(_)) => val.clone(),
        Some(Value::String(raw_str)) => {
            let trimmed: &str = raw_str.trim();
            if trimmed.is_empty() {
                Value::Object(Map::new())
            } else {
                match from_str::<Value>(trimmed) {
                    Ok(parsed @ Value::Object(_)) => parsed,
                    _ => {
                        return Err(format_tool_invoke_error(
                            TOOL_ERR_INVALID_ARGS,
                            raw_name,
                            ERR_INVOKE_BAD_ARGUMENTS,
                        ));
                    }
                }
            }
        }
        Some(_) => {
            return Err(format_tool_invoke_error(
                TOOL_ERR_INVALID_ARGS,
                raw_name,
                ERR_INVOKE_BAD_ARGUMENTS,
            ));
        }
    };
    let params_schema: &Value = schema
        .get(JKEY_FUNCTION)
        .and_then(|f: &Value| f.get(JKEY_PARAMETERS))
        .unwrap_or(&Value::Null);
    let (coerced_args, was_coerced): (Value, bool) = coerce_args_lossless(&raw_args, params_schema);
    let arguments_json: String =
        to_string(&coerced_args).unwrap_or_else(|_: Error| EMPTY_JSON_OBJ.to_string());
    Ok(PreparedMcpInvoke::new(
        raw_name.to_string(),
        server_name,
        coerced_args,
        arguments_json,
        was_coerced,
    ))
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

/// Evaluates the fiscal budget tier using [`CompactionWindowBudget`] (default `80%` threshold, preserving explicit overrides) for the given `retrieval_enabled` posture.
///
/// # Arguments
///
/// - `u8` - Current context window occupancy percentage (`0..=100`).
/// - `u8` - Configured auto-compaction threshold percentage.
/// - `bool` - Whether archived `transcript_search`/`transcript_read` retrieval is active.
///
/// # Returns
///
/// - `BudgetTier` - Active budget tier (`Normal`, `AggressiveFold`, or `CompactRequired`).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn evaluate_budget_tier_for_retrieval(
    occupancy_pct: u8,
    compact_threshold_pct: u8,
    retrieval_enabled: bool,
) -> BudgetTier {
    let budget: CompactionWindowBudget =
        CompactionWindowBudget::compute(100, 0, retrieval_enabled, compact_threshold_pct);
    evaluate_budget_tier(occupancy_pct, budget.get_soft_threshold_pct())
}

/// Executes `transcript_search` against the thread's persisted archived transcript bundle in `data_dir`.
///
/// # Arguments
///
/// - `Option<&Path>` - Persistent agent data directory (`None` for ephemeral sessions without retrieval).
/// - `&str` - Owning conversation thread identifier.
/// - `&Value` - Parsed `transcript_search` arguments object.
///
/// # Returns
///
/// - `String` - Compact JSON tool result containing ranked `hits` and available `segments`, or an error payload.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn execute_transcript_search_tool(
    data_dir: Option<&Path>,
    thread_id: &str,
    args: &Value,
) -> String {
    let Some(dir) = data_dir else {
        return to_string(&coord_json_obj(vec![
            (JKEY_OK, Value::Bool(false)),
            (
                JKEY_ERROR,
                Value::String(ERR_TRANSCRIPT_ARCHIVE_UNAVAILABLE.to_string()),
            ),
        ]))
        .unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string());
    };
    let clean_tid: &str = if thread_id.trim().is_empty() {
        DEFAULT_TRANSCRIPT_THREAD_ID
    } else {
        thread_id.trim()
    };
    let bundle: ArchivedTranscriptBundle = load_archived_transcript_bundle(dir, clean_tid);
    let query: &str = args
        .get(JKEY_QUERY)
        .and_then(|v: &Value| v.as_str())
        .unwrap_or("");
    let seg_filter: Option<&str> = args.get(CKEY_SEGMENT_ID).and_then(|v: &Value| v.as_str());
    let limit: usize = args
        .get(JKEY_LIMIT)
        .and_then(|v: &Value| v.as_u64())
        .map(|n: u64| n as usize)
        .unwrap_or(0);
    let hits: Vec<Value> = search_archived_transcript(&bundle, query, seg_filter, limit)
        .into_iter()
        .map(|hit: TranscriptSearchHit| {
            coord_json_obj(vec![
                (CKEY_SEGMENT_ID, Value::String(hit.get_segment_id().clone())),
                (CKEY_TURN_INDEX, Value::from(hit.get_turn_index())),
                (CKEY_ROLE, Value::String(hit.get_role().clone())),
                (CKEY_SCORE, Value::from(hit.get_score())),
                (CKEY_SNIPPET, Value::String(hit.get_snippet().clone())),
            ])
        })
        .collect();
    let segments: Vec<Value> = list_archived_transcript_segments(&bundle);
    to_string(&coord_json_obj(vec![
        (JKEY_OK, Value::Bool(true)),
        (CKEY_RETURNED, Value::from(hits.len())),
        (CKEY_HITS, Value::Array(hits)),
        (CKEY_SEGMENTS, Value::Array(segments)),
    ]))
    .unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
}

/// Executes `transcript_read` against the thread's persisted archived transcript bundle in `data_dir`.
///
/// # Arguments
///
/// - `Option<&Path>` - Persistent agent data directory (`None` for ephemeral sessions without retrieval).
/// - `&str` - Owning conversation thread identifier.
/// - `&Value` - Parsed `transcript_read` arguments object.
///
/// # Returns
///
/// - `String` - Compact JSON tool result containing bounded archived `content` and counts, or an error payload.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn execute_transcript_read_tool(
    data_dir: Option<&Path>,
    thread_id: &str,
    args: &Value,
) -> String {
    let Some(dir) = data_dir else {
        return to_string(&coord_json_obj(vec![
            (JKEY_OK, Value::Bool(false)),
            (
                JKEY_ERROR,
                Value::String(ERR_TRANSCRIPT_ARCHIVE_UNAVAILABLE.to_string()),
            ),
        ]))
        .unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string());
    };
    let clean_tid: &str = if thread_id.trim().is_empty() {
        DEFAULT_TRANSCRIPT_THREAD_ID
    } else {
        thread_id.trim()
    };
    let bundle: ArchivedTranscriptBundle = load_archived_transcript_bundle(dir, clean_tid);
    let seg_id: Option<&str> = args.get(CKEY_SEGMENT_ID).and_then(|v: &Value| v.as_str());
    let start_turn: Option<usize> = args
        .get(CKEY_START_TURN)
        .and_then(|v: &Value| v.as_u64())
        .map(|n: u64| n as usize);
    let end_turn: Option<usize> = args
        .get(CKEY_END_TURN)
        .and_then(|v: &Value| v.as_u64())
        .map(|n: u64| n as usize);
    let start_line: usize = args
        .get(JKEY_START_LINE)
        .and_then(|v: &Value| v.as_u64())
        .map(|n: u64| n as usize)
        .unwrap_or(0);
    let end_line: usize = args
        .get(JKEY_END_LINE)
        .and_then(|v: &Value| v.as_u64())
        .map(|n: u64| n as usize)
        .unwrap_or(0);
    let max_chars: usize = args
        .get(CKEY_MAX_CHARS)
        .and_then(|v: &Value| v.as_u64())
        .map(|n: u64| n as usize)
        .unwrap_or(0);
    let payload: Value = match read_archived_transcript(
        &bundle,
        seg_id,
        (start_turn, end_turn),
        (start_line, end_line),
        max_chars,
    ) {
        Ok(val) => val,
        Err(err_msg) => coord_json_obj(vec![
            (JKEY_OK, Value::Bool(false)),
            (JKEY_ERROR, Value::String(err_msg)),
        ]),
    };
    to_string(&payload).unwrap_or_else(|_| EMPTY_JSON_OBJ.to_string())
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
#[cfg(all(test, not(target_arch = "wasm32")))]
#[must_use]
pub(crate) fn compact_llm_messages_with_charter(
    messages: &[LlmChatMessage],
    charter: &mut TaskCharter,
    keep_recent: usize,
) -> (Vec<LlmChatMessage>, u64) {
    compact_llm_messages_with_charter_and_archive(messages, charter, keep_recent, None, "")
}

/// Compacts older non-system messages while preserving `charter` and optionally archiving compacted turns to `archive_target` with a summary retrieval pointer.
///
/// # Arguments
///
/// - `&[LlmChatMessage]` - Ordered conversation message sequence.
/// - `&mut TaskCharter` - Mutable session charter updated with compaction count.
/// - `usize` - Minimum recent non-system messages retained verbatim.
/// - `Option<(&Path, &str, u64)>` - Optional `(data_dir, thread_id, now_epoch_ms)` target persisting `older` turns before replacement.
/// - `&str` - Compaction trigger label stored in archived segment metadata.
///
/// # Returns
///
/// - `(Vec<LlmChatMessage>, u64)` - Compacted conversation sequence and estimated tokens saved.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn compact_llm_messages_with_charter_and_archive(
    messages: &[LlmChatMessage],
    charter: &mut TaskCharter,
    keep_recent: usize,
    archive_target: Option<(&Path, &str, u64)>,
    trigger: &str,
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
    let archived_pointer: Option<String> =
        archive_target.and_then(|(data_dir, thread_id, now_ms): (&Path, &str, u64)| {
            let entries: Vec<ArchivedTranscriptEntry> =
                transcript_entries_from_llm_messages(older, 0);
            append_archived_transcript_segment(data_dir, thread_id, trigger, entries, now_ms)
                .ok()
                .map(|seg: ArchivedTranscriptSegment| format_transcript_archive_pointer(&seg))
        });
    let before_tokens: u64 = estimate_messages_tokens(older);
    charter.record_compaction();
    let mut summary_parts: Vec<String> = vec![format!(
        "{COMPACT_LLM_SUMMARY_PREFIX} Summarized {} earlier message(s); kept {} recent message(s).",
        older.len(),
        recent.len()
    )];
    if let Some(pointer) = archived_pointer {
        summary_parts.push(pointer);
    }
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

/// Strips `ws_root` (or its canonicalized path) from an absolute `raw_path`, returning the workspace-relative remainder when `raw_path` resides inside the workspace.
///
/// # Arguments
///
/// - `&Path` - Active workspace root directory.
/// - `&str` - Trimmed absolute candidate path supplied by a tool call.
///
/// # Returns
///
/// - `Option<String>` - Relative path inside `ws_root`, or `None` when outside `ws_root`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn strip_workspace_root_prefix(ws_root: &Path, raw_path: &str) -> Option<String> {
    let canon_root: PathBuf = canonicalize_with_leaf(ws_root, Path::new("")).ok()?;
    let canon_candidate: PathBuf = canonicalize_with_leaf(ws_root, Path::new(raw_path)).ok()?;
    if !path_starts_with_normalized(&canon_candidate, &canon_root) {
        return None;
    }
    let root_count: usize = canon_root.components().count();
    let mut rel: PathBuf = PathBuf::new();
    for comp in canon_candidate.components().skip(root_count) {
        rel.push(comp.as_os_str());
    }
    let rel_str: String = rel.to_string_lossy().into_owned();
    if !is_safe_workspace_rel_path(&rel_str) {
        return None;
    }
    Some(rel_str)
}

/// Validates whether a workspace-relative path is free of null bytes, root prefixes, and parent-directory traversal segments.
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
        if matches!(
            comp,
            Component::ParentDir | Component::RootDir | Component::Prefix(_)
        ) {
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
    let (mut repaired, _initial_compact, mut was_repaired): (Value, String, bool) =
        repair_tool_call_arguments_tracked(tool_name, raw_args_json);
    if is_workspace_path_tool(tool_name)
        && let Some(obj) = repaired.as_object_mut()
        && let Some(raw_path) = obj
            .get(JKEY_PATH)
            .and_then(|v: &Value| v.as_str())
            .map(str::to_string)
    {
        let trimmed_path: &str = raw_path.trim();
        if !trimmed_path.is_empty() {
            if Path::new(trimmed_path).is_absolute() {
                let ws_root: PathBuf = engine.workspace_root();
                if let Some(rel_path) = strip_workspace_root_prefix(&ws_root, trimmed_path) {
                    let norm_path: String = normalize_lease_path(&rel_path);
                    let _: Option<Value> =
                        obj.insert(JKEY_PATH.to_string(), Value::String(norm_path));
                    was_repaired = true;
                }
            } else {
                let norm_path: String = normalize_lease_path(trimmed_path);
                if norm_path != raw_path {
                    let _: Option<Value> =
                        obj.insert(JKEY_PATH.to_string(), Value::String(norm_path.clone()));
                    let trivial_dot_or_slash: bool = trimmed_path == "."
                        || trimmed_path.trim_start_matches("./").trim_end_matches('/') == norm_path;
                    if !trivial_dot_or_slash {
                        was_repaired = true;
                    }
                }
            }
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
        .set_token_budget(DEFAULT_WORK_CONTRACT_TOKEN_BUDGET)
        .set_charter_context(charter.render_worker_summary(DEFAULT_WORKER_CHARTER_MAX_TOKENS));
    contract
}

/// Formats a sub-agent's identity, role, custom prompt, and optional read-only directive block.
///
/// # Arguments
///
/// - `&SubAgentProfile` - Sanitized sub-agent profile supplying optional custom system prompt and read-only flag.
/// - `&WorkContract` - Scoped work order for this sub-agent.
///
/// # Returns
///
/// - `String` - Formatted directive text.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn format_subagent_role_directive(clean: &SubAgentProfile, contract: &WorkContract) -> String {
    let mut sys_parts: Vec<String> = Vec::new();
    if !clean.get_system_prompt().is_empty() {
        sys_parts.push(clean.get_system_prompt().clone());
    }
    sys_parts.push(format!(
        "Sub-agent @{} | Role: {}",
        contract.get_agent_name(),
        contract.get_role().display_name()
    ));
    if contract.get_role().is_read_only() || clean.get_read_only() {
        sys_parts.push(CONTRACT_READONLY_DIRECTIVE.to_string());
    }
    sys_parts.join("\n")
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
    let directive: String = format_subagent_role_directive(&clean, contract);
    let user_body: String = format!(
        "Task: {}\n{}",
        contract.get_task_id(),
        contract.render_scoped_prompt()
    );
    vec![
        LlmChatMessage::new(LlmMessageRole::System, directive),
        LlmChatMessage::new(LlmMessageRole::User, user_body),
    ]
}

/// Builds a single `[User]` LLM message carrying both the sub-agent role directive and scoped [`WorkContract`] so a child sharing its parent's frozen prompt snapshot preserves a byte-identical leading `system` and `tools` KV-cache prefix.
///
/// # Arguments
///
/// - `&SubAgentProfile` - Sub-agent profile supplying optional custom system prompt.
/// - `&WorkContract` - Scoped work order for this sub-agent.
///
/// # Returns
///
/// - `Vec<LlmChatMessage>` - Single `[User]` message containing role directive and contract details.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_subagent_user_messages_from_contract(
    profile: &SubAgentProfile,
    contract: &WorkContract,
) -> Vec<LlmChatMessage> {
    let clean: SubAgentProfile = profile.sanitized();
    let directive: String = format_subagent_role_directive(&clean, contract);
    let user_body: String = format!(
        "{directive}\n\nTask: {}\n{}",
        contract.get_task_id(),
        contract.render_scoped_prompt()
    );
    vec![LlmChatMessage::new(LlmMessageRole::User, user_body)]
}
