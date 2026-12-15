//! euv-agent-app
//!
//! Native cross-platform PC and Mobile Agent Client built with euv and euv-ui,
//! featuring zero built-in skills or prompts, mainstream progressive disclosure,
//! YOLO permission control, native dynamic AI UI rendering, Antigravity Swarm,
//! and bidirectional PC-mobile workspace interop.

mod boot;
mod dynamic_renderer;
mod i18n;
mod icons;
mod motion;
mod pages;
mod plugin_ui;
mod state;
mod web_runtime;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    boot::*, dynamic_renderer::*, i18n::*, icons::*, motion::*, pages::*, plugin_ui::*, state::*,
    web_runtime::*,
};

pub use {
    euv::safe_clamp_f32,
    euv_agent_kernel::*,
    euv_agent_plugins::*,
    euv_agent_runtime::{register_native_voice_bridge_hooks, register_native_voice_extended_hooks},
};

#[cfg(target_arch = "wasm32")]
use euv_automation::install_wasm_ai_protocol_bridge;
#[cfg(target_arch = "wasm32")]
use js_sys::{Array, ArrayBuffer, Function, Object, Promise, Reflect, Uint8Array};
#[cfg(target_arch = "wasm32")]
use serde_json::to_string;
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
use std::process::{Command, Output};
use std::{
    any::Any,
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
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    rc::Rc,
    slice,
    str::{Chars, SplitWhitespace, from_utf8},
    sync::{
        Arc, OnceLock,
        atomic::{AtomicU8, AtomicU64, Ordering},
    },
};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    collections::HashSet,
    env,
    ffi::OsString,
    fs::{DirEntry, File},
    io::{self, BufReader, Write},
    process::{self, Child, ChildStdout, ExitStatus},
    sync::{
        Mutex, PoisonError,
        atomic::AtomicBool,
        mpsc::{Receiver, RecvTimeoutError, SendError, Sender, TryRecvError, channel},
    },
    thread::{JoinHandle, spawn},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
#[cfg(any(target_os = "android", target_os = "ios"))]
use std::{fs::Metadata, thread::sleep};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_futures::{JsFuture, spawn_local};
#[cfg(target_arch = "wasm32")]
use web_sys::{
    AbortController, AnalyserNode, AudioBuffer, AudioBufferSourceNode, AudioContext,
    AudioContextState, AudioDestinationNode, AudioNode, AudioScheduledSourceNode, Blob,
    BlobPropertyBag, CanvasRenderingContext2d, Clipboard, Document, DomRect, Element, EventTarget,
    FileList, FileReader, Headers, HtmlAnchorElement, HtmlCanvasElement, HtmlElement,
    HtmlInputElement, HtmlVideoElement, ImageData, KeyboardEvent, MediaDevices, MediaQueryList,
    MediaStream, MediaStreamAudioSourceNode, MediaStreamConstraints, MediaStreamTrack, MouseEvent,
    Navigator, Node, Performance, ReadableStreamDefaultReader, Request, RequestInit, RequestMode,
    Response, SpeechSynthesis, SpeechSynthesisUtterance, SpeechSynthesisVoice, Storage, Url,
    WheelEvent, Window, window,
};
use {
    chrono::Local,
    euv::*,
    euv_agent_protocol::*,
    euv_agent_runtime::{safe_rwlock_read, safe_rwlock_write, *},
    euv_ui::*,
    flate2::read::ZlibDecoder,
    lombok_macros::{CustomDebug, Data, New},
    serde_json::{Error, Map, Value, from_str, json, to_string_pretty},
    tokio::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard},
};
