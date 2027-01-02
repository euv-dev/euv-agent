use super::*;

/// Scroll-direction hysteresis tracker driving automatic hide/reveal of the top navigation bar and bottom composer dock.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub struct ChromeScrollAutoHideTracker {
    /// Whether at least one scroll offset sample has been recorded.
    #[get(type(copy))]
    pub(crate) has_sample: bool,
    /// Last observed vertical scroll offset in logical pixels.
    #[get(type(copy))]
    pub(crate) last_scroll_y: f32,
    /// Signed accumulated vertical scroll delta in the current direction.
    #[get(type(copy))]
    pub(crate) accum_delta_y: f32,
    /// Remaining downward inertia samples to absorb after a programmatic reveal.
    #[get(type(copy))]
    pub(crate) suppress_hide_ticks: u8,
    /// Remaining upward bounce or clamp samples to absorb immediately after auto-hiding chrome.
    #[get(type(copy))]
    pub(crate) suppress_reveal_ticks: u8,
}

/// Cached committed chat-history token sum invalidated automatically when message count or content pointers/lengths change.
#[derive(Clone, Copy, Data, Debug, Default, Eq, PartialEq)]
pub(crate) struct CommittedTokenCache {
    /// Cached number of committed messages in `chat_messages`.
    #[get(type(copy))]
    pub(crate) len: usize,
    /// Fast structural fingerprint over message IDs, content buffer pointers, lengths, and boundary bytes.
    #[get(type(copy))]
    pub(crate) fingerprint: u64,
    /// Cached sum of `AgentClientState::estimate_text_tokens` across all committed messages.
    #[get(type(copy))]
    pub(crate) tokens: u64,
}

/// Incremental UTF-8 token estimator cache for the live-growing `streaming_msg_content` buffer so per-token updates stay `O(|delta|)`.
#[derive(Clone, Copy, Data, Debug, Default, Eq, PartialEq)]
pub(crate) struct StreamTokenEstimateCache {
    /// Byte length of `streaming_msg_content` already accounted for in the running counters.
    #[get(type(copy))]
    pub(crate) byte_len: usize,
    /// Fingerprint of the leading bytes of `streaming_msg_content` detecting full buffer replacement.
    #[get(type(copy))]
    pub(crate) head_fingerprint: u64,
    /// Total ASCII scalar values observed across the prefix.
    #[get(type(copy))]
    pub(crate) total_ascii: u64,
    /// Total non-ASCII scalar values observed across the prefix.
    #[get(type(copy))]
    pub(crate) total_non_ascii: u64,
    /// Leading whitespace ASCII scalar count excluded by `str::trim`.
    #[get(type(copy))]
    pub(crate) leading_ws_ascii: u64,
    /// Leading whitespace non-ASCII scalar count excluded by `str::trim`.
    #[get(type(copy))]
    pub(crate) leading_ws_non_ascii: u64,
    /// Trailing whitespace ASCII scalar count excluded by `str::trim`.
    #[get(type(copy))]
    pub(crate) trailing_ws_ascii: u64,
    /// Trailing whitespace non-ASCII scalar count excluded by `str::trim`.
    #[get(type(copy))]
    pub(crate) trailing_ws_non_ascii: u64,
    /// Whether at least one non-whitespace scalar value has been observed in the buffer.
    #[get(type(copy))]
    pub(crate) seen_non_ws: bool,
    /// Exact cached token estimate matching `AgentClientState::estimate_text_tokens`.
    #[get(type(copy))]
    pub(crate) tokens: u64,
}

/// Persistent conversation thread entry displayed in the left Codex-style history sidebar.
#[derive(Clone, Data, Debug, Default, New, PartialEq)]
pub struct AgentConversationThread {
    /// Stable unique thread identifier.
    pub(crate) id: String,
    /// Human-readable thread title derived from the first user turn or default label.
    pub(crate) title: String,
    /// Thread creation timestamp string.
    #[new(skip)]
    pub(crate) created_at: String,
    /// Last updated timestamp string.
    pub(crate) updated_at: String,
    /// Stored chat message history for this thread.
    pub(crate) messages: Vec<ChatMessageData>,
    /// Stored dynamic AI UI blocks emitted within this thread.
    pub(crate) dynamic_blocks: Vec<DynamicUiBlock>,
    /// Stored dynamic AI UI blocks grouped by their originating chat message ID.
    #[new(skip)]
    pub(crate) message_blocks: BTreeMap<String, Vec<DynamicUiBlock>>,
    /// Persisted model thinking or reasoning traces keyed by originating assistant chat message ID.
    #[new(skip)]
    pub(crate) message_reasonings: BTreeMap<String, String>,
    /// Persisted chronological segment timelines (`Reasoning`, `Text`, `Call`, `DynamicBlock`) keyed by originating chat message ID.
    #[new(skip)]
    pub(crate) message_timelines: BTreeMap<String, Vec<ChatTimelineSegment>>,
    /// Persisted wire-only prompt supplements (availability notices, live vision hints) keyed by chat message ID and injected solely into outbound LLM payloads.
    #[new(skip)]
    pub(crate) message_wire_supplements: BTreeMap<String, Vec<String>>,
    /// Persisted execution trace records (MCP calls, tool calls, client-control actions, and skill loads) for this thread.
    #[new(skip)]
    pub(crate) call_records: Vec<AgentCallRecord>,
    /// Persisted compaction-proof Mission Charter for this conversation thread.
    #[new(skip)]
    pub(crate) task_charter: TaskCharter,
    /// Persisted cumulative coordination savings and tool-call reliability metrics for this thread.
    #[new(skip)]
    pub(crate) coordination_metrics: CoordinationMetrics,
    /// Latest recorded execution lifecycle status for this thread (`Idle`, `Running`, `AwaitingApproval`, `Completed`, `Failed`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) last_run_status: ThreadRunStatus,
    /// Final or latest elapsed turn duration in whole seconds for this thread.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) last_run_duration_secs: u64,
    /// Persisted FIFO queue of pending follow-up prompts for this thread.
    #[new(skip)]
    pub(crate) queued_prompts: Vec<String>,
    /// Execution target binding this conversation thread to the local device or a paired remote PC.
    #[new(skip)]
    pub(crate) execution_target: ThreadExecutionTarget,
    /// Persisted per-session permission posture (e.g. `Yolo`, `AutoSafe`, `PlanReadOnly`) restored on cold start and thread switch.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) permission_mode: Option<PermissionMode>,
    /// Persisted per-session inline execution mode (`Standard`, `Swarm`, `Goal`, `Loop`, `Plan`) isolated strictly per conversation thread.
    #[new(skip)]
    pub(crate) chat_execution_mode: ChatExecutionMode,
    /// Persisted per-session unsent composer draft text isolated strictly per conversation thread.
    #[new(skip)]
    pub(crate) composer_draft: String,
    /// Persisted per-session independent local workspace directory path (`None` falls back to Tier-2 new-session default then Tier-1 boot workspace).
    #[new(skip)]
    pub(crate) workspace_path: Option<String>,
    /// Optional persisted per-session model provider profile ID override (`None` falls back to Tier-2/Tier-1 active model).
    #[new(skip)]
    pub(crate) model_profile_id: Option<String>,
    /// Persisted per-session model origin binding (`Local` vs paired `Remote` host model profile).
    #[new(skip)]
    pub(crate) model_source: ThreadModelSource,
    /// Optional persisted per-session output verbosity override (`None` falls back to Tier-2/Tier-1 output level).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) output_level: Option<ChatOutputLevel>,
    /// Optional persisted per-session frozen prompt snapshot pinning the active compaction window prefix.
    #[new(skip)]
    #[get(skip)]
    pub(crate) prompt_snapshot: Option<FrozenPromptSnapshot>,
    /// Optional parent conversation thread identifier linking sub-agent sessions into a recursive collapsible hierarchy.
    #[new(skip)]
    pub(crate) parent_thread_id: Option<String>,
    /// Optional asynchronous sub-agent task identifier associated with this child conversation thread.
    #[new(skip)]
    pub(crate) subagent_task_id: Option<String>,
    /// Optional sub-agent roster name associated with this child conversation thread.
    #[new(skip)]
    pub(crate) subagent_name: Option<String>,
}

/// Single navigation route entry recorded in [`AgentClientState::route_stack`] for multi-level System Back popping.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct RouteEntry {
    /// Active plugin or core center view identifier (e.g. `"core.chat"`, `"core.plugins"`, `"view.memory"`).
    pub(crate) view_id: String,
    /// Active mobile workspace pane synchronized with this route.
    #[get(type(copy))]
    pub(crate) mobile_pane: MobileWorkspacePane,
    /// Active mobile navigation bar tab key synchronized with this route.
    pub(crate) mobile_nav_key: String,
}

/// Authoritative per-session isolated runtime and UI state owned exclusively by one conversation thread (`thread_id`).
///
/// Any future session-scoped mode, draft, permission posture, inspector drawer, or orchestration state MUST be stored on this struct so thread switches atomically swap every field with zero cross-session bleed.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct ThreadSessionIsolation {
    /// Isolated permission mode (`AskAlways`, `AutoSafe`, `PlanReadOnly`, `Yolo`) owned by this session.
    #[get(type(copy))]
    pub(crate) permission_mode: PermissionMode,
    /// Isolated inline execution mode (`Standard`, `Swarm`, `Goal`, `Loop`, `Plan`) owned by this session.
    pub(crate) chat_execution_mode: ChatExecutionMode,
    /// Whether the inline Swarm board engine is active for this session.
    #[get(type(copy))]
    pub(crate) swarm_board_active: bool,
    /// Isolated inline Swarm shared message board snapshot owned exclusively by this session.
    pub(crate) swarm_board_snapshot: SwarmBoardSnapshot,
    /// Isolated Antigravity Swarm Kanban session snapshot owned exclusively by this session.
    pub(crate) swarm_session: SwarmSession,
    /// Isolated composer draft text preserved across thread switches.
    pub(crate) composer_draft: String,
    /// Isolated staged multimodal attachments preserved across thread switches.
    pub(crate) pending_attachments: Vec<LlmMediaAttachment>,
    /// Isolated Chat inspector drawer tab (`None` = collapsed) preserved across thread switches.
    #[get(type(copy))]
    pub(crate) chat_inspector_tab: Option<ChatInspectorTab>,
    /// Isolated cumulative session token counter.
    #[get(type(copy))]
    pub(crate) session_total_tokens: u64,
    /// Isolated last completed turn elapsed duration in milliseconds.
    #[get(type(copy))]
    pub(crate) last_turn_elapsed_ms: u64,
    /// Isolated last observed context window occupancy in tokens.
    #[get(type(copy))]
    pub(crate) last_context_tokens: u64,
    /// Isolated per-session local workspace path preserved across thread switches.
    pub(crate) workspace_path: Option<String>,
    /// Isolated optional per-session model profile override preserved across thread switches.
    pub(crate) model_profile_id: Option<String>,
    /// Isolated per-session model origin binding (`Local` vs paired `Remote` host model profile) preserved across thread switches.
    pub(crate) model_source: ThreadModelSource,
    /// Isolated optional per-session output verbosity override preserved across thread switches.
    #[get(type(copy))]
    pub(crate) output_level: Option<ChatOutputLevel>,
    /// Isolated per-session frozen prompt snapshot pinning the active compaction window prefix.
    #[get(skip)]
    pub(crate) prompt_snapshot: Option<FrozenPromptSnapshot>,
    /// Isolated deferred prompt/skill/MCP drift awaiting the next compaction boundary or `/new`.
    pub(crate) pending_prompt_refresh: PendingPromptRefresh,
}

