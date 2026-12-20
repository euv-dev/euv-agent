use super::*;

/// Resolves the canonical `~/.euv-agent/memory.json` storage path.
///
/// # Returns
///
/// - `PathBuf` - Default memory persistence file path.
#[must_use]
pub(crate) fn default_memory_store_path() -> PathBuf {
    resolve_euv_agent_home_dir().join(MEMORY_STORE_FILE_NAME)
}

/// Loads [`MemoryStoreFile`] from `path` on native targets, falling back to an empty store if missing or unreadable.
///
/// # Arguments
///
/// - `&Path` - Source JSON file path.
///
/// # Returns
///
/// - `MemoryStoreFile` - Loaded or default memory store.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_memory_store(path: &Path) -> MemoryStoreFile {
    let raw: String = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(_) => return MemoryStoreFile::default(),
    };
    let parsed: MemoryStoreFile = match from_str(&raw) {
        Ok(store) => store,
        Err(_) => return MemoryStoreFile::default(),
    };
    normalize_memory_store(parsed)
}

/// Returns an empty in-memory [`MemoryStoreFile`] on WebAssembly where local filesystem persistence is unavailable.
///
/// # Arguments
///
/// - `&Path` - Ignored storage path.
///
/// # Returns
///
/// - `MemoryStoreFile` - Clean default memory store.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn load_memory_store(path: &Path) -> MemoryStoreFile {
    let _: &Path = path;
    MemoryStoreFile::default()
}

/// Persists `store` atomically to `path` via temporary file write and rename on native targets.
///
/// # Arguments
///
/// - `&Path` - Destination JSON file path.
/// - `&MemoryStoreFile` - Memory store snapshot to serialize.
///
/// # Returns
///
/// - `Result<(), PluginActionError>` - `Ok(())` on durable save or [`PluginActionError::IoFailure`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save_memory_store(
    path: &Path,
    store: &MemoryStoreFile,
) -> Result<(), PluginActionError> {
    let payload: String =
        to_string_pretty(store).map_err(|err: Error| PluginActionError::IoFailure {
            detail: err.to_string(),
        })?;
    AgentConfigStore::write_file_atomically(path, payload.as_bytes(), None, true)
        .map_err(|detail: String| PluginActionError::IoFailure { detail })?;
    Ok(())
}

/// Succeeds as a no-op on WebAssembly where memory entries remain live in session RAM.
///
/// # Arguments
///
/// - `&Path` - Ignored storage path.
/// - `&MemoryStoreFile` - Ignored store reference.
///
/// # Returns
///
/// - `Result<(), PluginActionError>` - Always `Ok(())`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn save_memory_store(
    path: &Path,
    store: &MemoryStoreFile,
) -> Result<(), PluginActionError> {
    let _: (&Path, &MemoryStoreFile) = (path, store);
    Ok(())
}

/// Ensures `next_seq` is strictly greater than any persisted `mem-<n>` entry identifier.
///
/// # Arguments
///
/// - `MemoryStoreFile` - Deserialized memory store.
///
/// # Returns
///
/// - `MemoryStoreFile` - Normalized store with safe monotonic sequence counter.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn normalize_memory_store(mut store: MemoryStoreFile) -> MemoryStoreFile {
    let mut max_seq: u64 = store.get_next_seq().max(1);
    for entry in store.get_entries().iter() {
        if let Some(suffix) = entry.get_id().strip_prefix(MEMORY_ID_PREFIX)
            && let Ok(num) = suffix.parse::<u64>()
        {
            max_seq = max_seq.max(num.saturating_add(1));
        }
    }
    let _: &mut MemoryStoreFile = store
        .set_schema_version(MEMORY_STORE_SCHEMA_VERSION)
        .set_next_seq(max_seq);
    store
}

/// Splits an optional leading category tag (`preference:`, `playbook:`, `fact:`) from raw `/remember` input.
///
/// # Arguments
///
/// - `&str` - Trimmed user input following `/remember`.
///
/// # Returns
///
/// - `(String, String)` - `(category, cleaned_content)` pair.
#[must_use]
pub(crate) fn parse_memory_category_and_content(raw: &str) -> (String, String) {
    let trimmed: &str = raw.trim();
    let lower: String = trimmed.to_ascii_lowercase();
    if lower.starts_with(PREFIX_PREFERENCE) {
        let rest: String = trimmed[PREFIX_PREFERENCE.len()..].trim().to_string();
        return (CATEGORY_PREFERENCE.to_string(), rest);
    }
    if lower.starts_with(PREFIX_PLAYBOOK) {
        let rest: String = trimmed[PREFIX_PLAYBOOK.len()..].trim().to_string();
        return (CATEGORY_PLAYBOOK.to_string(), rest);
    }
    if lower.starts_with(PREFIX_FACT) {
        let rest: String = trimmed[PREFIX_FACT.len()..].trim().to_string();
        return (CATEGORY_FACT.to_string(), rest);
    }
    (CATEGORY_FACT.to_string(), trimmed.to_string())
}

