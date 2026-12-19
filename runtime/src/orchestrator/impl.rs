use super::*;

/// Parsing and evaluation helpers for [`WorkflowCondition`].
impl WorkflowCondition {
    /// Parses a concise condition expression string (`always`, `never`, `all_ok`, `any_ok`, `ok:<id>`, `failed:<id>`, `contains:<id>:<needle>`, `eq:<id>:<val>`, `flag:<key>`, `!<expr>`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw condition expression.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Parsed condition or syntax error.
    pub fn parse_expr(raw: &str) -> Result<Self, String> {
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() {
            return Err(ORCH_ERR_EMPTY_COND.to_string());
        }
        if let Some(inner) = trimmed.strip_prefix('!') {
            return Ok(Self::Not(Box::new(Self::parse_expr(inner)?)));
        }
        if trimmed.eq_ignore_ascii_case(ORCH_COND_ALWAYS) {
            return Ok(Self::Always);
        }
        if trimmed.eq_ignore_ascii_case(ORCH_COND_NEVER) {
            return Ok(Self::Never);
        }
        if trimmed.eq_ignore_ascii_case(ORCH_COND_ALL_OK) {
            return Ok(Self::AllDepsSucceeded);
        }
        if trimmed.eq_ignore_ascii_case(ORCH_COND_ANY_OK) {
            return Ok(Self::AnyDepSucceeded);
        }
        if let Some(id) = trimmed.strip_prefix("ok:") {
            let clean: &str = id.trim();
            if clean.is_empty() {
                return Err(ORCH_ERR_EMPTY_COND.to_string());
            }
            return Ok(Self::DepSucceeded(clean.to_string()));
        }
        if let Some(id) = trimmed.strip_prefix(ORCH_COND_FAILED_PREFIX) {
            let clean: &str = id.trim();
            if clean.is_empty() {
                return Err(ORCH_ERR_EMPTY_COND.to_string());
            }
            return Ok(Self::DepFailed(clean.to_string()));
        }
        if let Some(rest) = trimmed.strip_prefix(ORCH_COND_CONTAINS_PREFIX) {
            let (node_id, needle): (&str, &str) = rest
                .split_once(':')
                .ok_or_else(|| ORCH_ERR_COND_PAIR.to_string())?;
            return Ok(Self::DepOutputContains {
                node_id: node_id.trim().to_string(),
                needle: needle.to_string(),
            });
        }
        if let Some(rest) = trimmed.strip_prefix("eq:") {
            let (node_id, expected): (&str, &str) = rest
                .split_once(':')
                .ok_or_else(|| ORCH_ERR_COND_PAIR.to_string())?;
            return Ok(Self::DepOutputEquals {
                node_id: node_id.trim().to_string(),
                expected: expected.to_string(),
            });
        }
        if let Some(key) = trimmed.strip_prefix(ORCH_COND_FLAG_PREFIX) {
            let clean: &str = key.trim();
            if clean.is_empty() {
                return Err(ORCH_ERR_EMPTY_COND.to_string());
            }
            return Ok(Self::ContextFlag(clean.to_string()));
        }
        Err(format!(
            "unsupported workflow condition expression `{trimmed}`"
        ))
    }

    /// Reports whether this condition explicitly inspects failure of `dep_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Upstream dependency node identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `DepFailed(dep_id)` appears inside the condition tree.
    #[must_use]
    fn handles_failure_of(&self, dep_id: &str) -> bool {
        match self {
            Self::DepFailed(id) => id == dep_id,
            Self::All(items) | Self::Any(items) => {
                items.iter().any(|c: &Self| c.handles_failure_of(dep_id))
            }
            Self::Not(inner) => inner.handles_failure_of(dep_id),
            _ => false,
        }
    }

    /// Evaluates this predicate against settled node records, the node's dependencies, and workflow flags.
    ///
    /// # Arguments
    ///
    /// - `&[String]` - Dependency identifiers declared on the evaluated node.
    /// - `&BTreeMap<String, WorkflowNodeRecord>` - Runtime node records.
    /// - `&BTreeMap<String, bool>` - Workflow context flags.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the node should execute.
    #[must_use]
    fn evaluate(
        &self,
        deps: &[String],
        records: &BTreeMap<String, WorkflowNodeRecord>,
        flags: &BTreeMap<String, bool>,
    ) -> bool {
        match self {
            Self::Always => true,
            Self::Never => false,
            Self::AllDepsSucceeded => deps.iter().all(|id: &String| {
                records.get(id).is_some_and(|r: &WorkflowNodeRecord| {
                    r.get_state() == WorkflowNodeState::Succeeded
                })
            }),
            Self::AnyDepSucceeded => {
                if deps.is_empty() {
                    true
                } else {
                    deps.iter().any(|id: &String| {
                        records.get(id).is_some_and(|r: &WorkflowNodeRecord| {
                            r.get_state() == WorkflowNodeState::Succeeded
                        })
                    })
                }
            }
            Self::DepSucceeded(id) => records.get(id).is_some_and(|r: &WorkflowNodeRecord| {
                r.get_state() == WorkflowNodeState::Succeeded
            }),
            Self::DepFailed(id) => records
                .get(id)
                .is_some_and(|r: &WorkflowNodeRecord| r.get_state() == WorkflowNodeState::Failed),
            Self::DepOutputContains { node_id, needle } => {
                records.get(node_id).is_some_and(|r: &WorkflowNodeRecord| {
                    r.get_state() == WorkflowNodeState::Succeeded
                        && r.get_output_text().contains(needle.as_str())
                })
            }
            Self::DepOutputEquals { node_id, expected } => {
                records.get(node_id).is_some_and(|r: &WorkflowNodeRecord| {
                    r.get_state() == WorkflowNodeState::Succeeded && r.get_output_text() == expected
                })
            }
            Self::DepJsonEquals {
                node_id,
                key,
                expected,
            } => records.get(node_id).is_some_and(|r: &WorkflowNodeRecord| {
                r.get_state() == WorkflowNodeState::Succeeded
                    && r.get_output_data().get(key) == Some(expected)
            }),
            Self::ContextFlag(key) => flags.get(key).copied().unwrap_or(false),
            Self::All(items) => items
                .iter()
                .all(|c: &Self| c.evaluate(deps, records, flags)),
            Self::Any(items) => items
                .iter()
                .any(|c: &Self| c.evaluate(deps, records, flags)),
            Self::Not(inner) => !inner.evaluate(deps, records, flags),
        }
    }
}

/// Lifecycle state helpers for [`WorkflowNodeState`].
impl WorkflowNodeState {
    /// Reports whether this state is final (`Succeeded`, `Failed`, `Skipped`, or `Cancelled`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when no further transitions can occur.
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            Self::Succeeded | Self::Failed | Self::Skipped | Self::Cancelled
        )
    }

    /// Returns the canonical lowercase label for this node state.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Node state label.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => ORCH_STATE_PENDING,
            Self::Queued => ORCH_STATE_QUEUED,
            Self::Running => ORCH_STATE_RUNNING,
            Self::Retrying => ORCH_STATE_RETRYING,
            Self::Succeeded => ORCH_STATE_SUCCEEDED,
            Self::Failed => ORCH_STATE_FAILED,
            Self::Skipped => ORCH_STATE_SKIPPED,
            Self::Cancelled => ORCH_STATE_CANCELLED,
        }
    }
}

/// Status helpers for [`WorkflowStatus`].
impl WorkflowStatus {
    /// Reports whether this status is terminal (`Succeeded`, `Failed`, or `Cancelled`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the workflow has finished.
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Succeeded | Self::Failed | Self::Cancelled)
    }

    /// Returns the canonical lowercase label for this workflow status.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Status label.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => ORCH_STATE_PENDING,
            Self::Running => ORCH_STATE_RUNNING,
            Self::Paused => ORCH_STATE_PAUSED,
            Self::Succeeded => ORCH_STATE_SUCCEEDED,
            Self::Failed => ORCH_STATE_FAILED,
            Self::Cancelled => ORCH_STATE_CANCELLED,
        }
    }
}

/// Labeling helpers for [`WorkflowEventKind`].
impl WorkflowEventKind {
    /// Returns the canonical lowercase label for this lifecycle event kind.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Event kind label.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Queued => ORCH_STATE_QUEUED,
            Self::Started => ORCH_EV_STARTED,
            Self::Retrying => ORCH_STATE_RETRYING,
            Self::Succeeded => ORCH_STATE_SUCCEEDED,
            Self::Failed => ORCH_STATE_FAILED,
            Self::Skipped => ORCH_STATE_SKIPPED,
            Self::Cancelled => ORCH_STATE_CANCELLED,
            Self::Expanded => ORCH_EV_EXPANDED,
            Self::Paused => ORCH_STATE_PAUSED,
            Self::Resumed => ORCH_EV_RESUMED,
            Self::Completed => ORCH_EV_COMPLETED,
        }
    }
}

/// Human-readable formatting for [`WorkflowValidationError`].
impl fmt::Display for WorkflowValidationError {
    /// Formats this validation error cleanly for diagnostics and slash command output.
    ///
    /// # Arguments
    ///
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyGraph => write!(f, "workflow graph cannot be empty"),
            Self::EmptyNodeId => write!(f, "workflow node identifier cannot be empty"),
            Self::DuplicateNode(id) => write!(f, "duplicate workflow node `{id}`"),
            Self::SelfDependency(id) => write!(f, "workflow node `{id}` cannot depend on itself"),
            Self::MissingDependency {
                node_id,
                dependency_id,
            } => write!(
                f,
                "workflow node `{node_id}` references missing dependency `{dependency_id}`"
            ),
            Self::MissingFallback {
                node_id,
                fallback_id,
            } => write!(
                f,
                "workflow node `{node_id}` references missing fallback `{fallback_id}`"
            ),
            Self::CycleDetected(path) => {
                write!(f, "workflow cycle detected: {}", path.join(ORCH_CYCLE_SEP))
            }
            Self::MaxNodesExceeded { count, limit } => {
                write!(f, "workflow node count {count} exceeds limit {limit}")
            }
            Self::MaxDepthExceeded { depth, limit } => {
                write!(f, "workflow depth {depth} exceeds limit {limit}")
            }
            Self::MaxFanOutExceeded {
                node_id,
                fan_out,
                limit,
            } => write!(
                f,
                "workflow node `{node_id}` fan-out {fan_out} exceeds limit {limit}"
            ),
            Self::EdgeTargetNotPending { from, to } => write!(
                f,
                "cannot add edge `{from}` -> `{to}` because `{to}` is no longer pending"
            ),
            Self::InvalidCheckpoint(msg) => write!(f, "invalid workflow checkpoint: {msg}"),
        }
    }
}

/// Constructors and backoff calculator for [`WorkflowRetryPolicy`].
impl WorkflowRetryPolicy {
    /// Returns a policy performing zero retries.
    ///
    /// # Returns
    ///
    /// - `Self` - Non-retrying policy.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// Creates an exponential backoff policy with clamped bounds and basis-point jitter.
    ///
    /// # Arguments
    ///
    /// - `u32` - Maximum retry attempts after the initial try.
    /// - `u64` - Base delay in milliseconds.
    /// - `u64` - Maximum delay cap in milliseconds.
    /// - `u16` - Jitter ratio in basis points (`0..=10_000`).
    ///
    /// # Returns
    ///
    /// - `Self` - Configured retry policy.
    #[must_use]
    pub fn exponential(
        max_retries: u32,
        base_backoff_ms: u64,
        max_backoff_ms: u64,
        jitter_ratio_bps: u16,
    ) -> Self {
        let cap: u64 = max_backoff_ms.max(base_backoff_ms);
        Self {
            max_retries,
            base_backoff_ms,
            max_backoff_ms: cap,
            jitter_ratio_bps: jitter_ratio_bps.min(ORCH_MAX_JITTER_BPS),
        }
    }

