//! euv-agent-kernel
//!
//! Microkernel plugin SDK, O(1) capability registry with mandatory core lock
//! enforcement, synchronous event bus, and runtime dynamic plugin import engine
//! supporting native desktop, mobile, and WebAssembly targets.

mod dynamic_loader;
mod event_bus;
mod registry;
mod sdk;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {dynamic_loader::*, event_bus::*, registry::*, sdk::*};

#[cfg(all(test, not(target_arch = "wasm32")))]
use std::env;
use std::{
    collections::{BTreeMap, HashMap},
    ffi::OsStr,
    mem,
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    sync::Arc,
};
#[cfg(not(target_arch = "wasm32"))]
use std::{fs, io};

#[cfg(not(target_arch = "wasm32"))]
use serde_json::to_string_pretty;
use {
    euv_agent_protocol::*,
    lombok_macros::{CustomDebug, Data, New},
    serde_json::{Error, from_str},
};
