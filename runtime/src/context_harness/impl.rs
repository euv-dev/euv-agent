use super::*;

/// Broad-to-narrow hierarchical preload, SHA-1 deduplication, outermost-first budget trimming, and append-only progressive discovery for [`AgentInstructionsEngine`].
impl AgentInstructionsEngine {
    /// Creates a fresh [`AgentInstructionsEngine`] with an explicit mandatory `max_bytes` budget.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Active workspace root directory.
    /// - `usize` - Maximum total instruction byte budget (clamped to `>= 256`).
    /// - `Option<PathBuf>` - Optional explicit global home directory for user-level `AGENTS.md`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized instructions engine ready for `preload`.
    #[must_use]
    pub fn new(workspace_root: PathBuf, max_bytes: usize, home_dir: Option<PathBuf>) -> Self {
        Self {
            workspace_root,
            max_bytes: max_bytes.max(256),
            home_dir,
            loaded_by_path: BTreeMap::new(),
            loaded_stats_by_path: BTreeMap::new(),
            seen_digests: BTreeSet::new(),
            discovered_dirs: BTreeSet::new(),
        }
    }

    /// Reads `(mtime_secs, mtime_subsec_nanos, byte_len)` from `meta` on native targets for zero-read change detection.
    ///
    /// # Arguments
    ///
    /// - `&Metadata` - Filesystem metadata for an instruction file.
    ///
    /// # Returns
    ///
    /// - `Option<(u64, u32, u64)>` - Modification timestamp and byte length tuple when available.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    fn stat_fingerprint(meta: &Metadata) -> Option<(u64, u32, u64)> {
        let modified: SystemTime = meta.modified().ok()?;
        let dur: Duration = modified.duration_since(UNIX_EPOCH).ok()?;
        Some((dur.as_secs(), dur.subsec_nanos(), meta.len()))
    }

    /// WebAssembly stub returning `None` because host filesystem timestamps are unavailable.
    ///
    /// # Arguments
    ///
    /// - `&Metadata` - Ignored metadata reference.
    ///
    /// # Returns
    ///
    /// - `Option<(u64, u32, u64)>` - Always `None` on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    fn stat_fingerprint(meta: &Metadata) -> Option<(u64, u32, u64)> {
        let _: &Metadata = meta;
        None
    }

    /// Preloads global and broad-to-narrow workspace instruction files up to `cwd`, deduplicating by trimmed SHA-1 digest and dropping outermost files first when over `max_bytes`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable instructions engine.
    /// - `&Path` - Active working directory inside the repository.
    ///
    /// # Returns
    ///
    /// - `Vec<LoadedInstructionFile>` - Ordered deduplicated instruction files fitting within `max_bytes`.
    pub fn preload(&mut self, cwd: &Path) -> Vec<LoadedInstructionFile> {
        let global_home: Option<PathBuf> = self.resolve_global_home_dir();
        let Self {
            workspace_root,
            max_bytes,
            loaded_by_path,
            loaded_stats_by_path,
            seen_digests,
            discovered_dirs,
            ..
        } = self;
        let max_budget: usize = *max_bytes;
        let git_root: PathBuf =
            find_harness_git_repo_root(cwd).unwrap_or_else(|| workspace_root.clone());
        let mut candidates: Vec<(PathBuf, usize)> = Vec::new();
        if let Some(home) = global_home {
            let global_agents: PathBuf = home.join(HARNESS_INSTRUCTION_PRIMARY_FILES[0]);
            if global_agents.is_file() {
                candidates.push((global_agents, 0));
            }
        }
        let ordered_dirs: Vec<PathBuf> = collect_broad_to_narrow_dirs(&git_root, cwd);
        for (idx, dir) in ordered_dirs.iter().enumerate() {
            let _: bool = discovered_dirs.insert(dir.clone());
            let rank: usize = idx.saturating_add(1);
            for path in find_instruction_files_in_dir(dir) {
                candidates.push((path, rank));
            }
        }
        let mut staged: Vec<LoadedInstructionFile> = Vec::new();
        for (path, rank) in candidates.into_iter() {
            let Ok(raw) = fs::read_to_string(&path) else {
                continue;
            };
            let trimmed: String = raw.trim().to_string();
            if trimmed.is_empty() {
                continue;
            }
            let digest: String = sha1_hex_trimmed(&trimmed);
            if !seen_digests.insert(digest.clone()) {
                continue;
            }
            let byte_len: usize = trimmed.len();
            staged.push(LoadedInstructionFile::new(
                path.to_string_lossy().to_string(),
                trimmed,
                digest,
                byte_len,
                rank,
            ));
        }
        let mut total_bytes: usize = staged.iter().map(LoadedInstructionFile::get_byte_len).sum();
        while total_bytes > max_budget && staged.len() > 1 {
            let removed: LoadedInstructionFile = staged.remove(0);
            total_bytes = total_bytes.saturating_sub(removed.get_byte_len());
            let _: bool = seen_digests.remove(removed.get_trimmed_digest());
        }
        for item in staged.iter() {
            let item_path: PathBuf = PathBuf::from(item.get_path());
            if let Ok(meta) = fs::metadata(&item_path)
                && let Some(fp) = Self::stat_fingerprint(&meta)
            {
                let _: Option<(u64, u32, u64)> = loaded_stats_by_path.insert(item_path.clone(), fp);
            }
            let _: Option<LoadedInstructionFile> = loaded_by_path.insert(item_path, item.clone());
        }
        staged
    }

    /// Inspects structured file tool completions (`read_file`, `write_file`, `edit_file`) to emit append-only `<system-reminder>` deltas for newly entered subdirectories or modified/removed instruction files.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable instructions engine.
    /// - `&str` - Completed tool name (non-file tools including shell commands are ignored).
    /// - `&Path` - Target file path accessed by the structured file tool.
    ///
    /// # Returns
    ///
    /// - `Vec<InstructionDelta>` - Incremental additions, updates, or removals discovered.
    pub fn on_file_tool_completed(
        &mut self,
        tool_name: &str,
        file_path: &Path,
    ) -> Vec<InstructionDelta> {
        if !is_harness_file_discovery_tool(tool_name) {
            return Vec::new();
        }
        let Self {
            workspace_root,
            loaded_by_path,
            loaded_stats_by_path,
            seen_digests,
            discovered_dirs,
            ..
        } = self;
        let mut deltas: Vec<InstructionDelta> = Vec::new();
        let tracked_paths: Vec<PathBuf> = loaded_by_path.keys().cloned().collect();
        for tracked in tracked_paths.into_iter() {
            let meta_opt: Option<Metadata> = fs::metadata(&tracked).ok();
            let is_file: bool = meta_opt.as_ref().is_some_and(Metadata::is_file);
            if !is_file {
                let _: Option<(u64, u32, u64)> = loaded_stats_by_path.remove(&tracked);
                if let Some(old) = loaded_by_path.remove(&tracked) {
                    let _: bool = seen_digests.remove(old.get_trimmed_digest());
                    deltas.push(InstructionDelta::new(
                        InstructionDeltaKind::Removed,
                        old.get_path().clone(),
                        String::new(),
                        String::new(),
                    ));
                }
                continue;
            }
            let current_fp: Option<(u64, u32, u64)> =
                meta_opt.as_ref().and_then(Self::stat_fingerprint);
            if let Some(fp) = current_fp
                && loaded_stats_by_path.get(&tracked).copied() == Some(fp)
            {
                continue;
            }
            if let Ok(raw) = fs::read_to_string(&tracked) {
                if let Some(fp) = current_fp {
                    let _: Option<(u64, u32, u64)> =
                        loaded_stats_by_path.insert(tracked.clone(), fp);
                }
                let trimmed: String = raw.trim().to_string();
                let next_digest: String = sha1_hex_trimmed(&trimmed);
                let prev_digest: String = loaded_by_path
                    .get(&tracked)
                    .map(|f: &LoadedInstructionFile| f.get_trimmed_digest().clone())
                    .unwrap_or_default();
                if next_digest != prev_digest {
                    let _: bool = seen_digests.remove(&prev_digest);
                    let _: bool = seen_digests.insert(next_digest.clone());
                    let rank: usize = loaded_by_path
                        .get(&tracked)
                        .map_or(1, LoadedInstructionFile::get_depth_rank);
                    let updated: LoadedInstructionFile = LoadedInstructionFile::new(
                        tracked.to_string_lossy().to_string(),
                        trimmed.clone(),
                        next_digest.clone(),
                        trimmed.len(),
                        rank,
                    );
                    let _: Option<LoadedInstructionFile> =
                        loaded_by_path.insert(tracked.clone(), updated);
                    deltas.push(InstructionDelta::new(
                        InstructionDeltaKind::Updated,
                        tracked.to_string_lossy().to_string(),
                        trimmed,
                        next_digest,
                    ));
                }
            }
        }
        let target_dir: &Path = file_path.parent().unwrap_or(file_path);
        let dirs: Vec<PathBuf> = collect_broad_to_narrow_dirs(workspace_root, target_dir);
        for (idx, dir) in dirs.into_iter().enumerate() {
            if !discovered_dirs.insert(dir.clone()) {
                continue;
            }
            for candidate in find_instruction_files_in_dir(&dir) {
                if loaded_by_path.contains_key(&candidate) {
                    continue;
                }
                let meta_fp: Option<(u64, u32, u64)> = fs::metadata(&candidate)
                    .ok()
                    .as_ref()
                    .and_then(Self::stat_fingerprint);
                let Ok(raw) = fs::read_to_string(&candidate) else {
                    continue;
                };
                let trimmed: String = raw.trim().to_string();
                if trimmed.is_empty() {
                    continue;
                }
                let digest: String = sha1_hex_trimmed(&trimmed);
                if !seen_digests.insert(digest.clone()) {
                    continue;
                }
                if let Some(fp) = meta_fp {
                    let _: Option<(u64, u32, u64)> =
                        loaded_stats_by_path.insert(candidate.clone(), fp);
                }
                let loaded: LoadedInstructionFile = LoadedInstructionFile::new(
                    candidate.to_string_lossy().to_string(),
                    trimmed.clone(),
                    digest.clone(),
                    trimmed.len(),
                    idx.saturating_add(10),
                );
                let _: Option<LoadedInstructionFile> =
                    loaded_by_path.insert(candidate.clone(), loaded);
                deltas.push(InstructionDelta::new(
                    InstructionDeltaKind::Added,
                    candidate.to_string_lossy().to_string(),
                    trimmed,
                    digest,
                ));
            }
        }
        deltas
    }

    /// Formats preloaded instruction files into a deterministic system-context block.
    ///
    /// # Arguments
    ///
    /// - `&[LoadedInstructionFile]` - Preloaded hierarchical instruction files.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted Markdown block (empty when `files` is empty).
    #[must_use]
    pub fn format_preload_block(files: &[LoadedInstructionFile]) -> String {
        if files.is_empty() {
            return String::new();
        }
        let mut parts: Vec<String> = Vec::with_capacity(files.len());
        for file in files.iter() {
            parts.push(format!(
                "### Agent Instructions ({})\n{}",
                file.get_path(),
                file.get_content()
            ));
        }
        parts.join("\n\n")
    }

    /// Formats a single [`InstructionDelta`] as an append-only `<system-reminder>` message body.
    ///
    /// # Arguments
    ///
    /// - `&InstructionDelta` - Discovered instruction delta.
    ///
    /// # Returns
    ///
    /// - `String` - Wrapped `<system-reminder>` string ready to append to the session log.
    #[must_use]
    pub fn format_delta_reminder(delta: &InstructionDelta) -> String {
        let body: String = match delta.get_kind() {
            InstructionDeltaKind::Added => format!(
                "{HARNESS_INSTR_ADDED_PREFIX} `{}`:\n{}",
                delta.get_path(),
                delta.get_content()
            ),
            InstructionDeltaKind::Updated => format!(
                "{HARNESS_INSTR_UPDATED_PREFIX} `{}`:\n{}",
                delta.get_path(),
                delta.get_content()
            ),
            InstructionDeltaKind::Removed => {
                format!("{HARNESS_INSTR_REMOVED_PREFIX} `{}`.", delta.get_path())
            }
        };
        SessionEventLog::wrap_reminder(&body)
    }

    /// Resolves the global user instruction home directory (`home_dir` override, `$EUV_AGENT_HOME`, or `$HOME/.euv-agent`).
    ///
    /// # Returns
    ///
    /// - `Option<PathBuf>` - Resolved global home directory when available.
    #[must_use]
    fn resolve_global_home_dir(&self) -> Option<PathBuf> {
        let Self { home_dir, .. } = self;
        if let Some(explicit) = home_dir.as_ref() {
            return Some(explicit.clone());
        }
        if let Ok(custom) = env::var(HARNESS_HOME_ENV_VAR)
            && !custom.trim().is_empty()
        {
            return Some(PathBuf::from(custom));
        }
        env::var("HOME")
            .ok()
            .filter(|h: &String| !h.trim().is_empty())
            .map(|h: String| PathBuf::from(h).join(HARNESS_HOME_DIR_NAME))
    }
}

