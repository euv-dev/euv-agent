use super::*;

/// Returns the per-thread sharded Tokio lock protecting session snapshot and transcript file I/O.
///
/// # Arguments
///
/// - `&str` - Conversation thread identifier mapped deterministically to a lock shard.
///
/// # Returns
///
/// - `&'static SnapshotIoLock` - Per-thread shard I/O lock.
#[cfg(not(target_arch = "wasm32"))]
fn snapshot_io_lock_for_thread(thread_id: &str) -> &'static SnapshotIoLock {
    let shards: &SnapshotIoLockShards =
        SNAPSHOT_IO_LOCK_TABLE.get_or_init(|| from_fn(|_: usize| RwLock::new(())));
    let stem: String = sanitize_snapshot_thread_stem(thread_id);
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in stem.as_bytes().iter() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    &shards[(hash as usize) % SNAPSHOT_IO_LOCK_SHARDS]
}

/// Returns the dedicated Tokio lock protecting cross-session `experience.eng` ledger I/O.
///
/// # Returns
///
/// - `&'static SnapshotIoLock` - Shared experience ledger I/O lock.
#[cfg(not(target_arch = "wasm32"))]
fn experience_io_lock() -> &'static SnapshotIoLock {
    EXPERIENCE_IO_LOCK.get_or_init(|| RwLock::new(()))
}

/// Returns the process-wide cached NDJSON transcript tail metadata table.
///
/// # Returns
///
/// - `&'static TranscriptTailCache` - Cached `(file_len, seg_count, max_seg_num, last_end_turn)` table.
#[cfg(not(target_arch = "wasm32"))]
fn transcript_tail_cache() -> &'static TranscriptTailCache {
    TRANSCRIPT_TAIL_CACHE.get_or_init(|| RwLock::new(HashMap::new()))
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
fn load_thread_snapshot_bundle_unlocked(data_dir: &Path, thread_id: &str) -> SessionSnapshotBundle {
    let path: PathBuf = thread_snapshot_file_path(data_dir, thread_id);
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
    let _guard: RwLockReadGuard<'_, ()> =
        AgentSafeSync::rwlock_read(snapshot_io_lock_for_thread(thread_id));
    load_thread_snapshot_bundle_unlocked(data_dir, thread_id)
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
fn save_thread_snapshot_bundle_unlocked(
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
    AgentConfigStore::write_file_atomically(&path, payload.as_bytes(), None, true)
}

/// Persists `bundle` atomically while holding its per-thread shard write lock.
///
/// # Arguments
///
/// - `&Path` - Persistent agent data directory.
/// - `&SessionSnapshotBundle` - Snapshot bundle to persist.
/// - `usize` - Maximum number of snapshots retained per thread.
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
    let _guard: RwLockWriteGuard<'_, ()> =
        AgentSafeSync::rwlock_write(snapshot_io_lock_for_thread(bundle.get_thread_id()));
    save_thread_snapshot_bundle_unlocked(data_dir, bundle, max_keep)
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
    #[cfg(not(target_arch = "wasm32"))]
    let _guard: RwLockWriteGuard<'_, ()> =
        AgentSafeSync::rwlock_write(snapshot_io_lock_for_thread(&thread_id));
    #[cfg(not(target_arch = "wasm32"))]
    let mut bundle: SessionSnapshotBundle =
        load_thread_snapshot_bundle_unlocked(data_dir, &thread_id);
    #[cfg(target_arch = "wasm32")]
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
    #[cfg(not(target_arch = "wasm32"))]
    save_thread_snapshot_bundle_unlocked(data_dir, &bundle, cap)?;
    #[cfg(target_arch = "wasm32")]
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
    #[cfg(not(target_arch = "wasm32"))]
    let _guard: RwLockWriteGuard<'_, ()> =
        AgentSafeSync::rwlock_write(snapshot_io_lock_for_thread(thread_id));
    #[cfg(not(target_arch = "wasm32"))]
    let mut bundle: SessionSnapshotBundle =
        load_thread_snapshot_bundle_unlocked(data_dir, thread_id);
    #[cfg(target_arch = "wasm32")]
    let mut bundle: SessionSnapshotBundle = load_thread_snapshot_bundle(data_dir, thread_id);
    let idx: usize = resolve_snapshot_index(bundle.get_snapshots(), selector)?;
    let removed: SessionSnapshotRecord = bundle.get_mut_snapshots().remove(idx);
    #[cfg(not(target_arch = "wasm32"))]
    save_thread_snapshot_bundle_unlocked(data_dir, &bundle, MAX_SESSION_SNAPSHOTS_PER_THREAD)?;
    #[cfg(target_arch = "wasm32")]
    save_thread_snapshot_bundle(data_dir, &bundle, MAX_SESSION_SNAPSHOTS_PER_THREAD)?;
    Ok((removed, bundle))
}

