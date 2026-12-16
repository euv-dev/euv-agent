use super::*;

#[test]
fn progressive_filesystem_loader_enforces_zero_builtins_and_three_tiers() {
    let root: PathBuf = make_temp_dir("progressive");
    fs::write(
        root.join("AGENTS.md"),
        "# Workspace Rules\nAlways write tests.\n",
    )
    .unwrap();
    fs::create_dir_all(root.join(".cursor/rules")).unwrap();
    fs::write(
        root.join(".cursor/rules/rust.mdc"),
        "---\ndescription: Rust file conventions\nglobs:\n  - \"**/*.rs\"\n---\nUse explicit types.\n",
    )
    .unwrap();
    let skill_dir: PathBuf = root.join(".claude/skills/deploy-check");
    fs::create_dir_all(skill_dir.join("references")).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: deploy-check\ndescription: Pre-release checks\n---\n# Deploy Check\nVerify release artifacts.\n",
    )
    .unwrap();
    fs::write(
        skill_dir.join("references/checklist.md"),
        "1. Verify build\n2. Verify tests\n",
    )
    .unwrap();
    fs::create_dir_all(skill_dir.join("docs/nested")).unwrap();
    fs::write(skill_dir.join("docs/nested/guide.md"), "# Nested Subfile\n").unwrap();
    let mut state: ProgressiveContextState = ProgressiveLoader::scan_tier0_metadata(&root, None);
    let skill_meta: &SkillMetadata = state
        .get_discovered()
        .iter()
        .find(|item: &&SkillMetadata| item.get_id() == "deploy-check")
        .unwrap();
    assert!(
        skill_meta
            .get_resource_paths()
            .contains(&"references/checklist.md".to_string())
    );
    assert!(
        skill_meta
            .get_resource_paths()
            .contains(&"docs/nested/guide.md".to_string())
    );
    assert!(state.has_zero_builtins());
    assert!(state.get_discovered().len() >= 3);
    assert_eq!(state.get_total_loaded_tokens(), 0);
    assert!(state.compose_active_instructions().is_empty());
    assert_eq!(
        state.disclosure_tier_of("deploy-check"),
        Some(DisclosureTier::Tier0Metadata)
    );
    assert!(load_tier1_skill(&mut state, "deploy-check").is_ok());
    assert_eq!(
        state.disclosure_tier_of("deploy-check"),
        Some(DisclosureTier::Tier1Body)
    );
    assert!(
        state
            .compose_active_instructions()
            .contains("Verify release artifacts.")
    );
    assert!(load_tier2_resource(&mut state, "deploy-check", "../AGENTS.md").is_err());
    assert!(load_tier2_resource(&mut state, "deploy-check", "references/checklist.md").is_ok());
    assert_eq!(
        state.disclosure_tier_of("deploy-check"),
        Some(DisclosureTier::Tier2Resource)
    );
    assert!(state.compose_active_instructions().contains("Verify tests"));
    assert!(state.unload_skill("deploy-check"));
    assert_eq!(state.get_total_loaded_tokens(), 0);
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn local_mcp_discovery_reads_json_and_toml_without_exposing_secret_values() {
    let ws: PathBuf = make_temp_dir("mcp-ws");
    let home: PathBuf = make_temp_dir("mcp-home");
    fs::write(
        ws.join(".mcp.json"),
        r#"{"mcpServers":{"agy-fast":{"command":"node","args":["dist/mcp.mjs"],"env":{"SECRET_TOKEN":"super-secret-value"}}}}"#,
    )
    .unwrap();
    fs::create_dir_all(home.join(".codex")).unwrap();
    fs::write(
        home.join(".codex/config.toml"),
        "[mcp_servers.remote_api]\nurl = \"https://mcp.example.com/sse\"\n[mcp_servers.remote_api.env]\nAPI_KEY = \"never-leak\"\n",
    )
    .unwrap();
    let state: ProgressiveContextState = ProgressiveLoader::scan_tier0_metadata(&ws, Some(&home));
    assert!(state.has_zero_builtins());
    assert_eq!(state.get_mcp_servers().len(), 2);
    let ws_srv: &DiscoveredMcpServer = state
        .get_mcp_servers()
        .iter()
        .find(|s: &&DiscoveredMcpServer| s.get_name() == "agy-fast")
        .unwrap();
    assert_eq!(ws_srv.get_transport(), MCP_TRANSPORT_STDIO);
    assert_eq!(ws_srv.get_command_or_url(), "node");
    assert_eq!(ws_srv.get_args(), &vec!["dist/mcp.mjs".to_string()]);
    assert_eq!(ws_srv.get_env_keys(), &vec!["SECRET_TOKEN".to_string()]);
    let home_srv: &DiscoveredMcpServer = state
        .get_mcp_servers()
        .iter()
        .find(|s: &&DiscoveredMcpServer| s.get_name() == "remote_api")
        .unwrap();
    assert_eq!(home_srv.get_transport(), MCP_TRANSPORT_HTTP);
    assert_eq!(home_srv.get_scope(), RuleScope::GlobalUser);
    assert_eq!(home_srv.get_env_keys(), &vec!["API_KEY".to_string()]);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn local_mcp_toml_flushes_server_env_and_unrelated_sections() {
    let ws: PathBuf = make_temp_dir("mcp-toml-flush-ws");
    let home: PathBuf = make_temp_dir("mcp-toml-flush-home");
    fs::create_dir_all(home.join(".codex")).unwrap();
    fs::write(
        home.join(".codex/config.toml"),
        "[mcp_servers.first]\ncommand = \"node\"\nargs = [\"first.js\"]\n[mcp_servers.second.env]\nTOKEN = \"secret\"\n[mcp_servers.third]\ncommand = \"python\"\ndisabled = true\n[unrelated]\nvalue = \"ignored\"\n",
    )
    .unwrap();
    let state: ProgressiveContextState = ProgressiveLoader::scan_tier0_metadata(&ws, Some(&home));
    assert_eq!(state.get_mcp_servers().len(), 3);
    let second: &DiscoveredMcpServer = state
        .get_mcp_servers()
        .iter()
        .find(|server: &&DiscoveredMcpServer| server.get_name() == "second")
        .unwrap();
    assert_eq!(second.get_env_keys(), &vec!["TOKEN".to_string()]);
    let first: &DiscoveredMcpServer = state
        .get_mcp_servers()
        .iter()
        .find(|server: &&DiscoveredMcpServer| server.get_name() == "first")
        .unwrap();
    assert_eq!(first.get_command_or_url(), "node");
    assert_eq!(first.get_args(), &vec!["first.js".to_string()]);
    let third: &DiscoveredMcpServer = state
        .get_mcp_servers()
        .iter()
        .find(|server: &&DiscoveredMcpServer| server.get_name() == "third")
        .unwrap();
    assert_eq!(third.get_command_or_url(), "python");
    assert!(third.get_disabled());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn plugin_skill_packs_register_tier0_and_load_tier1_tier2_without_builtins() {
    let root: PathBuf = make_temp_dir("plugin-skill-packs");
    let plugin_dir: PathBuf = root.join("sample-plugin");
    fs::create_dir_all(plugin_dir.join("skills/references")).unwrap();
    fs::write(
        plugin_dir.join("skills/SKILL.md"),
        "---\nname: rust-audit\ndescription: Rust engineering checklist\n---\n# Rust Audit\nVerify zero unwrap calls.\n",
    )
    .unwrap();
    fs::write(
        plugin_dir.join("skills/references/rules.md"),
        "Rule 1: Keep mod.rs comment-free.\n",
    )
    .unwrap();
    let mut state: ProgressiveContextState = ProgressiveContextState::new_clean();
    let valid_pack: PluginSkillPackSpec = PluginSkillPackSpec::new(
        "rust-audit".to_string(),
        "Rust Audit".to_string(),
        "Tier 0 plugin skill descriptor".to_string(),
        "skills/SKILL.md".to_string(),
    );
    let escape_pack: PluginSkillPackSpec = PluginSkillPackSpec::new(
        "escape".to_string(),
        "Escape".to_string(),
        "Unsafe traversal".to_string(),
        "../outside.md".to_string(),
    );
    let missing_pack: PluginSkillPackSpec = PluginSkillPackSpec::new(
        "missing".to_string(),
        "Missing".to_string(),
        "Missing file".to_string(),
        "skills/MISSING.md".to_string(),
    );
    let count: usize = register_plugin_skill_packs(
        &mut state,
        "sample.rust-review",
        &plugin_dir,
        &[valid_pack, escape_pack, missing_pack],
    );
    assert_eq!(count, 1);
    assert!(state.has_zero_builtins());
    assert_eq!(state.get_total_loaded_tokens(), 0);
    let skill_id: &str = "plugin:sample.rust-review:rust-audit";
    assert_eq!(
        state.disclosure_tier_of(skill_id),
        Some(DisclosureTier::Tier0Metadata)
    );
    assert!(load_tier1_skill(&mut state, skill_id).is_ok());
    assert_eq!(
        state.disclosure_tier_of(skill_id),
        Some(DisclosureTier::Tier1Body)
    );
    assert!(
        state
            .compose_active_instructions()
            .contains("Verify zero unwrap calls.")
    );
    assert!(load_tier2_resource(&mut state, skill_id, "references/rules.md").is_ok());
    assert_eq!(
        state.disclosure_tier_of(skill_id),
        Some(DisclosureTier::Tier2Resource)
    );
    assert!(
        state
            .compose_active_instructions()
            .contains("Keep mod.rs comment-free.")
    );
    let _: Result<(), io::Error> = fs::remove_dir_all(&root);
}

#[test]
fn scan_tier0_metadata_deduplicates_when_workspace_equals_user_home() {
    let shared_root: PathBuf = make_temp_dir("progressive-same-root");
    let skill_dir: PathBuf = shared_root.join(".agents/skills/shared-check");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: shared-check\ndescription: Single physical skill\n---\n# Shared Check\n",
    )
    .unwrap();
    fs::create_dir_all(shared_root.join(".cursor")).unwrap();
    fs::write(
        shared_root.join(".cursor/mcp.json"),
        r#"{"mcpServers":{"demo":{"command":"node","args":["srv.js"]}}}"#,
    )
    .unwrap();
    let state: ProgressiveContextState =
        ProgressiveLoader::scan_tier0_metadata(&shared_root, Some(&shared_root));
    let matching_skills: usize = state
        .get_discovered()
        .iter()
        .filter(|item: &&SkillMetadata| item.get_id() == "shared-check")
        .count();
    assert_eq!(matching_skills, 1);
    let matching_mcps: usize = state
        .get_mcp_servers()
        .iter()
        .filter(|srv: &&DiscoveredMcpServer| srv.get_name() == "demo")
        .count();
    assert_eq!(matching_mcps, 1);
    let _: Result<(), io::Error> = fs::remove_dir_all(&shared_root);
}

#[cfg(unix)]
#[test]
fn scan_tier0_metadata_deduplicates_symlinked_vendor_skill_dirs() {
    let ws: PathBuf = make_temp_dir("progressive-symlink-ws");
    let home: PathBuf = make_temp_dir("progressive-symlink-home");
    let real_skill: PathBuf = home.join(".agents/skills/canonical-skill");
    fs::create_dir_all(&real_skill).unwrap();
    fs::write(
        real_skill.join("SKILL.md"),
        "---\nname: canonical-skill\ndescription: Real global skill\n---\n# Canonical Skill\n",
    )
    .unwrap();
    fs::create_dir_all(ws.join(".agents")).unwrap();
    symlink(home.join(".agents/skills"), ws.join(".agents/skills")).unwrap();
    let state: ProgressiveContextState = ProgressiveLoader::scan_tier0_metadata(&ws, Some(&home));
    let matching: usize = state
        .get_discovered()
        .iter()
        .filter(|item: &&SkillMetadata| item.get_id() == "canonical-skill")
        .count();
    assert_eq!(matching, 1);
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}
