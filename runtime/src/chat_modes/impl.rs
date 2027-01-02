use super::*;

/// Default construction for [`SwarmBoardEngine`].
impl Default for SwarmBoardEngine {
    /// Creates an idle inline [`SwarmBoardEngine`] with an empty roster and board.
    ///
    /// # Returns
    ///
    /// - `Self` - Idle Swarm board engine.
    fn default() -> Self {
        Self::create()
    }
}

/// Shared message board, roster lifecycle, and coordinator prompt operations for [`SwarmBoardEngine`].
impl SwarmBoardEngine {
    /// Creates a new idle [`SwarmBoardEngine`] backed by `Arc<tokio::sync::RwLock<...>>`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized Swarm board engine.
    #[must_use]
    pub fn create() -> Self {
        Self {
            inner: Arc::new(RwLock::new(SwarmBoardEngineInner::default())),
        }
    }

    /// Acquires a shared read guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockReadGuard<'_, SwarmBoardEngineInner>` - Shared read guard.
    fn read_inner(&self) -> RwLockReadGuard<'_, SwarmBoardEngineInner> {
        let Self { inner } = self;
        safe_rwlock_read(inner)
    }

    /// Acquires an exclusive write guard on the internal `tokio::sync::RwLock`.
    ///
    /// # Returns
    ///
    /// - `RwLockWriteGuard<'_, SwarmBoardEngineInner>` - Exclusive write guard.
    fn write_inner(&self) -> RwLockWriteGuard<'_, SwarmBoardEngineInner> {
        let Self { inner } = self;
        safe_rwlock_write(inner)
    }

    /// Returns `true` when an inline Swarm session is currently active.
    ///
    /// # Returns
    ///
    /// - `bool` - Active lifecycle flag.
    #[must_use]
    pub fn is_active(&self) -> bool {
        let guard: RwLockReadGuard<'_, SwarmBoardEngineInner> = self.read_inner();
        guard.active
    }

    /// Starts (or resets) an inline Swarm session with `title` and `goal`, posting `#1` to the board.
    ///
    /// # Arguments
    ///
    /// - `&str` - Short display title for the Swarm board.
    /// - `&str` - Primary task objective for the Swarm session.
    ///
    /// # Returns
    ///
    /// - `SwarmBoardSnapshot` - Initialized board snapshot including post `#1`.
    pub fn start_swarm(&self, title: &str, goal: &str) -> SwarmBoardSnapshot {
        let clean_title: String = if title.trim().is_empty() {
            DEFAULT_SWARM_BOARD_TITLE.to_string()
        } else {
            title.trim().to_string()
        };
        let clean_goal: String = goal.trim().to_string();
        let ts: String = format_chat_mode_timestamp();
        let mut guard: RwLockWriteGuard<'_, SwarmBoardEngineInner> = self.write_inner();
        guard.active = true;
        guard.title = clean_title.clone();
        guard.goal = clean_goal.clone();
        guard.head_seq = 0;
        guard.workers.clear();
        guard.messages.clear();
        if !clean_goal.is_empty() {
            guard.head_seq = 1;
            let init_post: SwarmBoardPost = SwarmBoardPost::new(
                1,
                SWARM_BOARD_COORDINATOR_SENDER.to_string(),
                format!("Swarm started: {clean_goal}"),
                ts,
            );
            guard.messages.push(init_post);
        }
        SwarmBoardSnapshot::new(
            guard.title.clone(),
            guard.head_seq,
            guard.workers.clone(),
            guard.messages.clone(),
        )
    }

    /// Updates the display title of the active inline Swarm board.
    ///
    /// # Arguments
    ///
    /// - `&str` - New Swarm board title.
    ///
    /// # Returns
    ///
    /// - `String` - Resolved sanitized Swarm board title.
    pub fn set_title(&self, title: &str) -> String {
        let clean_title: String = if title.trim().is_empty() {
            DEFAULT_SWARM_BOARD_TITLE.to_string()
        } else {
            title.trim().to_string()
        };
        let mut guard: RwLockWriteGuard<'_, SwarmBoardEngineInner> = self.write_inner();
        guard.title = clean_title.clone();
        clean_title
    }

    /// Strips internal Swarm/Goal HTML comment sentinel tags outside Markdown code fences and inline code spans.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw assistant response Markdown text.
    ///
    /// # Returns
    ///
    /// - `String` - Clean user-facing text free of internal control sentinel comments.
    #[must_use]
    pub fn strip_sentinel_markers(text: &str) -> String {
        strip_chat_mode_sentinel_markers(text)
    }

    /// Borrows `text` with zero allocation when no Swarm/Goal sentinel markers appear, stripping them only when present.
    ///
    /// # Arguments
    ///
    /// - `&'a str` - Raw assistant response Markdown text.
    ///
    /// # Returns
    ///
    /// - `Cow<'a, str>` - Borrowed or cleaned user-facing Markdown text.
    #[must_use]
    pub fn strip_sentinel_markers_cow<'a>(text: &'a str) -> Cow<'a, str> {
        strip_chat_mode_sentinel_markers_cow(text)
    }

    /// Strips complete and partially streamed Swarm/Goal control sentinel tags outside Markdown code spans.
    ///
    /// # Arguments
    ///
    /// - `&str` - Live streaming assistant response Markdown text.
    ///
    /// # Returns
    ///
    /// - `String` - Clean streaming text free of complete or incomplete sentinel tags.
    #[must_use]
    pub fn strip_sentinel_markers_streaming(text: &str) -> String {
        strip_chat_mode_sentinel_markers_streaming(text)
    }

    /// Zero-copy streaming sentinel stripper borrowing `text` whenever no complete or trailing partial sentinel tag appears.
    ///
    /// # Arguments
    ///
    /// - `&'a str` - Live streaming assistant response Markdown text.
    ///
    /// # Returns
    ///
    /// - `Cow<'a, str>` - Borrowed or cleaned streaming text free of sentinel tags.
    #[must_use]
    pub fn strip_sentinel_markers_streaming_cow<'a>(text: &'a str) -> Cow<'a, str> {
        strip_chat_mode_sentinel_markers_streaming_cow(text)
    }

    /// Adds or re-briefs a Swarm worker on the roster and posts its public `@name <brief>` message on the board.
    ///
    /// # Arguments
    ///
    /// - `&str` - Worker roster name.
    /// - `&str` - Functional specialist role label.
    /// - `&str` - Public assignment brief defining ownership and done criteria.
    ///
    /// # Returns
    ///
    /// - `u64` - Assigned monotonic board sequence number for the brief post.
    pub fn add_worker(&self, name: &str, role: &str, brief: &str) -> u64 {
        let norm_raw: String =
            SwarmSession::normalize_subagent_name(name.trim().trim_start_matches('@'));
        let worker_name: String = if norm_raw.is_empty() {
            SWARM_FALLBACK_WORKER_NAME.to_string()
        } else {
            norm_raw
        };
        let worker_role: String = if role.trim().is_empty() {
            SWARM_FALLBACK_WORKER_ROLE.to_string()
        } else {
            role.trim().to_string()
        };
        let clean_brief: String = brief.trim().to_string();
        let ts: String = format_chat_mode_timestamp();
        let mut guard: RwLockWriteGuard<'_, SwarmBoardEngineInner> = self.write_inner();
        guard.active = true;
        if guard.title.trim().is_empty() {
            guard.title = DEFAULT_SWARM_BOARD_TITLE.to_string();
        }
        guard.head_seq = guard.head_seq.saturating_add(1);
        let seq: u64 = guard.head_seq;
        let post_text: String = if clean_brief.is_empty() {
            format!("@{worker_name} joined ({worker_role})")
        } else {
            format!("@{worker_name} {clean_brief}")
        };
        let post: SwarmBoardPost = SwarmBoardPost::new(
            seq,
            SWARM_BOARD_COORDINATOR_SENDER.to_string(),
            post_text,
            ts,
        );
        guard.messages.push(post);
        trim_swarm_board_messages(&mut guard.messages);
        if let Some(existing) = guard
            .workers
            .iter_mut()
            .find(|entry: &&mut SwarmWorkerEntry| entry.get_name().as_str() == worker_name.as_str())
        {
            let _: &mut SwarmWorkerEntry = existing
                .set_role(worker_role)
                .set_state(SwarmWorkerState::Working)
                .set_brief(clean_brief)
                .set_last_post_seq(seq);
        } else {
            let entry: SwarmWorkerEntry = SwarmWorkerEntry::new(
                worker_name,
                worker_role,
                SwarmWorkerState::Working,
                clean_brief,
                seq,
            );
            guard.workers.push(entry);
        }
        seq
    }

    /// Appends a public message from `sender` to the shared Swarm board, returning its monotonic sequence number.
    ///
    /// # Arguments
    ///
    /// - `&str` - Roster name of the message sender.
    /// - `&str` - Message body text.
    ///
    /// # Returns
    ///
    /// - `u64` - Assigned monotonic sequence number (`0` when `text` is empty).
    pub fn post_message(&self, sender: &str, text: &str) -> u64 {
        let clean_text: &str = text.trim();
        if clean_text.is_empty() {
            return 0;
        }
        let clean_sender: String = if sender.trim().is_empty() {
            SWARM_BOARD_COORDINATOR_SENDER.to_string()
        } else {
            sender.trim().trim_start_matches('@').to_string()
        };
        let ts: String = format_chat_mode_timestamp();
        let marks_done: bool = clean_text
            .to_ascii_lowercase()
            .contains(SWARM_BOARD_DONE_MARKER);
        let mut guard: RwLockWriteGuard<'_, SwarmBoardEngineInner> = self.write_inner();
        guard.head_seq = guard.head_seq.saturating_add(1);
        let seq: u64 = guard.head_seq;
        let post: SwarmBoardPost =
            SwarmBoardPost::new(seq, clean_sender.clone(), clean_text.to_string(), ts);
        guard.messages.push(post);
        trim_swarm_board_messages(&mut guard.messages);
        if let Some(worker) = guard
            .workers
            .iter_mut()
            .find(|entry: &&mut SwarmWorkerEntry| {
                entry.get_name().eq_ignore_ascii_case(&clean_sender)
            })
        {
            let _: &mut SwarmWorkerEntry = worker.set_last_post_seq(seq);
            if marks_done && worker.get_state() != SwarmWorkerState::Killed {
                let _: &mut SwarmWorkerEntry = worker.set_state(SwarmWorkerState::Done);
            }
        }
        seq
    }

    /// Reads chronological board posts strictly newer than sequence cursor `since`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Exclusive lower bound sequence number (`0` returns the entire retained log).
    ///
    /// # Returns
    ///
    /// - `Vec<SwarmBoardPost>` - Matching board posts in ascending sequence order.
    #[must_use]
    pub fn read_board(&self, since: u64) -> Vec<SwarmBoardPost> {
        let guard: RwLockReadGuard<'_, SwarmBoardEngineInner> = self.read_inner();
        guard
            .messages
            .iter()
            .filter(|post: &&SwarmBoardPost| post.get_seq() > since)
            .cloned()
            .collect()
    }

    /// Transitions a named Swarm worker to `state`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target worker roster name.
    /// - `SwarmWorkerState` - New lifecycle state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching worker was updated.
    pub fn mark_worker_state(&self, name: &str, state: SwarmWorkerState) -> bool {
        let target: String =
            SwarmSession::normalize_subagent_name(name.trim().trim_start_matches('@'));
        let mut guard: RwLockWriteGuard<'_, SwarmBoardEngineInner> = self.write_inner();
        if let Some(worker) = guard
            .workers
            .iter_mut()
            .find(|entry: &&mut SwarmWorkerEntry| entry.get_name().as_str() == target.as_str())
        {
            let _: &mut SwarmWorkerEntry = worker.set_state(state);
            return true;
        }
        false
    }

    /// Permanently marks a named Swarm worker as [`SwarmWorkerState::Killed`] and logs the termination on the board.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target worker roster name.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the worker existed and was marked `Killed`.
    pub fn kill_worker(&self, name: &str) -> bool {
        let target: String =
            SwarmSession::normalize_subagent_name(name.trim().trim_start_matches('@'));
        let ts: String = format_chat_mode_timestamp();
        let mut guard: RwLockWriteGuard<'_, SwarmBoardEngineInner> = self.write_inner();
        let found: bool = if let Some(worker) = guard
            .workers
            .iter_mut()
            .find(|entry: &&mut SwarmWorkerEntry| entry.get_name().as_str() == target.as_str())
        {
            let _: &mut SwarmWorkerEntry = worker.set_state(SwarmWorkerState::Killed);
            true
        } else {
            false
        };
        if found {
            guard.head_seq = guard.head_seq.saturating_add(1);
            let seq: u64 = guard.head_seq;
            let notice: SwarmBoardPost = SwarmBoardPost::new(
                seq,
                SWARM_BOARD_COORDINATOR_SENDER.to_string(),
                format!("Killed worker @{target}"),
                ts,
            );
            guard.messages.push(notice);
            trim_swarm_board_messages(&mut guard.messages);
        }
        found
    }

    /// Stops the active Swarm session and transitions any non-killed workers to [`SwarmWorkerState::Done`].
    pub fn stop_swarm(&self) {
        let ts: String = format_chat_mode_timestamp();
        let mut guard: RwLockWriteGuard<'_, SwarmBoardEngineInner> = self.write_inner();
        guard.active = false;
        for worker in &mut guard.workers {
            if worker.get_state() != SwarmWorkerState::Killed {
                let _: &mut SwarmWorkerEntry = worker.set_state(SwarmWorkerState::Done);
            }
        }
        guard.head_seq = guard.head_seq.saturating_add(1);
        let seq: u64 = guard.head_seq;
        let stop_post: SwarmBoardPost = SwarmBoardPost::new(
            seq,
            SWARM_BOARD_COORDINATOR_SENDER.to_string(),
            format!("{SWARM_BOARD_DONE_MARKER} Swarm stopped by user."),
            ts,
        );
        guard.messages.push(stop_post);
        trim_swarm_board_messages(&mut guard.messages);
    }

    /// Captures an immutable [`SwarmBoardSnapshot`] suitable for rendering inside the inline Chat UI.
    ///
    /// # Returns
    ///
    /// - `SwarmBoardSnapshot` - Cloned title, head sequence, worker roster, and board posts.
    #[must_use]
    pub fn snapshot(&self) -> SwarmBoardSnapshot {
        let guard: RwLockReadGuard<'_, SwarmBoardEngineInner> = self.read_inner();
        let resolved_title: String = if guard.title.trim().is_empty() {
            DEFAULT_SWARM_BOARD_TITLE.to_string()
        } else {
            guard.title.clone()
        };
        SwarmBoardSnapshot::new(
            resolved_title,
            guard.head_seq,
            guard.workers.clone(),
            guard.messages.clone(),
        )
    }

    /// Restores the Swarm board engine state from an isolated session snapshot so switching conversation threads never leaks Swarm workers or board logs.
    ///
    /// # Arguments
    ///
    /// - `&SwarmBoardSnapshot` - Snapshot belonging to the target conversation session.
    /// - `bool` - Whether the inline Swarm session is active for the target thread.
    pub fn restore_snapshot(&self, snap: &SwarmBoardSnapshot, active: bool) {
        let mut guard: RwLockWriteGuard<'_, SwarmBoardEngineInner> = self.write_inner();
        guard.active = active;
        guard.title = snap.get_title().clone();
        guard.goal = String::new();
        guard.head_seq = snap.get_head_seq();
        guard.workers = snap.get_workers().clone();
        guard.messages = snap.get_messages().clone();
    }

    /// Builds a concise Antigravity (`agy`) style Coordinator directive instructing parallel worker spawning and board verification for `task`.
    ///
    /// # Arguments
    ///
    /// - `&str` - User task objective to orchestrate with the Swarm.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted Swarm coordinator system directive.
    #[must_use]
    pub fn format_coordinator_directive(&self, task: &str) -> String {
        let trimmed: &str = task.trim();
        let resolved: String = if trimmed.is_empty() {
            let guard: RwLockReadGuard<'_, SwarmBoardEngineInner> = self.read_inner();
            if guard.goal.trim().is_empty() {
                DEFAULT_SWARM_BOARD_TITLE.to_string()
            } else {
                guard.goal.clone()
            }
        } else {
            trimmed.to_string()
        };
        SWARM_COORDINATOR_DIRECTIVE_TEMPLATE.replace(PLACEHOLDER_TASK, &resolved)
    }
}

