mod common;
mod dynamic_ui_render;
mod e2e_workflows;
mod perf;
mod plugins_e2e;
mod theme_parity;
mod ui_anomaly;

use std::{
    env, fs, io,
    path::Path,
    process::{self, Command, Output},
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
    time::Instant,
};

use euv_automation::{UiAnomalyAuditConfig, UiAnomalyAuditor, UiAnomalyReport};

use super::*;
use common::r#fn::{init_test_git_repo, lock_ui_runtime, make_app_temp_dir, seed_sample_workspace};
