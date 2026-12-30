use super::*;

impl crypto::SecureRandom for RingTlsProvider {
    /// Fills `buf` with cryptographically secure random bytes from `ring::rand::SystemRandom`.
    ///
    /// # Arguments
    ///
    /// - `&mut [u8]` - Destination buffer to fill with OS entropy.
    ///
    /// # Returns
    ///
    /// - `Result<(), GetRandomFailed>` - `Ok(())` on success or `Err(GetRandomFailed)`.
    fn fill(&self, buf: &mut [u8]) -> Result<(), GetRandomFailed> {
        let rng: SystemRandom = SystemRandom::new();
        rand::SecureRandom::fill(&rng, buf).map_err(|_: Unspecified| GetRandomFailed)
    }
}

impl KeyProvider for RingTlsProvider {
    /// Loads a DER-encoded private key via rustls's `ring` key backend.
    ///
    /// # Arguments
    ///
    /// - `PrivateKeyDer<'static>` - DER-encoded private key payload.
    ///
    /// # Returns
    ///
    /// - `Result<Arc<dyn SigningKey>, http_request::Error>` - Parsed signing key or TLS error.
    fn load_private_key(
        &self,
        key_der: PrivateKeyDer<'static>,
    ) -> Result<Arc<dyn SigningKey>, http_request::Error> {
        any_supported_type(&key_der)
    }
}
