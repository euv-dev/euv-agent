use super::*;

fn decode_hex(hex: &str) -> Vec<u8> {
    let clean: Vec<u8> = hex
        .bytes()
        .filter(|b: &u8| !b.is_ascii_whitespace() && *b != b':')
        .collect();
    assert_eq!(clean.len() % 2, 0);
    let mut out: Vec<u8> = Vec::with_capacity(clean.len() / 2);
    let mut idx: usize = 0;
    while idx < clean.len() {
        let hi: u8 = hex_nibble(clean[idx]);
        let lo: u8 = hex_nibble(clean[idx + 1]);
        out.push((hi << 4) | lo);
        idx += 2;
    }
    out
}

fn hex_nibble(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'f' => byte - b'a' + 10,
        b'A'..=b'F' => byte - b'A' + 10,
        _ => panic!("invalid hex digit"),
    }
}

#[test]
fn fips_180_4_sha256_standard_test_vectors() {
    let empty_digest: [u8; 32] = EphemeralCrypto::sha256(b"");
    assert_eq!(
        empty_digest.as_slice(),
        decode_hex("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855").as_slice()
    );
    let abc_digest: [u8; 32] = EphemeralCrypto::sha256(b"abc");
    assert_eq!(
        abc_digest.as_slice(),
        decode_hex("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad").as_slice()
    );
    let two_block_digest: [u8; 32] =
        EphemeralCrypto::sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq");
    assert_eq!(
        two_block_digest.as_slice(),
        decode_hex("248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1").as_slice()
    );
}

#[test]
fn rfc_4231_hmac_sha256_standard_test_vectors() {
    let key1: [u8; 20] = [0x0b_u8; 20];
    let mac1: [u8; 32] = EphemeralCrypto::hmac_sha256(&key1, b"Hi There");
    assert_eq!(
        mac1.as_slice(),
        decode_hex("b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7").as_slice()
    );
    let mac2: [u8; 32] = EphemeralCrypto::hmac_sha256(b"Jefe", b"what do ya want for nothing?");
    assert_eq!(
        mac2.as_slice(),
        decode_hex("5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843").as_slice()
    );
    let key6: [u8; 131] = [0xaa_u8; 131];
    let mac6: [u8; 32] = EphemeralCrypto::hmac_sha256(
        &key6,
        b"Test Using Larger Than Block-Size Key - Hash Key First",
    );
    assert_eq!(
        mac6.as_slice(),
        decode_hex("60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54").as_slice()
    );
}

#[test]
fn rfc_5869_hkdf_sha256_standard_test_vectors() {
    let ikm1: [u8; 22] = [0x0b_u8; 22];
    let salt1: Vec<u8> = decode_hex("000102030405060708090a0b0c");
    let info1: Vec<u8> = decode_hex("f0f1f2f3f4f5f6f7f8f9");
    let prk1: [u8; 32] = EphemeralCrypto::hkdf_extract_sha256(&salt1, &ikm1);
    assert_eq!(
        prk1.as_slice(),
        decode_hex("077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5").as_slice()
    );
    let okm1: Vec<u8> = EphemeralCrypto::hkdf_expand_sha256(&prk1, &info1, 42).unwrap();
    assert_eq!(
        okm1.as_slice(),
        decode_hex(
            "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865"
        )
        .as_slice()
    );
    let prk3: [u8; 32] = EphemeralCrypto::hkdf_extract_sha256(&[], &ikm1);
    assert_eq!(
        prk3.as_slice(),
        decode_hex("19ef24a32c717b167f33a91d6f648bdf96596776afdb6377ac434c1c293ccb04").as_slice()
    );
    let okm3: Vec<u8> = EphemeralCrypto::hkdf_sha256(&[], &ikm1, &[], 42).unwrap();
    assert_eq!(
        okm3.as_slice(),
        decode_hex(
            "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8"
        )
        .as_slice()
    );
    assert!(EphemeralCrypto::hkdf_expand_sha256(&prk1, &[], 255 * 32 + 1).is_err());
}

