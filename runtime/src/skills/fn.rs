use super::*;

/// Resolves the active user home directory on native platforms for `~/.agents/skills/` and `~/.euv-agent/`.
///
/// # Returns
///
/// - `Option<PathBuf>` - Resolved home directory path, or `None` when unavailable.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn default_skill_user_home() -> Option<PathBuf> {
    resolve_persistent_home_dir()
}

/// Returns `None` for the user home directory on WebAssembly targets.
///
/// # Returns
///
/// - `Option<PathBuf>` - Always `None` on WebAssembly.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn default_skill_user_home() -> Option<PathBuf> {
    None
}

/// Returns the default persistent JSON path (`~/.euv-agent/skill_sources.json`) storing URL skill metadata outside `.agents/skills/`.
///
/// # Returns
///
/// - `PathBuf` - Resolved local JSON registry path.
#[must_use]
pub(crate) fn default_skill_sources_path() -> PathBuf {
    if let Some(home) = default_skill_user_home() {
        return home
            .join(AGENT_CONFIG_DIR_NAME)
            .join(SKILL_SOURCES_FILE_NAME);
    }
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(SKILL_SOURCES_FILE_NAME)
}

/// Returns the default persistent JSON path (`~/.euv-agent/skill-usage.json`) tracking 30-day half-life skill usage decay scores.
///
/// # Returns
///
/// - `PathBuf` - Resolved local skill usage JSON path.
#[must_use]
pub(crate) fn default_skill_usage_path() -> PathBuf {
    if let Some(home) = default_skill_user_home() {
        return home.join(AGENT_CONFIG_DIR_NAME).join(SKILL_USAGE_FILE_NAME);
    }
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(SKILL_USAGE_FILE_NAME)
}

/// Loads the persisted [`SkillUsageStore`] from `path`, returning an empty default store when absent or unreadable.
///
/// # Arguments
///
/// - `&Path` - Source `skill-usage.json` path.
///
/// # Returns
///
/// - `SkillUsageStore` - Loaded usage store or empty default.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_skill_usage_store(path: &Path) -> SkillUsageStore {
    let Ok(raw) = fs::read_to_string(path) else {
        return SkillUsageStore::default();
    };
    from_str::<SkillUsageStore>(&raw).unwrap_or_default()
}

/// WebAssembly stub returning an empty [`SkillUsageStore`].
///
/// # Arguments
///
/// - `&Path` - Ignored path on WebAssembly.
///
/// # Returns
///
/// - `SkillUsageStore` - Empty default store.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn load_skill_usage_store(path: &Path) -> SkillUsageStore {
    let _: &Path = path;
    SkillUsageStore::default()
}

/// Atomically persists `store` to `path` using a sibling `.tmp` file and rename.
///
/// # Arguments
///
/// - `&Path` - Destination `skill-usage.json` path.
/// - `&SkillUsageStore` - Usage store to serialize.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on durable commit or error diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save_skill_usage_store(path: &Path, store: &SkillUsageStore) -> Result<(), String> {
    let json_text: String = to_string_pretty(store)
        .map_err(|err: Error| format!("serialize skill usage store failed: {err}"))?;
    atomic_write_text_file(path, &json_text)
}

/// WebAssembly stub skipping disk persistence for [`SkillUsageStore`].
///
/// # Arguments
///
/// - `&Path` - Ignored destination path on WebAssembly.
/// - `&SkillUsageStore` - Ignored usage store on WebAssembly.
///
/// # Returns
///
/// - `Result<(), String>` - Always returns `Ok(())`.
#[cfg(target_arch = "wasm32")]
pub(crate) fn save_skill_usage_store(path: &Path, store: &SkillUsageStore) -> Result<(), String> {
    let _: (&Path, &SkillUsageStore) = (path, store);
    Ok(())
}

/// Loads `path`, records a single usage of `skill_id` at `now_epoch_secs` with 30-day half-life decay, and atomically saves the updated store.
///
/// # Arguments
///
/// - `&Path` - Destination `skill-usage.json` path.
/// - `&str` - Loaded external skill identifier.
/// - `u64` - Unix UTC timestamp in seconds.
///
/// # Returns
///
/// - `Result<SkillUsageStore, String>` - Updated store on success or filesystem error.
pub(crate) fn record_skill_usage_at(
    path: &Path,
    skill_id: &str,
    now_epoch_secs: u64,
) -> Result<SkillUsageStore, String> {
    let mut store: SkillUsageStore = load_skill_usage_store(path);
    store.record_use(skill_id, now_epoch_secs);
    save_skill_usage_store(path, &store)?;
    Ok(store)
}

/// Truncates `raw` to at most `max_chars` Unicode scalar values on a valid UTF-8 boundary.
///
/// # Arguments
///
/// - `&str` - Input UTF-8 string.
/// - `usize` - Maximum scalar value count permitted.
///
/// # Returns
///
/// - `String` - Original string if within `max_chars`, otherwise its exact UTF-8-safe prefix.
#[must_use]
pub(crate) fn truncate_utf8_chars(raw: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    match raw.char_indices().nth(max_chars) {
        Some((byte_idx, _)) => raw[..byte_idx].to_string(),
        None => raw.to_string(),
    }
}

/// Computes the Tier 0 external skill catalog token budget `min(2% * context_window_tokens, 5_000)`.
///
/// # Arguments
///
/// - `u64` - Effective model context window size in tokens.
///
/// # Returns
///
/// - `usize` - Maximum token budget allocated to the skill catalog.
#[must_use]
pub(crate) fn skill_catalog_token_budget(context_window_tokens: u64) -> usize {
    let pct_tokens: u64 = context_window_tokens.saturating_mul(SKILL_CATALOG_WINDOW_PCT_NUM)
        / SKILL_CATALOG_WINDOW_PCT_DEN;
    pct_tokens.min(SKILL_CATALOG_MAX_TOKENS as u64) as usize
}