/// Versioned atomic persistence bundle storing all conversation threads and active thread selection in `~/.euv-agent/threads.json`.
#[derive(Clone, Data, Debug, Default, New, PartialEq)]
pub struct PersistedThreadsBundle {
    /// Persistence schema version number for forward and backward compatibility.
    #[get(type(copy))]
    pub(crate) version: u32,
    /// Identifier of the active conversation thread at save time.
    pub(crate) active_thread_id: String,
    /// Ordered collection of persisted conversation threads and all thread data.
    pub(crate) threads: Vec<AgentConversationThread>,
}

/// Per-thread in-flight background LLM stream state enabling true concurrent multi-session execution without cancellation on thread switch.
#[cfg(not(target_arch = "wasm32"))]
#[derive(CustomDebug, Data)]
pub struct ActiveThreadRun {
    /// Monotonic generation counter tagging this worker so cancelled or superseded late events are discarded.
    #[get(type(copy))]
    pub(crate) generation: u64,
    /// Non-blocking channel receiver delivering live streaming LLM events for this thread.
    #[debug(skip)]
    pub(crate) rx: Receiver<LlmStreamEvent>,
    /// Cooperative cancellation flag stopping only this thread's background LLM worker.
    #[debug(skip)]
    pub(crate) cancel_flag: Arc<AtomicBool>,
    /// Wall-clock start instant of this thread's running turn for live 1-second sidebar elapsed ticks.
    #[get(type(copy))]
    pub(crate) started_at: Instant,
    /// Display author label for this thread's active streaming assistant turn.
    pub(crate) streaming_author: String,
    /// Accumulated live assistant Markdown reply buffer for this thread.
    pub(crate) streaming_text: String,
    /// Accumulated live model thinking or reasoning buffer for this thread.
    pub(crate) streaming_reasoning: String,
    /// Live in-flight and completed tool/MCP/skill call records emitted during this turn.
    pub(crate) live_call_records: Vec<AgentCallRecord>,
    /// Live dynamically mounted [`DynamicUiBlock`] instances emitted mid-turn via `render_euv_ui`.
    pub(crate) streaming_dynamic_blocks: Vec<DynamicUiBlock>,
    /// Chronological live timeline preserving exact arrival order of reasoning, text, calls, and dynamic blocks during this turn.
    pub(crate) live_timeline: Vec<ChatTimelineSegment>,
    /// Optional per-thread non-blocking receiver draining live `ClientControlAction` requests from this worker.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) client_control_rx: Option<Receiver<PendingClientControlRequest>>,
    /// FIFO queue of follow-up user prompts waiting for this specific thread's active turn to complete cleanly.
    pub(crate) queued_prompts: Vec<String>,
    /// Concise active tool or stage label shown in the sidebar while this thread is running.
    pub(crate) active_tool_hint: String,
    /// Provider display name captured when this turn was dispatched for analytics attribution.
    pub(crate) provider_name: String,
    /// Model identifier captured when this turn was dispatched for analytics attribution.
    pub(crate) model_id: String,
    /// Whether this turn was initiated during an active real-time Voice Call session.
    #[get(type(copy))]
    pub(crate) voice_call_bound: bool,
    /// Latest system-free conversation checkpoint emitted after completed tool rounds or before an error.
    pub(crate) last_checkpoint_convo: Vec<LlmChatMessage>,
}

/// Drained per-tick incremental streaming events for a single still-running thread before reactive UI propagation.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
#[derive(Debug)]
pub(crate) struct LiveThreadTick {
    /// Owning conversation thread identifier.
    pub(crate) thread_id: String,
    /// Newly arrived reply Markdown delta chunk during this poll cycle.
    pub(crate) delta_chunk: String,
    /// Newly arrived model thinking/reasoning delta chunk during this poll cycle.
    pub(crate) reasoning_chunk: String,
    /// Latest tool execution status hint emitted during this poll cycle.
    pub(crate) tool_notice: Option<String>,
    /// Ordered `(finished, record)` tool/MCP/skill call events emitted during this poll cycle.
    pub(crate) call_events: Vec<(bool, AgentCallRecord)>,
    /// Latest updated Mission Charter emitted during this poll cycle, if any.
    pub(crate) live_charter_update: Option<TaskCharter>,
    /// Latest live coordination metrics emitted during this poll cycle, if any.
    pub(crate) live_metrics_update: Option<CoordinationMetrics>,
    /// Newly mounted live [`DynamicUiBlock`] instances emitted during this poll cycle.
    pub(crate) newly_mounted_blocks: Vec<DynamicUiBlock>,
    /// Full accumulated reply Markdown snapshot populated only when checkpointing call events.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) streaming_text_snap: Option<String>,
    /// Full accumulated live call records snapshot for this thread.
    pub(crate) live_calls_snap: Vec<AgentCallRecord>,
    /// Full accumulated live dynamically mounted UI blocks snapshot for this thread.
    pub(crate) streaming_dynamic_blocks_snap: Vec<DynamicUiBlock>,
    /// Full accumulated chronological timeline snapshot populated only on structural or mixed-delta ticks.
    pub(crate) live_timeline_snap: Option<Vec<ChatTimelineSegment>>,
    /// Concise live stage or active tool hint for the sidebar badge, populated only when sidebar runtime metadata changed.
    pub(crate) active_tool_hint: Option<String>,
    /// Live elapsed wall-clock seconds since this thread turn began.
    pub(crate) elapsed_secs: u64,
    /// Whether this thread's turn is bound to an active Voice Call overlay.
    pub(crate) voice_call_bound: bool,
    /// Latest frozen prompt snapshot committed or refreshed during this poll cycle, if any.
    pub(crate) live_prompt_snapshot: Option<Box<FrozenPromptSnapshot>>,
    /// Ordered `(finished, event)` inline subagent lifecycle events emitted during this poll cycle.
    pub(crate) subagent_events: Vec<(bool, SubagentLifecycleEvent)>,
    /// Ordered `(agent_id, inner_event)` nested live streaming events emitted by running child subagents during this poll cycle.
    pub(crate) subagent_stream_events: Vec<(String, LlmStreamEvent)>,
}

/// Completed or disconnected per-thread background LLM run detached from `active_thread_runs` for finalization.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
#[derive(Debug)]
pub(crate) struct FinishedThreadTurn {
    /// Owning conversation thread identifier.
    pub(crate) thread_id: String,
    /// Terminal turn result (`Ok(LlmAgentTurnResult)` or diagnostic `Err(String)`).
    pub(crate) outcome: LlmTurnOutcome,
    /// Final accumulated reply Markdown buffer collected before completion.
    pub(crate) partial_stream: String,
    /// Final accumulated thinking/reasoning buffer collected before completion.
    pub(crate) partial_reasoning: String,
    /// Newly arrived reply delta chunk in the same poll cycle as completion (forwarded to active Voice Call).
    pub(crate) final_delta_chunk: String,
    /// Display author label captured when the turn started.
    pub(crate) streaming_author: String,
    /// Provider profile display name captured when the turn started.
    pub(crate) provider_name: String,
    /// Model ID captured when the turn started.
    pub(crate) model_id: String,
    /// Wall-clock elapsed duration in whole seconds.
    pub(crate) elapsed_secs: u64,
    /// Remaining FIFO queued user prompts owned by this thread.
    pub(crate) queued_prompts: Vec<String>,
    /// Ordered `(finished, record)` call events drained immediately before completion.
    pub(crate) call_events: Vec<(bool, AgentCallRecord)>,
    /// Latest updated Mission Charter drained immediately before completion, if any.
    pub(crate) live_charter_update: Option<TaskCharter>,
    /// Latest coordination metrics drained immediately before completion, if any.
    pub(crate) live_metrics_update: Option<CoordinationMetrics>,
    /// All live [`DynamicUiBlock`] instances mounted mid-turn via `render_euv_ui` before completion.
    pub(crate) mounted_dynamic_blocks: Vec<DynamicUiBlock>,
    /// Newly mounted dynamic UI blocks drained in the exact same poll cycle as completion.
    pub(crate) newly_mounted_blocks: Vec<DynamicUiBlock>,
    /// Complete chronological live timeline collected across all steps before completion.
    pub(crate) live_timeline: Vec<ChatTimelineSegment>,
    /// Whether this thread's turn is bound to an active Voice Call overlay.
    pub(crate) voice_call_bound: bool,
    /// Latest frozen prompt snapshot drained immediately before completion, if any.
    pub(crate) live_prompt_snapshot: Option<Box<FrozenPromptSnapshot>>,
    /// Latest system-free conversation checkpoint captured before completion or failure.
    pub(crate) last_checkpoint_convo: Vec<LlmChatMessage>,
    /// Ordered `(finished, event)` inline subagent lifecycle events drained immediately before completion.
    pub(crate) subagent_events: Vec<(bool, SubagentLifecycleEvent)>,
    /// Ordered `(agent_id, inner_event)` nested live streaming events drained immediately before completion.
    pub(crate) subagent_stream_events: Vec<(String, LlmStreamEvent)>,
}

/// Flattened visible row entry rendered inside the Codex right-hand Code Explorer pane.
#[derive(Clone, Data, Debug, Default, New, PartialEq)]
pub struct CodeTreeVisibleRow {
    /// Workspace-relative file or directory path used as selection and click key.
    pub(crate) rel_path: String,
    /// Clean filename or directory basename displayed without redundant parent path prefixes.
    pub(crate) display_name: String,
    /// Optional muted parent directory path displayed under matched files during search filtering.
    pub(crate) parent_dir: String,
    /// Zero-based visual indentation depth inside the tree.
    #[get(type(copy))]
    pub(crate) depth: usize,
    /// Whether this entry represents a collapsible directory.
    #[get(type(copy))]
    pub(crate) is_dir: bool,
    /// Whether this directory is currently expanded.
    #[get(type(copy))]
    pub(crate) is_expanded: bool,
    /// Byte size for regular files (`0` for directories).
    #[get(type(copy))]
    pub(crate) file_size: u64,
}

/// Mutable persistent storage path registry shared across all [`AgentClientState`] clones so hot home relocation immediately rebinds every UI callback.
#[derive(Clone, Debug)]
pub struct PersistentStoragePaths {
    /// Active persistent user home root (`None` in isolated headless tests).
    pub(crate) user_home: Option<PathBuf>,
    /// Active host device platform classification (`Desktop` vs `Mobile`).
    pub(crate) platform: DevicePlatform,
    /// Single portable unified client configuration file path (`~/.euv-agent/config.json`).
    pub(crate) client_config_path: PathBuf,
    /// Separate local secrets vault file path referenced by `config.json` (`~/.euv-agent/secrets.json`).
    pub(crate) secrets_vault_path: PathBuf,
    /// Persistent local JSON path for saving custom model profiles (`~/.euv-agent/models.json`).
    pub(crate) model_config_path: PathBuf,
    /// Persistent JSON file path storing conversation threads (`~/.euv-agent/threads.json`).
    pub(crate) threads_store_path: PathBuf,
    /// Persistent local JSON path for saving paired PC profiles (`~/.euv-agent/paired_pcs.json`).
    pub(crate) paired_pcs_path: PathBuf,
    /// Persistent local JSON path for saving scheduled agent tasks (`~/.euv-agent/schedules.json`).
    pub(crate) schedule_config_path: PathBuf,
    /// Persistent JSON path for saving deep customization preferences (`~/.euv-agent/preferences.json`).
    pub(crate) preferences_path: PathBuf,
    /// Persistent local JSON path for saving built-in voice settings (`~/.euv-agent/voice.json`).
    pub(crate) voice_config_path: PathBuf,
    /// Persistent atomic JSON path for cold-start task and terminal session recovery (`~/.euv-agent/cold_start_recovery.json`).
    pub(crate) cold_start_recovery_path: PathBuf,
    /// When `true`, skips persisting `threads.json` and `paired_pcs.json` in isolated headless tests.
    pub(crate) headless_isolated: bool,
    /// When `true`, a caller explicitly overrode `model_config_path` via `set_model_config_path` and expects legacy mirror writes.
    pub(crate) custom_model_config_path_override: bool,
    /// When `true`, an existing `config.json` failed to load/parse and automatic overwrites are blocked until an explicit user mutation/import.
    pub(crate) config_persist_blocked: bool,
    /// When `true`, an existing `threads.json` failed to load/parse and automatic overwrites are blocked until an explicit user thread action.
    pub(crate) threads_persist_blocked: bool,
}

