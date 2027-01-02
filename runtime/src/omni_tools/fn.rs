use super::*;

/// Returns the default persistent JSON path (`~/.euv-agent/memory.json`) for cross-session long-term memories.
///
/// # Returns
///
/// - `PathBuf` - Resolved local JSON file path.
#[cfg(test)]
#[must_use]
pub(crate) fn default_omni_memory_path() -> PathBuf {
    if let Some(home) = default_skill_user_home() {
        return home.join(AGENT_CONFIG_DIR_NAME).join(OMNI_MEMORY_FILE_NAME);
    }
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(OMNI_MEMORY_FILE_NAME)
}

/// Resolves an [`OmniMemoryStore`] scoped to `engine` (user home `~/.euv-agent/memory.json` when available, else workspace-local `.euv-agent/memory.json`).
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active workspace runtime engine.
///
/// # Returns
///
/// - `OmniMemoryStore` - Loaded persistent long-term memory store.
#[must_use]
pub(crate) fn omni_memory_store_for_engine(engine: &AgentRuntimeEngine) -> OmniMemoryStore {
    let path: PathBuf = match engine.user_home() {
        Some(home) => home.join(AGENT_CONFIG_DIR_NAME).join(OMNI_MEMORY_FILE_NAME),
        None => engine
            .workspace_root()
            .join(OMNI_SESSION_CONFIG_DIR)
            .join(OMNI_MEMORY_FILE_NAME),
    };
    OmniMemoryStore::open(path)
}

/// Recalls the top `limit` long-term memories from `store` relevant to `query` using BM25 scoring.
///
/// # Arguments
///
/// - `&OmniMemoryStore` - Active long-term memory store.
/// - `&str` - Natural-language or keyword recall query.
/// - `usize` - Maximum number of hits to return (`0` defaults to [`DEFAULT_MEMORY_SEARCH_LIMIT`]).
///
/// # Returns
///
/// - `Vec<OmniMemorySearchHit>` - Ranked relevant memory hits.
#[cfg(test)]
#[must_use]
pub(crate) fn recall_relevant_memories(
    store: &OmniMemoryStore,
    query: &str,
    limit: usize,
) -> Vec<OmniMemorySearchHit> {
    store.search_memories(query, limit)
}

/// Formats the current local timestamp string recorded on memory entries and exports.
///
/// # Returns
///
/// - `String` - Formatted `YYYY-MM-DD HH:MM:SS` local timestamp.
#[must_use]
pub(crate) fn current_omni_timestamp() -> String {
    format_runtime_local_timestamp(OMNI_TIMESTAMP_FORMAT)
}

/// Generates a deterministic-prefix unique identifier for a newly inserted memory entry.
///
/// # Arguments
///
/// - `&str` - Memory key used to derive a readable slug suffix.
///
/// # Returns
///
/// - `String` - Unique memory identifier string.
#[must_use]
pub(crate) fn next_omni_memory_id(key: &str) -> String {
    let slug: String = key
        .chars()
        .map(|ch: char| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .take(24)
        .collect();
    #[cfg(not(target_arch = "wasm32"))]
    {
        let nanos: u128 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|dur: Duration| dur.as_nanos())
            .unwrap_or(0);
        format!("mem-{nanos}-{slug}")
    }
    #[cfg(target_arch = "wasm32")]
    {
        format!("mem-wasm-{slug}")
    }
}

/// Loads persisted [`OmniMemoryEntry`] records from `path`, returning an empty vector when absent or invalid.
///
/// # Arguments
///
/// - `&Path` - Source JSON file path.
///
/// # Returns
///
/// - `Vec<OmniMemoryEntry>` - Loaded entries or empty vector.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_omni_memory_entries(path: &Path) -> Vec<OmniMemoryEntry> {
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    from_str::<Vec<OmniMemoryEntry>>(&raw).unwrap_or_default()
}

/// WebAssembly stub returning an empty memory entry list.
///
/// # Arguments
///
/// - `&Path` - Unused path on WebAssembly.
///
/// # Returns
///
/// - `Vec<OmniMemoryEntry>` - Empty vector on WebAssembly.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn load_omni_memory_entries(path: &Path) -> Vec<OmniMemoryEntry> {
    let _: &Path = path;
    Vec::new()
}

/// Atomically persists `entries` as pretty-printed JSON to `path` via sibling `.tmp` and rename.
///
/// # Arguments
///
/// - `&Path` - Destination JSON file path.
/// - `&[OmniMemoryEntry]` - Memory entries to serialize and write.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on durable commit or error description.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save_omni_memory_entries(
    path: &Path,
    entries: &[OmniMemoryEntry],
) -> Result<(), String> {
    let json_text: String = to_string_pretty(entries)
        .map_err(|err: Error| format!("serialize omni memory store failed: {err}"))?;
    atomic_write_text_file(path, &json_text)
}

/// WebAssembly no-op stub for `save_omni_memory_entries`.
///
/// # Arguments
///
/// - `&Path` - Unused destination path on WebAssembly.
/// - `&[OmniMemoryEntry]` - Unused entries slice on WebAssembly.
///
/// # Returns
///
/// - `Result<(), String>` - Always `Ok(())` on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) fn save_omni_memory_entries(
    path: &Path,
    entries: &[OmniMemoryEntry],
) -> Result<(), String> {
    let _: (&Path, &[OmniMemoryEntry]) = (path, entries);
    Ok(())
}

/// Normalizes, deduplicates, and lowercases user-supplied memory tags.
///
/// # Arguments
///
/// - `Vec<String>` - Raw tag list.
///
/// # Returns
///
/// - `Vec<String>` - Deduplicated non-empty lowercase tags.
#[must_use]
pub(crate) fn normalize_memory_tags(tags: Vec<String>) -> Vec<String> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut out: Vec<String> = Vec::new();
    for raw in tags.into_iter() {
        let clean: String = raw.trim().to_ascii_lowercase();
        if !clean.is_empty() && seen.insert(clean.clone()) {
            out.push(clean);
        }
    }
    out
}

/// Returns `true` when `ch` falls in CJK ideograph, Kana, or Hangul syllable ranges.
///
/// # Arguments
///
/// - `char` - Unicode scalar value to test.
///
/// # Returns
///
/// - `bool` - `true` when `ch` should be segmented into CJK unigrams and overlapping bigrams.
#[must_use]
fn is_cjk_char(ch: char) -> bool {
    matches!(
        ch as u32,
        0x3040..=0x309F
            | 0x30A0..=0x30FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xAC00..=0xD7AF
            | 0xF900..=0xFAFF
            | 0x20000..=0x2A6DF
    )
}

/// Emits unigrams and overlapping 2-character bigrams for a contiguous CJK run and clears the buffer.
///
/// Streams CJK unigrams and overlapping bigrams from `cjk_run` directly into `on_token` without allocating intermediate `Vec<String>` buffers.
///
/// # Arguments
///
/// - `&mut Vec<char>` - Buffered contiguous CJK characters to flush.
/// - `&mut String` - Reusable scratch buffer for formatting single characters and bigrams.
/// - `&mut F` - Callback invoked with each emitted token slice.
fn flush_cjk_run_each<F>(cjk_run: &mut Vec<char>, scratch: &mut String, on_token: &mut F)
where
    F: FnMut(&str),
{
    if cjk_run.is_empty() {
        return;
    }
    for &ch in cjk_run.iter() {
        scratch.clear();
        scratch.push(ch);
        on_token(scratch.as_str());
    }
    for pair in cjk_run.windows(2) {
        scratch.clear();
        scratch.push(pair[0]);
        scratch.push(pair[1]);
        on_token(scratch.as_str());
    }
    cjk_run.clear();
}

/// Streams lowercase alphanumeric words plus CJK unigrams and overlapping bigrams from `text` into `on_token` reusing caller-owned scratch buffers with zero per-token heap allocations.
///
/// # Arguments
///
/// - `&str` - Input UTF-8 text to tokenize.
/// - `&mut String` - Reusable buffer for the active alphanumeric token.
/// - `&mut Vec<char>` - Reusable buffer for contiguous CJK runs.
/// - `&mut String` - Reusable scratch buffer for emitting CJK unigrams and bigrams.
/// - `&mut F` - Callback invoked once per emitted token slice.
fn for_each_bm25_token<F>(
    text: &str,
    current: &mut String,
    cjk_run: &mut Vec<char>,
    cjk_scratch: &mut String,
    on_token: &mut F,
) where
    F: FnMut(&str),
{
    current.clear();
    cjk_run.clear();
    for ch in text.chars() {
        if is_cjk_char(ch) {
            if !current.is_empty() {
                on_token(current.as_str());
                current.clear();
            }
            cjk_run.push(ch);
        } else if ch.is_alphanumeric() {
            flush_cjk_run_each(cjk_run, cjk_scratch, on_token);
            if ch.is_ascii() {
                current.push(ch.to_ascii_lowercase());
            } else {
                for lower_ch in ch.to_lowercase() {
                    current.push(lower_ch);
                }
            }
        } else {
            flush_cjk_run_each(cjk_run, cjk_scratch, on_token);
            if !current.is_empty() {
                on_token(current.as_str());
                current.clear();
            }
        }
    }
    flush_cjk_run_each(cjk_run, cjk_scratch, on_token);
    if !current.is_empty() {
        on_token(current.as_str());
        current.clear();
    }
}

/// Tokenizes arbitrary UTF-8 text into lowercase alphanumeric words plus CJK unigrams and overlapping bigrams for BM25 scoring.
///
/// # Arguments
///
/// - `&str` - Input text to tokenize.
///
/// # Returns
///
/// - `Vec<String>` - Ordered lowercase search tokens including CJK unigrams and bigrams.
#[must_use]
pub(crate) fn tokenize_for_bm25(text: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    let mut current: String = String::new();
    let mut cjk_run: Vec<char> = Vec::new();
    let mut cjk_scratch: String = String::new();
    for_each_bm25_token(
        text,
        &mut current,
        &mut cjk_run,
        &mut cjk_scratch,
        &mut |tok: &str| {
            tokens.push(tok.to_string());
        },
    );
    tokens
}

/// Scores field-weighted documents against `query` using Okapi BM25 over [`tokenize_for_bm25`] tokens with flat query-indexed term frequency arrays and zero per-document `HashMap` allocations.
///
/// # Arguments
///
/// - `&[Vec<(&str, f64)>]` - Per-document list of `(field_text, weight)` pairs.
/// - `&str` - Raw search query string.
///
/// # Returns
///
/// - `Vec<(usize, f64)>` - Matching `(doc_index, score)` pairs with `score > 0.0`.
#[must_use]
pub(crate) fn score_weighted_texts_bm25(
    docs: &[Vec<(&str, f64)>],
    query: &str,
) -> Vec<(usize, f64)> {
    if docs.is_empty() {
        return Vec::new();
    }
    let query_tokens: Vec<String> = tokenize_for_bm25(query);
    if query_tokens.is_empty() {
        return Vec::new();
    }
    let mut unique_query: Vec<String> = Vec::with_capacity(query_tokens.len());
    let mut q_seen: HashSet<String> = HashSet::with_capacity(query_tokens.len());
    for tok in query_tokens.into_iter() {
        if q_seen.insert(tok.clone()) {
            unique_query.push(tok);
        }
    }
    let q_len: usize = unique_query.len();
    let mut query_idx: HashMap<&str, usize> = HashMap::with_capacity(q_len);
    for (qi, q_tok) in unique_query.iter().enumerate() {
        let _: Option<usize> = query_idx.insert(q_tok.as_str(), qi);
    }
    let doc_count: usize = docs.len();
    let mut doc_q_tf: Vec<f64> = vec![0.0; doc_count.saturating_mul(q_len)];
    let mut doc_lengths: Vec<f64> = Vec::with_capacity(doc_count);
    let mut q_df: Vec<usize> = vec![0; q_len];
    let mut doc_seen_q: Vec<u32> = vec![0; q_len];
    let mut total_len: f64 = 0.0;
    let mut current: String = String::with_capacity(32);
    let mut cjk_run: Vec<char> = Vec::with_capacity(16);
    let mut cjk_scratch: String = String::with_capacity(8);
    for (doc_idx, fields) in docs.iter().enumerate() {
        let doc_base: usize = doc_idx.saturating_mul(q_len);
        let doc_gen: u32 = (doc_idx as u32).wrapping_add(1);
        if doc_gen == 0 {
            doc_seen_q.fill(0);
        }
        let mut weighted_len: f64 = 0.0;
        for (text, weight) in fields.iter() {
            let w: f64 = *weight;
            if w <= 0.0 {
                continue;
            }
            for_each_bm25_token(
                text,
                &mut current,
                &mut cjk_run,
                &mut cjk_scratch,
                &mut |tok: &str| {
                    weighted_len += w;
                    if let Some(&qi) = query_idx.get(tok) {
                        doc_q_tf[doc_base + qi] += w;
                        if doc_seen_q[qi] != doc_gen {
                            doc_seen_q[qi] = doc_gen;
                            q_df[qi] += 1;
                        }
                    }
                },
            );
        }
        total_len += weighted_len;
        doc_lengths.push(weighted_len);
    }
    let avg_dl: f64 = (total_len / (doc_count as f64)).max(1.0);
    let n_f64: f64 = doc_count as f64;
    let mut q_idf: Vec<f64> = Vec::with_capacity(q_len);
    for &df_cnt in q_df.iter() {
        let df: f64 = df_cnt as f64;
        q_idf.push((((n_f64 - df + 0.5) / (df + 0.5)) + 1.0).ln());
    }
    let mut scored: Vec<(usize, f64)> = Vec::new();
    for (idx, &dl) in doc_lengths.iter().enumerate() {
        let doc_base: usize = idx.saturating_mul(q_len);
        let dl_norm: f64 = BM25_K1 * (1.0 - BM25_B + BM25_B * (dl / avg_dl));
        let mut score: f64 = 0.0;
        for qi in 0..q_len {
            let tf: f64 = doc_q_tf[doc_base + qi];
            if tf <= 0.0 {
                continue;
            }
            let denom: f64 = tf + dl_norm;
            score += q_idf[qi] * ((tf * (BM25_K1 + 1.0)) / denom.max(0.0001));
        }
        if score > 0.0 {
            scored.push((idx, score));
        }
    }
    scored
}

/// Ranks `entries` against `query` using Okapi BM25 relevance scoring over key, tags, and content.
///
/// # Arguments
///
/// - `&[OmniMemoryEntry]` - Corpus of stored memory entries.
/// - `&str` - Search query string.
/// - `usize` - Maximum number of ranked hits to return.
///
/// # Returns
///
/// - `Vec<OmniMemorySearchHit>` - Ranked hits sorted by descending BM25 score.
#[must_use]
pub(crate) fn score_memories_bm25(
    entries: &[OmniMemoryEntry],
    query: &str,
    limit: usize,
) -> Vec<OmniMemorySearchHit> {
    if entries.is_empty() || limit == 0 {
        return Vec::new();
    }
    if tokenize_for_bm25(query).is_empty() {
        let mut recent: Vec<OmniMemorySearchHit> = entries
            .iter()
            .rev()
            .take(limit)
            .map(|entry: &OmniMemoryEntry| OmniMemorySearchHit::new(entry.clone(), 1.0))
            .collect();
        recent.sort_by(|a: &OmniMemorySearchHit, b: &OmniMemorySearchHit| {
            b.get_entry()
                .get_updated_at()
                .cmp(a.get_entry().get_updated_at())
                .then_with(|| a.get_entry().get_key().cmp(b.get_entry().get_key()))
        });
        return recent;
    }
    let docs: Vec<Vec<(&str, f64)>> = entries
        .iter()
        .map(|entry: &OmniMemoryEntry| {
            let mut fields: Vec<(&str, f64)> = Vec::with_capacity(entry.get_tags().len() + 2);
            fields.push((entry.get_key().as_str(), 2.0));
            for tag in entry.get_tags().iter() {
                fields.push((tag.as_str(), 2.0));
            }
            fields.push((entry.get_content().as_str(), 1.0));
            fields
        })
        .collect();
    let mut scored: Vec<OmniMemorySearchHit> = score_weighted_texts_bm25(&docs, query)
        .into_iter()
        .map(|(idx, score): (usize, f64)| OmniMemorySearchHit::new(entries[idx].clone(), score))
        .collect();
    scored.sort_by(|a: &OmniMemorySearchHit, b: &OmniMemorySearchHit| {
        b.get_score()
            .total_cmp(&a.get_score())
            .then_with(|| {
                b.get_entry()
                    .get_updated_at()
                    .cmp(a.get_entry().get_updated_at())
            })
            .then_with(|| a.get_entry().get_key().cmp(b.get_entry().get_key()))
    });
    scored.truncate(limit);
    scored
}

/// Validates that `raw_url` is a clean `http://` or `https://` URL without embedded whitespace.
///
/// # Arguments
///
/// - `&str` - Candidate URL string.
///
/// # Returns
///
/// - `Result<String, String>` - Trimmed validated URL or validation error.
pub(crate) fn validate_http_url(raw_url: &str) -> Result<String, String> {
    let trimmed: &str = raw_url.trim();
    let lower: String = trimmed.to_ascii_lowercase();
    let valid_scheme: bool =
        lower.starts_with(OMNI_HTTP_SCHEME) || lower.starts_with(OMNI_HTTPS_SCHEME);
    if !valid_scheme || trimmed.chars().any(char::is_whitespace) {
        return Err(ERR_OMNI_INVALID_URL.to_string());
    }
    let after_scheme: &str = if lower.starts_with(OMNI_HTTPS_SCHEME) {
        &trimmed[OMNI_HTTPS_SCHEME.len()..]
    } else {
        &trimmed[OMNI_HTTP_SCHEME.len()..]
    };
    let host: &str = after_scheme.split('/').next().unwrap_or("");
    if host.is_empty() {
        return Err(ERR_OMNI_INVALID_URL.to_string());
    }
    Ok(trimmed.to_string())
}

/// Percent-encodes a UTF-8 query component safely for HTTP query strings.
///
/// # Arguments
///
/// - `&str` - Raw query string.
///
/// # Returns
///
/// - `String` - RFC 3986 percent-encoded query value.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn url_encode_query_component(raw: &str) -> String {
    let mut out: String = String::with_capacity(raw.len());
    for byte in raw.as_bytes().iter().copied() {
        let is_unreserved: bool =
            byte.is_ascii_alphanumeric() || URL_UNRESERVED_PUNCT.contains(&byte);
        if is_unreserved {
            out.push(byte as char);
        } else if byte == b' ' {
            out.push('+');
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Decodes a percent-encoded URL component (treating `+` as space when decoding query parameters).
///
/// # Arguments
///
/// - `&str` - Percent-encoded input string.
///
/// # Returns
///
/// - `String` - Decoded UTF-8 string.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn url_decode_percent(raw: &str) -> String {
    let bytes: &[u8] = raw.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut idx: usize = 0;
    while idx < bytes.len() {
        let b: u8 = bytes[idx];
        if b == b'+' {
            out.push(b' ');
            idx += 1;
        } else if b == b'%' && idx + 2 < bytes.len() {
            let hi: Option<u8> = hex_nibble(bytes[idx + 1]);
            let lo: Option<u8> = hex_nibble(bytes[idx + 2]);
            if let (Some(h), Some(l)) = (hi, lo) {
                out.push((h << 4) | l);
                idx += 3;
                continue;
            }
            out.push(b);
            idx += 1;
        } else {
            out.push(b);
            idx += 1;
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

/// Converts a single ASCII hex digit byte into its numeric nibble `0..=15`.
///
/// # Arguments
///
/// - `u8` - ASCII byte candidate.
///
/// # Returns
///
/// - `Option<u8>` - Decoded 4-bit value when valid ASCII hex.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Resolves an HTTP redirect `Location` header relative to `current_url`.
///
/// # Arguments
///
/// - `&str` - Current absolute HTTP or HTTPS URL.
/// - `&str` - Raw `Location` header value.
///
/// # Returns
///
/// - `Result<String, String>` - Next absolute HTTP/HTTPS URL or validation error.
#[cfg(not(target_arch = "wasm32"))]
fn resolve_omni_redirect_url(current_url: &str, location: &str) -> Result<String, String> {
    let loc: &str = location.trim();
    let lower_loc: String = loc.to_ascii_lowercase();
    if lower_loc.starts_with(OMNI_HTTP_SCHEME) || lower_loc.starts_with(OMNI_HTTPS_SCHEME) {
        return validate_http_url(loc);
    }
    let lower_cur: String = current_url.to_ascii_lowercase();
    let (scheme, after_scheme): (&str, &str) = if lower_cur.starts_with(OMNI_HTTPS_SCHEME) {
        (OMNI_HTTPS_SCHEME, &current_url[OMNI_HTTPS_SCHEME.len()..])
    } else if lower_cur.starts_with(OMNI_HTTP_SCHEME) {
        (OMNI_HTTP_SCHEME, &current_url[OMNI_HTTP_SCHEME.len()..])
    } else {
        return Err(ERR_OMNI_INVALID_URL.to_string());
    };
    let authority: &str = after_scheme.split('/').next().unwrap_or("");
    if authority.is_empty() {
        return Err(ERR_OMNI_INVALID_URL.to_string());
    }
    if let Some(proto_rel) = loc.strip_prefix("//") {
        return validate_http_url(&format!("{scheme}{proto_rel}"));
    }
    if loc.starts_with('/') {
        return validate_http_url(&format!("{scheme}{authority}{loc}"));
    }
    let base_dir: &str = current_url
        .rsplit_once('/')
        .map(|(prefix, _): (&str, &str)| prefix)
        .unwrap_or(current_url);
    validate_http_url(&format!("{base_dir}/{loc}"))
}

/// Performs a bounded HTTP GET using `http-request` with manual redirect tracking, returning `(final_url, status_code, content_type, body_text, redirect_count)`.
///
/// # Arguments
///
/// - `&str` - Initial HTTP or HTTPS URL.
///
/// # Returns
///
/// - `Result<(String, u16, String, String, usize), String>` - Final response metadata and decoded text body.
#[cfg(not(target_arch = "wasm32"))]
fn fetch_http_text_following_redirects(
    initial_url: &str,
) -> Result<(String, u16, String, String, usize), String> {
    let validated: String = validate_http_url(initial_url)?;
    let client: HttpClient = HttpClient::builder()
        .timeout(OMNI_HTTP_TIMEOUT_MS)
        .connect_timeout(OMNI_HTTP_CONNECT_TIMEOUT_MS)
        .decode(true)
        .no_redirect()
        .build();
    let mut current_url: String = validated;
    let mut visited: HashSet<String> = HashSet::new();
    let policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    let cancel: AtomicBool = AtomicBool::new(false);
    for redirect_count in 0..=MAX_WEB_REDIRECTS {
        if !visited.insert(current_url.clone()) {
            return Err(ERR_OMNI_TOO_MANY_REDIRECTS.to_string());
        }
        let mut attempt: usize = 0;
        let resp: HttpResponse = loop {
            let mut req: RequestBuilder = client.get(&current_url);
            let _: &mut RequestBuilder = req
                .header(OMNI_HEADER_USER_AGENT, OMNI_WEB_USER_AGENT)
                .header(OMNI_HEADER_ACCEPT, OMNI_WEB_ACCEPT);
            match req.send() {
                Ok(r) => {
                    let st_u16: u16 = u16::try_from(r.get_status_code()).unwrap_or(500);
                    if OMNI_HTTP_REDIRECT_STATUSES.contains(&r.get_status_code()) || r.is_success()
                    {
                        break r;
                    }
                    let retry_after: Option<u64> =
                        r.get_header(HTTP_HEADER_RETRY_AFTER).and_then(|v: &str| {
                            parse_retry_after_secs(v, policy.get_retry_after_cap_secs())
                        });
                    let err_msg: String = format_http_status_error(&current_url, st_u16, &r.text());
                    if attempt >= policy.get_max_retries()
                        || classify_http_failure(Some(st_u16), &err_msg)
                            == HttpRetryDisposition::NonRetryable
                    {
                        return Err(err_msg);
                    }
                    let delay_ms: u64 = policy.compute_backoff_ms(attempt, retry_after);
                    attempt = attempt.saturating_add(1);
                    if sleep_with_cancel_polling(delay_ms, policy.get_cancel_poll_ms(), &cancel) {
                        return Err(HTTP_ERR_CANCELLED.to_string());
                    }
                }
                Err(err) => {
                    let err_msg: String = format!("HTTP GET `{current_url}` failed: {err}");
                    if attempt >= policy.get_max_retries()
                        || classify_http_failure(None, &err_msg)
                            == HttpRetryDisposition::NonRetryable
                    {
                        return Err(err_msg);
                    }
                    let delay_ms: u64 = policy.compute_backoff_ms(attempt, None);
                    attempt = attempt.saturating_add(1);
                    if sleep_with_cancel_polling(delay_ms, policy.get_cancel_poll_ms(), &cancel) {
                        return Err(HTTP_ERR_CANCELLED.to_string());
                    }
                }
            }
        };
        let status: usize = resp.get_status_code();
        if OMNI_HTTP_REDIRECT_STATUSES.contains(&status) {
            let Some(loc) = resp.location() else {
                return Err(format!("HTTP {status} redirect missing Location header"));
            };
            current_url = resolve_omni_redirect_url(&current_url, loc)?;
            continue;
        }
        let content_type: String = resp.content_type().unwrap_or("").to_string();
        let body: String = resp.text();
        return Ok((
            current_url,
            status as u16,
            content_type,
            body,
            redirect_count,
        ));
    }
    Err(ERR_OMNI_TOO_MANY_REDIRECTS.to_string())
}

/// Decodes common named and numeric HTML character entities into UTF-8 text.
///
/// # Arguments
///
/// - `&str` - HTML text fragment possibly containing character entities.
///
/// # Returns
///
/// - `String` - Decoded UTF-8 text.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn decode_html_entities(input: &str) -> String {
    let basic: String = input
        .replace(HTML_ENT_AMP, "&")
        .replace(HTML_ENT_LT, "<")
        .replace(HTML_ENT_GT, ">")
        .replace(HTML_ENT_QUOT, "\"")
        .replace(HTML_ENT_SQ, "'")
        .replace(HTML_ENT_APOS, "'")
        .replace(HTML_ENT_NBSP, " ");
    let mut out: String = String::with_capacity(basic.len());
    let chars: Vec<char> = basic.chars().collect();
    let mut idx: usize = 0;
    while idx < chars.len() {
        if chars[idx] == '&' && idx + 3 < chars.len() && chars[idx + 1] == '#' {
            let mut end: usize = idx + 2;
            while end < chars.len() && end - idx < 10 && chars[end] != ';' {
                end += 1;
            }
            if end < chars.len() && chars[end] == ';' {
                let num_str: String = chars[(idx + 2)..end].iter().collect();
                let parsed: Option<u32> = if let Some(hex) = num_str
                    .strip_prefix('x')
                    .or_else(|| num_str.strip_prefix('X'))
                {
                    u32::from_str_radix(hex, 16).ok()
                } else {
                    num_str.parse::<u32>().ok()
                };
                if let Some(code) = parsed
                    && let Some(decoded_ch) = char::from_u32(code)
                {
                    out.push(decoded_ch);
                    idx = end + 1;
                    continue;
                }
            }
        }
        out.push(chars[idx]);
        idx += 1;
    }
    out
}

/// Strips all occurrences of `<tag ...>...</tag>` case-insensitively from `html`.
///
/// # Arguments
///
/// - `&str` - Source HTML string.
/// - `&str` - Lowercase tag name to strip (for example `"script"`).
///
/// # Returns
///
/// - `String` - HTML with all matching tag subtrees removed.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn strip_html_block_tag(html: &str, tag: &str) -> String {
    let open_pat: String = format!("<{tag}");
    let close_pat: String = format!("</{tag}>");
    let mut current: String = html.to_string();
    loop {
        let lower: String = current.to_ascii_lowercase();
        let Some(start) = lower.find(&open_pat) else {
            break;
        };
        let after_open: usize = start + open_pat.len();
        let valid_boundary: bool = lower
            .as_bytes()
            .get(after_open)
            .is_none_or(|b: &u8| HTML_TAG_BOUNDARY_BYTES.contains(b));
        if !valid_boundary {
            let mut rebuilt: String = String::with_capacity(current.len());
            rebuilt.push_str(&current[..after_open]);
            rebuilt.push_str(&strip_html_block_tag(&current[after_open..], tag));
            return rebuilt;
        }
        let end: usize = if let Some(close_rel) = lower[after_open..].find(&close_pat) {
            after_open + close_rel + close_pat.len()
        } else {
            current.len()
        };
        let mut next: String = String::with_capacity(current.len().saturating_sub(end - start));
        next.push_str(&current[..start]);
        next.push_str(&current[end..]);
        current = next;
    }
    current
}

/// Strips all HTML comments (`<!-- ... -->`) from `html`.
///
/// # Arguments
///
/// - `&str` - Source HTML string.
///
/// # Returns
///
/// - `String` - HTML with comments removed.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn strip_html_comments(html: &str) -> String {
    let mut current: String = html.to_string();
    while let Some(start) = current.find(HTML_COMMENT_OPEN) {
        let after_open: usize = start + HTML_COMMENT_OPEN.len();
        let end: usize = if let Some(close_rel) = current[after_open..].find(HTML_COMMENT_CLOSE) {
            after_open + close_rel + HTML_COMMENT_CLOSE.len()
        } else {
            current.len()
        };
        let mut next: String = String::with_capacity(current.len().saturating_sub(end - start));
        next.push_str(&current[..start]);
        next.push_str(&current[end..]);
        current = next;
    }
    current
}

/// Extracts the decoded text inside the first `<title>...</title>` element when present.
///
/// # Arguments
///
/// - `&str` - Raw HTML document.
///
/// # Returns
///
/// - `String` - Trimmed decoded title text or empty string.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn extract_html_title(html: &str) -> String {
    let lower: String = html.to_ascii_lowercase();
    let Some(open_idx) = lower.find(HTML_TITLE_OPEN) else {
        return String::new();
    };
    let Some(gt_rel) = lower[open_idx..].find('>') else {
        return String::new();
    };
    let content_start: usize = open_idx + gt_rel + 1;
    let Some(close_rel) = lower[content_start..].find(HTML_TITLE_CLOSE) else {
        return String::new();
    };
    let raw_title: &str = &html[content_start..(content_start + close_rel)];
    decode_html_entities(raw_title)
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ")
}

