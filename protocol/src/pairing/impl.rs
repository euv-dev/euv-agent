use super::*;

/// Inspection helpers for [`ThreadExecutionTarget`].
impl ThreadExecutionTarget {
    /// Returns `true` when this thread proxies chat and actions to a paired remote PC.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for [`ThreadExecutionTarget::RemotePc`], `false` for [`ThreadExecutionTarget::Local`].
    #[must_use]
    pub fn is_remote(&self) -> bool {
        matches!(self, Self::RemotePc { .. })
    }

    /// Returns the paired PC identifier when targeting a remote PC.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Paired PC identifier reference, or `None` when executing locally.
    #[must_use]
    pub fn pc_id_ref(&self) -> Option<&str> {
        match self {
            Self::Local => None,
            Self::RemotePc { pc_id, .. } => Some(pc_id.as_str()),
        }
    }

    /// Returns the cached paired PC display name when targeting a remote PC.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Paired PC display name reference, or `None` when executing locally.
    #[must_use]
    pub fn pc_name_ref(&self) -> Option<&str> {
        match self {
            Self::Local => None,
            Self::RemotePc { pc_name, .. } => Some(pc_name.as_str()),
        }
    }

    /// Returns a concise human-readable display label for thread badges and headers.
    ///
    /// # Returns
    ///
    /// - `String` - `"Local"` for local threads or the paired PC name for remote threads.
    #[must_use]
    pub fn display_label(&self) -> String {
        match self {
            Self::Local => PAIR_LOCAL_TARGET_LABEL.to_string(),
            Self::RemotePc { pc_name, .. } => {
                let trimmed: &str = pc_name.trim();
                if trimmed.is_empty() {
                    PAIR_DEFAULT_PC_NAME.to_string()
                } else {
                    trimmed.to_string()
                }
            }
        }
    }
}

/// Lossless conversions between [`RemoteStreamEvent`] and [`LlmStreamEvent`].
impl RemoteStreamEvent {
    /// Wraps a runtime [`LlmStreamEvent`] into its JSON-serializable SSE wire representation.
    ///
    /// # Arguments
    ///
    /// - `LlmStreamEvent` - Runtime streaming event emitted by an agent turn.
    ///
    /// # Returns
    ///
    /// - `Self` - Equivalent wire-serializable event variant.
    #[must_use]
    pub fn from_llm_event(event: LlmStreamEvent) -> Self {
        match event {
            LlmStreamEvent::Delta(chunk) => Self::Delta(chunk),
            LlmStreamEvent::ReasoningDelta(chunk) => Self::ReasoningDelta(chunk),
            LlmStreamEvent::ToolStarted(name) => Self::ToolStarted(name),
            LlmStreamEvent::CallStarted(record) => Self::CallStarted(record),
            LlmStreamEvent::CallFinished(record) => Self::CallFinished(record),
            LlmStreamEvent::CharterUpdated(charter) => Self::CharterUpdated(charter),
            LlmStreamEvent::MetricsUpdated(metrics) => Self::MetricsUpdated(metrics),
            LlmStreamEvent::DynamicUiMounted(block) => Self::DynamicUiMounted(block),
            LlmStreamEvent::PromptEpochRefreshed(snapshot) => Self::PromptEpochRefreshed(snapshot),
            LlmStreamEvent::TurnCheckpoint(convo) => Self::TurnCheckpoint(convo),
            LlmStreamEvent::SubagentStarted(ev) => Self::SubagentStarted(ev),
            LlmStreamEvent::SubagentFinished(ev) => Self::SubagentFinished(ev),
            LlmStreamEvent::Completed(result) => Self::Completed(result),
        }
    }