/// Pressure-gated, non-destructive, zero-LLM deterministic tool result pruning over [`SessionEventLog`].
impl ToolResultPruner {
    /// Runs middle-pruning on oversized older tool results ONLY when token pressure exceeds threshold (or `force_overflow` is `true`), keeping raw tool results intact in `log`.
    ///
    /// # Arguments
    ///
    /// - `&mut SessionEventLog` - Append-only session event log.
    /// - `&ToolResultPrunerConfig` - Pruner thresholds and middle placeholder.
    /// - `&CompactionPolicy` - Ratio-scaled compaction policy.
    /// - `(&str, u64, u64, u64, bool)` - Tuple `(model_id, context_window, system_tokens, timestamp_ms, force_overflow)`.
    ///
    /// # Returns
    ///
    /// - `ToolResultPruneOutcome` - Count, saved tokens, post-prune occupancy, and whether LLM compaction can be skipped.
    pub fn prune_under_pressure(
        log: &mut SessionEventLog,
        pruner_cfg: &ToolResultPrunerConfig,
        policy: &CompactionPolicy,
        ctx: (&str, u64, u64, u64, bool),
    ) -> ToolResultPruneOutcome {
        let (model_id, context_window, system_tokens, timestamp_ms, force_overflow): (
            &str,
            u64,
            u64,
            u64,
            bool,
        ) = ctx;
        let (threshold_tokens, retain_tokens): (u64, u64) =
            policy.token_budgets(model_id, context_window);
        let surface: Vec<ProjectedSurfaceMessage> = log.project_surface();
        let before_tokens: u64 =
            system_tokens.saturating_add(SessionEventLog::estimate_surface_tokens(&surface));
        if !force_overflow && before_tokens < threshold_tokens {
            return ToolResultPruneOutcome::new(0, 0, before_tokens, true);
        }
        let split_opt: Option<usize> =
            ContextCompactor::find_safe_split_index(&surface, retain_tokens);
        let prune_limit: usize = split_opt.unwrap_or(surface.len());
        let mut pruned_count: usize = 0;
        let mut saved_tokens: u64 = 0;
        for item in surface.iter().take(prune_limit) {
            let msg: &LlmChatMessage = item.get_message();
            if item.get_is_projected() || msg.get_role() != LlmMessageRole::Tool {
                continue;
            }
            if let Some(pruned_text) = pruner_cfg.prune_middle(msg.get_content()) {
                let old_tok: u64 = SessionEventLog::estimate_text_tokens(msg.get_content());
                let new_tok: u64 = SessionEventLog::estimate_text_tokens(&pruned_text);
                saved_tokens = saved_tokens.saturating_add(old_tok.saturating_sub(new_tok));
                let seq: u64 = item.get_start_seq();
                let _: u64 = log.append_surface_replace(
                    timestamp_ms,
                    (seq, item.get_end_seq()),
                    vec![seq],
                    (
                        LlmMessageRole::Tool,
                        pruned_text,
                        msg.get_tool_call_id().clone(),
                        msg.get_tool_name().clone(),
                    ),
                );
                pruned_count += 1;
            }
        }
        let post_tokens: u64 = if pruned_count == 0 {
            before_tokens
        } else {
            let after_surface: Vec<ProjectedSurfaceMessage> = log.project_surface();
            system_tokens.saturating_add(SessionEventLog::estimate_surface_tokens(&after_surface))
        };
        ToolResultPruneOutcome::new(
            pruned_count,
            saved_tokens,
            post_tokens,
            post_tokens < threshold_tokens,
        )
    }
}