/// Computes the per-thread archived transcript JSON file path inside `data_dir`.
///
/// # Arguments
///
/// - `&Path` - Persistent agent data directory.
/// - `&str` - Conversation thread identifier.
///
/// # Returns
///
/// - `PathBuf` - Destination path `<data_dir>/transcripts/<sanitized_thread_id>.json`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn thread_transcript_file_path(data_dir: &Path, thread_id: &str) -> PathBuf {
    let stem: String = sanitize_snapshot_thread_stem(thread_id);
    data_dir
        .join(TRANSCRIPT_ARCHIVES_DIR_NAME)
        .join(format!("{stem}.{SNAPSHOT_FILE_EXT}"))
}

/// Returns a deterministic placeholder archived transcript path on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored data directory on WebAssembly.
/// - `&str` - Conversation thread identifier.
///
/// # Returns
///
/// - `PathBuf` - Virtual archive path.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn thread_transcript_file_path(data_dir: &Path, thread_id: &str) -> PathBuf {
    data_dir.join(TRANSCRIPT_ARCHIVES_DIR_NAME).join(thread_id)
}

/// Converts protocol [`LlmChatMessage`] entries into [`ArchivedTranscriptEntry`] records starting at `base_turn`.
///
/// # Arguments
///
/// - `&[LlmChatMessage]` - Ordered pre-compaction messages to archive.
/// - `usize` - Starting zero-based turn index.
///
/// # Returns
///
/// - `Vec<ArchivedTranscriptEntry>` - Converted archive entries.
#[must_use]
pub(crate) fn transcript_entries_from_llm_messages(
    messages: &[LlmChatMessage],
    base_turn: usize,
) -> Vec<ArchivedTranscriptEntry> {
    messages
        .iter()
        .enumerate()
        .map(|(offset, msg): (usize, &LlmChatMessage)| {
            let role_str: &str = match msg.get_role() {
                LlmMessageRole::User => TRANSCRIPT_ROLE_USER,
                LlmMessageRole::Assistant => TRANSCRIPT_ROLE_ASSISTANT,
                LlmMessageRole::Tool => TRANSCRIPT_ROLE_TOOL,
                LlmMessageRole::System => TRANSCRIPT_ROLE_SYSTEM,
            };
            ArchivedTranscriptEntry::new(
                base_turn.saturating_add(offset),
                role_str.to_string(),
                role_str.to_string(),
                String::new(),
                msg.get_content().clone(),
            )
        })
        .collect()
}

/// Formats the canonical one-line pointer appended to compaction summaries referencing an archived segment.
///
/// # Arguments
///
/// - `&ArchivedTranscriptSegment` - Persisted pre-compaction segment.
///
/// # Returns
///
/// - `String` - Concise retrieval pointer naming `segment_id` and inclusive turn range.
#[must_use]
pub(crate) fn format_transcript_archive_pointer(segment: &ArchivedTranscriptSegment) -> String {
    format!(
        "Archived transcript segment `{}` (turns {}..={}; retrieve with `transcript_search` or `transcript_read`).",
        segment.get_segment_id(),
        segment.get_start_turn(),
        segment.get_end_turn(),
    )
}

/// Parses either a legacy monolithic JSON [`ArchivedTranscriptBundle`] or an append-only NDJSON segment stream.
///
/// # Arguments
///
/// - `&str` - Raw UTF-8 archive file contents.
/// - `&str` - Thread identifier used for NDJSON bundle assembly.
///
/// # Returns
///
/// - `ArchivedTranscriptBundle` - Parsed transcript archive bundle.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn parse_archived_transcript_contents(raw: &str, thread_id: &str) -> ArchivedTranscriptBundle {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return ArchivedTranscriptBundle::new(
            ARCHIVED_TRANSCRIPT_SCHEMA_VERSION,
            thread_id.to_string(),
            Vec::new(),
        );
    }
    if trimmed.starts_with(TRANSCRIPT_LEGACY_BUNDLE_PREFIX)
        && let Ok(parsed) = from_str::<ArchivedTranscriptBundle>(trimmed)
    {
        return parsed;
    }
    let mut segments: Vec<ArchivedTranscriptSegment> = Vec::new();
    for line in trimmed.lines() {
        let clean: &str = line.trim();
        if clean.is_empty() {
            continue;
        }
        if let Ok(seg) = from_str::<ArchivedTranscriptSegment>(clean) {
            segments.push(seg);
        }
    }
    if segments.is_empty()
        && let Ok(parsed) = from_str::<ArchivedTranscriptBundle>(trimmed)
    {
        return parsed;
    }
    ArchivedTranscriptBundle::new(
        ARCHIVED_TRANSCRIPT_SCHEMA_VERSION,
        thread_id.to_string(),
        segments,
    )
}