    /// Computes the deterministic backoff delay in milliseconds for retry `attempt` and `seed`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Zero-based failed attempt index (`0` before retry 1).
    /// - `u64` - Deterministic jitter seed (for example derived from node ID and attempt).
    ///
    /// # Returns
    ///
    /// - `u64` - Delay in milliseconds clamped to `0..=max_backoff_ms`.
    #[must_use]
    pub fn delay_ms(&self, attempt: u32, seed: u64) -> u64 {
        let shift: u32 = attempt.min(ORCH_MAX_BACKOFF_SHIFT);
        let factor: u64 = 1u64 << shift;
        let cap: u64 = self.get_max_backoff_ms().max(self.get_base_backoff_ms());
        let raw: u64 = self.get_base_backoff_ms().saturating_mul(factor).min(cap);
        let bps: u16 = self.get_jitter_ratio_bps().min(ORCH_MAX_JITTER_BPS);
        if raw == 0 || bps == 0 {
            return raw;
        }
        let span: u64 = (u128::from(raw).saturating_mul(u128::from(bps)) / ORCH_BPS_DENOM) as u64;
        if span == 0 {
            return raw;
        }
        let range: u128 = u128::from(span).saturating_mul(2).saturating_add(1);
        let offset: u64 = (u128::from(splitmix64(seed)) % range) as u64;
        raw.saturating_sub(span).saturating_add(offset).min(cap)
    }
}

/// Constructors, builder helpers, and safe optional accessors for [`WorkflowNode`].
impl WorkflowNode {
    /// Creates a new [`WorkflowNode`] with default priority (`0`), no retries, and [`WorkflowCondition::Always`].
    ///
    /// # Arguments
    ///
    /// - `String` - Unique node identifier.
    /// - `WorkflowNodeKind` - Semantic node kind.
    /// - `String` - Human-readable label.
    /// - `Value` - Arbitrary JSON payload.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed workflow node.
    #[must_use]
    pub fn new(id: String, kind: WorkflowNodeKind, label: String, payload: Value) -> Self {
        Self {
            id,
            kind,
            label,
            payload,
            dependencies: Vec::new(),
            priority: 0,
            timeout_ms: None,
            retry: WorkflowRetryPolicy::none(),
            lane: String::new(),
            condition: WorkflowCondition::Always,
            failure_policy: WorkflowFailurePolicy::FailDependents,
            fallback_node_id: None,
            allow_failed_deps: false,
        }
    }

    /// Replaces the node's upstream dependency list.
    ///
    /// # Arguments
    ///
    /// - `Vec<String>` - Upstream node identifiers.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated node.
    #[must_use]
    pub fn with_dependencies(mut self, dependencies: Vec<String>) -> Self {
        let _: &mut Self = self.set_dependencies(dependencies);
        self
    }

    /// Sets the node's scheduling priority (higher executes first).
    ///
    /// # Arguments
    ///
    /// - `i32` - Priority score.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated node.
    #[must_use]
    pub fn with_priority(mut self, priority: i32) -> Self {
        let _: &mut Self = self.set_priority(priority);
        self
    }

    /// Sets a per-attempt wall-clock timeout in milliseconds.
    ///
    /// # Arguments
    ///
    /// - `u64` - Timeout in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated node.
    #[must_use]
    pub fn with_timeout_ms(mut self, timeout_ms: u64) -> Self {
        let _: &mut Self = self.set_timeout_ms(Some(timeout_ms));
        self
    }

    /// Sets the node's retry policy.
    ///
    /// # Arguments
    ///
    /// - `WorkflowRetryPolicy` - Retry policy.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated node.
    #[must_use]
    pub fn with_retry(mut self, retry: WorkflowRetryPolicy) -> Self {
        let _: &mut Self = self.set_retry(retry);
        self
    }

    /// Assigns the node to a named concurrency lane.
    ///
    /// # Arguments
    ///
    /// - `String` - Lane identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated node.
    #[must_use]
    pub fn with_lane(mut self, lane: String) -> Self {
        let _: &mut Self = self.set_lane(lane);
        self
    }

    /// Sets the execution condition predicate.
    ///
    /// # Arguments
    ///
    /// - `WorkflowCondition` - Predicate evaluated after dependencies settle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated node.
    #[must_use]
    pub fn with_condition(mut self, condition: WorkflowCondition) -> Self {
        let _: &mut Self = self.set_condition(condition);
        self
    }

    /// Sets the downstream failure propagation policy.
    ///
    /// # Arguments
    ///
    /// - `WorkflowFailurePolicy` - Failure policy.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated node.
    #[must_use]
    pub fn with_failure_policy(mut self, policy: WorkflowFailurePolicy) -> Self {
        let _: &mut Self = self.set_failure_policy(policy);
        self
    }

    /// Registers a fallback node identifier executed only if this node ends in failure.
    ///
    /// # Arguments
    ///
    /// - `String` - Fallback node identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated node.
    #[must_use]
    pub fn with_fallback(mut self, fallback_node_id: String) -> Self {
        let _: &mut Self = self.set_fallback_node_id(Some(fallback_node_id));
        self
    }

    /// Controls whether failed or skipped upstream dependencies still permit this node to run.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to bypass automatic skip on failed dependencies.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated node.
    #[must_use]
    pub fn with_allow_failed_deps(mut self, allow: bool) -> Self {
        let _: &mut Self = self.set_allow_failed_deps(allow);
        self
    }

    /// Returns the optional per-attempt timeout in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Timeout in milliseconds when set.
    #[must_use]
    pub fn try_get_timeout_ms(&self) -> Option<u64> {
        let Self { timeout_ms, .. } = self;
        *timeout_ms
    }

    /// Returns the optional fallback node identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Fallback node identifier when configured.
    #[must_use]
    pub fn try_get_fallback_node_id(&self) -> Option<&str> {
        let Self {
            fallback_node_id, ..
        } = self;
        fallback_node_id.as_deref()
    }
}

/// Default conservative guardrails for [`WorkflowLimits`].
impl Default for WorkflowLimits {
    /// Builds default workflow graph and concurrency limits.
    ///
    /// # Returns
    ///
    /// - `Self` - Default limits.
    fn default() -> Self {
        Self {
            max_nodes: ORCH_DEFAULT_MAX_NODES,
            max_depth: ORCH_DEFAULT_MAX_DEPTH,
            max_fan_out: ORCH_DEFAULT_MAX_FAN_OUT,
            max_global_concurrency: ORCH_DEFAULT_GLOBAL_CONCURRENCY,
            default_lane_concurrency: 0,
            max_events: ORCH_DEFAULT_MAX_EVENTS,
        }
    }
}

/// Helpers for [`WorkflowExpansion`].
impl WorkflowExpansion {
    /// Reports whether this expansion contains neither new nodes nor new edges.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_nodes().is_empty() && self.get_edges().is_empty()
    }
}

/// Construction, mutation, lookup, and DAG validation API for [`WorkflowGraph`].
impl WorkflowGraph {
    /// Creates an empty [`WorkflowGraph`] with `id` and `title`.
    ///
    /// # Arguments
    ///
    /// - `String` - Stable workflow identifier.
    /// - `String` - Human-readable title.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty graph.
    #[must_use]
    pub fn new(id: String, title: String) -> Self {
        Self {
            id,
            title,
            nodes: Vec::new(),
            metadata: BTreeMap::new(),
            flags: BTreeMap::new(),
        }
    }

    /// Appends `node` to the graph (duplicates are caught by [`validate`](Self::validate)).
    ///
    /// # Arguments
    ///
    /// - `WorkflowNode` - Vertex to append.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable reference for chaining.
    pub fn add_node(&mut self, node: WorkflowNode) -> &mut Self {
        self.get_mut_nodes().push(node);
        self
    }

    /// Adds a directed dependency edge `from -> to` when `to` exists and `from != to`.
    ///
    /// # Arguments
    ///
    /// - `String` - Upstream dependency identifier.
    /// - `String` - Downstream dependent identifier.
    ///
    /// # Returns
    ///
    /// - `Result<(), WorkflowValidationError>` - `Ok(())` or validation error.
    pub fn add_edge(&mut self, from: String, to: String) -> Result<(), WorkflowValidationError> {
        if from == to {
            return Err(WorkflowValidationError::SelfDependency(from));
        }
        let target: &mut WorkflowNode = self
            .get_mut_nodes()
            .iter_mut()
            .find(|n: &&mut WorkflowNode| n.get_id() == &to)
            .ok_or_else(|| WorkflowValidationError::MissingDependency {
                node_id: from.clone(),
                dependency_id: to,
            })?;
        if !target
            .get_dependencies()
            .iter()
            .any(|d: &String| d == &from)
        {
            target.get_mut_dependencies().push(from);
        }
        Ok(())
    }

    /// Looks up a node by its identifier.
    ///
    /// # Arguments
    ///
    /// - `&str` - Node identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&WorkflowNode>` - Matching node reference when present.
    #[must_use]
    pub fn node(&self, id: &str) -> Option<&WorkflowNode> {
        self.get_nodes()
            .iter()
            .find(|n: &&WorkflowNode| n.get_id() == id)
    }

    /// Validates structure, uniqueness, missing references, cycles, and `limits`, returning a deterministic topological order.
    ///
    /// # Arguments
    ///
    /// - `&WorkflowLimits` - Node, depth, and fan-out ceilings.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<String>, WorkflowValidationError>` - Topological node IDs or exact validation error.
    pub fn validate(
        &self,
        limits: &WorkflowLimits,
    ) -> Result<Vec<String>, WorkflowValidationError> {
        let nodes: &[WorkflowNode] = self.get_nodes();
        if nodes.is_empty() {
            return Err(WorkflowValidationError::EmptyGraph);
        }
        if nodes.len() > limits.get_max_nodes() {
            return Err(WorkflowValidationError::MaxNodesExceeded {
                count: nodes.len(),
                limit: limits.get_max_nodes(),
            });
        }
        let mut id_map: HashMap<&str, usize> = HashMap::with_capacity(nodes.len());
        let mut names: Vec<String> = Vec::with_capacity(nodes.len());
        for (idx, node) in nodes.iter().enumerate() {
            let id: &str = node.get_id().as_str();
            if id.trim().is_empty() {
                return Err(WorkflowValidationError::EmptyNodeId);
            }
            if id_map.insert(id, idx).is_some() {
                return Err(WorkflowValidationError::DuplicateNode(id.to_string()));
            }
            names.push(id.to_string());
        }
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];
        let mut seen_edges: HashSet<(usize, usize)> = HashSet::new();
        let mut in_degree: Vec<usize> = vec![0; nodes.len()];
        for (idx, node) in nodes.iter().enumerate() {
            let node_id: &str = node.get_id().as_str();
            for dep in node.get_dependencies() {
                if dep == node_id {
                    return Err(WorkflowValidationError::SelfDependency(node_id.to_string()));
                }
                let &dep_idx: &usize = id_map.get(dep.as_str()).ok_or_else(|| {
                    WorkflowValidationError::MissingDependency {
                        node_id: node_id.to_string(),
                        dependency_id: dep.clone(),
                    }
                })?;
                if seen_edges.insert((dep_idx, idx)) {
                    adj[dep_idx].push(idx);
                    in_degree[idx] = in_degree[idx].saturating_add(1);
                }
            }
            if let Some(fb) = node.try_get_fallback_node_id() {
                if fb == node_id {
                    return Err(WorkflowValidationError::SelfDependency(node_id.to_string()));
                }
                let &fb_idx: &usize =
                    id_map
                        .get(fb)
                        .ok_or_else(|| WorkflowValidationError::MissingFallback {
                            node_id: node_id.to_string(),
                            fallback_id: fb.to_string(),
                        })?;
                if seen_edges.insert((idx, fb_idx)) {
                    adj[idx].push(fb_idx);
                    in_degree[fb_idx] = in_degree[fb_idx].saturating_add(1);
                }
            }
        }
        for (idx, dependents) in adj.iter().enumerate() {
            if dependents.len() > limits.get_max_fan_out() {
                return Err(WorkflowValidationError::MaxFanOutExceeded {
                    node_id: names[idx].clone(),
                    fan_out: dependents.len(),
                    limit: limits.get_max_fan_out(),
                });
            }
        }
        let mut ready: VecDeque<usize> = VecDeque::new();
        let mut depth: Vec<usize> = vec![0; nodes.len()];
        for (idx, &deg) in in_degree.iter().enumerate() {
            if deg == 0 {
                ready.push_back(idx);
                depth[idx] = 1;
            }
        }
        let mut topo: Vec<String> = Vec::with_capacity(nodes.len());
        while let Some(u) = ready.pop_front() {
            topo.push(names[u].clone());
            for &v in &adj[u] {
                depth[v] = depth[v].max(depth[u].saturating_add(1));
                in_degree[v] = in_degree[v].saturating_sub(1);
                if in_degree[v] == 0 {
                    ready.push_back(v);
                }
            }
        }
        if topo.len() < nodes.len() {
            return Err(WorkflowValidationError::CycleDetected(extract_cycle_path(
                &adj, &names,
            )));
        }
        let max_depth: usize = depth.into_iter().max().unwrap_or(0);
        if max_depth > limits.get_max_depth() {
            return Err(WorkflowValidationError::MaxDepthExceeded {
                depth: max_depth,
                limit: limits.get_max_depth(),
            });
        }
        Ok(topo)
    }
}

