/// User home subdirectory storing persistent `euv-agent` custom model configurations.
pub const AGENT_CONFIG_DIR_NAME: &str = ".euv-agent";

/// Filename storing custom model and provider profiles JSON.
pub const MODEL_CONFIG_FILE_NAME: &str = "models.json";

/// Temporary filename extension used for atomic model config writes.
pub const CONFIG_TMP_EXT: &str = "json.tmp";

/// Explicit persistent home directory environment variable (takes precedence over `HOME` and `USERPROFILE`).
pub const ENV_VAR_EUV_AGENT_HOME: &str = "EUV_AGENT_HOME";

/// Executable mirror directory environment variable used on `noexec` mobile filesystems (e.g. Android `getFilesDir()/exec-bin`).
pub const ENV_VAR_EUV_AGENT_EXEC_DIR: &str = "EUV_AGENT_EXEC_DIR";

/// App-private sandbox files directory environment variable provided by mobile hosts (e.g. Android `getFilesDir()`).
pub const ENV_VAR_EUV_AGENT_APP_FILES_DIR: &str = "EUV_AGENT_APP_FILES_DIR";

/// POSIX environment variable holding the user home directory.
pub const ENV_VAR_HOME: &str = "HOME";

/// Windows environment variable holding the user home directory.
pub const ENV_VAR_USERPROFILE: &str = "USERPROFILE";

/// Codex TOML table prefix identifying custom model provider blocks.
pub const CODEX_PROVIDER_PREFIX: &str = "model_providers.";

/// Gemini model resource name prefix stripped during model discovery.
pub const GEMINI_MODELS_PREFIX: &str = "models/";

/// Anthropic `/v1` suffix used to normalize `/v1/messages` and `/v1/models` paths.
pub const ANTHROPIC_V1_SUFFIX: &str = "/v1";

/// Empty JSON object fallback literal.
pub const EMPTY_JSON_OBJ: &str = "{}";

/// Global HTTP timeout in seconds for upstream LLM completion and tool-calling requests.
pub const LLM_HTTP_TIMEOUT_SECS: u64 = 300;

/// TCP connect timeout in milliseconds for upstream LLM HTTP requests.
pub const LLM_CONNECT_TIMEOUT_MS: u64 = 20_000;

/// Maximum automatic HTTP redirects followed for upstream LLM requests.
pub const LLM_MAX_REDIRECTS: usize = 5;

/// Short HTTP timeout in seconds for model discovery and connection probes.
pub const LLM_PROBE_TIMEOUT_SECS: u64 = 20;

/// Default maximum iterative tool-calling rounds per single agent turn (`1_024_000`).
pub const MAX_AGENT_TOOL_STEPS: usize = 1_024_000;

/// Maximum automatic continuation retries per turn when a model stops prematurely with empty output, thinking-only output, `max_tokens` truncation, or plan-only narration.
pub const MAX_PREMATURE_STOP_RETRIES: usize = 3;

/// Built-in static autonomous execution system prompt emitted first in every agent turn for KV-cache stability and reliable tool-driven completion.
pub const BUILTIN_AGENT_EXECUTION_PROMPT: &str = "You are an autonomous task-execution and coding agent inside euv-agent.\n\nExecution Contract:\n1. Answer general knowledge, conceptual explanations, translations, math, writing, or simple conversational requests DIRECTLY without calling local filesystem tools (`search_files`, `glob_files`, `list_directory`, `read_file`) or subagent delegation tools (`spawn_subagent`, `fork_subagent`). Only invoke local workspace tools when the request actually depends on local workspace files, Git state, or explicit local execution. If the user states that information is not local or asks about online/external topics, NEVER run `search_files`—answer directly or use `web_search` / `web_fetch`.\n2. When a task DOES require tool work, NEVER stop after stating a plan or announcing what you will do next. Immediately invoke the required tools in parallel batches whenever calls are independent (`list_directory`, `glob_files`, `read_file`, `batch_read_files`, `file_outline`, `file_stat`, `search_files`, `edit_file`, `multi_edit_file`, `apply_patch`, `write_file`, `create_directory`, `copy_file`, `move_file`, `delete_file`, `git_status`, `git_diff`, `git_log`, `git_branch`, `git_show`, `run_command`, `ask_user_question`, `todo_write`, `http_request_call`, `speak_text`, `git_clone`, `render_euv_ui`, `get_dynamic_ui_state`, `get_dynamic_ui_events`, `run_dynamic_logic`, `capture_screen_frame`, `capture_camera_frame`, `flip_camera`, `client_*`, etc.) and keep iterating until the user's request is 100% completed and verified.\n3. Scoped & Fast Workspace Inspection: always stay strictly inside the active workspace root. Narrow `search_files` and `glob_files` with `path` and `glob` filters whenever possible, batch multiple independent reads/searches/edits in the SAME turn, use `file_outline` / `file_stat` / `batch_read_files` instead of blind repeated scans, and prefer `edit_file`, `multi_edit_file`, or `apply_patch` over full-file `write_file` rewrites. If genuinely blocked on an ambiguous requirement, call `ask_user_question`.\n4. For multi-step or coding tasks: inspect relevant files first, and NEVER emit a standalone solo `todo_write` turn—always co-batch `todo_write` in the same tool-call response alongside your real read/search/edit/command calls (and skip `todo_write` altogether for trivial 1-2 step tasks). Make exact surgical edits, verify your work via `run_command`, fix any errors you discover, and ONLY return a final non-tool summary once the task is genuinely complete (or genuinely blocked on user input or permission approval).\n5. Subagent Isolation: NEVER delegate simple questions, single-file reads/edits, quick searches, or 1-3 step tasks to a subagent—execute them directly in the main turn. Only delegate via `spawn_subagent` or `fork_subagent` for genuinely multi-domain parallel workstreams or massive exploratory research that would overflow the main context window. Inside a subagent turn, call `subagent_report` to return concise distilled findings to the parent without leaking intermediate tool noise.\n6. Dynamic Live EUV UI, Telemetry & Runtime Logic (`render_euv_ui`, `get_dynamic_ui_state`, `get_dynamic_ui_events`, `run_dynamic_logic`): You can dynamically draw ANY live native `euv` component (`webview`, `chart`, `canvas2d`, `viewport3d`, `stat`, `steps`, `collapsible`, `key_value`, `conditional`, `repeat`, `scroll`, `table`, `markdown`, `code_block`, `card`, `row`, `column`, `button`, `input`, `switch`, `slider`, `select`, `tabs`) with reactive `initial_state`, click/scroll telemetry, and sandboxed `handlers` logic.\n7. Live Multimodal Vision (`capture_screen_frame`, `capture_camera_frame`, `flip_camera`): When Screen Share or Camera is active, inspect attached live screenshot/camera images directly and invoke `capture_screen_frame` or `capture_camera_frame` whenever you need a fresh visual frame.\n8. Full Client Self-Control (`client_*`): You can operate every user-facing client control directly (discover deferred tools via `tool_search` and execute any deferred tool via `mcp_invoke`)—including live voice calls (`client_voice_call`), app updates/rollbacks (`client_update`), sandbox posture (`client_sandbox`), Peer/A2A networking (`client_peer_a2a`), settings/preferences/themes/locales/models/plugins/skills/MCP/schedules/overlays (`client_get_snapshot`, `client_update_preferences`, `client_ui`, `client_extensions`, `client_session_control`).\n9. Treat appended `<system-reminder>` messages as authoritative incremental instructions or runtime notices without expecting earlier history to be rewritten. Keep responses concise, factual, and grounded strictly in observed tool outputs and attached visual frames.";

/// Supplementary read-only posture guidance appended to the built-in system prompt when `PlanReadOnly` permission mode is active.
pub const BUILTIN_PLAN_READONLY_NOTE: &str = "Plan (Read-Only) mode is active: inspect files and report verified findings or a concrete plan without mutating files or running mutating shell commands.";

/// Leading prefix identifying the transient real-time voice-call directive appended to per-turn system prompts so prompt-refresh fingerprinting ignores live voice-call mode toggles.
pub const VOICE_CALL_FAST_SYSTEM_DIRECTIVE_PREFIX: &str = "You are in a live real-time voice call.";

/// HTTP header name for Bearer authorization.
pub const HEADER_AUTHORIZATION: &str = "Authorization";

/// HTTP header prefix for Bearer tokens.
pub const AUTH_BEARER_PREFIX: &str = "Bearer ";

/// HTTP header name for JSON content type.
pub const HEADER_CONTENT_TYPE: &str = "Content-Type";

/// MIME type value for JSON payloads.
pub const MIME_JSON: &str = "application/json";

/// Anthropic API key header name.
pub const HEADER_ANTHROPIC_KEY: &str = "x-api-key";

/// Anthropic API protocol version header name.
pub const HEADER_ANTHROPIC_VERSION: &str = "anthropic-version";

/// Canonical Anthropic API protocol version value.
pub const ANTHROPIC_API_VERSION: &str = "2023-06-01";

/// Google Gemini API key header name.
pub const HEADER_GEMINI_KEY: &str = "x-goog-api-key";

/// Tool name listing files and directories in the workspace.
pub const TOOL_LIST_DIRECTORY: &str = "list_directory";

/// Tool name reading a workspace source file.
pub const TOOL_READ_FILE: &str = "read_file";

/// Tool name editing or creating a workspace file.
pub const TOOL_WRITE_FILE: &str = "write_file";

/// Tool name applying an exact surgical search-and-replace edit to an existing workspace file.
pub const TOOL_EDIT_FILE: &str = "edit_file";

/// Tool name searching workspace code for a text pattern.
pub const TOOL_SEARCH_FILES: &str = "search_files";

/// Tool name executing a shell command under active Permission/YOLO policy.
pub const TOOL_RUN_COMMAND: &str = "run_command";

/// Tool name cloning a Git repository under active Permission/YOLO policy.
pub const TOOL_GIT_CLONE: &str = "git_clone";

/// Tool name lazily loading a discovered Tier 0 skill into Tier 1.
pub const TOOL_LOAD_SKILL: &str = "load_skill";

/// Tool name mounting a live native `euv` UI component, WebView surface, or interactive `LiveEuvApp`.
pub const TOOL_RENDER_EUV_UI: &str = "render_euv_ui";

/// Tool name inspecting live state, scroll positions, and recent event snapshots of mounted dynamic `LiveEuvApp` components.
pub const TOOL_GET_DYNAMIC_UI_STATE: &str = "get_dynamic_ui_state";

/// Tool name querying recent user interaction events (clicks, clicked items/labels, scroll offsets, inputs, emitted events) from dynamic UI components.
pub const TOOL_GET_DYNAMIC_UI_EVENTS: &str = "get_dynamic_ui_events";

/// Tool name executing a sandboxed complex `DynamicLogicOp` runtime pipeline (loops, filter/map/sort, expressions, handlers) against a dynamic app or ad-hoc state.
pub const TOOL_RUN_DYNAMIC_LOGIC: &str = "run_dynamic_logic";

/// Relative Codex configuration path under user home for optional 1-click import.
pub const EXTERNAL_CODEX_CONFIG_REL: &str = ".codex/config.toml";

/// Relative OpenCode JSON configuration path under user home for optional 1-click import.
pub const EXTERNAL_OPENCODE_CONFIG_REL: &str = ".config/opencode/opencode.json";

/// Relative Cline providers configuration path under user home for optional 1-click import.
pub const EXTERNAL_CLINE_CONFIG_REL: &str = ".cline/data/settings/providers.json";

/// Error returned on WebAssembly where blocking native HTTP client is unavailable.
pub const ERR_WASM_LLM_UNSUPPORTED: &str =
    "direct native HTTP LLM client requires native host runtime";

/// Error returned when the user has not configured any custom model profile yet.
pub const ERR_NO_ACTIVE_MODEL_PROFILE: &str = "no custom model profile configured; open Models to add a provider, base URL, API key, and model ID";

/// Heading introducing discovered external Tier 0 metadata when external skills exist.
pub const PROG_TIER0_CONTEXT_HEADING: &str =
    "Discovered external Tier 0 metadata (call load_skill to load full body on demand):";

/// Tool schema description for `list_directory`.
pub const TOOL_DESC_LIST_DIRECTORY: &str =
    "List files and directories inside the active workspace.";

/// Tool schema description for `read_file`.
pub const TOOL_DESC_READ_FILE: &str = "Read a workspace source code file for inspection.";

/// Tool schema description for `write_file`.
pub const TOOL_DESC_WRITE_FILE: &str =
    "Write or update a workspace source file atomically under active permission policy.";

/// Tool schema description for `edit_file`.
pub const TOOL_DESC_EDIT_FILE: &str = "Apply an exact search-and-replace edit to an existing workspace file under active permission policy. Prefer this over write_file for targeted changes.";

/// Tool schema description for `search_files`.
pub const TOOL_DESC_SEARCH_FILES: &str = "Search text strictly inside the active workspace root with bounded depth, file, and time budgets. Narrow with optional path/glob filters; never invoke for general knowledge or non-local topics.";

/// Tool schema description for `run_command`.
pub const TOOL_DESC_RUN_COMMAND: &str = "Execute a shell command inside the workspace respecting Permission/YOLO policy. NEVER use OS crontab, launchctl, or at for scheduled tasks; ALWAYS use client_schedule_create instead.";

/// Tool schema description for `git_clone`.
pub const TOOL_DESC_GIT_CLONE: &str = "Clone a Git repository into the active workspace.";

/// Tool schema description for `load_skill`.
pub const TOOL_DESC_LOAD_SKILL: &str =
    "Load a discovered Tier 0 external skill body into Tier 1 on demand.";

/// Tool schema description for `todo_write`.
pub const TOOL_DESC_TODO_WRITE: &str = "Replace the session checklist with a flat list of `{ content, status }` items (`pending`, `in_progress`, `completed`). Always co-batch in the SAME turn alongside real read/search/edit/command calls rather than spending a standalone turn solely on `todo_write`.";

/// Tool schema description for `spawn_subagent`.
pub const TOOL_DESC_SPAWN_SUBAGENT: &str = "Run an isolated subagent with a fresh context window ONLY for genuinely multi-domain parallel work or massive exploratory research that would overflow main context. NEVER use for simple questions, single-file reads/edits, quick searches, or 1-3 step tasks; execute those directly in the main turn.";

