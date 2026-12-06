/// Modal window title for Custom Model & Provider Configuration.
pub const MOD_MODAL_TITLE: &str = "Custom Models & Providers";

/// Section title for quick-fill mainstream provider presets.
pub const MOD_SEC_PRESETS_TITLE: &str = "Quick Provider Presets";

/// Section subtitle explaining zero hardcoded keys and 1-click preset fill.
pub const MOD_SEC_PRESETS_SUB: &str = "Pick a template or import existing Codex / OpenCode / Cline configs, then enter your API Key or {env:VAR} reference";

/// Button label importing local Codex, OpenCode, and Cline provider configurations.
pub const MOD_BTN_IMPORT: &str = "Import Codex / OpenCode";

/// Section title for user-saved custom model profiles.
pub const MOD_SEC_SAVED_TITLE: &str = "Saved Custom Profiles";

/// Section subtitle for saved profiles stored in `~/.euv-agent/models.json`.
pub const MOD_SEC_SAVED_SUB: &str =
    "Persisted locally in ~/.euv-agent/models.json and synced to the chat model selector";

/// Empty-state heading when no custom model profiles have been saved yet.
pub const MOD_EMPTY_TITLE: &str = "No custom model configured yet";

/// Empty-state description guiding the user to save their first custom model.
pub const MOD_EMPTY_DESC: &str = "Select a preset above or fill any OpenAI-compatible, Codex Responses, Anthropic, or Gemini endpoint below and click Save & Activate";

/// Section title for the Custom Model Profile Editor form.
pub const MOD_SEC_EDITOR_TITLE: &str = "Configure Provider & Model";

/// Section subtitle explaining Base URL, secret env refs, and model discovery.
pub const MOD_SEC_EDITOR_SUB: &str = "Supports OpenAI Chat (/chat/completions), Codex Responses (/responses), Anthropic (/v1/messages), Gemini, Ollama, and custom proxies";

/// Field label for profile unique identifier.
pub const MOD_FIELD_ID_LABEL: &str = "Profile ID";

/// Field placeholder for profile unique identifier.
pub const MOD_FIELD_ID_PLACEHOLDER: &str = "e.g. my-deepseek, ollama-local, corp-gateway";

/// Field label for profile display name.
pub const MOD_FIELD_NAME_LABEL: &str = "Display Name";

/// Field placeholder for profile display name.
pub const MOD_FIELD_NAME_PLACEHOLDER: &str = "e.g. DeepSeek, My OpenAI Relay, Local Ollama";

/// Setting row label for upstream wire API selector.
pub const MOD_ROW_WIRE_LABEL: &str = "Wire Protocol";

/// Setting row description for wire API selector.
pub const MOD_ROW_WIRE_DESC: &str = "Matches provider request format (OpenAI Chat works for DeepSeek, OpenRouter, Ollama, vLLM, LM Studio)";

/// Field label for provider Base URL.
pub const MOD_FIELD_URL_LABEL: &str = "API Base URL";

/// Field placeholder for provider Base URL.
pub const MOD_FIELD_URL_PLACEHOLDER: &str =
    "https://api.openai.com/v1 or http://127.0.0.1:11434/v1";

/// Field label for API Key or environment variable reference.
pub const MOD_FIELD_KEY_LABEL: &str = "API Key (or {env:VAR_NAME})";

/// Field placeholder for API Key input.
pub const MOD_FIELD_KEY_PLACEHOLDER: &str = "sk-... or {env:OPENAI_API_KEY}";

/// Field label for upstream Model ID.
pub const MOD_FIELD_MODEL_LABEL: &str = "Model ID";

/// Field placeholder for upstream Model ID.
pub const MOD_FIELD_MODEL_PLACEHOLDER: &str =
    "e.g. gpt-5, claude-sonnet-4-5, deepseek-chat, qwen2.5-coder:14b";

/// Field label for maximum output tokens.
pub const MOD_FIELD_MAX_TOK_LABEL: &str = "Max Output Tokens";

/// Field placeholder for maximum output tokens.
pub const MOD_FIELD_MAX_TOK_PLACEHOLDER: &str = "8192";

/// Field label for sampling temperature.
pub const MOD_FIELD_TEMP_LABEL: &str = "Temperature (0.0 - 2.0)";

/// Field placeholder for sampling temperature.
pub const MOD_FIELD_TEMP_PLACEHOLDER: &str = "0.20";

/// Setting row label for reasoning effort selector.
pub const MOD_ROW_EFFORT_LABEL: &str = "Reasoning Effort";

/// Setting row description for reasoning effort selector.
pub const MOD_ROW_EFFORT_DESC: &str =
    "Optional reasoning budget forwarded to reasoning-capable endpoints";

/// Primary button label saving and activating the edited custom model profile.
pub const MOD_BTN_SAVE: &str = "Save & Activate";

/// Outline button label querying the provider `/models` discovery endpoint.
pub const MOD_BTN_FETCH: &str = "Fetch Models";

/// Outline button label testing connectivity and authentication latency.
pub const MOD_BTN_TEST: &str = "Test Connection";

/// Profile list button label activating a saved profile.
pub const MOD_BTN_USE: &str = "Use";

/// Profile list badge label indicating the active profile.
pub const MOD_BADGE_ACTIVE: &str = "Active";

/// Profile list button label loading a saved profile into the editor form.
pub const MOD_BTN_EDIT: &str = "Edit";

/// Profile list button label deleting a saved profile.
pub const MOD_BTN_DELETE: &str = "Delete";

/// Section title for discovered `/models` quick-pick chips.
pub const MOD_SEC_DISCOVERED_TITLE: &str = "Discovered Provider Models";

/// Section subtitle for discovered `/models` quick-pick chips.
pub const MOD_SEC_DISCOVERED_SUB: &str =
    "Click any model ID returned by GET /models to apply it to the form";

/// Alert heading for model configuration status feedback.
pub const MOD_STATUS_TITLE: &str = "Model Configuration Status";