/// Tokenizes a search query into unique lowercase alphanumeric terms.
///
/// # Arguments
///
/// - `&str` - Raw query string.
///
/// # Returns
///
/// - `Vec<String>` - Deduplicated lowercase query terms.
#[must_use]
pub(crate) fn tokenize_memory_query(query: &str) -> Vec<String> {
    let mut terms: Vec<String> = Vec::new();
    for raw_part in query.split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_' && ch != '-') {
        let lowered: String = raw_part.trim().to_ascii_lowercase();
        if lowered.len() >= 2 && !terms.contains(&lowered) {
            terms.push(lowered);
        }
    }
    if terms.is_empty() {
        let fallback: String = query.trim().to_ascii_lowercase();
        if !fallback.is_empty() {
            terms.push(fallback);
        }
    }
    terms
}

/// Computes a relevance score for `entry` against `query` and its tokenized `terms`.
///
/// # Arguments
///
/// - `&MemoryEntry` - Candidate persisted memory entry.
/// - `&str` - Lowercase trimmed full query string.
/// - `&[String]` - Lowercase query terms.
///
/// # Returns
///
/// - `u32` - Relevance score (`0` means no match).
#[must_use]
pub(crate) fn score_memory_entry(entry: &MemoryEntry, query_lower: &str, terms: &[String]) -> u32 {
    if query_lower.is_empty() {
        return 1;
    }
    let content_lower: String = entry.get_content().to_ascii_lowercase();
    let category_lower: String = entry.get_category().to_ascii_lowercase();
    let id_lower: String = entry.get_id().to_ascii_lowercase();
    let mut score: u32 = 0;
    if id_lower == query_lower {
        score = score.saturating_add(100);
    }
    if content_lower.contains(query_lower) {
        score = score.saturating_add(50);
    }
    for term in terms.iter() {
        if content_lower.contains(term.as_str()) {
            score = score.saturating_add(20);
        }
        if category_lower.contains(term.as_str()) {
            score = score.saturating_add(10);
        }
    }
    score
}

/// Resolves the sibling `.engram` sidecar path corresponding to a `memory.json` store path.
///
/// # Arguments
///
/// - `&Path` - Canonical `memory.json` persistence path.
///
/// # Returns
///
/// - `PathBuf` - Sibling `<stem>.engram` binary snapshot path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn engram_sidecar_path(storage_path: &Path) -> PathBuf {
    storage_path.with_extension(MEMORY_ENGRAM_EXTENSION)
}

/// Deterministically rebuilds an [`EngramMemoryIndex`] from every entry in `store`.
///
/// # Arguments
///
/// - `&MemoryStoreFile` - Persisted memory store snapshot.
///
/// # Returns
///
/// - `EngramMemoryIndex` - Freshly observed associative memory index.
#[must_use]
pub(crate) fn rebuild_engram_index(store: &MemoryStoreFile) -> EngramMemoryIndex {
    let mut index: EngramMemoryIndex =
        EngramMemoryIndex::with_config(BrainConfig::with_compute_mode(ComputeMode::Auto))
            .unwrap_or_default();
    for entry in store.get_entries().iter() {
        let _: Option<String> =
            index.observe_entry(entry.get_id(), entry.get_category(), entry.get_content());
    }
    index
}

/// Hydrates [`EngramMemoryIndex`] from a sibling `.engram` sidecar when valid, falling back to deterministic rebuild.
///
/// # Arguments
///
/// - `&Path` - Backing `memory.json` file path.
/// - `&MemoryStoreFile` - Loaded memory store entries.
///
/// # Returns
///
/// - `EngramMemoryIndex` - Ready associative memory index synchronized with `store`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn hydrate_engram_index(
    storage_path: &Path,
    store: &MemoryStoreFile,
) -> EngramMemoryIndex {
    if store.get_entries().is_empty() {
        return EngramMemoryIndex::with_config(BrainConfig::with_compute_mode(ComputeMode::Auto))
            .unwrap_or_default();
    }
    let sidecar: PathBuf = engram_sidecar_path(storage_path);
    if let Ok(bytes) = fs::read(&sidecar)
        && let Ok(restored) = EngramMemoryIndex::from_bytes(&bytes)
        && !restored.is_empty()
    {
        return restored;
    }
    rebuild_engram_index(store)
}

/// Rebuilds [`EngramMemoryIndex`] purely in-memory on WebAssembly where local filesystem I/O is unavailable.
///
/// # Arguments
///
/// - `&Path` - Ignored storage path.
/// - `&MemoryStoreFile` - Loaded memory store entries.
///
/// # Returns
///
/// - `EngramMemoryIndex` - In-memory associative index rebuilt from `store`.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn hydrate_engram_index(
    storage_path: &Path,
    store: &MemoryStoreFile,
) -> EngramMemoryIndex {
    let _: &Path = storage_path;
    rebuild_engram_index(store)
}