/// Loads the archived pre-compaction transcript bundle for `thread_id` supporting both NDJSON and legacy JSON bundles.
///
/// # Arguments
///
/// - `&Path` - Persistent agent data directory.
/// - `&str` - Conversation thread identifier.
///
/// # Returns
///
/// - `ArchivedTranscriptBundle` - Loaded or empty transcript archive bundle.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_archived_transcript_bundle(
    data_dir: &Path,
    thread_id: &str,
) -> ArchivedTranscriptBundle {
    let path: PathBuf = thread_transcript_file_path(data_dir, thread_id);
    let _guard: RwLockReadGuard<'_, ()> =
        AgentSafeSync::rwlock_read(snapshot_io_lock_for_thread(thread_id));
    let Ok(raw) = fs::read_to_string(&path) else {
        return ArchivedTranscriptBundle::new(
            ARCHIVED_TRANSCRIPT_SCHEMA_VERSION,
            thread_id.to_string(),
            Vec::new(),
        );
    };
    parse_archived_transcript_contents(&raw, thread_id)
}

/// Returns an empty archived transcript bundle stub on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored data directory on WebAssembly.
/// - `&str` - Conversation thread identifier.
///
/// # Returns
///
/// - `ArchivedTranscriptBundle` - Empty bundle.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn load_archived_transcript_bundle(
    data_dir: &Path,
    thread_id: &str,
) -> ArchivedTranscriptBundle {
    let _: &Path = data_dir;
    ArchivedTranscriptBundle::new(
        ARCHIVED_TRANSCRIPT_SCHEMA_VERSION,
        thread_id.to_string(),
        Vec::new(),
    )
}

/// Appends `entries` as a new numbered [`ArchivedTranscriptSegment`] for `thread_id`, enforcing retention and committing atomically.
///
/// # Arguments
///
/// - `&Path` - Persistent agent data directory.
/// - `&str` - Conversation thread identifier.
/// - `&str` - Compaction trigger label.
/// - `Vec<ArchivedTranscriptEntry>` - Non-empty ordered turns archived before compaction.
/// - `u64` - Unix epoch timestamp in milliseconds.
///
/// # Returns
///
/// - `Result<ArchivedTranscriptSegment, String>` - Newly persisted segment or descriptive error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn append_archived_transcript_segment(
    data_dir: &Path,
    thread_id: &str,
    trigger: &str,
    mut entries: Vec<ArchivedTranscriptEntry>,
    now_epoch_ms: u64,
) -> Result<ArchivedTranscriptSegment, String> {
    if entries.is_empty() {
        return Err(ERR_TRANSCRIPT_EMPTY_SEGMENT.to_string());
    }
    let clean_tid: &str = if thread_id.trim().is_empty() {
        DEFAULT_TRANSCRIPT_THREAD_ID
    } else {
        thread_id.trim()
    };
    let path: PathBuf = thread_transcript_file_path(data_dir, clean_tid);
    let _guard: RwLockWriteGuard<'_, ()> =
        AgentSafeSync::rwlock_write(snapshot_io_lock_for_thread(clean_tid));
    let existing_len: Option<u64> = fs::metadata(&path).ok().map(|m: Metadata| m.len());
    let cached_tail: Option<(u64, usize, usize, usize)> = {
        let cache_guard: RwLockReadGuard<'_, HashMap<PathBuf, (u64, usize, usize, usize)>> =
            AgentSafeSync::rwlock_read(transcript_tail_cache());
        cache_guard.get(&path).copied()
    };
    if let (Some(disk_len), Some((cached_len, seg_count, max_seg_num, last_end_turn))) =
        (existing_len, cached_tail)
        && disk_len == cached_len
        && seg_count < MAX_TRANSCRIPT_SEGMENTS_PER_THREAD
    {
        let next_num: usize = max_seg_num.saturating_add(1);
        let start_turn: usize = if seg_count == 0 {
            0
        } else {
            last_end_turn.saturating_add(1)
        };
        for (idx, entry) in entries.iter_mut().enumerate() {
            let _: &mut ArchivedTranscriptEntry =
                entry.set_turn_index(start_turn.saturating_add(idx));
        }
        let end_turn: usize = start_turn.saturating_add(entries.len().saturating_sub(1));
        let segment: ArchivedTranscriptSegment = ArchivedTranscriptSegment::new(
            format!("{TRANSCRIPT_SEGMENT_ID_PREFIX}{next_num}"),
            clean_tid.to_string(),
            now_epoch_ms,
            trigger.to_string(),
            start_turn,
            end_turn,
            entries,
        );
        let mut line: String = to_string(&segment).map_err(|err: Error| err.to_string())?;
        line.push('\n');
        if let Some(parent) = path.parent() {
            let _: io::Result<()> = fs::create_dir_all(parent);
        }
        let mut file: File = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|err: io::Error| err.to_string())?;
        file.write_all(line.as_bytes())
            .map_err(|err: io::Error| err.to_string())?;
        let new_len: u64 = disk_len.saturating_add(line.len() as u64);
        let mut cache_guard: RwLockWriteGuard<'_, HashMap<PathBuf, (u64, usize, usize, usize)>> =
            AgentSafeSync::rwlock_write(transcript_tail_cache());
        let _: Option<(u64, usize, usize, usize)> =
            cache_guard.insert(path, (new_len, seg_count + 1, next_num, end_turn));
        return Ok(segment);
    }
    let mut bundle: ArchivedTranscriptBundle = fs::read_to_string(&path)
        .ok()
        .map(|raw: String| parse_archived_transcript_contents(&raw, clean_tid))
        .unwrap_or_else(|| {
            ArchivedTranscriptBundle::new(
                ARCHIVED_TRANSCRIPT_SCHEMA_VERSION,
                clean_tid.to_string(),
                Vec::new(),
            )
        });
    let next_num: usize = bundle
        .get_segments()
        .iter()
        .filter_map(|seg: &ArchivedTranscriptSegment| {
            seg.get_segment_id()
                .strip_prefix(TRANSCRIPT_SEGMENT_ID_PREFIX)
                .and_then(|num: &str| num.parse::<usize>().ok())
        })
        .max()
        .unwrap_or(0)
        .saturating_add(1);
    let start_turn: usize = bundle
        .get_segments()
        .last()
        .map_or(0, |seg: &ArchivedTranscriptSegment| {
            seg.get_end_turn().saturating_add(1)
        });
    for (idx, entry) in entries.iter_mut().enumerate() {
        let _: &mut ArchivedTranscriptEntry = entry.set_turn_index(start_turn.saturating_add(idx));
    }
    let end_turn: usize = start_turn.saturating_add(entries.len().saturating_sub(1));
    let segment: ArchivedTranscriptSegment = ArchivedTranscriptSegment::new(
        format!("{TRANSCRIPT_SEGMENT_ID_PREFIX}{next_num}"),
        clean_tid.to_string(),
        now_epoch_ms,
        trigger.to_string(),
        start_turn,
        end_turn,
        entries,
    );
    bundle.set_version(ARCHIVED_TRANSCRIPT_SCHEMA_VERSION);
    bundle.get_mut_segments().push(segment.clone());
    let len: usize = bundle.get_segments().len();
    if len > MAX_TRANSCRIPT_SEGMENTS_PER_THREAD {
        let drop_n: usize = len.saturating_sub(MAX_TRANSCRIPT_SEGMENTS_PER_THREAD);
        bundle.get_mut_segments().rotate_left(drop_n);
        bundle
            .get_mut_segments()
            .truncate(MAX_TRANSCRIPT_SEGMENTS_PER_THREAD);
    }
    let mut ndjson: String = String::new();
    for seg in bundle.get_segments().iter() {
        let encoded: String = to_string(seg).map_err(|err: Error| err.to_string())?;
        ndjson.push_str(&encoded);
        ndjson.push('\n');
    }
    AgentConfigStore::write_file_atomically(&path, ndjson.as_bytes(), None, true)?;
    let mut cache_guard: RwLockWriteGuard<'_, HashMap<PathBuf, (u64, usize, usize, usize)>> =
        AgentSafeSync::rwlock_write(transcript_tail_cache());
    let _: Option<(u64, usize, usize, usize)> = cache_guard.insert(
        path,
        (
            ndjson.len() as u64,
            bundle.get_segments().len(),
            next_num,
            end_turn,
        ),
    );
    Ok(segment)
}

