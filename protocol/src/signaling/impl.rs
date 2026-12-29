use super::*;

/// Token conversion helpers for [`SignalTopologyMode`].
impl SignalTopologyMode {
    /// Returns the canonical snake_case wire token for this topology mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical wire token (`direct`, `hub_spoke`, `mesh`, or `hybrid`).
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Direct => SIGNAL_MODE_DIRECT,
            Self::HubSpoke => SIGNAL_MODE_HUB_SPOKE,
            Self::Mesh => SIGNAL_MODE_MESH,
            Self::Hybrid => SIGNAL_MODE_HYBRID,
        }
    }

    /// Parses a case-insensitive topology mode token (`direct`, `hub_spoke`, `mesh`, `hybrid`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw topology mode token.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching topology mode if recognized.
    #[must_use]
    pub fn from_token(raw: &str) -> Option<Self> {
        parse_signal_topology_mode(raw)
    }

    /// Maps a 0-based UI selector index (`0..=3`) onto its [`SignalTopologyMode`].
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based topology index (`0=Direct`, `1=HubSpoke`, `2=Mesh`, `3=Hybrid`).
    ///
    /// # Returns
    ///
    /// - `Self` - Corresponding topology mode (defaults to `Mesh`).
    #[must_use]
    pub fn from_index(idx: usize) -> Self {
        match idx {
            0 => Self::Direct,
            1 => Self::HubSpoke,
            3 => Self::Hybrid,
            _ => Self::Mesh,
        }
    }

    /// Returns the 0-based UI selector index for this topology mode.
    ///
    /// # Returns
    ///
    /// - `usize` - Index `0..=3`.
    #[must_use]
    pub fn to_index(&self) -> usize {
        match self {
            Self::Direct => 0,
            Self::HubSpoke => 1,
            Self::Mesh => 2,
            Self::Hybrid => 3,
        }
    }
}

/// Token conversion helpers for [`SignalNodeRole`].
impl SignalNodeRole {
    /// Returns the canonical snake_case wire token for this node role.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical wire token (`hub`, `agent`, `worker`, `controller`, or `relay`).
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Hub => SIGNAL_ROLE_HUB,
            Self::Agent => SIGNAL_ROLE_AGENT,
            Self::Worker => SIGNAL_ROLE_WORKER,
            Self::Controller => SIGNAL_ROLE_CONTROLLER,
            Self::Relay => SIGNAL_ROLE_RELAY,
        }
    }

    /// Parses a case-insensitive node role token.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw node role token.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching node role if recognized.
    #[must_use]
    pub fn from_token(raw: &str) -> Option<Self> {
        parse_signal_node_role(raw)
    }

    /// Maps a 0-based UI selector index (`0..=4`) onto its [`SignalNodeRole`].
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based role index (`0=Hub`, `1=Agent`, `2=Worker`, `3=Controller`, `4=Relay`).
    ///
    /// # Returns
    ///
    /// - `Self` - Corresponding node role.
    #[must_use]
    pub fn from_index(idx: usize) -> Self {
        match idx {
            0 => Self::Hub,
            2 => Self::Worker,
            3 => Self::Controller,
            4 => Self::Relay,
            _ => Self::Agent,
        }
    }

    /// Returns the 0-based UI selector index for this node role.
    ///
    /// # Returns
    ///
    /// - `usize` - Index `0..=4`.
    #[must_use]
    pub fn to_index(&self) -> usize {
        match self {
            Self::Hub => 0,
            Self::Agent => 1,
            Self::Worker => 2,
            Self::Controller => 3,
            Self::Relay => 4,
        }
    }
}

