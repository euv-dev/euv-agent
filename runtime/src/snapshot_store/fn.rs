use super::*;

/// Returns the process-wide Tokio serialization lock protecting session snapshot file writes.
///
/// # Returns
///
/// - `&'static SnapshotIoLock` - Shared snapshot I/O lock.
#[cfg(not(target_arch = "wasm32"))]
fn snapshot_io_lock() -> &'static SnapshotIoLock {
    SNAPSHOT_IO_LOCK.get_or_init(|| RwLock::new(()))
}

/// Converts a thread identifier into a safe, bounded ASCII filename stem free of path separators.
///
/// # Arguments
///
/// - `&str` - Raw conversation thread identifier.
///
/// # Returns
///
/// - `String` - Sanitized filename stem suitable for `<snapshots_dir>/<stem>.json`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn sanitize_snapshot_thread_stem(thread_id: &str) -> String {
    let mut stem: String = String::with_capacity(thread_id.len().min(SNAPSHOT_MAX_STEM_LEN));
    for ch in thread_id.chars() {
        if stem.len() >= SNAPSHOT_MAX_STEM_LEN {
            break;
        }
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            stem.push(ch);
        } else {
            stem.push('_');
        }
    }
    let trimmed: &str = stem.trim_matches('_');
    if trimmed.is_empty() {
        SNAPSHOT_FALLBACK_THREAD_STEM.to_string()
    } else {
        trimmed.to_string()
    }
}

/// Computes the per-thread snapshot JSON file path inside `data_dir`.
///
/// # Arguments
///
/// - `&Path` - Persistent agent data directory (for example `~/.euv-agent`).
/// - `&str` - Conversation thread identifier.
///
/// # Returns
///
/// - `PathBuf` - Destination archive path `<data_dir>/snapshots/<sanitized_thread_id>.json`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn thread_snapshot_file_path(data_dir: &Path, thread_id: &str) -> PathBuf {
    let stem: String = sanitize_snapshot_thread_stem(thread_id);
    data_dir
        .join(SESSION_SNAPSHOTS_DIR_NAME)
        .join(format!("{stem}.{SNAPSHOT_FILE_EXT}"))
}

/// Returns a deterministic placeholder snapshot file path on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored data directory on WebAssembly.
/// - `&str` - Conversation thread identifier.
///
/// # Returns
///
/// - `PathBuf` - Relative virtual archive path.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn thread_snapshot_file_path(data_dir: &Path, thread_id: &str) -> PathBuf {
    data_dir.join(SESSION_SNAPSHOTS_DIR_NAME).join(thread_id)
}

/// Loads a [`SessionSnapshotBundle`] for `thread_id` with `.bak` fallback and corrupt-file quarantine.
///
/// # Arguments
///
/// - `&Path` - Persistent agent data directory.
/// - `&str` - Conversation thread identifier.
///
/// # Returns
///
/// - `SessionSnapshotBundle` - Loaded bundle, or an empty bundle when absent or unrecoverable.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_thread_snapshot_bundle(
    data_dir: &Path,
    thread_id: &str,
) -> SessionSnapshotBundle {
    let path: PathBuf = thread_snapshot_file_path(data_dir, thread_id);
    let _guard: RwLockReadGuard<'_, ()> = AgentSafeSync::rwlock_read(snapshot_io_lock());
    let empty: SessionSnapshotBundle = SessionSnapshotBundle::new(
        SESSION_SNAPSHOT_FILE_VERSION,
        thread_id.to_string(),
        Vec::new(),
    );
    let raw: String = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == ErrorKind::NotFound => return empty,
        Err(_) => return load_backup_snapshot_bundle(&path, empty),
    };
    if !raw.trim().is_empty()
        && let Ok(parsed) = from_str::<SessionSnapshotBundle>(&raw)
    {
        return parsed;
    }
    let recovered: SessionSnapshotBundle = load_backup_snapshot_bundle(&path, empty);
    let _: Option<PathBuf> = AgentConfigStore::quarantine_corrupt_file(&path);
    recovered
}

/// Attempts to load a sibling `.bak` snapshot bundle when the primary file is empty or corrupt.
///
/// # Arguments
///
/// - `&Path` - Primary snapshot archive path.
/// - `SessionSnapshotBundle` - Fallback empty bundle returned if backup is unavailable.
///
/// # Returns
///
/// - `SessionSnapshotBundle` - Recovered backup bundle or `fallback`.
#[cfg(not(target_arch = "wasm32"))]
fn load_backup_snapshot_bundle(
    primary_path: &Path,
    fallback: SessionSnapshotBundle,
) -> SessionSnapshotBundle {
    let bak_path: PathBuf = AgentConfigStore::backup_path_for(primary_path);
    if let Ok(bak_raw) = fs::read_to_string(&bak_path)
        && !bak_raw.trim().is_empty()
        && let Ok(parsed) = from_str::<SessionSnapshotBundle>(&bak_raw)
    {
        return parsed;
    }
    fallback
}

