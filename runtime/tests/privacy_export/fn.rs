use super::*;

#[test]
fn privacy_export_redacts_all_secret_and_pii_categories_in_markdown_and_json() {
    let known_vault_secret: String = "custom-vault-secret-xyz987654".to_string();
    let known_a2a_secret: String = "a2a-peer-bearer-99887766".to_string();
    let pem_key: String = [
        "-----BEGIN RSA PRIVATE KEY-----",
        "MIIEowIBAAKCAQEA7fakeKeyMaterialLine1234567890",
        "ABCD1234EFGH5678IJKL9012MNOP3456QRST7890UVWX",
        "-----END RSA PRIVATE KEY-----",
    ]
    .join("\n");
    let anthropic_key: &str = "sk-ant-api03-abcdef1234567890ABCDEF";
    let openai_proj_key: &str = "sk-proj-9876543210abcdefABCDEF1234";
    let openai_legacy_key: &str = "sk-1234567890abcdefABCDEF123456";
    let google_key: &str = "AIzaSyDummyGoogleApiKey1234567890ABCDE";
    let github_pat: &str = "ghp_1234567890abcdefABCDEF1234567890";
    let github_fine_pat: &str = "github_pat_11AAAAAA0123456789_abcdefABCDEF1234567890";
    let gitlab_pat: &str = "glpat-abcdef1234567890XYZ";
    let slack_tok: &str = "xoxb-123456789012-123456789012-abcdefABCDEF";
    let aws_key: &str = "AKIAIOSFODNN7EXAMPLE";
    let aws_temp_key: &str = "ASIAIOSFODNN7EXAMPLE";
    let hf_tok: &str = "hf_abcdef1234567890ABCDEF123456";
    let npm_tok: &str = "npm_abcdef1234567890ABCDEF123456";
    let pair_uri: &str = "euv-pair://192.168.1.42:7878?token=pair-secret-8899&id=macbook";
    let jwt_tok: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkFsaWNlIn0.SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c";
    let url_creds: &str = "https://alice:SuperSecretPass99@git.corp.example.com/org/repo.git";
    let mac_home: &str = "/Users/alice/code/euv-agent/Cargo.toml";
    let linux_home: &str = "/home/bob/projects/app/main.rs";
    let win_home: &str = "C:\\Users\\carol\\Documents\\notes.txt";
    let email_addr: &str = "alice.dev@corp-example.com";
    let china_phone: &str = "13812345678";
    let intl_phone: &str = "+1-415-555-2671";
    let lan_ip: &str = "192.168.10.25";
    let lan_ip_10: &str = "10.0.42.7";
    let public_ip: &str = "203.0.113.88";
    let china_id: &str = "11010119900307123X";
    let us_ssn: &str = "123-45-6789";
    let mut user_msg: ExportMessageRecord = ExportMessageRecord::new(
        "msg-u1".to_string(),
        "user".to_string(),
        "You".to_string(),
        "10:00:00".to_string(),
        format!(
            "Check {mac_home}, {linux_home}, and {win_home}. Contact {email_addr} or {china_phone} / {intl_phone}. IDs: {china_id} and {us_ssn}. URL: {url_creds}. Vault: {known_vault_secret}."
        ),
    );
    let _: &mut ExportMessageRecord = user_msg.set_attachments(vec![ExportAttachmentMeta::new(
        "/Users/alice/Desktop/invoice.pdf".to_string(),
        "application/pdf".to_string(),
        4096,
    )]);
    let mut call_rec: AgentCallRecord = AgentCallRecord::new(
        "call-1".to_string(),
        AgentCallCategory::ToolCall,
        "builtin".to_string(),
        "run_command".to_string(),
        format!(
            "{{\"cmd\":\"curl -H 'Authorization: Bearer opaqueBearerTok123456' -H 'Authorization: Basic YWRtaW46cGFzczEyMw==' https://{public_ip}/api\",\"api_key\":\"inline_secret_key_val_777\",\"password\":\"hunter2_secret\"}}"
        ),
        AgentCallStatus::Succeeded,
    );
    let _: &mut AgentCallRecord = call_rec
        .set_message_id("msg-a1".to_string())
        .set_output_text(format!(
            "keys:\n{anthropic_key}\n{openai_proj_key}\n{openai_legacy_key}\n{google_key}\n{github_pat}\n{github_fine_pat}\n{gitlab_pat}\n{slack_tok}\n{aws_key}\n{aws_temp_key}\n{hf_tok}\n{npm_tok}\n{pair_uri}\n{jwt_tok}\n{pem_key}\nservers: {lan_ip} {lan_ip_10}\nclient_secret=cs_live_999888\nrefresh_token: rt_secret_445566\npasswd=my_unix_pass"
        ))
        .set_duration_ms(145)
        .set_timestamp("10:00:02".to_string());
    let dynamic_block: DynamicUiBlock = DynamicUiBlock::KeyValues {
        title: format!("Host {lan_ip}"),
        items: vec![
            DynamicKeyValue::new("Peer Token".to_string(), known_a2a_secret.clone()),
            DynamicKeyValue::new("Owner".to_string(), email_addr.to_string()),
        ],
    };
    let mut asst_msg: ExportMessageRecord = ExportMessageRecord::new(
        "msg-a1".to_string(),
        "assistant".to_string(),
        "Agent".to_string(),
        "10:00:05".to_string(),
        "Audit complete on v0.1.0 with loopback 127.0.0.1 preserved.".to_string(),
    );
    let _: &mut ExportMessageRecord = asst_msg
        .set_reasoning(format!(
            "Inspecting secret {known_vault_secret} and token {github_pat} before responding."
        ))
        .set_timeline(vec![
            ChatTimelineSegment::Reasoning {
                text: format!("Step 1: inspect {mac_home} with {known_vault_secret}."),
            },
            ChatTimelineSegment::Call {
                call_id: "call-1".to_string(),
            },
            ChatTimelineSegment::Text {
                markdown: "Step 3: Audit complete on v0.1.0 with loopback 127.0.0.1 preserved."
                    .to_string(),
            },
            ChatTimelineSegment::DynamicBlock { block_index: 0 },
        ])
        .set_dynamic_blocks(vec![dynamic_block])
        .set_citations(vec![ExportCitation::new(
            "Internal Repo".to_string(),
            url_creds.to_string(),
        )])
        .set_token_usage(Some(ExportTokenUsage::new(1200, 350, 1550)));
    let mut charter: TaskCharter = TaskCharter::new(format!(
        "Ship v0.1.0 for {email_addr} without leaking {known_vault_secret}"
    ));
    let _: &mut TaskCharter = charter
        .set_current_focus("Verify redaction guarantees".to_string())
        .set_hard_constraints(vec!["Zero leaks in exports".to_string()])
        .set_milestones(vec![CharterMilestone::new(
            "m-1".to_string(),
            "Run export audit".to_string(),
            MilestoneStatus::Done,
        )]);
    let mut metrics: CoordinationMetrics = CoordinationMetrics::default();
    let _: &mut CoordinationMetrics = metrics
        .set_tool_calls_attempted(3)
        .set_tool_calls_succeeded(3)
        .set_schema_tokens_saved(420)
        .set_total_prompt_tokens(1550);
    let mut input: ConversationExportInput = ConversationExportInput::new(
        "thread-sec-1".to_string(),
        format!("Security Audit ({email_addr})"),
        "2026-12-08 10:01:00".to_string(),
        "/Users/alice/code/euv-agent".to_string(),
        vec![user_msg, asst_msg],
    );
    let _: &mut ConversationExportInput = input
        .set_call_records(vec![call_rec])
        .set_task_charter(Some(charter))
        .set_coordination_metrics(Some(metrics))
        .set_known_secrets(vec![known_vault_secret.clone(), known_a2a_secret.clone()]);
    let md_payload: SanitizedExportPayload =
        SanitizedExportPayload::export_transcript(&input, ExportFormat::Markdown).unwrap();
    let json_payload: SanitizedExportPayload =
        SanitizedExportPayload::export_transcript(&input, ExportFormat::Json).unwrap();
    let forbidden_literals: [&str; 33] = [
        known_vault_secret.as_str(),
        known_a2a_secret.as_str(),
        "BEGIN RSA PRIVATE KEY",
        "MIIEowIBAAKCAQEA7fakeKeyMaterialLine1234567890",
        anthropic_key,
        openai_proj_key,
        openai_legacy_key,
        google_key,
        github_pat,
        github_fine_pat,
        gitlab_pat,
        slack_tok,
        aws_key,
        aws_temp_key,
        hf_tok,
        npm_tok,
        "pair-secret-8899",
        jwt_tok,
        "SuperSecretPass99",
        "opaqueBearerTok123456",
        "YWRtaW46cGFzczEyMw==",
        "inline_secret_key_val_777",
        "hunter2_secret",
        "cs_live_999888",
        "rt_secret_445566",
        "my_unix_pass",
        "/Users/alice",
        "/home/bob",
        "Users\\carol",
        email_addr,
        china_phone,
        intl_phone,
        china_id,
    ];
    for &(label, text) in &[
        ("markdown", md_payload.as_str()),
        ("json", json_payload.as_str()),
    ] {
        for forbidden in forbidden_literals.iter() {
            assert!(
                !text.contains(forbidden),
                "{label} export leaked sensitive value: {forbidden}"
            );
        }
        assert!(!text.contains(us_ssn), "{label} export leaked SSN");
        assert!(!text.contains(lan_ip), "{label} export leaked LAN IP");
        assert!(!text.contains(lan_ip_10), "{label} export leaked 10.x IP");
        assert!(!text.contains(public_ip), "{label} export leaked public IP");
        assert!(
            text.contains("v0.1.0"),
            "{label} export should preserve semver v0.1.0"
        );
        assert!(
            text.contains("127.0.0.1"),
            "{label} export should preserve loopback 127.0.0.1"
        );
        assert!(text.contains(REDACTED_SECRET_MARKER));
        assert!(text.contains(REDACTED_PRIVATE_KEY_MARKER));
        assert!(text.contains(REDACTED_TOKEN_MARKER));
        assert!(text.contains(REDACTED_JWT_MARKER));
        assert!(text.contains(REDACTED_CREDENTIALS_MARKER));
        assert!(text.contains(REDACTED_EMAIL_MARKER));
        assert!(text.contains(REDACTED_PHONE_MARKER));
        assert!(text.contains(REDACTED_IP_MARKER));
        assert!(text.contains(REDACTED_ID_MARKER));
        assert!(text.contains("~/code/euv-agent"));
        assert!(text.contains("~/projects/app/main.rs"));
        assert!(text.contains("~/Documents"));
    }
    let stats: &RedactionStats = md_payload.stats();
    assert!(stats.get_known_secrets() >= 4);
    assert!(stats.get_private_keys() >= 1);
    assert!(stats.get_provider_tokens() >= 13);
    assert!(stats.get_jwt_tokens() >= 1);
    assert!(stats.get_auth_secrets() >= 7);
    assert!(stats.get_url_credentials() >= 2);
    assert!(stats.get_home_paths() >= 5);
    assert!(stats.get_emails() >= 4);
    assert!(stats.get_phone_numbers() >= 2);
    assert!(stats.get_ip_addresses() >= 4);
    assert!(stats.get_personal_ids() >= 2);
    assert!(stats.total() >= 45);
    assert_eq!(md_payload.format(), ExportFormat::Markdown);
    assert_eq!(json_payload.format(), ExportFormat::Json);
    let md_text: &str = md_payload.as_str();
    let idx_reasoning: usize = md_text.find("Thinking / Reasoning").unwrap();
    let idx_call: usize = md_text.find("Tool Call: `run_command`").unwrap();
    let idx_text: usize = md_text.find("Step 3: Audit complete").unwrap();
    let idx_block: usize = md_text.find("Dynamic UI Block #1").unwrap();
    assert!(idx_reasoning < idx_call);
    assert!(idx_call < idx_text);
    assert!(idx_text < idx_block);
    assert!(md_text.contains("## Mission Charter"));
    assert!(md_text.contains("## Coordination Metrics"));
    assert!(md_text.contains("Privacy Redaction Summary:"));
    let parsed: Value = from_str::<Value>(json_payload.as_str()).unwrap();
    assert_eq!(parsed["schema_version"].as_u64(), Some(1));
    assert_eq!(parsed["format"].as_str(), Some("json"));
    assert_eq!(parsed["message_count"].as_u64(), Some(2));
    assert_eq!(parsed["tool_call_count"].as_u64(), Some(1));
    assert!(parsed["redaction_summary"]["total"].as_u64().unwrap() >= 45);
    assert!(parsed["task_charter"].is_object());
    assert!(parsed["coordination_metrics"].is_object());
    let timeline: &Vec<Value> = parsed["messages"][1]["timeline"].as_array().unwrap();
    assert_eq!(timeline.len(), 4);
    assert_eq!(timeline[0]["kind"].as_str(), Some("reasoning"));
    assert_eq!(timeline[1]["kind"].as_str(), Some("call"));
    assert_eq!(timeline[1]["call"]["name"].as_str(), Some("run_command"));
    assert_eq!(timeline[2]["kind"].as_str(), Some("text"));
    assert_eq!(timeline[3]["kind"].as_str(), Some("dynamic_block"));
    assert!(timeline[3]["block"].is_object());
}