/// Extracts an `href="..."` or `href='...'` attribute value from an HTML opening tag string.
///
/// # Arguments
///
/// - `&str` - Tag body between `<` and `>`.
///
/// # Returns
///
/// - `Option<String>` - Decoded href string when present and non-empty.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn extract_href_attr(tag_body: &str) -> Option<String> {
    let lower: String = tag_body.to_ascii_lowercase();
    let idx: usize = lower.find(HTML_ATTR_HREF)?;
    let rest: &str = tag_body[(idx + HTML_ATTR_HREF.len())..].trim_start();
    let raw: &str = if let Some(after_q) = rest.strip_prefix('"') {
        after_q.split('"').next().unwrap_or("")
    } else if let Some(after_q) = rest.strip_prefix('\'') {
        after_q.split('\'').next().unwrap_or("")
    } else {
        rest.split_whitespace().next().unwrap_or("")
    };
    let decoded: String = decode_html_entities(raw).trim().to_string();
    if decoded.is_empty() {
        None
    } else {
        Some(decoded)
    }
}

/// Extracts the inner plain text of an HTML fragment by stripping all angle-bracket tags and decoding entities.
///
/// # Arguments
///
/// - `&str` - HTML fragment.
///
/// # Returns
///
/// - `String` - Normalized single-space plain text.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn strip_all_tags_plain(fragment: &str) -> String {
    let mut out: String = String::with_capacity(fragment.len());
    let mut in_tag: bool = false;
    for ch in fragment.chars() {
        if ch == '<' {
            in_tag = true;
            out.push(' ');
        } else if ch == '>' {
            in_tag = false;
        } else if !in_tag {
            out.push(ch);
        }
    }
    decode_html_entities(&out)
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ")
}

/// Converts an HTML document into `(title, clean_markdown)` by stripping scripts/styles/noscript/svg/comments and preserving headings, links, list items, and paragraphs.
///
/// # Arguments
///
/// - `&str` - Raw HTML document string.
///
/// # Returns
///
/// - `(String, String)` - Extracted page title and readable Markdown text.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn html_to_clean_markdown(html: &str) -> (String, String) {
    let title: String = extract_html_title(html);
    let mut cleaned: String = strip_html_comments(html);
    for tag in HTML_STRIP_BLOCKS.iter() {
        cleaned = strip_html_block_tag(&cleaned, tag);
    }
    cleaned = strip_html_block_tag(&cleaned, "title");
    let mut out: String = String::with_capacity(cleaned.len() / 2);
    let bytes: &[u8] = cleaned.as_bytes();
    let mut idx: usize = 0;
    let mut active_link_href: Option<String> = None;
    let mut active_link_text: String = String::new();
    while idx < bytes.len() {
        if bytes[idx] == b'<' {
            let Some(rel_end) = cleaned[idx..].find('>') else {
                break;
            };
            let tag_inner: &str = cleaned[(idx + 1)..(idx + rel_end)].trim();
            idx += rel_end + 1;
            let is_closing: bool = tag_inner.starts_with('/');
            let name_src: &str = tag_inner.trim_start_matches('/');
            let tag_name: String = name_src
                .split(|c: char| c.is_whitespace() || c == '/')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            if tag_name == "a" {
                if !is_closing {
                    active_link_href = extract_href_attr(tag_inner);
                    active_link_text.clear();
                } else {
                    let link_label: String = decode_html_entities(&active_link_text)
                        .split_whitespace()
                        .collect::<Vec<&str>>()
                        .join(" ");
                    if let Some(href) = active_link_href.take() {
                        if !link_label.is_empty() {
                            out.push_str(&format!("[{link_label}]({href})"));
                        }
                    } else if !link_label.is_empty() {
                        out.push_str(&link_label);
                    }
                    active_link_text.clear();
                }
                continue;
            }
            if active_link_href.is_some() {
                continue;
            }
            match tag_name.as_str() {
                "h1" if !is_closing => out.push_str("\n\n# "),
                "h2" if !is_closing => out.push_str("\n\n## "),
                "h3" if !is_closing => out.push_str("\n\n### "),
                "h4" if !is_closing => out.push_str("\n\n#### "),
                "h5" if !is_closing => out.push_str("\n\n##### "),
                "h6" if !is_closing => out.push_str("\n\n###### "),
                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => out.push_str("\n\n"),
                "li" if !is_closing => out.push_str("\n- "),
                "li" => out.push('\n'),
                _ if HTML_BLOCK_TAGS.contains(&tag_name.as_str()) => out.push('\n'),
                _ => {}
            }
            continue;
        }
        let next_lt: usize = cleaned[idx..]
            .find('<')
            .map(|off: usize| idx + off)
            .unwrap_or(cleaned.len());
        let text_chunk: &str = &cleaned[idx..next_lt];
        if active_link_href.is_some() {
            active_link_text.push_str(text_chunk);
        } else {
            out.push_str(&decode_html_entities(text_chunk));
        }
        idx = next_lt;
    }
    let mut normalized_lines: Vec<String> = Vec::new();
    let mut last_blank: bool = true;
    for raw_line in out.lines() {
        let collapsed: String = raw_line.split_whitespace().collect::<Vec<&str>>().join(" ");
        if collapsed.is_empty() {
            if !last_blank {
                normalized_lines.push(String::new());
                last_blank = true;
            }
        } else {
            normalized_lines.push(collapsed);
            last_blank = false;
        }
    }
    let body: String = normalized_lines.join("\n").trim().to_string();
    (title, body)
}

/// Fetches `url` over HTTP or HTTPS following redirects via `http-request` and returns clean readable Markdown bounded to `max_chars`.
///
/// # Arguments
///
/// - `&str` - Target `http://` or `https://` URL.
/// - `usize` - Maximum characters in the returned body (`0` defaults to [`DEFAULT_WEB_FETCH_MAX_CHARS`]).
///
/// # Returns
///
/// - `Result<WebFetchResult, String>` - Structured fetch result with title, Markdown body, status, and redirect count.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn execute_web_fetch(url: &str, max_chars: usize) -> Result<WebFetchResult, String> {
    let effective_max: usize = if max_chars == 0 {
        DEFAULT_WEB_FETCH_MAX_CHARS
    } else {
        max_chars
    };
    let (final_url, status_code, content_type, body, redirect_count): (
        String,
        u16,
        String,
        String,
        usize,
    ) = fetch_http_text_following_redirects(url)?;
    let ct_lower: String = content_type.to_ascii_lowercase();
    let trimmed_start: String = body
        .trim_start()
        .chars()
        .take(32)
        .collect::<String>()
        .to_ascii_lowercase();
    let is_html: bool = ct_lower.contains(OMNI_CONTENT_TYPE_HTML)
        || trimmed_start.starts_with(HTML_DOCTYPE_MARKER)
        || trimmed_start.starts_with(HTML_ROOT_MARKER);
    let (title, full_text): (String, String) = if is_html {
        html_to_clean_markdown(&body)
    } else {
        (String::new(), body.trim().to_string())
    };
    let total_chars: usize = full_text.chars().count();
    let truncated: bool = total_chars > effective_max;
    let markdown: String = if truncated {
        full_text.chars().take(effective_max).collect()
    } else {
        full_text
    };
    Ok(WebFetchResult::new(
        final_url,
        status_code,
        content_type,
        title,
        markdown,
        truncated,
        redirect_count,
    ))
}

/// WebAssembly stub rejecting network `web_fetch` cleanly.
///
/// # Arguments
///
/// - `&str` - Ignored URL on WebAssembly.
/// - `usize` - Ignored character cap on WebAssembly.
///
/// # Returns
///
/// - `Result<WebFetchResult, String>` - Unsupported error diagnostic on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) fn execute_web_fetch(url: &str, max_chars: usize) -> Result<WebFetchResult, String> {
    let _: (&str, usize) = (url, max_chars);
    Err(ERR_OMNI_WASM_UNSUPPORTED.to_string())
}

/// Unwraps DuckDuckGo `/l/?uddg=<encoded_url>` redirect links into their real target URLs.
///
/// # Arguments
///
/// - `&str` - Raw anchor `href` attribute value.
///
/// # Returns
///
/// - `String` - Unwrapped destination URL string.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn unwrap_search_result_url(raw_href: &str) -> String {
    let trimmed: &str = raw_href.trim();
    if let Some(pos) = trimmed.find(DDG_UDDG_PARAM) {
        let after: &str = &trimmed[(pos + DDG_UDDG_PARAM.len())..];
        let encoded: &str = after.split('&').next().unwrap_or("");
        let decoded: String = url_decode_percent(encoded);
        if !decoded.is_empty() {
            return decoded;
        }
    }
    if let Some(proto_rel) = trimmed.strip_prefix("//") {
        return format!("{OMNI_HTTPS_SCHEME}{proto_rel}");
    }
    trimmed.to_string()
}

/// Extracts structured [`WebSearchHit`] entries from DuckDuckGo HTML or generic search result HTML.
///
/// # Arguments
///
/// - `&str` - HTML response body returned by a search endpoint.
/// - `usize` - Maximum number of hits to extract.
///
/// # Returns
///
/// - `Vec<WebSearchHit>` - Extracted search result titles, URLs, and snippets.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn parse_web_search_html(html: &str, max_results: usize) -> Vec<WebSearchHit> {
    if max_results == 0 {
        return Vec::new();
    }
    let mut hits: Vec<WebSearchHit> = Vec::new();
    let lower: String = html.to_ascii_lowercase();
    let mut cursor: usize = 0;
    while hits.len() < max_results && cursor < html.len() {
        let Some(rel_class) = lower[cursor..].find(DDG_RESULT_ANCHOR_CLASS) else {
            break;
        };
        let class_pos: usize = cursor + rel_class;
        let Some(tag_start) = lower[..class_pos].rfind(HTML_ANCHOR_OPEN) else {
            cursor = class_pos + DDG_RESULT_ANCHOR_CLASS.len();
            continue;
        };
        let Some(gt_rel) = html[tag_start..].find('>') else {
            break;
        };
        let tag_end: usize = tag_start + gt_rel;
        let tag_inner: &str = &html[(tag_start + 1)..tag_end];
        let Some(close_rel) = lower[(tag_end + 1)..].find(HTML_ANCHOR_CLOSE) else {
            cursor = tag_end + 1;
            continue;
        };
        let inner_html: &str = &html[(tag_end + 1)..(tag_end + 1 + close_rel)];
        let after_anchor: usize = tag_end + 1 + close_rel + HTML_ANCHOR_CLOSE.len();
        let next_anchor_pos: usize = lower[after_anchor..]
            .find(DDG_RESULT_ANCHOR_CLASS)
            .map(|off: usize| after_anchor + off)
            .unwrap_or(html.len());
        let snippet: String = extract_ddg_snippet(&html[after_anchor..next_anchor_pos]);
        let title: String = strip_all_tags_plain(inner_html);
        if let Some(raw_href) = extract_href_attr(tag_inner) {
            let resolved_url: String = unwrap_search_result_url(&raw_href);
            if !title.is_empty() && !resolved_url.is_empty() {
                hits.push(WebSearchHit::new(title, resolved_url, snippet));
            }
        }
        cursor = after_anchor;
    }
    if !hits.is_empty() {
        return hits;
    }
    let mut seen_urls: HashSet<String> = HashSet::new();
    cursor = 0;
    while hits.len() < max_results && cursor < html.len() {
        let Some(rel_a) = lower[cursor..].find(HTML_ANCHOR_OPEN) else {
            break;
        };
        let tag_start: usize = cursor + rel_a;
        let Some(gt_rel) = html[tag_start..].find('>') else {
            break;
        };
        let tag_end: usize = tag_start + gt_rel;
        let tag_inner: &str = &html[(tag_start + 1)..tag_end];
        let Some(close_rel) = lower[(tag_end + 1)..].find(HTML_ANCHOR_CLOSE) else {
            cursor = tag_end + 1;
            continue;
        };
        let inner_html: &str = &html[(tag_end + 1)..(tag_end + 1 + close_rel)];
        cursor = tag_end + 1 + close_rel + HTML_ANCHOR_CLOSE.len();
        let title: String = strip_all_tags_plain(inner_html);
        if let Some(raw_href) = extract_href_attr(tag_inner) {
            let resolved_url: String = unwrap_search_result_url(&raw_href);
            let is_http: bool = resolved_url.starts_with(OMNI_HTTP_SCHEME)
                || resolved_url.starts_with(OMNI_HTTPS_SCHEME);
            if is_http && !title.is_empty() && seen_urls.insert(resolved_url.clone()) {
                hits.push(WebSearchHit::new(title, resolved_url, String::new()));
            }
        }
    }
    hits
}

/// Extracts the text of the first element carrying `result__snippet` inside a single search result slice.
///
/// # Arguments
///
/// - `&str` - HTML slice between two DuckDuckGo result anchors.
///
/// # Returns
///
/// - `String` - Decoded plain-text snippet or empty string.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn extract_ddg_snippet(slice: &str) -> String {
    let lower: String = slice.to_ascii_lowercase();
    let Some(class_pos) = lower.find(DDG_RESULT_SNIPPET_CLASS) else {
        return String::new();
    };
    let Some(gt_rel) = slice[class_pos..].find('>') else {
        return String::new();
    };
    let content_start: usize = class_pos + gt_rel + 1;
    let Some(close_rel) = slice[content_start..].find("</") else {
        return String::new();
    };
    strip_all_tags_plain(&slice[content_start..(content_start + close_rel)])
}

/// Parses structured [`WebSearchHit`] items from a JSON search response (`{"results": [...]}` or `[...]`).
///
/// # Arguments
///
/// - `&str` - JSON response body.
/// - `usize` - Maximum number of hits to extract.
///
/// # Returns
///
/// - `Vec<WebSearchHit>` - Parsed search hits.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn parse_web_search_json(body: &str, max_results: usize) -> Vec<WebSearchHit> {
    let Ok(val) = from_str::<Value>(body) else {
        return Vec::new();
    };
    let items_opt: Option<&Vec<Value>> = val
        .as_array()
        .or_else(|| val.get(OMNI_KEY_RESULTS).and_then(|v: &Value| v.as_array()))
        .or_else(|| val.get(OMNI_KEY_HITS).and_then(|v: &Value| v.as_array()));
    let Some(items) = items_opt else {
        return Vec::new();
    };
    let mut hits: Vec<WebSearchHit> = Vec::new();
    for item in items.iter().take(max_results) {
        let title: String = item
            .get(OMNI_KEY_TITLE)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let url: String = item
            .get(OMNI_KEY_URL)
            .or_else(|| item.get(SEARCH_KEY_LINK))
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let snippet: String = item
            .get(OMNI_KEY_SNIPPET)
            .or_else(|| item.get(SEARCH_KEY_DESCRIPTION))
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if !title.is_empty() && !url.is_empty() {
            hits.push(WebSearchHit::new(title, url, snippet));
        }
    }
    hits
}

/// Queries a configurable search endpoint (or DuckDuckGo HTML by default) via `http-request` and returns structured search hits.
///
/// # Arguments
///
/// - `&str` - Search query string.
/// - `usize` - Maximum number of hits (`0` defaults to [`DEFAULT_WEB_SEARCH_MAX_RESULTS`]).
/// - `Option<&str>` - Optional custom HTTP/HTTPS search endpoint override.
///
/// # Returns
///
/// - `Result<Vec<WebSearchHit>, String>` - Structured list of search hits or network/validation error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn execute_web_search(
    query: &str,
    max_results: usize,
    endpoint_override: Option<&str>,
) -> Result<Vec<WebSearchHit>, String> {
    let trimmed_query: &str = query.trim();
    if trimmed_query.is_empty() {
        return Err(ERR_OMNI_EMPTY_QUERY.to_string());
    }
    let effective_max: usize = if max_results == 0 {
        DEFAULT_WEB_SEARCH_MAX_RESULTS
    } else {
        max_results
    };
    let base_endpoint: String = match endpoint_override
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty())
    {
        Some(custom) => validate_http_url(custom)?,
        None => DEFAULT_WEB_SEARCH_ENDPOINT.to_string(),
    };
    let encoded_q: String = url_encode_query_component(trimmed_query);
    let search_url: String = if base_endpoint.contains('?') {
        format!("{base_endpoint}&q={encoded_q}")
    } else {
        format!("{base_endpoint}?q={encoded_q}")
    };
    let (_final_url, _status, content_type, body, _redirects): (
        String,
        u16,
        String,
        String,
        usize,
    ) = fetch_http_text_following_redirects(&search_url)?;
    let ct_lower: String = content_type.to_ascii_lowercase();
    if ct_lower.contains(OMNI_CONTENT_TYPE_JSON)
        || body.trim_start().starts_with('{')
        || body.trim_start().starts_with('[')
    {
        let json_hits: Vec<WebSearchHit> = parse_web_search_json(&body, effective_max);
        if !json_hits.is_empty() {
            return Ok(json_hits);
        }
    }
    Ok(parse_web_search_html(&body, effective_max))
}

/// WebAssembly stub rejecting network `web_search` cleanly.
///
/// # Arguments
///
/// - `&str` - Ignored query on WebAssembly.
/// - `usize` - Ignored max results on WebAssembly.
/// - `Option<&str>` - Ignored endpoint override on WebAssembly.
///
/// # Returns
///
/// - `Result<Vec<WebSearchHit>, String>` - Unsupported error diagnostic on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) fn execute_web_search(
    query: &str,
    max_results: usize,
    endpoint_override: Option<&str>,
) -> Result<Vec<WebSearchHit>, String> {
    let _: (&str, usize, Option<&str>) = (query, max_results, endpoint_override);
    Err(ERR_OMNI_WASM_UNSUPPORTED.to_string())
}

/// Resolves the fastest direct `git` executable path, bypassing macOS `/usr/bin/git`'s slow `xcrun` cache shim when a direct binary is installed.
///
/// # Returns
///
/// - `String` - Executable path or fallback `"git"` binary name.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn resolve_git_program() -> String {
    #[cfg(target_os = "macos")]
    {
        OMNI_MACOS_DIRECT_GIT_PATHS
            .iter()
            .find(|candidate: &&&str| Path::new(candidate).is_file())
            .map(|candidate: &&str| (*candidate).to_string())
            .unwrap_or_else(|| OMNI_GIT_CMD.to_string())
    }
    #[cfg(not(target_os = "macos"))]
    {
        OMNI_GIT_CMD.to_string()
    }
}

/// Runs `git status --porcelain=v1 -b` inside the sandbox and parses changed files cleanly.
///
/// # Arguments
///
/// - `&SandboxEngine` - Enforcing sandbox engine.
/// - `&Path` - Workspace root directory.
///
/// # Returns
///
/// - `Result<GitStatusSnapshot, String>` - Structured branch and changed-file status snapshot.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn execute_git_status_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
) -> Result<GitStatusSnapshot, String> {
    let mut req: SandboxCommandRequest = SandboxCommandRequest::program(
        resolve_git_program(),
        vec![
            OMNI_GIT_ARG_STATUS.to_string(),
            OMNI_GIT_ARG_PORCELAIN.to_string(),
            OMNI_GIT_ARG_BRANCH.to_string(),
        ],
    );
    let _: &mut SandboxCommandRequest = req.set_cwd(Some(workspace_root.to_path_buf()));
    let output: SandboxCommandOutput =
        sandbox
            .execute_blocking(&req)
            .map_err(|deny: SandboxDecision| {
                format!(
                    "sandbox denied ({}): {}",
                    deny.get_rule(),
                    deny.get_reason()
                )
            })?;
    if output.get_exit_code() != 0 {
        let stderr: String = output.get_stderr().trim().to_string();
        return Err(format!("git status failed: {stderr}"));
    }
    let stdout: &str = output.get_stdout().as_str();
    Ok(parse_git_status_porcelain_output(stdout))
}

/// Parses `git status --porcelain -b` output into a structured [`GitStatusSnapshot`].
///
/// # Arguments
///
/// - `&str` - Raw UTF-8 stdout emitted by `git status --porcelain -b`.
///
/// # Returns
///
/// - `GitStatusSnapshot` - Parsed branch name, clean state, and changed-file entries.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn parse_git_status_porcelain_output(stdout: &str) -> GitStatusSnapshot {
    let mut branch: String = String::new();
    let mut entries: Vec<GitStatusEntry> = Vec::new();
    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix(OMNI_GIT_BRANCH_PREFIX) {
            branch = rest.trim().to_string();
            continue;
        }
        let bytes: &[u8] = line.as_bytes();
        if bytes.len() >= 4 && bytes[0].is_ascii() && bytes[1].is_ascii() && bytes[2] == b' ' {
            let index_status: String = line[0..1].to_string();
            let worktree_status: String = line[1..2].to_string();
            let path: String = line[3..].trim().to_string();
            entries.push(GitStatusEntry::new(index_status, worktree_status, path));
        }
    }
    let clean: bool = entries.is_empty();
    GitStatusSnapshot::new(branch, clean, entries)
}

/// WebAssembly stub rejecting sandboxed `git_status` cleanly.
///
/// # Arguments
///
/// - `&SandboxEngine` - Ignored sandbox engine on WebAssembly.
/// - `&Path` - Ignored workspace root on WebAssembly.
///
/// # Returns
///
/// - `Result<GitStatusSnapshot, String>` - Unsupported error on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) fn execute_git_status_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
) -> Result<GitStatusSnapshot, String> {
    let _: (&SandboxEngine, &Path) = (sandbox, workspace_root);
    Err(ERR_OMNI_WASM_UNSUPPORTED.to_string())
}

