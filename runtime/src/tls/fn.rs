use super::*;

/// Maps a `ring` random-fill outcome into rustls's [`GetRandomFailed`] error.
///
/// # Arguments
///
/// - `Result<(), Unspecified>` - Outcome of filling bytes from `ring::rand::SystemRandom`.
///
/// # Returns
///
/// - `Result<(), GetRandomFailed>` - `Ok(())` on success, or `Err(GetRandomFailed)` on failure.
pub(crate) fn map_random_result(result: Result<(), Unspecified>) -> Result<(), GetRandomFailed> {
    match result {
        Ok(()) => Ok(()),
        Err(_) => Err(GetRandomFailed),
    }
}

/// Builds a `ring`-backed rustls [`CryptoProvider`] without invoking deprecated process-default helpers.
///
/// # Returns
///
/// - `CryptoProvider` - Ring-backed TLS cryptographic provider.
pub(crate) fn ring_crypto_provider() -> CryptoProvider {
    CryptoProvider {
        cipher_suites: DEFAULT_CIPHER_SUITES.to_vec(),
        kx_groups: DEFAULT_KX_GROUPS.to_vec(),
        signature_verification_algorithms: RING_SUPPORTED_SIG_ALGS,
        secure_random: &RingCryptoProvider,
        key_provider: &RingCryptoProvider,
    }
}

/// Constructs a rustls [`ClientConfig`] using `ring`, WebPKI root certificates, explicit protocol versions, and optional ALPN.
///
/// # Arguments
///
/// - `&[&'static SupportedProtocolVersion]` - Allowed TLS protocol versions.
/// - `Option<&[u8]>` - Optional single ALPN protocol token (for example `b"http/1.1"`).
///
/// # Returns
///
/// - `Result<Arc<ClientConfig>, http_request::Error>` - Configured shared client TLS configuration or a rustls error.
pub(crate) fn try_build_tls_client_config(
    versions: &[&'static SupportedProtocolVersion],
    alpn: Option<&[u8]>,
) -> Result<Arc<ClientConfig>, http_request::Error> {
    let roots: RootCertStore = RootCertStore::from_iter(TLS_SERVER_ROOTS.iter().cloned());
    let mut cfg: ClientConfig =
        ClientConfig::builder_with_provider(Arc::new(ring_crypto_provider()))
            .with_protocol_versions(versions)?
            .with_root_certificates(roots)
            .with_no_client_auth();
    if let Some(proto) = alpn {
        cfg.alpn_protocols = vec![proto.to_vec()];
    }
    Ok(Arc::new(cfg))
}

/// Resolves or lazily initializes a cached [`ClientConfig`] in `cache` with explicit protocol versions and optional ALPN.
///
/// # Arguments
///
/// - `&OnceLock<Arc<ClientConfig>>` - Process-wide cache slot storing the initialized TLS config.
/// - `&[&'static SupportedProtocolVersion]` - Allowed TLS protocol versions.
/// - `Option<&[u8]>` - Optional single ALPN protocol token.
///
/// # Returns
///
/// - `Result<Arc<ClientConfig>, http_request::Error>` - Cached shared TLS configuration or a rustls error.
pub(crate) fn resolve_cached_tls_config(
    cache: &OnceLock<Arc<ClientConfig>>,
    versions: &[&'static SupportedProtocolVersion],
    alpn: Option<&[u8]>,
) -> Result<Arc<ClientConfig>, http_request::Error> {
    if let Some(existing) = cache.get() {
        return Ok(Arc::clone(existing));
    }
    let built: Arc<ClientConfig> = try_build_tls_client_config(versions, alpn)?;
    let cached: &Arc<ClientConfig> = cache.get_or_init(|| Arc::clone(&built));
    Ok(Arc::clone(cached))
}

/// Returns the process-wide cached `rustls::ClientConfig` pinned to HTTP/1.1 ALPN.
///
/// # Returns
///
/// - `Result<Arc<ClientConfig>, http_request::Error>` - Cached HTTP/1.1 TLS client configuration or a rustls error.
pub(crate) fn shared_http1_tls_config() -> Result<Arc<ClientConfig>, http_request::Error> {
    resolve_cached_tls_config(
        &SHARED_HTTP1_TLS_CONFIG,
        DEFAULT_VERSIONS,
        Some(ALPN_HTTP1_1),
    )
}

/// Returns the process-wide cached `rustls::ClientConfig` without ALPN pinning.
///
/// # Returns
///
/// - `Result<Arc<ClientConfig>, http_request::Error>` - Cached default TLS client configuration or a rustls error.
pub(crate) fn shared_default_tls_config() -> Result<Arc<ClientConfig>, http_request::Error> {
    resolve_cached_tls_config(&SHARED_DEFAULT_TLS_CONFIG, DEFAULT_VERSIONS, None)
}