/// Tool schema description for `fork_subagent`.
pub const TOOL_DESC_FORK_SUBAGENT: &str = "Run an isolated subagent inheriting the parent's completed history prefix ONLY for genuinely multi-domain parallel work or massive exploratory research requiring prior context. NEVER use for simple questions, single-file reads/edits, quick searches, or 1-3 step tasks; execute those directly in the main turn.";

/// Tool schema description for `subagent_report`.
pub const TOOL_DESC_SUBAGENT_REPORT: &str = "Submit a structured concise report (`status`, `summary`, optional `artifacts`) from a subagent back to its parent session.";

/// Parameter description for `todo_write.todos`.
pub const PARAM_DESC_TODO_LIST: &str = "Full replacement array of `{ content: string, status: \"pending\"|\"in_progress\"|\"completed\" }` items.";

/// Parameter description for `spawn_subagent` / `fork_subagent` `task`.
pub const PARAM_DESC_SUBAGENT_TASK: &str = "Clear self-contained task brief for the subagent.";

/// Parameter description for optional `max_rounds` cap on subagent calls.
pub const PARAM_DESC_SUBAGENT_MAX_ROUNDS: &str =
    "Optional maximum tool rounds for the subagent (1..12, default 8).";

/// Parameter description for `subagent_report.status`.
pub const PARAM_DESC_SUBAGENT_STATUS: &str =
    "Report outcome status: `completed`, `blocked`, or `failed`.";

/// Parameter description for `subagent_report.summary`.
pub const PARAM_DESC_SUBAGENT_SUMMARY: &str =
    "Concise distilled findings to return to the parent context.";

/// Parameter description for `subagent_report.artifacts`.
pub const PARAM_DESC_SUBAGENT_ARTIFACTS: &str =
    "Optional list of file paths or artifact identifiers produced.";

/// JSON key `task`.
pub const JKEY_TASK: &str = "task";

/// JSON key `max_rounds`.
pub const JKEY_MAX_ROUNDS: &str = "max_rounds";

/// Default maximum tool rounds executed by a spawned or forked harness subagent.
pub const HARNESS_SUBAGENT_DEFAULT_ROUNDS: usize = 8;

/// Hard upper cap on tool rounds executed by a spawned or forked harness subagent.
pub const HARNESS_SUBAGENT_MAX_ROUNDS: usize = 12;

/// Tool parameter description for optional directory path.
pub const PARAM_DESC_DIR_PATH: &str = "Workspace-relative path (empty for root).";

/// Tool parameter description for directory listing max depth.
pub const PARAM_DESC_MAX_DEPTH: &str = "Maximum directory depth (default 3).";

/// Tool parameter description for workspace-relative file path.
pub const PARAM_DESC_FILE_PATH: &str = "Workspace-relative file path.";

/// Tool parameter description for full updated file content.
pub const PARAM_DESC_FILE_CONTENT: &str = "Full updated file content.";

/// Tool parameter description for text search query.
pub const PARAM_DESC_SEARCH_QUERY: &str = "Text pattern to locate across files.";

/// Tool parameter description for shell command string.
pub const PARAM_DESC_SHELL_COMMAND: &str = "Shell command line to run.";

/// Tool parameter description for Git repository URL.
pub const PARAM_DESC_GIT_URL: &str = "Git repository URL or local path.";

/// Tool parameter description for optional clone target directory.
pub const PARAM_DESC_TARGET_DIR: &str = "Optional destination directory name.";

/// Tool parameter description for discovered external skill ID.
pub const PARAM_DESC_SKILL_ID: &str = "Discovered external skill identifier.";

/// JSON key `model`.
pub const JKEY_MODEL: &str = "model";

/// JSON key `models`.
pub const JKEY_MODELS: &str = "models";

/// JSON key `base_url`.
pub const JKEY_BASE_URL: &str = "base_url";

/// JSON key `baseURL`.
pub const JKEY_BASE_URL_UPPER: &str = "baseURL";

/// JSON key `baseUrl`.
pub const JKEY_BASE_URL_CAMEL: &str = "baseUrl";

/// JSON key `name`.
pub const JKEY_NAME: &str = "name";

/// JSON key `env_key`.
pub const JKEY_ENV_KEY: &str = "env_key";

/// JSON key `api_key`.
pub const JKEY_API_KEY: &str = "api_key";

/// JSON key `apiKey`.
pub const JKEY_API_KEY_CAMEL: &str = "apiKey";

/// JSON key `wire_api`.
pub const JKEY_WIRE_API: &str = "wire_api";

/// JSON key `provider`.
pub const JKEY_PROVIDER: &str = "provider";

/// JSON key `providers`.
pub const JKEY_PROVIDERS: &str = "providers";

/// JSON key `options`.
pub const JKEY_OPTIONS: &str = "options";

/// JSON key `npm`.
pub const JKEY_NPM: &str = "npm";

/// JSON key `modelId`.
pub const JKEY_MODEL_ID: &str = "modelId";

/// JSON key `type`.
pub const JKEY_TYPE: &str = "type";

/// JSON key `function`.
pub const JKEY_FUNCTION: &str = "function";

/// JSON key `description`.
pub const JKEY_DESCRIPTION: &str = "description";

/// JSON key `parameters`.
pub const JKEY_PARAMETERS: &str = "parameters";

/// JSON key `properties`.
pub const JKEY_PROPERTIES: &str = "properties";

/// JSON key `required`.
pub const JKEY_REQUIRED: &str = "required";

/// JSON key `path`.
pub const JKEY_PATH: &str = "path";

/// JSON key `max_depth`.
pub const JKEY_MAX_DEPTH: &str = "max_depth";

/// JSON key `content`.
pub const JKEY_CONTENT: &str = "content";

/// JSON key `query`.
pub const JKEY_QUERY: &str = "query";

/// JSON key `command`.
pub const JKEY_COMMAND: &str = "command";

/// JSON key `url`.
pub const JKEY_URL: &str = "url";

/// JSON key `target_dir`.
pub const JKEY_TARGET_DIR: &str = "target_dir";

/// JSON key `skill_id`.
pub const JKEY_SKILL_ID: &str = "skill_id";

/// JSON key `matches`.
pub const JKEY_MATCHES: &str = "matches";

/// JSON key `data`.
pub const JKEY_DATA: &str = "data";

/// JSON key `id`.
pub const JKEY_ID: &str = "id";

/// JSON key `tool_calls`.
pub const JKEY_TOOL_CALLS: &str = "tool_calls";

/// JSON key `tool_call_id`.
pub const JKEY_TOOL_CALL_ID: &str = "tool_call_id";

/// JSON key `arguments`.
pub const JKEY_ARGUMENTS: &str = "arguments";

/// JSON key `output_text`.
pub const JKEY_OUTPUT_TEXT: &str = "output_text";

/// JSON key `output`.
pub const JKEY_OUTPUT: &str = "output";

/// JSON key `text`.
pub const JKEY_TEXT: &str = "text";

/// JSON key `call_id`.
pub const JKEY_CALL_ID: &str = "call_id";

/// JSON key `input`.
pub const JKEY_INPUT: &str = "input";

/// JSON key `functionCall`.
pub const JKEY_FUNCTION_CALL: &str = "functionCall";

/// JSON key `functionResponse`.
pub const JKEY_FUNCTION_RESPONSE: &str = "functionResponse";

/// JSON key `args`.
pub const JKEY_ARGS: &str = "args";

/// JSON key `role`.
pub const JKEY_ROLE: &str = "role";

/// JSON key `messages`.
pub const JKEY_MESSAGES: &str = "messages";

/// JSON key `max_tokens`.
pub const JKEY_MAX_TOKENS: &str = "max_tokens";

/// JSON key `max_completion_tokens`.
pub const JKEY_MAX_COMPLETION_TOKENS: &str = "max_completion_tokens";

/// JSON key `max_output_tokens`.
pub const JKEY_MAX_OUTPUT_TOKENS: &str = "max_output_tokens";

/// Maximum sequential HTTP 400/422 compatibility fallback mutations per provider step (`prompt_cache_key` + `max_tokens` rewrite).
pub const LLM_COMPAT_MAX_MUTATIONS: usize = 2;

/// JSON key `request_params`.
pub const JKEY_REQUEST_PARAMS: &str = "request_params";

/// JSON key `custom_headers`.
pub const JKEY_CUSTOM_HEADERS: &str = "custom_headers";

/// JSON key `tools`.
pub const JKEY_TOOLS: &str = "tools";

/// JSON key `instructions`.
pub const JKEY_INSTRUCTIONS: &str = "instructions";

/// JSON key `system`.
pub const JKEY_SYSTEM: &str = "system";

/// JSON key `tool_use_id`.
pub const JKEY_TOOL_USE_ID: &str = "tool_use_id";

/// JSON key `input_schema`.
pub const JKEY_INPUT_SCHEMA: &str = "input_schema";

/// JSON key `contents`.
pub const JKEY_CONTENTS: &str = "contents";

/// JSON key `parts`.
pub const JKEY_PARTS: &str = "parts";

/// JSON key `response`.
pub const JKEY_RESPONSE: &str = "response";

/// JSON key `functionDeclarations`.
pub const JKEY_FUNCTION_DECLARATIONS: &str = "functionDeclarations";

/// JSON key `systemInstruction`.
pub const JKEY_SYSTEM_INSTRUCTION: &str = "systemInstruction";

/// JSON literal `function`.
pub const JVAL_FUNCTION: &str = "function";

/// JSON literal `object`.
pub const JVAL_OBJECT: &str = "object";

/// JSON literal `string`.
pub const JVAL_STRING: &str = "string";

/// JSON literal `integer`.
pub const JVAL_INTEGER: &str = "integer";

/// JSON literal `message`.
pub const JVAL_MESSAGE: &str = "message";

/// JSON literal `function_call`.
pub const JVAL_FUNCTION_CALL: &str = "function_call";

/// JSON literal `function_call_output`.
pub const JVAL_FUNCTION_CALL_OUTPUT: &str = "function_call_output";

/// JSON literal `text`.
pub const JVAL_TEXT: &str = "text";

/// JSON literal `tool_use`.
pub const JVAL_TOOL_USE: &str = "tool_use";

/// JSON literal `tool_result`.
pub const JVAL_TOOL_RESULT: &str = "tool_result";

/// JSON literal `system`.
pub const JVAL_SYSTEM: &str = "system";

/// JSON literal `user`.
pub const JVAL_USER: &str = "user";

/// JSON literal `assistant`.
pub const JVAL_ASSISTANT: &str = "assistant";

/// JSON literal `tool`.
pub const JVAL_TOOL: &str = "tool";

/// JSON literal `model`.
pub const JVAL_MODEL: &str = "model";

/// JSON pointer `/usage/prompt_tokens`.
pub const JPTR_USAGE_PROMPT_TOKENS: &str = "/usage/prompt_tokens";

/// JSON pointer `/usage/completion_tokens`.
pub const JPTR_USAGE_COMPLETION_TOKENS: &str = "/usage/completion_tokens";

/// JSON pointer `/choices/0/message`.
pub const JPTR_CHOICES_0_MESSAGE: &str = "/choices/0/message";

/// JSON pointer `/function/name`.
pub const JPTR_FUNCTION_NAME: &str = "/function/name";

/// JSON pointer `/function/arguments`.
pub const JPTR_FUNCTION_ARGUMENTS: &str = "/function/arguments";

/// JSON pointer `/usage/input_tokens`.
pub const JPTR_USAGE_INPUT_TOKENS: &str = "/usage/input_tokens";

/// JSON pointer `/usage/output_tokens`.
pub const JPTR_USAGE_OUTPUT_TOKENS: &str = "/usage/output_tokens";

/// JSON pointer `/usageMetadata/promptTokenCount`.
pub const JPTR_GEMINI_PROMPT_TOKENS: &str = "/usageMetadata/promptTokenCount";

/// JSON pointer `/usageMetadata/candidatesTokenCount`.
pub const JPTR_GEMINI_CANDIDATE_TOKENS: &str = "/usageMetadata/candidatesTokenCount";

/// JSON pointer `/candidates/0/content/parts`.
pub const JPTR_GEMINI_CANDIDATES_0_PARTS: &str = "/candidates/0/content/parts";

/// JSON key `verdict`.
pub const JKEY_VERDICT: &str = "verdict";

/// JSON key `exit_code`.
pub const JKEY_EXIT_CODE: &str = "exit_code";

/// JSON key `duration_ms`.
pub const JKEY_DURATION_MS: &str = "duration_ms";

/// JSON key `cwd`.
pub const JKEY_CWD: &str = "cwd";

/// JSON key `stdout`.
pub const JKEY_STDOUT: &str = "stdout";

/// JSON key `stderr`.
pub const JKEY_STDERR: &str = "stderr";

/// JSON key `rel_path`.
pub const JKEY_REL_PATH: &str = "rel_path";

/// JSON key `bytes_written`.
pub const JKEY_BYTES_WRITTEN: &str = "bytes_written";

/// JSON key `diff`.
pub const JKEY_DIFF: &str = "diff";

/// JSON key `added_lines`.
pub const JKEY_ADDED_LINES: &str = "added_lines";

/// JSON key `removed_lines`.
pub const JKEY_REMOVED_LINES: &str = "removed_lines";

/// JSON key `approved`.
pub const JKEY_APPROVED: &str = "approved";

/// JSON key `reason`.
pub const JKEY_REASON: &str = "reason";

/// JSON key `code`.
pub const JKEY_CODE: &str = "code";

/// JSON key `message`.
pub const JKEY_MESSAGE: &str = "message";

/// JSON key `stream`.
pub const JKEY_STREAM: &str = "stream";

/// JSON key `stream_options`.
pub const JKEY_STREAM_OPTIONS: &str = "stream_options";

/// JSON key `include_usage`.
pub const JKEY_INCLUDE_USAGE: &str = "include_usage";

/// JSON literal `allow`.
pub const JVAL_ALLOW: &str = "allow";

/// JSON literal `require_approval`.
pub const JVAL_REQUIRE_APPROVAL: &str = "require_approval";

/// JSON literal `deny`.
pub const JVAL_DENY: &str = "deny";

/// JSON literal `error`.
pub const JVAL_ERROR: &str = "error";

/// Structured denial rationale returned to the model when a user explicitly rejects a permission gate.
pub const MSG_TOOL_APPROVAL_DENIED: &str = "User explicitly denied permission for this operation. Do not retry this action without user consent.";