/// Ranks discovered external skills (`AlwaysOn`/pinned first, then descending 30-day decayed usage score, then canonical ID) and formats Tier 0 catalog lines within `min(2% * window, 5_000)` tokens and `<= 1,024`-char descriptions, keeping overflow entries as name+ID lines for discoverability.
///
/// # Arguments
///
/// - `&[SkillMetadata]` - Discovered external Tier 0 skill descriptors.
/// - `&SkillUsageStore` - 30-day half-life usage scores and pinned skill identifiers.
/// - `u64` - Reference Unix UTC timestamp in seconds.
/// - `u64` - Effective model context window size in tokens.
///
/// # Returns
///
/// - `Vec<String>` - Formatted bullet lines ready to append under `PROG_TIER0_CONTEXT_HEADING`.
#[must_use]
pub(crate) fn format_budgeted_skill_catalog(
    discovered: &[SkillMetadata],
    usage: &SkillUsageStore,
    now_epoch_secs: u64,
    context_window_tokens: u64,
) -> Vec<String> {
    if discovered.is_empty() {
        return Vec::new();
    }
    let mut ranked: Vec<(&SkillMetadata, bool, f64)> = discovered
        .iter()
        .map(|meta: &SkillMetadata| {
            let is_priority: bool = meta.get_activation() == RuleActivationKind::AlwaysOn
                || meta.get_pinned()
                || usage.is_pinned(meta.get_id());
            let score: f64 = usage.score_for(meta.get_id(), now_epoch_secs);
            (meta, is_priority, score)
        })
        .collect();
    ranked.sort_by(
        |lhs: &(&SkillMetadata, bool, f64), rhs: &(&SkillMetadata, bool, f64)| {
            rhs.1
                .cmp(&lhs.1)
                .then_with(|| rhs.2.total_cmp(&lhs.2))
                .then_with(|| lhs.0.get_id().cmp(rhs.0.get_id()))
                .then_with(|| {
                    lhs.0
                        .get_vendor()
                        .display_name()
                        .cmp(rhs.0.get_vendor().display_name())
                })
        },
    );
    let ordered: Vec<&SkillMetadata> = ranked
        .into_iter()
        .map(|(meta, _, _): (&SkillMetadata, bool, f64)| meta)
        .collect();
    format_ranked_skill_catalog_lines(&ordered, context_window_tokens)
}

/// Formats ranked external Tier 0 skills with optional query-aware sparse boosting within `min(2% * window, 5_000)` tokens while keeping overflow entries as name+ID lines.
///
/// # Arguments
///
/// - `&[SkillMetadata]` - Discovered external Tier 0 skill descriptors.
/// - `&SkillUsageStore` - 30-day half-life usage scores and pinned skill identifiers.
/// - `u64` - Reference Unix UTC timestamp in seconds.
/// - `u64` - Effective model context window size in tokens.
/// - `Option<&str>` - Optional user query or task cue used to boost relevant skills via [`SparseIndexRouter`].
///
/// # Returns
///
/// - `Vec<String>` - Formatted bullet lines ready to append under `PROG_TIER0_CONTEXT_HEADING`.
#[must_use]
pub(crate) fn format_query_routed_skill_catalog(
    discovered: &[SkillMetadata],
    usage: &SkillUsageStore,
    now_epoch_secs: u64,
    context_window_tokens: u64,
    query_hint: Option<&str>,
) -> Vec<String> {
    if discovered.is_empty() {
        return Vec::new();
    }
    let clean_query: &str = query_hint.map(str::trim).unwrap_or("");
    if clean_query.is_empty() {
        return format_budgeted_skill_catalog(
            discovered,
            usage,
            now_epoch_secs,
            context_window_tokens,
        );
    }
    let sparse_hits: Vec<SparseSearchHit> = query_cached_skill_router(discovered, clean_query);
    let mut sparse_scores: HashMap<usize, (u16, u16)> = HashMap::with_capacity(sparse_hits.len());
    for hit in sparse_hits.into_iter() {
        if let Ok(idx) = hit.get_id().parse::<usize>() {
            let _: Option<(u16, u16)> =
                sparse_scores.insert(idx, (hit.get_overlap(), hit.get_score_bps()));
        }
    }
    let mut ranked: Vec<(&SkillMetadata, bool, u16, u16, f64)> = discovered
        .iter()
        .enumerate()
        .map(|(idx, meta): (usize, &SkillMetadata)| {
            let is_priority: bool = meta.get_activation() == RuleActivationKind::AlwaysOn
                || meta.get_pinned()
                || usage.is_pinned(meta.get_id());
            let (overlap, score_bps): (u16, u16) =
                sparse_scores.get(&idx).copied().unwrap_or((0, 0));
            let usage_score: f64 = usage.score_for(meta.get_id(), now_epoch_secs);
            (meta, is_priority, overlap, score_bps, usage_score)
        })
        .collect();
    ranked.sort_by(
        |lhs: &(&SkillMetadata, bool, u16, u16, f64),
         rhs: &(&SkillMetadata, bool, u16, u16, f64)| {
            rhs.1
                .cmp(&lhs.1)
                .then_with(|| rhs.2.cmp(&lhs.2))
                .then_with(|| rhs.3.cmp(&lhs.3))
                .then_with(|| rhs.4.total_cmp(&lhs.4))
                .then_with(|| lhs.0.get_id().cmp(rhs.0.get_id()))
                .then_with(|| {
                    lhs.0
                        .get_vendor()
                        .display_name()
                        .cmp(rhs.0.get_vendor().display_name())
                })
        },
    );
    let ordered: Vec<&SkillMetadata> = ranked
        .into_iter()
        .map(|(meta, _, _, _, _): (&SkillMetadata, bool, u16, u16, f64)| meta)
        .collect();
    format_ranked_skill_catalog_lines(&ordered, context_window_tokens)
}

/// Computes a deterministic 64-bit FNV-1a fingerprint over `discovered` skill catalog identity fields so [`SparseIndexRouter`] can be reused across identical turns.
///
/// # Arguments
///
/// - `&[SkillMetadata]` - Ordered discovered skill metadata slice.
///
/// # Returns
///
/// - `u64` - Deterministic FNV-1a fingerprint of length, id, name, description, and vendor.
#[must_use]
fn compute_skill_catalog_fingerprint(discovered: &[SkillMetadata]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let prime: u64 = 0x0000_0100_0000_01b3;
    for byte in (discovered.len() as u64).to_le_bytes().iter() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(prime);
    }
    for meta in discovered.iter() {
        let fields: [&str; 4] = [
            meta.get_id().as_str(),
            meta.get_name().as_str(),
            meta.get_description().as_str(),
            meta.get_vendor().display_name(),
        ];
        for field in fields.iter() {
            for byte in field.as_bytes().iter() {
                hash ^= u64::from(*byte);
                hash = hash.wrapping_mul(prime);
            }
            hash ^= 0xFF;
            hash = hash.wrapping_mul(prime);
        }
    }
    hash
}

