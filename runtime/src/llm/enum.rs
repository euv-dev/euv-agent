use super::*;

/// Bidirectional plain TCP or rustls TLS stream used for live incremental HTTP/1.1 SSE streaming.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) enum LiveHttpStream {
    /// Unencrypted TCP socket stream for `http://` endpoints.
    Plain(TcpStream),
    /// TLS-encrypted TCP socket stream for `https://` endpoints.
    Tls(Box<StreamOwned<ClientConnection, TcpStream>>),
}