/// Shared reactive application state unifying the single-page Codex PC & Mobile workspace, multi-thread history, code tree/preview, progressive rules, permissions/YOLO, peer interop, and Antigravity Swarm.
#[derive(Clone, CustomDebug, Data)]
pub struct AgentClientState {
    /// Active reactive theme controller supporting all 17 `euv-ui` schemes in Light and Dark modes.
    pub(crate) theme: UiThemeState,
    /// Unified Settings modal open signal.
    #[get(type(copy))]
    pub(crate) settings_modal_open: Signal<bool>,
    /// Active tab index (`0=General`, `1=Models`, `2=Agent`) inside the unified Settings modal.
    #[get(type(copy))]
    pub(crate) settings_active_tab: Signal<usize>,
    /// Shared mutable persistent storage paths synchronized across all clones during hot relocation.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) persistent_paths: SharedPersistentStoragePaths,
    /// Reactive store of user-configured custom model providers and active selection.
    #[get(type(copy))]
    pub(crate) model_store: Signal<ModelConfigStore>,
    /// Form input signal for custom model profile ID.
    #[get(type(copy))]
    pub(crate) model_form_id: Signal<String>,
    /// Form input signal for custom model profile display name.
    #[get(type(copy))]
    pub(crate) model_form_name: Signal<String>,
    /// Form segmented index signal for wire protocol (`0=OpenAiChat`, `1=Responses`, `2=Anthropic`, `3=Gemini`).
    #[get(type(copy))]
    pub(crate) model_form_wire_idx: Signal<usize>,
    /// Form input signal for provider Base URL.
    #[get(type(copy))]
    pub(crate) model_form_base_url: Signal<String>,
    /// Form input signal for API key or `{env:VAR}` reference.
    #[get(type(copy))]
    pub(crate) model_form_api_key: Signal<String>,
    /// Form input signal for target upstream model ID.
    #[get(type(copy))]
    pub(crate) model_form_model_id: Signal<String>,
    /// Form input signal for per-model context window token capacity string.
    #[get(type(copy))]
    pub(crate) model_form_context_window: Signal<String>,
    /// Form list of arbitrary upstream JSON request body `(key, raw_value)` entries.
    #[get(type(copy))]
    pub(crate) model_form_request_params: Signal<Vec<(String, String)>>,
    /// Structural revision counter bumped only on load/add/remove of `model_form_request_params` so inline typing never remounts inputs.
    #[get(type(copy))]
    pub(crate) model_form_request_params_rev: Signal<u64>,
    /// Form list of custom upstream HTTP `(header_name, header_value)` entries.
    #[get(type(copy))]
    pub(crate) model_form_custom_headers: Signal<Vec<(String, String)>>,
    /// Structural revision counter bumped only on load/add/remove of `model_form_custom_headers` so inline typing never remounts inputs.
    #[get(type(copy))]
    pub(crate) model_form_custom_headers_rev: Signal<u64>,
    /// Whether the Model Configuration editor form is expanded (starts collapsed until Add/Edit is clicked).
    #[get(type(copy))]
    pub(crate) model_form_open: Signal<bool>,
    /// Dynamically discovered model IDs fetched from the provider `/models` endpoint.
    #[get(type(copy))]
    pub(crate) model_discovered_list: Signal<Vec<String>>,
    /// Reactive status notice shown inside the Model Configuration modal.
    #[get(type(copy))]
    pub(crate) model_status_notice: Signal<String>,
    /// Whether the active Model Configuration status notice represents an error condition.
    #[get(type(copy))]
    pub(crate) model_status_is_error: Signal<bool>,
    /// Legacy test-shim ingress slot automatically adopted into `active_thread_runs` for the active thread.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) pending_llm_rx: PendingLlmTurnSlot,
    /// Legacy test-shim cancellation flag slot automatically adopted into `active_thread_runs` for the active thread.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) llm_cancel_flag: LlmCancelFlagSlot,
    /// Concurrent per-thread map of in-flight background LLM streams keyed by thread ID (`ZERO std::sync::Mutex`).
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) active_thread_runs: ActiveThreadRunMap,
    /// Concurrent per-thread map of in-flight WebAssembly streaming LLM turns keyed by thread ID (`ZERO std::sync::Mutex`).
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) web_active_thread_runs: WebActiveThreadRunMap,
    /// Concurrent per-thread map of suspended LLM tool turns awaiting interactive user permission approvals.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) pending_tool_resumes: PendingToolResumeMap,
    /// Per-thread map of reusable checkpoints captured when an LLM turn fails partway through.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) failed_turn_resumes: FailedTurnResumeMap,
    /// Reactive per-thread sidebar runtime map tracking live status (`Running`, `AwaitingApproval`, `Completed`, `Failed`), elapsed seconds, approval counts, and active tool hints.
    #[get(type(copy))]
    pub(crate) thread_run_states: Signal<BTreeMap<String, ThreadSidebarRuntime>>,
    /// Desktop left Conversation History pane visibility toggle signal.
    #[get(type(copy))]
    pub(crate) left_pane_open: Signal<bool>,
    /// Desktop/Tablet right Code Tree pane visibility toggle signal.
    #[get(type(copy))]
    pub(crate) right_pane_open: Signal<bool>,
    /// Tablet slide-over Conversation History drawer open signal.
    #[get(type(copy))]
    pub(crate) tablet_history_drawer_open: Signal<bool>,
    /// Mobile slide-over Code Directory Tree drawer open signal.
    #[get(type(copy))]
    pub(crate) mobile_files_drawer_open: Signal<bool>,
    /// Floating composer attachment `+` menu portal open signal (participates in unified Back/Escape dismissal).
    #[get(type(copy))]
    pub(crate) composer_plus_menu_open: Signal<bool>,
    /// Floating composer model-picker popover portal open signal (participates in unified Back/Escape dismissal).
    #[get(type(copy))]
    pub(crate) composer_model_picker_open: Signal<bool>,
    /// Monotonic workspace pointer-down counter allowing Chat to re-check dynamic stream input focus without intercepting ancestor edge-swipe gestures.
    #[get(type(copy))]
    pub(crate) workspace_pointer_down_nonce: Signal<u64>,
    /// Read-only Code & Git Diff Viewer modal open signal.
    #[get(type(copy))]
    pub(crate) code_modal_open: Signal<bool>,
    /// Explicit LIFO overlay stack tracking open modals and drawers for strict one-by-one dismissal and z-ordering.
    #[get(type(copy))]
    pub(crate) overlay_stack: Signal<Vec<OverlayLayer>>,
    /// Active primary center workbench view (`Chat`, `Code`, `Terminal`, `Swarm`, or `Skills`).
    #[get(type(copy))]
    pub(crate) center_view: Signal<WorkspaceCenterView>,
    /// Active sub-mode inside the center Code view (`Preview`, `Edit`, or `Diff`).
    #[get(type(copy))]
    pub(crate) code_stage_mode: Signal<CodeStageMode>,
    /// Active pane on compact Mobile viewports (`History`, `Chat`, `Files`, `Code`, or `Tools`).
    #[get(type(copy))]
    pub(crate) mobile_pane: Signal<MobileWorkspacePane>,
    /// Active mobile bottom tab key synchronized with `EuvBottomNav`.
    #[get(type(copy))]
    pub(crate) mobile_nav_key: Signal<String>,
    /// Ordered conversation history threads shown in the left Codex sidebar.
    #[get(type(copy))]
    pub(crate) threads: Signal<Vec<AgentConversationThread>>,
    /// Currently active conversation thread identifier.
    #[get(type(copy))]
    pub(crate) active_thread_id: Signal<String>,
    /// Granular display title of the currently active conversation thread (updated only when active thread or title changes).
    #[get(type(copy))]
    pub(crate) active_thread_title: Signal<String>,
    /// Reactive flag indicating whether conversation history multi-select mode is active.
    #[get(type(copy))]
    pub(crate) history_multi_select: Signal<bool>,
    /// Reactive set of selected conversation thread identifiers in history multi-select mode.
    #[get(type(copy))]
    pub(crate) history_selected_ids: Signal<BTreeSet<String>>,
    /// Monotonic sequence counter for newly created conversation threads.
    pub(crate) next_thread_seq: Rc<Cell<u64>>,
    /// Reduced-motion accessibility preference signal.
    #[get(type(copy))]
    pub(crate) reduced_motion: Signal<bool>,
    /// Local execution engine hosting workspace, progressive loader, permissions, swarm, and RPC dispatch.
    pub(crate) engine: AgentRuntimeEngine,
    /// Optional running local PC/Mobile peer bridge server handle.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) bridge_host: Rc<RefCell<Option<PeerBridgeServer>>>,
    /// Active execution target (`Local` vs `RemotePeer`).
    #[get(type(copy))]
    pub(crate) execution_target: Signal<ExecutionTarget>,
    /// Configured local peer bridge bind address input signal.
    #[get(type(copy))]
    pub(crate) host_bind_input: Signal<String>,
    /// Active advertised local bridge URL signal (`"Stopped"` when inactive).
    #[get(type(copy))]
    pub(crate) host_bridge_url: Signal<String>,
    /// Shared pairing token input signal used by the local peer host bridge.
    #[get(type(copy))]
    pub(crate) peer_token_input: Signal<String>,
    /// Dedicated remote peer pairing token input signal isolated from the local host bridge token.
    #[get(type(copy))]
    pub(crate) remote_peer_token_input: Signal<String>,
    /// Remote peer HTTP endpoint URL input signal.
    #[get(type(copy))]
    pub(crate) peer_endpoint_input: Signal<String>,
    /// Reactive remote peer connection status snapshot.
    #[get(type(copy))]
    pub(crate) peer_connection: Signal<PeerConnectionConfig>,
    /// Whether an asynchronous remote peer connection handshake is currently in flight.
    #[get(type(copy))]
    pub(crate) remote_peer_connecting: Signal<bool>,
    /// Latest connection or authentication error diagnostic for the remote peer Settings section.
    #[get(type(copy))]
    pub(crate) remote_peer_connect_error: Signal<String>,
    /// Last polled remote peer sync sequence number.
    #[get(type(copy))]
    pub(crate) last_peer_event_seq: Signal<u64>,
    /// Reactive list of paired remote PCs available for QR-paired mobile control and remote chats.
    #[get(type(copy))]
    pub(crate) paired_pcs: Signal<Vec<PairedPcProfile>>,
    /// Live per-peer remote reachability map (`pc_id -> online`) driving real-time disconnect banners and distributed peer health telemetry.
    #[get(type(copy))]
    pub(crate) remote_peer_health: Signal<BTreeMap<String, bool>>,
    /// Set of paired remote PC identifiers currently running a non-blocking reconnect/health probe.
    #[get(type(copy))]
    pub(crate) reconnecting_remote_pcs: Signal<BTreeSet<String>>,
    /// Non-blocking channel receiving mirrored mobile remote-control conversation turns executed on this controlled PC host.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) remote_mirror_tx: Sender<RemoteMirrorTurn>,
    /// Non-blocking receiver draining mirrored remote-control turns into real visible PC client conversation threads.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) remote_mirror_rx: RemoteMirrorReceiver,
    /// Non-blocking receiver delivering background remote peer sync events without stalling the UI thread on TCP.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) remote_events_poll_rx: RemoteEventsPollReceiver,
    /// Non-blocking receivers delivering completed background remote peer health probes.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) remote_health_probe_rxs: RemoteHealthProbeReceivers,
    /// Non-blocking receivers delivering completed background remote peer RPCs and handshakes.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) remote_async_rpc_rxs: RemoteAsyncRpcReceivers,
    /// Non-blocking receiver delivering off-thread computer-use accessibility command results without holding `plugin_registry` write lock.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) pending_computer_use_rx: PendingComputerUseReceiver,
    /// Reactive execution target (`Local` vs `RemotePc { pc_id, pc_name }`) of the currently active conversation thread.
    #[get(type(copy))]
    pub(crate) active_thread_target: Signal<ThreadExecutionTarget>,
    /// Live `euv-pair://v1?...` pairing URI advertised while this PC's QR pairing bridge is running.
    #[get(type(copy))]
    pub(crate) local_pair_qr_uri: Signal<String>,
    /// Live ISO/IEC 18004 QR code module matrix rendered on PC for mobile camera scanning.
    #[get(type(copy))]
    pub(crate) local_pair_qr_matrix: Signal<Option<QrCodeMatrix>>,
    /// Active unified QR generator mode (`0` = Cross-Device Control, `1` = Full Config Overwrite).
    #[get(type(copy))]
    pub(crate) qr_generator_mode: Signal<usize>,
    /// Thread-safe shared live [`FullConfigTransferEnvelope`] served by `GET /api/v1/config/export`.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) shared_config_export: SharedConfigExportSlot,
    /// Thread-safe shared slot mirroring the active thread's committed [`FrozenPromptSnapshot`] for background sub-agent prefix sharing.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) shared_active_prompt_snapshot: SharedPromptSnapshotSlot,
    /// Visibility signal for the `+` New Chat Target Picker popover (`Local` vs paired PCs).
    #[get(type(copy))]
    pub(crate) new_chat_target_picker_open: Signal<bool>,
    /// Optional host-registered native QR scanner callback (used on Android to launch camera QR scanning).
    #[debug(skip)]
    #[get(skip)]
    pub(crate) android_qr_scanner_cb: AndroidQrScannerSlot,
    /// Thread-safe active model provider profile snapshot read by the local PC bridge chat executor.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) pc_bridge_model_profile: SharedPcModelProfile,
    /// Active permission policy snapshot (supporting YOLO and pending approval queue).
    #[get(type(copy))]
    pub(crate) permission_policy: Signal<PermissionPolicy>,
    /// Active mainstream agent CLI harness selection.
    #[get(type(copy))]
    pub(crate) active_harness: Signal<AgentHarnessKind>,
    /// Active model display identifier string.
    #[get(type(copy))]
    pub(crate) active_model: Signal<String>,
    /// Reactive chat conversation history rendered in `EuvChatThread`.
    #[get(type(copy))]
    pub(crate) chat_messages: Signal<Vec<ChatMessageData>>,
    /// Reactive list of dynamic native UI blocks emitted by agent/command turns.
    #[get(type(copy))]
    pub(crate) dynamic_blocks: Signal<Vec<DynamicUiBlock>>,
    /// Reactive map from chat message ID to inline dynamic native UI blocks rendered inside the message stream.
    #[get(type(copy))]
    pub(crate) message_blocks: Signal<BTreeMap<String, Vec<DynamicUiBlock>>>,
    /// Reactive map from assistant chat message ID to persisted model thinking/reasoning text for the active thread.
    #[get(type(copy))]
    pub(crate) message_reasonings: Signal<BTreeMap<String, String>>,
    /// Reactive map from chat message ID to exact chronological [`ChatTimelineSegment`] order for the active thread.
    #[get(type(copy))]
    pub(crate) message_timelines: Signal<BTreeMap<String, Vec<ChatTimelineSegment>>>,
    /// Reactive execution trace records for the active thread (updated live while streaming and persisted per thread).
    #[get(type(copy))]
    pub(crate) thread_call_records: Signal<Vec<AgentCallRecord>>,
    /// Reactive compaction-proof Mission Charter for the active thread.
    #[get(type(copy))]
    pub(crate) task_charter: Signal<TaskCharter>,
    /// Reactive cumulative coordination efficiency and tool-call reliability metrics for the active thread.
    #[get(type(copy))]
    pub(crate) coordination_metrics: Signal<CoordinationMetrics>,
    /// Shared thread-safe property-rights and verified-fact blackboard (zero `std::sync::Mutex`).
    #[debug(skip)]
    #[get(skip)]
    pub(crate) coordination_blackboard: CoordinationBlackboard,
    /// Reactive UI snapshot of active blackboard territory leases and verified facts.
    #[get(type(copy))]
    pub(crate) blackboard_snapshot: Signal<CoordinationBlackboardSnapshot>,
    /// Active expanded drawer tab in the Chat Agent Context & Trace Strip (`None` = collapsed by default).
    #[get(type(copy))]
    pub(crate) chat_inspector_tab: Signal<Option<ChatInspectorTab>>,
    /// Active category filter inside the Chat Execution Trace Drawer.
    #[get(type(copy))]
    pub(crate) chat_trace_filter: Signal<ChatTraceFilter>,
    /// Set of call record identifiers currently expanded to reveal full JSON input and output payloads.
    #[get(type(copy))]
    pub(crate) expanded_call_ids: Signal<BTreeSet<String>>,
    /// Set of consecutive tool-call burst group identifiers currently expanded inside the chat timeline.
    #[get(type(copy))]
    pub(crate) expanded_call_group_ids: Signal<BTreeSet<String>>,
    /// Currently selected node identifier inside the live Agent Call Topology inspector graph.
    #[get(type(copy))]
    pub(crate) selected_topology_node_id: Signal<Option<String>>,
    /// Monotonic counter generating unique identifiers for locally recorded skill load trace entries.
    pub(crate) next_call_seq: Rc<Cell<u64>>,
    /// Live streaming assistant Markdown buffer incrementally fed by SSE deltas for the active thread.
    #[get(type(copy))]
    pub(crate) streaming_msg_content: Signal<String>,
    /// Live streaming model thinking/reasoning buffer incrementally fed by `ReasoningDelta` events for the active thread.
    #[get(type(copy))]
    pub(crate) streaming_reasoning_content: Signal<String>,
    /// Live in-flight and completed tool/MCP/skill call records for the active thread's currently streaming turn.
    #[get(type(copy))]
    pub(crate) streaming_call_records: Signal<Vec<AgentCallRecord>>,
    /// Live dynamically mounted [`DynamicUiBlock`] widgets emitted mid-turn via `render_euv_ui` for the active thread.
    #[get(type(copy))]
    pub(crate) streaming_dynamic_blocks: Signal<Vec<DynamicUiBlock>>,
    /// Live chronological timeline of reasoning, text, tool calls, and dynamic UI blocks for the active thread's currently streaming turn.
    #[get(type(copy))]
    pub(crate) streaming_timeline: Signal<Vec<ChatTimelineSegment>>,
    /// Reactive visibility signal for the shared native `EuvWebViewSheet` overlay mounted in the shell.
    #[get(type(copy))]
    pub(crate) dynamic_webview_open: Signal<bool>,
    /// Reactive destination `http://` or `https://` URL loaded inside the shared `EuvWebViewSheet`.
    #[get(type(copy))]
    pub(crate) dynamic_webview_url: Signal<String>,
    /// Reactive display title associated with the currently open dynamic `EuvWebViewSheet`.
    #[get(type(copy))]
    pub(crate) dynamic_webview_title: Signal<String>,
    /// Staged multimodal image and text file attachments forwarded onto the next outgoing user turn.
    #[get(type(copy))]
    pub(crate) pending_attachments: Signal<Vec<LlmMediaAttachment>>,
    /// Non-blocking UI-thread queue polling background `LiveEuvApp` `HttpFetch` requests (`ZERO std::sync::Mutex`).
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) pending_dynamic_fetches: PendingDynamicFetchSlot,
    /// Display author label for the active live streaming assistant message.
    #[get(type(copy))]
    pub(crate) streaming_msg_author: Signal<String>,
    /// Chat composer draft text signal.
    #[get(type(copy))]
    pub(crate) composer_draft: Signal<String>,
    /// Chat composer streaming flag signal.
    #[get(type(copy))]
    pub(crate) composer_streaming: Signal<bool>,
    /// FIFO queue of user prompts waiting to dispatch automatically once the active streaming LLM turn completes cleanly.
    #[get(type(copy))]
    pub(crate) queued_user_prompts: Signal<Vec<String>>,
    /// Monotonic generation counter tagging every spawned LLM worker so cancelled or superseded events are strictly discarded.
    pub(crate) active_llm_generation: Rc<Cell<u64>>,
    /// Compact reactive telemetry caption rendered to the left of the Send button (elapsed · tokens · context %).
    #[get(type(copy))]
    pub(crate) composer_telemetry: Signal<String>,
    /// Cumulative token consumption recorded across the active session.
    pub(crate) session_total_tokens: Rc<Cell<u64>>,
    /// Elapsed wall-clock duration in milliseconds of the most recent completed turn.
    pub(crate) last_turn_elapsed_ms: Rc<Cell<u64>>,
    /// Most recent prompt+completion context footprint in tokens.
    pub(crate) last_context_tokens: Rc<Cell<u64>>,
    /// Cached committed `chat_messages` token estimate avoiding `O(N)` per-token history rescans.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) committed_token_cache: Rc<Cell<CommittedTokenCache>>,
    /// Incremental live-streaming token estimate cache avoiding `O(N^2)` buffer rescans.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) stream_token_cache: Rc<Cell<StreamTokenEstimateCache>>,
    /// Selected model index signal for `EuvChatComposer`.
    #[get(type(copy))]
    pub(crate) selected_model_idx: Signal<usize>,
    /// Reactive status banner caption shown across views.
    #[get(type(copy))]
    pub(crate) status_banner: Signal<String>,
    /// Reactive dismissible confirmation banner caption shown after sanitized transcript exports.
    #[get(type(copy))]
    pub(crate) export_notice: Signal<String>,
    /// Optional deep-link URI activated when the user clicks the active in-app notice banner.
    #[get(type(copy))]
    pub(crate) export_notice_target: Signal<String>,
    /// Current workspace root directory tree rendered in the right Code Explorer.
    #[get(type(copy))]
    pub(crate) workspace_tree: Signal<FileTreeNode>,
    /// Live reactive canonical string path of the active workspace root directory.
    #[get(type(copy))]
    pub(crate) workspace_path: Signal<String>,
    /// Optional host-registered native folder picker callback (used on Android to launch `ACTION_OPEN_DOCUMENT_TREE`).
    #[debug(skip)]
    #[get(skip)]
    pub(crate) android_folder_picker_cb: AndroidFolderPickerSlot,
    /// Ordered list of up to 8 recently opened canonical workspace directory paths.
    #[get(type(copy))]
    pub(crate) recent_workspaces: Signal<Vec<String>>,
    /// Live Git decoration statuses (`M`/`A`/`U`/`D`/`R`/`!`/`Ignored`) mapped by relative POSIX path.
    #[get(type(copy))]
    pub(crate) git_statuses: Signal<BTreeMap<String, VscodeGitStatus>>,
    /// Instant filename/path filter query for the right Code Explorer.
    #[get(type(copy))]
    pub(crate) tree_filter_query: Signal<String>,
    /// Set of expanded workspace-relative directory paths in the right Code Explorer.
    #[get(type(copy))]
    pub(crate) expanded_dirs: Signal<BTreeSet<String>>,
    /// Currently selected workspace file path in Code Explorer.
    #[get(type(copy))]
    pub(crate) selected_file_path: Signal<Option<String>>,
    /// Loaded read-only source preview of the currently selected file.
    #[get(type(copy))]
    pub(crate) file_preview: Signal<Option<FilePreviewPayload>>,
    /// Latest computed before/after diff rendered in `EuvDiffViewer`.
    #[get(type(copy))]
    pub(crate) latest_diff: Signal<Option<FileDiffPayload>>,
    /// Terminal command input draft signal.
    #[get(type(copy))]
    pub(crate) terminal_cmd_input: Signal<String>,
    /// Virtualized structured execution log entries rendered in `EuvLogViewer`.
    #[get(type(copy))]
    pub(crate) log_entries: Signal<Vec<LogEntry>>,
    /// Monotonic log entry counter.
    pub(crate) next_log_id: Rc<Cell<u64>>,
    /// Progressive 3-tier disclosure snapshot (zero built-ins).
    #[get(type(copy))]
    pub(crate) progressive_state: Signal<ProgressiveContextState>,
    /// Selected progressive skill identifier for Tier 1/2 preview.
    #[get(type(copy))]
    pub(crate) selected_skill_id: Signal<String>,
    /// Active Antigravity Swarm session snapshot.
    #[get(type(copy))]
    pub(crate) swarm_session: Signal<SwarmSession>,
    /// Active inline Chat execution mode (`Standard`, `Swarm`, `Goal`, `Loop`, or `Plan`).
    #[get(type(copy))]
    pub(crate) chat_execution_mode: Signal<ChatExecutionMode>,
    /// Reactive inline Swarm message board snapshot rendered inside Chat when toggled open.
    #[get(type(copy))]
    pub(crate) swarm_board_snapshot: Signal<SwarmBoardSnapshot>,
    /// Thread-safe `agy`-style inline Swarm shared message board engine (`ZERO std::sync::Mutex`).
    #[debug(skip)]
    #[get(skip)]
    pub(crate) swarm_board_engine: SwarmBoardEngine,
    /// Reactive Kanban columns derived from `swarm_session` for `EuvKanbanBoard`.
    #[get(type(copy))]
    pub(crate) swarm_kanban_columns: Signal<Vec<EuvKanbanColumn>>,
    /// Swarm worker spawn name input signal.
    #[get(type(copy))]
    pub(crate) swarm_name_input: Signal<String>,
    /// Swarm worker assignment brief input signal.
    #[get(type(copy))]
    pub(crate) swarm_brief_input: Signal<String>,
    /// Swarm sharded tasks CSV input signal.
    #[get(type(copy))]
    pub(crate) swarm_tasks_input: Signal<String>,
    /// Swarm board message post input signal.
    #[get(type(copy))]
    pub(crate) swarm_post_input: Signal<String>,
    /// Selected Swarm workspace isolation mode index (`0 = inherit`, `1 = share`, `2 = branch`).
    #[get(type(copy))]
    pub(crate) swarm_ws_mode_idx: Signal<usize>,
    /// Monotonic message identifier counter.
    pub(crate) next_msg_seq: Rc<Cell<u64>>,
    /// Reactive list of recurring scheduled agent tasks.
    #[get(type(copy))]
    pub(crate) scheduled_tasks: Signal<Vec<ScheduledAgentTask>>,
    /// Form input signal for a new scheduled task name.
    #[get(type(copy))]
    pub(crate) schedule_form_name: Signal<String>,
    /// Form input signal for a new scheduled task prompt or slash command.
    #[get(type(copy))]
    pub(crate) schedule_form_prompt: Signal<String>,
    /// Selected preset interval index for the new scheduled task form (`0=1m`, `1=5m`, `2=15m`, `3=30m`, `4=1h`).
    #[get(type(copy))]
    pub(crate) schedule_form_interval_idx: Signal<usize>,
    /// Monotonic sequence counter for newly created scheduled tasks.
    pub(crate) next_schedule_seq: Rc<Cell<u64>>,
    /// Thread-safe microkernel plugin registry owning all first-party and dynamically imported plugins.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) plugin_registry: SharedPluginRegistry,
    /// Reactive snapshots of all registered plugins driving the sidebar, header, command palette, and Plugins Center.
    #[get(type(copy))]
    pub(crate) plugin_snapshots: Signal<Vec<PluginStatusSnapshot>>,
    /// Active primary plugin view identifier rendered in the Center Stage (default `"core.chat"`).
    #[get(type(copy))]
    pub(crate) active_plugin_view_id: Signal<String>,
    /// Reactive deep customization preferences (17 schemes, density, corner radius, font scale, persona, telemetry).
    #[get(type(copy))]
    pub(crate) user_preferences: Signal<UserPreferences>,
    /// Resolved concrete active UI locale synchronized live with `user_preferences.ui_locale` and host OS detection.
    #[get(type(copy))]
    pub(crate) active_locale: Signal<AppLocale>,
    /// Unified `Cmd+K` Command Palette modal open visibility signal.
    #[get(type(copy))]
    pub(crate) command_palette_open: Signal<bool>,
    /// Interactive privacy-redacted Conversation Export modal open visibility signal.
    #[get(type(copy))]
    pub(crate) export_modal_open: Signal<bool>,
    /// Cross-platform Attach File sheet/modal open visibility signal.
    #[get(type(copy))]
    pub(crate) attach_modal_open: Signal<bool>,
    /// Per-thread pre-turn coordination metrics baselines preventing live mid-turn updates from overwriting prior turns or double-counting on turn completion.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) turn_metrics_baselines: Rc<RefCell<BTreeMap<String, CoordinationMetrics>>>,
    /// Active Android/iOS native WAV capture path while Hold-to-Talk is recording via `AudioRecord` or `AVAudioRecorder`.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) mobile_mic_wav_path: Rc<RefCell<Option<PathBuf>>>,
    /// Monotonic TTS generation counter invalidating stale background synthesis completions on rapid clicks, stop, or STT barge-in.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) voice_tts_generation: Rc<Cell<u64>>,
    /// Monotonic STT generation counter invalidating stale background transcription completions on superseded recordings.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) voice_stt_generation: Rc<Cell<u64>>,
    /// Active set of concurrently downloading voice model or runtime identifiers preventing duplicate downloads while permitting independent parallel downloads.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) active_voice_downloads: Rc<RefCell<BTreeSet<String>>>,
    /// Live search query input inside the `Cmd+K` Command Palette.
    #[get(type(copy))]
    pub(crate) command_palette_query: Signal<String>,
    /// Active filter tab index inside the Plugins Center (`0=All`, `1=Core`, `2=Optional`, `3=Imported`).
    #[get(type(copy))]
    pub(crate) plugin_filter_tab: Signal<usize>,
    /// Live search query filtering plugin cards inside the Plugins Center.
    #[get(type(copy))]
    pub(crate) plugin_search_query: Signal<String>,
    /// Local directory or `plugin.json` path draft input inside the Dynamic Import Drawer.
    #[get(type(copy))]
    pub(crate) plugin_import_path_input: Signal<String>,
    /// Raw `plugin.json` manifest editor draft inside the Dynamic Import Drawer.
    #[get(type(copy))]
    pub(crate) plugin_import_json_input: Signal<String>,
    /// Status feedback banner displayed inside the Plugins Center and Dynamic Import Drawer.
    #[get(type(copy))]
    pub(crate) plugin_status_notice: Signal<String>,
    /// Latest live dynamic UI blocks emitted per plugin view (`view.memory`, `view.deepsearch`, `view.replay`, and imported views).
    #[get(type(copy))]
    pub(crate) plugin_view_outputs: Signal<BTreeMap<String, Vec<DynamicUiBlock>>>,
    /// Thread-safe built-in TTS and STT voice runtime handle.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) voice_engine: VoiceEngineHandle,
    /// Reactive built-in voice configuration (active TTS/STT models, voice name, rate, language, auto-speak).
    #[get(type(copy))]
    pub(crate) voice_config: Signal<VoiceConfig>,
    /// Live status snapshot of the built-in voice engine (OS voices, installed weights, playback/recording state).
    #[get(type(copy))]
    pub(crate) voice_status: Signal<VoiceEngineStatus>,
    /// Whether asynchronous TTS playback is currently active.
    #[get(type(copy))]
    pub(crate) voice_is_speaking: Signal<bool>,
    /// Identifier of the specific assistant chat message currently being read aloud, if any.
    #[get(type(copy))]
    pub(crate) speaking_message_id: Signal<Option<String>>,
    /// Whether live microphone recording is currently active.
    #[get(type(copy))]
    pub(crate) voice_is_recording: Signal<bool>,
    /// Whether a background voice synthesis, transcription, or model download job is currently running.
    #[get(type(copy))]
    pub(crate) voice_busy: Signal<bool>,
    /// Active model identifier (or runtime key) currently being downloaded in the background.
    #[get(type(copy))]
    pub(crate) voice_downloading_model_id: Signal<Option<String>>,
    /// Live percentage/stage caption for the active background voice model or runtime download.
    #[get(type(copy))]
    pub(crate) voice_download_progress: Signal<String>,
    /// Latest human-readable status or error notice scoped strictly to Chat toolbar Dictate and Speak controls.
    #[get(type(copy))]
    pub(crate) voice_notice: Signal<String>,
    /// Whether the active Chat toolbar voice notice represents an error condition.
    #[get(type(copy))]
    pub(crate) voice_notice_is_error: Signal<bool>,
    /// Latest human-readable model download, runtime install, or model selection notice scoped strictly to Voice Studio.
    #[get(type(copy))]
    pub(crate) voice_studio_notice: Signal<String>,
    /// Non-blocking channel queue polling background voice transcription, synthesis, and model download tasks.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) pending_voice_rxs: PendingVoiceEventSlot,
    /// Last monotonic epoch millisecond timestamp when throttled voice speaking/recording state was polled.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) voice_status_last_poll_ms: Rc<Cell<u64>>,
    /// Shared asynchronous sub-agent scheduler backed by `tokio::sync::RwLock` and unified `config.json`.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) subagent_scheduler: AsyncSubAgentScheduler,
    /// Thread-safe local session usage analytics store persisted at `~/.euv-agent/analytics.json`.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) analytics_store: AnalyticsStore,
    /// Selected time granularity for the local Session Analytics dashboard (`Minute` .. `Year`).
    #[get(type(copy))]
    pub(crate) analytics_granularity: Signal<AnalyticsGranularity>,
    /// Optional active model ID filter inside the Session Analytics dashboard (`None` = All Models).
    #[get(type(copy))]
    pub(crate) analytics_model_filter: Signal<Option<String>>,
    /// Distinct model IDs present in local session analytics for filter chips.
    #[get(type(copy))]
    pub(crate) analytics_available_models: Signal<Vec<String>>,
    /// Aggregated reactive dashboard snapshot powering the Analytics charts, heatmap, and rankings.
    #[get(type(copy))]
    pub(crate) analytics_snapshot: Signal<AnalyticsDashboardSnapshot>,
    /// Long-running agent-internal background task scheduler backed by `tokio::sync::RwLock` and `Semaphore`.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) schedule_engine: LongRunningScheduleEngine,
    /// Real-Time Open-Source Voice Call overlay visibility signal.
    #[get(type(copy))]
    pub(crate) voice_call_open: Signal<bool>,
    /// Whether an active Voice Call is minimized into the floating top-right mini-pill while staying live in the background.
    #[get(type(copy))]
    pub(crate) voice_call_minimized: Signal<bool>,
    /// Whether live Voice Call speaker audio output is enabled (`true` by default).
    #[get(type(copy))]
    pub(crate) voice_call_speaker_enabled: Signal<bool>,
    /// Active hardware audio output route (`Speaker`, `Earpiece`, `Headphones`, `Bluetooth`) synchronized with the host audio subsystem.
    #[get(type(copy))]
    #[set(skip)]
    pub(crate) voice_call_audio_route: Signal<AudioOutputRoute>,
    /// Live elapsed call duration in whole seconds powering the Voice Call `MM:SS` timer and floating mini-pill.
    #[get(type(copy))]
    pub(crate) voice_call_elapsed_secs: Signal<u64>,
    /// Thread-safe real-time Voice Call controller orchestrating VAD, local STT, and streaming local TTS.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) voice_call_controller: VoiceCallController,
    /// Reactive voice call telemetry snapshot driving the GPU Voice Orb, 24-bar waveform, and live captions.
    #[get(type(copy))]
    pub(crate) voice_call_snapshot: Signal<VoiceCallSnapshot>,
    /// Concurrent active per-thread Voice Call sessions keyed by `thread_id`.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) voice_calls: Rc<RefCell<BTreeMap<String, ThreadVoiceCallSession>>>,
    /// Shared per-`app_id` reactive state signals preserving dynamic `LiveEuvApp` state across streaming updates and linked views.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) dynamic_app_signals: DynamicUiStateSignals,
    /// Thread ID whose Voice Call is currently expanded full-screen (`None` when minimized or idle).
    #[get(type(copy))]
    pub(crate) expanded_voice_call_thread_id: Signal<Option<String>>,
    /// Reactive list of all active Voice Call sessions powering multi-session floating pills with conversation badges.
    #[get(type(copy))]
    pub(crate) voice_call_sessions: Signal<Vec<VoiceCallSessionSummary>>,
    /// Thread-safe persistent A2A (Agent2Agent) peer registry and local server config (`~/.euv-agent/a2a_peers.json`).
    #[debug(skip)]
    #[get(skip)]
    pub(crate) a2a_registry: A2aPeerRegistry,
    /// Optional live local HTTP + JSON-RPC 2.0 + SSE A2A server handle.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) a2a_server_host: Rc<RefCell<Option<A2aServerHandle>>>,
    /// Reactive list of registered remote A2A peers displayed in Settings Peer tab.
    #[get(type(copy))]
    pub(crate) a2a_peers: Signal<Vec<A2aPeerProfile>>,
    /// Thread-safe MCP JSON-RPC 2.0 client manager shared across background tool discovery probes.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) mcp_client: McpClientManager,
    /// Explicit MCP server specifications imported from full-configuration transfer envelopes.
    #[get(type(copy))]
    pub(crate) configured_mcp_servers: Signal<Vec<McpServerSpec>>,
    /// Sorted tool names discovered asynchronously per MCP server via `McpClientManager::discover_server_tools`.
    #[get(type(copy))]
    pub(crate) mcp_discovered_tools: Signal<BTreeMap<String, Vec<String>>>,
    /// Latest non-empty probe error diagnostic per MCP server.
    #[get(type(copy))]
    pub(crate) mcp_probe_errors: Signal<BTreeMap<String, String>>,
    /// Whether the local A2A server is currently listening.
    #[get(type(copy))]
    pub(crate) a2a_server_running: Signal<bool>,
    /// Live advertised Agent Card URL of the local A2A server (or `"Stopped"`).
    #[get(type(copy))]
    pub(crate) a2a_server_url: Signal<String>,
    /// Bind address input signal for the local A2A server (default `"127.0.0.1:9420"`).
    #[get(type(copy))]
    pub(crate) a2a_bind_input: Signal<String>,
    /// Optional Bearer authentication token input signal for the local A2A server.
    #[get(type(copy))]
    pub(crate) a2a_token_input: Signal<String>,
    /// Friendly name draft input for adding a new remote A2A peer.
    #[get(type(copy))]
    pub(crate) a2a_peer_name_input: Signal<String>,
    /// Base URL draft input for discovering or adding a remote A2A peer.
    #[get(type(copy))]
    pub(crate) a2a_peer_url_input: Signal<String>,
    /// Optional Bearer token draft input for discovering or adding a remote A2A peer.
    #[get(type(copy))]
    pub(crate) a2a_peer_token_input: Signal<String>,
    /// Quick task prompt draft input for sending messages to an A2A peer from Settings.
    #[get(type(copy))]
    pub(crate) a2a_send_msg_input: Signal<String>,
    /// Latest live A2A discovery, server, or task execution status notice.
    #[get(type(copy))]
    pub(crate) a2a_status_notice: Signal<String>,
    /// Live reactive display path of the active persistent `.euv-agent` data directory.
    #[get(type(copy))]
    pub(crate) persistent_home_path: Signal<String>,
    /// Live reactive display path of the active unified `config.json` file.
    #[get(type(copy))]
    pub(crate) client_config_display_path: Signal<String>,
    /// Live reactive display path of the active `secrets.json` vault file.
    #[get(type(copy))]
    pub(crate) secrets_vault_display_path: Signal<String>,
    /// Reactive boolean indicating whether the active persistent storage root survives app uninstall and reinstall.
    #[get(type(copy))]
    pub(crate) persistent_storage_survives_uninstall: Signal<bool>,
    /// Reactive human-readable status note explaining uninstall survival posture.
    #[get(type(copy))]
    pub(crate) persistent_storage_status_note: Signal<String>,
    /// Optional host-registered native persistent storage permission launcher callback (used on Android for All Files Access).
    #[debug(skip)]
    #[get(skip)]
    pub(crate) android_grant_storage_cb: AndroidGrantStorageSlot,
    /// Reactive toggle indicating whether the user has explicitly enabled live Camera sharing in Chat.
    #[get(type(copy))]
    pub(crate) camera_active: Signal<bool>,
    /// Reactive camera lens orientation (`Front` or `Back`) synchronized with runtime vision tools.
    #[get(type(copy))]
    pub(crate) camera_facing: Signal<CameraFacing>,
    /// Monotonic camera-facing generation counter rejecting stale in-flight frames after a flip.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) camera_facing_generation: Rc<Cell<u64>>,
    /// Reactive toggle indicating whether the user has explicitly enabled live Screen Share in Chat.
    #[get(type(copy))]
    pub(crate) screen_share_active: Signal<bool>,
    /// Latest captured live camera frame carrying encoded LLM bytes and RGBA8 thumbnail preview pixels.
    #[get(type(copy))]
    pub(crate) live_camera_frame: Signal<Option<LiveVisionFrame>>,
    /// Latest captured live screen share frame carrying encoded LLM bytes and RGBA8 thumbnail preview pixels.
    #[get(type(copy))]
    pub(crate) live_screen_frame: Signal<Option<LiveVisionFrame>>,
    /// Reactive indicator set while a background camera or screen capture is currently running.
    #[get(type(copy))]
    pub(crate) vision_capture_busy: Signal<bool>,
    /// Optional host-registered native mobile live vision capture callback (Android `Camera2` / `MediaProjection`).
    #[debug(skip)]
    #[get(skip)]
    pub(crate) android_vision_capture_cb: AndroidVisionCaptureSlot,
    /// Non-blocking UI-thread channels receiving completed desktop camera/screen capture frames.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) pending_vision_captures: PendingVisionCaptureSlot,
    /// Timestamp of the last triggered periodic live vision preview refresh.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) last_vision_refresh: LastVisionRefreshSlot,
    /// Reactive visibility state indicating whether top navigation bar and bottom composer dock are auto-hidden on downward chat scroll.
    #[get(type(copy))]
    pub(crate) chrome_hidden: Signal<bool>,
    /// Monotonic counter incremented to request focusing the active chat composer input (e.g. mobile swipe-up gesture).
    #[get(type(copy))]
    pub(crate) composer_focus_nonce: Signal<u64>,
    /// Latest observed vertical scroll offset of the active chat stream in logical pixels, preserved across hot-swaps.
    #[get(type(copy))]
    pub(crate) chat_scroll_offset: Signal<f32>,
    /// Pending vertical scroll offset queued for restoration onto the active chat stream after a hot-swap.
    #[get(type(copy))]
    pub(crate) pending_chat_scroll_restore: Signal<Option<f32>>,
    /// Semantic focus target identifier preserved across full-app hot-swaps (e.g. `"composer"`).
    #[get(type(copy))]
    pub(crate) focused_target: Signal<String>,
    /// Persisted top-left logical position of the draggable minimized voice call pill, or `None` for the default top-right safe-area corner.
    #[get(type(copy))]
    pub(crate) voice_call_mini_pill_pos: Signal<Option<(f32, f32)>>,
    /// Visibility of the fullscreen 2D-scrollable Agent Call Topology viewer.
    #[get(type(copy))]
    pub(crate) topology_fullscreen_open: Signal<bool>,
    /// Visibility of the unified fullscreen data chart viewer.
    #[get(type(copy))]
    pub(crate) chart_fullscreen_open: Signal<bool>,
    /// Chart kind currently expanded inside the unified fullscreen data chart viewer.
    #[get(type(copy))]
    pub(crate) analytics_fullscreen_chart: Signal<Option<AnalyticsFullscreenChartKind>>,
    /// Atomic persisted bundle tracking in-flight agent tasks and terminal sessions across cold restarts.
    #[get(type(copy))]
    pub(crate) cold_start_recovery_bundle: Signal<ColdStartRecoveryBundle>,
    /// Reactive list of cold-start interrupted agent tasks awaiting Resume or Dismiss in Chat.
    #[get(type(copy))]
    pub(crate) recovered_interrupted_tasks: Signal<Vec<InFlightTaskCheckpoint>>,
    /// Reactive list of restored terminal sessions surfaced in Terminal after cold start.
    #[get(type(copy))]
    pub(crate) recovered_terminal_sessions: Signal<Vec<TerminalSessionCheckpoint>>,
    /// UI-thread scroll-direction hysteresis tracker computing chrome auto-hide transitions.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) chrome_scroll_tracker: Rc<Cell<ChromeScrollAutoHideTracker>>,
    /// Lightweight `(mtime, size)` fingerprints for watched config/analytics files preventing hot-reload echo loops.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) live_config_fingerprints: LiveConfigFingerprintSlot,
    /// Timestamp of the last throttled filesystem hot-reload check on native hosts.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) last_config_hot_reload: LastConfigHotReloadSlot,
    /// Pending off-thread filesystem fingerprint probe channel preventing main-thread hot-reload stalls.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) live_config_probe_rx: LiveConfigProbeSlot,
    /// Real-time normalized audio RMS amplitude (`0.0..=1.0`) driving the 60fps Voice Call orb.
    #[get(type(copy))]
    pub(crate) orb_audio_rms: Signal<f32>,
    /// Real-time 8-band normalized audio energy spectrum (`0.0..=1.0`) driving the 60fps Voice Call orb.
    #[get(type(copy))]
    pub(crate) orb_audio_bands: Signal<[f32; 8]>,
    /// Active audio source (`Silent`, `Mic`, `Tts`) driving the 60fps Voice Call orb color and cadence.
    #[get(type(copy))]
    pub(crate) orb_audio_source: Signal<OrbAudioSource>,
    /// Monotonic frame counter incremented on every 60Hz `tick_voice_call_audio_frame` tick while a Voice Call is open.
    #[get(type(copy))]
    pub(crate) orb_frame_tick: Signal<u64>,
    /// Latest clamped frame delta in seconds recorded by `tick_voice_call_audio_frame`.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) orb_last_dt_secs: Rc<Cell<f32>>,
    /// Whether pending thread mutations are awaiting a debounced `threads.json` flush.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) threads_persist_dirty: Rc<Cell<bool>>,
    /// Tracks whether a prior unified `config.json` persist failed and must be retried on the next lifecycle flush.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) config_persist_dirty: Rc<Cell<bool>>,
    /// Timestamp of the last completed `threads.json` flush enforcing the `>= 500ms` debounce window.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) threads_last_persisted_at: Rc<Cell<Option<MonotonicInstant>>>,
    /// Timestamp of the last mid-turn tool-call burst thread snapshot sync avoiding redundant clones and disk writes.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) last_call_snapshot_sync_at: Rc<Cell<Option<MonotonicInstant>>>,
    /// Whether deferred post-Frame-1 startup scans (git statuses, progressive rules, analytics) have already run.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) deferred_post_frame1_done: Rc<Cell<bool>>,
    /// Non-blocking receiver delivering off-thread post-Frame-1 workspace, git, rules, analytics, and voice startup scans.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) deferred_startup_rx: Rc<RefCell<Option<Receiver<DeferredStartupResult>>>>,
    /// Authoritative per-thread isolated session registry guaranteeing YOLO, Swarm, drafts, attachments, and inspector state never bleed across sessions.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) session_isolations: ThreadSessionIsolationMap,
    /// Ownership map binding every spawned async sub-agent `task_id` to its originating `thread_id`.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) subagent_task_threads: SubAgentTaskThreadMap,
    /// Keep-alive channel senders backing live child sub-agent `ActiveThreadRun` handles keyed by child `thread_id`.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) subagent_live_txs: Rc<RefCell<BTreeMap<String, Sender<LlmStreamEvent>>>>,
    /// Immutable Tier-1 host boot workspace directory used as ultimate fallback when neither a thread nor Tier-2 defaults specify a workspace.
    pub(crate) default_boot_workspace: PathBuf,
    /// Non-blocking channel receiver delivering off-thread workspace directory tree and Git status refreshes without stalling the UI thread.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) workspace_tree_refresh_rx: Rc<RefCell<Option<Receiver<AsyncWorkspaceTreeRefresh>>>>,
    /// Reactive newest-first metadata list of persisted snapshots for the active conversation thread.
    #[get(type(copy))]
    pub(crate) active_thread_snapshots: Signal<Vec<SessionSnapshotSummary>>,
    /// In-memory per-thread snapshot cache mirroring `<data_dir>/snapshots/<thread>.json` (and acting as primary store in headless/`wasm32` mode).
    #[debug(skip)]
    #[get(skip)]
    pub(crate) thread_snapshot_cache: ThreadSnapshotCache,
    /// Monotonic sequence counter guaranteeing unique snapshot IDs within the same millisecond.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) snapshot_seq: Rc<Cell<u64>>,
    /// Optional latest orchestrator workflow checkpoint identifier attached to new session snapshots.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) active_orchestrator_checkpoint_id: Rc<RefCell<Option<String>>>,
    /// Optional serialized orchestrator workflow checkpoint JSON attached to new session snapshots.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) active_orchestrator_checkpoint_json: Rc<RefCell<Option<String>>>,
    /// Non-blocking GitHub Release updater managing checks, streaming downloads, SHA-256 verification, and installer launch.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) release_updater: ReleaseUpdaterSlot,
    /// Shared Full-App Dynamic WASM ABI v2 hot-swap manager bound to both `App` and `ReleaseUpdateController`.
    #[debug(skip)]
    pub(crate) guest_hot_swap: GuestHotSwapManagerSlot,
    /// Latest immutable UI-facing snapshot of the GitHub Release updater driving Settings and the header progress pill.
    #[get(type(copy))]
    pub(crate) release_update_snapshot: Signal<ReleaseUpdateSnapshot>,
    /// Active host-managed LLM streaming request handle (`0` when idle) preserved across full-app WASM hot-swaps.
    #[get(type(copy))]
    pub(crate) active_llm_stream_handle: Signal<u64>,
    /// Active host-managed realtime voice call stream handle (`0` when idle) preserved across full-app WASM hot-swaps.
    #[get(type(copy))]
    pub(crate) active_voice_call_stream_handle: Signal<u64>,
    /// Optional `WasmDynamicManager` bound to the active `App`'s `DynamicUpdateHub` for `.wasm` hot updates.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) wasm_dynamic_manager: WasmDynamicManagerSlot,
    /// Timestamp of the last mobile frame wakeup emitted solely for an active voice/release download (throttles `needs_frame`).
    #[debug(skip)]
    #[get(skip)]
    pub(crate) last_download_frame_pump: Rc<Cell<Option<MonotonicInstant>>>,
    /// Cross-platform fail-closed execution sandbox policy evaluator, planner, and audit log.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) sandbox_engine: SandboxEngine,
    /// Monotonic reactive revision counter bumped whenever the sandbox policy, workspace root, or audit log changes.
    #[get(type(copy))]
    pub(crate) sandbox_revision: Signal<u64>,
    /// Optional active or checkpoint-restored DAG workflow orchestrator for `/plan`, `/run workflow`, and `/cancel`.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) active_workflow_engine: WorkflowEngineSlot,
    /// Reactive frozen prompt epoch for the active conversation thread (`0` when unfrozen).
    #[get(type(copy))]
    pub(crate) active_prompt_epoch: Signal<u64>,
    /// Reactive deferred prompt/skill/MCP drift for the active conversation thread.
    #[get(type(copy))]
    pub(crate) active_pending_prompt_refresh: Signal<PendingPromptRefresh>,
    /// Count of manual thread switches observed since the prior recorded usage telemetry event (`n_sw`).
    #[debug(skip)]
    #[get(skip)]
    pub(crate) pending_thread_switch_count: Rc<Cell<u64>>,
    /// Per-thread estimated follow-up user steering tokens (`mu_i`) waiting to attach to the next recorded turn event.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) last_followup_user_tokens: Rc<RefCell<BTreeMap<String, u64>>>,
    /// Per-thread monotonic mutation generation bumped on clear, rollback, and compaction to discard stale background summaries.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) session_mutation_generations: Rc<RefCell<BTreeMap<String, u64>>>,
    /// Ready background LLM compaction summaries staged per thread for atomic turn-boundary swap.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) staged_async_compactions: StagedAsyncCompactionMap,
    /// Pending child-run token and cost billing records captured from completed [`HandoverReport`] payloads.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) pending_subagent_billing: PendingSubAgentBillingQueue,
    /// Active background LLM compaction worker channels keyed by `thread_id`.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) in_flight_async_compactions: InFlightAsyncCompactionMap,
    /// Effective model provider profile identifier active for the current foreground conversation thread.
    #[get(type(copy))]
    pub(crate) active_thread_model_profile_id: Signal<String>,
    /// Active thread model origin (`Local` vs `Remote { pc_id, profile_id }`).
    #[get(type(copy))]
    pub(crate) active_thread_model_source: Signal<ThreadModelSource>,
    /// Per-peer TTL cache holding strictly sanitized remote host model catalogs (`GET /api/v1/models`).
    #[debug(skip)]
    #[get(skip)]
    pub(crate) remote_model_cache: Rc<RefCell<RemoteModelCatalogCache>>,
    /// Sanitized remote model catalog entries advertised by the active thread's paired remote PC.
    #[get(type(copy))]
    pub(crate) remote_model_catalog_entries: Signal<Vec<RemoteModelCatalogEntry>>,
    /// `true` while an asynchronous remote model catalog refresh is in flight for the active remote PC.
    #[get(type(copy))]
    pub(crate) remote_model_catalog_loading: Signal<bool>,
    /// Last remote model catalog synchronization error message (empty when healthy).
    #[get(type(copy))]
    pub(crate) remote_model_catalog_error: Signal<String>,
    /// Instant search filter text typed inside the floating composer model picker popover.
    #[get(type(copy))]
    pub(crate) model_picker_search_query: Signal<String>,
    /// Currently active RAM-only ephemeral forwarded lease `(pc_id, lease_id)` when forwarding a local model to a remote PC.
    #[get(type(copy))]
    pub(crate) active_ephemeral_lease: Signal<Option<(String, String)>>,
    /// Thread-safe map associating host-mirrored thread IDs with strictly sanitized model labels (never persisting forwarded local credentials).
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    #[get(skip)]
    pub(crate) remote_mirror_model_labels: Arc<RwLock<HashMap<String, String>>>,
    /// Bounded LIFO route navigation history stack supporting multi-level System Back popping.
    #[get(type(copy))]
    pub(crate) route_stack: Signal<Vec<RouteEntry>>,
    /// Whether the top-bar overflow (`...`) popover menu is currently open.
    #[get(type(copy))]
    pub(crate) header_overflow_menu_open: Signal<bool>,
    /// Active History sidebar thread context menu `(thread_id, anchor_point)` when open.
    #[get(type(copy))]
    pub(crate) history_context_menu: Signal<Option<(String, Point)>>,
    /// Active Sandbox settings confirmation dialog payload when open.
    #[get(type(copy))]
    pub(crate) sandbox_pending_confirm: Signal<Option<String>>,
    /// Active Skills conflict resolution dialog payload when open.
    #[get(type(copy))]
    pub(crate) skill_conflict_dialog: Signal<Option<String>>,
    /// Whether the Schedules task creator drawer is currently open.
    #[get(type(copy))]
    pub(crate) schedule_creator_open: Signal<bool>,
    /// Whether the Voice Studio configuration sub-sheet is currently open.
    #[get(type(copy))]
    pub(crate) plugin_voice_cfg_open: Signal<bool>,
    /// Whether the Replay plugin recording drawer is currently open.
    #[get(type(copy))]
    pub(crate) plugin_record_open: Signal<bool>,
    /// Whether an inline dynamic renderer modal sheet is currently open.
    #[get(type(copy))]
    pub(crate) dynamic_modal_open: Signal<bool>,
    /// Set of parent thread identifiers whose child sub-agent subtree is currently expanded in the sidebar.
    #[get(type(copy))]
    pub(crate) expanded_thread_subtrees: Signal<BTreeSet<String>>,
    /// Monotonic reactive revision counter bumped whenever async sub-agent tasks spawn, change state, or complete.
    #[get(type(copy))]
    pub(crate) subagent_tasks_rev: Signal<u64>,
    /// Monotonic reactive revision counter bumped whenever skills are installed, removed, toggled, or hot-reloaded.
    #[get(type(copy))]
    pub(crate) skills_revision: Signal<u64>,
    /// Active distributed multi-agent signaling WebSocket session slot (`euv-signal/v2`).
    #[debug(skip)]
    #[get(skip)]
    pub(crate) signal_session: SignalMeshSessionSlot,
    /// Whether the distributed signaling session is currently connected and joined to a network.
    #[get(type(copy))]
    pub(crate) signal_connected: Signal<bool>,
    /// Latest human-readable distributed signaling status or diagnostic message.
    #[get(type(copy))]
    pub(crate) signal_status_notice: Signal<String>,
    /// Latest decoded distributed signaling server `/health` response updated asynchronously.
    #[get(type(copy))]
    pub(crate) signal_last_health: Signal<Option<SignalHealthResponse>>,
    /// Active distributed signaling network identifier (`net-...`).
    #[get(type(copy))]
    pub(crate) signal_network_id: Signal<String>,
    /// Active distributed signaling network display name.
    #[get(type(copy))]
    pub(crate) signal_network_name: Signal<String>,
    /// Active shareable join code (`XXXX-XXXX`) for inviting additional devices into the network.
    #[get(type(copy))]
    pub(crate) signal_join_code: Signal<String>,
    /// Local device's assigned node identifier inside the active signaling network.
    #[get(type(copy))]
    pub(crate) signal_self_node_id: Signal<String>,
    /// Local device's active role inside the distributed signaling network.
    #[get(type(copy))]
    pub(crate) signal_self_role: Signal<SignalNodeRole>,
    /// Latest live network topology graph snapshot (`nodes`, `edges`, `topology_mode`) received from the signaling server.
    #[get(type(copy))]
    pub(crate) signal_topology: Signal<Option<SignalTopologySnapshot>>,
    /// Saved distributed signaling network memberships persisted for one-click reconnect.
    #[get(type(copy))]
    pub(crate) signal_saved_networks: Signal<Vec<SavedSignalNetworkProfile>>,
    /// Stable persisted local signaling device identifier reused across reconnects and sessions.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) signal_device_id: Rc<RefCell<String>>,
    /// Saved network identifier currently being reconnected via `Auth` (used for automatic invite rejoin fallback on `NODE_NOT_FOUND`).
    #[debug(skip)]
    #[get(skip)]
    pub(crate) pending_signal_reconnect_net_id: Rc<RefCell<Option<String>>>,
    /// Guard ensuring automatic `NODE_NOT_FOUND` invite rejoin fallback fires at most once per reconnect attempt.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) pending_signal_reconnect_fallback_used: Rc<Cell<bool>>,
    /// Recent incoming and outgoing distributed relay messages for the active network.
    #[get(type(copy))]
    pub(crate) signal_relay_log: Signal<Vec<SignalRelayLogEntry>>,
    /// Latest shareable `euv-agent://signal?...` QR invite URI.
    #[get(type(copy))]
    pub(crate) signal_invite_qr_uri: Signal<String>,
    /// Live ISO/IEC 18004 QR code module matrix for the active distributed signaling invite.
    #[get(type(copy))]
    pub(crate) signal_invite_qr_matrix: Signal<Option<QrCodeMatrix>>,
    /// Editable signaling server base URL input signal (defaults to `https://devhub.vip`).
    #[get(type(copy))]
    pub(crate) signal_server_url_input: Signal<String>,
    /// Editable new distributed network display name input signal.
    #[get(type(copy))]
    pub(crate) signal_network_name_input: Signal<String>,
    /// Editable join code or `euv-agent://signal?...` URI input signal.
    #[get(type(copy))]
    pub(crate) signal_join_code_input: Signal<String>,
    /// Selected topology mode index (`0=Direct, 1=HubSpoke, 2=Mesh, 3=Hybrid`).
    #[get(type(copy))]
    pub(crate) signal_mode_idx: Signal<usize>,
    /// Selected node role index (`0=Hub, 1=Peer, 2=Worker, 3=Observer`).
    #[get(type(copy))]
    pub(crate) signal_role_idx: Signal<usize>,
    /// Draft relay message text input signal for sending unicast or broadcast payloads.
    #[get(type(copy))]
    pub(crate) signal_relay_input: Signal<String>,
    /// Optional target node ID draft input (`empty` = broadcast to all peers).
    #[get(type(copy))]
    pub(crate) signal_relay_target_input: Signal<String>,
    /// Bound live `DynamicUpdateHub` reference enabling CLI hot-update SSE subscriptions and safe-boundary polling.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) bound_dynamic_hub: BoundDynamicHubSlot,
    /// Editable `euv` CLI hot-update server URL input signal shown in Settings -> Updates.
    #[get(type(copy))]
    pub(crate) hot_update_url_input: Signal<String>,
    /// Live status caption for the CLI hot-update client subscription.
    #[get(type(copy))]
    pub(crate) hot_update_status: Signal<String>,
    /// Tracks whether the user explicitly disconnected hot updates so empty URL does not silently fall back to `EUV_UPDATE_URL`.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) hot_update_explicitly_disconnected: Rc<Cell<bool>>,
    /// Highest applied CLI hot-update release sequence already surfaced to the in-app clickable notice and log.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) hot_update_last_notified_seq: Rc<Cell<u64>>,
    /// Tracks whether the active CLI hot-update subscription previously reached a live SSE stream so drops surface non-green status.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) hot_update_seen_sse_live: Rc<Cell<bool>>,
    /// Active host-bridged guest WASM LLM HTTP streams keyed by `request_id`.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) guest_active_llm_streams: GuestActiveLlmStreamMap,
    /// Pending host-bridged guest WASM model-list and connection-test HTTP probes keyed by `request_id`.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) guest_pending_http_probes: GuestPendingHttpProbeMap,
    /// Guard tracking whether initial asynchronous `guest-wasm` storage hydration has applied persisted bundles.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) guest_storage_hydrated: Rc<Cell<bool>>,
}

