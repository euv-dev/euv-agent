use super::*;

/// Asynchronous lifecycle and message events emitted by a live [`SignalMeshSession`] to the UI or runtime.
#[derive(Clone, Debug, PartialEq)]
pub enum SignalClientEvent {
    /// WebSocket handshake succeeded and bound this device to a distributed signaling network.
    Connected {
        /// Bound 128-bit network identifier.
        network_id: String,
        /// Bound 128-bit member node identifier.
        node_id: String,
        /// 256-bit secret bound exclusively to `node_id`.
        node_secret: String,
        /// Verified member role.
        role: SignalNodeRole,
        /// Initial invite credentials when creating a new network.
        invite: Option<SignalInviteInfo>,
        /// Live topology snapshot.
        topology: SignalTopologySnapshot,
    },
    /// Live topology snapshot updated following membership or direct-link changes.
    TopologyUpdated(SignalTopologySnapshot),
    /// A peer member node joined the network.
    NodeJoined {
        /// Current topology epoch.
        epoch: u64,
        /// Newly admitted peer node metadata.
        node: SignalNodeInfo,
    },
    /// A peer member node left or was evicted from the network.
    NodeLeft {
        /// Current topology epoch.
        epoch: u64,
        /// Departed node identifier.
        node_id: String,
        /// Machine-readable departure reason.
        reason: String,
    },
    /// A peer member node transitioned online, reconnected, or entered offline reconnect grace.
    NodePresenceChanged {
        /// Current topology epoch.
        epoch: u64,
        /// Target member node identifier.
        node_id: String,
        /// Member node role.
        role: SignalNodeRole,
        /// Whether the peer node is currently online.
        online: bool,
    },
    /// A peer member node updated its live metadata or endpoints.
    NodeUpdated {
        /// Current topology epoch.
        epoch: u64,
        /// Updated member node snapshot.
        node: SignalNodeInfo,
    },
    /// A new invite was minted by a hub node.
    InviteCreated(SignalInviteInfo),
    /// A distributed relay message arrived from a peer node.
    RelayReceived {
        /// Bound network identifier.
        network_id: String,
        /// Server monotonic sequence number.
        seq: u64,
        /// Routing scope used by sender.
        scope: SignalRouteScope,
        /// Verified sender node identifier.
        from_node_id: String,
        /// Verified sender role.
        from_role: SignalNodeRole,
        /// Verified sender device identifier.
        from_device_id: String,
        /// Server timestamp in milliseconds.
        server_ts_ms: u64,
        /// Remaining multi-hop TTL.
        ttl: u8,
        /// Traversed hop node IDs.
        hop_path: Vec<String>,
        /// Optional message identifier.
        msg_id: Option<String>,
        /// Optional correlation identifier.
        correlation_id: Option<String>,
        /// Forwarded JSON payload.
        payload: Value,
    },
    /// The signaling server closed the network permanently.
    NetworkClosed {
        /// Terminated network identifier.
        network_id: String,
        /// Machine-readable closure reason.
        reason: String,
    },
    /// The signaling server or transport emitted a structured error.
    Error {
        /// Machine-readable error code.
        code: String,
        /// Human-readable error message.
        message: String,
    },
    /// The live WebSocket transport disconnected.
    Disconnected(String),
}

/// Underlying native TCP or rustls TLS stream backing a live RFC 6455 WebSocket connection.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) enum SignalWsStream {
    /// Unencrypted TCP stream (`ws://`, used for loopback/LAN testing).
    Plain(TcpStream),
    /// TLS 1.2/1.3 rustls stream (`wss://`, used for production `https://devhub.vip`).
    Tls(Box<StreamOwned<ClientConnection, TcpStream>>),
}
