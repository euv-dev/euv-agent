use super::*;

/// Lifecycle classification and token helpers for [`A2aTaskState`].
impl A2aTaskState {
    /// Returns the canonical A2A kebab-case string representation of this task state.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical kebab-case task state label.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Submitted => A2A_STATE_SUBMITTED,
            Self::Working => A2A_STATE_WORKING,
            Self::InputRequired => A2A_STATE_INPUT_REQUIRED,
            Self::Completed => A2A_STATE_COMPLETED,
            Self::Failed => A2A_STATE_FAILED,
            Self::Canceled => A2A_STATE_CANCELED,
            Self::Rejected => A2A_STATE_REJECTED,
            Self::AuthRequired => A2A_STATE_AUTH_REQUIRED,
        }
    }

    /// Parses an [`A2aTaskState`] loosely from kebab-case or snake-case strings (including `"cancelled"`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw task state string.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed [`A2aTaskState`] when recognized.
    #[must_use]
    pub fn from_str_loose(raw: &str) -> Option<Self> {
        let normalized: String = raw.trim().to_ascii_lowercase().replace('_', "-");
        match normalized.as_str() {
            A2A_STATE_SUBMITTED => Some(Self::Submitted),
            A2A_STATE_WORKING => Some(Self::Working),
            A2A_STATE_INPUT_REQUIRED => Some(Self::InputRequired),
            A2A_STATE_COMPLETED => Some(Self::Completed),
            A2A_STATE_FAILED => Some(Self::Failed),
            A2A_STATE_CANCELED | A2A_STATE_CANCELLED_ALIAS => Some(Self::Canceled),
            A2A_STATE_REJECTED => Some(Self::Rejected),
            A2A_STATE_AUTH_REQUIRED => Some(Self::AuthRequired),
            _ => None,
        }
    }

    /// Returns `true` when this task state is terminal and no further transitions are valid.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `Completed`, `Failed`, `Canceled`, or `Rejected`.
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Failed | Self::Canceled | Self::Rejected
        )
    }
}

/// Default text part implementation for [`A2aPart`].
impl Default for A2aPart {
    /// Creates an empty text [`A2aPart`].
    ///
    /// # Returns
    ///
    /// - `Self` - Empty [`A2aPart::Text`].
    fn default() -> Self {
        Self::Text {
            text: String::new(),
        }
    }
}

/// Constructors and v0.2/v0.3 compatibility helpers for [`A2aPart`].
impl A2aPart {
    /// Creates a plain text part from `text`.
    ///
    /// # Arguments
    ///
    /// - `String` - UTF-8 text payload.
    ///
    /// # Returns
    ///
    /// - `Self` - Text part variant.
    #[must_use]
    pub fn text(text: String) -> Self {
        Self::Text { text }
    }

    /// Creates a structured JSON data part from `data`.
    ///
    /// # Arguments
    ///
    /// - `serde_json::Value` - JSON data payload.
    ///
    /// # Returns
    ///
    /// - `Self` - Data part variant.
    #[must_use]
    pub fn data(data: serde_json::Value) -> Self {
        Self::Data { data }
    }

    /// Parses an [`A2aPart`] from either A2A v0.3 (`"kind"`) or legacy v0.2 (`"type"`) JSON objects.
    ///
    /// # Arguments
    ///
    /// - `&serde_json::Value` - Raw JSON part object.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed typed part when valid.
    #[must_use]
    pub fn from_json_compat(raw: &serde_json::Value) -> Option<Self> {
        let obj: &Map<String, serde_json::Value> = raw.as_object()?;
        let kind: &str = obj
            .get(A2A_JKEY_KIND)
            .or_else(|| obj.get(A2A_JKEY_TYPE))
            .and_then(|val: &serde_json::Value| val.as_str())
            .unwrap_or("");
        match kind {
            A2A_JKEY_TEXT => {
                let text: String = obj
                    .get(A2A_JKEY_TEXT)
                    .and_then(|val: &serde_json::Value| val.as_str())
                    .unwrap_or("")
                    .to_string();
                Some(Self::Text { text })
            }
            A2A_JKEY_FILE => {
                let file_val: serde_json::Value = obj
                    .get(A2A_JKEY_FILE)
                    .cloned()
                    .unwrap_or(serde_json::Value::Null);
                let file: A2aFileContent =
                    serde_json::from_value::<A2aFileContent>(file_val).unwrap_or_default();
                Some(Self::File { file })
            }
            A2A_JKEY_DATA => {
                let data: serde_json::Value = obj
                    .get(A2A_JKEY_DATA)
                    .cloned()
                    .unwrap_or(serde_json::Value::Null);
                Some(Self::Data { data })
            }
            _ => {
                if let Some(text_val) = obj
                    .get(A2A_JKEY_TEXT)
                    .and_then(|val: &serde_json::Value| val.as_str())
                {
                    return Some(Self::Text {
                        text: text_val.to_string(),
                    });
                }
                None
            }
        }
    }

