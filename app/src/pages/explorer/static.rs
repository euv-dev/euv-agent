use super::*;

/// Lazily decoded process-wide embedded `vscode-icons` theme bundle (zero `Mutex`, lock-free after init).
pub(crate) static EMBEDDED_VSCODE_ICONS_BUNDLE: OnceLock<AgentEmbeddedVscodeIconsBundle> =
    OnceLock::new();

/// Lazily decoded in-memory `VscodeIconTheme` decoded directly from `AGENT_VSCODE_ICONS_BUNDLE_BYTES` across Native, Web, and `guest-wasm` with zero filesystem I/O.
pub(crate) static IN_MEMORY_VSCODE_ICON_THEME: OnceLock<Arc<VscodeIconTheme>> = OnceLock::new();

/// Monotonic counter generating unique sibling temporary filenames during atomic SVG icon materialization.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static VSCODE_ICON_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Process-wide cache of SVG icon paths already materialized on disk to avoid redundant `stat` syscalls per render.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static MATERIALIZED_VSCODE_ICONS: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
