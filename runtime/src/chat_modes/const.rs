use super::*;

/// Completion marker tag detected inside worker board posts to mark a worker as `Done`.
pub const SWARM_BOARD_DONE_MARKER: &str = "[done]";

/// Sentinel emitted by the Swarm Coordinator only once every worker handoff and verification check is truly complete.
pub const SWARM_COMPLETE_MARKER: &str = "<!-- SWARM_COMPLETE -->";

/// Sentinel emitted by the Swarm Coordinator when a Swarm run is explicitly aborted or unrecoverable.
pub const SWARM_CANCELLED_MARKER: &str = "<!-- SWARM_CANCELLED -->";

/// All internal HTML-comment control sentinels stripped from user-facing assistant text, persisted chat history, and TTS output.
pub const CHAT_MODE_SENTINEL_MARKERS: [&str; 4] = [
    SWARM_COMPLETE_MARKER,
    SWARM_CANCELLED_MARKER,
    GOAL_COMPLETE_MARKER,
    GOAL_CANCELLED_MARKER,
];

/// Timestamp format string used for inline Swarm board posts.
pub(crate) const CHAT_MODE_BOARD_TS_FMT: &str = "%H:%M:%S";

/// Subcommand keyword toggling the inline Swarm Board card in Chat.
pub(crate) const SUBCMD_BOARD: &str = "board";

/// Subcommand keyword inspecting active mode status.
pub(crate) const SUBCMD_STATUS: &str = "status";

/// Subcommand keyword updating the active Swarm board title.
pub(crate) const SUBCMD_TITLE: &str = "title";

/// Subcommand keyword stopping an active Swarm, Goal, Loop, or Plan session.
pub(crate) const SUBCMD_STOP: &str = "stop";

/// Subcommand keyword cancelling an active Goal or Loop run.
pub(crate) const SUBCMD_CANCEL: &str = "cancel";

/// Subcommand keyword turning off an active mode.
pub(crate) const SUBCMD_OFF: &str = "off";

/// Subcommand keyword exiting read-only Plan mode.
pub(crate) const SUBCMD_EXIT: &str = "exit";

/// Optional flag specifying an explicit iteration cap for `/goal`.
pub(crate) const FLAG_GOAL_MAX: &str = "--max";

/// Fallback role assigned to a spawned Swarm worker when the caller supplies an empty role.
pub(crate) const SWARM_FALLBACK_WORKER_ROLE: &str = "Specialist";

/// Fallback name assigned when a normalized Swarm worker name is empty.
pub(crate) const SWARM_FALLBACK_WORKER_NAME: &str = "worker";

/// Coordinator prompt template aligned with Antigravity (`agy`) Swarm orchestration discipline.
pub(crate) const SWARM_COORDINATOR_DIRECTIVE_TEMPLATE: &str = "\
You are the Antigravity Swarm Coordinator inside Chat.\n\
Objective: {TASK}\n\
Operating rules:\n\
1. If the objective is trivial, conversational, or a simple single-step/single-file task (1-3 tool calls), execute and answer it directly yourself without spawning unnecessary workers, then emit `<!-- SWARM_COMPLETE -->` once verified.\n\
2. Only when the objective involves genuinely multi-domain parallel work or large multi-file deliverables, split independent work into specialist workers with strictly disjoint file ownership (zero two-worker collisions).\n\
3. When delegating, spawn workers using the sub-agent / swarm tools (`subagent_spawn_async`, `subagent_message`, `subagent_board_read`, `subagent_wait`) with concise, self-contained briefs naming exact owned files and done criteria.\n\
4. Coordinate active workers via the shared message board: reference earlier posts by `#seq`, require workers to start final handoffs with `[done]`, and dedicate a verifier worker to test and audit deliverables before reporting final completion to the user.\n\
5. Keep driving continuously without stopping early. ONLY after every required deliverable or worker handoff and all verification checks pass, emit `<!-- SWARM_COMPLETE -->` at the end of your final response (or `<!-- SWARM_CANCELLED -->` if aborted).";

