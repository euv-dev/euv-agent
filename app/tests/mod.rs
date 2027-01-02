mod a2a;
mod chat_timeline;
mod chat_ux_topology;
mod chrome_auto_hide;
mod common;
mod config_bundle;
mod coverage_and_layout_audit;
mod declarative_components;
mod distributed_notify_hotupdate;
mod dynamic_ui_render;
mod e2e_workflows;
mod ephemeral_remote_ui_privacy;
mod fullscreen_e2e;
mod guest_hot_swap;
mod guest_wasm_smoke;
mod history_multiselect;
mod i18n;
mod live_sync_qr_isolation;
mod media_paste_drop;
mod model_picker_remote_local;
mod overlay_layering;
mod palette_nl;
mod perf;
mod plugins_e2e;
mod privacy_export;
mod round8_features;
mod session_cli_parity;
mod state_v070;
mod storage_persistence;
mod subagent_and_ui_redesign;
mod theme_parity;
mod tool_approval;
mod ui_anomaly;
mod updater_rollback_recovery;
mod ux_duo_voice_call;
mod ux_mobile_polish;
mod ux_parity;
mod vision_live;
mod voice_call;
mod vscode_icons;
mod wave10;
mod wave11;
mod wave9;
mod web_boot;
mod web_runtime_parity;

#[cfg(unix)]
use std::os::unix::fs::{PermissionsExt, symlink};
#[cfg(target_os = "macos")]
use std::ptr::null_mut;

use std::{
    alloc::{GlobalAlloc, Layout, System},
    any::Any,
    cell::Cell,
    env, fs,
    io::{self, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    panic::panic_any,
    path::Path,
    process::{self, Command, Output},
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU64, Ordering},
        mpsc::{SendError, channel},
    },
    thread::{JoinHandle, sleep, spawn},
    time::{Duration, Instant},
};

use {
    euv_agent_session::{AgentSessionController, SessionBootOptions},
    euv_automation::{
        AutomationError, UiAnomalyAuditConfig, UiAnomalyAuditor, UiAnomalyFinding, UiAnomalyReport,
        UiAnomalySeverity, UiAutomator, UiSelector, UiTestReport, UiTestScript, UiTestStep,
    },
    serde_json::{Map, Value, from_str, json, to_string},
};

use super::*;
use common::r#fn::{
    init_test_git_repo, lock_ui_runtime, make_app_temp_dir, seed_sample_workspace,
    settle_app_animations,
};

thread_local! {
    static TEST_ALLOCATIONS: Cell<Option<usize>> = const { Cell::new(None) };
}

struct TestCountingAllocator;

unsafe impl GlobalAlloc for TestCountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record_test_allocation();
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record_test_allocation();
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record_test_allocation();
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static TEST_ALLOCATOR: TestCountingAllocator = TestCountingAllocator;

fn record_test_allocation() {
    TEST_ALLOCATIONS.with(|count: &Cell<Option<usize>>| {
        if let Some(value) = count.get() {
            let value: usize = value;
            count.set(Some(value.saturating_add(1)));
        }
    });
}

fn begin_test_allocations() {
    TEST_ALLOCATIONS.with(|count: &Cell<Option<usize>>| count.set(Some(0)));
}

fn end_test_allocations() -> usize {
    TEST_ALLOCATIONS.with(|count: &Cell<Option<usize>>| count.replace(None).unwrap_or(0))
}
