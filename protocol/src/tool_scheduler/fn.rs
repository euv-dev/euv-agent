use super::*;

/// Normalizes a workspace-relative path for deterministic resource hazard matching.
///
/// # Arguments
///
/// - `&str` - Raw path string supplied in tool arguments.
///
/// # Returns
///
/// - `String` - Normalized forward-slash path with leading `./` and duplicate separators removed.
#[must_use]
pub(crate) fn normalize_resource_path(raw: &str) -> String {
    let replaced: String = raw.trim().replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for seg in replaced.split('/') {
        let trimmed: &str = seg.trim();
        if trimmed.is_empty() || trimmed == "." {
            continue;
        }
        if trimmed == ".." {
            let _: Option<&str> = parts.pop();
            continue;
        }
        parts.push(trimmed);
    }
    parts.join("/")
}

/// Returns `true` when two normalized paths overlap hierarchically (equal, ancestor, or descendant).
///
/// # Arguments
///
/// - `&str` - First normalized path.
/// - `&str` - Second normalized path.
///
/// # Returns
///
/// - `bool` - `true` when either path equals or resides beneath the other.
#[must_use]
pub(crate) fn paths_hierarchically_overlap(left: &str, right: &str) -> bool {
    if left.is_empty() || right.is_empty() {
        return true;
    }
    if left == right {
        return true;
    }
    let left_prefix: String = format!("{left}/");
    let right_prefix: String = format!("{right}/");
    left.starts_with(&right_prefix) || right.starts_with(&left_prefix)
}

/// Returns `true` when two [`ToolResourceKey`] values refer to overlapping scopes.
///
/// # Arguments
///
/// - `&ToolResourceKey` - First resource key.
/// - `&ToolResourceKey` - Second resource key.
///
/// # Returns
///
/// - `bool` - `true` when accessing both keys can conflict under a write.
#[must_use]
pub(crate) fn resource_keys_overlap(left: &ToolResourceKey, right: &ToolResourceKey) -> bool {
    match (left, right) {
        (ToolResourceKey::GlobalBarrier, _) | (_, ToolResourceKey::GlobalBarrier) => true,
        (ToolResourceKey::FilePath(a), ToolResourceKey::FilePath(b)) => a == b,
        (ToolResourceKey::DirectoryPath(dir), ToolResourceKey::FilePath(file))
        | (ToolResourceKey::FilePath(file), ToolResourceKey::DirectoryPath(dir)) => {
            paths_hierarchically_overlap(dir, file)
        }
        (ToolResourceKey::DirectoryPath(a), ToolResourceKey::DirectoryPath(b)) => {
            paths_hierarchically_overlap(a, b)
        }
        (ToolResourceKey::McpServer(a), ToolResourceKey::McpServer(b)) => a == b,
        (ToolResourceKey::DynamicUiApp(a), ToolResourceKey::DynamicUiApp(b)) => {
            a.is_empty() || b.is_empty() || a == b
        }
        _ => false,
    }
}

/// Returns `true` when two [`ToolCallDescriptor`] items have a RAW, WAR, WAW, or global barrier hazard.
///
/// # Arguments
///
/// - `&ToolCallDescriptor` - Earlier call in LLM emission order.
/// - `&ToolCallDescriptor` - Later call in LLM emission order.
///
/// # Returns
///
/// - `bool` - `true` when `later` must wait for `earlier` to complete.
#[must_use]
pub(crate) fn descriptors_have_hazard(
    earlier: &ToolCallDescriptor,
    later: &ToolCallDescriptor,
) -> bool {
    if earlier.get_mode() == ToolConcurrencyMode::ExclusiveBarrier
        || later.get_mode() == ToolConcurrencyMode::ExclusiveBarrier
    {
        return true;
    }
    for lhs in earlier.get_resources().iter() {
        for rhs in later.get_resources().iter() {
            let any_write: bool = lhs.get_access() == ResourceAccessKind::ExclusiveWrite
                || rhs.get_access() == ResourceAccessKind::ExclusiveWrite;
            if any_write && resource_keys_overlap(lhs.get_resource(), rhs.get_resource()) {
                return true;
            }
        }
    }
    false
}

/// Classifies an MCP tool function name into its safe concurrency mode based on canonical verb semantics.
///
/// # Arguments
///
/// - `&str` - MCP tool function name (e.g. `github__get_issue`, `list_files`, `create_pull_request`).
///
/// # Returns
///
/// - `ToolConcurrencyMode` - `ParallelRead` for read-only verbs, `ExclusiveBarrier` for destructive keywords, and `ResourceWrite` for scoped server mutations or unknown verbs.
#[must_use]
pub(crate) fn classify_mcp_tool_concurrency(tool_name: &str) -> ToolConcurrencyMode {
    let lower: String = tool_name.trim().to_ascii_lowercase();
    let tail: &str = lower
        .rsplit_once("__")
        .map(|(_, right): (&str, &str)| right)
        .or_else(|| lower.rsplit_once('.').map(|(_, right): (&str, &str)| right))
        .unwrap_or(lower.as_str());
    if TOOL_SCHED_MCP_BARRIER_KEYWORDS
        .iter()
        .any(|kw: &&str| tail.contains(*kw))
    {
        return ToolConcurrencyMode::ExclusiveBarrier;
    }
    if TOOL_SCHED_MCP_WRITE_PREFIXES
        .iter()
        .any(|prefix: &&str| tail.starts_with(*prefix))
    {
        return ToolConcurrencyMode::ResourceWrite;
    }
    if TOOL_SCHED_MCP_READ_PREFIXES
        .iter()
        .any(|prefix: &&str| tail.starts_with(*prefix))
    {
        return ToolConcurrencyMode::ParallelRead;
    }
    ToolConcurrencyMode::ResourceWrite
}

