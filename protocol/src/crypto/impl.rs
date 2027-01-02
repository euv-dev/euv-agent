use super::*;

/// Pure-Rust cryptographic, volatile memory zeroization, and redaction APIs on [`EphemeralCrypto`].
impl EphemeralCrypto {
    /// Computes the FIPS 180-4 SHA-256 digest of `data`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Arbitrary input message bytes.
    ///
    /// # Returns
    ///
    /// - `[u8; 32]` - 32-byte big-endian SHA-256 digest.
    #[must_use]
    pub fn sha256(data: &[u8]) -> [u8; 32] {
        sha256(data)
    }

    /// Computes the RFC 2104 / RFC 4231 HMAC-SHA256 authentication code over `data` using `key`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Secret MAC key bytes.
    /// - `&[u8]` - Message payload bytes.
    ///
    /// # Returns
    ///
    /// - `[u8; 32]` - 32-byte HMAC-SHA256 authentication tag.
    #[must_use]
    pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
        hmac_sha256(key, data)
    }

    /// Executes RFC 5869 HKDF-Extract with SHA-256.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Optional salt bytes.
    /// - `&[u8]` - Input keying material.
    ///
    /// # Returns
    ///
    /// - `[u8; 32]` - 32-byte pseudorandom key (PRK).
    #[must_use]
    pub fn hkdf_extract_sha256(salt: &[u8], ikm: &[u8]) -> [u8; 32] {
        hkdf_extract_sha256(salt, ikm)
    }

    /// Executes RFC 5869 HKDF-Expand with SHA-256.
    ///
    /// # Arguments
    ///
    /// - `&[u8; 32]` - Pseudorandom key produced by [`Self::hkdf_extract_sha256`].
    /// - `&[u8]` - Context and application info string.
    /// - `usize` - Requested output length in bytes (`<= 8160`).
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, String>` - Derived output keying material or bounds error.
    pub fn hkdf_expand_sha256(
        prk: &[u8; 32],
        info: &[u8],
        out_len: usize,
    ) -> Result<Vec<u8>, String> {
        hkdf_expand_sha256(prk, info, out_len)
    }

    /// Executes full RFC 5869 HKDF-SHA256 key derivation.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Optional salt bytes.
    /// - `&[u8]` - Input keying material.
    /// - `&[u8]` - Context info bytes.
    /// - `usize` - Desired output byte length.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, String>` - Derived output keying material or bounds error.
    pub fn hkdf_sha256(
        salt: &[u8],
        ikm: &[u8],
        info: &[u8],
        out_len: usize,
    ) -> Result<Vec<u8>, String> {
        hkdf_sha256(salt, ikm, info, out_len)
    }

    /// Generates one 64-byte ChaCha20 keystream block according to RFC 8439 Section 2.3.
    ///
    /// # Arguments
    ///
    /// - `&[u8; 32]` - 256-bit ChaCha20 key.
    /// - `u32` - 32-bit block counter.
    /// - `&[u8; 12]` - 96-bit nonce.
    ///
    /// # Returns
    ///
    /// - `[u8; 64]` - 64-byte keystream block.
    #[must_use]
    pub fn chacha20_block(key: &[u8; 32], counter: u32, nonce: &[u8; 12]) -> [u8; 64] {
        chacha20_block(key, counter, nonce)
    }

    /// Applies the RFC 8439 Section 2.4 ChaCha20 stream cipher XOR over `input`.
    ///
    /// # Arguments
    ///
    /// - `&[u8; 32]` - 256-bit ChaCha20 key.
    /// - `u32` - Initial 32-bit block counter.
    /// - `&[u8; 12]` - 96-bit nonce.
    /// - `&[u8]` - Plaintext or ciphertext bytes.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - XOR-transformed output bytes.
    #[must_use]
    pub fn chacha20_xor(key: &[u8; 32], counter: u32, nonce: &[u8; 12], input: &[u8]) -> Vec<u8> {
        chacha20_xor(key, counter, nonce, input)
    }

    /// Compares two byte slices in constant time.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - First byte slice.
    /// - `&[u8]` - Second byte slice.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only when lengths and all bytes match.
    #[must_use]
    pub fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
        constant_time_eq(left, right)
    }

    /// Overwrites every byte of `buf` with zeros via volatile writes and a `SeqCst` compiler fence.
    ///
    /// # Arguments
    ///
    /// - `&mut [u8]` - Mutable byte slice to scrub.
    pub fn zeroize_bytes(buf: &mut [u8]) {
        zeroize_bytes(buf);
    }

    /// Overwrites all initialized bytes of `secret` with zeros via volatile writes and clears it.
    ///
    /// # Arguments
    ///
    /// - `&mut String` - Mutable secret string to scrub.
    pub fn zeroize_string(secret: &mut String) {
        zeroize_string(secret);
    }

    /// Overwrites every key and value of `map` via volatile writes and clears the map.
    ///
    /// # Arguments
    ///
    /// - `&mut BTreeMap<String, String>` - Mutable map containing sensitive values to scrub.
    pub fn zeroize_map(map: &mut BTreeMap<String, String>) {
        zeroize_map(map);
    }

    /// Returns `true` when `header_key` is classified as a secret HTTP header.
    ///
    /// # Arguments
    ///
    /// - `&str` - HTTP header key name.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the header value must be redacted and vaulted.
    #[must_use]
    pub fn is_sensitive_header_key(header_key: &str) -> bool {
        is_sensitive_header_key(header_key)
    }

    /// Returns a redacted copy of `headers` replacing sensitive non-empty values with `"[REDACTED]"`.
    ///
    /// # Arguments
    ///
    /// - `&BTreeMap<String, String>` - Custom HTTP headers map.
    ///
    /// # Returns
    ///
    /// - `BTreeMap<String, String>` - Debug-safe custom headers map.
    #[must_use]
    pub fn redact_custom_headers(headers: &BTreeMap<String, String>) -> BTreeMap<String, String> {
        redact_custom_headers(headers)
    }

    /// Scrubs all occurrences of `secrets` from `input`, replacing them with `"[REDACTED]"`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate error or log text.
    /// - `&[String]` - Secret strings to remove.
    ///
    /// # Returns
    ///
    /// - `String` - Scrubbed text free of all listed secrets.
    #[must_use]
    pub fn scrub_secrets(input: &str, secrets: &[String]) -> String {
        scrub_secrets(input, secrets)
    }

    /// Clamps an ephemeral lease TTL in seconds into `10..=600` (defaulting `0` to `120`).
    ///
    /// # Arguments
    ///
    /// - `u64` - Requested lease TTL in seconds.
    ///
    /// # Returns
    ///
    /// - `u64` - Clamped TTL in seconds.
    #[must_use]
    pub fn clamp_ephemeral_ttl(ttl_secs: u64) -> u64 {
        clamp_ephemeral_ttl(ttl_secs)
    }
}