    /// Extracts UTF-8 text content when this part is [`A2aPart::Text`].
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Inner text reference for text parts.
    #[must_use]
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text { text } => Some(text.as_str()),
            Self::File { .. } | Self::Data { .. } => None,
        }
    }
}

/// Optional field accessors and construction helpers for [`A2aAgentCard`].
impl A2aAgentCard {
    /// Creates a standards-compliant A2A v0.3 Agent Card with text input/output modes enabled.
    ///
    /// # Arguments
    ///
    /// - `String` - Agent display name.
    /// - `String` - Agent capability description.
    /// - `String` - JSON-RPC endpoint URL.
    /// - `Vec<A2aAgentSkill>` - Advertised agent skills.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated [`A2aAgentCard`].
    #[must_use]
    pub fn build(
        name: String,
        description: String,
        url: String,
        skills: Vec<A2aAgentSkill>,
    ) -> Self {
        Self {
            name,
            description,
            url,
            version: A2A_DEFAULT_AGENT_VERSION.to_string(),
            protocol_version: A2A_PROTOCOL_VERSION.to_string(),
            provider: None,
            capabilities: A2aAgentCapabilities::new(true, false, true),
            default_input_modes: vec![A2A_MIME_TEXT_PLAIN.to_string()],
            default_output_modes: vec![A2A_MIME_TEXT_PLAIN.to_string()],
            skills,
            supports_authenticated_extended_card: true,
        }
    }

    /// Returns the optional provider attribution without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<&A2aAgentProvider>` - Provider reference when configured.
    #[must_use]
    pub fn try_get_provider(&self) -> Option<&A2aAgentProvider> {
        self.provider.as_ref()
    }
}

/// Non-panicking optional field accessors for [`A2aFileContent`].
impl A2aFileContent {
    /// Returns the optional filename without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Filename reference when present.
    #[must_use]
    pub fn try_get_name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Returns the optional MIME media type without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - MIME type reference when present.
    #[must_use]
    pub fn try_get_mime_type(&self) -> Option<&str> {
        self.mime_type.as_deref()
    }

    /// Returns the optional Base64 inline payload without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Base64 bytes reference when present.
    #[must_use]
    pub fn try_get_bytes(&self) -> Option<&str> {
        self.bytes.as_deref()
    }

    /// Returns the optional external URI without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - URI reference when present.
    #[must_use]
    pub fn try_get_uri(&self) -> Option<&str> {
        self.uri.as_deref()
    }
}

/// Message constructors, text extraction, and non-panicking accessors for [`A2aMessage`].
impl A2aMessage {
    /// Creates a plain single-part text [`A2aMessage`] for `role`.
    ///
    /// # Arguments
    ///
    /// - `String` - Unique message identifier.
    /// - `A2aRole` - Message sender role.
    /// - `String` - UTF-8 message body text.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed [`A2aMessage`].
    #[must_use]
    pub fn text_message(message_id: String, role: A2aRole, text: String) -> Self {
        Self {
            message_id,
            role,
            parts: vec![A2aPart::text(text)],
            task_id: None,
            context_id: None,
            kind: A2A_KIND_MESSAGE.to_string(),
        }
    }

    /// Concatenates all [`A2aPart::Text`] payloads inside this message separated by newlines.
    ///
    /// # Returns
    ///
    /// - `String` - Combined text content of this message.
    #[must_use]
    pub fn combined_text(&self) -> String {
        let chunks: Vec<&str> = self
            .get_parts()
            .iter()
            .filter_map(|part: &A2aPart| part.as_text())
            .collect();
        chunks.join("\n")
    }

    /// Returns the optional task identifier attached to this message.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Task ID reference when present.
    #[must_use]
    pub fn try_get_task_id(&self) -> Option<&str> {
        self.task_id.as_deref()
    }

    /// Returns the optional context identifier attached to this message.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Context ID reference when present.
    #[must_use]
    pub fn try_get_context_id(&self) -> Option<&str> {
        self.context_id.as_deref()
    }
}

/// Constructors, text extraction, and non-panicking accessors for [`A2aArtifact`].
impl A2aArtifact {
    /// Creates a plain text artifact with `artifact_id`, `name`, and UTF-8 `text`.
    ///
    /// # Arguments
    ///
    /// - `String` - Stable artifact identifier.
    /// - `String` - Human-readable artifact title.
    /// - `String` - UTF-8 text content.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed [`A2aArtifact`].
    #[must_use]
    pub fn text_artifact(artifact_id: String, name: String, text: String) -> Self {
        Self {
            artifact_id,
            name,
            description: None,
            parts: vec![A2aPart::text(text)],
        }
    }