/// Queries the cached process-wide [`SparseIndexRouter`] for `discovered`, rebuilding only when the catalog fingerprint changes.
///
/// # Arguments
///
/// - `&[SkillMetadata]` - Ordered discovered skill metadata descriptors.
/// - `&str` - Trimmed non-empty user query hint.
///
/// # Returns
///
/// - `Vec<SparseSearchHit>` - Ranked sparse search hits keyed by stringified slice index.
#[must_use]
fn query_cached_skill_router(
    discovered: &[SkillMetadata],
    clean_query: &str,
) -> Vec<SparseSearchHit> {
    let fp: u64 = compute_skill_catalog_fingerprint(discovered);
    let cache: &RwLock<Option<CachedSkillRouter>> =
        SKILL_SPARSE_ROUTER_CACHE.get_or_init(|| RwLock::new(None));
    {
        let guard: RwLockReadGuard<'_, Option<CachedSkillRouter>> =
            AgentSafeSync::rwlock_read(cache);
        if let Some(cached) = guard.as_ref()
            && cached.fingerprint == fp
        {
            return cached
                .router
                .query(clean_query, SKILL_ROUTE_MIN_OVERLAP, discovered.len());
        }
    }
    let mut router: SparseIndexRouter = SparseIndexRouter::new();
    for (idx, meta) in discovered.iter().enumerate() {
        let slot_id: String = idx.to_string();
        let doc_text: String = format!(
            "{} {} {} {}",
            meta.get_id(),
            meta.get_name(),
            meta.get_description(),
            meta.get_vendor().display_name()
        );
        router.upsert(&slot_id, &doc_text);
    }
    let hits: Vec<SparseSearchHit> =
        router.query(clean_query, SKILL_ROUTE_MIN_OVERLAP, discovered.len());
    let mut guard: RwLockWriteGuard<'_, Option<CachedSkillRouter>> =
        AgentSafeSync::rwlock_write(cache);
    *guard = Some(CachedSkillRouter {
        fingerprint: fp,
        router,
    });
    hits
}

/// Formats an already-ranked slice of [`SkillMetadata`] entries within `min(2% * window, 5_000)` tokens, keeping overflow items as bare name+ID bullets.
///
/// # Arguments
///
/// - `&[&SkillMetadata]` - Pre-ranked skill metadata descriptors in priority order.
/// - `u64` - Effective model context window size in tokens.
///
/// # Returns
///
/// - `Vec<String>` - Formatted Tier 0 catalog bullet lines respecting the token budget.
#[must_use]
fn format_ranked_skill_catalog_lines(
    ranked: &[&SkillMetadata],
    context_window_tokens: u64,
) -> Vec<String> {
    let budget_tokens: usize = skill_catalog_token_budget(context_window_tokens);
    let mut bare_lines: Vec<String> = Vec::with_capacity(ranked.len());
    let mut bare_tokens: Vec<usize> = Vec::with_capacity(ranked.len());
    let mut used_tokens: usize = TaskCharter::estimate_tokens(PROG_TIER0_CONTEXT_HEADING) as usize;
    for meta in ranked.iter() {
        let bare: String = format!("- {} [{}]", meta.get_id(), meta.get_vendor().display_name());
        let bare_tok: usize = TaskCharter::estimate_tokens(&bare) as usize;
        used_tokens = used_tokens.saturating_add(bare_tok);
        bare_lines.push(bare);
        bare_tokens.push(bare_tok);
    }
    let mut out_lines: Vec<String> = Vec::with_capacity(ranked.len());
    for (idx, meta) in ranked.iter().enumerate() {
        let bare: &str = bare_lines[idx].as_str();
        let trimmed_desc: &str = meta.get_description().trim();
        if trimmed_desc.is_empty() {
            out_lines.push(bare.to_string());
            continue;
        }
        let capped_desc: String = truncate_utf8_chars(trimmed_desc, SKILL_DESC_MAX_CHARS);
        let full_line: String = format!("{bare}: {capped_desc}");
        let full_tok: usize = TaskCharter::estimate_tokens(&full_line) as usize;
        let extra_tok: usize = full_tok.saturating_sub(bare_tokens[idx]);
        if used_tokens.saturating_add(extra_tok) <= budget_tokens {
            used_tokens = used_tokens.saturating_add(extra_tok);
            out_lines.push(full_line);
        } else {
            out_lines.push(bare.to_string());
        }
    }
    out_lines
}

/// Loads the persisted [`SkillSourceRegistry`] from `path`, returning an empty default registry when absent or unreadable.
///
/// # Arguments
///
/// - `&Path` - Path to `skill_sources.json`.
///
/// # Returns
///
/// - `SkillSourceRegistry` - Loaded registry or clean empty default.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_skill_source_registry(path: &Path) -> SkillSourceRegistry {
    let Ok(raw) = fs::read_to_string(path) else {
        return SkillSourceRegistry::default();
    };
    from_str::<SkillSourceRegistry>(&raw).unwrap_or_default()
}

/// WebAssembly stub returning an empty [`SkillSourceRegistry`].
///
/// # Arguments
///
/// - `&Path` - Ignored path on WebAssembly.
///
/// # Returns
///
/// - `SkillSourceRegistry` - Empty default registry.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub(crate) fn load_skill_source_registry(path: &Path) -> SkillSourceRegistry {
    let _: &Path = path;
    SkillSourceRegistry::default()
}

/// Atomically persists `registry` to `path` using a sibling `.tmp` file and rename.
///
/// # Arguments
///
/// - `&Path` - Destination path for `skill_sources.json`.
/// - `&SkillSourceRegistry` - Registry payload to serialize and write.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on durable commit or serialization/filesystem error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save_skill_source_registry(
    path: &Path,
    registry: &SkillSourceRegistry,
) -> Result<(), String> {
    let json_text: String = to_string_pretty(registry)
        .map_err(|err: Error| format!("serialize skill source registry failed: {err}"))?;
    atomic_write_text_file(path, &json_text)
}

/// WebAssembly no-op stub for `save_skill_source_registry`.
///
/// # Arguments
///
/// - `&Path` - Ignored path on WebAssembly.
/// - `&SkillSourceRegistry` - Ignored registry on WebAssembly.
///
/// # Returns
///
/// - `Result<(), String>` - Always `Ok(())` on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) fn save_skill_source_registry(
    path: &Path,
    registry: &SkillSourceRegistry,
) -> Result<(), String> {
    let _: (&Path, &SkillSourceRegistry) = (path, registry);
    Ok(())
}

/// Lists all unified local and URL-managed skills under `<workspace>/.agents/skills/` and `~/.agents/skills/`, flagging cross-scope duplicates.
///
/// # Arguments
///
/// - `&Path` - Active workspace root directory.
///
/// # Returns
///
/// - `Vec<ManagedSkillItem>` - Sorted unified `.agents` skill inventory.
#[must_use]
pub(crate) fn list_managed_skills(workspace_root: &Path) -> Vec<ManagedSkillItem> {
    DotAgentsSkillStore::for_workspace(workspace_root).list_skills()
}

/// Resolves a cross-scope duplicate skill existing in both `<workspace>/.agents/skills/` and `~/.agents/skills/`.
///
/// # Arguments
///
/// - `&Path` - Active workspace root directory.
/// - `&str` - Duplicated skill name.
/// - `SkillInstallScope` - Scope whose copy keeps the original skill name.
/// - `bool` - When `true`, auto-renames the opposite scope's copy to `<name>-2`; when `false`, deletes the opposite scope's copy.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` once the cross-scope duplicate is resolved.
pub(crate) fn resolve_cross_scope_duplicate(
    workspace_root: &Path,
    skill_name: &str,
    keep_scope: SkillInstallScope,
    auto_rename_other: bool,
) -> Result<(), String> {
    DotAgentsSkillStore::for_workspace(workspace_root).resolve_cross_scope_duplicate(
        skill_name,
        keep_scope,
        auto_rename_other,
    )
}

