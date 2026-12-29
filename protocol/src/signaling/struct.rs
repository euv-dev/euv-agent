use super::*;

/// Verified identity, capabilities, and optional direct LAN endpoints of one member node.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct SignalNodeMetadata {
    /// Stable device identifier unique within a network.
    pub(crate) device_id: String,
    /// Human-readable display name of the device or agent.
    pub(crate) device_name: String,
    /// Optional OS/platform label (`macOS`, `iOS`, `Android`, `Web`, `Linux`, `Windows`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) platform: Option<String>,
    /// Optional active workspace name advertised by the node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) workspace_name: Option<String>,
    /// Optional client protocol label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) protocol_version: Option<String>,
    /// Optional public key material for end-to-end key agreement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) public_key: Option<String>,
    /// Optional capability tags advertised by this agent node.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) capabilities: Vec<String>,
    /// Optional direct LAN bridge URLs advertised for local fast-path upgrades.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) direct_endpoints: Vec<String>,
}

/// Public runtime snapshot of one node inside a distributed signaling network.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SignalNodeInfo {
    /// Server-minted 128-bit hexadecimal node identifier stable across reconnects.
    pub(crate) node_id: String,
    /// Functional role inside the network.
    #[get(type(copy))]
    pub(crate) role: SignalNodeRole,
    /// Whether this node currently holds a live authenticated WebSocket connection.
    #[get(type(copy))]
    pub(crate) online: bool,
    /// Verified device metadata, capabilities, and direct endpoints.
    pub(crate) metadata: SignalNodeMetadata,
    /// Unix epoch timestamp in milliseconds when the node joined the network.
    #[get(type(copy))]
    pub(crate) joined_at_ms: u64,
    /// Unix epoch timestamp in milliseconds of the node's latest activity.
    #[get(type(copy))]
    pub(crate) last_seen_ms: u64,
}

/// Client-reported peer link health observation submitted via `ReportEdges`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct ReportedEdgeInput {
    /// Target peer node identifier observed by the reporting node.
    pub(crate) to_node_id: String,
    /// Physical or logical transport mechanism.
    #[get(type(copy))]
    pub(crate) transport: SignalLinkTransport,
    /// Optional measured round-trip latency in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(type(copy))]
    pub(crate) rtt_ms: Option<u32>,
    /// Whether this link is currently healthy.
    #[get(type(copy))]
    pub(crate) healthy: bool,
}

/// Directed connectivity edge exposed inside [`SignalTopologySnapshot`].
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SignalTopologyEdge {
    /// Source member node identifier.
    pub(crate) from_node_id: String,
    /// Destination member node identifier.
    pub(crate) to_node_id: String,
    /// Active transport mechanism for this edge.
    #[get(type(copy))]
    pub(crate) transport: SignalLinkTransport,
    /// Optional measured round-trip latency in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(type(copy))]
    pub(crate) rtt_ms: Option<u32>,
    /// Whether this edge is currently healthy and routable.
    #[get(type(copy))]
    pub(crate) healthy: bool,
    /// Unix epoch timestamp in milliseconds when this edge was last observed or synthesized.
    #[get(type(copy))]
    pub(crate) updated_at_ms: u64,
}

/// Complete live topology graph of a distributed signaling network.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct SignalTopologySnapshot {
    /// Bound 128-bit network identifier.
    pub(crate) network_id: String,
    /// Optional human-readable network display label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) network_name: Option<String>,
    /// Active topology mode (`direct`, `hub_spoke`, `mesh`, `hybrid`).
    #[get(type(copy))]
    pub(crate) topology_mode: SignalTopologyMode,
    /// Monotonic topology and membership epoch.
    #[get(type(copy))]
    pub(crate) epoch: u64,
    /// Maximum node capacity configured for this network.
    #[get(type(copy))]
    pub(crate) max_nodes: usize,
    /// Founding hub node identifier owning network lifecycle administration.
    pub(crate) hub_node_id: String,
    /// All active member nodes sorted deterministically by `joined_at_ms`, then `node_id`.
    pub(crate) nodes: Vec<SignalNodeInfo>,
    /// Combined synthesized signaling edges and client-reported direct LAN/WebRTC edges.
    pub(crate) edges: Vec<SignalTopologyEdge>,
    /// Unix epoch expiry timestamp in milliseconds.
    #[get(type(copy))]
    pub(crate) expires_at_ms: u64,
}

