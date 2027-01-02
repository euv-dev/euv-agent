use super::*;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) static DAG_WORKER_POOL: OnceLock<DagWorkerPool> = OnceLock::new();