/// Reactive summary of a single active per-thread Voice Call session rendered in floating session-badged mini-pills.
#[derive(Clone, Data, Debug, New, PartialEq)]
pub struct VoiceCallSessionSummary {
    /// Conversation thread identifier owning this voice call session.
    pub(crate) thread_id: String,
    /// Human-readable conversation title badge shown on the floating pill and overlay.
    pub(crate) thread_title: String,
    /// Live elapsed call duration in whole seconds.
    #[get(type(copy))]
    pub(crate) elapsed_secs: u64,
    /// Whether the microphone is currently muted for this session.
    #[get(type(copy))]
    pub(crate) muted: bool,
    /// Current state of this voice call (`Listening`, `Thinking`, `Speaking`, etc.).
    pub(crate) state: VoiceCallState,
    /// Whether this session is currently expanded full-screen (`false` when minimized to a floating pill).
    #[get(type(copy))]
    pub(crate) is_expanded: bool,
}

/// Per-thread runtime handle for an independent concurrent Voice Call session.
pub(crate) struct ThreadVoiceCallSession {
    /// Human-readable conversation title badge for this session.
    pub(crate) thread_title: String,
    /// Independent VAD/STT/TTS voice call controller bound to this conversation thread.
    pub(crate) controller: VoiceCallController,
    /// Cooperative stop flag terminating this thread's 16kHz PCM capture loop.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) capture_stop: Option<Arc<AtomicBool>>,
    /// Non-blocking receiver delivering finalized user utterances for this thread.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) utterance_rx: Option<Receiver<Result<String, String>>>,
    /// Bounded automatic restart counter for unexpected capture channel disconnects.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) capture_restarts: u8,
    /// Latest elapsed duration in whole seconds.
    pub(crate) elapsed_secs: u64,
    /// Latest telemetry snapshot for this session.
    pub(crate) snapshot: VoiceCallSnapshot,
}