/// Token conversion helpers for [`SignalRouteScope`].
impl SignalRouteScope {
    /// Returns the canonical snake_case wire token for this routing scope.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical wire token (`unicast`, `multicast`, `broadcast`, `hub`, or `role`).
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Unicast => SIGNAL_SCOPE_UNICAST,
            Self::Multicast => SIGNAL_SCOPE_MULTICAST,
            Self::Broadcast => SIGNAL_SCOPE_BROADCAST,
            Self::Hub => SIGNAL_SCOPE_HUB,
            Self::Role => SIGNAL_SCOPE_ROLE,
        }
    }

    /// Parses a case-insensitive routing scope token.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw routing scope token.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching routing scope if recognized.
    #[must_use]
    pub fn from_token(raw: &str) -> Option<Self> {
        parse_signal_route_scope(raw)
    }
}

/// Graph inspection helpers for [`SignalTopologySnapshot`].
impl SignalTopologySnapshot {
    /// Returns the count of member nodes currently marked online.
    ///
    /// # Returns
    ///
    /// - `usize` - Online node count.
    #[must_use]
    pub fn online_node_count(&self) -> usize {
        self.get_nodes()
            .iter()
            .filter(|node: &&SignalNodeInfo| node.get_online())
            .count()
    }

    /// Looks up a member node snapshot by its server-minted `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Member node identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&SignalNodeInfo>` - Matching node reference when present.
    #[must_use]
    pub fn find_node(&self, node_id: &str) -> Option<&SignalNodeInfo> {
        self.get_nodes()
            .iter()
            .find(|node: &&SignalNodeInfo| node.get_node_id().as_str() == node_id)
    }

    /// Returns all online member nodes matching `role`.
    ///
    /// # Arguments
    ///
    /// - `SignalNodeRole` - Target role filter.
    ///
    /// # Returns
    ///
    /// - `Vec<&SignalNodeInfo>` - Matching online nodes.
    #[must_use]
    pub fn online_nodes_with_role(&self, role: SignalNodeRole) -> Vec<&SignalNodeInfo> {
        self.get_nodes()
            .iter()
            .filter(|node: &&SignalNodeInfo| node.get_online() && node.get_role() == role)
            .collect()
    }
}

/// Default initialization for [`SignalInviteQrPayload`].
impl Default for SignalInviteQrPayload {
    /// Creates an empty distributed signaling invite pointing at `https://devhub.vip`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default invite payload with version `2` and `DEFAULT_SIGNALING_SERVER_URL`.
    fn default() -> Self {
        Self {
            version: SIGNAL_QR_PAYLOAD_VERSION,
            server_url: DEFAULT_SIGNALING_SERVER_URL.to_string(),
            join_code: String::new(),
            network_id: String::new(),
            join_secret: String::new(),
            topology_mode: SignalTopologyMode::Mesh,
            network_name: String::new(),
            suggested_role: None,
        }
    }
}

/// URI serialization, parsing, join-code normalization, and WebSocket URL helpers on [`SignalInviteQrPayload`].
impl SignalInviteQrPayload {
    /// Normalizes a candidate Crockford Base32 invite code into `XXXX-XXXX`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw invite code string.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Normalized `XXXX-XXXX` code when valid.
    #[must_use]
    pub fn normalize_join_code(raw: &str) -> Option<String> {
        normalize_signal_join_code(raw)
    }

    /// Converts an HTTP/HTTPS signaling server base URL and path into a WS/WSS URL.
    ///
    /// # Arguments
    ///
    /// - `&str` - Signaling base URL.
    /// - `&str` - Relative WebSocket path.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - WebSocket URL or validation error.
    pub fn http_to_ws_url(base_url: &str, ws_path: &str) -> Result<String, String> {
        convert_http_to_ws_url(base_url, ws_path)
    }