#[test]
fn rfc_8439_chacha20_block_and_encryption_test_vectors() {
    let key_vec: Vec<u8> =
        decode_hex("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f");
    let mut key: [u8; 32] = [0_u8; 32];
    key.copy_from_slice(&key_vec);
    let nonce_block_vec: Vec<u8> = decode_hex("000000090000004a00000000");
    let mut nonce_block: [u8; 12] = [0_u8; 12];
    nonce_block.copy_from_slice(&nonce_block_vec);
    let block: [u8; 64] = EphemeralCrypto::chacha20_block(&key, 1, &nonce_block);
    let expected_block: Vec<u8> = decode_hex(
        "10f1e7e4d13b5915500fdd1fa32071c4c7d1f4c733c068030422aa9ac3d46c4ed2826446079faa0914c2d705d98b02a2b5129cd1de164eb9cbd083e8a2503c4e",
    );
    assert_eq!(block.as_slice(), expected_block.as_slice());
    let nonce_enc_vec: Vec<u8> = decode_hex("000000000000004a00000000");
    let mut nonce_enc: [u8; 12] = [0_u8; 12];
    nonce_enc.copy_from_slice(&nonce_enc_vec);
    let plaintext: &[u8] = b"Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.";
    let ciphertext: Vec<u8> = EphemeralCrypto::chacha20_xor(&key, 1, &nonce_enc, plaintext);
    let expected_ct: Vec<u8> = decode_hex(
        "6e2e359a2568f98041ba0728dd0d6981e97e7aec1d4360c20a27afccfd9fae0bf91b65c5524733ab8f593dabcd62b3571639d624e65152ab8f530c359f0861d807ca0dbf500d6a6156a38e088a22b65e52bc514d16ccf806818ce91ab77937365af90bbf74a35be6b40b8eedf2785e42874d",
    );
    assert_eq!(ciphertext.as_slice(), expected_ct.as_slice());
    let decrypted: Vec<u8> = EphemeralCrypto::chacha20_xor(&key, 1, &nonce_enc, &ciphertext);
    assert_eq!(decrypted.as_slice(), plaintext);
}

#[test]
fn constant_time_eq_and_aead_envelope_reject_tamper_wrong_aad_and_empty_token() {
    assert!(EphemeralCrypto::constant_time_eq(b"alpha", b"alpha"));
    assert!(!EphemeralCrypto::constant_time_eq(b"alpha", b"alphb"));
    assert!(!EphemeralCrypto::constant_time_eq(b"alpha", b"alph"));
    assert!(EphemeralCrypto::constant_time_eq(b"", b""));
    let mut payload: EphemeralModelForwardPayload = EphemeralModelForwardPayload::new(
        ProviderWireApi::OpenAiChat,
        "https://proxy.example.com/v1".to_string(),
        "sk-canary-ephemeral-9f3a7c".to_string(),
        "gpt-5-mini".to_string(),
        128_000,
    );
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> =
        headers.insert("X-Canary-Auth".to_string(), "secret-val-42".to_string());
    let _: Option<String> = headers.insert("X-Trace-Id".to_string(), "trace-ok-1".to_string());
    let _: &mut EphemeralModelForwardPayload = payload.set_custom_headers(headers);
    let nonce: [u8; 12] = [9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 11, 12];
    assert!(
        EncryptedEphemeralModelEnvelope::encrypt_for_remote(
            "",
            "thread-1",
            "lease-1".to_string(),
            120,
            nonce,
            &payload,
        )
        .is_err()
    );
    let env: EncryptedEphemeralModelEnvelope = EncryptedEphemeralModelEnvelope::encrypt_for_remote(
        "shared-bridge-secret",
        "thread-1",
        "lease-1".to_string(),
        120,
        nonce,
        &payload,
    )
    .unwrap();
    let decrypted: EphemeralModelForwardPayload = env
        .decrypt_from_remote("shared-bridge-secret", "thread-1")
        .unwrap();
    assert_eq!(decrypted, payload);
    let synthetic: ModelProviderProfile = decrypted.to_ephemeral_provider_profile("lease-1");
    assert_eq!(synthetic.get_id(), "__ephemeral_lease-1");
    assert_eq!(synthetic.get_api_key(), "sk-canary-ephemeral-9f3a7c");
    assert!(env.decrypt_from_remote("wrong-token", "thread-1").is_err());
    assert!(env.decrypt_from_remote("", "thread-1").is_err());
    assert!(
        env.decrypt_from_remote("shared-bridge-secret", "thread-2")
            .is_err()
    );
    let mut bad_lease: EncryptedEphemeralModelEnvelope = env.clone();
    let _: &mut EncryptedEphemeralModelEnvelope = bad_lease.set_lease_id("lease-2".to_string());
    assert!(
        bad_lease
            .decrypt_from_remote("shared-bridge-secret", "thread-1")
            .is_err()
    );
    let mut bad_ct: EncryptedEphemeralModelEnvelope = env.clone();
    let mut ct_bytes: Vec<u8> = decode_base64url(bad_ct.get_ciphertext_b64()).unwrap();
    ct_bytes[0] ^= 0x01;
    let _: &mut EncryptedEphemeralModelEnvelope =
        bad_ct.set_ciphertext_b64(encode_base64url(&ct_bytes));
    assert!(
        bad_ct
            .decrypt_from_remote("shared-bridge-secret", "thread-1")
            .is_err()
    );
    let mut bad_tag: EncryptedEphemeralModelEnvelope = env.clone();
    let mut tag_bytes: Vec<u8> = decode_base64url(bad_tag.get_tag_b64()).unwrap();
    tag_bytes[31] ^= 0x80;
    let _: &mut EncryptedEphemeralModelEnvelope = bad_tag.set_tag_b64(encode_base64url(&tag_bytes));
    assert!(
        bad_tag
            .decrypt_from_remote("shared-bridge-secret", "thread-1")
            .is_err()
    );
    let mut bad_ver: EncryptedEphemeralModelEnvelope = env.clone();
    let _: &mut EncryptedEphemeralModelEnvelope = bad_ver.set_version(99);
    assert!(
        bad_ver
            .decrypt_from_remote("shared-bridge-secret", "thread-1")
            .is_err()
    );
    let boundary_env: EncryptedEphemeralModelEnvelope =
        EncryptedEphemeralModelEnvelope::encrypt_for_remote(
            "shared-bridge-secret",
            "c",
            "ab".to_string(),
            120,
            nonce,
            &payload,
        )
        .unwrap();
    let mut shifted_env: EncryptedEphemeralModelEnvelope = boundary_env.clone();
    let _: &mut EncryptedEphemeralModelEnvelope = shifted_env.set_lease_id("a".to_string());
    assert!(
        shifted_env
            .decrypt_from_remote("shared-bridge-secret", "bc")
            .is_err()
    );
}