    /// Unwraps this wire event back into a runtime [`LlmStreamEvent`].
    ///
    /// # Returns
    ///
    /// - `LlmStreamEvent` - Runtime streaming event ready for client state ingestion.
    #[must_use]
    pub fn into_llm_event(self) -> LlmStreamEvent {
        match self {
            Self::Delta(chunk) => LlmStreamEvent::Delta(chunk),
            Self::ReasoningDelta(chunk) => LlmStreamEvent::ReasoningDelta(chunk),
            Self::ToolStarted(name) => LlmStreamEvent::ToolStarted(name),
            Self::CallStarted(record) => LlmStreamEvent::CallStarted(record),
            Self::CallFinished(record) => LlmStreamEvent::CallFinished(record),
            Self::CharterUpdated(charter) => LlmStreamEvent::CharterUpdated(charter),
            Self::MetricsUpdated(metrics) => LlmStreamEvent::MetricsUpdated(metrics),
            Self::DynamicUiMounted(block) => LlmStreamEvent::DynamicUiMounted(block),
            Self::PromptEpochRefreshed(snapshot) => LlmStreamEvent::PromptEpochRefreshed(snapshot),
            Self::TurnCheckpoint(convo) => LlmStreamEvent::TurnCheckpoint(convo),
            Self::SubagentStarted(ev) => LlmStreamEvent::SubagentStarted(ev),
            Self::SubagentFinished(ev) => LlmStreamEvent::SubagentFinished(ev),
            Self::Completed(result) => LlmStreamEvent::Completed(result),
        }
    }
}

/// Default schema version initialization for [`PeerPairingPayload`].
impl Default for PeerPairingPayload {
    /// Returns a blank [`PeerPairingPayload`] initialized to protocol version `1`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default pairing payload with `version == 1`.
    fn default() -> Self {
        Self {
            version: PAIR_PAYLOAD_VERSION,
            device_id: String::new(),
            device_name: String::new(),
            endpoint_url: String::new(),
            token: String::new(),
            workspace_name: String::new(),
        }
    }
}

/// URI serialization and dual-format parsing for [`PeerPairingPayload`].
impl PeerPairingPayload {
    /// Encodes this pairing payload into a compact percent-encoded `euv-pair://v1?...` URI suitable for QR codes.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted `euv-pair://v1?id=...&name=...&url=...&token=...&ws=...` URI string.
    #[must_use]
    pub fn to_pairing_uri(&self) -> String {
        let id_enc: String = Self::percent_encode(self.get_device_id().as_str());
        let name_enc: String = Self::percent_encode(self.get_device_name().as_str());
        let url_enc: String = Self::percent_encode(self.get_endpoint_url().as_str());
        let token_enc: String = Self::percent_encode(self.get_token().as_str());
        let ws_enc: String = Self::percent_encode(self.get_workspace_name().as_str());
        format!(
            "{PAIR_URI_SCHEME}?{PAIR_QUERY_KEY_ID}={id_enc}&{PAIR_QUERY_KEY_NAME}={name_enc}&{PAIR_QUERY_KEY_URL}={url_enc}&{PAIR_QUERY_KEY_TOKEN}={token_enc}&{PAIR_QUERY_KEY_WS}={ws_enc}"
        )
    }

    /// Encodes this pairing payload into the unified `euv-agent://pair?v=1&...` QR protocol URI.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted `euv-agent://pair?v=1&id=...&name=...&url=...&token=...&ws=...` URI string.
    #[must_use]
    pub fn to_unified_pair_uri(&self) -> String {
        let id_enc: String = Self::percent_encode(self.get_device_id().as_str());
        let name_enc: String = Self::percent_encode(self.get_device_name().as_str());
        let url_enc: String = Self::percent_encode(self.get_endpoint_url().as_str());
        let token_enc: String = Self::percent_encode(self.get_token().as_str());
        let ws_enc: String = Self::percent_encode(self.get_workspace_name().as_str());
        let ver: u8 = if self.get_version() == 0 {
            PAIR_PAYLOAD_VERSION
        } else {
            self.get_version()
        };
        format!(
            "{UNIFIED_QR_PAIR_PREFIX}?{PAIR_QUERY_KEY_VERSION}={ver}&{PAIR_QUERY_KEY_ID}={id_enc}&{PAIR_QUERY_KEY_NAME}={name_enc}&{PAIR_QUERY_KEY_URL}={url_enc}&{PAIR_QUERY_KEY_TOKEN}={token_enc}&{PAIR_QUERY_KEY_WS}={ws_enc}"
        )
    }