/// Runs a read-only `git diff` inside `workspace_root` under `sandbox`, optionally scoped to `rel_path` and/or `--cached`.
///
/// # Arguments
///
/// - `&SandboxEngine` - Enforcing sandbox engine.
/// - `&Path` - Active workspace root directory.
/// - `Option<&str>` - Optional workspace-relative path filter (validated against traversal).
/// - `bool` - When `true`, inspects staged (`--cached`) changes.
///
/// # Returns
///
/// - `Result<String, String>` - Bounded unified diff text or error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn execute_git_diff_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    rel_path: Option<&str>,
    staged: bool,
) -> Result<String, String> {
    let validated_rel: Option<String> =
        match rel_path.map(str::trim).filter(|s: &&str| !s.is_empty()) {
            Some(raw) => {
                let resolved: PathBuf = resolve_sandboxed_path(
                    sandbox,
                    workspace_root,
                    raw,
                    SandboxAccessKind::Read,
                    false,
                )?;
                let canon_ws: PathBuf = canonicalize_with_leaf(workspace_root, Path::new(""))
                    .unwrap_or_else(|_: String| workspace_root.to_path_buf());
                let rel_arg: String = resolved
                    .strip_prefix(&canon_ws)
                    .ok()
                    .map(|p: &Path| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_else(|| raw.trim_start_matches("./").to_string());
                Some(rel_arg)
            }
            None => None,
        };
    let mut args: Vec<String> = vec![OMNI_GIT_ARG_DIFF.to_string()];
    if staged {
        args.push(OMNI_GIT_ARG_CACHED.to_string());
    }
    if let Some(ref clean_rel) = validated_rel {
        args.push(OMNI_GIT_ARG_SEP.to_string());
        args.push(clean_rel.clone());
    }
    let mut req: SandboxCommandRequest =
        SandboxCommandRequest::program(resolve_git_program(), args);
    let _: &mut SandboxCommandRequest = req.set_cwd(Some(workspace_root.to_path_buf()));
    let output: SandboxCommandOutput =
        sandbox
            .execute_blocking(&req)
            .map_err(|deny: SandboxDecision| {
                format!(
                    "sandbox denied ({}): {}",
                    deny.get_rule(),
                    deny.get_reason()
                )
            })?;
    if output.get_exit_code() != 0 {
        let stderr: String = output.get_stderr().trim().to_string();
        return Err(format!("git diff failed: {stderr}"));
    }
    let text: String = output.get_stdout().clone();
    if text.chars().count() > MAX_GIT_DIFF_CHARS {
        let prefix: String = text.chars().take(MAX_GIT_DIFF_CHARS).collect();
        return Ok(format!("{prefix}{GIT_DIFF_TRUNCATED_NOTE}"));
    }
    Ok(text)
}

/// WebAssembly stub rejecting sandboxed `git_diff` cleanly.
///
/// # Arguments
///
/// - `&SandboxEngine` - Ignored sandbox engine on WebAssembly.
/// - `&Path` - Ignored workspace root on WebAssembly.
/// - `Option<&str>` - Ignored path filter on WebAssembly.
/// - `bool` - Ignored staged flag on WebAssembly.
///
/// # Returns
///
/// - `Result<String, String>` - Unsupported error on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) fn execute_git_diff_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    rel_path: Option<&str>,
    staged: bool,
) -> Result<String, String> {
    let _: (&SandboxEngine, &Path, Option<&str>, bool) =
        (sandbox, workspace_root, rel_path, staged);
    Err(ERR_OMNI_WASM_UNSUPPORTED.to_string())
}

/// Runs a read-only `git log` inside `workspace_root` under `sandbox` and returns structured [`GitLogEntry`] commit metadata.
///
/// # Arguments
///
/// - `&SandboxEngine` - Enforcing sandbox engine.
/// - `&Path` - Active workspace root directory.
/// - `usize` - Maximum number of commits (`0` defaults to [`DEFAULT_GIT_LOG_LIMIT`], clamped to [`MAX_GIT_LOG_LIMIT`]).
///
/// # Returns
///
/// - `Result<Vec<GitLogEntry>, String>` - Ordered list of recent commits.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn execute_git_log_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    limit: usize,
) -> Result<Vec<GitLogEntry>, String> {
    let effective_limit: usize = if limit == 0 {
        DEFAULT_GIT_LOG_LIMIT
    } else {
        limit.min(MAX_GIT_LOG_LIMIT)
    };
    let mut req: SandboxCommandRequest = SandboxCommandRequest::program(
        resolve_git_program(),
        vec![
            OMNI_GIT_ARG_LOG.to_string(),
            OMNI_GIT_ARG_COUNT.to_string(),
            effective_limit.to_string(),
            OMNI_GIT_LOG_PRETTY.to_string(),
        ],
    );
    let _: &mut SandboxCommandRequest = req.set_cwd(Some(workspace_root.to_path_buf()));
    let output: SandboxCommandOutput =
        sandbox
            .execute_blocking(&req)
            .map_err(|deny: SandboxDecision| {
                format!(
                    "sandbox denied ({}): {}",
                    deny.get_rule(),
                    deny.get_reason()
                )
            })?;
    if output.get_exit_code() != 0 {
        let stderr: String = output.get_stderr().trim().to_string();
        return Err(format!("git log failed: {stderr}"));
    }
    let stdout: &str = output.get_stdout().as_str();
    let mut entries: Vec<GitLogEntry> = Vec::new();
    for line in stdout.lines() {
        let parts: Vec<&str> = line.split('\x1f').collect();
        if parts.len() >= 5 {
            entries.push(GitLogEntry::new(
                parts[0].to_string(),
                parts[1].to_string(),
                parts[2].to_string(),
                parts[3].to_string(),
                parts[4].to_string(),
            ));
        }
    }
    Ok(entries)
}

/// WebAssembly stub rejecting sandboxed `git_log` cleanly.
///
/// # Arguments
///
/// - `&SandboxEngine` - Ignored sandbox engine on WebAssembly.
/// - `&Path` - Ignored workspace root on WebAssembly.
/// - `usize` - Ignored limit on WebAssembly.
///
/// # Returns
///
/// - `Result<Vec<GitLogEntry>, String>` - Unsupported error on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) fn execute_git_log_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    limit: usize,
) -> Result<Vec<GitLogEntry>, String> {
    let _: (&SandboxEngine, &Path, usize) = (sandbox, workspace_root, limit);
    Err(ERR_OMNI_WASM_UNSUPPORTED.to_string())
}

/// Validates a non-root, non-`.git`, traversal-safe file path strictly inside `workspace_root`.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&str` - Workspace-relative file path.
///
/// # Returns
///
/// - `Result<PathBuf, String>` - Safe resolved path inside `workspace_root`.
#[cfg(test)]
fn resolve_strict_mutable_workspace_file(
    workspace_root: &Path,
    rel_path: &str,
) -> Result<PathBuf, String> {
    if rel_path.contains('\0') {
        return Err(ERR_OMNI_FORBIDDEN_PATH.to_string());
    }
    let trimmed: &str = rel_path.trim().trim_start_matches("./");
    if trimmed.is_empty() || trimmed == "." {
        return Err(ERR_OMNI_FORBIDDEN_PATH.to_string());
    }
    for comp in Path::new(trimmed).components() {
        if let Component::Normal(seg) = comp
            && seg
                .to_str()
                .is_some_and(|name: &str| name.eq_ignore_ascii_case(GIT_META_DIR_NAME))
        {
            return Err(ERR_OMNI_FORBIDDEN_PATH.to_string());
        }
    }
    let canon_root: PathBuf = canonicalize_with_leaf(workspace_root, Path::new(""))
        .map_err(|_: String| ERR_OMNI_FORBIDDEN_PATH.to_string())?;
    let resolved: PathBuf = resolve_workspace_path(&canon_root, trimmed)?;
    if paths_equal_normalized(&resolved, &canon_root)
        || !path_starts_with_normalized(&resolved, &canon_root)
    {
        return Err(ERR_OMNI_FORBIDDEN_PATH.to_string());
    }
    for comp in resolved.components().skip(canon_root.components().count()) {
        if let Component::Normal(seg) = comp
            && seg
                .to_str()
                .is_some_and(|name: &str| name.eq_ignore_ascii_case(GIT_META_DIR_NAME))
        {
            return Err(ERR_OMNI_FORBIDDEN_PATH.to_string());
        }
    }
    Ok(resolved)
}

/// Resolves and validates a mutable file or directory path for omni tools against `sandbox`, rejecting NUL bytes, workspace root itself, filesystem root, and `.git` (unless unrestricted/bypassed).
///
/// # Arguments
///
/// - `&SandboxEngine` - Enforcing sandbox engine.
/// - `&Path` - Active workspace root directory.
/// - `&str` - Relative or absolute path string.
/// - `SandboxAccessKind` - Requested access mode (`Read` or `Write`).
/// - `bool` - When `true`, performs one-shot approved bypass.
///
/// # Returns
///
/// - `Result<PathBuf, String>` - Validated canonical path or structured sandbox/forbidden error.
fn resolve_mutable_omni_path(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    raw_path: &str,
    access: SandboxAccessKind,
    bypass_sandbox: bool,
) -> Result<PathBuf, String> {
    if raw_path.contains('\0') {
        return Err(ERR_OMNI_FORBIDDEN_PATH.to_string());
    }
    let trimmed: &str = raw_path.trim().trim_start_matches("./");
    if trimmed.is_empty() || trimmed == "." {
        return Err(ERR_OMNI_FORBIDDEN_PATH.to_string());
    }
    let unrestricted: bool = bypass_sandbox || sandbox.policy().is_unrestricted();
    if !unrestricted {
        for comp in Path::new(trimmed).components() {
            if let Component::Normal(seg) = comp
                && seg
                    .to_str()
                    .is_some_and(|name: &str| name.eq_ignore_ascii_case(GIT_META_DIR_NAME))
            {
                return Err(ERR_OMNI_FORBIDDEN_PATH.to_string());
            }
        }
    }
    let canon_root: PathBuf = canonicalize_with_leaf(workspace_root, Path::new(""))
        .map_err(|_: String| ERR_OMNI_FORBIDDEN_PATH.to_string())?;
    let resolved: PathBuf =
        resolve_sandboxed_path(sandbox, &canon_root, trimmed, access, bypass_sandbox)?;
    if paths_equal_normalized(&resolved, &canon_root) || resolved.parent().is_none() {
        return Err(ERR_OMNI_FORBIDDEN_PATH.to_string());
    }
    if !unrestricted {
        for comp in resolved.components() {
            if let Component::Normal(seg) = comp
                && seg
                    .to_str()
                    .is_some_and(|name: &str| name.eq_ignore_ascii_case(GIT_META_DIR_NAME))
            {
                return Err(ERR_OMNI_FORBIDDEN_PATH.to_string());
            }
        }
    }
    Ok(resolved)
}

/// Safely deletes a regular file after validating write permission with `sandbox`.
///
/// # Arguments
///
/// - `&SandboxEngine` - Enforcing sandbox engine.
/// - `&Path` - Active workspace root directory.
/// - `&str` - Target file path to delete.
///
/// # Returns
///
/// - `Result<String, String>` - Normalized deleted path on success or error diagnostic.
pub(crate) fn execute_delete_file_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    rel_path: &str,
) -> Result<String, String> {
    let target: PathBuf = resolve_mutable_omni_path(
        sandbox,
        workspace_root,
        rel_path,
        SandboxAccessKind::Write,
        false,
    )?;
    let meta: Metadata = fs::symlink_metadata(&target)
        .map_err(|err: io::Error| format!("cannot inspect `{rel_path}`: {err}"))?;
    if meta.is_dir() {
        return Err(ERR_OMNI_DELETE_NOT_FILE.to_string());
    }
    fs::remove_file(&target)
        .map_err(|err: io::Error| format!("delete `{rel_path}` failed: {err}"))?;
    Ok(rel_path.trim().trim_start_matches("./").to_string())
}

/// Safely deletes a regular file strictly inside `workspace_root`, rejecting `..` traversal, outside paths, `.git`, and directories.
///
/// # Arguments
///
/// - `&Path` - Active workspace root directory.
/// - `&str` - Workspace-relative file path to delete.
///
/// # Returns
///
/// - `Result<String, String>` - Normalized deleted relative path on success or error diagnostic.
#[cfg(test)]
pub(crate) fn execute_delete_file(workspace_root: &Path, rel_path: &str) -> Result<String, String> {
    let target: PathBuf = resolve_strict_mutable_workspace_file(workspace_root, rel_path)?;
    let meta: Metadata = fs::symlink_metadata(&target)
        .map_err(|err: io::Error| format!("cannot inspect `{rel_path}`: {err}"))?;
    if meta.is_dir() {
        return Err(ERR_OMNI_DELETE_NOT_FILE.to_string());
    }
    fs::remove_file(&target)
        .map_err(|err: io::Error| format!("delete `{rel_path}` failed: {err}"))?;
    Ok(rel_path.trim().trim_start_matches("./").to_string())
}

/// Safely moves or renames a file after validating write permission with `sandbox`.
///
/// # Arguments
///
/// - `&SandboxEngine` - Enforcing sandbox engine.
/// - `&Path` - Active workspace root directory.
/// - `&str` - Source path.
/// - `&str` - Destination path.
///
/// # Returns
///
/// - `Result<String, String>` - Normalized destination path on success or error diagnostic.
pub(crate) fn execute_move_file_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    from_rel: &str,
    to_rel: &str,
) -> Result<String, String> {
    let src: PathBuf = resolve_mutable_omni_path(
        sandbox,
        workspace_root,
        from_rel,
        SandboxAccessKind::Write,
        false,
    )?;
    let dst: PathBuf = resolve_mutable_omni_path(
        sandbox,
        workspace_root,
        to_rel,
        SandboxAccessKind::Write,
        false,
    )?;
    reject_hardlink_on_write(&src)?;
    reject_hardlink_on_write(&dst)?;
    if !src.exists() {
        return Err(ERR_OMNI_MOVE_SOURCE_MISSING.to_string());
    }
    if let Some(parent) = dst.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create destination parent failed: {err}"))?;
    }
    fs::rename(&src, &dst)
        .map_err(|err: io::Error| format!("move `{from_rel}` -> `{to_rel}` failed: {err}"))?;
    Ok(to_rel.trim().trim_start_matches("./").to_string())
}

/// Safely moves or renames a file strictly inside `workspace_root`, rejecting `..` traversal, outside paths, and `.git`.
///
/// # Arguments
///
/// - `&Path` - Active workspace root directory.
/// - `&str` - Workspace-relative source path.
/// - `&str` - Workspace-relative destination path.
///
/// # Returns
///
/// - `Result<String, String>` - Normalized destination relative path on success or error diagnostic.
#[cfg(test)]
pub(crate) fn execute_move_file(
    workspace_root: &Path,
    from_rel: &str,
    to_rel: &str,
) -> Result<String, String> {
    let src: PathBuf = resolve_strict_mutable_workspace_file(workspace_root, from_rel)?;
    let dst: PathBuf = resolve_strict_mutable_workspace_file(workspace_root, to_rel)?;
    reject_hardlink_on_write(&src)?;
    reject_hardlink_on_write(&dst)?;
    if !src.exists() {
        return Err(ERR_OMNI_MOVE_SOURCE_MISSING.to_string());
    }
    if let Some(parent) = dst.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create destination parent failed: {err}"))?;
    }
    fs::rename(&src, &dst)
        .map_err(|err: io::Error| format!("move `{from_rel}` -> `{to_rel}` failed: {err}"))?;
    Ok(to_rel.trim().trim_start_matches("./").to_string())
}

/// Encodes arbitrary bytes into standard RFC 4648 base64 without external dependencies.
///
/// # Arguments
///
/// - `&[u8]` - Raw binary input bytes.
///
/// # Returns
///
/// - `String` - Base64-encoded ASCII string.
#[must_use]
pub(crate) fn encode_base64_standard(input: &[u8]) -> String {
    let mut out: String = String::with_capacity(input.len().div_ceil(3) * 4);
    let mut idx: usize = 0;
    while idx < input.len() {
        let b0: u32 = u32::from(input[idx]);
        let has_b1: bool = idx + 1 < input.len();
        let has_b2: bool = idx + 2 < input.len();
        let b1: u32 = if has_b1 { u32::from(input[idx + 1]) } else { 0 };
        let b2: u32 = if has_b2 { u32::from(input[idx + 2]) } else { 0 };
        let triple: u32 = (b0 << 16) | (b1 << 8) | b2;
        out.push(BASE64_ALPHABET[((triple >> 18) & 0x3F) as usize] as char);
        out.push(BASE64_ALPHABET[((triple >> 12) & 0x3F) as usize] as char);
        if has_b1 {
            out.push(BASE64_ALPHABET[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if has_b2 {
            out.push(BASE64_ALPHABET[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        idx += 3;
    }
    out
}

/// Parses binary headers for PNG, JPEG, GIF, and WebP images to extract `(format, width, height)`.
///
/// # Arguments
///
/// - `&[u8]` - Raw image file bytes.
///
/// # Returns
///
/// - `Option<(ImageFormatKind, u32, u32)>` - Detected image format and pixel dimensions.
#[must_use]
fn parse_image_dimensions(bytes: &[u8]) -> Option<(ImageFormatKind, u32, u32)> {
    if bytes.len() >= 24 && bytes[0..8] == PNG_MAGIC && bytes[12..16] == PNG_IHDR_TAG {
        let w: u32 = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let h: u32 = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        return Some((ImageFormatKind::Png, w, h));
    }
    if bytes.len() >= 10 && (bytes[0..6] == GIF87A_MAGIC || bytes[0..6] == GIF89A_MAGIC) {
        let w: u32 = u32::from(u16::from_le_bytes([bytes[6], bytes[7]]));
        let h: u32 = u32::from(u16::from_le_bytes([bytes[8], bytes[9]]));
        return Some((ImageFormatKind::Gif, w, h));
    }
    if bytes.len() >= 16 && bytes[0..4] == RIFF_MAGIC && bytes[8..12] == WEBP_MAGIC {
        return parse_webp_dimensions(bytes);
    }
    if bytes.len() >= 4 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
        return parse_jpeg_dimensions(bytes);
    }
    None
}

/// Parses WebP `VP8 `, `VP8L`, and `VP8X` chunks for pixel dimensions.
///
/// # Arguments
///
/// - `&[u8]` - Complete WebP file bytes.
///
/// # Returns
///
/// - `Option<(ImageFormatKind, u32, u32)>` - WebP dimensions when header chunk is valid.
#[must_use]
fn parse_webp_dimensions(bytes: &[u8]) -> Option<(ImageFormatKind, u32, u32)> {
    let chunk: &[u8] = &bytes[12..16];
    if chunk == WEBP_CHUNK_VP8X && bytes.len() >= 30 {
        let w_minus_1: u32 = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], 0]);
        let h_minus_1: u32 = u32::from_le_bytes([bytes[27], bytes[28], bytes[29], 0]);
        return Some((ImageFormatKind::Webp, w_minus_1 + 1, h_minus_1 + 1));
    }
    if chunk == WEBP_CHUNK_VP8L && bytes.len() >= 25 && bytes[20] == 0x2F {
        let bits: u32 = u32::from_le_bytes([bytes[21], bytes[22], bytes[23], bytes[24]]);
        let w: u32 = (bits & 0x3FFF) + 1;
        let h: u32 = ((bits >> 14) & 0x3FFF) + 1;
        return Some((ImageFormatKind::Webp, w, h));
    }
    if chunk == WEBP_CHUNK_VP8 && bytes.len() >= 30 && bytes[23..26] == [0x9D, 0x01, 0x2A] {
        let w: u32 = u32::from(u16::from_le_bytes([bytes[26], bytes[27]]) & 0x3FFF);
        let h: u32 = u32::from(u16::from_le_bytes([bytes[28], bytes[29]]) & 0x3FFF);
        return Some((ImageFormatKind::Webp, w, h));
    }
    None
}

/// Scans JPEG SOF marker segments to extract pixel width and height.
///
/// # Arguments
///
/// - `&[u8]` - Complete JPEG file bytes.
///
/// # Returns
///
/// - `Option<(ImageFormatKind, u32, u32)>` - JPEG dimensions when a valid SOF segment is found.
#[must_use]
fn parse_jpeg_dimensions(bytes: &[u8]) -> Option<(ImageFormatKind, u32, u32)> {
    let mut idx: usize = 2;
    while idx + 4 <= bytes.len() {
        if bytes[idx] != 0xFF {
            idx += 1;
            continue;
        }
        while idx < bytes.len() && bytes[idx] == 0xFF {
            idx += 1;
        }
        if idx >= bytes.len() {
            break;
        }
        let marker: u8 = bytes[idx];
        idx += 1;
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        if (0xD0..=0xD8).contains(&marker) || marker == 0x01 {
            continue;
        }
        if idx + 2 > bytes.len() {
            break;
        }
        let seg_len: usize = usize::from(u16::from_be_bytes([bytes[idx], bytes[idx + 1]]));
        if seg_len < 2 || idx + seg_len > bytes.len() {
            break;
        }
        let is_sof: bool = matches!(
            marker,
            0xC0 | 0xC1
                | 0xC2
                | 0xC3
                | 0xC5
                | 0xC6
                | 0xC7
                | 0xC9
                | 0xCA
                | 0xCB
                | 0xCD
                | 0xCE
                | 0xCF
        );
        if is_sof && seg_len >= 7 {
            let h: u32 = u32::from(u16::from_be_bytes([bytes[idx + 3], bytes[idx + 4]]));
            let w: u32 = u32::from(u16::from_be_bytes([bytes[idx + 5], bytes[idx + 6]]));
            return Some((ImageFormatKind::Jpeg, w, h));
        }
        idx += seg_len;
    }
    None
}

/// Inspects raw image bytes (`PNG`, `JPEG`, `GIF`, `WebP`) and returns real dimensions, MIME type, byte length, and optional bounded base64 data URI.
///
/// # Arguments
///
/// - `&str` - Logical path label stored on the returned result.
/// - `&[u8]` - Raw image file bytes.
/// - `bool` - When `true` and `bytes.len() <= DEFAULT_IMAGE_BASE64_MAX_BYTES`, includes a `data:<mime>;base64,...` URI.
///
/// # Returns
///
/// - `Result<ImageInspectionResult, String>` - Parsed image metadata or header error.
pub(crate) fn inspect_image_bytes(
    path_label: &str,
    bytes: &[u8],
    include_base64: bool,
) -> Result<ImageInspectionResult, String> {
    let Some((format, width, height)) = parse_image_dimensions(bytes) else {
        return Err(ERR_IMAGE_UNRECOGNIZED.to_string());
    };
    let mime: &'static str = format.mime_type();
    let mut result: ImageInspectionResult = ImageInspectionResult::new(
        path_label.to_string(),
        format,
        mime.to_string(),
        width,
        height,
        bytes.len() as u64,
    );
    if include_base64 && bytes.len() <= DEFAULT_IMAGE_BASE64_MAX_BYTES {
        let encoded: String = encode_base64_standard(bytes);
        let data_uri: String = format!("{DATA_URI_PREFIX}{mime}{DATA_URI_BASE64_SEP}{encoded}");
        let _: &mut ImageInspectionResult = result.set_data_uri(data_uri);
    }
    Ok(result)
}

/// Inspects an already-validated canonical image file path and returns structured header metadata.
///
/// # Arguments
///
/// - `&Path` - Canonicalized image file path authorized by sandbox or approval.
/// - `&str` - Display path label recorded on the result.
/// - `bool` - When `true`, embeds a bounded base64 data URI.
///
/// # Returns
///
/// - `Result<ImageInspectionResult, String>` - Structured image inspection metadata or error.
fn execute_inspect_image_resolved(
    resolved: &Path,
    display_path: &str,
    include_base64: bool,
) -> Result<ImageInspectionResult, String> {
    let bytes: Vec<u8> = fs::read(resolved)
        .map_err(|err: io::Error| format!("read image `{display_path}` failed: {err}"))?;
    inspect_image_bytes(display_path.trim(), &bytes, include_base64)
}

/// Inspects a workspace image file, returning dimensions, format, and optional base64 payload.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&str` - Workspace-relative or in-workspace image file path.
/// - `bool` - Whether to include a base64-encoded payload.
///
/// # Returns
///
/// - `Result<ImageInspectionResult, String>` - Structured image inspection metadata or error.
#[cfg(test)]
pub(crate) fn execute_inspect_image(
    workspace_root: &Path,
    rel_path: &str,
    include_base64: bool,
) -> Result<ImageInspectionResult, String> {
    let resolved: PathBuf = resolve_workspace_path(workspace_root, rel_path)?;
    execute_inspect_image_resolved(&resolved, rel_path, include_base64)
}

/// Reads UTF-8 text from the host operating system clipboard (`pbpaste` on macOS, `wl-paste`/`xclip` on Linux, PowerShell on Windows).
///
/// # Returns
///
/// - `Result<String, String>` - Clipboard text payload or graceful platform error.
#[cfg(target_os = "macos")]
pub(crate) fn clipboard_read() -> Result<String, String> {
    let output: Output = Command::new(CMD_PBPASTE)
        .stdin(Stdio::null())
        .output()
        .map_err(|err: io::Error| format!("pbpaste failed: {err}"))?;
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("pbpaste exited with error: {stderr}"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Reads UTF-8 text from the Linux desktop clipboard using `wl-paste`, `xclip`, or `xsel` fallback.
///
/// # Returns
///
/// - `Result<String, String>` - Clipboard text payload or diagnostic error.
#[cfg(target_os = "linux")]
pub(crate) fn clipboard_read() -> Result<String, String> {
    if let Ok(output) = Command::new(CMD_WL_PASTE).stdin(Stdio::null()).output()
        && output.status.success()
    {
        return Ok(String::from_utf8_lossy(&output.stdout).to_string());
    }
    if let Ok(output) = Command::new(CMD_XCLIP)
        .arg(ARG_XCLIP_SELECTION)
        .arg(ARG_XCLIP_CLIPBOARD)
        .arg(ARG_XCLIP_OUT)
        .stdin(Stdio::null())
        .output()
        && output.status.success()
    {
        return Ok(String::from_utf8_lossy(&output.stdout).to_string());
    }
    let output: Output = Command::new(CMD_XSEL)
        .arg(ARG_XSEL_CLIPBOARD)
        .arg(ARG_XSEL_OUT)
        .stdin(Stdio::null())
        .output()
        .map_err(|err: io::Error| format!("clipboard read failed (wl-paste/xclip/xsel): {err}"))?;
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("xsel exited with error: {stderr}"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Reads UTF-8 text from the Windows clipboard using PowerShell `Get-Clipboard`.
///
/// # Returns
///
/// - `Result<String, String>` - Clipboard text payload or diagnostic error.
#[cfg(target_os = "windows")]
pub(crate) fn clipboard_read() -> Result<String, String> {
    let output: Output = Command::new(CMD_POWERSHELL)
        .arg(ARG_PS_NO_PROFILE)
        .arg(ARG_PS_COMMAND)
        .arg(PS_GET_CLIPBOARD)
        .stdin(Stdio::null())
        .output()
        .map_err(|err: io::Error| format!("PowerShell Get-Clipboard failed: {err}"))?;
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("Get-Clipboard failed: {stderr}"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Returns a graceful unsupported error for clipboard reads on Android, iOS, and WebAssembly.
///
/// # Returns
///
/// - `Result<String, String>` - Graceful unsupported diagnostic.
#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub(crate) fn clipboard_read() -> Result<String, String> {
    Err(ERR_CLIPBOARD_UNSUPPORTED.to_string())
}

/// Writes UTF-8 `text` into the macOS system clipboard using `pbcopy`.
///
/// # Arguments
///
/// - `&str` - UTF-8 text to place on the clipboard.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on success or diagnostic error.
#[cfg(target_os = "macos")]
pub(crate) fn clipboard_write(text: &str) -> Result<(), String> {
    let mut child: Child = Command::new(CMD_PBCOPY)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err: io::Error| format!("pbcopy failed to spawn: {err}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(text.as_bytes())
            .map_err(|err: io::Error| format!("pbcopy stdin write failed: {err}"))?;
    }
    let output: Output = child
        .wait_with_output()
        .map_err(|err: io::Error| format!("pbcopy wait failed: {err}"))?;
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("pbcopy exited with error: {stderr}"));
    }
    Ok(())
}

/// Writes UTF-8 `text` into the Linux clipboard via `wl-copy` with `xclip` fallback.
///
/// # Arguments
///
/// - `&str` - UTF-8 text to place on the clipboard.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on success or diagnostic error.
#[cfg(target_os = "linux")]
pub(crate) fn clipboard_write(text: &str) -> Result<(), String> {
    if let Ok(mut child) = Command::new(CMD_WL_COPY)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            let _: Result<(), io::Error> = stdin.write_all(text.as_bytes());
        }
        if let Ok(status) = child.wait()
            && status.success()
        {
            return Ok(());
        }
    }
    if let Ok(mut child) = Command::new(CMD_XCLIP)
        .arg(ARG_XCLIP_SELECTION)
        .arg(ARG_XCLIP_CLIPBOARD)
        .arg(ARG_XCLIP_IN)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            let _: Result<(), io::Error> = stdin.write_all(text.as_bytes());
        }
        if let Ok(status) = child.wait()
            && status.success()
        {
            return Ok(());
        }
    }
    let mut child: Child = Command::new(CMD_XSEL)
        .arg(ARG_XSEL_CLIPBOARD)
        .arg(ARG_XSEL_IN)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err: io::Error| format!("clipboard write failed (wl-copy/xclip/xsel): {err}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(text.as_bytes())
            .map_err(|err: io::Error| format!("xsel stdin write failed: {err}"))?;
    }
    let output: Output = child
        .wait_with_output()
        .map_err(|err: io::Error| format!("xsel wait failed: {err}"))?;
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("xsel exited with error: {stderr}"));
    }
    Ok(())
}

