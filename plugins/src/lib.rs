//! euv-agent-plugins
//!
//! First-party mandatory core plugins and optional toggleable plugins registered
//! into the `euv-agent-kernel` microkernel registry.

mod catalog;
mod command_palette;
mod common;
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

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    catalog::*, command_palette::*, common::*, core_chat::*, core_models::*, core_permissions::*,
    core_plugins::*, core_theme::*, deepsearch::*, explorer::*, memory::*, peer_bridge::*,
    replay::*, schedules::*, skills::*, swarm::*, terminal::*,
};

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    str::SplitWhitespace,
};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    env,
    ffi::OsStr,
    fs::{self, ReadDir},
    io,
    path::Component,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[cfg(not(target_arch = "wasm32"))]
use serde_json::{Error, to_string_pretty};
use {
    euv_agent_kernel::{
        AgentPlugin, BoxedAgentPlugin, PluginEventKind, PluginHostContext, PluginRegistry,
    },
    euv_agent_protocol::*,
    lombok_macros::{Data, Getter, New},
    serde::{Deserialize, Serialize},
    serde_json::{Value, from_str, to_string},
};