    /// Parses a pairing payload from an `euv-agent://pair?...` URI, legacy `euv-pair://v1?...` URI, or raw JSON [`PeerPairingPayload`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Scanned QR string or pasted pairing URI/JSON payload.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Validated [`PeerPairingPayload`] or descriptive parse error.
    pub fn from_pairing_uri(raw: &str) -> Result<Self, String> {
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() {
            return Err(ERR_PAIR_URI_EMPTY.to_string());
        }
        if trimmed.starts_with('{') {
            let mut parsed: Self = from_str::<Self>(trimmed)
                .map_err(|err: Error| format!("invalid pairing JSON: {err}"))?;
            if parsed.get_version() == 0 {
                let _: &mut Self = parsed.set_version(PAIR_PAYLOAD_VERSION);
            }
            return parsed.validated();
        }
        let Some(after_scheme) = trimmed
            .strip_prefix(UNIFIED_QR_PAIR_PREFIX)
            .or_else(|| trimmed.strip_prefix(PAIR_URI_SCHEME))
        else {
            return Err(ERR_PAIR_URI_INVALID.to_string());
        };
        let Some(query) = after_scheme.strip_prefix('?') else {
            return Err(ERR_PAIR_URI_INVALID.to_string());
        };
        if query.is_empty() {
            return Err(ERR_PAIR_URI_INVALID.to_string());
        }
        let mut payload: Self = Self::default();
        for pair in query.split('&') {
            if pair.is_empty() {
                continue;
            }
            let Some((raw_key, raw_val)) = pair.split_once('=') else {
                return Err(ERR_PAIR_URI_INVALID.to_string());
            };
            let key: String = Self::percent_decode(raw_key)?;
            let val: String = Self::percent_decode(raw_val)?;
            match key.as_str() {
                PAIR_QUERY_KEY_ID => {
                    let _: &mut Self = payload.set_device_id(val);
                }
                PAIR_QUERY_KEY_NAME => {
                    let _: &mut Self = payload.set_device_name(val);
                }
                PAIR_QUERY_KEY_URL => {
                    let _: &mut Self = payload.set_endpoint_url(val);
                }
                PAIR_QUERY_KEY_TOKEN => {
                    let _: &mut Self = payload.set_token(val);
                }
                PAIR_QUERY_KEY_WS => {
                    let _: &mut Self = payload.set_workspace_name(val);
                }
                PAIR_QUERY_KEY_VERSION => {
                    let parsed_ver: u8 = val
                        .parse::<u8>()
                        .map_err(|_| ERR_PAIR_URI_INVALID.to_string())?;
                    let _: &mut Self = payload.set_version(parsed_ver);
                }
                _ => {}
            }
        }
        payload.validated()
    }

    /// Validates required pairing payload fields and normalizes surrounding whitespace.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Sanitized payload when `device_id`, `endpoint_url`, and `token` are present.
    fn validated(mut self) -> Result<Self, String> {
        let clean_id: String = self.get_device_id().trim().to_string();
        let clean_name: String = self.get_device_name().trim().to_string();
        let clean_url: String = self
            .get_endpoint_url()
            .trim()
            .trim_end_matches('/')
            .to_string();
        let clean_token: String = self.get_token().trim().to_string();
        let clean_ws: String = self.get_workspace_name().trim().to_string();
        if self.get_version() != PAIR_PAYLOAD_VERSION {
            return Err(ERR_UNIFIED_QR_UNSUPPORTED_VERSION.to_string());
        }
        if clean_id.is_empty() {
            return Err(ERR_PAIR_URI_MISSING_ID.to_string());
        }
        if clean_url.is_empty() {
            return Err(ERR_PAIR_URI_MISSING_URL.to_string());
        }
        if clean_token.is_empty() {
            return Err(ERR_PAIR_URI_MISSING_TOKEN.to_string());
        }
        let _: &mut Self = self.set_device_id(clean_id);
        let _: &mut Self = self.set_device_name(if clean_name.is_empty() {
            PAIR_DEFAULT_PC_NAME.to_string()
        } else {
            clean_name
        });
        let _: &mut Self = self.set_endpoint_url(clean_url);
        let _: &mut Self = self.set_token(clean_token);
        let _: &mut Self = self.set_workspace_name(clean_ws);
        Ok(self)
    }

