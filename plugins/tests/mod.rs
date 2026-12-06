mod catalog;
mod core_lock;
mod optional_toggle;
mod rich_plugins;

use std::{
    collections::{BTreeMap, HashSet},
    env, fs, io,
    path::{Path, PathBuf},
    process,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use {
    euv_agent_kernel::{
        CommandLookupOutcome, NoopExternalToolExecutor, PluginRegistry, SharedToolExecutor,
    },
    euv_agent_protocol::*,
    serde_json::from_str,
};

use super::*;