#[test]
fn redacting_debug_never_leaks_canary_secrets_across_sensitive_protocol_types() {
    let canary_key: &str = "sk-canary-ephemeral-9f3a7c";
    let canary_hdr: &str = "secret-val-42";
    let canary_tok: &str = "tok-canary-pair-88ab";
    let canary_vault: &str = "vault-canary-secret-11ff";
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = headers.insert("X-Canary-Auth".to_string(), canary_hdr.to_string());
    let _: Option<String> = headers.insert("Authorization".to_string(), canary_key.to_string());
    let _: Option<String> = headers.insert("X-Trace-Id".to_string(), "trace-visible-1".to_string());
    let mut payload: EphemeralModelForwardPayload = EphemeralModelForwardPayload::new(
        ProviderWireApi::OpenAiChat,
        "https://api.example.com/v1".to_string(),
        canary_key.to_string(),
        "gpt-5".to_string(),
        128_000,
    );
    let _: &mut EphemeralModelForwardPayload = payload.set_custom_headers(headers.clone());
    let mut profile: ModelProviderProfile = ModelProviderProfile::with_defaults(
        "p-1".to_string(),
        "Profile 1".to_string(),
        ProviderWireApi::OpenAiChat,
        "https://api.example.com/v1".to_string(),
        canary_key.to_string(),
        "gpt-5".to_string(),
    );
    let _: &mut ModelProviderProfile = profile.set_custom_headers(headers);
    let mut vault: SecretVaultStore = SecretVaultStore::default();
    vault.set_secret("model.p-1.api_key".to_string(), canary_vault.to_string());
    let paired_pc: PairedPcProfile = PairedPcProfile::new(
        "pc-1".to_string(),
        "Studio PC".to_string(),
        "http://127.0.0.1:47890".to_string(),
        canary_tok.to_string(),
        "ws".to_string(),
        "gpt-5".to_string(),
    );
    let mut full_env: FullConfigTransferEnvelope = FullConfigTransferEnvelope::default();
    let _: &mut FullConfigTransferEnvelope = full_env
        .set_secrets(vault.clone())
        .set_paired_pcs(vec![paired_pc.clone()]);
    let nonce: [u8; 12] = [3_u8; 12];
    let enc_env: EncryptedEphemeralModelEnvelope =
        EncryptedEphemeralModelEnvelope::encrypt_for_remote(
            canary_tok,
            "thread-debug",
            "lease-debug".to_string(),
            120,
            nonce,
            &payload,
        )
        .unwrap();
    let sel: RemoteChatModelSelection = RemoteChatModelSelection::EphemeralForwarded {
        envelope: enc_env.clone(),
    };
    let mut req: RemoteChatStreamRequest = RemoteChatStreamRequest::default();
    let _: &mut RemoteChatStreamRequest = req.set_model_selection(sel.clone());
    let dumps: Vec<String> = vec![
        format!("{payload:?}"),
        format!("{payload:#?}"),
        format!("{enc_env:?}"),
        format!("{enc_env:#?}"),
        format!("{sel:?}"),
        format!("{sel:#?}"),
        format!("{req:?}"),
        format!("{req:#?}"),
        format!("{profile:?}"),
        format!("{profile:#?}"),
        format!("{vault:?}"),
        format!("{vault:#?}"),
        format!("{paired_pc:?}"),
        format!("{paired_pc:#?}"),
        format!("{full_env:?}"),
        format!("{full_env:#?}"),
    ];
    for dump in dumps.iter() {
        assert!(!dump.contains(canary_key), "leaked api_key: {dump}");
        assert!(!dump.contains(canary_hdr), "leaked header secret: {dump}");
        assert!(!dump.contains(canary_tok), "leaked pair token: {dump}");
        assert!(!dump.contains(canary_vault), "leaked vault secret: {dump}");
    }
    let profile_dbg: String = format!("{profile:?}");
    assert!(profile_dbg.contains(SECRET_REDACTED_PLACEHOLDER));
    assert!(profile_dbg.contains("trace-visible-1"));
    let payload_dbg: String = format!("{payload:?}");
    assert!(payload_dbg.contains(SECRET_REDACTED_PLACEHOLDER));
    assert!(payload_dbg.contains("trace-visible-1"));
}