/// Constructors and builder helpers for [`WorkflowNodeOutput`].
impl WorkflowNodeOutput {
    /// Creates a text-only node output with `Value::Null` structured data.
    ///
    /// # Arguments
    ///
    /// - `String` - Text output.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed node output.
    #[must_use]
    pub fn text(text: String) -> Self {
        Self {
            text,
            data: Value::Null,
            expansion: WorkflowExpansion::default(),
            set_flags: BTreeMap::new(),
        }
    }

    /// Creates a node output carrying both text and structured JSON data.
    ///
    /// # Arguments
    ///
    /// - `String` - Text output.
    /// - `Value` - Structured JSON payload.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed node output.
    #[must_use]
    pub fn json(text: String, data: Value) -> Self {
        Self {
            text,
            data,
            expansion: WorkflowExpansion::default(),
            set_flags: BTreeMap::new(),
        }
    }

    /// Attaches a dynamic [`WorkflowExpansion`] to splice into the DAG upon success.
    ///
    /// # Arguments
    ///
    /// - `WorkflowExpansion` - Follow-up nodes and edges.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated output.
    #[must_use]
    pub fn with_expansion(mut self, expansion: WorkflowExpansion) -> Self {
        let _: &mut Self = self.set_expansion(expansion);
        self
    }

    /// Sets a boolean workflow context flag upon success.
    ///
    /// # Arguments
    ///
    /// - `String` - Flag key.
    /// - `bool` - Flag value.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated output.
    #[must_use]
    pub fn with_flag(mut self, key: String, value: bool) -> Self {
        let _: Option<bool> = self.get_mut_set_flags().insert(key, value);
        self
    }
}

/// Safe optional accessors for [`WorkflowNodeRecord`].
impl WorkflowNodeRecord {
    /// Returns the recorded error string when present.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Error message.
    #[must_use]
    pub fn try_get_error(&self) -> Option<&str> {
        let Self { error, .. } = self;
        error.as_deref()
    }

    /// Returns the start epoch timestamp in milliseconds when started.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Start timestamp in milliseconds.
    #[must_use]
    pub fn try_get_started_at_ms(&self) -> Option<u64> {
        let Self { started_at_ms, .. } = self;
        *started_at_ms
    }

    /// Returns the completion epoch timestamp in milliseconds when finished.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Finish timestamp in milliseconds.
    #[must_use]
    pub fn try_get_finished_at_ms(&self) -> Option<u64> {
        let Self { finished_at_ms, .. } = self;
        *finished_at_ms
    }

    /// Returns the next retry deadline timestamp in milliseconds when retrying.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Next retry epoch timestamp in milliseconds.
    #[must_use]
    pub fn try_get_next_retry_at_ms(&self) -> Option<u64> {
        let Self {
            next_retry_at_ms, ..
        } = self;
        *next_retry_at_ms
    }
}

/// Safe optional accessors for [`WorkflowEvent`].
impl WorkflowEvent {
    /// Returns the associated node identifier for node-scoped events.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Node identifier when present.
    #[must_use]
    pub fn try_get_node_id(&self) -> Option<&str> {
        let Self { node_id, .. } = self;
        node_id.as_deref()
    }
}

/// Lookup and summary helpers for [`WorkflowSnapshot`].
impl WorkflowSnapshot {
    /// Finds a node record by identifier.
    ///
    /// # Arguments
    ///
    /// - `&str` - Node identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&WorkflowNodeRecord>` - Matching record when present.
    #[must_use]
    pub fn node_record(&self, id: &str) -> Option<&WorkflowNodeRecord> {
        self.get_nodes()
            .iter()
            .find(|r: &&WorkflowNodeRecord| r.get_node_id() == id)
    }

    /// Formats a concise one-line status summary suitable for `/status` output.
    ///
    /// # Returns
    ///
    /// - `String` - Human-readable progress summary.
    #[must_use]
    pub fn format_summary(&self) -> String {
        format!(
            "Workflow `{}` ({}): status={} progress={}% ok={} fail={} run={} queue={} skip={} cancel={}",
            self.get_title(),
            self.get_workflow_id(),
            self.get_status().as_str(),
            self.get_progress_percent(),
            self.get_succeeded_nodes(),
            self.get_failed_nodes(),
            self.get_running_nodes(),
            self.get_queued_nodes(),
            self.get_skipped_nodes(),
            self.get_cancelled_nodes()
        )
    }
}

/// JSON persistence helpers for [`WorkflowCheckpoint`].
impl WorkflowCheckpoint {
    /// Serializes this checkpoint to a compact JSON string.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - JSON payload or serialization error.
    pub fn to_json(&self) -> Result<String, String> {
        to_string(self)
            .map_err(|err: Error| format!("failed to serialize workflow checkpoint: {err}"))
    }

    /// Deserializes a checkpoint from JSON and validates its schema version.
    ///
    /// # Arguments
    ///
    /// - `&str` - Serialized JSON payload.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Validated checkpoint or parse/version error.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        let checkpoint: Self = from_str(raw)
            .map_err(|err: Error| format!("failed to deserialize workflow checkpoint: {err}"))?;
        if checkpoint.get_version() != WORKFLOW_CHECKPOINT_VERSION {
            return Err(ORCH_ERR_CKPT_VERSION.to_string());
        }
        Ok(checkpoint)
    }
}

/// Cancellation helpers for [`WorkflowExecutionContext`].
impl WorkflowExecutionContext {
    /// Reports whether cancellation or timeout has been triggered for this node attempt.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` once cancellation is requested.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        let Self { cancel_flag, .. } = self;
        cancel_flag.load(Ordering::SeqCst)
    }

    /// Returns a cloned handle to the shared cooperative cancellation flag.
    ///
    /// # Returns
    ///
    /// - `Arc<AtomicBool>` - Shared cancellation flag.
    #[must_use]
    pub fn cancel_token(&self) -> Arc<AtomicBool> {
        let Self { cancel_flag, .. } = self;
        Arc::clone(cancel_flag)
    }

    /// Returns a cloned handle to the notifier awakened on cancel or timeout.
    ///
    /// # Returns
    ///
    /// - `Arc<Notify>` - Shared cancellation notifier.
    #[must_use]
    pub fn cancel_notifier(&self) -> Arc<Notify> {
        let Self { cancel_notify, .. } = self;
        Arc::clone(cancel_notify)
    }
}

/// Builder helpers for [`WorkflowSchedulerConfig`].
impl WorkflowSchedulerConfig {
    /// Overrides the global maximum concurrency ceiling (clamped to `>= 1`).
    ///
    /// # Arguments
    ///
    /// - `usize` - Maximum simultaneously running nodes.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_global_concurrency(mut self, limit: usize) -> Self {
        let _: &mut WorkflowLimits = self
            .get_mut_limits()
            .set_max_global_concurrency(limit.max(1));
        self
    }

    /// Sets an explicit concurrency ceiling for a named lane (clamped to `>= 1`).
    ///
    /// # Arguments
    ///
    /// - `String` - Lane identifier.
    /// - `usize` - Maximum concurrent nodes in that lane.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_lane_limit(mut self, lane: String, limit: usize) -> Self {
        let _: Option<usize> = self.get_mut_lane_limits().insert(lane, limit.max(1));
        self
    }

    /// Replaces the full [`WorkflowLimits`] structure.
    ///
    /// # Arguments
    ///
    /// - `WorkflowLimits` - Replacement limits.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_limits(mut self, limits: WorkflowLimits) -> Self {
        let _: &mut Self = self.set_limits(limits);
        self
    }
}

/// Clone implementation for [`WorkflowSyncFnExecutor`].
impl Clone for WorkflowSyncFnExecutor {
    /// Clones the underlying `Arc` callback handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Cloned executor wrapper.
    fn clone(&self) -> Self {
        let Self { func } = self;
        Self {
            func: Arc::clone(func),
        }
    }
}

/// Debug formatting for [`WorkflowSyncFnExecutor`].
impl Debug for WorkflowSyncFnExecutor {
    /// Writes a concise placeholder without inspecting the opaque closure.
    ///
    /// # Arguments
    ///
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "WorkflowSyncFnExecutor(..)")
    }
}

/// Constructors for [`WorkflowSyncFnExecutor`].
impl WorkflowSyncFnExecutor {
    /// Wraps a synchronous closure in a [`WorkflowSyncFnExecutor`].
    ///
    /// # Arguments
    ///
    /// - `F` - Thread-safe synchronous execution closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Wrapped executor.
    #[must_use]
    pub fn new<F>(func: F) -> Self
    where
        F: Fn(WorkflowExecutionContext) -> Result<WorkflowNodeOutput, String>
            + Send
            + Sync
            + 'static,
    {
        Self {
            func: Arc::new(func),
        }
    }

    /// Wraps a synchronous closure directly into a [`SharedWorkflowExecutor`].
    ///
    /// # Arguments
    ///
    /// - `F` - Thread-safe synchronous execution closure.
    ///
    /// # Returns
    ///
    /// - `SharedWorkflowExecutor` - Shared trait object handle.
    #[must_use]
    pub fn shared<F>(func: F) -> SharedWorkflowExecutor
    where
        F: Fn(WorkflowExecutionContext) -> Result<WorkflowNodeOutput, String>
            + Send
            + Sync
            + 'static,
    {
        Arc::new(Self::new(func))
    }
}

/// [`WorkflowExecutor`] implementation delegating synchronously to [`WorkflowSyncFnExecutor`].
impl WorkflowExecutor for WorkflowSyncFnExecutor {
    /// Invokes the wrapped synchronous callback.
    ///
    /// # Arguments
    ///
    /// - `WorkflowExecutionContext` - Execution context.
    ///
    /// # Returns
    ///
    /// - `Result<WorkflowNodeOutput, String>` - Callback result.
    fn execute_sync(
        &self,
        context: WorkflowExecutionContext,
    ) -> Result<WorkflowNodeOutput, String> {
        let Self { func } = self;
        func(context)
    }
}