/// Normalizes a user-configured skill URL (direct raw `SKILL.md`, GitHub `blob/`, GitHub `tree/`, or GitHub repo root) into ordered raw fetch candidates and a fallback slug.
///
/// # Arguments
///
/// - `&str` - Raw user-supplied HTTP or HTTPS URL.
///
/// # Returns
///
/// - `Result<NormalizedSkillUrl, String>` - Ordered fetch candidates and inferred fallback skill name.
pub(crate) fn normalize_skill_url(raw_url: &str) -> Result<NormalizedSkillUrl, String> {
    let trimmed: &str = raw_url.trim();
    let has_whitespace: bool = trimmed.chars().any(|ch: char| ch.is_whitespace());
    if trimmed.is_empty()
        || has_whitespace
        || (!trimmed.starts_with(SKILL_HTTP_SCHEME_PREFIX)
            && !trimmed.starts_with(SKILL_HTTPS_SCHEME_PREFIX))
    {
        return Err(ERR_SKILL_INVALID_URL.to_string());
    }
    let clean_no_frag: &str = trimmed.split('#').next().unwrap_or(trimmed);
    let github_rest: Option<&str> = clean_no_frag
        .strip_prefix(GITHUB_HOST_PREFIX_HTTPS)
        .or_else(|| clean_no_frag.strip_prefix(GITHUB_HOST_PREFIX_HTTP));
    if let Some(rest) = github_rest {
        let path_part: &str = rest.split('?').next().unwrap_or(rest).trim_matches('/');
        let segments: Vec<&str> = path_part
            .split('/')
            .filter(|seg: &&str| !seg.is_empty())
            .collect();
        if segments.len() >= 2 {
            let owner: &str = segments[0];
            let repo: &str = segments[1].strip_suffix(GIT_SUFFIX).unwrap_or(segments[1]);
            if segments.len() == 2 {
                let candidates: Vec<String> = vec![
                    format!(
                        "{GITHUB_RAW_HOST_PREFIX}{owner}/{repo}/{GITHUB_DEFAULT_BRANCH_MAIN}/{SKILL_ENTRY_FILE_NAME}"
                    ),
                    format!(
                        "{GITHUB_RAW_HOST_PREFIX}{owner}/{repo}/{GITHUB_DEFAULT_BRANCH_MASTER}/{SKILL_ENTRY_FILE_NAME}"
                    ),
                ];
                let inferred: String = sanitize_skill_name(repo)
                    .unwrap_or_else(|_| DEFAULT_REMOTE_SKILL_NAME.to_string());
                return Ok(NormalizedSkillUrl::new(
                    trimmed.to_string(),
                    candidates,
                    inferred,
                    true,
                ));
            }
            if segments.len() >= 4 && segments[2] == GITHUB_SEGMENT_BLOB {
                let branch: &str = segments[3];
                let file_segs: &[&str] = &segments[4..];
                let joined_path: String = file_segs.join("/");
                let raw_target: String = if joined_path.is_empty() {
                    format!(
                        "{GITHUB_RAW_HOST_PREFIX}{owner}/{repo}/{branch}/{SKILL_ENTRY_FILE_NAME}"
                    )
                } else if joined_path
                    .to_ascii_lowercase()
                    .ends_with(MD_EXTENSION_SUFFIX)
                {
                    format!("{GITHUB_RAW_HOST_PREFIX}{owner}/{repo}/{branch}/{joined_path}")
                } else {
                    format!(
                        "{GITHUB_RAW_HOST_PREFIX}{owner}/{repo}/{branch}/{joined_path}/{SKILL_ENTRY_FILE_NAME}"
                    )
                };
                let inferred: String = infer_skill_name_from_segments(file_segs, repo);
                return Ok(NormalizedSkillUrl::new(
                    trimmed.to_string(),
                    vec![raw_target],
                    inferred,
                    false,
                ));
            }
            if segments.len() >= 4 && segments[2] == GITHUB_SEGMENT_TREE {
                let branch: &str = segments[3];
                let dir_segs: &[&str] = &segments[4..];
                let raw_target: String = if dir_segs.is_empty() {
                    format!(
                        "{GITHUB_RAW_HOST_PREFIX}{owner}/{repo}/{branch}/{SKILL_ENTRY_FILE_NAME}"
                    )
                } else {
                    let joined_dir: String = dir_segs.join("/");
                    format!(
                        "{GITHUB_RAW_HOST_PREFIX}{owner}/{repo}/{branch}/{joined_dir}/{SKILL_ENTRY_FILE_NAME}"
                    )
                };
                let last_dir: &str = dir_segs.last().copied().unwrap_or(repo);
                let inferred: String = sanitize_skill_name(last_dir)
                    .unwrap_or_else(|_| DEFAULT_REMOTE_SKILL_NAME.to_string());
                return Ok(NormalizedSkillUrl::new(
                    trimmed.to_string(),
                    vec![raw_target],
                    inferred,
                    false,
                ));
            }
        }
    }
    let without_query: &str = clean_no_frag.split('?').next().unwrap_or(clean_no_frag);
    let after_scheme: &str = without_query
        .strip_prefix(SKILL_HTTPS_SCHEME_PREFIX)
        .or_else(|| without_query.strip_prefix(SKILL_HTTP_SCHEME_PREFIX))
        .unwrap_or(without_query);
    let path_only: &str = after_scheme
        .split_once('/')
        .map(|(_, path): (&str, &str)| path)
        .unwrap_or("");
    let path_segs: Vec<&str> = path_only
        .split('/')
        .filter(|seg: &&str| !seg.is_empty())
        .collect();
    let inferred: String = infer_skill_name_from_segments(&path_segs, DEFAULT_REMOTE_SKILL_NAME);
    Ok(NormalizedSkillUrl::new(
        trimmed.to_string(),
        vec![clean_no_frag.to_string()],
        inferred,
        false,
    ))
}

/// Validates that a fetched remote document is non-empty, size-bounded Markdown rather than an HTML error or login page.
///
/// # Arguments
///
/// - `&str` - Raw response body text fetched from a remote URL.
///
/// # Returns
///
/// - `Result<String, String>` - Line-normalized valid Markdown content or rejection reason.
pub(crate) fn validate_fetched_skill_markdown(raw: &str) -> Result<String, String> {
    if raw.len() > SKILL_MAX_FETCH_BYTES {
        return Err(ERR_SKILL_TOO_LARGE.to_string());
    }
    let normalized: String = raw.replace("\r\n", "\n");
    let trimmed: &str = normalized.trim();
    if trimmed.is_empty() {
        return Err(ERR_SKILL_EMPTY_CONTENT.to_string());
    }
    let prefix_lower: String = trimmed
        .chars()
        .take(512)
        .collect::<String>()
        .to_ascii_lowercase();
    if prefix_lower.starts_with(HTML_MARKER_DOCTYPE)
        || prefix_lower.starts_with(HTML_MARKER_OPEN_HTML)
        || prefix_lower.starts_with(HTML_MARKER_OPEN_HEAD)
        || prefix_lower.starts_with(HTML_MARKER_OPEN_BODY)
        || prefix_lower == HTML_MARKER_NOT_FOUND
        || (prefix_lower.contains(HTML_MARKER_OPEN_HTML)
            && prefix_lower.contains(HTML_MARKER_OPEN_BODY))
    {
        return Err(ERR_SKILL_HTML_CONTENT.to_string());
    }
    Ok(normalized)
}

