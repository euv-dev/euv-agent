/// Settings section view identifier contributed by `builtin.peer_bridge`.
pub const VIEW_ID_BUILTIN_PEER_BRIDGE_SETTINGS: &str = "builtin.peer_bridge.settings";

pub(crate) const PEER_BRIDGE_NAME: &str = "PC-Mobile Peer Interop";

pub(crate) const PEER_BRIDGE_DESC: &str =
    "Bidirectional authenticated PC-to-Mobile peer-to-peer session bridge and remote event sync.";

pub(crate) const PEER_BRIDGE_ICON: &str = "smartphone";

pub(crate) const PEER_BRIDGE_SETTINGS_TITLE: &str = "Peer Bridge";

pub(crate) const CMD_HOST: &str = "/host";

pub(crate) const CMD_HOST_USAGE: &str = "/host [port]";

pub(crate) const CMD_HOST_DESC: &str = "Start hosting a local PC peer bridge listener.";

pub(crate) const CMD_CONNECT: &str = "/connect";

pub(crate) const CMD_CONNECT_USAGE: &str = "/connect <host:port> [token]";

pub(crate) const CMD_CONNECT_DESC: &str = "Connect to a remote peer bridge endpoint.";

pub(crate) const CMD_DISCONNECT: &str = "/disconnect";

pub(crate) const CMD_DISCONNECT_USAGE: &str = "/disconnect";

pub(crate) const CMD_DISCONNECT_DESC: &str = "Disconnect active peer bridge sessions.";

pub(crate) const CMD_PEERS: &str = "/peers";

pub(crate) const CMD_PEERS_USAGE: &str = "/peers";

pub(crate) const CMD_PEERS_DESC: &str = "Inspect peer bridge connectivity status.";

pub(crate) const CALLOUT_PEER_TITLE: &str = "Peer Bridge";

pub(crate) const DEFAULT_HOST_ADDR: &str = "127.0.0.1:9440";

pub(crate) const PEER_POLL_INTERVAL_MS: u64 = 1_500;

pub(crate) const STATUS_CONNECTED: &str = "connected";

pub(crate) const STATUS_DISCONNECTED: &str = "disconnected";
