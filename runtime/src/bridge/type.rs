use super::*;

/// Decoded HTTP/1.1 request tuple `(method, path, lowercased_headers, body_bytes)`.
pub type ParsedHttpRequest = (String, String, BTreeMap<String, String>, Vec<u8>);

/// Pluggable PC-side chat stream executor callback invoked by `POST /api/v1/chat/stream`.
pub type RemoteChatExecutor = Arc<
    dyn Fn(
            RemoteChatStreamRequest,
            Option<ResolvedRemoteChatModel>,
            Arc<AtomicBool>,
            Box<dyn FnMut(RemoteStreamEvent) -> bool + Send>,
        ) + Send
        + Sync,
>;

/// Concurrent cancellation flag registry keyed by `thread_id` guarded by `tokio::sync::RwLock`.
pub type ActiveCancelMap = Arc<RwLock<BTreeMap<String, Arc<AtomicBool>>>>;

/// Pluggable host callback serving a live [`FullConfigTransferEnvelope`] for authenticated `GET /api/v1/config/export`.
pub type RemoteConfigExporter =
    Arc<dyn Fn() -> Result<FullConfigTransferEnvelope, String> + Send + Sync>;
