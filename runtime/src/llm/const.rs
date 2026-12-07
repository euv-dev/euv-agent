/// User home subdirectory storing persistent `euv-agent` custom model configurations.
pub const AGENT_CONFIG_DIR_NAME: &str = ".euv-agent";

/// Filename storing custom model and provider profiles JSON.
pub const MODEL_CONFIG_FILE_NAME: &str = "models.json";

/// Temporary filename extension used for atomic model config writes.
pub const CONFIG_TMP_EXT: &str = "json.tmp";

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

/// Maximum iterative tool-calling rounds per single agent turn preventing runaway loops.
pub const MAX_AGENT_TOOL_STEPS: usize = 8;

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

/// Tool name searching workspace code for a text pattern.
pub const TOOL_SEARCH_FILES: &str = "search_files";

/// Tool name executing a shell command under active Permission/YOLO policy.
pub const TOOL_RUN_COMMAND: &str = "run_command";

/// Tool name cloning a Git repository under active Permission/YOLO policy.
pub const TOOL_GIT_CLONE: &str = "git_clone";

/// Tool name lazily loading a discovered Tier 0 skill into Tier 1.
pub const TOOL_LOAD_SKILL: &str = "load_skill";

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

/// Tool schema description for `search_files`.
pub const TOOL_DESC_SEARCH_FILES: &str = "Search workspace source files for a literal text query.";

/// Tool schema description for `run_command`.
pub const TOOL_DESC_RUN_COMMAND: &str =
    "Execute a shell command inside the workspace respecting Permission/YOLO policy.";

/// Tool schema description for `git_clone`.
pub const TOOL_DESC_GIT_CLONE: &str = "Clone a Git repository into the active workspace.";

/// Tool schema description for `load_skill`.
pub const TOOL_DESC_LOAD_SKILL: &str =
    "Load a discovered Tier 0 external skill body into Tier 1 on demand.";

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

/// JSON key `temperature`.
pub const JKEY_TEMPERATURE: &str = "temperature";

/// JSON key `tools`.
pub const JKEY_TOOLS: &str = "tools";

/// JSON key `reasoning_effort`.
pub const JKEY_REASONING_EFFORT: &str = "reasoning_effort";

/// JSON key `max_output_tokens`.
pub const JKEY_MAX_OUTPUT_TOKENS: &str = "max_output_tokens";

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

/// JSON key `generationConfig`.
pub const JKEY_GENERATION_CONFIG: &str = "generationConfig";

/// JSON key `maxOutputTokens`.
pub const JKEY_MAX_OUTPUT_TOKENS_CAMEL: &str = "maxOutputTokens";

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