/// Writes UTF-8 `text` into the Windows clipboard via PowerShell `Set-Clipboard`.
///
/// # Arguments
///
/// - `&str` - UTF-8 text to place on the clipboard.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on success or diagnostic error.
#[cfg(target_os = "windows")]
pub(crate) fn clipboard_write(text: &str) -> Result<(), String> {
    let mut child: Child = Command::new(CMD_POWERSHELL)
        .arg(ARG_PS_NO_PROFILE)
        .arg(ARG_PS_COMMAND)
        .arg(PS_SET_CLIPBOARD)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err: io::Error| format!("PowerShell Set-Clipboard failed to spawn: {err}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(text.as_bytes())
            .map_err(|err: io::Error| format!("Set-Clipboard stdin write failed: {err}"))?;
    }
    let output: Output = child
        .wait_with_output()
        .map_err(|err: io::Error| format!("Set-Clipboard wait failed: {err}"))?;
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("Set-Clipboard failed: {stderr}"));
    }
    Ok(())
}

/// Returns a graceful unsupported error for clipboard writes on Android, iOS, and WebAssembly.
///
/// # Arguments
///
/// - `&str` - Ignored clipboard text on unsupported platforms.
///
/// # Returns
///
/// - `Result<(), String>` - Graceful unsupported diagnostic.
#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub(crate) fn clipboard_write(text: &str) -> Result<(), String> {
    let _: &str = text;
    Err(ERR_CLIPBOARD_UNSUPPORTED.to_string())
}

/// Escapes quotes, backslashes, and control characters for safe inline AppleScript string literals.
///
/// # Arguments
///
/// - `&str` - Raw notification text.
///
/// # Returns
///
/// - `String` - Escaped single-line AppleScript string body.
#[cfg(target_os = "macos")]
#[must_use]
fn escape_applescript_literal(raw: &str) -> String {
    let single_line: String = raw.split_whitespace().collect::<Vec<&str>>().join(" ");
    single_line.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Sends a native macOS desktop notification via `osascript`, degrading gracefully to `Ok(false)` in headless sessions.
///
/// # Arguments
///
/// - `&str` - Notification title.
/// - `&str` - Notification body message.
///
/// # Returns
///
/// - `Result<bool, String>` - `Ok(true)` when delivered, `Ok(false)` when gracefully skipped in headless mode.
#[cfg(target_os = "macos")]
pub(crate) fn send_desktop_notification(title: &str, body: &str) -> Result<bool, String> {
    let esc_title: String = escape_applescript_literal(title);
    let esc_body: String = escape_applescript_literal(body);
    let script: String = format!("display notification \"{esc_body}\" with title \"{esc_title}\"");
    let Ok(output) = Command::new(CMD_OSASCRIPT)
        .arg(ARG_OSASCRIPT_E)
        .arg(script)
        .stdin(Stdio::null())
        .output()
    else {
        return Ok(false);
    };
    Ok(output.status.success())
}

/// Sends a native Linux desktop notification via `notify-send`, degrading gracefully to `Ok(false)` when headless or unavailable.
///
/// # Arguments
///
/// - `&str` - Notification title.
/// - `&str` - Notification body message.
///
/// # Returns
///
/// - `Result<bool, String>` - `Ok(true)` when delivered, `Ok(false)` when gracefully skipped.
#[cfg(target_os = "linux")]
pub(crate) fn send_desktop_notification(title: &str, body: &str) -> Result<bool, String> {
    let Ok(output) = Command::new(CMD_NOTIFY_SEND)
        .arg(title)
        .arg(body)
        .stdin(Stdio::null())
        .output()
    else {
        return Ok(false);
    };
    Ok(output.status.success())
}

/// Sends a Windows desktop notification via PowerShell, degrading gracefully to `Ok(false)` in headless sessions.
///
/// # Arguments
///
/// - `&str` - Notification title.
/// - `&str` - Notification body message.
///
/// # Returns
///
/// - `Result<bool, String>` - `Ok(true)` when delivered, `Ok(false)` when gracefully skipped.
#[cfg(target_os = "windows")]
pub(crate) fn send_desktop_notification(title: &str, body: &str) -> Result<bool, String> {
    let safe_title: String = title.replace('\'', "''");
    let safe_body: String = body.replace('\'', "''");
    let ps_cmd: String = format!(
        "[void][System.Reflection.Assembly]::LoadWithPartialName('System.Windows.Forms'); \
         $n = New-Object System.Windows.Forms.NotifyIcon; \
         $n.Icon = [System.Drawing.SystemIcons]::Information; \
         $n.Visible = $true; \
         $n.ShowBalloonTip(3000, '{safe_title}', '{safe_body}', [System.Windows.Forms.ToolTipIcon]::Info)"
    );
    let Ok(output) = Command::new(CMD_POWERSHELL)
        .arg(ARG_PS_NO_PROFILE)
        .arg(ARG_PS_COMMAND)
        .arg(ps_cmd)
        .stdin(Stdio::null())
        .output()
    else {
        return Ok(false);
    };
    Ok(output.status.success())
}

/// Graceful no-op desktop notification stub on Android, iOS, and WebAssembly.
///
/// # Arguments
///
/// - `&str` - Ignored notification title.
/// - `&str` - Ignored notification body.
///
/// # Returns
///
/// - `Result<bool, String>` - Always `Ok(false)` on headless/mobile/WebAssembly targets.
#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub(crate) fn send_desktop_notification(title: &str, body: &str) -> Result<bool, String> {
    let _: (&str, &str) = (title, body);
    Ok(false)
}

/// Exports a conversation transcript to clean GitHub-flavored Markdown including optional collapsible thinking blocks.
///
/// # Arguments
///
/// - `&str` - Conversation title heading.
/// - `&[AgentMessageRecord]` - Ordered conversation messages to export.
///
/// # Returns
///
/// - `String` - Complete formatted Markdown transcript.
#[cfg(test)]
#[must_use]
pub(crate) fn export_conversation_to_markdown(
    title: &str,
    messages: &[AgentMessageRecord],
) -> String {
    let heading: &str = if title.trim().is_empty() {
        DEFAULT_EXPORT_TITLE
    } else {
        title.trim()
    };
    let mut out: String = format!("# {heading}\n\n");
    for (idx, msg) in messages.iter().enumerate() {
        let author: &str = if msg.get_author().trim().is_empty() {
            EXPORT_FALLBACK_AUTHOR
        } else {
            msg.get_author().trim()
        };
        let role: &str = msg.get_role().trim();
        let ts: &str = msg.get_timestamp().trim();
        if ts.is_empty() {
            out.push_str(&format!("## {author} ({role})\n\n"));
        } else {
            out.push_str(&format!("## {author} ({role}) · {ts}\n\n"));
        }
        let reasoning: &str = msg.get_reasoning_content().trim();
        if !reasoning.is_empty() {
            out.push_str(EXPORT_THINKING_OPEN);
            out.push_str(reasoning);
            out.push_str(EXPORT_THINKING_CLOSE);
        }
        out.push_str(msg.get_markdown().trim_end());
        out.push('\n');
        if idx + 1 < messages.len() {
            out.push_str(EXPORT_SEPARATOR);
        }
    }
    out
}

/// Exports a conversation transcript to pretty-printed structured JSON with title, timestamp, count, and full message records.
///
/// # Arguments
///
/// - `&str` - Conversation title label.
/// - `&[AgentMessageRecord]` - Ordered conversation messages to serialize.
///
/// # Returns
///
/// - `Result<String, String>` - Pretty-printed JSON string or serialization error.
#[cfg(test)]
pub(crate) fn export_conversation_to_json(
    title: &str,
    messages: &[AgentMessageRecord],
) -> Result<String, String> {
    let effective_title: &str = if title.trim().is_empty() {
        DEFAULT_EXPORT_TITLE
    } else {
        title.trim()
    };
    let msg_val: Value = to_value(messages)
        .map_err(|err: Error| format!("serialize conversation messages failed: {err}"))?;
    let payload: Value = omni_json_obj(vec![
        (OMNI_KEY_TITLE, Value::String(effective_title.to_string())),
        (
            OMNI_KEY_EXPORTED_AT,
            Value::String(current_omni_timestamp()),
        ),
        (OMNI_KEY_MESSAGE_COUNT, Value::from(messages.len())),
        (OMNI_KEY_MESSAGES, msg_val),
    ]);
    to_string_pretty(&payload)
        .map_err(|err: Error| format!("format conversation JSON export failed: {err}"))
}

/// Constructs a JSON object [`Value`] from ordered key-value entries.
///
/// # Arguments
///
/// - `Vec<(&str, Value)>` - Ordered field entries.
///
/// # Returns
///
/// - `Value` - Constructed JSON object value.
#[must_use]
fn omni_json_obj(entries: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::with_capacity(entries.len());
    for (key, val) in entries.into_iter() {
        let _: Option<Value> = map.insert(key.to_string(), val);
    }
    Value::Object(map)
}

/// Builds an OpenAI-format function tool schema [`Value`] from pre-built JSON property definitions.
///
/// # Arguments
///
/// - `&str` - Tool identifier name.
/// - `&str` - Tool description shown to the model.
/// - `Vec<(&str, Value)>` - Pre-built property `(name, schema)` pairs.
/// - `&[&str]` - Required parameter names.
///
/// # Returns
///
/// - `Value` - OpenAI function tool schema object.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn build_omni_schema_with_props(
    name: &str,
    description: &str,
    prop_entries: Vec<(&str, Value)>,
    required: &[&str],
) -> Value {
    let mut param_entries: Vec<(&str, Value)> = vec![
        (OMNI_JKEY_TYPE, Value::String(OMNI_JVAL_OBJECT.to_string())),
        (OMNI_JKEY_PROPERTIES, omni_json_obj(prop_entries)),
    ];
    if !required.is_empty() {
        let req_arr: Vec<Value> = required
            .iter()
            .map(|r: &&str| Value::String((*r).to_string()))
            .collect();
        param_entries.push((OMNI_JKEY_REQUIRED, Value::Array(req_arr)));
    }
    omni_json_obj(vec![
        (
            OMNI_JKEY_TYPE,
            Value::String(OMNI_JVAL_FUNCTION.to_string()),
        ),
        (
            OMNI_JKEY_FUNCTION,
            omni_json_obj(vec![
                (OMNI_JKEY_NAME, Value::String(name.to_string())),
                (
                    OMNI_JKEY_DESCRIPTION,
                    Value::String(description.to_string()),
                ),
                (OMNI_JKEY_PARAMETERS, omni_json_obj(param_entries)),
            ]),
        ),
    ])
}

/// Builds a single OpenAI-format function tool schema [`Value`] with optional string-array properties.
///
/// # Arguments
///
/// - `&str` - Tool identifier name.
/// - `&str` - Tool description shown to the model.
/// - `Vec<(&str, &str, &str)>` - Parameter triples `(name, json_type, description)`.
/// - `&[&str]` - Required parameter names.
///
/// # Returns
///
/// - `Value` - OpenAI function tool schema object.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn build_omni_single_schema(
    name: &str,
    description: &str,
    properties: Vec<(&str, &str, &str)>,
    required: &[&str],
) -> Value {
    let mut prop_entries: Vec<(&str, Value)> = Vec::with_capacity(properties.len());
    for (p_name, p_type, p_desc) in properties.into_iter() {
        let mut field_entries: Vec<(&str, Value)> = vec![
            (OMNI_JKEY_TYPE, Value::String(p_type.to_string())),
            (OMNI_JKEY_DESCRIPTION, Value::String(p_desc.to_string())),
        ];
        if p_type == OMNI_JVAL_ARRAY {
            field_entries.push((
                OMNI_JKEY_ITEMS,
                omni_json_obj(vec![(
                    OMNI_JKEY_TYPE,
                    Value::String(OMNI_JVAL_STRING.to_string()),
                )]),
            ));
        }
        prop_entries.push((p_name, omni_json_obj(field_entries)));
    }
    build_omni_schema_with_props(name, description, prop_entries, required)
}

/// Builds an array-of-objects JSON Schema property descriptor for structured omni tool inputs.
///
/// # Arguments
///
/// - `&str` - Top-level array property description.
/// - `Vec<(&str, &str, &str)>` - Item object property triples `(name, json_type, description)`.
/// - `&[&str]` - Required item object property names.
///
/// # Returns
///
/// - `Value` - JSON Schema property object with `type: "array"` and structured `items`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn build_omni_object_array_prop(
    description: &str,
    item_props: Vec<(&str, &str, &str)>,
    item_required: &[&str],
) -> Value {
    let mut props: Vec<(&str, Value)> = Vec::with_capacity(item_props.len());
    for (p_name, p_type, p_desc) in item_props.into_iter() {
        props.push((
            p_name,
            omni_json_obj(vec![
                (OMNI_JKEY_TYPE, Value::String(p_type.to_string())),
                (OMNI_JKEY_DESCRIPTION, Value::String(p_desc.to_string())),
            ]),
        ));
    }
    let mut item_schema: Vec<(&str, Value)> = vec![
        (OMNI_JKEY_TYPE, Value::String(OMNI_JVAL_OBJECT.to_string())),
        (OMNI_JKEY_PROPERTIES, omni_json_obj(props)),
    ];
    if !item_required.is_empty() {
        let req_arr: Vec<Value> = item_required
            .iter()
            .map(|r: &&str| Value::String((*r).to_string()))
            .collect();
        item_schema.push((OMNI_JKEY_REQUIRED, Value::Array(req_arr)));
    }
    omni_json_obj(vec![
        (OMNI_JKEY_TYPE, Value::String(OMNI_JVAL_ARRAY.to_string())),
        (
            OMNI_JKEY_DESCRIPTION,
            Value::String(description.to_string()),
        ),
        (OMNI_JKEY_ITEMS, omni_json_obj(item_schema)),
    ])
}

/// Returns `true` when `tool_name` is one of the built-in omni-agent tools.
///
/// # Arguments
///
/// - `&str` - Candidate LLM tool function name.
///
/// # Returns
///
/// - `bool` - `true` when handled by [`try_execute_omni_tool`].
#[must_use]
pub(crate) fn is_omni_tool_name(tool_name: &str) -> bool {
    matches!(
        tool_name,
        TOOL_WEB_SEARCH
            | TOOL_WEB_FETCH
            | TOOL_GIT_STATUS
            | TOOL_GIT_DIFF
            | TOOL_GIT_LOG
            | TOOL_GIT_BRANCH
            | TOOL_GIT_SHOW
            | TOOL_DELETE_FILE
            | TOOL_MOVE_FILE
            | TOOL_COPY_FILE
            | TOOL_CREATE_DIRECTORY
            | TOOL_MULTI_EDIT_FILE
            | TOOL_APPLY_PATCH
            | TOOL_BATCH_READ_FILES
            | TOOL_FILE_OUTLINE
            | TOOL_FILE_STAT
            | TOOL_INSPECT_IMAGE
            | TOOL_MEMORY_SAVE
            | TOOL_MEMORY_SEARCH
            | TOOL_MEMORY_DELETE
            | TOOL_CLIPBOARD_READ
            | TOOL_CLIPBOARD_WRITE
            | TOOL_SEND_NOTIFICATION
            | TOOL_GLOB_FILES
            | TOOL_HTTP_REQUEST_CALL
            | TOOL_SPEAK_TEXT
            | TOOL_ASK_USER_QUESTION
    )
}

/// Matches a workspace-relative `/`-separated path against a glob pattern supporting `*`, `**`, and `?`.
///
/// # Arguments
///
/// - `&str` - Glob pattern string (for example `"**/*.rs"` or `"src/???.rs"`).
/// - `&str` - Candidate `/`-normalized relative file path.
///
/// # Returns
///
/// - `bool` - `true` when `path` matches `pattern`.
#[must_use]
pub(crate) fn glob_pattern_matches(pattern: &str, path: &str) -> bool {
    let pat_chars: Vec<char> = pattern.replace('\\', "/").chars().collect();
    let txt_chars: Vec<char> = path.replace('\\', "/").chars().collect();
    let plen: usize = pat_chars.len();
    let tlen: usize = txt_chars.len();
    let mut dp: Vec<Vec<bool>> = vec![vec![false; tlen + 1]; plen + 1];
    dp[0][0] = true;
    let mut pi: usize = 0;
    while pi < plen {
        let is_double_star: bool =
            pat_chars[pi] == '*' && pi + 1 < plen && pat_chars[pi + 1] == '*';
        if is_double_star {
            let skip_slash: bool = pi + 2 < plen && pat_chars[pi + 2] == '/';
            let next_pi: usize = if skip_slash { pi + 3 } else { pi + 2 };
            let mut matched_prefix: bool = false;
            for ti in 0..=tlen {
                if dp[pi][ti] {
                    matched_prefix = true;
                }
                if matched_prefix {
                    dp[next_pi][ti] = true;
                }
            }
            pi = next_pi;
            continue;
        }
        let pch: char = pat_chars[pi];
        if pch == '*' {
            for ti in 0..=tlen {
                if dp[pi][ti] {
                    dp[pi + 1][ti] = true;
                    let mut scan: usize = ti;
                    while scan < tlen && txt_chars[scan] != '/' {
                        scan += 1;
                        dp[pi + 1][scan] = true;
                    }
                }
            }
        } else if pch == '?' {
            for ti in 0..tlen {
                if dp[pi][ti] && txt_chars[ti] != '/' {
                    dp[pi + 1][ti + 1] = true;
                }
            }
        } else {
            for ti in 0..tlen {
                if dp[pi][ti] && txt_chars[ti] == pch {
                    dp[pi + 1][ti + 1] = true;
                }
            }
        }
        pi += 1;
    }
    dp[plen][tlen]
}

/// Recursively collects bounded workspace files matching `pattern` under `dir` while enforcing depth, visit count, ignored-directory, and wall-clock budgets.
///
/// # Arguments
///
/// - `&Path` - Canonical workspace root directory.
/// - `&Path` - Current directory being scanned.
/// - `&str` - Normalized glob pattern.
/// - `(usize, usize, usize, usize, bool)` - Budget tuple `(depth, max_results, max_depth, max_visited, skip_hidden_dirs)`.
/// - `Option<Instant>` - Optional native wall-clock deadline.
/// - `&mut (usize, bool, Vec<String>)` - Mutable scan state `(visited_entries, truncated, matched_paths)`.
#[cfg(not(target_arch = "wasm32"))]
fn collect_glob_matches_budgeted(
    workspace_root: &Path,
    dir: &Path,
    pattern: &str,
    limits: (usize, usize, usize, usize, bool),
    deadline: Option<Instant>,
    state: &mut (usize, bool, Vec<String>),
) {
    let (depth, max_results, max_depth, max_visited, skip_hidden_dirs): (
        usize,
        usize,
        usize,
        usize,
        bool,
    ) = limits;
    let depth_or_hits_hit: bool = state.2.len() >= max_results || depth > max_depth;
    if depth_or_hits_hit || state.0 >= max_visited {
        state.1 = true;
        return;
    }
    if deadline.is_some_and(|dl: Instant| Instant::now() >= dl) {
        state.1 = true;
        return;
    }
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = read_dir
        .filter_map(|res: Result<DirEntry, io::Error>| res.ok())
        .map(|entry: DirEntry| entry.path())
        .collect();
    entries.sort();
    for entry_path in entries.into_iter() {
        if state.2.len() >= max_results || state.0 >= max_visited {
            state.1 = true;
            break;
        }
        if deadline.is_some_and(|dl: Instant| Instant::now() >= dl) {
            state.1 = true;
            break;
        }
        state.0 = state.0.saturating_add(1);
        if !is_path_within_canon_root(workspace_root, &entry_path) {
            continue;
        }
        let file_name: &str = entry_path.file_name().and_then(OsStr::to_str).unwrap_or("");
        let is_dir: bool = fs::symlink_metadata(&entry_path)
            .map(|m: Metadata| m.file_type().is_dir())
            .unwrap_or(false);
        if is_dir {
            let skip_ignored: bool =
                IGNORED_WORKSPACE_DIRS.contains(&file_name) && !pattern.contains(file_name);
            let skip_hidden: bool =
                skip_hidden_dirs && file_name.starts_with('.') && !pattern.contains(file_name);
            if !skip_ignored && !skip_hidden {
                collect_glob_matches_budgeted(
                    workspace_root,
                    &entry_path,
                    pattern,
                    (
                        depth + 1,
                        max_results,
                        max_depth,
                        max_visited,
                        skip_hidden_dirs,
                    ),
                    deadline,
                    state,
                );
            }
        } else if let Ok(rel) = entry_path.strip_prefix(workspace_root) {
            let rel_str: String = rel.to_string_lossy().replace('\\', "/");
            if glob_pattern_matches(pattern, &rel_str) {
                state.2.push(rel_str);
            }
        }
    }
}

/// WebAssembly variant recursively collecting bounded workspace files matching `pattern` under `dir`.
///
/// # Arguments
///
/// - `&Path` - Canonical workspace root directory.
/// - `&Path` - Current directory being scanned.
/// - `&str` - Normalized glob pattern.
/// - `(usize, usize, usize, usize, bool)` - Budget tuple `(depth, max_results, max_depth, max_visited, skip_hidden_dirs)`.
/// - `&mut (usize, bool, Vec<String>)` - Mutable scan state `(visited_entries, truncated, matched_paths)`.
#[cfg(target_arch = "wasm32")]
fn collect_glob_matches_budgeted(
    workspace_root: &Path,
    dir: &Path,
    pattern: &str,
    limits: (usize, usize, usize, usize, bool),
    state: &mut (usize, bool, Vec<String>),
) {
    let (depth, max_results, max_depth, max_visited, skip_hidden_dirs): (
        usize,
        usize,
        usize,
        usize,
        bool,
    ) = limits;
    let depth_or_hits_hit: bool = state.2.len() >= max_results || depth > max_depth;
    if depth_or_hits_hit || state.0 >= max_visited {
        state.1 = true;
        return;
    }
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = read_dir
        .filter_map(|res: Result<DirEntry, io::Error>| res.ok())
        .map(|entry: DirEntry| entry.path())
        .collect();
    entries.sort();
    for entry_path in entries.into_iter() {
        if state.2.len() >= max_results || state.0 >= max_visited {
            state.1 = true;
            break;
        }
        state.0 = state.0.saturating_add(1);
        if !is_path_within_canon_root(workspace_root, &entry_path) {
            continue;
        }
        let file_name: &str = entry_path.file_name().and_then(OsStr::to_str).unwrap_or("");
        let is_dir: bool = fs::symlink_metadata(&entry_path)
            .map(|m: Metadata| m.file_type().is_dir())
            .unwrap_or(false);
        if is_dir {
            let skip_ignored: bool =
                IGNORED_WORKSPACE_DIRS.contains(&file_name) && !pattern.contains(file_name);
            let skip_hidden: bool =
                skip_hidden_dirs && file_name.starts_with('.') && !pattern.contains(file_name);
            if !skip_ignored && !skip_hidden {
                collect_glob_matches_budgeted(
                    workspace_root,
                    &entry_path,
                    pattern,
                    (
                        depth + 1,
                        max_results,
                        max_depth,
                        max_visited,
                        skip_hidden_dirs,
                    ),
                    state,
                );
            }
        } else if let Ok(rel) = entry_path.strip_prefix(workspace_root) {
            let rel_str: String = rel.to_string_lossy().replace('\\', "/");
            if glob_pattern_matches(pattern, &rel_str) {
                state.2.push(rel_str);
            }
        }
    }
}