/// Resolves an explicit dependency token (either matching a `call_id` or a 0-based index) into a node index.
///
/// # Arguments
///
/// - `&[ToolCallDescriptor]` - Full batch descriptors.
/// - `&str` - Raw dependency token from `explicit_depends_on`.
///
/// # Returns
///
/// - `Option<usize>` - Resolved node index when valid.
#[must_use]
fn resolve_explicit_dep_index(descriptors: &[ToolCallDescriptor], token: &str) -> Option<usize> {
    let clean: &str = token.trim();
    if clean.is_empty() {
        return None;
    }
    if let Some(pos) = descriptors
        .iter()
        .position(|d: &ToolCallDescriptor| !d.get_call_id().is_empty() && d.get_call_id() == clean)
    {
        return Some(pos);
    }
    clean
        .parse::<usize>()
        .ok()
        .filter(|idx: &usize| *idx < descriptors.len())
}

/// Compiles an ordered slice of [`ToolCallDescriptor`]s into a transitive-reduced [`ToolExecutionPlan`] DAG with cycle detection and topological wave grouping.
///
/// # Arguments
///
/// - `Vec<ToolCallDescriptor>` - Classified tool call descriptors in original LLM emission order.
/// - `ToolScheduleConfig` - Scheduling configuration (when `parallel_enabled` is `false`, chains all nodes strictly sequentially).
///
/// # Returns
///
/// - `Result<ToolExecutionPlan, String>` - Compiled DAG execution plan or cycle/reference error.
pub(crate) fn compile_tool_execution_plan(
    descriptors: Vec<ToolCallDescriptor>,
    cfg: ToolScheduleConfig,
) -> Result<ToolExecutionPlan, String> {
    let n: usize = descriptors.len();
    let mut raw_deps: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
    if !cfg.get_parallel_enabled() {
        for (i, dep_set) in raw_deps.iter_mut().enumerate().skip(1) {
            let _: bool = dep_set.insert(i - 1);
        }
    } else {
        for i in 0..n {
            for j in 0..i {
                if descriptors_have_hazard(&descriptors[j], &descriptors[i]) {
                    let _: bool = raw_deps[i].insert(j);
                }
            }
            for dep_tok in descriptors[i].get_explicit_depends_on().iter() {
                let Some(dep_idx) = resolve_explicit_dep_index(&descriptors, dep_tok) else {
                    return Err(format!("{TOOL_SCHED_ERR_INVALID_DEP}: '{dep_tok}'"));
                };
                if dep_idx == i {
                    return Err(TOOL_SCHED_ERR_CYCLE.to_string());
                }
                let _: bool = raw_deps[i].insert(dep_idx);
            }
        }
    }
    let mut reach: Vec<Vec<bool>> = vec![vec![false; n]; n];
    for i in 0..n {
        for &dep in raw_deps[i].iter() {
            reach[i][dep] = true;
        }
    }
    for k in 0..n {
        for i in 0..n {
            if !reach[i][k] {
                continue;
            }
            for j in 0..n {
                if reach[k][j] {
                    reach[i][j] = true;
                }
            }
        }
    }
    for (i, row) in reach.iter().enumerate() {
        if row[i] {
            return Err(TOOL_SCHED_ERR_CYCLE.to_string());
        }
    }
    let mut reduced_deps: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut dependents: Vec<Vec<usize>> = vec![Vec::new(); n];
    for i in 0..n {
        for &dep in raw_deps[i].iter() {
            let redundant: bool = raw_deps[i]
                .iter()
                .any(|other: &usize| *other != dep && reach[*other][dep]);
            if !redundant {
                reduced_deps[i].push(dep);
                dependents[dep].push(i);
            }
        }
    }
    let mut in_degree: Vec<usize> = reduced_deps.iter().map(Vec::len).collect();
    let mut wave_of: Vec<usize> = vec![0; n];
    let mut ready: Vec<usize> = (0..n).filter(|idx: &usize| in_degree[*idx] == 0).collect();
    let mut visited: usize = 0;
    let mut waves: Vec<ToolExecutionWave> = Vec::new();
    let mut wave_idx: usize = 0;
    while !ready.is_empty() {
        ready.sort_unstable();
        let mut next_ready: Vec<usize> = Vec::new();
        for &node in ready.iter() {
            visited += 1;
            wave_of[node] = wave_idx;
            for &child in dependents[node].iter() {
                in_degree[child] = in_degree[child].saturating_sub(1);
                if in_degree[child] == 0 {
                    next_ready.push(child);
                }
            }
        }
        let is_par: bool = ready.len() > 1;
        waves.push(ToolExecutionWave::new(wave_idx, ready, is_par));
        ready = next_ready;
        wave_idx += 1;
    }
    if visited != n {
        return Err(TOOL_SCHED_ERR_CYCLE.to_string());
    }
    let max_wave_width: usize = waves
        .iter()
        .map(|w: &ToolExecutionWave| w.get_node_indices().len())
        .max()
        .unwrap_or(0);
    let critical_path_len: usize = waves.len();
    let mut nodes: Vec<ToolPlanNode> = Vec::with_capacity(n);
    for (idx, desc) in descriptors.into_iter().enumerate() {
        nodes.push(ToolPlanNode::new(
            desc,
            reduced_deps[idx].clone(),
            dependents[idx].clone(),
            wave_of[idx],
        ));
    }
    Ok(ToolExecutionPlan::new(
        nodes,
        waves,
        critical_path_len,
        max_wave_width,
    ))
}
