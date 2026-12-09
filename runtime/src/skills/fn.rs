use super::*;

/// Resolves the active user home directory on native platforms for `~/.agents/skills/` and `~/.euv-agent/`.
///
/// # Returns
///
/// - `Option<PathBuf>` - Resolved home directory path, or `None` when unavailable.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn default_skill_user_home() -> Option<PathBuf> {
    resolve_persistent_home_dir()
}

/// Returns `None` for the user home directory on WebAssembly targets.
///
/// # Returns
///
/// - `Option<PathBuf>` - Always `None` on WebAssembly.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn default_skill_user_home() -> Option<PathBuf> {
    None
}

/// Returns the default persistent JSON path (`~/.euv-agent/skill_sources.json`) storing URL skill metadata outside `.agents/skills/`.
///
/// # Returns
///
/// - `PathBuf` - Resolved local JSON registry path.
#[must_use]
pub fn default_skill_sources_path() -> PathBuf {
    if let Some(home) = default_skill_user_home() {
        return home
            .join(AGENT_CONFIG_DIR_NAME)
            .join(SKILL_SOURCES_FILE_NAME);
    }
    PathBuf::from(AGENT_CONFIG_DIR_NAME).join(SKILL_SOURCES_FILE_NAME)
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
pub fn load_skill_source_registry(path: &Path) -> SkillSourceRegistry {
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
pub fn load_skill_source_registry(path: &Path) -> SkillSourceRegistry {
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
pub fn save_skill_source_registry(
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
pub fn save_skill_source_registry(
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
pub fn list_managed_skills(workspace_root: &Path) -> Vec<ManagedSkillItem> {
    DotAgentsSkillStore::for_workspace(workspace_root).list_skills()
}

/// Fetches a skill from `url` into the requested `.agents` scope, returning `Conflict` when a skill with the same name exists and `resolution` is `None`.
///
/// # Arguments
///
/// - `&Path` - Active workspace root directory.
/// - `&str` - Remote raw `SKILL.md` or GitHub `blob/` / `tree/` / repository URL.
/// - `SkillInstallScope` - Target `.agents/skills/` installation scope.
/// - `Option<SkillCollisionResolution>` - Optional upfront collision resolution strategy.
///
/// # Returns
///
/// - `Result<SkillFetchOutcome, String>` - Installed, overwritten, or conflict outcome.
pub fn fetch_skill_from_url(
    workspace_root: &Path,
    url: &str,
    scope: SkillInstallScope,
    resolution: Option<SkillCollisionResolution>,
) -> Result<SkillFetchOutcome, String> {
    DotAgentsSkillStore::for_workspace(workspace_root).fetch_from_url(url, scope, resolution)
}

/// Applies the user's collision decision immediately using the already-fetched Markdown stored in `conflict` (zero redundant network refetch).
///
/// # Arguments
///
/// - `&Path` - Active workspace root directory.
/// - `&SkillNameConflict` - Previously detected skill name collision.
/// - `SkillCollisionResolution` - User's decision (`KeepExisting`, `OverwriteIncoming`, or `AutoRename`).
///
/// # Returns
///
/// - `Result<Option<ManagedSkillItem>, String>` - `Ok(None)` when preserving existing, or `Ok(Some(item))` when overwritten or auto-renamed.
pub fn resolve_skill_conflict(
    workspace_root: &Path,
    conflict: &SkillNameConflict,
    resolution: SkillCollisionResolution,
) -> Result<Option<ManagedSkillItem>, String> {
    DotAgentsSkillStore::for_workspace(workspace_root).resolve_conflict(conflict, resolution)
}

/// Re-fetches a URL-managed skill from its recorded `source_url` and atomically overwrites its local `.agents/skills/<name>/SKILL.md`.
///
/// # Arguments
///
/// - `&Path` - Active workspace root directory.
/// - `&str` - Installed `.agents` skill name.
/// - `SkillInstallScope` - Scope owning the installed skill.
///
/// # Returns
///
/// - `Result<ManagedSkillItem, String>` - Updated managed skill descriptor after overwrite.
pub fn refetch_and_overwrite_skill(
    workspace_root: &Path,
    skill_name: &str,
    scope: SkillInstallScope,
) -> Result<ManagedSkillItem, String> {
    DotAgentsSkillStore::for_workspace(workspace_root).refetch_and_overwrite(skill_name, scope)
}

/// Safely deletes `.agents/skills/<skill_name>` in `scope` with strict path-traversal guards and cleans up its saved URL metadata.
///
/// # Arguments
///
/// - `&Path` - Active workspace root directory.
/// - `&str` - Installed skill directory name to remove.
/// - `SkillInstallScope` - Scope owning the installed skill.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on removal or safety/filesystem error.
pub fn delete_managed_skill(
    workspace_root: &Path,
    skill_name: &str,
    scope: SkillInstallScope,
) -> Result<(), String> {
    DotAgentsSkillStore::for_workspace(workspace_root).delete_skill(skill_name, scope)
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
pub fn resolve_cross_scope_duplicate(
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
pub fn normalize_skill_url(raw_url: &str) -> Result<NormalizedSkillUrl, String> {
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
pub fn validate_fetched_skill_markdown(raw: &str) -> Result<String, String> {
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
pub fn sanitize_skill_name(raw: &str) -> Result<String, String> {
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
pub fn validate_existing_skill_name(skill_name: &str) -> Result<&str, String> {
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
pub fn rewrite_skill_frontmatter_name(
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
pub fn next_unique_skill_name(scope_dir: &Path, base_name: &str) -> Result<String, String> {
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
pub fn next_unique_skill_name_across(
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
    let parsed: ParsedFrontmatter = parse_frontmatter(raw_markdown);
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
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|dur: Duration| dur.as_nanos())
        .unwrap_or(0);
    let tmp_dir: PathBuf = env::temp_dir().join(format!("euv-agent-skill-git-{stamp}"));
    let output: Output = Command::new(SKILL_GIT_CMD)
        .arg(SKILL_GIT_ARG_CLONE)
        .arg(SKILL_GIT_ARG_DEPTH)
        .arg(SKILL_GIT_ARG_ONE)
        .arg(SKILL_GIT_ARG_QUIET)
        .arg(repo_url)
        .arg(&tmp_dir)
        .stdin(Stdio::null())
        .output()
        .map_err(|err: io::Error| format!("shallow git fetch failed: {err}"))?;
    let result: Result<String, String> = if output.status.success() {
        let skill_md: PathBuf = tmp_dir.join(SKILL_ENTRY_FILE_NAME);
        match fs::read_to_string(&skill_md) {
            Ok(raw) => validate_fetched_skill_markdown(&raw),
            Err(err) => Err(format!("repository missing root SKILL.md: {err}")),
        }
    } else {
        Err(format!(
            "shallow git clone failed with status {:?}",
            output.status.code()
        ))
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
    Local::now().format(SKILL_TIMESTAMP_FORMAT).to_string()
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
