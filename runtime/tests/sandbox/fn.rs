use super::*;

#[test]
fn sandbox_mode_and_network_parsing_and_matching() {
    assert_eq!(SandboxMode::parse("read_only"), Some(SandboxMode::ReadOnly));
    assert_eq!(SandboxMode::parse("readonly"), Some(SandboxMode::ReadOnly));
    assert_eq!(
        SandboxMode::parse("workspace-write"),
        Some(SandboxMode::WorkspaceWrite)
    );
    assert_eq!(
        SandboxMode::parse("restricted"),
        Some(SandboxMode::Restricted)
    );
    assert_eq!(
        SandboxMode::parse("full_access"),
        Some(SandboxMode::FullAccess)
    );
    assert_eq!(SandboxMode::parse("disabled"), Some(SandboxMode::Disabled));
    assert_eq!(SandboxMode::parse("unknown"), None);
    assert_eq!(SandboxMode::default(), SandboxMode::WorkspaceWrite);
    assert_eq!(SandboxMode::WorkspaceWrite.as_str(), "workspace_write");
    assert_eq!(SandboxMode::ReadOnly.as_str(), "read_only");
    assert_eq!(SandboxMode::Restricted.as_str(), "restricted");
    assert_eq!(SandboxMode::FullAccess.as_str(), "full_access");
    assert_eq!(SandboxMode::Disabled.as_str(), "disabled");
    assert_eq!(SandboxAccessKind::Read.as_str(), "read");
    assert_eq!(SandboxAccessKind::Write.as_str(), "write");
    assert_eq!(SandboxAccessKind::Execute.as_str(), "execute");
    assert_eq!(SandboxVerdict::Allow.as_str(), "allow");
    assert_eq!(SandboxVerdict::Deny.as_str(), "deny");
    assert!(SandboxVerdict::Allow.is_allowed());
    assert!(!SandboxVerdict::Deny.is_allowed());
    let deny_all: SandboxNetworkPolicy = SandboxNetworkPolicy::DenyAll;
    assert_eq!(deny_all.as_label(), "deny_all");
    assert!(!deny_all.allows_host("localhost"));
    let loopback: SandboxNetworkPolicy = SandboxNetworkPolicy::LoopbackOnly;
    assert_eq!(loopback.as_label(), "loopback_only");
    assert!(loopback.allows_host("localhost"));
    assert!(loopback.allows_host("127.0.0.1"));
    assert!(loopback.allows_host("::1"));
    assert!(loopback.allows_host("[::1]"));
    assert!(!loopback.allows_host("example.com"));
    let hosts: SandboxNetworkPolicy = SandboxNetworkPolicy::AllowHosts(vec![
        "api.example.com".to_string(),
        "*.trusted.io".to_string(),
    ]);
    assert_eq!(hosts.as_label(), "allow_hosts");
    assert!(hosts.allows_host("API.EXAMPLE.COM"));
    assert!(hosts.allows_host("sub.trusted.io"));
    assert!(hosts.allows_host("a.b.trusted.io"));
    assert!(!hosts.allows_host("trusted.io"));
    assert!(!hosts.allows_host("evil-trusted.io"));
    assert!(!hosts.allows_host(""));
    let allow_all: SandboxNetworkPolicy = SandboxNetworkPolicy::AllowAll;
    assert_eq!(allow_all.as_label(), "allow_all");
    assert!(allow_all.allows_host("anything.example"));
    assert!(!allow_all.allows_host(""));
}

