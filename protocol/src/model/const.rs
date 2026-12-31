/// Default context window token limit for newly created custom model profiles.
pub const DEFAULT_MODEL_CONTEXT_WINDOW: u32 = 128_000;

/// Minimum allowed context window token limit for a custom model profile (`4,096`).
pub const MIN_MODEL_CONTEXT_WINDOW: u32 = 4_096;

/// Maximum allowed context window token limit for a custom model profile (`2,000,000`).
pub const MAX_MODEL_CONTEXT_WINDOW: u32 = 2_000_000;

/// Default starter `max_tokens` request parameter seeded for Anthropic Messages profiles.
pub const DEFAULT_MODEL_MAX_TOKENS: u32 = 8192;

/// Request parameter key for standard output token caps (`max_tokens`).
pub const PARAM_KEY_MAX_TOKENS: &str = "max_tokens";

/// Request parameter key for OpenAI reasoning/GPT-5 output token caps (`max_completion_tokens`).
pub const PARAM_KEY_MAX_COMPLETION_TOKENS: &str = "max_completion_tokens";

/// Request parameter key for OpenAI Responses output token caps (`max_output_tokens`).
pub const PARAM_KEY_MAX_OUTPUT_TOKENS: &str = "max_output_tokens";

/// Nested Gemini object key holding output token and sampling settings (`generationConfig`).
pub const PARAM_KEY_GEMINI_GENERATION_CONFIG: &str = "generationConfig";

/// Nested Gemini leaf key holding maximum output tokens (`maxOutputTokens`).
pub const PARAM_KEY_GEMINI_MAX_OUTPUT_TOKENS_LEAF: &str = "maxOutputTokens";

/// Request parameter key for sampling temperature (`temperature`).
pub const PARAM_KEY_TEMPERATURE: &str = "temperature";

/// Request parameter key for OpenAI Chat reasoning effort (`reasoning_effort`).
pub const PARAM_KEY_REASONING_EFFORT: &str = "reasoning_effort";

/// Dot-path request parameter key for OpenAI Responses reasoning effort (`reasoning.effort`).
pub const PARAM_KEY_RESPONSES_REASONING_EFFORT: &str = "reasoning.effort";

/// Dot-path request parameter key for Gemini output token caps (`generationConfig.maxOutputTokens`).
pub const PARAM_KEY_GEMINI_MAX_OUTPUT_TOKENS: &str = "generationConfig.maxOutputTokens";

/// Dot-path request parameter key for Gemini sampling temperature (`generationConfig.temperature`).
pub const PARAM_KEY_GEMINI_TEMPERATURE: &str = "generationConfig.temperature";

/// Wire API identifier for OpenAI-compatible `/v1/chat/completions`.
pub const WIRE_API_OPENAI_CHAT: &str = "openai_chat";

/// Wire API identifier for OpenAI/Codex `/v1/responses`.
pub const WIRE_API_OPENAI_RESPONSES: &str = "openai_responses";

/// Wire API identifier for Anthropic `/v1/messages`.
pub const WIRE_API_ANTHROPIC_MESSAGES: &str = "anthropic_messages";

/// Wire API identifier for Gemini `generateContent`.
pub const WIRE_API_GEMINI_GENERATE: &str = "gemini_generate";

/// Display label for OpenAI Chat Completions wire protocol.
pub const WIRE_LABEL_OPENAI_CHAT: &str = "OpenAI Chat";

/// Display label for OpenAI Responses (Codex) wire protocol.
pub const WIRE_LABEL_OPENAI_RESPONSES: &str = "Responses";

/// Display label for Anthropic Messages wire protocol.
pub const WIRE_LABEL_ANTHROPIC_MESSAGES: &str = "Anthropic";

/// Display label for Gemini GenerateContent wire protocol.
pub const WIRE_LABEL_GEMINI_GENERATE: &str = "Gemini";

/// Environment variable secret reference prefix (`{env:VAR_NAME}`).
pub const ENV_SECRET_PREFIX: &str = "{env:";

/// Environment variable secret reference suffix (`}`).
pub const ENV_SECRET_SUFFIX: &str = "}";

/// Preset identifier for OpenAI Chat Completions.
pub const PRESET_ID_OPENAI: &str = "openai";

/// Preset display name for OpenAI.
pub const PRESET_NAME_OPENAI: &str = "OpenAI";

/// Preset default Base URL for OpenAI.
pub const PRESET_URL_OPENAI: &str = "https://api.openai.com/v1";

/// Preset default API key env reference for OpenAI.
pub const PRESET_KEY_OPENAI: &str = "{env:OPENAI_API_KEY}";

/// Preset suggested model placeholder for OpenAI.
pub const PRESET_MODEL_OPENAI: &str = "gpt-5";

/// Preset identifier for Codex Responses API.
pub const PRESET_ID_CODEX: &str = "codex-responses";

/// Preset display name for Codex Responses API.
pub const PRESET_NAME_CODEX: &str = "Codex (Responses)";

