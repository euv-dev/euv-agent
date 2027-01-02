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

/// Custom deserialization for [`ModelProviderProfile`] supporting lossless one-way migration from legacy `max_tokens`, `temperature`, and `reasoning_effort` fields into `request_params`.
impl<'de> Deserialize<'de> for ModelProviderProfile {
    /// Deserializes a [`ModelProviderProfile`] from current or legacy JSON formats.
    ///
    /// # Arguments
    ///
    /// - `D` - Serde deserializer instance.
    ///
    /// # Returns
    ///
    /// - `Result<Self, D::Error>` - Deserialized provider profile with migrated `request_params` when applicable.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let mut obj: Map<String, serde_json::Value> = Map::deserialize(deserializer)?;
        let id: String = Self::take_field_or_default(&mut obj, PROFILE_FIELD_ID)?;
        let name: String = Self::take_field_or_default(&mut obj, PROFILE_FIELD_NAME)?;
        let wire_api: ProviderWireApi =
            Self::take_field_or_default(&mut obj, PROFILE_FIELD_WIRE_API)?;
        let base_url: String = Self::take_field_or_default(&mut obj, PROFILE_FIELD_BASE_URL)?;
        let api_key: String = Self::take_field_or_default(&mut obj, PROFILE_FIELD_API_KEY)?;
        let model_id: String = Self::take_field_or_default(&mut obj, PROFILE_FIELD_MODEL_ID)?;
        let available_models: Vec<String> =
            Self::take_field_or_default(&mut obj, PROFILE_FIELD_AVAILABLE_MODELS)?;
        let context_window: u32 =
            Self::take_field_or_default(&mut obj, PROFILE_FIELD_CONTEXT_WINDOW)?;
        let request_params_opt: Option<BTreeMap<String, serde_json::Value>> =
            Self::take_optional_field(&mut obj, PROFILE_FIELD_REQUEST_PARAMS)?;
        let max_tokens: Option<u32> = Self::take_optional_field(&mut obj, PARAM_KEY_MAX_TOKENS)?;
        let temperature: Option<f32> = Self::take_optional_field(&mut obj, PARAM_KEY_TEMPERATURE)?;
        let reasoning_effort: Option<String> =
            Self::take_optional_field(&mut obj, PARAM_KEY_REASONING_EFFORT)?;
        let custom_headers: BTreeMap<String, String> =
            Self::take_field_or_default(&mut obj, PROFILE_FIELD_CUSTOM_HEADERS)?;
        let pricing: Option<ModelPricingPerMillion> =
            Self::take_optional_field(&mut obj, PROFILE_FIELD_PRICING)?;
        let resolved_params: BTreeMap<String, serde_json::Value> = match request_params_opt {
            Some(map) => map,
            None => Self::migrate_legacy_request_params(
                wire_api,
                &base_url,
                &model_id,
                max_tokens,
                temperature,
                reasoning_effort.as_deref(),
            ),
        };
        let mut profile: Self = Self::new(id, name, wire_api, base_url, api_key, model_id);
        let _: &mut Self = profile
            .set_available_models(available_models)
            .set_context_window(context_window)
            .set_request_params(resolved_params)
            .set_custom_headers(custom_headers)
            .set_pricing(pricing);
        Ok(profile)
    }
}

/// Validation, parameter formatting, merging, and factory helpers for [`ModelProviderProfile`].
impl ModelProviderProfile {
    /// Removes and deserializes an optional field from `obj`, defaulting when absent or JSON `null`.
    ///
    /// # Arguments
    ///
    /// - `&mut Map<String, serde_json::Value>` - Mutable deserialized JSON object map.
    /// - `&str` - Field key name to extract.
    ///
    /// # Returns
    ///
    /// - `Result<T, E>` - Deserialized value or `T::default()` when absent.
    fn take_field_or_default<T, E>(
        obj: &mut Map<String, serde_json::Value>,
        key: &str,
    ) -> Result<T, E>
    where
        T: for<'a> Deserialize<'a> + Default,
        E: de::Error,
    {
        match obj.remove(key) {
            None | Some(serde_json::Value::Null) => Ok(T::default()),
            Some(val) => from_value::<T>(val).map_err(E::custom),
        }
    }