/// Clone implementation for [`WorkflowAsyncFnExecutor`].
impl Clone for WorkflowAsyncFnExecutor {
    /// Clones the underlying `Arc` async callback handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Cloned executor wrapper.
    fn clone(&self) -> Self {
        let Self { func } = self;
        Self {
            func: Arc::clone(func),
        }
    }
}

/// Debug formatting for [`WorkflowAsyncFnExecutor`].
impl Debug for WorkflowAsyncFnExecutor {
    /// Writes a concise placeholder without inspecting the opaque closure.
    ///
    /// # Arguments
    ///
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "WorkflowAsyncFnExecutor(..)")
    }
}

/// Constructors for [`WorkflowAsyncFnExecutor`].
impl WorkflowAsyncFnExecutor {
    /// Wraps an asynchronous closure in a [`WorkflowAsyncFnExecutor`].
    ///
    /// # Arguments
    ///
    /// - `F` - Thread-safe async execution closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Wrapped async executor.
    #[must_use]
    pub fn new<F>(func: F) -> Self
    where
        F: Fn(WorkflowExecutionContext) -> WorkflowExecFuture + Send + Sync + 'static,
    {
        Self {
            func: Arc::new(func),
        }
    }

    /// Wraps an asynchronous closure directly into a [`SharedWorkflowExecutor`].
    ///
    /// # Arguments
    ///
    /// - `F` - Thread-safe async execution closure.
    ///
    /// # Returns
    ///
    /// - `SharedWorkflowExecutor` - Shared trait object handle.
    #[must_use]
    pub fn shared<F>(func: F) -> SharedWorkflowExecutor
    where
        F: Fn(WorkflowExecutionContext) -> WorkflowExecFuture + Send + Sync + 'static,
    {
        Arc::new(Self::new(func))
    }
}

/// [`WorkflowExecutor`] implementation delegating asynchronously to [`WorkflowAsyncFnExecutor`].
impl WorkflowExecutor for WorkflowAsyncFnExecutor {
    /// Invokes the wrapped asynchronous callback.
    ///
    /// # Arguments
    ///
    /// - `WorkflowExecutionContext` - Execution context.
    ///
    /// # Returns
    ///
    /// - `WorkflowExecFuture` - Returned execution future.
    fn execute_async(&self, context: WorkflowExecutionContext) -> WorkflowExecFuture {
        let Self { func } = self;
        func(context)
    }

    /// Signals that this executor returns native non-blocking futures.
    ///
    /// # Returns
    ///
    /// - `bool` - Always `true`.
    fn is_async(&self) -> bool {
        true
    }
}

/// Panic-safe drop guard ensuring a panicking async worker never leaves its supervisor parked.
#[cfg(not(target_arch = "wasm32"))]
impl Drop for WorkerPanicGuard {
    /// Populates an error outcome and wakes the supervisor if no normal result was recorded.
    fn drop(&mut self) {
        let Self { slot, wake } = self;
        if let Ok(mut guard) = slot.try_write()
            && guard.is_none()
        {
            *guard = Some(Err(ORCH_ERR_NODE_PANICKED.to_string()));
            drop(guard);
            wake.notify_waiters();
        }
    }
}

/// Scheduling, control, expansion, checkpointing, and execution API for [`WorkflowEngine`].
impl WorkflowEngine {
    /// Validates `graph` against `config.limits` and constructs a ready [`WorkflowEngine`].
    ///
    /// # Arguments
    ///
    /// - `WorkflowGraph` - DAG definition to validate and execute.
    /// - `WorkflowSchedulerConfig` - Concurrency and structural guardrail settings.
    ///
    /// # Returns
    ///
    /// - `Result<Self, WorkflowValidationError>` - Initialized engine or validation error.
    pub fn new(
        graph: WorkflowGraph,
        mut config: WorkflowSchedulerConfig,
    ) -> Result<Self, WorkflowValidationError> {
        let clamped_global: usize = config.get_limits().get_max_global_concurrency().max(1);
        let _: &mut WorkflowLimits = config
            .get_mut_limits()
            .set_max_global_concurrency(clamped_global);
        let _: Vec<String> = graph.validate(config.get_limits())?;
        let mut records: BTreeMap<String, WorkflowNodeRecord> = BTreeMap::new();
        let mut seq: u64 = 1;
        for node in graph.get_nodes() {
            let id: String = node.get_id().clone();
            let _: Option<WorkflowNodeRecord> =
                records.insert(id.clone(), make_pending_record(id, seq));
            seq = seq.saturating_add(1);
        }
        let flags: BTreeMap<String, bool> = graph.get_flags().clone();
        let state: WorkflowEngineState = WorkflowEngineState {
            graph,
            limits: *config.get_limits(),
            lane_limits: config.get_lane_limits().clone(),
            status: WorkflowStatus::Pending,
            paused: false,
            cancelled: false,
            records,
            flags,
            cancelled_nodes: HashSet::new(),
            active_cancels: HashMap::new(),
            events: VecDeque::new(),
            next_event_seq: 1,
            next_insertion_seq: seq,
            state_version: 0,
        };
        Ok(Self {
            inner: Arc::new(RwLock::new(state)),
            notify: Arc::new(Notify::new()),
        })
    }

