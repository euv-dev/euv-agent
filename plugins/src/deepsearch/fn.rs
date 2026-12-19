use super::*;

/// Tokenizes a DeepSearch query into unique lowercase search terms.
///
/// # Arguments
///
/// - `&str` - Raw search query text.
///
/// # Returns
///
/// - `Vec<String>` - Deduplicated lowercase terms.
#[must_use]
pub(crate) fn tokenize_deepsearch_query(query: &str) -> Vec<String> {
    let mut terms: Vec<String> = Vec::new();
    for part in query.split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_' && ch != '-') {
        let lowered: String = part.trim().to_ascii_lowercase();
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

/// Truncates and normalizes whitespace in a raw source line for clean evidence table rendering.
///
/// # Arguments
///
/// - `&str` - Raw matched source line.
///
/// # Returns
///
/// - `String` - Normalized single-line evidence snippet.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn normalize_evidence_snippet(line: &str) -> String {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let collapsed: String = parts.join(" ");
    let char_count: usize = collapsed.chars().count();
    if char_count <= DEEPSEARCH_SNIPPET_MAX_CHARS {
        return collapsed;
    }
    let prefix: String = collapsed
        .chars()
        .take(DEEPSEARCH_SNIPPET_MAX_CHARS.saturating_sub(ELLIPSIS_SUFFIX.len()))
        .collect();
    format!("{prefix}{ELLIPSIS_SUFFIX}")
}

/// Computes a multi-signal relevance score for a single candidate line inside `relative_path`.
///
/// # Arguments
///
/// - `&str` - Workspace-relative file path.
/// - `&str` - Raw source line text.
/// - `&str` - Lowercase full query string.
/// - `&[String]` - Deduplicated lowercase query terms.
///
/// # Returns
///
/// - `u32` - Relevance score (`0` when line does not match).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn score_deepsearch_line(
    relative_path: &str,
    line: &str,
    query_lower: &str,
    terms: &[String],
) -> u32 {
    if query_lower.is_empty() || terms.is_empty() {
        return 0;
    }
    let line_lower: String = line.to_ascii_lowercase();
    let path_lower: String = relative_path.to_ascii_lowercase();
    let mut score: u32 = 0;
    let mut matched_terms: usize = 0;
    for term in terms.iter() {
        if line_lower.contains(term.as_str()) {
            matched_terms = matched_terms.saturating_add(1);
            score = score.saturating_add(15);
        }
    }
    if matched_terms == 0 {
        return 0;
    }
    if line_lower.contains(query_lower) {
        score = score.saturating_add(40);
    } else if terms.len() > 1 {
        let snake_phrase: String = terms.join("_");
        let kebab_phrase: String = terms.join("-");
        if line_lower.contains(&snake_phrase) || line_lower.contains(&kebab_phrase) {
            score = score.saturating_add(35);
        }
    }
    if matched_terms == terms.len() && terms.len() > 1 {
        score = score.saturating_add(25);
    }
    if terms
        .iter()
        .any(|term: &String| path_lower.contains(term.as_str()))
    {
        score = score.saturating_add(20);
    }
    if SYMBOL_BOOST_MARKERS
        .iter()
        .any(|marker: &&str| line_lower.contains(*marker))
    {
        score = score.saturating_add(15);
    }
    score
}

/// Deduplicates candidate hits by `(relative_path, lowercase_snippet)` keeping the highest-scored match, then sorts descending.
///
/// # Arguments
///
/// - `Vec<DeepSearchHit>` - Raw unsorted candidate hits.
/// - `usize` - Maximum number of top-ranked hits to retain.
///
/// # Returns
///
/// - `Vec<DeepSearchHit>` - Deduplicated, descending score-sorted evidence citations.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn deduplicate_and_rank_hits(
    mut raw_hits: Vec<DeepSearchHit>,
    max_results: usize,
) -> Vec<DeepSearchHit> {
    raw_hits.sort_by(|a: &DeepSearchHit, b: &DeepSearchHit| {
        b.get_score()
            .cmp(&a.get_score())
            .then_with(|| a.get_relative_path().cmp(b.get_relative_path()))
            .then_with(|| a.get_line_number().cmp(&b.get_line_number()))
    });
    let mut seen: HashSet<(String, String)> = HashSet::new();
    let mut ranked: Vec<DeepSearchHit> = Vec::new();
    for hit in raw_hits.into_iter() {
        let dedup_key: (String, String) = (
            hit.get_relative_path().clone(),
            hit.get_snippet().to_ascii_lowercase(),
        );
        if seen.insert(dedup_key) {
            ranked.push(hit);
            if ranked.len() >= max_results {
                break;
            }
        }
    }
    ranked
}