/// Sanitizes an arbitrary skill name into a strict `.agents` kebab-case folder slug without path separators.
///
/// # Arguments
///
/// - `&str` - Candidate raw skill name from frontmatter or URL segment.
///
/// # Returns
///
/// - `Result<String, String>` - Safe lowercase slug or validation error.
pub(crate) fn sanitize_skill_name(raw: &str) -> Result<String, String> {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains(':')
        || trimmed.contains('\0')
    {
        return Err(ERR_SKILL_INVALID_NAME.to_string());
    }
    let mut slug: String = String::with_capacity(trimmed.len().min(MAX_SKILL_NAME_LEN));
    let mut prev_dash: bool = false;
    for ch in trimmed.chars() {
        if slug.len() >= MAX_SKILL_NAME_LEN {
            break;
        }
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if ch == '_' {
            if !slug.is_empty() && !prev_dash {
                slug.push('_');
                prev_dash = false;
            }
        } else if !slug.is_empty() && !prev_dash {
            slug.push('-');
            prev_dash = true;
        }
    }
    let final_slug: &str = slug.trim_matches(['-', '_']);
    if final_slug.is_empty() || final_slug == "." || final_slug == ".." {
        return Err(ERR_SKILL_INVALID_NAME.to_string());
    }
    Ok(final_slug.to_string())
}

/// Validates an existing installed `.agents` skill folder name strictly rejecting path traversal attempts.
///
/// # Arguments
///
/// - `&str` - Existing skill directory name to validate.
///
/// # Returns
///
/// - `Result<&str, String>` - Validated single path-component name slice or traversal error.
pub(crate) fn validate_existing_skill_name(skill_name: &str) -> Result<&str, String> {
    let trimmed: &str = skill_name.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.starts_with('.')
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains(':')
        || trimmed.contains('\0')
    {
        return Err(ERR_SKILL_INVALID_NAME.to_string());
    }
    let mut comp_count: usize = 0;
    for comp in Path::new(trimmed).components() {
        if !matches!(comp, Component::Normal(_)) {
            return Err(ERR_SKILL_INVALID_NAME.to_string());
        }
        comp_count += 1;
    }
    if comp_count == 1 {
        Ok(trimmed)
    } else {
        Err(ERR_SKILL_INVALID_NAME.to_string())
    }
}

/// Rewrites or prepends YAML frontmatter `name:` cleanly in `raw_markdown` to conform to the `.agents` specification.
///
/// # Arguments
///
/// - `&str` - Source `SKILL.md` Markdown content.
/// - `&str` - Target canonical `.agents` skill name (`new_name`).
/// - `&str` - Fallback description used only when prepending brand-new frontmatter.
///
/// # Returns
///
/// - `String` - Normalized `SKILL.md` document with `name: <new_name>` cleanly set in YAML frontmatter.
#[must_use]
pub(crate) fn rewrite_skill_frontmatter_name(
    raw_markdown: &str,
    new_name: &str,
    fallback_description: &str,
) -> String {
    let normalized: String = raw_markdown.replace("\r\n", "\n");
    let lines: Vec<&str> = normalized.lines().collect();
    if lines.first().map(|line: &&str| line.trim()) == Some(FRONTMATTER_DELIMITER)
        && let Some(end_idx) = lines
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, line): &(usize, &&str)| line.trim() == FRONTMATTER_DELIMITER)
            .map(|(idx, _): (usize, &&str)| idx)
    {
        let mut rebuilt_header: Vec<String> = Vec::with_capacity(end_idx);
        let mut replaced_name: bool = false;
        for line in lines[1..end_idx].iter() {
            let trimmed: &str = line.trim_start();
            if !replaced_name && trimmed.starts_with(SKILL_FRONTMATTER_NAME_PREFIX) {
                rebuilt_header.push(format!("{FRONTMATTER_KEY_NAME}: {new_name}"));
                replaced_name = true;
            } else {
                rebuilt_header.push((*line).to_string());
            }
        }
        if !replaced_name {
            rebuilt_header.insert(0, format!("{FRONTMATTER_KEY_NAME}: {new_name}"));
        }
        let body_lines: &[&str] = &lines[(end_idx + 1)..];
        let body: String = body_lines.join("\n");
        let header_block: String = rebuilt_header.join("\n");
        if body.is_empty() {
            return format!("{FRONTMATTER_DELIMITER}\n{header_block}\n{FRONTMATTER_DELIMITER}\n");
        }
        return format!(
            "{FRONTMATTER_DELIMITER}\n{header_block}\n{FRONTMATTER_DELIMITER}\n{body}\n"
        );
    }
    let clean_desc: String = sanitize_yaml_single_line(fallback_description);
    let trimmed_body: &str = normalized.trim_start_matches('\n');
    format!(
        "{FRONTMATTER_DELIMITER}\n{FRONTMATTER_KEY_NAME}: {new_name}\n{FRONTMATTER_KEY_DESCRIPTION}: \"{clean_desc}\"\n{FRONTMATTER_DELIMITER}\n\n{trimmed_body}\n"
    )
}

/// Computes the next unused numeric suffix (`<base_name>-2`, `<base_name>-3`, ...) inside `scope_dir`.
///
/// # Arguments
///
/// - `&Path` - Target `.agents/skills` root directory.
/// - `&str` - Base colliding skill name.
///
/// # Returns
///
/// - `Result<String, String>` - Next collision-free skill name slug.
pub(crate) fn next_unique_skill_name(scope_dir: &Path, base_name: &str) -> Result<String, String> {
    next_unique_skill_name_across(&[scope_dir], base_name)
}

/// Computes the next unused numeric suffix (`<base_name>-2`, `<base_name>-3`, ...) across all given `.agents/skills` roots.
///
/// # Arguments
///
/// - `&[&Path]` - One or more `.agents/skills` directories that must remain collision-free.
/// - `&str` - Base colliding skill name.
///
/// # Returns
///
/// - `Result<String, String>` - Next collision-free skill name slug.
pub(crate) fn next_unique_skill_name_across(
    scope_dirs: &[&Path],
    base_name: &str,
) -> Result<String, String> {
    let clean_base: String = sanitize_skill_name(base_name)?;
    for suffix in 2..=SKILL_MAX_RENAME_ATTEMPTS {
        let candidate: String = format!("{clean_base}-{suffix}");
        let taken: bool = scope_dirs
            .iter()
            .any(|dir: &&Path| dir.join(&candidate).exists());
        if !taken {
            return Ok(candidate);
        }
    }
    Err(ERR_SKILL_RENAME_EXHAUSTED.to_string())
}

