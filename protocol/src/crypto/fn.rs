use super::*;

/// Overwrites every byte of `buf` with zeros using volatile writes and a `SeqCst` compiler fence so the optimizer cannot elide scrubbing.
///
/// # Arguments
///
/// - `&mut [u8]` - Mutable byte slice containing sensitive material to wipe.
pub(crate) fn zeroize_bytes(buf: &mut [u8]) {
    for byte in buf.iter_mut() {
        // SAFETY: `byte` is a valid, aligned, exclusively borrowed mutable reference into `buf`.
        unsafe {
            write_volatile(byte, 0_u8);
        }
    }
    compiler_fence(atomic::Ordering::SeqCst);
}

/// Overwrites all initialized UTF-8 bytes of `secret` with NUL bytes via volatile writes and empties the string without leaking plaintext in its backing buffer.
///
/// # Arguments
///
/// - `&mut String` - Mutable secret string to wipe in place.
pub(crate) fn zeroize_string(secret: &mut String) {
    // SAFETY: Writing all `0_u8` NUL bytes produces valid ASCII/UTF-8 prior to clearing length to 0.
    let bytes: &mut [u8] = unsafe { secret.as_bytes_mut() };
    zeroize_bytes(bytes);
    secret.clear();
}

/// Overwrites every key and value inside `map` using volatile writes and clears the map.
///
/// # Arguments
///
/// - `&mut BTreeMap<String, String>` - Mutable string map whose entries contain sensitive credentials.
pub(crate) fn zeroize_map(map: &mut BTreeMap<String, String>) {
    let drained: BTreeMap<String, String> = take(map);
    for (mut k, mut v) in drained.into_iter() {
        zeroize_string(&mut k);
        zeroize_string(&mut v);
    }
}

/// Overwrites every word of a `u32` working buffer with zeros via volatile writes and a `SeqCst` compiler fence.
///
/// # Arguments
///
/// - `&mut [u32]` - Mutable `u32` array holding cryptographic key schedule or state words.
fn zeroize_u32_slice(words: &mut [u32]) {
    for word in words.iter_mut() {
        // SAFETY: `word` is a valid, aligned, exclusively borrowed mutable reference into `words`.
        unsafe {
            write_volatile(word, 0_u32);
        }
    }
    compiler_fence(atomic::Ordering::SeqCst);
}

/// Compares two byte slices in constant time with respect to their contents to prevent timing side-channel leaks.
///
/// # Arguments
///
/// - `&[u8]` - First byte slice.
/// - `&[u8]` - Second byte slice.
///
/// # Returns
///
/// - `bool` - `true` only when both slices have equal length and identical bytes.
#[must_use]
pub(crate) fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    let max_len: usize = left.len().max(right.len());
    let mut diff: u8 = if left.len() == right.len() {
        0_u8
    } else {
        1_u8
    };
    for idx in 0..max_len {
        let a: u8 = left.get(idx).copied().unwrap_or(0_u8);
        let b: u8 = right.get(idx).copied().unwrap_or(0_u8);
        diff |= a ^ b;
    }
    diff == 0_u8
}

