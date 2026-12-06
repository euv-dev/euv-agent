//! euv-agent-runtime
//!
//! Cross-platform agent client execution runtime providing progressive 3-tier
//! filesystem rule/skill discovery, repository cloning, file browsing and atomic editing,
//! permission-gated command execution, Antigravity Swarm worktree orchestration,
//! and authenticated PC-mobile peer-to-peer interop.

mod bridge;
mod command_exec;
mod engine;
mod llm;
mod plugin_exec;
mod preferences_store;
mod progressive_loader;
mod swarm_runner;
mod workspace;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    bridge::*, command_exec::*, engine::*, llm::*, plugin_exec::*, preferences_store::*,
    progressive_loader::*, swarm_runner::*, workspace::*,
};

#[cfg(not(target_arch = "wasm32"))]
use std::{
    any::Any,
    io::{BufRead, BufReader, Write},
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream},
    process::{Command, Output},
    str::Lines,
    sync::atomic::Ordering,
    thread::{JoinHandle, spawn},
    time::{Duration, Instant},
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    env,
    ffi::OsStr,
    fs::{self, DirEntry, File, Metadata},
    io::{self, Read},
    path::{Component, Path, PathBuf},
    str::SplitWhitespace,
    sync::{Arc, Mutex, atomic::AtomicBool},
};

use {
    chrono::Local,
    euv_agent_kernel::{
        ExternalToolExecutor, PluginRegistry, SharedToolExecutor, VAR_ARGS, VAR_ARGS_JSON,
        VAR_PLUGIN_ID, VAR_WORKSPACE, VAR_WORKSPACE_NAME, render_block_template_vars,
        render_template_vars,
    },
    euv_agent_protocol::*,
    lombok_macros::{Data, New},
    serde_json::{Error, Map, Value, from_str, to_string, to_string_pretty},
};
#[cfg(not(target_arch = "wasm32"))]
use {
    serde_json::{from_slice, to_vec},
    ureq::{
        Agent, Body, RequestBuilder,
        config::Config,
        http::Response,
        typestate::{WithBody, WithoutBody},
    },
};