/// Prefix-KV-cache-preserving 8-section structured context compaction engine.
impl ContextCompactor {
    /// Finds the largest safe compaction split index leaving approximately `retain_tokens` recent verbatim messages while NEVER severing an assistant tool call from its tool results.
    ///
    /// # Arguments
    ///
    /// - `&[ProjectedSurfaceMessage]` - Active projected surface messages.
    /// - `u64` - Target recent verbatim retention token budget (`retain_ratio * context_window`).
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Split index (`>= 1`) separating `0..split_idx` (to compact) from `split_idx..` (retained verbatim), or `None` when nothing safe can be compacted.
    #[must_use]
    pub fn find_safe_split_index(
        surface: &[ProjectedSurfaceMessage],
        retain_tokens: u64,
    ) -> Option<usize> {
        if surface.len() < 2 {
            return None;
        }
        let mut retained_acc: u64 = 0;
        let mut split_idx: usize = surface.len();
        for idx in (0..surface.len()).rev() {
            let msg_tok: u64 = SessionEventLog::estimate_messages_tokens(slice::from_ref(
                surface[idx].get_message(),
            ));
            if retained_acc > 0 && retained_acc.saturating_add(msg_tok) > retain_tokens {
                break;
            }
            retained_acc = retained_acc.saturating_add(msg_tok);
            split_idx = idx;
        }
        while split_idx > 0 && surface[split_idx].get_message().get_role() == LlmMessageRole::Tool {
            split_idx -= 1;
        }
        if split_idx > 0
            && surface[split_idx].get_message().get_role() == LlmMessageRole::Assistant
            && !surface[split_idx].get_message().get_tool_calls().is_empty()
        {
            let has_following_tool: bool =
                surface
                    .get(split_idx + 1)
                    .is_some_and(|next: &ProjectedSurfaceMessage| {
                        next.get_message().get_role() == LlmMessageRole::Tool
                    });
            if !has_following_tool && split_idx > 1 {
                split_idx -= 1;
            }
        }
        if split_idx == 0 {
            None
        } else {
            Some(split_idx)
        }
    }