/// Autonomous `/goal` directive construction, turn evaluation, and `/loop` tick prompt generation for [`GoalLoopEvaluator`].
impl GoalLoopEvaluator {
    /// Builds the autonomous `/goal` system directive for `objective` at `(iteration, max_iterations)`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Goal objective statement.
    /// - `u32` - Current 1-based iteration index.
    /// - `u32` - Maximum permitted iterations.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted system directive enforcing verification and `<!-- GOAL_COMPLETE -->`.
    #[must_use]
    pub fn build_goal_system_directive(
        objective: &str,
        iteration: u32,
        max_iterations: u32,
    ) -> String {
        let capped_max: u32 = max_iterations.clamp(1, MAX_GOAL_ITERATIONS_CAP);
        let cur_iter: u32 = iteration.max(1);
        GOAL_SYSTEM_DIRECTIVE_TEMPLATE
            .replace(PLACEHOLDER_ITER, &cur_iter.to_string())
            .replace(PLACEHOLDER_MAX, &capped_max.to_string())
            .replace(PLACEHOLDER_OBJECTIVE, objective.trim())
            .replace(PLACEHOLDER_COMPLETE_MARKER, GOAL_COMPLETE_MARKER)
            .replace(PLACEHOLDER_CANCEL_MARKER, GOAL_CANCELLED_MARKER)
    }

