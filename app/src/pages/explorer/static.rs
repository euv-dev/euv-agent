use super::*;

/// Lazily decoded process-wide embedded `vscode-icons` theme bundle (zero `Mutex`, lock-free after init).
pub(crate) static EMBEDDED_VSCODE_ICONS_BUNDLE: OnceLock<AgentEmbeddedVscodeIconsBundle> =
    OnceLock::new();

/// Monotonic counter generating unique sibling temporary filenames during atomic SVG icon materialization.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static VSCODE_ICON_TMP_SEQ: AtomicU64 = AtomicU64::new(0);
