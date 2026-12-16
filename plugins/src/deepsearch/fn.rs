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

/// Recursively collects readable workspace files up to [`DEEPSEARCH_MAX_FILES_SCANNED`] on native targets.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&Path` - Current directory being traversed.
/// - `&mut Vec<(String, PathBuf)>` - Output vector of `(relative_posix_path, full_path)` pairs.
#[cfg(not(target_arch = "wasm32"))]
fn collect_workspace_files(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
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
                collect_workspace_files(root, &path, out);
            }
            continue;
        }
        if let Ok(meta) = fs::metadata(&path)
            && meta.len() <= DEEPSEARCH_MAX_FILE_BYTES
        {
            let rel: String = path
                .strip_prefix(root)
                .map(|p: &Path| {
                    p.components()
                        .map(|c: Component<'_>| c.as_os_str().to_string_lossy().to_string())
                        .collect::<Vec<String>>()
                        .join(PATH_SEPARATOR)
                })
                .unwrap_or_else(|_| name);
            out.push((rel, path));
        }
    }
}

/// Executes a multi-file workspace DeepSearch with scoring, deduplication, and evidence synthesis on native targets.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory to scan.
/// - `&str` - User or LLM search query.
/// - `usize` - Maximum number of deduplicated hits to return.
///
/// # Returns
///
/// - `DeepSearchReport` - Complete DeepSearch telemetry and ranked evidence citations.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn run_workspace_deepsearch(
    workspace_root: &Path,
    query: &str,
    max_results: usize,
) -> DeepSearchReport {
    let trimmed: String = query.trim().to_string();
    let query_lower: String = trimmed.to_ascii_lowercase();
    let terms: Vec<String> = tokenize_deepsearch_query(&trimmed);
    let limit: usize = max_results.max(1);
    if terms.is_empty() {
        return DeepSearchReport::new(trimmed, terms, 0, 0, Vec::new());
    }
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    collect_workspace_files(workspace_root, workspace_root, &mut files);
    let mut scanned: usize = 0;
    let mut raw_hits: Vec<DeepSearchHit> = Vec::new();
    for (rel_path, full_path) in files.iter() {
        let bytes: Vec<u8> = match fs::read(full_path) {
            Ok(data) => data,
            Err(_) => continue,
        };
        if bytes.contains(&0) {
            continue;
        }
        let text: String = match String::from_utf8(bytes) {
            Ok(valid) => valid,
            Err(_) => continue,
        };
        scanned = scanned.saturating_add(1);
        for (idx, line) in text.lines().enumerate() {
            let score: u32 = score_deepsearch_line(rel_path, line, &query_lower, &terms);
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
    let raw_count: usize = raw_hits.len();
    let hits: Vec<DeepSearchHit> = deduplicate_and_rank_hits(raw_hits, limit);
    DeepSearchReport::new(trimmed, terms, scanned, raw_count, hits)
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
pub(crate) fn run_workspace_deepsearch(
    workspace_root: &Path,
    query: &str,
    max_results: usize,
) -> DeepSearchReport {
    let _: (&Path, usize) = (workspace_root, max_results);
    let trimmed: String = query.trim().to_string();
    let terms: Vec<String> = tokenize_deepsearch_query(&trimmed);
    DeepSearchReport::new(trimmed, terms, 0, 0, Vec::new())
}