    /// Evaluates an assistant turn output under `/goal` mode to decide whether to complete, cancel, auto-audit, or halt at the iteration limit.
    ///
    /// # Arguments
    ///
    /// - `&str` - Full assistant response text from the completed turn.
    /// - `u32` - Completed 1-based iteration number.
    /// - `u32` - Maximum permitted iterations.
    ///
    /// # Returns
    ///
    /// - `GoalTurnDecision` - Next autonomous loop decision.
    #[must_use]
    pub fn evaluate_goal_turn_output(
        assistant_text: &str,
        iteration: u32,
        max_iterations: u32,
    ) -> GoalTurnDecision {
        match resolve_sentinel_decision(
            assistant_text,
            &[GOAL_COMPLETE_MARKER],
            &[GOAL_CANCELLED_MARKER],
        ) {
            Some(true) => return GoalTurnDecision::Complete,
            Some(false) => return GoalTurnDecision::Cancelled,
            None => {}
        }
        if max_iterations == 0 {
            let next_iter: u32 = iteration.saturating_add(1);
            let audit_prompt: String = GOAL_AUDIT_PROMPT_TEMPLATE
                .replace(PLACEHOLDER_NEXT_ITER, &next_iter.to_string())
                .replace(PLACEHOLDER_MAX, "∞")
                .replace(PLACEHOLDER_COMPLETE_MARKER, GOAL_COMPLETE_MARKER)
                .replace(PLACEHOLDER_CANCEL_MARKER, GOAL_CANCELLED_MARKER);
            return GoalTurnDecision::ContinueWithAudit(audit_prompt);
        }
        let capped_max: u32 = max_iterations.clamp(1, MAX_GOAL_ITERATIONS_CAP);
        if iteration < capped_max {
            let next_iter: u32 = iteration.saturating_add(1);
            let audit_prompt: String = GOAL_AUDIT_PROMPT_TEMPLATE
                .replace(PLACEHOLDER_NEXT_ITER, &next_iter.to_string())
                .replace(PLACEHOLDER_MAX, &capped_max.to_string())
                .replace(PLACEHOLDER_COMPLETE_MARKER, GOAL_COMPLETE_MARKER)
                .replace(PLACEHOLDER_CANCEL_MARKER, GOAL_CANCELLED_MARKER);
            GoalTurnDecision::ContinueWithAudit(audit_prompt)
        } else {
            GoalTurnDecision::ReachedLimit
        }
    }