/// Returns an empty snapshot bundle stub on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored data directory on WebAssembly.
/// - `&str` - Conversation thread identifier.
///
/// # Returns
///
/// - `SessionSnapshotBundle` - Empty bundle.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn load_thread_snapshot_bundle(
    data_dir: &Path,
    thread_id: &str,
) -> SessionSnapshotBundle {
    let _: &Path = data_dir;
    SessionSnapshotBundle::new(
        SESSION_SNAPSHOT_FILE_VERSION,
        thread_id.to_string(),
        Vec::new(),
    )
}

/// Atomically writes `bundle` for `thread_id` with `.bak` rotation after enforcing bounded retention.
///
/// # Arguments
///
/// - `&Path` - Persistent agent data directory.
/// - `&SessionSnapshotBundle` - Snapshot bundle to persist.
/// - `usize` - Maximum number of newest snapshots to retain (`>= 1`).
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on durable commit or diagnostic error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save_thread_snapshot_bundle(
    data_dir: &Path,
    bundle: &SessionSnapshotBundle,
    max_keep: usize,
) -> Result<(), String> {
    let mut trimmed: SessionSnapshotBundle = bundle.clone();
    trimmed.set_version(SESSION_SNAPSHOT_FILE_VERSION);
    let cap: usize = max_keep.max(1);
    let len: usize = trimmed.get_snapshots().len();
    if len > cap {
        let drop_n: usize = len.saturating_sub(cap);
        trimmed.get_mut_snapshots().rotate_left(drop_n);
        trimmed.get_mut_snapshots().truncate(cap);
    }
    let payload: String = to_string(&trimmed).map_err(|err: Error| err.to_string())?;
    let path: PathBuf = thread_snapshot_file_path(data_dir, trimmed.get_thread_id());
    let _guard: RwLockWriteGuard<'_, ()> = AgentSafeSync::rwlock_write(snapshot_io_lock());
    AgentConfigStore::write_file_atomically(&path, payload.as_bytes(), None, true)
}

/// No-op snapshot persistence stub on WebAssembly targets (in-memory store lives in `app`).
///
/// # Arguments
///
/// - `&Path` - Ignored data directory on WebAssembly.
/// - `&SessionSnapshotBundle` - Ignored snapshot bundle on WebAssembly.
/// - `usize` - Ignored retention cap on WebAssembly.
///
/// # Returns
///
/// - `Result<(), String>` - Always `Ok(())`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn save_thread_snapshot_bundle(
    data_dir: &Path,
    bundle: &SessionSnapshotBundle,
    max_keep: usize,
) -> Result<(), String> {
    let _: (&Path, &SessionSnapshotBundle, usize) = (data_dir, bundle, max_keep);
    Ok(())
}

/// Sanitizes an optional user label and falls back to the trigger label or default label prefix.
///
/// # Arguments
///
/// - `&str` - Raw optional caller-supplied label.
/// - `SessionSnapshotTrigger` - Trigger classifying this snapshot.
/// - `usize` - One-based sequence hint used when generating a default label.
///
/// # Returns
///
/// - `String` - Normalized non-empty label capped at `SESSION_SNAPSHOT_LABEL_MAX_CHARS`.
#[must_use]
pub(crate) fn normalize_snapshot_label(
    raw_label: &str,
    trigger: SessionSnapshotTrigger,
    seq_hint: usize,
) -> String {
    let cleaned: String = raw_label
        .trim()
        .replace(['\r', '\n'], " ")
        .chars()
        .take(SESSION_SNAPSHOT_LABEL_MAX_CHARS)
        .collect::<String>()
        .trim()
        .to_string();
    if !cleaned.is_empty() {
        return cleaned;
    }
    if trigger.is_automatic() {
        return trigger.display_label().to_string();
    }
    format!("{SNAPSHOT_DEFAULT_LABEL_PREFIX} #{seq_hint}")
}

