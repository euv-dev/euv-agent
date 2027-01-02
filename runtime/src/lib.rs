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
mod context_harness;
mod coordination;
mod engine;
mod engram_index;
mod http_retry;
mod llm;
mod mcp_client;
mod omni_tools;
mod orchestrator;
mod pairing;
mod plugin_exec;
mod preferences_store;
mod privacy_export;
mod progressive_loader;
mod recovery;
mod sandbox;
mod scheduler;
mod signaling;
mod skills;
mod snapshot_store;
mod swarm_runner;
mod sync_lock;
#[cfg(not(target_arch = "wasm32"))]
mod tls;
mod tool_scheduler;
mod vision_capture;
mod voice;
mod workspace;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    a2a::*, analytics::*, bridge::*, chat_modes::*, command_exec::*, config_store::*,
    context_harness::*, coordination::*, engine::*, engram_index::*, http_retry::*, llm::*,
    mcp_client::*, omni_tools::*, orchestrator::*, pairing::*, plugin_exec::*,
    preferences_store::*, privacy_export::*, progressive_loader::*, recovery::*, sandbox::*,
    scheduler::*, signaling::*, skills::*, snapshot_store::*, swarm_runner::*, sync_lock::*,
    tool_scheduler::*, vision_capture::*, voice::*, workspace::*,
};

pub use sparse_engram::*;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use tls::*;

#[cfg(all(not(target_arch = "wasm32"), unix))]
use std::ffi::c_int;
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
use std::os::windows::{ffi::OsStrExt, process::CommandExt};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    any::Any,
    array::from_fn,
    ffi::{CStr, CString, NulError, OsString, c_char, c_float, c_void},
    fs::{OpenOptions, ReadDir},
    io::{BufRead, BufReader, ErrorKind, Seek, SeekFrom, Write},
    mem::transmute,
    net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket},
    num::{NonZeroUsize, ParseIntError},
    panic::{AssertUnwindSafe, catch_unwind},
    process::{
        self, Child, ChildStderr, ChildStdin, ChildStdout, Command, ExitStatus, Output, Stdio,
    },
    ptr,
    str::{Lines, Utf8Error},
    sync::{
        Condvar, Mutex, MutexGuard, PoisonError,
        atomic::AtomicUsize,
        mpsc::{Receiver, Sender, SyncSender, channel, sync_channel},
    },
    thread::{JoinHandle, Scope, available_parallelism, scope, sleep, spawn, yield_now},
    time::{Instant, SystemTime, UNIX_EPOCH},
    vec::Drain,
};
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
    env,
    f32::consts::PI,
    ffi::OsStr,
    fmt::{self, Debug, Formatter},
    fs::{self, DirEntry, File, Metadata},
    io::{self, Read},
    mem::take,
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
    path::{Component, Components, Path, PathBuf},
    pin::Pin,
    slice,
    str::{SplitWhitespace, from_utf8},
    sync::{
        Arc, OnceLock, Weak,
        atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering},
    },
    time::Duration,
};
#[cfg(all(not(target_arch = "wasm32"), unix))]
use std::{
    fs::Permissions,
    os::unix::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
        process::CommandExt,
    },
};

#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
use chrono::Local;
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
use chrono::{DateTime, Utc};
use {
    euv_agent_kernel::{
        ExternalDynamicPlugin, ExternalToolExecutor, PluginRegistry, SharedToolExecutor, VAR_ARGS,
        VAR_ARGS_JSON, VAR_PLUGIN_ID, VAR_WORKSPACE, VAR_WORKSPACE_NAME,
    },
    euv_agent_protocol::*,
    euv_core::LocalSttModel,
    lombok_macros::{Data, Getter, GetterMut, New},
    rqrr::PreparedImage,
    serde::{Deserialize, Serialize},
    serde_json::{Error, Map, Value, from_str, to_string, to_string_pretty, to_value},
    tokio::sync::{Notify, RwLock, RwLockReadGuard, RwLockWriteGuard},
};
#[cfg(not(target_arch = "wasm32"))]
use {
    euv_core::{LocalSttOptions, SttTranscriptStyle},
    http_request::{
        ClientConfig, ClientConnection, HttpClient, HttpResponse, RequestBuilder, RequestError,
        RootCertStore, ServerName, StreamOwned, TLS_SERVER_ROOTS,
    },
    ring::{
        error::Unspecified,
        rand::{self, SystemRandom},
    },
    rustls::{
        DEFAULT_VERSIONS, SignatureScheme, SupportedProtocolVersion,
        crypto::{
            self, CryptoProvider, GetRandomFailed, KeyProvider, WebPkiSupportedAlgorithms,
            ring::{DEFAULT_CIPHER_SUITES, DEFAULT_KX_GROUPS, sign::any_supported_type},
        },
        sign::SigningKey,
    },
    rustls_pki_types::PrivateKeyDer,
    serde_json::{from_slice, from_value, to_vec},
    tokio::{
        runtime::{Builder, Handle, Runtime, RuntimeFlavor},
        sync::{
            Semaphore,
            futures::Notified,
            mpsc::{
                UnboundedReceiver, UnboundedSender,
                error::{SendError, TryRecvError},
                unbounded_channel,
            },
        },
        task::{AbortHandle, block_in_place},
        time::{self, timeout},
    },
    webpki::ring::{
        ECDSA_P256_SHA256, ECDSA_P256_SHA384, ECDSA_P384_SHA256, ECDSA_P384_SHA384, ED25519,
        RSA_PKCS1_2048_8192_SHA256, RSA_PKCS1_2048_8192_SHA256_ABSENT_PARAMS,
        RSA_PKCS1_2048_8192_SHA384, RSA_PKCS1_2048_8192_SHA384_ABSENT_PARAMS,
        RSA_PKCS1_2048_8192_SHA512, RSA_PKCS1_2048_8192_SHA512_ABSENT_PARAMS,
        RSA_PSS_2048_8192_SHA256_LEGACY_KEY, RSA_PSS_2048_8192_SHA384_LEGACY_KEY,
        RSA_PSS_2048_8192_SHA512_LEGACY_KEY,
    },
};
