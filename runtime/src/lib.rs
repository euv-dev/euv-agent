//! euv-agent-runtime
//!
//! Cross-platform agent client execution runtime providing progressive 3-tier
//! filesystem rule/skill discovery, repository cloning, file browsing and atomic editing,
//! permission-gated command execution, Antigravity Swarm worktree orchestration,
//! and authenticated PC-mobile peer-to-peer interop.

mod a2a;
mod analytics;
mod bridge;
mod chat_modes;
mod command_exec;
mod config_store;
mod coordination;
mod engine;
mod llm;
mod mcp_client;
mod omni_tools;
mod pairing;
mod plugin_exec;
mod preferences_store;
mod progressive_loader;
mod scheduler;
mod skills;
mod swarm_runner;
mod voice;
mod workspace;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    a2a::*, analytics::*, bridge::*, chat_modes::*, command_exec::*, config_store::*,
    coordination::*, engine::*, llm::*, mcp_client::*, omni_tools::*, pairing::*, plugin_exec::*,
    preferences_store::*, progressive_loader::*, scheduler::*, skills::*, swarm_runner::*,
    voice::*, workspace::*,
};

#[cfg(not(target_arch = "wasm32"))]
use std::{
    any::Any,
    env,
    ffi::OsString,
    fmt::{self, Debug, Formatter},
    fs::ReadDir,
    io::{BufRead, BufReader, Write},
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream, UdpSocket},
    num::NonZeroUsize,
    panic::{AssertUnwindSafe, catch_unwind},
    process::{Child, ChildStdin, ChildStdout, Command, ExitStatus, Output, Stdio},
    str::Lines,
    sync::atomic::AtomicU64,
    thread::{JoinHandle, available_parallelism, sleep, spawn},
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    f32::consts::PI,
    ffi::OsStr,
    fs::{self, DirEntry, File, Metadata},
    io::{self, Read},
    path::{Component, Path, PathBuf},
    str::SplitWhitespace,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
#[cfg(all(not(target_arch = "wasm32"), unix))]
use std::{fs::Permissions, os::unix::fs::PermissionsExt};

use {
    chrono::Local,
    euv_agent_kernel::{
        ExternalToolExecutor, PluginRegistry, SharedToolExecutor, VAR_ARGS, VAR_ARGS_JSON,
        VAR_PLUGIN_ID, VAR_WORKSPACE, VAR_WORKSPACE_NAME, render_block_template_vars,
        render_template_vars,
    },
    euv_agent_protocol::*,
    lombok_macros::{Data, New},
    serde_json::{Error, Map, Value, from_str, to_string, to_string_pretty, to_value},
    tokio::sync::{Notify, RwLock, RwLockReadGuard, RwLockWriteGuard},
};
#[cfg(not(target_arch = "wasm32"))]
use {
    euv_agent_kernel::load_plugin_registry_config,
    http_request::{HttpClient, HttpResponse, RequestBuilder, RequestError},
    serde_json::{from_slice, from_value, to_vec},
    tokio::{
        runtime::{Builder, Handle, Runtime},
        sync::Semaphore,
        task::block_in_place,
        time::timeout,
    },
};
