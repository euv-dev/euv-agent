use super::*;

/// Serialization, label, and parsing helpers for [`ProviderWireApi`].
impl ProviderWireApi {
    /// Returns the human-readable UI label for this wire protocol.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Compact wire protocol label.
    #[must_use]
    pub fn display_label(&self) -> &'static str {
        match self {
            Self::OpenAiChat => WIRE_LABEL_OPENAI_CHAT,
            Self::OpenAiResponses => WIRE_LABEL_OPENAI_RESPONSES,
            Self::AnthropicMessages => WIRE_LABEL_ANTHROPIC_MESSAGES,
            Self::GeminiGenerateContent => WIRE_LABEL_GEMINI_GENERATE,
        }
    }

    /// Returns the canonical snake-case wire identifier string.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical identifier string.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::OpenAiChat => WIRE_API_OPENAI_CHAT,
            Self::OpenAiResponses => WIRE_API_OPENAI_RESPONSES,
            Self::AnthropicMessages => WIRE_API_ANTHROPIC_MESSAGES,
            Self::GeminiGenerateContent => WIRE_API_GEMINI_GENERATE,
        }
    }

    /// Parses a wire API string from user config (Codex, OpenCode, or Cline aliases).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw wire protocol identifier string.
    ///
    /// # Returns
    ///
    /// - `Self` - Matched wire protocol (defaults to `OpenAiChat`).
    #[must_use]
    pub fn from_str_loose(raw: &str) -> Self {
        let lower: String = raw.trim().to_ascii_lowercase();
        if lower.contains("response") {
            Self::OpenAiResponses
        } else if lower.contains("anthropic") || lower.contains("claude") {
            Self::AnthropicMessages
        } else if lower.contains("gemini") || lower.contains("google") {
            Self::GeminiGenerateContent
        } else {
            Self::OpenAiChat
        }
    }
}

/// Parsing and display helpers for [`ReasoningEffort`].
impl ReasoningEffort {
    /// Returns the lowercase wire label for this reasoning effort tier.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Lowercase effort string.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Default => EFFORT_LABEL_DEFAULT,
            Self::Low => EFFORT_LABEL_LOW,
            Self::Medium => EFFORT_LABEL_MEDIUM,
            Self::High => EFFORT_LABEL_HIGH,
        }
    }

    /// Parses a user-supplied reasoning effort string loosely.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw effort string (`low`, `medium`, `high`, or `default`).
    ///
    /// # Returns
    ///
    /// - `Self` - Parsed reasoning effort tier.
    #[must_use]
    pub fn from_str_loose(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            EFFORT_LABEL_LOW => Self::Low,
            EFFORT_LABEL_MEDIUM => Self::Medium,
            EFFORT_LABEL_HIGH => Self::High,
            _ => Self::Default,
        }
    }
}

/// Validation and factory helpers for [`ModelProviderProfile`].
impl ModelProviderProfile {
    /// Creates a new custom profile initialized with sensible default context, token, and temperature limits.
    ///
    /// # Arguments
    ///
    /// - `String` - Unique profile ID.
    /// - `String` - Display name.
    /// - `ProviderWireApi` - Upstream wire protocol.
    /// - `String` - Provider Base URL.
    /// - `String` - Raw API key or `{env:VAR}` reference.
    /// - `String` - Upstream model ID.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready-to-use profile populated with default generation limits.
    #[must_use]
    pub fn with_defaults(
        id: String,
        name: String,
        wire_api: ProviderWireApi,
        base_url: String,
        api_key: String,
        model_id: String,
    ) -> Self {
        let mut profile: Self = Self::new(id, name, wire_api, base_url, api_key, model_id);
        profile.set_context_window(DEFAULT_MODEL_CONTEXT_WINDOW);
        profile.set_max_tokens(DEFAULT_MODEL_MAX_TOKENS);
        profile.set_temperature(DEFAULT_MODEL_TEMPERATURE);
        profile
    }

    /// Validates required fields (`id`, `name`, HTTP(S) `base_url`, and `model_id`).
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when valid or a human-readable validation message.
    pub fn validate(&self) -> Result<(), String> {
        if self.get_id().trim().is_empty() || self.get_name().trim().is_empty() {
            return Err(ERR_MODEL_EMPTY_ID.to_string());
        }
        let trimmed_url: &str = self.get_base_url().trim();
        let valid_scheme: bool =
            trimmed_url.starts_with("http://") || trimmed_url.starts_with("https://");
        if !valid_scheme {
            return Err(ERR_MODEL_INVALID_URL.to_string());
        }
        if self.get_model_id().trim().is_empty() {
            return Err(ERR_MODEL_EMPTY_MODEL_ID.to_string());
        }
        Ok(())
    }