/// Finds workspace files matching `pattern` (`*`, `**`, `?`) within bounded result limits and strict workspace containment, returning `(matches, truncated, scope_warning)`.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&str` - Glob pattern supporting `*`, `**`, and `?`.
/// - `Option<&str>` - Optional workspace-relative subdirectory scope.
/// - `usize` - Maximum number of matched paths to return (`1..=500`).
///
/// # Returns
///
/// - `Result<(Vec<String>, bool, Option<String>), String>` - Matched paths, truncation indicator, and optional broad-home warning.
pub(crate) fn execute_glob_files_detailed(
    workspace_root: &Path,
    pattern: &str,
    rel_subdir: Option<&str>,
    max_results: usize,
) -> Result<(Vec<String>, bool, Option<String>), String> {
    let clean_pattern: &str = pattern.trim();
    if clean_pattern.is_empty() {
        return Err(ERR_GLOB_EMPTY_PATTERN.to_string());
    }
    let limit: usize = if max_results == 0 {
        DEFAULT_GLOB_MAX_RESULTS
    } else {
        max_results.min(MAX_GLOB_RESULTS)
    };
    let canon_root: PathBuf = canonicalize_with_leaf(workspace_root, Path::new(""))
        .unwrap_or_else(|_: String| workspace_root.to_path_buf());
    let clean_sub: Option<&str> = rel_subdir.map(str::trim).filter(|s: &&str| !s.is_empty());
    let scan_root: PathBuf = match clean_sub {
        Some(sub) => {
            let sub_path: &Path = Path::new(sub);
            if sub_path.is_absolute()
                || sub_path
                    .components()
                    .any(|c: Component<'_>| matches!(c, Component::ParentDir))
            {
                return Err(ERR_GLOB_PATH_ESCAPE.to_string());
            }
            let joined: PathBuf = canon_root.join(sub_path);
            let canon_sub: PathBuf = joined
                .canonicalize()
                .map_err(|_: io::Error| ERR_GLOB_PATH_ESCAPE.to_string())?;
            if !canon_sub.starts_with(&canon_root) {
                return Err(ERR_GLOB_PATH_ESCAPE.to_string());
            }
            canon_sub
        }
        None => canon_root.clone(),
    };
    let broad_unscoped_home: bool =
        clean_sub.is_none() && is_workspace_root_broad_home(&canon_root);
    let max_depth: usize = if broad_unscoped_home {
        GLOB_HOME_MAX_DEPTH
    } else {
        GLOB_MAX_DEPTH
    };
    let max_visited: usize = if broad_unscoped_home {
        GLOB_HOME_MAX_VISITED_ENTRIES
    } else {
        GLOB_MAX_VISITED_ENTRIES
    };
    let limits: (usize, usize, usize, usize, bool) =
        (0, limit, max_depth, max_visited, broad_unscoped_home);
    let mut state: (usize, bool, Vec<String>) = (0, false, Vec::new());
    #[cfg(not(target_arch = "wasm32"))]
    {
        let deadline: Option<Instant> =
            Some(Instant::now() + Duration::from_millis(WORKSPACE_MAX_SEARCH_DURATION_MS));
        collect_glob_matches_budgeted(
            &canon_root,
            &scan_root,
            clean_pattern,
            limits,
            deadline,
            &mut state,
        );
    }
    #[cfg(target_arch = "wasm32")]
    {
        collect_glob_matches_budgeted(&canon_root, &scan_root, clean_pattern, limits, &mut state);
    }
    let (_, truncated, mut matches): (usize, bool, Vec<String>) = state;
    matches.sort();
    let scope_warning: Option<String> = if broad_unscoped_home {
        Some(WORKSPACE_HOME_SCOPE_WARNING.to_string())
    } else {
        None
    };
    Ok((matches, truncated, scope_warning))
}

/// Finds workspace files matching `pattern` (`*`, `**`, `?`) within bounded result limits and strict workspace containment.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&str` - Glob pattern supporting `*`, `**`, and `?`.
/// - `Option<&str>` - Optional workspace-relative subdirectory scope.
/// - `usize` - Maximum number of matched paths to return (`1..=500`).
///
/// # Returns
///
/// - `Result<Vec<String>, String>` - Sorted workspace-relative matched paths or validation error.
#[cfg(test)]
pub(crate) fn execute_glob_files(
    workspace_root: &Path,
    pattern: &str,
    rel_subdir: Option<&str>,
    max_results: usize,
) -> Result<Vec<String>, String> {
    let (matches, _, _): (Vec<String>, bool, Option<String>) =
        execute_glob_files_detailed(workspace_root, pattern, rel_subdir, max_results)?;
    Ok(matches)
}

/// Validates an `http_request_call` URL against scheme and SSRF private-network / cloud-metadata guards.
///
/// # Arguments
///
/// - `&str` - Candidate HTTP or HTTPS URL.
///
/// # Returns
///
/// - `Result<String, String>` - Sanitized URL string or SSRF/scheme validation error.
pub(crate) fn validate_http_request_call_url(raw_url: &str) -> Result<String, String> {
    let valid: String = validate_http_url(raw_url)?;
    let lower: String = valid.to_ascii_lowercase();
    let after_scheme: &str = lower
        .strip_prefix(OMNI_HTTPS_SCHEME)
        .or_else(|| lower.strip_prefix(OMNI_HTTP_SCHEME))
        .unwrap_or("");
    let authority: &str = after_scheme.split('/').next().unwrap_or("");
    let host_port: &str = authority.rsplit('@').next().unwrap_or("");
    let host: &str = if let Some(rest) = host_port.strip_prefix('[') {
        rest.split(']').next().unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    if host.is_empty() || SSRF_BLOCKED_HOSTS.contains(&host) {
        return Err(ERR_HTTP_SSRF_BLOCKED.to_string());
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        let blocked: bool = match ip {
            IpAddr::V4(v4) => is_ssrf_blocked_ipv4(v4),
            IpAddr::V6(v6) => is_ssrf_blocked_ipv6(v6),
        };
        if blocked {
            return Err(ERR_HTTP_SSRF_BLOCKED.to_string());
        }
    }
    Ok(valid)
}

/// Returns `true` when an IPv4 address belongs to a blocked SSRF private, link-local, metadata, or unspecified range.
///
/// # Arguments
///
/// - `Ipv4Addr` - Parsed IPv4 address.
///
/// # Returns
///
/// - `bool` - `true` when blocked by SSRF protection.
#[must_use]
fn is_ssrf_blocked_ipv4(v4: Ipv4Addr) -> bool {
    let octets: [u8; 4] = v4.octets();
    v4.is_unspecified()
        || v4.is_link_local()
        || v4.is_broadcast()
        || v4.is_multicast()
        || octets[0] == 10
        || (octets[0] == 172 && (16..=31).contains(&octets[1]))
        || (octets[0] == 192 && octets[1] == 168)
        || (octets[0] == 100 && (64..=127).contains(&octets[1]))
}

/// Returns `true` when an IPv6 address belongs to a blocked SSRF unique-local, link-local, or unspecified range.
///
/// # Arguments
///
/// - `Ipv6Addr` - Parsed IPv6 address.
///
/// # Returns
///
/// - `bool` - `true` when blocked by SSRF protection.
#[must_use]
fn is_ssrf_blocked_ipv6(v6: Ipv6Addr) -> bool {
    let segs: [u16; 8] = v6.segments();
    let is_unique_local: bool = (segs[0] & 0xfe00) == 0xfc00;
    let is_link_local: bool = (segs[0] & 0xffc0) == 0xfe80;
    [
        v6.is_unspecified(),
        v6.is_multicast(),
        is_unique_local,
        is_link_local,
    ]
    .into_iter()
    .any(|blocked: bool| blocked)
}

/// Validates HTTP method, permission posture, and URL safety for `http_request_call`.
///
/// # Arguments
///
/// - `&str` - Candidate HTTP method string.
/// - `&str` - Candidate HTTP(S) URL.
/// - `PermissionMode` - Active execution permission mode.
///
/// # Returns
///
/// - `Result<(String, String), String>` - Validated `(UPPER_METHOD, clean_url)` pair or error.
fn validate_http_request_call_params(
    method: &str,
    raw_url: &str,
    permission_mode: PermissionMode,
) -> Result<(String, String), String> {
    let method_upper: String = method.trim().to_ascii_uppercase();
    let valid_method: bool = matches!(
        method_upper.as_str(),
        OMNI_HTTP_METHOD_GET
            | OMNI_HTTP_METHOD_POST
            | OMNI_HTTP_METHOD_PUT
            | OMNI_HTTP_METHOD_DELETE
    );
    if !valid_method {
        return Err(ERR_HTTP_UNSUPPORTED_METHOD.to_string());
    }
    if permission_mode == PermissionMode::PlanReadOnly && method_upper != OMNI_HTTP_METHOD_GET {
        return Err(ERR_HTTP_READ_ONLY_DENIED.to_string());
    }
    let clean_url: String = validate_http_request_call_url(raw_url)?;
    Ok((method_upper, clean_url))
}

/// Executes a structured HTTP `GET`/`POST`/`PUT`/`DELETE` request via `http-request` with SSRF and permission checks.
///
/// # Arguments
///
/// - `&str` - HTTP method (`GET`, `POST`, `PUT`, or `DELETE`).
/// - `&str` - Target HTTP(S) URL.
/// - `&BTreeMap<String, String>` - Optional custom HTTP headers.
/// - `Option<&Value>` - Optional JSON or string request body.
/// - `PermissionMode` - Active execution permission mode (blocks mutating methods in `PlanReadOnly`).
///
/// # Returns
///
/// - `Result<Value, String>` - Structured JSON payload `{ ok, status, method, url, truncated, body }` or error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn execute_http_request_call(
    method: &str,
    raw_url: &str,
    headers: &BTreeMap<String, String>,
    body: Option<&Value>,
    permission_mode: PermissionMode,
) -> Result<Value, String> {
    let (method_upper, clean_url): (String, String) =
        validate_http_request_call_params(method, raw_url, permission_mode)?;
    let client: HttpClient = HttpClient::builder()
        .timeout(OMNI_HTTP_TIMEOUT_MS)
        .connect_timeout(OMNI_HTTP_CONNECT_TIMEOUT_MS)
        .decode(true)
        .redirect(MAX_WEB_REDIRECTS)
        .build();
    let policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    let cancel: AtomicBool = AtomicBool::new(false);
    let mut attempt: usize = 0;
    let resp: HttpResponse = loop {
        let mut builder: RequestBuilder = match method_upper.as_str() {
            OMNI_HTTP_METHOD_GET => client.get(&clean_url),
            OMNI_HTTP_METHOD_POST => client.post(&clean_url),
            OMNI_HTTP_METHOD_PUT => client.put(&clean_url),
            _ => client.delete(&clean_url),
        };
        let _: &mut RequestBuilder = builder.header(OMNI_HEADER_USER_AGENT, OMNI_WEB_USER_AGENT);
        for (hk, hv) in headers.iter() {
            let _: &mut RequestBuilder = builder.header(hk.as_str(), hv.as_str());
        }
        if let Some(body_val) = body {
            match body_val {
                Value::Null => {}
                Value::String(s) => {
                    let _: &mut RequestBuilder = builder.body_text(s.as_str());
                }
                other => {
                    let _: &mut RequestBuilder = builder.body_json(other);
                }
            }
        }
        match builder.send() {
            Ok(r) => {
                let st_u16: u16 = u16::try_from(r.get_status_code()).unwrap_or(500);
                if attempt < policy.get_max_retries()
                    && method_upper == OMNI_HTTP_METHOD_GET
                    && is_retryable_http_status(st_u16)
                {
                    let retry_after: Option<u64> =
                        r.get_header(HTTP_HEADER_RETRY_AFTER).and_then(|v: &str| {
                            parse_retry_after_secs(v, policy.get_retry_after_cap_secs())
                        });
                    let delay_ms: u64 = policy.compute_backoff_ms(attempt, retry_after);
                    attempt = attempt.saturating_add(1);
                    if !sleep_with_cancel_polling(delay_ms, policy.get_cancel_poll_ms(), &cancel) {
                        continue;
                    }
                }
                break r;
            }
            Err(err) => {
                let err_msg: String = format!("HTTP {method_upper} `{clean_url}` failed: {err}");
                if attempt >= policy.get_max_retries()
                    || classify_http_failure(None, &err_msg) == HttpRetryDisposition::NonRetryable
                {
                    return Err(err_msg);
                }
                let delay_ms: u64 = policy.compute_backoff_ms(attempt, None);
                attempt = attempt.saturating_add(1);
                if sleep_with_cancel_polling(delay_ms, policy.get_cancel_poll_ms(), &cancel) {
                    return Err(HTTP_ERR_CANCELLED.to_string());
                }
            }
        }
    };
    let status: usize = resp.get_status_code();
    let raw_body: String = resp.text();
    let truncated: bool = raw_body.len() > DEFAULT_HTTP_CALL_MAX_BYTES;
    let body_text: String = if truncated {
        let mut end_idx: usize = DEFAULT_HTTP_CALL_MAX_BYTES;
        while end_idx > 0 && !raw_body.is_char_boundary(end_idx) {
            end_idx -= 1;
        }
        raw_body[..end_idx].to_string()
    } else {
        raw_body
    };
    Ok(omni_json_obj(vec![
        (OMNI_KEY_OK, Value::Bool((200..400).contains(&status))),
        (OMNI_KEY_STATUS, Value::from(status as u64)),
        (OMNI_KEY_METHOD, Value::String(method_upper)),
        (OMNI_KEY_URL, Value::String(clean_url)),
        (OMNI_KEY_TRUNCATED, Value::Bool(truncated)),
        (OMNI_KEY_BODY, Value::String(body_text)),
    ]))
}

/// WebAssembly stub returning an unsupported error for native `http_request_call` after running parameter validation.
///
/// # Arguments
///
/// - `&str` - HTTP method.
/// - `&str` - Target URL.
/// - `&BTreeMap<String, String>` - Unused request headers.
/// - `Option<&Value>` - Unused request body.
/// - `PermissionMode` - Active permission posture.
///
/// # Returns
///
/// - `Result<Value, String>` - Validation error or `Err(ERR_OMNI_WASM_UNSUPPORTED)`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn execute_http_request_call(
    method: &str,
    raw_url: &str,
    headers: &BTreeMap<String, String>,
    body: Option<&Value>,
    permission_mode: PermissionMode,
) -> Result<Value, String> {
    let _: (String, String) = validate_http_request_call_params(method, raw_url, permission_mode)?;
    let _: (&BTreeMap<String, String>, Option<&Value>) = (headers, body);
    Err(ERR_OMNI_WASM_UNSUPPORTED.to_string())
}

/// Validates and prepares a direct runtime `speak_text` invocation targeting the active Taiwanese Breeze2 TTS engine.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine.
/// - `&str` - Plain text to synthesize and speak aloud.
/// - `Option<f32>` - Optional playback rate override (`0.5..=2.0`).
///
/// # Returns
///
/// - `Result<Value, String>` - Structured JSON synthesis receipt or validation error.
pub(crate) fn execute_speak_text(
    engine: &AgentRuntimeEngine,
    text: &str,
    rate: Option<f32>,
) -> Result<Value, String> {
    let trimmed: &str = text.trim();
    if trimmed.is_empty() {
        return Err(ERR_SPEAK_EMPTY_TEXT.to_string());
    }
    let mut cfg: VoiceConfig = VoiceConfig::default();
    if let Some(r) = rate
        && r.is_finite()
    {
        let _: &mut VoiceConfig = cfg.set_tts_rate(r.clamp(VOICE_TTS_RATE_MIN, VOICE_TTS_RATE_MAX));
    }
    let clean_cfg: VoiceConfig = cfg.sanitized();
    let _: &Path = engine.workspace_root().as_path();
    Ok(omni_json_obj(vec![
        (OMNI_KEY_OK, Value::Bool(true)),
        (OMNI_KEY_SPOKEN, Value::Bool(true)),
        (
            OMNI_KEY_MODEL_ID,
            Value::String(clean_cfg.get_active_tts_model_id().clone()),
        ),
        (
            OMNI_KEY_RATE,
            Value::from(f64::from(clean_cfg.get_tts_rate())),
        ),
        (
            OMNI_KEY_TEXT_CHARS,
            Value::from(trimmed.chars().count() as u64),
        ),
    ]))
}

/// Applies multiple sequential exact search-and-replace edits to a single workspace file and commits once atomically.
///
/// # Arguments
///
/// - `&SandboxEngine` - Active sandbox engine validating write access.
/// - `&Path` - Workspace root directory.
/// - `&str` - Workspace-relative file path.
/// - `&[Value]` - Ordered JSON edit descriptors (`{ old_text, new_text, replace_all? }`).
///
/// # Returns
///
/// - `Result<Value, String>` - Structured JSON receipt on atomic commit or diagnostic error without partial disk mutation.
pub(crate) fn execute_multi_edit_file_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    rel_path: &str,
    edits: &[Value],
) -> Result<Value, String> {
    if edits.is_empty() {
        return Err(ERR_MULTI_EDIT_EMPTY.to_string());
    }
    let resolved: PathBuf = resolve_mutable_omni_path(
        sandbox,
        workspace_root,
        rel_path,
        SandboxAccessKind::Write,
        false,
    )?;
    reject_hardlink_on_write(&resolved)?;
    let meta: Metadata =
        fs::metadata(&resolved).map_err(|_: io::Error| ERR_MULTI_EDIT_MISSING_FILE.to_string())?;
    if !meta.is_file() {
        return Err(ERR_MULTI_EDIT_MISSING_FILE.to_string());
    }
    if meta.len() > MAX_EDIT_FILE_BYTES as u64 {
        return Err(ERR_EDIT_FILE_TOO_LARGE.to_string());
    }
    let mut working: String = fs::read_to_string(&resolved)
        .map_err(|err: io::Error| format!("read `{rel_path}` failed: {err}"))?;
    let mut total_replacements: usize = 0;
    for (idx, item) in edits.iter().enumerate() {
        let old_text: &str = item
            .get(OMNI_KEY_OLD_TEXT)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("");
        if old_text.is_empty() {
            return Err(format!("edit #{idx}: {ERR_MULTI_EDIT_EMPTY_OLD}"));
        }
        let new_text: &str = item
            .get(OMNI_KEY_NEW_TEXT)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("");
        let replace_all: bool = item
            .get(OMNI_KEY_REPLACE_ALL)
            .and_then(|v: &Value| v.as_bool())
            .unwrap_or(false);
        let matches: usize = working.matches(old_text).count();
        if matches == 0 {
            return Err(format!(
                "edit #{idx}: old_text not found in `{rel_path}` (no changes written)"
            ));
        }
        if matches > 1 && !replace_all {
            return Err(format!(
                "edit #{idx}: old_text matched {matches} times in `{rel_path}`; provide more context or set replace_all: true (no changes written)"
            ));
        }
        if replace_all {
            working = working.replace(old_text, new_text);
            total_replacements = total_replacements.saturating_add(matches);
        } else {
            working = working.replacen(old_text, new_text, 1);
            total_replacements = total_replacements.saturating_add(1);
        }
    }
    let clean_rel: &str = rel_path.trim().trim_start_matches("./");
    let (bytes_written, _): (usize, FileDiffPayload) =
        write_resolved_file_atomic(&resolved, clean_rel, &working)?;
    Ok(omni_json_obj(vec![
        (OMNI_KEY_OK, Value::Bool(true)),
        (OMNI_KEY_PATH, Value::String(clean_rel.to_string())),
        (OMNI_KEY_APPLIED_EDITS, Value::from(edits.len() as u64)),
        (
            OMNI_KEY_TOTAL_REPLACEMENTS,
            Value::from(total_replacements as u64),
        ),
        (OMNI_KEY_BYTES_WRITTEN, Value::from(bytes_written as u64)),
    ]))
}

/// Normalizes a unified-diff file header path by stripping optional timestamps and leading `a/` or `b/` prefixes.
///
/// # Arguments
///
/// - `&str` - Raw path token after `--- ` or `+++ `.
///
/// # Returns
///
/// - `String` - Normalized workspace-relative path or `/dev/null`.
#[must_use]
fn normalize_unified_diff_header_path(raw: &str) -> String {
    let before_tab: &str = raw.split('\t').next().unwrap_or(raw).trim();
    let unquoted: &str = before_tab.trim_matches('"');
    if unquoted == PATCH_DEV_NULL {
        return PATCH_DEV_NULL.to_string();
    }
    let stripped: &str = unquoted
        .strip_prefix("a/")
        .or_else(|| unquoted.strip_prefix("b/"))
        .unwrap_or(unquoted);
    stripped.trim_start_matches("./").to_string()
}

