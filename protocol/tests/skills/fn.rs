use super::*;

#[test]
fn skill_install_scope_and_collision_resolution_labels_roundtrip() {
    assert_eq!(
        SkillInstallScope::default(),
        SkillInstallScope::WorkspaceDotAgents
    );
    assert_eq!(
        SkillInstallScope::WorkspaceDotAgents.as_str(),
        SKILL_SCOPE_KEY_WORKSPACE
    );
    assert_eq!(
        SkillInstallScope::GlobalDotAgents.as_str(),
        SKILL_SCOPE_KEY_GLOBAL
    );
    assert_eq!(
        SkillInstallScope::WorkspaceDotAgents.display_label(),
        SKILL_SCOPE_LABEL_WORKSPACE
    );
    assert_eq!(
        SkillInstallScope::GlobalDotAgents.display_label(),
        SKILL_SCOPE_LABEL_GLOBAL
    );
    assert_eq!(
        SkillInstallScope::WorkspaceDotAgents.opposite(),
        SkillInstallScope::GlobalDotAgents
    );
    assert_eq!(
        SkillInstallScope::GlobalDotAgents.opposite(),
        SkillInstallScope::WorkspaceDotAgents
    );
    assert_eq!(
        SkillInstallScope::from_index(0),
        SkillInstallScope::WorkspaceDotAgents
    );
    assert_eq!(
        SkillInstallScope::from_index(1),
        SkillInstallScope::GlobalDotAgents
    );
    assert_eq!(SkillInstallScope::GlobalDotAgents.to_index(), 1);
    assert_eq!(
        SkillCollisionResolution::default(),
        SkillCollisionResolution::KeepExisting
    );
    assert_eq!(
        SkillCollisionResolution::KeepExisting.as_str(),
        SKILL_RESOLUTION_KEY_KEEP
    );
    assert_eq!(
        SkillCollisionResolution::OverwriteIncoming.as_str(),
        SKILL_RESOLUTION_KEY_OVERWRITE
    );
    assert_eq!(
        SkillCollisionResolution::AutoRename.as_str(),
        SKILL_RESOLUTION_KEY_RENAME
    );
    assert_eq!(
        SkillCollisionResolution::AutoRename.display_label(),
        SKILL_RESOLUTION_LABEL_RENAME
    );
}

#[test]
fn skill_source_registry_upserts_finds_and_removes_by_scope_and_name() {
    let mut registry: SkillSourceRegistry = SkillSourceRegistry::default();
    assert_eq!(
        registry.get_schema_version(),
        SKILL_SOURCE_REGISTRY_SCHEMA_VERSION
    );
    let rec_ws: SkillSourceRecord = SkillSourceRecord::new(
        "rust-audit".to_string(),
        "https://example.com/rust-audit/SKILL.md".to_string(),
        SkillInstallScope::WorkspaceDotAgents,
        "2026-12-07 22:00:00".to_string(),
        "rust-audit".to_string(),
        true,
    );
    let rec_global: SkillSourceRecord = SkillSourceRecord::new(
        "rust-audit".to_string(),
        "https://example.com/global/SKILL.md".to_string(),
        SkillInstallScope::GlobalDotAgents,
        "2026-12-07 22:01:00".to_string(),
        "rust-audit".to_string(),
        false,
    );
    registry.upsert_record(rec_ws);
    registry.upsert_record(rec_global);
    assert_eq!(registry.get_records().len(), 2);
    let found_ws: &SkillSourceRecord = registry
        .find_record("RUST-AUDIT", SkillInstallScope::WorkspaceDotAgents)
        .unwrap();
    assert_eq!(
        found_ws.get_source_url(),
        "https://example.com/rust-audit/SKILL.md"
    );
    assert!(found_ws.get_auto_sync());
    let updated_ws: SkillSourceRecord = SkillSourceRecord::new(
        "rust-audit".to_string(),
        "https://example.com/rust-audit-v2/SKILL.md".to_string(),
        SkillInstallScope::WorkspaceDotAgents,
        "2026-12-07 22:05:00".to_string(),
        "rust-audit".to_string(),
        false,
    );
    registry.upsert_record(updated_ws);
    assert_eq!(registry.get_records().len(), 2);
    let refreshed: &SkillSourceRecord = registry
        .find_record("rust-audit", SkillInstallScope::WorkspaceDotAgents)
        .unwrap();
    assert_eq!(
        refreshed.get_source_url(),
        "https://example.com/rust-audit-v2/SKILL.md"
    );
    assert!(registry.remove_record("rust-audit", SkillInstallScope::GlobalDotAgents));
    assert!(!registry.remove_record("rust-audit", SkillInstallScope::GlobalDotAgents));
    assert_eq!(registry.get_records().len(), 1);
}