#[test]
fn privacy_redactor_preserves_safe_code_versions_loopback_and_vault_refs() {
    let redactor: PrivacyRedactor = PrivacyRedactor::from_known_secrets(&[]);
    let mut stats: RedactionStats = RedactionStats::default();
    let sample: &str = "Rust crate v0.1.0 listening on http://127.0.0.1:7878 and 0.0.0.0:8080. Basic configuration uses api_key={secret:model.openai.api_key} and token={env:OPENAI_API_KEY}. UUID 550e8400-e29b-41d4-a716-446655440000 and version v1.2.3.4 stay intact.";
    let cleaned: String = redactor.redact_text(sample, &mut stats);
    assert_eq!(cleaned, sample);
    assert!(stats.is_empty());
    assert_eq!(stats.total(), 0);
}

#[test]
fn privacy_redactor_post_condition_rejects_leaked_known_secret_or_pem_header() {
    let redactor: PrivacyRedactor =
        PrivacyRedactor::from_known_secrets(&["super-secret-token-42".to_string()]);
    assert!(
        redactor
            .verify_no_known_secrets_remain("clean output with [REDACTED_SECRET]")
            .is_ok()
    );
    assert!(
        redactor
            .verify_no_known_secrets_remain("oops super-secret-token-42 survived")
            .is_err()
    );
    assert!(
        redactor
            .verify_no_known_secrets_remain("-----BEGIN OPENSSH PRIVATE KEY-----")
            .is_err()
    );
}