/// Persists the `.engram` binary sidecar on a best-effort basis after `memory.json` succeeds.
///
/// # Arguments
///
/// - `&Path` - Backing `memory.json` file path.
/// - `&EngramMemoryIndex` - Live associative memory index to snapshot.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save_engram_sidecar_best_effort(storage_path: &Path, index: &EngramMemoryIndex) {
    let sidecar: PathBuf = engram_sidecar_path(storage_path);
    if index.is_empty() {
        if sidecar.exists() {
            let _: bool = fs::remove_file(&sidecar).is_ok();
        }
        return;
    }
    let bytes: Vec<u8> = index.to_bytes().unwrap_or_default();
    if !bytes.is_empty() {
        let _: bool = AgentConfigStore::write_file_atomically(&sidecar, &bytes, None, true).is_ok();
    }
}

/// Performs a zero-I/O sidecar persistence no-op on WebAssembly.
///
/// # Arguments
///
/// - `&Path` - Ignored storage path.
/// - `&EngramMemoryIndex` - Ignored memory index reference.
#[cfg(target_arch = "wasm32")]
pub(crate) fn save_engram_sidecar_best_effort(storage_path: &Path, index: &EngramMemoryIndex) {
    let _: (&Path, &EngramMemoryIndex) = (storage_path, index);
}

/// Checks whether a recalled [`EngramMemoryIndex`] text or triple citation corresponds to `entry`.
///
/// # Arguments
///
/// - `&MemoryEntry` - Persisted memory entry candidate.
/// - `&str` - Recalled text or citation string from [`EngramMemoryIndex`].
///
/// # Returns
///
/// - `bool` - `true` when `hit_text` corresponds to `entry`.
#[must_use]
pub(crate) fn entry_matches_engram_text(entry: &MemoryEntry, hit_text: &str) -> bool {
    let entry_content: &str = entry.get_content().trim();
    let hit_trimmed: &str = hit_text.trim();
    if entry_content.is_empty() || hit_trimmed.is_empty() {
        return false;
    }
    if entry_content == hit_trimmed || entry_content.eq_ignore_ascii_case(hit_trimmed) {
        return true;
    }
    let entry_lower: String = entry_content.to_lowercase();
    let hit_lower: String = hit_trimmed.to_lowercase();
    if entry_lower.contains(&hit_lower) || hit_lower.contains(&entry_lower) {
        return true;
    }
    let mut non_copula_count: usize = 0;
    for token in hit_lower.split_whitespace() {
        if token == MEMORY_TRIPLE_RELATION_IS {
            continue;
        }
        non_copula_count = non_copula_count.saturating_add(1);
        if !entry_lower.contains(token) {
            return false;
        }
    }
    non_copula_count > 0
}

/// Computes the fused [`EngramMemoryIndex`] associative and grounded citation score bonus for `entry`.
///
/// # Arguments
///
/// - `&MemoryEntry` - Persisted memory entry candidate.
/// - `&[EngramRecallHit]` - Top associative recall hits for the query.
/// - `&GroundedPreCheckResult` - Closed-world grounded pre-check outcome for the query.
///
/// # Returns
///
/// - `u32` - Non-negative fused score bonus (`0` when neither associative recall nor grounding matched).
#[must_use]
pub(crate) fn compute_engram_bonus_for_entry(
    entry: &MemoryEntry,
    engram_hits: &[EngramRecallHit],
    grounded: &GroundedPreCheckResult,
) -> u32 {
    let mut max_hit_bonus: u32 = 0;
    for hit in engram_hits.iter() {
        if hit.get_score_bps() < ENGRAM_RECALL_MIN_SCORE_BPS {
            continue;
        }
        if entry_matches_engram_text(entry, hit.get_text()) {
            let scaled: u32 = u32::from(hit.get_score_bps()) / ENGRAM_RECALL_SCORE_DIVISOR;
            max_hit_bonus = max_hit_bonus.max(scaled.max(1));
        }
    }
    let mut grounded_bonus: u32 = 0;
    if grounded.get_verdict() == GroundedVerdictKind::Grounded && !grounded.get_answer().is_empty()
    {
        let answer_hit: bool = entry_matches_engram_text(entry, grounded.get_answer());
        let citation_hit: bool = grounded
            .get_citations()
            .iter()
            .any(|citation: &String| entry_matches_engram_text(entry, citation));
        if answer_hit || citation_hit {
            grounded_bonus = ENGRAM_GROUNDED_MATCH_BONUS;
        }
    }
    max_hit_bonus.saturating_add(grounded_bonus)
}
