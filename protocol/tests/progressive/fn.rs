use super::*;

#[test]
fn progressive_state_starts_with_strictly_zero_builtins() {
    let state: ProgressiveContextState = ProgressiveContextState::new_clean();
    assert!(state.has_zero_builtins());
    assert_eq!(BUILTIN_PROMPT_COUNT, 0);
    assert_eq!(BUILTIN_SKILL_COUNT, 0);
    assert!(state.get_builtin_prompts().is_empty());
    assert!(state.get_builtin_skills().is_empty());
    assert!(state.compose_active_instructions().is_empty());
}

#[test]
fn progressive_three_tier_lifecycle_and_path_traversal_guard() {
    let raw: &str = "---\nname: rust-audit\ndescription: Checks Rust modules\nglobs:\n  - \"**/*.rs\"\n---\n# Rust Audit\nRun checks before commit.\n";
    let parsed: ParsedFrontmatter = ParsedFrontmatter::parse(raw);
    assert_eq!(parsed.get_name(), "rust-audit");
    assert_eq!(parsed.get_description(), "Checks Rust modules");
    assert_eq!(parsed.get_activation(), RuleActivationKind::GlobMatched);
    assert!(parsed.get_body().contains("# Rust Audit"));
    let mut state: ProgressiveContextState = ProgressiveContextState::new_clean();
    let mut meta: SkillMetadata = SkillMetadata::new(
        "rust-audit".to_string(),
        parsed.get_name().clone(),
        parsed.get_description().clone(),
        AgentRuleVendor::AgentSkills,
        RuleScope::WorkspaceRoot,
        "/repo/.agents/skills/rust-audit/SKILL.md".to_string(),
    );
    meta.set_root_dir("/repo/.agents/skills/rust-audit".to_string());
    meta.set_estimated_meta_tokens(ParsedFrontmatter::estimate_tokens(parsed.get_description()));
    meta.set_resource_paths(vec!["references/guide.md".to_string()]);
    meta.set_globs(parsed.get_globs().clone());
    meta.set_activation(parsed.get_activation());
    state.register_discovered(meta);
    assert_eq!(
        state.disclosure_tier_of("rust-audit"),
        Some(DisclosureTier::Tier0Metadata)
    );
    assert_eq!(state.get_total_loaded_tokens(), 0);
    assert!(state.compose_active_instructions().is_empty());
    let matched: Vec<String> = state.matching_rule_ids_for_file("src/core/impl.rs");
    assert_eq!(matched, vec!["rust-audit".to_string()]);
    assert!(state.matching_rule_ids_for_file("README.md").is_empty());
    assert!(
        state
            .attach_tier2_resource(
                "rust-audit",
                "references/guide.md".to_string(),
                "Detail".to_string()
            )
            .is_err()
    );
    assert!(
        state
            .activate_tier1("rust-audit", parsed.get_body().clone())
            .is_ok()
    );
    assert_eq!(
        state.disclosure_tier_of("rust-audit"),
        Some(DisclosureTier::Tier1Body)
    );
    assert!(state.get_total_loaded_tokens() > 0);
    assert!(
        state
            .attach_tier2_resource(
                "rust-audit",
                "../secret.txt".to_string(),
                "nope".to_string()
            )
            .is_err()
    );
    assert!(
        state
            .attach_tier2_resource(
                "rust-audit",
                "references/guide.md".to_string(),
                "Extra reference content".to_string()
            )
            .is_ok()
    );
    assert_eq!(
        state.disclosure_tier_of("rust-audit"),
        Some(DisclosureTier::Tier2Resource)
    );
    let composed: String = state.compose_active_instructions();
    assert!(composed.contains("# Rust Audit"));
    assert!(composed.contains("Extra reference content"));
    assert!(state.unload_skill("rust-audit"));
    assert_eq!(
        state.disclosure_tier_of("rust-audit"),
        Some(DisclosureTier::Tier0Metadata)
    );
    assert!(state.compose_active_instructions().is_empty());
}

#[test]
fn glob_matcher_handles_recursive_and_single_segment_wildcards() {
    assert!(matches_glob_pattern("**/*.rs", "app/src/main.rs"));
    assert!(matches_glob_pattern("**/*.rs", "lib.rs"));
    assert!(!matches_glob_pattern("src/*.rs", "src/nested/main.rs"));
    assert!(matches_glob_pattern("src/*.rs", "src/lib.rs"));
    assert!(matches_glob_pattern("file?.md", "file1.md"));
    assert!(!matches_glob_pattern("file?.md", "file12.md"));
}