/// Extracts `(skill_name, description, preview)` from a `SKILL.md` document using `.agents` YAML frontmatter rules.
///
/// # Arguments
///
/// - `&str` - Raw Markdown text.
/// - `&str` - Fallback slug if frontmatter omits `name`.
///
/// # Returns
///
/// - `(String, String, String)` - Canonical sanitized skill name, Tier 0 description, and truncated preview.
#[must_use]
pub(crate) fn extract_skill_metadata_from_markdown(
    raw_markdown: &str,
    fallback_name: &str,
) -> (String, String, String) {
    let parsed: ParsedFrontmatter = ParsedFrontmatter::parse(raw_markdown);
    let skill_name: String = sanitize_skill_name(parsed.get_name())
        .or_else(|_| sanitize_skill_name(fallback_name))
        .unwrap_or_else(|_| DEFAULT_REMOTE_SKILL_NAME.to_string());
    let description: String = if !parsed.get_description().trim().is_empty() {
        parsed.get_description().trim().to_string()
    } else {
        first_markdown_summary_line(parsed.get_body())
    };
    let preview: String = parsed
        .get_body()
        .trim()
        .chars()
        .take(SKILL_CONFLICT_PREVIEW_CHARS)
        .collect();
    (skill_name, description, preview)
}

/// Resolves `path` to its canonical physical path when possible, falling back to canonicalizing the deepest existing ancestor plus lexical normalization.
///
/// # Arguments
///
/// - `&Path` - Candidate filesystem path (existing or not yet created).
///
/// # Returns
///
/// - `PathBuf` - Canonical physical path or lexically normalized fallback path.
#[must_use]
pub(crate) fn canonical_or_lexical_path(path: &Path) -> PathBuf {
    if let Ok(canon) = fs::canonicalize(path) {
        return canon;
    }
    let lex: PathBuf = lexical_normalize_path(path);
    let mut suffix: Vec<&OsStr> = Vec::new();
    let mut cursor: &Path = lex.as_path();
    while let Some(parent) = cursor.parent() {
        if let Some(name) = cursor.file_name() {
            suffix.push(name);
        }
        if let Ok(canon_parent) = fs::canonicalize(parent) {
            let mut rebuilt: PathBuf = canon_parent;
            for part in suffix.into_iter().rev() {
                rebuilt.push(part);
            }
            return rebuilt;
        }
        if parent == cursor {
            break;
        }
        cursor = parent;
    }
    lex
}

/// Lexically normalizes `.` and `..` path components without querying the filesystem.
///
/// # Arguments
///
/// - `&Path` - Raw filesystem path.
///
/// # Returns
///
/// - `PathBuf` - Lexically normalized path.
#[must_use]
pub(crate) fn lexical_normalize_path(path: &Path) -> PathBuf {
    let mut normalized: PathBuf = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                let _: bool = normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    normalized
}

/// Returns `true` when `first` and `second` resolve to the same canonical physical filesystem target.
///
/// # Arguments
///
/// - `&Path` - First path to compare.
/// - `&Path` - Second path to compare.
///
/// # Returns
///
/// - `bool` - `true` if both paths refer to the same canonical target.
#[must_use]
pub(crate) fn paths_resolve_to_same_target(first: &Path, second: &Path) -> bool {
    canonical_or_lexical_path(first) == canonical_or_lexical_path(second)
}

/// Returns `true` when `first` and `second` represent the identical lexical path entry.
///
/// # Arguments
///
/// - `&Path` - First path to compare.
/// - `&Path` - Second path to compare.
///
/// # Returns
///
/// - `bool` - `true` when both paths normalize to the exact same directory entry path.
#[must_use]
pub(crate) fn same_lexical_path(first: &Path, second: &Path) -> bool {
    let first_lex: PathBuf = lexical_normalize_path(first);
    let second_lex: PathBuf = lexical_normalize_path(second);
    if first_lex == second_lex {
        return true;
    }
    match (
        first_lex.parent(),
        first_lex.file_name(),
        second_lex.parent(),
        second_lex.file_name(),
    ) {
        (Some(p1), Some(n1), Some(p2), Some(n2)) => {
            n1 == n2 && paths_resolve_to_same_target(p1, p2)
        }
        _ => false,
    }
}

/// Returns `true` when `path` itself is a symbolic link rather than a regular directory or file.
///
/// # Arguments
///
/// - `&Path` - Filesystem entry path to inspect via `symlink_metadata`.
///
/// # Returns
///
/// - `bool` - `true` if `path` is a symlink.
#[must_use]
pub(crate) fn is_symlink_path(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|meta: Metadata| meta.file_type().is_symlink())
        .unwrap_or(false)
}

/// Removes only the symbolic link entry at `path` without touching the target directory it references.
///
/// # Arguments
///
/// - `&Path` - Symbolic link path to unlink.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on unlink success or filesystem error.
pub(crate) fn remove_symlink_only(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    let res: io::Result<()> = fs::remove_dir(path).or_else(|_: io::Error| fs::remove_file(path));
    #[cfg(not(windows))]
    let res: io::Result<()> = fs::remove_file(path);
    res.map_err(|err: io::Error| format!("remove managed skill symlink failed: {err}"))
}

/// Scans a single `.agents/skills` root directory and merges URL provenance records from `registry`.
///
/// # Arguments
///
/// - `&Path` - `.agents/skills` directory path.
/// - `SkillInstallScope` - Owning `.agents` scope.
/// - `&SkillSourceRegistry` - Loaded URL provenance metadata.
///
/// # Returns
///
/// - `Vec<ManagedSkillItem>` - Discovered managed skills under `scope_dir`.
#[must_use]
pub(crate) fn scan_dot_agents_scope_dir(
    scope_dir: &Path,
    scope: SkillInstallScope,
    registry: &SkillSourceRegistry,
) -> Vec<ManagedSkillItem> {
    let Ok(entries) = fs::read_dir(scope_dir) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(|res: Result<DirEntry, io::Error>| res.ok())
        .map(|entry: DirEntry| entry.path())
        .filter(|path: &PathBuf| path.is_dir())
        .collect();
    dirs.sort();
    let mut found: Vec<ManagedSkillItem> = Vec::new();
    for skill_dir in dirs.into_iter() {
        let skill_md: PathBuf = skill_dir.join(SKILL_ENTRY_FILE_NAME);
        if !skill_md.is_file() {
            continue;
        }
        let Some(dir_name) = skill_dir.file_name().and_then(|val: &OsStr| val.to_str()) else {
            continue;
        };
        if validate_existing_skill_name(dir_name).is_err() {
            continue;
        }
        let raw: String = fs::read_to_string(&skill_md).unwrap_or_default();
        let (_, desc, _): (String, String, String) =
            extract_skill_metadata_from_markdown(&raw, dir_name);
        let source_rec: Option<&SkillSourceRecord> = registry.find_record(dir_name, scope);
        let source_url: Option<String> =
            source_rec.map(|rec: &SkillSourceRecord| rec.get_source_url().clone());
        let fetched_at: Option<String> =
            source_rec.map(|rec: &SkillSourceRecord| rec.get_fetched_at().clone());
        let mut item: ManagedSkillItem = ManagedSkillItem::new(
            dir_name.to_string(),
            desc,
            scope,
            skill_dir.to_string_lossy().to_string(),
            skill_md.to_string_lossy().to_string(),
        );
        let _: &mut ManagedSkillItem = item.set_source_url(source_url).set_fetched_at(fetched_at);
        found.push(item);
    }
    found
}