/// Extracts a file modification timestamp in Unix epoch milliseconds from filesystem metadata.
///
/// # Arguments
///
/// - `&Metadata` - Filesystem metadata for a candidate workspace file.
///
/// # Returns
///
/// - `u64` - Modification timestamp in milliseconds since `UNIX_EPOCH` (`0` if unavailable).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn file_mtime_epoch_ms(meta: &Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|stamp: SystemTime| stamp.duration_since(UNIX_EPOCH).ok())
        .map(|elapsed: Duration| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

/// Recursively collects readable workspace files and `(mtime_ms, byte_len)` metadata up to [`DEEPSEARCH_MAX_FILES_SCANNED`] on native targets.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&Path` - Current directory being traversed.
/// - `&mut Vec<(String, PathBuf, u64, u64)>` - Output vector of `(relative_posix_path, full_path, mtime_ms, byte_len)` tuples.
#[cfg(not(target_arch = "wasm32"))]
fn collect_workspace_files_with_meta(
    root: &Path,
    dir: &Path,
    out: &mut Vec<(String, PathBuf, u64, u64)>,
) {
    if out.len() >= DEEPSEARCH_MAX_FILES_SCANNED {
        return;
    }
    let entries: ReadDir = match fs::read_dir(dir) {
        Ok(iter) => iter,
        Err(_) => return,
    };
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        paths.push(entry.path());
    }
    paths.sort();
    for path in paths.into_iter() {
        if out.len() >= DEEPSEARCH_MAX_FILES_SCANNED {
            break;
        }
        let name: String = path
            .file_name()
            .map(|n: &OsStr| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if path.is_dir() {
            if !SKIPPED_DIR_NAMES.contains(&name.as_str()) {
                collect_workspace_files_with_meta(root, &path, out);
            }
            continue;
        }
        if let Ok(meta) = fs::metadata(&path)
            && meta.len() <= DEEPSEARCH_MAX_FILE_BYTES
        {
            let mtime_ms: u64 = file_mtime_epoch_ms(&meta);
            let byte_len: u64 = meta.len();
            let rel: String = path
                .strip_prefix(root)
                .map(|p: &Path| {
                    p.components()
                        .map(|c: Component<'_>| c.as_os_str().to_string_lossy().to_string())
                        .collect::<Vec<String>>()
                        .join(PATH_SEPARATOR)
                })
                .unwrap_or_else(|_| name);
            out.push((rel, path, mtime_ms, byte_len));
        }
    }
}

/// Incrementally synchronizes `cache` with `workspace_root`, re-reading only new or modified files and pruning deleted paths.
///
/// # Arguments
///
/// - `&mut DeepSearchWorkspaceCache` - Incremental workspace file cache and sparse SDR router.
/// - `&Path` - Workspace root directory to synchronize.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn sync_deepsearch_cache(cache: &mut DeepSearchWorkspaceCache, workspace_root: &Path) {
    let same_root: bool = {
        let DeepSearchWorkspaceCache {
            workspace_root: current_root,
            ..
        } = cache;
        current_root.as_deref() == Some(workspace_root)
    };
    if !same_root {
        cache.get_mut_files().clear();
        cache.get_mut_ordered_paths().clear();
        cache.get_mut_router().clear();
        let _: &mut DeepSearchWorkspaceCache =
            cache.set_workspace_root(Some(workspace_root.to_path_buf()));
    }
    let mut discovered: Vec<(String, PathBuf, u64, u64)> = Vec::new();
    collect_workspace_files_with_meta(workspace_root, workspace_root, &mut discovered);
    let live_paths: HashSet<String> = discovered
        .iter()
        .map(|item: &(String, PathBuf, u64, u64)| item.0.clone())
        .collect();
    let stale_paths: Vec<String> = cache
        .get_files()
        .keys()
        .filter(|path: &&String| !live_paths.contains(*path))
        .cloned()
        .collect();
    for stale in stale_paths.into_iter() {
        let _: Option<DeepSearchCachedFile> = cache.get_mut_files().remove(&stale);
        let _: bool = cache.get_mut_router().remove(&stale);
    }
    let mut ordered_paths: Vec<String> = Vec::with_capacity(discovered.len());
    for (rel_path, full_path, mtime_ms, byte_len) in discovered.into_iter() {
        let unchanged: bool =
            cache
                .get_files()
                .get(&rel_path)
                .is_some_and(|cached: &DeepSearchCachedFile| {
                    cached.get_mtime_ms() == mtime_ms && cached.get_byte_len() == byte_len
                });
        if unchanged {
            ordered_paths.push(rel_path);
            continue;
        }
        let bytes: Vec<u8> = match fs::read(&full_path) {
            Ok(data) => data,
            Err(_) => {
                let _: Option<DeepSearchCachedFile> = cache.get_mut_files().remove(&rel_path);
                let _: bool = cache.get_mut_router().remove(&rel_path);
                continue;
            }
        };
        if bytes.contains(&0) {
            let _: Option<DeepSearchCachedFile> = cache.get_mut_files().remove(&rel_path);
            let _: bool = cache.get_mut_router().remove(&rel_path);
            continue;
        }
        let text: String = match String::from_utf8(bytes) {
            Ok(valid) => valid,
            Err(_) => {
                let _: Option<DeepSearchCachedFile> = cache.get_mut_files().remove(&rel_path);
                let _: bool = cache.get_mut_router().remove(&rel_path);
                continue;
            }
        };
        let indexed_doc: String = format!("{rel_path}\n{text}");
        cache.get_mut_router().upsert(&rel_path, &indexed_doc);
        let cached_entry: DeepSearchCachedFile =
            DeepSearchCachedFile::new(mtime_ms, byte_len, text);
        let _: Option<DeepSearchCachedFile> =
            cache.get_mut_files().insert(rel_path.clone(), cached_entry);
        ordered_paths.push(rel_path);
    }
    let _: &mut DeepSearchWorkspaceCache = cache.set_ordered_paths(ordered_paths);
}

/// Scores every line across `candidate_paths` in `cache` against `query_lower` and `terms`.
///
/// # Arguments
///
/// - `&DeepSearchWorkspaceCache` - Synchronized workspace text cache.
/// - `&[String]` - Workspace-relative POSIX paths to scan.
/// - `&str` - Lowercase full query string.
/// - `&[String]` - Deduplicated lowercase query terms.
///
/// # Returns
///
/// - `Vec<DeepSearchHit>` - Unsorted raw line hits discovered in `candidate_paths`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn score_paths_from_cache(
    cache: &DeepSearchWorkspaceCache,
    candidate_paths: &[String],
    query_lower: &str,
    terms: &[String],
) -> Vec<DeepSearchHit> {
    let mut raw_hits: Vec<DeepSearchHit> = Vec::new();
    for rel_path in candidate_paths.iter() {
        let Some(cached) = cache.get_files().get(rel_path) else {
            continue;
        };
        for (idx, line) in cached.get_content().lines().enumerate() {
            let score: u32 = score_deepsearch_line(rel_path, line, query_lower, terms);
            if score > 0 {
                let snippet: String = normalize_evidence_snippet(line);
                if !snippet.is_empty() {
                    raw_hits.push(DeepSearchHit::new(
                        rel_path.clone(),
                        idx.saturating_add(1),
                        score,
                        snippet,
                    ));
                }
            }
        }
    }
    raw_hits
}

