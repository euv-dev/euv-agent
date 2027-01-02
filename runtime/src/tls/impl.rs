use super::*;

/// Implements [`crypto::SecureRandom`] for [`RingCryptoProvider`].
impl crypto::SecureRandom for RingCryptoProvider {
    /// Fills `buf` with cryptographically secure random bytes from `ring`.
    ///
    /// # Arguments
    ///
    /// - `&mut [u8]` - Output buffer filled with random bytes in place.
    ///
    /// # Returns
    ///
    /// - `Result<(), GetRandomFailed>` - `Ok(())` on success, or `Err(GetRandomFailed)` when the OS RNG fails.
    fn fill(&self, buf: &mut [u8]) -> Result<(), GetRandomFailed> {
        let sys_rng: SystemRandom = SystemRandom::new();
        map_random_result(rand::SecureRandom::fill(&sys_rng, buf))
    }
}

/// Implements [`KeyProvider`] for [`RingCryptoProvider`].
impl KeyProvider for RingCryptoProvider {
    /// Parses a DER-encoded private key into a `ring`-backed [`SigningKey`].
    ///
    /// # Arguments
    ///
    /// - `PrivateKeyDer<'static>` - DER-encoded private key payload.
    ///
    /// # Returns
    ///
    /// - `Result<Arc<dyn SigningKey>, http_request::Error>` - Parsed signing key or a rustls parsing error.
    fn load_private_key(
        &self,
        key_der: PrivateKeyDer<'static>,
    ) -> Result<Arc<dyn SigningKey>, http_request::Error> {
        any_supported_type(&key_der)
    }
}
