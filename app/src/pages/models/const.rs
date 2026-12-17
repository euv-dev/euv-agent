/// Modal window title for Custom Model configuration.
pub const MOD_MODAL_TITLE: &str = "Models";

/// Section title for user-saved custom model profiles.
pub const MOD_SEC_SAVED_TITLE: &str = "Profiles";

/// Section subtitle for saved profiles stored in `~/.euv-agent/config.json`.
pub const MOD_SEC_SAVED_SUB: &str = "~/.euv-agent/config.json";

/// Empty-state heading when no custom model profiles have been saved yet.
pub const MOD_EMPTY_TITLE: &str = "No model configured";

/// Empty-state description guiding the user to save their first custom model.
pub const MOD_EMPTY_DESC: &str = "Add Base URL, Model ID, and API Key below.";

/// Section title for the atomic model profile editor form.
pub const MOD_SEC_EDITOR_TITLE: &str = "Endpoint";

/// Section subtitle explaining Base URL, secret env refs, and model discovery.
pub const MOD_SEC_EDITOR_SUB: &str = "OpenAI, Anthropic, Ollama & custom proxies";

/// Field label for profile unique identifier.
pub const MOD_FIELD_ID_LABEL: &str = "ID";

/// Field placeholder for profile unique identifier.
pub const MOD_FIELD_ID_PLACEHOLDER: &str = "deepseek / ollama-local";

/// Field label for profile display name.
pub const MOD_FIELD_NAME_LABEL: &str = "Name";

/// Field placeholder for profile display name.
pub const MOD_FIELD_NAME_PLACEHOLDER: &str = "DeepSeek / Local Ollama";

/// Setting row label for upstream wire API selector.
pub const MOD_ROW_WIRE_LABEL: &str = "Protocol";

/// Setting row description for wire API selector.
pub const MOD_ROW_WIRE_DESC: &str = "Provider wire API format";

/// Field label for provider Base URL.
pub const MOD_FIELD_URL_LABEL: &str = "Base URL";

/// Field placeholder for provider Base URL.
pub const MOD_FIELD_URL_PLACEHOLDER: &str = "https://api.openai.com/v1";

/// Field label for API Key or environment variable reference.
pub const MOD_FIELD_KEY_LABEL: &str = "API Key";

/// Field placeholder for API Key input.
pub const MOD_FIELD_KEY_PLACEHOLDER: &str = "sk-... or {env:OPENAI_API_KEY}";

/// Field label for upstream Model ID.
pub const MOD_FIELD_MODEL_LABEL: &str = "Model ID";

/// Field placeholder for upstream Model ID.
pub const MOD_FIELD_MODEL_PLACEHOLDER: &str = "gpt-5 / claude-sonnet-4-5 / deepseek-chat";

/// Field label for model context window token capacity.
pub const MOD_FIELD_CTX_WIN_LABEL: &str = "Context Window";

/// Field placeholder for model context window token capacity.
pub const MOD_FIELD_CTX_WIN_PLACEHOLDER: &str = "128000";

/// Field label for maximum output tokens.
pub const MOD_FIELD_MAX_TOK_LABEL: &str = "Max Tokens";

/// Field placeholder for maximum output tokens.
pub const MOD_FIELD_MAX_TOK_PLACEHOLDER: &str = "8192";

/// Field label for sampling temperature.
pub const MOD_FIELD_TEMP_LABEL: &str = "Temperature";

/// Field placeholder for sampling temperature.
pub const MOD_FIELD_TEMP_PLACEHOLDER: &str = "0.20";

/// Setting row label for reasoning effort selector.
pub const MOD_ROW_EFFORT_LABEL: &str = "Reasoning";

/// Setting row description for reasoning effort selector.
pub const MOD_ROW_EFFORT_DESC: &str = "Reasoning effort budget";

/// Primary button label opening an empty custom model editor form.
pub const MOD_BTN_ADD: &str = "+ Add Model";

/// Accessible label closing the custom model editor form.
pub const MOD_BTN_CLOSE_EDITOR: &str = "Close Model Editor";

/// Primary button label saving and activating the edited custom model profile.
pub const MOD_BTN_SAVE: &str = "Save";

/// Accessible label for the icon button querying the provider `/models` discovery endpoint.
pub const MOD_BTN_FETCH: &str = "Fetch Models";

/// Accessible label for the icon button testing connectivity and authentication latency.
pub const MOD_BTN_TEST: &str = "Test Connection";

/// Profile list button label activating a saved profile.
pub const MOD_BTN_USE: &str = "Use";

/// Profile list badge label indicating the active profile.
pub const MOD_BADGE_ACTIVE: &str = "Active";

/// Accessible label for the profile icon button loading a saved profile into the editor form.
pub const MOD_BTN_EDIT: &str = "Edit Profile";

/// Accessible label for the profile icon button deleting a saved profile.
pub const MOD_BTN_DELETE: &str = "Delete Profile";

/// Section title for discovered `/models` quick-pick chips.
pub const MOD_SEC_DISCOVERED_TITLE: &str = "Discovered";

/// Section subtitle for discovered `/models` quick-pick chips.
pub const MOD_SEC_DISCOVERED_SUB: &str = "Pick a model ID";

/// Alert heading for model configuration status feedback.
pub const MOD_STATUS_TITLE: &str = "Status";

/// Disclosure title collapsing secondary numeric and reasoning model tuning controls.
pub const MOD_ADV_TUNING_TITLE: &str = "Advanced Tuning (Context, Tokens, Temp & Reasoning)";

/// Error substring token detecting failed probe/fetch messages.
pub(crate) const MOD_ERR_TOK_FAILED: &str = "failed";

/// Error substring token detecting HTTP status errors.
pub(crate) const MOD_ERR_TOK_HTTP: &str = "HTTP ";

/// Error substring token detecting validation errors.
pub(crate) const MOD_ERR_TOK_MUST: &str = "must ";

/// Compact square icon button edge size inside Models modal action bars matching the unified 30px compact rhythm.
pub(crate) const MOD_ICON_BTN_PX: f32 = 30.0;

/// Minimum flex-basis width in logical pixels for paired inputs before wrapping into a clean 1-column mobile stack.
pub(crate) const MOD_PAIR_FIELD_MIN_PX: f32 = 160.0;