    /// Encodes this invite into a compact `euv-agent://signal?v=2&...` QR URI.
    ///
    /// # Returns
    ///
    /// - `String` - Percent-encoded `euv-agent://signal?...` URI.
    #[must_use]
    pub fn to_signal_uri(&self) -> String {
        let ver: u8 = if self.get_version() == 0 {
            SIGNAL_QR_PAYLOAD_VERSION
        } else {
            self.get_version()
        };
        let srv_raw: &str = self.get_server_url().trim().trim_end_matches('/');
        let srv_use: &str = if srv_raw.is_empty() {
            DEFAULT_SIGNALING_SERVER_URL
        } else {
            srv_raw
        };
        let srv_enc: String = PeerPairingPayload::percent_encode(srv_use);
        let code_enc: String = PeerPairingPayload::percent_encode(self.get_join_code().as_str());
        let mode_str: &str = self.get_topology_mode().as_str();
        let mut out: String = format!(
            "{UNIFIED_QR_SIGNAL_PREFIX}?{PAIR_QUERY_KEY_VERSION}={ver}&{SIGNAL_QUERY_KEY_SERVER}={srv_enc}&{SIGNAL_QUERY_KEY_MODE}={mode_str}"
        );
        if !code_enc.is_empty() {
            out.push_str(&format!("&{SIGNAL_QUERY_KEY_CODE}={code_enc}"));
        }
        if !self.get_network_id().trim().is_empty() {
            let net_enc: String = PeerPairingPayload::percent_encode(self.get_network_id().trim());
            out.push_str(&format!("&{SIGNAL_QUERY_KEY_NET}={net_enc}"));
        }
        if !self.get_join_secret().trim().is_empty() {
            let sec_enc: String = PeerPairingPayload::percent_encode(self.get_join_secret().trim());
            out.push_str(&format!("&{SIGNAL_QUERY_KEY_SECRET}={sec_enc}"));
        }
        if !self.get_network_name().trim().is_empty() {
            let name_enc: String =
                PeerPairingPayload::percent_encode(self.get_network_name().trim());
            out.push_str(&format!("&{SIGNAL_QUERY_KEY_NAME}={name_enc}"));
        }
        if let Some(role) = self.get_suggested_role() {
            out.push_str(&format!("&{SIGNAL_QUERY_KEY_ROLE}={}", role.as_str()));
        }
        out
    }

    /// Parses an `euv-agent://signal?...` URI or bare Crockford Base32 `XXXX-XXXX` invite code.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw scanned QR URI or user-entered invite code.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Validated distributed invite payload or error.
    pub fn from_signal_uri(raw: &str) -> Result<Self, String> {
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() {
            return Err(ERR_SIGNAL_INVITE_INVALID.to_string());
        }
        if let Some(norm_code) = normalize_signal_join_code(trimmed) {
            let mut payload: Self = Self::default();
            let _: &mut Self = payload
                .set_server_url(String::new())
                .set_join_code(norm_code);
            return Ok(payload);
        }
        let Some(after_scheme) = trimmed.strip_prefix(UNIFIED_QR_SIGNAL_PREFIX) else {
            return Err(ERR_SIGNAL_INVITE_INVALID.to_string());
        };
        let Some(query) = after_scheme.strip_prefix('?') else {
            return Err(ERR_SIGNAL_INVITE_INVALID.to_string());
        };
        if query.is_empty() {
            return Err(ERR_SIGNAL_INVITE_INVALID.to_string());
        }
        let mut payload: Self = Self::default();
        for pair in query.split('&') {
            if pair.is_empty() {
                continue;
            }
            let Some((raw_key, raw_val)) = pair.split_once('=') else {
                return Err(ERR_SIGNAL_INVITE_INVALID.to_string());
            };
            let key: String = PeerPairingPayload::percent_decode(raw_key)?;
            let val: String = PeerPairingPayload::percent_decode(raw_val)?;
            match key.as_str() {
                PAIR_QUERY_KEY_VERSION => {
                    let ver: u8 = val
                        .parse::<u8>()
                        .map_err(|_| ERR_UNIFIED_QR_UNSUPPORTED_VERSION.to_string())?;
                    let _: &mut Self = payload.set_version(ver);
                }
                SIGNAL_QUERY_KEY_SERVER => {
                    let clean_srv: String = val.trim().trim_end_matches('/').to_string();
                    if !clean_srv.is_empty() {
                        let _: &mut Self = payload.set_server_url(clean_srv);
                    }
                }
                SIGNAL_QUERY_KEY_CODE => {
                    if let Some(norm) = normalize_signal_join_code(&val) {
                        let _: &mut Self = payload.set_join_code(norm);
                    }
                }
                SIGNAL_QUERY_KEY_NET => {
                    let _: &mut Self = payload.set_network_id(val.trim().to_string());
                }
                SIGNAL_QUERY_KEY_SECRET => {
                    let _: &mut Self = payload.set_join_secret(val.trim().to_string());
                }
                SIGNAL_QUERY_KEY_MODE => {
                    if let Some(mode) = parse_signal_topology_mode(&val) {
                        let _: &mut Self = payload.set_topology_mode(mode);
                    }
                }
                SIGNAL_QUERY_KEY_NAME => {
                    let _: &mut Self = payload.set_network_name(val.trim().to_string());
                }
                SIGNAL_QUERY_KEY_ROLE => {
                    let _: &mut Self = payload.set_suggested_role(parse_signal_node_role(&val));
                }
                _ => {}
            }
        }
        if payload.get_version() != SIGNAL_QR_PAYLOAD_VERSION {
            return Err(ERR_UNIFIED_QR_UNSUPPORTED_VERSION.to_string());
        }
        let has_code: bool = !payload.get_join_code().is_empty();
        let has_secret_pair: bool =
            !payload.get_network_id().is_empty() && !payload.get_join_secret().is_empty();
        if !has_code && !has_secret_pair {
            return Err(ERR_SIGNAL_INVITE_INVALID.to_string());
        }
        let _: String = convert_http_to_ws_url(payload.get_server_url(), SIGNAL_WS_PATH)?;
        Ok(payload)
    }
}