/// No-op transcript archive append stub on WebAssembly targets.
///
/// # Arguments
///
/// - `&Path` - Ignored data directory on WebAssembly.
/// - `&str` - Conversation thread identifier.
/// - `&str` - Compaction trigger label.
/// - `Vec<ArchivedTranscriptEntry>` - Ordered turns.
/// - `u64` - Unix epoch timestamp in milliseconds.
///
/// # Returns
///
/// - `Result<ArchivedTranscriptSegment, String>` - In-memory segment without filesystem persistence.
#[cfg(target_arch = "wasm32")]
pub(crate) fn append_archived_transcript_segment(
    data_dir: &Path,
    thread_id: &str,
    trigger: &str,
    entries: Vec<ArchivedTranscriptEntry>,
    now_epoch_ms: u64,
) -> Result<ArchivedTranscriptSegment, String> {
    let _: &Path = data_dir;
    if entries.is_empty() {
        return Err(ERR_TRANSCRIPT_EMPTY_SEGMENT.to_string());
    }
    let end_turn: usize = entries.len().saturating_sub(1);
    Ok(ArchivedTranscriptSegment::new(
        TRANSCRIPT_WASM_SEGMENT_ID.to_string(),
        thread_id.to_string(),
        now_epoch_ms,
        trigger.to_string(),
        0,
        end_turn,
        entries,
    ))
}

