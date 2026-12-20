//! euv-agent-app
//!
//! Native cross-platform PC and Mobile Agent Client built with euv and euv-ui,
//! featuring zero built-in skills or prompts, mainstream progressive disclosure,
//! YOLO permission control, native dynamic AI UI rendering, Antigravity Swarm,
//! and bidirectional PC-mobile workspace interop.

#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
mod boot;
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
mod dynamic_renderer;
mod guest;
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
mod i18n;
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
mod icons;
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
mod motion;
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
mod pages;
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
mod plugin_ui;
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
mod state;
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
mod web_runtime;

#[cfg(all(test, not(all(target_arch = "wasm32", feature = "guest-wasm"))))]
#[path = "../tests/mod.rs"]
mod tests;

pub use guest::*;
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub use {
    boot::*, dynamic_renderer::*, i18n::*, icons::*, motion::*, pages::*, plugin_ui::*, state::*,
    web_runtime::*,
};

#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub use {euv_agent_kernel::*, euv_agent_plugins::*, euv_agent_runtime::VoiceEngineHandle};

#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
use euv_automation::VerifyProtocolReportV1;
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
use js_sys::{Array, ArrayBuffer, Function, Object, Promise, Reflect, Uint8Array};
#[cfg(any(target_os = "android", target_os = "ios"))]
use std::fs::Metadata;
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
use std::process::{Command, Output};
#[cfg(any(test, all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
use std::str::Split;
use std::str::{Utf8Error, from_utf8};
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
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
use std::{
    borrow::Cow,
    cell::{Cell, Ref, RefCell, RefMut},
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
    str::SplitWhitespace,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering},
    },
};
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
use wasm_bindgen_futures::{JsFuture, spawn_local};
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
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
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
use {
    chrono::Local,
    euv_agent_protocol::*,
    euv_agent_runtime::*,
    flate2::read::ZlibDecoder,
    lombok_macros::{CustomDebug, New},
    serde_json::{Error, Map, Value, from_str, json, to_string, to_string_pretty},
    tokio::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard},
};
use {
    euv::{PointerEvent, *},
    euv_ui::*,
    lombok_macros::Data,
};