    /// Concatenates all [`A2aPart::Text`] parts in this artifact.
    ///
    /// # Returns
    ///
    /// - `String` - Combined artifact text.
    #[must_use]
    pub fn combined_text(&self) -> String {
        let chunks: Vec<&str> = self
            .get_parts()
            .iter()
            .filter_map(|part: &A2aPart| part.as_text())
            .collect();
        chunks.join("\n")
    }

    /// Returns the optional artifact description without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Description reference when present.
    #[must_use]
    pub fn try_get_description(&self) -> Option<&str> {
        self.description.as_deref()
    }
}

/// Constructors and non-panicking accessors for [`A2aTaskStatus`].
impl A2aTaskStatus {
    /// Creates a task status snapshot with state, optional message, and timestamp.
    ///
    /// # Arguments
    ///
    /// - `A2aTaskState` - Task lifecycle state.
    /// - `Option<A2aMessage>` - Optional agent message.
    /// - `String` - ISO-8601 or formatted timestamp string.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed [`A2aTaskStatus`].
    #[must_use]
    pub fn create(state: A2aTaskState, message: Option<A2aMessage>, timestamp: String) -> Self {
        Self {
            state,
            message,
            timestamp,
        }
    }

    /// Returns the optional status message without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<&A2aMessage>` - Status message reference when present.
    #[must_use]
    pub fn try_get_message(&self) -> Option<&A2aMessage> {
        self.message.as_ref()
    }
}

/// Construction and output text extraction helpers for [`A2aTask`].
impl A2aTask {
    /// Creates a new A2A task snapshot with `id`, `context_id`, `status`, `artifacts`, and `history`.
    ///
    /// # Arguments
    ///
    /// - `String` - Unique task identifier.
    /// - `String` - Conversation context identifier.
    /// - `A2aTaskStatus` - Current status snapshot.
    /// - `Vec<A2aArtifact>` - Task deliverable artifacts.
    /// - `Vec<A2aMessage>` - Task conversation history.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed [`A2aTask`].
    #[must_use]
    pub fn create(
        id: String,
        context_id: String,
        status: A2aTaskStatus,
        artifacts: Vec<A2aArtifact>,
        history: Vec<A2aMessage>,
    ) -> Self {
        Self {
            id,
            context_id,
            status,
            artifacts,
            history,
            kind: A2A_KIND_TASK.to_string(),
        }
    }

    /// Extracts the primary human-readable text output from artifacts first, falling back to the status message or last agent history message.
    ///
    /// # Returns
    ///
    /// - `String` - Best available response text produced by the remote agent.
    #[must_use]
    pub fn primary_output_text(&self) -> String {
        let artifact_texts: Vec<String> = self
            .get_artifacts()
            .iter()
            .map(|art: &A2aArtifact| art.combined_text())
            .filter(|txt: &String| !txt.trim().is_empty())
            .collect();
        if !artifact_texts.is_empty() {
            return artifact_texts.join("\n");
        }
        if let Some(msg) = self.get_status().try_get_message() {
            let txt: String = msg.combined_text();
            if !txt.trim().is_empty() {
                return txt;
            }
        }
        for msg in self.get_history().iter().rev() {
            if msg.get_role() == A2aRole::Agent {
                let txt: String = msg.combined_text();
                if !txt.trim().is_empty() {
                    return txt;
                }
            }
        }
        String::new()
    }
}

/// Constructors and accessors for [`A2aJsonRpcError`].
impl A2aJsonRpcError {
    /// Creates a JSON-RPC 2.0 error object without optional diagnostic data.
    ///
    /// # Arguments
    ///
    /// - `i32` - JSON-RPC or A2A error code.
    /// - `String` - Human-readable error message.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed [`A2aJsonRpcError`].
    #[must_use]
    pub fn create(code: i32, message: String) -> Self {
        Self {
            code,
            message,
            data: None,
        }
    }

    /// Returns optional structured error diagnostic data without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<&serde_json::Value>` - Diagnostic payload when present.
    #[must_use]
    pub fn try_get_data(&self) -> Option<&serde_json::Value> {
        self.data.as_ref()
    }
}

/// Request builders for [`A2aJsonRpcRequest`].
impl A2aJsonRpcRequest {
    /// Creates a standards-compliant JSON-RPC 2.0 request envelope.
    ///
    /// # Arguments
    ///
    /// - `serde_json::Value` - Request correlation ID.
    /// - `String` - Target A2A JSON-RPC method name.
    /// - `serde_json::Value` - JSON parameter payload.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed [`A2aJsonRpcRequest`].
    #[must_use]
    pub fn create(id: serde_json::Value, method: String, params: serde_json::Value) -> Self {
        Self {
            jsonrpc: A2A_JSONRPC_VERSION.to_string(),
            id,
            method,
            params,
        }
    }
}