/// Extracts a bounded UTF-8-safe snippet from `content` centered around the first ASCII-case-insensitive match of `query_lc`.
///
/// # Arguments
///
/// - `&str` - Full archived message text.
/// - `&str` - Lowercased ASCII query string.
/// - `usize` - Maximum snippet character count.
///
/// # Returns
///
/// - `String` - Centered snippet bounded by `max_chars` (plus ellipses when trimmed).
#[must_use]
fn extract_transcript_snippet(content: &str, query_lc: &str, max_chars: usize) -> String {
    let total_chars: usize = content.chars().count();
    if total_chars <= max_chars {
        return content.to_string();
    }
    let content_lc: String = content.to_ascii_lowercase();
    let hit_char: usize = if !query_lc.is_empty()
        && let Some(byte_pos) = content_lc.find(query_lc)
    {
        content[..byte_pos].chars().count()
    } else {
        0
    };
    let half: usize = max_chars / 2;
    let start_char: usize = hit_char.saturating_sub(half).min(total_chars - max_chars);
    let end_char: usize = start_char.saturating_add(max_chars).min(total_chars);
    let start_byte: usize = content
        .char_indices()
        .nth(start_char)
        .map(|(idx, _): (usize, char)| idx)
        .unwrap_or(0);
    let end_byte: usize = content
        .char_indices()
        .nth(end_char)
        .map(|(idx, _): (usize, char)| idx)
        .unwrap_or(content.len());
    let prefix: &str = if start_char > 0 { COORD_ELLIPSIS } else { "" };
    let suffix: &str = if end_char < total_chars {
        COORD_ELLIPSIS
    } else {
        ""
    };
    format!("{prefix}{}{suffix}", &content[start_byte..end_byte])
}

/// Searches `bundle` using Okapi BM25 (`score_weighted_texts_bm25`, EN/CJK) plus exact substring boost, returning bounded ranked hits.
///
/// # Arguments
///
/// - `&ArchivedTranscriptBundle` - Per-thread archived transcript bundle.
/// - `&str` - Search query text.
/// - `Option<&str>` - Optional `segment_id` filter restricting results to one segment.
/// - `usize` - Maximum hit count (`0` defaults to `TRANSCRIPT_SEARCH_DEFAULT_LIMIT`).
///
/// # Returns
///
/// - `Vec<TranscriptSearchHit>` - Ranked hits sorted deterministically by score descending, turn index ascending.
#[must_use]
pub(crate) fn search_archived_transcript(
    bundle: &ArchivedTranscriptBundle,
    query: &str,
    segment_filter: Option<&str>,
    limit: usize,
) -> Vec<TranscriptSearchHit> {
    let trimmed_query: &str = query.trim();
    if trimmed_query.is_empty() {
        return Vec::new();
    }
    let clean_seg: Option<&str> = segment_filter
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty());
    let mut flat: Vec<(&str, &ArchivedTranscriptEntry)> = Vec::new();
    let mut docs: Vec<Vec<(&str, f64)>> = Vec::new();
    for seg in bundle.get_segments().iter() {
        if let Some(target_seg) = clean_seg
            && seg.get_segment_id().as_str() != target_seg
        {
            continue;
        }
        for entry in seg.get_entries().iter() {
            flat.push((seg.get_segment_id().as_str(), entry));
            docs.push(vec![(
                entry.get_content().as_str(),
                TRANSCRIPT_BM25_CONTENT_WEIGHT,
            )]);
        }
    }
    if flat.is_empty() {
        return Vec::new();
    }
    let mut scores: BTreeMap<usize, f64> = BTreeMap::new();
    for (idx, score) in score_weighted_texts_bm25(&docs, trimmed_query).into_iter() {
        let _: Option<f64> = scores.insert(idx, score);
    }
    let query_lc: String = trimmed_query.to_ascii_lowercase();
    for (idx, (_, entry)) in flat.iter().enumerate() {
        if entry.get_content().to_ascii_lowercase().contains(&query_lc) {
            let slot: &mut f64 = scores.entry(idx).or_insert(0.0);
            *slot += TRANSCRIPT_EXACT_MATCH_BOOST;
        }
    }
    let cap: usize = if limit == 0 {
        TRANSCRIPT_SEARCH_DEFAULT_LIMIT
    } else {
        limit.clamp(1, TRANSCRIPT_SEARCH_MAX_LIMIT)
    };
    let best_bm25_score: f64 = scores.values().copied().fold(0.0_f64, f64::max);
    if scores.is_empty() || best_bm25_score < TRANSCRIPT_BM25_WEAK_SCORE_THRESHOLD {
        let mut router: SparseIndexRouter = SparseIndexRouter::new();
        for (idx, (_, entry)) in flat.iter().enumerate() {
            let slot_id: String = idx.to_string();
            router.upsert(&slot_id, entry.get_content());
        }
        let sparse_hits: Vec<SparseSearchHit> =
            router.query(trimmed_query, TRANSCRIPT_SPARSE_MIN_OVERLAP, cap);
        for hit in sparse_hits.into_iter() {
            if hit.get_score_bps() < TRANSCRIPT_SPARSE_MIN_SCORE_BPS {
                continue;
            }
            if let Ok(idx) = hit.get_id().parse::<usize>() {
                let sparse_score: f64 = (f64::from(hit.get_score_bps())
                    / TRANSCRIPT_SPARSE_BPS_SCALE)
                    * TRANSCRIPT_SPARSE_FALLBACK_WEIGHT;
                let slot: &mut f64 = scores.entry(idx).or_insert(0.0);
                *slot += sparse_score;
            }
        }
    }
    let mut ranked: Vec<(usize, f64)> = scores.into_iter().collect();
    ranked.sort_by(|lhs: &(usize, f64), rhs: &(usize, f64)| {
        rhs.1.total_cmp(&lhs.1).then_with(|| {
            flat[lhs.0]
                .1
                .get_turn_index()
                .cmp(&flat[rhs.0].1.get_turn_index())
        })
    });
    ranked
        .into_iter()
        .take(cap)
        .map(|(idx, score): (usize, f64)| {
            let (seg_id, entry): (&str, &ArchivedTranscriptEntry) = flat[idx];
            TranscriptSearchHit::new(
                seg_id.to_string(),
                entry.get_turn_index(),
                entry.get_role().clone(),
                score,
                extract_transcript_snippet(
                    entry.get_content(),
                    &query_lc,
                    TRANSCRIPT_SNIPPET_MAX_CHARS,
                ),
            )
        })
        .collect()
}

