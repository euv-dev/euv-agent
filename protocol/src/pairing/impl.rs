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
            LlmStreamEvent::SubagentEvent { agent_id, event } => Self::SubagentEvent {
                agent_id,
                event: Box::new(Self::from_llm_event(*event)),
            },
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
            Self::SubagentEvent { agent_id, event } => LlmStreamEvent::SubagentEvent {
                agent_id,
                event: Box::new(event.into_llm_event()),
            },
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
            remote_models: Vec::new(),
            remote_model_catalog_version: 0,
            active_profile_id: String::new(),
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
            remote_models: Vec::new(),
            remote_model_catalog_version: 0,
            active_profile_id: String::new(),
        }
    }
}

/// Redacting [`Debug`] formatting for [`PairedPcProfile`] ensuring bearer pairing tokens never print.
impl Debug for PairedPcProfile {
    /// Formats paired PC metadata while masking the shared pairing token with `"[REDACTED]"`.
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
            endpoint_url,
            token,
            workspace_name,
            model_label,
            paired_at_epoch_secs,
            last_seen_epoch_secs,
            online,
        } = self;
        let masked_token: &str = redact_secret_display(token.as_str());
        formatter
            .debug_struct(DBG_STRUCT_PAIRED_PC_PROFILE)
            .field(PROFILE_FIELD_ID, id)
            .field(PROFILE_FIELD_NAME, name)
            .field(DBG_FIELD_ENDPOINT_URL, endpoint_url)
            .field(DBG_FIELD_TOKEN, &masked_token)
            .field(DBG_FIELD_WORKSPACE_NAME, workspace_name)
            .field(DBG_FIELD_MODEL_LABEL, model_label)
            .field(DBG_FIELD_PAIRED_AT, paired_at_epoch_secs)
            .field(DBG_FIELD_LAST_SEEN, last_seen_epoch_secs)
            .field(DBG_FIELD_ONLINE, online)
            .finish()
    }
}

/// Redacting [`Debug`] formatting for [`RemoteChatStreamRequest`] masking encrypted model envelopes and persona details.
impl Debug for RemoteChatStreamRequest {
    /// Formats remote chat stream request metadata using the redacting [`RemoteChatModelSelection`] formatter.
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
            thread_id,
            messages,
            permission_mode,
            custom_system_persona,
            occupancy_pct,
            compact_threshold_pct,
            model_selection,
            ..
        } = self;
        let msg_count: usize = messages.len();
        let has_persona: bool = custom_system_persona.is_some();
        formatter
            .debug_struct(DBG_STRUCT_REMOTE_CHAT_REQ)
            .field(DBG_FIELD_THREAD_ID, thread_id)
            .field(DBG_FIELD_MESSAGES_COUNT, &msg_count)
            .field(DBG_FIELD_PERMISSION_MODE, permission_mode)
            .field(DBG_FIELD_HAS_PERSONA, &has_persona)
            .field(DBG_FIELD_OCCUPANCY_PCT, occupancy_pct)
            .field(DBG_FIELD_COMPACT_THRESHOLD_PCT, compact_threshold_pct)
            .field(DBG_FIELD_MODEL_SELECTION, model_selection)
            .finish()
    }
}

/// Sanitized factory and optional pricing accessor for [`RemoteModelCatalogEntry`].
impl RemoteModelCatalogEntry {
    /// Returns the optional per-million-token pricing table attached to this remote model catalog entry.
    ///
    /// # Returns
    ///
    /// - `Option<&ModelPricingPerMillion>` - Pricing table reference when present.
    #[must_use]
    pub fn try_get_pricing(&self) -> Option<&ModelPricingPerMillion> {
        let Self { pricing, .. } = self;
        pricing.as_ref()
    }

