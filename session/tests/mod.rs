mod commands;
mod history;
mod persistence;
mod remote;
mod subagent;
mod turn_e2e;
mod workspace;

#[cfg(not(target_arch = "wasm32"))]
use std::{
    any::Any,
    env, fs,
    io::{self, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
    thread::{JoinHandle, sleep, spawn},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use std::{
    borrow::Cow,
    collections::BTreeMap,
    path::{Path, PathBuf},
    slice::from_ref,
    sync::Arc,
};

use {
    euv_agent_kernel::PluginRegistry,
    euv_agent_protocol::{
        AgentCallCategory, AgentCallRecord, AgentCallStatus, AgentHarnessKind, AgentRpcRequest,
        AgentRpcResponse, CONVERSATION_BUNDLE_VERSION, ChatExecutionMode, ChatOutputLevel,
        ChatTimelineSegment, CommandCatalogItem, CommandExecutionOutcome, ConversationMessage,
        ConversationRole, ConversationThread, CoordinationMetrics, DevicePlatform, DynamicTone,
        DynamicUiBlock, EphemeralModelForwardPayload, FailedTurnResumeCheckpoint,
        FilePreviewPayload, FileTreeNode, FileWriteOutcome, FrozenPromptSnapshot,
        LlmAgentTurnResult, LlmChatMessage, LlmMediaAttachment, LlmMessageRole, LlmPendingApproval,
        LlmStreamEvent, ModelConfigStore, ModelProviderProfile, NewSessionDefaults,
        PairedPcProfile, PairedPcStore, PeerPairingPayload, PendingToolResumeState, PermissionMode,
        PermissionVerdict, PersistedConversationBundle, PluginStatusSnapshot,
        PluginToolCallRequest, PluginToolCallResult, ProviderWireApi, RemoteChatModelSelection,
        RemoteChatStreamRequest, RemoteModelCatalogEntry, RemoteStreamEvent, ResolvedSessionConfig,
        SecretVaultStore, SessionSnapshotRecord, SessionSnapshotSummary, SessionSnapshotTrigger,
        SessionUsageEvent, SubagentLifecycleEvent, TaskCharter, ThreadExecutionTarget,
        ThreadModelSource, ThreadRunStatus, UsageEventSource, UserPreferences,
    },
    euv_agent_runtime::{
        AgentRuntimeEngine, AgentSafeSync, CoordinationBlackboard, QrCodeMatrix,
        RemoteChatExecutor, RuntimeExternalToolExecutor, SandboxMode, SandboxNetworkPolicy,
        SandboxPolicy,
    },
    serde_json::{Value, from_str, to_string},
    tokio::sync::RwLock,
};

use super::*;