/// Lists compact metadata summaries for every segment stored in `bundle`.
///
/// # Arguments
///
/// - `&ArchivedTranscriptBundle` - Per-thread archived transcript bundle.
///
/// # Returns
///
/// - `Vec<Value>` - Ordered JSON metadata objects (`segment_id`, `start_turn`, `end_turn`, `total_turns`, `trigger`).
#[must_use]
pub(crate) fn list_archived_transcript_segments(bundle: &ArchivedTranscriptBundle) -> Vec<Value> {
    bundle
        .get_segments()
        .iter()
        .map(|seg: &ArchivedTranscriptSegment| {
            let mut map: Map<String, Value> = Map::new();
            let _: Option<Value> = map.insert(
                CKEY_SEGMENT_ID.to_string(),
                Value::String(seg.get_segment_id().clone()),
            );
            let _: Option<Value> = map.insert(
                CKEY_START_TURN.to_string(),
                Value::from(seg.get_start_turn()),
            );
            let _: Option<Value> =
                map.insert(CKEY_END_TURN.to_string(), Value::from(seg.get_end_turn()));
            let _: Option<Value> = map.insert(
                CKEY_TOTAL_TURNS.to_string(),
                Value::from(seg.get_entries().len()),
            );
            let _: Option<Value> = map.insert(
                CKEY_TRIGGER.to_string(),
                Value::String(seg.get_trigger().clone()),
            );
            Value::Object(map)
        })
        .collect()
}

/// Reads a bounded slice of archived transcript turns and optional 1-based inclusive lines from `bundle`.
///
/// # Arguments
///
/// - `&ArchivedTranscriptBundle` - Per-thread archived transcript bundle.
/// - `Option<&str>` - Optional `segment_id` restricting reads to one segment.
/// - `(Option<usize>, Option<usize>)` - Optional inclusive zero-based `(start_turn, end_turn)` range.
/// - `(usize, usize)` - Optional inclusive 1-based `(start_line, end_line)` range (`0` = unbounded).
/// - `usize` - Maximum output UTF-8 character budget (`0` defaults to `TRANSCRIPT_READ_DEFAULT_MAX_CHARS`).
///
/// # Returns
///
/// - `Result<Value, String>` - Structured JSON payload with bounded `content`, counts, and `truncated` flag, or error if `segment_id` is unknown.
pub(crate) fn read_archived_transcript(
    bundle: &ArchivedTranscriptBundle,
    segment_id: Option<&str>,
    turn_range: (Option<usize>, Option<usize>),
    line_range: (usize, usize),
    max_chars: usize,
) -> Result<Value, String> {
    let clean_seg: Option<&str> = segment_id.map(str::trim).filter(|s: &&str| !s.is_empty());
    let mut selected_lines: Vec<String> = Vec::new();
    let mut matched_segment: bool = clean_seg.is_none();
    let mut total_turns: usize = 0;
    let (start_turn_opt, end_turn_opt): (Option<usize>, Option<usize>) = turn_range;
    for seg in bundle.get_segments().iter() {
        if let Some(target) = clean_seg {
            if seg.get_segment_id().as_str() != target {
                continue;
            }
            matched_segment = true;
        }
        for entry in seg.get_entries().iter() {
            let t_idx: usize = entry.get_turn_index();
            let below_min: bool = match start_turn_opt {
                Some(min_t) => t_idx < min_t,
                None => false,
            };
            let above_max: bool = match end_turn_opt {
                Some(max_t) => t_idx > max_t,
                None => false,
            };
            if below_min || above_max {
                continue;
            }
            total_turns = total_turns.saturating_add(1);
            let header: String = format!(
                "[{} turn {t_idx} | {}]",
                seg.get_segment_id(),
                entry.get_role()
            );
            selected_lines.push(header);
            for raw_line in entry.get_content().lines() {
                selected_lines.push(raw_line.to_string());
            }
        }
    }
    if !matched_segment {
        return Err(ERR_TRANSCRIPT_SEGMENT_NOT_FOUND.to_string());
    }
    let total_lines: usize = selected_lines.len();
    let (start_line_raw, end_line_raw): (usize, usize) = line_range;
    let start_1: usize = start_line_raw.max(1);
    let (sliced, remaining_lines, line_truncated): (String, usize, bool) =
        if total_lines == 0 || start_1 > total_lines {
            (String::new(), 0, false)
        } else {
            let end_1: usize = if end_line_raw == 0 {
                total_lines
            } else {
                end_line_raw.clamp(start_1, total_lines)
            };
            let rem: usize = total_lines.saturating_sub(end_1);
            (
                selected_lines[start_1 - 1..end_1].join("\n"),
                rem,
                rem > 0 || start_1 > 1,
            )
        };
    let char_cap: usize = if max_chars == 0 {
        TRANSCRIPT_READ_DEFAULT_MAX_CHARS
    } else {
        max_chars.clamp(TRANSCRIPT_READ_MIN_CHARS, TRANSCRIPT_READ_MAX_CHARS)
    };
    let (content, char_truncated): (String, bool) = if sliced.chars().count() > char_cap {
        let byte_end: usize = sliced
            .char_indices()
            .nth(char_cap)
            .map(|(idx, _): (usize, char)| idx)
            .unwrap_or(sliced.len());
        (format!("{}{COORD_ELLIPSIS}", &sliced[..byte_end]), true)
    } else {
        (sliced, false)
    };
    let mut map: Map<String, Value> = Map::new();
    let _: Option<Value> = map.insert(JKEY_OK.to_string(), Value::Bool(true));
    let _: Option<Value> = map.insert(JKEY_CONTENT.to_string(), Value::String(content));
    let _: Option<Value> = map.insert(CKEY_TOTAL_TURNS.to_string(), Value::from(total_turns));
    let _: Option<Value> = map.insert(JKEY_TOTAL_LINES.to_string(), Value::from(total_lines));
    let _: Option<Value> = map.insert(
        JKEY_REMAINING_LINES.to_string(),
        Value::from(remaining_lines),
    );
    let _: Option<Value> = map.insert(
        JKEY_TRUNCATED.to_string(),
        Value::Bool(line_truncated || char_truncated),
    );
    let _: Option<Value> = map.insert(
        CKEY_SEGMENTS_AVAILABLE.to_string(),
        Value::from(bundle.get_segments().len()),
    );
    Ok(Value::Object(map))
}

