//! euv-agent-protocol
//!
//! Cross-platform agent client protocol, progressive disclosure models, mainstream
//! command and permission engine, dynamic AI UI component schema, Antigravity Swarm
//! state machine, and bidirectional PC-mobile RPC contracts with zero built-in skills or prompts.

mod command;
mod config;
mod dynamic_ui;
mod model;
mod permission;
mod plugin;
mod preferences;
mod progressive;
mod rpc;
mod session;
mod swarm;
mod voice;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    command::*, config::*, dynamic_ui::*, model::*, permission::*, plugin::*, preferences::*,
    progressive::*, rpc::*, session::*, swarm::*, voice::*,
};

use std::{
    collections::BTreeMap,
    str::{Chars, SplitWhitespace},
};

use {
    lombok_macros::{Data, New},
    serde::{Deserialize, Serialize},
    serde_json::{Error, from_str},
    serde_yaml::Value,
};