/// Computes the FIPS 180-4 SHA-256 digest of `data` in pure Rust without external dependencies.
///
/// # Arguments
///
/// - `&[u8]` - Arbitrary input message bytes.
///
/// # Returns
///
/// - `[u8; 32]` - 32-byte big-endian SHA-256 digest.
#[must_use]
pub(crate) fn sha256(data: &[u8]) -> [u8; 32] {
    let bit_len: u64 = (data.len() as u64).wrapping_mul(8_u64);
    let rem: usize = (data.len() + 1) % SHA256_BLOCK_LEN;
    let pad_zeros: usize = if rem <= 56 {
        56 - rem
    } else {
        SHA256_BLOCK_LEN + 56 - rem
    };
    let mut padded: Vec<u8> = Vec::with_capacity(data.len() + 1 + pad_zeros + 8);
    padded.extend_from_slice(data);
    padded.push(0x80_u8);
    padded.resize(padded.len() + pad_zeros, 0_u8);
    padded.extend_from_slice(&bit_len.to_be_bytes());
    let mut state: [u32; 8] = SHA256_INIT_STATE;
    let mut w: [u32; 64] = [0_u32; 64];
    for block in padded.as_chunks::<SHA256_BLOCK_LEN>().0 {
        for (idx, slot) in w.iter_mut().enumerate().take(16) {
            let offset: usize = idx * 4;
            *slot = u32::from_be_bytes([
                block[offset],
                block[offset + 1],
                block[offset + 2],
                block[offset + 3],
            ]);
        }
        for idx in 16..64 {
            let s0: u32 =
                w[idx - 15].rotate_right(7) ^ w[idx - 15].rotate_right(18) ^ (w[idx - 15] >> 3);
            let s1: u32 =
                w[idx - 2].rotate_right(17) ^ w[idx - 2].rotate_right(19) ^ (w[idx - 2] >> 10);
            w[idx] = w[idx - 16]
                .wrapping_add(s0)
                .wrapping_add(w[idx - 7])
                .wrapping_add(s1);
        }
        let mut a: u32 = state[0];
        let mut b: u32 = state[1];
        let mut c: u32 = state[2];
        let mut d: u32 = state[3];
        let mut e: u32 = state[4];
        let mut f: u32 = state[5];
        let mut g: u32 = state[6];
        let mut h: u32 = state[7];
        for idx in 0..64 {
            let s1: u32 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch: u32 = (e & f) ^ ((!e) & g);
            let temp1: u32 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_ROUND_K[idx])
                .wrapping_add(w[idx]);
            let s0: u32 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj: u32 = (a & b) ^ (a & c) ^ (b & c);
            let temp2: u32 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }
    let mut digest: [u8; 32] = [0_u8; 32];
    for (idx, word) in state.iter().enumerate() {
        let word_bytes: [u8; 4] = word.to_be_bytes();
        let offset: usize = idx * 4;
        digest[offset] = word_bytes[0];
        digest[offset + 1] = word_bytes[1];
        digest[offset + 2] = word_bytes[2];
        digest[offset + 3] = word_bytes[3];
    }
    zeroize_u32_slice(&mut w);
    zeroize_u32_slice(&mut state);
    zeroize_bytes(&mut padded);
    digest
}

/// Computes the RFC 2104 / RFC 4231 HMAC-SHA256 message authentication code over `data` using `key`.
///
/// # Arguments
///
/// - `&[u8]` - Secret MAC key bytes of arbitrary length.
/// - `&[u8]` - Message payload bytes to authenticate.
///
/// # Returns
///
/// - `[u8; 32]` - 32-byte HMAC-SHA256 authentication tag.
#[must_use]
pub(crate) fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut key_block: [u8; SHA256_BLOCK_LEN] = [0_u8; SHA256_BLOCK_LEN];
    if key.len() > SHA256_BLOCK_LEN {
        let mut hashed_key: [u8; SHA256_DIGEST_LEN] = sha256(key);
        key_block[..SHA256_DIGEST_LEN].copy_from_slice(&hashed_key);
        zeroize_bytes(&mut hashed_key);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }
    let mut ipad: [u8; SHA256_BLOCK_LEN] = [0_u8; SHA256_BLOCK_LEN];
    let mut opad: [u8; SHA256_BLOCK_LEN] = [0_u8; SHA256_BLOCK_LEN];
    for idx in 0..SHA256_BLOCK_LEN {
        ipad[idx] = key_block[idx] ^ HMAC_IPAD_BYTE;
        opad[idx] = key_block[idx] ^ HMAC_OPAD_BYTE;
    }
    let mut inner_buf: Vec<u8> = Vec::with_capacity(SHA256_BLOCK_LEN + data.len());
    inner_buf.extend_from_slice(&ipad);
    inner_buf.extend_from_slice(data);
    let mut inner_digest: [u8; SHA256_DIGEST_LEN] = sha256(&inner_buf);
    let mut outer_buf: [u8; SHA256_BLOCK_LEN + SHA256_DIGEST_LEN] =
        [0_u8; SHA256_BLOCK_LEN + SHA256_DIGEST_LEN];
    outer_buf[..SHA256_BLOCK_LEN].copy_from_slice(&opad);
    outer_buf[SHA256_BLOCK_LEN..].copy_from_slice(&inner_digest);
    let tag: [u8; SHA256_DIGEST_LEN] = sha256(&outer_buf);
    zeroize_bytes(&mut key_block);
    zeroize_bytes(&mut ipad);
    zeroize_bytes(&mut opad);
    zeroize_bytes(&mut inner_buf);
    zeroize_bytes(&mut inner_digest);
    zeroize_bytes(&mut outer_buf);
    tag
}

