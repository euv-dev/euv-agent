use super::*;

/// Supported distributed agent network topology modes matching `commerce-suite` `euv-signal/v2`.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum SignalTopologyMode {
    /// Strict 1:1 direct pairing between two nodes (`max_nodes == 2`).
    Direct,
    /// One-to-many star topology routing spokes, workers, and controllers through hub node(s).
    HubSpoke,
    /// Many-to-many full or partial mesh enabling peer-to-peer communication among all members.
    #[default]
    Mesh,
    /// Federated multi-hub and relay topology combining star clusters with mesh backbones.
    Hybrid,
}

/// Functional role of an agent or control surface inside a distributed signaling network.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum SignalNodeRole {
    /// Primary coordinator node authorized to mint invites, remove nodes, and close the network.
    Hub,
    /// Peer autonomous agent node participating in bidirectional task execution and messaging.
    #[default]
    Agent,
    /// Dedicated compute or tool worker node accepting delegated tasks from hubs or agents.
    Worker,
    /// Human operator client controlling and observing network agents across devices.
    Controller,
    /// Gateway or bridge node forwarding messages across isolated network segments.
    Relay,
}

/// Transport mechanism reported on a topology graph edge.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SignalLinkTransport {
    /// Relayed through the `commerce-suite` WebSocket signaling server.
    #[default]
    SignalRelay,
    /// Direct local-area-network HTTP/WebSocket peer bridge.
    DirectLan,
    /// Direct peer-to-peer WebRTC DataChannel negotiated through signaling offers and ICE.
    WebRtc,
}

/// Delivery routing scope for distributed `Relay` messages.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SignalRouteScope {
    /// Deliver strictly to a single `to_node_id`.
    #[default]
    Unicast,
    /// Deliver to every online member listed in `to_node_ids`.
    Multicast,
    /// Deliver to all permitted online peer nodes in the network.
    Broadcast,
    /// Deliver to all online `Hub` nodes in the network.
    Hub,
    /// Deliver to all online peer nodes matching `target_role`.
    Role,
}