    /// Builds the scheduled user prompt dispatched on tick `run_idx` of a `/loop` schedule.
    ///
    /// # Arguments
    ///
    /// - `&str` - Recurring user prompt text.
    /// - `u32` - 1-based run number being dispatched.
    /// - `u32` - Maximum run count (`0` for unbounded loops).
    ///
    /// # Returns
    ///
    /// - `String` - Formatted loop tick prompt carrying run telemetry.
    #[must_use]
    pub fn build_loop_tick_prompt(prompt: &str, run_idx: u32, max_iterations: u32) -> String {
        let run_num: u32 = run_idx.max(1);
        let clean_prompt: &str = prompt.trim();
        if max_iterations > 0 {
            LOOP_BOUNDED_TICK_TEMPLATE
                .replace(PLACEHOLDER_RUN, &run_num.to_string())
                .replace(PLACEHOLDER_MAX, &max_iterations.to_string())
                .replace(PLACEHOLDER_PROMPT, clean_prompt)
        } else {
            LOOP_UNBOUNDED_TICK_TEMPLATE
                .replace(PLACEHOLDER_RUN, &run_num.to_string())
                .replace(PLACEHOLDER_PROMPT, clean_prompt)
        }
    }
}

/// Static associated API wrappers on `SwarmBoardEngine`.
impl SwarmBoardEngine {
    /// Parses `/swarm`, `/goal`, `/loop`, and `/plan` slash commands typed inside Chat.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw user input line from the Chat composer.
    ///
    /// # Returns
    ///
    /// - `Option<ParsedChatModeCommand>` - Parsed chat mode command, or `None` for non-mode messages.
    #[must_use]
    pub fn parse_chat_mode_command(input: &str) -> Option<ParsedChatModeCommand> {
        parse_chat_mode_command(input)
    }