    /// Returns the normalized base URL stripped of any trailing slash.
    ///
    /// # Returns
    ///
    /// - `String` - Normalized base URL string.
    #[must_use]
    pub fn normalized_base_url(&self) -> String {
        self.get_base_url().trim().trim_end_matches('/').to_string()
    }
}

/// Profile CRUD and lookup operations for [`ModelConfigStore`].
impl ModelConfigStore {
    /// Returns the active [`ModelProviderProfile`] if one is configured and selected.
    ///
    /// # Returns
    ///
    /// - `Option<&ModelProviderProfile>` - Currently active custom model profile.
    #[must_use]
    pub fn active_profile(&self) -> Option<&ModelProviderProfile> {
        let active_id: &str = self.get_active_profile_id().as_str();
        if !active_id.is_empty()
            && let Some(found) = self
                .get_profiles()
                .iter()
                .find(|entry: &&ModelProviderProfile| entry.get_id().as_str() == active_id)
        {
            return Some(found);
        }
        self.get_profiles().first()
    }

    /// Inserts or replaces `profile` by ID and optionally makes it the active profile.
    ///
    /// # Arguments
    ///
    /// - `ModelProviderProfile` - Validated profile to insert or update.
    /// - `bool` - When `true`, sets `active_profile_id` to this profile's ID.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Validation error if the profile is malformed.
    pub fn upsert_profile(
        &mut self,
        profile: ModelProviderProfile,
        activate: bool,
    ) -> Result<(), String> {
        profile.validate()?;
        let target_id: String = profile.get_id().clone();
        let profiles: &mut Vec<ModelProviderProfile> = self.get_mut_profiles();
        if let Some(existing) = profiles
            .iter_mut()
            .find(|entry: &&mut ModelProviderProfile| entry.get_id().as_str() == target_id.as_str())
        {
            *existing = profile;
        } else {
            profiles.push(profile);
        }
        if activate || self.get_active_profile_id().is_empty() {
            self.set_active_profile_id(target_id);
        }
        Ok(())
    }

    /// Removes the profile matching `profile_id` and updates `active_profile_id` cleanly if removed.
    ///
    /// # Arguments
    ///
    /// - `&str` - Profile identifier to delete.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if a profile was deleted.
    pub fn remove_profile(&mut self, profile_id: &str) -> bool {
        let before: usize = self.get_profiles().len();
        self.get_mut_profiles()
            .retain(|entry: &ModelProviderProfile| entry.get_id().as_str() != profile_id);
        let removed: bool = self.get_profiles().len() < before;
        if removed && self.get_active_profile_id().as_str() == profile_id {
            let next_id: String = self
                .get_profiles()
                .first()
                .map(|entry: &ModelProviderProfile| entry.get_id().clone())
                .unwrap_or_default();
            self.set_active_profile_id(next_id);
        }
        removed
    }

    /// Selects a saved profile by ID or name (case-insensitive).
    ///
    /// # Arguments
    ///
    /// - `&str` - Profile ID or display name.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching profile was activated.
    pub fn select_profile(&mut self, query: &str) -> bool {
        let trimmed: &str = query.trim();
        if let Some(found) = self
            .get_profiles()
            .iter()
            .find(|entry: &&ModelProviderProfile| {
                entry.get_id().eq_ignore_ascii_case(trimmed)
                    || entry.get_name().eq_ignore_ascii_case(trimmed)
            })
        {
            let next_id: String = found.get_id().clone();
            self.set_active_profile_id(next_id);
            return true;
        }
        false
    }
}