/// Executes RFC 5869 HKDF-Extract with SHA-256, substituting 32 zero bytes when `salt` is empty.
///
/// # Arguments
///
/// - `&[u8]` - Optional non-secret salt value.
/// - `&[u8]` - Input keying material (IKM).
///
/// # Returns
///
/// - `[u8; 32]` - Pseudorandom key (PRK).
#[must_use]
pub(crate) fn hkdf_extract_sha256(salt: &[u8], ikm: &[u8]) -> [u8; 32] {
    let zero_salt: [u8; SHA256_DIGEST_LEN] = [0_u8; SHA256_DIGEST_LEN];
    let effective_salt: &[u8] = if salt.is_empty() { &zero_salt } else { salt };
    hmac_sha256(effective_salt, ikm)
}

/// Executes RFC 5869 HKDF-Expand with SHA-256 to derive `out_len` bytes of output keying material.
///
/// # Arguments
///
/// - `&[u8; 32]` - Pseudorandom key produced by [`hkdf_extract_sha256`].
/// - `&[u8]` - Context and application-specific info string.
/// - `usize` - Requested output length in bytes (`<= 8160`).
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Derived output keying material or bounds error.
pub(crate) fn hkdf_expand_sha256(
    prk: &[u8; 32],
    info: &[u8],
    out_len: usize,
) -> Result<Vec<u8>, String> {
    if out_len > HKDF_MAX_OUTPUT_LEN {
        return Err(ERR_HKDF_OUTPUT_TOO_LONG.to_string());
    }
    if out_len == 0 {
        return Ok(Vec::new());
    }
    let blocks: usize = out_len.div_ceil(SHA256_DIGEST_LEN);
    let mut okm: Vec<u8> = Vec::with_capacity(blocks * SHA256_DIGEST_LEN);
    let mut prev: [u8; SHA256_DIGEST_LEN] = [0_u8; SHA256_DIGEST_LEN];
    let mut has_prev: bool = false;
    let mut input: Vec<u8> = Vec::with_capacity(SHA256_DIGEST_LEN + info.len() + 1);
    for counter in 1..=blocks {
        input.clear();
        if has_prev {
            input.extend_from_slice(&prev);
        }
        input.extend_from_slice(info);
        input.push(counter as u8);
        prev = hmac_sha256(prk, &input);
        has_prev = true;
        okm.extend_from_slice(&prev);
    }
    okm.truncate(out_len);
    zeroize_bytes(&mut prev);
    zeroize_bytes(&mut input);
    Ok(okm)
}

/// Executes full RFC 5869 HKDF-SHA256 (extract followed by expand).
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
/// - `Result<Vec<u8>, String>` - Derived keying material or length error.
pub(crate) fn hkdf_sha256(
    salt: &[u8],
    ikm: &[u8],
    info: &[u8],
    out_len: usize,
) -> Result<Vec<u8>, String> {
    let mut prk: [u8; SHA256_DIGEST_LEN] = hkdf_extract_sha256(salt, ikm);
    let result: Result<Vec<u8>, String> = hkdf_expand_sha256(&prk, info, out_len);
    zeroize_bytes(&mut prk);
    result
}