/// Invite credentials returned to a hub node when creating a network or minting an invite.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SignalInviteInfo {
    /// Server-minted 128-bit invite identifier.
    pub(crate) invite_id: String,
    /// 40-bit Crockford Base32 invite code formatted as `XXXX-XXXX`.
    pub(crate) join_code: String,
    /// 256-bit secret paired with `network_id` for QR zero-typing joins.
    pub(crate) join_secret: String,
    /// Optional role restriction list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) allowed_roles: Vec<SignalNodeRole>,
    /// Initial maximum uses configured for this invite.
    #[get(type(copy))]
    pub(crate) max_uses: u32,
    /// Remaining join uses before this invite is exhausted.
    #[get(type(copy))]
    pub(crate) remaining_uses: u32,
    /// Unix epoch expiry timestamp in milliseconds.
    #[get(type(copy))]
    pub(crate) expires_at_ms: u64,
}

/// Request payload sent to `POST /api/signal/v1/networks`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct CreateSignalNetworkRequest {
    /// Optional human-readable network name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) network_name: Option<String>,
    /// Topology mode (`direct`, `hub_spoke`, `mesh`, `hybrid`).
    #[get(type(copy))]
    pub(crate) topology_mode: SignalTopologyMode,
    /// Optional maximum member node capacity (`2..=64`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(type(copy))]
    pub(crate) max_nodes: Option<usize>,
    /// Optional founding node role (defaults to `hub`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(type(copy))]
    pub(crate) role: Option<SignalNodeRole>,
    /// Optional maximum uses for the initial invite.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(type(copy))]
    pub(crate) invite_max_uses: Option<u32>,
    /// Optional initial invite TTL in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(type(copy))]
    pub(crate) invite_ttl_secs: Option<u64>,
    /// Optional role restriction list for the initial invite.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) allowed_roles: Vec<SignalNodeRole>,
    /// Stable creator device identifier.
    pub(crate) device_id: String,
    /// Human-readable creator display name.
    pub(crate) device_name: String,
    /// Optional OS/platform label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) platform: Option<String>,
    /// Optional active workspace name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) workspace_name: Option<String>,
    /// Optional client protocol label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) protocol_version: Option<String>,
    /// Optional public key material.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) public_key: Option<String>,
    /// Optional capability tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) capabilities: Vec<String>,
    /// Optional direct LAN endpoints.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) direct_endpoints: Vec<String>,
}

/// Response payload returned by `POST /api/signal/v1/networks`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct CreateSignalNetworkResponse {
    /// Newly minted 128-bit hexadecimal network identifier.
    pub(crate) network_id: String,
    /// Newly minted 128-bit hexadecimal founding node identifier.
    pub(crate) node_id: String,
    /// 256-bit secret bound exclusively to the founding node.
    pub(crate) node_secret: String,
    /// Verified role of the founding node.
    #[get(type(copy))]
    pub(crate) role: SignalNodeRole,
    /// Active topology mode of the created network.
    #[get(type(copy))]
    pub(crate) topology_mode: SignalTopologyMode,
    /// Initial topology epoch.
    #[get(type(copy))]
    pub(crate) epoch: u64,
    /// Initial invite credentials (`join_code` + `join_secret`).
    pub(crate) invite: SignalInviteInfo,
    /// Initial network topology snapshot.
    pub(crate) topology: SignalTopologySnapshot,
    /// Canonical relative WebSocket upgrade path (`/api/signal/v1/ws`).
    pub(crate) ws_path: String,
    /// Unix epoch expiry timestamp in milliseconds.
    #[get(type(copy))]
    pub(crate) expires_at_ms: u64,
}