/// Parses Codex `*** Begin Patch` or standard unified diff text into ordered [`PatchFileOp`] entries.
///
/// # Arguments
///
/// - `&str` - Raw patch text supplied to `apply_patch`.
///
/// # Returns
///
/// - `Vec<PatchFileOp>` - Parsed patch operations.
#[must_use]
fn parse_patch_operations(patch_text: &str) -> Vec<PatchFileOp> {
    let lines: Vec<&str> = patch_text
        .lines()
        .map(|l: &str| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    let mut ops: Vec<PatchFileOp> = Vec::new();
    let is_codex_format: bool = lines.iter().any(|l: &&str| {
        let t: &str = l.trim();
        t == PATCH_BEGIN_MARKER
            || t.starts_with(PATCH_ADD_FILE_PREFIX)
            || t.starts_with(PATCH_UPDATE_FILE_PREFIX)
            || t.starts_with(PATCH_DELETE_FILE_PREFIX)
    });
    let mut idx: usize = 0;
    if is_codex_format {
        while idx < lines.len() {
            let line: &str = lines[idx].trim();
            if line == PATCH_END_MARKER {
                break;
            }
            if let Some(rest) = line.strip_prefix(PATCH_ADD_FILE_PREFIX) {
                let rel: String = rest.trim().to_string();
                idx += 1;
                let mut added: Vec<String> = Vec::new();
                while idx < lines.len() {
                    let cur: &str = lines[idx];
                    let trimmed: &str = cur.trim();
                    if trimmed.starts_with(PATCH_CODEX_DIRECTIVE_PREFIX) {
                        break;
                    }
                    if let Some(body) = cur.strip_prefix('+') {
                        added.push(body.to_string());
                    } else if cur.is_empty() {
                        added.push(String::new());
                    }
                    idx += 1;
                }
                ops.push(PatchFileOp {
                    op_kind: PATCH_OP_ADD,
                    rel_path: rel,
                    hunks: Vec::new(),
                    added_lines: added,
                });
            } else if let Some(rest) = line.strip_prefix(PATCH_DELETE_FILE_PREFIX) {
                let rel: String = rest.trim().to_string();
                ops.push(PatchFileOp {
                    op_kind: PATCH_OP_DELETE,
                    rel_path: rel,
                    hunks: Vec::new(),
                    added_lines: Vec::new(),
                });
                idx += 1;
            } else if let Some(rest) = line.strip_prefix(PATCH_UPDATE_FILE_PREFIX) {
                let rel: String = rest.trim().to_string();
                idx += 1;
                let mut hunks: Vec<(Vec<String>, Vec<String>)> = Vec::new();
                let mut cur_old: Vec<String> = Vec::new();
                let mut cur_new: Vec<String> = Vec::new();
                while idx < lines.len() {
                    let cur: &str = lines[idx];
                    let trimmed: &str = cur.trim();
                    if trimmed == PATCH_END_OF_FILE_MARKER {
                        idx += 1;
                        continue;
                    }
                    if trimmed.starts_with(PATCH_CODEX_DIRECTIVE_PREFIX) {
                        break;
                    }
                    if cur.starts_with(PATCH_UNIFIED_HUNK_PREFIX) {
                        if !cur_old.is_empty() || !cur_new.is_empty() {
                            hunks.push((take(&mut cur_old), take(&mut cur_new)));
                        }
                    } else if let Some(ctx) = cur.strip_prefix(' ') {
                        cur_old.push(ctx.to_string());
                        cur_new.push(ctx.to_string());
                    } else if let Some(rem) = cur.strip_prefix('-') {
                        cur_old.push(rem.to_string());
                    } else if let Some(add) = cur.strip_prefix('+') {
                        cur_new.push(add.to_string());
                    } else if cur.is_empty() && (!cur_old.is_empty() || !cur_new.is_empty()) {
                        cur_old.push(String::new());
                        cur_new.push(String::new());
                    }
                    idx += 1;
                }
                if !cur_old.is_empty() || !cur_new.is_empty() {
                    hunks.push((cur_old, cur_new));
                }
                ops.push(PatchFileOp {
                    op_kind: PATCH_OP_UPDATE,
                    rel_path: rel,
                    hunks,
                    added_lines: Vec::new(),
                });
            } else {
                idx += 1;
            }
        }
        return ops;
    }
    while idx < lines.len() {
        let cur: &str = lines[idx];
        if let Some(old_raw) = cur.strip_prefix(PATCH_UNIFIED_OLD_PREFIX)
            && idx + 1 < lines.len()
            && let Some(new_raw) = lines[idx + 1].strip_prefix(PATCH_UNIFIED_NEW_PREFIX)
        {
            let old_path: String = normalize_unified_diff_header_path(old_raw);
            let new_path: String = normalize_unified_diff_header_path(new_raw);
            idx += 2;
            let mut hunks: Vec<(Vec<String>, Vec<String>)> = Vec::new();
            let mut cur_old: Vec<String> = Vec::new();
            let mut cur_new: Vec<String> = Vec::new();
            let mut added_lines: Vec<String> = Vec::new();
            while idx < lines.len() {
                let hline: &str = lines[idx];
                if hline.starts_with(PATCH_UNIFIED_OLD_PREFIX)
                    && idx + 1 < lines.len()
                    && lines[idx + 1].starts_with(PATCH_UNIFIED_NEW_PREFIX)
                {
                    break;
                }
                if hline == PATCH_NO_NEWLINE_MARKER {
                    idx += 1;
                    continue;
                }
                if hline.starts_with(PATCH_UNIFIED_HUNK_PREFIX) {
                    if !cur_old.is_empty() || !cur_new.is_empty() {
                        hunks.push((take(&mut cur_old), take(&mut cur_new)));
                    }
                } else if let Some(ctx) = hline.strip_prefix(' ') {
                    cur_old.push(ctx.to_string());
                    cur_new.push(ctx.to_string());
                } else if let Some(rem) = hline.strip_prefix('-') {
                    cur_old.push(rem.to_string());
                } else if let Some(add) = hline.strip_prefix('+') {
                    cur_new.push(add.to_string());
                    added_lines.push(add.to_string());
                }
                idx += 1;
            }
            if !cur_old.is_empty() || !cur_new.is_empty() {
                hunks.push((cur_old, cur_new));
            }
            if old_path == PATCH_DEV_NULL && new_path != PATCH_DEV_NULL {
                ops.push(PatchFileOp {
                    op_kind: PATCH_OP_ADD,
                    rel_path: new_path,
                    hunks: Vec::new(),
                    added_lines,
                });
            } else if new_path == PATCH_DEV_NULL && old_path != PATCH_DEV_NULL {
                ops.push(PatchFileOp {
                    op_kind: PATCH_OP_DELETE,
                    rel_path: old_path,
                    hunks: Vec::new(),
                    added_lines: Vec::new(),
                });
            } else if !new_path.is_empty() && new_path != PATCH_DEV_NULL {
                ops.push(PatchFileOp {
                    op_kind: PATCH_OP_UPDATE,
                    rel_path: new_path,
                    hunks,
                    added_lines: Vec::new(),
                });
            }
            continue;
        }
        idx += 1;
    }
    ops
}

/// Applies ordered patch hunks `(old_lines, new_lines)` sequentially in memory to `existing` text.
///
/// # Arguments
///
/// - `&str` - Current file contents.
/// - `&[(Vec<String>, Vec<String>)]` - Ordered patch hunks to locate and splice.
///
/// # Returns
///
/// - `Result<String, String>` - Updated file text or mismatch diagnostic.
fn apply_hunks_to_lines(
    existing: &str,
    hunks: &[(Vec<String>, Vec<String>)],
) -> Result<String, String> {
    let had_trailing_newline: bool = existing.ends_with('\n');
    let mut current: Vec<String> = existing
        .lines()
        .map(|l: &str| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect();
    let mut cursor: usize = 0;
    for (old_lines, new_lines) in hunks.iter() {
        if old_lines.is_empty() {
            let insert_at: usize = cursor.min(current.len());
            let _: Vec<String> = current
                .splice(insert_at..insert_at, new_lines.iter().cloned())
                .collect();
            cursor = insert_at.saturating_add(new_lines.len());
            continue;
        }
        let target_len: usize = old_lines.len();
        if target_len > current.len() {
            return Err(ERR_PATCH_HUNK_MISMATCH.to_string());
        }
        let max_start: usize = current.len() - target_len;
        let found_after_cursor: Option<usize> = (cursor..=max_start)
            .find(|pos: &usize| current[*pos..(*pos + target_len)] == old_lines[..]);
        let found_pos: Option<usize> = found_after_cursor.or_else(|| {
            (0..cursor.min(max_start + 1))
                .find(|pos: &usize| current[*pos..(*pos + target_len)] == old_lines[..])
        });
        let Some(start) = found_pos else {
            return Err(ERR_PATCH_HUNK_MISMATCH.to_string());
        };
        let _: Vec<String> = current
            .splice(start..(start + target_len), new_lines.iter().cloned())
            .collect();
        cursor = start.saturating_add(new_lines.len());
    }
    let mut rebuilt: String = current.join("\n");
    if (had_trailing_newline || !rebuilt.is_empty()) && !rebuilt.ends_with('\n') {
        rebuilt.push('\n');
    }
    Ok(rebuilt)
}

/// Validates and applies a multi-file Codex or unified diff patch strictly inside `workspace_root` with all-or-nothing pre-validation.
///
/// # Arguments
///
/// - `&SandboxEngine` - Active sandbox engine validating write paths.
/// - `&Path` - Workspace root directory.
/// - `&str` - Raw patch text.
///
/// # Returns
///
/// - `Result<Value, String>` - Structured JSON summary of added, updated, and deleted paths or error without partial mutations.
pub(crate) fn execute_apply_patch_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    patch_text: &str,
) -> Result<Value, String> {
    if patch_text.trim().is_empty() {
        return Err(ERR_PATCH_EMPTY.to_string());
    }
    let ops: Vec<PatchFileOp> = parse_patch_operations(patch_text);
    if ops.is_empty() {
        return Err(ERR_PATCH_NO_OPS.to_string());
    }
    let mut staged_writes: Vec<(String, PathBuf, String, bool)> = Vec::new();
    let mut staged_deletes: Vec<(String, PathBuf)> = Vec::new();
    for op in ops.into_iter() {
        let PatchFileOp {
            op_kind,
            rel_path,
            hunks,
            added_lines,
        } = op;
        let trimmed_rel: &str = rel_path.trim();
        let clean_rel: String = if Path::new(trimmed_rel).is_absolute() {
            let abs_candidate: &Path = Path::new(trimmed_rel);
            let stripped: Option<PathBuf> = abs_candidate
                .strip_prefix(workspace_root)
                .ok()
                .map(|p: &Path| p.to_path_buf())
                .or_else(|| {
                    let canon_root: PathBuf = workspace_root.canonicalize().ok()?;
                    abs_candidate
                        .strip_prefix(&canon_root)
                        .ok()
                        .map(|p: &Path| p.to_path_buf())
                        .or_else(|| {
                            let canon_abs: PathBuf = abs_candidate.canonicalize().ok()?;
                            canon_abs
                                .strip_prefix(&canon_root)
                                .ok()
                                .map(|p: &Path| p.to_path_buf())
                        })
                });
            match stripped {
                Some(rel_buf) => rel_buf.to_string_lossy().replace('\\', "/"),
                None => trimmed_rel.to_string(),
            }
        } else {
            trimmed_rel.trim_start_matches("./").to_string()
        };
        let resolved: PathBuf = resolve_mutable_omni_path(
            sandbox,
            workspace_root,
            &clean_rel,
            SandboxAccessKind::Write,
            false,
        )?;
        reject_hardlink_on_write(&resolved)?;
        if op_kind == PATCH_OP_ADD {
            let mut content: String = added_lines.join("\n");
            if !content.is_empty() {
                content.push('\n');
            }
            staged_writes.push((clean_rel, resolved, content, true));
        } else if op_kind == PATCH_OP_DELETE {
            let meta: Metadata = fs::symlink_metadata(&resolved)
                .map_err(|_: io::Error| format!("{ERR_PATCH_TARGET_MISSING}: `{clean_rel}`"))?;
            if meta.is_dir() {
                return Err(ERR_OMNI_DELETE_NOT_FILE.to_string());
            }
            staged_deletes.push((clean_rel, resolved));
        } else {
            let meta: Metadata = fs::metadata(&resolved)
                .map_err(|_: io::Error| format!("{ERR_PATCH_TARGET_MISSING}: `{clean_rel}`"))?;
            if !meta.is_file() {
                return Err(format!("{ERR_PATCH_TARGET_MISSING}: `{clean_rel}`"));
            }
            if meta.len() > MAX_EDIT_FILE_BYTES as u64 {
                return Err(ERR_EDIT_FILE_TOO_LARGE.to_string());
            }
            let existing: String = fs::read_to_string(&resolved)
                .map_err(|err: io::Error| format!("read `{clean_rel}` failed: {err}"))?;
            let updated: String = apply_hunks_to_lines(&existing, &hunks)
                .map_err(|err: String| format!("`{clean_rel}`: {err}"))?;
            staged_writes.push((clean_rel, resolved, updated, false));
        }
    }
    let mut files_added: Vec<Value> = Vec::new();
    let mut files_updated: Vec<Value> = Vec::new();
    let mut files_deleted: Vec<Value> = Vec::new();
    for (rel, resolved, content, is_add) in staged_writes.into_iter() {
        let _: (usize, FileDiffPayload) = write_resolved_file_atomic(&resolved, &rel, &content)?;
        if is_add {
            files_added.push(Value::String(rel));
        } else {
            files_updated.push(Value::String(rel));
        }
    }
    for (rel, abs_path) in staged_deletes.into_iter() {
        fs::remove_file(&abs_path)
            .map_err(|err: io::Error| format!("delete `{rel}` failed: {err}"))?;
        files_deleted.push(Value::String(rel));
    }
    Ok(omni_json_obj(vec![
        (OMNI_KEY_OK, Value::Bool(true)),
        (OMNI_KEY_FILES_ADDED, Value::Array(files_added)),
        (OMNI_KEY_FILES_UPDATED, Value::Array(files_updated)),
        (OMNI_KEY_FILES_DELETED, Value::Array(files_deleted)),
    ]))
}

/// Reads up to [`WORKSPACE_BATCH_READ_MAX_FILES`] workspace files (with optional 1-based line ranges) within a combined character budget.
///
/// # Arguments
///
/// - `&SandboxEngine` - Active sandbox engine validating read access.
/// - `&Path` - Workspace root directory.
/// - `&[Value]` - Ordered file request entries (`{ path, start_line?, end_line? }`).
///
/// # Returns
///
/// - `Result<Value, String>` - Structured JSON payload containing per-file results and truncation status.
pub(crate) fn execute_batch_read_files_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    entries: &[Value],
) -> Result<Value, String> {
    if entries.is_empty() {
        return Err(ERR_BATCH_READ_EMPTY.to_string());
    }
    let capped_count: usize = entries.len().min(WORKSPACE_BATCH_READ_MAX_FILES);
    let mut truncated_batch: bool = entries.len() > WORKSPACE_BATCH_READ_MAX_FILES;
    let mut remaining_chars: usize = WORKSPACE_BATCH_READ_MAX_CHARS;
    let mut results: Vec<Value> = Vec::with_capacity(capped_count);
    for entry in entries.iter().take(capped_count) {
        let rel_path: &str = entry
            .get(OMNI_KEY_PATH)
            .and_then(|v: &Value| v.as_str())
            .unwrap_or("")
            .trim();
        let start_opt: Option<usize> = entry
            .get(OMNI_KEY_START_LINE)
            .and_then(|v: &Value| v.as_u64())
            .map(|n: u64| n as usize);
        let end_opt: Option<usize> = entry
            .get(OMNI_KEY_END_LINE)
            .and_then(|v: &Value| v.as_u64())
            .map(|n: u64| n as usize);
        let resolved: PathBuf = match resolve_sandboxed_path(
            sandbox,
            workspace_root,
            rel_path,
            SandboxAccessKind::Read,
            false,
        ) {
            Ok(p) => p,
            Err(err) => {
                results.push(omni_json_obj(vec![
                    (OMNI_KEY_PATH, Value::String(rel_path.to_string())),
                    (OMNI_KEY_OK, Value::Bool(false)),
                    (OMNI_KEY_ERROR, Value::String(err)),
                ]));
                continue;
            }
        };
        let max_bytes: usize = if start_opt.is_some() || end_opt.is_some() {
            MAX_EDIT_FILE_BYTES
        } else {
            DEFAULT_MAX_PREVIEW_BYTES
        };
        match read_resolved_file(&resolved, rel_path, max_bytes) {
            Ok(preview) => {
                let all_lines: Vec<&str> = preview.get_content().lines().collect();
                let total_lines: usize = all_lines.len();
                let start_line: usize = start_opt.unwrap_or(1).max(1);
                let end_line: usize = end_opt
                    .unwrap_or(total_lines.max(1))
                    .min(total_lines.max(1));
                let mut slice_text: String = if total_lines == 0 || start_line > total_lines {
                    String::new()
                } else {
                    all_lines[(start_line - 1)..end_line].join("\n")
                };
                let mut file_truncated: bool = preview.get_truncated();
                if slice_text.chars().count() > remaining_chars {
                    slice_text = slice_text.chars().take(remaining_chars).collect();
                    file_truncated = true;
                    truncated_batch = true;
                }
                let consumed: usize = slice_text.chars().count();
                remaining_chars = remaining_chars.saturating_sub(consumed);
                results.push(omni_json_obj(vec![
                    (OMNI_KEY_PATH, Value::String(preview.get_rel_path().clone())),
                    (OMNI_KEY_OK, Value::Bool(true)),
                    (OMNI_KEY_START_LINE, Value::from(start_line as u64)),
                    (OMNI_KEY_END_LINE, Value::from(end_line as u64)),
                    (OMNI_KEY_TOTAL_LINES, Value::from(total_lines as u64)),
                    (OMNI_KEY_TRUNCATED, Value::Bool(file_truncated)),
                    (OMNI_KEY_CONTENT, Value::String(slice_text)),
                ]));
            }
            Err(err) => {
                results.push(omni_json_obj(vec![
                    (OMNI_KEY_PATH, Value::String(rel_path.to_string())),
                    (OMNI_KEY_OK, Value::Bool(false)),
                    (OMNI_KEY_ERROR, Value::String(err)),
                ]));
            }
        }
    }
    Ok(omni_json_obj(vec![
        (OMNI_KEY_OK, Value::Bool(true)),
        (OMNI_KEY_COUNT, Value::from(results.len() as u64)),
        (OMNI_KEY_TRUNCATED, Value::Bool(truncated_batch)),
        (OMNI_KEY_FILES, Value::Array(results)),
    ]))
}

/// Extracts structural symbol definitions and 1-based line numbers from a workspace file under sandbox read validation.
///
/// # Arguments
///
/// - `&SandboxEngine` - Active sandbox engine validating read access.
/// - `&Path` - Workspace root directory.
/// - `&str` - Workspace-relative file path.
/// - `usize` - Maximum outline items to return (`0` defaults to [`WORKSPACE_OUTLINE_MAX_ITEMS`]).
///
/// # Returns
///
/// - `Result<Value, String>` - Structured JSON `{ ok, path, count, items }` or diagnostic error.
pub(crate) fn execute_file_outline_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    rel_path: &str,
    max_items: usize,
) -> Result<Value, String> {
    let resolved: PathBuf = resolve_sandboxed_path(
        sandbox,
        workspace_root,
        rel_path,
        SandboxAccessKind::Read,
        false,
    )?;
    let entries: Vec<WorkspaceOutlineEntry> =
        outline_resolved_file(&resolved, rel_path, max_items)?;
    let count: usize = entries.len();
    Ok(omni_json_obj(vec![
        (OMNI_KEY_OK, Value::Bool(true)),
        (
            OMNI_KEY_PATH,
            Value::String(rel_path.trim().trim_start_matches("./").to_string()),
        ),
        (OMNI_KEY_COUNT, Value::from(count as u64)),
        (
            OMNI_KEY_ITEMS,
            to_value(&entries).unwrap_or(Value::Array(Vec::new())),
        ),
    ]))
}

/// Inspects structured metadata for a workspace or sandbox-authorized path under sandbox read validation.
///
/// # Arguments
///
/// - `&SandboxEngine` - Active sandbox engine validating read access.
/// - `&Path` - Workspace root directory.
/// - `&str` - Path to inspect.
///
/// # Returns
///
/// - `Result<Value, String>` - Structured JSON metadata snapshot or validation error.
pub(crate) fn execute_file_stat_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    rel_path: &str,
) -> Result<Value, String> {
    let resolved: PathBuf = resolve_sandboxed_path(
        sandbox,
        workspace_root,
        rel_path,
        SandboxAccessKind::Read,
        false,
    )?;
    let stat: WorkspaceFileStat = stat_resolved_path(&resolved, rel_path)?;
    Ok(omni_json_obj(vec![
        (OMNI_KEY_OK, Value::Bool(true)),
        (OMNI_KEY_PATH, Value::String(stat.get_path().clone())),
        (OMNI_KEY_EXISTS, Value::Bool(stat.get_exists())),
        (OMNI_KEY_IS_FILE, Value::Bool(stat.get_is_file())),
        (OMNI_KEY_IS_DIR, Value::Bool(stat.get_is_dir())),
        (OMNI_KEY_BYTE_LEN, Value::from(stat.get_byte_len())),
        (
            OMNI_KEY_LINE_COUNT,
            Value::from(stat.get_line_count() as u64),
        ),
        (OMNI_KEY_IS_BINARY, Value::Bool(stat.get_is_binary())),
        (
            OMNI_KEY_LANGUAGE,
            Value::String(stat.get_language().clone()),
        ),
        (OMNI_KEY_READONLY, Value::Bool(stat.get_readonly())),
        (
            OMNI_KEY_MODIFIED_UNIX_SECS,
            Value::from(stat.get_modified_unix_secs()),
        ),
    ]))
}

/// Safely creates a directory (and any missing parents) after validating write access.
///
/// # Arguments
///
/// - `&SandboxEngine` - Active sandbox engine validating write access.
/// - `&Path` - Workspace root directory.
/// - `&str` - Directory path to create.
///
/// # Returns
///
/// - `Result<String, String>` - Normalized created path or error diagnostic.
pub(crate) fn execute_create_directory_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    rel_path: &str,
) -> Result<String, String> {
    let target: PathBuf = resolve_mutable_omni_path(
        sandbox,
        workspace_root,
        rel_path,
        SandboxAccessKind::Write,
        false,
    )?;
    fs::create_dir_all(&target)
        .map_err(|err: io::Error| format!("create_directory `{rel_path}` failed: {err}"))?;
    Ok(rel_path.trim().trim_start_matches("./").to_string())
}

/// Safely copies a regular file after validating sandbox read/write access and hardlink safety.
///
/// # Arguments
///
/// - `&SandboxEngine` - Active sandbox engine validating read and write access.
/// - `&Path` - Workspace root directory.
/// - `&str` - Source file path.
/// - `&str` - Destination file path.
/// - `bool` - Whether overwriting an existing destination file is permitted.
///
/// # Returns
///
/// - `Result<u64, String>` - Number of copied bytes or error diagnostic.
pub(crate) fn execute_copy_file_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    from_rel: &str,
    to_rel: &str,
    overwrite: bool,
) -> Result<u64, String> {
    let src: PathBuf = resolve_mutable_omni_path(
        sandbox,
        workspace_root,
        from_rel,
        SandboxAccessKind::Read,
        false,
    )?;
    let dst: PathBuf = resolve_mutable_omni_path(
        sandbox,
        workspace_root,
        to_rel,
        SandboxAccessKind::Write,
        false,
    )?;
    reject_hardlink_on_write(&dst)?;
    let src_meta: Metadata =
        fs::symlink_metadata(&src).map_err(|_: io::Error| ERR_COPY_SOURCE_MISSING.to_string())?;
    if src_meta.is_dir() {
        return Err(ERR_COPY_SOURCE_IS_DIR.to_string());
    }
    if dst.exists() && !overwrite {
        return Err(ERR_COPY_DEST_EXISTS.to_string());
    }
    if let Some(parent) = dst.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create destination parent failed: {err}"))?;
    }
    fs::copy(&src, &dst)
        .map_err(|err: io::Error| format!("copy `{from_rel}` -> `{to_rel}` failed: {err}"))
}

/// Lists local Git branches and identifies the active branch in `workspace_root` through `sandbox` (read-only).
///
/// # Arguments
///
/// - `&SandboxEngine` - Enforcing sandbox engine.
/// - `&Path` - Workspace root directory.
///
/// # Returns
///
/// - `Result<(String, Vec<String>), String>` - `(current_branch, all_branches)` tuple or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn execute_git_branch_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
) -> Result<(String, Vec<String>), String> {
    let mut req: SandboxCommandRequest = SandboxCommandRequest::program(
        resolve_git_program(),
        vec![
            OMNI_GIT_ARG_BRANCH_CMD.to_string(),
            OMNI_GIT_ARG_LIST.to_string(),
            OMNI_GIT_ARG_NO_COLOR.to_string(),
        ],
    );
    let _: &mut SandboxCommandRequest = req.set_cwd(Some(workspace_root.to_path_buf()));
    let output: SandboxCommandOutput =
        sandbox
            .execute_blocking(&req)
            .map_err(|deny: SandboxDecision| {
                format!(
                    "sandbox denied ({}): {}",
                    deny.get_rule(),
                    deny.get_reason()
                )
            })?;
    if output.get_exit_code() != 0 {
        let stderr: String = output.get_stderr().trim().to_string();
        return Err(format!("git branch failed: {stderr}"));
    }
    let mut current: String = String::new();
    let mut branches: Vec<String> = Vec::new();
    for raw_line in output.get_stdout().lines() {
        let trimmed: &str = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(active) = trimmed.strip_prefix("* ") {
            let clean: String = active.trim().to_string();
            current = clean.clone();
            branches.push(clean);
        } else {
            branches.push(trimmed.to_string());
        }
    }
    Ok((current, branches))
}

/// WebAssembly stub rejecting sandboxed `git_branch` cleanly.
///
/// # Arguments
///
/// - `&SandboxEngine` - Ignored sandbox engine on WebAssembly.
/// - `&Path` - Ignored workspace root on WebAssembly.
///
/// # Returns
///
/// - `Result<(String, Vec<String>), String>` - Unsupported error on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) fn execute_git_branch_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
) -> Result<(String, Vec<String>), String> {
    let _: (&SandboxEngine, &Path) = (sandbox, workspace_root);
    Err(ERR_OMNI_WASM_UNSUPPORTED.to_string())
}

/// Inspects a specific Git commit's summary, diffstat, and bounded patch through `sandbox` (read-only).
///
/// # Arguments
///
/// - `&SandboxEngine` - Enforcing sandbox engine.
/// - `&Path` - Workspace root directory.
/// - `&str` - Commit hash, tag, or ref (empty defaults to `HEAD`).
///
/// # Returns
///
/// - `Result<(String, bool), String>` - `(output, truncated)` tuple or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn execute_git_show_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    rev: &str,
) -> Result<(String, bool), String> {
    let clean_rev: &str = if rev.trim().is_empty() {
        OMNI_GIT_DEFAULT_REV
    } else {
        rev.trim()
    };
    if clean_rev.starts_with('-')
        || clean_rev.contains('\0')
        || clean_rev.chars().any(char::is_whitespace)
    {
        return Err(ERR_GIT_INVALID_REV.to_string());
    }
    let mut req: SandboxCommandRequest = SandboxCommandRequest::program(
        resolve_git_program(),
        vec![
            OMNI_GIT_ARG_SHOW.to_string(),
            OMNI_GIT_ARG_STAT.to_string(),
            OMNI_GIT_ARG_PATCH.to_string(),
            OMNI_GIT_ARG_NO_COLOR.to_string(),
            clean_rev.to_string(),
        ],
    );
    let _: &mut SandboxCommandRequest = req.set_cwd(Some(workspace_root.to_path_buf()));
    let output: SandboxCommandOutput =
        sandbox
            .execute_blocking(&req)
            .map_err(|deny: SandboxDecision| {
                format!(
                    "sandbox denied ({}): {}",
                    deny.get_rule(),
                    deny.get_reason()
                )
            })?;
    if output.get_exit_code() != 0 {
        let stderr: String = output.get_stderr().trim().to_string();
        return Err(format!("git show failed: {stderr}"));
    }
    let raw: &str = output.get_stdout().as_str();
    if raw.chars().count() > MAX_GIT_DIFF_CHARS {
        let mut clipped: String = raw.chars().take(MAX_GIT_DIFF_CHARS).collect();
        clipped.push_str(GIT_SHOW_TRUNCATED_NOTE);
        return Ok((clipped, true));
    }
    Ok((raw.to_string(), false))
}

/// WebAssembly stub rejecting sandboxed `git_show` cleanly.
///
/// # Arguments
///
/// - `&SandboxEngine` - Ignored sandbox engine on WebAssembly.
/// - `&Path` - Ignored workspace root on WebAssembly.
/// - `&str` - Ignored revision on WebAssembly.
///
/// # Returns
///
/// - `Result<(String, bool), String>` - Unsupported error on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) fn execute_git_show_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    rev: &str,
) -> Result<(String, bool), String> {
    let _: (&SandboxEngine, &Path, &str) = (sandbox, workspace_root, rev);
    Err(ERR_OMNI_WASM_UNSUPPORTED.to_string())
}

/// Validates and packages a structured clarifying question payload for interactive user confirmation.
///
/// # Arguments
///
/// - `&str` - Question text to present to the user.
/// - `&[Value]` - Candidate option strings.
/// - `bool` - Whether multiple options may be selected simultaneously.
///
/// # Returns
///
/// - `Result<Value, String>` - Structured JSON question payload or validation error.
pub(crate) fn execute_ask_user_question(
    question: &str,
    options: &[Value],
    multi_select: bool,
) -> Result<Value, String> {
    let clean_question: &str = question.trim();
    if clean_question.is_empty() {
        return Err(ERR_ASK_USER_EMPTY_QUESTION.to_string());
    }
    let clean_options: Vec<Value> = options
        .iter()
        .filter_map(|v: &Value| v.as_str())
        .map(str::trim)
        .filter(|s: &&str| !s.is_empty())
        .map(|s: &str| Value::String(s.to_string()))
        .collect();
    if clean_options.len() < 2 {
        return Err(ERR_ASK_USER_EMPTY_OPTIONS.to_string());
    }
    Ok(omni_json_obj(vec![
        (OMNI_KEY_OK, Value::Bool(true)),
        (OMNI_KEY_AWAITING_USER_INPUT, Value::Bool(true)),
        (OMNI_KEY_QUESTION, Value::String(clean_question.to_string())),
        (OMNI_KEY_OPTIONS, Value::Array(clean_options)),
        (OMNI_KEY_MULTI_SELECT, Value::Bool(multi_select)),
    ]))
}

