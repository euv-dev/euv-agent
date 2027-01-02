mod a2a;
mod analytics;
mod bridge;
mod bridge_interop;
mod chat_modes;
mod command_exec;
mod common;
mod config_store;
mod context_harness;
mod coordination;
mod engram_index;
mod ephemeral_forwarding_isolation;
mod http_retry;
mod llm_client;
mod long_task_e2e;
mod mcp_client;
mod omni_and_llm_contracts;
mod omni_tools;
mod orchestrator;
mod pairing;
mod plugin_exec;
mod preferences_store;
mod privacy_export;
mod progressive_loader;
mod recovery;
mod remote_model_cache;
mod sandbox;
mod sandbox_approval_yolo;
mod scheduler;
mod signaling;
mod skills;
mod snapshot_store;
mod subagent_parity_policy;
mod swarm_runner;
mod sync_lock;
#[cfg(not(target_arch = "wasm32"))]
mod tls;
mod tool_scheduler;
mod vision_capture;
mod voice;
mod voice_backends_cov;
mod voice_installer_cov;
mod web_wire_parity;
mod workspace;

#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::{
    env, process,
    sync::{Mutex, MutexGuard, PoisonError, WaitTimeoutResult, atomic::AtomicU64},
};

use super::*;
#[cfg(not(target_arch = "wasm32"))]
use super::{scheduler::shared_scheduler_runtime, swarm_runner::shared_subagent_runtime};
use common::r#fn::{drain_http_request, init_sample_git_repo, make_temp_dir};
use euv_agent_kernel::{DynamicImportOutcome, SamplePluginKind};
use serde_json::json;