/// Off-thread post-Frame-1 startup scan payload applied non-blockingly on the UI thread without stalling cold start.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct DeferredStartupResult {
    /// Workspace root path scanned by the background worker to discard stale results after a workspace switch.
    pub(crate) workspace_root: PathBuf,
    /// Directory tree snapshot for the Explorer pane.
    pub(crate) tree: FileTreeNode,
    /// Git working-tree statuses for workspace badges.
    pub(crate) git_statuses: BTreeMap<String, VscodeGitStatus>,
    /// Progressive workspace rules and skills discovery state.
    pub(crate) progressive: ProgressiveContextState,
    /// Initial analytics dashboard aggregation snapshot.
    pub(crate) analytics_snap: AnalyticsDashboardSnapshot,
    /// Available model identifiers extracted from `analytics_snap`.
    pub(crate) analytics_models: Vec<String>,
    /// Initial voice engine status (installed models and available CLI runners).
    pub(crate) voice_status: VoiceEngineStatus,
}

/// Off-thread Explorer directory tree and Git working-tree refresh payload preventing multi-second UI freezes on remote-to-local or workspace switches.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct AsyncWorkspaceTreeRefresh {
    /// Expected workspace root path at dispatch time so stale completions are ignored.
    pub(crate) workspace_root: PathBuf,
    /// Expected execution target at dispatch time so stale completions are ignored.
    pub(crate) execution_target: ThreadExecutionTarget,
    /// Whether this refresh targeted the legacy `ExecutionTarget::RemotePeer` connection.
    pub(crate) legacy_remote_peer: bool,
    /// Refreshed directory tree snapshot when RPC succeeded.
    pub(crate) tree: Option<FileTreeNode>,
    /// Refreshed Git working-tree status badges for local workspaces.
    pub(crate) git_statuses: BTreeMap<String, VscodeGitStatus>,
    /// Optional diagnostic error message if the remote or local scan failed.
    pub(crate) error_message: Option<String>,
}