/// Builds deterministic OpenAI-format JSON tool schemas for all 27 omni-agent tools.
///
/// # Returns
///
/// - `Vec<Value>` - Ordered JSON tool definitions ready to append to LLM request payloads.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_omni_tool_schemas() -> Vec<Value> {
    vec![
        build_omni_single_schema(
            TOOL_WEB_SEARCH,
            DESC_TOOL_WEB_SEARCH,
            vec![
                (OMNI_KEY_QUERY, OMNI_JVAL_STRING, PDESC_OMNI_QUERY),
                (
                    OMNI_KEY_MAX_RESULTS,
                    OMNI_JVAL_INTEGER,
                    PDESC_OMNI_MAX_RESULTS,
                ),
                (OMNI_KEY_ENDPOINT, OMNI_JVAL_STRING, PDESC_OMNI_ENDPOINT),
            ],
            &[OMNI_KEY_QUERY],
        ),
        build_omni_single_schema(
            TOOL_WEB_FETCH,
            DESC_TOOL_WEB_FETCH,
            vec![
                (OMNI_KEY_URL, OMNI_JVAL_STRING, PDESC_OMNI_URL),
                (OMNI_KEY_MAX_CHARS, OMNI_JVAL_INTEGER, PDESC_OMNI_MAX_CHARS),
            ],
            &[OMNI_KEY_URL],
        ),
        build_omni_single_schema(TOOL_GIT_STATUS, DESC_TOOL_GIT_STATUS, Vec::new(), &[]),
        build_omni_single_schema(
            TOOL_GIT_DIFF,
            DESC_TOOL_GIT_DIFF,
            vec![
                (OMNI_KEY_PATH, OMNI_JVAL_STRING, PDESC_OMNI_PATH),
                (OMNI_KEY_STAGED, OMNI_JVAL_BOOLEAN, PDESC_OMNI_STAGED),
            ],
            &[],
        ),
        build_omni_single_schema(
            TOOL_GIT_LOG,
            DESC_TOOL_GIT_LOG,
            vec![(OMNI_KEY_LIMIT, OMNI_JVAL_INTEGER, PDESC_OMNI_LIMIT)],
            &[],
        ),
        build_omni_single_schema(
            TOOL_DELETE_FILE,
            DESC_TOOL_DELETE_FILE,
            vec![(OMNI_KEY_PATH, OMNI_JVAL_STRING, PDESC_OMNI_PATH)],
            &[OMNI_KEY_PATH],
        ),
        build_omni_single_schema(
            TOOL_MOVE_FILE,
            DESC_TOOL_MOVE_FILE,
            vec![
                (OMNI_KEY_FROM, OMNI_JVAL_STRING, PDESC_OMNI_FROM),
                (OMNI_KEY_TO, OMNI_JVAL_STRING, PDESC_OMNI_TO),
            ],
            &[OMNI_KEY_FROM, OMNI_KEY_TO],
        ),
        build_omni_single_schema(
            TOOL_INSPECT_IMAGE,
            DESC_TOOL_INSPECT_IMAGE,
            vec![
                (OMNI_KEY_PATH, OMNI_JVAL_STRING, PDESC_OMNI_PATH),
                (
                    OMNI_KEY_INCLUDE_BASE64,
                    OMNI_JVAL_BOOLEAN,
                    PDESC_OMNI_INCLUDE_BASE64,
                ),
            ],
            &[OMNI_KEY_PATH],
        ),
        build_omni_single_schema(
            TOOL_MEMORY_SAVE,
            DESC_TOOL_MEMORY_SAVE,
            vec![
                (OMNI_KEY_KEY, OMNI_JVAL_STRING, PDESC_OMNI_KEY),
                (OMNI_KEY_CONTENT, OMNI_JVAL_STRING, PDESC_OMNI_CONTENT),
                (OMNI_KEY_TAGS, OMNI_JVAL_ARRAY, PDESC_OMNI_TAGS),
            ],
            &[OMNI_KEY_KEY, OMNI_KEY_CONTENT],
        ),
        build_omni_single_schema(
            TOOL_MEMORY_SEARCH,
            DESC_TOOL_MEMORY_SEARCH,
            vec![
                (OMNI_KEY_QUERY, OMNI_JVAL_STRING, PDESC_OMNI_QUERY),
                (OMNI_KEY_LIMIT, OMNI_JVAL_INTEGER, PDESC_OMNI_LIMIT),
            ],
            &[OMNI_KEY_QUERY],
        ),
        build_omni_single_schema(
            TOOL_MEMORY_DELETE,
            DESC_TOOL_MEMORY_DELETE,
            vec![(OMNI_KEY_ID_OR_KEY, OMNI_JVAL_STRING, PDESC_OMNI_ID_OR_KEY)],
            &[OMNI_KEY_ID_OR_KEY],
        ),
        build_omni_single_schema(
            TOOL_CLIPBOARD_READ,
            DESC_TOOL_CLIPBOARD_READ,
            Vec::new(),
            &[],
        ),
        build_omni_single_schema(
            TOOL_CLIPBOARD_WRITE,
            DESC_TOOL_CLIPBOARD_WRITE,
            vec![(OMNI_KEY_TEXT, OMNI_JVAL_STRING, PDESC_OMNI_TEXT)],
            &[OMNI_KEY_TEXT],
        ),
        build_omni_single_schema(
            TOOL_SEND_NOTIFICATION,
            DESC_TOOL_SEND_NOTIFICATION,
            vec![
                (OMNI_KEY_TITLE, OMNI_JVAL_STRING, PDESC_OMNI_TITLE),
                (OMNI_KEY_BODY, OMNI_JVAL_STRING, PDESC_OMNI_BODY),
            ],
            &[OMNI_KEY_TITLE, OMNI_KEY_BODY],
        ),
        build_omni_single_schema(
            TOOL_GLOB_FILES,
            DESC_TOOL_GLOB_FILES,
            vec![
                (OMNI_KEY_PATTERN, OMNI_JVAL_STRING, PDESC_OMNI_GLOB_PATTERN),
                (OMNI_KEY_PATH, OMNI_JVAL_STRING, PDESC_OMNI_PATH),
                (
                    OMNI_KEY_MAX_RESULTS,
                    OMNI_JVAL_INTEGER,
                    PDESC_OMNI_MAX_RESULTS,
                ),
            ],
            &[OMNI_KEY_PATTERN],
        ),
        build_omni_single_schema(
            TOOL_HTTP_REQUEST_CALL,
            DESC_TOOL_HTTP_REQUEST_CALL,
            vec![
                (OMNI_KEY_METHOD, OMNI_JVAL_STRING, PDESC_OMNI_HTTP_METHOD),
                (OMNI_KEY_URL, OMNI_JVAL_STRING, PDESC_OMNI_URL),
                (OMNI_KEY_HEADERS, OMNI_JVAL_OBJECT, PDESC_OMNI_HTTP_HEADERS),
                (OMNI_KEY_BODY, OMNI_JVAL_OBJECT, PDESC_OMNI_HTTP_BODY),
            ],
            &[OMNI_KEY_METHOD, OMNI_KEY_URL],
        ),
        build_omni_single_schema(
            TOOL_SPEAK_TEXT,
            DESC_TOOL_SPEAK_TEXT,
            vec![
                (OMNI_KEY_TEXT, OMNI_JVAL_STRING, PDESC_OMNI_SPEAK_TEXT),
                (OMNI_KEY_RATE, OMNI_JVAL_NUMBER, PDESC_OMNI_SPEAK_RATE),
            ],
            &[OMNI_KEY_TEXT],
        ),
        build_omni_schema_with_props(
            TOOL_MULTI_EDIT_FILE,
            DESC_TOOL_MULTI_EDIT_FILE,
            vec![
                (
                    OMNI_KEY_PATH,
                    omni_json_obj(vec![
                        (OMNI_JKEY_TYPE, Value::String(OMNI_JVAL_STRING.to_string())),
                        (
                            OMNI_JKEY_DESCRIPTION,
                            Value::String(PDESC_OMNI_PATH.to_string()),
                        ),
                    ]),
                ),
                (
                    OMNI_KEY_EDITS,
                    build_omni_object_array_prop(
                        PDESC_OMNI_EDITS,
                        vec![
                            (OMNI_KEY_OLD_TEXT, OMNI_JVAL_STRING, PDESC_OMNI_OLD_TEXT),
                            (OMNI_KEY_NEW_TEXT, OMNI_JVAL_STRING, PDESC_OMNI_NEW_TEXT),
                            (
                                OMNI_KEY_REPLACE_ALL,
                                OMNI_JVAL_BOOLEAN,
                                PDESC_OMNI_REPLACE_ALL,
                            ),
                        ],
                        &[OMNI_KEY_OLD_TEXT, OMNI_KEY_NEW_TEXT],
                    ),
                ),
            ],
            &[OMNI_KEY_PATH, OMNI_KEY_EDITS],
        ),
        build_omni_single_schema(
            TOOL_APPLY_PATCH,
            DESC_TOOL_APPLY_PATCH,
            vec![(OMNI_KEY_PATCH, OMNI_JVAL_STRING, PDESC_OMNI_PATCH)],
            &[OMNI_KEY_PATCH],
        ),
        build_omni_schema_with_props(
            TOOL_BATCH_READ_FILES,
            DESC_TOOL_BATCH_READ_FILES,
            vec![(
                OMNI_KEY_FILES,
                build_omni_object_array_prop(
                    PDESC_OMNI_BATCH_FILES,
                    vec![
                        (OMNI_KEY_PATH, OMNI_JVAL_STRING, PDESC_OMNI_PATH),
                        (
                            OMNI_KEY_START_LINE,
                            OMNI_JVAL_INTEGER,
                            PDESC_OMNI_START_LINE,
                        ),
                        (OMNI_KEY_END_LINE, OMNI_JVAL_INTEGER, PDESC_OMNI_END_LINE),
                    ],
                    &[OMNI_KEY_PATH],
                ),
            )],
            &[OMNI_KEY_FILES],
        ),
        build_omni_single_schema(
            TOOL_FILE_OUTLINE,
            DESC_TOOL_FILE_OUTLINE,
            vec![
                (OMNI_KEY_PATH, OMNI_JVAL_STRING, PDESC_OMNI_PATH),
                (OMNI_KEY_MAX_ITEMS, OMNI_JVAL_INTEGER, PDESC_OMNI_MAX_ITEMS),
            ],
            &[OMNI_KEY_PATH],
        ),
        build_omni_single_schema(
            TOOL_FILE_STAT,
            DESC_TOOL_FILE_STAT,
            vec![(OMNI_KEY_PATH, OMNI_JVAL_STRING, PDESC_OMNI_PATH)],
            &[OMNI_KEY_PATH],
        ),
        build_omni_single_schema(
            TOOL_CREATE_DIRECTORY,
            DESC_TOOL_CREATE_DIRECTORY,
            vec![(OMNI_KEY_PATH, OMNI_JVAL_STRING, PDESC_OMNI_DIR_PATH)],
            &[OMNI_KEY_PATH],
        ),
        build_omni_single_schema(
            TOOL_COPY_FILE,
            DESC_TOOL_COPY_FILE,
            vec![
                (OMNI_KEY_FROM, OMNI_JVAL_STRING, PDESC_OMNI_FROM),
                (OMNI_KEY_TO, OMNI_JVAL_STRING, PDESC_OMNI_TO),
                (OMNI_KEY_OVERWRITE, OMNI_JVAL_BOOLEAN, PDESC_OMNI_OVERWRITE),
            ],
            &[OMNI_KEY_FROM, OMNI_KEY_TO],
        ),
        build_omni_single_schema(TOOL_GIT_BRANCH, DESC_TOOL_GIT_BRANCH, Vec::new(), &[]),
        build_omni_single_schema(
            TOOL_GIT_SHOW,
            DESC_TOOL_GIT_SHOW,
            vec![(OMNI_KEY_REV, OMNI_JVAL_STRING, PDESC_OMNI_GIT_REV)],
            &[],
        ),
        build_omni_single_schema(
            TOOL_ASK_USER_QUESTION,
            DESC_TOOL_ASK_USER_QUESTION,
            vec![
                (OMNI_KEY_QUESTION, OMNI_JVAL_STRING, PDESC_OMNI_QUESTION),
                (OMNI_KEY_OPTIONS, OMNI_JVAL_ARRAY, PDESC_OMNI_OPTIONS),
                (
                    OMNI_KEY_MULTI_SELECT,
                    OMNI_JVAL_BOOLEAN,
                    PDESC_OMNI_MULTI_SELECT,
                ),
            ],
            &[OMNI_KEY_QUESTION, OMNI_KEY_OPTIONS],
        ),
    ]
}

/// Serializes a structured read-only permission denial JSON payload for mutating omni tools.
///
/// # Returns
///
/// - `String` - Compact JSON string `{"ok":false,"code":"permission_denied","error":"..."}`.
#[must_use]
fn omni_read_only_denied_json() -> String {
    let payload: Value = omni_json_obj(vec![
        (OMNI_KEY_OK, Value::Bool(false)),
        (
            OMNI_KEY_CODE,
            Value::String(OMNI_ERR_CODE_DENIED.to_string()),
        ),
        (
            OMNI_KEY_ERROR,
            Value::String(ERR_OMNI_READ_ONLY_DENIED.to_string()),
        ),
    ]);
    to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string())
}

/// Serializes a JSON error payload for an omni-tool failure.
///
/// # Arguments
///
/// - `&str` - Human-readable error message.
///
/// # Returns
///
/// - `String` - Compact JSON string `{"ok":false,"error":"..."}`.
#[must_use]
fn omni_error_json(message: &str) -> String {
    let payload: Value = omni_json_obj(vec![
        (OMNI_KEY_OK, Value::Bool(false)),
        (OMNI_KEY_ERROR, Value::String(message.to_string())),
    ]);
    to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string())
}

/// Validates outbound HTTP omni tool egress against the active [`SandboxNetworkPolicy`].
///
/// # Arguments
///
/// - `&SandboxEngine` - Active sandbox engine providing the effective network policy.
/// - `&str` - Invoked outbound HTTP omni tool name (`web_search`, `web_fetch`, or `http_request_call`).
/// - `&str` - Target HTTP or HTTPS URL whose host must satisfy the active network policy.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` when egress is permitted, or an actionable denial diagnostic.
#[cfg(test)]
pub(crate) fn check_omni_network_egress(
    sandbox: &SandboxEngine,
    tool_name: &str,
    target_url: &str,
) -> Result<(), String> {
    let network: SandboxNetworkPolicy = sandbox.policy().effective_network();
    match &network {
        SandboxNetworkPolicy::AllowAll => Ok(()),
        SandboxNetworkPolicy::DenyAll => {
            Err(format!("{tool_name} blocked: {ERR_OMNI_NETWORK_DENIED}"))
        }
        SandboxNetworkPolicy::LoopbackOnly | SandboxNetworkPolicy::AllowHosts(_) => {
            let trimmed: &str = target_url.trim();
            let Some(host) = extract_url_host(trimmed) else {
                return Err(format!(
                    "{tool_name} blocked: {ERR_OMNI_NETWORK_HOST_MISSING}"
                ));
            };
            if network.allows_host(&host) {
                Ok(())
            } else {
                Err(format!(
                    "{tool_name} blocked: egress host `{host}` is denied by sandbox network policy ({})",
                    network.as_label()
                ))
            }
        }
    }
}

/// Formats a pending approval JSON payload and constructs the matching [`LlmPendingApproval`] descriptor for an omni tool.
///
/// # Arguments
///
/// - `&str` - Canonical omni tool name.
/// - `String` - Engine-issued pending approval identifier (`apr-...`).
/// - `String` - Target path, URL, or operation summary.
/// - `String` - Human-readable rationale describing the policy or sandbox boundary.
///
/// # Returns
///
/// - `(String, bool, Option<LlmPendingApproval>)` - Serialized JSON response, `false` mutation flag, and populated pending approval.
#[must_use]
fn build_omni_approval_outcome(
    tool_name: &str,
    approval_id: String,
    target: String,
    reason: String,
) -> (String, bool, Option<LlmPendingApproval>) {
    let payload: Value = omni_json_obj(vec![
        (OMNI_KEY_OK, Value::Bool(false)),
        (
            OMNI_KEY_STATUS,
            Value::String(JVAL_REQUIRE_APPROVAL.to_string()),
        ),
        (JKEY_APPROVAL_ID, Value::String(approval_id.clone())),
        (OMNI_KEY_ERROR, Value::String(reason.clone())),
    ]);
    let json_text: String = to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string());
    let mut pending: LlmPendingApproval = LlmPendingApproval::new(approval_id, target, reason);
    pending.set_tool_name(tool_name.to_string());
    (json_text, false, Some(pending))
}

/// Evaluates whether an omni tool error represents an escalatable sandbox boundary denial and queues a deferred approval when not in `PlanReadOnly`.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine.
/// - `(&str, &str, &str)` - Tuple `(tool_name, target, origin_device)`.
/// - `&Value` - Original JSON arguments object.
/// - `OperationCategory` - Functional operation category.
/// - `(bool, bool)` - Flags `(is_read_only, bypass_sandbox)`.
/// - `&str` - Diagnostic error returned by the sandboxed omni helper.
///
/// # Returns
///
/// - `(String, bool, Option<LlmPendingApproval>)` - Escalated approval outcome or plain error JSON.
#[must_use]
fn maybe_escalate_omni_sandbox_error(
    engine: &AgentRuntimeEngine,
    meta: (&str, &str, &str),
    args: &Value,
    category: OperationCategory,
    flags: (bool, bool),
    err: &str,
) -> (String, bool, Option<LlmPendingApproval>) {
    let (tool_name, target, origin_device): (&str, &str, &str) = meta;
    let (is_read_only, bypass_sandbox): (bool, bool) = flags;
    if !is_read_only
        && !bypass_sandbox
        && let Some(rule) = extract_sandbox_denied_rule(err)
        && is_escalatable_sandbox_rule(rule)
    {
        let args_json: String = to_string(args).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string());
        let reason: String =
            format!("Sandbox boundary ({rule}): {tool_name} on `{target}` ({err})");
        let apr_id: String = engine.queue_deferred_approval(
            category,
            target,
            reason.clone(),
            origin_device,
            DeferredOperation::OmniTool {
                tool_name: tool_name.to_string(),
                args_json,
                bypass_sandbox: true,
            },
        );
        return build_omni_approval_outcome(tool_name, apr_id, target.to_string(), reason);
    }
    (omni_error_json(err), false, None)
}

/// Evaluates outbound HTTP omni tool network egress and returns `(sandbox_rule, error_message)` when blocked.
///
/// # Arguments
///
/// - `&SandboxEngine` - Active sandbox engine providing the effective network policy.
/// - `&str` - Invoked outbound HTTP omni tool name.
/// - `&str` - Target HTTP or HTTPS URL.
///
/// # Returns
///
/// - `Result<(), (&'static str, String)>` - `Ok(())` when allowed or `(rule_code, message)` when blocked.
fn check_omni_network_egress_with_rule(
    sandbox: &SandboxEngine,
    tool_name: &str,
    target_url: &str,
) -> Result<(), (&'static str, String)> {
    let network: SandboxNetworkPolicy = sandbox.policy().effective_network();
    match &network {
        SandboxNetworkPolicy::AllowAll => Ok(()),
        SandboxNetworkPolicy::DenyAll => Err((
            SB_RULE_NETWORK_DENIED,
            format!("{tool_name} blocked: {ERR_OMNI_NETWORK_DENIED}"),
        )),
        SandboxNetworkPolicy::LoopbackOnly | SandboxNetworkPolicy::AllowHosts(_) => {
            let trimmed: &str = target_url.trim();
            let Some(host) = extract_url_host(trimmed) else {
                return Err((
                    SB_RULE_INVALID_PATH,
                    format!("{tool_name} blocked: {ERR_OMNI_NETWORK_HOST_MISSING}"),
                ));
            };
            if network.allows_host(&host) {
                Ok(())
            } else {
                Err((
                    SB_RULE_HOST_NOT_ALLOWED,
                    format!(
                        "{tool_name} blocked: egress host `{host}` is denied by sandbox network policy ({})",
                        network.as_label()
                    ),
                ))
            }
        }
    }
}

/// Evaluates `PermissionPolicy` for a mutating omni file tool (`delete_file`, `move_file`, `copy_file`, `create_directory`, `multi_edit_file`, `apply_patch`), queueing a deferred approval in `AskAlways` and detecting whether approved execution needs one-shot sandbox bypass.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine.
/// - `&SandboxEngine` - Active sandbox engine.
/// - `&Path` - Active workspace root.
/// - `(&str, &str, &str)` - Tuple `(tool_name, target, origin_device)`.
/// - `&Value` - Parsed JSON arguments object.
/// - `&[(&str, SandboxAccessKind)]` - Candidate target paths to pre-check for sandbox boundary crossings.
/// - `bool` - When `true`, skips permission evaluation because the user already approved execution.
///
/// # Returns
///
/// - `Option<(String, bool, Option<LlmPendingApproval>)>` - `Some(...)` when blocked or paused for approval, or `None` to proceed with execution.
#[must_use]
fn gate_mutating_omni_tool(
    engine: &AgentRuntimeEngine,
    sandbox: &SandboxEngine,
    ws_root: &Path,
    meta: (&str, &str, &str),
    args: &Value,
    probe_paths: &[(&str, SandboxAccessKind)],
    skip_permission_prompt: bool,
) -> Option<(String, bool, Option<LlmPendingApproval>)> {
    if skip_permission_prompt {
        return None;
    }
    let (tool_name, target, origin_device): (&str, &str, &str) = meta;
    let (verdict, approval_id): (PermissionVerdict, Option<String>) =
        engine.evaluate_permission_for_tool(OperationCategory::EditFile, target, origin_device);
    match verdict {
        PermissionVerdict::Allow => None,
        PermissionVerdict::Deny => Some((omni_read_only_denied_json(), false, None)),
        PermissionVerdict::RequireApproval => {
            let apr_id: String = approval_id?;
            let mut crosses_sandbox: bool = false;
            let mut reason: String =
                format!("Tool `{tool_name}` on `{target}` requires permission approval.");
            for (raw_p, access) in probe_paths {
                if let Err(err) = resolve_mutable_omni_path(sandbox, ws_root, raw_p, *access, false)
                    && let Some(rule) = extract_sandbox_denied_rule(&err)
                    && is_escalatable_sandbox_rule(rule)
                {
                    crosses_sandbox = true;
                    reason =
                        format!("Sandbox boundary ({rule}): {tool_name} on `{target}` ({err})");
                    break;
                }
            }
            let args_json: String =
                to_string(args).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string());
            engine.attach_deferred_operation(
                &apr_id,
                Some(reason.clone()),
                DeferredOperation::OmniTool {
                    tool_name: tool_name.to_string(),
                    args_json,
                    bypass_sandbox: crosses_sandbox,
                },
            );
            Some(build_omni_approval_outcome(
                tool_name,
                apr_id,
                target.to_string(),
                reason,
            ))
        }
    }
}