#[test]
fn volatile_zeroization_and_payload_drop_overwrite_secret_buffers() {
    let mut raw_buf: Vec<u8> = b"sk-canary-ephemeral-9f3a7c".to_vec();
    EphemeralCrypto::zeroize_bytes(&mut raw_buf);
    assert!(raw_buf.iter().all(|b: &u8| *b == 0));
    let mut secret_str: String = String::from("sk-canary-ephemeral-9f3a7c");
    let orig_len: usize = secret_str.len();
    EphemeralCrypto::zeroize_string(&mut secret_str);
    assert!(secret_str.is_empty());
    let zeroed_tail: &[u8] = unsafe { from_raw_parts(secret_str.as_ptr(), orig_len) };
    assert!(zeroed_tail.iter().all(|b: &u8| *b == 0));
    let mut hdr_map: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = hdr_map.insert(
        "Authorization".to_string(),
        "Bearer sk-canary-ephemeral-9f3a7c".to_string(),
    );
    EphemeralCrypto::zeroize_map(&mut hdr_map);
    assert!(hdr_map.is_empty());
    assert!(needs_drop::<EphemeralModelForwardPayload>());
    let mut payload: EphemeralModelForwardPayload = EphemeralModelForwardPayload::new(
        ProviderWireApi::OpenAiChat,
        "https://api.example.com/v1".to_string(),
        "sk-canary-ephemeral-9f3a7c".to_string(),
        "gpt-5".to_string(),
        128_000,
    );
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = map.insert("X-Canary-Auth".to_string(), "secret-val-42".to_string());
    let _: &mut EphemeralModelForwardPayload = payload.set_custom_headers(map);
    let key_len: usize = payload.get_api_key().len();
    let url_len: usize = payload.get_base_url().len();
    payload.zeroize_in_place();
    assert!(payload.get_api_key().is_empty());
    assert!(payload.get_base_url().is_empty());
    assert!(payload.get_custom_headers().is_empty());
    let key_mem: &[u8] = unsafe { from_raw_parts(payload.get_api_key().as_ptr(), key_len) };
    let url_mem: &[u8] = unsafe { from_raw_parts(payload.get_base_url().as_ptr(), url_len) };
    assert!(key_mem.iter().all(|b: &u8| *b == 0));
    assert!(url_mem.iter().all(|b: &u8| *b == 0));
}