    /// Constructs a strictly sanitized [`RemoteModelCatalogEntry`] from a host [`ModelProviderProfile`] without copying any secrets.
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Host provider profile to sanitize for remote discovery.
    /// - `bool` - Whether this profile is currently active on the host PC.
    ///
    /// # Returns
    ///
    /// - `Self` - Secret-free remote model catalog entry.
    #[must_use]
    pub fn from_profile(profile: &ModelProviderProfile, is_active: bool) -> Self {
        let display_name: String = if profile.get_name().trim().is_empty() {
            profile.get_model_id().clone()
        } else {
            profile.get_name().clone()
        };
        let has_api_key: bool = !profile.get_api_key().trim().is_empty();
        let mut entry: Self = Self::new(
            profile.get_id().clone(),
            display_name,
            profile.get_model_id().clone(),
            profile.get_wire_api(),
            profile.get_context_window(),
            is_active,
            has_api_key,
        );
        let _: &mut Self = entry.set_pricing(profile.try_get_pricing().cloned());
        entry
    }
}

/// Redacting [`Debug`] formatting for [`EphemeralModelForwardPayload`] ensuring API keys and sensitive headers never print.
impl Debug for EphemeralModelForwardPayload {
    /// Formats ephemeral model payload metadata while replacing `api_key` and sensitive custom headers with `"[REDACTED]"`.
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
            wire_api,
            base_url,
            api_key,
            model_id,
            context_window,
            request_params,
            custom_headers,
            pricing,
        } = self;
        let masked_key: &str = redact_secret_display(api_key.as_str());
        let masked_headers: BTreeMap<String, String> = redact_custom_headers(custom_headers);
        formatter
            .debug_struct(DBG_STRUCT_EPHEMERAL_PAYLOAD)
            .field(PROFILE_FIELD_WIRE_API, wire_api)
            .field(PROFILE_FIELD_BASE_URL, base_url)
            .field(PROFILE_FIELD_API_KEY, &masked_key)
            .field(PROFILE_FIELD_MODEL_ID, model_id)
            .field(PROFILE_FIELD_CONTEXT_WINDOW, context_window)
            .field(PROFILE_FIELD_REQUEST_PARAMS, request_params)
            .field(PROFILE_FIELD_CUSTOM_HEADERS, &masked_headers)
            .field(PROFILE_FIELD_PRICING, pricing)
            .finish()
    }
}

/// Automatic volatile memory zeroization when an [`EphemeralModelForwardPayload`] is dropped.
impl Drop for EphemeralModelForwardPayload {
    /// Scrubs `api_key`, `base_url`, and every custom header entry via volatile writes on drop.
    fn drop(&mut self) {
        self.zeroize_in_place();
    }
}

/// Conversion, redaction, and volatile scrubbing helpers for [`EphemeralModelForwardPayload`].
impl EphemeralModelForwardPayload {
    /// Returns the optional per-million-token pricing table attached to this ephemeral payload.
    ///
    /// # Returns
    ///
    /// - `Option<&ModelPricingPerMillion>` - Pricing table reference when configured.
    #[must_use]
    pub fn try_get_pricing(&self) -> Option<&ModelPricingPerMillion> {
        let Self { pricing, .. } = self;
        pricing.as_ref()
    }

    /// Builds an [`EphemeralModelForwardPayload`] from a resolved local [`ModelProviderProfile`].
    ///
    /// # Arguments
    ///
    /// - `&ModelProviderProfile` - Resolved local provider profile to forward ephemerally.
    ///
    /// # Returns
    ///
    /// - `Self` - Ephemeral model payload ready for AEAD encryption.
    #[must_use]
    pub fn from_profile(profile: &ModelProviderProfile) -> Self {
        let mut payload: Self = Self::new(
            profile.get_wire_api(),
            profile.get_base_url().clone(),
            profile.get_api_key().clone(),
            profile.get_model_id().clone(),
            profile.get_context_window(),
        );
        let _: &mut Self = payload
            .set_request_params(profile.get_request_params().clone())
            .set_custom_headers(profile.get_custom_headers().clone())
            .set_pricing(profile.try_get_pricing().cloned());
        payload
    }