    /// Percent-encodes a UTF-8 string according to RFC 3986 unreserved byte rules.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw UTF-8 parameter value.
    ///
    /// # Returns
    ///
    /// - `String` - Percent-encoded ASCII query value.
    pub(crate) fn percent_encode(input: &str) -> String {
        let mut out: String = String::with_capacity(input.len());
        for byte in input.as_bytes() {
            let is_dash_or_under: bool = *byte == b'-' || *byte == b'_';
            let is_dot_or_tilde: bool = *byte == b'.' || *byte == b'~';
            let is_punct: bool = is_dash_or_under || is_dot_or_tilde;
            let unreserved: bool = byte.is_ascii_alphanumeric() || is_punct;
            if unreserved {
                out.push(*byte as char);
            } else {
                let hi: usize = (*byte >> 4) as usize;
                let lo: usize = (*byte & 0x0F) as usize;
                out.push('%');
                out.push(PAIR_HEX_UPPER[hi] as char);
                out.push(PAIR_HEX_UPPER[lo] as char);
            }
        }
        out
    }

    /// Decodes a percent-encoded ASCII query value back into UTF-8.
    ///
    /// # Arguments
    ///
    /// - `&str` - Percent-encoded ASCII query component.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Decoded UTF-8 string or error on malformed escape sequences.
    pub(crate) fn percent_decode(input: &str) -> Result<String, String> {
        let bytes: &[u8] = input.as_bytes();
        let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
        let mut idx: usize = 0;
        while idx < bytes.len() {
            if bytes[idx] == b'%' {
                if idx + 2 >= bytes.len() {
                    return Err(ERR_PAIR_PERCENT_DECODE.to_string());
                }
                let Some(hi) = Self::decode_hex_nibble(bytes[idx + 1]) else {
                    return Err(ERR_PAIR_PERCENT_DECODE.to_string());
                };
                let Some(lo) = Self::decode_hex_nibble(bytes[idx + 2]) else {
                    return Err(ERR_PAIR_PERCENT_DECODE.to_string());
                };
                out.push((hi << 4) | lo);
                idx += 3;
            } else {
                out.push(bytes[idx]);
                idx += 1;
            }
        }
        String::from_utf8(out).map_err(|_| ERR_PAIR_PERCENT_DECODE.to_string())
    }

    /// Converts a single ASCII hexadecimal byte into its 4-bit numeric value.
    ///
    /// # Arguments
    ///
    /// - `u8` - ASCII hexadecimal digit byte.
    ///
    /// # Returns
    ///
    /// - `Option<u8>` - Numeric value `0..=15` when valid.
    fn decode_hex_nibble(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'A'..=b'F' => Some(byte - b'A' + 10),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            _ => None,
        }
    }
}

/// Default schema version initialization for [`PairedPcStore`].
impl Default for PairedPcStore {
    /// Returns an empty [`PairedPcStore`] initialized to schema version `1`.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty paired PC store.
    fn default() -> Self {
        Self {
            version: PAIRED_PC_STORE_VERSION,
            peers: Vec::new(),
        }
    }
}

/// Collection lookup and mutation helpers for [`PairedPcStore`].
impl PairedPcStore {
    /// Inserts a new [`PairedPcProfile`] or updates an existing profile with matching `id`.
    ///
    /// # Arguments
    ///
    /// - `PairedPcProfile` - Paired PC profile to insert or update.
    pub fn upsert_peer(&mut self, profile: PairedPcProfile) {
        let target_id: String = profile.get_id().clone();
        let peers: &mut Vec<PairedPcProfile> = self.get_mut_peers();
        if let Some(existing) = peers
            .iter_mut()
            .find(|item: &&mut PairedPcProfile| item.get_id() == &target_id)
        {
            *existing = profile;
        } else {
            peers.push(profile);
        }
    }

    /// Removes the paired PC matching `pc_id` from the store.
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired PC identifier to remove.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one profile was removed.
    pub fn remove_peer(&mut self, pc_id: &str) -> bool {
        let peers: &mut Vec<PairedPcProfile> = self.get_mut_peers();
        let before: usize = peers.len();
        peers.retain(|item: &PairedPcProfile| item.get_id().as_str() != pc_id);
        peers.len() != before
    }

