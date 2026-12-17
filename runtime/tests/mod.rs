mod a2a;
mod analytics;
mod bridge;
mod bridge_interop;
mod chat_modes;
mod command_exec;
mod common;
mod config_store;
mod coordination;
mod http_retry;
mod llm_client;
mod long_task_e2e;
mod mcp_client;
mod omni_and_llm_contracts;
mod omni_tools;
mod pairing;
mod plugin_exec;
mod preferences_store;
mod privacy_export;
mod progressive_loader;
mod recovery;
mod scheduler;
mod skills;
mod swarm_runner;
mod sync_lock;
mod vision_capture;
mod voice;
mod web_wire_parity;
mod workspace;

#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::{
    env, process,
    sync::{Mutex, MutexGuard, PoisonError, atomic::AtomicU64},
};

use super::*;
use common::r#fn::{init_sample_git_repo, make_temp_dir};
use euv_agent_kernel::{DynamicImportOutcome, SamplePluginKind};
use serde_json::json;