/// MIME type prefix identifying Server-Sent Events responses.
pub const MIME_EVENT_STREAM: &str = "text/event-stream";

/// SSE data line prefix.
pub const SSE_DATA_PREFIX: &str = "data:";

/// SSE event line prefix.
pub const SSE_EVENT_PREFIX: &str = "event:";

/// SSE stream sentinel payload marking completion.
pub const SSE_DONE_SENTINEL: &str = "[DONE]";

/// JSON key `index` in streaming delta payloads.
pub const JKEY_INDEX: &str = "index";

/// JSON key `delta` in streaming delta payloads.
pub const JKEY_DELTA: &str = "delta";

/// JSON key `content_block` in Anthropic streaming events.
pub const JKEY_CONTENT_BLOCK: &str = "content_block";

/// JSON key `partial_json` in Anthropic tool input streaming events.
pub const JKEY_PARTIAL_JSON: &str = "partial_json";

/// JSON pointer `/choices/0/delta` for OpenAI Chat SSE deltas.
pub const JPTR_CHOICES_0_DELTA: &str = "/choices/0/delta";

/// JSON pointer `/message/usage/input_tokens` for Anthropic `message_start` events.
pub const JPTR_ANTHROPIC_MSG_INPUT_TOKENS: &str = "/message/usage/input_tokens";

/// OpenAI Responses SSE event type for incremental output text.
pub const SSE_EV_RESPONSE_TEXT_DELTA: &str = "response.output_text.delta";

/// OpenAI Responses SSE event type for final response completion.
pub const SSE_EV_RESPONSE_COMPLETED: &str = "response.completed";

/// Anthropic SSE event type for message start.
pub const SSE_EV_MESSAGE_START: &str = "message_start";

/// Anthropic SSE event type for message usage delta.
pub const SSE_EV_MESSAGE_DELTA: &str = "message_delta";

/// Anthropic SSE event type for content block start.
pub const SSE_EV_CONTENT_BLOCK_START: &str = "content_block_start";

/// Anthropic SSE event type for content block delta.
pub const SSE_EV_CONTENT_BLOCK_DELTA: &str = "content_block_delta";

/// Anthropic SSE delta type for text chunks.
pub const SSE_DELTA_TEXT: &str = "text_delta";

/// Anthropic SSE delta type for partial tool input JSON chunks.
pub const SSE_DELTA_INPUT_JSON: &str = "input_json_delta";

/// Maximum characters preserved in a single tool result returned to the LLM (head 60% + tail 40%).
pub const MAX_TOOL_OUTPUT_CHARS: usize = 12_000;

/// Minimum repeated identical tool failure count triggering doom-loop corrective guidance.
pub const DOOM_LOOP_ERROR_THRESHOLD: usize = 2;

/// Maximum automatic retry attempts for transient upstream HTTP 429/5xx or transport drop errors.
pub const MAX_PROVIDER_TRANSIENT_RETRIES: usize = 2;

/// Backoff delays in milliseconds between transient provider retry attempts.
pub const PROVIDER_RETRY_BACKOFF_MS: [u64; 2] = [400, 1_000];

/// Sleep granularity in milliseconds when checking cancellation during retry backoff.
pub const PROVIDER_RETRY_CANCEL_POLL_MS: u64 = 50;

/// Opening tag recognized for inline text-embedded tool calls emitted by open-weight models.
pub const INLINE_TOOL_CALL_OPEN: &str = "<tool_call>";

/// Closing tag recognized for inline text-embedded tool calls emitted by open-weight models.
pub const INLINE_TOOL_CALL_CLOSE: &str = "</tool_call>";

/// JSON schema type literal `boolean`.
pub const JVAL_BOOLEAN: &str = "boolean";

/// JSON schema type literal `number`.
pub const JVAL_NUMBER: &str = "number";

/// JSON key `ok`.
pub const JKEY_OK: &str = "ok";

/// JSON key `result`.
pub const JKEY_RESULT: &str = "result";

/// JSON key `error`.
pub const JKEY_ERROR: &str = "error";

/// JSON key `hint`.
pub const JKEY_HINT: &str = "hint";

/// JSON key `loop_guard_hint`.
pub const JKEY_LOOP_GUARD_HINT: &str = "loop_guard_hint";

/// JSON key `tool`.
pub const JKEY_TOOL: &str = "tool";

/// JSON key `status`.
pub const JKEY_STATUS: &str = "status";

/// JSON key `approval_id`.
pub const JKEY_APPROVAL_ID: &str = "approval_id";

/// JSON key `old_text`.
pub const JKEY_OLD_TEXT: &str = "old_text";

/// JSON key `new_text`.
pub const JKEY_NEW_TEXT: &str = "new_text";

/// JSON key `replace_all`.
pub const JKEY_REPLACE_ALL: &str = "replace_all";

/// JSON key `replacements`.
pub const JKEY_REPLACEMENTS: &str = "replacements";

/// JSON key `thread_id`.
pub const JKEY_THREAD_ID: &str = "thread_id";

/// JSON key `last_n`.
pub const JKEY_LAST_N: &str = "last_n";

/// JSON key `handoff_message`.
pub const JKEY_HANDOFF_MESSAGE: &str = "handoff_message";

/// JSON key `switch_view`.
pub const JKEY_SWITCH_VIEW: &str = "switch_view";

/// JSON key `title`.
pub const JKEY_TITLE: &str = "title";

/// JSON key `initial_message`.
pub const JKEY_INITIAL_MESSAGE: &str = "initial_message";

/// JSON key `task_id`.
pub const JKEY_TASK_ID: &str = "task_id";

/// JSON key `prompt`.
pub const JKEY_PROMPT: &str = "prompt";

/// JSON key `interval_secs`.
pub const JKEY_INTERVAL_SECS: &str = "interval_secs";

/// JSON key `enabled`.
pub const JKEY_ENABLED: &str = "enabled";

/// JSON key `scheme`.
pub const JKEY_SCHEME: &str = "scheme";

/// JSON key `mode`.
pub const JKEY_MODE: &str = "mode";

/// JSON key `density`.
pub const JKEY_DENSITY: &str = "density";

/// JSON key `corner_radius`.
pub const JKEY_CORNER_RADIUS: &str = "corner_radius";

/// JSON key `font_scale`.
pub const JKEY_FONT_SCALE: &str = "font_scale";

/// JSON key `reading_lane_width`.
pub const JKEY_READING_LANE_WIDTH: &str = "reading_lane_width";

/// JSON key `sidebar_width_px`.
pub const JKEY_SIDEBAR_WIDTH_PX: &str = "sidebar_width_px";

/// JSON key `auto_compact_enabled`.
pub const JKEY_AUTO_COMPACT_ENABLED: &str = "auto_compact_enabled";

/// JSON key `auto_compact_threshold_pct`.
pub const JKEY_AUTO_COMPACT_THRESHOLD_PCT: &str = "auto_compact_threshold_pct";

/// JSON key `auto_compact_keep_ratio_pct`.
pub const JKEY_AUTO_COMPACT_KEEP_RATIO_PCT: &str = "auto_compact_keep_ratio_pct";

/// JSON key `max_tool_calls`.
pub const JKEY_MAX_TOOL_CALLS: &str = "max_tool_calls";

/// JSON key `custom_system_persona`.
pub const JKEY_CUSTOM_SYSTEM_PERSONA: &str = "custom_system_persona";

/// JSON key `view_id`.
pub const JKEY_VIEW_ID: &str = "view_id";

/// JSON key `pane`.
pub const JKEY_PANE: &str = "pane";

/// JSON key `open`.
pub const JKEY_OPEN: &str = "open";

/// JSON key `plugin_id`.
pub const JKEY_PLUGIN_ID: &str = "plugin_id";

/// JSON key `manifest_json`.
pub const JKEY_MANIFEST_JSON: &str = "manifest_json";

/// JSON key `profile_id`.
pub const JKEY_PROFILE_ID: &str = "profile_id";

/// JSON key `keep_ratio_pct`.
pub const JKEY_KEEP_RATIO_PCT: &str = "keep_ratio_pct";

/// JSON key `active_tts_model_id`.
pub const JKEY_ACTIVE_TTS_MODEL_ID: &str = "active_tts_model_id";

/// JSON key `active_stt_model_id`.
pub const JKEY_ACTIVE_STT_MODEL_ID: &str = "active_stt_model_id";

/// JSON key `tts_rate`.
pub const JKEY_TTS_RATE: &str = "tts_rate";

/// JSON key `stt_language`.
pub const JKEY_STT_LANGUAGE: &str = "stt_language";

/// JSON key `auto_speak_replies`.
pub const JKEY_AUTO_SPEAK_REPLIES: &str = "auto_speak_replies";

/// JSON key `auto_submit_dictation`.
pub const JKEY_AUTO_SUBMIT_DICTATION: &str = "auto_submit_dictation";

/// Parameter description for `edit_file.old_text`.
pub const PARAM_DESC_OLD_TEXT: &str =
    "Exact literal substring currently present in the target file.";

/// Parameter description for `edit_file.new_text`.
pub const PARAM_DESC_NEW_TEXT: &str = "Replacement substring written in place of old_text.";

/// Parameter description for `edit_file.replace_all`.
pub const PARAM_DESC_REPLACE_ALL: &str = "When true, replace every occurrence of old_text instead of requiring a unique match (default false).";

/// Tool description for `client_list_threads`.
pub const TOOL_DESC_CLIENT_LIST_THREADS: &str = "List all local conversation threads with id, title, updated_at, message_count, and active flag.";

/// Tool description for `client_read_thread`.
pub const TOOL_DESC_CLIENT_READ_THREAD: &str =
    "Read recent messages from another conversation thread by thread_id.";

/// Tool description for `client_takeover_thread`.
pub const TOOL_DESC_CLIENT_TAKEOVER_THREAD: &str = "Switch to and take over another conversation thread, optionally posting a handoff message and focusing the chat view.";

/// Tool description for `client_create_thread`.
pub const TOOL_DESC_CLIENT_CREATE_THREAD: &str = "Create a new conversation thread with an optional title, initial message, and execution target (local or remote:<pc_id>).";

/// Tool description for `client_schedule_list`.
pub const TOOL_DESC_CLIENT_SCHEDULE_LIST: &str = "List all recurring scheduled tasks managed internally by euv-agent in ~/.euv-agent/config.json.";

/// Tool description for `client_schedule_create`.
pub const TOOL_DESC_CLIENT_SCHEDULE_CREATE: &str = "Creates a recurring task managed internally by euv-agent in ~/.euv-agent/config.json. ALWAYS use this tool for scheduled tasks instead of OS crontab, launchctl, or at.";

/// Tool description for `client_schedule_update`.
pub const TOOL_DESC_CLIENT_SCHEDULE_UPDATE: &str =
    "Update name, prompt, interval_secs, or enabled status of an agent-managed scheduled task.";

/// Tool description for `client_schedule_delete`.
pub const TOOL_DESC_CLIENT_SCHEDULE_DELETE: &str =
    "Delete an agent-managed scheduled task from ~/.euv-agent/config.json by task_id.";

/// Tool description for `client_schedule_run_now`.
pub const TOOL_DESC_CLIENT_SCHEDULE_RUN_NOW: &str =
    "Immediately trigger an agent-managed scheduled task by task_id.";

/// Tool description for `client_set_theme`.
pub const TOOL_DESC_CLIENT_SET_THEME: &str = "Switch the client design scheme (any of the 17 DesignSchemes) and/or theme mode (light, dark, or toggle).";

/// Tool description for `client_update_preferences`.
pub const TOOL_DESC_CLIENT_UPDATE_PREFERENCES: &str = "Update persisted UI density, corner radius, font scale, reading lane width, sidebar width, pane defaults, reduced motion, send dispatch mode, auto-compaction settings, workspace root allowlist, OS sandbox isolation, hot-update endpoint, or custom system persona.";

/// Tool description for `client_switch_view`.
pub const TOOL_DESC_CLIENT_SWITCH_VIEW: &str = "Switch the active center workbench view (core.chat, builtin.schedules, view.memory, view.deepsearch, view.replay, view.voice, builtin.skills, builtin.terminal, builtin.swarm, core.plugins).";

/// Tool description for `client_open_file`.
pub const TOOL_DESC_CLIENT_OPEN_FILE: &str =
    "Open a workspace file in the right Code Explorer pane in preview or diff mode.";

/// Tool description for `client_toggle_pane`.
pub const TOOL_DESC_CLIENT_TOGGLE_PANE: &str =
    "Open or collapse the left sidebar or right Code Explorer pane.";

/// Tool description for `client_list_plugins`.
pub const TOOL_DESC_CLIENT_LIST_PLUGINS: &str =
    "List all registered client plugins with id, title, category, lock status, and enabled state.";

/// Tool description for `client_toggle_plugin`.
pub const TOOL_DESC_CLIENT_TOGGLE_PLUGIN: &str =
    "Enable or disable an optional client plugin by plugin_id.";

/// Tool description for `client_import_plugin_json`.
pub const TOOL_DESC_CLIENT_IMPORT_PLUGIN_JSON: &str =
    "Import an external declarative plugin.json manifest into the client plugin registry.";

/// Tool description for `client_list_models`.
pub const TOOL_DESC_CLIENT_LIST_MODELS: &str =
    "List all configured LLM provider profiles and identify the currently active profile_id.";

/// Tool description for `client_select_model`.
pub const TOOL_DESC_CLIENT_SELECT_MODEL: &str =
    "Switch the active LLM model profile by profile_id.";

/// Tool description for `client_set_permission_mode`.
pub const TOOL_DESC_CLIENT_SET_PERMISSION_MODE: &str =
    "Switch the active execution permission mode (ask, auto, yolo, plan, or accept-edits).";

/// Tool description for `client_compact_context`.
pub const TOOL_DESC_CLIENT_COMPACT_CONTEXT: &str = "Compact the active conversation context window while preserving the specified percentage (10..=80) of the context window verbatim.";

/// Tool description for `client_voice_speak`.
pub const TOOL_DESC_CLIENT_VOICE_SPEAK: &str =
    "Speak text aloud using the client TTS voice engine.";

/// Tool description for `client_voice_stop`.
pub const TOOL_DESC_CLIENT_VOICE_STOP: &str =
    "Stop any currently playing client TTS audio immediately.";

/// Tool description for `client_voice_config`.
pub const TOOL_DESC_CLIENT_VOICE_CONFIG: &str = "Update client TTS/STT model selection, playback rate, language, auto-speak, or auto-submit dictation preferences.";

