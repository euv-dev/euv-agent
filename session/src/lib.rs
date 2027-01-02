//! euv-agent-session
//!
//! GUI-free headless agent session controller shared by both the native Euv Agent GUI
//! and the Euv Agent CLI frontend across desktop, mobile, and WebAssembly targets.

mod approval;
mod commands;
mod controller;
mod history;
mod persistence;
mod remote;
mod subagent;
mod turn;
mod workspace;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    approval::*, commands::*, controller::*, history::*, persistence::*, remote::*, subagent::*,
    turn::*, workspace::*,
};

use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet, VecDeque},
    fmt::{self, Debug, Formatter},
    mem::take,
    path::{Path, PathBuf},
    str::SplitWhitespace,
    sync::Arc,
};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    ffi::OsStr,
    fs,
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, SendError, Sender, TryRecvError, channel},
    },
    thread::{JoinHandle, spawn},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use {
    euv_agent_kernel::PluginRegistry,
    euv_agent_plugins::FirstPartyPlugins,
    euv_agent_protocol::{
        AgentCallRecord, AgentCallStatus, AgentCommand, AgentHarnessKind, AgentMessageRecord,
        AgentRpcRequest, AgentRpcResponse, CMD_HELP, CONVERSATION_BUNDLE_VERSION,
        CONVERSATION_DEFAULT_THREAD_TITLE, ChatExecutionMode, ChatOutputLevel, ChatTimelineSegment,
        ClientConfigBundle, CommandCatalogItem, ConversationAttachment, ConversationCitation,
        ConversationMessage, ConversationRole, ConversationThread, CoordinationMetrics,
        DevicePlatform, DiscoveredMcpServer, DynamicUiBlock, EPHEMERAL_PROFILE_ID_PREFIX,
        EncryptedEphemeralModelEnvelope, EphemeralCrypto, EphemeralModelForwardPayload,
        EuvAgentQrProtocol, FailedTurnResumeCheckpoint, FileDiffPayload, FrozenPromptSnapshot,
        LlmChatMessage, LlmMediaAttachment, LlmMessageRole, LlmPendingApproval, LlmStreamEvent,
        ModelConfigStore, ModelProviderProfile, NewSessionDefaults,
        PROMPT_AVAILABILITY_NOTICE_CLOSE, PROMPT_AVAILABILITY_NOTICE_OPEN, PairedPcProfile,
        PairedPcStore, ParsedChatModeCommand, PeerPairingPayload, PendingApproval,
        PendingToolResumeState, PermissionMode, PermissionVerdict, PersistedConversationBundle,
        PluginActionError, PluginRegistryConfig, PluginStatusSnapshot, ProgressiveContextState,
        ProviderWireApi, RemoteApprovalResolveRequest, RemoteChatModelSelection,
        RemoteModelCatalogEntry, RemoteModelCatalogResponse, RemotePairClaimResponse,
        ResolvedSessionConfig, SESSION_SNAPSHOT_SCHEMA_VERSION, SNAPSHOT_SELECTOR_LATEST,
        SecretVaultStore, SessionSnapshotBundle, SessionSnapshotConfig, SessionSnapshotRecord,
        SessionSnapshotSummary, SessionSnapshotTrigger, SessionUsageEvent, SkillMetadata,
        SubAgentProfile, SubagentLifecycleEvent, SwarmCommand, TaskCharter, ThreadExecutionTarget,
        ThreadModelSource, ThreadRunStatus, UsageEventSource, UserPreferences,
    },
    euv_agent_runtime::{
        AgentConfigStore, AgentRuntimeEngine, AgentSafeSync, AnalyticsStore,
        AsyncSubAgentScheduler, ConversationExportInput, CoordinationBlackboard,
        ExportAttachmentMeta, ExportCitation, ExportFormat, ExportMessageRecord,
        LIVE_CAMERA_USER_HINT, LIVE_SCREEN_SHARE_USER_HINT, PeerBridgeClient, ProviderStepResponse,
        QrCodeMatrix, RuntimeExternalToolExecutor, SandboxAccessKind, SandboxDecision, SandboxMode,
        SandboxNetworkPolicy, SandboxPolicy, SandboxStatusSnapshot, SanitizedExportPayload,
        SessionSnapshotStore, SwarmBoardEngine, VoiceEngineHandle, WorkspaceTools,
    },
    lombok_macros::{Data, New},
    serde::{Deserialize, Serialize},
    serde_json::{Error, Value, from_str, from_value, to_string, to_string_pretty, to_value},
    tokio::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard},
};
#[cfg(not(target_arch = "wasm32"))]
use {
    euv_agent_kernel::PreparedExternalToolCall,
    euv_agent_plugins::{ComputerUsePlugin, PLUGIN_ID_BUILTIN_COMPUTER_USE},
    euv_agent_protocol::{
        AgentCoordinationRole, LlmAgentTurnResult, PeerDeviceInfo, PluginToolCallRequest,
        PluginToolCallResult, PluginToolSpec, RemoteChatStreamRequest, RemoteStreamEvent,
    },
    euv_agent_runtime::{PeerBridgeServer, RemoteChatExecutor, ResolvedRemoteChatModel},
};
