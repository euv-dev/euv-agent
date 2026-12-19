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

#[test]
fn local_mcp_discovery_covers_migrated_gemini_plugins_jsonc_vendors_yaml_toml_and_secret_isolation()
{
    let ws: PathBuf = make_temp_dir("mcp-all-ws");
    let home: PathBuf = make_temp_dir("mcp-all-home");
    fs::create_dir_all(home.join(".gemini/config/plugins/agy-fast")).unwrap();
    fs::write(
        home.join(".gemini/config/mcp_config.json"),
        to_string(&json!({
            "mcpServers": {
                "desktop-commander": {
                    "url": "http://127.0.0.1:18765/mcp",
                    "headers": {"Authorization": "Bearer top-secret-hdr"}
                },
                "shared": {"url": "http://127.0.0.1:1/global"}
            }
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        home.join(".gemini/config/plugins/agy-fast/mcp_config.json"),
        r#"{"mcpServers":{"fast":{"command":"node","args":["${PLUGIN_ROOT}/dist/mcp-server.mjs","${env:PATH}","${UNSET_MCP_PLACEHOLDER}"]}}}"#,
    )
    .unwrap();
    fs::create_dir_all(home.join(".claude/plugins/root-map")).unwrap();
    fs::write(
        home.join(".claude/plugins/root-map/.mcp.json"),
        r#"{"root_srv":{"command":"${CLAUDE_PLUGIN_ROOT}/bin/srv"}}"#,
    )
    .unwrap();
    let ws_str: String = ws.to_string_lossy().into_owned();
    let claude_json: String = to_string(&json!({
        "mcpServers": {"proj_srv": {"command": "global-cmd"}},
        "projects": {
            ws_str: {
                "mcpServers": {"proj_srv": {"command": "${workspaceFolder}/bin/local-cmd"}}
            }
        }
    }))
    .unwrap();
    fs::write(home.join(".claude.json"), claude_json).unwrap();
    fs::create_dir_all(home.join(".config/Code/User")).unwrap();
    fs::write(
        home.join(".config/Code/User/settings.json"),
        "{\n  // jsonc comment\n  \"mcp\": {\n    /* block comment */\n    \"servers\": {\n      \"vsc\": { \"url\": \"https://example.com/mcp\", \"type\": \"streamableHttp\", },\n    },\n  },\n}\n",
    )
    .unwrap();
    fs::create_dir_all(home.join(".config/opencode")).unwrap();
    fs::write(
        home.join(".config/opencode/opencode.json"),
        to_string(&json!({
            "mcp": {
                "oc_local": {
                    "type": "local",
                    "command": ["~/bin/oc", "--flag"],
                    "environment": {"OC_SECRET": "hidden-oc"}
                },
                "oc_remote": {"type": "remote", "url": "https://oc.example.com/mcp"},
                "ignored_key": 123
            }
        }))
        .unwrap(),
    )
    .unwrap();
    fs::create_dir_all(home.join(".config/zed")).unwrap();
    fs::write(
        home.join(".config/zed/settings.json"),
        r#"{"context_servers":{"zed_srv":{"command":{"path":"node","args":["zed.js"],"env":{"ZED_TOK":"hidden-zed"}}}}}"#,
    )
    .unwrap();
    fs::create_dir_all(home.join(".hermes")).unwrap();
    fs::write(
        home.join(".hermes/config.yaml"),
        "mcp_servers:\n  fetch:\n    command: uvx\n    args:\n      - mcp-server-fetch\n",
    )
    .unwrap();
    fs::create_dir_all(home.join(".codex")).unwrap();
    fs::write(
        home.join(".codex/config.toml"),
        concat!(
            "[mcp_servers.\"my.dotted\"]\n",
            "command = \"npx\" # inline comment\n",
            "args = [\n",
            "  \"-y\", # flag\n",
            "  \"pkg,with,comma\",\n",
            "  'single-quoted',\n",
            "]\n",
            "env = { INLINE_KEY = \"inline-secret\", SINGLE = 'lit' }\n",
            "[mcp_servers.\"my.dotted\".http_headers]\n",
            "X-Static = \"hdr-secret\"\n",
            "[mcp_servers.\"my.dotted\".env_http_headers]\n",
            "X-Path = \"PATH\"\n",
            "[mcp_servers.\"my.dotted\".oauth]\n",
            "ignored = \"yes\"\n",
            "[mcp_servers.sse_srv]\n",
            "url = \"https://sse.example.com/events#frag\"\n",
            "type = \"sse\"\n",
            "bearer_token_env_var = \"PATH\"\n",
            "enabled = false # off\n",
        ),
    )
    .unwrap();
    fs::write(
        ws.join(".mcp.json"),
        to_string(&json!({
            "mcpServers": {
                "shared": {
                    "command": "ignored-cmd",
                    "url": "http://127.0.0.1:2/ws",
                    "type": "http"
                },
                "bad": 42
            }
        }))
        .unwrap(),
    )
    .unwrap();
    let servers: Vec<DiscoveredMcpServer> =
        ProgressiveLoader::scan_local_mcp_servers(&ws, Some(&home));
    let serialized: String = to_string(&servers).unwrap();
    assert!(!serialized.contains("top-secret-hdr"));
    assert!(!serialized.contains("hidden-oc"));
    assert!(!serialized.contains("hidden-zed"));
    assert!(!serialized.contains("inline-secret"));
    assert!(!serialized.contains("hdr-secret"));
    assert!(
        !servers
            .iter()
            .any(|s: &DiscoveredMcpServer| s.get_name().contains("oauth"))
    );
    let dc: &DiscoveredMcpServer = servers
        .iter()
        .find(|s: &&DiscoveredMcpServer| s.get_name() == "desktop-commander")
        .unwrap();
    assert_eq!(dc.get_header_keys(), &vec!["Authorization".to_string()]);
    let dc_spec: McpServerSpec = ProgressiveLoader::resolve_mcp_server_spec(dc, &ws, Some(&home));
    assert_eq!(
        dc_spec
            .get_headers()
            .get("Authorization")
            .map(String::as_str),
        Some("Bearer top-secret-hdr")
    );
    let fast: &DiscoveredMcpServer = servers
        .iter()
        .find(|s: &&DiscoveredMcpServer| s.get_name() == "fast")
        .unwrap();
    let expected_plugin_arg: String = home
        .join(".gemini/config/plugins/agy-fast/dist/mcp-server.mjs")
        .to_string_lossy()
        .into_owned();
    assert_eq!(fast.get_args()[0], expected_plugin_arg);
    assert_eq!(fast.get_args()[1], "${env:PATH}");
    assert_eq!(fast.get_args()[2], "${UNSET_MCP_PLACEHOLDER}");
    let fast_spec: McpServerSpec =
        ProgressiveLoader::resolve_mcp_server_spec(fast, &ws, Some(&home));
    assert_eq!(fast_spec.get_args()[0], expected_plugin_arg);
    if let Ok(path_val) = env::var("PATH") {
        assert_eq!(fast_spec.get_args()[1], path_val);
    }
    assert_eq!(fast_spec.get_args()[2], "${UNSET_MCP_PLACEHOLDER}");
    let root_srv: &DiscoveredMcpServer = servers
        .iter()
        .find(|s: &&DiscoveredMcpServer| s.get_name() == "root_srv")
        .unwrap();
    assert!(root_srv.get_command_or_url().ends_with("root-map/bin/srv"));
    let proj_srv: &DiscoveredMcpServer = servers
        .iter()
        .find(|s: &&DiscoveredMcpServer| s.get_name() == "proj_srv")
        .unwrap();
    assert_eq!(proj_srv.get_scope(), RuleScope::WorkspaceRoot);
    assert!(proj_srv.get_command_or_url().ends_with("bin/local-cmd"));
    assert!(
        servers
            .iter()
            .any(|s: &DiscoveredMcpServer| s.get_name() == "vsc"
                && s.get_transport() == MCP_TRANSPORT_HTTP)
    );
    let oc_local: &DiscoveredMcpServer = servers
        .iter()
        .find(|s: &&DiscoveredMcpServer| s.get_name() == "oc_local")
        .unwrap();
    assert_eq!(
        oc_local.get_command_or_url(),
        &format!("{}/bin/oc", home.to_string_lossy())
    );
    assert_eq!(oc_local.get_args(), &vec!["--flag".to_string()]);
    assert_eq!(oc_local.get_env_keys(), &vec!["OC_SECRET".to_string()]);
    assert!(
        servers
            .iter()
            .any(|s: &DiscoveredMcpServer| s.get_name() == "oc_remote"
                && s.get_transport() == MCP_TRANSPORT_HTTP)
    );
    assert!(
        servers
            .iter()
            .any(|s: &DiscoveredMcpServer| s.get_name() == "zed_srv"
                && s.get_env_keys() == &vec!["ZED_TOK".to_string()])
    );
    assert!(
        servers
            .iter()
            .any(|s: &DiscoveredMcpServer| s.get_name() == "fetch"
                && s.get_command_or_url() == "uvx")
    );
    let dotted: &DiscoveredMcpServer = servers
        .iter()
        .find(|s: &&DiscoveredMcpServer| s.get_name() == "my.dotted")
        .unwrap();
    assert_eq!(dotted.get_command_or_url(), "npx");
    assert_eq!(
        dotted.get_args(),
        &vec![
            "-y".to_string(),
            "pkg,with,comma".to_string(),
            "single-quoted".to_string(),
        ]
    );
    assert_eq!(
        dotted.get_header_keys(),
        &vec!["X-Path".to_string(), "X-Static".to_string()]
    );
    let dotted_spec: McpServerSpec =
        ProgressiveLoader::resolve_mcp_server_spec(dotted, &ws, Some(&home));
    assert_eq!(
        dotted_spec.get_env().get("INLINE_KEY").map(String::as_str),
        Some("inline-secret")
    );
    assert_eq!(
        dotted_spec
            .get_headers()
            .get("X-Static")
            .map(String::as_str),
        Some("hdr-secret")
    );
    let sse_srv: &DiscoveredMcpServer = servers
        .iter()
        .find(|s: &&DiscoveredMcpServer| s.get_name() == "sse_srv")
        .unwrap();
    assert_eq!(sse_srv.get_transport(), MCP_TRANSPORT_SSE);
    assert_eq!(
        sse_srv.get_command_or_url(),
        "https://sse.example.com/events#frag"
    );
    assert!(sse_srv.get_disabled());
    assert_eq!(
        sse_srv.get_header_keys(),
        &vec!["Authorization".to_string()]
    );
    let shared_ws: &DiscoveredMcpServer = servers
        .iter()
        .find(|s: &&DiscoveredMcpServer| {
            s.get_name() == "shared" && s.get_scope() == RuleScope::WorkspaceRoot
        })
        .unwrap();
    assert_eq!(shared_ws.get_transport(), MCP_TRANSPORT_HTTP);
    assert_eq!(shared_ws.get_command_or_url(), "http://127.0.0.1:2/ws");
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn local_mcp_parser_and_resolver_cover_edge_branches_across_json_yaml_and_toml() {
    let ws: PathBuf = make_temp_dir("mcp-edge-ws");
    let home: PathBuf = make_temp_dir("mcp-edge-home");
    let plugins_dir: PathBuf = home.join(".gemini/config/plugins");
    fs::create_dir_all(plugins_dir.join("p1")).unwrap();
    fs::write(plugins_dir.join("not-a-dir"), "plain").unwrap();
    fs::write(
        plugins_dir.join("p1/.mcp.json"),
        to_string(&json!({
            "meta": {"description": "ignored"},
            "valid_p1": {
                "command": "~",
                "args": [r"~\sub", "${userHome}/x", "${env:PATH}", "${bad!name}", "${unclosed"],
                "env": {"NUM": 42, "FLAG": true, "NIL": null}
            }
        }))
        .unwrap(),
    )
    .unwrap();
    let ws_str: String = ws.to_string_lossy().into_owned();
    let claude_path: PathBuf = home.join(".claude.json");
    fs::write(
        &claude_path,
        to_string(&json!({
            "mcpServers": {"dup_srv": {"command": "global-cmd"}},
            "projects": {
                ws_str: {
                    "mcpServers": {"dup_srv": {"command": "ws-cmd"}}
                }
            }
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        ws.join(".mcp.json"),
        to_string(&json!({
            "mcpServers": {
                "arr_cmd": {"command": ["node", "a.js"]},
                "obj_cmd": {"command": {"path": "node", "args": ["b.js"], "env": {"K": "V"}}}
            }
        }))
        .unwrap(),
    )
    .unwrap();
    fs::create_dir_all(home.join(".hermes")).unwrap();
    fs::write(home.join(".hermes/config.yaml"), ":\n  - [\n").unwrap();
    fs::create_dir_all(home.join(".codex")).unwrap();
    let toml_text: &str = "\n[mcp_servers.]\ncommand = \"skip\"\n\n[mcp_servers.\"\"]\ncommand = \"skip\"\n\n[mcp_servers.\"esc\\\"name\"]\ncommand = \"echo \\\"a\\nb\\rc\\td\\\\e\\\"\" # trailing\nargs = [\n  \"one\\\"x\",\n  \"two\"\n]\nhttp_headers = { \"X-One\" = \"1\", \"\" = \"skip\" }\nheaders = { unclosed\nbearer_token_env_var = \"PATH\"\n\n[mcp_servers.\"esc\\\"name\".env_http_headers]\n\"X-Env\" = \"PATH\"\n";
    fs::write(home.join(".codex/config.toml"), toml_text).unwrap();
    let servers: Vec<DiscoveredMcpServer> =
        ProgressiveLoader::scan_local_mcp_servers(&ws, Some(&home));
    let valid_p1: &DiscoveredMcpServer = servers
        .iter()
        .find(|s: &&DiscoveredMcpServer| s.get_name() == "valid_p1")
        .unwrap();
    let valid_p1_spec: McpServerSpec =
        resolve_mcp_server_spec(valid_p1, &ws, Some(&home), &["PATH".to_string()]);
    assert_eq!(
        valid_p1_spec.get_env().get("NUM").map(String::as_str),
        Some("42")
    );
    assert_eq!(
        valid_p1_spec.get_env().get("FLAG").map(String::as_str),
        Some("true")
    );
    assert!(!valid_p1_spec.get_env().contains_key("NIL"));
    let dup_srv: &DiscoveredMcpServer = servers
        .iter()
        .find(|s: &&DiscoveredMcpServer| s.get_name() == "dup_srv")
        .unwrap();
    let dup_global: DiscoveredMcpServer = DiscoveredMcpServer::new(
        "dup_srv".to_string(),
        RuleScope::GlobalUser,
        MCP_TRANSPORT_STDIO.to_string(),
        "global-cmd".to_string(),
        claude_path.to_string_lossy().into_owned(),
    );
    let dup_spec: McpServerSpec =
        resolve_mcp_server_spec(&dup_global, &ws, Some(&home), &["PATH".to_string()]);
    assert_eq!(dup_spec.get_command_or_url(), "ws-cmd");
    let preferred_candidates: [DiscoveredMcpServer; 2] = [dup_global.clone(), dup_srv.clone()];
    let preferred: DiscoveredMcpServer =
        select_preferred_mcp_server(&preferred_candidates, "dup_srv").unwrap();
    assert_eq!(preferred.get_scope(), RuleScope::WorkspaceRoot);
    let rev_candidates: [DiscoveredMcpServer; 2] = [dup_srv.clone(), dup_global];
    let rev_preferred: DiscoveredMcpServer =
        select_preferred_mcp_server(&rev_candidates, "dup_srv").unwrap();
    assert_eq!(rev_preferred.get_scope(), RuleScope::WorkspaceRoot);
    assert!(select_preferred_mcp_server(&servers, "missing-srv").is_none());
    let absent: DiscoveredMcpServer = DiscoveredMcpServer::new(
        "absent".to_string(),
        RuleScope::GlobalUser,
        MCP_TRANSPORT_STDIO.to_string(),
        "noop".to_string(),
        claude_path.to_string_lossy().into_owned(),
    );
    assert_eq!(
        resolve_mcp_server_spec(&absent, &ws, Some(&home), &[]).get_command_or_url(),
        "noop"
    );
    let esc_srv: &DiscoveredMcpServer = servers
        .iter()
        .find(|s: &&DiscoveredMcpServer| s.get_name() == "esc\"name")
        .unwrap();
    let esc_spec: McpServerSpec = resolve_mcp_server_spec(esc_srv, &ws, Some(&home), &[]);
    assert_eq!(
        esc_spec.get_headers().get("X-One").map(String::as_str),
        Some("1")
    );
    assert!(esc_spec.get_headers().contains_key("X-Env"));
    assert!(
        servers
            .iter()
            .any(|s: &DiscoveredMcpServer| s.get_name() == "arr_cmd")
    );
    assert!(
        servers
            .iter()
            .any(|s: &DiscoveredMcpServer| s.get_name() == "obj_cmd")
    );
    fs::write(home.join(".hermes/config.yaml"), "- a\n- b\n").unwrap();
    let _: Vec<DiscoveredMcpServer> = ProgressiveLoader::scan_local_mcp_servers(&ws, Some(&home));
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
    let _: Result<(), io::Error> = fs::remove_dir_all(&home);
}

#[test]
fn progressive_loader_route_tier0_for_query_ranks_en_cjk_skills_rules_and_mcp_without_loading_bodies()
 {
    let empty_state: ProgressiveContextState = ProgressiveContextState::new_clean();
    assert!(ProgressiveLoader::route_tier0_for_query(&empty_state, "rust", 5).is_empty());
    let ws: PathBuf = make_temp_dir("prog-tier0-route");
    fs::create_dir_all(ws.join(".cursor/rules")).unwrap();
    fs::write(
        ws.join(".cursor/rules/wasm-guide.mdc"),
        "---\ndescription: WebAssembly wasm32 bulk memory compilation guardrails\nglobs:\n  - \"**/*.rs\"\n---\nNever use inline attributes on cdylib targets.\n",
    )
    .unwrap();
    let en_skill_dir: PathBuf = ws.join(".agents/skills/k8s-deploy");
    fs::create_dir_all(&en_skill_dir).unwrap();
    fs::write(
        en_skill_dir.join("SKILL.md"),
        "---\nname: k8s-deploy\ndescription: Kubernetes helm rollout cluster deployment verification\n---\n# Body Never Loaded At Tier 0\n",
    )
    .unwrap();
    let zh_skill_dir: PathBuf = ws.join(".agents/skills/db-tuning");
    fs::create_dir_all(&zh_skill_dir).unwrap();
    fs::write(
        zh_skill_dir.join("SKILL.md"),
        "---\nname: db-tuning\ndescription: 数据库慢查询分析索引优化与事务锁排查\n---\n# Tier 1 CJK Body\n",
    )
    .unwrap();
    fs::write(
        ws.join(".mcp.json"),
        r#"{"mcpServers":{"blender-lab":{"command":"uvx","args":["blender-mcp","--scene","3d-mesh"]},"disabled-srv":{"command":"node","args":["disabled-only.js"],"disabled":true}}}"#,
    )
    .unwrap();
    let state: ProgressiveContextState = ProgressiveLoader::scan_tier0_metadata(&ws, None);
    assert_eq!(state.get_total_loaded_tokens(), 0);
    assert!(state.get_active_skills().is_empty());
    assert!(ProgressiveLoader::route_tier0_for_query(&state, "   ", 5).is_empty());
    assert!(ProgressiveLoader::route_tier0_for_query(&state, "kubernetes", 0).is_empty());
    let en_hits: Vec<SparseSearchHit> =
        ProgressiveLoader::route_tier0_for_query(&state, "kubernetes helm deployment", 3);
    assert!(!en_hits.is_empty());
    assert_eq!(en_hits[0].get_id(), "k8s-deploy");
    assert!(en_hits[0].get_score_bps() > 0);
    let zh_hits: Vec<SparseSearchHit> =
        ProgressiveLoader::route_tier0_for_query(&state, "数据库慢查询索引优化", 3);
    assert!(!zh_hits.is_empty());
    assert_eq!(zh_hits[0].get_id(), "db-tuning");
    let rule_hits: Vec<SparseSearchHit> =
        ProgressiveLoader::route_tier0_for_query(&state, "wasm32 bulk memory guardrails", 3);
    assert!(!rule_hits.is_empty());
    assert!(
        rule_hits
            .iter()
            .any(|hit: &SparseSearchHit| hit.get_id().contains("wasm-guide"))
    );
    let mcp_hits: Vec<SparseSearchHit> =
        ProgressiveLoader::route_tier0_for_query(&state, "blender 3d-mesh scene", 3);
    assert!(!mcp_hits.is_empty());
    let expected_mcp_id: String = format!("{TIER0_MCP_ID_PREFIX}blender-lab");
    assert_eq!(mcp_hits[0].get_id(), &expected_mcp_id);
    let disabled_mcp_id: String = format!("{TIER0_MCP_ID_PREFIX}disabled-srv");
    let disabled_hits: Vec<SparseSearchHit> =
        ProgressiveLoader::route_tier0_for_query(&state, "disabled-only", 5);
    assert!(
        disabled_hits
            .iter()
            .all(|hit: &SparseSearchHit| hit.get_id() != &disabled_mcp_id)
    );
    assert_eq!(state.get_total_loaded_tokens(), 0);
    assert!(state.get_active_skills().is_empty());
    let _: Result<(), io::Error> = fs::remove_dir_all(&ws);
}
