use super::*;

/// Process-wide async-safe write lock serializing `threads.json` persistence so background and shutdown writes never race.
pub(crate) static THREADS_IO_LOCK: OnceLock<RwLock<()>> = OnceLock::new();

/// Latest-wins pending `threads.json` snapshot drained by the single serialized background writer.
pub(crate) static THREADS_PENDING_WRITE: OnceLock<
    RwLock<Option<(PathBuf, PersistedThreadsBundle)>>,
> = OnceLock::new();

/// Tracks whether a serialized background `threads.json` writer thread is currently draining [`THREADS_PENDING_WRITE`].
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(target_os = "android"))]
pub(crate) static THREADS_WRITER_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Ensures the desktop `http-request` streaming handler is registered on `ReleaseUpdateController` once per process without overwriting native mobile handlers.
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub(crate) static RELEASE_HTTP_HANDLER_INIT: OnceLock<()> = OnceLock::new();
