//! euv-agent-app
//!
//! Native cross-platform PC and Mobile Agent Client built with euv and euv-ui,
//! featuring zero built-in skills or prompts, mainstream progressive disclosure,
//! YOLO permission control, native dynamic AI UI rendering, Antigravity Swarm,
//! and bidirectional PC-mobile workspace interop.

mod boot;
mod dynamic_renderer;
mod guest;
mod i18n;
mod icons;
mod motion;
mod pages;
mod plugin_ui;
mod state;
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
mod web_runtime;

#[cfg(all(test, not(all(target_arch = "wasm32", feature = "guest-wasm"))))]
#[path = "../tests/mod.rs"]
mod tests;

#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub use web_runtime::*;
pub use {
    boot::*, dynamic_renderer::*, guest::*, i18n::*, icons::*, motion::*, pages::*, plugin_ui::*,
    state::*,
};

pub use {
    euv_agent_kernel::*,
    euv_agent_plugins::*,
    euv_agent_protocol::{
        FailedTurnResumeCheckpoint, PendingToolResumeState, ResolvedSessionConfig,
    },
    euv_agent_runtime::{QrCodeMatrix, VoiceEngineHandle},
    euv_agent_session::{CategorizedModelCatalog, CategorizedModelEntry},
};

#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
use chrono::Local;
#[cfg(not(target_arch = "wasm32"))]
use euv_agent_session::{NativeFsStorageHooks, SessionStorageHooks};
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
use euv_automation::VerifyProtocolReportV1;
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
use js_sys::{Array, ArrayBuffer, Function, Math, Object, Promise, Reflect, Uint8Array, global};
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
use std::collections::VecDeque;
#[cfg(any(target_os = "android", target_os = "ios"))]
use std::fs::Metadata;
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
use std::process::{Command, Output};
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
use std::str::Split;
#[cfg(not(target_arch = "wasm32"))]
use std::{
    any::Any,
    collections::HashSet,
    env,
    ffi::OsString,
    fs::{DirEntry, File},
    io::{self, BufReader, ErrorKind, Write},
    panic::{AssertUnwindSafe, catch_unwind},
    process::{self, Child, ChildStdout, ExitStatus},
    sync::{
        Mutex, PoisonError,
        mpsc::{Receiver, RecvTimeoutError, SendError, Sender, TryRecvError, channel},
    },
    thread::{JoinHandle, sleep, spawn},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use std::{
    borrow::Cow,
    cell::{Cell, Ref, RefCell, RefMut},
    cmp,
    collections::{BTreeMap, BTreeSet, HashMap, hash_map::DefaultHasher},
    f32::consts::{PI, TAU},
    ffi::OsStr,
    fmt::{self, Debug},
    fs,
    hash::{Hash, Hasher},
    io::Read,
    mem::take,
    path::{Path, PathBuf},
    rc::Rc,
    slice,
    str::{SplitN, SplitWhitespace, Utf8Error, from_utf8},
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering},
    },
};
#[cfg(target_os = "windows")]
use std::{ffi::c_void, ptr::null_mut};
#[cfg(target_os = "macos")]
use std::{
    ffi::{CStr, c_char, c_void},
    mem::transmute,
};
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
use wasm_bindgen_futures::{JsFuture, spawn_local};
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
use web_sys::{
    AbortController, AnalyserNode, AudioBuffer, AudioBufferSourceNode, AudioContext,
    AudioContextState, AudioDestinationNode, AudioNode, AudioScheduledSourceNode, Blob,
    BlobPropertyBag, CanvasRenderingContext2d, CloseEvent, Document, DomRect, Element, ErrorEvent,
    EventTarget, File, FileList, FileReader, Headers, HtmlAnchorElement, HtmlCanvasElement,
    HtmlElement, HtmlInputElement, HtmlVideoElement, ImageData, KeyboardEvent, MediaDevices,
    MediaQueryList, MediaStream, MediaStreamAudioSourceNode, MediaStreamConstraints,
    MediaStreamTrack, MessageEvent, MouseEvent, Navigator, Node, Performance,
    ReadableStreamDefaultReader, Request, RequestInit, RequestMode, Response, SpeechSynthesis,
    SpeechSynthesisUtterance, SpeechSynthesisVoice, Storage, Url, WebSocket, WheelEvent, Window,
    window,
};
use {
    euv::*,
    euv_agent_protocol::*,
    euv_agent_runtime::*,
    euv_agent_session::{
        SessionConfigResolver, SessionWorkspaceServices, SlashCommandRouter,
        SubagentTreeCoordinator, ThreadStorePersistence, WireHistoryBuilder,
    },
    euv_ui::*,
    flate2::read::ZlibDecoder,
    lombok_macros::{CustomDebug, Data, New},
    serde_json::{
        Error, Map, Value, from_str, from_value, json, to_string, to_string_pretty, to_value,
    },
    tokio::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard},
};
