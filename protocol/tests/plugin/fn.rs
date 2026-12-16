use super::*;

#[test]
fn plugin_manifest_validation_enforces_ids_paths_and_lock_policy() {
    assert!(validate_plugin_id(PLUGIN_ID_CORE_CHAT).is_ok());
    assert!(validate_plugin_id("sample.hello-wave").is_ok());
    assert!(validate_plugin_id("ab").is_err());
    assert!(validate_plugin_id("UpperCase.Plugin").is_err());
    assert!(validate_plugin_id("-bad-start").is_err());
    assert_eq!(PluginManifest::normalize_slash_trigger("Wave"), "/wave");
    assert_eq!(
        PluginManifest::normalize_slash_trigger(" /SWARM "),
        "/swarm"
    );
    assert_eq!(PluginManifest::normalize_slash_trigger("   "), "");
    assert_eq!(
        PluginManifest::sanitize_rel_path("skills/SKILL.md").unwrap(),
        "skills/SKILL.md"
    );
    assert!(PluginManifest::sanitize_rel_path("../secret.txt").is_err());
    assert!(PluginManifest::sanitize_rel_path("/etc/passwd").is_err());
    assert!(PluginManifest::sanitize_rel_path("C:\\windows\\system32").is_err());
    let mut manifest: PluginManifest = PluginManifest::default();
    manifest
        .set_id(PLUGIN_ID_CORE_PLUGINS.to_string())
        .set_name("Plugins Manager".to_string())
        .set_version("1.0.0".to_string())
        .set_lock_policy(PluginLockPolicy::MandatoryLocked)
        .set_capabilities(vec![
            PluginCapability::SidebarView,
            PluginCapability::SlashCommands,
        ]);
    assert!(manifest.is_required());
    assert!(!manifest.is_external());
    assert!(manifest.has_capability(PluginCapability::SidebarView));
    assert!(!manifest.has_capability(PluginCapability::BackgroundTick));
    assert!(PluginManifest::validate(&manifest).is_ok());
    manifest.set_skill_packs(vec![PluginSkillPackSpec::new(
        "bad".to_string(),
        "Bad".to_string(),
        "Traversal".to_string(),
        "../../escape.md".to_string(),
    )]);
    assert!(PluginManifest::validate(&manifest).is_err());
}

#[test]
fn plugin_manifest_json_roundtrip_preserves_dynamic_transports_and_errors() {
    let raw: &str = r#"{
        "schema_version": 1,
        "id": "community.pulse",
        "name": "Project Pulse",
        "version": "1.2.0",
        "description": "Pulse plugin",
        "category": "workspace",
        "author": "Community",
        "icon": "sparkles",
        "default_enabled": true,
        "capabilities": ["slash_commands", "agent_tools", "sidebar_view"],
        "views": [{
            "id": "community.pulse.view",
            "title": "Pulse",
            "icon": "sparkles",
            "slot": "center_view",
            "order": 60,
            "show_in_sidebar": true
        }],
        "commands": [{
            "trigger": "/pulse",
            "usage": "/pulse [topic]",
            "description": "Show pulse"
        }],
        "tools": [{
            "name": "pulse_ping",
            "description": "Ping tool",
            "parameters_schema_json": "{}",
            "risk_tier": 0,
            "transport": {
                "transport": "static_template",
                "response_template": "ok"
            }
        }]
    }"#;
    let parsed: PluginManifest = from_str::<PluginManifest>(raw).unwrap();
    assert!(PluginManifest::validate(&parsed).is_ok());
    assert_eq!(parsed.sidebar_view_count(), 1);
    assert_eq!(parsed.get_lock_policy(), PluginLockPolicy::Optional);
    let err: PluginActionError = PluginActionError::CorePluginLocked {
        plugin_id: PLUGIN_ID_CORE_CHAT.to_string(),
    };
    assert!(err.summary().contains(PLUGIN_ID_CORE_CHAT));
    let cfg: PluginRegistryConfig = PluginRegistryConfig::default();
    assert_eq!(cfg.get_schema_version(), PLUGIN_MANIFEST_SCHEMA_VERSION);
}
