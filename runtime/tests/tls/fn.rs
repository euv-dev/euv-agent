use super::*;

#[test]
fn ring_crypto_provider_fills_random_bytes_and_rejects_invalid_key_der() {
    assert!(map_random_result(Ok(())).is_ok());
    assert!(map_random_result(Err(Unspecified)).is_err());
    let provider: RingCryptoProvider = RingCryptoProvider;
    let mut buf: [u8; 32] = [0_u8; 32];
    let fill_res: Result<(), GetRandomFailed> = crypto::SecureRandom::fill(&provider, &mut buf);
    assert!(fill_res.is_ok());
    assert!(buf.iter().any(|&b: &u8| b != 0));
    let invalid_der: PrivateKeyDer<'static> = PrivateKeyDer::Pkcs8(vec![0x01, 0x02, 0x03].into());
    let key_res: Result<Arc<dyn SigningKey>, http_request::Error> =
        KeyProvider::load_private_key(&provider, invalid_der);
    assert!(key_res.is_err());
}

#[test]
fn tls_client_config_builder_handles_alpn_versions_and_caching() {
    let empty_cache: OnceLock<Arc<ClientConfig>> = OnceLock::new();
    let empty_res: Result<Arc<ClientConfig>, http_request::Error> =
        resolve_cached_tls_config(&empty_cache, &[], None);
    assert!(empty_res.is_err());
    let h1_a: Arc<ClientConfig> = shared_http1_tls_config().expect("build http/1.1 tls config");
    let h1_b: Arc<ClientConfig> = shared_http1_tls_config().expect("reuse http/1.1 tls config");
    assert!(Arc::ptr_eq(&h1_a, &h1_b));
    assert_eq!(h1_a.alpn_protocols, vec![ALPN_HTTP1_1.to_vec()]);
    let def_a: Arc<ClientConfig> = shared_default_tls_config().expect("build default tls config");
    let def_b: Arc<ClientConfig> = shared_default_tls_config().expect("reuse default tls config");
    assert!(Arc::ptr_eq(&def_a, &def_b));
    assert!(def_a.alpn_protocols.is_empty());
}