#[test]
fn sandbox_blocks_traversal_prefix_confusion_null_bytes_and_sensitive_paths() {
    let base: PathBuf = make_temp_dir("sandbox-paths");
    let ws: PathBuf = base.join("ws");
    let ws_evil: PathBuf = base.join("ws-evil");
    fs::create_dir_all(ws.join("src")).unwrap();
    fs::create_dir_all(ws.join(".ssh")).unwrap();
    fs::create_dir_all(&ws_evil).unwrap();
    fs::write(ws.join("src/main.rs"), "fn main() {}").unwrap();
    fs::write(ws.join(".env"), "API_KEY=secret").unwrap();
    fs::write(ws.join(".env.production"), "TOKEN=secret").unwrap();
    fs::write(ws.join("server.pem"), "PRIVATE").unwrap();
    fs::write(ws.join(".ssh/id_ed25519"), "KEY").unwrap();
    fs::write(ws_evil.join("leak.txt"), "nope").unwrap();
    let policy: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    let engine: SandboxEngine = SandboxEngine::new(policy);
    let ok_read: SandboxDecision =
        engine.check_path(Path::new("src/main.rs"), SandboxAccessKind::Read);
    assert!(ok_read.is_allowed(), "expected allow: {ok_read:?}");
    let ok_new: SandboxDecision = engine.check_path(
        Path::new("src/nested/new_file.rs"),
        SandboxAccessKind::Write,
    );
    assert!(
        ok_new.is_allowed(),
        "expected allow for nonexistent leaf: {ok_new:?}"
    );
    assert!(ok_new.try_get_resolved_path().is_some());
    let trav: SandboxDecision =
        engine.check_path(Path::new("../ws-evil/leak.txt"), SandboxAccessKind::Read);
    assert!(!trav.is_allowed());
    assert_eq!(trav.get_rule(), "outside_workspace");
    let prefix: SandboxDecision =
        engine.check_path(&ws_evil.join("leak.txt"), SandboxAccessKind::Read);
    assert!(!prefix.is_allowed());
    assert_eq!(prefix.get_rule(), "outside_workspace");
    let nul: SandboxDecision =
        engine.check_path(Path::new("src/main.rs\0.txt"), SandboxAccessKind::Read);
    assert!(!nul.is_allowed());
    assert_eq!(nul.get_rule(), "null_byte");
    let env_file: SandboxDecision = engine.check_path(Path::new(".env"), SandboxAccessKind::Read);
    assert!(!env_file.is_allowed());
    assert_eq!(env_file.get_rule(), "sensitive_path");
    let env_prod: SandboxDecision =
        engine.check_path(Path::new(".env.production"), SandboxAccessKind::Read);
    assert!(!env_prod.is_allowed());
    let pem: SandboxDecision = engine.check_path(Path::new("server.pem"), SandboxAccessKind::Read);
    assert!(!pem.is_allowed());
    let ssh: SandboxDecision =
        engine.check_path(Path::new(".ssh/id_ed25519"), SandboxAccessKind::Read);
    assert!(!ssh.is_allowed());
    let shadow: SandboxDecision =
        engine.check_path(Path::new("/etc/shadow"), SandboxAccessKind::Read);
    assert!(!shadow.is_allowed());
    let ro_engine: SandboxEngine = SandboxEngine::new(SandboxPolicy::read_only(ws.clone()));
    let ro_write: SandboxDecision =
        ro_engine.check_path(Path::new("src/out.txt"), SandboxAccessKind::Write);
    assert!(!ro_write.is_allowed());
    assert_eq!(ro_write.get_rule(), "read_only_mode");
    assert!(
        ro_engine
            .check_path(Path::new("src/main.rs"), SandboxAccessKind::Read)
            .is_allowed()
    );
    let mut custom_policy: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    custom_policy
        .get_mut_allowed_read_paths()
        .push(ws_evil.clone());
    let blocked_sub: PathBuf = ws.join("blocked");
    fs::create_dir_all(&blocked_sub).unwrap();
    custom_policy
        .get_mut_denied_paths()
        .push(blocked_sub.clone());
    engine.set_policy(custom_policy);
    assert!(
        engine
            .check_path(&ws_evil.join("leak.txt"), SandboxAccessKind::Read)
            .is_allowed()
    );
    assert!(
        !engine
            .check_path(&ws_evil.join("leak.txt"), SandboxAccessKind::Write)
            .is_allowed()
    );
    assert!(
        !engine
            .check_path(&blocked_sub.join("a.txt"), SandboxAccessKind::Read)
            .is_allowed()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[cfg(unix)]
#[test]
fn sandbox_blocks_symlink_escape_dangling_symlink_and_symlink_loop() {
    let base: PathBuf = make_temp_dir("sandbox-symlink");
    let ws: PathBuf = base.join("ws");
    let outside: PathBuf = base.join("outside");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("secret.txt"), "top-secret").unwrap();
    symlink(&outside, ws.join("escape_dir")).unwrap();
    symlink(outside.join("secret.txt"), ws.join("escape_file")).unwrap();
    symlink(outside.join("future.txt"), ws.join("dangling_escape")).unwrap();
    symlink(Path::new(".."), ws.join("rel_parent")).unwrap();
    symlink(ws.join("loop_b"), ws.join("loop_a")).unwrap();
    symlink(ws.join("loop_a"), ws.join("loop_b")).unwrap();
    let engine: SandboxEngine = SandboxEngine::new(SandboxPolicy::workspace_write(ws.clone()));
    assert!(
        !engine
            .check_path(Path::new("escape_dir/secret.txt"), SandboxAccessKind::Read)
            .is_allowed()
    );
    assert!(
        !engine
            .check_path(
                Path::new("escape_dir/new_dir/file.txt"),
                SandboxAccessKind::Write
            )
            .is_allowed()
    );
    assert!(
        !engine
            .check_path(Path::new("escape_file"), SandboxAccessKind::Read)
            .is_allowed()
    );
    assert!(
        !engine
            .check_path(Path::new("dangling_escape"), SandboxAccessKind::Write)
            .is_allowed()
    );
    assert!(
        !engine
            .check_path(
                Path::new("rel_parent/outside/secret.txt"),
                SandboxAccessKind::Read
            )
            .is_allowed()
    );
    assert!(
        !engine
            .check_path(Path::new("loop_a"), SandboxAccessKind::Read)
            .is_allowed()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn sandbox_scrubs_secrets_and_enforces_env_allowlist() {
    let ws: PathBuf = make_temp_dir("sandbox-env");
    let mut policy: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    policy
        .get_mut_allowed_env_vars()
        .push("APP_MODE".to_string());
    policy
        .get_mut_allowed_env_vars()
        .push("MY_API_KEY".to_string());
    let mut host_env: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = host_env.insert("PATH".to_string(), "/usr/bin:/bin".to_string());
    let _: Option<String> = host_env.insert("APP_MODE".to_string(), "prod".to_string());
    let _: Option<String> = host_env.insert("UNLISTED_VAR".to_string(), "drop-me".to_string());
    let _: Option<String> = host_env.insert("MY_API_KEY".to_string(), "sk-123".to_string());
    let _: Option<String> = host_env.insert("AWS_SECRET".to_string(), "xyz".to_string());
    let _: Option<String> = host_env.insert("GITHUB_TOKEN".to_string(), "ghp".to_string());
    let _: Option<String> = host_env.insert("DB_PASSWORD".to_string(), "pw".to_string());
    let _: Option<String> = host_env.insert("GCP_CREDENTIAL".to_string(), "cred".to_string());
    let mut overrides: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = overrides.insert("CUSTOM_SAFE".to_string(), "1".to_string());
    let _: Option<String> = overrides.insert("OVERRIDE_TOKEN".to_string(), "nope".to_string());
    let (clean, scrubbed): (BTreeMap<String, String>, Vec<String>) =
        SandboxEngine::sanitize_env_from(&policy, &host_env, &overrides);
    assert_eq!(clean.get("PATH").map(String::as_str), Some("/usr/bin:/bin"));
    assert_eq!(clean.get("APP_MODE").map(String::as_str), Some("prod"));
    assert_eq!(clean.get("CUSTOM_SAFE").map(String::as_str), Some("1"));
    assert!(!clean.contains_key("UNLISTED_VAR"));
    assert!(!clean.contains_key("MY_API_KEY"));
    assert!(!clean.contains_key("AWS_SECRET"));
    assert!(!clean.contains_key("GITHUB_TOKEN"));
    assert!(!clean.contains_key("DB_PASSWORD"));
    assert!(!clean.contains_key("GCP_CREDENTIAL"));
    assert!(!clean.contains_key("OVERRIDE_TOKEN"));
    assert!(scrubbed.iter().any(|k: &String| k == "MY_API_KEY"));
    assert!(scrubbed.iter().any(|k: &String| k == "OVERRIDE_TOKEN"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn sandbox_command_guards_modes_and_overrides() {
    let ws: PathBuf = make_temp_dir("sandbox-cmd");
    let engine: SandboxEngine = SandboxEngine::new(SandboxPolicy::workspace_write(ws.clone()));
    let empty: SandboxDecision =
        engine.evaluate_command(&SandboxCommandRequest::program(String::new(), Vec::new()));
    assert!(!empty.is_allowed());
    assert_eq!(empty.get_rule(), "empty_command");
    let sudo_req: SandboxCommandRequest =
        SandboxCommandRequest::program("sudo".to_string(), vec!["ls".to_string()]);
    assert_eq!(
        engine.evaluate_command(&sudo_req).get_rule(),
        "command_denied"
    );
    let semi_cmd: SandboxCommandRequest = SandboxCommandRequest::shell("echo ok; id".to_string());
    assert!(engine.evaluate_command(&semi_cmd).is_allowed());
    let subst_cmd: SandboxCommandRequest =
        SandboxCommandRequest::shell("echo $(whoami)".to_string());
    assert!(engine.evaluate_command(&subst_cmd).is_allowed());
    let ro_shell_eng: SandboxEngine = SandboxEngine::new(SandboxPolicy::read_only(ws.clone()));
    let inj_bt: SandboxCommandRequest = SandboxCommandRequest::shell("echo `id`".to_string());
    assert_eq!(
        ro_shell_eng.evaluate_command(&inj_bt).get_rule(),
        "shell_injection"
    );
    let danger: SandboxCommandRequest = SandboxCommandRequest::shell("rm -rf /".to_string());
    assert!(!engine.evaluate_command(&danger).is_allowed());
    let pipe_sh: SandboxCommandRequest = SandboxCommandRequest::shell("echo hi | sh".to_string());
    assert!(!engine.evaluate_command(&pipe_sh).is_allowed());
    let mut deny_net_policy: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    let _: &mut SandboxPolicy = deny_net_policy.set_network(SandboxNetworkPolicy::DenyAll);
    engine.set_policy(deny_net_policy);
    let net_denied: SandboxCommandRequest =
        SandboxCommandRequest::program("curl".to_string(), vec!["https://example.com".to_string()]);
    assert_eq!(
        engine.evaluate_command(&net_denied).get_rule(),
        "network_denied"
    );
    let mut host_policy: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    let _: &mut SandboxPolicy = host_policy.set_network(SandboxNetworkPolicy::AllowHosts(vec![
        "api.example.com".to_string(),
    ]));
    engine.set_policy(host_policy);
    let net_bad: SandboxCommandRequest = SandboxCommandRequest::program(
        "curl".to_string(),
        vec!["https://evil.example.org/x".to_string()],
    );
    assert_eq!(
        engine.evaluate_command(&net_bad).get_rule(),
        "host_not_allowed"
    );
    let net_ok: SandboxCommandRequest = SandboxCommandRequest::program(
        "curl".to_string(),
        vec!["https://api.example.com/v1".to_string()],
    );
    let net_ok_dec: SandboxDecision = engine.evaluate_command(&net_ok);
    assert!(net_ok_dec.is_allowed(), "expected allow: {net_ok_dec:?}");
    let restricted_empty: SandboxEngine =
        SandboxEngine::new(SandboxPolicy::restricted(ws.clone(), Vec::new()));
    assert!(
        !restricted_empty
            .evaluate_command(&SandboxCommandRequest::program(
                "echo".to_string(),
                vec!["hi".to_string()]
            ))
            .is_allowed()
    );
    let restricted: SandboxEngine = SandboxEngine::new(SandboxPolicy::restricted(
        ws.clone(),
        vec!["echo".to_string()],
    ));
    assert!(
        restricted
            .evaluate_command(&SandboxCommandRequest::program(
                "echo".to_string(),
                vec!["hi".to_string()]
            ))
            .is_allowed()
    );
    assert!(
        !restricted
            .evaluate_command(&SandboxCommandRequest::program(
                "cat".to_string(),
                vec!["a".to_string()]
            ))
            .is_allowed()
    );
    assert!(
        !restricted
            .evaluate_command(&SandboxCommandRequest::shell("echo hi".to_string()))
            .is_allowed()
    );
    let mut unconfirmed_full: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    let _: &mut SandboxPolicy = unconfirmed_full.set_mode(SandboxMode::FullAccess);
    let full_engine: SandboxEngine = SandboxEngine::new(unconfirmed_full);
    assert_eq!(
        full_engine
            .evaluate_command(&SandboxCommandRequest::program(
                "echo".to_string(),
                Vec::new()
            ))
            .get_rule(),
        "override_required"
    );
    let mut unconfirmed_disabled: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    let _: &mut SandboxPolicy = unconfirmed_disabled.set_mode(SandboxMode::Disabled);
    full_engine.set_policy(unconfirmed_disabled);
    assert_eq!(
        full_engine
            .evaluate_command(&SandboxCommandRequest::program(
                "echo".to_string(),
                Vec::new()
            ))
            .get_rule(),
        "override_required"
    );
    let disabled_ok: SandboxEngine =
        SandboxEngine::new(SandboxPolicy::disabled_with_override(ws.clone()));
    assert!(
        disabled_ok
            .evaluate_command(&SandboxCommandRequest::program(
                "echo".to_string(),
                vec!["ok".to_string()]
            ))
            .is_allowed()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn sandbox_capability_probe_seatbelt_escaping_and_backend_plans() {
    let ws: PathBuf = make_temp_dir("sandbox-plan");
    let escaped: String =
        SandboxEngine::escape_sbpl_string("a\"b\\c\nd\re\tf").expect("escape succeeds");
    assert!(!escaped.contains('\n'));
    assert!(!escaped.contains('\r'));
    assert!(!escaped.contains('\t'));
    assert!(escaped.contains("\\\""));
    assert!(escaped.contains("\\\\"));
    assert!(SandboxEngine::escape_sbpl_string("bad\0path").is_err());
    let mut policy: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    policy.get_mut_denied_paths().push(ws.join("quoted\"dir"));
    let profile: String = SandboxEngine::generate_seatbelt_profile(&policy, &ws).unwrap();
    assert!(profile.starts_with("(version 1)"));
    assert!(profile.contains("(deny default)"));
    assert!(profile.contains("(allow network*)"));
    assert!(profile.contains("quoted\\\"dir"));
    assert!(profile.contains("\\.env"));
    let mut deny_net_pol: SandboxPolicy = policy.clone();
    let _: &mut SandboxPolicy = deny_net_pol.set_network(SandboxNetworkPolicy::DenyAll);
    let deny_profile: String =
        SandboxEngine::generate_seatbelt_profile(&deny_net_pol, &ws).unwrap();
    assert!(deny_profile.contains("(deny network*)"));
    let mut lo_policy: SandboxPolicy = policy.clone();
    let _: &mut SandboxPolicy = lo_policy.set_network(SandboxNetworkPolicy::LoopbackOnly);
    let lo_profile: String = SandboxEngine::generate_seatbelt_profile(&lo_policy, &ws).unwrap();
    assert!(lo_profile.contains("localhost:*"));
    let mac_caps: SandboxCapabilities =
        SandboxCapabilities::from_probe_flags("macos".to_string(), true, None, None, None);
    assert_eq!(mac_caps.get_backend(), SandboxBackend::MacosSeatbelt);
    assert_eq!(
        mac_caps.get_isolation_level(),
        SandboxIsolationLevel::OsProfile
    );
    assert!(mac_caps.get_isolation_level().is_os_enforced());
    let bwrap_caps: SandboxCapabilities = SandboxCapabilities::from_probe_flags(
        "linux".to_string(),
        false,
        Some(PathBuf::from("/usr/bin/bwrap")),
        Some(PathBuf::from("/usr/bin/unshare")),
        Some(PathBuf::from("/usr/bin/prlimit")),
    );
    assert_eq!(bwrap_caps.get_backend(), SandboxBackend::LinuxBubblewrap);
    assert_eq!(
        bwrap_caps.get_isolation_level(),
        SandboxIsolationLevel::OsKernelContainer
    );
    let req: SandboxCommandRequest = SandboxCommandRequest::program(
        "/bin/echo".to_string(),
        vec!["--flag".to_string(), "hi".to_string()],
    );
    let bwrap_plan: SandboxCommandPlan = SandboxEngine::plan_command_for_backend(
        &deny_net_pol,
        &bwrap_caps,
        SandboxBackend::LinuxBubblewrap,
        &req,
    )
    .unwrap();
    assert_eq!(bwrap_plan.get_launch_program(), "/usr/bin/bwrap");
    assert!(
        bwrap_plan
            .get_launch_args()
            .iter()
            .any(|a: &String| a == "--unshare-pid")
    );
    assert!(
        bwrap_plan
            .get_launch_args()
            .iter()
            .any(|a: &String| a == "--unshare-net")
    );
    assert!(
        bwrap_plan
            .get_launch_args()
            .iter()
            .any(|a: &String| a == "--die-with-parent")
    );
    assert!(
        bwrap_plan
            .get_launch_args()
            .iter()
            .any(|a: &String| a == "--")
    );
    let unshare_caps: SandboxCapabilities = SandboxCapabilities::from_probe_flags(
        "linux".to_string(),
        false,
        None,
        Some(PathBuf::from("/usr/bin/unshare")),
        Some(PathBuf::from("/usr/bin/prlimit")),
    );
    assert_eq!(
        unshare_caps.get_backend(),
        SandboxBackend::LinuxUnsharePrlimit
    );
    assert_eq!(
        unshare_caps.get_isolation_level(),
        SandboxIsolationLevel::ProcessRlimit
    );
    let mut unshare_pol: SandboxPolicy = policy.clone();
    let _: &mut SandboxPolicy = unshare_pol.set_require_os_isolation(false);
    let unshare_plan: SandboxCommandPlan = SandboxEngine::plan_command_for_backend(
        &unshare_pol,
        &unshare_caps,
        SandboxBackend::LinuxUnsharePrlimit,
        &req,
    )
    .unwrap();
    assert_eq!(unshare_plan.get_launch_program(), "/usr/bin/unshare");
    let win_caps: SandboxCapabilities =
        SandboxCapabilities::from_probe_flags("windows".to_string(), false, None, None, None);
    assert_eq!(win_caps.get_backend(), SandboxBackend::WindowsRestricted);
    assert_eq!(
        win_caps.get_isolation_level(),
        SandboxIsolationLevel::PolicyOnly
    );
    let android_caps: SandboxCapabilities =
        SandboxCapabilities::from_probe_flags("android".to_string(), false, None, None, None);
    assert_eq!(android_caps.get_backend(), SandboxBackend::AppContainer);
    assert!(!android_caps.get_supports_local_exec());
    let android_err: SandboxDecision = SandboxEngine::plan_command_for_backend(
        &policy,
        &android_caps,
        SandboxBackend::AppContainer,
        &req,
    )
    .unwrap_err();
    assert_eq!(android_err.get_rule(), "exec_unsupported");
    let wasm_caps: SandboxCapabilities =
        SandboxCapabilities::from_probe_flags("wasm32".to_string(), false, None, None, None);
    assert_eq!(wasm_caps.get_backend(), SandboxBackend::WasmPolicyOnly);
    assert!(!wasm_caps.get_supports_local_exec());
    let mut strict_policy: SandboxPolicy = policy.clone();
    let _: &mut SandboxPolicy = strict_policy.set_require_os_isolation(true);
    let linux_fallback: SandboxCapabilities =
        SandboxCapabilities::from_probe_flags("linux".to_string(), false, None, None, None);
    let strict_err: SandboxDecision = SandboxEngine::plan_command_for_backend(
        &strict_policy,
        &linux_fallback,
        SandboxBackend::PolicyOnly,
        &req,
    )
    .unwrap_err();
    assert_eq!(strict_err.get_rule(), "os_isolation_required");
    let live_caps: SandboxCapabilities = SandboxCapabilities::probe();
    assert!(!live_caps.get_platform().is_empty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn sandbox_utf8_truncation_and_audit_ring_buffer() {
    let sample: &[u8] = "a\u{00e9}\u{20ac}\u{1f600}".as_bytes();
    assert_eq!(
        SandboxEngine::truncate_utf8_bytes(sample, 0, true),
        (String::new(), true)
    );
    assert_eq!(
        SandboxEngine::truncate_utf8_bytes(sample, 2, true),
        ("a".to_string(), true)
    );
    assert_eq!(
        SandboxEngine::truncate_utf8_bytes(sample, 3, true),
        ("a\u{00e9}".to_string(), true)
    );
    assert_eq!(
        SandboxEngine::truncate_utf8_bytes(sample, 5, true),
        ("a\u{00e9}".to_string(), true)
    );
    assert_eq!(
        SandboxEngine::truncate_utf8_bytes(sample, 6, true),
        ("a\u{00e9}\u{20ac}".to_string(), true)
    );
    assert_eq!(
        SandboxEngine::truncate_utf8_bytes(sample, 9, true),
        ("a\u{00e9}\u{20ac}".to_string(), true)
    );
    assert_eq!(
        SandboxEngine::truncate_utf8_bytes(sample, 10, false),
        ("a\u{00e9}\u{20ac}\u{1f600}".to_string(), false)
    );
    let ws: PathBuf = make_temp_dir("sandbox-audit");
    let mut policy: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    let _: &mut SandboxPolicy = policy.set_audit_capacity(3);
    let engine: SandboxEngine = SandboxEngine::new(policy);
    for idx in 0..5usize {
        let target: PathBuf = PathBuf::from(format!("file_{idx}.txt"));
        let _: SandboxDecision = engine.check_path(&target, SandboxAccessKind::Read);
    }
    let _: SandboxDecision = engine.check_path(Path::new("/etc/shadow"), SandboxAccessKind::Read);
    let status: SandboxStatusSnapshot = engine.status(10);
    assert_eq!(status.get_total_allowed(), 5);
    assert_eq!(status.get_total_denied(), 1);
    assert_eq!(status.get_recent_audit().len(), 3);
    assert_eq!(status.get_recent_audit()[0].get_seq(), 4);
    assert_eq!(status.get_recent_audit()[2].get_seq(), 6);
    assert!(engine.format_status_summary().contains("workspace_write"));
    engine.clear_audit();
    assert!(engine.recent_audit(10).is_empty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn sandbox_real_execution_timeout_and_output_truncation() {
    let ws: PathBuf = make_temp_dir("sandbox-exec");
    fs::write(ws.join("hello.txt"), "sandbox-hello\n").unwrap();
    fs::write(ws.join(".env"), "TOP_SECRET=1\n").unwrap();
    let mut policy: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let _: &mut SandboxPolicy = policy.set_require_os_isolation(false);
    }
    let _: &mut SandboxResourceLimits = policy.get_mut_limits().set_max_stdout_bytes(32);
    let _: &mut SandboxResourceLimits = policy.get_mut_limits().set_timeout_ms(5_000);
    let engine: SandboxEngine = SandboxEngine::new(policy);
    #[cfg(target_os = "macos")]
    {
        if Path::new("/usr/bin/sandbox-exec").is_file() {
            assert_eq!(
                engine.capabilities().get_backend(),
                SandboxBackend::MacosSeatbelt
            );
            assert_eq!(
                engine.capabilities().get_isolation_level(),
                SandboxIsolationLevel::OsProfile
            );
        }
    }
    if cfg!(unix) {
        let echo_req: SandboxCommandRequest = SandboxCommandRequest::program(
            "/bin/echo".to_string(),
            vec!["hello-sandbox".to_string()],
        );
        let out: SandboxCommandOutput = engine.execute_blocking(&echo_req).expect("echo runs");
        assert_eq!(out.get_exit_code(), 0);
        assert_eq!(out.get_stdout().trim(), "hello-sandbox");
        assert!(!out.get_stdout_truncated());
        assert!(!out.get_timed_out());
        let big_arg: String = "x".repeat(200);
        let trunc_req: SandboxCommandRequest =
            SandboxCommandRequest::program("/bin/echo".to_string(), vec![big_arg]);
        let trunc_out: SandboxCommandOutput =
            engine.execute_blocking(&trunc_req).expect("trunc runs");
        assert!(trunc_out.get_stdout_truncated());
        assert_eq!(trunc_out.get_stdout().len(), 32);
        let mut slow_req: SandboxCommandRequest =
            SandboxCommandRequest::program("/bin/sleep".to_string(), vec!["5".to_string()]);
        let _: &mut SandboxCommandRequest = slow_req.set_timeout_override_ms(Some(120));
        let slow_out: SandboxCommandOutput =
            engine.execute_blocking(&slow_req).expect("timeout runs");
        assert!(slow_out.get_timed_out());
        assert_eq!(slow_out.get_exit_code(), SHELL_COMMAND_TIMEOUT_EXIT_CODE);
        let mut cancel_req: SandboxCommandRequest =
            SandboxCommandRequest::program("/bin/sleep".to_string(), vec!["5".to_string()]);
        let _: &mut SandboxCommandRequest = cancel_req.set_timeout_override_ms(Some(5_000));
        let flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let flag_bg: Arc<AtomicBool> = Arc::clone(&flag);
        let killer: JoinHandle<()> = spawn(move || {
            sleep(Duration::from_millis(80));
            flag_bg.store(true, Ordering::SeqCst);
        });
        let cancel_out: SandboxCommandOutput = engine
            .execute_blocking_cancellable(&cancel_req, &flag)
            .expect("cancel runs");
        let _: Result<(), Box<dyn Any + Send>> = killer.join();
        assert!(cancel_out.get_cancelled());
        let rt: Runtime = Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let async_out: SandboxCommandOutput = rt
            .block_on(engine.execute_async(
                SandboxCommandRequest::program(
                    "/bin/echo".to_string(),
                    vec!["async-ok".to_string()],
                ),
                None,
            ))
            .expect("async echo runs");
        assert_eq!(async_out.get_stdout().trim(), "async-ok");
        #[cfg(target_os = "macos")]
        {
            if Path::new("/usr/bin/sandbox-exec").is_file() {
                let canon_ws: PathBuf = fs::canonicalize(&ws).unwrap();
                let profile: String =
                    SandboxEngine::generate_seatbelt_profile(&engine.policy(), &canon_ws).unwrap();
                let env_res: Output = Command::new("/usr/bin/sandbox-exec")
                    .arg("-p")
                    .arg(&profile)
                    .arg("--")
                    .arg("/bin/cat")
                    .arg(canon_ws.join(".env"))
                    .output()
                    .unwrap();
                assert!(!env_res.status.success());
                let outside_file: PathBuf =
                    env::temp_dir().join(format!("euv-sandbox-should-fail-{}.txt", process::id()));
                let _: Result<(), io::Error> = fs::remove_file(&outside_file);
                let write_res: Output = Command::new("/usr/bin/sandbox-exec")
                    .arg("-p")
                    .arg(&profile)
                    .arg("--")
                    .arg("/usr/bin/touch")
                    .arg(&outside_file)
                    .output()
                    .unwrap();
                assert!(!write_res.status.success());
                assert!(!outside_file.exists());
            }
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}

#[test]
fn sandbox_additional_backends_modes_and_edge_cases() {
    let base: PathBuf = make_temp_dir("sandbox-extra");
    let ws: PathBuf = base.join("ws");
    let extra_r: PathBuf = base.join("extra-r");
    let extra_w: PathBuf = base.join("extra-w");
    fs::create_dir_all(ws.join("secret-dir")).unwrap();
    fs::create_dir_all(&extra_r).unwrap();
    fs::create_dir_all(&extra_w).unwrap();
    fs::write(ws.join("secret-file.txt"), "x").unwrap();
    let esc_ctrl: String = SandboxEngine::escape_sbpl_string("a\x01b").unwrap();
    assert_eq!(esc_ctrl, "a\\x01b");
    let mut policy: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    policy.get_mut_allowed_read_paths().push(extra_r.clone());
    policy.get_mut_allowed_write_paths().push(extra_w.clone());
    policy.get_mut_denied_paths().push(ws.join("secret-dir"));
    policy
        .get_mut_denied_paths()
        .push(ws.join("secret-file.txt"));
    let _: &mut SandboxPolicy = policy.set_network(SandboxNetworkPolicy::AllowAll);
    let all_caps: SandboxCapabilities = SandboxCapabilities::from_probe_flags(
        "linux".to_string(),
        false,
        Some(PathBuf::from("/usr/bin/bwrap")),
        Some(PathBuf::from("/usr/bin/unshare")),
        Some(PathBuf::from("/usr/bin/prlimit")),
    );
    assert!(all_caps.try_get_backend_binary().is_some());
    let req: SandboxCommandRequest =
        SandboxCommandRequest::program("/bin/echo".to_string(), vec!["ok".to_string()]);
    let bwrap_plan: SandboxCommandPlan = SandboxEngine::plan_command_for_backend(
        &policy,
        &all_caps,
        SandboxBackend::LinuxBubblewrap,
        &req,
    )
    .unwrap();
    assert!(
        !bwrap_plan
            .get_launch_args()
            .iter()
            .any(|a: &String| a == "--unshare-net")
    );
    assert!(
        bwrap_plan
            .get_launch_args()
            .iter()
            .any(|a: &String| a == "--tmpfs")
    );
    assert!(
        bwrap_plan
            .get_launch_args()
            .iter()
            .any(|a: &String| a == "/dev/null")
    );
    assert!(
        bwrap_plan
            .get_launch_args()
            .iter()
            .any(|a: &String| a == "/usr/bin/prlimit")
    );
    let ro_policy: SandboxPolicy = SandboxPolicy::read_only(ws.clone());
    let ro_bwrap: SandboxCommandPlan = SandboxEngine::plan_command_for_backend(
        &ro_policy,
        &all_caps,
        SandboxBackend::LinuxBubblewrap,
        &req,
    )
    .unwrap();
    assert!(
        ro_bwrap
            .get_launch_args()
            .iter()
            .any(|a: &String| a == "--ro-bind")
    );
    let prlimit_caps: SandboxCapabilities = SandboxCapabilities::from_probe_flags(
        "linux".to_string(),
        false,
        None,
        None,
        Some(PathBuf::from("/usr/bin/prlimit")),
    );
    assert_eq!(prlimit_caps.get_backend(), SandboxBackend::LinuxPrlimit);
    let mut ro_relaxed: SandboxPolicy = ro_policy.clone();
    let _: &mut SandboxPolicy = ro_relaxed.set_require_os_isolation(false);
    let pr_plan: SandboxCommandPlan = SandboxEngine::plan_command_for_backend(
        &ro_relaxed,
        &prlimit_caps,
        SandboxBackend::LinuxPrlimit,
        &req,
    )
    .unwrap();
    assert_eq!(pr_plan.get_launch_program(), "/usr/bin/prlimit");
    let mac_missing: SandboxCapabilities =
        SandboxCapabilities::from_probe_flags("macos".to_string(), false, None, None, None);
    assert_eq!(mac_missing.get_backend(), SandboxBackend::PolicyOnly);
    let mac_ok: SandboxCapabilities =
        SandboxCapabilities::from_probe_flags("macos".to_string(), true, None, None, None);
    let mac_plan: SandboxCommandPlan = SandboxEngine::plan_command_for_backend(
        &policy,
        &mac_ok,
        SandboxBackend::MacosSeatbelt,
        &req,
    )
    .unwrap();
    assert!(mac_plan.try_get_seatbelt_profile().is_some());
    assert_eq!(mac_plan.get_launch_program(), "/usr/bin/sandbox-exec");
    let win_caps: SandboxCapabilities =
        SandboxCapabilities::from_probe_flags("windows".to_string(), false, None, None, None);
    let win_shell: SandboxCommandRequest = SandboxCommandRequest::shell("echo hi".to_string());
    let win_plan: SandboxCommandPlan = SandboxEngine::plan_command_for_backend(
        &ro_relaxed,
        &win_caps,
        SandboxBackend::WindowsRestricted,
        &win_shell,
    )
    .unwrap();
    assert_eq!(win_plan.get_launch_program(), "cmd");
    let ios_caps: SandboxCapabilities =
        SandboxCapabilities::from_probe_flags("ios".to_string(), false, None, None, None);
    assert_eq!(ios_caps.get_backend(), SandboxBackend::AppContainer);
    let unsup_caps: SandboxCapabilities =
        SandboxCapabilities::from_probe_flags("plan9".to_string(), false, None, None, None);
    assert_eq!(unsup_caps.get_backend(), SandboxBackend::Unsupported);
    assert_eq!(
        unsup_caps.get_isolation_level(),
        SandboxIsolationLevel::None
    );
    assert!(
        SandboxEngine::plan_command_for_backend(
            &ro_policy,
            &unsup_caps,
            SandboxBackend::Unsupported,
            &req,
        )
        .is_err()
    );
    let full_pol: SandboxPolicy = SandboxPolicy::full_access_confirmed(ws.clone());
    let full_plan: SandboxCommandPlan = SandboxEngine::plan_command_for_backend(
        &full_pol,
        &mac_ok,
        SandboxBackend::MacosSeatbelt,
        &req,
    )
    .unwrap();
    assert_eq!(full_plan.get_isolation_level(), SandboxIsolationLevel::None);
    let engine: SandboxEngine = SandboxEngine::new(SandboxPolicy::workspace_write(ws.clone()));
    assert!(
        !engine
            .evaluate_command(&SandboxCommandRequest::shell(
                "echo hi > /tmp/escape.txt".to_string()
            ))
            .is_allowed()
    );
    assert!(
        engine
            .evaluate_command(&SandboxCommandRequest::shell(
                "echo hi > ok.txt".to_string()
            ))
            .is_allowed()
    );
    assert!(
        !engine
            .evaluate_command(&SandboxCommandRequest::shell("eval echo hi".to_string()))
            .is_allowed()
    );
    let ro_cmd_eng: SandboxEngine = SandboxEngine::new(SandboxPolicy::read_only(ws.clone()));
    assert!(
        !ro_cmd_eng
            .evaluate_command(&SandboxCommandRequest::program(
                "sh".to_string(),
                vec!["-c".to_string(), "echo `id`".to_string()],
            ))
            .is_allowed()
    );
    assert!(
        !engine
            .evaluate_command(&SandboxCommandRequest::program(
                "echo".to_string(),
                vec!["bad\0arg".to_string()],
            ))
            .is_allowed()
    );
    let mut bad_cwd_req: SandboxCommandRequest = req.clone();
    let _: &mut SandboxCommandRequest = bad_cwd_req.set_cwd(Some(extra_r.clone()));
    assert!(!engine.evaluate_command(&bad_cwd_req).is_allowed());
    let mut bad_rp: SandboxCommandRequest = req.clone();
    bad_rp.get_mut_read_paths().push(ws.join(".env"));
    assert!(!engine.evaluate_command(&bad_rp).is_allowed());
    let mut bad_wp: SandboxCommandRequest = req.clone();
    bad_wp.get_mut_write_paths().push(extra_w.clone());
    assert!(!engine.evaluate_command(&bad_wp).is_allowed());
    let ro_eng: SandboxEngine = SandboxEngine::new(ro_policy);
    assert!(
        !ro_eng
            .evaluate_command(&SandboxCommandRequest::program(
                "rm".to_string(),
                vec!["a".to_string()]
            ))
            .is_allowed()
    );
    assert!(
        !ro_eng
            .evaluate_command(&SandboxCommandRequest::shell("echo hi && pwd".to_string()))
            .is_allowed()
    );
    assert!(
        ro_eng
            .evaluate_command(&SandboxCommandRequest::program(
                "cat".to_string(),
                vec!["secret-file.txt".to_string()]
            ))
            .is_allowed()
    );
    let mut pat_pol: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    pat_pol
        .get_mut_denied_patterns()
        .push("forbidden-token".to_string());
    pat_pol.get_mut_allowed_commands().push("echo".to_string());
    let _: &mut SandboxPolicy = pat_pol.set_audit_capacity(0);
    let pat_eng: SandboxEngine = SandboxEngine::new(pat_pol);
    assert!(
        !pat_eng
            .evaluate_command(&SandboxCommandRequest::program(
                "echo".to_string(),
                vec!["FORBIDDEN-TOKEN".to_string()],
            ))
            .is_allowed()
    );
    assert!(
        !pat_eng
            .evaluate_command(&SandboxCommandRequest::program(
                "pwd".to_string(),
                Vec::new()
            ))
            .is_allowed()
    );
    assert!(pat_eng.recent_audit(5).is_empty());
    let mut host_env: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = host_env.insert("LD_PRELOAD".to_string(), "/evil.so".to_string());
    let _: Option<String> = host_env.insert("BAD=KEY".to_string(), "1".to_string());
    let (_, scrubbed): (BTreeMap<String, String>, Vec<String>) =
        SandboxEngine::sanitize_env_from(&SandboxPolicy::default(), &host_env, &BTreeMap::new());
    assert!(scrubbed.iter().any(|k: &String| k == "LD_PRELOAD"));
    assert!(scrubbed.iter().any(|k: &String| k == "BAD=KEY"));
    let (_, _): (BTreeMap<String, String>, Vec<String>) = engine.sanitize_env(&BTreeMap::new());
    let invalid_utf8: [u8; 2] = [0xFF, 0xFF];
    assert!(SandboxEngine::truncate_utf8_bytes(&invalid_utf8, 1, true).1);
    let backends: [SandboxBackend; 9] = [
        SandboxBackend::MacosSeatbelt,
        SandboxBackend::LinuxBubblewrap,
        SandboxBackend::LinuxUnsharePrlimit,
        SandboxBackend::LinuxPrlimit,
        SandboxBackend::WindowsRestricted,
        SandboxBackend::AppContainer,
        SandboxBackend::WasmPolicyOnly,
        SandboxBackend::PolicyOnly,
        SandboxBackend::Unsupported,
    ];
    for b in backends {
        assert!(!b.as_str().is_empty());
        assert!(!b.isolation_level().as_str().is_empty());
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn sandbox_coverage_shell_paths_rlimits_and_exec_branches() {
    let base: PathBuf = make_temp_dir("sandbox-cov");
    let ws: PathBuf = base.join("ws");
    let extra_w: PathBuf = base.join("extra-w");
    let outside: PathBuf = base.join("outside-ok.txt");
    fs::create_dir_all(ws.join("sub")).unwrap();
    fs::create_dir_all(&extra_w).unwrap();
    fs::write(ws.join("sub/ok.txt"), "ok").unwrap();
    fs::write(extra_w.join("w.txt"), "w").unwrap();
    fs::write(&outside, "out").unwrap();
    let rel_canon: PathBuf =
        SandboxEngine::canonicalize_path(Path::new("."), Path::new("./sub")).unwrap();
    assert!(rel_canon.is_absolute());
    assert!(SandboxEngine::canonicalize_path(Path::new("bad\0"), Path::new("x")).is_err());
    assert!(SandboxEngine::canonicalize_path(&ws, Path::new("bad\0")).is_err());
    let empty_canon: PathBuf = SandboxEngine::canonicalize_path(&ws, Path::new("")).unwrap();
    assert_eq!(empty_canon, fs::canonicalize(&ws).unwrap());
    if env::var("HOME")
        .ok()
        .is_some_and(|v: String| !v.trim().is_empty())
    {
        assert!(SandboxEngine::canonicalize_path(&ws, Path::new("~")).is_ok());
        assert!(SandboxEngine::canonicalize_path(&ws, Path::new("~/euv-probe")).is_ok());
        let eng_home: SandboxEngine =
            SandboxEngine::new(SandboxPolicy::workspace_write(ws.clone()));
        assert_eq!(
            eng_home
                .check_path(Path::new("~/.ssh/id_rsa"), SandboxAccessKind::Read)
                .get_rule(),
            "sensitive_path"
        );
        assert_eq!(
            eng_home
                .check_path(
                    Path::new("~/.config/gcloud/creds.db"),
                    SandboxAccessKind::Read
                )
                .get_rule(),
            "sensitive_path"
        );
    }
    assert_eq!(
        sandbox::extract_url_host("https://[::1]:8443/path").as_deref(),
        Some("[::1]")
    );
    assert_eq!(sandbox::extract_url_host("https:///nohost"), None);
    assert_eq!(
        sandbox::extract_url_host("https://user:pass@API.Example.com:443/v1?x=1").as_deref(),
        Some("api.example.com")
    );
    let mut pol: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    pol.get_mut_allowed_write_paths().push(extra_w.clone());
    let _: Option<String> = pol
        .get_mut_extra_env()
        .insert("EXTRA_SECRET".to_string(), "drop".to_string());
    let _: Option<String> = pol
        .get_mut_extra_env()
        .insert("EXTRA_OK".to_string(), "yes".to_string());
    let mut ovr: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = ovr.insert("BAD=OVR".to_string(), "1".to_string());
    let (clean_env, scrubbed): (BTreeMap<String, String>, Vec<String>) =
        SandboxEngine::sanitize_env_from(&pol, &BTreeMap::new(), &ovr);
    assert_eq!(clean_env.get("EXTRA_OK").map(String::as_str), Some("yes"));
    assert!(!clean_env.contains_key("EXTRA_SECRET"));
    assert!(scrubbed.iter().any(|k: &String| k == "EXTRA_SECRET"));
    assert!(scrubbed.iter().any(|k: &String| k == "BAD=OVR"));
    let eng: SandboxEngine = SandboxEngine::new(pol.clone());
    assert!(
        eng.check_path(&extra_w.join("w.txt"), SandboxAccessKind::Read)
            .is_allowed()
    );
    assert!(
        eng.check_path(&extra_w.join("w.txt"), SandboxAccessKind::Write)
            .is_allowed()
    );
    assert!(
        eng.check_path(Path::new("sub/ok.txt"), SandboxAccessKind::Execute)
            .is_allowed()
    );
    assert_eq!(
        eng.check_path(&outside, SandboxAccessKind::Read).get_rule(),
        "outside_workspace"
    );
    let mut unconf: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    let _: &mut SandboxPolicy = unconf.set_mode(SandboxMode::FullAccess);
    assert_eq!(
        SandboxEngine::new(unconf)
            .check_path(&outside, SandboxAccessKind::Read)
            .get_rule(),
        "override_required"
    );
    assert!(
        SandboxEngine::new(SandboxPolicy::disabled_with_override(ws.clone()))
            .check_path(&outside, SandboxAccessKind::Write)
            .is_allowed()
    );
    assert!(
        SandboxEngine::new(SandboxPolicy::full_access_confirmed(ws.clone()))
            .check_path(&outside, SandboxAccessKind::Write)
            .is_allowed()
    );
    assert!(
        eng.evaluate_command(&SandboxCommandRequest::shell(
            "echo \"hello world\"  'single'   ".to_string(),
        ))
        .is_allowed()
    );
    assert!(
        eng.evaluate_command(&SandboxCommandRequest::shell("echo ok && pwd".to_string()))
            .is_allowed()
    );
    let mut deny_net_pol: SandboxPolicy = pol.clone();
    let _: &mut SandboxPolicy = deny_net_pol.set_network(SandboxNetworkPolicy::DenyAll);
    let deny_net_eng: SandboxEngine = SandboxEngine::new(deny_net_pol);
    assert_eq!(
        deny_net_eng
            .evaluate_command(&SandboxCommandRequest::shell(
                "curl https://example.com && echo ok".to_string(),
            ))
            .get_rule(),
        "network_denied"
    );
    assert_eq!(
        deny_net_eng
            .evaluate_command(&SandboxCommandRequest::shell(
                "echo ok && curl https://example.com".to_string(),
            ))
            .get_rule(),
        "network_denied"
    );
    assert!(
        eng.evaluate_command(&SandboxCommandRequest::shell("cat sub/ok.txt".to_string()))
            .is_allowed()
    );
    assert!(
        !eng.evaluate_command(&SandboxCommandRequest::shell("cat /etc/shadow".to_string()))
            .is_allowed()
    );
    let mut host_pol: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    let _: &mut SandboxPolicy = host_pol.set_network(SandboxNetworkPolicy::AllowHosts(vec![
        String::new(),
        "api.example.com".to_string(),
    ]));
    assert!(!host_pol.get_network().allows_host("other.com"));
    let host_eng: SandboxEngine = SandboxEngine::new(host_pol);
    let multi_net: SandboxDecision = host_eng.evaluate_command(&SandboxCommandRequest::shell(
        "curl https://api.example.com/a && curl https://api.example.com/b".to_string(),
    ));
    assert!(multi_net.is_allowed());
    assert_eq!(multi_net.get_warnings().len(), 1);
    assert!(
        eng.evaluate_command(&SandboxCommandRequest::program(
            "cat".to_string(),
            vec![
                "--file=".to_string(),
                "--url=https://example.com".to_string(),
                "--input=sub/ok.txt".to_string(),
            ],
        ))
        .is_allowed()
    );
    assert!(
        !eng.evaluate_command(&SandboxCommandRequest::program(
            "cat".to_string(),
            vec!["--cfg=/etc/shadow".to_string()],
        ))
        .is_allowed()
    );
    assert!(
        eng.evaluate_command(&SandboxCommandRequest::program(
            "sh".to_string(),
            vec!["-v".to_string(), "-lc".to_string(), "echo ok".to_string()],
        ))
        .is_allowed()
    );
    assert!(
        eng.evaluate_command(&SandboxCommandRequest::program(
            "cmd".to_string(),
            vec!["/C".to_string(), "echo ok".to_string()],
        ))
        .is_allowed()
    );
    assert!(
        eng.evaluate_command(&SandboxCommandRequest::program(
            "pwsh".to_string(),
            vec!["-Command".to_string(), "echo ok".to_string()],
        ))
        .is_allowed()
    );
    assert!(
        eng.evaluate_command(&SandboxCommandRequest::program(
            "sh".to_string(),
            vec!["--version".to_string()],
        ))
        .is_allowed()
    );
    assert_eq!(
        eng.evaluate_command(&SandboxCommandRequest::program(
            "sh".to_string(),
            vec!["-c".to_string(), "   ".to_string()],
        ))
        .get_rule(),
        "empty_command"
    );
    let restricted_sh: SandboxEngine = SandboxEngine::new(SandboxPolicy::restricted(
        ws.clone(),
        vec!["sh".to_string()],
    ));
    assert_eq!(
        restricted_sh
            .evaluate_command(&SandboxCommandRequest::program(
                "sh".to_string(),
                vec!["-c".to_string(), "echo ok".to_string()],
            ))
            .get_rule(),
        "shell_injection"
    );
    let mut valid_req: SandboxCommandRequest =
        SandboxCommandRequest::program("echo".to_string(), vec!["hi".to_string()]);
    let _: &mut SandboxCommandRequest = valid_req.set_cwd(Some(ws.clone()));
    valid_req.get_mut_read_paths().push(ws.join("sub/ok.txt"));
    valid_req.get_mut_write_paths().push(ws.join("sub/out.txt"));
    assert!(eng.evaluate_command(&valid_req).is_allowed());
    let empty_caps: SandboxCapabilities = SandboxCapabilities::default();
    let mut zero_lim_pol: SandboxPolicy = SandboxPolicy::read_only(ws.clone());
    let _: &mut SandboxPolicy = zero_lim_pol.set_enforce_sensitive_defaults(false);
    let _: &mut SandboxResourceLimits = zero_lim_pol.get_mut_limits().set_max_memory_mb(0);
    let _: &mut SandboxResourceLimits = zero_lim_pol.get_mut_limits().set_max_cpu_secs(0);
    let _: &mut SandboxResourceLimits = zero_lim_pol.get_mut_limits().set_max_open_files(0);
    let _: &mut SandboxResourceLimits = zero_lim_pol.get_mut_limits().set_max_procs(0);
    zero_lim_pol
        .get_mut_allowed_read_paths()
        .push(PathBuf::from("bad\0r"));
    zero_lim_pol
        .get_mut_allowed_write_paths()
        .push(PathBuf::from("bad\0w"));
    zero_lim_pol
        .get_mut_denied_paths()
        .push(PathBuf::from("bad\0d"));
    let ro_sbpl: String = SandboxEngine::generate_seatbelt_profile(&zero_lim_pol, &ws).unwrap();
    assert!(!ro_sbpl.contains("\\.env"));
    let mut ww_bad_pol: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    ww_bad_pol
        .get_mut_allowed_write_paths()
        .push(PathBuf::from("bad\0w"));
    let _: &mut SandboxPolicy = ww_bad_pol.set_network(SandboxNetworkPolicy::AllowAll);
    let _: String = SandboxEngine::generate_seatbelt_profile(&ww_bad_pol, &ws).unwrap();
    let bw_default: SandboxCommandPlan = SandboxEngine::plan_command_for_backend(
        &zero_lim_pol,
        &empty_caps,
        SandboxBackend::LinuxBubblewrap,
        &SandboxCommandRequest::shell("echo hi".to_string()),
    )
    .unwrap();
    assert_eq!(bw_default.get_launch_program(), "bwrap");
    assert!(
        !bw_default
            .get_launch_args()
            .iter()
            .any(|a: &String| a == "prlimit")
    );
    let mut ww_bad_relaxed: SandboxPolicy = ww_bad_pol.clone();
    let _: &mut SandboxPolicy = ww_bad_relaxed.set_require_os_isolation(false);
    let un_default: SandboxCommandPlan = SandboxEngine::plan_command_for_backend(
        &ww_bad_relaxed,
        &empty_caps,
        SandboxBackend::LinuxUnsharePrlimit,
        &valid_req,
    )
    .unwrap();
    assert_eq!(un_default.get_launch_program(), "unshare");
    assert!(
        !un_default
            .get_launch_args()
            .iter()
            .any(|a: &String| a == "-n")
    );
    let mut zero_lim_relaxed: SandboxPolicy = zero_lim_pol.clone();
    let _: &mut SandboxPolicy = zero_lim_relaxed.set_require_os_isolation(false);
    let pr_default: SandboxCommandPlan = SandboxEngine::plan_command_for_backend(
        &zero_lim_relaxed,
        &empty_caps,
        SandboxBackend::LinuxPrlimit,
        &SandboxCommandRequest::program("echo".to_string(), Vec::new()),
    )
    .unwrap();
    assert_eq!(pr_default.get_launch_program(), "prlimit");
    assert_eq!(
        SandboxEngine::plan_command_for_backend(
            &pol,
            &empty_caps,
            SandboxBackend::PolicyOnly,
            &SandboxCommandRequest::program("sudo".to_string(), Vec::new()),
        )
        .unwrap_err()
        .get_rule(),
        "command_denied"
    );
    let dis_plan: SandboxCommandPlan = SandboxEngine::plan_command_for_backend(
        &SandboxPolicy::disabled_with_override(ws.clone()),
        &empty_caps,
        SandboxBackend::PolicyOnly,
        &valid_req,
    )
    .unwrap();
    assert_eq!(dis_plan.get_isolation_level(), SandboxIsolationLevel::None);
    #[cfg(unix)]
    {
        symlink(ws.join("loop_b"), ws.join("loop_a")).unwrap();
        symlink(ws.join("loop_a"), ws.join("loop_b")).unwrap();
        let mut loop_pol: SandboxPolicy = SandboxPolicy::workspace_write(ws.join("loop_a"));
        let _: &mut SandboxPolicy = loop_pol.set_require_os_isolation(false);
        assert_eq!(
            SandboxEngine::new(loop_pol.clone())
                .check_path(Path::new("x"), SandboxAccessKind::Read)
                .get_rule(),
            "invalid_path"
        );
        assert_eq!(
            SandboxEngine::plan_command_for_backend(
                &loop_pol,
                &empty_caps,
                SandboxBackend::PolicyOnly,
                &SandboxCommandRequest::program("echo".to_string(), Vec::new()),
            )
            .unwrap_err()
            .get_rule(),
            "invalid_path"
        );
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let big: Vec<u8> = vec![0x61u8; 20_000];
        let (kept, truncated): (Vec<u8>, bool) = sandbox::drain_bounded_pipe(big.as_slice(), 16);
        assert_eq!(kept.len(), 16);
        assert!(truncated);
        let policy_only_caps: SandboxCapabilities =
            SandboxCapabilities::from_probe_flags("linux".to_string(), false, None, None, None);
        let mut pol_relaxed: SandboxPolicy = pol;
        let _: &mut SandboxPolicy = pol_relaxed.set_require_os_isolation(false);
        let po_eng: SandboxEngine = SandboxEngine::with_capabilities(pol_relaxed, policy_only_caps);
        let denied_exec: SandboxDecision = po_eng
            .execute_blocking(&SandboxCommandRequest::program(
                "sudo".to_string(),
                Vec::new(),
            ))
            .unwrap_err();
        assert_eq!(denied_exec.get_rule(), "command_denied");
        let missing_exec: SandboxDecision = po_eng
            .execute_blocking(&SandboxCommandRequest::program(
                "/nonexistent-euv-sandbox-binary".to_string(),
                Vec::new(),
            ))
            .unwrap_err();
        assert_eq!(missing_exec.get_rule(), "spawn_failed");
        if cfg!(unix) {
            let ok_out: SandboxCommandOutput = po_eng
                .execute_blocking(&SandboxCommandRequest::program(
                    "/bin/echo".to_string(),
                    vec!["audit-check".to_string()],
                ))
                .unwrap();
            assert_eq!(ok_out.get_exit_code(), 0);
            let tail: Vec<SandboxAuditEntry> = po_eng.recent_audit(1);
            assert_eq!(tail[0].try_get_exit_code(), Some(0));
            assert!(po_eng.recent_audit(0).is_empty());
        }
    }
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[test]
fn sandbox_wave_s3_hardening_sbpl_bwrap_case_sensitive_and_env() {
    let base: PathBuf = make_temp_dir("sandbox-s3");
    let ws: PathBuf = base.join("ws");
    let extra_r: PathBuf = base.join("extra-r");
    let priv_tmp: PathBuf = base.join("priv-tmp");
    fs::create_dir_all(ws.join(".git/hooks")).unwrap();
    fs::create_dir_all(&extra_r).unwrap();
    fs::create_dir_all(&priv_tmp).unwrap();
    fs::write(ws.join(".git/config"), "[core]\n").unwrap();
    fs::write(ws.join("regular.txt"), "hi").unwrap();
    fs::write(extra_r.join(".env.local"), "SECRET=1").unwrap();
    let default_pol: SandboxPolicy = SandboxPolicy::default();
    assert_eq!(
        default_pol.get_require_os_isolation(),
        cfg!(any(target_os = "macos", target_os = "linux"))
    );
    let mut pol: SandboxPolicy = SandboxPolicy::workspace_write(ws.clone());
    pol.get_mut_allowed_read_paths().push(extra_r.clone());
    let eng: SandboxEngine = SandboxEngine::new(pol.clone());
    assert!(
        !eng.check_path(Path::new(".SSH/id_rsa"), SandboxAccessKind::Read)
            .is_allowed()
    );
    assert!(
        !eng.check_path(Path::new("SecretVault/data.json"), SandboxAccessKind::Read)
            .is_allowed()
    );
    assert!(
        !eng.check_path(Path::new(".euv-agent/config.json"), SandboxAccessKind::Read)
            .is_allowed()
    );
    assert!(
        !eng.check_path(Path::new(".git/hooks/pre-commit"), SandboxAccessKind::Read)
            .is_allowed()
    );
    assert!(
        !eng.check_path(Path::new(".git/hooks/pre-commit"), SandboxAccessKind::Write)
            .is_allowed()
    );
    assert!(
        !eng.check_path(Path::new(".git/config"), SandboxAccessKind::Write)
            .is_allowed()
    );
    assert!(
        eng.check_path(Path::new(".git/config"), SandboxAccessKind::Read)
            .is_allowed()
    );
    assert!(sandbox::canonicalize_with_leaf(&ws, Path::new("regular.txt/child")).is_err());
    let mut host_env: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> =
        host_env.insert("SSH_AUTH_SOCK".to_string(), "/tmp/agent.sock".to_string());
    let _: Option<String> = host_env.insert("PATH".to_string(), "/usr/bin".to_string());
    pol.get_mut_allowed_env_vars()
        .push("SSH_AUTH_SOCK".to_string());
    let (clean_env, scrubbed): (BTreeMap<String, String>, Vec<String>) =
        SandboxEngine::sanitize_env_from(&pol, &host_env, &BTreeMap::new());
    assert!(!clean_env.contains_key("SSH_AUTH_SOCK"));
    assert!(scrubbed.iter().any(|k: &String| k == "SSH_AUTH_SOCK"));
    let canon_ws: PathBuf = fs::canonicalize(&ws).unwrap();
    let canon_tmp: PathBuf = fs::canonicalize(&priv_tmp).unwrap();
    let sbpl: String =
        SandboxEngine::generate_seatbelt_profile_with_temp(&pol, &canon_ws, Some(&canon_tmp))
            .unwrap();
    assert!(!sbpl.contains("(allow mach-lookup)\n"));
    assert!(!sbpl.contains("(allow file-read-metadata)\n"));
    assert!(sbpl.contains("com.apple.system.logger"));
    assert!(sbpl.contains(&canon_tmp.to_string_lossy().to_string()));
    assert!(sbpl.contains(".git/hooks"));
    assert!(sbpl.contains("(deny file-write*"));
    assert!(sbpl.contains(".git/config"));
    assert!(sbpl.contains(".euv-agent"));
    let mut allow_hosts_pol: SandboxPolicy = pol.clone();
    let _: &mut SandboxPolicy =
        allow_hosts_pol.set_network(SandboxNetworkPolicy::AllowHosts(vec![
            "example.com".to_string(),
        ]));
    assert!(SandboxEngine::generate_seatbelt_profile(&allow_hosts_pol, &canon_ws).is_err());
    let bwrap_caps: SandboxCapabilities = SandboxCapabilities::from_probe_flags(
        "linux".to_string(),
        false,
        Some(PathBuf::from("/usr/bin/bwrap")),
        None,
        None,
    );
    let req: SandboxCommandRequest =
        SandboxCommandRequest::program("/bin/echo".to_string(), vec!["ok".to_string()]);
    let bw_plan: SandboxCommandPlan = SandboxEngine::plan_command_for_backend(
        &pol,
        &bwrap_caps,
        SandboxBackend::LinuxBubblewrap,
        &req,
    )
    .unwrap();
    let bw_args: &[String] = bw_plan.get_launch_args();
    assert!(bw_args.iter().any(|a: &String| a == "--unshare-user"));
    assert!(bw_args.iter().any(|a: &String| a == "--cap-drop"));
    assert!(bw_args.iter().any(|a: &String| a == "ALL"));
    assert!(!bw_args.iter().any(|a: &String| a == "--setenv"));
    assert!(!bw_args.iter().any(|a: &String| a == "--clearenv"));
    assert!(bw_args.iter().any(|a: &String| a.ends_with(".env.local")));
    assert!(
        SandboxEngine::plan_command_for_backend(
            &allow_hosts_pol,
            &bwrap_caps,
            SandboxBackend::LinuxBubblewrap,
            &req,
        )
        .is_err()
    );
    let mut lo_pol: SandboxPolicy = pol.clone();
    let _: &mut SandboxPolicy = lo_pol.set_network(SandboxNetworkPolicy::LoopbackOnly);
    assert!(
        SandboxEngine::plan_command_for_backend(
            &lo_pol,
            &bwrap_caps,
            SandboxBackend::LinuxBubblewrap,
            &req,
        )
        .is_err()
    );
    let mut ro_pol: SandboxPolicy = SandboxPolicy::read_only(ws.clone());
    let _: &mut SandboxPolicy = ro_pol.set_require_os_isolation(false);
    let ro_eng: SandboxEngine = SandboxEngine::new(ro_pol);
    assert!(
        ro_eng
            .evaluate_command(&SandboxCommandRequest::program(
                "git".to_string(),
                vec!["status".to_string()],
            ))
            .is_allowed()
    );
    assert!(
        !ro_eng
            .evaluate_command(&SandboxCommandRequest::program(
                "git".to_string(),
                vec!["commit".to_string(), "-m".to_string(), "x".to_string()],
            ))
            .is_allowed()
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[cfg(target_os = "macos")]
#[test]
fn sandbox_macos_live_seatbelt_blocks_escapes_and_allows_workspace_and_git() {
    if !Path::new("/usr/bin/sandbox-exec").is_file() {
        return;
    }
    let base: PathBuf = make_temp_dir("sandbox-mac-live");
    let ws: PathBuf = base.join("ws");
    let outside: PathBuf = base.join("outside");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&outside).unwrap();
    init_sample_git_repo(&ws);
    fs::create_dir_all(ws.join(".git/hooks")).unwrap();
    fs::write(ws.join(".env"), "TOP_SECRET=42\n").unwrap();
    fs::write(outside.join("secret.txt"), "outside-secret\n").unwrap();
    let canon_ws: PathBuf = fs::canonicalize(&ws).unwrap();
    let canon_out: PathBuf = fs::canonicalize(&outside).unwrap();
    let priv_tmp: PathBuf = base.join("tmp");
    fs::create_dir_all(&priv_tmp).unwrap();
    let canon_tmp: PathBuf = fs::canonicalize(&priv_tmp).unwrap();
    let pol: SandboxPolicy = SandboxPolicy::workspace_write(canon_ws.clone());
    let profile: String =
        SandboxEngine::generate_seatbelt_profile_with_temp(&pol, &canon_ws, Some(&canon_tmp))
            .unwrap();
    fn run_sb(profile: &str, canon_ws: &Path, canon_tmp: &Path, script: &str) -> Output {
        Command::new("/usr/bin/sandbox-exec")
            .arg("-p")
            .arg(profile)
            .arg("--")
            .arg("/bin/sh")
            .arg("-c")
            .arg(script)
            .current_dir(canon_ws)
            .env_clear()
            .env("PATH", "/usr/bin:/bin:/opt/homebrew/bin")
            .env("TMPDIR", canon_tmp)
            .env("HOME", canon_tmp)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap()
    }
    assert!(
        run_sb(
            &profile,
            &canon_ws,
            &canon_tmp,
            "echo ok > inside.txt && cat inside.txt"
        )
        .status
        .success()
    );
    assert!(
        run_sb(
            &profile,
            &canon_ws,
            &canon_tmp,
            "echo t > \"$TMPDIR/t.txt\""
        )
        .status
        .success()
    );
    assert!(
        run_sb(&profile, &canon_ws, &canon_tmp, "git status --porcelain=v1")
            .status
            .success()
    );
    assert!(
        !run_sb(
            &profile,
            &canon_ws,
            &canon_tmp,
            &format!("cat \"{}\"", canon_out.join("secret.txt").display())
        )
        .status
        .success()
    );
    assert!(
        !run_sb(
            &profile,
            &canon_ws,
            &canon_tmp,
            &format!("touch \"{}\"", canon_out.join("w.txt").display())
        )
        .status
        .success()
    );
    assert!(
        !run_sb(&profile, &canon_ws, &canon_tmp, "cat .env")
            .status
            .success()
    );
    assert!(
        !run_sb(
            &profile,
            &canon_ws,
            &canon_tmp,
            "echo bad > .git/hooks/pre-commit"
        )
        .status
        .success()
    );
    assert!(
        !run_sb(&profile, &canon_ws, &canon_tmp, "echo bad >> .git/config")
            .status
            .success()
    );
    if let Ok(home) = env::var("HOME") {
        assert!(
            !run_sb(&profile, &canon_ws, &canon_tmp, &format!("ls \"{home}\""))
                .status
                .success()
        );
    }
    let mut deny_net_pol: SandboxPolicy = pol.clone();
    let _: &mut SandboxPolicy = deny_net_pol.set_network(SandboxNetworkPolicy::DenyAll);
    let deny_net_profile: String = SandboxEngine::generate_seatbelt_profile_with_temp(
        &deny_net_pol,
        &canon_ws,
        Some(&canon_tmp),
    )
    .unwrap();
    let net_out: Output = run_sb(
        &deny_net_profile,
        &canon_ws,
        &canon_tmp,
        "/usr/bin/python3 -c 'import socket; s=socket.socket(); s.settimeout(1); s.connect((\"1.1.1.1\",80))'",
    );
    assert!(!net_out.status.success());
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn sandbox_coverage_verbatim_paths_injection_scanner_data_dir_and_backend_errors() {
    let base: PathBuf = make_temp_dir("sb-cov-r10");
    let ws: PathBuf = base.join("ws");
    let data_dir: PathBuf = base.join("agent-data");
    fs::create_dir_all(&ws).unwrap();
    fs::create_dir_all(&data_dir).unwrap();
    fs::write(ws.join(".env"), "SECRET=1\n").unwrap();
    let canon_ws: PathBuf = fs::canonicalize(&ws).unwrap();
    let canon_data: PathBuf = fs::canonicalize(&data_dir).unwrap();
    assert!(canonicalize_with_leaf(&canon_ws, Path::new(r"\\?\UNC\server\share\a")).is_ok());
    assert!(canonicalize_with_leaf(&canon_ws, Path::new(r"\\?\C:\foo\bar")).is_ok());
    assert!(!paths_equal_normalized(
        Path::new("/a/b"),
        Path::new("/a/c")
    ));
    assert!(paths_equal_normalized(Path::new("/a/b"), Path::new("/a/b")));
    assert!(!paths_equal_normalized(Path::new("/a"), Path::new("/a/b")));
    assert!(!is_git_config_path(Path::new("/")));
    #[cfg(unix)]
    {
        let bad_os: &OsStr = OsStrExt::from_bytes(b"bad\xffname");
        let _: Result<PathBuf, String> = canonicalize_with_leaf(&canon_ws, Path::new(bad_os));
        assert!(paths_equal_normalized(Path::new(bad_os), Path::new(bad_os)));
        let loop_a: PathBuf = canon_ws.join("loop-a");
        let loop_b: PathBuf = canon_ws.join("loop-b");
        symlink(&loop_b, &loop_a).unwrap();
        symlink(&loop_a, &loop_b).unwrap();
        assert!(!is_path_within_canon_root(&canon_ws, &loop_a));
    }
    assert_eq!(find_shell_injection_token("echo a\nb"), Some("\n"));
    assert_eq!(find_shell_injection_token("echo 'a\nb'"), Some("\n"));
    assert_eq!(find_shell_injection_token("echo a\rb"), Some("\r"));
    assert_eq!(find_shell_injection_token(r"echo \$(id) \; ok"), None);
    assert_eq!(find_shell_injection_token("echo 'a\\'; id"), Some(";"));
    assert_eq!(find_shell_injection_token("echo 'a;b'"), None);
    assert_eq!(find_shell_injection_token(r#"echo "a;b""#), None);
    assert_eq!(find_shell_injection_token("echo $(id)"), Some("$("));
    assert_eq!(find_shell_injection_token("echo ${HOME}"), Some("${"));
    assert_eq!(find_shell_injection_token("echo `id`"), Some("`"));
    assert_eq!(find_shell_injection_token("echo $"), None);
    assert_eq!(
        find_shell_injection_token(
            r#"awk 'BEGIN{for(i=1;i<=3;i++) printf "MANUAL_ROW_%d_DONE\n", i}'"#
        ),
        None
    );
    {
        let _env_guard: MutexGuard<'static, ()> =
            super::super::voice::r#fn::lock_voice_native_hooks();
        let prev_data: Option<OsString> = env::var_os(SB_ENV_EUV_AGENT_DATA_DIR);
        unsafe {
            env::set_var(SB_ENV_EUV_AGENT_DATA_DIR, "   ");
        }
        assert!(resolve_agent_data_dir().is_none());
        unsafe {
            env::set_var(SB_ENV_EUV_AGENT_DATA_DIR, &data_dir);
        }
        assert_eq!(
            resolve_agent_data_dir().as_deref(),
            Some(canon_data.as_path())
        );
        assert!(is_default_sensitive_path(&canon_data.join("state.json")));
        let mut sbpl_pol: SandboxPolicy = SandboxPolicy::workspace_write(canon_ws.clone());
        sbpl_pol
            .get_mut_allowed_read_paths()
            .push(PathBuf::from("/"));
        let sbpl_text: String =
            SandboxEngine::generate_seatbelt_profile(&sbpl_pol, &canon_ws).unwrap();
        assert!(sbpl_text.contains(&canon_data.to_string_lossy().into_owned()));
        unsafe {
            match prev_data {
                Some(val) => env::set_var(SB_ENV_EUV_AGENT_DATA_DIR, val),
                None => env::remove_var(SB_ENV_EUV_AGENT_DATA_DIR),
            }
        }
    }
    let echo_req: SandboxCommandRequest =
        SandboxCommandRequest::program("git".to_string(), vec!["--version".to_string()]);
    let mac_caps: SandboxCapabilities =
        SandboxCapabilities::from_probe_flags("macos".to_string(), true, None, None, None);
    let mut hosts_pol: SandboxPolicy = SandboxPolicy::workspace_write(canon_ws.clone());
    let _: &mut SandboxPolicy = hosts_pol.set_network(SandboxNetworkPolicy::AllowHosts(vec![
        "example.com".to_string(),
    ]));
    assert!(
        SandboxEngine::plan_command_for_backend(
            &hosts_pol,
            &mac_caps,
            SandboxBackend::MacosSeatbelt,
            &echo_req,
        )
        .is_err()
    );
    let unshare_caps: SandboxCapabilities = SandboxCapabilities::from_probe_flags(
        "linux".to_string(),
        false,
        None,
        Some(PathBuf::from("/usr/bin/unshare")),
        Some(PathBuf::from("/usr/bin/prlimit")),
    );
    let mut unshare_hosts: SandboxPolicy = hosts_pol.clone();
    let _: &mut SandboxPolicy = unshare_hosts.set_require_os_isolation(false);
    assert!(
        SandboxEngine::plan_command_for_backend(
            &unshare_hosts,
            &unshare_caps,
            SandboxBackend::LinuxUnsharePrlimit,
            &echo_req,
        )
        .is_err()
    );
    let mut unshare_lo: SandboxPolicy = SandboxPolicy::workspace_write(canon_ws.clone());
    let _: &mut SandboxPolicy = unshare_lo
        .set_require_os_isolation(false)
        .set_network(SandboxNetworkPolicy::LoopbackOnly);
    assert!(
        SandboxEngine::plan_command_for_backend(
            &unshare_lo,
            &unshare_caps,
            SandboxBackend::LinuxUnsharePrlimit,
            &echo_req,
        )
        .is_err()
    );
    let bwrap_caps: SandboxCapabilities = SandboxCapabilities::from_probe_flags(
        "linux".to_string(),
        false,
        Some(PathBuf::from("/usr/bin/bwrap")),
        Some(PathBuf::from("/usr/bin/unshare")),
        Some(PathBuf::from("/usr/bin/prlimit")),
    );
    let mut bwrap_pol: SandboxPolicy = SandboxPolicy::workspace_write(canon_ws.clone());
    bwrap_pol
        .get_mut_allowed_read_paths()
        .push(base.join("missing-dir"));
    let bwrap_plan: SandboxCommandPlan = SandboxEngine::plan_command_for_backend(
        &bwrap_pol,
        &bwrap_caps,
        SandboxBackend::LinuxBubblewrap,
        &echo_req,
    )
    .unwrap();
    assert!(!bwrap_plan.get_launch_args().is_empty());
    let ro_engine: SandboxEngine = SandboxEngine::new(SandboxPolicy::read_only(canon_ws.clone()));
    assert!(
        ro_engine
            .evaluate_command(&SandboxCommandRequest::program(
                "git".to_string(),
                vec!["-C".to_string(), ".".to_string(), "status".to_string()],
            ))
            .is_allowed()
    );
    assert!(
        !ro_engine
            .evaluate_command(&SandboxCommandRequest::program(
                "git".to_string(),
                vec![
                    "-c".to_string(),
                    "core.editor=sh".to_string(),
                    "status".to_string(),
                ],
            ))
            .is_allowed()
    );
    assert!(
        !ro_engine
            .evaluate_command(&SandboxCommandRequest::program(
                "git".to_string(),
                Vec::new()
            ))
            .is_allowed()
    );
    let dis_engine: SandboxEngine =
        SandboxEngine::new(SandboxPolicy::disabled_with_override(canon_ws.clone()));
    assert_eq!(
        dis_engine
            .execute_blocking(&echo_req)
            .unwrap()
            .get_exit_code(),
        0
    );
    let full_engine: SandboxEngine =
        SandboxEngine::new(SandboxPolicy::full_access_confirmed(canon_ws.clone()));
    assert_eq!(
        full_engine
            .execute_blocking(&echo_req)
            .unwrap()
            .get_exit_code(),
        0
    );
    let mut ws_pol: SandboxPolicy = SandboxPolicy::workspace_write(canon_ws.clone());
    ws_pol
        .get_mut_allowed_env_vars()
        .push(SB_ENV_HOME.to_string());
    if !SandboxCapabilities::probe()
        .get_isolation_level()
        .is_os_enforced()
    {
        let _: &mut SandboxPolicy = ws_pol.set_require_os_isolation(false);
    }
    let ws_engine: SandboxEngine = SandboxEngine::new(ws_pol);
    let mut env_req: SandboxCommandRequest = echo_req;
    let _: Option<String> = env_req.get_mut_env_overrides().insert(
        SB_ENV_HOME.to_string(),
        canon_ws.to_string_lossy().into_owned(),
    );
    let _: Option<String> = env_req.get_mut_env_overrides().insert(
        SB_ENV_GIT_CONFIG_GLOBAL.to_string(),
        "/dev/null".to_string(),
    );
    let _: Option<String> = env_req
        .get_mut_env_overrides()
        .insert(SB_ENV_GIT_CONFIG_NOSYSTEM.to_string(), "1".to_string());
    assert_eq!(
        ws_engine
            .execute_blocking(&env_req)
            .unwrap()
            .get_exit_code(),
        0
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&base);
}