/// Response builders and non-panicking accessors for [`A2aJsonRpcResponse`].
impl A2aJsonRpcResponse {
    /// Creates a successful JSON-RPC 2.0 response envelope.
    ///
    /// # Arguments
    ///
    /// - `serde_json::Value` - Matching request ID.
    /// - `serde_json::Value` - Serialized JSON result value.
    ///
    /// # Returns
    ///
    /// - `Self` - Success response envelope.
    #[must_use]
    pub fn ok(id: serde_json::Value, result: serde_json::Value) -> Self {
        Self {
            jsonrpc: A2A_JSONRPC_VERSION.to_string(),
            id,
            result: Some(result),
            error: None,
        }
    }

    /// Creates a failed JSON-RPC 2.0 error response envelope.
    ///
    /// # Arguments
    ///
    /// - `serde_json::Value` - Matching request ID (or `Value::Null` on parse errors).
    /// - `i32` - Numeric JSON-RPC / A2A error code.
    /// - `String` - Human-readable error message.
    ///
    /// # Returns
    ///
    /// - `Self` - Error response envelope.
    #[must_use]
    pub fn err(id: serde_json::Value, code: i32, message: String) -> Self {
        Self {
            jsonrpc: A2A_JSONRPC_VERSION.to_string(),
            id,
            result: None,
            error: Some(A2aJsonRpcError::create(code, message)),
        }
    }

    /// Returns the optional JSON result payload without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<&serde_json::Value>` - Result payload when present.
    #[must_use]
    pub fn try_get_result(&self) -> Option<&serde_json::Value> {
        self.result.as_ref()
    }

    /// Returns the optional JSON-RPC error payload without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<&A2aJsonRpcError>` - Error payload when present.
    #[must_use]
    pub fn try_get_error(&self) -> Option<&A2aJsonRpcError> {
        self.error.as_ref()
    }
}

/// Construction and cached card accessors for [`A2aPeerProfile`].
impl A2aPeerProfile {
    /// Creates an enabled remote A2A peer registration entry.
    ///
    /// # Arguments
    ///
    /// - `String` - Stable local peer identifier slug.
    /// - `String` - Human-readable peer display name.
    /// - `String` - Remote A2A base URL or RPC URL.
    /// - `String` - Optional Bearer authentication token (empty when unauthenticated).
    ///
    /// # Returns
    ///
    /// - `Self` - Enabled [`A2aPeerProfile`].
    #[must_use]
    pub fn create(id: String, name: String, url: String, bearer_token: String) -> Self {
        Self {
            id,
            name,
            url,
            bearer_token,
            enabled: true,
            card: None,
            last_discovered_at: String::new(),
        }
    }

    /// Returns the cached remote [`A2aAgentCard`] when previously discovered.
    ///
    /// # Returns
    ///
    /// - `Option<&A2aAgentCard>` - Cached Agent Card reference.
    #[must_use]
    pub fn try_get_card(&self) -> Option<&A2aAgentCard> {
        self.card.as_ref()
    }

    /// Resolves the effective JSON-RPC endpoint URL, preferring the discovered Agent Card URL when non-empty.
    ///
    /// # Returns
    ///
    /// - `&str` - Effective JSON-RPC POST URL for this peer.
    #[must_use]
    pub fn effective_rpc_url(&self) -> &str {
        if let Some(card) = self.try_get_card() {
            let card_url: &str = card.get_url().trim();
            if !card_url.is_empty() {
                return card_url;
            }
        }
        self.get_url().trim()
    }
}

/// Default local server configuration for [`A2aServerConfig`].
impl Default for A2aServerConfig {
    /// Builds the default stopped local A2A server configuration bound to `127.0.0.1:9420`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default [`A2aServerConfig`].
    fn default() -> Self {
        Self {
            enabled: false,
            bind_addr: A2A_DEFAULT_BIND_ADDR.to_string(),
            auth_token: String::new(),
            agent_name: A2A_DEFAULT_AGENT_NAME.to_string(),
            agent_description: A2A_DEFAULT_AGENT_DESCRIPTION.to_string(),
        }
    }
}

/// Default persistent peer store for [`A2aPeerStore`].
impl Default for A2aPeerStore {
    /// Creates an empty version-1 [`A2aPeerStore`] with default local server config.
    ///
    /// # Returns
    ///
    /// - `Self` - Default [`A2aPeerStore`].
    fn default() -> Self {
        Self {
            schema_version: A2A_PEERS_SCHEMA_VERSION,
            server: A2aServerConfig::default(),
            peers: Vec::new(),
        }
    }
}