/// Computes the persistent cross-session verified insight ledger path `<data_dir>/experience.eng`.
///
/// # Arguments
///
/// - `&Path` - Persistent agent data directory.
///
/// # Returns
///
/// - `PathBuf` - Destination `.eng` ledger file path.
#[must_use]
pub(crate) fn experience_ledger_file_path(data_dir: &Path) -> PathBuf {
    data_dir.join(EXPERIENCE_LEDGER_FILE_NAME)
}

/// Loads the sibling `.bak` verified insight ledger when the primary `.eng` file is missing or corrupt.
///
/// # Arguments
///
/// - `&Path` - Primary `<data_dir>/experience.eng` file path.
///
/// # Returns
///
/// - `EngramMemoryIndex` - Recovered backup memory index or an empty index.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn load_backup_experience_ledger(primary_path: &Path) -> EngramMemoryIndex {
    let bak_path: PathBuf = AgentConfigStore::backup_path_for(primary_path);
    if let Ok(bak_bytes) = fs::read(&bak_path)
        && let Ok(restored) = EngramMemoryIndex::from_bytes(&bak_bytes)
    {
        return restored;
    }
    EngramMemoryIndex::new()
}

/// Loads the verified insight [`EngramMemoryIndex`] from `path` with `.bak` fallback and corrupt-file quarantine while the caller holds `snapshot_io_lock()`.
///
/// # Arguments
///
/// - `&Path` - Path to `<data_dir>/experience.eng`.
///
/// # Returns
///
/// - `EngramMemoryIndex` - Decoded memory index or a clean empty index.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn load_experience_ledger_unlocked(path: &Path) -> EngramMemoryIndex {
    let bytes: Vec<u8> = match fs::read(path) {
        Ok(raw) => raw,
        Err(err) if err.kind() == ErrorKind::NotFound => return EngramMemoryIndex::new(),
        Err(_) => return load_backup_experience_ledger(path),
    };
    if let Ok(restored) = EngramMemoryIndex::from_bytes(&bytes) {
        return restored;
    }
    let recovered: EngramMemoryIndex = load_backup_experience_ledger(path);
    let _: Option<PathBuf> = AgentConfigStore::quarantine_corrupt_file(path);
    recovered
}