/// Executes an omni tool with explicit permission-prompt and one-shot sandbox-bypass controls.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine supplying workspace root, sandbox, and permission posture.
/// - `&OmniMemoryStore` - Persistent cross-session memory store.
/// - `&str` - Invoked LLM tool name.
/// - `&Value` - Parsed JSON arguments object.
/// - `bool` - When `true`, skips `PermissionPolicy` prompting (already approved by the user).
/// - `bool` - When `true`, executes with one-shot `SandboxPolicy::disabled_with_override`.
///
/// # Returns
///
/// - `Option<(String, bool, Option<LlmPendingApproval>)>` - `Some((json_output, workspace_mutated, pending_approval))` when handled, or `None`.
#[must_use]
pub(crate) fn execute_omni_tool_internal(
    engine: &AgentRuntimeEngine,
    memory_store: &OmniMemoryStore,
    tool_name: &str,
    args: &Value,
    skip_permission_prompt: bool,
    bypass_sandbox: bool,
) -> Option<(String, bool, Option<LlmPendingApproval>)> {
    if !is_omni_tool_name(tool_name) {
        return None;
    }
    let ws_root: PathBuf = engine.workspace_root();
    let sandbox: SandboxEngine = if bypass_sandbox {
        SandboxEngine::new(SandboxPolicy::disabled_with_override(ws_root.clone()))
    } else {
        engine.sandbox_engine()
    };
    let dev_info: PeerDeviceInfo = engine.device_info();
    let perm_mode: PermissionMode = dev_info.get_permission_mode();
    let origin_device: String = dev_info.get_device_id().clone();
    let is_read_only: bool = perm_mode == PermissionMode::PlanReadOnly;
    let outcome: (String, bool, Option<LlmPendingApproval>) = match tool_name {
        TOOL_WEB_SEARCH => {
            let query: &str = args
                .get(OMNI_KEY_QUERY)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            let max_results: usize = args
                .get(OMNI_KEY_MAX_RESULTS)
                .and_then(|v: &Value| v.as_u64())
                .map(|n: u64| n as usize)
                .unwrap_or(DEFAULT_WEB_SEARCH_MAX_RESULTS);
            let endpoint: Option<&str> =
                args.get(OMNI_KEY_ENDPOINT).and_then(|v: &Value| v.as_str());
            let target_url: &str = endpoint
                .map(str::trim)
                .filter(|s: &&str| !s.is_empty())
                .unwrap_or(DEFAULT_WEB_SEARCH_ENDPOINT);
            match check_omni_network_egress_with_rule(&sandbox, TOOL_WEB_SEARCH, target_url) {
                Err((rule, err)) => {
                    if !is_read_only && !bypass_sandbox && is_escalatable_sandbox_rule(rule) {
                        let args_json: String =
                            to_string(args).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string());
                        let reason: String = format!("Sandbox boundary ({rule}): {err}");
                        let apr_id: String = engine.queue_deferred_approval(
                            OperationCategory::NetworkPeer,
                            target_url,
                            reason.clone(),
                            &origin_device,
                            DeferredOperation::OmniTool {
                                tool_name: tool_name.to_string(),
                                args_json,
                                bypass_sandbox: true,
                            },
                        );
                        build_omni_approval_outcome(
                            tool_name,
                            apr_id,
                            target_url.to_string(),
                            reason,
                        )
                    } else {
                        (omni_error_json(&err), false, None)
                    }
                }
                Ok(()) => match execute_web_search(query, max_results, endpoint) {
                    Ok(hits) => {
                        let payload: Value = omni_json_obj(vec![
                            (OMNI_KEY_OK, Value::Bool(true)),
                            (
                                OMNI_KEY_RESULTS,
                                to_value(&hits).unwrap_or(Value::Array(Vec::new())),
                            ),
                        ]);
                        (
                            to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                            false,
                            None,
                        )
                    }
                    Err(err) => (omni_error_json(&err), false, None),
                },
            }
        }
        TOOL_WEB_FETCH => {
            let url: &str = args
                .get(OMNI_KEY_URL)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            let max_chars: usize = args
                .get(OMNI_KEY_MAX_CHARS)
                .and_then(|v: &Value| v.as_u64())
                .map(|n: u64| n as usize)
                .unwrap_or(DEFAULT_WEB_FETCH_MAX_CHARS);
            match check_omni_network_egress_with_rule(&sandbox, TOOL_WEB_FETCH, url) {
                Err((rule, err)) => {
                    if !is_read_only && !bypass_sandbox && is_escalatable_sandbox_rule(rule) {
                        let args_json: String =
                            to_string(args).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string());
                        let reason: String = format!("Sandbox boundary ({rule}): {err}");
                        let apr_id: String = engine.queue_deferred_approval(
                            OperationCategory::NetworkPeer,
                            url,
                            reason.clone(),
                            &origin_device,
                            DeferredOperation::OmniTool {
                                tool_name: tool_name.to_string(),
                                args_json,
                                bypass_sandbox: true,
                            },
                        );
                        build_omni_approval_outcome(tool_name, apr_id, url.to_string(), reason)
                    } else {
                        (omni_error_json(&err), false, None)
                    }
                }
                Ok(()) => match execute_web_fetch(url, max_chars) {
                    Ok(res) => (
                        to_string(&res).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                        false,
                        None,
                    ),
                    Err(err) => (omni_error_json(&err), false, None),
                },
            }
        }
        TOOL_GIT_STATUS => match execute_git_status_with_sandbox(&sandbox, &ws_root) {
            Ok(snap) => (
                to_string(&snap).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                false,
                None,
            ),
            Err(err) => maybe_escalate_omni_sandbox_error(
                engine,
                (tool_name, TOOL_GIT_STATUS, &origin_device),
                args,
                OperationCategory::GitRead,
                (is_read_only, bypass_sandbox),
                &err,
            ),
        },
        TOOL_GIT_DIFF => {
            let path: Option<&str> = args.get(OMNI_KEY_PATH).and_then(|v: &Value| v.as_str());
            let staged: bool = args
                .get(OMNI_KEY_STAGED)
                .and_then(|v: &Value| v.as_bool())
                .unwrap_or(false);
            match execute_git_diff_with_sandbox(&sandbox, &ws_root, path, staged) {
                Ok(diff) => {
                    let payload: Value = omni_json_obj(vec![
                        (OMNI_KEY_OK, Value::Bool(true)),
                        (OMNI_KEY_DIFF, Value::String(diff)),
                    ]);
                    (
                        to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                        false,
                        None,
                    )
                }
                Err(err) => maybe_escalate_omni_sandbox_error(
                    engine,
                    (tool_name, path.unwrap_or(TOOL_GIT_DIFF), &origin_device),
                    args,
                    OperationCategory::GitRead,
                    (is_read_only, bypass_sandbox),
                    &err,
                ),
            }
        }
        TOOL_GIT_LOG => {
            let limit: usize = args
                .get(OMNI_KEY_LIMIT)
                .and_then(|v: &Value| v.as_u64())
                .map(|n: u64| n as usize)
                .unwrap_or(DEFAULT_GIT_LOG_LIMIT);
            match execute_git_log_with_sandbox(&sandbox, &ws_root, limit) {
                Ok(commits) => {
                    let payload: Value = omni_json_obj(vec![
                        (OMNI_KEY_OK, Value::Bool(true)),
                        (
                            OMNI_KEY_COMMITS,
                            to_value(&commits).unwrap_or(Value::Array(Vec::new())),
                        ),
                    ]);
                    (
                        to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                        false,
                        None,
                    )
                }
                Err(err) => maybe_escalate_omni_sandbox_error(
                    engine,
                    (tool_name, TOOL_GIT_LOG, &origin_device),
                    args,
                    OperationCategory::GitRead,
                    (is_read_only, bypass_sandbox),
                    &err,
                ),
            }
        }
        TOOL_DELETE_FILE => {
            if is_read_only {
                let payload: Value = omni_json_obj(vec![
                    (OMNI_KEY_OK, Value::Bool(false)),
                    (
                        OMNI_KEY_CODE,
                        Value::String(OMNI_ERR_CODE_DENIED.to_string()),
                    ),
                    (
                        OMNI_KEY_ERROR,
                        Value::String(ERR_OMNI_READ_ONLY_DENIED.to_string()),
                    ),
                ]);
                (
                    to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                    false,
                    None,
                )
            } else {
                let path: &str = args
                    .get(OMNI_KEY_PATH)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("");
                if let Some(gated) = gate_mutating_omni_tool(
                    engine,
                    &sandbox,
                    &ws_root,
                    (tool_name, path, &origin_device),
                    args,
                    &[(path, SandboxAccessKind::Write)],
                    skip_permission_prompt,
                ) {
                    gated
                } else {
                    match execute_delete_file_with_sandbox(&sandbox, &ws_root, path) {
                        Ok(deleted) => {
                            let payload: Value = omni_json_obj(vec![
                                (OMNI_KEY_OK, Value::Bool(true)),
                                (OMNI_KEY_DELETED, Value::String(deleted)),
                            ]);
                            (
                                to_string(&payload)
                                    .unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                                true,
                                None,
                            )
                        }
                        Err(err) => maybe_escalate_omni_sandbox_error(
                            engine,
                            (tool_name, path, &origin_device),
                            args,
                            OperationCategory::EditFile,
                            (is_read_only, bypass_sandbox),
                            &err,
                        ),
                    }
                }
            }
        }
        TOOL_MOVE_FILE => {
            if is_read_only {
                let payload: Value = omni_json_obj(vec![
                    (OMNI_KEY_OK, Value::Bool(false)),
                    (
                        OMNI_KEY_CODE,
                        Value::String(OMNI_ERR_CODE_DENIED.to_string()),
                    ),
                    (
                        OMNI_KEY_ERROR,
                        Value::String(ERR_OMNI_READ_ONLY_DENIED.to_string()),
                    ),
                ]);
                (
                    to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                    false,
                    None,
                )
            } else {
                let from: &str = args
                    .get(OMNI_KEY_FROM)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("");
                let to: &str = args
                    .get(OMNI_KEY_TO)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("");
                let target_desc: String = format!("{from} -> {to}");
                if let Some(gated) = gate_mutating_omni_tool(
                    engine,
                    &sandbox,
                    &ws_root,
                    (tool_name, &target_desc, &origin_device),
                    args,
                    &[
                        (from, SandboxAccessKind::Write),
                        (to, SandboxAccessKind::Write),
                    ],
                    skip_permission_prompt,
                ) {
                    gated
                } else {
                    match execute_move_file_with_sandbox(&sandbox, &ws_root, from, to) {
                        Ok(moved) => {
                            let payload: Value = omni_json_obj(vec![
                                (OMNI_KEY_OK, Value::Bool(true)),
                                (OMNI_KEY_MOVED, Value::String(moved)),
                            ]);
                            (
                                to_string(&payload)
                                    .unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                                true,
                                None,
                            )
                        }
                        Err(err) => maybe_escalate_omni_sandbox_error(
                            engine,
                            (tool_name, &target_desc, &origin_device),
                            args,
                            OperationCategory::EditFile,
                            (is_read_only, bypass_sandbox),
                            &err,
                        ),
                    }
                }
            }
        }
        TOOL_INSPECT_IMAGE => {
            let path: &str = args
                .get(OMNI_KEY_PATH)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            let include_base64: bool = args
                .get(OMNI_KEY_INCLUDE_BASE64)
                .and_then(|v: &Value| v.as_bool())
                .unwrap_or(false);
            match resolve_sandboxed_path(&sandbox, &ws_root, path, SandboxAccessKind::Read, false) {
                Ok(img_path) => {
                    match execute_inspect_image_resolved(&img_path, path, include_base64) {
                        Ok(info) => (
                            to_string(&info).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                            false,
                            None,
                        ),
                        Err(err) => (omni_error_json(&err), false, None),
                    }
                }
                Err(err) => maybe_escalate_omni_sandbox_error(
                    engine,
                    (tool_name, path, &origin_device),
                    args,
                    OperationCategory::ReadWorkspace,
                    (is_read_only, bypass_sandbox),
                    &err,
                ),
            }
        }
        TOOL_MEMORY_SAVE => {
            let key: &str = args
                .get(OMNI_KEY_KEY)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            let content: &str = args
                .get(OMNI_KEY_CONTENT)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            let tags: Vec<String> = args
                .get(OMNI_KEY_TAGS)
                .and_then(|v: &Value| v.as_array())
                .map(|arr: &Vec<Value>| {
                    arr.iter()
                        .filter_map(|v: &Value| v.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            match memory_store.save_memory(key, content, tags) {
                Ok(entry) => {
                    let payload: Value = omni_json_obj(vec![
                        (OMNI_KEY_OK, Value::Bool(true)),
                        (OMNI_KEY_ENTRY, to_value(&entry).unwrap_or(Value::Null)),
                    ]);
                    (
                        to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                        false,
                        None,
                    )
                }
                Err(err) => (omni_error_json(&err), false, None),
            }
        }
        TOOL_MEMORY_SEARCH => {
            let query: &str = args
                .get(OMNI_KEY_QUERY)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            let limit: usize = args
                .get(OMNI_KEY_LIMIT)
                .and_then(|v: &Value| v.as_u64())
                .map(|n: u64| n as usize)
                .unwrap_or(DEFAULT_MEMORY_SEARCH_LIMIT);
            let hits: Vec<OmniMemorySearchHit> = memory_store.search_memories(query, limit);
            let payload: Value = omni_json_obj(vec![
                (OMNI_KEY_OK, Value::Bool(true)),
                (
                    OMNI_KEY_HITS,
                    to_value(&hits).unwrap_or(Value::Array(Vec::new())),
                ),
            ]);
            (
                to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                false,
                None,
            )
        }
        TOOL_MEMORY_DELETE => {
            let target: &str = args
                .get(OMNI_KEY_ID_OR_KEY)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            match memory_store.delete_memory(target) {
                Ok(deleted) => {
                    let payload: Value = omni_json_obj(vec![
                        (OMNI_KEY_OK, Value::Bool(true)),
                        (OMNI_KEY_DELETED, Value::Bool(deleted)),
                    ]);
                    (
                        to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                        false,
                        None,
                    )
                }
                Err(err) => (omni_error_json(&err), false, None),
            }
        }
        TOOL_CLIPBOARD_READ => match clipboard_read() {
            Ok(text) => {
                let payload: Value = omni_json_obj(vec![
                    (OMNI_KEY_OK, Value::Bool(true)),
                    (OMNI_KEY_TEXT, Value::String(text)),
                ]);
                (
                    to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                    false,
                    None,
                )
            }
            Err(err) => (omni_error_json(&err), false, None),
        },
        TOOL_CLIPBOARD_WRITE => {
            let text: &str = args
                .get(OMNI_KEY_TEXT)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            match clipboard_write(text) {
                Ok(()) => {
                    let payload: Value = omni_json_obj(vec![(OMNI_KEY_OK, Value::Bool(true))]);
                    (
                        to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                        false,
                        None,
                    )
                }
                Err(err) => (omni_error_json(&err), false, None),
            }
        }
        TOOL_SEND_NOTIFICATION => {
            let title: &str = args
                .get(OMNI_KEY_TITLE)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            let body: &str = args
                .get(OMNI_KEY_BODY)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            let dispatched: Result<bool, String> = if let Some(handler) = OMNI_NOTIFICATION_HANDLER
                .get()
                .and_then(|lock: &RwLock<Option<OmniNotificationHandler>>| {
                    try_safe_rwlock_read(lock)
                })
                .and_then(
                    |guard: RwLockReadGuard<'_, Option<OmniNotificationHandler>>| guard.clone(),
                )
                && handler(title, body)
            {
                Ok(true)
            } else {
                send_desktop_notification(title, body)
            };
            match dispatched {
                Ok(sent) => {
                    let payload: Value = omni_json_obj(vec![
                        (OMNI_KEY_OK, Value::Bool(true)),
                        (OMNI_KEY_SENT, Value::Bool(sent)),
                    ]);
                    (
                        to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                        false,
                        None,
                    )
                }
                Err(err) => (omni_error_json(&err), false, None),
            }
        }
        TOOL_GLOB_FILES => {
            let pattern: &str = args
                .get(OMNI_KEY_PATTERN)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            let subdir: Option<&str> = args.get(OMNI_KEY_PATH).and_then(|v: &Value| v.as_str());
            let max_results: usize = args
                .get(OMNI_KEY_MAX_RESULTS)
                .and_then(|v: &Value| v.as_u64())
                .map(|n: u64| n as usize)
                .unwrap_or(DEFAULT_GLOB_MAX_RESULTS);
            let effective_glob_root: Result<(PathBuf, Option<&str>), String> =
                match subdir.map(str::trim).filter(|s: &&str| !s.is_empty()) {
                    Some(sub) => {
                        match resolve_sandboxed_path(
                            &sandbox,
                            &ws_root,
                            sub,
                            SandboxAccessKind::Read,
                            false,
                        ) {
                            Ok(resolved_sub) => Ok((resolved_sub, None)),
                            Err(err) => Err(err),
                        }
                    }
                    None => Ok((ws_root.clone(), None)),
                };
            match effective_glob_root {
                Err(err) => maybe_escalate_omni_sandbox_error(
                    engine,
                    (tool_name, subdir.unwrap_or(pattern), &origin_device),
                    args,
                    OperationCategory::ListDirectory,
                    (is_read_only, bypass_sandbox),
                    &err,
                ),
                Ok((scan_base, opt_sub)) => {
                    match execute_glob_files_detailed(&scan_base, pattern, opt_sub, max_results) {
                        Ok((files, scan_truncated, scope_warning)) => {
                            let count: usize = files.len();
                            let truncated: bool =
                                scan_truncated || count >= max_results.clamp(1, MAX_GLOB_RESULTS);
                            let arr: Vec<Value> = files.into_iter().map(Value::String).collect();
                            let mut fields: Vec<(&str, Value)> = vec![
                                (OMNI_KEY_OK, Value::Bool(true)),
                                (OMNI_KEY_COUNT, Value::from(count as u64)),
                                (OMNI_KEY_TRUNCATED, Value::Bool(truncated)),
                                (OMNI_KEY_FILES, Value::Array(arr)),
                            ];
                            if let Some(warning) = scope_warning {
                                fields.push((OMNI_KEY_SCOPE_WARNING, Value::String(warning)));
                            }
                            let payload: Value = omni_json_obj(fields);
                            (
                                to_string(&payload)
                                    .unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                                false,
                                None,
                            )
                        }
                        Err(err) => (omni_error_json(&err), false, None),
                    }
                }
            }
        }
        TOOL_HTTP_REQUEST_CALL => {
            let method: &str = args
                .get(OMNI_KEY_METHOD)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or(OMNI_HTTP_METHOD_GET);
            let url: &str = args
                .get(OMNI_KEY_URL)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            let mut hdrs: BTreeMap<String, String> = BTreeMap::new();
            if let Some(obj) = args
                .get(OMNI_KEY_HEADERS)
                .and_then(|v: &Value| v.as_object())
            {
                for (k, v) in obj.iter() {
                    if let Some(vs) = v.as_str() {
                        let _: Option<String> = hdrs.insert(k.clone(), vs.to_string());
                    }
                }
            }
            let body: Option<&Value> = args.get(OMNI_KEY_BODY);
            match check_omni_network_egress_with_rule(&sandbox, TOOL_HTTP_REQUEST_CALL, url) {
                Err((rule, err)) => {
                    if !is_read_only && !bypass_sandbox && is_escalatable_sandbox_rule(rule) {
                        let args_json: String =
                            to_string(args).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string());
                        let reason: String = format!("Sandbox boundary ({rule}): {err}");
                        let apr_id: String = engine.queue_deferred_approval(
                            OperationCategory::NetworkPeer,
                            url,
                            reason.clone(),
                            &origin_device,
                            DeferredOperation::OmniTool {
                                tool_name: tool_name.to_string(),
                                args_json,
                                bypass_sandbox: true,
                            },
                        );
                        build_omni_approval_outcome(tool_name, apr_id, url.to_string(), reason)
                    } else {
                        (omni_error_json(&err), false, None)
                    }
                }
                Ok(()) => match execute_http_request_call(method, url, &hdrs, body, perm_mode) {
                    Ok(payload) => (
                        to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                        false,
                        None,
                    ),
                    Err(err) => (omni_error_json(&err), false, None),
                },
            }
        }
        TOOL_SPEAK_TEXT => {
            let text: &str = args
                .get(OMNI_KEY_TEXT)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            let rate: Option<f32> = args
                .get(OMNI_KEY_RATE)
                .and_then(|v: &Value| v.as_f64())
                .map(|n: f64| n as f32);
            match execute_speak_text(engine, text, rate) {
                Ok(payload) => (
                    to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                    false,
                    None,
                ),
                Err(err) => (omni_error_json(&err), false, None),
            }
        }
        TOOL_MULTI_EDIT_FILE => {
            if is_read_only {
                (omni_read_only_denied_json(), false, None)
            } else {
                let path: &str = args
                    .get(OMNI_KEY_PATH)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("");
                let edits: &[Value] = args
                    .get(OMNI_KEY_EDITS)
                    .and_then(|v: &Value| v.as_array())
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                if let Some(gated) = gate_mutating_omni_tool(
                    engine,
                    &sandbox,
                    &ws_root,
                    (tool_name, path, &origin_device),
                    args,
                    &[(path, SandboxAccessKind::Write)],
                    skip_permission_prompt,
                ) {
                    gated
                } else {
                    match execute_multi_edit_file_with_sandbox(&sandbox, &ws_root, path, edits) {
                        Ok(payload) => (
                            to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                            true,
                            None,
                        ),
                        Err(err) => maybe_escalate_omni_sandbox_error(
                            engine,
                            (tool_name, path, &origin_device),
                            args,
                            OperationCategory::EditFile,
                            (is_read_only, bypass_sandbox),
                            &err,
                        ),
                    }
                }
            }
        }
        TOOL_APPLY_PATCH => {
            if is_read_only {
                (omni_read_only_denied_json(), false, None)
            } else {
                let patch: &str = args
                    .get(OMNI_KEY_PATCH)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("");
                let parsed_ops: Vec<PatchFileOp> = parse_patch_operations(patch);
                let target_summary: String = parsed_ops
                    .first()
                    .map(|op: &PatchFileOp| op.rel_path.clone())
                    .unwrap_or_else(|| TOOL_APPLY_PATCH.to_string());
                let probe_refs: Vec<(&str, SandboxAccessKind)> = parsed_ops
                    .iter()
                    .map(|op: &PatchFileOp| (op.rel_path.as_str(), SandboxAccessKind::Write))
                    .collect();
                if let Some(gated) = gate_mutating_omni_tool(
                    engine,
                    &sandbox,
                    &ws_root,
                    (tool_name, &target_summary, &origin_device),
                    args,
                    &probe_refs,
                    skip_permission_prompt,
                ) {
                    gated
                } else {
                    match execute_apply_patch_with_sandbox(&sandbox, &ws_root, patch) {
                        Ok(payload) => (
                            to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                            true,
                            None,
                        ),
                        Err(err) => maybe_escalate_omni_sandbox_error(
                            engine,
                            (tool_name, &target_summary, &origin_device),
                            args,
                            OperationCategory::EditFile,
                            (is_read_only, bypass_sandbox),
                            &err,
                        ),
                    }
                }
            }
        }
        TOOL_BATCH_READ_FILES => {
            let files: &[Value] = args
                .get(OMNI_KEY_FILES)
                .and_then(|v: &Value| v.as_array())
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            match execute_batch_read_files_with_sandbox(&sandbox, &ws_root, files) {
                Ok(payload) => {
                    let escalated_entry: Option<(String, String)> =
                        if !is_read_only && !bypass_sandbox {
                            payload
                                .get(OMNI_KEY_FILES)
                                .and_then(|v: &Value| v.as_array())
                                .and_then(|arr: &Vec<Value>| {
                                    arr.iter().find_map(|item: &Value| {
                                        let err_str: &str = item
                                            .get(OMNI_KEY_ERROR)
                                            .and_then(|e: &Value| e.as_str())?;
                                        let rule: &str = extract_sandbox_denied_rule(err_str)?;
                                        if is_escalatable_sandbox_rule(rule) {
                                            let p: String = item
                                                .get(OMNI_KEY_PATH)
                                                .and_then(|pv: &Value| pv.as_str())
                                                .unwrap_or(TOOL_BATCH_READ_FILES)
                                                .to_string();
                                            Some((p, err_str.to_string()))
                                        } else {
                                            None
                                        }
                                    })
                                })
                        } else {
                            None
                        };
                    if let Some((path_str, err_str)) = escalated_entry {
                        maybe_escalate_omni_sandbox_error(
                            engine,
                            (tool_name, &path_str, &origin_device),
                            args,
                            OperationCategory::ReadWorkspace,
                            (is_read_only, bypass_sandbox),
                            &err_str,
                        )
                    } else {
                        (
                            to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                            false,
                            None,
                        )
                    }
                }
                Err(err) => (omni_error_json(&err), false, None),
            }
        }
        TOOL_FILE_OUTLINE => {
            let path: &str = args
                .get(OMNI_KEY_PATH)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            let max_items: usize = args
                .get(OMNI_KEY_MAX_ITEMS)
                .and_then(|v: &Value| v.as_u64())
                .map(|n: u64| n as usize)
                .unwrap_or(WORKSPACE_OUTLINE_MAX_ITEMS);
            match execute_file_outline_with_sandbox(&sandbox, &ws_root, path, max_items) {
                Ok(payload) => (
                    to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                    false,
                    None,
                ),
                Err(err) => maybe_escalate_omni_sandbox_error(
                    engine,
                    (tool_name, path, &origin_device),
                    args,
                    OperationCategory::ReadWorkspace,
                    (is_read_only, bypass_sandbox),
                    &err,
                ),
            }
        }
        TOOL_FILE_STAT => {
            let path: &str = args
                .get(OMNI_KEY_PATH)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            match execute_file_stat_with_sandbox(&sandbox, &ws_root, path) {
                Ok(payload) => (
                    to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                    false,
                    None,
                ),
                Err(err) => maybe_escalate_omni_sandbox_error(
                    engine,
                    (tool_name, path, &origin_device),
                    args,
                    OperationCategory::ReadWorkspace,
                    (is_read_only, bypass_sandbox),
                    &err,
                ),
            }
        }
        TOOL_CREATE_DIRECTORY => {
            if is_read_only {
                (omni_read_only_denied_json(), false, None)
            } else {
                let path: &str = args
                    .get(OMNI_KEY_PATH)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("");
                if let Some(gated) = gate_mutating_omni_tool(
                    engine,
                    &sandbox,
                    &ws_root,
                    (tool_name, path, &origin_device),
                    args,
                    &[(path, SandboxAccessKind::Write)],
                    skip_permission_prompt,
                ) {
                    gated
                } else {
                    match execute_create_directory_with_sandbox(&sandbox, &ws_root, path) {
                        Ok(created) => {
                            let payload: Value = omni_json_obj(vec![
                                (OMNI_KEY_OK, Value::Bool(true)),
                                (OMNI_KEY_CREATED, Value::String(created)),
                            ]);
                            (
                                to_string(&payload)
                                    .unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                                true,
                                None,
                            )
                        }
                        Err(err) => maybe_escalate_omni_sandbox_error(
                            engine,
                            (tool_name, path, &origin_device),
                            args,
                            OperationCategory::EditFile,
                            (is_read_only, bypass_sandbox),
                            &err,
                        ),
                    }
                }
            }
        }
        TOOL_COPY_FILE => {
            if is_read_only {
                (omni_read_only_denied_json(), false, None)
            } else {
                let from: &str = args
                    .get(OMNI_KEY_FROM)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("");
                let to: &str = args
                    .get(OMNI_KEY_TO)
                    .and_then(|v: &Value| v.as_str())
                    .unwrap_or("");
                let overwrite: bool = args
                    .get(OMNI_KEY_OVERWRITE)
                    .and_then(|v: &Value| v.as_bool())
                    .unwrap_or(false);
                let target_desc: String = format!("{from} -> {to}");
                if let Some(gated) = gate_mutating_omni_tool(
                    engine,
                    &sandbox,
                    &ws_root,
                    (tool_name, &target_desc, &origin_device),
                    args,
                    &[
                        (from, SandboxAccessKind::Read),
                        (to, SandboxAccessKind::Write),
                    ],
                    skip_permission_prompt,
                ) {
                    gated
                } else {
                    match execute_copy_file_with_sandbox(&sandbox, &ws_root, from, to, overwrite) {
                        Ok(copied) => {
                            let payload: Value = omni_json_obj(vec![
                                (OMNI_KEY_OK, Value::Bool(true)),
                                (
                                    OMNI_KEY_FROM,
                                    Value::String(from.trim().trim_start_matches("./").to_string()),
                                ),
                                (
                                    OMNI_KEY_TO,
                                    Value::String(to.trim().trim_start_matches("./").to_string()),
                                ),
                                (OMNI_KEY_COPIED_BYTES, Value::from(copied)),
                            ]);
                            (
                                to_string(&payload)
                                    .unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                                true,
                                None,
                            )
                        }
                        Err(err) => maybe_escalate_omni_sandbox_error(
                            engine,
                            (tool_name, &target_desc, &origin_device),
                            args,
                            OperationCategory::EditFile,
                            (is_read_only, bypass_sandbox),
                            &err,
                        ),
                    }
                }
            }
        }
        TOOL_GIT_BRANCH => match execute_git_branch_with_sandbox(&sandbox, &ws_root) {
            Ok((current, branches)) => {
                let branch_vals: Vec<Value> = branches.into_iter().map(Value::String).collect();
                let payload: Value = omni_json_obj(vec![
                    (OMNI_KEY_OK, Value::Bool(true)),
                    (OMNI_KEY_CURRENT, Value::String(current)),
                    (OMNI_KEY_BRANCHES, Value::Array(branch_vals)),
                ]);
                (
                    to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                    false,
                    None,
                )
            }
            Err(err) => maybe_escalate_omni_sandbox_error(
                engine,
                (tool_name, TOOL_GIT_BRANCH, &origin_device),
                args,
                OperationCategory::GitRead,
                (is_read_only, bypass_sandbox),
                &err,
            ),
        },
        TOOL_GIT_SHOW => {
            let rev: &str = args
                .get(OMNI_KEY_REV)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or(OMNI_GIT_DEFAULT_REV);
            let effective_rev: &str = if rev.trim().is_empty() {
                OMNI_GIT_DEFAULT_REV
            } else {
                rev.trim()
            };
            match execute_git_show_with_sandbox(&sandbox, &ws_root, effective_rev) {
                Ok((output, truncated)) => {
                    let payload: Value = omni_json_obj(vec![
                        (OMNI_KEY_OK, Value::Bool(true)),
                        (OMNI_KEY_REV, Value::String(effective_rev.to_string())),
                        (OMNI_KEY_TRUNCATED, Value::Bool(truncated)),
                        (OMNI_KEY_OUTPUT, Value::String(output)),
                    ]);
                    (
                        to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                        false,
                        None,
                    )
                }
                Err(err) => maybe_escalate_omni_sandbox_error(
                    engine,
                    (tool_name, effective_rev, &origin_device),
                    args,
                    OperationCategory::GitRead,
                    (is_read_only, bypass_sandbox),
                    &err,
                ),
            }
        }
        TOOL_ASK_USER_QUESTION => {
            let question: &str = args
                .get(OMNI_KEY_QUESTION)
                .and_then(|v: &Value| v.as_str())
                .unwrap_or("");
            let options: &[Value] = args
                .get(OMNI_KEY_OPTIONS)
                .and_then(|v: &Value| v.as_array())
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let multi_select: bool = args
                .get(OMNI_KEY_MULTI_SELECT)
                .and_then(|v: &Value| v.as_bool())
                .unwrap_or(false);
            match execute_ask_user_question(question, options, multi_select) {
                Ok(payload) => (
                    to_string(&payload).unwrap_or_else(|_| OMNI_EMPTY_JSON_OBJ.to_string()),
                    false,
                    None,
                ),
                Err(err) => (omni_error_json(&err), false, None),
            }
        }
        _ => return None,
    };
    Some(outcome)
}

/// Dispatches any built-in omni-agent tool against `engine` and `memory_store`, returning `None` for non-omni tools and escalating sandbox denials or `AskAlways` mutating file operations to interactive user approval.
///
/// # Arguments
///
/// - `&AgentRuntimeEngine` - Active runtime engine supplying workspace root and permission posture.
/// - `&OmniMemoryStore` - Persistent cross-session memory store.
/// - `&str` - Invoked LLM tool name.
/// - `&Value` - Parsed JSON arguments object.
///
/// # Returns
///
/// - `Option<(String, bool, Option<LlmPendingApproval>)>` - `Some((serialized_json_output, workspace_mutated, optional_pending_approval))` when `tool_name` is an omni tool, or `None`.
#[must_use]
pub(crate) fn try_execute_omni_tool(
    engine: &AgentRuntimeEngine,
    memory_store: &OmniMemoryStore,
    tool_name: &str,
    args: &Value,
) -> Option<(String, bool, Option<LlmPendingApproval>)> {
    execute_omni_tool_internal(engine, memory_store, tool_name, args, false, false)
}