    /// Looks up a paired PC profile by its stable device identifier.
    ///
    /// # Arguments
    ///
    /// - `&str` - Paired PC identifier to locate.
    ///
    /// # Returns
    ///
    /// - `Option<&PairedPcProfile>` - Matching paired PC profile reference if present.
    #[must_use]
    pub fn find_peer(&self, pc_id: &str) -> Option<&PairedPcProfile> {
        self.get_peers()
            .iter()
            .find(|item: &&PairedPcProfile| item.get_id().as_str() == pc_id)
    }
}

/// Default protocol version initialization for [`RemotePairClaimResponse`].
impl Default for RemotePairClaimResponse {
    /// Returns a blank [`RemotePairClaimResponse`] populated with the canonical pairing protocol version.
    ///
    /// # Returns
    ///
    /// - `Self` - Default pairing claim response.
    fn default() -> Self {
        Self {
            device_id: String::new(),
            device_name: String::new(),
            workspace_name: String::new(),
            workspace_root: String::new(),
            active_model_label: String::new(),
            protocol_version: PAIR_PROTOCOL_VERSION_LABEL.to_string(),
        }
    }
}

/// Default schema version initialization for [`ConfigSyncQrPayload`].
impl Default for ConfigSyncQrPayload {
    /// Returns a blank [`ConfigSyncQrPayload`] initialized to protocol version `1`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default configuration sync QR payload.
    fn default() -> Self {
        Self {
            version: PAIR_PAYLOAD_VERSION,
            device_id: String::new(),
            device_name: String::new(),
            endpoint_url: String::new(),
            token: String::new(),
        }
    }
}

/// URI serialization and validation helpers for [`ConfigSyncQrPayload`].
impl ConfigSyncQrPayload {
    /// Encodes this LAN configuration sync payload into an `euv-agent://config-sync?v=1&...` URI.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted `euv-agent://config-sync?v=1&id=...&name=...&url=...&token=...` URI string.
    #[must_use]
    pub fn to_config_sync_uri(&self) -> String {
        let ver: u8 = if self.get_version() == 0 {
            PAIR_PAYLOAD_VERSION
        } else {
            self.get_version()
        };
        let id_enc: String = PeerPairingPayload::percent_encode(self.get_device_id().as_str());
        let name_enc: String = PeerPairingPayload::percent_encode(self.get_device_name().as_str());
        let url_enc: String = PeerPairingPayload::percent_encode(self.get_endpoint_url().as_str());
        let token_enc: String = PeerPairingPayload::percent_encode(self.get_token().as_str());
        format!(
            "{UNIFIED_QR_CONFIG_SYNC_PREFIX}?{PAIR_QUERY_KEY_VERSION}={ver}&{PAIR_QUERY_KEY_ID}={id_enc}&{PAIR_QUERY_KEY_NAME}={name_enc}&{PAIR_QUERY_KEY_URL}={url_enc}&{PAIR_QUERY_KEY_TOKEN}={token_enc}"
        )
    }

