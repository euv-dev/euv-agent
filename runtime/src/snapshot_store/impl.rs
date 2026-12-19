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

    /// Returns the per-thread archived transcript JSON file path inside `data_dir`.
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
    pub fn transcript_file_path(data_dir: &Path, thread_id: &str) -> PathBuf {
        thread_transcript_file_path(data_dir, thread_id)
    }

    /// Loads the persisted [`ArchivedTranscriptBundle`] for `thread_id`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Persistent agent data directory.
    /// - `&str` - Conversation thread identifier.
    ///
    /// # Returns
    ///
    /// - `ArchivedTranscriptBundle` - Loaded bundle (or empty bundle when absent).
    #[must_use]
    pub fn load_transcript_bundle(data_dir: &Path, thread_id: &str) -> ArchivedTranscriptBundle {
        load_archived_transcript_bundle(data_dir, thread_id)
    }

    /// Appends pre-compaction `entries` as a new archived transcript segment for `thread_id`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Persistent agent data directory.
    /// - `&str` - Conversation thread identifier.
    /// - `&str` - Compaction trigger label.
    /// - `Vec<ArchivedTranscriptEntry>` - Non-empty archived turn entries.
    /// - `u64` - Unix epoch timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Result<ArchivedTranscriptSegment, String>` - Newly persisted segment or error.
    pub fn append_transcript_segment(
        data_dir: &Path,
        thread_id: &str,
        trigger: &str,
        entries: Vec<ArchivedTranscriptEntry>,
        now_epoch_ms: u64,
    ) -> Result<ArchivedTranscriptSegment, String> {
        append_archived_transcript_segment(data_dir, thread_id, trigger, entries, now_epoch_ms)
    }

    /// Formats the canonical one-line pointer referencing an archived transcript segment.
    ///
    /// # Arguments
    ///
    /// - `&ArchivedTranscriptSegment` - Persisted archived segment.
    ///
    /// # Returns
    ///
    /// - `String` - One-line pointer suitable for compaction summaries.
    #[must_use]
    pub fn format_archive_pointer(segment: &ArchivedTranscriptSegment) -> String {
        format_transcript_archive_pointer(segment)
    }

    /// Converts protocol [`LlmChatMessage`] records into [`ArchivedTranscriptEntry`] values.
    ///
    /// # Arguments
    ///
    /// - `&[LlmChatMessage]` - Ordered pre-compaction messages.
    /// - `usize` - Starting zero-based turn index.
    ///
    /// # Returns
    ///
    /// - `Vec<ArchivedTranscriptEntry>` - Converted archive entries.
    #[must_use]
    pub fn entries_from_llm_messages(
        messages: &[LlmChatMessage],
        base_turn: usize,
    ) -> Vec<ArchivedTranscriptEntry> {
        transcript_entries_from_llm_messages(messages, base_turn)
    }

    /// Searches `bundle` for archived turns matching `query`.
    ///
    /// # Arguments
    ///
    /// - `&ArchivedTranscriptBundle` - Per-thread archived transcript bundle.
    /// - `&str` - Search query string.
    /// - `Option<&str>` - Optional `segment_id` filter.
    /// - `usize` - Maximum hit count (`0` uses default).
    ///
    /// # Returns
    ///
    /// - `Vec<TranscriptSearchHit>` - Ranked search hits.
    #[must_use]
    pub fn search_transcript(
        bundle: &ArchivedTranscriptBundle,
        query: &str,
        segment_filter: Option<&str>,
        limit: usize,
    ) -> Vec<TranscriptSearchHit> {
        search_archived_transcript(bundle, query, segment_filter, limit)
    }

    /// Reads a bounded slice of archived turns and optional lines from `bundle`.
    ///
    /// # Arguments
    ///
    /// - `&ArchivedTranscriptBundle` - Per-thread archived transcript bundle.
    /// - `Option<&str>` - Optional `segment_id` filter.
    /// - `(Option<usize>, Option<usize>)` - Optional inclusive zero-based `(start_turn, end_turn)` range.
    /// - `(usize, usize)` - Optional inclusive 1-based `(start_line, end_line)` range (`0` = unbounded).
    /// - `usize` - Maximum output UTF-8 character budget (`0` uses default).
    ///
    /// # Returns
    ///
    /// - `Result<Value, String>` - Structured JSON payload or error when `segment_id` is absent.
    pub fn read_transcript(
        bundle: &ArchivedTranscriptBundle,
        segment_id: Option<&str>,
        turn_range: (Option<usize>, Option<usize>),
        line_range: (usize, usize),
        max_chars: usize,
    ) -> Result<Value, String> {
        read_archived_transcript(bundle, segment_id, turn_range, line_range, max_chars)
    }

    /// Lists compact metadata summaries for all archived transcript segments in `bundle`.
    ///
    /// # Arguments
    ///
    /// - `&ArchivedTranscriptBundle` - Per-thread archived transcript bundle.
    ///
    /// # Returns
    ///
    /// - `Vec<Value>` - Ordered segment metadata objects.
    #[must_use]
    pub fn list_transcript_segments(bundle: &ArchivedTranscriptBundle) -> Vec<Value> {
        list_archived_transcript_segments(bundle)
    }

    /// Returns the persistent cross-session verified insight ledger path `<data_dir>/experience.eng`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Persistent agent data directory.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Destination `.eng` ledger path.
    #[must_use]
    pub fn experience_ledger_path(data_dir: &Path) -> PathBuf {
        experience_ledger_file_path(data_dir)
    }

    /// Observes a verified cross-session insight into `<data_dir>/experience.eng`, returning any contradiction warning and persisting atomically.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Persistent agent data directory.
    /// - `&str` - Originating conversation thread identifier.
    /// - `&str` - Logical topic or category label.
    /// - `&str` - Verified insight text or structured claim.
    ///
    /// # Returns
    ///
    /// - `Result<Option<String>, String>` - Optional conflict warning when contradicting a prior insight, or validation/persistence error.
    pub fn record_verified_insight(
        data_dir: &Path,
        thread_id: &str,
        topic: &str,
        insight: &str,
    ) -> Result<Option<String>, String> {
        record_verified_insight(data_dir, thread_id, topic, insight)
    }

    /// Recalls top-ranked cross-session verified insights persisted in `<data_dir>/experience.eng`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Persistent agent data directory.
    /// - `&str` - CJK or English recall query.
    /// - `usize` - Maximum number of hits to return.
    ///
    /// # Returns
    ///
    /// - `Vec<EngramRecallHit>` - Ranked cross-session recall hits.
    #[must_use]
    pub fn recall_verified_insights(
        data_dir: &Path,
        query: &str,
        top_k: usize,
    ) -> Vec<EngramRecallHit> {
        recall_verified_insights(data_dir, query, top_k)
    }

    /// Evaluates a strict closed-world grounded query against `<data_dir>/experience.eng`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Persistent agent data directory.
    /// - `&str` - Wildcard triple (`S R ?`), claim (`S R O`), or natural-language query.
    ///
    /// # Returns
    ///
    /// - `GroundedPreCheckResult` - Grounded answer or explicit abstention/conflict diagnostics.
    #[must_use]
    pub fn ask_verified_insight_grounded(data_dir: &Path, query: &str) -> GroundedPreCheckResult {
        ask_verified_insight_grounded(data_dir, query)
    }
}
