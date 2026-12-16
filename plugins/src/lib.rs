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

#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
use std::process::{Command, Output};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    str::SplitWhitespace,
    sync::{Arc, atomic::AtomicBool},
    time::Duration,
};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    env,
    ffi::OsStr,
    fs::{self, ReadDir},
    io,
    path::Component,
    time::{SystemTime, UNIX_EPOCH},
};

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
        AnalyticsStore, AsyncSubAgentScheduler, SUBAGENTS_CONFIG_FILE_NAME, VoiceEngineHandle,
        builtin_voice_model_catalog, default_analytics_path, default_subagents_config_path,
        default_voice_models_dir, load_subagent_config_store, load_voice_config,
        save_subagent_config_store, transcribe_audio_file,
    },
    lombok_macros::{Data, Getter, New},
    serde::{Deserialize, Serialize},
    serde_json::{Value, from_str, to_string},
};