/// Preset suggested model placeholder for Codex Responses API.
pub const PRESET_MODEL_CODEX: &str = "gpt-5-codex";

/// Preset identifier for Anthropic Claude.
pub const PRESET_ID_ANTHROPIC: &str = "anthropic";

/// Preset display name for Anthropic.
pub const PRESET_NAME_ANTHROPIC: &str = "Anthropic";

/// Preset default Base URL for Anthropic.
pub const PRESET_URL_ANTHROPIC: &str = "https://api.anthropic.com";

/// Preset default API key env reference for Anthropic.
pub const PRESET_KEY_ANTHROPIC: &str = "{env:ANTHROPIC_API_KEY}";

/// Preset suggested model placeholder for Anthropic.
pub const PRESET_MODEL_ANTHROPIC: &str = "claude-sonnet-4-5";

/// Preset identifier for Google Gemini.
pub const PRESET_ID_GEMINI: &str = "gemini";

/// Preset display name for Google Gemini.
pub const PRESET_NAME_GEMINI: &str = "Gemini";

/// Preset default Base URL for Google Gemini.
pub const PRESET_URL_GEMINI: &str = "https://generativelanguage.googleapis.com/v1beta";

/// Preset default API key env reference for Google Gemini.
pub const PRESET_KEY_GEMINI: &str = "{env:GEMINI_API_KEY}";

/// Preset suggested model placeholder for Google Gemini.
pub const PRESET_MODEL_GEMINI: &str = "gemini-2.5-pro";

/// Preset identifier for DeepSeek.
pub const PRESET_ID_DEEPSEEK: &str = "deepseek";

/// Preset display name for DeepSeek.
pub const PRESET_NAME_DEEPSEEK: &str = "DeepSeek";

/// Preset default Base URL for DeepSeek.
pub const PRESET_URL_DEEPSEEK: &str = "https://api.deepseek.com/v1";

/// Preset default API key env reference for DeepSeek.
pub const PRESET_KEY_DEEPSEEK: &str = "{env:DEEPSEEK_API_KEY}";

/// Preset suggested model placeholder for DeepSeek.
pub const PRESET_MODEL_DEEPSEEK: &str = "deepseek-chat";

/// Preset identifier for OpenRouter.
pub const PRESET_ID_OPENROUTER: &str = "openrouter";

/// Preset display name for OpenRouter.
pub const PRESET_NAME_OPENROUTER: &str = "OpenRouter";

/// Preset default Base URL for OpenRouter.
pub const PRESET_URL_OPENROUTER: &str = "https://openrouter.ai/api/v1";

/// Preset default API key env reference for OpenRouter.
pub const PRESET_KEY_OPENROUTER: &str = "{env:OPENROUTER_API_KEY}";

/// Preset suggested model placeholder for OpenRouter.
pub const PRESET_MODEL_OPENROUTER: &str = "anthropic/claude-sonnet-4.5";

/// Preset identifier for local Ollama.
pub const PRESET_ID_OLLAMA: &str = "ollama";

/// Preset display name for local Ollama.
pub const PRESET_NAME_OLLAMA: &str = "Ollama Local";

/// Preset default Base URL for local Ollama.
pub const PRESET_URL_OLLAMA: &str = "http://127.0.0.1:11434/v1";

/// Preset default API key placeholder for local Ollama.
pub const PRESET_KEY_OLLAMA: &str = "ollama";

/// Preset suggested model placeholder for local Ollama.
pub const PRESET_MODEL_OLLAMA: &str = "qwen2.5-coder:14b";

/// Preset identifier for custom OpenAI-compatible gateway.
pub const PRESET_ID_CUSTOM: &str = "custom-openai";

/// Preset display name for custom OpenAI-compatible gateway.
pub const PRESET_NAME_CUSTOM: &str = "Custom Gateway";

/// Preset default Base URL placeholder for custom OpenAI-compatible gateway.
pub const PRESET_URL_CUSTOM: &str = "https://api.example.com/v1";

/// Preset default API key placeholder for custom OpenAI-compatible gateway.
pub const PRESET_KEY_CUSTOM: &str = "";

/// Preset suggested model placeholder for custom OpenAI-compatible gateway.
pub const PRESET_MODEL_CUSTOM: &str = "custom-model-id";

/// Error returned when a custom model profile lacks a valid identifier or name.
pub const ERR_MODEL_EMPTY_ID: &str = "model profile id and name must not be empty";

/// Error returned when a custom model profile has an empty or non-HTTP(S) base URL.
pub const ERR_MODEL_INVALID_URL: &str = "provider base URL must start with http:// or https://";

/// Error returned when a custom model profile has an empty model identifier.
pub const ERR_MODEL_EMPTY_MODEL_ID: &str = "model ID must not be empty";

/// Default reasoning effort string label for `Default`.
pub const EFFORT_LABEL_DEFAULT: &str = "default";

/// Reasoning effort string label for `Low`.
pub const EFFORT_LABEL_LOW: &str = "low";

/// Reasoning effort string label for `Medium`.
pub const EFFORT_LABEL_MEDIUM: &str = "medium";