    /// Builds a prefix-KV-cache-replaying compaction request by copying `system_messages` and `prefix_surface` verbatim and appending only the tail compaction instruction.
    ///
    /// # Arguments
    ///
    /// - `&[LlmChatMessage]` - Exact leading system messages of the live session.
    /// - `&[ProjectedSurfaceMessage]` - Exact older surface slice being compacted.
    /// - `Option<&str>` - Optional corrective retry feedback when a prior attempt failed validation.
    ///
    /// # Returns
    ///
    /// - `Vec<LlmChatMessage>` - Prefix-preserving compaction prompt message vector.
    #[must_use]
    pub fn build_prefix_replay_request(
        system_messages: &[LlmChatMessage],
        prefix_surface: &[ProjectedSurfaceMessage],
        retry_feedback: Option<&str>,
    ) -> Vec<LlmChatMessage> {
        let mut msgs: Vec<LlmChatMessage> =
            Vec::with_capacity(system_messages.len() + prefix_surface.len() + 1);
        msgs.extend(system_messages.iter().cloned());
        for item in prefix_surface.iter() {
            msgs.push(item.get_message().clone());
        }
        let tail_instruction: String = match retry_feedback {
            Some(extra) if !extra.trim().is_empty() => {
                format!("{HARNESS_PREFIX_REPLAY_COMPACT_PROMPT}\n\n{extra}")
            }
            _ => HARNESS_PREFIX_REPLAY_COMPACT_PROMPT.to_string(),
        };
        msgs.push(LlmChatMessage::new(LlmMessageRole::User, tail_instruction));
        msgs
    }