    /// Evaluates a Swarm Coordinator turn output alongside active board workers and background sub-agents so Swarm mode keeps driving autonomously until verified complete.
    ///
    /// # Arguments
    ///
    /// - `&str` - Assistant output emitted by the Swarm Coordinator on the completed turn.
    /// - `&SwarmBoardSnapshot` - Current Swarm board worker roster snapshot.
    /// - `usize` - Count of still-running asynchronous sub-agent tasks.
    ///
    /// # Returns
    ///
    /// - `GoalTurnDecision` - `Complete`, `Cancelled`, or `ContinueWithAudit` with a live continuation directive.
    #[must_use]
    pub fn evaluate_swarm_turn_output(
        assistant_text: &str,
        snapshot: &SwarmBoardSnapshot,
        active_subagents: usize,
    ) -> GoalTurnDecision {
        let sentinel: Option<bool> = resolve_sentinel_decision(
            assistant_text,
            &[SWARM_COMPLETE_MARKER, GOAL_COMPLETE_MARKER],
            &[SWARM_CANCELLED_MARKER, GOAL_CANCELLED_MARKER],
        );
        if sentinel == Some(false) {
            return GoalTurnDecision::Cancelled;
        }
        let working_count: usize = snapshot
            .get_workers()
            .iter()
            .filter(|w: &&SwarmWorkerEntry| w.get_state() == SwarmWorkerState::Working)
            .count();
        if sentinel == Some(true) && working_count == 0 && active_subagents == 0 {
            return GoalTurnDecision::Complete;
        }
        let prompt: String = SWARM_CONTINUATION_PROMPT_TEMPLATE
            .replace("{ACTIVE}", &working_count.to_string())
            .replace("{SUBAGENTS}", &active_subagents.to_string());
        GoalTurnDecision::ContinueWithAudit(prompt)
    }
}
