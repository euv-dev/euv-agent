mod args;
mod commands;
mod e2e;
mod remote;

#[cfg(not(target_arch = "wasm32"))]
use std::{
    any::Any,
    env, fs,
    io::{self, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread::{JoinHandle, sleep, spawn},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use std::{collections::BTreeMap, io::Cursor, path::Path};

use {
    euv_agent_kernel::PluginRegistry,
    euv_agent_protocol::{
        AgentCallCategory, AgentCallRecord, AgentCallStatus, AgentHarnessKind, AgentRpcRequest,
        AgentRpcResponse, CommandCatalogItem, ConversationThread, CoordinationMetrics,
        DynamicChartDatum, DynamicChartKind, DynamicKeyValue, DynamicMetricItem, DynamicTone,
        DynamicUiBlock, EuvDynamicNode, LlmPendingApproval, ModelProviderProfile,
        PeerPairingPayload, PendingApproval, PermissionMode, PluginStatusSnapshot, ProviderWireApi,
        SessionSnapshotSummary, TaskCharter, ThreadModelSource,
    },
    euv_agent_runtime::{PeerBridgeServer, QrCodeMatrix},
    euv_agent_session::{
        AgentSessionController, CategorizedModelCatalog, PersistentStoragePaths,
        RemoteCatalogFetchOutcome, SessionBootOptions, SessionEvent, SessionStatusSnapshot,
        SlashCommandRouter,
    },
    serde_json::{Value, from_str},
    tokio::sync::RwLockReadGuard,
};

use super::*;