/// Request payload sent to `POST /api/signal/v1/networks/join`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct JoinSignalNetworkRequest {
    /// Optional 8-character Crockford Base32 invite code (`XXXX-XXXX`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) join_code: Option<String>,
    /// Optional target network identifier paired with `join_secret`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) network_id: Option<String>,
    /// Optional 256-bit invite secret paired with `network_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) join_secret: Option<String>,
    /// Optional requested node role (defaults to `agent`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(type(copy))]
    pub(crate) role: Option<SignalNodeRole>,
    /// Stable joining device identifier.
    pub(crate) device_id: String,
    /// Human-readable joining device display name.
    pub(crate) device_name: String,
    /// Optional OS/platform label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) platform: Option<String>,
    /// Optional active workspace name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) workspace_name: Option<String>,
    /// Optional client protocol label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) protocol_version: Option<String>,
    /// Optional public key material.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) public_key: Option<String>,
    /// Optional capability tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) capabilities: Vec<String>,
    /// Optional direct LAN endpoints.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) direct_endpoints: Vec<String>,
}

/// Response payload returned by `POST /api/signal/v1/networks/join`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct JoinSignalNetworkResponse {
    /// Joined 128-bit network identifier.
    pub(crate) network_id: String,
    /// Newly minted 128-bit member node identifier.
    pub(crate) node_id: String,
    /// 256-bit secret bound exclusively to this member node.
    pub(crate) node_secret: String,
    /// Verified role assigned to this member node.
    #[get(type(copy))]
    pub(crate) role: SignalNodeRole,
    /// Active topology mode of the network.
    #[get(type(copy))]
    pub(crate) topology_mode: SignalTopologyMode,
    /// Incremented topology epoch after joining.
    #[get(type(copy))]
    pub(crate) epoch: u64,
    /// Live network topology snapshot including this node.
    pub(crate) topology: SignalTopologySnapshot,
    /// Canonical relative WebSocket upgrade path (`/api/signal/v1/ws`).
    pub(crate) ws_path: String,
    /// Updated Unix epoch expiry timestamp in milliseconds.
    #[get(type(copy))]
    pub(crate) expires_at_ms: u64,
}

/// Request payload sent to `POST /api/signal/v1/networks/{network_id}/invites`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct CreateSignalInviteRequest {
    /// Optional maximum join uses permitted for the new invite.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(type(copy))]
    pub(crate) max_uses: Option<u32>,
    /// Optional invite lifetime in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(type(copy))]
    pub(crate) ttl_secs: Option<u64>,
    /// Optional role restriction list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) allowed_roles: Vec<SignalNodeRole>,
}

/// Health snapshot returned by `GET /api/signal/v1/health`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct SignalHealthResponse {
    /// Health status string (`"ok"`).
    pub(crate) status: String,
    /// Signaling protocol version string (`"euv-signal/v2"`).
    pub(crate) protocol: String,
    /// Current number of active distributed signaling networks.
    #[get(type(copy))]
    pub(crate) active_networks: usize,
    /// Total member nodes currently registered across all active networks.
    #[get(type(copy))]
    pub(crate) active_nodes: usize,
    /// Total member nodes currently online.
    #[get(type(copy))]
    pub(crate) online_nodes: usize,
    /// Canonical relative WebSocket upgrade path (`/api/signal/v1/ws`).
    pub(crate) ws_path: String,
    /// Maximum allowed WebSocket signaling frame size in bytes.
    #[get(type(copy))]
    pub(crate) max_frame_bytes: usize,
    /// Hard maximum member nodes per network.
    #[get(type(copy))]
    pub(crate) max_nodes_per_network: usize,
    /// Active network idle TTL in seconds.
    #[get(type(copy))]
    pub(crate) idle_ttl_secs: u64,
    /// Disconnected node reconnect grace window in seconds.
    #[get(type(copy))]
    pub(crate) reconnect_grace_secs: u64,
    /// Supported topology mode names.
    pub(crate) supported_topologies: Vec<String>,
}