    /// Synthesizes a valid, bounded 8-section `<compacted-summary>` deterministically when LLM compaction is unavailable or retries are exhausted.
    ///
    /// # Arguments
    ///
    /// - `&[ProjectedSurfaceMessage]` - Surface messages being replaced.
    ///
    /// # Returns
    ///
    /// - `String` - Valid 8-section `<compacted-summary>` Markdown block.
    #[must_use]
    pub fn build_deterministic_fallback_summary(
        prefix_surface: &[ProjectedSurfaceMessage],
    ) -> String {
        let mut goals: Vec<String> = Vec::new();
        let mut files: Vec<String> = Vec::new();
        let mut errors: Vec<String> = Vec::new();
        let mut current: String = String::new();
        for item in prefix_surface.iter() {
            let msg: &LlmChatMessage = item.get_message();
            let text: &str = msg.get_content();
            match msg.get_role() {
                LlmMessageRole::User => {
                    if !text.starts_with(HARNESS_SYSTEM_REMINDER_OPEN)
                        && !text.starts_with(HARNESS_COMPACTED_SUMMARY_OPEN)
                        && goals.len() < 3
                    {
                        goals.push(format!("- {}", clip_single_line(text, 160)));
                    }
                }
                LlmMessageRole::Assistant => {
                    if !text.trim().is_empty() {
                        current = clip_single_line(text, 160);
                    }
                    for call in msg.get_tool_calls().iter() {
                        if files.len() < 6 {
                            files.push(format!(
                                "- `{}` ({})",
                                call.get_name(),
                                clip_single_line(call.get_arguments_json(), 80)
                            ));
                        }
                    }
                }
                LlmMessageRole::Tool => {
                    let lower: String = text.to_ascii_lowercase();
                    if (lower.contains("error") || lower.contains("failed")) && errors.len() < 4 {
                        errors.push(format!(
                            "- `{}`: {}",
                            msg.get_tool_name(),
                            clip_single_line(text, 120)
                        ));
                    }
                }
                LlmMessageRole::System => {}
            }
        }
        let sec0: String = if goals.is_empty() {
            HARNESS_COMPACT_EMPTY_SECTION.to_string()
        } else {
            goals.join("\n")
        };
        let sec2: String = if files.is_empty() {
            HARNESS_COMPACT_EMPTY_SECTION.to_string()
        } else {
            files.join("\n")
        };
        let sec3: String = if errors.is_empty() {
            HARNESS_COMPACT_EMPTY_SECTION.to_string()
        } else {
            errors.join("\n")
        };
        let sec5: String = if current.is_empty() {
            HARNESS_COMPACT_EMPTY_SECTION.to_string()
        } else {
            current
        };
        format!(
            "{HARNESS_COMPACTED_SUMMARY_OPEN}\n{}\n{sec0}\n{}\n{HARNESS_COMPACT_EMPTY_SECTION}\n{}\n{sec2}\n{}\n{sec3}\n{}\n{HARNESS_COMPACT_EMPTY_SECTION}\n{}\n{sec5}\n{}\n{HARNESS_COMPACT_EMPTY_SECTION}\n{}\n{HARNESS_COMPACT_EMPTY_SECTION}\n{HARNESS_COMPACTED_SUMMARY_CLOSE}",
            HARNESS_COMPACT_REQUIRED_SECTIONS[0],
            HARNESS_COMPACT_REQUIRED_SECTIONS[1],
            HARNESS_COMPACT_REQUIRED_SECTIONS[2],
            HARNESS_COMPACT_REQUIRED_SECTIONS[3],
            HARNESS_COMPACT_REQUIRED_SECTIONS[4],
            HARNESS_COMPACT_REQUIRED_SECTIONS[5],
            HARNESS_COMPACT_REQUIRED_SECTIONS[6],
            HARNESS_COMPACT_REQUIRED_SECTIONS[7],
        )
    }

