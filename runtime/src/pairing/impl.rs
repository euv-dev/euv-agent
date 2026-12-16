use super::*;

/// Module query and geometry helpers for [`QrCodeMatrix`].
impl QrCodeMatrix {
    /// Returns the side length of the square QR symbol in modules.
    ///
    /// # Returns
    ///
    /// - `usize` - Matrix width and height (`21 + 4 * (version - 1)`).
    #[must_use]
    pub fn size(&self) -> usize {
        self.get_size()
    }

    /// Returns whether the module at `(row, col)` is dark (`true`) or light (`false`).
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based row coordinate (`0..size`).
    /// - `usize` - Zero-based column coordinate (`0..size`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for a dark module, `false` for a light or out-of-bounds coordinate.
    #[must_use]
    pub fn module(&self, row: usize, col: usize) -> bool {
        let dim: usize = self.get_size();
        if row >= dim || col >= dim {
            return false;
        }
        self.get_modules()
            .get(row * dim + col)
            .copied()
            .unwrap_or(false)
    }

    /// Returns the ISO/IEC 18004 symbol version (`1..=12`) derived from matrix dimensions.
    ///
    /// # Returns
    ///
    /// - `usize` - QR version number, or `0` for an empty matrix.
    #[must_use]
    pub fn version(&self) -> usize {
        let dim: usize = self.get_size();
        if dim < 21 {
            return 0;
        }
        (dim - 17) / 4
    }
}

/// Static associated API wrappers on `QrCodeMatrix`.
impl QrCodeMatrix {
    /// Builds a LAN-reachable [`PeerPairingPayload`] for a local PC bridge listening on `bound_port`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Stable local PC device identifier.
    /// - `&str` - Human-readable PC display name (empty falls back to `detect_local_device_name()`).
    /// - `u16` - Bound TCP listening port of [`PeerBridgeServer`].
    /// - `&str` - Shared pairing bearer token.
    /// - `&str` - Active workspace display name.
    ///
    /// # Returns
    ///
    /// - `PeerPairingPayload` - Populated QR-ready pairing payload using detected LAN IPv4 or loopback fallback.
    #[must_use]
    pub fn build_local_pairing_payload(
        device_id: &str,
        device_name: &str,
        bound_port: u16,
        token: &str,
        workspace_name: &str,
    ) -> PeerPairingPayload {
        build_local_pairing_payload(device_id, device_name, bound_port, token, workspace_name)
    }

    /// Returns the current Unix epoch timestamp in seconds (`0` on WebAssembly).
    ///
    /// # Returns
    ///
    /// - `u64` - Whole seconds elapsed since `UNIX_EPOCH`.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn current_epoch_secs() -> u64 {
        current_pairing_epoch_secs()
    }

    /// Returns `0` on WebAssembly where `SystemTime::now` is unavailable.
    ///
    /// # Returns
    ///
    /// - `u64` - Always `0` on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn current_epoch_secs() -> u64 {
        current_pairing_epoch_secs()
    }

    /// Detects a friendly local host device name from environment variables with `"My PC"` fallback.
    ///
    /// # Returns
    ///
    /// - `String` - Non-empty local host display name.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn detect_local_device_name() -> String {
        detect_local_device_name()
    }

    /// Returns the default `"My PC"` device label on WebAssembly targets.
    ///
    /// # Returns
    ///
    /// - `String` - Default PC display name.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn detect_local_device_name() -> String {
        detect_local_device_name()
    }

    /// Encodes a UTF-8 string (such as an `euv-pair://v1?...` pairing URI) into a scannable ISO/IEC 18004 QR Code matrix.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 payload to encode into Byte-Mode QR modules.
    ///
    /// # Returns
    ///
    /// - `Result<QrCodeMatrix, String>` - Standards-compliant QR module matrix or capacity error.
    pub fn encode(data: &str) -> Result<QrCodeMatrix, String> {
        encode_qr_matrix(data)
    }

    /// Loads persisted paired PC profiles from `path`, returning an empty store when absent or unreadable.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Path to `paired_pcs.json`.
    ///
    /// # Returns
    ///
    /// - `PairedPcStore` - Loaded paired PC store.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn load_paired_pcs(path: &Path) -> PairedPcStore {
        load_paired_pcs(path)
    }

    /// Returns an empty paired PC store stub on WebAssembly targets.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Ignored store path on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `PairedPcStore` - Empty paired PC store.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn load_paired_pcs(path: &Path) -> PairedPcStore {
        load_paired_pcs(path)
    }

    /// Atomically persists `store` to `path` with owner-only `0o600` permissions on Unix platforms.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Destination `paired_pcs.json` path.
    /// - `&PairedPcStore` - Paired PC store payload to persist.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on durable atomic rename or error diagnostic.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_paired_pcs(path: &Path, store: &PairedPcStore) -> Result<(), String> {
        save_paired_pcs(path, store)
    }

    /// No-op paired PC store persistence stub on WebAssembly targets.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Ignored destination path on WebAssembly.
    /// - `&PairedPcStore` - Ignored store on WebAssembly.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Always `Ok(())` on WebAssembly.
    #[cfg(target_arch = "wasm32")]
    pub fn save_paired_pcs(path: &Path, store: &PairedPcStore) -> Result<(), String> {
        save_paired_pcs(path, store)
    }
}