/// Display label helpers for [`AgentCallCategory`].
impl AgentCallCategory {
    /// Returns the compact uppercase badge label for UI chips and inline call headers.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Compact uppercase category tag (`"SKILL"`, `"MCP"`, `"TOOL"`, or `"CLIENT"`).
    #[must_use]
    pub fn badge_label(&self) -> &'static str {
        match self {
            Self::SkillLoad => CALL_CAT_BADGE_SKILL,
            Self::McpCall => CALL_CAT_BADGE_MCP,
            Self::ToolCall => CALL_CAT_BADGE_TOOL,
            Self::ClientControl => CALL_CAT_BADGE_CLIENT,
        }
    }

    /// Returns the human-readable category title for detail panels and logs.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Descriptive category label.
    #[must_use]
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::SkillLoad => CALL_CAT_DISPLAY_SKILL,
            Self::McpCall => CALL_CAT_DISPLAY_MCP,
            Self::ToolCall => CALL_CAT_DISPLAY_TOOL,
            Self::ClientControl => CALL_CAT_DISPLAY_CLIENT,
        }
    }
}

/// Display and lifecycle state helpers for [`AgentCallStatus`].
impl AgentCallStatus {
    /// Returns the compact status badge text for UI chips and inline call cards.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Concise status badge text (`"Running"`, `"OK"`, `"Err"`, `"Approval"`, or `"Cancelled"`).
    #[must_use]
    pub fn badge_label(&self) -> &'static str {
        match self {
            Self::Running => CALL_STATUS_BADGE_RUNNING,
            Self::Succeeded => CALL_STATUS_BADGE_OK,
            Self::Failed => CALL_STATUS_BADGE_ERR,
            Self::AwaitingApproval => CALL_STATUS_BADGE_APPROVAL,
            Self::Cancelled => CALL_STATUS_BADGE_CANCELLED,
        }
    }

    /// Returns `true` when the call has reached a non-running state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `Succeeded`, `Failed`, `AwaitingApproval`, or `Cancelled`.
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        !matches!(self, Self::Running)
    }
}

/// Formatting helpers for [`AgentCallRecord`].
impl AgentCallRecord {
    /// Returns the compact display target label (`"server/tool"` for MCP calls, or `name` otherwise).
    ///
    /// # Returns
    ///
    /// - `String` - Formatted target label for single-line headers.
    #[must_use]
    pub fn display_target(&self) -> String {
        if self.get_category() == AgentCallCategory::McpCall
            && !self.get_source_label().trim().is_empty()
        {
            format!("{}/{}", self.get_source_label().trim(), self.get_name())
        } else {
            self.get_name().clone()
        }
    }
}

/// Convenience constructors for [`LlmThinkingBlock`].
impl LlmThinkingBlock {
    /// Creates a visible `"thinking"` block carrying thinking text and optional provider signature.
    ///
    /// # Arguments
    ///
    /// - `String` - Human-readable model thinking content.
    /// - `String` - Provider cryptographic signature for multi-turn echo.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed visible thinking block.
    #[must_use]
    pub fn thinking(thinking: String, signature: String) -> Self {
        Self::new(
            THINKING_BLOCK_KIND_THINKING.to_string(),
            thinking,
            signature,
            String::new(),
        )
    }

    /// Creates an opaque `"redacted_thinking"` block carrying provider data for multi-turn echo.
    ///
    /// # Arguments
    ///
    /// - `String` - Opaque provider redacted-thinking payload.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed redacted thinking block.
    #[must_use]
    pub fn redacted(data: String) -> Self {
        Self::new(
            THINKING_BLOCK_KIND_REDACTED.to_string(),
            String::new(),
            String::new(),
            data,
        )
    }
}

/// Multimodal attachment inspection helpers for [`LlmMediaAttachment`].
impl LlmMediaAttachment {
    /// Returns `true` when this attachment carries an image MIME type and non-empty base64 payload.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for encodable multimodal image attachments.
    #[must_use]
    pub fn is_image(&self) -> bool {
        self.get_mime_type()
            .trim()
            .to_ascii_lowercase()
            .starts_with(MEDIA_MIME_IMAGE_PREFIX)
            && !self.get_base64_data().trim().is_empty()
    }

    /// Returns `true` when this attachment carries a video MIME type (`video/*`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for video attachments.
    #[must_use]
    pub fn is_video(&self) -> bool {
        self.get_mime_type()
            .trim()
            .to_ascii_lowercase()
            .starts_with(MEDIA_MIME_VIDEO_PREFIX)
    }

    /// Returns `true` when this attachment carries an audio MIME type (`audio/*`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for audio attachments.
    #[must_use]
    pub fn is_audio(&self) -> bool {
        self.get_mime_type()
            .trim()
            .to_ascii_lowercase()
            .starts_with(MEDIA_MIME_AUDIO_PREFIX)
    }