/// Tool description for `client_set_locale`.
pub const TOOL_DESC_CLIENT_SET_LOCALE: &str = "Switch the live client UI language across auto, en, zh-CN, zh-TW, ja, ko, es, fr, de, pt, ru, and ar.";

/// Tool description for `client_export_thread`.
pub const TOOL_DESC_CLIENT_EXPORT_THREAD: &str = "Export the privacy-redacted full active conversation transcript as Markdown (md) or JSON (json).";

/// Tool description for `client_get_snapshot`.
pub const TOOL_DESC_CLIENT_GET_SNAPSHOT: &str = "Read a complete snapshot of all user-visible client settings, theme, preferences, models, voice config, long-term memory, plugins, MCP servers, skills, schedules, paired PCs, threads, analytics, swarm state, task charter, and recent logs.";

/// Tool description for `client_memory_remember`.
pub const TOOL_DESC_CLIENT_MEMORY_REMEMBER: &str = "Persist a durable long-term memory entry (fact, preference, decision, or playbook) directly from conversation and refresh the live Memory view.";

/// Tool description for `client_memory_recall`.
pub const TOOL_DESC_CLIENT_MEMORY_RECALL: &str = "Search or list all persisted long-term memory entries (omit or pass empty query to list every entry).";

/// Tool description for `client_memory_forget`.
pub const TOOL_DESC_CLIENT_MEMORY_FORGET: &str =
    "Delete a persisted long-term memory entry by id (or pass `all` to clear all entries).";

/// Tool description for `client_upsert_model`.
pub const TOOL_DESC_CLIENT_UPSERT_MODEL: &str =
    "Create or update a configured LLM provider profile and optionally activate it immediately.";

/// Tool description for `client_delete_model`.
pub const TOOL_DESC_CLIENT_DELETE_MODEL: &str =
    "Delete a configured LLM model profile by profile_id.";

/// Tool description for `client_rename_thread`.
pub const TOOL_DESC_CLIENT_RENAME_THREAD: &str =
    "Rename an existing conversation thread by thread_id.";

/// Tool description for `client_delete_thread`.
pub const TOOL_DESC_CLIENT_DELETE_THREAD: &str =
    "Delete an existing conversation thread by thread_id.";

/// Tool description for `client_set_workspace`.
pub const TOOL_DESC_CLIENT_SET_WORKSPACE: &str = "Switch the active workspace root directory path.";

/// Tool description for `client_set_chat_mode`.
pub const TOOL_DESC_CLIENT_SET_CHAT_MODE: &str = "Switch the active thread execution mode (standard, swarm, goal, loop, or plan) with an optional objective.";

/// Tool description for `client_update_charter`.
pub const TOOL_DESC_CLIENT_UPDATE_CHARTER: &str =
    "Update the active task charter goal, constraints, or acceptance criteria.";

/// Tool description for `client_voice_call`.
pub const TOOL_DESC_CLIENT_VOICE_CALL: &str = "Control live real-time voice calls, voice model downloads/removals, and live camera/screen share: status, start, end, toggle_mute, toggle_speaker, minimize, restore, set_audio_route, set_endpointing, interrupt, flush_utterance, install_model, delete_model, toggle_camera, or toggle_screen_share.";

/// Tool description for `client_update`.
pub const TOOL_DESC_CLIENT_UPDATE: &str = "Control application updates and hot-swap WASM versions: status, check, download (wasm/installer), cancel, install, rollback, restore_builtin, or set_auto_install.";

/// Tool description for `client_sandbox`.
pub const TOOL_DESC_CLIENT_SANDBOX: &str = "Inspect or configure the local execution sandbox: status, set_mode, add/remove read/write/denied paths, set_network, or clear_audit.";

/// Tool description for `client_peer_a2a`.
pub const TOOL_DESC_CLIENT_PEER_A2A: &str = "Control PC-mobile Peer Host, paired remote PCs, and A2A networking: status, start_peer_host, stop_peer_host, disconnect_peer, probe_peer, pair_uri, remove_peer, start_a2a_server, stop_a2a_server, add_a2a_peer, remove_a2a_peer, or refresh_a2a_peers.";

/// Tool description for `client_signal_mesh`.
pub const TOOL_DESC_CLIENT_SIGNAL_MESH: &str = "Control distributed multi-agent signaling pairing and network topology (1:1 direct, 1:N hub_spoke, N:M mesh, hybrid) over devhub.vip: status, health, create, join, topology, create_invite, relay, kick, leave, close, or set_server.";

/// Tool description for `client_session_control`.
pub const TOOL_DESC_CLIENT_SESSION_CONTROL: &str = "Control active session runs, retries, attachments, logs, and sub-agent concurrency: status, cancel_turn, retry, regenerate, attach_file, clear_logs, list_subagents, or set_max_subagents.";

/// Tool description for `client_extensions`.
pub const TOOL_DESC_CLIENT_EXTENSIONS: &str = "Control progressive skills, managed .agents skills, MCP servers, sidebar plugin pinning, and plugins: list_skills, load_skill, unload_skill, install_skill, uninstall_skill, list_mcp, probe_mcp, probe_all_mcp, refresh_plugins, pin_sidebar, unpin_sidebar, or uninstall_plugin.";

/// Tool description for `client_ui`.
pub const TOOL_DESC_CLIENT_UI: &str = "Control client UI modals, overlays, drawers, and Settings tabs: status, open_settings, close_settings, open_overlay, close_overlay, toggle_overlay, or pop_overlay.";

/// Tool description for `client_snapshot`.
pub const TOOL_DESC_CLIENT_SNAPSHOT: &str = "Manage point-in-time conversation snapshots for the active thread: create, list, restore, or delete.";

/// Tool description for `client_models_admin`.
pub const TOOL_DESC_CLIENT_MODELS_ADMIN: &str = "Run upstream LLM provider catalog discovery or connectivity verification: fetch_models or test_connection.";

/// Parameter description for `client_upsert_model.request_params`.
pub const PARAM_DESC_REQUEST_PARAMS: &str = "Optional JSON object of arbitrary upstream request body parameters (replaces existing map; supports dot-paths such as reasoning.effort or generationConfig.temperature).";

/// Parameter description for `client_upsert_model.custom_headers`.
pub const PARAM_DESC_CUSTOM_HEADERS: &str = "Optional JSON object of custom HTTP request headers forwarded to the provider (replaces existing map).";

/// JSON key `op` for domain-grouped client self-control tools.
pub const JKEY_CLIENT_OP: &str = "op";

/// JSON key `audio_route` for `client_voice_call`.
pub const JKEY_AUDIO_ROUTE: &str = "audio_route";

/// JSON key `endpointing_mode` for `client_voice_call`.
pub const JKEY_ENDPOINTING_MODE: &str = "endpointing_mode";

/// JSON key `kind` for `client_update`.
pub const JKEY_UPDATE_KIND: &str = "kind";

/// JSON key `auto_install` for `client_update`.
pub const JKEY_AUTO_INSTALL: &str = "auto_install";

/// JSON key `network_policy` for `client_sandbox`.
pub const JKEY_NETWORK_POLICY: &str = "network_policy";

/// JSON key `confirmed` for `client_sandbox`.
pub const JKEY_CONFIRMED: &str = "confirmed";

/// JSON key `bind_addr` for `client_peer_a2a`.
pub const JKEY_BIND_ADDR: &str = "bind_addr";

/// JSON key `token` for `client_peer_a2a`.
pub const JKEY_TOKEN: &str = "token";

/// JSON key `peer_id` for `client_peer_a2a`.
pub const JKEY_PEER_ID: &str = "peer_id";

/// JSON key `peer_name` for `client_peer_a2a`.
pub const JKEY_PEER_NAME: &str = "peer_name";

/// JSON key `peer_url` for `client_peer_a2a`.
pub const JKEY_PEER_URL: &str = "peer_url";

/// JSON key `max_subagents` for `client_session_control`.
pub const JKEY_MAX_SUBAGENTS: &str = "max_subagents";

/// JSON key `overlay` for `client_ui`.
pub const JKEY_OVERLAY: &str = "overlay";

/// JSON key `settings_tab` for `client_ui`.
pub const JKEY_SETTINGS_TAB: &str = "settings_tab";

/// JSON key `server_url` for `client_signal_mesh`.
pub const JKEY_SIGNAL_SERVER_URL: &str = "server_url";

/// JSON key `topology_mode` for `client_signal_mesh`.
pub const JKEY_SIGNAL_TOPOLOGY_MODE: &str = "topology_mode";

/// JSON key `network_name` for `client_signal_mesh`.
pub const JKEY_SIGNAL_NETWORK_NAME: &str = "network_name";

/// JSON key `role` for `client_signal_mesh`.
pub const JKEY_SIGNAL_ROLE: &str = "role";

/// JSON key `max_nodes` for `client_signal_mesh`.
pub const JKEY_SIGNAL_MAX_NODES: &str = "max_nodes";

/// JSON key `join_code` for `client_signal_mesh`.
pub const JKEY_SIGNAL_JOIN_CODE: &str = "join_code";

/// JSON key `scope` for `client_signal_mesh`.
pub const JKEY_SIGNAL_SCOPE: &str = "scope";

/// JSON key `target_node_id` for `client_signal_mesh`.
pub const JKEY_SIGNAL_TARGET_NODE_ID: &str = "target_node_id";

/// JSON key `target_role` for `client_signal_mesh`.
pub const JKEY_SIGNAL_TARGET_ROLE: &str = "target_role";

/// JSON key `message` for `client_signal_mesh`.
pub const JKEY_SIGNAL_MESSAGE: &str = "message";

/// JSON key `category` for `client_memory_remember`.
pub const JKEY_CATEGORY: &str = "category";

/// JSON key `model_id` for `client_upsert_model`.
pub const JKEY_CLIENT_MODEL_ID: &str = "model_id";

/// JSON key `context_window` for `client_upsert_model`.
pub const JKEY_CONTEXT_WINDOW: &str = "context_window";

/// JSON key `set_active` for `client_upsert_model`.
pub const JKEY_SET_ACTIVE: &str = "set_active";

/// JSON key `objective` for `client_set_chat_mode`.
pub const JKEY_OBJECTIVE: &str = "objective";

/// JSON key `goal` for `client_update_charter`.
pub const JKEY_GOAL: &str = "goal";

/// JSON key `constraints` for `client_update_charter`.
pub const JKEY_CONSTRAINTS: &str = "constraints";

/// JSON key `acceptance_criteria` for `client_update_charter`.
pub const JKEY_ACCEPTANCE_CRITERIA: &str = "acceptance_criteria";

/// Legacy memory plugin tool alias for remembering long-term facts.
pub const TOOL_ALIAS_MEMORY_REMEMBER: &str = "memory_remember";

/// Legacy memory plugin tool alias for recalling long-term facts.
pub const TOOL_ALIAS_MEMORY_RECALL: &str = "memory_recall";

/// Legacy memory plugin tool alias for forgetting long-term facts.
pub const TOOL_ALIAS_MEMORY_FORGET: &str = "memory_forget";

/// JSON key `locale` for `client_set_locale`.
pub const JKEY_LOCALE: &str = "locale";

/// JSON key `format` for `client_export_thread`.
pub const JKEY_FORMAT: &str = "format";

/// JSON pointer `/choices/0/finish_reason` for OpenAI Chat truncation detection.
pub const JPTR_CHOICES_0_FINISH_REASON: &str = "/choices/0/finish_reason";

/// JSON key `stop_reason` in Anthropic non-streaming responses.
pub const JKEY_STOP_REASON: &str = "stop_reason";

/// JSON pointer `/delta/stop_reason` in Anthropic `message_delta` SSE events.
pub const JPTR_ANTHROPIC_DELTA_STOP_REASON: &str = "/delta/stop_reason";

/// JSON pointer `/candidates/0/finishReason` in Gemini responses.
pub const JPTR_GEMINI_CANDIDATES_0_FINISH_REASON: &str = "/candidates/0/finishReason";

/// JSON pointer `/incomplete_details/reason` in OpenAI Responses payloads.
pub const JPTR_RESPONSES_INCOMPLETE_REASON: &str = "/incomplete_details/reason";

/// JSON key `reasoning_content` emitted by DeepSeek R1 / Qwen / reasoning-capable proxies.
pub const JKEY_REASONING_CONTENT: &str = "reasoning_content";

/// JSON key `reasoning` emitted by alternate OpenAI-compatible reasoning proxies.
pub const JKEY_REASONING: &str = "reasoning";

/// OpenAI Responses SSE event type indicating an incomplete response (such as `max_output_tokens`).
pub const SSE_EV_RESPONSE_INCOMPLETE: &str = "response.incomplete";

/// OpenAI Chat `finish_reason` value indicating output hit the token limit.
pub const FINISH_REASON_LENGTH: &str = "length";

/// Anthropic `stop_reason` value indicating output hit the token limit.
pub const FINISH_REASON_MAX_TOKENS: &str = "max_tokens";

/// OpenAI Responses `incomplete_details.reason` value indicating output hit the token limit.
pub const FINISH_REASON_MAX_OUTPUT_TOKENS: &str = "max_output_tokens";

/// Gemini `finishReason` value indicating output hit the token limit.
pub const FINISH_REASON_GEMINI_MAX_TOKENS: &str = "MAX_TOKENS";

/// OpenAI Responses `status` value indicating an incomplete response.
pub const FINISH_STATUS_INCOMPLETE: &str = "incomplete";

/// JSON key embedding a step-limit wrap-up synthesis instruction inside a trailing JSON tool message.
pub const JKEY_WRAPUP_INSTRUCTION: &str = "_wrapup_instruction";

/// Final wrap-up synthesis prompt used when an agent turn reaches `MAX_AGENT_TOOL_STEPS`.
pub const MSG_STEP_LIMIT_WRAPUP_PROMPT: &str = "You have reached the maximum tool-call step budget for this turn. Do NOT call any more tools. Provide a concise, factual summary of everything completed and verified, plus any remaining steps.";

/// Auto-continuation prompt nudging the model to execute tools instead of stopping at plan narration.
pub const MSG_CONTINUE_PREMATURE_PROMPT: &str = "Continue executing immediately using your tools. Do not stop at explaining next steps—complete and verify the task now.";