/// Follow-up continuation prompt automatically dispatched in Swarm mode while workers remain active or completion has not been verified.
pub(crate) const SWARM_CONTINUATION_PROMPT_TEMPLATE: &str = "\
[SWARM AUTO-CONTINUE — Active workers: {ACTIVE}, Pending sub-agents: {SUBAGENTS}]\n\
Your previous turn did not emit `<!-- SWARM_COMPLETE -->`.\n\
Inspect worker progress via `subagent_board_read` / `subagent_wait`, resolve any remaining blockers, verify all deliverables end-to-end, and emit `<!-- SWARM_COMPLETE -->` ONLY once every objective is genuinely complete (or `<!-- SWARM_CANCELLED -->` if blocked).";

/// System directive template injected on every autonomous `/goal` turn.
pub(crate) const GOAL_SYSTEM_DIRECTIVE_TEMPLATE: &str = "\
[AUTONOMOUS GOAL MODE — Iteration {ITER}/{MAX}]\n\
Objective: {OBJECTIVE}\n\
Rules:\n\
1. Work autonomously and thoroughly until the entire objective is implemented and verified with real evidence (tests, builds, or checks).\n\
2. Do NOT stop early on partial progress. If anything remains unverified or broken, continue fixing it.\n\
3. ONLY after every requirement is genuinely verified, include the exact sentinel `{COMPLETE_MARKER}` at the end of your response.\n\
4. If the goal is explicitly impossible or aborted by the user, include `{CANCEL_MARKER}` and explain why.";

/// Follow-up audit prompt automatically enqueued when a `/goal` turn finishes without `<!-- GOAL_COMPLETE -->`.
pub(crate) const GOAL_AUDIT_PROMPT_TEMPLATE: &str = "\
[GOAL AUTO-AUDIT — Iteration {NEXT_ITER}/{MAX}]\n\
Your previous turn did not emit `{COMPLETE_MARKER}`.\n\
Audit every remaining requirement and edge case right now: run concrete verification checks, fix any remaining gaps, and emit `{COMPLETE_MARKER}` ONLY once everything is genuinely complete and verified (or `{CANCEL_MARKER}` if blocked).";

/// Bounded recurring `/loop` prompt header template.
pub(crate) const LOOP_BOUNDED_TICK_TEMPLATE: &str = "[LOOP RUN {RUN}/{MAX}]\n{PROMPT}";

/// Unlimited recurring `/loop` prompt header template.
pub(crate) const LOOP_UNBOUNDED_TICK_TEMPLATE: &str = "[LOOP RUN #{RUN}]\n{PROMPT}";

/// Placeholder character replaced by the active task or objective inside templates.
pub(crate) const PLACEHOLDER_TASK: &str = "{TASK}";

/// Placeholder replaced by the active Goal objective inside templates.
pub(crate) const PLACEHOLDER_OBJECTIVE: &str = "{OBJECTIVE}";

/// Placeholder replaced by the current iteration number inside templates.
pub(crate) const PLACEHOLDER_ITER: &str = "{ITER}";

/// Placeholder replaced by the next iteration number inside templates.
pub(crate) const PLACEHOLDER_NEXT_ITER: &str = "{NEXT_ITER}";

/// Placeholder replaced by the maximum iteration budget inside templates.
pub(crate) const PLACEHOLDER_MAX: &str = "{MAX}";

/// Placeholder replaced by the run index inside Loop tick templates.
pub(crate) const PLACEHOLDER_RUN: &str = "{RUN}";

/// Placeholder replaced by the user prompt inside Loop tick templates.
pub(crate) const PLACEHOLDER_PROMPT: &str = "{PROMPT}";

/// Placeholder replaced by `GOAL_COMPLETE_MARKER` inside Goal templates.
pub(crate) const PLACEHOLDER_COMPLETE_MARKER: &str = "{COMPLETE_MARKER}";

/// Placeholder replaced by `GOAL_CANCELLED_MARKER` inside Goal templates.
pub(crate) const PLACEHOLDER_CANCEL_MARKER: &str = "{CANCEL_MARKER}";

/// Markdown fenced code delimiter skipped when scanning assistant prose for completion or cancellation sentinels.
pub(crate) const SENTINEL_FENCE_BACKTICK: &str = "```";

/// Alternate tilde fenced code delimiter skipped when scanning assistant prose for completion or cancellation sentinels.
pub(crate) const SENTINEL_FENCE_TILDE: &str = "~~~";