/// Applies one RFC 8439 Section 2.1 ChaCha20 quarter round to indices `(a, b, c, d)` of `state`.
///
/// # Arguments
///
/// - `&mut [u32; 16]` - Mutable ChaCha20 4x4 state matrix.
/// - `usize` - Index `a`.
/// - `usize` - Index `b`.
/// - `usize` - Index `c`.
/// - `usize` - Index `d`.
fn chacha20_quarter_round(state: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
    state[a] = state[a].wrapping_add(state[b]);
    state[d] ^= state[a];
    state[d] = state[d].rotate_left(16);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] ^= state[c];
    state[b] = state[b].rotate_left(12);
    state[a] = state[a].wrapping_add(state[b]);
    state[d] ^= state[a];
    state[d] = state[d].rotate_left(8);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] ^= state[c];
    state[b] = state[b].rotate_left(7);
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
/// - `[u8; 64]` - 64-byte serialized ChaCha20 keystream block.
#[must_use]
pub(crate) fn chacha20_block(key: &[u8; 32], counter: u32, nonce: &[u8; 12]) -> [u8; 64] {
    let mut initial: [u32; 16] = [0_u32; 16];
    initial[0] = CHACHA20_SIGMA[0];
    initial[1] = CHACHA20_SIGMA[1];
    initial[2] = CHACHA20_SIGMA[2];
    initial[3] = CHACHA20_SIGMA[3];
    for idx in 0..8 {
        let off: usize = idx * 4;
        initial[4 + idx] = u32::from_le_bytes([key[off], key[off + 1], key[off + 2], key[off + 3]]);
    }
    initial[12] = counter;
    for idx in 0..3 {
        let off: usize = idx * 4;
        initial[13 + idx] =
            u32::from_le_bytes([nonce[off], nonce[off + 1], nonce[off + 2], nonce[off + 3]]);
    }
    let mut working: [u32; 16] = initial;
    for _ in 0..10 {
        chacha20_quarter_round(&mut working, 0, 4, 8, 12);
        chacha20_quarter_round(&mut working, 1, 5, 9, 13);
        chacha20_quarter_round(&mut working, 2, 6, 10, 14);
        chacha20_quarter_round(&mut working, 3, 7, 11, 15);
        chacha20_quarter_round(&mut working, 0, 5, 10, 15);
        chacha20_quarter_round(&mut working, 1, 6, 11, 12);
        chacha20_quarter_round(&mut working, 2, 7, 8, 13);
        chacha20_quarter_round(&mut working, 3, 4, 9, 14);
    }
    let mut out: [u8; CHACHA20_BLOCK_LEN] = [0_u8; CHACHA20_BLOCK_LEN];
    for idx in 0..16 {
        let word: u32 = working[idx].wrapping_add(initial[idx]);
        let bytes: [u8; 4] = word.to_le_bytes();
        let off: usize = idx * 4;
        out[off] = bytes[0];
        out[off + 1] = bytes[1];
        out[off + 2] = bytes[2];
        out[off + 3] = bytes[3];
    }
    zeroize_u32_slice(&mut working);
    zeroize_u32_slice(&mut initial);
    out
}

/// Encrypts or decrypts `input` by XORing with the RFC 8439 Section 2.4 ChaCha20 keystream starting at `counter`.
///
/// # Arguments
///
/// - `&[u8; 32]` - 256-bit ChaCha20 key.
/// - `u32` - Initial 32-bit block counter.
/// - `&[u8; 12]` - 96-bit nonce.
/// - `&[u8]` - Plaintext or ciphertext input bytes.
///
/// # Returns
///
/// - `Vec<u8>` - Transformed output bytes of identical length.
#[must_use]
pub(crate) fn chacha20_xor(
    key: &[u8; 32],
    counter: u32,
    nonce: &[u8; 12],
    input: &[u8],
) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(input.len());
    for (block_idx, chunk) in input.chunks(CHACHA20_BLOCK_LEN).enumerate() {
        let blk_counter: u32 = counter.wrapping_add(block_idx as u32);
        let mut keystream: [u8; CHACHA20_BLOCK_LEN] = chacha20_block(key, blk_counter, nonce);
        for (idx, byte) in chunk.iter().enumerate() {
            out.push(*byte ^ keystream[idx]);
        }
        zeroize_bytes(&mut keystream);
    }
    out
}