/// Auto-continuation prompt nudging the model to finish after hitting `max_tokens` truncation.
pub const MSG_CONTINUE_TRUNCATED_PROMPT: &str = "Your previous response was cut off at max_tokens. Continue directly from where you stopped and complete/verify the task now.";

/// Auto-continuation prompt nudging the model when it emitted an empty response with no tool calls.
pub const MSG_CONTINUE_EMPTY_PROMPT: &str = "Your previous response was empty. Proceed immediately: invoke the necessary tools to complete and verify the user's request, or provide the completed answer.";

/// Placeholder assistant text inserted when preserving strict role alternation after an empty reply following a tool round.
pub const MSG_EMPTY_STEP_PLACEHOLDER: &str = "(continuing execution)";

/// Structured error code used when a tool call in a multi-tool batch is cancelled or skipped before execution.
pub const ERR_TOOL_CANCELLED_CODE: &str = "cancelled";

/// Structured error message used when a tool call in a multi-tool batch is cancelled or skipped before execution.
pub const MSG_TOOL_CANCELLED_BEFORE_EXEC: &str =
    "Tool call was cancelled or skipped before execution completed.";

/// Auto-continuation prompt nudging the model when it emitted only internal thinking with no tool call or final answer.
pub const MSG_CONTINUE_THINKING_ONLY_PROMPT: &str = "You completed internal reasoning without outputting a tool call or final answer. Immediately invoke the required tools or provide the complete final answer now.";

/// JSON key `thinking` in Anthropic thinking content blocks and deltas.
pub const JKEY_THINKING: &str = "thinking";

/// JSON key `signature` in Anthropic thinking content blocks and signature deltas.
pub const JKEY_SIGNATURE: &str = "signature";

/// JSON block type literal `thinking` for Anthropic extended thinking blocks.
pub const JVAL_THINKING: &str = "thinking";

/// JSON block type literal `redacted_thinking` for Anthropic opaque redacted thinking blocks.
pub const JVAL_REDACTED_THINKING: &str = "redacted_thinking";

/// Anthropic SSE delta type for incremental thinking text chunks.
pub const SSE_DELTA_THINKING: &str = "thinking_delta";

/// Anthropic SSE delta type for incremental thinking signature chunks.
pub const SSE_DELTA_SIGNATURE: &str = "signature_delta";

/// JSON pointer `/usage/cache_creation_input_tokens` for Anthropic prompt cache creation tokens.
pub const JPTR_USAGE_CACHE_CREATION_INPUT_TOKENS: &str = "/usage/cache_creation_input_tokens";

/// JSON pointer `/usage/cache_read_input_tokens` for Anthropic prompt cache read tokens.
pub const JPTR_USAGE_CACHE_READ_INPUT_TOKENS: &str = "/usage/cache_read_input_tokens";

/// JSON pointer `/message/usage/cache_creation_input_tokens` for Anthropic `message_start` SSE events.
pub const JPTR_ANTHROPIC_MSG_CACHE_CREATION_TOKENS: &str =
    "/message/usage/cache_creation_input_tokens";

/// JSON pointer `/message/usage/cache_read_input_tokens` for Anthropic `message_start` SSE events.
pub const JPTR_ANTHROPIC_MSG_CACHE_READ_TOKENS: &str = "/message/usage/cache_read_input_tokens";

/// JSON pointer `/message/usage/output_tokens` for Anthropic `message_start` SSE events.
pub const JPTR_ANTHROPIC_MSG_OUTPUT_TOKENS: &str = "/message/usage/output_tokens";

/// Opening inline reasoning tag emitted by open-weight reasoning models inside `delta.content`.
pub const THINK_TAG_OPEN: &str = "<think>";

/// Closing inline reasoning tag emitted by open-weight reasoning models inside `delta.content`.
pub const THINK_TAG_CLOSE: &str = "</think>";

/// OpenAI Responses SSE event type for incremental reasoning summary text chunks.
pub const SSE_EV_RESPONSE_REASONING_SUMMARY_DELTA: &str = "response.reasoning_summary_text.delta";

/// OpenAI Responses SSE event type for incremental raw reasoning text chunks.
pub const SSE_EV_RESPONSE_REASONING_TEXT_DELTA: &str = "response.reasoning_text.delta";

/// OpenAI Responses output item type literal `reasoning`.
pub const JVAL_REASONING: &str = "reasoning";

/// JSON key `summary` in OpenAI Responses reasoning output items.
pub const JKEY_SUMMARY: &str = "summary";

/// JSON key `thought` flagging internal thinking parts in Gemini responses.
pub const JKEY_THOUGHT: &str = "thought";

/// JSON key `thoughtSignature` (camelCase) echoed alongside Gemini `functionCall` parts.
pub const JKEY_THOUGHT_SIGNATURE: &str = "thoughtSignature";

/// JSON key `thought_signature` (snake_case) fallback in Gemini proxies.
pub const JKEY_THOUGHT_SIGNATURE_SNAKE: &str = "thought_signature";

/// Tool schema description for `render_euv_ui`.
pub const TOOL_DESC_RENDER_EUV_UI: &str = "Render a live native euv UI component, progressive streaming zero-JSON OpenUI-Lang dashboard/list (`openui` string arg), WebView page, or interactive 60fps playable game/simulation (`GameCanvas` + sandboxed `Script(...)` handlers for `on_tick`, `on_key`, `on_pointer_down`, `on_pointer_move`, and `draw` primitives `clear`/`rect`/`circle`/`line`/`text`) directly inside chat without client compilation.";

/// Tool schema description for `get_dynamic_ui_state`.
pub const TOOL_DESC_GET_DYNAMIC_UI_STATE: &str = "Read live state, scroll positions (scroll_x, scroll_y, viewport_height, content_height, progress), and last interaction event from mounted dynamic `live_euv_app` components.";

/// Tool schema description for `get_dynamic_ui_events`.
pub const TOOL_DESC_GET_DYNAMIC_UI_EVENTS: &str = "Query recent interaction and runtime events (click targets/labels/items/coords, scroll metrics, input/toggle/slider/select/tab changes, emitted custom events) captured from dynamic UI components.";

/// Tool schema description for `run_dynamic_logic`.
pub const TOOL_DESC_RUN_DYNAMIC_LOGIC: &str = "Execute a sandboxed dynamic runtime logic pipeline (`for_each`, `while`, `filter_items`, `map_items`, `sort_items`, `set_path`, `eval_expr`, `call_handler`, `emit_event`, `return`, `if`, etc.) against a mounted `live_euv_app` or ad-hoc JSON state.";

/// JSON key `event_type` filtering dynamic UI event queries.
pub const JKEY_EVENT_TYPE: &str = "event_type";

/// JSON key `limit` capping returned dynamic UI events.
pub const JKEY_LIMIT: &str = "limit";

/// JSON key `handler_id` invoking a named handler on a mounted dynamic app.
pub const JKEY_HANDLER_ID: &str = "handler_id";

/// JSON key `ops` supplying an inline array of `DynamicLogicOp` steps.
pub const JKEY_OPS: &str = "ops";

/// JSON key `state` supplying ad-hoc or overlay JSON state for `run_dynamic_logic`.
pub const JKEY_STATE: &str = "state";

/// JSON key `locals` supplying scoped local variables (such as `event`) for `run_dynamic_logic`.
pub const JKEY_LOCALS: &str = "locals";

/// JSON key `persist` controlling whether `run_dynamic_logic` writes updated state back to the mounted app registry.
pub const JKEY_PERSIST: &str = "persist";

/// JSON literal `array` for OpenAI tool parameter schema types.
pub const JVAL_ARRAY: &str = "array";

/// JSON key `cache_control` used for explicit Anthropic prompt cache breakpoints.
pub const JKEY_CACHE_CONTROL: &str = "cache_control";

/// JSON value `ephemeral` configuring Anthropic ephemeral prompt caching.
pub const JVAL_EPHEMERAL: &str = "ephemeral";

/// JSON key `prompt_cache_key` routing deterministic OpenAI prompt cache prefixes.
pub const JKEY_PROMPT_CACHE_KEY: &str = "prompt_cache_key";

/// Deterministic prefix prepended to derived OpenAI prompt cache routing keys.
pub const PROMPT_CACHE_KEY_PREFIX: &str = "euv-agent-";

/// JSON key `mounted` returned in `render_euv_ui` tool execution receipts.
pub const JKEY_MOUNTED: &str = "mounted";

/// JSON key `component` identifying the mounted dynamic UI component variant.
pub const JKEY_COMPONENT: &str = "component";

/// JSON key `height_px` specifying WebView preview height in pixels.
pub const JKEY_HEIGHT_PX: &str = "height_px";

/// JSON key `auto_open_sheet` controlling immediate native `EuvWebViewSheet` opening.
pub const JKEY_AUTO_OPEN_SHEET: &str = "auto_open_sheet";

/// JSON key `app_id` identifying a `live_euv_app` dynamic UI instance.
pub const JKEY_APP_ID: &str = "app_id";

/// JSON key `initial_state` declaring initial reactive state for `live_euv_app`.
pub const JKEY_INITIAL_STATE: &str = "initial_state";

/// JSON key `root` declaring the root `EuvDynamicNode` tree for `live_euv_app`.
pub const JKEY_ROOT: &str = "root";

/// JSON key `handlers` declaring sandboxed `DynamicLogicOp` event handlers for `live_euv_app`.
pub const JKEY_HANDLERS: &str = "handlers";

/// JSON key `image_url` for OpenAI multimodal image parts.
pub const JKEY_IMAGE_URL: &str = "image_url";

/// JSON key `source` for Anthropic multimodal image blocks.
pub const JKEY_SOURCE: &str = "source";

/// JSON key `media_type` for Anthropic multimodal base64 image sources.
pub const JKEY_MEDIA_TYPE: &str = "media_type";

/// JSON key `inlineData` for Gemini multimodal image parts.
pub const JKEY_INLINE_DATA: &str = "inlineData";

/// JSON key `mimeType` for Gemini multimodal `inlineData` parts.
pub const JKEY_MIME_TYPE_CAMEL: &str = "mimeType";

/// JSON literal `image_url` for OpenAI Chat multimodal image content parts.
pub const JVAL_IMAGE_URL: &str = "image_url";

/// JSON literal `input_text` for OpenAI Responses multimodal user text parts.
pub const JVAL_INPUT_TEXT: &str = "input_text";

/// JSON literal `input_image` for OpenAI Responses multimodal user image parts.
pub const JVAL_INPUT_IMAGE: &str = "input_image";

/// JSON literal `image` for Anthropic multimodal image content blocks.
pub const JVAL_IMAGE: &str = "image";

/// JSON literal `base64` for Anthropic base64 image source encoding.
pub const JVAL_BASE64: &str = "base64";

/// JSON pointer `/usage/prompt_tokens_details/cached_tokens` for OpenAI Chat prompt cache telemetry.
pub const JPTR_OPENAI_CHAT_CACHED_TOKENS: &str = "/usage/prompt_tokens_details/cached_tokens";

/// JSON pointer `/usage/prompt_tokens_details/cache_read_tokens` for gateway OpenAI Chat prompt cache read telemetry.
pub const JPTR_OPENAI_CHAT_CACHE_READ_TOKENS: &str =
    "/usage/prompt_tokens_details/cache_read_tokens";

/// JSON pointer `/usage/prompt_tokens_details/cache_creation_tokens` for OpenAI-compatible prompt cache write telemetry.
pub const JPTR_OPENAI_CHAT_CACHE_CREATE_TOKENS: &str =
    "/usage/prompt_tokens_details/cache_creation_tokens";

/// JSON pointer `/usage/prompt_tokens_details/cache_write_tokens` for gateway prompt cache write telemetry.
pub const JPTR_OPENAI_CHAT_CACHE_WRITE_TOKENS: &str =
    "/usage/prompt_tokens_details/cache_write_tokens";

/// JSON pointer `/usage/prompt_cache_hit_tokens` for DeepSeek OpenAI-compatible prompt cache telemetry.
pub const JPTR_DEEPSEEK_CACHE_HIT_TOKENS: &str = "/usage/prompt_cache_hit_tokens";

/// JSON pointer `/usage/prompt_cache_miss_tokens` for DeepSeek OpenAI-compatible prompt cache miss telemetry.
pub const JPTR_DEEPSEEK_CACHE_MISS_TOKENS: &str = "/usage/prompt_cache_miss_tokens";

/// JSON pointer `/usage/cached_tokens` for flat OpenAI-compatible gateway prompt cache telemetry.
pub const JPTR_USAGE_CACHED_TOKENS: &str = "/usage/cached_tokens";

/// JSON pointer `/usage/input_tokens_details/cached_tokens` for OpenAI Responses prompt cache telemetry.
pub const JPTR_OPENAI_RESPONSES_CACHED_TOKENS: &str = "/usage/input_tokens_details/cached_tokens";

/// JSON pointer `/usage/input_tokens_details/cache_read_tokens` for gateway OpenAI Responses cache read telemetry.
pub const JPTR_OPENAI_RESPONSES_CACHE_READ_TOKENS: &str =
    "/usage/input_tokens_details/cache_read_tokens";

/// JSON pointer `/usage/input_tokens_details/cache_creation_tokens` for OpenAI Responses cache write telemetry.
pub const JPTR_OPENAI_RESPONSES_CACHE_CREATE_TOKENS: &str =
    "/usage/input_tokens_details/cache_creation_tokens";

/// Static runtime environment block heading embedded inside immutable Block 0 system prompt for higher tool-call accuracy.
pub const SYS_ENV_BLOCK_HEADER: &str = "Runtime environment:";

/// Static POSIX shell guidance appended to the deterministic Block 0 runtime environment block.
pub const SYS_ENV_SHELL_GUIDANCE_POSIX: &str =
    "Use POSIX shell syntax and forward-slash workspace-relative paths.";

/// Static Windows shell guidance appended to the deterministic Block 0 runtime environment block.
pub const SYS_ENV_SHELL_GUIDANCE_WINDOWS: &str =
    "Use Windows-compatible commands (PowerShell/cmd) and quote paths containing spaces.";

/// Static mobile/web sandbox guidance appended to the deterministic Block 0 runtime environment block.
pub const SYS_ENV_SHELL_GUIDANCE_SANDBOX: &str =
    "Mobile/Web sandboxed client; prefer workspace/client tools over desktop shell commands.";

