use super::*;

#[test]
fn secret_ref_helpers_parse_and_format_canonical_tokens() {
    let secret_id: String = SecretVaultStore::model_api_key_secret_id("My OpenAI/Prod");
    assert_eq!(secret_id, "model.my_openai_prod.api_key");
    let token: String = SecretVaultStore::make_secret_ref(&secret_id);
    assert_eq!(token, "{secret:model.my_openai_prod.api_key}");
    assert!(SecretVaultStore::is_secret_ref(&token));
    assert!(!SecretVaultStore::is_env_ref(&token));
    assert_eq!(
        SecretVaultStore::parse_secret_ref(&token),
        Some("model.my_openai_prod.api_key")
    );
    assert!(SecretVaultStore::is_env_ref("{env:OPENAI_API_KEY}"));
    assert!(!SecretVaultStore::is_secret_ref("{env:OPENAI_API_KEY}"));
    assert_eq!(
        SecretVaultStore::parse_secret_ref("{env:OPENAI_API_KEY}"),
        None
    );
    assert_eq!(SecretVaultStore::parse_secret_ref("{secret:}"), None);
    assert_eq!(SecretVaultStore::parse_secret_ref("sk-plaintext"), None);
}

#[test]
fn secret_vault_store_set_get_remove_and_roundtrip() {
    let mut vault: SecretVaultStore = SecretVaultStore::default();
    assert_eq!(vault.get_version(), CLIENT_CONFIG_SCHEMA_VERSION);
    assert!(vault.get_secret("model.demo.api_key").is_none());
    vault.set_secret(
        "model.demo.api_key".to_string(),
        "sk-secret-12345".to_string(),
    );
    assert_eq!(
        vault.get_secret("model.demo.api_key"),
        Some("sk-secret-12345")
    );
    let json: String = serde_json::to_string_pretty(&vault).unwrap();
    let parsed: SecretVaultStore = serde_json::from_str(&json).unwrap();
    assert_eq!(
        parsed.get_secret("model.demo.api_key"),
        Some("sk-secret-12345")
    );
    vault.remove_secret("model.demo.api_key");
    assert!(vault.get_secret("model.demo.api_key").is_none());
}

#[test]
fn client_config_bundle_sanitized_fills_defaults_and_roundtrips() {
    let mut bundle: ClientConfigBundle = ClientConfigBundle::default();
    let _: &mut ClientConfigBundle = bundle
        .set_version(0)
        .set_secrets_file("   ".to_string())
        .set_peer(PeerClientConfig::new(
            " 127.0.0.1:47890 ".to_string(),
            " http://127.0.0.1:47890 ".to_string(),
            " {secret:peer.pairing_token} ".to_string(),
        ));
    let clean: ClientConfigBundle = bundle.sanitized();
    assert_eq!(clean.get_version(), CLIENT_CONFIG_SCHEMA_VERSION);
    assert_eq!(clean.get_secrets_file(), SECRETS_VAULT_FILE_NAME);
    assert_eq!(clean.get_peer().get_host_bind_addr(), "127.0.0.1:47890");
    assert_eq!(
        clean.get_peer().get_pairing_token_ref(),
        "{secret:peer.pairing_token}"
    );
    let raw: String = serde_json::to_string_pretty(&clean).unwrap();
    let decoded: ClientConfigBundle = serde_json::from_str(&raw).unwrap();
    assert_eq!(decoded, clean);
}