/// Records a verified cross-session insight into `<data_dir>/experience.eng`, returning any contradiction warning and persisting atomically.
///
/// # Arguments
///
/// - `&Path` - Persistent agent data directory.
/// - `&str` - Originating conversation thread identifier.
/// - `&str` - Logical topic or category tag for the insight.
/// - `&str` - Verified insight text or structured claim (`subject is object`, `key: value`, or CJK equivalent).
///
/// # Returns
///
/// - `Result<Option<String>, String>` - Optional contradiction warning if a prior insight conflicts, or validation/persistence error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn record_verified_insight(
    data_dir: &Path,
    thread_id: &str,
    topic: &str,
    insight: &str,
) -> Result<Option<String>, String> {
    let clean_insight: &str = insight.trim();
    if clean_insight.is_empty() {
        return Err(ERR_INSIGHT_EMPTY.to_string());
    }
    let clean_tid: &str = if thread_id.trim().is_empty() {
        DEFAULT_TRANSCRIPT_THREAD_ID
    } else {
        thread_id.trim()
    };
    let clean_topic: &str = if topic.trim().is_empty() {
        EXPERIENCE_DEFAULT_TOPIC
    } else {
        topic.trim()
    };
    let path: PathBuf = experience_ledger_file_path(data_dir);
    let _guard: RwLockWriteGuard<'_, ()> = AgentSafeSync::rwlock_write(experience_io_lock());
    let mut index: EngramMemoryIndex = load_experience_ledger_unlocked(&path);
    let entry_key: String = format!("{clean_tid}:{clean_topic}");
    let conflict: Option<String> = index.observe_entry(&entry_key, clean_topic, clean_insight);
    let bytes: Vec<u8> = index.to_bytes().unwrap_or_default();
    if bytes.is_empty() {
        return Err(ERR_EXPERIENCE_SERIALIZE.to_string());
    }
    AgentConfigStore::write_file_atomically(&path, &bytes, None, true)?;
    Ok(conflict)
}

/// WebAssembly no-op stub for recording a cross-session verified insight without host filesystem I/O.
///
/// # Arguments
///
/// - `&Path` - Ignored data directory on WebAssembly.
/// - `&str` - Ignored thread identifier on WebAssembly.
/// - `&str` - Ignored topic label on WebAssembly.
/// - `&str` - Verified insight text validated for non-emptiness.
///
/// # Returns
///
/// - `Result<Option<String>, String>` - `Ok(None)` when non-empty or validation error.
#[cfg(target_arch = "wasm32")]
pub(crate) fn record_verified_insight(
    data_dir: &Path,
    thread_id: &str,
    topic: &str,
    insight: &str,
) -> Result<Option<String>, String> {
    let _: (&Path, &str, &str) = (data_dir, thread_id, topic);
    if insight.trim().is_empty() {
        return Err(ERR_INSIGHT_EMPTY.to_string());
    }
    Ok(None)
}

/// Recalls top-ranked cross-session verified insights from `<data_dir>/experience.eng`.
///
/// # Arguments
///
/// - `&Path` - Persistent agent data directory.
/// - `&str` - Natural-language or CJK/English recall query.
/// - `usize` - Maximum number of hits to return.
///
/// # Returns
///
/// - `Vec<EngramRecallHit>` - Ranked cross-session insight recall hits.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn recall_verified_insights(
    data_dir: &Path,
    query: &str,
    top_k: usize,
) -> Vec<EngramRecallHit> {
    if top_k == 0 || query.trim().is_empty() {
        return Vec::new();
    }
    let path: PathBuf = experience_ledger_file_path(data_dir);
    let _guard: RwLockReadGuard<'_, ()> = AgentSafeSync::rwlock_read(experience_io_lock());
    let index: EngramMemoryIndex = load_experience_ledger_unlocked(&path);
    index.recall_text(query, top_k)
}

/// WebAssembly stub returning empty verified insight hits without host filesystem I/O.
///
/// # Arguments
///
/// - `&Path` - Ignored data directory on WebAssembly.
/// - `&str` - Ignored recall query on WebAssembly.
/// - `usize` - Ignored result limit on WebAssembly.
///
/// # Returns
///
/// - `Vec<EngramRecallHit>` - Always empty on WebAssembly.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn recall_verified_insights(
    data_dir: &Path,
    query: &str,
    top_k: usize,
) -> Vec<EngramRecallHit> {
    let _: (&Path, &str, usize) = (data_dir, query, top_k);
    Vec::new()
}

/// Evaluates a strict closed-world grounded query against the cross-session verified insight ledger `<data_dir>/experience.eng`.
///
/// # Arguments
///
/// - `&Path` - Persistent agent data directory.
/// - `&str` - Wildcard triple (`S R ?`), claim (`S R O`), or natural-language query.
///
/// # Returns
///
/// - `GroundedPreCheckResult` - Grounded answer or explicit abstention/conflict diagnostics.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn ask_verified_insight_grounded(
    data_dir: &Path,
    query: &str,
) -> GroundedPreCheckResult {
    let path: PathBuf = experience_ledger_file_path(data_dir);
    let _guard: RwLockReadGuard<'_, ()> = AgentSafeSync::rwlock_read(experience_io_lock());
    let index: EngramMemoryIndex = load_experience_ledger_unlocked(&path);
    index.ask_grounded(query)
}

/// WebAssembly stub evaluating a grounded insight query against an empty in-memory ledger.
///
/// # Arguments
///
/// - `&Path` - Ignored data directory on WebAssembly.
/// - `&str` - Grounded query string.
///
/// # Returns
///
/// - `GroundedPreCheckResult` - Closed-world abstention result on WebAssembly.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn ask_verified_insight_grounded(
    data_dir: &Path,
    query: &str,
) -> GroundedPreCheckResult {
    let _: &Path = data_dir;
    EngramMemoryIndex::new().ask_grounded(query)
}
