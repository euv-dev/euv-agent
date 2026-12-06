use super::*;

/// Optional first-party plugin owning bidirectional PC-Mobile P2P session bridging.
#[derive(Clone, Data, Debug)]
pub struct PeerBridgePlugin {
    /// Immutable validated manifest for `builtin.peer_bridge`.
    pub(crate) manifest: PluginManifest,
    /// Whether an active peer session or listener is currently connected.
    #[get(type(copy))]
    pub(crate) connected: bool,
    /// Active peer endpoint label when connected.
    pub(crate) endpoint: String,
}