/// Fetches raw Markdown from a [`NormalizedSkillUrl`] using `http-request` with bounded redirect following and optional shallow git fallback for GitHub repo roots.
///
/// # Arguments
///
/// - `&NormalizedSkillUrl` - Normalized URL candidates and repository metadata.
///
/// # Returns
///
/// - `Result<String, String>` - Validated UTF-8 `SKILL.md` Markdown content.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn fetch_skill_markdown_from_normalized(
    normalized: &NormalizedSkillUrl,
) -> Result<String, String> {
    let mut last_err: String = ERR_SKILL_INVALID_URL.to_string();
    for candidate in normalized.get_candidate_urls().iter() {
        match fetch_http_markdown_following_redirects(candidate) {
            Ok(md) => return Ok(md),
            Err(err) => {
                last_err = err;
            }
        }
    }
    if normalized.get_is_github_repo_root()
        && let Ok(md) = try_shallow_git_fetch_skill_md(normalized.get_original_url())
    {
        return Ok(md);
    }
    Err(last_err)
}

/// WebAssembly stub rejecting network skill fetching cleanly.
///
/// # Arguments
///
/// - `&NormalizedSkillUrl` - Ignored normalized URL on WebAssembly.
///
/// # Returns
///
/// - `Result<String, String>` - Unsupported error diagnostic on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) fn fetch_skill_markdown_from_normalized(
    normalized: &NormalizedSkillUrl,
) -> Result<String, String> {
    let _: &NormalizedSkillUrl = normalized;
    Err(ERR_SKILL_WASM_UNSUPPORTED.to_string())
}