/// JSON pointer `/usageMetadata/cachedContentTokenCount` for Gemini prompt cache telemetry.
pub const JPTR_GEMINI_CACHED_TOKENS: &str = "/usageMetadata/cachedContentTokenCount";

/// HTTP timeout in seconds for dynamic UI `HttpFetch` GET requests.
pub const DYNAMIC_UI_HTTP_TIMEOUT_SECS: u64 = 10;

/// Maximum UTF-8 response body byte length retained by `fetch_dynamic_ui_http_get` (256 KiB).
pub const DYNAMIC_UI_HTTP_MAX_BYTES: usize = 262_144;

/// Error returned when `fetch_dynamic_ui_http_get` receives a non-HTTP(S) URL.
pub const ERR_DYNAMIC_UI_URL_SCHEME: &str =
    "dynamic UI HTTP fetch requires an http:// or https:// URL";

/// JSON key specifying the optional 1-based inclusive starting line number for `read_file`.
pub const JKEY_START_LINE: &str = "start_line";

/// JSON key specifying the optional 1-based inclusive ending line number for `read_file`.
pub const JKEY_END_LINE: &str = "end_line";

/// JSON key reporting total line count in a ranged `read_file` response.
pub const JKEY_TOTAL_LINES: &str = "total_lines";

/// JSON key reporting remaining unread line count after `end_line` in a ranged `read_file` response.
pub const JKEY_REMAINING_LINES: &str = "remaining_lines";

/// JSON key reporting exact total matching line count in `search_files` responses.
pub const JKEY_TOTAL_MATCHES: &str = "total_matches";

/// JSON key reporting whether a tool payload list or slice was truncated.
pub const JKEY_TRUNCATED: &str = "truncated";

/// JSON key carrying a single skill's Tier 1 Markdown body in `load_skill` tool responses.
pub const JKEY_BODY_MARKDOWN: &str = "body_markdown";

/// JSON key carrying sorted Tier 2 auxiliary resource paths in `load_skill` tool responses.
pub const JKEY_RESOURCE_PATHS: &str = "resource_paths";

/// JSON key carrying detected source language in ranged `read_file` responses.
pub const JKEY_LANGUAGE: &str = "language";

/// JSON key carrying total file size in bytes in ranged `read_file` responses.
pub const JKEY_BYTE_LEN: &str = "byte_len";

/// Default context window token count assumed when legacy callers render the skill catalog without a profile window.
pub const DEFAULT_SKILL_CATALOG_WINDOW_TOKENS: u64 = 128_000;

/// Subdirectory inside the host temporary directory holding spilled untruncated tool outputs.
#[cfg(not(target_arch = "wasm32"))]
pub const TOOL_OUTPUT_SPILL_DIR_NAME: &str = "euv-agent-tool-outputs";

pub(crate) const PARAM_DESC_DYN_APP_ID_OPT: &str =
    "Optional target dynamic app_id (omit to inspect all mounted dynamic apps or run headlessly).";
pub(crate) const PARAM_DESC_DYN_EVENT_TYPE: &str = "Optional event type filter: click, scroll, input, toggle, slider, select, tab, custom, or logic_run.";
pub(crate) const PARAM_DESC_DYN_EVENT_LIMIT: &str =
    "Maximum number of most recent events to return (default 20, max 128).";
pub(crate) const PARAM_DESC_DYN_HANDLER_ID: &str =
    "Optional registered handler_id on app_id to execute before inline ops.";
pub(crate) const PARAM_DESC_DYN_OPS: &str = "Array of sandboxed DynamicLogicOp objects (set_state, set_path, eval_expr, if, for_each, while, filter_items, map_items, sort_items, append_item, remove_item, update_item_field, toggle_item_field, call_handler, emit_event, return, toast, reset_state).";
pub(crate) const PARAM_DESC_DYN_STATE_OVERLAY: &str =
    "Optional JSON object of initial or override state keys merged before running logic.";
pub(crate) const PARAM_DESC_DYN_LOCALS: &str = "Optional JSON object of scoped local bindings (for example event payload) visible during execution.";
pub(crate) const PARAM_DESC_DYN_PERSIST: &str = "When true (default) and app_id is set, persists mutated state and emitted events back into the runtime registry.";
pub(crate) const HINT_RUN_DYNAMIC_LOGIC: &str = "Pass `ops` as an array of valid DynamicLogicOp objects and/or `handler_id` referencing a mounted `app_id`.";
pub(crate) const JKEY_OPENUI: &str = "openui";
pub(crate) const JKEY_OPENUI_LANG: &str = "openui_lang";
pub(crate) const PARAM_DESC_UI_OPENUI: &str = "Zero-JSON line-oriented OpenUI-Lang program defining `root = ...` (supports Column, Row, Grid, Card, Heading, Text, Badge, Alert, Progress, Divider, Button, Input, Switch, Slider, Select, CodeBlock, Markdown, Mermaid, Chart, Table, KeyValues, WebView(url, title, height, auto_open_sheet), GameCanvas, Scroll, state = {...}, and sandboxed Script(...) handlers).";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_LOCALE: &str =
    "Target UI locale tag: auto, en, zh-CN, zh-TW, ja, ko, es, fr, de, pt, ru, or ar.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_EXPORT_FORMAT: &str =
    "Transcript export format: 'md' (default) or 'json'.";
pub(crate) const HINT_RENDER_EUV_UI: &str =
    "Pass `openui` as a non-empty zero-JSON OpenUI-Lang program string defining `root = ...`.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_THREAD_ID: &str = "Target conversation thread identifier.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_LAST_N: &str = "Optional maximum number of trailing messages to read.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_HANDOFF_MESSAGE: &str =
    "Optional handoff note posted into the target thread on takeover.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SWITCH_VIEW: &str =
    "Whether to switch the active view to chat (default true).";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_THREAD_TITLE: &str =
    "Optional display title for the new conversation thread.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_INITIAL_MESSAGE: &str =
    "Optional initial message posted into the new thread.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_TASK_ID: &str = "Target agent-managed scheduled task identifier.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_TASK_NAME: &str = "Human-readable name for the scheduled task.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_TASK_PROMPT: &str =
    "Prompt or slash command executed whenever the scheduled task triggers.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_INTERVAL_SECS: &str =
    "Recurrence interval in seconds (minimum 60 recommended).";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_ENABLED: &str = "Whether the item should be enabled.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_THEME_SCHEME: &str = "Design scheme ID across all 17 built-in DesignSchemes: shadcn, cupertino, material, fluent, antdesign, bootstrap, daisyui, geist, heroui, linear, mantine, monochrome, notion, park, radix, stripe, supabase.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_THEME_MODE: &str = "Appearance mode: light, dark, or toggle.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_DENSITY: &str = "UI density preset: compact, comfortable, or spacious.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_CORNER_RADIUS: &str =
    "Corner radius preset: sharp, balanced, or rounded.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_FONT_SCALE: &str =
    "Typography scale preset: scale90, scale100, or scale110.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_READING_LANE_WIDTH: &str =
    "Reading lane max width: narrow, standard, wide, or full.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SIDEBAR_WIDTH_PX: &str =
    "Desktop left sidebar width in logical pixels (220..=340).";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_AUTO_COMPACT_ENABLED: &str =
    "Enable or disable automatic context compaction.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_AUTO_COMPACT_THRESHOLD_PCT: &str =
    "Occupancy percentage (30..=95) triggering auto-compaction.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_AUTO_COMPACT_KEEP_RATIO_PCT: &str =
    "Target percentage (10..=60) of the context window retained verbatim during compaction.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_MAX_TOOL_CALLS: &str =
    "Maximum agent tool calls per turn (0 for unlimited).";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_PREF_MAX_SUBAGENTS: &str =
    "Maximum concurrent asynchronous sub-agents permitted for the workspace.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_CUSTOM_PERSONA: &str = "User-authored custom system persona text.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_VIEW_ID: &str = "Target center view ID (core.chat, builtin.schedules, view.memory, view.deepsearch, view.replay, view.voice, builtin.skills, builtin.terminal, builtin.swarm, core.plugins).";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_FILE_OPEN_MODE: &str =
    "Display mode in Code Explorer: preview or diff (default preview).";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_PANE: &str = "Side pane target: left or right.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_PANE_OPEN: &str = "True to open the pane, false to collapse it.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_PLUGIN_ID: &str = "Target plugin identifier.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_MANIFEST_JSON: &str = "Raw plugin.json manifest JSON string.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_PROFILE_ID: &str = "Configured LLM model profile identifier.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_PERMISSION_MODE: &str =
    "Execution permission posture: ask, auto, yolo, plan, or accept-edits.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_KEEP_RATIO_PCT: &str =
    "Optional percentage (10..=80) of the context window retained verbatim during compaction.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_VOICE_TEXT: &str = "Plain text to speak aloud.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_TTS_MODEL_ID: &str =
    "Active TTS model identifier from the voice catalog.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_STT_MODEL_ID: &str =
    "Active STT model identifier from the voice catalog.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_TTS_RATE: &str = "Speech playback rate multiplier (0.5..=2.0).";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_STT_LANGUAGE: &str =
    "Speech recognition language tag (zh-CN, en-US, or auto).";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_AUTO_SPEAK: &str =
    "Automatically speak completed assistant replies aloud.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_AUTO_SUBMIT_DICTATION: &str =
    "Automatically submit dictated transcripts to chat.";
pub(crate) const ALIAS_PATH_KEYS: [&str; 3] = ["file_path", "filepath", "file"];
pub(crate) const ALIAS_COMMAND_KEYS: [&str; 2] = ["cmd", "shell_command"];
pub(crate) const ALIAS_CONTENT_KEYS: [&str; 2] = ["text", "body"];
pub(crate) const ALIAS_QUERY_KEYS: [&str; 2] = ["pattern", "q"];
pub(crate) const ALIAS_OLD_TEXT_KEYS: [&str; 2] = ["old_str", "target"];
pub(crate) const ALIAS_NEW_TEXT_KEYS: [&str; 2] = ["new_str", "replacement"];
pub(crate) const FENCE_JSON_PREFIX: &str = "```";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PLUGIN_STATUS_REQUIRES_APPROVAL: &str = "requires_approval";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const RPC_ERR_KEY_VARIANT: &str = "Error";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_CLIENT_CONTROL_UNAVAILABLE: &str =
    "client control bridge is not attached in this runtime session";
pub(crate) const ERR_EDIT_FILE_EMPTY_PATH: &str = "edit_file requires a non-empty `path`";
pub(crate) const ERR_EDIT_FILE_EMPTY_OLD_TEXT: &str =
    "edit_file requires a non-empty `old_text` target string";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HINT_CLIENT_CONTROL_UNAVAILABLE: &str = "This runtime turn has no active client UI bridge; inform the user or retry from the interactive client.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HINT_CLIENT_CONTROL_ARGS: &str =
    "Check required parameter names and types in the tool schema before retrying.";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HINT_CLIENT_CONTROL_EXEC: &str = "Inspect current client state (e.g. via client_list_threads, client_schedule_list, client_list_models, or client_list_plugins) before retrying.";
pub(crate) const HINT_EDIT_READ_FIRST: &str =
    "Call `read_file` to verify the file path and exact current contents before editing.";
pub(crate) const HINT_EDIT_NOT_FOUND: &str = "Call `read_file` to inspect exact whitespace/indentation and pass the verbatim substring in `old_text`.";
pub(crate) const HINT_EDIT_AMBIGUOUS: &str = "Include more surrounding lines in `old_text` so it matches uniquely, or set `replace_all: true` if every match should be updated.";
pub(crate) const HINT_UNKNOWN_TOOL: &str =
    "Verify the exact tool name from the declared tool schema list and retry.";
pub(crate) const HINT_RUNTIME_RPC_ERROR: &str =
    "Inspect workspace paths with `list_directory` or `read_file` and verify tool arguments.";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const RETRYABLE_HTTP_MARKERS: [&str; 6] = [
    "Upstream HTTP 429",
    "Upstream HTTP 500",
    "Upstream HTTP 502",
    "Upstream HTTP 503",
    "Upstream HTTP 504",
    "HTTP POST `",
];
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_TOOL_PREFIX_DOUBLE: &str = "mcp__";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_TOOL_PREFIX_SINGLE: &str = "mcp_";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MCP_SOURCE_FALLBACK_LABEL: &str = "mcp";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const CALL_TRACE_TIME_FORMAT: &str = "%H:%M:%S";

#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MAX_CALL_RECORD_OUTPUT_CHARS: usize = 32_768;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREMATURE_NARRATION_MAX_CHARS: usize = 480;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREMATURE_PROSPECTIVE_MARKERS: [&str; 43] = [
    "我先来",
    "我先",
    "让我先",
    "让我来",
    "接下来我将",
    "接下来我来",
    "接下来我会",
    "下面我将",
    "下面我来",
    "下面我会",
    "现在我将",
    "现在我来",
    "现在开始",
    "我将先",
    "我会先",
    "首先我来",
    "首先我将",
    "好的，我先",
    "好的, 我先",
    "好的，让我",
    "好的，接下来",
    "好的，我现在",
    "收到，我先",
    "明白，我先",
    "正在为你",
    "正在为您",
    "马上为你",
    "开始检查",
    "开始查看",
    "开始执行",
    "开始修改",
    "let me ",
    "i will now ",
    "i'll now ",
    "i'll first ",
    "i will first ",
    "i'm going to ",
    "i am going to ",
    "next, i will ",
    "next, i'll ",
    "first, let me ",
    "first, i will ",
    "now let me ",
];
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREMATURE_COMPLETION_MARKERS: [&str; 16] = [
    "已完成",
    "修改完成",
    "全部通过",
    "测试通过",
    "已修复",
    "已创建",
    "已更新",
    "全部完成",
    "检查完成",
    "completed",
    "finished",
    "all tests pass",
    "successfully",
    "has been updated",
    "has been fixed",
    "done.",
];
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREMATURE_BLOCKER_MARKERS: [&str; 15] = [
    "请告诉我",
    "请问",
    "需要您",
    "请提供",
    "请确认",
    "无法继续",
    "权限被拒绝",
    "could you",
    "please provide",
    "please confirm",
    "which one",
    "cannot proceed",
    "need your input",
    "permission denied",
    "blocked by",
];
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREMATURE_POLITE_CLOSING_MARKERS: [&str; 5] = [
    "let me know",
    "feel free to",
    "if you need anything",
    "如有需要",
    "如需",
];
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREMATURE_MIDTASK_MAX_CHARS: usize = 240;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREMATURE_MIDTASK_MARKERS: [&str; 17] = [
    "接下来我将",
    "接下来我来",
    "接下来我会",
    "下面我将",
    "下面我来",
    "下面我会",
    "现在我将",
    "现在我来",
    "开始修改",
    "开始执行",
    "i will now ",
    "i'll now ",
    "next, i will ",
    "next, i'll ",
    "now let me ",
    "i'm going to ",
    "i am going to ",
];