#[test]
fn privacy_export_writes_atomically_to_exports_dir_and_is_idempotent() {
    let dir: PathBuf = make_temp_dir("privacy-export-write");
    let exports_dir: PathBuf = dir.join(PRIVACY_EXPORT_DIR_NAME);
    let msg: ExportMessageRecord = ExportMessageRecord::new(
        "m-1".to_string(),
        "user".to_string(),
        "You".to_string(),
        "12:00:00".to_string(),
        "Deploy /Users/dev/app with sk-proj-abcdef1234567890".to_string(),
    );
    let input: ConversationExportInput = ConversationExportInput::new(
        "thread-1".to_string(),
        "Deploy Log".to_string(),
        "2026-12-08 12:00:05".to_string(),
        "/Users/dev/app".to_string(),
        vec![msg],
    );
    let payload: SanitizedExportPayload =
        SanitizedExportPayload::export_transcript(&input, ExportFormat::Markdown).unwrap();
    let written: PathBuf =
        SanitizedExportPayload::write_to_dir(&exports_dir, "thread/1:2026", &payload).unwrap();
    assert!(written.exists());
    assert_eq!(written.parent(), Some(exports_dir.as_path()));
    let disk_text: String = fs::read_to_string(&written).unwrap();
    assert_eq!(disk_text, payload.as_str());
    assert!(!disk_text.contains("sk-proj-abcdef1234567890"));
    assert!(!disk_text.contains("/Users/dev"));
    let redactor: PrivacyRedactor = PrivacyRedactor::from_known_secrets(&[]);
    let mut second_stats: RedactionStats = RedactionStats::default();
    let rescrubbed: String = redactor.redact_text(payload.as_str(), &mut second_stats);
    assert_eq!(rescrubbed, payload.as_str());
    assert_eq!(second_stats.total(), 0);
    let _: Result<(), io::Error> = fs::remove_dir_all(&dir);
}