/// Default initialization for [`SignalNetworkStore`].
impl Default for SignalNetworkStore {
    /// Creates an empty [`SignalNetworkStore`] initialized to schema version `1`.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty signaling network store.
    fn default() -> Self {
        Self {
            version: SIGNAL_NETWORK_STORE_VERSION,
            networks: Vec::new(),
            device_id: String::new(),
        }
    }
}

/// Collection helpers for [`SignalNetworkStore`].
impl SignalNetworkStore {
    /// Inserts a new [`SavedSignalNetworkProfile`] or updates an existing profile with matching `network_id`.
    ///
    /// # Arguments
    ///
    /// - `SavedSignalNetworkProfile` - Network profile to insert or update.
    pub fn upsert_network(&mut self, profile: SavedSignalNetworkProfile) {
        let target_id: String = profile.get_network_id().clone();
        let items: &mut Vec<SavedSignalNetworkProfile> = self.get_mut_networks();
        if let Some(existing) = items
            .iter_mut()
            .find(|item: &&mut SavedSignalNetworkProfile| item.get_network_id() == &target_id)
        {
            *existing = profile;
        } else {
            items.push(profile);
        }
    }

    /// Removes the saved network matching `network_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Network identifier to remove.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one network was removed.
    pub fn remove_network(&mut self, network_id: &str) -> bool {
        let items: &mut Vec<SavedSignalNetworkProfile> = self.get_mut_networks();
        let before: usize = items.len();
        items.retain(|item: &SavedSignalNetworkProfile| {
            item.get_network_id().as_str() != network_id
        });
        items.len() != before
    }

    /// Looks up a saved signaling network by `network_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target network identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&SavedSignalNetworkProfile>` - Matching saved network reference if present.
    #[must_use]
    pub fn find_network(&self, network_id: &str) -> Option<&SavedSignalNetworkProfile> {
        self.get_networks()
            .iter()
            .find(|item: &&SavedSignalNetworkProfile| item.get_network_id().as_str() == network_id)
    }
}