/// System prompt section heading announcing active live screen share or camera feeds.
pub(crate) const LIVE_VISION_SYS_HEADER: &str = "Live vision context:";

/// System prompt note emitted whenever live Screen Share is currently enabled.
pub(crate) const LIVE_VISION_SYS_SCREEN_ACTIVE: &str = "- Live Screen Share is ACTIVE. Live screenshot images are attached directly to user messages; inspect them visually to read and describe what is on the user's screen, or call `capture_screen_frame` for a fresh screenshot.";

/// System prompt note emitted whenever live Camera is enabled on the front lens.
pub(crate) const LIVE_VISION_SYS_CAMERA_FRONT_ACTIVE: &str = "- Live Camera is ACTIVE (facing: front). Inspect attached camera images directly, or call `capture_camera_frame` / `flip_camera`.";

/// System prompt note emitted whenever live Camera is enabled on the back lens.
pub(crate) const LIVE_VISION_SYS_CAMERA_BACK_ACTIVE: &str = "- Live Camera is ACTIVE (facing: back). Inspect attached camera images directly, or call `capture_camera_frame` / `flip_camera`.";

/// Filename prefix identifying attached live screen share frames.
pub(crate) const LLM_VISION_FILE_PREFIX_SCREEN: &str = "live-screen";

/// Filename prefix identifying attached live camera frames.
pub(crate) const LLM_VISION_FILE_PREFIX_CAMERA: &str = "live-camera";

/// Data URI prefix stripped when normalizing raw base64 media attachment payloads.
pub(crate) const LLM_DATA_URI_PREFIX: &str = "data:";

/// Base64 delimiter stripped when normalizing raw base64 media attachment payloads.
pub(crate) const LLM_DATA_URI_BASE64_SEP: &str = ";base64,";

/// Lowercase browser fetch error substrings indicating a CORS policy block or unreachable network endpoint.
pub(crate) const WEB_CORS_ERROR_MARKERS: [&str; 7] = [
    "failed to fetch",
    "networkerror",
    "load failed",
    "typeerror",
    "cors",
    "err_failed",
    "opaque",
];

/// Actionable browser CORS troubleshooting hint appended when browser `fetch()` fails due to cross-origin restrictions.
pub(crate) const WEB_CORS_HINT_SUFFIX: &str = "Browser blocked cross-origin request (CORS) or endpoint is unreachable. Use a CORS-enabled API endpoint/reverse proxy, or pair with a local euv-agent PC.";

/// JSON parameter key for `design_scheme` inside `client_update_preferences`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_DESIGN_SCHEME: &str = "design_scheme";

/// JSON parameter key for `theme_mode` inside `client_update_preferences`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_THEME_MODE: &str = "theme_mode";

/// JSON parameter key for `ui_locale` inside `client_update_preferences`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_UI_LOCALE: &str = "ui_locale";

/// JSON parameter key for `output_level` inside `client_update_preferences`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_OUTPUT_LEVEL: &str = "output_level";

/// Tool parameter description for `output_level` inside `client_update_preferences`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_OUTPUT_LEVEL: &str =
    "Chat timeline verbosity level: ai_only, tool_calls, or full_process.";

/// ASCII unit separator byte folded between model ID and system prompt in cache key hashing.
pub(crate) const CACHE_KEY_SEP_UNIT: &[u8] = b"\x1f";

/// ASCII record separator byte folded between system prompt and first user prompt in cache key hashing.
pub(crate) const CACHE_KEY_SEP_RECORD: &[u8] = b"\x1e";
pub(crate) const JKEY_RESULT_COUNT: &str = "count";

/// Short socket read timeout slice in milliseconds allowing responsive mid-stream cancellation polling.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LIVE_STREAM_READ_POLL_MS: u64 = 250;

/// Short socket write timeout slice in milliseconds allowing responsive cancellation polling during TLS handshakes and large uploads.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LIVE_STREAM_WRITE_POLL_MS: u64 = 250;

/// Minimum idle-stall deadline in seconds allowed while completing a TLS handshake and transmitting large LLM request payloads.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LIVE_STREAM_WRITE_TIMEOUT_SECS: u64 = 60;

/// Maximum plaintext chunk size in bytes per write iteration (matches the 16 KiB TLS 1.3 record ceiling for responsive cancel checks).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LIVE_STREAM_WRITE_CHUNK_BYTES: usize = 16 * 1024;

/// Short sleep backoff in milliseconds applied only when `WouldBlock` returns immediately from a non-blocking transport.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LIVE_STREAM_WOULDBLOCK_SLEEP_MS: u64 = 5;

/// Maximum cumulative HTTP response header section size in bytes accepted by the live SSE transport.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LIVE_STREAM_MAX_HEADER_BYTES: usize = 64 * 1024;

/// Maximum error response body bytes drained when formatting upstream HTTP 4xx/5xx diagnostics.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LIVE_STREAM_ERR_BODY_LIMIT: usize = 16 * 1024;

/// Environment variable names indicating an active outbound HTTP/HTTPS proxy requiring proxy-aware routing.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_PROXY_ENV_KEYS: [&str; 6] = [
    "HTTPS_PROXY",
    "https_proxy",
    "HTTP_PROXY",
    "http_proxy",
    "ALL_PROXY",
    "all_proxy",
];

/// Environment variable names checked for outbound `https://` proxy routing in priority order.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTPS_TARGET_PROXY_ENV_KEYS: [&str; 4] =
    ["HTTPS_PROXY", "https_proxy", "ALL_PROXY", "all_proxy"];

/// Environment variable names checked for outbound `http://` proxy routing in priority order.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_TARGET_PROXY_ENV_KEYS: [&str; 4] =
    ["HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"];

/// Environment variable names listing host suffixes that bypass configured HTTP proxies.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const NO_PROXY_ENV_KEYS: [&str; 2] = ["NO_PROXY", "no_proxy"];

/// Maximum header bytes accepted from an HTTP proxy `CONNECT` tunnel response.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PROXY_CONNECT_MAX_HEAD_BYTES: usize = 8_192;

/// HTTPS URL prefix parsed by the live HTTP/1.1 streaming transport.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_URL_PREFIX_HTTPS: &str = "https://";

/// HTTP URL prefix parsed by the live HTTP/1.1 streaming transport.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_URL_PREFIX_HTTP: &str = "http://";

/// HTTPS scheme name used when normalizing relative redirect URLs.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_SCHEME_HTTPS: &str = "https";

/// HTTP scheme name used when normalizing relative redirect URLs.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_SCHEME_HTTP: &str = "http";

/// Root path fallback when a streaming URL omits an explicit request path.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_DEFAULT_PATH: &str = "/";

/// Lowercase HTTP header name `host`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_HDR_HOST: &str = "host";

/// Lowercase HTTP header name `content-length`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_HDR_CONTENT_LENGTH: &str = "content-length";

/// Lowercase HTTP header name `connection`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_HDR_CONNECTION: &str = "connection";

/// Lowercase HTTP header name `accept-encoding`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_HDR_ACCEPT_ENCODING: &str = "accept-encoding";

/// Lowercase HTTP header name `location`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_HDR_LOCATION: &str = "location";

/// Lowercase HTTP header name `transfer-encoding`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_HDR_TRANSFER_ENCODING: &str = "transfer-encoding";

/// Lowercase HTTP header value token `chunked`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_TRANSFER_CHUNKED: &str = "chunked";

/// Lowercase HTTP header name `content-type`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_HDR_CONTENT_TYPE: &str = "content-type";

/// Error diagnostic when upstream HTTP response headers exceed the safety byte ceiling.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_ERR_HEADERS_TOO_LARGE: &str = "HTTP response headers exceeded safety limit";

/// Error diagnostic when the upstream TCP/TLS connection closes before sending an HTTP status line.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_ERR_CLOSED_BEFORE_STATUS: &str =
    "connection closed before HTTP status line";

/// Error diagnostic when an in-flight live LLM stream is cancelled cooperatively.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_ERR_CANCELLED: &str = "LLM stream cancelled";

/// Error diagnostic when an in-flight live LLM stream exceeds its idle read timeout.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_ERR_IDLE_TIMEOUT: &str = "LLM stream idle timeout exceeded";

/// Error diagnostic when transmitting or flushing an HTTP/TLS request exceeds its idle write timeout.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_ERR_WRITE_TIMEOUT: &str = "LLM request write timed out";

/// Error diagnostic when a writable transport reports zero bytes accepted before request transmission completes.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STREAM_ERR_WRITE_ZERO: &str = "stream closed before request write completed";

/// Parameter description for `read_file.start_line`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_START_LINE: &str =
    "Optional 1-based inclusive starting line number to read.";

/// Parameter description for `read_file.end_line`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_END_LINE: &str =
    "Optional 1-based inclusive ending line number to read.";

/// Recovery hint emitted when `edit_file` rejects a file exceeding `MAX_EDIT_FILE_BYTES`.
pub(crate) const HINT_EDIT_FILE_TOO_LARGE: &str = "Inspect the file using read_file with start_line/end_line or apply a targeted edit via run_command.";

/// Recovery hint emitted when `load_skill` cannot load a missing or removed skill.
pub(crate) const HINT_SKILL_UNAVAILABLE_PENDING_COMPACT: &str =
    "Run /compact refresh to reload discovered external skills if this skill was added or removed.";

/// Filename prefix for spilled oversized tool output files.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_OUTPUT_SPILL_PREFIX: &str = "tool-output-";

/// Filename extension for spilled oversized tool output files.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TOOL_OUTPUT_SPILL_EXT: &str = "txt";

/// Minimum `max_chars` budget required before `budget_tool_output` spills truncated payloads to disk with a recovery pointer (keeps tiny inline budgets compact).
pub(crate) const TOOL_OUTPUT_SPILL_MIN_BUDGET_CHARS: usize = 512;

/// ASCII Group Separator delimiting prompt epoch and prefix fingerprint inside `prompt_cache_key`.
pub(crate) const CACHE_KEY_SEP_EPOCH: &[u8] = b"\x1d";

/// Default binary file preview placeholder prefix produced by `read_workspace_file`.
pub(crate) const BINARY_PREVIEW_PREFIX: &str = "[Binary file";

/// System instruction guiding asynchronous background LLM compaction summarization.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const COMPACT_ASYNC_SYSTEM_PROMPT: &str = "Summarize the archived conversation turns concisely as a structured handover preserving decisions, active constraints, invalidated constraints, file paths, command results, and open questions. Do not invent facts or call tools.";

/// Compaction trigger label recorded when the inner agent loop archives turns under budget pressure.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const COMPACT_TRIGGER_INNER: &str = "inner-compaction";

/// Compaction trigger label recorded when the inner agent loop archives turns on context overflow.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const COMPACT_TRIGGER_INNER_OVERFLOW: &str = "inner-overflow";

/// Error code emitted when a sub-agent invokes a tool omitted from `SubAgentTurnLimits::allowed_tools`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_CODE_TOOL_NOT_ALLOWED: &str = "tool_not_allowed";

/// Recovery hint emitted when a sub-agent invokes a tool omitted from `SubAgentTurnLimits::allowed_tools`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HINT_TOOL_NOT_ALLOWED: &str =
    "Use only tools permitted by this sub-agent work contract.";

/// Error returned when a background LLM compaction call yields an empty response body.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_COMPACT_EMPTY_SUMMARY: &str = "background compaction returned empty summary";

/// JSON role literal `developer` used for non-leading system messages inside OpenAI Responses `input`.
pub(crate) const JVAL_DEVELOPER: &str = "developer";

/// Opening tag wrapping non-leading system messages emitted in place for Anthropic and Gemini payloads.
pub(crate) const SYSTEM_NOTE_OPEN_TAG: &str = "<system_note>";

/// Closing tag wrapping non-leading system messages emitted in place for Anthropic and Gemini payloads.
pub(crate) const SYSTEM_NOTE_CLOSE_TAG: &str = "</system_note>";

/// ASCII File Separator delimiting optional thread scope inside `prompt_cache_key`.
pub(crate) const CACHE_KEY_SEP_THREAD: &[u8] = b"\x1c";

/// Block-alignment and tokenization-boundary slack (in tokens) tolerated before counting a `cached_tokens` drop as a prefix break.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const CACHE_PREFIX_BREAK_ALIGN_SLACK_TOKENS: u64 = 256;

/// Lowercase HTTP 400 status substring matched when detecting rejected parameter payloads.
pub(crate) const HTTP_STATUS_400_MARKER: &str = "http 400";

/// Lowercase HTTP 422 status substring matched when detecting rejected parameter payloads.
pub(crate) const HTTP_STATUS_422_MARKER: &str = "http 422";

/// Lowercase error fragments indicating an upstream rejected `prompt_cache_key` as an unsupported field.
pub(crate) const PROMPT_CACHE_KEY_REJECT_MARKERS: [&str; 10] = [
    "unknown",
    "unrecognized",
    "unexpected",
    "unsupported",
    "extra_forbidden",
    "extra inputs",
    "invalid",
    "not permitted",
    "additional properties",
    "not allowed",
];

/// Prefix tagging concise grounded-memory context notes emitted strictly for verified `Grounded` verdicts.
pub(crate) const GROUNDED_MEMORY_NOTE_PREFIX: &str = "[Grounded Memory]";

/// Delimiter separating citation snippets inside a formatted `[Grounded Memory]` context note.
pub(crate) const GROUNDED_CITATION_SEP: &str = "; ";

/// JSON key `glob` filtering workspace-relative file paths in `search_files`.
pub(crate) const JKEY_GLOB: &str = "glob";

/// JSON key `case_sensitive` controlling case sensitivity in `search_files`.
pub(crate) const JKEY_CASE_SENSITIVE: &str = "case_sensitive";

/// JSON key `files_only` returning deduplicated matching file paths in `search_files`.
pub(crate) const JKEY_FILES_ONLY: &str = "files_only";

/// JSON key `context_lines` including surrounding lines in `search_files`.
pub(crate) const JKEY_CONTEXT_LINES: &str = "context_lines";

