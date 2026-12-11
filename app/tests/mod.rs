mod a2a;
mod chat_timeline;
mod chat_ux_topology;
mod chrome_auto_hide;
mod common;
mod config_bundle;
mod coverage_and_layout_audit;
mod declarative_components;
mod dynamic_ui_render;
mod e2e_workflows;
mod history_multiselect;
mod i18n;
mod live_sync_qr_isolation;
mod overlay_layering;
mod perf;
mod plugins_e2e;
mod privacy_export;
mod storage_persistence;
mod theme_parity;
mod tool_approval;
mod ui_anomaly;
mod ux_duo_voice_call;
mod ux_parity;
mod vision_live;
mod vscode_icons;
mod wave10;
mod wave11;
mod wave9;
mod web_boot;
mod web_runtime_parity;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use std::{
    any::Any,
    env, fs,
    io::{self, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    panic::panic_any,
    path::Path,
    process::{self, Command, Output},
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU64, Ordering},
        mpsc::SendError,
    },
    thread::sleep,
    time::{Duration, Instant},
};

use {
    euv_automation::{
        UiAnomalyAuditConfig, UiAnomalyAuditor, UiAnomalyFinding, UiAnomalyReport,
        UiAnomalySeverity,
    },
    serde_json::{Map, Value, from_str, json, to_string},
};

use super::*;
use common::r#fn::{
    init_test_git_repo, lock_ui_runtime, make_app_temp_dir, seed_sample_workspace,
    settle_app_animations,
};
