use std::{path::PathBuf, sync::Arc};

use {
    euv_agent_kernel::{NoopExternalToolExecutor, SharedToolExecutor},
    euv_agent_protocol::PermissionMode,
};

use super::*;

#[test]
fn first_party_catalog_entrypoint_accepts_empty_registry() {
    let exec: SharedToolExecutor = Arc::new(NoopExternalToolExecutor);
    let mut reg: PluginRegistry = PluginRegistry::create(
        PathBuf::from("."),
        PermissionMode::default(),
        PathBuf::from("plugins.json"),
        PathBuf::from("plugins"),
        exec,
    );
    register_all_first_party_plugins(&mut reg);
    assert!(reg.snapshots().is_empty());
}