    /// Executes pressure-triggered DSH compaction over `log` using prefix-replayed LLM calls with strict 8-section schema + shrinkage validation and non-destructive `SurfaceOp::Replace` recording.
    ///
    /// # Arguments
    ///
    /// - `&mut SessionEventLog` - Append-only session log (raw events remain untouched).
    /// - `&[LlmChatMessage]` - Exact leading system messages replayed verbatim for KV-cache hits.
    /// - `&CompactionPolicy` - Ratio-scaled compaction policy and retry budget.
    /// - `(&str, u64, u64, bool)` - Tuple `(model_id, context_window, timestamp_ms, force_overflow)`.
    /// - `F` - Closure invoking the upstream LLM on the prefix-replayed compaction messages.
    ///
    /// # Returns
    ///
    /// - `Result<bool, String>` - `Ok(true)` when a compaction projection was appended, `Ok(false)` when below threshold or no safe split existed.
    pub fn compact_log_with<F>(
        log: &mut SessionEventLog,
        system_messages: &[LlmChatMessage],
        policy: &CompactionPolicy,
        ctx: (&str, u64, u64, bool),
        mut call_llm: F,
    ) -> Result<bool, String>
    where
        F: FnMut(&[LlmChatMessage]) -> Result<String, String>,
    {
        let (model_id, context_window, timestamp_ms, force_overflow): (&str, u64, u64, bool) = ctx;
        let (threshold_tokens, retain_tokens): (u64, u64) =
            policy.token_budgets(model_id, context_window);
        let sys_tokens: u64 = SessionEventLog::estimate_messages_tokens(system_messages);
        let surface: Vec<ProjectedSurfaceMessage> = log.project_surface();
        let surface_only_tokens: u64 = SessionEventLog::estimate_surface_tokens(&surface);
        let total_tokens: u64 = sys_tokens.saturating_add(surface_only_tokens);
        if !force_overflow && total_tokens < threshold_tokens {
            return Ok(false);
        }
        let effective_retain_tokens: u64 = retain_tokens.min(surface_only_tokens / 2).max(1);
        let Some(split_idx) = Self::find_safe_split_index(&surface, effective_retain_tokens) else {
            return Ok(false);
        };
        let prefix_slice: &[ProjectedSurfaceMessage] = &surface[..split_idx];
        let replaced_tokens: u64 = SessionEventLog::estimate_surface_tokens(prefix_slice);
        let max_attempts: usize = policy.get_max_retries().saturating_add(1);
        let mut accepted_summary: Option<String> = None;
        let mut retry_hint: Option<&str> = None;
        for _ in 0..max_attempts {
            let req_msgs: Vec<LlmChatMessage> =
                Self::build_prefix_replay_request(system_messages, prefix_slice, retry_hint);
            if let Ok(raw_summary) = call_llm(&req_msgs)
                && let Ok(valid_block) = CompactionPolicy::validate_summary(&raw_summary)
            {
                let summary_tokens: u64 = SessionEventLog::estimate_text_tokens(&valid_block);
                if summary_tokens < replaced_tokens {
                    accepted_summary = Some(valid_block);
                    break;
                }
            }
            retry_hint = Some(HARNESS_COMPACT_RETRY_GUIDANCE);
        }
        let final_summary: String = accepted_summary
            .unwrap_or_else(|| Self::build_deterministic_fallback_summary(prefix_slice));
        let start_seq: u64 = prefix_slice[0].get_start_seq();
        let end_seq: u64 = prefix_slice[prefix_slice.len() - 1].get_end_seq();
        let source_seqs: Vec<u64> = prefix_slice
            .iter()
            .map(ProjectedSurfaceMessage::get_start_seq)
            .collect();
        let _: u64 = log.append_surface_replace(
            timestamp_ms,
            (start_seq, end_seq),
            source_seqs,
            (
                LlmMessageRole::User,
                final_summary,
                String::new(),
                String::new(),
            ),
        );
        Ok(true)
    }
}

/// Restrained full-list replacement `todo_write` tool execution.
impl TodoWriteEngine {
    /// Parses and validates a `todo_write` JSON payload, appends an append-only `TodoWrite` event to `log`, and returns a compact JSON receipt.
    ///
    /// # Arguments
    ///
    /// - `&mut SessionEventLog` - Append-only session event log.
    /// - `&str` - Tool arguments JSON string (`{ "todos": [{ "content", "status" }] }`).
    /// - `TodoWriteConfig` - Active explicit `allow_parallel_in_progress` configuration.
    /// - `u64` - Unix epoch timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - JSON receipt string or validation error.
    pub fn execute_json(
        log: &mut SessionEventLog,
        args_json: &str,
        cfg: TodoWriteConfig,
        timestamp_ms: u64,
    ) -> Result<String, String> {
        let parsed: Value =
            from_str::<Value>(args_json).map_err(|_| HARNESS_ERR_INVALID_TODO_ARGS.to_string())?;
        let raw_list: &Vec<Value> = parsed
            .get(HARNESS_JKEY_TODOS)
            .and_then(Value::as_array)
            .ok_or_else(|| HARNESS_ERR_INVALID_TODO_ARGS.to_string())?;
        let mut items: Vec<HarnessTodoItem> = Vec::with_capacity(raw_list.len());
        let mut active_count: usize = 0;
        for entry in raw_list.iter() {
            let content: String = entry
                .get(HARNESS_JKEY_CONTENT)
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            let status_raw: &str = entry
                .get(HARNESS_JKEY_STATUS)
                .and_then(Value::as_str)
                .unwrap_or(HARNESS_TODO_STATUS_PENDING);
            let status: HarnessTodoStatus = HarnessTodoStatus::parse_wire(status_raw)
                .ok_or_else(|| HARNESS_ERR_INVALID_TODO_ARGS.to_string())?;
            if status == HarnessTodoStatus::InProgress {
                active_count += 1;
            }
            items.push(HarnessTodoItem::new(content, status));
        }
        cfg.validate_items(&items)?;
        let count: usize = items.len();
        let seq: u64 = log.append(timestamp_ms, SessionEventKind::TodoWrite { items });
        Ok(format!(
            "{{\"ok\":true,\"seq\":{seq},\"count\":{count},\"in_progress\":{active_count}}}"
        ))
    }
}