/// Derives independent 256-bit ChaCha20 encryption and HMAC-SHA256 authentication keys from `auth_token` and `nonce`.
///
/// # Arguments
///
/// - `&str` - Non-empty bridge authentication token shared between client and remote host.
/// - `&[u8; 12]` - Per-envelope 96-bit nonce.
///
/// # Returns
///
/// - `Result<([u8; 32], [u8; 32]), String>` - Tuple `(enc_key, mac_key)` or authentication error.
pub(crate) fn derive_ephemeral_keys(
    auth_token: &str,
    nonce: &[u8; 12],
) -> Result<([u8; 32], [u8; 32]), String> {
    let trimmed: &str = auth_token.trim();
    if trimmed.is_empty() {
        return Err(ERR_EPHEMERAL_AUTH_REQUIRED.to_string());
    }
    let mut salt: Vec<u8> = Vec::with_capacity(EPHEMERAL_SALT_PREFIX.len() + CHACHA20_NONCE_LEN);
    salt.extend_from_slice(EPHEMERAL_SALT_PREFIX);
    salt.extend_from_slice(nonce);
    let mut okm: Vec<u8> = hkdf_sha256(
        &salt,
        trimmed.as_bytes(),
        EPHEMERAL_HKDF_INFO,
        SHA256_DIGEST_LEN * 2,
    )?;
    let mut enc_key: [u8; 32] = [0_u8; 32];
    let mut mac_key: [u8; 32] = [0_u8; 32];
    enc_key.copy_from_slice(&okm[..SHA256_DIGEST_LEN]);
    mac_key.copy_from_slice(&okm[SHA256_DIGEST_LEN..]);
    zeroize_bytes(&mut okm);
    zeroize_bytes(&mut salt);
    Ok((enc_key, mac_key))
}

/// Builds the unambiguous length-prefixed MAC transcript `version || len(lease_id) || lease_id || len(thread_id) || thread_id || nonce || len(ciphertext) || ciphertext`.
///
/// # Arguments
///
/// - `u8` - Envelope schema version.
/// - `&str` - Ephemeral lease identifier.
/// - `&str` - Bound conversation thread identifier.
/// - `&[u8; 12]` - 96-bit envelope nonce.
/// - `&[u8]` - Ciphertext bytes.
///
/// # Returns
///
/// - `Vec<u8>` - Framed MAC transcript bytes.
#[must_use]
pub(crate) fn build_ephemeral_mac_input(
    version: u8,
    lease_id: &str,
    thread_id: &str,
    nonce: &[u8; 12],
    ciphertext: &[u8],
) -> Vec<u8> {
    let lease_bytes: &[u8] = lease_id.as_bytes();
    let thread_bytes: &[u8] = thread_id.as_bytes();
    let cap: usize = 1
        + 4
        + lease_bytes.len()
        + 4
        + thread_bytes.len()
        + CHACHA20_NONCE_LEN
        + 4
        + ciphertext.len();
    let mut mac_input: Vec<u8> = Vec::with_capacity(cap);
    mac_input.push(version);
    mac_input.extend_from_slice(&(lease_bytes.len() as u32).to_be_bytes());
    mac_input.extend_from_slice(lease_bytes);
    mac_input.extend_from_slice(&(thread_bytes.len() as u32).to_be_bytes());
    mac_input.extend_from_slice(thread_bytes);
    mac_input.extend_from_slice(nonce);
    mac_input.extend_from_slice(&(ciphertext.len() as u32).to_be_bytes());
    mac_input.extend_from_slice(ciphertext);
    mac_input
}