/// Completed asynchronous background LLM compaction summary staged for atomic application at the next turn boundary.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StagedAsyncCompaction {
    /// Expected `session_mutation_generations` value when this summary was computed.
    pub(crate) session_generation: u64,
    /// Number of leading thread messages summarized by `summary_markdown`.
    pub(crate) archived_count: usize,
    /// Identifier of the final message included in the summarized prefix (`messages[archived_count - 1]`).
    pub(crate) archived_last_msg_id: String,
    /// Bounded Markdown handover summary produced by the background LLM call.
    pub(crate) summary_markdown: String,
    /// Compaction trigger label logged and recorded in the archived transcript segment.
    pub(crate) trigger_label: String,
}

/// Exact child sub-agent usage telemetry captured from a completed [`HandoverReport`] for analytics attribution.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PendingSubAgentBilling {
    /// Sub-agent roster name used to match the completed [`AsyncSubAgentTaskRecord`].
    pub(crate) agent_name: String,
    /// Configured provider display name used for the child run.
    pub(crate) provider_name: String,
    /// Resolved upstream model identifier used for the child run.
    pub(crate) model_id: String,
    /// Total input/prompt tokens reported by the child turn.
    pub(crate) input_tokens: u64,
    /// Server-reported prompt-cache read tokens for the child turn.
    pub(crate) cached_tokens: u64,
    /// Total output/completion tokens reported by the child turn.
    pub(crate) output_tokens: u64,
    /// Upstream model request count executed by the child turn.
    pub(crate) request_count: u32,
    /// Transient retry count executed by the child turn.
    pub(crate) retry_count: u32,
    /// Wall-clock duration in milliseconds reported by the child turn.
    pub(crate) duration_ms: u64,
    /// Estimated monetary cost computed from the worker model's configured pricing table.
    pub(crate) estimated_cost: f64,
}

