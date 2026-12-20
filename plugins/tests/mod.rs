mod all_plugins_contracts;
mod catalog;
mod core_lock;
mod memory;
mod optional_toggle;
mod replay;
mod rich_plugins;

use std::{
    collections::{BTreeMap, HashSet},
    env, fs, io,
    path::{Path, PathBuf},
    process,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
};

use {
    euv_agent_kernel::{
        AgentPlugin, CommandLookupOutcome, NoopExternalToolExecutor, PluginHostContext,
        PluginRegistry, SharedToolExecutor,
    },
    euv_agent_protocol::*,
    euv_agent_runtime::{
        AnalyticsStore, EngramRecallHit, GroundedPreCheckResult, GroundedVerdictKind,
        SparseBackendKind, SparseSearchHit, VoiceEngineHandle,
    },
    serde_json::from_str,
};

use super::*;