/// Clean subagent isolation separating fresh-window `spawn` from history-inheriting `fork` and dedicated `subagent_report` delivery.
impl SubagentIsolationEngine {
    /// Builds the initial conversation history for a child subagent according to `mode` (`Spawn` = fresh window, `Fork` = parent completed surface history).
    ///
    /// # Arguments
    ///
    /// - `SubagentMode` - Isolation mode (`Spawn` or `Fork`).
    /// - `&SessionEventLog` - Parent session event log.
    /// - `&str` - Delegated task prompt for the child subagent.
    ///
    /// # Returns
    ///
    /// - `Vec<LlmChatMessage>` - Child subagent initial message history.
    #[must_use]
    pub fn prepare_initial_history(
        mode: SubagentMode,
        parent_log: &SessionEventLog,
        task_prompt: &str,
    ) -> Vec<LlmChatMessage> {
        match mode {
            SubagentMode::Spawn => {
                vec![LlmChatMessage::new(
                    LlmMessageRole::User,
                    task_prompt.to_string(),
                )]
            }
            SubagentMode::Fork => {
                let mut inherited: Vec<LlmChatMessage> = parent_log.project_llm_messages();
                while inherited.last().is_some_and(|m: &LlmChatMessage| {
                    m.get_role() == LlmMessageRole::Assistant && !m.get_tool_calls().is_empty()
                }) {
                    let _: Option<LlmChatMessage> = inherited.pop();
                }
                inherited.push(LlmChatMessage::new(
                    LlmMessageRole::User,
                    task_prompt.to_string(),
                ));
                inherited
            }
        }
    }