    /// Restores a [`WorkflowEngine`] from a persisted [`WorkflowCheckpoint`], resetting any in-flight nodes to `Pending`.
    ///
    /// # Arguments
    ///
    /// - `WorkflowCheckpoint` - Previously captured checkpoint.
    ///
    /// # Returns
    ///
    /// - `Result<Self, WorkflowValidationError>` - Restored engine or validation error.
    pub fn from_checkpoint(
        checkpoint: WorkflowCheckpoint,
    ) -> Result<Self, WorkflowValidationError> {
        if checkpoint.get_version() != WORKFLOW_CHECKPOINT_VERSION {
            return Err(WorkflowValidationError::InvalidCheckpoint(
                ORCH_ERR_CKPT_VERSION.to_string(),
            ));
        }
        let mut limits: WorkflowLimits = *checkpoint.get_limits();
        let _: &mut WorkflowLimits =
            limits.set_max_global_concurrency(limits.get_max_global_concurrency().max(1));
        let graph: WorkflowGraph = checkpoint.get_graph().clone();
        let _: Vec<String> = graph.validate(&limits)?;
        let mut next_ins: u64 = checkpoint.get_next_insertion_seq().max(1);
        let mut records: BTreeMap<String, WorkflowNodeRecord> = BTreeMap::new();
        for node in graph.get_nodes() {
            let id: &String = node.get_id();
            let mut rec: WorkflowNodeRecord = match checkpoint.get_records().get(id) {
                Some(existing) => existing.clone(),
                None => {
                    let fresh: WorkflowNodeRecord = make_pending_record(id.clone(), next_ins);
                    next_ins = next_ins.saturating_add(1);
                    fresh
                }
            };
            if matches!(
                rec.get_state(),
                WorkflowNodeState::Running
                    | WorkflowNodeState::Queued
                    | WorkflowNodeState::Retrying
            ) {
                let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Pending);
                let _: &mut WorkflowNodeRecord = rec.set_next_retry_at_ms(None);
            }
            next_ins = next_ins.max(rec.get_insertion_seq().saturating_add(1));
            let _: Option<WorkflowNodeRecord> = records.insert(id.clone(), rec);
        }
        let all_terminal: bool = records
            .values()
            .all(|r: &WorkflowNodeRecord| r.get_state().is_terminal());
        let status: WorkflowStatus = if checkpoint.get_cancelled() {
            WorkflowStatus::Cancelled
        } else if all_terminal {
            checkpoint.get_status()
        } else if checkpoint.get_paused() {
            WorkflowStatus::Paused
        } else {
            WorkflowStatus::Pending
        };
        let state: WorkflowEngineState = WorkflowEngineState {
            graph,
            limits,
            lane_limits: checkpoint.get_lane_limits().clone(),
            status,
            paused: checkpoint.get_paused(),
            cancelled: checkpoint.get_cancelled(),
            records,
            flags: checkpoint.get_flags().clone(),
            cancelled_nodes: checkpoint.get_cancelled_nodes().iter().cloned().collect(),
            active_cancels: HashMap::new(),
            events: VecDeque::from(checkpoint.get_recent_events().clone()),
            next_event_seq: checkpoint.get_next_event_seq().max(1),
            next_insertion_seq: next_ins,
            state_version: 0,
        };
        Ok(Self {
            inner: Arc::new(RwLock::new(state)),
            notify: Arc::new(Notify::new()),
        })
    }

    /// Captures a serializable [`WorkflowCheckpoint`] of the current graph, records, flags, and counters.
    ///
    /// # Returns
    ///
    /// - `WorkflowCheckpoint` - Point-in-time checkpoint.
    #[must_use]
    pub fn checkpoint(&self) -> WorkflowCheckpoint {
        let Self { inner, .. } = self;
        let guard: RwLockReadGuard<'_, WorkflowEngineState> = safe_rwlock_read(inner);
        let mut cancelled_nodes: Vec<String> = guard.cancelled_nodes.iter().cloned().collect();
        cancelled_nodes.sort();
        WorkflowCheckpoint {
            version: WORKFLOW_CHECKPOINT_VERSION,
            created_at_ms: orchestrator_now_ms(),
            graph: guard.graph.clone(),
            limits: guard.limits,
            lane_limits: guard.lane_limits.clone(),
            status: guard.status,
            paused: guard.paused,
            cancelled: guard.cancelled,
            records: guard.records.clone(),
            flags: guard.flags.clone(),
            cancelled_nodes,
            next_event_seq: guard.next_event_seq,
            next_insertion_seq: guard.next_insertion_seq,
            recent_events: guard.events.iter().cloned().collect(),
        }
    }

    /// Returns a deterministic [`WorkflowSnapshot`] of current progress and per-node states.
    ///
    /// # Returns
    ///
    /// - `WorkflowSnapshot` - Progress snapshot.
    #[must_use]
    pub fn snapshot(&self) -> WorkflowSnapshot {
        let Self { inner, .. } = self;
        let guard: RwLockReadGuard<'_, WorkflowEngineState> = safe_rwlock_read(inner);
        Self::snapshot_locked(&guard)
    }

    /// Returns all buffered lifecycle events with `seq > since_seq` in ascending order.
    ///
    /// # Arguments
    ///
    /// - `u64` - Exclusive lower-bound sequence number (`0` returns all buffered events).
    ///
    /// # Returns
    ///
    /// - `Vec<WorkflowEvent>` - Matching events.
    #[must_use]
    pub fn events(&self, since_seq: u64) -> Vec<WorkflowEvent> {
        let Self { inner, .. } = self;
        let guard: RwLockReadGuard<'_, WorkflowEngineState> = safe_rwlock_read(inner);
        guard
            .events
            .iter()
            .filter(|ev: &&WorkflowEvent| ev.get_seq() > since_seq)
            .cloned()
            .collect()
    }

    /// Pauses dispatching of new nodes while allowing currently running nodes to complete gracefully.
    pub fn pause(&self) {
        let Self { inner, notify } = self;
        let mut guard: RwLockWriteGuard<'_, WorkflowEngineState> = safe_rwlock_write(inner);
        if guard.paused || guard.status.is_terminal() {
            return;
        }
        guard.paused = true;
        if guard.status == WorkflowStatus::Running {
            guard.status = WorkflowStatus::Paused;
        }
        guard.state_version = guard.state_version.saturating_add(1);
        Self::emit_locked(
            &mut guard,
            None,
            WorkflowEventKind::Paused,
            0,
            ORCH_DETAIL_PAUSED,
        );
        drop(guard);
        notify.notify_waiters();
    }

    /// Resumes dispatching after [`pause`](Self::pause).
    pub fn resume(&self) {
        let Self { inner, notify } = self;
        let mut guard: RwLockWriteGuard<'_, WorkflowEngineState> = safe_rwlock_write(inner);
        if !guard.paused {
            return;
        }
        guard.paused = false;
        if guard.status == WorkflowStatus::Paused {
            guard.status = WorkflowStatus::Running;
        }
        guard.state_version = guard.state_version.saturating_add(1);
        Self::emit_locked(
            &mut guard,
            None,
            WorkflowEventKind::Resumed,
            0,
            ORCH_DETAIL_RESUMED,
        );
        drop(guard);
        notify.notify_waiters();
    }

    /// Requests cooperative cancellation of the entire workflow and propagates it to all queued/pending nodes.
    pub fn cancel(&self) {
        let Self { inner, notify } = self;
        let handles: Vec<ActiveCancelHandleSet> = {
            let mut guard: RwLockWriteGuard<'_, WorkflowEngineState> = safe_rwlock_write(inner);
            guard.cancelled = true;
            guard.paused = false;
            let pending_ids: Vec<String> = guard
                .records
                .iter()
                .filter(|(_, r): &(&String, &WorkflowNodeRecord)| {
                    !r.get_state().is_terminal() && r.get_state() != WorkflowNodeState::Running
                })
                .map(|(id, _): (&String, &WorkflowNodeRecord)| id.clone())
                .collect();
            for id in pending_ids {
                let _: bool = guard.cancelled_nodes.insert(id.clone());
                if let Some(rec) = guard.records.get_mut(&id) {
                    let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Cancelled);
                    let _: &mut WorkflowNodeRecord =
                        rec.set_error(Some(ORCH_ERR_NODE_CANCELLED.to_string()));
                    let _: &mut WorkflowNodeRecord =
                        rec.set_finished_at_ms(Some(orchestrator_now_ms()));
                }
                Self::emit_locked(
                    &mut guard,
                    Some(id),
                    WorkflowEventKind::Cancelled,
                    0,
                    ORCH_DETAIL_CANCELLED,
                );
            }
            let active: Vec<ActiveCancelHandleSet> =
                guard.active_cancels.values().cloned().collect();
            if active.is_empty() && !guard.status.is_terminal() {
                guard.status = WorkflowStatus::Cancelled;
                Self::emit_locked(
                    &mut guard,
                    None,
                    WorkflowEventKind::Completed,
                    0,
                    ORCH_STATE_CANCELLED,
                );
            }
            guard.state_version = guard.state_version.saturating_add(1);
            active
        };
        for (flag, ctx_notify, sup_wake) in handles {
            flag.store(true, Ordering::SeqCst);
            ctx_notify.notify_waiters();
            sup_wake.notify_waiters();
        }
        notify.notify_waiters();
    }

    /// Cancels a single node and immediately propagates cancellation to dependent nodes that do not handle failures.
    ///
    /// # Arguments
    ///
    /// - `&str` - Identifier of the node to cancel.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the node existed and was not already terminal.
    pub fn cancel_node(&self, node_id: &str) -> bool {
        let Self { inner, notify } = self;
        let active: Option<ActiveCancelHandleSet> = {
            let mut guard: RwLockWriteGuard<'_, WorkflowEngineState> = safe_rwlock_write(inner);
            let Some(rec) = guard.records.get(node_id) else {
                return false;
            };
            if rec.get_state().is_terminal() {
                return false;
            }
            let was_running: bool = rec.get_state() == WorkflowNodeState::Running;
            let _: bool = guard.cancelled_nodes.insert(node_id.to_string());
            if !was_running {
                if let Some(rec_mut) = guard.records.get_mut(node_id) {
                    let _: &mut WorkflowNodeRecord =
                        rec_mut.set_state(WorkflowNodeState::Cancelled);
                    let _: &mut WorkflowNodeRecord =
                        rec_mut.set_error(Some(ORCH_ERR_NODE_CANCELLED.to_string()));
                    let _: &mut WorkflowNodeRecord =
                        rec_mut.set_finished_at_ms(Some(orchestrator_now_ms()));
                }
                Self::emit_locked(
                    &mut guard,
                    Some(node_id.to_string()),
                    WorkflowEventKind::Cancelled,
                    0,
                    ORCH_DETAIL_CANCELLED,
                );
                Self::propagate_cancellations_locked(&mut guard);
            }
            guard.state_version = guard.state_version.saturating_add(1);
            guard.active_cancels.get(node_id).cloned()
        };
        if let Some((flag, ctx_notify, sup_wake)) = active {
            flag.store(true, Ordering::SeqCst);
            ctx_notify.notify_waiters();
            sup_wake.notify_waiters();
        }
        notify.notify_waiters();
        true
    }

    /// Atomically validates and splices a [`WorkflowExpansion`] into the live graph.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional parent node identifier that triggered the expansion.
    /// - `WorkflowExpansion` - Follow-up nodes and edges to append.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<String>, WorkflowValidationError>` - Newly inserted node identifiers or validation error.
    pub fn expand(
        &self,
        parent_node_id: Option<&str>,
        expansion: WorkflowExpansion,
    ) -> Result<Vec<String>, WorkflowValidationError> {
        let Self { inner, notify } = self;
        let added: Vec<String> = {
            let mut guard: RwLockWriteGuard<'_, WorkflowEngineState> = safe_rwlock_write(inner);
            let added_ids: Vec<String> =
                Self::apply_expansion_locked(&mut guard, parent_node_id, expansion)?;
            guard.state_version = guard.state_version.saturating_add(1);
            added_ids
        };
        notify.notify_waiters();
        Ok(added)
    }

    /// Drives the workflow to completion asynchronously with global/lane concurrency, retries, timeouts, pause/resume, and cancellation.
    ///
    /// # Arguments
    ///
    /// - `SharedWorkflowExecutor` - Executor invoked for every dispatched node.
    ///
    /// # Returns
    ///
    /// - `WorkflowSnapshot` - Terminal workflow snapshot.
    pub async fn run_async(&self, executor: SharedWorkflowExecutor) -> WorkflowSnapshot {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.run_async_native(executor).await
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.run_async_wasm(executor).await
        }
    }

    /// Drives the workflow to completion synchronously, reusing or creating a Tokio runtime on native targets.
    ///
    /// # Arguments
    ///
    /// - `SharedWorkflowExecutor` - Executor invoked for every dispatched node.
    ///
    /// # Returns
    ///
    /// - `WorkflowSnapshot` - Terminal snapshot (or `Paused` snapshot on WebAssembly if paused).
    pub fn run_blocking(&self, executor: SharedWorkflowExecutor) -> WorkflowSnapshot {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let concurrency: usize = {
                let Self { inner, .. } = self;
                safe_rwlock_read(inner).limits.get_max_global_concurrency()
            };
            if let Ok(handle) = Handle::try_current() {
                if handle.runtime_flavor() == RuntimeFlavor::MultiThread {
                    return block_in_place(|| handle.block_on(self.run_async(executor)));
                }
                let engine: Self = self.clone();
                return scope(|s: &Scope<'_, '_>| {
                    s.spawn(move || {
                        if let Some(rt) = build_workflow_runtime(concurrency) {
                            rt.block_on(engine.run_async(executor))
                        } else {
                            engine.snapshot()
                        }
                    })
                    .join()
                    .unwrap_or_else(|_| self.snapshot())
                });
            }
            if let Some(rt) = build_workflow_runtime(concurrency) {
                rt.block_on(self.run_async(executor))
            } else {
                self.snapshot()
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.run_blocking_wasm(executor)
        }
    }

    /// Native Tokio reactive scheduler loop with zero busy-spinning and provably lossless wakeups.
    ///
    /// # Arguments
    ///
    /// - `SharedWorkflowExecutor` - Executor invoked for every dispatched node.
    ///
    /// # Returns
    ///
    /// - `WorkflowSnapshot` - Terminal workflow snapshot.
    #[cfg(not(target_arch = "wasm32"))]
    async fn run_async_native(&self, executor: SharedWorkflowExecutor) -> WorkflowSnapshot {
        let Self { inner, notify } = self;
        let handle: Handle = Handle::current();
        let (done_tx, mut done_rx): (
            UnboundedSender<NodeCompletion>,
            UnboundedReceiver<NodeCompletion>,
        ) = unbounded_channel();
        let mut pending_completions: VecDeque<NodeCompletion> = VecDeque::new();
        loop {
            while let Ok(comp) = done_rx.try_recv() {
                pending_completions.push_back(comp);
            }
            let (to_spawn, next_wakeup_ms, step_version, finished): DispatchStepResult = {
                let mut guard: RwLockWriteGuard<'_, WorkflowEngineState> = inner.write().await;
                if guard.status.is_terminal() {
                    return Self::snapshot_locked(&guard);
                }
                if guard.status == WorkflowStatus::Pending && !guard.paused && !guard.cancelled {
                    guard.status = WorkflowStatus::Running;
                }
                let now_ms: u64 = orchestrator_now_ms();
                while let Some(comp) = pending_completions.pop_front() {
                    Self::apply_completion_locked(&mut guard, comp, now_ms);
                }
                Self::settle_and_dispatch_locked(&mut guard, now_ms)
            };
            if let Some(snap) = finished {
                return snap;
            }
            for ticket in to_spawn {
                let tx: UnboundedSender<NodeCompletion> = done_tx.clone();
                let exec_c: SharedWorkflowExecutor = Arc::clone(&executor);
                let notify_c: Arc<Notify> = Arc::clone(notify);
                let h_c: Handle = handle.clone();
                drop(handle.spawn(supervise_dispatched_node(h_c, exec_c, ticket, tx, notify_c)));
            }
            let to_cancel_handles: Vec<ActiveCancelHandleSet> = {
                let guard: RwLockReadGuard<'_, WorkflowEngineState> = inner.read().await;
                if guard.cancelled {
                    guard.active_cancels.values().cloned().collect()
                } else {
                    Vec::new()
                }
            };
            for (flag, ctx_notify, sup_wake) in to_cancel_handles {
                flag.store(true, Ordering::SeqCst);
                ctx_notify.notify_waiters();
                sup_wake.notify_waiters();
            }
            let mut notified: Pin<Box<Notified<'_>>> = Box::pin(notify.notified());
            notified.as_mut().enable();
            if let Ok(comp) = done_rx.try_recv() {
                pending_completions.push_back(comp);
                continue;
            }
            let version_changed: bool = inner.read().await.state_version != step_version;
            if version_changed {
                continue;
            }
            if let Some(wake_ms) = next_wakeup_ms {
                let now: u64 = orchestrator_now_ms();
                if wake_ms > now {
                    drop(timeout(Duration::from_millis(wake_ms - now), notified).await);
                }
            } else {
                notified.await;
            }
        }
    }

    /// Single-threaded WebAssembly async scheduler loop driving ready nodes sequentially.
    ///
    /// # Arguments
    ///
    /// - `SharedWorkflowExecutor` - Executor invoked for every dispatched node.
    ///
    /// # Returns
    ///
    /// - `WorkflowSnapshot` - Terminal workflow snapshot.
    #[cfg(target_arch = "wasm32")]
    async fn run_async_wasm(&self, executor: SharedWorkflowExecutor) -> WorkflowSnapshot {
        let Self { inner, notify } = self;
        loop {
            let (mut to_spawn, _, _, finished): DispatchStepResult = {
                let mut guard: RwLockWriteGuard<'_, WorkflowEngineState> = inner.write().await;
                if guard.status.is_terminal() {
                    return Self::snapshot_locked(&guard);
                }
                if guard.status == WorkflowStatus::Pending && !guard.paused && !guard.cancelled {
                    guard.status = WorkflowStatus::Running;
                }
                let now_ms: u64 = orchestrator_now_ms();
                Self::promote_all_retrying_wasm(&mut guard);
                Self::settle_and_dispatch_locked(&mut guard, now_ms)
            };
            if let Some(snap) = finished {
                return snap;
            }
            if to_spawn.is_empty() {
                notify.notified().await;
                continue;
            }
            let ticket: DispatchedNode = to_spawn.remove(0);
            for extra in to_spawn {
                let id: String = extra.context.get_node().get_id().clone();
                let mut guard: RwLockWriteGuard<'_, WorkflowEngineState> = inner.write().await;
                let _: Option<ActiveCancelHandleSet> = guard.active_cancels.remove(&id);
                if let Some(rec) = guard.records.get_mut(&id) {
                    let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Queued);
                    let _: &mut WorkflowNodeRecord =
                        rec.set_attempts(rec.get_attempts().saturating_sub(1));
                }
            }
            let node_id: String = ticket.context.get_node().get_id().clone();
            let cancel_flag: Arc<AtomicBool> = ticket.context.cancel_token();
            let outcome: Result<WorkflowNodeOutput, String> =
                executor.execute_async(ticket.context).await;
            let now_ms: u64 = orchestrator_now_ms();
            let mut guard: RwLockWriteGuard<'_, WorkflowEngineState> = inner.write().await;
            Self::apply_completion_locked(
                &mut guard,
                NodeCompletion {
                    node_id,
                    attempt_number: ticket.attempt_number,
                    cancelled: cancel_flag.load(Ordering::SeqCst),
                    elapsed_ms: 0,
                    outcome,
                },
                now_ms,
            );
        }
    }

    /// Single-threaded WebAssembly synchronous scheduler loop returning immediately if paused.
    ///
    /// # Arguments
    ///
    /// - `SharedWorkflowExecutor` - Executor invoked for every dispatched node.
    ///
    /// # Returns
    ///
    /// - `WorkflowSnapshot` - Terminal or `Paused` workflow snapshot.
    #[cfg(target_arch = "wasm32")]
    fn run_blocking_wasm(&self, executor: SharedWorkflowExecutor) -> WorkflowSnapshot {
        let Self { inner, .. } = self;
        loop {
            let (mut to_spawn, _, _, finished): DispatchStepResult = {
                let mut guard: RwLockWriteGuard<'_, WorkflowEngineState> = safe_rwlock_write(inner);
                if guard.status.is_terminal() {
                    return Self::snapshot_locked(&guard);
                }
                if guard.paused {
                    guard.status = WorkflowStatus::Paused;
                    return Self::snapshot_locked(&guard);
                }
                if guard.status == WorkflowStatus::Pending && !guard.cancelled {
                    guard.status = WorkflowStatus::Running;
                }
                let now_ms: u64 = orchestrator_now_ms();
                Self::promote_all_retrying_wasm(&mut guard);
                Self::settle_and_dispatch_locked(&mut guard, now_ms)
            };
            if let Some(snap) = finished {
                return snap;
            }
            if to_spawn.is_empty() {
                return self.snapshot();
            }
            let ticket: DispatchedNode = to_spawn.remove(0);
            for extra in to_spawn {
                let id: String = extra.context.get_node().get_id().clone();
                let mut guard: RwLockWriteGuard<'_, WorkflowEngineState> = safe_rwlock_write(inner);
                let _: Option<ActiveCancelHandleSet> = guard.active_cancels.remove(&id);
                if let Some(rec) = guard.records.get_mut(&id) {
                    let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Queued);
                    let _: &mut WorkflowNodeRecord =
                        rec.set_attempts(rec.get_attempts().saturating_sub(1));
                }
            }
            let node_id: String = ticket.context.get_node().get_id().clone();
            let cancel_flag: Arc<AtomicBool> = ticket.context.cancel_token();
            let outcome: Result<WorkflowNodeOutput, String> =
                run_node_sync_wasm(&executor, ticket.context);
            let now_ms: u64 = orchestrator_now_ms();
            let mut guard: RwLockWriteGuard<'_, WorkflowEngineState> = safe_rwlock_write(inner);
            Self::apply_completion_locked(
                &mut guard,
                NodeCompletion {
                    node_id,
                    attempt_number: ticket.attempt_number,
                    cancelled: cancel_flag.load(Ordering::SeqCst),
                    elapsed_ms: 0,
                    outcome,
                },
                now_ms,
            );
        }
    }

    /// Immediately promotes retrying nodes on WebAssembly where blocking sleeps are unavailable.
    ///
    /// # Arguments
    ///
    /// - `&mut WorkflowEngineState` - Locked engine state.
    #[cfg(target_arch = "wasm32")]
    fn promote_all_retrying_wasm(state: &mut WorkflowEngineState) {
        for rec in state.records.values_mut() {
            if rec.get_state() == WorkflowNodeState::Retrying {
                let _: &mut WorkflowNodeRecord = rec.set_next_retry_at_ms(None);
                let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Pending);
            }
        }
    }

    /// Applies one completed node attempt under the write lock, handling retries, flags, expansions, and aborts.
    ///
    /// # Arguments
    ///
    /// - `&mut WorkflowEngineState` - Locked engine state.
    /// - `NodeCompletion` - Completed attempt payload.
    /// - `u64` - Current Unix epoch timestamp in milliseconds.
    fn apply_completion_locked(
        state: &mut WorkflowEngineState,
        completion: NodeCompletion,
        now_ms: u64,
    ) {
        let _: Option<ActiveCancelHandleSet> = state.active_cancels.remove(&completion.node_id);
        state.state_version = state.state_version.saturating_add(1);
        let is_cancelled: bool = completion.cancelled
            || state.cancelled
            || state.cancelled_nodes.contains(&completion.node_id);
        if is_cancelled {
            if let Some(rec) = state.records.get_mut(&completion.node_id) {
                let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Cancelled);
                let _: &mut WorkflowNodeRecord =
                    rec.set_error(Some(ORCH_ERR_NODE_CANCELLED.to_string()));
                let _: &mut WorkflowNodeRecord = rec.set_finished_at_ms(Some(now_ms));
                let _: &mut WorkflowNodeRecord = rec.set_elapsed_ms(completion.elapsed_ms);
            }
            Self::emit_locked(
                state,
                Some(completion.node_id),
                WorkflowEventKind::Cancelled,
                completion.attempt_number,
                ORCH_DETAIL_CANCELLED,
            );
            return;
        }
        let Some(node) = state.graph.node(&completion.node_id).cloned() else {
            return;
        };
        match completion.outcome {
            Ok(output) => {
                for (k, v) in output.get_set_flags() {
                    let _: Option<bool> = state.flags.insert(k.clone(), *v);
                }
                if !output.get_expansion().is_empty()
                    && let Err(val_err) = Self::apply_expansion_locked(
                        state,
                        Some(&completion.node_id),
                        output.get_expansion().clone(),
                    )
                {
                    let msg: String = val_err.to_string();
                    if let Some(rec) = state.records.get_mut(&completion.node_id) {
                        let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Failed);
                        let _: &mut WorkflowNodeRecord = rec.set_error(Some(msg.clone()));
                        let _: &mut WorkflowNodeRecord = rec.set_finished_at_ms(Some(now_ms));
                        let _: &mut WorkflowNodeRecord = rec.set_elapsed_ms(completion.elapsed_ms);
                    }
                    Self::emit_locked(
                        state,
                        Some(completion.node_id),
                        WorkflowEventKind::Failed,
                        completion.attempt_number,
                        &msg,
                    );
                    if node.get_failure_policy() == WorkflowFailurePolicy::AbortWorkflow {
                        state.cancelled = true;
                    }
                    return;
                }
                if let Some(rec) = state.records.get_mut(&completion.node_id) {
                    let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Succeeded);
                    let _: &mut WorkflowNodeRecord = rec.set_output_text(output.get_text().clone());
                    let _: &mut WorkflowNodeRecord = rec.set_output_data(output.get_data().clone());
                    let _: &mut WorkflowNodeRecord = rec.set_error(None);
                    let _: &mut WorkflowNodeRecord = rec.set_finished_at_ms(Some(now_ms));
                    let _: &mut WorkflowNodeRecord = rec.set_elapsed_ms(completion.elapsed_ms);
                }
                Self::emit_locked(
                    state,
                    Some(completion.node_id),
                    WorkflowEventKind::Succeeded,
                    completion.attempt_number,
                    ORCH_STATE_SUCCEEDED,
                );
            }
            Err(err_msg) => {
                let attempt_idx: u32 = completion.attempt_number.saturating_sub(1);
                if attempt_idx < node.get_retry().get_max_retries() {
                    let seed: u64 = retry_seed_for(&completion.node_id, attempt_idx);
                    let delay: u64 = node.get_retry().delay_ms(attempt_idx, seed);
                    let wake_at: u64 = now_ms.saturating_add(delay);
                    if let Some(rec) = state.records.get_mut(&completion.node_id) {
                        let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Retrying);
                        let _: &mut WorkflowNodeRecord = rec.set_error(Some(err_msg.clone()));
                        let _: &mut WorkflowNodeRecord = rec.set_next_retry_at_ms(Some(wake_at));
                        let _: &mut WorkflowNodeRecord = rec.set_elapsed_ms(completion.elapsed_ms);
                    }
                    let detail: String = format!("retry in {delay}ms: {err_msg}");
                    Self::emit_locked(
                        state,
                        Some(completion.node_id),
                        WorkflowEventKind::Retrying,
                        completion.attempt_number,
                        &detail,
                    );
                } else {
                    if let Some(rec) = state.records.get_mut(&completion.node_id) {
                        let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Failed);
                        let _: &mut WorkflowNodeRecord = rec.set_error(Some(err_msg.clone()));
                        let _: &mut WorkflowNodeRecord = rec.set_finished_at_ms(Some(now_ms));
                        let _: &mut WorkflowNodeRecord = rec.set_elapsed_ms(completion.elapsed_ms);
                    }
                    Self::emit_locked(
                        state,
                        Some(completion.node_id),
                        WorkflowEventKind::Failed,
                        completion.attempt_number,
                        &err_msg,
                    );
                    if node.get_failure_policy() == WorkflowFailurePolicy::AbortWorkflow {
                        state.cancelled = true;
                    }
                }
            }
        }
    }

    /// Promotes due retries, propagates skips/cancellations, enqueues ready nodes, and dispatches up to concurrency caps.
    ///
    /// # Arguments
    ///
    /// - `&mut WorkflowEngineState` - Locked engine state.
    /// - `u64` - Current Unix epoch timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `DispatchStepResult` - Tickets to spawn, earliest retry wake timestamp, state version, and terminal snapshot if done.
    fn settle_and_dispatch_locked(
        state: &mut WorkflowEngineState,
        now_ms: u64,
    ) -> DispatchStepResult {
        if state.cancelled {
            let ids: Vec<String> = state
                .records
                .iter()
                .filter(|(_, r): &(&String, &WorkflowNodeRecord)| {
                    !r.get_state().is_terminal() && r.get_state() != WorkflowNodeState::Running
                })
                .map(|(id, _): (&String, &WorkflowNodeRecord)| id.clone())
                .collect();
            for id in ids {
                if let Some(rec) = state.records.get_mut(&id) {
                    let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Cancelled);
                    let _: &mut WorkflowNodeRecord =
                        rec.set_error(Some(ORCH_ERR_NODE_CANCELLED.to_string()));
                    let _: &mut WorkflowNodeRecord = rec.set_finished_at_ms(Some(now_ms));
                }
                Self::emit_locked(
                    state,
                    Some(id),
                    WorkflowEventKind::Cancelled,
                    0,
                    ORCH_DETAIL_CANCELLED,
                );
            }
        }
        for rec in state.records.values_mut() {
            if rec.get_state() == WorkflowNodeState::Retrying
                && rec
                    .try_get_next_retry_at_ms()
                    .is_none_or(|ts: u64| ts <= now_ms)
            {
                let _: &mut WorkflowNodeRecord = rec.set_next_retry_at_ms(None);
                let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Pending);
            }
        }
        let fallback_owners: HashMap<String, Vec<String>> = {
            let mut map: HashMap<String, Vec<String>> = HashMap::new();
            for node in state.graph.get_nodes() {
                if let Some(fb) = node.try_get_fallback_node_id() {
                    map.entry(fb.to_string())
                        .or_default()
                        .push(node.get_id().clone());
                }
            }
            map
        };
        let nodes_snapshot: Vec<WorkflowNode> = state.graph.get_nodes().clone();
        loop {
            let mut changed: bool = false;
            for node in &nodes_snapshot {
                let id: &String = node.get_id();
                let is_pending: bool =
                    state.records.get(id).is_some_and(|r: &WorkflowNodeRecord| {
                        r.get_state() == WorkflowNodeState::Pending
                    });
                if !is_pending {
                    continue;
                }
                if state.cancelled_nodes.contains(id) {
                    if let Some(rec) = state.records.get_mut(id) {
                        let _: &mut WorkflowNodeRecord =
                            rec.set_state(WorkflowNodeState::Cancelled);
                        let _: &mut WorkflowNodeRecord = rec.set_finished_at_ms(Some(now_ms));
                    }
                    Self::emit_locked(
                        state,
                        Some(id.clone()),
                        WorkflowEventKind::Cancelled,
                        0,
                        ORCH_DETAIL_CANCELLED,
                    );
                    changed = true;
                    continue;
                }
                let owners: &[String] = fallback_owners
                    .get(id)
                    .map(|v: &Vec<String>| v.as_slice())
                    .unwrap_or(&[]);
                let owners_settled: bool = owners.iter().all(|owner: &String| {
                    state
                        .records
                        .get(owner)
                        .is_some_and(|r: &WorkflowNodeRecord| r.get_state().is_terminal())
                });
                let deps_settled: bool = node.get_dependencies().iter().all(|dep: &String| {
                    state
                        .records
                        .get(dep)
                        .is_some_and(|r: &WorkflowNodeRecord| r.get_state().is_terminal())
                });
                if !owners_settled || !deps_settled {
                    continue;
                }
                if !owners.is_empty()
                    && !owners.iter().any(|owner: &String| {
                        state
                            .records
                            .get(owner)
                            .is_some_and(|r: &WorkflowNodeRecord| {
                                r.get_state() == WorkflowNodeState::Failed
                            })
                    })
                {
                    if let Some(rec) = state.records.get_mut(id) {
                        let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Skipped);
                        let _: &mut WorkflowNodeRecord = rec.set_finished_at_ms(Some(now_ms));
                    }
                    Self::emit_locked(
                        state,
                        Some(id.clone()),
                        WorkflowEventKind::Skipped,
                        0,
                        ORCH_DETAIL_FALLBACK_UNUSED,
                    );
                    changed = true;
                    continue;
                }
                let mut dep_cancelled: bool = false;
                let mut dep_failed_blocking: bool = false;
                for dep in node.get_dependencies() {
                    let dep_state: WorkflowNodeState = state
                        .records
                        .get(dep)
                        .map(|r: &WorkflowNodeRecord| r.get_state())
                        .unwrap_or(WorkflowNodeState::Pending);
                    let is_fb_owner: bool = owners.iter().any(|o: &String| o == dep);
                    let handles_fail: bool = node.get_allow_failed_deps()
                        || node.get_condition().handles_failure_of(dep)
                        || is_fb_owner;
                    if dep_state == WorkflowNodeState::Cancelled && !handles_fail {
                        dep_cancelled = true;
                        break;
                    }
                    if matches!(
                        dep_state,
                        WorkflowNodeState::Failed | WorkflowNodeState::Skipped
                    ) && !handles_fail
                    {
                        let dep_continue: bool =
                            state.graph.node(dep).is_some_and(|d: &WorkflowNode| {
                                d.get_failure_policy() == WorkflowFailurePolicy::ContinueOnError
                            });
                        if !dep_continue {
                            dep_failed_blocking = true;
                        }
                    }
                }
                if dep_cancelled {
                    if let Some(rec) = state.records.get_mut(id) {
                        let _: &mut WorkflowNodeRecord =
                            rec.set_state(WorkflowNodeState::Cancelled);
                        let _: &mut WorkflowNodeRecord = rec.set_finished_at_ms(Some(now_ms));
                    }
                    Self::emit_locked(
                        state,
                        Some(id.clone()),
                        WorkflowEventKind::Cancelled,
                        0,
                        ORCH_DETAIL_DEP_CANCELLED,
                    );
                    changed = true;
                } else if dep_failed_blocking {
                    if let Some(rec) = state.records.get_mut(id) {
                        let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Skipped);
                        let _: &mut WorkflowNodeRecord = rec.set_finished_at_ms(Some(now_ms));
                    }
                    Self::emit_locked(
                        state,
                        Some(id.clone()),
                        WorkflowEventKind::Skipped,
                        0,
                        ORCH_DETAIL_DEP_FAILED,
                    );
                    changed = true;
                } else if !node.get_condition().evaluate(
                    node.get_dependencies(),
                    &state.records,
                    &state.flags,
                ) {
                    if let Some(rec) = state.records.get_mut(id) {
                        let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Skipped);
                        let _: &mut WorkflowNodeRecord = rec.set_finished_at_ms(Some(now_ms));
                    }
                    Self::emit_locked(
                        state,
                        Some(id.clone()),
                        WorkflowEventKind::Skipped,
                        0,
                        ORCH_DETAIL_COND_FALSE,
                    );
                    changed = true;
                } else {
                    if let Some(rec) = state.records.get_mut(id) {
                        let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Queued);
                    }
                    Self::emit_locked(
                        state,
                        Some(id.clone()),
                        WorkflowEventKind::Queued,
                        0,
                        ORCH_STATE_QUEUED,
                    );
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        let mut to_spawn: Vec<DispatchedNode> = Vec::new();
        let mut in_flight: usize = state
            .records
            .values()
            .filter(|r: &&WorkflowNodeRecord| r.get_state() == WorkflowNodeState::Running)
            .count();
        if !state.paused && !state.cancelled {
            let mut lane_running: HashMap<String, usize> = HashMap::new();
            for node in state.graph.get_nodes() {
                if !node.get_lane().is_empty()
                    && state
                        .records
                        .get(node.get_id())
                        .is_some_and(|r: &WorkflowNodeRecord| {
                            r.get_state() == WorkflowNodeState::Running
                        })
                {
                    let count: &mut usize =
                        lane_running.entry(node.get_lane().clone()).or_insert(0);
                    *count = count.saturating_add(1);
                }
            }
            let mut queued: Vec<(i32, u64, String)> = Vec::new();
            for node in state.graph.get_nodes() {
                if let Some(rec) = state.records.get(node.get_id())
                    && rec.get_state() == WorkflowNodeState::Queued
                {
                    queued.push((
                        node.get_priority(),
                        rec.get_insertion_seq(),
                        node.get_id().clone(),
                    ));
                }
            }
            queued.sort_by_key(|(prio, seq, id): &(i32, u64, String)| {
                (-i64::from(*prio), *seq, id.clone())
            });
            let global_cap: usize = state.limits.get_max_global_concurrency().max(1);
            for (_, _, id) in queued {
                if in_flight >= global_cap {
                    break;
                }
                let Some(node) = state.graph.node(&id).cloned() else {
                    continue;
                };
                let lane: &str = node.get_lane().as_str();
                if !lane.is_empty() {
                    let lane_cap: usize = state
                        .lane_limits
                        .get(lane)
                        .copied()
                        .unwrap_or_else(|| state.limits.get_default_lane_concurrency());
                    let cur: usize = lane_running.get(lane).copied().unwrap_or(0);
                    if lane_cap > 0 && cur >= lane_cap {
                        continue;
                    }
                    let _: Option<usize> =
                        lane_running.insert(lane.to_string(), cur.saturating_add(1));
                }
                let mut dep_outputs: BTreeMap<String, String> = BTreeMap::new();
                let mut dep_data: BTreeMap<String, Value> = BTreeMap::new();
                for dep in node.get_dependencies() {
                    if let Some(drec) = state.records.get(dep)
                        && drec.get_state() == WorkflowNodeState::Succeeded
                    {
                        let _: Option<String> =
                            dep_outputs.insert(dep.clone(), drec.get_output_text().clone());
                        let _: Option<Value> =
                            dep_data.insert(dep.clone(), drec.get_output_data().clone());
                    }
                }
                let attempt_number: u32 = match state.records.get_mut(&id) {
                    Some(rec) => {
                        let next_att: u32 = rec.get_attempts().saturating_add(1);
                        let _: &mut WorkflowNodeRecord = rec.set_attempts(next_att);
                        let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Running);
                        let _: &mut WorkflowNodeRecord = rec.set_started_at_ms(Some(now_ms));
                        next_att
                    }
                    None => continue,
                };
                let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
                let cancel_notify: Arc<Notify> = Arc::new(Notify::new());
                let sup_wake: Arc<Notify> = Arc::new(Notify::new());
                let _: Option<ActiveCancelHandleSet> = state.active_cancels.insert(
                    id.clone(),
                    (
                        Arc::clone(&cancel_flag),
                        Arc::clone(&cancel_notify),
                        Arc::clone(&sup_wake),
                    ),
                );
                #[cfg(not(target_arch = "wasm32"))]
                let timeout_ms: Option<u64> = node.try_get_timeout_ms();
                let context: WorkflowExecutionContext = WorkflowExecutionContext {
                    workflow_id: state.graph.get_id().clone(),
                    node,
                    attempt: attempt_number.saturating_sub(1),
                    dependency_outputs: dep_outputs,
                    dependency_data: dep_data,
                    flags: state.flags.clone(),
                    cancel_flag,
                    cancel_notify,
                };
                Self::emit_locked(
                    state,
                    Some(id),
                    WorkflowEventKind::Started,
                    attempt_number,
                    ORCH_EV_STARTED,
                );
                to_spawn.push(DispatchedNode {
                    context,
                    #[cfg(not(target_arch = "wasm32"))]
                    supervisor_wake: sup_wake,
                    #[cfg(not(target_arch = "wasm32"))]
                    timeout_ms,
                    attempt_number,
                });
                in_flight = in_flight.saturating_add(1);
            }
        }
        let next_wakeup_ms: Option<u64> = state
            .records
            .values()
            .filter(|r: &&WorkflowNodeRecord| r.get_state() == WorkflowNodeState::Retrying)
            .filter_map(|r: &WorkflowNodeRecord| r.try_get_next_retry_at_ms())
            .min();
        let has_retrying: bool = state
            .records
            .values()
            .any(|r: &WorkflowNodeRecord| r.get_state() == WorkflowNodeState::Retrying);
        let has_queued: bool = state
            .records
            .values()
            .any(|r: &WorkflowNodeRecord| r.get_state() == WorkflowNodeState::Queued);
        let has_pending: bool = state
            .records
            .values()
            .any(|r: &WorkflowNodeRecord| r.get_state() == WorkflowNodeState::Pending);
        if in_flight == 0 && !has_retrying && !has_queued && has_pending && !state.paused {
            let stuck_ids: Vec<String> = state
                .records
                .iter()
                .filter(|(_, r): &(&String, &WorkflowNodeRecord)| {
                    r.get_state() == WorkflowNodeState::Pending
                })
                .map(|(id, _): (&String, &WorkflowNodeRecord)| id.clone())
                .collect();
            for id in stuck_ids {
                if let Some(rec) = state.records.get_mut(&id) {
                    let _: &mut WorkflowNodeRecord = rec.set_state(WorkflowNodeState::Failed);
                    let _: &mut WorkflowNodeRecord =
                        rec.set_error(Some(ORCH_ERR_STALLED_GRAPH.to_string()));
                    let _: &mut WorkflowNodeRecord = rec.set_finished_at_ms(Some(now_ms));
                }
                Self::emit_locked(
                    state,
                    Some(id),
                    WorkflowEventKind::Failed,
                    0,
                    ORCH_ERR_STALLED_GRAPH,
                );
            }
            let final_status: WorkflowStatus = Self::compute_terminal_status(state);
            state.status = final_status;
            Self::emit_locked(
                state,
                None,
                WorkflowEventKind::Completed,
                0,
                final_status.as_str(),
            );
            return (
                Vec::new(),
                None,
                state.state_version,
                Some(Self::snapshot_locked(state)),
            );
        }
        if in_flight == 0 && !has_retrying && !has_queued && !has_pending {
            let final_status: WorkflowStatus = Self::compute_terminal_status(state);
            state.status = final_status;
            Self::emit_locked(
                state,
                None,
                WorkflowEventKind::Completed,
                0,
                final_status.as_str(),
            );
            return (
                Vec::new(),
                None,
                state.state_version,
                Some(Self::snapshot_locked(state)),
            );
        }
        if in_flight == 0 && state.paused {
            state.status = WorkflowStatus::Paused;
        }
        (to_spawn, next_wakeup_ms, state.state_version, None)
    }

    /// Computes the terminal [`WorkflowStatus`] once zero active, queued, retrying, or pending nodes remain.
    ///
    /// # Arguments
    ///
    /// - `&WorkflowEngineState` - Locked engine state.
    ///
    /// # Returns
    ///
    /// - `WorkflowStatus` - `Cancelled`, `Failed`, or `Succeeded`.
    #[must_use]
    fn compute_terminal_status(state: &WorkflowEngineState) -> WorkflowStatus {
        if state.cancelled {
            return WorkflowStatus::Cancelled;
        }
        for node in state.graph.get_nodes() {
            let Some(rec) = state.records.get(node.get_id()) else {
                continue;
            };
            if rec.get_state() != WorkflowNodeState::Failed {
                continue;
            }
            if node.get_failure_policy() == WorkflowFailurePolicy::ContinueOnError {
                continue;
            }
            let fallback_ok: bool = node.try_get_fallback_node_id().is_some_and(|fb: &str| {
                state.records.get(fb).is_some_and(|r: &WorkflowNodeRecord| {
                    r.get_state() == WorkflowNodeState::Succeeded
                })
            });
            if !fallback_ok {
                return WorkflowStatus::Failed;
            }
        }
        WorkflowStatus::Succeeded
    }

    /// Propagates cancellation from newly cancelled nodes to downstream `Pending` dependents without waiting for a run loop tick.
    ///
    /// # Arguments
    ///
    /// - `&mut WorkflowEngineState` - Locked engine state.
    fn propagate_cancellations_locked(state: &mut WorkflowEngineState) {
        let now_ms: u64 = orchestrator_now_ms();
        let nodes_snapshot: Vec<WorkflowNode> = state.graph.get_nodes().clone();
        loop {
            let mut changed: bool = false;
            for node in &nodes_snapshot {
                let id: &String = node.get_id();
                let is_pending_or_queued: bool =
                    state.records.get(id).is_some_and(|r: &WorkflowNodeRecord| {
                        matches!(
                            r.get_state(),
                            WorkflowNodeState::Pending | WorkflowNodeState::Queued
                        )
                    });
                if !is_pending_or_queued {
                    continue;
                }
                let blocked_by_cancel: bool = node.get_dependencies().iter().any(|dep: &String| {
                    let is_cancelled: bool =
                        state
                            .records
                            .get(dep)
                            .is_some_and(|r: &WorkflowNodeRecord| {
                                r.get_state() == WorkflowNodeState::Cancelled
                            });
                    is_cancelled
                        && !node.get_allow_failed_deps()
                        && !node.get_condition().handles_failure_of(dep)
                });
                if blocked_by_cancel {
                    if let Some(rec) = state.records.get_mut(id) {
                        let _: &mut WorkflowNodeRecord =
                            rec.set_state(WorkflowNodeState::Cancelled);
                        let _: &mut WorkflowNodeRecord =
                            rec.set_error(Some(ORCH_DETAIL_DEP_CANCELLED.to_string()));
                        let _: &mut WorkflowNodeRecord = rec.set_finished_at_ms(Some(now_ms));
                    }
                    Self::emit_locked(
                        state,
                        Some(id.clone()),
                        WorkflowEventKind::Cancelled,
                        0,
                        ORCH_DETAIL_DEP_CANCELLED,
                    );
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
    }

    /// Atomically validates and merges `expansion` into a cloned candidate graph before committing it.
    ///
    /// # Arguments
    ///
    /// - `&mut WorkflowEngineState` - Locked engine state.
    /// - `Option<&str>` - Optional triggering parent node identifier.
    /// - `WorkflowExpansion` - Nodes and edges to splice in.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<String>, WorkflowValidationError>` - Newly added node identifiers or validation error.
    fn apply_expansion_locked(
        state: &mut WorkflowEngineState,
        parent_node_id: Option<&str>,
        expansion: WorkflowExpansion,
    ) -> Result<Vec<String>, WorkflowValidationError> {
        if expansion.is_empty() {
            return Ok(Vec::new());
        }
        let mut candidate: WorkflowGraph = state.graph.clone();
        let mut new_ids: Vec<String> = Vec::with_capacity(expansion.get_nodes().len());
        let mut new_id_set: HashSet<String> = HashSet::new();
        for node in expansion.get_nodes().clone() {
            let id: String = node.get_id().clone();
            new_ids.push(id.clone());
            let _: bool = new_id_set.insert(id);
            let _: &mut WorkflowGraph = candidate.add_node(node);
        }
        for edge in expansion.get_edges() {
            let from: &String = edge.get_from();
            let to: &String = edge.get_to();
            if !new_id_set.contains(to)
                && let Some(rec) = state.records.get(to)
                && rec.get_state() != WorkflowNodeState::Pending
            {
                return Err(WorkflowValidationError::EdgeTargetNotPending {
                    from: from.clone(),
                    to: to.clone(),
                });
            }
            candidate.add_edge(from.clone(), to.clone())?;
        }
        let _: Vec<String> = candidate.validate(&state.limits)?;
        state.graph = candidate;
        for id in &new_ids {
            let seq: u64 = state.next_insertion_seq;
            state.next_insertion_seq = state.next_insertion_seq.saturating_add(1);
            let _: Option<WorkflowNodeRecord> = state
                .records
                .insert(id.clone(), make_pending_record(id.clone(), seq));
        }
        let detail: String = format!(
            "added {} node(s) and {} edge(s)",
            new_ids.len(),
            expansion.get_edges().len()
        );
        Self::emit_locked(
            state,
            parent_node_id.map(str::to_string),
            WorkflowEventKind::Expanded,
            0,
            &detail,
        );
        Ok(new_ids)
    }

    /// Appends one lifecycle event to the bounded ring buffer while holding the engine write lock.
    ///
    /// # Arguments
    ///
    /// - `&mut WorkflowEngineState` - Locked engine state.
    /// - `Option<String>` - Optional associated node identifier.
    /// - `WorkflowEventKind` - Event kind.
    /// - `u32` - 1-based attempt number (`0` for workflow-scoped events).
    /// - `&str` - Concise event detail.
    fn emit_locked(
        state: &mut WorkflowEngineState,
        node_id: Option<String>,
        kind: WorkflowEventKind,
        attempt: u32,
        detail: &str,
    ) {
        let cap: usize = state.limits.get_max_events();
        let seq: u64 = state.next_event_seq;
        state.next_event_seq = state.next_event_seq.saturating_add(1);
        if cap == 0 {
            return;
        }
        state.events.push_back(WorkflowEvent {
            seq,
            timestamp_ms: orchestrator_now_ms(),
            workflow_id: state.graph.get_id().clone(),
            node_id,
            kind,
            attempt,
            detail: detail.to_string(),
        });
        while state.events.len() > cap {
            let _: Option<WorkflowEvent> = state.events.pop_front();
        }
    }

    /// Builds a deterministic [`WorkflowSnapshot`] while holding a read or write guard.
    ///
    /// # Arguments
    ///
    /// - `&WorkflowEngineState` - Locked engine state.
    ///
    /// # Returns
    ///
    /// - `WorkflowSnapshot` - Populated progress snapshot.
    #[must_use]
    fn snapshot_locked(state: &WorkflowEngineState) -> WorkflowSnapshot {
        let mut nodes: Vec<WorkflowNodeRecord> = state.records.values().cloned().collect();
        nodes
            .sort_by_key(|r: &WorkflowNodeRecord| (r.get_insertion_seq(), r.get_node_id().clone()));
        let mut pending: usize = 0;
        let mut queued: usize = 0;
        let mut running: usize = 0;
        let mut retrying: usize = 0;
        let mut succeeded: usize = 0;
        let mut failed: usize = 0;
        let mut skipped: usize = 0;
        let mut cancelled: usize = 0;
        for rec in &nodes {
            match rec.get_state() {
                WorkflowNodeState::Pending => pending += 1,
                WorkflowNodeState::Queued => queued += 1,
                WorkflowNodeState::Running => running += 1,
                WorkflowNodeState::Retrying => retrying += 1,
                WorkflowNodeState::Succeeded => succeeded += 1,
                WorkflowNodeState::Failed => failed += 1,
                WorkflowNodeState::Skipped => skipped += 1,
                WorkflowNodeState::Cancelled => cancelled += 1,
            }
        }
        let total: usize = nodes.len();
        let terminal: usize = succeeded + failed + skipped + cancelled;
        let progress_percent: u8 = if total == 0 {
            ORCH_PERCENT_MAX as u8
        } else {
            ((terminal as u128).saturating_mul(ORCH_PERCENT_MAX) / (total as u128)) as u8
        };
        WorkflowSnapshot {
            workflow_id: state.graph.get_id().clone(),
            title: state.graph.get_title().clone(),
            status: state.status,
            total_nodes: total,
            pending_nodes: pending,
            queued_nodes: queued,
            running_nodes: running,
            retrying_nodes: retrying,
            succeeded_nodes: succeeded,
            failed_nodes: failed,
            skipped_nodes: skipped,
            cancelled_nodes: cancelled,
            paused: state.paused,
            progress_percent,
            nodes,
            flags: state.flags.clone(),
        }
    }

    /// Performs a deterministic closed-world grounded-fact pre-check against `blackboard` for workflow node short-circuiting or guardrails.
    ///
    /// # Arguments
    ///
    /// - `&CoordinationBlackboard` - Shared blackboard holding verified workspace facts and associative memory.
    /// - `&str` - Structured wildcard triple (`S R ?`), claim (`S R O`), or natural-language query to evaluate.
    ///
    /// # Returns
    ///
    /// - `GroundedPreCheckResult` - Closed-world verdict (`Grounded`, `Uncertain`, `Unknown`, or `Contradicted`) with answer, citations, or conflict diagnostics.
    #[must_use]
    pub fn precheck_grounded_fact(
        blackboard: &CoordinationBlackboard,
        query: &str,
    ) -> GroundedPreCheckResult {
        blackboard.precheck_grounded_fact(query)
    }
}