/// JSON key `max_results` capping returned matches in `search_files`.
pub(crate) const JKEY_MAX_RESULTS: &str = "max_results";

/// JSON key `files_scanned` reporting scanned file count in `search_files`.
pub(crate) const JKEY_FILES_SCANNED: &str = "files_scanned";

/// JSON key `timed_out` reporting deadline cutoff in `search_files`.
pub(crate) const JKEY_TIMED_OUT: &str = "timed_out";

/// JSON key `scope_path` reporting the workspace-relative search scope in `search_files`.
pub(crate) const JKEY_SCOPE_PATH: &str = "scope_path";

/// JSON key `scope_warning` reporting an advisory broad-home warning in `search_files`.
pub(crate) const JKEY_SCOPE_WARNING: &str = "scope_warning";

/// Parameter description for `search_files.path`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SEARCH_PATH: &str =
    "Optional workspace-relative subdirectory or file path restricting the search scope.";

/// Parameter description for `search_files.glob`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SEARCH_GLOB: &str =
    "Optional glob pattern filtering searched files (for example '*.rs' or 'src/**/*.ts').";

/// Parameter description for `search_files.case_sensitive`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SEARCH_CASE_SENSITIVE: &str =
    "When true, match exact letter casing (default false, case-insensitive).";

/// Parameter description for `search_files.files_only`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SEARCH_FILES_ONLY: &str =
    "When true, return only deduplicated matching file paths without line excerpts.";

/// Parameter description for `search_files.context_lines`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SEARCH_CONTEXT_LINES: &str =
    "Optional number of surrounding context lines before/after each match (0..5, default 0).";

/// Parameter description for `search_files.max_results`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SEARCH_MAX_RESULTS: &str =
    "Optional maximum matching results before early stop (1..200, default 40).";

/// Parameter description for `run_command.cwd`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SHELL_CWD: &str =
    "Optional workspace-relative working subdirectory for command execution.";

/// Prefix preceding the broad-home advisory note in the runtime environment block.
pub(crate) const SYS_ENV_SCOPE_NOTICE_PREFIX: &str = "\n- Scope notice: ";

/// Advisory note appended to the runtime environment block when workspace root is a broad home or root directory.
pub(crate) const SYS_ENV_BROAD_HOME_WARNING: &str = "Workspace root is currently a broad user home or filesystem root rather than a specific project folder. Do NOT run un-scoped search_files or glob_files across it; narrow with a relative `path` or answer directly when local files are unnecessary.";

/// Recovery hint returned when `search_files` fails path scoping or receives an empty query.
pub(crate) const HINT_SEARCH_SCOPE: &str = "Pass a non-empty `query` and ensure any optional `path` stays strictly inside the active workspace root.";

/// Role label recorded for harness subagent threads launched via `fork_subagent`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HARNESS_SUBAGENT_ROLE_FORK: &str = "Fork Subagent";

/// Role label recorded for harness subagent threads launched via `spawn_subagent`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HARNESS_SUBAGENT_ROLE_SPAWN: &str = "Spawn Subagent";

/// Fallback summary text used when a harness subagent finishes without Markdown prose.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HARNESS_SUBAGENT_EMPTY_SUMMARY: &str = "subagent completed without text summary";

/// JSON key `agent_id` returned in harness subagent tool receipts.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HARNESS_SUBAGENT_JKEY_AGENT_ID: &str = "agent_id";

/// JSON key `mode` returned in harness subagent tool receipts.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HARNESS_SUBAGENT_JKEY_MODE: &str = "mode";

/// JSON value `fork` identifying forked harness subagent mode.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HARNESS_SUBAGENT_MODE_FORK: &str = "fork";

/// JSON value `spawn` identifying spawned harness subagent mode.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HARNESS_SUBAGENT_MODE_SPAWN: &str = "spawn";

/// JSON value `completed` identifying successful harness subagent completion.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HARNESS_SUBAGENT_STATUS_COMPLETED: &str = "completed";

/// Parameter description for `client_signal_mesh.op`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SIGNAL_OP: &str = "Operation: status, health, create, join, topology, create_invite, relay, kick, leave, close, or set_server.";

/// Parameter description for `client_signal_mesh.server_url`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SIGNAL_SERVER_URL: &str =
    "Optional signaling server URL (defaults to https://devhub.vip).";

/// Parameter description for `client_signal_mesh.topology_mode`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SIGNAL_TOPOLOGY_MODE: &str =
    "Optional topology mode: direct, hub_spoke, mesh, or hybrid.";

/// Parameter description for `client_signal_mesh.network_name`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SIGNAL_NETWORK_NAME: &str = "Optional human-readable network name.";

/// Parameter description for `client_signal_mesh.role`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SIGNAL_ROLE: &str =
    "Optional member node role: hub, agent, worker, controller, or relay.";

/// Parameter description for `client_signal_mesh.max_nodes`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SIGNAL_MAX_NODES: &str = "Optional maximum node capacity (2..=64).";

/// Parameter description for `client_signal_mesh.join_code`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SIGNAL_JOIN_CODE: &str =
    "Optional XXXX-XXXX invite code or euv-agent://signal?... URI for join.";

/// Parameter description for `client_signal_mesh.scope`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SIGNAL_SCOPE: &str =
    "Optional relay scope: unicast, multicast, broadcast, hub, or role.";

/// Parameter description for `client_signal_mesh.target_node_id`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SIGNAL_TARGET_NODE_ID: &str =
    "Optional target peer node ID for relay or kick.";

/// Parameter description for `client_signal_mesh.target_role`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SIGNAL_TARGET_ROLE: &str =
    "Optional target peer role for role-scoped relay.";

/// Parameter description for `client_signal_mesh.message`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SIGNAL_MESSAGE: &str =
    "Optional text or JSON payload for distributed relay.";

/// Formatted prefix preceding upstream HTTP status codes in retry diagnostics.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LLM_ERR_UPSTREAM_HTTP_PREFIX: &str = "Upstream HTTP ";

/// Relative Anthropic messages endpoint suffix appended when base URL already ends with `/v1`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LLM_ANTHROPIC_MESSAGES_PATH: &str = "/messages";

/// Versioned Anthropic messages endpoint suffix appended when base URL omits `/v1`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LLM_ANTHROPIC_V1_MESSAGES_PATH: &str = "/v1/messages";

/// Minimal probe message payload sent during Anthropic `/messages` connectivity verification.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LLM_ANTHROPIC_PROBE_PING: &str = "ping";

/// Empty JSON object string fallback used when unwrapping `mcp_invoke` arguments.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LLM_EMPTY_JSON_OBJ: &str = "{}";

/// HTTP status codes from `GET /models` on Anthropic-compatible gateways that trigger the fallback `POST /messages` probe.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const LLM_ANTHROPIC_PROBE_FALLBACK_STATUSES: [u16; 3] = [401, 404, 405];

/// Error returned when a harness subagent attempts to delegate beyond `MAX_DELEGATION_DEPTH`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_HARNESS_SUBAGENT_MAX_DEPTH: &str = "maximum subagent delegation depth reached";

/// Error returned when a harness subagent tool call omits a non-empty `task` prompt string.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_HARNESS_SUBAGENT_EMPTY_TASK: &str =
    "subagent requires a non-empty `task` string";

/// JSON key `label` for `client_snapshot`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_LABEL: &str = "label";

/// JSON key `selector` for `client_snapshot`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_SELECTOR: &str = "selector";

/// JSON key `uri` for `client_peer_a2a`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_URI: &str = "uri";

/// JSON key `execution_target` for `client_create_thread`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_EXECUTION_TARGET: &str = "execution_target";

/// JSON key `message_id` for `client_session_control`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_MESSAGE_ID: &str = "message_id";

/// JSON key `auto_hide_chrome_on_scroll` for `client_update_preferences`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_AUTO_HIDE_CHROME_ON_SCROLL: &str = "auto_hide_chrome_on_scroll";

/// JSON key `reduced_motion` for `client_update_preferences`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_REDUCED_MOTION: &str = "reduced_motion";

/// JSON key `send_dispatch_mode` for `client_update_preferences`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_SEND_DISPATCH_MODE: &str = "send_dispatch_mode";

/// JSON key `default_left_pane_open` for `client_update_preferences`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_DEFAULT_LEFT_PANE_OPEN: &str = "default_left_pane_open";

/// JSON key `default_right_pane_open` for `client_update_preferences`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_DEFAULT_RIGHT_PANE_OPEN: &str = "default_right_pane_open";

/// JSON key `allowed_workspace_roots` for `client_update_preferences`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_ALLOWED_WORKSPACE_ROOTS: &str = "allowed_workspace_roots";

/// JSON key `sandbox_require_os_isolation` for `client_update_preferences`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_SANDBOX_REQUIRE_OS_ISOLATION: &str = "sandbox_require_os_isolation";

/// JSON key `hot_update_url` for `client_update_preferences`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_HOT_UPDATE_URL: &str = "hot_update_url";

/// JSON key `hot_update_project` for `client_update_preferences`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_HOT_UPDATE_PROJECT: &str = "hot_update_project";

/// JSON key `hot_update_channel` for `client_update_preferences`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const JKEY_HOT_UPDATE_CHANNEL: &str = "hot_update_channel";

/// Parameter description for `client_create_thread.execution_target`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_EXECUTION_TARGET: &str =
    "Optional execution target: local, remote:<pc_id>, or a paired PC identifier.";

/// Parameter description for `client_update_preferences.auto_hide_chrome_on_scroll`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_AUTO_HIDE_CHROME: &str =
    "Hide top header and bottom dock while scrolling downward in chat.";

/// Parameter description for `client_update_preferences.reduced_motion`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_REDUCED_MOTION: &str =
    "Reduce UI animations and transitions for accessibility.";

/// Parameter description for `client_update_preferences.send_dispatch_mode`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SEND_DISPATCH_MODE: &str =
    "Prompt dispatch mode while streaming: queue or interrupt.";

/// Parameter description for `client_update_preferences.default_left_pane_open`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_DEFAULT_LEFT_PANE_OPEN: &str =
    "Open the desktop left navigation sidebar by default on launch.";

/// Parameter description for `client_update_preferences.default_right_pane_open`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_DEFAULT_RIGHT_PANE_OPEN: &str =
    "Open the right Code Explorer pane by default on launch.";

/// Parameter description for `client_update_preferences.allowed_workspace_roots`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_ALLOWED_WORKSPACE_ROOTS: &str =
    "Optional allowlist of parent directory paths permitted as workspace roots.";

/// Parameter description for `client_update_preferences.sandbox_require_os_isolation`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SANDBOX_REQUIRE_OS_ISOLATION: &str =
    "Fail closed when native OS sandbox isolation is unavailable.";

/// Parameter description for `client_update_preferences.hot_update_url`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_HOT_UPDATE_URL: &str =
    "Hot-update server base URL (pass empty string to disconnect).";

/// Parameter description for `client_update_preferences.hot_update_project`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_HOT_UPDATE_PROJECT: &str = "Hot-update release project identifier.";

/// Parameter description for `client_update_preferences.hot_update_channel`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_HOT_UPDATE_CHANNEL: &str =
    "Hot-update release channel (for example stable or nightly).";

/// Parameter description for `client_voice_call.op`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_VOICE_CALL_OP: &str = "Operation: status, start, end, toggle_mute, toggle_speaker, minimize, restore, set_audio_route, set_endpointing, interrupt, flush_utterance, install_model, delete_model, toggle_camera, or toggle_screen_share.";

/// Parameter description for `client_voice_call.model_id`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_VOICE_MODEL_ID: &str =
    "Optional voice catalog model identifier for install_model or delete_model.";

/// Parameter description for `client_peer_a2a.op`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_PEER_A2A_OP: &str = "Operation: status, start_peer_host, stop_peer_host, disconnect_peer, probe_peer, pair_uri, remove_peer, start_a2a_server, stop_a2a_server, add_a2a_peer, remove_a2a_peer, or refresh_a2a_peers.";

/// Parameter description for `client_peer_a2a.uri`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_PEER_PAIR_URI: &str =
    "Optional pairing URI (euv-pair://v1?... or euv-agent://pair?...) for pair_uri.";

/// Parameter description for `client_session_control.op`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SESSION_CONTROL_OP: &str = "Operation: status, cancel_turn, retry, regenerate, attach_file, clear_logs, list_subagents, or set_max_subagents.";

/// Parameter description for `client_session_control.message_id`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SESSION_MESSAGE_ID: &str =
    "Optional target message identifier for retry or regenerate.";

/// Parameter description for `client_session_control.path`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SESSION_ATTACH_PATH: &str =
    "Optional local file path to attach to the active composer draft.";

/// Parameter description for `client_extensions.op`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_EXTENSIONS_OP: &str = "Operation: list_skills, load_skill, unload_skill, install_skill, uninstall_skill, list_mcp, probe_mcp, probe_all_mcp, refresh_plugins, pin_sidebar, unpin_sidebar, or uninstall_plugin.";

/// Parameter description for `client_extensions.id`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_EXTENSIONS_ID: &str =
    "Optional skill identifier, plugin/view identifier, or MCP server name.";

/// Parameter description for `client_extensions.scope`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_EXTENSIONS_SCOPE: &str =
    "Optional managed .agents skill scope: workspace or global.";

/// Parameter description for `client_extensions.url`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_EXTENSIONS_URL: &str =
    "Optional remote SKILL.md URL for install_skill.";

/// Parameter description for `client_extensions.content`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_EXTENSIONS_CONTENT: &str =
    "Optional raw SKILL.md Markdown content for local install_skill.";

/// Parameter description for `client_snapshot.op`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SNAPSHOT_OP: &str = "Operation: create, list, restore, or delete.";

/// Parameter description for `client_snapshot.label`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SNAPSHOT_LABEL: &str =
    "Optional descriptive label when creating a snapshot.";

/// Parameter description for `client_snapshot.selector`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_SNAPSHOT_SELECTOR: &str =
    "Optional snapshot id, unique prefix, latest, or 1-based index for restore or delete.";

/// Parameter description for `client_models_admin.op`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_MODELS_ADMIN_OP: &str = "Operation: fetch_models or test_connection.";

/// Parameter description for `client_models_admin.profile_id`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PARAM_DESC_MODELS_ADMIN_PROFILE_ID: &str =
    "Optional model profile identifier (defaults to the active model form draft).";
