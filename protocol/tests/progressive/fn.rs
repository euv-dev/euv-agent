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
    let parsed: ParsedFrontmatter = parse_frontmatter(raw);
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
    meta.set_estimated_meta_tokens(estimate_tokens(parsed.get_description()));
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