/// Performs a bounded HTTP GET using `http-request`, following 301/302/303/307/308 redirects safely and rejecting HTML pages.
///
/// # Arguments
///
/// - `&str` - Initial HTTP or HTTPS URL.
///
/// # Returns
///
/// - `Result<String, String>` - Validated Markdown response body.
#[cfg(not(target_arch = "wasm32"))]
fn fetch_http_markdown_following_redirects(initial_url: &str) -> Result<String, String> {
    let client: HttpClient = HttpClient::builder()
        .timeout(SKILL_HTTP_TIMEOUT_MS)
        .connect_timeout(SKILL_HTTP_CONNECT_TIMEOUT_MS)
        .decode(true)
        .no_redirect()
        .build();
    let mut current_url: String = initial_url.to_string();
    let mut visited: HashSet<String> = HashSet::new();
    let policy: HttpRetryPolicy = HttpRetryPolicy::default_api();
    let cancel: AtomicBool = AtomicBool::new(false);
    for _ in 0..=SKILL_HTTP_MAX_REDIRECTS {
        if !visited.insert(current_url.clone()) {
            return Err(ERR_SKILL_TOO_MANY_REDIRECTS.to_string());
        }
        let mut attempt: usize = 0;
        let resp: HttpResponse = loop {
            let mut req: RequestBuilder = client.get(&current_url);
            let _: &mut RequestBuilder = req
                .header(HEADER_USER_AGENT, SKILL_FETCH_USER_AGENT)
                .header(HEADER_ACCEPT, SKILL_FETCH_ACCEPT);
            match req.send() {
                Ok(r) => {
                    let st_u16: u16 = u16::try_from(r.get_status_code()).unwrap_or(500);
                    if SKILL_HTTP_REDIRECT_STATUSES.contains(&r.get_status_code()) || r.is_success()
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
        if SKILL_HTTP_REDIRECT_STATUSES.contains(&status) {
            let Some(loc) = resp.location() else {
                return Err(format!("HTTP {status} redirect missing Location header"));
            };
            current_url = resolve_redirect_url(&current_url, loc)?;
            continue;
        }
        if resp
            .content_type()
            .is_some_and(|ct: &str| ct.to_ascii_lowercase().contains(CONTENT_TYPE_HTML_MARKER))
        {
            return Err(ERR_SKILL_HTML_CONTENT.to_string());
        }
        let body: String = resp.text();
        return validate_fetched_skill_markdown(&body);
    }
    Err(ERR_SKILL_TOO_MANY_REDIRECTS.to_string())
}

/// Resolves an HTTP `Location` header (absolute or origin-relative) against `current_url`, enforcing `http://` or `https://`.
///
/// # Arguments
///
/// - `&str` - Current request URL.
/// - `&str` - Raw `Location` header value.
///
/// # Returns
///
/// - `Result<String, String>` - Next absolute HTTP/HTTPS URL.
#[cfg(not(target_arch = "wasm32"))]
fn resolve_redirect_url(current_url: &str, location: &str) -> Result<String, String> {
    let loc: &str = location.trim();
    if loc.starts_with(SKILL_HTTPS_SCHEME_PREFIX) || loc.starts_with(SKILL_HTTP_SCHEME_PREFIX) {
        return Ok(loc.to_string());
    }
    let (scheme, after_scheme): (&str, &str) =
        if let Some(rest) = current_url.strip_prefix(SKILL_HTTPS_SCHEME_PREFIX) {
            (SKILL_HTTPS_SCHEME_PREFIX, rest)
        } else if let Some(rest) = current_url.strip_prefix(SKILL_HTTP_SCHEME_PREFIX) {
            (SKILL_HTTP_SCHEME_PREFIX, rest)
        } else {
            return Err(ERR_SKILL_INVALID_URL.to_string());
        };
    let authority: &str = after_scheme.split('/').next().unwrap_or("");
    if authority.is_empty() {
        return Err(ERR_SKILL_INVALID_URL.to_string());
    }
    if let Some(proto_rel) = loc.strip_prefix("//") {
        return Ok(format!("{scheme}{proto_rel}"));
    }
    if loc.starts_with('/') {
        return Ok(format!("{scheme}{authority}{loc}"));
    }
    let base_dir: &str = current_url
        .rsplit_once('/')
        .map(|(prefix, _): (&str, &str)| prefix)
        .unwrap_or(current_url);
    Ok(format!("{base_dir}/{loc}"))
}

/// Attempts a bounded shallow `git clone --depth 1` into a temporary directory to read a root `SKILL.md` for GitHub repository URLs when raw `main`/`master` candidates fail.
///
/// # Arguments
///
/// - `&str` - GitHub repository URL.
///
/// # Returns
///
/// - `Result<String, String>` - Validated `SKILL.md` text from the cloned repository root.
#[cfg(not(target_arch = "wasm32"))]
fn try_shallow_git_fetch_skill_md(repo_url: &str) -> Result<String, String> {
    let trimmed: &str = repo_url.trim();
    let lower: String = trimmed.to_ascii_lowercase();
    if trimmed.is_empty()
        || trimmed.contains('\0')
        || trimmed.starts_with('-')
        || (!lower.starts_with(SKILL_GIT_HTTPS_PREFIX) && !lower.starts_with(SKILL_GIT_HTTP_PREFIX))
    {
        return Err(ERR_SKILL_INVALID_URL.to_string());
    }
    let tmp_dir: PathBuf =
        env::temp_dir().join(format!("euv-agent-skill-git-{}", next_unique_temp_token()));
    fs::create_dir(&tmp_dir)
        .map_err(|err: io::Error| format!("shallow git temp dir failed: {err}"))?;
    let canon_tmp: PathBuf = fs::canonicalize(&tmp_dir).unwrap_or_else(|_| tmp_dir.clone());
    let clone_dest: PathBuf = canon_tmp.join(SKILL_GIT_REPO_SUBDIR);
    let mut policy: SandboxPolicy = SandboxPolicy::workspace_write(canon_tmp.clone());
    let _: &mut SandboxPolicy = policy.set_network(SandboxNetworkPolicy::AllowAll);
    let sandbox: SandboxEngine = SandboxEngine::new(policy);
    let mut req: SandboxCommandRequest = SandboxCommandRequest::program(
        SKILL_GIT_CMD.to_string(),
        vec![
            SKILL_GIT_ARG_CLONE.to_string(),
            SKILL_GIT_ARG_DEPTH.to_string(),
            SKILL_GIT_ARG_ONE.to_string(),
            SKILL_GIT_ARG_QUIET.to_string(),
            "--".to_string(),
            trimmed.to_string(),
            clone_dest.to_string_lossy().into_owned(),
        ],
    );
    let _: &mut SandboxCommandRequest = req.set_cwd(Some(canon_tmp));
    let result: Result<String, String> = match sandbox.execute_blocking(&req) {
        Ok(output) if output.get_exit_code() == 0 => {
            let skill_md: PathBuf = clone_dest.join(SKILL_ENTRY_FILE_NAME);
            match fs::read_to_string(&skill_md) {
                Ok(raw) => validate_fetched_skill_markdown(&raw),
                Err(err) => Err(format!("repository missing root SKILL.md: {err}")),
            }
        }
        Ok(output) => Err(format!(
            "shallow git clone failed with status {}",
            output.get_exit_code()
        )),
        Err(deny) => Err(format!(
            "shallow git fetch blocked ({}): {}",
            deny.get_rule(),
            deny.get_reason()
        )),
    };
    let _: Result<(), io::Error> = fs::remove_dir_all(&tmp_dir);
    result
}

/// Atomically writes UTF-8 text to `dest` via a sibling `.tmp` file and `fs::rename`.
///
/// # Arguments
///
/// - `&Path` - Final destination file path.
/// - `&str` - UTF-8 text content to write.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on durable commit or filesystem error.
pub(crate) fn atomic_write_text_file(dest: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = dest.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("create parent directory failed: {err}"))?;
    }
    let file_name: String = dest
        .file_name()
        .and_then(|val: &OsStr| val.to_str())
        .unwrap_or(SKILL_ENTRY_FILE_NAME)
        .to_string();
    let tmp_path: PathBuf = dest.with_file_name(format!("{file_name}.{SKILL_STORE_TMP_EXT}"));
    fs::write(&tmp_path, content.as_bytes())
        .map_err(|err: io::Error| format!("write temp skill file failed: {err}"))?;
    fs::rename(&tmp_path, dest).map_err(|err: io::Error| format!("commit skill file failed: {err}"))
}

/// Formats the current local timestamp string for `SkillSourceRecord::fetched_at`.
///
/// # Returns
///
/// - `String` - Formatted `YYYY-MM-DD HH:MM:SS` timestamp.
#[must_use]
pub(crate) fn current_skill_timestamp() -> String {
    format_runtime_local_timestamp(SKILL_TIMESTAMP_FORMAT)
}

/// Infers a clean fallback skill name from URL path segments (preferring the parent folder of `SKILL.md` or the filename stem).
///
/// # Arguments
///
/// - `&[&str]` - Non-empty URL path segments.
/// - `&str` - Default fallback identifier.
///
/// # Returns
///
/// - `String` - Sanitized fallback skill slug.
#[must_use]
fn infer_skill_name_from_segments(segments: &[&str], fallback: &str) -> String {
    if let Some(last) = segments.last() {
        if last.eq_ignore_ascii_case(SKILL_ENTRY_FILE_NAME) {
            if segments.len() >= 2
                && let Ok(parent_slug) = sanitize_skill_name(segments[segments.len() - 2])
            {
                return parent_slug;
            }
        } else {
            let stem: &str = if last.to_ascii_lowercase().ends_with(MD_EXTENSION_SUFFIX)
                && last.len() > MD_EXTENSION_SUFFIX.len()
            {
                &last[..(last.len() - MD_EXTENSION_SUFFIX.len())]
            } else {
                last
            };
            if let Ok(stem_slug) = sanitize_skill_name(stem) {
                return stem_slug;
            }
        }
    }
    sanitize_skill_name(fallback).unwrap_or_else(|_| DEFAULT_REMOTE_SKILL_NAME.to_string())
}

/// Extracts the first non-empty heading or line from a Markdown body for fallback Tier 0 descriptions.
///
/// # Arguments
///
/// - `&str` - Markdown body text.
///
/// # Returns
///
/// - `String` - Concise single-line description.
#[must_use]
fn first_markdown_summary_line(body: &str) -> String {
    for line in body.lines() {
        let trimmed: &str = line.trim().trim_start_matches('#').trim();
        if !trimmed.is_empty() {
            return trimmed.chars().take(120).collect();
        }
    }
    DEFAULT_MANAGED_SKILL_DESC.to_string()
}

/// Sanitizes an arbitrary description into a safe single-line YAML double-quoted scalar value.
///
/// # Arguments
///
/// - `&str` - Raw description string.
///
/// # Returns
///
/// - `String` - Single-line escaped YAML text.
#[must_use]
fn sanitize_yaml_single_line(raw: &str) -> String {
    let single_line: String = raw.split_whitespace().collect::<Vec<&str>>().join(" ");
    let effective: &str = if single_line.is_empty() {
        DEFAULT_MANAGED_SKILL_DESC
    } else {
        single_line.as_str()
    };
    effective.replace('\\', "\\\\").replace('"', "\\\"")
}