    /// Removes and deserializes an optional field from `obj`, returning `Ok(None)` when absent or JSON `null`.
    ///
    /// # Arguments
    ///
    /// - `&mut Map<String, serde_json::Value>` - Mutable deserialized JSON object map.
    /// - `&str` - Field key name to extract.
    ///
    /// # Returns
    ///
    /// - `Result<Option<T>, E>` - Parsed `Some(T)` when present and non-null, or `None`.
    fn take_optional_field<T, E>(
        obj: &mut Map<String, serde_json::Value>,
        key: &str,
    ) -> Result<Option<T>, E>
    where
        T: for<'a> Deserialize<'a>,
        E: de::Error,
    {
        match obj.remove(key) {
            None | Some(serde_json::Value::Null) => Ok(None),
            Some(val) => from_value::<T>(val).map(Some).map_err(E::custom),
        }
    }
    /// Returns the minimal starter `request_params` map for a newly created profile on `wire_api`.
    ///
    /// # Arguments
    ///
    /// - `ProviderWireApi` - Target upstream wire protocol.
    ///
    /// # Returns
    ///
    /// - `BTreeMap<String, serde_json::Value>` - Starter JSON request body parameters (Anthropic seeds `max_tokens`; all other protocols default empty).
    #[must_use]
    pub fn default_request_params_for_wire(
        wire_api: ProviderWireApi,
    ) -> BTreeMap<String, serde_json::Value> {
        let mut params: BTreeMap<String, serde_json::Value> = BTreeMap::new();
        if wire_api == ProviderWireApi::AnthropicMessages {
            let _: Option<serde_json::Value> = params.insert(
                PARAM_KEY_MAX_TOKENS.to_string(),
                serde_json::Value::from(DEFAULT_MODEL_MAX_TOKENS),
            );
        }
        params
    }

    /// Creates a new custom profile initialized with sensible default context window and wire-appropriate starter `request_params`.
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
    /// - `Self` - Ready-to-use profile populated with default context window and starter request parameters.
    #[must_use]
    pub fn with_defaults(
        id: String,
        name: String,
        wire_api: ProviderWireApi,
        base_url: String,
        api_key: String,
        model_id: String,
    ) -> Self {
        let starter_params: BTreeMap<String, serde_json::Value> =
            Self::default_request_params_for_wire(wire_api);
        let mut profile: Self = Self::new(id, name, wire_api, base_url, api_key, model_id);
        let _: &mut Self = profile
            .set_context_window(DEFAULT_MODEL_CONTEXT_WINDOW)
            .set_request_params(starter_params);
        profile
    }

    /// Parses a user-entered parameter value string into a typed JSON value (numbers, booleans, `null`, arrays, objects, quoted strings, or plain strings).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw value string entered in the parameter editor.
    ///
    /// # Returns
    ///
    /// - `serde_json::Value` - Parsed typed JSON value or fallback JSON string.
    #[must_use]
    pub fn parse_param_value(raw: &str) -> serde_json::Value {
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() {
            return serde_json::Value::String(String::new());
        }
        match from_str::<serde_json::Value>(trimmed) {
            Ok(parsed) => parsed,
            Err(_) => serde_json::Value::String(trimmed.to_string()),
        }
    }

    /// Formats a typed JSON parameter value into an editable string that round-trips losslessly through [`Self::parse_param_value`].
    ///
    /// # Arguments
    ///
    /// - `&serde_json::Value` - Stored JSON parameter value.
    ///
    /// # Returns
    ///
    /// - `String` - Compact human-editable text representation.
    #[must_use]
    pub fn format_param_value(value: &serde_json::Value) -> String {
        match value {
            serde_json::Value::String(s) => {
                let trimmed: &str = s.trim();
                let needs_quotes: bool = trimmed != s.as_str()
                    || (!trimmed.is_empty() && from_str::<serde_json::Value>(trimmed).is_ok());
                if needs_quotes {
                    to_string(value).unwrap_or_else(|_: Error| s.clone())
                } else {
                    s.clone()
                }
            }
            _ => to_string(value).unwrap_or_default(),
        }
    }