/// In-flight background LLM compaction worker handle polled non-blockingly on the UI thread.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct InFlightAsyncCompaction {
    /// Expected `session_mutation_generations` value when this job started.
    pub(crate) session_generation: u64,
    /// Number of leading thread messages sent for summarization.
    pub(crate) archived_count: usize,
    /// Identifier of the final message included in the summarized prefix.
    pub(crate) archived_last_msg_id: String,
    /// Cooperative cancellation flag set if the thread clears, rolls back, or compacts synchronously.
    pub(crate) cancel_flag: Arc<AtomicBool>,
    /// One-shot receiver delivering the background summary text or diagnostic error.
    pub(crate) rx: Receiver<Result<String, String>>,
}

/// Active host-bridged guest WASM LLM streaming request correlating `GuestHostEvent::HttpChunk` payloads to a conversation thread.
pub(crate) struct GuestActiveLlmStream {
    /// Host request handle returned by `GuestSdkHost::host_http_start`.
    pub(crate) request_id: u64,
    /// Target conversation thread identifier receiving streamed assistant tokens.
    pub(crate) thread_id: String,
    /// Display author label attributed to the finalized assistant turn.
    pub(crate) author: String,
    /// Upstream provider wire API used by the incremental SSE/JSON decoder.
    pub(crate) wire_api: ProviderWireApi,
    /// Incremental SSE frame decoder accumulating live deltas across chunks.
    pub(crate) parser: ProviderSseStreamParser,
    /// Raw accumulated HTTP body bytes used for non-SSE JSON completions or HTTP 4xx/5xx error diagnostics.
    pub(crate) raw_body: Vec<u8>,
    /// Accumulated visible assistant Markdown tokens streamed so far.
    pub(crate) streaming_text: String,
    /// Accumulated assistant reasoning tokens streamed so far.
    pub(crate) streaming_reasoning: String,
    /// Most recent HTTP response status code observed on chunks for this stream.
    pub(crate) last_status: u16,
    /// Whether the stream was identified as incremental Server-Sent Events.
    pub(crate) is_sse: bool,
    /// Wall-clock start timestamp in Unix milliseconds for elapsed timer reporting.
    pub(crate) started_at_ms: u64,
    /// Target endpoint URL retained for formatted error diagnostics.
    pub(crate) url: String,
}

/// Pending host-bridged guest WASM model-discovery or connection-test HTTP request keyed by `request_id`.
pub(crate) struct GuestPendingHttpProbe {
    /// Whether this probe was initiated by `test_connection_from_form` (`true`) or `fetch_models_from_form` (`false`).
    pub(crate) is_connection_test: bool,
    /// Human-readable provider profile name used in status notices.
    pub(crate) profile_name: String,
    /// Normalized provider base URL used in discovery summary notices.
    pub(crate) base_url: String,
    /// Full models endpoint URL requested over the host bridge.
    pub(crate) url: String,
    /// Wall-clock start timestamp in Unix milliseconds for latency reporting.
    pub(crate) started_at_ms: u64,
    /// Raw accumulated HTTP response body bytes.
    pub(crate) raw_body: Vec<u8>,
    /// Most recent HTTP status code observed on chunks for this probe.
    pub(crate) last_status: u16,
}
