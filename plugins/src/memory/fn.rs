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
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|err: io::Error| PluginActionError::IoFailure {
            detail: err.to_string(),
        })?;
    }
    let payload: String =
        to_string_pretty(store).map_err(|err: Error| PluginActionError::IoFailure {
            detail: err.to_string(),
        })?;
    let tmp_path: PathBuf = PathBuf::from(format!("{}{TMP_FILE_SUFFIX}", path.display()));
    fs::write(&tmp_path, payload).map_err(|err: io::Error| PluginActionError::IoFailure {
        detail: err.to_string(),
    })?;
    fs::rename(&tmp_path, path).map_err(|err: io::Error| PluginActionError::IoFailure {
        detail: err.to_string(),
    })?;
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