    /// Converts this decrypted ephemeral payload into a synthetic RAM-only [`ModelProviderProfile`] with ID `__ephemeral_<lease_id>`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Unique ephemeral lease identifier.
    ///
    /// # Returns
    ///
    /// - `ModelProviderProfile` - Synthetic in-memory provider profile for one-turn execution.
    #[must_use]
    pub fn to_ephemeral_provider_profile(&self, lease_id: &str) -> ModelProviderProfile {
        let synthetic_id: String = format!("{EPHEMERAL_PROFILE_ID_PREFIX}{}", lease_id.trim());
        let display_name: String = if self.get_model_id().trim().is_empty() {
            EPHEMERAL_FALLBACK_DISPLAY_NAME.to_string()
        } else {
            self.get_model_id().clone()
        };
        let mut profile: ModelProviderProfile = ModelProviderProfile::new(
            synthetic_id,
            display_name,
            self.get_wire_api(),
            self.get_base_url().clone(),
            self.get_api_key().clone(),
            self.get_model_id().clone(),
        );
        let _: &mut ModelProviderProfile = profile
            .set_context_window(self.get_context_window())
            .set_request_params(self.get_request_params().clone())
            .set_custom_headers(self.get_custom_headers().clone())
            .set_pricing(self.try_get_pricing().cloned());
        profile
    }

    /// Collects every non-empty secret string (`api_key` and sensitive `custom_headers` values) for SSE error scrubbing.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - List of secret substrings that must be scrubbed from outbound diagnostics.
    #[must_use]
    pub fn collect_sensitive_values(&self) -> Vec<String> {
        let mut secrets: Vec<String> = Vec::new();
        let raw_key: &str = self.get_api_key().trim();
        if !raw_key.is_empty() {
            secrets.push(raw_key.to_string());
        }
        for (hk, hv) in self.get_custom_headers().iter() {
            let trimmed_val: &str = hv.trim();
            if is_sensitive_header_key(hk.as_str()) && !trimmed_val.is_empty() {
                secrets.push(trimmed_val.to_string());
            }
        }
        secrets
    }

    /// Overwrites `api_key`, `base_url`, and every `custom_headers` entry in place using volatile writes.
    pub fn zeroize_in_place(&mut self) {
        let Self {
            api_key,
            base_url,
            custom_headers,
            ..
        } = self;
        zeroize_string(api_key);
        zeroize_string(base_url);
        zeroize_map(custom_headers);
    }
}

/// Redacting [`Debug`] formatting for [`EncryptedEphemeralModelEnvelope`] masking nonce, ciphertext, and authentication tag bytes.
impl Debug for EncryptedEphemeralModelEnvelope {
    /// Formats envelope metadata while masking cryptographic material with `"[REDACTED]"`.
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
            version,
            lease_id,
            ttl_secs,
            ..
        } = self;
        formatter
            .debug_struct(DBG_STRUCT_ENCRYPTED_ENVELOPE)
            .field(DBG_FIELD_VERSION, version)
            .field(DBG_FIELD_LEASE_ID, lease_id)
            .field(DBG_FIELD_TTL_SECS, ttl_secs)
            .field(DBG_FIELD_PAYLOAD, &SECRET_REDACTED_PLACEHOLDER)
            .finish()
    }
}

/// Authenticated Encrypt-then-MAC (`ChaCha20` + `HMAC-SHA256`) construction and decryption for [`EncryptedEphemeralModelEnvelope`].
impl EncryptedEphemeralModelEnvelope {
    /// Encrypts `payload` for a paired remote host using `auth_token`, binding `version`, `lease_id`, `thread_id`, and `nonce` into the MAC.
    ///
    /// # Arguments
    ///
    /// - `&str` - Non-empty shared bridge authentication token.
    /// - `&str` - Bound conversation thread identifier.
    /// - `String` - Unique ephemeral lease identifier.
    /// - `u64` - Requested lease lifetime in seconds (`0` defaults to `120`; clamped to `10..=600`).
    /// - `[u8; 12]` - Fresh 96-bit ChaCha20 nonce.
    /// - `&EphemeralModelForwardPayload` - Ephemeral model credentials to encrypt.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Sealed AEAD envelope or error when authentication or serialization fails.
    pub fn encrypt_for_remote(
        auth_token: &str,
        thread_id: &str,
        lease_id: String,
        ttl_secs: u64,
        nonce: [u8; 12],
        payload: &EphemeralModelForwardPayload,
    ) -> Result<Self, String> {
        if auth_token.trim().is_empty() {
            return Err(ERR_EPHEMERAL_AUTH_REQUIRED.to_string());
        }
        let clean_lease: String = lease_id.trim().to_string();
        if clean_lease.is_empty() {
            return Err(ERR_EPHEMERAL_EMPTY_LEASE_ID.to_string());
        }
        let effective_ttl: u64 = clamp_ephemeral_ttl(ttl_secs);
        let mut plaintext: Vec<u8> = to_vec(payload)
            .map_err(|err: Error| format!("encode ephemeral payload failed: {err}"))?;
        let sealed_res: Result<(Vec<u8>, [u8; 32]), String> = encrypt_ephemeral_bytes(
            auth_token,
            EPHEMERAL_ENVELOPE_VERSION,
            thread_id,
            clean_lease.as_str(),
            nonce,
            &plaintext,
        );
        zeroize_bytes(&mut plaintext);
        let (ciphertext, tag): (Vec<u8>, [u8; 32]) = sealed_res?;
        Ok(Self::new(
            EPHEMERAL_ENVELOPE_VERSION,
            clean_lease,
            effective_ttl,
            encode_base64url(&nonce),
            encode_base64url(&ciphertext),
            encode_base64url(&tag),
        ))
    }

