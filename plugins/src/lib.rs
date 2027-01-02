//! euv-agent-plugins
//!
//! First-party mandatory core plugins and optional toggleable plugins registered
//! into the `euv-agent-kernel` microkernel registry.

mod analytics;
mod catalog;
mod command_palette;
mod common;
mod computer_use;
mod core_chat;
mod core_models;
mod core_permissions;
mod core_plugins;
mod core_theme;
mod deepsearch;
mod explorer;
mod memory;
mod peer_bridge;
mod replay;
mod schedules;
mod skills;
mod swarm;
mod terminal;
mod voice;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    analytics::*, catalog::*, command_palette::*, common::*, computer_use::*, core_chat::*,
    core_models::*, core_permissions::*, core_plugins::*, core_theme::*, deepsearch::*,
    explorer::*, memory::*, peer_bridge::*, replay::*, schedules::*, skills::*, swarm::*,
    terminal::*, voice::*,
};

#[cfg(not(target_arch = "wasm32"))]
use std::{
    collections::HashMap,
    ffi::OsStr,
    fs::{self, Metadata, ReadDir},
    path::Component,
    time::{SystemTime, UNIX_EPOCH},
};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    str::SplitWhitespace,
    sync::{Mutex, MutexGuard, OnceLock, PoisonError},
    time::Duration,
};
#[cfg(target_os = "macos")]
use std::{
    ffi::{CStr, c_char, c_int, c_void},
    ptr::{null, null_mut},
};
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
use std::{
    io,
    process::{Command, Output},
};

#[cfg(not(target_arch = "wasm32"))]
use euv_agent_runtime::{AgentConfigStore, SparseIndexRouter};
#[cfg(not(target_arch = "wasm32"))]
use serde_json::{Error, to_string_pretty};
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
use xa11y::{AppExt, CaptureOptions, CapturedNode, Element, Locator};
use {
    euv_agent_kernel::{
        AgentPlugin, BoxedAgentPlugin, PluginEventKind, PluginHostContext, PluginRegistry,
    },
    euv_agent_protocol::*,
    euv_agent_runtime::{
        AgentRuntimeEngine, AnalyticsStore, AsyncSubAgentScheduler, BrainConfig, ComputeMode,
        EngramMemoryIndex, EngramRecallHit, GroundedPreCheckResult, GroundedVerdictKind,
        PaletteSparseMatcher, SUBAGENTS_CONFIG_FILE_NAME, SparseBackendKind, SparseSearchHit,
        VoiceEngineHandle,
    },
    lombok_macros::{Data, Getter, New},
    serde::{Deserialize, Serialize},
    serde_json::{Value, from_str, to_string},
};