/// Encrypts `plaintext` using Encrypt-then-MAC (`ChaCha20` + `HMAC-SHA256`) bound to `(version, lease_id, thread_id, nonce)`.
///
/// # Arguments
///
/// - `&str` - Non-empty bridge authentication token.
/// - `u8` - Envelope schema version.
/// - `&str` - Bound conversation thread identifier.
/// - `&str` - Ephemeral lease identifier.
/// - `[u8; 12]` - Unique 96-bit nonce.
/// - `&[u8]` - Raw plaintext payload bytes.
///
/// # Returns
///
/// - `Result<(Vec<u8>, [u8; 32]), String>` - Tuple `(ciphertext, hmac_tag)` or error.
pub(crate) fn encrypt_ephemeral_bytes(
    auth_token: &str,
    version: u8,
    thread_id: &str,
    lease_id: &str,
    nonce: [u8; 12],
    plaintext: &[u8],
) -> Result<(Vec<u8>, [u8; 32]), String> {
    let (mut enc_key, mut mac_key): ([u8; 32], [u8; 32]) =
        derive_ephemeral_keys(auth_token, &nonce)?;
    let ciphertext: Vec<u8> = chacha20_xor(&enc_key, CHACHA20_INITIAL_COUNTER, &nonce, plaintext);
    let mut mac_input: Vec<u8> =
        build_ephemeral_mac_input(version, lease_id, thread_id, &nonce, &ciphertext);
    let tag: [u8; 32] = hmac_sha256(&mac_key, &mac_input);
    zeroize_bytes(&mut enc_key);
    zeroize_bytes(&mut mac_key);
    zeroize_bytes(&mut mac_input);
    Ok((ciphertext, tag))
}

/// Authenticates `tag` in constant time over `(version, lease_id, thread_id, nonce, ciphertext)` and decrypts `ciphertext` with ChaCha20.
///
/// # Arguments
///
/// - `&str` - Non-empty bridge authentication token.
/// - `u8` - Envelope schema version.
/// - `&str` - Bound conversation thread identifier.
/// - `&str` - Ephemeral lease identifier.
/// - `[u8; 12]` - 96-bit envelope nonce.
/// - `&[u8]` - Ciphertext bytes.
/// - `&[u8; 32]` - 32-byte HMAC-SHA256 authentication tag.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Verified decrypted plaintext bytes or authentication failure.
pub(crate) fn decrypt_ephemeral_bytes(
    auth_token: &str,
    version: u8,
    thread_id: &str,
    lease_id: &str,
    nonce: [u8; 12],
    ciphertext: &[u8],
    tag: &[u8; 32],
) -> Result<Vec<u8>, String> {
    let (mut enc_key, mut mac_key): ([u8; 32], [u8; 32]) =
        derive_ephemeral_keys(auth_token, &nonce)?;
    let mut mac_input: Vec<u8> =
        build_ephemeral_mac_input(version, lease_id, thread_id, &nonce, ciphertext);
    let mut expected_tag: [u8; 32] = hmac_sha256(&mac_key, &mac_input);
    let tag_ok: bool = constant_time_eq(&expected_tag, tag);
    let plaintext: Result<Vec<u8>, String> = if tag_ok {
        Ok(chacha20_xor(
            &enc_key,
            CHACHA20_INITIAL_COUNTER,
            &nonce,
            ciphertext,
        ))
    } else {
        Err(ERR_EPHEMERAL_AUTH_FAILED.to_string())
    };
    zeroize_bytes(&mut enc_key);
    zeroize_bytes(&mut mac_key);
    zeroize_bytes(&mut mac_input);
    zeroize_bytes(&mut expected_tag);
    plaintext
}

/// Clamps an ephemeral lease TTL in seconds into `10..=600`, defaulting `0` to `120`.
///
/// # Arguments
///
/// - `u64` - Requested lease lifetime in seconds.
///
/// # Returns
///
/// - `u64` - Effective clamped TTL in seconds.
#[must_use]
pub(crate) fn clamp_ephemeral_ttl(ttl_secs: u64) -> u64 {
    if ttl_secs == 0 {
        EPHEMERAL_DEFAULT_TTL_SECS
    } else {
        ttl_secs.clamp(EPHEMERAL_MIN_TTL_SECS, EPHEMERAL_MAX_TTL_SECS)
    }
}