    /// Merges all configured `request_params` entries into `payload`, supporting dot-separated nested object paths and recursive object deep-merging.
    ///
    /// # Arguments
    ///
    /// - `&mut serde_json::Value` - Outgoing JSON request payload object to enrich in place.
    pub fn apply_request_params(&self, payload: &mut serde_json::Value) {
        let Some(root) = payload.as_object_mut() else {
            return;
        };
        for (raw_key, value) in self.get_request_params().iter() {
            let trimmed_key: &str = raw_key.trim();
            if trimmed_key.is_empty() {
                continue;
            }
            Self::insert_param_path(root, trimmed_key, value.clone());
        }
    }

    /// Reads any user-configured output token limit from `request_params` (`max_completion_tokens`, `max_output_tokens`, `max_tokens`, or Gemini `generationConfig.maxOutputTokens`), returning `0` when unspecified.
    ///
    /// # Returns
    ///
    /// - `u64` - Configured output token reserve, or `0` when not configured.
    #[must_use]
    pub fn configured_max_output_tokens(&self) -> u64 {
        let params: &BTreeMap<String, serde_json::Value> = self.get_request_params();
        for key in [
            PARAM_KEY_MAX_COMPLETION_TOKENS,
            PARAM_KEY_MAX_OUTPUT_TOKENS,
            PARAM_KEY_MAX_TOKENS,
            PARAM_KEY_GEMINI_MAX_OUTPUT_TOKENS,
        ] {
            if let Some(val) = params.get(key).and_then(serde_json::Value::as_u64)
                && val > 0
            {
                return val;
            }
        }
        params
            .get(PARAM_KEY_GEMINI_GENERATION_CONFIG)
            .and_then(|cfg: &serde_json::Value| cfg.get(PARAM_KEY_GEMINI_MAX_OUTPUT_TOKENS_LEAF))
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0)
    }

    /// Returns `true` when an OpenAI Chat Completions endpoint or model identifier expects `max_completion_tokens` instead of legacy `max_tokens`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Provider endpoint base URL.
    /// - `&str` - Upstream model identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when targeting `api.openai.com` or an OpenAI GPT-5 / `o1` / `o3` / `o4` model.
    #[must_use]
    pub fn prefers_max_completion_tokens(base_url: &str, model_id: &str) -> bool {
        if base_url
            .trim()
            .to_ascii_lowercase()
            .contains(OPENAI_API_HOST_MARKER)
        {
            return true;
        }
        let leaf: String = model_id
            .trim()
            .rsplit('/')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        OPENAI_COMPLETION_TOKENS_MODEL_PREFIXES
            .iter()
            .any(|prefix: &&str| {
                leaf.strip_prefix(*prefix).is_some_and(|rest: &str| {
                    rest.is_empty() || rest.starts_with(['-', '.', '_', ':'])
                })
            })
    }

    /// Migrates legacy `max_tokens`, `temperature`, and `reasoning_effort` fields into a wire-appropriate `request_params` map when loading pre-KV persisted profiles.
    ///
    /// # Arguments
    ///
    /// - `ProviderWireApi` - Profile wire protocol.
    /// - `&str` - Provider base URL used to select modern OpenAI parameter names.
    /// - `&str` - Upstream model identifier used to select modern OpenAI parameter names.
    /// - `Option<u32>` - Legacy maximum output tokens field.
    /// - `Option<f32>` - Legacy sampling temperature field.
    /// - `Option<&str>` - Legacy reasoning effort label.
    ///
    /// # Returns
    ///
    /// - `BTreeMap<String, serde_json::Value>` - Migrated request parameters map.
    fn migrate_legacy_request_params(
        wire_api: ProviderWireApi,
        base_url: &str,
        model_id: &str,
        max_tokens: Option<u32>,
        temperature: Option<f32>,
        reasoning_effort: Option<&str>,
    ) -> BTreeMap<String, serde_json::Value> {
        let mut params: BTreeMap<String, serde_json::Value> = BTreeMap::new();
        if let Some(tok) = max_tokens
            && tok > 0
        {
            let tok_key: &str = match wire_api {
                ProviderWireApi::OpenAiResponses => PARAM_KEY_MAX_OUTPUT_TOKENS,
                ProviderWireApi::GeminiGenerateContent => PARAM_KEY_GEMINI_MAX_OUTPUT_TOKENS,
                ProviderWireApi::OpenAiChat => {
                    if Self::prefers_max_completion_tokens(base_url, model_id) {
                        PARAM_KEY_MAX_COMPLETION_TOKENS
                    } else {
                        PARAM_KEY_MAX_TOKENS
                    }
                }
                ProviderWireApi::AnthropicMessages => PARAM_KEY_MAX_TOKENS,
            };
            let _: Option<serde_json::Value> =
                params.insert(tok_key.to_string(), serde_json::Value::from(tok));
        }
        if let Some(temp) = temperature
            && temp.is_finite()
        {
            let rounded: f64 = (f64::from(temp) * 10_000.0).round() / 10_000.0;
            let temp_key: &str = match wire_api {
                ProviderWireApi::GeminiGenerateContent => PARAM_KEY_GEMINI_TEMPERATURE,
                ProviderWireApi::OpenAiChat
                | ProviderWireApi::OpenAiResponses
                | ProviderWireApi::AnthropicMessages => PARAM_KEY_TEMPERATURE,
            };
            let _: Option<serde_json::Value> =
                params.insert(temp_key.to_string(), serde_json::Value::from(rounded));
        }
        if let Some(raw_effort) = reasoning_effort {
            let effort_norm: String = raw_effort.trim().to_ascii_lowercase();
            if !effort_norm.is_empty() && effort_norm != EFFORT_LABEL_DEFAULT {
                let effort_key: &str = match wire_api {
                    ProviderWireApi::OpenAiResponses => PARAM_KEY_RESPONSES_REASONING_EFFORT,
                    ProviderWireApi::OpenAiChat
                    | ProviderWireApi::AnthropicMessages
                    | ProviderWireApi::GeminiGenerateContent => PARAM_KEY_REASONING_EFFORT,
                };
                let _: Option<serde_json::Value> = params.insert(
                    effort_key.to_string(),
                    serde_json::Value::String(effort_norm),
                );
            }
        }
        params
    }

    /// Inserts `value` into `root` at `key`, splitting valid dot-separated paths into nested JSON objects.
    ///
    /// # Arguments
    ///
    /// - `&mut Map<String, serde_json::Value>` - Target JSON object map.
    /// - `&str` - Trimmed non-empty parameter key or dot-path.
    /// - `serde_json::Value` - JSON value to assign or deep-merge.
    fn insert_param_path(
        root: &mut Map<String, serde_json::Value>,
        key: &str,
        value: serde_json::Value,
    ) {
        let segments: Vec<&str> = key.split('.').collect();
        let has_valid_dot_path: bool =
            segments.len() > 1 && segments.iter().all(|seg: &&str| !seg.trim().is_empty());
        if !has_valid_dot_path {
            if let Some(existing) = root.get_mut(key) {
                Self::merge_json_value(existing, value);
            } else {
                let _: Option<serde_json::Value> = root.insert(key.to_string(), value);
            }
            return;
        }
        let mut cursor: &mut Map<String, serde_json::Value> = root;
        for segment in segments[..segments.len() - 1].iter() {
            let seg_key: &str = segment.trim();
            let entry: &mut serde_json::Value = cursor
                .entry(seg_key.to_string())
                .or_insert_with(|| serde_json::Value::Object(Map::new()));
            if !entry.is_object() {
                *entry = serde_json::Value::Object(Map::new());
            }
            let Some(next_map) = entry.as_object_mut() else {
                return;
            };
            cursor = next_map;
        }
        let leaf_key: &str = segments[segments.len() - 1].trim();
        if let Some(existing) = cursor.get_mut(leaf_key) {
            Self::merge_json_value(existing, value);
        } else {
            let _: Option<serde_json::Value> = cursor.insert(leaf_key.to_string(), value);
        }
    }

    /// Deep-merges `incoming` into `target` when both are JSON objects, otherwise replaces `target`.
    ///
    /// # Arguments
    ///
    /// - `&mut serde_json::Value` - Existing JSON slot.
    /// - `serde_json::Value` - Incoming JSON value.
    fn merge_json_value(target: &mut serde_json::Value, incoming: serde_json::Value) {
        match (target, incoming) {
            (serde_json::Value::Object(dst), serde_json::Value::Object(src)) => {
                for (k, v) in src.into_iter() {
                    if let Some(existing) = dst.get_mut(&k) {
                        Self::merge_json_value(existing, v);
                    } else {
                        let _: Option<serde_json::Value> = dst.insert(k, v);
                    }
                }
            }
            (slot, val) => {
                *slot = val;
            }
        }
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

/// Redacting [`Debug`] formatting for [`ModelProviderProfile`] ensuring API keys and sensitive custom headers never print.
impl Debug for ModelProviderProfile {
    /// Formats provider profile metadata while masking `api_key` and sensitive custom headers with `"[REDACTED]"`.
    ///
    /// # Arguments
    ///
    /// - `&mut Formatter<'_>` - Target formatter instance.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting outcome.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let Self {
            id,
            name,
            wire_api,
            base_url,
            api_key,
            model_id,
            available_models,
            context_window,
            request_params,
            custom_headers,
            pricing,
        } = self;
        let masked_key: &str = redact_secret_display(api_key.as_str());
        let masked_headers: BTreeMap<String, String> = redact_custom_headers(custom_headers);
        formatter
            .debug_struct(DBG_STRUCT_MODEL_PROFILE)
            .field(PROFILE_FIELD_ID, id)
            .field(PROFILE_FIELD_NAME, name)
            .field(PROFILE_FIELD_WIRE_API, wire_api)
            .field(PROFILE_FIELD_BASE_URL, base_url)
            .field(PROFILE_FIELD_API_KEY, &masked_key)
            .field(PROFILE_FIELD_MODEL_ID, model_id)
            .field(PROFILE_FIELD_AVAILABLE_MODELS, available_models)
            .field(PROFILE_FIELD_CONTEXT_WINDOW, context_window)
            .field(PROFILE_FIELD_REQUEST_PARAMS, request_params)
            .field(PROFILE_FIELD_CUSTOM_HEADERS, &masked_headers)
            .field(PROFILE_FIELD_PRICING, pricing)
            .finish()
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

/// Optional parent-lineage and telemetry helpers for [`SubagentLifecycleEvent`].
impl SubagentLifecycleEvent {
    /// Returns the optional parent subagent identifier when spawned recursively inside another subagent.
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

    /// Populates full untruncated assistant Markdown, tool call records, reasoning, dynamic UI blocks, model identity, and token counters from a completed child [`LlmAgentTurnResult`].
    ///
    /// # Arguments
    ///
    /// - `&LlmAgentTurnResult` - Completed child turn result carrying full outputs and telemetry.
    pub fn apply_turn_result(&mut self, result: &LlmAgentTurnResult) {
        let cache_read_u32: u32 = u32::try_from(result.get_cache_read_tokens()).unwrap_or(u32::MAX);
        let _: &mut Self = self
            .set_call_records(result.get_call_records().clone())
            .set_reasoning_content(result.get_reasoning_content().clone())
            .set_dynamic_blocks(result.get_dynamic_blocks().clone())
            .set_full_output_markdown(result.get_assistant_markdown().clone())
            .set_model_id(result.get_model_id().clone())
            .set_prompt_tokens(result.get_prompt_tokens())
            .set_completion_tokens(result.get_completion_tokens())
            .set_cache_read_tokens(cache_read_u32)
            .set_elapsed_ms(result.get_elapsed_ms());
    }

    /// Returns the untruncated full assistant Markdown when present, falling back to `output_markdown`.
    ///
    /// # Returns
    ///
    /// - `&str` - Best available untruncated Markdown output for the child session view.
    #[must_use]
    pub fn effective_full_output(&self) -> &str {
        if !self.get_full_output_markdown().is_empty() {
            self.get_full_output_markdown().as_str()
        } else {
            self.get_output_markdown().as_str()
        }
    }
}
