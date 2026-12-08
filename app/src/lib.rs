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

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    boot::*, dynamic_renderer::*, i18n::*, icons::*, motion::*, pages::*, plugin_ui::*, state::*,
};

pub use {euv_agent_kernel::*, euv_agent_plugins::*};

#[cfg(target_arch = "wasm32")]
use euv_automation::install_wasm_ai_protocol_bridge;
#[cfg(target_arch = "wasm32")]
use js_sys::{Function, Object, Reflect};
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
use std::process::{Command, Output};
use std::{
    cell::{Cell, Ref, RefCell, RefMut},
    collections::{BTreeMap, BTreeSet, HashMap},
    f32::consts::PI,
    ffi::OsStr,
    fs,
    io::Read,
    path::{Path, PathBuf},
    rc::Rc,
    str::SplitWhitespace,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicU8, Ordering},
    },
};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    env,
    ffi::OsString,
    fs::{DirEntry, File},
    io::{self, BufReader, Write},
    process::{self, Child, ChildStdout, ExitStatus},
    sync::{
        atomic::{AtomicBool, AtomicU64},
        mpsc::{Receiver, RecvTimeoutError, SendError, Sender, TryRecvError, channel},
    },
    thread::{JoinHandle, spawn},
    time::{Duration, Instant},
};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
#[cfg(target_arch = "wasm32")]
use web_sys::{
    Document, DomRect, Element, Event, EventTarget, HtmlCanvasElement, HtmlElement, KeyboardEvent,
    MediaQueryList, WheelEvent, Window, window,
};
use {
    chrono::Local,
    euv::*,
    euv_agent_protocol::*,
    euv_agent_runtime::*,
    euv_ui::*,
    flate2::read::ZlibDecoder,
    lombok_macros::{CustomDebug, Data, New},
    serde_json::{Map, Value, from_str, json, to_string_pretty},
    tokio::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard},
};