/// Compact QR-scannable distributed signaling network invitation (`euv-agent://signal?...`).
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct SignalInviteQrPayload {
    /// QR payload version (`2`).
    #[get(type(copy))]
    pub(crate) version: u8,
    /// Signaling server HTTP/HTTPS base URL (defaults to `https://devhub.vip`).
    pub(crate) server_url: String,
    /// Canonical Crockford Base32 invite code (`XXXX-XXXX`).
    pub(crate) join_code: String,
    /// Optional 128-bit target network identifier paired with `join_secret`.
    pub(crate) network_id: String,
    /// Optional 256-bit invite secret for zero-typing QR joins.
    pub(crate) join_secret: String,
    /// Active topology mode of the target network.
    #[get(type(copy))]
    pub(crate) topology_mode: SignalTopologyMode,
    /// Human-readable network display name.
    pub(crate) network_name: String,
    /// Optional suggested member role when joining.
    #[get(type(copy))]
    pub(crate) suggested_role: Option<SignalNodeRole>,
}

/// Persisted membership record for one distributed signaling network stored in `signal_networks.json`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct SavedSignalNetworkProfile {
    /// Bound 128-bit signaling network identifier.
    pub(crate) network_id: String,
    /// Human-readable network display name.
    pub(crate) network_name: String,
    /// Signaling server base URL hosting this network.
    pub(crate) server_url: String,
    /// Configured network topology mode.
    #[get(type(copy))]
    pub(crate) topology_mode: SignalTopologyMode,
    /// Member node identifier bound to this device.
    pub(crate) node_id: String,
    /// 256-bit secret bound exclusively to `node_id`.
    pub(crate) node_secret: String,
    /// Member role inside this network.
    #[get(type(copy))]
    pub(crate) role: SignalNodeRole,
    /// Stable local device identifier used to authenticate.
    pub(crate) device_id: String,
    /// Most recently minted invite code (if hub).
    pub(crate) last_join_code: String,
    /// Most recently minted invite secret (if hub).
    pub(crate) last_join_secret: String,
    /// Unix epoch timestamp in seconds when this profile was last updated.
    #[get(type(copy))]
    pub(crate) updated_at_epoch_secs: u64,
}

/// Persistent store of joined or hosted distributed signaling networks (`signal_networks.json`).
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
#[serde(default)]
pub struct SignalNetworkStore {
    /// Store schema version (`1`).
    #[get(type(copy))]
    pub(crate) version: u32,
    /// Ordered list of saved signaling network memberships.
    pub(crate) networks: Vec<SavedSignalNetworkProfile>,
    /// Stable persisted local device identifier reused across signaling sessions on this host.
    #[new(skip)]
    #[serde(default)]
    pub(crate) device_id: String,
}

/// Structured message summary emitted into the client activity feed for incoming/outgoing mesh relays.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct SignalRelayLogEntry {
    /// Bound network identifier.
    pub(crate) network_id: String,
    /// Monotonic server sequence number (0 for locally sent records).
    #[get(type(copy))]
    pub(crate) seq: u64,
    /// Sender node identifier.
    pub(crate) from_node_id: String,
    /// Sender role.
    #[get(type(copy))]
    pub(crate) from_role: SignalNodeRole,
    /// Effective routing scope.
    #[get(type(copy))]
    pub(crate) scope: SignalRouteScope,
    /// Target node identifier or scope label.
    pub(crate) target_label: String,
    /// Concise human-readable payload summary.
    pub(crate) summary: String,
    /// Server or local timestamp in milliseconds.
    #[get(type(copy))]
    pub(crate) timestamp_ms: u64,
    /// Whether this record was sent locally (`true`) or received from a peer (`false`).
    #[get(type(copy))]
    pub(crate) outbound: bool,
}