#[test]
fn managed_skill_conflict_and_fetch_outcome_serde_backward_compatible() {
    let empty_item: ManagedSkillItem = from_str::<ManagedSkillItem>("{}").unwrap();
    assert_eq!(
        empty_item.get_scope(),
        SkillInstallScope::WorkspaceDotAgents
    );
    assert!(!empty_item.is_url_managed());
    assert_eq!(empty_item.source_badge_label(), SKILL_SOURCE_LABEL_LOCAL);
    let mut url_item: ManagedSkillItem = ManagedSkillItem::new(
        "deploy-check".to_string(),
        "Pre-release checks".to_string(),
        SkillInstallScope::GlobalDotAgents,
        "/home/.agents/skills/deploy-check".to_string(),
        "/home/.agents/skills/deploy-check/SKILL.md".to_string(),
    );
    let _: &mut ManagedSkillItem = url_item
        .set_source_url(Some(
            "https://raw.githubusercontent.com/org/repo/main/SKILL.md".to_string(),
        ))
        .set_fetched_at(Some("2026-12-07 22:10:00".to_string()))
        .set_is_active(true);
    assert!(url_item.is_url_managed());
    assert_eq!(url_item.source_badge_label(), SKILL_SOURCE_LABEL_URL);
    assert_eq!(url_item.scope_badge_label(), SKILL_SCOPE_LABEL_GLOBAL);
    let installed: SkillFetchOutcome = SkillFetchOutcome::Installed(url_item.clone());
    assert!(!installed.is_conflict());
    assert_eq!(installed.managed_item(), Some(&url_item));
    assert!(installed.conflict_ref().is_none());
    let encoded: String = to_string(&installed).unwrap();
    let decoded: SkillFetchOutcome = from_str::<SkillFetchOutcome>(&encoded).unwrap();
    assert_eq!(decoded, installed);
    let mut conflict: SkillNameConflict = SkillNameConflict::new(
        "deploy-check".to_string(),
        SkillInstallScope::WorkspaceDotAgents,
        "/repo/.agents/skills/deploy-check/SKILL.md".to_string(),
        "Existing local skill".to_string(),
        "https://example.com/deploy-check/SKILL.md".to_string(),
        "deploy-check-2".to_string(),
        "---\nname: deploy-check\ndescription: Incoming remote skill\n---\n# Deploy Check\n"
            .to_string(),
    );
    let _: &mut SkillNameConflict = conflict
        .set_incoming_description("Incoming remote skill".to_string())
        .set_incoming_content_preview("# Deploy Check\nSteps...".to_string());
    assert_eq!(conflict.existing_source_label(), SKILL_SOURCE_LABEL_LOCAL);
    let outcome: SkillFetchOutcome = SkillFetchOutcome::Conflict(conflict.clone());
    assert!(outcome.is_conflict());
    assert!(outcome.managed_item().is_none());
    assert_eq!(outcome.conflict_ref(), Some(&conflict));
    let conflict_json: String = to_string(&outcome).unwrap();
    let conflict_back: SkillFetchOutcome = from_str::<SkillFetchOutcome>(&conflict_json).unwrap();
    assert_eq!(conflict_back, outcome);
}
