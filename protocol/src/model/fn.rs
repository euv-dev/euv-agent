use super::*;

/// Returns the 8 canonical quick-fill provider presets (OpenAI, Codex Responses, Anthropic, Gemini, DeepSeek, OpenRouter, Ollama, Custom Gateway).
///
/// # Returns
///
/// - `Vec<ProviderPresetSpec>` - Ordered provider preset templates with zero hardcoded API keys.
#[must_use]
pub(crate) fn default_provider_presets() -> Vec<ProviderPresetSpec> {
    vec![
        ProviderPresetSpec::new(
            PRESET_ID_OPENAI.to_string(),
            PRESET_NAME_OPENAI.to_string(),
            ProviderWireApi::OpenAiChat,
            PRESET_URL_OPENAI.to_string(),
            PRESET_KEY_OPENAI.to_string(),
            PRESET_MODEL_OPENAI.to_string(),
        ),
        ProviderPresetSpec::new(
            PRESET_ID_CODEX.to_string(),
            PRESET_NAME_CODEX.to_string(),
            ProviderWireApi::OpenAiResponses,
            PRESET_URL_OPENAI.to_string(),
            PRESET_KEY_OPENAI.to_string(),
            PRESET_MODEL_CODEX.to_string(),
        ),
        ProviderPresetSpec::new(
            PRESET_ID_ANTHROPIC.to_string(),
            PRESET_NAME_ANTHROPIC.to_string(),
            ProviderWireApi::AnthropicMessages,
            PRESET_URL_ANTHROPIC.to_string(),
            PRESET_KEY_ANTHROPIC.to_string(),
            PRESET_MODEL_ANTHROPIC.to_string(),
        ),
        ProviderPresetSpec::new(
            PRESET_ID_GEMINI.to_string(),
            PRESET_NAME_GEMINI.to_string(),
            ProviderWireApi::GeminiGenerateContent,
            PRESET_URL_GEMINI.to_string(),
            PRESET_KEY_GEMINI.to_string(),
            PRESET_MODEL_GEMINI.to_string(),
        ),
        ProviderPresetSpec::new(
            PRESET_ID_DEEPSEEK.to_string(),
            PRESET_NAME_DEEPSEEK.to_string(),
            ProviderWireApi::OpenAiChat,
            PRESET_URL_DEEPSEEK.to_string(),
            PRESET_KEY_DEEPSEEK.to_string(),
            PRESET_MODEL_DEEPSEEK.to_string(),
        ),
        ProviderPresetSpec::new(
            PRESET_ID_OPENROUTER.to_string(),
            PRESET_NAME_OPENROUTER.to_string(),
            ProviderWireApi::OpenAiChat,
            PRESET_URL_OPENROUTER.to_string(),
            PRESET_KEY_OPENROUTER.to_string(),
            PRESET_MODEL_OPENROUTER.to_string(),
        ),
        ProviderPresetSpec::new(
            PRESET_ID_OLLAMA.to_string(),
            PRESET_NAME_OLLAMA.to_string(),
            ProviderWireApi::OpenAiChat,
            PRESET_URL_OLLAMA.to_string(),
            PRESET_KEY_OLLAMA.to_string(),
            PRESET_MODEL_OLLAMA.to_string(),
        ),
        ProviderPresetSpec::new(
            PRESET_ID_CUSTOM.to_string(),
            PRESET_NAME_CUSTOM.to_string(),
            ProviderWireApi::OpenAiChat,
            PRESET_URL_CUSTOM.to_string(),
            PRESET_KEY_CUSTOM.to_string(),
            PRESET_MODEL_CUSTOM.to_string(),
        ),
    ]
}

/// Extracts the referenced environment variable name when `raw_key` uses `{env:VAR_NAME}` or `$VAR_NAME` syntax.
///
/// # Arguments
///
/// - `&str` - Raw API key input stored in a model profile.
///
/// # Returns
///
/// - `Option<String>` - Environment variable name if `raw_key` is an env reference, or `None` for literal keys.
#[must_use]
pub(crate) fn parse_env_secret_reference(raw_key: &str) -> Option<String> {
    let trimmed: &str = raw_key.trim();
    if let Some(inner) = trimmed
        .strip_prefix(ENV_SECRET_PREFIX)
        .and_then(|rest: &str| rest.strip_suffix(ENV_SECRET_SUFFIX))
    {
        let name: &str = inner.trim();
        if !name.is_empty() {
            return Some(name.to_string());
        }
    }
    if let Some(var_name) = trimmed.strip_prefix('$') {
        let clean: &str = var_name.trim();
        if !clean.is_empty()
            && clean
                .chars()
                .all(|ch: char| ch.is_ascii_alphanumeric() || ch == '_')
        {
            return Some(clean.to_string());
        }
    }
    None
}
