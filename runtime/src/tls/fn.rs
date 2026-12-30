use super::*;

/// Constructs an explicit non-deprecated `ring`-backed rustls [`CryptoProvider`].
///
/// # Returns
///
/// - `CryptoProvider` - Ring-backed TLS cryptographic provider.
pub(crate) fn build_ring_crypto_provider() -> CryptoProvider {
    CryptoProvider {
        cipher_suites: DEFAULT_CIPHER_SUITES.to_vec(),
        kx_groups: DEFAULT_KX_GROUPS.to_vec(),
        signature_verification_algorithms: RING_TLS_SUPPORTED_SIG_ALGS,
        secure_random: &RingTlsProvider,
        key_provider: &RingTlsProvider,
    }
}

/// Builds a shared rustls [`ClientConfig`] with explicit `ring` provider, root store, and optional ALPN list.
///
/// # Arguments
///
/// - `RootCertStore` - Trusted root certificate anchors.
/// - `Vec<Vec<u8>>` - Optional ALPN protocol identifiers.
///
/// # Returns
///
/// - `Result<Arc<ClientConfig>, String>` - Ready client TLS configuration or diagnostic error.
pub(crate) fn build_tls_client_config(
    roots: RootCertStore,
    alpn_protocols: Vec<Vec<u8>>,
) -> Result<Arc<ClientConfig>, String> {
    let mut cfg: ClientConfig =
        ClientConfig::builder_with_provider(Arc::new(build_ring_crypto_provider()))
            .with_safe_default_protocol_versions()
            .map_err(|err: http_request::Error| format!("init TLS client config failed: {err}"))?
            .with_root_certificates(roots)
            .with_no_client_auth();
    if !alpn_protocols.is_empty() {
        cfg.alpn_protocols = alpn_protocols;
    }
    Ok(Arc::new(cfg))
}
