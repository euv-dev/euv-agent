//! euv-agent-cli
//!
//! Cross-platform terminal CLI, interactive REPL, non-interactive JSON automation runner,
//! and headless remote-peer bridge daemon powered by `euv-agent-session`.

mod args;
mod prompt;
mod remote;
mod render;
mod runner;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {args::*, prompt::*, remote::*, render::*, runner::*};

#[cfg(not(target_arch = "wasm32"))]
use std::{
    env,
    io::{IsTerminal, stderr, stdin, stdout},
    thread::{JoinHandle, sleep, spawn},
    time::Duration,
};
use std::{
    io::{self, BufRead, Write},
    mem::take,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use {
    euv_agent_kernel::PluginRegistry,
    euv_agent_protocol::{
        AgentCallStatus, ClientConfigBundle, CommandCatalogItem, ConversationThread,
        DiscoveredMcpServer, DynamicUiBlock, LlmPendingApproval, ModelConfigStore, PairedPcProfile,
        PermissionMode, PluginActionError, PluginRegistryConfig, PluginStatusSnapshot,
        ProviderWireApi, RemoteModelCatalogEntry, ResolvedSessionConfig, SecretVaultStore,
        ThreadModelSource,
    },
    euv_agent_runtime::{
        AgentConfigStore, AgentRuntimeEngine, AgentSafeSync, CoordinationBlackboard, QrCodeMatrix,
        SandboxMode, SandboxPolicy, SandboxStatusSnapshot, SanitizedExportPayload,
    },
    euv_agent_session::{
        ActiveEphemeralLease, AgentSessionController, CategorizedModelCatalog,
        DEFAULT_LOCAL_HOST_BIND_ADDR, LocalHostStartConfig, PersistentStoragePaths,
        RemoteCatalogFetchOutcome, SessionBootOptions, SessionEvent, SessionStatusSnapshot,
        SessionWorkspaceServices, SlashCommandRouter, SlashDispatchOutcome,
    },
    lombok_macros::{Data, New},
    serde::{Deserialize, Serialize},
    serde_json::{Error, Value, from_str, to_string, to_string_pretty, to_value},
    tokio::sync::{RwLock, RwLockWriteGuard},
};
#[cfg(not(target_arch = "wasm32"))]
use {
    euv_agent_runtime::PeerBridgeServer,
    tokio::{
        runtime::{Builder, Runtime},
        signal::ctrl_c,
    },
};