    /// Parses a `subagent_report` JSON payload and appends a distilled `SubagentReport` event back to `parent_log`.
    ///
    /// # Arguments
    ///
    /// - `&mut SessionEventLog` - Parent session event log receiving the concise report.
    /// - `&str` - Subagent identifier.
    /// - `SubagentMode` - Isolation mode (`Spawn` or `Fork`) under which the subagent ran.
    /// - `&str` - JSON tool arguments `{ "status", "summary", "artifacts" }`.
    /// - `u64` - Unix epoch timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Result<SubagentReportPayload, String>` - Recorded report payload or validation error.
    pub fn record_report(
        parent_log: &mut SessionEventLog,
        agent_id: &str,
        mode: SubagentMode,
        args_json: &str,
        timestamp_ms: u64,
    ) -> Result<SubagentReportPayload, String> {
        let parsed: Value = from_str::<Value>(args_json)
            .map_err(|_| HARNESS_ERR_EMPTY_SUBAGENT_SUMMARY.to_string())?;
        let summary: String = parsed
            .get(HARNESS_JKEY_SUMMARY)
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if summary.is_empty() {
            return Err(HARNESS_ERR_EMPTY_SUBAGENT_SUMMARY.to_string());
        }
        let status: SubagentReportStatus = match parsed
            .get(HARNESS_JKEY_STATUS)
            .and_then(Value::as_str)
            .unwrap_or("completed")
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "blocked" => SubagentReportStatus::Blocked,
            "failed" => SubagentReportStatus::Failed,
            _ => SubagentReportStatus::Completed,
        };
        let artifacts: Vec<String> = parsed
            .get(HARNESS_JKEY_ARTIFACTS)
            .and_then(Value::as_array)
            .map(|arr: &Vec<Value>| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(|s: &str| s.trim().to_string())
                    .filter(|s: &String| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let payload: SubagentReportPayload =
            SubagentReportPayload::new(status, summary.clone(), artifacts.clone());
        let _: u64 = parent_log.append(
            timestamp_ms,
            SessionEventKind::SubagentReport {
                agent_id: agent_id.to_string(),
                mode,
                status,
                summary,
                artifacts,
            },
        );
        Ok(payload)
    }

    /// Enforces strict one-hop delegation (`depth == 0`) and deterministically splices the verbatim user request, active scoped constraints, and task objective into the child subagent's initial history.
    ///
    /// # Arguments
    ///
    /// - `u8` - Caller delegation depth (`0` = root coordinator; `>= 1` is deterministically rejected).
    /// - `SubagentMode` - Isolation mode (`Spawn` or `Fork`).
    /// - `&SessionEventLog` - Parent session event log.
    /// - `&str` - Exact unmodified user prompt words.
    /// - `Option<&WorkingStateLedger>` - Optional durable working-state ledger for hard constraint injection.
    /// - `&str` - Active matter identifier for strict cross-matter rule isolation.
    /// - `&str` - Delegated objective for the worker.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<LlmChatMessage>, String>` - Initial worker history or nested-delegation rejection error.
    pub fn prepare_verbatim_delegation_history(
        caller_depth: u8,
        mode: SubagentMode,
        parent_log: &SessionEventLog,
        verbatim_user_prompt: &str,
        ledger: Option<&WorkingStateLedger>,
        matter_id: &str,
        task_objective: &str,
    ) -> Result<Vec<LlmChatMessage>, String> {
        if caller_depth >= 1 {
            return Err(HARNESS_ERR_NESTED_DELEGATION_FORBIDDEN.to_string());
        }
        let mut sections: Vec<String> = Vec::new();
        let trimmed_user: &str = verbatim_user_prompt.trim();
        if !trimmed_user.is_empty() {
            sections.push(format!("[Verbatim User Request]\n{trimmed_user}"));
        }
        if let Some(active_ledger) = ledger
            && let Some(block) = active_ledger.format_budgeted_block(matter_id, 1_600)
        {
            sections.push(format!("[Working State Ledger]\n{block}"));
        }
        let trimmed_obj: &str = task_objective.trim();
        if !trimmed_obj.is_empty() {
            sections.push(format!("[Delegated Objective]\n{trimmed_obj}"));
        }
        let combined_prompt: String = sections.join("\n\n");
        Ok(Self::prepare_initial_history(
            mode,
            parent_log,
            &combined_prompt,
        ))
    }
}

/// Step-1 zero-token mechanical verification before waking the coordinator or human user.
impl DeliveryPreCheck {
    /// Verifies a worker deliverable deterministically (non-empty summary, no unclosed code fences or truncation, no unfinished placeholders, and disk existence/non-emptiness for declared artifacts).
    ///
    /// # Arguments
    ///
    /// - `&str` - Worker completion summary text.
    /// - `&[String]` - Declared output artifact paths (relative to `workspace_root` or absolute).
    /// - `Option<&Path>` - Optional workspace root for real filesystem existence checks.
    ///
    /// # Returns
    ///
    /// - `DeliveryPreCheckOutcome` - Machine verification verdict and recommended Outbox delivery tier.
    #[must_use]
    pub fn verify_deliverable(
        summary: &str,
        artifacts: &[String],
        workspace_root: Option<&Path>,
    ) -> DeliveryPreCheckOutcome {
        let mut issues: Vec<String> = Vec::new();
        let mut needs_continuation: bool = false;
        let trimmed: &str = summary.trim();
        if trimmed.is_empty() {
            issues.push("empty deliverable summary".to_string());
        }
        let fence_count: usize = trimmed.matches("```").count();
        if !fence_count.is_multiple_of(2) {
            needs_continuation = true;
            issues.push("unclosed markdown code fence (possible output truncation)".to_string());
        }
        let upper: String = trimmed.to_ascii_uppercase();
        for marker in [
            "TODO:",
            "FIXME:",
            "UNIMPLEMENTED!()",
            "TODO!()",
            "PLACEHOLDER",
            "[TBD]",
        ] {
            if upper.contains(marker) {
                issues.push(format!("unfinished placeholder marker detected: {marker}"));
            }
        }
        if let Some(root) = workspace_root {
            for rel in artifacts.iter() {
                let clean: &str = rel.trim();
                if clean.is_empty() {
                    continue;
                }
                let candidate: PathBuf = {
                    let p: &Path = Path::new(clean);
                    if p.is_absolute() {
                        p.to_path_buf()
                    } else {
                        root.join(p)
                    }
                };
                match fs::metadata(&candidate) {
                    Ok(meta) => {
                        if meta.is_file() && meta.len() == 0 {
                            issues.push(format!("declared artifact is empty: {clean}"));
                        }
                    }
                    Err(_) => {
                        issues.push(format!("declared artifact missing on disk: {clean}"));
                    }
                }
            }
        }
        let passed: bool = issues.is_empty();
        let recommended: OutboxDeliveryLevel = if passed {
            OutboxDeliveryLevel::L2Interrupt
        } else {
            OutboxDeliveryLevel::L0Silent
        };
        DeliveryPreCheckOutcome::new(passed, needs_continuation, issues, recommended)
    }
}

/// Deterministic zero-token attention and quota circuit-breaker helpers for proactive background patrols.
impl AttentionGatePolicy {
    /// Returns `true` only when a material state delta exists AND remaining quota is at or above the `20%` low-quota circuit-breaker floor.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether deterministic state diff detected a material change since last brief.
    /// - `f32` - Remaining quota ratio in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when background patrol may run at `L1FeedOnly`; `false` to skip at zero tokens.
    #[must_use]
    pub fn should_run_background_patrol(
        has_material_delta: bool,
        remaining_quota_ratio: f32,
    ) -> bool {
        has_material_delta
            && remaining_quota_ratio.is_finite()
            && remaining_quota_ratio >= HARNESS_LOW_QUOTA_CIRCUIT_BREAKER_RATIO
    }
}