/// Resolves a snapshot selector (`"latest"`, exact ID, unique ID prefix, or 1-based newest-first index) against `snapshots` (oldest first).
///
/// # Arguments
///
/// - `&[SessionSnapshotRecord]` - Ordered snapshots (oldest first, newest last).
/// - `&str` - Selector text supplied by `/rollback` or `/snapshot delete`.
///
/// # Returns
///
/// - `Result<usize, String>` - Zero-based index into `snapshots` on match, or descriptive error.
pub(crate) fn resolve_snapshot_index(
    snapshots: &[SessionSnapshotRecord],
    selector: &str,
) -> Result<usize, String> {
    if snapshots.is_empty() {
        return Err(ERR_SNAPSHOT_NOT_FOUND.to_string());
    }
    let clean: &str = selector.trim().trim_start_matches('#');
    if clean.is_empty() || clean.eq_ignore_ascii_case(SNAPSHOT_SELECTOR_LATEST) {
        return Ok(snapshots.len().saturating_sub(1));
    }
    if let Some(pos) = snapshots
        .iter()
        .rposition(|item: &SessionSnapshotRecord| item.get_id().eq_ignore_ascii_case(clean))
    {
        return Ok(pos);
    }
    if let Ok(one_based) = clean.parse::<usize>()
        && one_based >= 1
        && one_based <= snapshots.len()
    {
        return Ok(snapshots.len().saturating_sub(one_based));
    }
    let clean_lc: String = clean.to_ascii_lowercase();
    let matches: Vec<usize> = snapshots
        .iter()
        .enumerate()
        .filter(|(_, item): &(usize, &SessionSnapshotRecord)| {
            item.get_id().to_ascii_lowercase().starts_with(&clean_lc)
        })
        .map(|(idx, _): (usize, &SessionSnapshotRecord)| idx)
        .collect();
    if matches.len() == 1 {
        return Ok(matches[0]);
    }
    if matches.len() > 1 {
        return Err(format!(
            "ambiguous snapshot selector `{selector}` matched {} snapshots",
            matches.len()
        ));
    }
    Err(format!("{ERR_SNAPSHOT_NOT_FOUND}: `{selector}`"))
}

/// Appends `record` to `thread_id`'s snapshot bundle in `data_dir`, enforcing `max_keep`, and saves atomically.
///
/// # Arguments
///
/// - `&Path` - Persistent agent data directory.
/// - `SessionSnapshotRecord` - Fully populated snapshot record to persist.
/// - `usize` - Maximum number of snapshots retained per thread.
///
/// # Returns
///
/// - `Result<SessionSnapshotBundle, String>` - Updated persisted bundle on success.
pub(crate) fn append_thread_snapshot(
    data_dir: &Path,
    mut record: SessionSnapshotRecord,
    max_keep: usize,
) -> Result<SessionSnapshotBundle, String> {
    let thread_id: String = record.get_thread_id().clone();
    let mut bundle: SessionSnapshotBundle = load_thread_snapshot_bundle(data_dir, &thread_id);
    let seq_hint: usize = bundle.get_snapshots().len().saturating_add(1);
    let norm_label: String =
        normalize_snapshot_label(record.get_label(), record.get_trigger(), seq_hint);
    record.set_label(norm_label);
    record.set_schema_version(SESSION_SNAPSHOT_SCHEMA_VERSION);
    bundle.get_mut_snapshots().push(record);
    let cap: usize = max_keep.max(1);
    let len: usize = bundle.get_snapshots().len();
    if len > cap {
        let drop_n: usize = len.saturating_sub(cap);
        bundle.get_mut_snapshots().rotate_left(drop_n);
        bundle.get_mut_snapshots().truncate(cap);
    }
    save_thread_snapshot_bundle(data_dir, &bundle, cap)?;
    Ok(bundle)
}

/// Removes the snapshot selected by `selector` from `thread_id`'s archive and persists atomically.
///
/// # Arguments
///
/// - `&Path` - Persistent agent data directory.
/// - `&str` - Conversation thread identifier.
/// - `&str` - Snapshot ID, prefix, `"latest"`, or 1-based newest-first index.
///
/// # Returns
///
/// - `Result<(SessionSnapshotRecord, SessionSnapshotBundle), String>` - Removed snapshot and updated bundle.
pub(crate) fn delete_thread_snapshot(
    data_dir: &Path,
    thread_id: &str,
    selector: &str,
) -> Result<(SessionSnapshotRecord, SessionSnapshotBundle), String> {
    let mut bundle: SessionSnapshotBundle = load_thread_snapshot_bundle(data_dir, thread_id);
    let idx: usize = resolve_snapshot_index(bundle.get_snapshots(), selector)?;
    let removed: SessionSnapshotRecord = bundle.get_mut_snapshots().remove(idx);
    save_thread_snapshot_bundle(data_dir, &bundle, MAX_SESSION_SNAPSHOTS_PER_THREAD)?;
    Ok((removed, bundle))
}