    /// Verifies the HMAC-SHA256 tag in constant time with `(version, lease_id, thread_id, nonce)` AAD and decrypts the ephemeral payload, zeroizing the intermediate plaintext buffer before returning.
    ///
    /// # Arguments
    ///
    /// - `&str` - Non-empty shared bridge authentication token.
    /// - `&str` - Bound conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `Result<EphemeralModelForwardPayload, String>` - Verified decrypted payload or authentication/decode error.
    pub fn decrypt_from_remote(
        &self,
        auth_token: &str,
        thread_id: &str,
    ) -> Result<EphemeralModelForwardPayload, String> {
        if auth_token.trim().is_empty() {
            return Err(ERR_EPHEMERAL_AUTH_REQUIRED.to_string());
        }
        if self.get_version() != EPHEMERAL_ENVELOPE_VERSION {
            return Err(ERR_EPHEMERAL_UNSUPPORTED_VERSION.to_string());
        }
        let nonce_vec: Vec<u8> = decode_base64url(self.get_nonce_b64().as_str())?;
        if nonce_vec.len() != CHACHA20_NONCE_LEN {
            return Err(ERR_EPHEMERAL_INVALID_NONCE.to_string());
        }
        let mut nonce: [u8; 12] = [0_u8; 12];
        nonce.copy_from_slice(&nonce_vec);
        let tag_vec: Vec<u8> = decode_base64url(self.get_tag_b64().as_str())?;
        if tag_vec.len() != SHA256_DIGEST_LEN {
            return Err(ERR_EPHEMERAL_INVALID_TAG.to_string());
        }
        let mut tag: [u8; 32] = [0_u8; 32];
        tag.copy_from_slice(&tag_vec);
        let ciphertext: Vec<u8> = decode_base64url(self.get_ciphertext_b64().as_str())?;
        let mut plaintext: Vec<u8> = decrypt_ephemeral_bytes(
            auth_token,
            self.get_version(),
            thread_id,
            self.get_lease_id().as_str(),
            nonce,
            &ciphertext,
            &tag,
        )?;
        let parsed: Result<EphemeralModelForwardPayload, String> =
            from_slice::<EphemeralModelForwardPayload>(&plaintext)
                .map_err(|err: Error| format!("decode ephemeral payload failed: {err}"));
        zeroize_bytes(&mut plaintext);
        parsed
    }
}

/// Redacting [`Debug`] formatting for [`RemoteChatModelSelection`].
impl Debug for RemoteChatModelSelection {
    /// Formats the remote model selection variant without exposing encrypted envelope material.
    ///
    /// # Arguments
    ///
    /// - `&mut Formatter<'_>` - Target formatter instance.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting outcome.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::RemoteDefault => formatter.write_str(DBG_VARIANT_REMOTE_DEFAULT),
            Self::RemoteProfile { profile_id } => formatter
                .debug_struct(DBG_VARIANT_REMOTE_PROFILE)
                .field(DBG_FIELD_PROFILE_ID, profile_id)
                .finish(),
            Self::EphemeralForwarded { envelope } => formatter
                .debug_struct(DBG_VARIANT_EPHEMERAL_FORWARDED)
                .field(DBG_FIELD_ENVELOPE, envelope)
                .finish(),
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
