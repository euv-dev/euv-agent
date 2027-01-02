//! euv-agent-protocol
//!
//! Cross-platform agent client protocol, progressive disclosure models, mainstream
//! command and permission engine, dynamic AI UI component schema, Antigravity Swarm
//! state machine, and bidirectional PC-mobile RPC contracts with zero built-in skills or prompts.

mod a2a;
mod analytics;
mod chat_modes;
mod client_control;
mod command;
mod config;
mod context_harness;
mod conversation;
mod coordination;
mod crypto;
mod dynamic_ui;
mod model;
mod omni;
mod openui;
mod pairing;
mod permission;
mod plugin;
mod preferences;
mod progressive;
mod rpc;
mod script_vm;
mod session;
mod signaling;
mod skills;
mod swarm;
mod tool_scheduler;
mod voice;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    a2a::*, analytics::*, chat_modes::*, client_control::*, command::*, config::*,
    context_harness::*, conversation::*, coordination::*, crypto::*, dynamic_ui::*, model::*,
    omni::*, openui::*, pairing::*, permission::*, plugin::*, preferences::*, progressive::*,
    rpc::*, script_vm::*, session::*, signaling::*, skills::*, swarm::*, tool_scheduler::*,
    voice::*,
};

use std::{
    borrow::Cow,
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
    fmt::{self, Debug, Formatter},
    io::{self, Read, Write},
    mem::take,
    num::ParseFloatError,
    ptr::write_volatile,
    str::{Chars, Split, SplitWhitespace},
    sync::{
        Arc, OnceLock,
        atomic::{self, compiler_fence},
    },
    vec,
};

use {
    flate2::{Compression, read::ZlibDecoder, write::ZlibEncoder},
    lombok_macros::{Data, New},
    serde::{Deserialize, Deserializer, Serialize, de},
    serde_json::{Error, Map, from_slice, from_str, from_value, to_string, to_vec},
    serde_yaml::Value,
};