/// Evaluates a DeepSearch query against cached files using a coarse sparse shortlist with zero-regression full fallback.
///
/// # Arguments
///
/// - `&DeepSearchWorkspaceCache` - Synchronized workspace cache.
/// - `&str` - User or LLM search query.
/// - `Option<&[SparseSearchHit]>` - Optional coarse file-level recall shortlist from [`SparseIndexRouter`].
/// - `usize` - Maximum number of deduplicated hits to return.
///
/// # Returns
///
/// - `DeepSearchReport` - Complete DeepSearch telemetry and ranked evidence citations.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn scan_cached_files_for_query(
    cache: &DeepSearchWorkspaceCache,
    query: &str,
    shortlist: Option<&[SparseSearchHit]>,
    max_results: usize,
) -> DeepSearchReport {
    let trimmed: String = query.trim().to_string();
    let query_lower: String = trimmed.to_ascii_lowercase();
    let terms: Vec<String> = tokenize_deepsearch_query(&trimmed);
    let limit: usize = max_results.max(1);
    if terms.is_empty() {
        return DeepSearchReport::new(trimmed, terms, 0, 0, Vec::new());
    }
    let total_tracked: usize = cache.get_ordered_paths().len();
    let mut shortlisted_paths: Vec<String> = Vec::new();
    let mut seen_shortlist: HashSet<String> = HashSet::new();
    if let Some(hits) = shortlist {
        for hit in hits.iter() {
            let path_id: &String = hit.get_id();
            if cache.get_files().contains_key(path_id) && seen_shortlist.insert(path_id.clone()) {
                shortlisted_paths.push(path_id.clone());
            }
        }
    }
    let mut raw_hits: Vec<DeepSearchHit> = if shortlisted_paths.is_empty() {
        Vec::new()
    } else {
        score_paths_from_cache(cache, &shortlisted_paths, &query_lower, &terms)
    };
    if shortlisted_paths.is_empty() || raw_hits.is_empty() {
        raw_hits = score_paths_from_cache(cache, cache.get_ordered_paths(), &query_lower, &terms);
    }
    let raw_count: usize = raw_hits.len();
    let hits: Vec<DeepSearchHit> = deduplicate_and_rank_hits(raw_hits, limit);
    DeepSearchReport::new(trimmed, terms, total_tracked, raw_count, hits)
}

/// Returns a safe zero-I/O [`DeepSearchReport`] on WebAssembly where local filesystem traversal is unavailable.
///
/// # Arguments
///
/// - `&Path` - Workspace path label.
/// - `&str` - User or LLM search query.
/// - `usize` - Maximum number of hits requested.
///
/// # Returns
///
/// - `DeepSearchReport` - Clean empty-scan report on WebAssembly.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn run_workspace_deepsearch_wasm_stub(
    workspace_root: &Path,
    query: &str,
    max_results: usize,
) -> DeepSearchReport {
    let _: (&Path, usize) = (workspace_root, max_results);
    let trimmed: String = query.trim().to_string();
    let terms: Vec<String> = tokenize_deepsearch_query(&trimmed);
    DeepSearchReport::new(trimmed, terms, 0, 0, Vec::new())
}
