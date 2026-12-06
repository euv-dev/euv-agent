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
    let mut state: ProgressiveContextState = scan_tier0_metadata(&root, None);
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