#[test]
fn progressive_skill_and_mcp_summaries_reflect_real_inventory_and_plugin_bridges() {
    let mut state: ProgressiveContextState = ProgressiveContextState::new_clean();
    let mut skill_a: SkillMetadata = SkillMetadata::new(
        "zeta-skill".to_string(),
        "zeta-skill".to_string(),
        "Zeta helper".to_string(),
        AgentRuleVendor::AgentSkills,
        RuleScope::WorkspaceRoot,
        "/repo/.agents/skills/zeta-skill/SKILL.md".to_string(),
    );
    skill_a.set_estimated_meta_tokens(18);
    skill_a.set_resource_paths(vec!["references/api.md".to_string()]);
    state.register_discovered(skill_a);
    let mut skill_b: SkillMetadata = SkillMetadata::new(
        "alpha-skill".to_string(),
        "alpha-skill".to_string(),
        "Alpha helper".to_string(),
        AgentRuleVendor::ClaudeCode,
        RuleScope::GlobalUser,
        "/home/.claude/skills/alpha-skill/SKILL.md".to_string(),
    );
    skill_b.set_estimated_meta_tokens(12);
    state.register_discovered(skill_b);
    state
        .activate_tier1(
            "zeta-skill",
            "# Zeta\nLoaded instructions body.".to_string(),
        )
        .unwrap();
    let skill_list: Vec<LoadedSkillSummary> = state.skill_summaries();
    assert_eq!(skill_list.len(), 2);
    assert_eq!(skill_list[0].get_id(), "zeta-skill");
    assert!(skill_list[0].get_active());
    assert_eq!(skill_list[0].get_source_label(), "AgentSkills · Workspace");
    assert_eq!(skill_list[0].get_resource_count(), 1);
    assert_eq!(skill_list[1].get_id(), "alpha-skill");
    assert!(!skill_list[1].get_active());
    assert_eq!(skill_list[1].get_source_label(), "Claude Code · Global");
    let srv_gh: DiscoveredMcpServer = DiscoveredMcpServer::new(
        "github".to_string(),
        RuleScope::WorkspaceRoot,
        MCP_TRANSPORT_HTTP.to_string(),
        "https://mcp.example.com/github".to_string(),
        "/repo/.mcp.json".to_string(),
    );
    state.register_mcp_server(srv_gh);
    let mut srv_disabled: DiscoveredMcpServer = DiscoveredMcpServer::new(
        "legacy-db".to_string(),
        RuleScope::GlobalUser,
        MCP_TRANSPORT_STDIO.to_string(),
        "legacy-mcp".to_string(),
        "/home/.mcp.json".to_string(),
    );
    srv_disabled.set_disabled(true);
    state.register_mcp_server(srv_disabled);
    let mut gh_tool: PluginToolSpec = PluginToolSpec::new(
        "search_issues".to_string(),
        "Search GitHub issues".to_string(),
        "{}".to_string(),
        0,
    );
    gh_tool.set_transport(Some(DynamicToolTransport::McpBridge {
        server_name: "github".to_string(),
        mcp_transport: MCP_TRANSPORT_HTTP.to_string(),
        command_or_url: "https://mcp.example.com/github".to_string(),
        args: Vec::new(),
        env_keys: Vec::new(),
    }));
    let mut extra_tool: PluginToolSpec = PluginToolSpec::new(
        "list_scenes".to_string(),
        "Inspect Blender scenes".to_string(),
        "{}".to_string(),
        0,
    );
    extra_tool.set_transport(Some(DynamicToolTransport::McpBridge {
        server_name: "blender".to_string(),
        mcp_transport: MCP_TRANSPORT_STDIO.to_string(),
        command_or_url: "blender-mcp".to_string(),
        args: Vec::new(),
        env_keys: Vec::new(),
    }));
    let mcps: Vec<LoadedMcpSummary> = state.mcp_summaries(&[gh_tool, extra_tool]);
    assert_eq!(mcps.len(), 3);
    assert_eq!(mcps[0].get_name(), "blender");
    assert!(mcps[0].get_enabled());
    assert_eq!(
        mcps[0].get_exposed_tools(),
        &vec!["list_scenes".to_string()]
    );
    assert_eq!(mcps[1].get_name(), "github");
    assert!(mcps[1].get_enabled());
    assert_eq!(
        mcps[1].get_exposed_tools(),
        &vec!["search_issues".to_string()]
    );
    assert_eq!(mcps[2].get_name(), "legacy-db");
    assert!(!mcps[2].get_enabled());
}