#[test]
fn privacy_redactor_exports_redacted_engram_pack_jsonl_and_tsv_and_reimports_cleanly() {
    let vault_secret: String = "engram-vault-secret-998877".to_string();
    let provider_tok: &str = "sk-ant-api03-abcdef1234567890ABCDEF";
    let github_tok: &str = "ghp_1234567890abcdefABCDEF1234567890";
    let email_addr: &str = "security.owner@corp-example.com";
    let home_path: &str = "/Users/alice/code/euv-agent/secret.env";
    let lan_ip: &str = "192.168.50.12";
    let mut index: EngramMemoryIndex = EngramMemoryIndex::new();
    let _: Option<String> = index.observe_fact("client", "renders_with", "euv");
    let _: Option<String> = index.observe_fact("vault_token", "is", &vault_secret);
    let _: Option<String> = index.observe_entry(
        "note-clean",
        "architecture",
        "本地稀疏记忆索引支持离线知识打包与脱敏导出",
    );
    let _: Option<String> = index.observe_entry(
        "note-secret",
        "ops",
        &format!(
            "Deploy {home_path} to {lan_ip} by {email_addr} using {provider_tok} and {github_tok} with {vault_secret} and -----BEGIN RSA PRIVATE KEY-----"
        ),
    );
    let known_secrets: Vec<String> = vec![vault_secret.clone()];
    let redactor: PrivacyRedactor = PrivacyRedactor::from_known_secrets(&known_secrets);
    let jsonl: String = redactor
        .export_redacted_engram_pack(&index, EngramExchangeFormat::Jsonl)
        .unwrap();
    let tsv: String = redactor
        .export_redacted_engram_pack(&index, EngramExchangeFormat::Tsv)
        .unwrap();
    let forbidden: [&str; 7] = [
        vault_secret.as_str(),
        provider_tok,
        github_tok,
        email_addr,
        "/Users/alice",
        lan_ip,
        "BEGIN RSA PRIVATE KEY",
    ];
    for &(label, raw) in &[("jsonl", jsonl.as_str()), ("tsv", tsv.as_str())] {
        for secret in forbidden.iter() {
            assert!(
                !raw.contains(secret),
                "{label} engram pack leaked sensitive value: {secret}"
            );
        }
        assert!(raw.contains(REDACTED_SECRET_MARKER));
        assert!(raw.contains(REDACTED_TOKEN_MARKER));
        assert!(raw.contains(REDACTED_EMAIL_MARKER));
        assert!(raw.contains(REDACTED_IP_MARKER));
        assert!(raw.contains("~/code/euv-agent"));
        assert!(raw.contains("renders_with"));
        assert!(raw.contains("本地稀疏记忆索引"));
    }
    let imported_jsonl: EngramMemoryIndex =
        PrivacyRedactor::import_engram_pack(&jsonl, EngramExchangeFormat::Jsonl);
    assert!(!imported_jsonl.is_empty());
    let grounded_jsonl: GroundedPreCheckResult =
        imported_jsonl.ask_grounded("client renders_with ?");
    assert_eq!(grounded_jsonl.get_verdict(), GroundedVerdictKind::Grounded);
    assert_eq!(grounded_jsonl.get_answer(), "euv");
    let recalled_zh: Vec<EngramRecallHit> = imported_jsonl.recall_text("稀疏记忆索引 脱敏导出", 3);
    assert!(!recalled_zh.is_empty());
    assert!(
        recalled_zh
            .iter()
            .any(|hit: &EngramRecallHit| hit.get_text().contains("脱敏导出"))
    );
    let imported_tsv: EngramMemoryIndex =
        PrivacyRedactor::import_engram_pack(&tsv, EngramExchangeFormat::Tsv);
    assert!(!imported_tsv.is_empty());
    let grounded_tsv: GroundedPreCheckResult = imported_tsv.ask_grounded("client renders_with ?");
    assert_eq!(grounded_tsv.get_verdict(), GroundedVerdictKind::Grounded);
    assert_eq!(grounded_tsv.get_answer(), "euv");
    let reexported_jsonl: String = imported_jsonl
        .export_exchange_string(EngramExchangeFormat::Jsonl)
        .unwrap();
    for secret in forbidden.iter() {
        assert!(!reexported_jsonl.contains(secret));
    }
    let empty_import: EngramMemoryIndex =
        PrivacyRedactor::import_engram_pack("", EngramExchangeFormat::Jsonl);
    assert!(empty_import.is_empty());
}
