/// Default production signaling server base URL hosting `commerce-suite` `euv-signal/v2`.
pub const DEFAULT_SIGNALING_SERVER_URL: &str = "https://devhub.vip";

/// Wire protocol version identifier negotiated with the `commerce-suite` distributed signaling server.
pub const SIGNAL_PROTOCOL_VERSION: &str = "euv-signal/v2";

/// Canonical HTTP health endpoint path on the signaling server.
pub const SIGNAL_HEALTH_HTTP_PATH: &str = "/api/signal/v1/health";

/// Canonical HTTP endpoint path creating a distributed multi-agent network.
pub const SIGNAL_NETWORKS_HTTP_PATH: &str = "/api/signal/v1/networks";

/// Canonical HTTP endpoint path joining an existing distributed multi-agent network.
pub const SIGNAL_NETWORKS_JOIN_HTTP_PATH: &str = "/api/signal/v1/networks/join";

/// Canonical WebSocket upgrade endpoint path on the signaling server.
pub const SIGNAL_WS_PATH: &str = "/api/signal/v1/ws";

/// Unified QR protocol URI prefix for distributed multi-agent signaling network invitations.
pub const UNIFIED_QR_SIGNAL_PREFIX: &str = "euv-agent://signal";

/// Default numeric schema version for [`SignalInviteQrPayload`].
pub const SIGNAL_QR_PAYLOAD_VERSION: u8 = 2;

/// Default numeric schema version for [`SignalNetworkStore`].
pub const SIGNAL_NETWORK_STORE_VERSION: u32 = 1;

/// Maximum WebSocket frame payload bytes negotiated with `euv-signal/v2` (256 KiB).
pub const SIGNAL_MAX_FRAME_BYTES: usize = 256 * 1024;

/// Default maximum member node capacity requested for multi-node networks.
pub const SIGNAL_DEFAULT_MAX_NODES: usize = 32;

/// Hard upper bound on member nodes per distributed signaling network.
pub const SIGNAL_HARD_MAX_NODES: usize = 64;

/// Default multi-hop relay TTL when forwarding distributed agent messages.
pub const SIGNAL_DEFAULT_RELAY_TTL: u8 = 4;

/// Query parameter key carrying the signaling server base URL inside `euv-agent://signal?...`.
pub const SIGNAL_QUERY_KEY_SERVER: &str = "srv";

/// Query parameter key carrying the Crockford Base32 `XXXX-XXXX` invite code.
pub const SIGNAL_QUERY_KEY_CODE: &str = "code";

/// Query parameter key carrying the 128-bit target `network_id`.
pub const SIGNAL_QUERY_KEY_NET: &str = "net";

/// Query parameter key carrying the 256-bit `join_secret`.
pub const SIGNAL_QUERY_KEY_SECRET: &str = "sec";

/// Query parameter key carrying the topology mode token (`direct`, `hub_spoke`, `mesh`, `hybrid`).
pub const SIGNAL_QUERY_KEY_MODE: &str = "mode";

/// Query parameter key carrying the human-readable network display name.
pub const SIGNAL_QUERY_KEY_NAME: &str = "name";

/// Query parameter key carrying the optional preferred member role.
pub const SIGNAL_QUERY_KEY_ROLE: &str = "role";

/// Error returned when a signaling invite URI is malformed or missing credentials.
pub const ERR_SIGNAL_INVITE_INVALID: &str =
    "invalid distributed signaling invite; expected euv-agent://signal?... or XXXX-XXXX join code";

/// Error returned when a signaling server URL lacks an `http://` or `https://` scheme.
pub const ERR_SIGNAL_SERVER_URL_INVALID: &str =
    "signaling server URL must start with http:// or https://";

/// Persistent distributed signaling network store filename under `~/.euv-agent/`.
pub const SIGNAL_NETWORKS_FILE_NAME: &str = "signal_networks.json";

/// Lowercase HTTP scheme prefix accepted for signaling base URLs.
pub(crate) const SIGNAL_SCHEME_HTTP: &str = "http://";

/// Lowercase HTTPS scheme prefix accepted for signaling base URLs.
pub(crate) const SIGNAL_SCHEME_HTTPS: &str = "https://";

/// Lowercase WebSocket scheme prefix emitted for insecure loopback or LAN signaling URLs.
pub(crate) const SIGNAL_SCHEME_WS: &str = "ws://";

/// Lowercase secure WebSocket scheme prefix emitted for TLS signaling URLs.
pub(crate) const SIGNAL_SCHEME_WSS: &str = "wss://";

/// Topology mode token for strict 1:1 direct pairing.
pub(crate) const SIGNAL_MODE_DIRECT: &str = "direct";

/// Topology mode token for 1:N hub-and-spoke star networks.
pub(crate) const SIGNAL_MODE_HUB_SPOKE: &str = "hub_spoke";

/// Topology mode token for N:M mesh networks.
pub(crate) const SIGNAL_MODE_MESH: &str = "mesh";

/// Topology mode token for federated multi-hub hybrid topologies.
pub(crate) const SIGNAL_MODE_HYBRID: &str = "hybrid";

/// Node role token for hub coordinator nodes.
pub(crate) const SIGNAL_ROLE_HUB: &str = "hub";

/// Node role token for peer autonomous agent nodes.
pub(crate) const SIGNAL_ROLE_AGENT: &str = "agent";

/// Node role token for dedicated compute/tool worker nodes.
pub(crate) const SIGNAL_ROLE_WORKER: &str = "worker";

/// Node role token for human controller surfaces.
pub(crate) const SIGNAL_ROLE_CONTROLLER: &str = "controller";

/// Node role token for relay gateway bridge nodes.
pub(crate) const SIGNAL_ROLE_RELAY: &str = "relay";

/// Route scope token for single-node unicast delivery.
pub(crate) const SIGNAL_SCOPE_UNICAST: &str = "unicast";

/// Route scope token for multi-node multicast delivery.
pub(crate) const SIGNAL_SCOPE_MULTICAST: &str = "multicast";

/// Route scope token for network-wide broadcast delivery.
pub(crate) const SIGNAL_SCOPE_BROADCAST: &str = "broadcast";

/// Route scope token for hub-targeted delivery.
pub(crate) const SIGNAL_SCOPE_HUB: &str = "hub";

/// Route scope token for role-filtered delivery.
pub(crate) const SIGNAL_SCOPE_ROLE: &str = "role";

/// Raw symbol length of a Crockford Base32 signaling join code before hyphenation.
pub(crate) const SIGNAL_JOIN_CODE_RAW_LEN: usize = 8;

/// Canonical Crockford Base32 alphabet bytes excluding `I`, `L`, `O`, and `U`.
pub(crate) const SIGNAL_CROCKFORD_ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