/// Returns `true` when an HTTP header name is classified as secret credential material.
///
/// # Arguments
///
/// - `&str` - HTTP header key name to inspect.
///
/// # Returns
///
/// - `bool` - `true` for authorization/auth, API key, token, secret, cookie, and key headers.
#[must_use]
pub(crate) fn is_sensitive_header_key(header_key: &str) -> bool {
    let lower: String = header_key.trim().to_ascii_lowercase();
    if SENSITIVE_HEADER_MARKERS
        .iter()
        .any(|marker: &&str| lower.contains(*marker))
    {
        return true;
    }
    lower
        .split(['-', '_'])
        .any(|part: &str| part == SENSITIVE_HEADER_AUTH_TOKEN)
}

/// Returns a redacted copy of `headers` where every non-empty sensitive header value is replaced with `"[REDACTED]"`.
///
/// # Arguments
///
/// - `&BTreeMap<String, String>` - Raw custom HTTP header map.
///
/// # Returns
///
/// - `BTreeMap<String, String>` - Debug-safe custom HTTP header map.
#[must_use]
pub(crate) fn redact_custom_headers(
    headers: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    for (k, v) in headers.iter() {
        let safe_val: String = if is_sensitive_header_key(k.as_str()) && !v.trim().is_empty() {
            SECRET_REDACTED_PLACEHOLDER.to_string()
        } else {
            v.clone()
        };
        let _: Option<String> = out.insert(k.clone(), safe_val);
    }
    out
}

/// Returns `""` for blank strings and `"[REDACTED]"` for any non-empty secret string.
///
/// # Arguments
///
/// - `&str` - Raw secret field string.
///
/// # Returns
///
/// - `&'static str` - Empty string or redaction placeholder.
#[must_use]
pub(crate) fn redact_secret_display(value: &str) -> &'static str {
    if value.trim().is_empty() {
        ""
    } else {
        SECRET_REDACTED_PLACEHOLDER
    }
}

/// Replaces every non-empty secret occurrence in `input` with `"[REDACTED]"` before emitting diagnostics or SSE errors.
///
/// # Arguments
///
/// - `&str` - Candidate diagnostic or error message text.
/// - `&[String]` - List of sensitive secret strings to scrub.
///
/// # Returns
///
/// - `String` - Scrubbed diagnostic text guaranteed free of listed secrets.
#[must_use]
pub(crate) fn scrub_secrets(input: &str, secrets: &[String]) -> String {
    let mut cleaned: String = input.to_string();
    for secret in secrets.iter() {
        let trimmed: &str = secret.trim();
        if !trimmed.is_empty() && cleaned.contains(trimmed) {
            cleaned = cleaned.replace(trimmed, SECRET_REDACTED_PLACEHOLDER);
        }
        if !secret.is_empty() && secret.as_str() != trimmed && cleaned.contains(secret.as_str()) {
            cleaned = cleaned.replace(secret.as_str(), SECRET_REDACTED_PLACEHOLDER);
        }
    }
    cleaned
}

/// Derives the canonical `secrets.json` key identifier for a redacted custom model header (`model.<profile_id>.header.<header_key>`).
///
/// # Arguments
///
/// - `&str` - Model provider profile identifier.
/// - `&str` - Custom HTTP header name.
///
/// # Returns
///
/// - `String` - Canonical vault key identifier for the sensitive header value.
#[must_use]
pub(crate) fn model_header_secret_id(profile_id: &str, header_key: &str) -> String {
    let clean_profile: String = profile_id
        .trim()
        .chars()
        .map(|ch: char| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.' {
                ch.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    let effective_profile: &str = if clean_profile.is_empty() {
        PRESET_ID_OPENAI
    } else {
        clean_profile.as_str()
    };
    let clean_header: String = header_key
        .trim()
        .chars()
        .map(|ch: char| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    let effective_header: &str = if clean_header.is_empty() {
        MODEL_HEADER_FALLBACK_KEY
    } else {
        clean_header.as_str()
    };
    format!(
        "{MODEL_SECRET_ID_PREFIX}{effective_profile}{MODEL_HEADER_SECRET_SEGMENT}{effective_header}"
    )
}