/// Client-to-server WebSocket signaling envelope matching `commerce-suite` `euv-signal/v2`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SignalClientMessage {
    /// Attaches or reconnects an existing member node to a signaling network.
    Auth {
        /// Target signaling network identifier.
        network_id: String,
        /// Bound member node identifier.
        node_id: String,
        /// 256-bit secret bound exclusively to `node_id`.
        secret: String,
        /// Stable client device identifier bound to the node slot.
        device_id: String,
        /// Optional updated public key metadata.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        public_key: Option<String>,
        /// Optional refreshed capability list.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        capabilities: Option<Vec<String>>,
        /// Optional refreshed direct LAN endpoint list.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        direct_endpoints: Option<Vec<String>>,
    },
    /// Single-step WebSocket network creation registering the caller as the founding node.
    CreateNetwork {
        /// Optional human-readable network label.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        network_name: Option<String>,
        /// Desired network topology mode (`direct`, `hub_spoke`, `mesh`, `hybrid`).
        #[serde(default)]
        topology_mode: SignalTopologyMode,
        /// Optional maximum node count (`2..=64`; fixed to `2` for `direct`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_nodes: Option<usize>,
        /// Optional founding node role (defaults to `hub`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        role: Option<SignalNodeRole>,
        /// Optional max uses for the initial invite code.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        invite_max_uses: Option<u32>,
        /// Optional initial invite TTL in seconds.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        invite_ttl_secs: Option<u64>,
        /// Optional role restriction list for the initial invite.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        allowed_roles: Vec<SignalNodeRole>,
        /// Stable creator device identifier.
        device_id: String,
        /// Human-readable creator display name.
        device_name: String,
        /// Optional OS/platform label.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        platform: Option<String>,
        /// Optional active workspace name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        workspace_name: Option<String>,
        /// Optional client protocol version string.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        protocol_version: Option<String>,
        /// Optional public key material for end-to-end encryption.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        public_key: Option<String>,
        /// Optional capability tags advertised by this node.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        capabilities: Vec<String>,
        /// Optional direct LAN peer bridge endpoints advertised by this node.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        direct_endpoints: Vec<String>,
    },
    /// Single-step WebSocket join admitting the caller into an existing signaling network.
    JoinNetwork {
        /// Optional 8-character Crockford Base32 invite code (`XXXX-XXXX`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        join_code: Option<String>,
        /// Optional target network identifier paired with `join_secret`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        network_id: Option<String>,
        /// Optional 256-bit QR invite secret paired with `network_id`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        join_secret: Option<String>,
        /// Requested member node role (defaults to `agent`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        role: Option<SignalNodeRole>,
        /// Stable joining device identifier.
        device_id: String,
        /// Human-readable joining device display name.
        device_name: String,
        /// Optional OS/platform label.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        platform: Option<String>,
        /// Optional active workspace name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        workspace_name: Option<String>,
        /// Optional client protocol version string.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        protocol_version: Option<String>,
        /// Optional public key material for end-to-end encryption.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        public_key: Option<String>,
        /// Optional capability tags advertised by this node.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        capabilities: Vec<String>,
        /// Optional direct LAN peer bridge endpoints advertised by this node.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        direct_endpoints: Vec<String>,
    },
    /// Directed WebRTC SDP offer forwarded strictly to `to_node_id`.
    Offer {
        /// Bound network identifier.
        network_id: String,
        /// Destination member node identifier.
        to_node_id: String,
        /// SDP offer body.
        sdp: String,
        /// Optional opaque client metadata.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        meta: Option<serde_json::Value>,
    },
    /// Directed WebRTC SDP answer forwarded strictly to `to_node_id`.
    Answer {
        /// Bound network identifier.
        network_id: String,
        /// Destination member node identifier.
        to_node_id: String,
        /// SDP answer body.
        sdp: String,
        /// Optional opaque client metadata.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        meta: Option<serde_json::Value>,
    },
    /// Directed WebRTC ICE candidate forwarded strictly to `to_node_id`.
    IceCandidate {
        /// Bound network identifier.
        network_id: String,
        /// Destination member node identifier.
        to_node_id: String,
        /// Serialized ICE candidate string.
        candidate: String,
        /// Optional SDP media stream identification tag.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sdp_mid: Option<String>,
        /// Optional SDP media description index.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sdp_m_line_index: Option<u16>,
    },
    /// Addressed, multicast, broadcast, role-scoped, or multi-hop relay message inside the network.
    Relay {
        /// Bound network identifier.
        network_id: String,
        /// Delivery routing scope.
        #[serde(default)]
        scope: SignalRouteScope,
        /// Destination node ID when `scope == unicast`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to_node_id: Option<String>,
        /// Destination node IDs when `scope == multicast`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        to_node_ids: Vec<String>,
        /// Destination role when `scope == role`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target_role: Option<SignalNodeRole>,
        /// Optional client message identifier.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        msg_id: Option<String>,
        /// Optional correlation identifier linking request/response chains.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        correlation_id: Option<String>,
        /// Optional multi-hop remaining hop budget (`1..=8`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ttl: Option<u8>,
        /// Previously traversed node IDs for loop prevention.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        hop_path: Vec<String>,
        /// Optional payload encoding descriptor.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        encoding: Option<String>,
        /// Opaque JSON payload forwarded to target node(s).
        payload: serde_json::Value,
    },
    /// Directed delivery acknowledgment forwarded strictly to `to_node_id`.
    Ack {
        /// Bound network identifier.
        network_id: String,
        /// Destination member node identifier.
        to_node_id: String,
        /// Acknowledged message identifier.
        msg_id: String,
        /// Optional correlation identifier.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        correlation_id: Option<String>,
    },
    /// Reports live client-observed direct LAN or WebRTC link health and RTT to peer nodes.
    ReportEdges {
        /// Bound network identifier.
        network_id: String,
        /// Observed peer link observations originating from this node.
        edges: Vec<ReportedEdgeInput>,
    },
    /// Updates live metadata fields of the calling node and broadcasts `NodeUpdated`.
    UpdateMetadata {
        /// Bound network identifier.
        network_id: String,
        /// Optional updated display name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        device_name: Option<String>,
        /// Optional updated workspace name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        workspace_name: Option<String>,
        /// Optional updated public key.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        public_key: Option<String>,
        /// Optional updated capabilities list.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        capabilities: Option<Vec<String>>,
        /// Optional updated direct LAN endpoints.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        direct_endpoints: Option<Vec<String>>,
    },
    /// Requests the current full topology snapshot (`nodes` + `edges` + `epoch`).
    QueryTopology {
        /// Bound network identifier.
        network_id: String,
    },
    /// Hub-only request minting an additional invite code for the network.
    CreateInvite {
        /// Bound network identifier.
        network_id: String,
        /// Optional maximum uses for the new invite.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_uses: Option<u32>,
        /// Optional TTL in seconds for the new invite.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ttl_secs: Option<u64>,
        /// Optional allowed node roles for the new invite.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        allowed_roles: Vec<SignalNodeRole>,
    },
    /// Hub-only request forcefully removing a peer node from the network.
    KickNode {
        /// Bound network identifier.
        network_id: String,
        /// Target member node identifier to evict.
        target_node_id: String,
        /// Optional human-readable removal reason.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    /// Application-level heartbeat refreshing network and node activity timestamps.
    Ping {
        /// Optional caller timestamp echoed back in `Pong`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ts: Option<u64>,
    },
    /// Removes only the calling node from the network.
    Leave {
        /// Bound network identifier.
        network_id: String,
        /// Optional departure reason.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    /// Hub-only full network teardown closing and tombstoning the network.
    CloseNetwork {
        /// Bound network identifier.
        network_id: String,
        /// Optional closure reason.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
}

/// Server-to-client WebSocket signaling envelope emitted by `commerce-suite` `euv-signal/v2`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SignalServerMessage {
    /// Confirmation returned to a creator after WebSocket `create_network`.
    NetworkCreated {
        /// Newly minted 128-bit network identifier.
        network_id: String,
        /// Founding node identifier.
        node_id: String,
        /// 256-bit secret bound exclusively to the founding node.
        node_secret: String,
        /// Founding node role.
        role: SignalNodeRole,
        /// Initial invite code and QR join secret.
        invite: SignalInviteInfo,
        /// Live network topology snapshot.
        topology: SignalTopologySnapshot,
    },
    /// Confirmation returned to a member after WebSocket `join_network`.
    NetworkJoined {
        /// Joined 128-bit network identifier.
        network_id: String,
        /// Newly minted member node identifier.
        node_id: String,
        /// 256-bit secret bound exclusively to this member node.
        node_secret: String,
        /// Verified member node role.
        role: SignalNodeRole,
        /// Live network topology snapshot including this node.
        topology: SignalTopologySnapshot,
    },
    /// Confirmation returned after attaching or reconnecting via WebSocket `auth`.
    Authenticated {
        /// Authenticated network identifier.
        network_id: String,
        /// Verified member node identifier.
        node_id: String,
        /// Verified member node role.
        role: SignalNodeRole,
        /// Live network topology snapshot.
        topology: SignalTopologySnapshot,
    },
    /// Event broadcast to existing online members when a new node joins.
    NodeJoined {
        /// Bound network identifier.
        network_id: String,
        /// Incremented topology epoch.
        epoch: u64,
        /// Newly admitted node snapshot.
        node: SignalNodeInfo,
    },
    /// Event broadcast when a node leaves, is kicked, or expires past reconnect grace.
    NodeLeft {
        /// Bound network identifier.
        network_id: String,
        /// Incremented topology epoch.
        epoch: u64,
        /// Departed node identifier.
        node_id: String,
        /// Departed node role.
        role: SignalNodeRole,
        /// Departed device identifier.
        device_id: String,
        /// Machine-readable departure reason.
        reason: String,
    },
    /// Event broadcast when an existing node attaches its initial WebSocket connection.
    NodeOnline {
        /// Bound network identifier.
        network_id: String,
        /// Current topology epoch.
        epoch: u64,
        /// Online node identifier.
        node_id: String,
        /// Online node role.
        role: SignalNodeRole,
        /// Online node device identifier.
        device_id: String,
    },
    /// Event broadcast when a previously connected node reconnects cleanly.
    NodeReconnected {
        /// Bound network identifier.
        network_id: String,
        /// Incremented topology epoch.
        epoch: u64,
        /// Reconnected node identifier.
        node_id: String,
        /// Reconnected node role.
        role: SignalNodeRole,
        /// Reconnected node device identifier.
        device_id: String,
    },
    /// Event broadcast when a node's WebSocket drops and enters reconnect grace.
    NodeOffline {
        /// Bound network identifier.
        network_id: String,
        /// Current topology epoch.
        epoch: u64,
        /// Offline node identifier.
        node_id: String,
        /// Offline node role.
        role: SignalNodeRole,
        /// Offline node device identifier.
        device_id: String,
        /// Seconds remaining before pruning.
        grace_secs: u64,
    },
    /// Event broadcast when a member updates its live metadata.
    NodeUpdated {
        /// Bound network identifier.
        network_id: String,
        /// Current topology epoch.
        epoch: u64,
        /// Updated member node snapshot.
        node: SignalNodeInfo,
    },
    /// Full live topology snapshot pushed in reply to `query_topology`.
    TopologySnapshot {
        /// Current network topology graph (`nodes` + `edges` + `epoch`).
        topology: SignalTopologySnapshot,
    },
    /// Live topology change broadcast pushed after membership or direct-link edge updates.
    TopologyUpdated {
        /// Updated network topology graph (`nodes` + `edges` + `epoch`).
        topology: SignalTopologySnapshot,
    },
    /// Confirmation returned to a hub node after WebSocket `create_invite`.
    InviteCreated {
        /// Bound network identifier.
        network_id: String,
        /// Newly minted invite credentials.
        invite: SignalInviteInfo,
    },
    /// Terminal event pushed to all remaining online nodes before closing a network.
    NetworkClosed {
        /// Terminated network identifier.
        network_id: String,
        /// Machine-readable closure reason.
        reason: String,
    },
    /// Server-stamped WebRTC SDP offer delivered strictly to `to_node_id`.
    Offer {
        /// Bound network identifier.
        network_id: String,
        /// Current topology epoch.
        epoch: u64,
        /// Monotonic per-network sequence number.
        seq: u64,
        /// Server-verified sender node identifier.
        from_node_id: String,
        /// Server-verified sender role.
        from_role: SignalNodeRole,
        /// Server-verified sender device identifier.
        from_device_id: String,
        /// Destination node identifier.
        to_node_id: String,
        /// Server Unix epoch timestamp in milliseconds.
        server_ts_ms: u64,
        /// SDP offer string.
        sdp: String,
        /// Optional opaque metadata.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        meta: Option<serde_json::Value>,
    },
    /// Server-stamped WebRTC SDP answer delivered strictly to `to_node_id`.
    Answer {
        /// Bound network identifier.
        network_id: String,
        /// Current topology epoch.
        epoch: u64,
        /// Monotonic per-network sequence number.
        seq: u64,
        /// Server-verified sender node identifier.
        from_node_id: String,
        /// Server-verified sender role.
        from_role: SignalNodeRole,
        /// Server-verified sender device identifier.
        from_device_id: String,
        /// Destination node identifier.
        to_node_id: String,
        /// Server Unix epoch timestamp in milliseconds.
        server_ts_ms: u64,
        /// SDP answer string.
        sdp: String,
        /// Optional opaque metadata.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        meta: Option<serde_json::Value>,
    },
    /// Server-stamped WebRTC ICE candidate delivered strictly to `to_node_id`.
    IceCandidate {
        /// Bound network identifier.
        network_id: String,
        /// Current topology epoch.
        epoch: u64,
        /// Monotonic per-network sequence number.
        seq: u64,
        /// Server-verified sender node identifier.
        from_node_id: String,
        /// Server-verified sender role.
        from_role: SignalNodeRole,
        /// Server-verified sender device identifier.
        from_device_id: String,
        /// Destination node identifier.
        to_node_id: String,
        /// Server Unix epoch timestamp in milliseconds.
        server_ts_ms: u64,
        /// Serialized ICE candidate string.
        candidate: String,
        /// Optional SDP media stream identification tag.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sdp_mid: Option<String>,
        /// Optional SDP media description index.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sdp_m_line_index: Option<u16>,
    },
    /// Server-stamped distributed relay frame delivered to resolved target node(s).
    Relay {
        /// Bound network identifier.
        network_id: String,
        /// Current topology epoch.
        epoch: u64,
        /// Monotonic per-network sequence number.
        seq: u64,
        /// Effective routing scope requested by the sender.
        scope: SignalRouteScope,
        /// Server-verified sender node identifier.
        from_node_id: String,
        /// Server-verified sender role.
        from_role: SignalNodeRole,
        /// Server-verified sender device identifier.
        from_device_id: String,
        /// Destination node identifier for this delivery.
        to_node_id: String,
        /// Server Unix epoch timestamp in milliseconds.
        server_ts_ms: u64,
        /// Remaining multi-hop TTL after server forwarding decrement.
        ttl: u8,
        /// Traversed node IDs including `from_node_id` for loop prevention.
        #[serde(default)]
        hop_path: Vec<String>,
        /// Optional caller message identifier.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        msg_id: Option<String>,
        /// Optional correlation identifier.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        correlation_id: Option<String>,
        /// Optional payload encoding descriptor.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        encoding: Option<String>,
        /// Opaque JSON payload forwarded untouched.
        payload: serde_json::Value,
    },
    /// Server-stamped delivery acknowledgment forwarded strictly to `to_node_id`.
    Ack {
        /// Bound network identifier.
        network_id: String,
        /// Current topology epoch.
        epoch: u64,
        /// Monotonic per-network sequence number.
        seq: u64,
        /// Server-verified sender node identifier.
        from_node_id: String,
        /// Server-verified sender role.
        from_role: SignalNodeRole,
        /// Server-verified sender device identifier.
        from_device_id: String,
        /// Destination node identifier.
        to_node_id: String,
        /// Server Unix epoch timestamp in milliseconds.
        server_ts_ms: u64,
        /// Acknowledged message identifier.
        msg_id: String,
        /// Optional correlation identifier.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        correlation_id: Option<String>,
    },
    /// Heartbeat reply sent strictly to the pinging connection.
    Pong {
        /// Echoed caller timestamp when provided.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ts: Option<u64>,
        /// Server Unix epoch timestamp in milliseconds.
        server_ts_ms: u64,
    },
    /// Structured signaling error sent strictly to the offending connection.
    Error {
        /// Machine-readable error code.
        code: String,
        /// Human-readable English explanation.
        message: String,
        /// Optional related network identifier.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        network_id: Option<String>,
    },
}