    /// Parses and validates an `euv-agent://config-sync?...` QR URI into a [`ConfigSyncQrPayload`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw `euv-agent://config-sync?...` URI string.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Validated LAN config sync payload or descriptive error.
    pub fn from_config_sync_uri(raw: &str) -> Result<Self, String> {
        let trimmed: &str = raw.trim();
        let Some(after_scheme) = trimmed.strip_prefix(UNIFIED_QR_CONFIG_SYNC_PREFIX) else {
            return Err(ERR_UNIFIED_QR_UNSUPPORTED_SCHEME.to_string());
        };
        let Some(query) = after_scheme.strip_prefix('?') else {
            return Err(ERR_PAIR_URI_INVALID.to_string());
        };
        if query.is_empty() {
            return Err(ERR_PAIR_URI_INVALID.to_string());
        }
        let mut payload: Self = Self::default();
        for pair in query.split('&') {
            if pair.is_empty() {
                continue;
            }
            let Some((raw_key, raw_val)) = pair.split_once('=') else {
                return Err(ERR_PAIR_URI_INVALID.to_string());
            };
            let key: String = PeerPairingPayload::percent_decode(raw_key)?;
            let val: String = PeerPairingPayload::percent_decode(raw_val)?;
            match key.as_str() {
                PAIR_QUERY_KEY_ID => {
                    let _: &mut Self = payload.set_device_id(val);
                }
                PAIR_QUERY_KEY_NAME => {
                    let _: &mut Self = payload.set_device_name(val);
                }
                PAIR_QUERY_KEY_URL => {
                    let _: &mut Self = payload.set_endpoint_url(val);
                }
                PAIR_QUERY_KEY_TOKEN => {
                    let _: &mut Self = payload.set_token(val);
                }
                PAIR_QUERY_KEY_VERSION => {
                    let parsed_ver: u8 = val
                        .parse::<u8>()
                        .map_err(|_| ERR_UNIFIED_QR_UNSUPPORTED_VERSION.to_string())?;
                    let _: &mut Self = payload.set_version(parsed_ver);
                }
                _ => {}
            }
        }
        payload.validated()
    }

    /// Validates version and required `endpoint_url` and `token` fields on this config sync payload.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Sanitized config sync payload or validation error.
    fn validated(mut self) -> Result<Self, String> {
        if self.get_version() != PAIR_PAYLOAD_VERSION {
            return Err(ERR_UNIFIED_QR_UNSUPPORTED_VERSION.to_string());
        }
        let clean_id: String = self.get_device_id().trim().to_string();
        let clean_name: String = self.get_device_name().trim().to_string();
        let clean_url: String = self
            .get_endpoint_url()
            .trim()
            .trim_end_matches('/')
            .to_string();
        let clean_token: String = self.get_token().trim().to_string();
        if clean_url.is_empty() {
            return Err(ERR_PAIR_URI_MISSING_URL.to_string());
        }
        if clean_token.is_empty() {
            return Err(ERR_PAIR_URI_MISSING_TOKEN.to_string());
        }
        let _: &mut Self = self
            .set_device_id(clean_id)
            .set_device_name(if clean_name.is_empty() {
                PAIR_DEFAULT_PC_NAME.to_string()
            } else {
                clean_name
            })
            .set_endpoint_url(clean_url)
            .set_token(clean_token);
        Ok(self)
    }
}

/// Default protocol version initialization for [`RemoteHostStateSnapshot`].
impl Default for RemoteHostStateSnapshot {
    /// Returns a default [`RemoteHostStateSnapshot`] initialized with canonical protocol version and default permission mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Default remote host state snapshot.
    fn default() -> Self {
        Self {
            device_id: String::new(),
            device_name: String::new(),
            workspace_name: String::new(),
            workspace_root: String::new(),
            active_model_label: String::new(),
            permission_mode: PermissionMode::default(),
            pending_approval_count: 0,
            protocol_version: PAIR_PROTOCOL_VERSION_LABEL.to_string(),
        }
    }
}

/// Static associated API wrappers on `PeerPairingPayload`.
impl PeerPairingPayload {
    /// Compresses and encodes a [`FullConfigTransferEnvelope`] into a self-contained `euv-agent://config-inline?z=<base64url(zlib(json))>` QR URI.
    ///
    /// # Arguments
    ///
    /// - `&FullConfigTransferEnvelope` - Full configuration transfer envelope to serialize and compress.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Encoded inline configuration QR URI or serialization/compression error.
    pub fn encode_config_inline_qr_uri(
        envelope: &FullConfigTransferEnvelope,
    ) -> Result<String, String> {
        encode_config_inline_qr_uri(envelope)
    }

    /// Parses any scanned QR code payload according to the unified `euv-agent://` protocol into a typed [`EuvAgentQrProtocol`] action.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw scanned QR code URI or legacy JSON pairing payload.
    ///
    /// # Returns
    ///
    /// - `Result<EuvAgentQrProtocol, String>` - Typed protocol dispatch target or crisp user-facing validation error.
    pub fn parse_qr_protocol(raw: &str) -> Result<EuvAgentQrProtocol, String> {
        parse_euv_agent_qr_protocol(raw)
    }
}