    /// Returns `true` when this attachment carries a PDF MIME type (`application/pdf`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for PDF attachments.
    #[must_use]
    pub fn is_pdf(&self) -> bool {
        self.get_mime_type()
            .trim()
            .eq_ignore_ascii_case(MEDIA_MIME_PDF)
    }

    /// Returns a compact uppercase media kind badge (`IMG`, `VID`, `AUD`, `PDF`, or `FILE`) for attachment pills.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Compact media type badge label.
    #[must_use]
    pub fn media_badge_label(&self) -> &'static str {
        let lower: String = self.get_mime_type().trim().to_ascii_lowercase();
        if lower.starts_with(MEDIA_MIME_IMAGE_PREFIX) {
            MEDIA_BADGE_IMG
        } else if lower.starts_with(MEDIA_MIME_VIDEO_PREFIX) {
            MEDIA_BADGE_VID
        } else if lower.starts_with(MEDIA_MIME_AUDIO_PREFIX) {
            MEDIA_BADGE_AUD
        } else if lower == MEDIA_MIME_PDF {
            MEDIA_BADGE_PDF
        } else {
            MEDIA_BADGE_FILE
        }
    }

    /// Formats a `data:<mime>;base64,<payload>` URI for OpenAI-compatible multimodal image blocks.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted data URI string.
    #[must_use]
    pub fn data_uri(&self) -> String {
        format!(
            "data:{};base64,{}",
            self.get_mime_type().trim(),
            self.get_base64_data().trim()
        )
    }
}

/// Optional pricing accessor for [`ModelProviderProfile`].
impl ModelProviderProfile {
    /// Returns the optional per-million-token pricing configured on this provider profile.
    ///
    /// # Returns
    ///
    /// - `Option<&ModelPricingPerMillion>` - Pricing table reference when configured.
    #[must_use]
    pub fn try_get_pricing(&self) -> Option<&ModelPricingPerMillion> {
        let Self { pricing, .. } = self;
        pricing.as_ref()
    }
}

/// Optional charter and prompt snapshot accessors for [`LlmAgentTurnResult`].
impl LlmAgentTurnResult {
    /// Returns the updated [`TaskCharter`] snapshot when mutated during this agent turn.
    ///
    /// # Returns
    ///
    /// - `Option<&TaskCharter>` - Updated charter reference when present.
    #[must_use]
    pub fn try_get_updated_charter(&self) -> Option<&TaskCharter> {
        let Self {
            updated_charter, ..
        } = self;
        updated_charter.as_deref()
    }

    /// Returns the frozen prompt snapshot committed or refreshed after the provider responded during this turn.
    ///
    /// # Returns
    ///
    /// - `Option<&FrozenPromptSnapshot>` - Committed prompt snapshot reference when present.
    #[must_use]
    pub fn try_get_committed_prompt_snapshot(&self) -> Option<&FrozenPromptSnapshot> {
        let Self {
            committed_prompt_snapshot,
            ..
        } = self;
        committed_prompt_snapshot.as_deref()
    }
}

/// Static associated API wrappers on `ModelConfigStore`.
impl ModelConfigStore {
    /// Returns the 8 canonical quick-fill provider presets (OpenAI, Codex Responses, Anthropic, Gemini, DeepSeek, OpenRouter, Ollama, Custom Gateway).
    ///
    /// # Returns
    ///
    /// - `Vec<ProviderPresetSpec>` - Ordered provider preset templates with zero hardcoded API keys.
    #[must_use]
    pub fn default_provider_presets() -> Vec<ProviderPresetSpec> {
        default_provider_presets()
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
    pub fn parse_env_secret_reference(raw_key: &str) -> Option<String> {
        parse_env_secret_reference(raw_key)
    }
}

/// Optional parent-lineage accessors for [`SubagentLifecycleEvent`].
impl SubagentLifecycleEvent {
    /// Returns the optional parent subagent identifier when spawned recursively inside another subagent.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Lifecycle event reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Parent subagent identifier if nested recursively.
    #[must_use]
    pub fn try_get_parent_agent_id(&self) -> Option<&str> {
        let Self {
            parent_agent_id, ..
        } = self;
        parent_agent_id.as_deref()
    }
}