/// Reasoning effort string label for `High`.
pub const EFFORT_LABEL_HIGH: &str = "high";

/// Compact category badge label for skill activation records.
pub const CALL_CAT_BADGE_SKILL: &str = "SKILL";

/// Compact category badge label for MCP server tool invocations.
pub const CALL_CAT_BADGE_MCP: &str = "MCP";

/// Compact category badge label for built-in and plugin tool calls.
pub const CALL_CAT_BADGE_TOOL: &str = "TOOL";

/// Compact category badge label for host client-control actions.
pub const CALL_CAT_BADGE_CLIENT: &str = "CLIENT";

/// Human-readable category display name for skill loads.
pub const CALL_CAT_DISPLAY_SKILL: &str = "Skill Load";

/// Human-readable category display name for MCP calls.
pub const CALL_CAT_DISPLAY_MCP: &str = "MCP Call";

/// Human-readable category display name for workspace/plugin tool calls.
pub const CALL_CAT_DISPLAY_TOOL: &str = "Tool Call";

/// Human-readable category display name for host client-control calls.
pub const CALL_CAT_DISPLAY_CLIENT: &str = "Client Control";

/// Compact status badge label for an in-flight call.
pub const CALL_STATUS_BADGE_RUNNING: &str = "Running";

/// Compact status badge label for a succeeded call.
pub const CALL_STATUS_BADGE_OK: &str = "OK";

/// Compact status badge label for a failed call.
pub const CALL_STATUS_BADGE_ERR: &str = "Err";

/// Compact status badge label for a call awaiting permission approval.
pub const CALL_STATUS_BADGE_APPROVAL: &str = "Approval";

/// Compact status badge label for a call cancelled by the user before completion.
pub const CALL_STATUS_BADGE_CANCELLED: &str = "Cancelled";

/// Canonical source label for built-in runtime workspace tools.
pub const CALL_SOURCE_BUILTIN: &str = "builtin";

/// Canonical source label for plugin-contributed tools.
pub const CALL_SOURCE_PLUGIN: &str = "plugin";

/// Canonical source label for native client-control host tools.
pub const CALL_SOURCE_CLIENT: &str = "client";

/// Canonical source label for progressive skill loads.
pub const CALL_SOURCE_SKILL: &str = "skill";

/// Canonical block kind label for visible model thinking blocks (`"thinking"`).
pub const THINKING_BLOCK_KIND_THINKING: &str = "thinking";

/// Canonical block kind label for opaque redacted thinking blocks (`"redacted_thinking"`).
pub const THINKING_BLOCK_KIND_REDACTED: &str = "redacted_thinking";

/// MIME type prefix identifying raster or vector image attachments (`"image/"`).
pub const MEDIA_MIME_IMAGE_PREFIX: &str = "image/";

/// MIME type prefix identifying video attachments (`"video/"`).
pub const MEDIA_MIME_VIDEO_PREFIX: &str = "video/";

/// MIME type prefix identifying audio attachments (`"audio/"`).
pub const MEDIA_MIME_AUDIO_PREFIX: &str = "audio/";

/// MIME type identifying PDF document attachments (`"application/pdf"`).
pub const MEDIA_MIME_PDF: &str = "application/pdf";

/// Compact uppercase media badge for image attachments.
pub const MEDIA_BADGE_IMG: &str = "IMG";

/// Compact uppercase media badge for video attachments.
pub const MEDIA_BADGE_VID: &str = "VID";

/// Compact uppercase media badge for audio attachments.
pub const MEDIA_BADGE_AUD: &str = "AUD";

/// Compact uppercase media badge for PDF document attachments.
pub const MEDIA_BADGE_PDF: &str = "PDF";

/// Compact uppercase media badge for generic file attachments.
pub const MEDIA_BADGE_FILE: &str = "FILE";

pub(crate) const PROFILE_FIELD_ID: &str = "id";
pub(crate) const PROFILE_FIELD_NAME: &str = "name";
pub(crate) const PROFILE_FIELD_WIRE_API: &str = "wire_api";
pub(crate) const PROFILE_FIELD_BASE_URL: &str = "base_url";
pub(crate) const PROFILE_FIELD_API_KEY: &str = "api_key";
pub(crate) const PROFILE_FIELD_MODEL_ID: &str = "model_id";
pub(crate) const PROFILE_FIELD_AVAILABLE_MODELS: &str = "available_models";
pub(crate) const PROFILE_FIELD_CONTEXT_WINDOW: &str = "context_window";
pub(crate) const PROFILE_FIELD_REQUEST_PARAMS: &str = "request_params";
pub(crate) const PROFILE_FIELD_CUSTOM_HEADERS: &str = "custom_headers";
pub(crate) const PROFILE_FIELD_PRICING: &str = "pricing";
pub(crate) const OPENAI_API_HOST_MARKER: &str = "api.openai.com";
pub(crate) const OPENAI_COMPLETION_TOKENS_MODEL_PREFIXES: [&str; 4] = ["gpt-5", "o1", "o3", "o4"];
