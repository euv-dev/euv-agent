use super::*;

/// Static associated API wrappers on [`SessionSnapshotStore`].
impl SessionSnapshotStore {
    /// Returns the per-thread snapshot JSON file path inside `data_dir`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Persistent agent data directory.
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Destination archive path for `thread_id`.
    #[must_use]
    pub fn file_path_for_thread(data_dir: &Path, thread_id: &str) -> PathBuf {
        thread_snapshot_file_path(data_dir, thread_id)
    }

    /// Loads the persisted [`SessionSnapshotBundle`] for `thread_id` with `.bak` fallback and quarantine recovery.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Persistent agent data directory.
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `SessionSnapshotBundle` - Loaded bundle (or empty bundle when absent).
    #[must_use]
    pub fn load_bundle(data_dir: &Path, thread_id: &str) -> SessionSnapshotBundle {
        load_thread_snapshot_bundle(data_dir, thread_id)
    }

    /// Atomically persists `bundle` enforcing at most `max_keep` retained snapshots with `.bak` rotation.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Persistent agent data directory.
    /// - `&SessionSnapshotBundle` - Snapshot bundle to commit.
    /// - `usize` - Maximum number of newest snapshots to retain.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on commit or descriptive error.
    pub fn save_bundle(
        data_dir: &Path,
        bundle: &SessionSnapshotBundle,
        max_keep: usize,
    ) -> Result<(), String> {
        save_thread_snapshot_bundle(data_dir, bundle, max_keep)
    }

    /// Appends `record` to its owning thread's archive, normalizes its label, enforces retention, and commits atomically.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Persistent agent data directory.
    /// - `SessionSnapshotRecord` - Snapshot record to append.
    /// - `usize` - Maximum number of snapshots to retain per thread.
    ///
    /// # Returns
    ///
    /// - `Result<SessionSnapshotBundle, String>` - Updated persisted bundle.
    pub fn append(
        data_dir: &Path,
        record: SessionSnapshotRecord,
        max_keep: usize,
    ) -> Result<SessionSnapshotBundle, String> {
        append_thread_snapshot(data_dir, record, max_keep)
    }

    /// Deletes the snapshot matched by `selector` from `thread_id`'s archive and saves atomically.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Persistent agent data directory.
    /// - `&str` - Conversation thread identifier.
    /// - `&str` - Snapshot ID, unique prefix, `"latest"`, or 1-based newest-first index.
    ///
    /// # Returns
    ///
    /// - `Result<(SessionSnapshotRecord, SessionSnapshotBundle), String>` - Removed record and remaining bundle.
    pub fn delete(
        data_dir: &Path,
        thread_id: &str,
        selector: &str,
    ) -> Result<(SessionSnapshotRecord, SessionSnapshotBundle), String> {
        delete_thread_snapshot(data_dir, thread_id, selector)
    }

    /// Resolves a snapshot selector (`"latest"`, exact ID, unique prefix, or 1-based newest-first index) into a slice index.
    ///
    /// # Arguments
    ///
    /// - `&[SessionSnapshotRecord]` - Ordered snapshots (oldest first).
    /// - `&str` - Selector string.
    ///
    /// # Returns
    ///
    /// - `Result<usize, String>` - Zero-based index into `snapshots` or descriptive error.
    pub fn resolve_index(
        snapshots: &[SessionSnapshotRecord],
        selector: &str,
    ) -> Result<usize, String> {
        resolve_snapshot_index(snapshots, selector)
    }

    /// Normalizes a snapshot label, substituting a trigger or default numbered label when blank.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw optional label text.
    /// - `SessionSnapshotTrigger` - Trigger kind.
    /// - `usize` - One-based sequence hint.
    ///
    /// # Returns
    ///
    /// - `String` - Normalized label string.
    #[must_use]
    pub fn normalize_label(
        raw_label: &str,
        trigger: SessionSnapshotTrigger,
        seq_hint: usize,
    ) -> String {
        normalize_snapshot_label(raw_label, trigger, seq_hint)
    }
}
